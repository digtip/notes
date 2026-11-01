//! AI 服务配置（保存在应用配置目录的 ai-config.toml）

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AiConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub mode: String,
}

impl AiConfig {
    pub fn normalized_mode(&self) -> &'static str {
        if self.mode == "explain" {
            "explain"
        } else {
            "guide"
        }
    }
}

fn config_path(dir: &Path) -> std::path::PathBuf {
    dir.join("ai-config.toml")
}

pub fn load(dir: &Path) -> AiConfig {
    match std::fs::read_to_string(config_path(dir)) {
        Ok(text) => match toml::from_str::<AiConfig>(&text) {
            Ok(cfg) => cfg,
            Err(e) => {
                tracing::warn!("AI 配置文件解析失败，使用默认配置: {e}");
                AiConfig::default()
            }
        },
        Err(_) => AiConfig::default(),
    }
}

pub fn save(dir: &Path, cfg: &AiConfig) -> Result<()> {
    let text = toml::to_string_pretty(cfg)
        .map_err(|e| Error::Config(format!("序列化配置失败: {e}")))?;
    std::fs::create_dir_all(dir)?;
    std::fs::write(config_path(dir), text)?;
    Ok(())
}
