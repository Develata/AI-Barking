---
name: ai-barking-workflow
description: >-
  End-to-end editorial, fact-checking, card/cover rendering, cross-family review,
  and publishing workflow for an AI 吠点 (AI-Barking) issue. Activate when creating,
  researching, drafting, reviewing, rendering cards/covers for, or publishing an
  AI-Barking news issue in this repository.
---

# AI 吠点制作与发布入口

薄入口，不重复规则；细节以仓库内文件为准。

1. 读 [AGENTS.md](../../../AGENTS.md)：交付格式与开工入口。
2. 跑 `barking status <期次目录>`（开新一期先 `barking dedup`）：它报出当前阶段与下一步命令。`barking` 即 `cargo run --release --manifest-path tools/barking/Cargo.toml --`。
3. 读 [docs/workflow/harness.md](../../../docs/workflow/harness.md) 第 6 节本阶段那张卡片，按它点名的 [EDITORIAL.md](../../../EDITORIAL.md) 小节与模板做；一阶段一个新会话。

红线：

- 复核方与主执行方不同模型家族、不带本期上下文（harness.md 第 1 节）；降级须在 `sources/fact-check.md` 注明并告知 Develata。
- 自述回报不算验收；不调用 `rm` 删临时复核或取证文件；交付终审前 `barking lint` 0 个错误、`barking publish-check` 全过。
