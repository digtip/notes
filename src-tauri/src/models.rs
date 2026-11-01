//! 数据模型：错题、复习卡片、任务等（serde 字段统一 camelCase 供前端使用）

use serde::{Deserialize, Serialize};

/// 学科列表（初中九科）
pub const SUBJECTS: &[&str] = &[
    "语文", "数学", "英语", "物理", "化学", "生物", "历史", "地理", "道法",
];

/// 错题掌握状态
pub const MASTERY_LEVELS: &[&str] = &["未掌握", "巩固中", "已掌握"];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MistakeInput {
    pub subject: String,
    pub question: String,
    #[serde(default)]
    pub my_answer: String,
    #[serde(default)]
    pub correct_answer: String,
    #[serde(default)]
    pub tags: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mistake {
    pub id: i64,
    pub subject: String,
    pub question: String,
    pub my_answer: String,
    pub correct_answer: String,
    pub tags: String,
    pub source: String,
    pub reason: String,
    pub mastery: String,
    pub review_count: i64,
    pub wrong_count: i64,
    pub next_review: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: i64,
    pub deck: String,
    pub front: String,
    pub back: String,
    pub extra: String,
    pub origin: String,
    pub ease: f64,
    pub interval_days: i64,
    pub reps: i64,
    pub due_date: String,
    pub suspended: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardInput {
    pub deck: String,
    pub front: String,
    pub back: String,
    #[serde(default)]
    pub extra: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: i64,
    pub date: String,
    pub title: String,
    pub subject: String,
    pub est_minutes: i64,
    pub done: bool,
    pub done_at: String,
    pub pomodoros: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DeckStat {
    pub deck: String,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CardStats {
    pub total: i64,
    pub due_today: i64,
    pub reviewed_today: i64,
    pub by_deck: Vec<DeckStat>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DashboardData {
    pub date: String,
    pub weekday: String,
    pub streak: i64,
    pub due_cards: i64,
    pub reviewed_today: i64,
    pub tasks_total: i64,
    pub tasks_done: i64,
    pub focus_minutes_today: i64,
    pub total_mistakes: i64,
    pub unsolved_mistakes: i64,
    pub week_labels: Vec<String>,
    pub week_focus: Vec<f64>,
}

/// AI 配置（不回传 api_key 本体，只回传是否已设置）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiConfigInfo {
    pub base_url: String,
    pub model: String,
    pub mode: String,
    pub key_set: bool,
}
