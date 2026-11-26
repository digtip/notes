//! Tauri 命令层：前端 invoke 的全部入口
//!
//! 约定：命令参数在前端侧一律使用 camelCase（Tauri 默认转换）。

use std::path::PathBuf;

use tauri::State;

use crate::config;
use crate::error::Error;
use crate::models::{AiConfigInfo, Card, CardInput, CardStats, DashboardData, Mistake, MistakeInput, Task};
use crate::{ai, AppState};

type CmdResult<T> = Result<T, String>;

fn err_str(e: Error) -> String {
    e.to_string()
}

// ---------------- 面板 ----------------

#[tauri::command]
pub fn get_dashboard(state: State<'_, AppState>) -> CmdResult<DashboardData> {
    state.db.dashboard().map_err(err_str)
}

// ---------------- 错题本 ----------------

#[tauri::command]
pub fn add_mistake(state: State<'_, AppState>, input: MistakeInput) -> CmdResult<i64> {
    state.db.add_mistake(&input).map_err(err_str)
}

#[tauri::command]
pub fn list_mistakes(
    state: State<'_, AppState>,
    subject: Option<String>,
    mastery: Option<String>,
    keyword: Option<String>,
) -> CmdResult<Vec<Mistake>> {
    state
        .db
        .list_mistakes(
            subject.as_deref().unwrap_or(""),
            mastery.as_deref().unwrap_or(""),
            keyword.as_deref().unwrap_or(""),
        )
        .map_err(err_str)
}

#[tauri::command]
pub fn update_mistake(state: State<'_, AppState>, id: i64, input: MistakeInput) -> CmdResult<bool> {
    state.db.update_mistake(id, &input).map_err(err_str)
}

#[tauri::command]
pub fn practice_mistake(state: State<'_, AppState>, id: i64, correct: bool) -> CmdResult<Mistake> {
    state.db.practice_mistake(id, correct).map_err(err_str)
}

#[tauri::command]
pub fn delete_mistake(state: State<'_, AppState>, id: i64) -> CmdResult<bool> {
    state.db.delete_mistake(id).map_err(err_str)
}

#[tauri::command]
pub fn mistake_to_card(state: State<'_, AppState>, id: i64) -> CmdResult<i64> {
    state.db.mistake_to_card(id).map_err(err_str)
}

// ---------------- 复习卡片 ----------------

#[tauri::command]
pub fn due_cards(
    state: State<'_, AppState>,
    decks: Option<Vec<String>>,
    new_limit: Option<i64>,
) -> CmdResult<Vec<Card>> {
    state
        .db
        .due_cards(&decks, new_limit.unwrap_or(10))
        .map_err(err_str)
}

#[tauri::command]
pub fn review_card(state: State<'_, AppState>, id: i64, quality: i64) -> CmdResult<Card> {
    state.db.review_card(id, quality).map_err(err_str)
}

#[tauri::command]
pub fn add_card(state: State<'_, AppState>, input: CardInput) -> CmdResult<i64> {
    state.db.add_card(&input).map_err(err_str)
}

#[tauri::command]
pub fn list_cards(state: State<'_, AppState>, deck: Option<String>) -> CmdResult<Vec<Card>> {
    state
        .db
        .list_cards(deck.as_deref().unwrap_or(""))
        .map_err(err_str)
}

#[tauri::command]
pub fn toggle_card_suspend(state: State<'_, AppState>, id: i64, suspended: bool) -> CmdResult<bool> {
    state.db.toggle_card_suspend(id, suspended).map_err(err_str)
}

#[tauri::command]
pub fn delete_card(state: State<'_, AppState>, id: i64) -> CmdResult<bool> {
    state.db.delete_card(id).map_err(err_str)
}

#[tauri::command]
pub fn card_stats(state: State<'_, AppState>) -> CmdResult<CardStats> {
    state.db.card_stats().map_err(err_str)
}

#[tauri::command]
pub fn reseed_builtin(state: State<'_, AppState>) -> CmdResult<i64> {
    crate::seed::ensure_seeded(&state.db).map_err(err_str)
}

// ---------------- 任务与专注 ----------------

#[tauri::command]
pub fn add_task(
    state: State<'_, AppState>,
    date: String,
    title: String,
    subject: Option<String>,
    est_minutes: Option<i64>,
) -> CmdResult<i64> {
    state
        .db
        .add_task(
            &date,
            &title,
            subject.as_deref().unwrap_or(""),
            est_minutes.unwrap_or(25),
        )
        .map_err(err_str)
}

#[tauri::command]
pub fn list_tasks(state: State<'_, AppState>, date: String) -> CmdResult<Vec<Task>> {
    state.db.list_tasks(&date).map_err(err_str)
}

#[tauri::command]
pub fn list_open_tasks(state: State<'_, AppState>) -> CmdResult<Vec<Task>> {
    state.db.list_open_tasks().map_err(err_str)
}

#[tauri::command]
pub fn toggle_task(state: State<'_, AppState>, id: i64) -> CmdResult<Task> {
    state.db.toggle_task(id).map_err(err_str)
}

#[tauri::command]
pub fn delete_task(state: State<'_, AppState>, id: i64) -> CmdResult<bool> {
    state.db.delete_task(id).map_err(err_str)
}

#[tauri::command]
pub fn inc_pomodoro(state: State<'_, AppState>, task_id: i64) -> CmdResult<bool> {
    state.db.inc_pomodoro(task_id).map_err(err_str)
}

#[tauri::command]
pub fn add_focus_session(
    state: State<'_, AppState>,
    minutes: i64,
    subject: Option<String>,
    task_id: Option<i64>,
) -> CmdResult<i64> {
    state
        .db
        .add_focus_session(minutes, subject.as_deref().unwrap_or(""), task_id)
        .map_err(err_str)
}

// ---------------- AI ----------------

#[tauri::command]
pub fn get_ai_config(state: State<'_, AppState>) -> CmdResult<AiConfigInfo> {
    let cfg = config::load(&state.config_dir);
    let mode = cfg.normalized_mode().to_string();
    let key_set = !cfg.api_key.trim().is_empty();
    Ok(AiConfigInfo {
        base_url: cfg.base_url,
        model: cfg.model,
        mode,
        key_set,
    })
}

#[tauri::command]
pub fn set_ai_config(
    state: State<'_, AppState>,
    base_url: String,
    api_key: Option<String>,
    model: String,
    mode: String,
) -> CmdResult<()> {
    let mut cfg = config::load(&state.config_dir);
    cfg.base_url = base_url.trim().to_string();
    cfg.model = model.trim().to_string();
    cfg.mode = if mode == "explain" { "explain" } else { "guide" }.to_string();
    if let Some(key) = api_key {
        let key = key.trim().to_string();
        if !key.is_empty() {
            cfg.api_key = key;
        }
    }
    config::save(&state.config_dir, &cfg).map_err(err_str)
}

#[tauri::command]
pub async fn ai_chat(
    state: State<'_, AppState>,
    subject: String,
    question: String,
    mode: Option<String>,
) -> CmdResult<String> {
    let config_dir: PathBuf = state.config_dir.clone();
    let mode_owned = mode.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&config_dir);
        let mode = if mode_owned.is_empty() {
            cfg.normalized_mode().to_string()
        } else {
            mode_owned
        };
        if question.trim().is_empty() {
            return Err("问题内容不能为空".to_string());
        }
        ai::chat(&cfg, &subject, question.trim(), &mode)
    })
    .await
    .map_err(|e| format!("AI 任务异常: {e}"))?
}

#[tauri::command]
pub async fn test_ai_connection(state: State<'_, AppState>) -> CmdResult<String> {
    let config_dir: PathBuf = state.config_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&config_dir);
        ai::chat(&cfg, "通用", "请只回复四个字：连接成功", "explain")
    })
    .await
    .map_err(|e| format!("AI 任务异常: {e}"))?
}

// ---------------- 数据备份 ----------------

#[tauri::command]
pub async fn export_data(state: State<'_, AppState>, path: String) -> CmdResult<String> {
    let db = state.db.clone();
    let path = PathBuf::from(path);
    tauri::async_runtime::spawn_blocking(move || -> CmdResult<String> {
        let json = db.export_json().map_err(err_str)?;
        let count = json
            .get("mistakes")
            .and_then(|m| m.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        let text = serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| format!("写入文件失败: {e}"))?;
        Ok(format!("已导出备份，共 {count} 条错题及全部学习记录"))
    })
    .await
    .map_err(|e| format!("导出任务异常: {e}"))?
}

#[tauri::command]
pub async fn import_data(state: State<'_, AppState>, path: String) -> CmdResult<String> {
    let db = state.db.clone();
    let path = PathBuf::from(path);
    tauri::async_runtime::spawn_blocking(move || -> CmdResult<String> {
        let text = std::fs::read_to_string(&path).map_err(|e| format!("读取文件失败: {e}"))?;
        db.import_json(&text).map_err(err_str)
    })
    .await
    .map_err(|e| format!("导入任务异常: {e}"))?
}
