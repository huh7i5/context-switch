# ContextSwitch

面向“一心多用”开发者的极简本地多上下文实时监控与提醒仪表盘。

同时开着多个 AI 编程对话与项目时，很容易忘记哪个线程还在跑、哪个已经跑完在等你点确认、或者切回来忘了下一步要改什么。ContextSwitch 以零第三方依赖的方式自动监听本机主流 Agent 会话状态，通过桌面置顶悬浮条与浏览器驾驶舱提供即时提醒。

[English](README.md) | 中文文档

## 核心特性

- **零依赖开箱即用**：基于 Python 3.10+ 标准库（HTTP/SSE 服务端 + `tkinter` 桌面置顶浮窗），无需安装 Electron 或大量第三方包。
- **自动识别本机多路对话状态（纯本地只读尾读）**：
  - **Antigravity**：增量读取 `~/.gemini/antigravity/brain/*/logs/transcript.jsonl`，识别正在执行的工具步骤与等待确认的回复。
  - **Claude Code**：增量读取 `~/.claude/projects/**/*.jsonl`，识别会话标题、`tool_use` / `end_turn` 状态及费用信息。
  - **Codex CLI**：增量读取 `~/.codex/sessions/**/*.jsonl`，识别工具运行与 `task_complete` 摘要。
  - **本地 Git 仓库**：一键添加本地项目目录，实时显示分支名、未提交修改数与最新提交。
  - **通用 Webhook / CLI 通知**：通过 `POST /api/events` 或命令行 `notify` 接入任意自定义脚本或 Hook。
- **桌面置顶悬浮条（Floating HUD）**：仅 `372 x 34` 像素的无边框半透明置顶条，实时展示 `RUN` / `WAIT` 数量与当前最需关注的会话名，单击唤起驾驶舱。
- **状态翻转与超时催办提醒**：当任意 `RUNNING` 会话转为 `WAITING` 时自动响起提示音并弹出系统桌面通知；超过设定分钟数未点击 `Ack` 自动标记超时提醒。
- **单行断点便签与交接摘要**：随时记录一行 `NEXT` 下一步备注，或一键复制结构化上下文摘要粘贴到新对话。

## 快速开始

```bash
git clone https://github.com/huh7i5/context-switch.git
cd context-switch

# 同时启动桌面悬浮条与浏览器驾驶舱（默认 http://127.0.0.1:4789）
python -m context_switch --open
```

常用启动参数：

```bash
# 仅启动 Web 驾驶舱（无桌面悬浮条）
python -m context_switch --web-only --open

# 使用脱敏模拟数据预览效果
python -m context_switch --demo --open
```

Windows 用户也可直接双击 `start_context_switch.bat` 启动。

## 推送自定义状态事件（Hook / 脚本）

```bash
python -m context_switch notify \
  --id "build-worker" \
  --title "API 集成测试" \
  --status waiting \
  --progress "42 项测试全部通过，等待合并"
```

## 隐私与安全

- 服务严格绑定在 `127.0.0.1`，纯本机运行，不上传任何代码、对话内容或统计数据。
- 所有置顶、备注、隐藏与已读状态均保存在本机 `~/.context-switch/state.json`，不会写入你的代码仓库。

## 开源协议

MIT
