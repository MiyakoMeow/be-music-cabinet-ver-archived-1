use anyhow::Result;
use sqlx::sqlite::SqlitePoolOptions;
use std::path::{Path, PathBuf};
use tokio::fs;

use super::bms;
use super::database;

pub async fn add_bms_archive(
    db: &sqlx::SqlitePool,
    app_dir: &Path,
    archive_path: &str,
    target_folder: Option<&str>,
) -> Result<()> {
    // TODO: Implement archive extraction and BMS file processing
    // This is a simplified implementation

    // 1. Extract archive to temporary directory
    let temp_dir = app_dir.join("temp");
    if temp_dir.exists() {
        fs::remove_dir_all(&temp_dir).await?;
    }
    fs::create_dir_all(&temp_dir).await?;

    extract_archive(&archive_path, &temp_dir).await?;

    // 2. Find all BMS files in the extracted directory
    let bms_files = find_bms_files(&temp_dir).await?;

    if bms_files.is_empty() {
        return Err(anyhow::anyhow!("No BMS files found in archive"));
    }

    // 3. Calculate SHA256 for each BMS file and check if they exist in DB
    let mut existing_files = 0;
    let mut new_files = 0;

    for bms_path in &bms_files {
        let sha256 = bms::calculate_sha256(bms_path)?;

        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM bms_files WHERE sha256 = ?)",
        )
        .bind(&sha256)
        .fetch_one(db)
        .await?;

        if exists {
            existing_files += 1;
        } else {
            new_files += 1;
        }
    }

    // 4. If all files exist, this is a duplicate - handle accordingly
    if existing_files > 0 && new_files == 0 {
        // TODO: Handle duplicate archive - merge with existing work
        return Ok(());
    }

    // 5. Extract common title from all BMS files
    let titles: Vec<String> = bms_files
        .iter()
        .map(|p| bms::parse_bms_file(p).map(|i| i.title))
        .collect::<Result<Vec<_>>>()?;

    let common_title = bms::extract_common_title(&titles);

    // 6. Determine target directory
    let target_folder = target_folder.unwrap_or("works");
    let work_dir = app_dir
        .join("be-music-cabinet-dir")
        .join(target_folder)
        .join(&common_title);

    // 7. Create work directory and move files
    fs::create_dir_all(&work_dir).await?;

    let mut read_dir = fs::read_dir(&temp_dir).await?;
    while let Some(entry) = read_dir.next_entry().await? {
        let dest_path = work_dir.join(entry.file_name());

        if dest_path.exists() {
            // TODO: Handle file conflicts
            continue;
        }

        fs::rename(entry.path(), dest_path).await?;
    }

    // 8. Add to database
    let work_path = work_dir.to_string_lossy().to_string();

    // Get artist from first BMS file
    let artist = bms::parse_bms_file(&bms_files[0])?.artist;

    sqlx::query("INSERT INTO works (path, folder_path, title, artist) VALUES (?, ?, ?, ?)")
        .bind(&work_path)
        .bind(target_folder)
        .bind(&common_title)
        .bind(&artist)
        .execute(db)
        .await?;

    // Add BMS files to database
    for bms_path in bms_files {
        let info = bms::parse_bms_file(&bms_path)?;
    }
    Ok(())
}

async fn extract_archive(archive_path: &str, dest_dir: &Path) -> anyhow::Result<()> {
    let file = std::fs::File::open(archive_path)?;

    if archive_path.ends_with(".zip") {
        // 在同步块中处理 ZIP 文件，避免跨越 await
        let entries = {
            let mut archive = zip::ZipArchive::new(file)?;
            let mut entries = Vec::new();

            for i in 0..archive.len() {
                let mut file = archive.by_index(i)?;
                let outpath = dest_dir.join(file.name());

                let is_dir = file.name().ends_with('/');
                let parent = outpath.parent().map(|p| p.to_path_buf());

                // 读取文件内容到内存
                let mut contents = Vec::new();
                if !is_dir {
                    std::io::copy(&mut file, &mut contents)?;
                }

                entries.push((outpath, is_dir, parent, contents));
            }
            entries
        };

        // 异步处理文件写入
        for (outpath, is_dir, parent, contents) in entries {
            if is_dir {
                fs::create_dir_all(&outpath).await?;
            } else {
                if let Some(p) = parent {
                    if !p.exists() {
                        fs::create_dir_all(&p).await?;
                    }
                }

                tokio::fs::write(&outpath, contents).await?;
            }
        }
    } else {
        return Err(anyhow::anyhow!("Unsupported archive format"));
    }

    Ok(())
}

async fn find_bms_files(dir: &Path) -> Result<Box<[PathBuf]>> {
    let mut bms_files = Vec::new();
    let mut dir_stack = vec![dir.to_path_buf()];

    while let Some(current_dir) = dir_stack.pop() {
        let mut entries = fs::read_dir(&current_dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();

            if path.is_dir() {
                dir_stack.push(path);
            } else if is_bms_file(&path) {
                bms_files.push(path);
            }
        }
    }

    Ok(bms_files.into_boxed_slice())
}

fn is_bms_file(path: &Path) -> bool {
    if let Some(ext) = path.extension() {
        let ext = ext.to_string_lossy().to_lowercase();
        matches!(ext.as_str(), "bms" | "bme" | "bml" | "pms" | "bmson")
    } else {
        false
    }
}

pub async fn add_differential_files(
    db: &sqlx::SqlitePool,
    app_dir: &Path,
    paths: &[String],
) -> Result<()> {
    let unclassified_dir = app_dir.join("be-music-cabinet-dir/unclassified");
    fs::create_dir_all(&unclassified_dir).await?;

    for path in paths {
        let path = Path::new(path);

        if is_bms_file(path) {
            let sha256 = bms::calculate_sha256(path)?;

            let exists = sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM bms_files WHERE sha256 = ?)",
            )
            .bind(&sha256)
            .fetch_one(db)
            .await?;

            if exists {
                continue;
            }

            let info = bms::parse_bms_file(path)?;

            // Find similar works in database
            let similar_works = sqlx::query_as::<_, database::Work>(
                r#"
                SELECT path, title, artist 
                FROM works 
                WHERE title LIKE ? OR artist LIKE ?
                ORDER BY title
                "#,
            )
            .bind(format!("%{}%", info.title))
            .bind(format!("%{}%", info.artist))
            .fetch_all(db)
            .await?;

            // TODO: In the frontend, show a dialog to select target folder
            // For now, just move to unclassified
            let dest_path = unclassified_dir.join(path.file_name().unwrap());
            fs::copy(path, dest_path).await?;
        }
    }

    Ok(())
}

pub async fn export_to_beatoraja(db: &sqlx::SqlitePool, beatoraja_path: &str) -> Result<()> {
    let beatoraja_db_path = Path::new(beatoraja_path).join("songdata.db");
    let beatoraja_db = SqlitePoolOptions::new()
        .connect(&format!("sqlite:{}", beatoraja_db_path.display()))
        .await?;

    // Create tables if they don't exist
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS folder (
            title TEXT,
            subtitle TEXT,
            command TEXT,
            path TEXT PRIMARY KEY,
            banner TEXT,
            parent TEXT,
            type INTEGER,
            date INTEGER,
            adddate INTEGER,
            max INTEGER
        )
        "#,
    )
    .execute(&beatoraja_db)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS song (
            md5 TEXT NOT NULL,
            sha256 TEXT NOT NULL,
            title TEXT,
            subtitle TEXT,
            genre TEXT,
            artist TEXT,
            subartist TEXT,
            tag TEXT,
            path TEXT PRIMARY KEY,
            folder TEXT,
            stagefile TEXT,
            banner TEXT,
            backbmp TEXT,
            preview TEXT,
            parent TEXT,
            level INTEGER,
            difficulty INTEGER,
            maxbpm INTEGER,
            minbpm INTEGER,
            length INTEGER,
            mode INTEGER,
            judge INTEGER,
            feature INTEGER,
            content INTEGER,
            date INTEGER,
            favorite INTEGER,
            adddate INTEGER,
            notes INTEGER,
            charthash TEXT
        )
        "#,
    )
    .execute(&beatoraja_db)
    .await?;

    // Export folders
    let folders = database::get_folders(db).await?;
    for folder in folders {
        sqlx::query(
            r#"
            INSERT OR REPLACE INTO folder (path, title)
            VALUES (?, ?)
            "#,
        )
        .bind(&folder)
        .bind(&folder)
        .execute(&beatoraja_db)
        .await?;
    }

    // Export works and BMS files
    let works = sqlx::query_as::<_, database::Work>("SELECT path, title, artist FROM works")
        .fetch_all(db)
        .await?;

    for work in works {
        let bms_files = database::get_bms_files_in_work(db, &work.path).await?;

        for bms_file in bms_files {
            sqlx::query(
                r#"
                INSERT OR REPLACE INTO song (
                    sha256, title, subtitle, genre, artist, subartist, path, folder
                )
                VALUES (?, ?, ?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(&bms_file.sha256)
            .bind(&bms_file.title)
            .bind(&bms_file.subtitle)
            .bind(&bms_file.genre)
            .bind(&bms_file.artist)
            .bind(&bms_file.subartist)
            .bind(&bms_file.path)
            .bind(&work.path)
            .execute(&beatoraja_db)
            .await?;
        }
    }

    Ok(())
}
