# 九维图灵 · Prompt 润色器 (`TuringPrompt`)

基于 **Lauren Tan（土豆姐 / `@poteto`）** 使用 AI Coding Agent 的实战心法提炼而成的轻量 Windows 桌面 Prompt 润色悬浮插件。

- **输入简单草稿 → 一键按土豆姐思想润色为高密度可执行 Prompt**
- **点击「参考 ···」原地向下展开真实溯源出处**（具体哪条 X 推文 / 哪期播客 / 哪篇博客）
- **多后端自由切换**：支持 DeepSeek / 硅基流动 / OpenAI / 本地 Ollama / 自定义兼容 API，以及本地 `codex` / `agy` / `claude` CLI

## 并行开发架构

本项目拆分为 3 个共享同一契约的并发模块（对应 GitHub Issues）：
- **Track 1 (#1)** [知识库与演示](data/knowledge.json) · [调研溯源](docs/sources.md) · [防幻觉契约与离线测试](docs/contract.md)
- **Track 2 (#2)**：Tauri v2 Windows 桌面壳与九维图灵磨砂玻璃 UI
- **Track 3 (#3)**：Rust 本地 AI 多后端执行引擎（API + 本地 CLI）

---
*九维图灵出品 · 思想源自 Lauren Tan (@poteto)*
