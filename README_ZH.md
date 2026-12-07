# ContextSwitch

面向“一心多用”开发者的极简本地多上下文实时监控与提醒仪表盘。

[![CI](https://github.com/huh7i5/context-switch/actions/workflows/ci.yml/badge.svg)](https://github.com/huh7i5/context-switch/actions/workflows/ci.yml)
![Python 3.10+](https://img.shields.io/badge/python-3.10%2B-3b82f6?style=flat-square)
![Zero Dependencies](https://img.shields.io/badge/dependencies-zero-10b981?style=flat-square)
[![License: MIT](https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square)](LICENSE)

[English](README.md) | 中文文档

同时开着多个 AI 编程对话与项目时，很容易忘记哪个线程还在运行、哪个已经完成在等你确认、或者切回来时忘了下一步要改什么。ContextSwitch 以零第三方依赖的方式监听本机主流 Agent 会话状态，通过桌面置顶悬浮条与浏览器驾驶舱提供即时提醒与轻量交接记录。

![ContextSwitch 桌面置顶悬浮插件预览](docs/assets/hud-demo.png)

![ContextSwitch Web 驾驶舱预览](docs/assets/cockpit-demo.png)

## 为什么需要 ContextSwitch？

- **优先级一目了然**：自动按 `ERROR`、置顶 `WAITING`、`WAITING`、`RUNNING` 排序，先处理最需要人工确认的会话。
- **零依赖、纯标准库**：仅依赖 Python 3.10+ 标准库（`ThreadingHTTPServer` + SSE + `tkinter`），无需 Electron 或任何外部依赖包。
- **安全演示模式**：通过 `--demo` 使用脱敏模拟数据预览完整界面，无需触碰真实项目日志。

## 核心特性

- **自动识别本机多路对话状态（纯本地只读尾读）**：
  - **Antigravity**：增量读取 `~/.gemini/antigravity/brain/*/logs/transcript.jsonl`，识别正在执行的工具步骤与等待确认的回复。
  - **Claude Code**：增量读取 `~/.claude/projects/**/*.jsonl`，识别会话标题、`tool_use` / `end_turn` 状态及费用信息。
  - **Codex CLI**：增量读取 `~/.codex/sessions/**/*.jsonl`，识别工具运行与 `task_complete` 摘要。
  - **本地 Git 仓库**：一键添加本地项目目录，实时显示分支名、未提交修改数与最新提交。
  - **通用 Webhook / CLI 通知**：通过 `POST /api/events` 或命令行 `notify` 接入任意自定义脚本或 Hook。
- **苹果白桌面灵动岛悬浮插件（Rust 原生 Win32 + GDI+，默认收起胶囊 ↔ 点击展开双栏 Bento 面板）**：启动即安静悬浮在屏幕顶部，**不会强制弹出浏览器网页**。默认呈 `320 x 40` 像素纯净白灵动岛胶囊，单文件可执行程序约 `800 KB`，收起态仅占约 `2.6 MB` 专用内存（约 `14 MB` 工作集），零 OpenGL/GPU 驱动负载；以多颗状态圆点直观代表正在运行/等待中的任务（**绿色 = Running 运行中**、**苹果蓝 = Waiting 待确认**、**红色 = Error**，无黄色警告），悬停圆点可预览品牌图标与任务名，点击胶囊即可展开 `812 x 456` 像素双栏 Bento 桌面面板（内置 Antigravity / Codex / Claude Code / Git / Hook 原生矢量 Logo，支持 `All | Wait | Run | Pin` 筛选、`Ack` / `Ack All`、`Pin`、内联 `NEXT` 便签、**45%-100% 磨砂透明度自定义**、**EN / 简体中文双语切换**、交接摘要复制、原生 `+Repo` 选目录及深浅外观切换）。
- **深浅双色苹果视觉主题**：默认深空曜石磨砂主题，支持顶栏一键切换浅色极简模式并记住偏好。
- **状态翻转与超时催办提醒**：当任意 `RUNNING` 会话转为 `WAITING` 时自动响起提示音并触发桌面/浏览器通知（Windows 下通过浏览器通知与进程内提示音实现，不拉起隐藏 PowerShell 子进程）；超过设定分钟数（默认 `15` 分钟）未点击 `Ack` 自动标记超时提醒。
- **单行断点便签与交接摘要**：随时记录一行 `NEXT` 下一步备注，或一键复制结构化上下文摘要粘贴到新对话。

### 交互流程动图与浅色主题预览

![ContextSwitch 交互流程演示](docs/assets/demo-cockpit.gif)

![ContextSwitch 浅色极简模式预览](docs/assets/cockpit-light-demo.png)

## 支持的数据源

| 数据源 | 界面标签 | 识别方式 |
| --- | --- | --- |
| Antigravity | `AGY` | 只读尾读 `~/.gemini/antigravity/brain/*/logs/transcript.jsonl` |
| Claude Code | `CLAUDE` | 只读尾读 `~/.claude/projects/**/*.jsonl` |
| Codex CLI | `CODEX` | 只读尾读 `~/.codex/sessions/**/*.jsonl` |
| 本地 Git 仓库 | `GIT` | 监控已添加仓库的当前分支、未提交文件数与最新提交 |
| 自定义 Hook / CLI | `HOOK` | `POST /api/events` 或 `python -m context_switch notify` |

## 安装与快速开始

### 下载桌面安装包（免 Python 环境，开箱即用）

直接前往 [GitHub Releases](https://github.com/huh7i5/context-switch/releases) 下载（原生 Rust 单文件发行版，免 Python 与额外运行时环境）：
- **Windows 安装向导**：`ContextSwitch-Setup-0.4.4-win64.exe`（支持桌面快捷方式、可选开机自启与标准卸载）；
- **便携压缩包**：`ContextSwitch-0.4.4-win64-portable.zip`（解压后双击 `ContextSwitch.exe` 直接运行）。

双击 `ContextSwitch.exe` 直接启动桌面悬浮插件（默认不弹网页，仅在浮窗内手动点击 `Web` 或传入 `--open` 时打开浏览器）；重复双击会自动唤醒并前置桌面悬浮插件。

### 直接源码运行

```bash
git clone https://github.com/huh7i5/context-switch.git
cd context-switch

# 直接启动桌面悬浮插件
python -m context_switch
```

### 安装为本地命令

```bash
pip install git+https://github.com/huh7i5/context-switch.git
context-switch
```

### 常用启动参数

```bash
# 启动桌面悬浮插件的同时打开浏览器驾驶舱
python -m context_switch --open

# 仅启动 Web 驾驶舱（无桌面悬浮插件）
python -m context_switch --web-only --open

# 使用脱敏模拟数据预览效果
python -m context_switch --demo

# 指定自定义本地端口（默认 4789）
python -m context_switch --port 4890
```

Windows 源码用户也可直接双击 `start_context_switch.bat` 启动。

## 推送自定义状态事件（Hook / 脚本）

```bash
python -m context_switch notify \
  --id "build-worker" \
  --title "API 集成测试" \
  --status waiting \
  --progress "42 项测试全部通过，等待合并"
```

或者直接向 `http://127.0.0.1:4789/api/events` 发送 JSON POST 请求（`status` 支持 `running`、`waiting`、`idle`、`error`）。

## 隐私、架构与配置说明

- **100% 本地运行**：服务端严格绑定在 `127.0.0.1`，不上传任何代码、对话内容或统计数据。
- **只读扫描机制**：各 Watcher 仅读取日志头尾片段，并通过 `(mtime, size)` 缓存避免重复解析。
- **状态数据隔离**：所有置顶、隐藏、备注、自定义标题、监听仓库列表与已读时间戳均保存在 `~/.context-switch/state.json`，不会写入你的代码仓库。
- **可调偏好项**（可在驾驶舱 `Prefs` 面板或 `state.json` 中调整）：
  - `sound`（默认 `true`）：状态翻转提示音。
  - `toast`（默认 `true`）：系统桌面气泡通知。
  - `stale_minutes`（默认 `15`，范围 `1-240`）：超时未处理标记与催办阈值。
  - `show_subagents`（默认 `false`）：是否展示识别到的子代理会话。
  - `poll_seconds`（默认 `2.0`，范围 `1.0-30.0`）：后台轮询间隔。

## 参与贡献与更新日志

欢迎提交 Issue 与 Pull Request：本地开发规范与新增 Watcher 接入指南请查看 [CONTRIBUTING.md](CONTRIBUTING.md)，版本变更记录请查看 [CHANGELOG.md](CHANGELOG.md)。

## 开源协议

[MIT](LICENSE)
