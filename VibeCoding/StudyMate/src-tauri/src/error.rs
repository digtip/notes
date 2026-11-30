//! 统一错误类型

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("数据库错误: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("序列化错误: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("配置错误: {0}")]
    Config(String),

    #[error("数据不存在: {0}")]
    NotFound(String),

    #[error("无效操作: {0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, Error>;
