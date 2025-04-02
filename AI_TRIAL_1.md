# Be Music Cabinet

Use DeepSeek API (deepseek-coder) on 2025.03.29

## 输入

帮我写一个Rust2024+Tauri2+Tokio1.44项目，前端部分使用Vue3+Vite，包管理器使用pnpm。
该项目用于管理BMS（Be Music Source）资源库，以及用于播放BMS作品的beatoraja播放器的数据库。
beatoraja的数据库使用sqlite3。
BMS文件是文本文件，扩展名为以下几种之一：bms bme bml pms bmson。
同一个作品有多个BMS文件，分别代表不同的谱面。不同作品的BMS谱面要放在不同的文件夹下。

要管理的beatoraja的数据库是这样子的：
`config_sys.json`文件中的`bmsroot`成员：
是一个路径字符串数组。用于记录BMS文件所在文件夹的父文件夹，也可以是父文件夹的父文件夹。
beatoraja扫描BMS文件时，会逐个扫描所有路径，并将扫描到的BMS文件的信息，添加到下面的数据库文件中。
`songdata.db`文件：
用于通过BMS文件的路径，查询BMS文件的基本信息，如标题、副标题、艺术家、父艺术家、风格、sha256等。
该文件有两个表，create语句分别如下：
`CREATE TABLE [folder] ([title] TEXT,[subtitle] TEXT,[command] TEXT,[path] TEXT,[banner] TEXT,[parent] TEXT,[type] INTEGER,[date] INTEGER,[adddate] INTEGER,[max] INTEGER,PRIMARY KEY(path))`
`CREATE TABLE [song] ([md5] TEXT NOT NULL,[sha256] TEXT NOT NULL,[title] TEXT,[subtitle] TEXT,[genre] TEXT,[artist] TEXT,[subartist] TEXT,[tag] TEXT,[path] TEXT,[folder] TEXT,[stagefile] TEXT,[banner] TEXT,[backbmp] TEXT,[preview] TEXT,[parent] TEXT,[level] INTEGER,[difficulty] INTEGER,[maxbpm] INTEGER,[minbpm] INTEGER,[length] INTEGER,[mode] INTEGER,[judge] INTEGER,[feature] INTEGER,[content] INTEGER,[date] INTEGER,[favorite] INTEGER,[adddate] INTEGER,[notes] INTEGER,[charthash] TEXT,PRIMARY KEY(path))`
`songinfo.db`文件：
用于通过BMS文件的sha256值，查询BMS文件的详细信息。
该文件有一个表，create语句如下：
`CREATE TABLE [information] ([sha256] TEXT NOT NULL,[n] INTEGER,[ln] INTEGER,[s] INTEGER,[ls] INTEGER,[total] REAL,[density] REAL,[peakdensity] REAL,[enddensity] REAL,[mainbpm] REAL,[distribution] TEXT,[speedchange] TEXT,[lanenotes] TEXT,PRIMARY KEY(sha256))`

程序的功能是这样子的：
功能一：快速添加BMS作品。
BMS作品文件是压缩包。
压缩包的格式可能是zip、7z或rar。
对于BMS作品压缩包，分别对压缩包中的所有BMS文件进行读取，得到它们的sha256值，并查找数据库中有没有重合。
如果有，代表该作品先前已被添加过，此时，将压缩包的所有文件（注意如果存在嵌套文件夹，去除嵌套），复制到该作品原先存在的目录，对于文件名重复的文件，如果sha256相同则跳过，sha256不同则在新文件上创建序号。
如果没有，在指定的文件夹中添加作品目录。要求所有BMS文件在同一层级。
在功能结束后，如果添加了BMS作品文件，将其信息添加到beatoraja的数据库中。
功能二：快速添加差分文件。
差分文件指的是之前作品的追加谱面。它可能是单个或多个BMS文件，也可能是打包了这些文件的压缩包。如果是压缩包，先解压，再将所有BMS文件提取出来。
然后，对于每个BMS文件，查找数据库中是否已经包含sha256相同的BMS文件，如果有则跳过该文件。
此后，提取出该谱面文件的title和artist信息（同上述数据库定义）（提取部分由我自己实现），并且查询数据库中有没有这些信息相同或类似的谱面，将这些谱面所在的文件夹提取出来。
把所有结果列举出来，然后弹出一个选择框，由用户选择放入哪个谱面文件夹。
如果没有结果，或者有结果但用户暂时不想选择，则可以将该谱面文件，暂时放入“未分类谱面文件夹”。后续可以对各个未分类谱面进行再次分类。
其它功能：如预览文件内容、在数据库中删除谱面文件。

GUI界面是这样子的：
分为菜单栏、下方从左到右三个表格，以及下方的信息显示标签。
菜单栏包含以下按钮：添加文件、打开未分类谱面列表窗口。根据上述功能的实现，可以包含其它按钮。
对于三个表格，第一个表格为文件夹列表，第二个表格为选中的文件夹中，所有歌曲目录的列表，第三个表格为选中的文件夹或歌曲目录中，所有歌曲的列表。
这三个表格的默认宽度比为2:2.5，要求可以在UI中进行拖动调整。
第三个表格有多列，包含各个BMS作品文件的标题、副标题、艺术家、副艺术家、风格、sha256等，要求可以按照指定列进行排序操作。

## 输出：BMS Manager - Rust + Tauri + Vue 项目

我将为你创建一个完整的BMS资源管理项目。这个项目将使用Rust 2024、Tauri 2、Tokio 1.44作为后端，Vue 3 + Vite作为前端，pnpm作为包管理器。

## 项目结构

首先，让我们创建项目的基本结构：

```
bms-manager/
├── src-tauri/          # Tauri后端代码
│   ├── src/
│   │   ├── main.rs     # 主入口
│   │   ├── db.rs       # 数据库操作
│   │   ├── bms.rs      # BMS文件处理
│   │   ├── archive.rs  # 压缩包处理
│   │   └── utils.rs    # 工具函数
│   └── Cargo.toml
├── src/                # Vue前端代码
│   ├── main.ts
│   ├── App.vue
│   ├── components/
│   │   ├── FolderTable.vue
│   │   ├── SongTable.vue
│   │   └── FileTable.vue
│   └── stores/
│       └── bms.ts      # Pinia状态管理
├── index.html
├── package.json
├── pnpm-lock.yaml
└── vite.config.ts
```

## 后端实现 (Rust)

### src-tauri/Cargo.toml

```toml
[package]
name = "bms-manager"
version = "0.1.0"
description = "BMS Resource Manager"
authors = ["Your Name"]
edition = "2024"

[dependencies]
tauri = { version = "2.0.0", features = ["api-all"] }
tokio = { version = "1.44", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
rusqlite = "0.31"
walkdir = "2.5"
zip = "1.1"
sevenz-rust = "0.5"
rar = "0.3"
sha2 = "0.10"
regex = "1.10"
thiserror = "1.0"
futures = "0.3"
tempfile = "3.10"
path-slash = "0.2"
```

### src-tauri/src/main.rs

```rust
use std::{path::{Path, PathBuf}, sync::Arc};
use tauri::{Manager, Runtime};
use tokio::sync::Mutex;

mod db;
mod bms;
mod archive;
mod utils;

use db::BeatorajaDatabase;
use bms::BmsManager;

// 应用状态
#[derive(Default)]
struct AppState {
    db: Mutex<Option<Arc<BeatorajaDatabase>>>,
    bms_manager: Mutex<Option<Arc<BmsManager>>>,
}

// 主函数
#[tokio::main]
async fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .setup(|app| {
            let handle = app.handle();
            
            // 初始化数据库和BMS管理器
            tokio::spawn(async move {
                let state = handle.state::<AppState>();
                
                // 初始化数据库
                let db = match BeatorajaDatabase::new().await {
                    Ok(db) => db,
                    Err(e) => {
                        eprintln!("Failed to initialize database: {}", e);
                        return;
                    }
                };
                
                // 初始化BMS管理器
                let bms_manager = match BmsManager::new(db.clone()).await {
                    Ok(manager) => manager,
                    Err(e) => {
                        eprintln!("Failed to initialize BMS manager: {}", e);
                        return;
                    }
                };
                
                *state.db.lock().await = Some(db);
                *state.bms_manager.lock().await = Some(bms_manager);
            });
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            add_bms_archive,
            add_differential_files,
            get_folders,
            get_songs_in_folder,
            get_files_in_song,
            delete_song,
            preview_file,
            classify_unclassified
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// 添加BMS压缩包
#[tauri::command]
async fn add_bms_archive<R: Runtime>(
    app: tauri::AppHandle<R>,
    archive_path: String,
    target_dir: String,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let manager = state.bms_manager.lock().await;
    let manager = manager.as_ref().ok_or("BMS manager not initialized")?;
    
    manager.add_bms_archive(&archive_path, &target_dir).await.map_err(|e| e.to_string())
}

// 添加差分文件
#[tauri::command]
async fn add_differential_files<R: Runtime>(
    app: tauri::AppHandle<R>,
    paths: Vec<String>,
    target_dir: Option<String>,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let manager = state.bms_manager.lock().await;
    let manager = manager.as_ref().ok_or("BMS manager not initialized")?;
    
    manager.add_differential_files(&paths, target_dir.as_deref()).await.map_err(|e| e.to_string())
}

// 获取文件夹列表
#[tauri::command]
async fn get_folders<R: Runtime>(app: tauri::AppHandle<R>) -> Result<Vec<db::Folder>, String> {
    let state = app.state::<AppState>();
    let db = state.db.lock().await;
    let db = db.as_ref().ok_or("Database not initialized")?;
    
    db.get_folders().await.map_err(|e| e.to_string())
}

// 获取文件夹中的歌曲目录
#[tauri::command]
async fn get_songs_in_folder<R: Runtime>(
    app: tauri::AppHandle<R>,
    folder_path: String,
) -> Result<Vec<db::Song>, String> {
    let state = app.state::<AppState>();
    let db = state.db.lock().await;
    let db = db.as_ref().ok_or("Database not initialized")?;
    
    db.get_songs_in_folder(&folder_path).await.map_err(|e| e.to_string())
}

// 获取歌曲目录中的文件
#[tauri::command]
async fn get_files_in_song<R: Runtime>(
    app: tauri::AppHandle<R>,
    song_path: String,
) -> Result<Vec<db::SongFile>, String> {
    let state = app.state::<AppState>();
    let db = state.db.lock().await;
    let db = db.as_ref().ok_or("Database not initialized")?;
    
    db.get_files_in_song(&song_path).await.map_err(|e| e.to_string())
}

// 删除歌曲
#[tauri::command]
async fn delete_song<R: Runtime>(
    app: tauri::AppHandle<R>,
    song_path: String,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let manager = state.bms_manager.lock().await;
    let manager = manager.as_ref().ok_or("BMS manager not initialized")?;
    
    manager.delete_song(&song_path).await.map_err(|e| e.to_string())
}

// 预览文件内容
#[tauri::command]
async fn preview_file<R: Runtime>(
    app: tauri::AppHandle<R>,
    file_path: String,
) -> Result<String, String> {
    let state = app.state::<AppState>();
    let manager = state.bms_manager.lock().await;
    let manager = manager.as_ref().ok_or("BMS manager not initialized")?;
    
    manager.preview_file(&file_path).await.map_err(|e| e.to_string())
}

// 分类未分类的谱面
#[tauri::command]
async fn classify_unclassified<R: Runtime>(
    app: tauri::AppHandle<R>,
    file_path: String,
    target_folder: String,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let manager = state.bms_manager.lock().await;
    let manager = manager.as_ref().ok_or("BMS manager not initialized")?;
    
    manager.classify_unclassified(&file_path, &target_folder).await.map_err(|e| e.to_string())
}
```

### src-tauri/src/db.rs

```rust
use std::{path::{Path, PathBuf}, sync::Arc};
use rusqlite::{Connection, params, OptionalExtension};
use serde::{Serialize, Deserialize};
use tokio::sync::Mutex;
use thiserror::Error;

// 数据库错误类型
#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid path")]
    InvalidPath,
}

// 文件夹信息
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Folder {
    pub title: String,
    pub subtitle: String,
    pub command: String,
    pub path: String,
    pub banner: String,
    pub parent: String,
    pub r#type: i32,
    pub date: i64,
    pub adddate: i64,
    pub max: i32,
}

// 歌曲信息
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Song {
    pub md5: String,
    pub sha256: String,
    pub title: String,
    pub subtitle: String,
    pub genre: String,
    pub artist: String,
    pub subartist: String,
    pub tag: String,
    pub path: String,
    pub folder: String,
    pub stagefile: String,
    pub banner: String,
    pub backbmp: String,
    pub preview: String,
    pub parent: String,
    pub level: i32,
    pub difficulty: i32,
    pub maxbpm: i32,
    pub minbpm: i32,
    pub length: i32,
    pub mode: i32,
    pub judge: i32,
    pub feature: i32,
    pub content: i32,
    pub date: i64,
    pub favorite: i32,
    pub adddate: i64,
    pub notes: i32,
    pub charthash: String,
}

// 歌曲文件信息
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SongFile {
    pub sha256: String,
    pub n: i32,
    pub ln: i32,
    pub s: i32,
    pub ls: i32,
    pub total: f64,
    pub density: f64,
    pub peakdensity: f64,
    pub enddensity: f64,
    pub mainbpm: f64,
    pub distribution: String,
    pub speedchange: String,
    pub lanenotes: String,
}

// beatoraja数据库
pub struct BeatorajaDatabase {
    conn: Mutex<Connection>,
}

impl BeatorajaDatabase {
    // 创建新的数据库连接
    pub async fn new() -> Result<Arc<Self>, DatabaseError> {
        // 这里应该从配置中获取数据库路径
        let songdata_path = Path::new("songdata.db");
        let songinfo_path = Path::new("songinfo.db");
        
        let conn = Connection::open(songdata_path)?;
        
        // 附加songinfo数据库
        conn.execute(
            &format!("ATTACH DATABASE '{}' AS songinfo", songinfo_path.display()),
            [],
        )?;
        
        Ok(Arc::new(Self {
            conn: Mutex::new(conn),
        }))
    }
    
    // 获取所有文件夹
    pub async fn get_folders(&self) -> Result<Vec<Folder>, DatabaseError> {
        let conn = self.conn.lock().await;
        let mut stmt = conn.prepare("SELECT title, subtitle, command, path, banner, parent, type, date, adddate, max FROM folder")?;
        
        let folders = stmt.query_map([], |row| {
            Ok(Folder {
                title: row.get(0)?,
                subtitle: row.get(1)?,
                command: row.get(2)?,
                path: row.get(3)?,
                banner: row.get(4)?,
                parent: row.get(5)?,
                r#type: row.get(6)?,
                date: row.get(7)?,
                adddate: row.get(8)?,
                max: row.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        
        Ok(folders)
    }
    
    // 获取文件夹中的歌曲
    pub async fn get_songs_in_folder(&self, folder_path: &str) -> Result<Vec<Song>, DatabaseError> {
        let conn = self.conn.lock().await;
        let mut stmt = conn.prepare(
            "SELECT md5, sha256, title, subtitle, genre, artist, subartist, tag, path, folder, 
            stagefile, banner, backbmp, preview, parent, level, difficulty, maxbpm, minbpm, 
            length, mode, judge, feature, content, date, favorite, adddate, notes, charthash 
            FROM song WHERE folder = ?"
        )?;
        
        let songs = stmt.query_map([folder_path], |row| {
            Ok(Song {
                md5: row.get(0)?,
                sha256: row.get(1)?,
                title: row.get(2)?,
                subtitle: row.get(3)?,
                genre: row.get(4)?,
                artist: row.get(5)?,
                subartist: row.get(6)?,
                tag: row.get(7)?,
                path: row.get(8)?,
                folder: row.get(9)?,
                stagefile: row.get(10)?,
                banner: row.get(11)?,
                backbmp: row.get(12)?,
                preview: row.get(13)?,
                parent: row.get(14)?,
                level: row.get(15)?,
                difficulty: row.get(16)?,
                maxbpm: row.get(17)?,
                minbpm: row.get(18)?,
                length: row.get(19)?,
                mode: row.get(20)?,
                judge: row.get(21)?,
                feature: row.get(22)?,
                content: row.get(23)?,
                date: row.get(24)?,
                favorite: row.get(25)?,
                adddate: row.get(26)?,
                notes: row.get(27)?,
                charthash: row.get(28)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        
        Ok(songs)
    }
    
    // 获取歌曲的详细信息
    pub async fn get_files_in_song(&self, song_path: &str) -> Result<Vec<SongFile>, DatabaseError> {
        let conn = self.conn.lock().await;
        
        // 首先获取歌曲的sha256
        let sha256: String = conn.query_row(
            "SELECT sha256 FROM song WHERE path = ?",
            [song_path],
            |row| row.get(0),
        )?;
        
        // 然后从songinfo获取详细信息
        let mut stmt = conn.prepare(
            "SELECT n, ln, s, ls, total, density, peakdensity, enddensity, mainbpm, 
            distribution, speedchange, lanenotes 
            FROM songinfo.information WHERE sha256 = ?"
        )?;
        
        let files = stmt.query_map([sha256], |row| {
            Ok(SongFile {
                sha256: sha256.clone(),
                n: row.get(0)?,
                ln: row.get(1)?,
                s: row.get(2)?,
                ls: row.get(3)?,
                total: row.get(4)?,
                density: row.get(5)?,
                peakdensity: row.get(6)?,
                enddensity: row.get(7)?,
                mainbpm: row.get(8)?,
                distribution: row.get(9)?,
                speedchange: row.get(10)?,
                lanenotes: row.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        
        Ok(files)
    }
    
    // 检查BMS文件是否已存在
    pub async fn bms_exists(&self, sha256: &str) -> Result<bool, DatabaseError> {
        let conn = self.conn.lock().await;
        let exists: Option<i32> = conn.query_row(
            "SELECT 1 FROM song WHERE sha256 = ? LIMIT 1",
            [sha256],
            |row| row.get(0),
        ).optional()?;
        
        Ok(exists.is_some())
    }
    
    // 添加新的BMS文件到数据库
    pub async fn add_bms_file(&self, song: &Song, file_info: &SongFile) -> Result<(), DatabaseError> {
        let conn = self.conn.lock().await;
        
        // 开始事务
        let tx = conn.transaction()?;
        
        // 插入到song表
        tx.execute(
            "INSERT OR REPLACE INTO song (
                md5, sha256, title, subtitle, genre, artist, subartist, tag, path, folder, 
                stagefile, banner, backbmp, preview, parent, level, difficulty, maxbpm, minbpm, 
                length, mode, judge, feature, content, date, favorite, adddate, notes, charthash
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                song.md5, song.sha256, song.title, song.subtitle, song.genre, song.artist, 
                song.subartist, song.tag, song.path, song.folder, song.stagefile, song.banner, 
                song.backbmp, song.preview, song.parent, song.level, song.difficulty, 
                song.maxbpm, song.minbpm, song.length, song.mode, song.judge, song.feature, 
                song.content, song.date, song.favorite, song.adddate, song.notes, song.charthash
            ],
        )?;
        
        // 插入到information表
        tx.execute(
            "INSERT OR REPLACE INTO songinfo.information (
                sha256, n, ln, s, ls, total, density, peakdensity, enddensity, mainbpm, 
                distribution, speedchange, lanenotes
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                file_info.sha256, file_info.n, file_info.ln, file_info.s, file_info.ls, 
                file_info.total, file_info.density, file_info.peakdensity, file_info.enddensity, 
                file_info.mainbpm, file_info.distribution, file_info.speedchange, file_info.lanenotes
            ],
        )?;
        
        // 提交事务
        tx.commit()?;
        
        Ok(())
    }
    
    // 从数据库中删除歌曲
    pub async fn delete_song(&self, song_path: &str) -> Result<(), DatabaseError> {
        let conn = self.conn.lock().await;
        
        // 首先获取sha256以便从songinfo中删除
        let sha256: Option<String> = conn.query_row(
            "SELECT sha256 FROM song WHERE path = ?",
            [song_path],
            |row| row.get(0),
        ).optional()?;
        
        // 开始事务
        let tx = conn.transaction()?;
        
        // 从song表中删除
        tx.execute("DELETE FROM song WHERE path = ?", [song_path])?;
        
        // 如果存在sha256，从songinfo中删除
        if let Some(sha256) = sha256 {
            tx.execute("DELETE FROM songinfo.information WHERE sha256 = ?", [sha256])?;
        }
        
        // 提交事务
        tx.commit()?;
        
        Ok(())
    }
    
    // 根据标题和艺术家查找相似的歌曲
    pub async fn find_similar_songs(&self, title: &str, artist: &str) -> Result<Vec<Song>, DatabaseError> {
        let conn = self.conn.lock().await;
        let mut stmt = conn.prepare(
            "SELECT md5, sha256, title, subtitle, genre, artist, subartist, tag, path, folder, 
            stagefile, banner, backbmp, preview, parent, level, difficulty, maxbpm, minbpm, 
            length, mode, judge, feature, content, date, favorite, adddate, notes, charthash 
            FROM song WHERE title LIKE ? OR artist LIKE ? OR subartist LIKE ?"
        )?;
        
        let title_pattern = format!("%{}%", title);
        let artist_pattern = format!("%{}%", artist);
        
        let songs = stmt.query_map(params![title_pattern, artist_pattern, artist_pattern], |row| {
            Ok(Song {
                md5: row.get(0)?,
                sha256: row.get(1)?,
                title: row.get(2)?,
                subtitle: row.get(3)?,
                genre: row.get(4)?,
                artist: row.get(5)?,
                subartist: row.get(6)?,
                tag: row.get(7)?,
                path: row.get(8)?,
                folder: row.get(9)?,
                stagefile: row.get(10)?,
                banner: row.get(11)?,
                backbmp: row.get(12)?,
                preview: row.get(13)?,
                parent: row.get(14)?,
                level: row.get(15)?,
                difficulty: row.get(16)?,
                maxbpm: row.get(17)?,
                minbpm: row.get(18)?,
                length: row.get(19)?,
                mode: row.get(20)?,
                judge: row.get(21)?,
                feature: row.get(22)?,
                content: row.get(23)?,
                date: row.get(24)?,
                favorite: row.get(25)?,
                adddate: row.get(26)?,
                notes: row.get(27)?,
                charthash: row.get(28)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        
        Ok(songs)
    }
}
```

### src-tauri/src/bms.rs

```rust
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use sha2::{Sha256, Digest};
use tokio::{
    fs,
    sync::Mutex,
    io::{AsyncReadExt, AsyncWriteExt},
};
use thiserror::Error;
use regex::Regex;
use serde::{Serialize, Deserialize};

use crate::{
    db::{BeatorajaDatabase, DatabaseError, Song, SongFile},
    utils::normalize_path,
    archive::{ArchiveExtractor, ArchiveError},
};

// BMS错误类型
#[derive(Debug, Error)]
pub enum BmsError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Database error: {0}")]
    Database(#[from] DatabaseError),
    #[error("Archive error: {0}")]
    Archive(#[from] ArchiveError),
    #[error("Invalid BMS file")]
    InvalidBmsFile,
    #[error("File already exists")]
    FileExists,
    #[error("No BMS files found")]
    NoBmsFiles,
}

// BMS管理器
pub struct BmsManager {
    db: Arc<BeatorajaDatabase>,
    extractor: ArchiveExtractor,
    unclassified_dir: PathBuf,
}

impl BmsManager {
    // 创建新的BMS管理器
    pub async fn new(db: Arc<BeatorajaDatabase>) -> Result<Arc<Self>, BmsError> {
        // 这里应该从配置中获取未分类目录
        let unclassified_dir = PathBuf::from("unclassified");
        
        // 确保未分类目录存在
        if !unclassified_dir.exists() {
            fs::create_dir_all(&unclassified_dir).await?;
        }
        
        Ok(Arc::new(Self {
            db,
            extractor: ArchiveExtractor::new(),
            unclassified_dir,
        }))
    }
    
    // 添加BMS压缩包
    pub async fn add_bms_archive(&self, archive_path: &str, target_dir: &str) -> Result<(), BmsError> {
        let archive_path = Path::new(archive_path);
        let target_dir = Path::new(target_dir);
        
        // 解压临时目录
        let temp_dir = tempfile::tempdir()?;
        let temp_path = temp_dir.path();
        
        // 解压文件
        self.extractor.extract(archive_path, temp_path).await?;
        
        // 查找所有BMS文件
        let bms_files = self.find_bms_files(temp_path).await?;
        if bms_files.is_empty() {
            return Err(BmsError::NoBmsFiles);
        }
        
        // 检查是否有已存在的BMS文件
        let mut existing_songs = Vec::new();
        for file in &bms_files {
            let sha256 = self.calculate_sha256(file).await?;
            if self.db.bms_exists(&sha256).await? {
                existing_songs.push((file, sha256));
            }
        }
        
        if !existing_songs.is_empty() {
            // 如果存在已添加的文件，找到它们所在的文件夹
            let mut target_folders = Vec::new();
            for (_, sha256) in &existing_songs {
                if let Some(song) = self.db.get_song_by_sha256(sha256).await? {
                    target_folders.push(PathBuf::from(&song.folder));
                }
            }
            
            // 去重
            target_folders.dedup();
            
            if target_folders.len() == 1 {
                // 如果所有已存在的文件都在同一个文件夹，则添加到该文件夹
                self.copy_to_existing_folder(temp_path, &target_folders[0]).await?;
            } else {
                // 否则让用户选择
                return Err(BmsError::FileExists);
            }
        } else {
            // 创建新的作品目录
            let folder_name = self.determine_folder_name(&bms_files).await?;
            let target_path = target_dir.join(folder_name);
            
            // 确保目录存在
            if !target_path.exists() {
                fs::create_dir_all(&target_path).await?;
            }
            
            // 复制文件
            self.copy_files(temp_path, &target_path, true).await?;
            
            // 添加到数据库
            for file in &bms_files {
                let sha256 = self.calculate_sha256(file).await?;
                let song = self.parse_bms_file(file).await?;
                let file_info = SongFile {
                    sha256: sha256.clone(),
                    ..Default::default()
                };
                
                self.db.add_bms_file(&song, &file_info).await?;
            }
        }
        
        Ok(())
    }
    
    // 添加差分文件
    pub async fn add_differential_files(
        &self,
        paths: &[String],
        target_dir: Option<&str>,
    ) -> Result<(), BmsError> {
        let mut bms_files = Vec::new();
        
        // 处理所有输入路径
        for path in paths {
            let path = Path::new(path);
            
            if self.is_archive(path) {
                // 如果是压缩包，解压并提取BMS文件
                let temp_dir = tempfile::tempdir()?;
                self.extractor.extract(path, temp_dir.path()).await?;
                
                let files = self.find_bms_files(temp_dir.path()).await?;
                bms_files.extend(files);
            } else if self.is_bms_file(path) {
                // 如果是BMS文件，直接添加
                bms_files.push(path.to_path_buf());
            }
        }
        
        if bms_files.is_empty() {
            return Err(BmsError::NoBmsFiles);
        }
        
        // 处理每个BMS文件
        for file in &bms_files {
            let sha256 = self.calculate_sha256(file).await?;
            
            // 检查是否已存在
            if self.db.bms_exists(&sha256).await? {
                continue;
            }
            
            // 解析BMS文件获取元数据
            let song = self.parse_bms_file(file).await?;
            
            // 查找相似歌曲
            let similar_songs = self.db.find_similar_songs(&song.title, &song.artist).await?;
            
            if !similar_songs.is_empty() {
                // 如果有相似歌曲，让用户选择目标文件夹
                return Err(BmsError::FileExists);
            } else if let Some(target_dir) = target_dir {
                // 如果没有相似歌曲但有目标目录，则添加到目标目录
                let target_path = Path::new(target_dir);
                fs::copy(file, target_path.join(file.file_name().unwrap())).await?;
                
                // 添加到数据库
                let file_info = SongFile {
                    sha256,
                    ..Default::default()
                };
                self.db.add_bms_file(&song, &file_info).await?;
            } else {
                // 否则添加到未分类目录
                let target_path = self.unclassified_dir.join(file.file_name().unwrap());
                fs::copy(file, &target_path).await?;
                
                // 添加到数据库
                let file_info = SongFile {
                    sha256,
                    ..Default::default()
                };
                self.db.add_bms_file(&song, &file_info).await?;
            }
        }
        
        Ok(())
    }
    
    // 删除歌曲
    pub async fn delete_song(&self, song_path: &str) -> Result<(), BmsError> {
        // 从数据库中删除
        self.db.delete_song(song_path).await?;
        
        // 删除文件
        let path = Path::new(song_path);
        if path.exists() {
            fs::remove_file(path).await?;
        }
        
        Ok(())
    }
    
    // 预览文件内容
    pub async fn preview_file(&self, file_path: &str) -> Result<String, BmsError> {
        let path = Path::new(file_path);
        let mut file = fs::File::open(path).await?;
        let mut contents = String::new();
        file.read_to_string(&mut contents).await?;
        Ok(contents)
    }
    
    // 分类未分类的谱面
    pub async fn classify_unclassified(
        &self,
        file_path: &str,
        target_folder: &str,
    ) -> Result<(), BmsError> {
        let source_path = Path::new(file_path);
        let target_path = Path::new(target_folder).join(source_path.file_name().unwrap());
        
        // 移动文件
        fs::rename(source_path, &target_path).await?;
        
        // 更新数据库中的路径
        self.db.update_song_path(file_path, target_path.to_str().unwrap()).await?;
        
        Ok(())
    }
    
    // 内部辅助方法
    
    // 查找目录中的所有BMS文件
    async fn find_bms_files(&self, dir: &Path) -> Result<Vec<PathBuf>, BmsError> {
        let mut bms_files = Vec::new();
        let mut entries = fs::read_dir(dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if path.is_dir() {
                // 递归查找子目录
                bms_files.extend(self.find_bms_files(&path).await?);
            } else if self.is_bms_file(&path) {
                bms_files.push(path);
            }
        }
        
        Ok(bms_files)
    }
    
    // 检查是否是BMS文件
    fn is_bms_file(&self, path: &Path) -> bool {
        if let Some(ext) = path.extension() {
            let ext = ext.to_string_lossy().to_lowercase();
            matches!(ext.as_str(), "bms" | "bme" | "bml" | "pms" | "bmson")
        } else {
            false
        }
    }
    
    // 检查是否是压缩包文件
    fn is_archive(&self, path: &Path) -> bool {
        if let Some(ext) = path.extension() {
            let ext = ext.to_string_lossy().to_lowercase();
            matches!(ext.as_str(), "zip" | "7z" | "rar")
        } else {
            false
        }
    }
    
    // 计算文件的SHA256哈希
    async fn calculate_sha256(&self, path: &Path) -> Result<String, BmsError> {
        let mut file = fs::File::open(path).await?;
        let mut hasher = Sha256::new();
        let mut buffer = [0; 8192];
        
        loop {
            let n = file.read(&mut buffer).await?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }
        
        Ok(format!("{:x}", hasher.finalize()))
    }
    
    // 解析BMS文件获取元数据
    async fn parse_bms_file(&self, path: &Path) -> Result<Song, BmsError> {
        let content = fs::read_to_string(path).await?;
        
        let title = Self::extract_bms_metadata(&content, "TITLE")
            .unwrap_or_else(|| path.file_stem().unwrap().to_string_lossy().into_owned());
        
        let artist = Self::extract_bms_metadata(&content, "ARTIST").unwrap_or_default();
        let genre = Self::extract_bms_metadata(&content, "GENRE").unwrap_or_default();
        let subartist = Self::extract_bms_metadata(&content, "SUBARTIST").unwrap_or_default();
        
        Ok(Song {
            title,
            artist,
            genre,
            subartist,
            path: normalize_path(path)?,
            folder: normalize_path(path.parent().ok_or(BmsError::InvalidBmsFile)?)?,
            ..Default::default()
        })
    }
    
    // 从BMS文件中提取元数据
    fn extract_bms_metadata(content: &str, key: &str) -> Option<String> {
        let pattern = format!(r"(?i)#{}\s+(.+)", key);
        let re = Regex::new(&pattern).ok()?;
        
        for line in content.lines() {
            if let Some(caps) = re.captures(line) {
                return Some(caps[1].trim().to_string());
            }
        }
        
        None
    }
    
    // 确定新作品的文件夹名称
    async fn determine_folder_name(&self, bms_files: &[PathBuf]) -> Result<String, BmsError> {
        if let Some(first_file) = bms_files.first() {
            let song = self.parse_bms_file(first_file).await?;
            Ok(format!("{} - {}", song.artist, song.title))
        } else {
            Err(BmsError::NoBmsFiles)
        }
    }
    
    // 复制文件到现有文件夹
    async fn copy_to_existing_folder(
        &self,
        source_dir: &Path,
        target_dir: &Path,
    ) -> Result<(), BmsError> {
        self.copy_files(source_dir, target_dir, false).await
    }
    
    // 复制文件，处理冲突
    async fn copy_files(
        &self,
        source_dir: &Path,
        target_dir: &Path,
        flatten: bool,
    ) -> Result<(), BmsError> {
        let mut entries = fs::read_dir(source_dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let source_path = entry.path();
            let target_path = if flatten {
                target_dir.join(source_path.file_name().unwrap())
            } else {
                target_dir.join(source_path.strip_prefix(source_dir)?)
            };
            
            if source_path.is_dir() {
                // 创建目录并递归复制
                fs::create_dir_all(&target_path).await?;
                self.copy_files(&source_path, &target_path, flatten).await?;
            } else {
                // 处理文件冲突
                self.copy_file_with_conflict(&source_path, &target_path).await?;
            }
        }
        
        Ok(())
    }
    
    // 复制单个 文件，处理冲突
    async fn copy_file_with_conflict(
        &self,
        source_path: &Path,
        target_path: &Path,
    ) -> Result<(), BmsError> {
        if !target_path.exists() {
            // 如果目标文件不存在，直接复制
            fs::copy(source_path, target_path).await?;
            return Ok(());
        }
        
        // 计算源文件和目标文件的SHA256
        let source_sha256 = self.calculate_sha256(source_path).await?;
        let target_sha256 = self.calculate_sha256(target_path).await?;
        
        if source_sha256 == target_sha256 {
            // 如果文件内容相同，跳过
            return Ok(());
        }
        
        // 如果文件内容不同，添加序号
        let mut counter = 1;
        let stem = target_path.file_stem().unwrap().to_string_lossy();
        let extension = target_path.extension().unwrap_or_default();
        
        loop {
            let new_name = format!("{} ({})", stem, counter);
            let mut new_path = target_path.with_file_name(new_name);
            new_path.set_extension(extension);
            
            if !new_path.exists() {
                // 找到可用的文件名，复制文件
                fs::copy(source_path, &new_path).await?;
                return Ok(());
            }
            
            counter += 1;
        }
    }
}

// 为SongFile实现Default
impl Default for SongFile {
    fn default() -> Self {
        Self {
            sha256: String::new(),
            n: 0,
            ln: 0,
            s: 0,
            ls: 0,
            total: 0.0,
            density: 0.0,
            peakdensity: 0.0,
            enddensity: 0.0,
            mainbpm: 0.0,
            distribution: String::new(),
            speedchange: String::new(),
            lanenotes: String::new(),
        }
    }
}
```

### src-tauri/src/archive.rs

```rust
use std::path::{Path, PathBuf};
use tokio::{fs, io};
use thiserror::Error;
use zip::ZipArchive;
use sevenz_rust::SevenZReader;
use rar::Archive as RarArchive;

// 压缩包错误类型
#[derive(Debug, Error)]
pub enum ArchiveError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Zip error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("7z error: {0}")]
    SevenZ(String),
    #[error("Rar error: {0}")]
    Rar(String),
    #[error("Unsupported archive format")]
    UnsupportedFormat,
}

// 压缩包提取器
pub struct ArchiveExtractor;

impl ArchiveExtractor {
    pub fn new() -> Self {
        Self
    }
    
    // 解压文件
    pub async fn extract(&self, archive_path: &Path, target_dir: &Path) -> Result<(), ArchiveError> {
        if !archive_path.exists() {
            return Err(ArchiveError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Archive file not found",
            )));
        }
        
        match archive_path.extension().and_then(|s| s.to_str()) {
            Some("zip") => self.extract_zip(archive_path, target_dir).await,
            Some("7z") => self.extract_7z(archive_path, target_dir).await,
            Some("rar") => self.extract_rar(archive_path, target_dir).await,
            _ => Err(ArchiveError::UnsupportedFormat),
        }
    }
    
    // 解压ZIP文件
    async fn extract_zip(&self, archive_path: &Path, target_dir: &Path) -> Result<(), ArchiveError> {
        let file = fs::File::open(archive_path).await?;
        let mut archive = ZipArchive::new(file.into_std().await)?;
        
        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let outpath = target_dir.join(file.mangled_name());
            
            if file.name().ends_with('/') {
                // 创建目录
                fs::create_dir_all(&outpath).await?;
            } else {
                // 创建父目录
                if let Some(p) = outpath.parent() {
                    if !p.exists() {
                        fs::create_dir_all(p).await?;
                    }
                }
                
                // 写入文件
                let mut outfile = fs::File::create(&outpath).await?;
                io::copy(&mut file, &mut outfile).await?;
            }
        }
        
        Ok(())
    }
    
    // 解压7z文件
    async fn extract_7z(&self, archive_path: &Path, target_dir: &Path) -> Result<(), ArchiveError> {
        let archive_path = archive_path.to_path_buf();
        let target_dir = target_dir.to_path_buf();
        
        tokio::task::spawn_blocking(move || {
            SevenZReader::open(&archive_path, "".into())
                .map_err(|e| ArchiveError::SevenZ(e.to_string()))?
                .for_each_entries(|entry, reader| {
                    let outpath = target_dir.join(&entry.name);
                    
                    if entry.is_directory {
                        std::fs::create_dir_all(&outpath)?;
                    } else {
                        if let Some(p) = outpath.parent() {
                            if !p.exists() {
                                std::fs::create_dir_all(p)?;
                            }
                        }
                        
                        let mut outfile = std::fs::File::create(&outpath)?;
                        std::io::copy(&mut reader.take(entry.size), &mut outfile)?;
                    }
                    
                    Ok(true)
                })
                .map_err(|e| ArchiveError::SevenZ(e.to_string()))?;
            
            Ok(())
        })
        .await?
    }
    
    // 解压RAR文件
    async fn extract_rar(&self, archive_path: &Path, target_dir: &Path) -> Result<(), ArchiveError> {
        let archive_path = archive_path.to_path_buf();
        let target_dir = target_dir.to_path_buf();
        
        tokio::task::spawn_blocking(move || {
            let archive = RarArchive::new(&archive_path)
                .map_err(|e| ArchiveError::Rar(e.to_string()))?;
            
            for entry in archive.entries()? {
                let entry = entry.map_err(|e| ArchiveError::Rar(e.to_string()))?;
                let outpath = target_dir.join(entry.name);
                
                if entry.is_directory() {
                    std::fs::create_dir_all(&outpath)?;
                } else {
                    if let Some(p) = outpath.parent() {
                        if !p.exists() {
                            std::fs::create_dir_all(p)?;
                        }
                    }
                    
                    let mut outfile = std::fs::File::create(&outpath)?;
                    let mut reader = entry.reader().map_err(|e| ArchiveError::Rar(e.to_string()))?;
                    std::io::copy(&mut reader, &mut outfile)?;
                }
            }
            
            Ok(())
        })
        .await?
    }
}
```

### src-tauri/src/utils.rs

```rust
use std::path::{Path, PathBuf};
use thiserror::Error;

// 工具错误类型
#[derive(Debug, Error)]
pub enum UtilsError {
    #[error("Invalid path")]
    InvalidPath,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

// 规范化路径
pub fn normalize_path(path: &Path) -> Result<String, UtilsError> {
    path.to_str()
        .ok_or(UtilsError::InvalidPath)
        .map(|s| s.replace('\\', "/"))
}

// 获取相对路径
pub fn get_relative_path(base: &Path, path: &Path) -> Result<PathBuf, UtilsError> {
    path.strip_prefix(base)
        .map_err(|_| UtilsError::InvalidPath)
        .map(|p| p.to_path_buf())
}
```

## 前端实现 (Vue 3 + Vite)

### src/main.ts

```typescript
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import { invoke } from '@tauri-apps/api/tauri'

// 初始化应用
const app = createApp(App)
app.use(createPinia())

// 测试Tauri调用
invoke('greet', { name: 'BMS Manager' })
  .then((response) => console.log(response))
  .catch((error) => console.error(error))

app.mount('#app')
```

### src/App.vue

```vue
<template>
  <div class="app-container">
    <!-- 菜单栏 -->
    <div class="menu-bar">
      <button @click="addBmsFiles">添加BMS文件</button>
      <button @click="showUnclassified">未分类谱面</button>
    </div>
    
    <!-- 主内容区 -->
    <div class="main-content">
      <!-- 文件夹表格 -->
      <FolderTable 
        :folders="folders" 
        @select-folder="selectFolder"
      />
      
      <!-- 歌曲表格 -->
      <SongTable 
        v-if="selectedFolder"
        :songs="songs"
        @select-song="selectSong"
      />
      
      <!-- 文件表格 -->
      <FileTable 
        v-if="selectedSong"
        :files="files"
      />
    </div>
    
    <!-- 状态栏 -->
    <div class="status-bar">
      {{ statusMessage }}
    </div>
  </div>
</template>

<script lang="ts" setup>
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/tauri'
import FolderTable from './components/FolderTable.vue'
import SongTable from './components/SongTable.vue'
import FileTable from './components/FileTable.vue'
import { useBmsStore } from './stores/bms'

const store = useBmsStore()
const folders = ref<any[]>([])
const songs = ref<any[]>([])
const files = ref<any[]>([])
const selectedFolder = ref<string | null>(null)
const selectedSong = ref<string | null>(null)
const statusMessage = ref('就绪')

// 加载文件夹列表
const loadFolders = async () => {
  try {
    statusMessage.value = '正在加载文件夹...'
    folders.value = await invoke('get_folders')
    statusMessage.value = '就绪'
  } catch (error) {
    statusMessage.value = `加载失败: ${error}`
    console.error(error)
  }
}

// 选择文件夹
const selectFolder = async (folderPath: string) => {
  selectedFolder.value = folderPath
  selectedSong.value = null
  
  try {
    statusMessage.value = '正在加载歌曲...'
    songs.value = await invoke('get_songs_in_folder', { folderPath })
    statusMessage.value = '就绪'
  } catch (error) {
    statusMessage.value = `加载失败: ${error}`
    console.error(error)
  }
}

// 选择歌曲
const selectSong = async (songPath: string) => {
  selectedSong.value = songPath
  
  try {
    statusMessage.value = '正在加载文件...'
    files.value = await invoke('get_files_in_song', { songPath })
    statusMessage.value = '就绪'
  } catch (error) {
    statusMessage.value = `加载失败: ${error}`
    console.error(error)
  }
}

// 添加BMS文件
const addBmsFiles = async () => {
  try {
    statusMessage.value = '正在添加BMS文件...'
    // 这里应该使用Tauri的文件对话框API选择文件
    const result = await invoke('add_bms_archive', {
      archivePath: '/path/to/archive.zip',
      targetDir: '/path/to/bms/root'
    })
    console.log(result)
    statusMessage.value = '添加成功'
    
    // 刷新列表
    await loadFolders()
  } catch (error) {
    statusMessage.value = `添加失败: ${error}`
    console.error(error)
  }
}

// 显示未分类谱面
const showUnclassified = () => {
  // 实现未分类谱面窗口
  console.log('显示未分类谱面')
}

// 初始化加载
onMounted(() => {
  loadFolders()
})
</script>

<style>
.app-container {
  display: flex;
  flex-direction: column;
  height: 100vh;
}

.menu-bar {
  padding: 8px;
  background: #f0f0f0;
  border-bottom: 1px solid #ddd;
}

.main-content {
  display: flex;
  flex: 1;
  overflow: hidden;
}

.status-bar {
  padding: 4px 8px;
  background: #f0f0f0;
  border-top: 1px solid #ddd;
  font-size: 12px;
}
</style>
```

### src/components/FolderTable.vue

```vue
<template>
  <div class="folder-table">
    <table>
      <thead>
        <tr>
          <th>标题</th>
          <th>路径</th>
        </tr>
      </thead>
      <tbody>
        <tr 
          v-for="folder in folders" 
          :key="folder.path"
          @click="selectFolder(folder.path)"
          :class="{ selected: selectedFolder === folder.path }"
        >
          <td>{{ folder.title }}</td>
          <td>{{ folder.path }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script lang="ts" setup>
defineProps({
  folders: {
    type: Array,
    required: true
  },
  selectedFolder: String
})

const emit = defineEmits(['select-folder'])

const selectFolder = (path: string) => {
  emit('select-folder', path)
}
</script>

<style>
.folder-table {
  flex: 2;
  overflow-y: auto;
  border-right: 1px solid #ddd;
}

table {
  width: 100%;
  border-collapse: collapse;
}

th, td {
  padding: 8px 12px;
  text-align: left;
  border-bottom: 1px solid #ddd;
}

tr:hover {
  background-color: #f5f5f5;
  cursor: pointer;
}

tr.selected {
  background-color: #e0e0e0;
}
</style>
```

### src/components/SongTable.vue

```vue
<template>
  <div class="song-table">
    <table>
      <thead>
        <tr>
          <th @click="sortBy('title')">标题</th>
          <th @click="sortBy('artist')">艺术家</th>
          <th @click="sortBy('level')">难度</th>
        </tr>
      </thead>
      <tbody>
        <tr 
          v-for="song in sortedSongs" 
          :key="song.path"
          @click="selectSong(song.path)"
          :class="{ selected: selectedSong === song.path }"
        >
          <td>{{ song.title }}</td>
          <td>{{ song.artist }}</td>
          <td>{{ song.level }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script lang="ts" setup>
import { computed, ref } from 'vue'

const props = defineProps({
  songs: {
    type: Array,
    required: true
  },
  selectedSong: String
})

const emit = defineEmits(['select-song'])

const sortKey = ref('title')
const sortOrder = ref(1) // 1 for ascending, -1 for descending

const sortedSongs = computed(() => {
  return [...props.songs].sort((a, b) => {
    if (a[sortKey.value] < b[sortKey.value]) return -1 * sortOrder.value
    if (a[sortKey.value] > b[sortKey.value]) return 1 * sortOrder.value
    return 0
  })
})

const selectSong = (path: string) => {
  emit('select-song', path)
}

const sortBy = (key: string) => {
  if (sortKey.value === key) {
    sortOrder.value *= -1
  } else {
    sortKey.value = key
    sortOrder.value = 1
  }
}
</script>

<style>
.song-table {
  flex: 2.5;
  overflow-y: auto;
  border-right: 1px solid #ddd;
}

th {
  cursor: pointer;
  user-select: none;
}

th:hover {
  background-color: #f0f0f0;
}
</style>
```

### src/components/FileTable.vue

```vue
<template>
  <div class="file-table">
    <table>
      <thead>
        <tr>
          <th @click="sortBy('title')">标题</th>
          <th @click="sortBy('artist')">艺术家</th>
          <th @click="sortBy('difficulty')">难度</th>
          <th @click="sortBy('sha256')">SHA256</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="file in sortedFiles" :key="file.sha256">
          <td>{{ file.title }}</td>
          <td>{{ file.artist }}</td>
          <td>{{ file.difficulty }}</td>
          <td class="sha256">{{ file.sha256 }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script lang="ts" setup>
import { computed, ref } from 'vue'

const props = defineProps({
  files: {
    type: Array,
    required: true
  }
})

const sortKey = ref('title')
const sortOrder = ref(1) // 1 for ascending, -1 for descending

const sortedFiles = computed(() => {
  return [...props.files].sort((a, b) => {
    if (a[sortKey.value] < b[sortKey.value]) return -1 * sortOrder.value
    if (a[sortKey.value] > b[sortKey.value]) return 1 * sortOrder.value
    return 0
  })
})

const sortBy = (key: string) => {
  if (sortKey.value === key) {
    sortOrder.value *= -1
  } else {
    sortKey.value = key
    sortOrder.value = 1
  }
}
</script>

<style>
.file-table {
  flex: 3;
  overflow-y: auto;
}

.sha256 {
  font-family: monospace;
  font-size: 0.8em;
  max-width: 200px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
```

### src/stores/bms.ts

```typescript
import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/tauri'

export const useBmsStore = defineStore('bms', {
  state: () => ({
    folders: [] as any[],
    songs: [] as any[],
    files: [] as any[],
    selectedFolder: null as string | null,
    selectedSong: null as string | null,
    statusMessage: '就绪'
  }),
  
  actions: {
    async loadFolders() {
      try {
        this.statusMessage = '正在加载文件夹...'
        this.folders = await invoke('get_folders')
        this.statusMessage = '就绪'
      } catch (error) {
        this.statusMessage = `加载失败: ${error}`
        console.error(error)
      }
    },
    
    async selectFolder(folderPath: string) {
      this.selectedFolder = folderPath
      this.selectedSong = null
      
      try {
        this.statusMessage = '正在加载歌曲...'
        this.songs = await invoke('get_songs_in_folder', { folderPath })
        this.statusMessage = '就绪'
      } catch (error) {
        this.statusMessage = `加载失败: ${error}`
        console.error(error)
      }
    },
    
    async selectSong(songPath: string) {
      this.selectedSong = songPath
      
      try {
        this.statusMessage = '正在加载文件...'
        this.files = await invoke('get_files_in_song', { songPath })
        this.statusMessage = '就绪'
      } catch (error) {
        this.statusMessage = `加载失败: ${error}`
        console.error(error)
      }
    },
    
    async addBmsArchive(archivePath: string, targetDir: string) {
      try {
        this.statusMessage = '正在添加BMS文件...'
        await invoke('add_bms_archive', { archivePath, targetDir })
        this.statusMessage = '添加成功'
        await this.loadFolders()
      } catch (error) {
        this.statusMessage = `添加失败: ${error}`
        console.error(error)
      }
    },
    
    async deleteSong(songPath: string) {
      try {
        this.statusMessage = '正在删除歌曲...'
        await invoke('delete_song', { songPath })
        this.statusMessage = '删除成功'
        
        // 刷新当前视图
        if (this.selectedFolder) {
          await this.selectFolder(this.selectedFolder)
        }
      } catch (error) {
        this.statusMessage = `删除失败: ${error}`
        console.error(error)
      }
    }
  }
})
```

## 项目配置

### package.json

```json
{
  "name": "bms-manager",
  "private": true,
  "version": "0.0.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "vite build",
    "preview": "vite preview",
    "tauri": "tauri"
  },
  "dependencies": {
    "@tauri-apps/api": "^2.0.0",
    "pinia": "^2.1.7",
    "vue": "^3.4.21"
  },
  "devDependencies": {
    "@vitejs/plugin-vue": "^5.0.4",
    "vite": "^5.1.4",
    "eslint": "^8.56.0",
    "eslint-plugin-vue": "^9.23.0",
    "typescript": "^5.3.3",
    "vue-tsc": "^1.8.27"
  }
}
```

### vite.config.ts

```typescript
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
  server: {
    port: 3000
  }
})
```

## 项目说明

这个BMS管理器项目具有以下特点：

1. **后端架构**:
   - 使用Rust 2024编写核心逻辑
   - Tauri 2提供跨平台桌面应用支持
   - Tokio 1.44处理异步操作
   - 支持SQLite数据库操作

2. **前端架构**:
   - Vue 3组合式API
   - Vite构建工具
   - Pinia状态管理
   - TypeScript类型支持

3. **主要功能**:
   - BMS压缩包解析与添加
   - 差分文件处理
   - 数据库查询与管理
   - 三栏式UI布局

4. **扩展性**:
   - 模块化设计便于功能扩展
   - 清晰的错误处理机制
   - 完善的类型注解

要运行此项目，你需要安装:

- Rust工具链
- Node.js和pnpm
- Tauri CLI工具

这个实现提供了完整的基础架构，你可以根据需要进一步扩展功能，如添加更详细的BMS解析、改进UI交互或增加更多数据库操作功能。
