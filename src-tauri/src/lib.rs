use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use std::path::PathBuf;
use tokio::fs;

mod bms;
mod database;
mod utils;

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
    app_dir: PathBuf,
}

pub fn run() {
    tauri::Builder::default()
        .setup(|_app| {
            let app_path = PathBuf::from(std::env::args_os().next().unwrap());
            if !app_path.is_file() {
                panic!("Failed to get app_path!");
            }
            let app_dir = app_path.parent().unwrap();
            let db_dir = app_dir.join("be-music-cabinet-dir");
            let db_path = db_dir.join("database.sqlite");

            // Initialize database
            tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(async {
                    if !db_dir.is_dir() {
                        fs::create_dir_all(db_dir).await?;
                    }

                    // 创建数据库文件（如果不存在）
                    if !db_path.exists() {
                        fs::File::create(&db_path).await?;
                    }

                    let db = SqlitePoolOptions::new()
                        .connect(&format!("sqlite:{}", db_path.display()))
                        .await
                        .unwrap();

                    database::initialize(&db).await.unwrap();

                    Ok::<(), anyhow::Error>(())
                })
                .expect("Setup Error: Failed to initialize database");

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            add_bms_archive,
            add_differential_files,
            export_to_beatoraja,
            extract_bms_title,
            get_folders,
            get_works_in_folder,
            get_bms_files_in_work
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Database operations
#[tauri::command]
async fn get_folders(state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    database::get_folders(&state.db)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_works_in_folder(
    state: tauri::State<'_, AppState>,
    folder_path: String,
) -> Result<Vec<database::Work>, String> {
    database::get_works_in_folder(&state.db, &folder_path)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_bms_files_in_work(
    state: tauri::State<'_, AppState>,
    work_path: String,
) -> Result<Vec<database::BmsFile>, String> {
    database::get_bms_files_in_work(&state.db, &work_path)
        .await
        .map_err(|e| e.to_string())
}

// BMS operations
#[tauri::command]
async fn add_bms_archive(
    state: tauri::State<'_, AppState>,
    archive_path: String,
    target_folder: Option<String>,
) -> Result<(), String> {
    utils::add_bms_archive(
        &state.db,
        &state.app_dir,
        &archive_path,
        target_folder.as_deref(),
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn add_differential_files(
    state: tauri::State<'_, AppState>,
    paths: Vec<String>,
) -> Result<(), String> {
    utils::add_differential_files(&state.db, &state.app_dir, &paths)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn export_to_beatoraja(
    state: tauri::State<'_, AppState>,
    beatoraja_path: String,
) -> Result<(), String> {
    utils::export_to_beatoraja(&state.db, &beatoraja_path)
        .await
        .map_err(|e| e.to_string())
}

// BMS title extraction
#[tauri::command]
fn extract_bms_title(titles: Vec<String>) -> String {
    bms::extract_common_title(&titles)
}
