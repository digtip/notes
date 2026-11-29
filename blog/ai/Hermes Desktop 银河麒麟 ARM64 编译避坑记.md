---
title: "在银河麒麟 ARM64 上编译 Hermes Desktop，我踩过的七道坎"
date: 2026-11-28
status: published
original: "https://gitee.com/digtip/notes/blob/main/blog/ai/Hermes%20Desktop%20%E9%93%B6%E6%B2%B3%E9%BA%92%E9%BA%9F%20ARM64%20%E7%BC%96%E8%AF%91%E9%81%BF%E5%9D%91%E8%AE%B0.md"
tags: [Hermes, 银河麒麟, ARM64, Electron, pnpm, 源码构建, 国产操作系统]
categories: [AI工具]
description: "以 Hermes Agent v0.23.2 源码为准，复盘银河麒麟 ARM64 上 Electron 桌面端的构建入口、镜像、原生依赖、本地补丁、产物验证、沙箱和启动闪退。"
cover: "../../assets/hermes-desktop-arm64-build-blueprint-cover.png"
---

# 在银河麒麟 ARM64 上编译 Hermes Desktop，我踩过的七道坎

> **版本边界**：本文按 2026-11-28 本机源码 `f7e2898aae`、Hermes Agent `v0.23.2+853.gf7e2898.dirty`、Electron `44.10.2` 复核。早期版本中的 `package-arm64.mjs`、`package.mjs`、`publish` 脚本和 mtime 守卫已经不存在，不再作为现行步骤。
>
> **验证边界**：本次核对了当前源码、CLI 帮助和既有 ARM64 产物，没有为了写文重跑完整构建——构建会停止正在使用的 Desktop。构建命令来自当前源码；启动排障结论来自本机既有实测记录。

在一台银河麒麟 V11、飞腾 ARM64 的国产办公终端上，从源码使用 Hermes Desktop，难点并不只是“Electron 有没有 ARM64 包”。

真正容易踩空的是：拿旧教程套新源码、在打包阶段才处理 Electron 下载、升级后忘记本地补丁、只看进程数量判断性能，以及把 GPU 子进程崩溃和输入法相关崩溃混为一谈。

这篇文章按当前源码重新梳理七道坎，并附一份“旧经验为什么失效”的对照表。

## 一、环境与结论先行

| 项目 | 本次复核值 |
|---|---|
| 系统 / 架构 | 银河麒麟 V11 / aarch64 / UKUI / Wayland |
| Hermes Agent | `v0.23.2+853.gf7e2898.dirty` |
| 源码 commit | `f7e2898aae` |
| Electron | `44.10.2` |
| 源码目录 | `~/.hermes/hermes-agent` |
| 免安装产物 | `apps/desktop/release/linux-arm64-unpacked/` |
| 首选构建入口 | `hermes desktop --build-only` |

最重要的结论是：**当前版本优先走 `hermes desktop` 官方入口，不要手工拼接一套打包脚本。**

当前入口会完成依赖准备、前端构建、打包、暂存区校验和产物切换。直接修改 `package.json`、复制可执行文件或沿用旧 ARM64 包装脚本，反而容易绕开这些保护。

## 二、第一道坎：把旧命令当成当前官方构建链

### 当前推荐做法

```bash
# 国内网络可按需为 Electron 下载指定镜像
ELECTRON_MIRROR=https://npmmirror.com/mirrors/electron/ \
  hermes desktop --build-only

# 启动已构建的 Desktop
hermes desktop

# 明确跳过构建，只启动既有产物
hermes desktop --skip-build

# 源码未变化时 --build-only 可能复用产物；确需完整重建再加 --force-build
hermes desktop --force-build --build-only
```

`hermes desktop --help` 以本机安装版本为准。当前还支持 `--source`、`--force-build` 等参数，但日常构建不需要手工进入 `apps/desktop` 调用 Electron Builder。

### 当前源码实际做什么

当前实现位于：

- `hermes_cli/main_desktop.py`
- `hermes_cli/source_build.py`
- `apps/desktop/scripts/build.mjs`
- `apps/desktop/scripts/run-electron-builder.mjs`
- `apps/desktop/electron-builder.config.cjs`

打包链路可概括为：

```text
hermes desktop --build-only
  → 准备 Hermes 管理的 pnpm / Node 工具链
  → pnpm install 与前端构建
  → electron-builder --dir --publish never
  → 写入 staging 暂存目录
  → 校验后提升到 release/
  → 失败则丢弃暂存产物，保留旧版本
```

当前 `apps/desktop/package.json` 中有 `build`、`builder`、`pack`、`dist` 等脚本，**没有旧稿所写的 `publish` 脚本**。Electron Builder 配置也已集中到 `electron-builder.config.cjs`，不再依靠 `package.json` 里的 `build` 字段。

### 为什么不要改用 npm

这是 pnpm workspace。根目录锁文件、workspace 链接和原生依赖准备都按 pnpm 设计；当前 `package.json` 还明确拒绝用 npm 代替安装。

如果 shell 中的 `node --version` 与项目 `engines` 要求不同，不要仅凭这个命令判定官方入口能否工作——当前根 `package.json` 要求 Node `>=26`，Hermes 会通过 PM 准备锁定的 Node/pnpm 工具链。手工绕过它，才需要自行承担 Node 版本、锁文件和原生依赖的一致性；不要用系统里的旧 Node 直接构建当前工作树。

## 三、第二道坎：Electron 镜像设置了，仍然下载失败

旧经验常把所有下载失败都归为“打包器直连 GitHub”。当前版本要分阶段看。

### 1. Electron 运行时主要在依赖准备阶段出现

当前同架构 `--dir` 构建会复用依赖安装阶段已经展开的 Electron 运行时。镜像应在整个官方构建命令前设置，而不是只包住最后一条打包命令：

```bash
ELECTRON_MIRROR=https://npmmirror.com/mirrors/electron/ \
  hermes desktop --build-only
```

### 2. 当前 `--dir` 已减少额外工具下载

`prepare-packaging-tools.mjs` 对同架构免安装目录构建做了专门处理：

- 复用已安装的 Electron；
- 不下载 7zip；
- 不下载 icons-bundle；
- 不准备 AppImage 归档所需工具。

因此，旧版本“每次都并行下载 Electron、7zip、icons-bundle”的描述已不适用于当前 `--dir` 路径。

如果改打 AppImage、deb 等格式，相关工具下载会重新出现，需要单独处理 `ELECTRON_BUILDER_BINARIES_MIRROR`、代理和缓存，不能把免安装目录的经验直接外推。

### 3. 不要硬编码 GitHub 的 Base64 下载地址

GitHub Release 的重定向地址和签名参数会变化。把抓包得到的 Base64 URL 写进教程，很快就会失效，也会掩盖真正的下载阶段。

优先级应该是：**官方入口 → 正确镜像 → 缓存与日志 → 再判断具体失败资源。**

## 四、第三道坎：ARM64 原生模块没有准备好

ARM64 构建失败不一定出在 Electron 主程序，也可能出在 esbuild、node-pty 等带平台二进制的依赖。

当前 Hermes 已针对一类常见错误加入诊断：日志同时出现 `@esbuild/... could not be found` 或 `ignore-scripts` 时，会提示检查平台 optional dependency 和 pnpm 的脚本开关。

先检查：

```bash
pnpm config get ignore-scripts
```

如果确实禁用了依赖脚本，应恢复项目所需设置，再按官方入口重新准备依赖。不要只看最末尾一行 `ERR_PNPM_RECURSIVE_EXEC_FIRST_FAIL`，真正的平台包错误通常在更前面。

也不要把 Python 的 `onnxruntime`、`tokenizers` 或 cryptography 源码编译经验混入 Desktop 构建主线：它们不是当前 `hermes desktop --build-only` 的 Electron 打包步骤。

尤其不建议用下面这类命令“凑齐”依赖：

```bash
# 不推荐：跳过依赖解析，可能制造版本不匹配
pip install --no-deps your-package.whl
```

如果确实在配置 Hermes 的 Python 可选功能，应单独核对 Python 版本、wheel 标签和完整依赖树，并运行对应功能测试。

## 五、第四道坎：升级后源码补丁没丢，产物里却没有

本机长期保留两处**个性化修改**，但它们不是所有当前版本用户的构建前提：

1. `apps/desktop/electron/main.ts`：本地显示兼容性补丁；
2. `apps/desktop/src/styles.css`：界面字号调整。

当前版本应先尝试官方能力：`desktop.disable_gpu`、`desktop.ozone_platform_hint`，以及“设置 → 外观”中的“界面缩放”和“聊天文字大小”。强制 X11 还可能影响输入法候选窗和合成器快捷键，不能当作通用 ARM64 修复。只有官方选项不能满足本机需求时，才继续维护源码补丁。

升级后不要只执行 `git diff`，还要验证**最终打包产物**。

```bash
cd ~/.hermes/hermes-agent/apps/desktop/release/linux-arm64-unpacked/resources

# 主进程补丁是否进入产物
grep -nE 'disableHardwareAcceleration|disable-gpu-compositing|ozone-platform-hint' \
  app.asar.unpacked/dist/electron-main.mjs

# 不再写死 index-*.css：检查完整属性，而非只搜一个常见数值
grep -rlE -- '--dt-base-size:[[:space:]]*1\.125rem' \
  app.asar.unpacked/dist/assets/
```

当前主进程产物位于 `app.asar.unpacked/dist/electron-main.mjs`，不是旧教程中的 `app.asar.unpacked/electron/main.js`。

`disableHardwareAcceleration` 等符号上游本身也存在，**出现次数为 1 并不能证明本地补丁生效**。应对照 `git diff` 检查补丁特有的完整语句及上下文；更稳妥的做法是先把本地补丁提交，再核对构建凭据中的 commit。`dirty: true` 也只表示生成凭据时有已跟踪文件修改，不能证明具体包含哪项补丁。

补丁插入位置也不能只记行号。Electron 的 `app.commandLine` 设置必须发生在 app ready 之前；上游 import 调整后，应重新阅读初始化顺序，而不是机械粘贴到文件末尾。

## 六、第五道坎：产物路径、入口文件与“是否最新”判断错误

### 先看实际产物，不背旧目录名

```bash
cd ~/.hermes/hermes-agent/apps/desktop/release/linux-arm64-unpacked

test -x ./Hermes && echo "可执行文件存在"
file ./Hermes
stat -c '%A %U:%G %n' ./chrome-sandbox

test -f resources/app.asar
test -f resources/app.asar.unpacked/dist/electron-main.mjs
```

当前既有 ARM64 产物的主程序是 `Hermes`。启动器同时兼容 `hermes` 和 `Hermes` 候选名，因此不要为了“修正大小写”手工复制文件。

### 当前不是简单的 mtime 守卫

旧稿所称的 `package.mjs::stamped()` 已不存在。当前 `_desktop_build_needed()` 会检查：

- 可执行文件是否存在；
- renderer 引用到的 hash 模块是否缺失；
- node-pty 原生二进制是否缺失；
- 源码与构建凭据是否匹配。

当前打包还采用 staging → verify → promote 的方式。构建失败不应再靠“手工改 mtime”或“复制半个 release 目录”恢复，而应保留日志并重新走官方构建。

## 七、第六道坎：把 Chromium 沙箱和 GPU 沙箱混为一谈

这是两个不同层面：

| 名称 | 作用 | 常见处理 |
|---|---|---|
| Chromium SUID / user-namespace sandbox | 操作系统级进程隔离 | 优先 setuid helper 或可用 user namespace |
| GPU sandbox | GPU 子进程沙箱 | 特定驱动故障时才评估 `--disable-gpu-sandbox` |

当前启动器会先检查 `chrome-sandbox` 是否为 root 所有的 `4755` 普通文件；如果不是，会探测 user-namespace 沙箱。两者都不可用时，才需要管理员配置 helper：

```bash
# 先核对路径，确认它是刚构建产物中的普通文件
cd ~/.hermes/hermes-agent/apps/desktop/release/linux-arm64-unpacked
stat ./chrome-sandbox

sudo chown root:root ./chrome-sandbox
sudo chmod 4755 ./chrome-sandbox
```

不要把 `chmod 4755` 复制到来源不明的目录，也不要把 `--no-sandbox` 写成所有 ARM64 机器的默认启动参数。`--no-sandbox` 影响的是 Chromium 全局沙箱，并非“只关闭 renderer 沙箱”，只应作为明确了解风险后的临时诊断或官方自动回退。

当前 Electron 主程序已能识别特定的 Linux GPU 子进程沙箱启动失败，并以 `--no-sandbox` 自动重启一次；回退标记按应用版本保存，升级后会重新探测。正常验收应先走 `hermes desktop`，直接运行打包二进制只用于排除启动器差异后的诊断。仅凭 `error_code=1002` 不能确定是 SUID、user namespace、AppArmor 还是 GPU 驱动问题。

本机历史配置还针对 **GPU 子进程 sandbox 初始化失败**追加过单个参数：

```yaml
desktop:
  electron_flags: [--disable-gpu-sandbox]
```

行内列表同时方便 Python 启动器和打包应用自身的窄 YAML 读取器解析。这个参数只针对 GPU 进程，不是上游默认，也不等于全局关闭 Chromium 沙箱；当前版本应先让自动回退工作，手工参数只保留给有日志依据的本机诊断。

## 八、第七道坎：窗口闪退就继续堆启动参数

“启动后崩溃”至少要先分成两类。

| 判据 | GPU 子进程失败 | xkb / 输入法上下文崩溃 |
|---|---|---|
| 典型信号 | `SIGTRAP` | `SIGSEGV` |
| 关键日志 | `GPU process isn't usable`、`error_code=1002` | `xkb_state_update_mask` |
| 发生时机 | 启动早期，窗口可能尚未出现 | 主窗口已出现后数秒 |
| 排查方向 | GPU 驱动、sandbox、Ozone 参数 | fcitx5、其他输入法进程、IM 上下文 |
| 处理思路 | 精准调整 GPU sandbox / 显示配置 | 清理并重启输入法，不继续堆 GPU 参数 |

基础取证：

```bash
# 应用日志
grep -E 'gateway is ready|win=main|FATAL|GPU process|xkb' \
  ~/.hermes/logs/desktop.log | tail -80

# 有 PID 时读取系统转储；不要只看 Crashpad 的 minidump 文件
coredumpctl info 12345  # 将 12345 替换为实际崩溃进程 PID
```

本机记录中，强制 X11 的本地补丁并不适用于所有后续场景：某一类内层 Wayland 窗口故障下，X11 覆盖反而会触发另一条崩溃路径。因此应把“构建补丁”“GPU 参数”“输入法运行时状态”分别验证，不能打包成一组通用参数。

Wayland 下 `wmctrl -l` 看不到窗口也不能单独证明启动失败。应结合 Desktop 日志、进程树和系统转储判断。

## 九、旧稿与当前源码对照

| 旧写法 | 当前结论 |
|---|---|
| `apps/desktop/package.json` 的 `publish` 脚本 | 当前不存在；使用 `build` / `builder` 或官方 CLI |
| `scripts/package.mjs`、`package-arm64.mjs` | 当前不存在 |
| `scripts/install-and-build.sh` 做 ARM64 产物复制 | 不是当前入口；使用 `hermes desktop` |
| `hermes_cli/desktop_cmd.py` | 当前主要实现已拆到 `hermes_cli/main_desktop.py` 等模块 |
| `package.mjs::stamped()` 的 mtime 判断 | 已不存在；当前检查源码凭据和产物完整性 |
| 手工把 `hermes` 改成 `Hermes` | 不需要；当前启动器兼容候选名 |
| GitHub Base64 长链接 | 不可复用，应设置镜像并看具体下载阶段 |
| 默认追加 `--no-sandbox` | 不推荐；优先正确沙箱 |
| Python `onnxruntime --no-deps` | 不属于当前 Desktop 构建主线，且有依赖风险 |
| `app.asar.unpacked/electron/main.js` | 当前为 `app.asar.unpacked/dist/electron-main.mjs` |
| `dist/assets/index-*.css` | 当前应搜索整个 assets 目录，不能写死前缀 |

这份对照也解释了为什么“以前这样编成功”不等于“今天仍应照抄”。Hermes 上游变化很快，构建文章必须绑定 commit 和源码路径。

## 十、构建后的最小验收清单

```bash
# 1. 版本与提交
hermes --version
cd ~/.hermes/hermes-agent
git log -1 --format='%H %ad %s' --date=iso
git status --short

# 2. 产物存在且架构正确
file apps/desktop/release/linux-arm64-unpacked/Hermes
test -f apps/desktop/release/linux-arm64-unpacked/resources/app.asar

# 3. 构建来源；dirty 不能证明具体包含哪项补丁
jq '{commit,dirty,source,builtAt}' apps/desktop/build/install-stamp.json

# 4. 本地补丁进入最终产物
grep -nE 'disableHardwareAcceleration|disable-gpu-compositing|ozone-platform-hint' \
  apps/desktop/release/linux-arm64-unpacked/resources/app.asar.unpacked/dist/electron-main.mjs

# 5. 启动后看就绪与崩溃证据
grep -E 'gateway is ready|win=main|FATAL|GPU process|xkb' \
  ~/.hermes/logs/desktop.log | tail -80
```

`git status` 中的 `M` 只代表工作树相对 HEAD 有修改，不代表这些修改已经提交，也不代表它们应被上游合并。公开经验时应把“本地定制”“上游已有功能”“个人推断”分开。

本次不引用旧稿中的“构建总耗时”“峰值核数”和“内存 ≈ CPU% × 核心数”数据：现有素材没有完整采样记录，而且 CPU% 还可能包含 I/O wait，不能这样直接换算。需要性能结论时，应重新用 `/usr/bin/time -v`、独立 CPU 采样和内存高水位测量。

## 结语

在银河麒麟 ARM64 上源码使用 Hermes Desktop，真正可复用的不是一组越来越长的启动参数，而是四个判断：

1. **以当前 commit 的官方入口为准**，不拿旧文件路径套新源码；
2. **先定位失败阶段**，再处理镜像、原生依赖或本地补丁；
3. **验证最终产物**，不只看源码和构建退出码；
4. **用信号和堆栈区分闪退**，不把 sandbox、GPU 与输入法故障混成一类。

官方构建链已经解决了旧版本不少问题。剩下的国产平台适配，应该做小而明确的补丁，并给每一次绕过都留下验证和退出路径。

## 参考资料

- [Hermes Agent 官方仓库](https://github.com/NousResearch/hermes-agent)
- [Hermes Agent 官方文档](https://hermes-agent.nousresearch.com/docs/)
- 本机复核源码：`hermes_cli/main_desktop.py`
- 本机复核源码：`apps/desktop/scripts/run-electron-builder.mjs`
- 本机复核源码：`apps/desktop/scripts/prepare-packaging-tools.mjs`
- 本机复核源码：`apps/desktop/electron-builder.config.cjs`

---

*实测环境：银河麒麟 V11 / 飞腾 ARM64 / UKUI / Wayland；源码复核：2026-11-28。*

原文链接：<https://gitee.com/digtip/notes/blob/main/blog/ai/Hermes%20Desktop%20%E9%93%B6%E6%B2%B3%E9%BA%92%E9%BA%9F%20ARM64%20%E7%BC%96%E8%AF%91%E9%81%BF%E5%9D%91%E8%AE%B0.md>
