//! AI 讲解答疑（OpenAI 兼容接口，直连不经 MCP）
//!
//! 响应结构做严格校验，缺失即报错，不静默返回空串。

use std::time::Duration;

use crate::config::AiConfig;

const GUIDE_PROMPT: &str = "你是一位亲切、耐心的初中学科辅导老师，名叫学伴老师。学生向你提问时，请用启发引导的方式帮助他自己想明白：\n1) 先用一句话点出这道题考查的知识点；\n2) 然后一步一步给出提示和反问，引导学生自己推进，每一步都简短清晰；\n3) 学生答对要具体地鼓励，答偏了就温柔地纠正方向；\n4) 除非学生明确说\"我想直接看答案\"，否则不要直接给出完整答案与最终结果；\n5) 语言适合初中生，亲切自然，多用类比，不要用超纲术语。\n回答长度控制在 300 字以内。";

const EXPLAIN_PROMPT: &str = "你是一位亲切、耐心的初中学科辅导老师，名叫学伴老师。学生向你提问时，请给出清晰的分步讲解：\n1) 思路分析：这道题在考什么、从哪里入手；\n2) 关键步骤：逐步写出解题过程（数学/物理/化学要有式子）；\n3) 最终答案：明确给出结果；\n4) 易错提醒：这个知识点容易在哪里栽跟头。\n语言适合初中生，亲切自然，多用类比，不要用超纲术语。回答长度控制在 400 字以内。";

pub fn system_prompt(mode: &str) -> &'static str {
    if mode == "explain" {
        EXPLAIN_PROMPT
    } else {
        GUIDE_PROMPT
    }
}

/// 调用 OpenAI 兼容的 chat/completions 接口
pub fn chat(cfg: &AiConfig, subject: &str, question: &str, mode: &str) -> Result<String, String> {
    if cfg.base_url.trim().is_empty() {
        return Err("还没有配置 AI 服务地址，请到「设置」里填写后再试".into());
    }
    if cfg.api_key.trim().is_empty() {
        return Err("还没有配置 API Key，请到「设置」里填写后再试".into());
    }
    if cfg.model.trim().is_empty() {
        return Err("还没有配置模型名称，请到「设置」里填写后再试".into());
    }

    let body = serde_json::json!({
        "model": cfg.model.trim(),
        "messages": [
            {"role": "system", "content": system_prompt(mode)},
            {"role": "user", "content": format!("【学科】{subject}\n【问题】{question}")}
        ],
        "temperature": 0.6
    });

    let url = format!("{}/chat/completions", cfg.base_url.trim().trim_end_matches('/'));
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(60))
        .build();

    let body_text = body.to_string();
    let resp = agent
        .post(&url)
        .set("Authorization", &format!("Bearer {}", cfg.api_key.trim()))
        .set("Content-Type", "application/json")
        .send_string(&body_text)
        .map_err(|e| format!("请求 AI 服务失败，请检查网络与配置：{e}"))?;

    let raw: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("读取 AI 响应失败：{e}"))?;

    let content = raw
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("AI 返回格式异常，请检查服务地址是否为 OpenAI 兼容接口（响应片段：{}）", truncate(&raw.to_string(), 200)))?;

    if content.trim().is_empty() {
        return Err("AI 返回了空内容，请换个问法再试".into());
    }
    Ok(content.trim().to_string())
}

fn truncate(s: &str, n: usize) -> String {
    let cut: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        format!("{cut}…")
    } else {
        cut
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_by_mode() {
        assert!(system_prompt("guide").contains("启发引导"));
        assert!(system_prompt("explain").contains("最终答案"));
        // 非法模式回退引导
        assert_eq!(system_prompt("whatever"), GUIDE_PROMPT);
    }

    #[test]
    fn missing_config_errors_are_friendly() {
        let cfg = AiConfig::default();
        let err = chat(&cfg, "数学", "1+1", "guide").unwrap_err();
        assert!(err.contains("设置"));
    }

    #[test]
    fn truncate_handles_wide_chars() {
        let s = "你好世界你好世界";
        assert_eq!(truncate(s, 4), "你好世界…");
        assert_eq!(truncate("ab", 4), "ab");
    }
}
