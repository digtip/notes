//! 内置内容种子：英语高频词、初中常考古诗文、跨学科知识点
//!
//! 首次启动写入 SQLite；按 (牌组, 正面) 幂等去重，可随时补种。

use serde::Deserialize;

use crate::db::Database;
use crate::error::Result;

#[derive(Deserialize)]
struct WordEntry {
    w: String,
    pos: String,
    zh: String,
}

#[derive(Deserialize)]
struct WordsFile {
    word: Vec<WordEntry>,
}

#[derive(Deserialize)]
struct PoemEntry {
    title: String,
    author: String,
    dynasty: String,
    text: String,
}

#[derive(Deserialize)]
struct PoemsFile {
    poem: Vec<PoemEntry>,
}

#[derive(Deserialize)]
struct KnowledgeEntry {
    subject: String,
    front: String,
    back: String,
}

#[derive(Deserialize)]
struct KnowledgeFile {
    item: Vec<KnowledgeEntry>,
}

/// (牌组, 正面, 背面, 备注)
pub fn builtin_rows() -> Result<Vec<(String, String, String, String)>> {
    let mut rows: Vec<(String, String, String, String)> = Vec::new();

    let words: WordsFile = toml::from_str(include_str!("../data/english_words.toml"))
        .map_err(|e| crate::error::Error::Config(format!("英语词库解析失败: {e}")))?;
    for w in words.word {
        rows.push((
            "英语词汇".to_string(),
            w.w,
            format!("{}. {}", w.pos, w.zh),
            "初中高频词".to_string(),
        ));
    }

    let poems: PoemsFile = toml::from_str(include_str!("../data/poems.toml"))
        .map_err(|e| crate::error::Error::Config(format!("古诗文库解析失败: {e}")))?;
    for p in poems.poem {
        rows.push((
            "古诗文".to_string(),
            format!("《{}》 · {}（{}）", p.title, p.author, p.dynasty),
            p.text,
            "常考默写篇目".to_string(),
        ));
    }

    let knowledge: KnowledgeFile = toml::from_str(include_str!("../data/knowledge.toml"))
        .map_err(|e| crate::error::Error::Config(format!("知识点库解析失败: {e}")))?;
    for k in knowledge.item {
        rows.push(("知识点".to_string(), k.front, k.back, k.subject));
    }

    Ok(rows)
}

/// 首次启动播种；返回新增条数
pub fn ensure_seeded(db: &Database) -> Result<i64> {
    let rows = builtin_rows()?;
    db.seed_cards(&rows)
}
