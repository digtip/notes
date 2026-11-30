//! SQLite 数据层
//!
//! 设计约定（吸取既有项目教训）：
//! - 单连接 `Arc<Mutex<Connection>>`，每个公开方法只加一次锁；
//! - 内部辅助函数一律接收 `&Connection`，杜绝"持锁再锁"的死锁路径；
//! - 全部 SQL 使用参数化绑定，无拼接注入面。

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{Datelike, Duration, Local, NaiveDate};
use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Row};
use serde::Serialize;

use crate::error::{Error, Result};
use crate::models::{
    Card, CardInput, CardStats, DashboardData, DeckStat, Mistake, MistakeInput, Task,
};
use crate::srs;

#[derive(Clone)]
pub struct Database {
    inner: Arc<Mutex<Connection>>,
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS mistakes (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  subject TEXT NOT NULL,
  question TEXT NOT NULL,
  my_answer TEXT NOT NULL DEFAULT '',
  correct_answer TEXT NOT NULL DEFAULT '',
  tags TEXT NOT NULL DEFAULT '',
  source TEXT NOT NULL DEFAULT '',
  reason TEXT NOT NULL DEFAULT '',
  mastery TEXT NOT NULL DEFAULT '未掌握',
  review_count INTEGER NOT NULL DEFAULT 0,
  wrong_count INTEGER NOT NULL DEFAULT 0,
  next_review TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_mistakes_next ON mistakes(next_review);

CREATE TABLE IF NOT EXISTS review_cards (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  deck TEXT NOT NULL,
  front TEXT NOT NULL,
  back TEXT NOT NULL,
  extra TEXT NOT NULL DEFAULT '',
  origin TEXT NOT NULL DEFAULT 'custom',
  ease REAL NOT NULL DEFAULT 2.5,
  interval_days INTEGER NOT NULL DEFAULT 0,
  reps INTEGER NOT NULL DEFAULT 0,
  due_date TEXT NOT NULL,
  suspended INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_cards_due ON review_cards(due_date);
CREATE INDEX IF NOT EXISTS idx_cards_deck ON review_cards(deck);
CREATE INDEX IF NOT EXISTS idx_cards_front ON review_cards(deck, front);

CREATE TABLE IF NOT EXISTS card_reviews (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  card_id INTEGER NOT NULL,
  quality INTEGER NOT NULL,
  reviewed_date TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_reviews_date ON card_reviews(reviewed_date);

CREATE TABLE IF NOT EXISTS tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  date TEXT NOT NULL,
  title TEXT NOT NULL,
  subject TEXT NOT NULL DEFAULT '',
  est_minutes INTEGER NOT NULL DEFAULT 25,
  done INTEGER NOT NULL DEFAULT 0,
  done_at TEXT NOT NULL DEFAULT '',
  pomodoros INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_tasks_date ON tasks(date);

CREATE TABLE IF NOT EXISTS focus_sessions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  focus_date TEXT NOT NULL,
  minutes INTEGER NOT NULL,
  subject TEXT NOT NULL DEFAULT '',
  task_id INTEGER,
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_focus_date ON focus_sessions(focus_date);

CREATE TABLE IF NOT EXISTS app_meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
"#;

// ============ 日期工具 ============

fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn date_str(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

fn today_str() -> String {
    date_str(today())
}

fn plus_days(days: i64) -> String {
    date_str(today() + Duration::days(days))
}

fn now_str() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

// ============ 行映射 ============

const MISTAKE_COLS: &str =
    "id, subject, question, my_answer, correct_answer, tags, source, reason, mastery, review_count, wrong_count, next_review, created_at, updated_at";
const CARD_COLS: &str =
    "id, deck, front, back, extra, origin, ease, interval_days, reps, due_date, suspended, created_at";
const TASK_COLS: &str = "id, date, title, subject, est_minutes, done, done_at, pomodoros, created_at";

fn row_mistake(row: &Row) -> rusqlite::Result<Mistake> {
    Ok(Mistake {
        id: row.get(0)?,
        subject: row.get(1)?,
        question: row.get(2)?,
        my_answer: row.get(3)?,
        correct_answer: row.get(4)?,
        tags: row.get(5)?,
        source: row.get(6)?,
        reason: row.get(7)?,
        mastery: row.get(8)?,
        review_count: row.get(9)?,
        wrong_count: row.get(10)?,
        next_review: row.get(11)?,
        created_at: row.get(12)?,
        updated_at: row.get(13)?,
    })
}

fn row_card(row: &Row) -> rusqlite::Result<Card> {
    let suspended: i64 = row.get(10)?;
    Ok(Card {
        id: row.get(0)?,
        deck: row.get(1)?,
        front: row.get(2)?,
        back: row.get(3)?,
        extra: row.get(4)?,
        origin: row.get(5)?,
        ease: row.get(6)?,
        interval_days: row.get(7)?,
        reps: row.get(8)?,
        due_date: row.get(9)?,
        suspended: suspended != 0,
        created_at: row.get(11)?,
    })
}

fn row_task(row: &Row) -> rusqlite::Result<Task> {
    let done: i64 = row.get(5)?;
    Ok(Task {
        id: row.get(0)?,
        date: row.get(1)?,
        title: row.get(2)?,
        subject: row.get(3)?,
        est_minutes: row.get(4)?,
        done: done != 0,
        done_at: row.get(6)?,
        pomodoros: row.get(7)?,
        created_at: row.get(8)?,
    })
}

fn get_mistake(conn: &Connection, id: i64) -> Result<Mistake> {
    let sql = format!("SELECT {MISTAKE_COLS} FROM mistakes WHERE id = ?1");
    conn.query_row(&sql, params![id], row_mistake)
        .optional()?
        .ok_or_else(|| Error::NotFound(format!("错题 {id} 不存在")))
}

fn get_card(conn: &Connection, id: i64) -> Result<Card> {
    let sql = format!("SELECT {CARD_COLS} FROM review_cards WHERE id = ?1");
    conn.query_row(&sql, params![id], row_card)
        .optional()?
        .ok_or_else(|| Error::NotFound(format!("卡片 {id} 不存在")))
}

// ============ 备份辅助结构 ============

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CardReviewLog {
    id: i64,
    card_id: i64,
    quality: i64,
    reviewed_date: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FocusLog {
    id: i64,
    focus_date: String,
    minutes: i64,
    subject: String,
    task_id: Option<i64>,
    created_at: String,
}

// ============ 公开接口 ============

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(conn)),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>> {
        self.inner
            .lock()
            .map_err(|_| Error::Config("数据库连接被锁死".into()))
    }

    // ---------------- 错题本 ----------------

    pub fn add_mistake(&self, input: &MistakeInput) -> Result<i64> {
        let conn = self.lock()?;
        if input.question.trim().is_empty() {
            return Err(Error::Invalid("题目内容不能为空".into()));
        }
        conn.execute(
            "INSERT INTO mistakes (subject, question, my_answer, correct_answer, tags, source, reason, mastery, next_review, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, '未掌握', ?8, ?9, ?9)",
            params![
                input.subject,
                input.question.trim(),
                input.my_answer,
                input.correct_answer,
                input.tags,
                input.source,
                input.reason,
                plus_days(1),
                now_str()
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_mistakes(
        &self,
        subject: &str,
        mastery: &str,
        keyword: &str,
    ) -> Result<Vec<Mistake>> {
        let conn = self.lock()?;
        let mut sql = format!("SELECT {MISTAKE_COLS} FROM mistakes WHERE 1=1");
        let mut binds: Vec<String> = Vec::new();
        let mut idx = 0;

        if !subject.is_empty() {
            idx += 1;
            sql.push_str(&format!(" AND subject = ?{idx}"));
            binds.push(subject.to_string());
        }
        if !mastery.is_empty() {
            idx += 1;
            sql.push_str(&format!(" AND mastery = ?{idx}"));
            binds.push(mastery.to_string());
        }
        if !keyword.is_empty() {
            idx += 1;
            sql.push_str(&format!(" AND (question LIKE ?{idx} OR tags LIKE ?{idx} OR source LIKE ?{idx})"));
            binds.push(format!("%{}%", keyword));
        }
        sql.push_str(" ORDER BY created_at DESC, id DESC");

        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(binds.iter()), row_mistake)?;
        Ok(rows.flatten().collect())
    }

    pub fn update_mistake(&self, id: i64, input: &MistakeInput) -> Result<bool> {
        let conn = self.lock()?;
        if input.question.trim().is_empty() {
            return Err(Error::Invalid("题目内容不能为空".into()));
        }
        let n = conn.execute(
            "UPDATE mistakes SET subject=?1, question=?2, my_answer=?3, correct_answer=?4, tags=?5, source=?6, reason=?7, updated_at=?8 WHERE id=?9",
            params![
                input.subject,
                input.question.trim(),
                input.my_answer,
                input.correct_answer,
                input.tags,
                input.source,
                input.reason,
                now_str(),
                id
            ],
        )?;
        Ok(n > 0)
    }

    /// 重练自评：对/错，驱动简单间隔（对：+3/+7/+15 天；错：明天重来）
    pub fn practice_mistake(&self, id: i64, correct: bool) -> Result<Mistake> {
        let conn = self.lock()?;
        let existing = get_mistake(&conn, id)?;
        let (review_count, wrong_count, mastery, next_review) = if correct {
            let rc = existing.review_count + 1;
            let days = if rc == 1 { 3 } else if rc == 2 { 7 } else { 15 };
            let m = if rc >= 2 { "已掌握" } else { "巩固中" };
            (rc, existing.wrong_count, m.to_string(), plus_days(days))
        } else {
            (0, existing.wrong_count + 1, "未掌握".to_string(), plus_days(1))
        };
        conn.execute(
            "UPDATE mistakes SET review_count=?1, wrong_count=?2, mastery=?3, next_review=?4, updated_at=?5 WHERE id=?6",
            params![review_count, wrong_count, mastery, next_review, now_str(), id],
        )?;
        get_mistake(&conn, id)
    }

    pub fn delete_mistake(&self, id: i64) -> Result<bool> {
        let conn = self.lock()?;
        let n = conn.execute("DELETE FROM mistakes WHERE id=?1", params![id])?;
        Ok(n > 0)
    }

    /// 把错题一键转成复习卡片（同题去重）
    pub fn mistake_to_card(&self, id: i64) -> Result<i64> {
        let conn = self.lock()?;
        let m = get_mistake(&conn, id)?;
        let front = m.question.clone();
        if let Some(exist) = conn
            .query_row(
                "SELECT id FROM review_cards WHERE deck='错题卡' AND front=?1",
                params![front],
                |r| r.get::<_, i64>(0),
            )
            .optional()?
        {
            return Ok(exist);
        }
        let back = if m.correct_answer.trim().is_empty() {
            "（正确答案见错题本）".to_string()
        } else {
            m.correct_answer.clone()
        };
        conn.execute(
            "INSERT INTO review_cards (deck, front, back, extra, origin, due_date, created_at) VALUES ('错题卡', ?1, ?2, ?3, 'mistake', ?4, ?5)",
            params![front, back, m.tags, today_str(), now_str()],
        )?;
        Ok(conn.last_insert_rowid())
    }

    // ---------------- 复习卡片 ----------------

    /// 按 (牌组, 正面) 去重插入，返回新增条数
    pub fn seed_cards(&self, rows: &[(String, String, String, String)]) -> Result<i64> {
        let conn = self.lock()?;
        let mut inserted = 0i64;
        for (deck, front, back, extra) in rows {
            let exist = conn
                .query_row(
                    "SELECT id FROM review_cards WHERE deck=?1 AND front=?2",
                    params![deck, front],
                    |r| r.get::<_, i64>(0),
                )
                .optional()?;
            if exist.is_none() {
                conn.execute(
                    "INSERT INTO review_cards (deck, front, back, extra, origin, due_date, created_at)
                     VALUES (?1, ?2, ?3, ?4, 'builtin', ?5, ?6)",
                    params![deck, front, back, extra, today_str(), now_str()],
                )?;
                inserted += 1;
            }
        }
        Ok(inserted)
    }

    /// 到期卡片：复习卡全量 + 新卡截断（默认每天最多学 10 张新卡）
    pub fn due_cards(&self, decks: &Option<Vec<String>>, new_limit: i64) -> Result<Vec<Card>> {
        let conn = self.lock()?;
        let today = today_str();
        let mut sql =
            String::from("SELECT {CARD_COLS} FROM review_cards WHERE due_date <= ?1 AND suspended = 0");
        let mut binds: Vec<String> = vec![today.clone()];

        if let Some(ds) = decks {
            if !ds.is_empty() {
                let ph: Vec<&str> = ds.iter().map(|_| "?").collect();
                sql.push_str(&format!(" AND deck IN ({})", ph.join(",")));
                binds.extend(ds.iter().cloned());
            }
        }
        sql.push_str(" ORDER BY due_date ASC, id ASC");

        let sql = sql.replace("{CARD_COLS}", CARD_COLS);
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(binds.iter()), row_card)?;

        let mut review: Vec<Card> = Vec::new();
        let mut fresh: Vec<Card> = Vec::new();
        for card in rows.flatten() {
            if card.interval_days == 0 && card.reps == 0 {
                fresh.push(card);
            } else {
                review.push(card);
            }
        }
        fresh.truncate(new_limit.max(0) as usize);
        review.extend(fresh);
        Ok(review)
    }

    pub fn review_card(&self, id: i64, quality: i64) -> Result<Card> {
        let conn = self.lock()?;
        let card = get_card(&conn, id)?;
        let quality = quality.clamp(0, 2);
        let (ease, interval, reps) =
            srs::next_state(card.ease, card.interval_days, card.reps, quality);
        conn.execute(
            "UPDATE review_cards SET ease=?1, interval_days=?2, reps=?3, due_date=?4 WHERE id=?5",
            params![ease, interval, reps, plus_days(interval), id],
        )?;
        conn.execute(
            "INSERT INTO card_reviews (card_id, quality, reviewed_date) VALUES (?1, ?2, ?3)",
            params![id, quality, today_str()],
        )?;
        get_card(&conn, id)
    }

    pub fn add_card(&self, input: &CardInput) -> Result<i64> {
        let conn = self.lock()?;
        if input.front.trim().is_empty() || input.back.trim().is_empty() {
            return Err(Error::Invalid("卡片正面和背面都不能为空".into()));
        }
        let deck = if input.deck.trim().is_empty() {
            "知识点".to_string()
        } else {
            input.deck.trim().to_string()
        };
        let exist = conn
            .query_row(
                "SELECT id FROM review_cards WHERE deck=?1 AND front=?2",
                params![deck, input.front.trim()],
                |r| r.get::<_, i64>(0),
            )
            .optional()?;
        if exist.is_some() {
            return Err(Error::Invalid("该牌组里已有相同正面的卡片".into()));
        }
        conn.execute(
            "INSERT INTO review_cards (deck, front, back, extra, origin, due_date, created_at)
             VALUES (?1, ?2, ?3, ?4, 'custom', ?5, ?6)",
            params![deck, input.front.trim(), input.back.trim(), input.extra, today_str(), now_str()],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_cards(&self, deck: &str) -> Result<Vec<Card>> {
        let conn = self.lock()?;
        let sql = if deck.is_empty() {
            format!("SELECT {CARD_COLS} FROM review_cards ORDER BY deck, id LIMIT 2000")
        } else {
            format!("SELECT {CARD_COLS} FROM review_cards WHERE deck=?1 ORDER BY id LIMIT 2000")
        };
        let mut stmt = conn.prepare(&sql)?;
        let rows = if deck.is_empty() {
            stmt.query_map(params![], row_card)?
        } else {
            stmt.query_map(params![deck], row_card)?
        };
        Ok(rows.flatten().collect())
    }

    pub fn toggle_card_suspend(&self, id: i64, suspended: bool) -> Result<bool> {
        let conn = self.lock()?;
        let n = conn.execute(
            "UPDATE review_cards SET suspended=?1 WHERE id=?2",
            params![suspended as i64, id],
        )?;
        Ok(n > 0)
    }

    pub fn delete_card(&self, id: i64) -> Result<bool> {
        let conn = self.lock()?;
        let card = get_card(&conn, id)?;
        if card.origin == "builtin" {
            return Err(Error::Invalid("内置卡片不能删除，可以暂停它".into()));
        }
        conn.execute("DELETE FROM review_cards WHERE id=?1", params![id])?;
        conn.execute("DELETE FROM card_reviews WHERE card_id=?1", params![id])?;
        Ok(true)
    }

    pub fn card_stats(&self) -> Result<CardStats> {
        let conn = self.lock()?;
        let today = today_str();
        let total: i64 = conn.query_row("SELECT COUNT(*) FROM review_cards", [], |r| r.get(0))?;
        let due_today: i64 = conn.query_row(
            "SELECT COUNT(*) FROM review_cards WHERE due_date <= ?1 AND suspended=0",
            params![today],
            |r| r.get(0),
        )?;
        let reviewed_today: i64 = conn.query_row(
            "SELECT COUNT(*) FROM card_reviews WHERE reviewed_date=?1",
            params![today],
            |r| r.get(0),
        )?;
        let mut stmt =
            conn.prepare("SELECT deck, COUNT(*) FROM review_cards GROUP BY deck ORDER BY deck")?;
        let by_deck = stmt
            .query_map([], |r| {
                Ok(DeckStat {
                    deck: r.get(0)?,
                    total: r.get(1)?,
                })
            })?
            .flatten()
            .collect();
        Ok(CardStats {
            total,
            due_today,
            reviewed_today,
            by_deck,
        })
    }

    // ---------------- 任务与专注 ----------------

    pub fn add_task(
        &self,
        date: &str,
        title: &str,
        subject: &str,
        est_minutes: i64,
    ) -> Result<i64> {
        let conn = self.lock()?;
        if title.trim().is_empty() {
            return Err(Error::Invalid("任务名称不能为空".into()));
        }
        conn.execute(
            "INSERT INTO tasks (date, title, subject, est_minutes, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![date, title.trim(), subject, est_minutes.max(1), now_str()],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_tasks(&self, date: &str) -> Result<Vec<Task>> {
        let conn = self.lock()?;
        let sql = format!("SELECT {TASK_COLS} FROM tasks WHERE date=?1 ORDER BY done ASC, id ASC");
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![date], row_task)?;
        Ok(rows.flatten().collect())
    }

    /// 所有未完成任务（含今日与往日），供番茄钟关联选择
    pub fn list_open_tasks(&self) -> Result<Vec<Task>> {
        let conn = self.lock()?;
        let sql = format!("SELECT {TASK_COLS} FROM tasks WHERE done=0 ORDER BY date DESC, id ASC");
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([], row_task)?;
        Ok(rows.flatten().collect())
    }

    pub fn toggle_task(&self, id: i64) -> Result<Task> {
        let conn = self.lock()?;
        let sql = format!("SELECT {TASK_COLS} FROM tasks WHERE id=?1");
        let task = conn
            .query_row(&sql, params![id], row_task)
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("任务 {id} 不存在")))?;
        if task.done {
            conn.execute(
                "UPDATE tasks SET done=0, done_at='' WHERE id=?1",
                params![id],
            )?;
        } else {
            conn.execute(
                "UPDATE tasks SET done=1, done_at=?1 WHERE id=?2",
                params![now_str(), id],
            )?;
        }
        conn.query_row(&sql, params![id], row_task)
            .optional()?
            .ok_or_else(|| Error::NotFound("任务刚被删除".into()))
    }

    pub fn delete_task(&self, id: i64) -> Result<bool> {
        let conn = self.lock()?;
        let n = conn.execute("DELETE FROM tasks WHERE id=?1", params![id])?;
        Ok(n > 0)
    }

    pub fn inc_pomodoro(&self, task_id: i64) -> Result<bool> {
        let conn = self.lock()?;
        let n = conn.execute(
            "UPDATE tasks SET pomodoros = pomodoros + 1 WHERE id=?1",
            params![task_id],
        )?;
        Ok(n > 0)
    }

    pub fn add_focus_session(
        &self,
        minutes: i64,
        subject: &str,
        task_id: Option<i64>,
    ) -> Result<i64> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO focus_sessions (focus_date, minutes, subject, task_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![today_str(), minutes.max(1), subject, task_id, now_str()],
        )?;
        Ok(conn.last_insert_rowid())
    }

    // ---------------- 统计面板 ----------------

    fn has_activity(conn: &Connection, date: &str) -> Result<bool> {
        let a: i64 = conn.query_row(
            "SELECT (SELECT COUNT(*) FROM card_reviews WHERE reviewed_date=?1)
                  + (SELECT COUNT(*) FROM tasks WHERE date=?1 AND done=1)
                  + (SELECT COUNT(*) FROM focus_sessions WHERE focus_date=?1)",
            params![date],
            |r| r.get(0),
        )?;
        Ok(a > 0)
    }

    pub fn dashboard(&self) -> Result<DashboardData> {
        let conn = self.lock()?;
        let today_s = today_str();
        let date = today();

        // 连续学习天数：今天没学不打断，从最近一次有活动的日期往前数
        let mut streak = 0i64;
        let mut probe = date;
        if !Self::has_activity(&conn, &date_str(probe))? {
            probe -= Duration::days(1);
        }
        loop {
            if Self::has_activity(&conn, &date_str(probe))? {
                streak += 1;
                probe -= Duration::days(1);
                if streak > 366 {
                    break;
                }
            } else {
                break;
            }
        }

        // 本周（周一到周日）每日专注分钟
        let week_start = date - Duration::days(date.weekday().num_days_from_monday() as i64);
        let labels = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
        let mut week_focus = Vec::with_capacity(7);
        for i in 0..7 {
            let d = date_str(week_start + Duration::days(i));
            let mins: f64 = conn.query_row(
                "SELECT COALESCE(SUM(minutes),0) FROM focus_sessions WHERE focus_date=?1",
                params![d],
                |r| r.get(0),
            )?;
            week_focus.push(mins);
        }

        let tasks_total: i64 = conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE date=?1",
            params![today_s],
            |r| r.get(0),
        )?;
        let tasks_done: i64 = conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE date=?1 AND done=1",
            params![today_s],
            |r| r.get(0),
        )?;
        let focus_today: i64 = conn.query_row(
            "SELECT COALESCE(SUM(minutes),0) FROM focus_sessions WHERE focus_date=?1",
            params![today_s],
            |r| r.get(0),
        )?;
        let due_cards: i64 = conn.query_row(
            "SELECT COUNT(*) FROM review_cards WHERE due_date<=?1 AND suspended=0",
            params![today_s],
            |r| r.get(0),
        )?;
        let reviewed_today: i64 = conn.query_row(
            "SELECT COUNT(*) FROM card_reviews WHERE reviewed_date=?1",
            params![today_s],
            |r| r.get(0),
        )?;
        let total_mistakes: i64 =
            conn.query_row("SELECT COUNT(*) FROM mistakes", [], |r| r.get(0))?;
        let unsolved_mistakes: i64 = conn.query_row(
            "SELECT COUNT(*) FROM mistakes WHERE mastery != '已掌握'",
            [],
            |r| r.get(0),
        )?;

        Ok(DashboardData {
            date: today_s.clone(),
            weekday: labels[date.weekday().num_days_from_monday() as usize].to_string(),
            streak,
            due_cards,
            reviewed_today,
            tasks_total,
            tasks_done,
            focus_minutes_today: focus_today,
            total_mistakes,
            unsolved_mistakes,
            week_labels: labels.iter().map(|s| s.to_string()).collect(),
            week_focus,
        })
    }

    // ---------------- 备份：导出 / 导入 ----------------

    pub fn export_json(&self) -> Result<serde_json::Value> {
        let conn = self.lock()?;

        let mistakes: Vec<Mistake> = {
            let sql = format!("SELECT {MISTAKE_COLS} FROM mistakes ORDER BY id");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], row_mistake)?;
            rows.flatten().collect()
        };
        let cards: Vec<Card> = {
            let sql = format!("SELECT {CARD_COLS} FROM review_cards ORDER BY id");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], row_card)?;
            rows.flatten().collect()
        };
        let reviews: Vec<CardReviewLog> = {
            let mut stmt = conn.prepare(
                "SELECT id, card_id, quality, reviewed_date FROM card_reviews ORDER BY id",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(CardReviewLog {
                    id: r.get(0)?,
                    card_id: r.get(1)?,
                    quality: r.get(2)?,
                    reviewed_date: r.get(3)?,
                })
            })?;
            rows.flatten().collect()
        };
        let tasks: Vec<Task> = {
            let sql = format!("SELECT {TASK_COLS} FROM tasks ORDER BY id");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([], row_task)?;
            rows.flatten().collect()
        };
        let focus: Vec<FocusLog> = {
            let mut stmt = conn.prepare(
                "SELECT id, focus_date, minutes, subject, task_id, created_at FROM focus_sessions ORDER BY id",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(FocusLog {
                    id: r.get(0)?,
                    focus_date: r.get(1)?,
                    minutes: r.get(2)?,
                    subject: r.get(3)?,
                    task_id: r.get(4)?,
                    created_at: r.get(5)?,
                })
            })?;
            rows.flatten().collect()
        };

        Ok(serde_json::json!({
            "app": "studymate",
            "version": 1,
            "exportedAt": now_str(),
            "mistakes": mistakes,
            "cards": cards,
            "cardReviews": reviews,
            "tasks": tasks,
            "focusSessions": focus,
        }))
    }

    pub fn import_json(&self, text: &str) -> Result<String> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| Error::Invalid(format!("文件格式错误：{e}")))?;
        let empty = serde_json::Value::Null;
        let mistakes = value.get("mistakes").unwrap_or(&empty);
        let cards = value.get("cards").unwrap_or(&empty);
        let reviews = value.get("cardReviews").unwrap_or(&empty);
        let tasks = value.get("tasks").unwrap_or(&empty);
        let focus = value.get("focusSessions").unwrap_or(&empty);

        fn v_str(v: &serde_json::Value, k: &str) -> String {
            v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
        }
        fn v_i64(v: &serde_json::Value, k: &str, d: i64) -> i64 {
            v.get(k).and_then(|x| x.as_i64()).unwrap_or(d)
        }
        fn v_f64(v: &serde_json::Value, k: &str, d: f64) -> f64 {
            v.get(k).and_then(|x| x.as_f64()).unwrap_or(d)
        }
        fn v_bool(v: &serde_json::Value, k: &str) -> i64 {
            v.get(k).and_then(|x| x.as_bool()).unwrap_or(false) as i64
        }

        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;

        tx.execute("DELETE FROM mistakes", [])?;
        tx.execute("DELETE FROM review_cards", [])?;
        tx.execute("DELETE FROM card_reviews", [])?;
        tx.execute("DELETE FROM tasks", [])?;
        tx.execute("DELETE FROM focus_sessions", [])?;

        let mut n_m = 0;
        if let Some(list) = mistakes.as_array() {
            for v in list {
                tx.execute(
                    "INSERT INTO mistakes (subject, question, my_answer, correct_answer, tags, source, reason, mastery, review_count, wrong_count, next_review, created_at, updated_at)
                     VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                    params![
                        v_str(v, "subject"), v_str(v, "question"), v_str(v, "myAnswer"),
                        v_str(v, "correctAnswer"), v_str(v, "tags"), v_str(v, "source"),
                        v_str(v, "reason"),
                        { let m = v_str(v, "mastery"); if m.is_empty() { "未掌握".to_string() } else { m } },
                        v_i64(v, "reviewCount", 0), v_i64(v, "wrongCount", 0),
                        v_str(v, "nextReview"), v_str(v, "createdAt"), v_str(v, "updatedAt")
                    ],
                )?;
                n_m += 1;
            }
        }

        let mut n_c = 0;
        if let Some(list) = cards.as_array() {
            for v in list {
                tx.execute(
                    "INSERT INTO review_cards (deck, front, back, extra, origin, ease, interval_days, reps, due_date, suspended, created_at)
                     VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                    params![
                        v_str(v, "deck"), v_str(v, "front"), v_str(v, "back"), v_str(v, "extra"),
                        { let o = v_str(v, "origin"); if o.is_empty() { "custom".to_string() } else { o } },
                        v_f64(v, "ease", 2.5), v_i64(v, "intervalDays", 0), v_i64(v, "reps", 0),
                        { let d = v_str(v, "dueDate"); if d.is_empty() { today_str() } else { d } },
                        v_bool(v, "suspended"), v_str(v, "createdAt")
                    ],
                )?;
                n_c += 1;
            }
        }

        let mut n_r = 0;
        if let Some(list) = reviews.as_array() {
            for v in list {
                tx.execute(
                    "INSERT INTO card_reviews (card_id, quality, reviewed_date) VALUES (?1,?2,?3)",
                    params![v_i64(v, "cardId", 0), v_i64(v, "quality", 2), v_str(v, "reviewedDate")],
                )?;
                n_r += 1;
            }
        }

        let mut n_t = 0;
        if let Some(list) = tasks.as_array() {
            for v in list {
                tx.execute(
                    "INSERT INTO tasks (date, title, subject, est_minutes, done, done_at, pomodoros, created_at)
                     VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                    params![
                        v_str(v, "date"), v_str(v, "title"), v_str(v, "subject"),
                        v_i64(v, "estMinutes", 25), v_bool(v, "done"), v_str(v, "doneAt"),
                        v_i64(v, "pomodoros", 0),
                        { let ca = v_str(v, "createdAt"); if ca.is_empty() { now_str() } else { ca } }
                    ],
                )?;
                n_t += 1;
            }
        }

        let mut n_f = 0;
        if let Some(list) = focus.as_array() {
            for v in list {
                tx.execute(
                    "INSERT INTO focus_sessions (focus_date, minutes, subject, task_id, created_at)
                     VALUES (?1,?2,?3,?4,?5)",
                    params![
                        v_str(v, "focusDate"), v_i64(v, "minutes", 0), v_str(v, "subject"),
                        v.get("taskId").and_then(|x| x.as_i64()),
                        v_str(v, "createdAt")
                    ],
                )?;
                n_f += 1;
            }
        }

        tx.commit()?;
        Ok(format!(
            "导入完成：错题 {n_m} 条、卡片 {n_c} 张、复习记录 {n_r} 条、任务 {n_t} 条、专注记录 {n_f} 条"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mistake_lifecycle() {
        let db = Database::open_in_memory().unwrap();
        let input = MistakeInput {
            subject: "数学".into(),
            question: "解方程 2x+3=7".into(),
            my_answer: "x=5".into(),
            correct_answer: "x=2".into(),
            tags: "一元一次方程".into(),
            source: "期中卷".into(),
            reason: "移项变号".into(),
        };
        let id = db.add_mistake(&input).unwrap();
        let list = db.list_mistakes("", "", "").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, id);
        assert_eq!(list[0].mastery, "未掌握");

        // 答错：巩固清零，明天再见
        let m = db.practice_mistake(id, false).unwrap();
        assert_eq!(m.review_count, 0);
        assert_eq!(m.wrong_count, 1);
        // 连续答对两次 → 已掌握
        db.practice_mistake(id, true).unwrap();
        let m = db.practice_mistake(id, true).unwrap();
        assert_eq!(m.review_count, 2);
        assert_eq!(m.mastery, "已掌握");
        assert!(db.delete_mistake(id).unwrap());
    }

    #[test]
    fn card_review_progression() {
        let db = Database::open_in_memory().unwrap();
        let id = db
            .add_card(&CardInput {
                deck: "英语词汇".into(),
                front: "achieve".into(),
                back: "v. 实现，达到".into(),
                extra: String::new(),
            })
            .unwrap();
        let c1 = db.review_card(id, 2).unwrap();
        assert_eq!(c1.interval_days, 1);
        let c2 = db.review_card(id, 2).unwrap();
        assert_eq!(c2.interval_days, 3);
        let c3 = db.review_card(id, 0).unwrap();
        assert_eq!(c3.interval_days, 1);
        assert_eq!(c3.reps, 0);

        // 刚忘记的卡明天才到期：今天到期队列为空
        let due = db.due_cards(&None, 10).unwrap();
        assert_eq!(due.len(), 0);

        // 新卡当天到期，应出现在队列里
        let id2 = db
            .add_card(&CardInput {
                deck: "英语词汇".into(),
                front: "ability".into(),
                back: "n. 能力，才能".into(),
                extra: String::new(),
            })
            .unwrap();
        let due = db.due_cards(&None, 10).unwrap();
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].id, id2);

        let stats = db.card_stats().unwrap();
        assert_eq!(stats.total, 2);
        assert_eq!(stats.reviewed_today, 3);
    }

    #[test]
    fn task_and_dashboard() {
        let db = Database::open_in_memory().unwrap();
        let today = today_str();
        let tid = db.add_task(&today, "数学作业", "数学", 30).unwrap();
        let tasks = db.list_tasks(&today).unwrap();
        assert_eq!(tasks.len(), 1);
        assert!(!tasks[0].done);
        let t = db.toggle_task(tid).unwrap();
        assert!(t.done);
        db.add_focus_session(25, "数学", Some(tid)).unwrap();

        let d = db.dashboard().unwrap();
        assert_eq!(d.streak, 1);
        assert_eq!(d.tasks_done, 1);
        assert_eq!(d.focus_minutes_today, 25);
        assert_eq!(d.week_focus.len(), 7);
        assert_eq!(d.week_focus.iter().sum::<f64>(), 25.0);
    }

    #[test]
    fn open_tasks_across_days() {
        let db = Database::open_in_memory().unwrap();
        let today = today_str();
        let past = "2020-01-01".to_string();
        let t_old = db.add_task(&past, "往日未完成的卷子", "数学", 30).unwrap();
        let t_today = db.add_task(&today, "今天的作业", "数学", 25).unwrap();
        let t_done = db.add_task(&today, "已完成任务", "英语", 10).unwrap();
        db.toggle_task(t_done).unwrap();

        // list_open_tasks：所有未完成，今日在前、往日在后
        let open = db.list_open_tasks().unwrap();
        assert_eq!(open.len(), 2);
        assert_eq!(open[0].id, t_today);
        assert_eq!(open[1].id, t_old);
        // list_tasks 仍只查指定日期（含已完成）
        let today_list = db.list_tasks(&today).unwrap();
        assert_eq!(today_list.len(), 2);
        let past_list = db.list_tasks(&past).unwrap();
        assert_eq!(past_list.len(), 1);
    }

    #[test]
    fn seed_and_duplicate() {
        let db = Database::open_in_memory().unwrap();
        let rows = vec![(
            "英语词汇".to_string(),
            "achieve".to_string(),
            "v. 实现".to_string(),
            String::new(),
        )];
        assert_eq!(db.seed_cards(&rows).unwrap(), 1);
        assert_eq!(db.seed_cards(&rows).unwrap(), 0);
    }

    #[test]
    fn export_import_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        db.add_mistake(&MistakeInput {
            subject: "物理".into(),
            question: "Q=cmΔt 适用条件？".into(),
            ..Default::default()
        })
        .unwrap();
        db.add_task(&today_str(), "背单词", "英语", 20).unwrap();
        let json = db.export_json().unwrap().to_string();
        assert!(json.contains("mistakes"));

        let db2 = Database::open_in_memory().unwrap();
        let msg = db2.import_json(&json).unwrap();
        assert!(msg.contains("错题 1 条"));
        assert_eq!(db2.list_mistakes("", "", "").unwrap().len(), 1);
    }
}
