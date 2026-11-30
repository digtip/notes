# 学伴 StudyMate 🎒

给自己家初中生做的**本地学习辅助桌面应用**：错题本、间隔记忆复习、学习计划打卡（番茄钟）、学科速查、AI 讲解答疑——一个软件全包。

> 🔒 **隐私承诺**：所有学习数据（错题、卡片、任务、记录）都保存在这台电脑的本地 SQLite 数据库中，**不上传任何服务器**；AI 问答仅在配置后直连你选择的 AI 服务。

## ✨ 功能

| 模块 | 说明 |
|------|------|
| 📅 今日 | 数据面板（待复习 / 任务 / 专注 / 未掌握错题）、今日任务清单、番茄专注计时、本周专注图表、连续学习天数 🔥 |
| 📕 错题本 | 录入错题（学科/题目/我的答案/正确答案/标签/出处/错因），筛选与搜索，重练自评（对→+3/+7/+15 天，错→明天再来），一键转复习卡，一键问 AI |
| 🔄 复习 | 间隔记忆（简化 SM-2 遗忘曲线）：忘记/模糊/认识三档自评，自动排期；内置 **164 个英语高频词、26 篇常考古诗文、42 条跨学科知识点**；支持自定义卡片、暂停/删除、恢复内置 |
| 📚 速查 | 数学公式 / 物理常数公式 / 化学（相对原子质量、化合价口诀、沉淀、金属活动性）/ 英语九大时态 / 54 个不规则动词 / 古诗文全文 |
| 💡 问 AI | 接入 OpenAI 兼容接口（豆包 / DeepSeek / Kimi / 通义等均可）；**引导模式**启发思考不轻易给答案，**讲解模式**分步讲解含答案 |
| ⚙️ 设置 | AI 服务配置与连接测试，数据一键导出/导入（JSON 备份） |

## 📦 预编译成品

- 仓库 [`releases/`](releases/) 目录：单文件 `studymate-v0.1.0.exe`（14.5MB），Windows 10/11 下载后双击即用、无需安装
- Gitee 发行版（Release）页：提供同版本 exe 附件下载，方便不动手源码直接取用

自行从源码构建见下方命令。多平台（Linux/macOS）产物支持见 [更新日志 Roadmap](CHANGELOG.md)。

## 🛠 技术栈

- **Rust + Tauri 2** 桌面应用（与 SemTap / SecTermAudit 同技术栈）
- **SQLite**（rusqlite bundled，WAL 模式）本地数据
- 前端：原生 HTML/CSS/JS 单页（无构建依赖，`withGlobalTauri` 直调命令）
- AI：ureq 同步直调 OpenAI 兼容 `chat/completions`（`spawn_blocking` 不阻塞 UI）
- 间隔记忆：简化 SM-2（难度系数 + 递增间隔）

## 🚀 开发与构建

```bash
# 开发运行
npm install
npm run dev          # tauri dev

# 质量（CI 同款门禁）
npm run clippy       # cargo clippy --workspace -- -D warnings
npm run test         # cargo test --workspace
npm run fmt

# 打包安装程序
npm run build        # tauri build（NSIS / MSI）
```

要求：Rust stable、Node 18+。当前预编译成品仅 Windows（10/11，自带 WebView2）；Linux/macOS 支持见 [Roadmap](CHANGELOG.md)。

## 🤖 配置 AI（家长操作一次）

打开「设置」页：

1. **服务地址 Base URL**：OpenAI 兼容接口根地址，例如
   - 豆包：`https://ark.cn-beijing.volces.com/api/v3`
   - DeepSeek：`https://api.deepseek.com`
2. **API Key**：从对应平台控制台获取（注意保管，仅保存在本机）
3. **模型名称**：以平台控制台展示为准（如 `doubao-seed-1-6`、`deepseek-chat`）
4. 保存 → **测试连接** 显示"连接成功"即可使用

不配置 AI 也不影响其他所有功能。

## 💾 数据位置与备份

- 数据库：系统应用数据目录 `studymate.db`（Windows：`%APPDATA%\com.studymate.desktop\`）
- AI 配置：同目录结构的 config 目录 `ai-config.toml`
- 「设置 → 数据备份」可导出全部数据为 JSON；换机/重装后导入即恢复（导入为覆盖式）

## 📁 项目结构

```
StudyMate/
├── src/                    # 前端（静态单页）
│   ├── index.html          #   应用壳：侧边栏 + 六大视图
│   ├── css/app.css
│   └── js/                 #   app.js 核心 + 6 个视图模块
└── src-tauri/
    ├── src/
    │   ├── lib.rs          # 应用入口、状态、命令注册
    │   ├── commands.rs     # 27 个 Tauri 命令
    │   ├── db.rs           # SQLite 数据层（含 5 组单元测试）
    │   ├── srs.rs          # 间隔记忆算法（含 5 组单元测试）
    │   ├── ai.rs           # OpenAI 兼容客户端 + 引导/讲解提示词
    │   ├── seed.rs         # 内置内容播种（幂等）
    │   └── models.rs / config.rs / error.rs
    ├── data/               # 内置内容（TOML）：英语词库 / 古诗文 / 知识点
    └── tauri.conf.json     # 已配置 CSP（script-src 'self'，无内联脚本）
```

## 📝 说明与约定

- 内置古诗文/知识点内容以现行教材通行版本为准，鼓励在「复习→管理卡片库」中增删调整为孩子教材的实际要求；
- 英语词表未附音标，重点是"认读 + 词义"，需要音标可在自定义卡片中补充；
- 前端在无 Tauri 环境时自动进入**浏览器预览模式**（模拟数据），方便纯浏览器打开看界面；
- 若升级后遇到页面资源加载异常，可尝试放宽 `tauri.conf.json` 中的 CSP（v0.1.0 未见此问题）。

## 📋 更新日志

版本迭代记录见 [CHANGELOG.md](CHANGELOG.md)（含 v0.1.0 完整变更清单与多平台构建 Roadmap）。

## License

MIT

> AI生成
