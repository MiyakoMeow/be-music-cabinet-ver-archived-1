use anyhow::Result;
use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, FromRow, Serialize)]
pub struct Work {
    pub path: String,
    pub title: String,
    pub artist: String,
}

#[derive(Debug, FromRow, Serialize)]
pub struct BmsFile {
    pub path: String,
    pub sha256: String,
    pub title: String,
    pub subtitle: String,
    pub artist: String,
    pub subartist: String,
    pub genre: String,
    // Other fields from beatoraja's song table
}

pub async fn initialize(db: &SqlitePool) -> std::result::Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS folders (
            path TEXT PRIMARY KEY,
            is_default BOOLEAN NOT NULL DEFAULT FALSE
        )
        "#,
    )
    .execute(db)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS works (
            path TEXT PRIMARY KEY,
            folder_path TEXT NOT NULL,
            title TEXT NOT NULL,
            artist TEXT NOT NULL,
            FOREIGN KEY (folder_path) REFERENCES folders (path)
        )
        "#,
    )
    .execute(db)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS bms_files (
            path TEXT PRIMARY KEY,
            work_path TEXT NOT NULL,
            sha256 TEXT NOT NULL,
            title TEXT NOT NULL,
            subtitle TEXT,
            artist TEXT NOT NULL,
            subartist TEXT,
            genre TEXT,
            level INTEGER,
            difficulty INTEGER,
            maxbpm INTEGER,
            minbpm INTEGER,
            length INTEGER,
            date INTEGER,
            adddate INTEGER,
            FOREIGN KEY (work_path) REFERENCES works (path)
        )
        "#,
    )
    .execute(db)
    .await?;

    // Add default folder if it doesn't exist
    sqlx::query(
        r#"
        INSERT OR IGNORE INTO folders (path, is_default)
        VALUES ('works', TRUE)
        "#,
    )
    .execute(db)
    .await?;

    Ok(())
}

pub async fn get_folders(db: &SqlitePool) -> Result<Vec<String>> {
    let folders = sqlx::query_scalar::<_, String>("SELECT path FROM folders ORDER BY path")
        .fetch_all(db)
        .await?;

    Ok(folders)
}

pub async fn get_works_in_folder(db: &SqlitePool, folder_path: &str) -> Result<Vec<Work>> {
    let works = sqlx::query_as::<_, Work>(
        "SELECT path, title, artist FROM works WHERE folder_path = ? ORDER BY title",
    )
    .bind(folder_path)
    .fetch_all(db)
    .await?;

    Ok(works)
}

pub async fn get_bms_files_in_work(db: &SqlitePool, work_path: &str) -> Result<Vec<BmsFile>> {
    let files = sqlx::query_as::<_, BmsFile>(
        r#"
        SELECT 
            path, sha256, title, subtitle, artist, subartist, genre
        FROM bms_files 
        WHERE work_path = ? 
        ORDER BY title
        "#,
    )
    .bind(work_path)
    .fetch_all(db)
    .await?;

    Ok(files)
}

// Other database operations...
