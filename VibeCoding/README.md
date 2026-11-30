# Vibe Coding 实战代码

这里保存文章配套的通用脱敏项目。每个项目使用独立目录，源码、页面、测试和运行说明都放在自己的目录内，不与其他项目混放。

| 项目目录 | 用途 |
|---|---|
| [`local-whitelist/`](local-whitelist/) | 本地白名单管理系统：批量导入、查重、维护、导出与备份 |
| [`teleagent-im-notify/`](teleagent-im-notify/) | TeleAgent 长任务完成通知：向 ais 投递队列写一条 proactive 投递，由官方适配器推送到微信/企微/飞书等 IM；含技能定义与跨平台安装脚本 |
| [`StudyMate/`](StudyMate/) | 学伴 StudyMate：Rust + Tauri 2 初中生学习辅助桌面应用（错题本、间隔记忆复习、计划打卡、学科速查、AI 讲解），release 产出 14.5MB 单文件 exe；四篇 Vibecoding 全程示范教程见 `StudyMate/docs/vibecoding-tutorial/`，项目演化史完整保留在 git 提交历史中 |

运行某个项目时，先进入对应项目目录，再阅读其中的 `README.md`。真实业务数据、自动生成的数据文件和备份不得提交到公开仓库。
