//! 学伴 StudyMate —— 初中生学习辅助桌面应用
//!
//! 功能：错题本、间隔记忆复习、学习计划打卡（含番茄钟）、学科速查、AI 讲解答疑。
//! 全部数据保存在本机（SQLite），不上传任何服务器。

pub mod ai;
pub mod commands;
pub mod config;
pub mod db;
pub mod error;
pub mod models;
pub mod seed;
pub mod srs;

use std::path::PathBuf;

use tauri::Manager;

/// 全局应用状态
pub struct AppState {
    pub db: db::Database,
    pub config_dir: PathBuf,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .try_init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            // 面板
            commands::get_dashboard,
            // 错题本
            commands::add_mistake,
            commands::list_mistakes,
            commands::update_mistake,
            commands::practice_mistake,
            commands::delete_mistake,
            commands::mistake_to_card,
            // 复习卡片
            commands::due_cards,
            commands::review_card,
            commands::add_card,
            commands::list_cards,
            commands::toggle_card_suspend,
            commands::delete_card,
            commands::card_stats,
            commands::reseed_builtin,
            // 任务与专注
            commands::add_task,
            commands::list_tasks,
            commands::list_open_tasks,
            commands::toggle_task,
            commands::delete_task,
            commands::inc_pomodoro,
            commands::add_focus_session,
            // AI
            commands::get_ai_config,
            commands::set_ai_config,
            commands::ai_chat,
            commands::test_ai_connection,
            // 备份
            commands::export_data,
            commands::import_data,
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            let data_dir: PathBuf = handle
                .path()
                .app_data_dir()
                .map_err(|e| -> Box<dyn std::error::Error> {
                    format!("无法定位数据目录: {e}").into()
                })?;
            std::fs::create_dir_all(&data_dir)?;

            let config_dir: PathBuf = handle
                .path()
                .app_config_dir()
                .map_err(|e| -> Box<dyn std::error::Error> {
                    format!("无法定位配置目录: {e}").into()
                })?;
            std::fs::create_dir_all(&config_dir)?;

            let database = db::Database::open(&data_dir.join("studymate.db"))
                .map_err(|e| -> Box<dyn std::error::Error> { format!("数据库打开失败: {e}").into() })?;

            let seeded = seed::ensure_seeded(&database).map_err(|e| -> Box<dyn std::error::Error> {
                format!("内置内容初始化失败: {e}").into()
            })?;
            tracing::info!("学伴启动：内置内容就绪（新增 {seeded} 张卡片）");

            app.manage(AppState {
                db: database,
                config_dir,
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("运行学伴时发生错误");
}
