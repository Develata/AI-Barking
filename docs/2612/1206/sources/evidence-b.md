# 1206 B 组取证：OpenRouter 真实会话成本 DeepSeek 对 Claude

执行方：Antigravity（Gemini 家族）。取证时间 2026-12-07 22:59 至 2026-12-07 23:12（北京时间 UTC+8，下同；原始时区写在括号里）。
派工单：`.handoff/2026-12-06-1206-evidence.md` 的“B 组”。逐条抓取记录见 `capture-log-b.md`。本文件所有 `b-*` 文件都在 `docs/2612/1206/sources/`，截图在 `docs/2612/1206/images/`。
状态词只用：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。

## 0. 结论先行

1. **博文与时间口径（已找到）**：`https://openrouter.ai/blog/insights/deepseek-vs-claude/` 页面日期为 `12/7/2026`，HTML 与 RSS 元数据均为 `2026-12-07T00:00:00.000Z`（即北京时间 `2026-12-07 08:00:00`；页面仅标日期，未给具体发布分秒）。真实会话成本来自 OpenRouter `session-cost` 数据集（CC BY 4.0），统计窗口为截至 `2026-11-01`（官方只给日期，未写截止时区）的 30 天（`as of November 2, 2026`），仅统计经由 OpenRouter 路由的**付费** Claude Code 会话，且仅在某单元达到 **≥200 次会话且来自 ≥50 名用户** 时才发布。
2. **中位价数字与“49x”出处（部分支持 / 衍生算法）**：10–49 轮真实付费 Claude Code 会话中位价数字完全属实：`DeepSeek V4.1 Flash 1017` `$0.027`、`Claude Haiku 5.5` `$0.043`、`Claude Sonnet 5.5` `$0.53`、`Claude Opus 5.5` `$1.33`。但**原文并没有写“49x”**——原文写的是 `about a twentieth as much as one on Sonnet 5.5 and about a fiftieth as much as one on Opus 5.5`（约 1/20 与约 1/50）；“49 倍”系 `$1.33 / $0.027 ≈ 49.26` 自行相除的衍生表述（另据 OpenRouter 12/4 同数据集博文，Opus 5.5 三位小数为 `$1.331`，`$1.331 / $0.027 ≈ 49.30`，且同表中 `GPT-6 Luna` 为 `$0.024`，比 DeepSeek 更低）。
3. **非同题对照与标价倒挂（已找到）**：真实会话并非同题对照，存在用户自选择与任务复杂度差异；Artificial Analysis Intelligence Index（11/4 抓取最高推理档）显示 `Opus 5.5 (Max) 59.1`、`Sonnet 5.5 (Max) 54.5`、`Haiku 5.5 (Max) 36.5` 均高于 `DeepSeek V4.1 Flash 1017 (High) 28.6` 与 `DeepSeek V4 Pro 0813 (Max) 23.1`。此外按 11/4 厂商标价，Haiku 5.5（`$0.10 / $0.50` per 1M）反而比 DeepSeek V4.1 Flash 1017 峰值标价（`$0.30 / $1.20`）更低；真实会话中 DeepSeek 更便宜，受实际命中端点（OpenRouter 上有 35 个宿主端点，11/24 输入价 `$0.02–$0.33/1M`）、非高峰半价时段与缓存复用差异影响。
4. **单一账本任务（ledger task）结果与价格反转原因（已找到）**：5 个模型在 Claude Code v2.1.294 经 OpenRouter 各跑 2 次，**10 个隐藏测试全部通过（`10/10, 10/10`）**。但同题费用是**按 11/4 各自厂商标价折算，且 DeepSeek 按工作日高峰价**计算，导致 `DeepSeek V4.1 Flash 1017`（`$0.020, $0.019`）**高于** `Claude Haiku 5.5`（`$0.016, $0.012`）；原文 TL;DR 明确说明若按 DeepSeek 非高峰半价则为 DeepSeek 最便宜。同时 DeepSeek V4 Pro 第 2 次跑到 19 轮、发送 `640,934` 未缓存输入 token 导致单次飙至 `$0.88`。原文自限：`One passing task says little about overall quality.`
5. **Claude Code 官方限制（已找到）**：Anthropic 官方文档明确写明**不支持通过任何网关把 Claude Code 路由到非 Claude 模型**，且设非 `api.anthropic.com` 的 `ANTHROPIC_BASE_URL` 会关闭 Remote Control 等依赖官方账号的功能；OpenRouter 自身博文与接入指南也声明其 Claude Code 集成**仅官方支持 / 仅保证 Anthropic 一方模型**。
6. **社区与媒体热度（已找到零命中 / 有限报道）**：截至北京时间 `2026-12-07 23:02–23:03`，HN 与 Reddit 均未见针对该博文的讨论帖；英文聚合站 Superpower Daily（北京时间 `2026-12-07 09:08`）已报道此文但措辞相对克制；`aihot.news` 在本机环境下因 TLS 协议错误（`ERR_SSL_PROTOCOL_ERROR` / `tlsv1 alert protocol version`）无法访问。

---

## 1. 证据表

字段：# | 说法 | 级 | 一手来源 | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态

### B1 博文发布日期与统计范围 / 样本门槛

| # | 说法 | 级 | 一手来源 | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B1-1 | 博文标题、发布日期与时区 | L1（OpenRouter 官方博客） | https://openrouter.ai/blog/insights/deepseek-vs-claude/ ；`b-openrouter-blog.html/.txt`、`b-openrouter-feed.xml` | 页面标题：“DeepSeek vs Claude: Price, Quality and Real Usage Compared”；日期行：“OpenRouter ·12/7/2026”；HTML meta：`article:published_time` 为 `2026-12-07T00:00:00.000Z`；RSS `<pubDate>Mon, 07 Dec 2026 00:00:00 GMT</pubDate>` | `17-openrouter-blog-header-tldr.png` | `2026-12-07 00:00:00 UTC` = 北京时间 `2026-12-07 08:00:00`（UTC+8）。零时 UTC 占位，页面未给具体发布分秒 | 已找到 |
| B1-2 | 统计时间窗（截至 11/1 的 30 天）与数据来源（仅 OpenRouter 上 Claude Code 付费流量） | L1 | `b-openrouter-blog.txt`；另见数据集文档 `b-openrouter-session-dataset.txt`、12/4 博文 `b-openrouter-ai-agents.txt` | 表注：“OpenRouter session-cost dataset (CC BY 4.0), 30 days ending November 1, 2026, as of November 2, 2026. Medians cover paid sessions, and we publish a cell only when it has at least 200 sessions from at least 50 users.” 12/4 博文补充：“We take a weekly sample of paid sessions, leave out bring-your-own-key traffic and banned users, count at most five sessions per user, and publish a cell only once it has at least 200 sessions from at least 50 users. The cost covers model inference only, not web search or file tool charges. Each app defines what a session means, so we never pool sessions across apps.” | `13-openrouter-session-cost.png`、`19-openrouter-session-methodology.png` | 原文仅标 `ending November 1, 2026`、`as of November 2, 2026`（未写具体截止时区；此处不自行外推 UTC 时刻）。不包含 Anthropic 直连 API、Claude 订阅、BYOK 流量 | 已找到 |
| B1-3 | 各轮次区间完整中位价表（6 模型 × 4 轮次档） | L1 | `b-openrouter-blog.html`（Table 3）、`b-openrouter-blog.txt` | “Model \| 1 turn \| 2 to 9 turns \| 10 to 49 turns \| 50+ turns”：<br>`DeepSeek V4.1 Flash 1017`: `$0.0016 \| $0.0041 \| $0.027 \| $0.17`<br>`DeepSeek V4.1 Flash (0910)`: `$0.0023 \| $0.0066 \| $0.039 \| $0.24`<br>`DeepSeek V4 Pro 0813`: `$0.0088 \| $0.032 \| $0.23 \| $1.15`<br>`Claude Haiku 5.5`: `$0.0019 \| $0.0064 \| $0.043 \| $0.73`<br>`Claude Sonnet 5.5`: `$0.058 \| $0.13 \| $0.53 \| $3.99`<br>`Claude Opus 5.5`: `$0.11 \| $0.29 \| $1.33 \| $8.49` | `13-openrouter-session-cost.png` | 同一数据集在 12/4 博文 `b-openrouter-ai-agents.txt` 中给出 3 位小数：`Sonnet 5.5` 为 `$0.534`（50+ 轮未单列），`Opus 5.5` 为 `$1.331`（50+ 轮 `$8.489`），`DeepSeek V4.1 Flash` 为 `$0.027`、`Haiku 5.5` 为 `$0.043` | 已找到 |

### B2 10–49 轮中位价、“49 倍”出处、型号与计价口径

| # | 说法 | 级 | 一手来源 | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B2-1 | 10–49 轮真实付费 Claude Code 会话中位价（`$0.027 / $0.043 / $0.53 / $1.33`） | L1 | `b-openrouter-blog.txt`、`b-openrouter-session-chart.png` | “In real Claude Code sessions of 10 to 49 turns on OpenRouter, the median cost was $0.027 on DeepSeek V4.1 Flash 1017, $0.043 on Claude Haiku 5.5, $0.53 on Claude Sonnet 5.5 and $1.33 on Claude Opus 5.5.” | `13-openrouter-session-cost.png`、`17-openrouter-blog-header-tldr.png` | 10–49 轮为中位价（“The median is the middle session, so half of all sessions cost less.”）；注：在 50+ 轮区间 Haiku 5.5 为 `$0.73`、DeepSeek V4.1 Flash 1017 为 `$0.17`（约 4.3 倍） | 已找到 |
| B2-2 | 原文是否写了“49x”（49 倍） | L1 | `b-openrouter-blog.txt` | “At 10 to 49 turns, a session on DeepSeek V4.1 Flash 1017 cost about a twentieth as much as one on Sonnet 5.5 and about a fiftieth as much as one on Opus 5.5. Haiku 5.5 stayed within two cents of DeepSeek V4.1 Flash 1017 up to 49 turns, then cost about 4 times more at 50 or more turns.” | `13-openrouter-session-cost.png` | 原文写的是 **“about a fiftieth”**（约五十分之一 / 近 50 倍）和 **“about a twentieth”**（约二十分之一），**全文未出现 `49x` 或 `49 times`**；`$1.33 / $0.027 ≈ 49.26`（三位小数 `$1.331 / $0.027 ≈ 49.30`） | 与说法不符（原文写“about a fiftieth”，未写“49x”） |
| B2-3 | “DeepSeek V4.1 Flash 1017”准确型号与发布日期 | L1 | `b-openrouter-blog.txt`、`b-openrouter-ds-model.txt`、`b-deepseek-pricing.txt` | 博文：“DeepSeek’s current models in our catalog are DeepSeek V4.1 Flash 1017 (released October 17, 2026), which replaced the earlier 0910 version...” 模型页：“DeepSeek V4.1 Flash 1017 is the October 17, 2026 snapshot of DeepSeek V4.1 Flash, served by DeepSeek under the deepseek-flash API model name. V4.1 Flash is a sparse mixture-of-experts model from DeepSeek, and the first built on the company's Causal Encoder-Decoder (CED) architecture. It activates 8B parameters on input and 16B on output from a 552B-parameter backbone...” | `18-openrouter-list-price.png`、`23-deepseek-pricing-peak.png` | OpenRouter slug：`deepseek/deepseek-v4.1-flash-1017`；DeepSeek 官方 API 模型名：`deepseek-flash`，版本 `DeepSeek-V4.1-Flash-1017`，1M 上下文，发布日 `2026-10-17`（仅日，无时刻） | 已找到 |
| B2-4 | 真实会话计价口径（实付 vs 标价、多端点与分时折扣） | L1 | `b-openrouter-blog.txt`、`b-openrouter-cc-tutorial.txt`、`b-deepseek-pricing.txt` | 博文标价表：“On list price, DeepSeek V4.1 Flash 1017 costs about a seventh of Claude Sonnet 5.5 for input tokens, and Claude Haiku 5.5 lists below both. The table shows each maker’s own endpoint on OpenRouter.”（`deepseek/deepseek-v4.1-flash-1017`: `$0.30 / $1.20` 缓存读 `$0.006`；`anthropic/claude-haiku-5.5`: `$0.10 / $0.50` 缓存读 `$0.01`；`sonnet-5.5`: `$2 / $10` `$0.10`；`opus-5.5`: `$4 / $20` `$0.20`）。又注：“When we checked again on November 16, 2026, DeepSeek’s own V4.1 Flash 1017 endpoint charged the rates above during weekday peak hours and half of them the rest of the time... On November 24, 2026, DeepSeek V4.1 Flash 1017 had 35 endpoints on OpenRouter with input prices from $0.02 to $0.33 per million tokens.” DeepSeek 官方定价页：“Off-peak rates are half of the peak rates. Peak hours are 01:00 - 04:00 and 06:00 - 10:00 UTC, Monday through Friday, excluding Chinese public holidays.” | `18-openrouter-list-price.png`、`23-deepseek-pricing-peak.png` | 真实会话中位价取自 OpenRouter 平台实际付费账单（覆盖多端点、分时价、缓存读）；DeepSeek 高峰时段换算北京时间为工作日 `09:00–12:00` 及 `14:00–18:00`（UTC+8，中国法定节假日除外）；另 OpenRouter 购买额度收 `5.5%` 平台费（最低 `$0.80`），模型目录不加价（`b-openrouter-cc-tutorial.txt`） | 已找到 |

### B3 真实会话非同题对照 / 任务自选择与能力差距

| # | 说法 | 级 | 一手来源 | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B3-1 | 真实会话非同题对照、开发者选型自选择、仅覆盖 OpenRouter 流量 | L1 | `b-openrouter-blog.txt`、`b-openrouter-ai-agents.txt` | 博文：“Price likely explains part of this, though the rankings leave out why developers pick a model, and Claude Haiku 5.5 lists lower yet ranks far below. This data covers OpenRouter traffic only, so teams that call Anthropic directly are missing.” 12/4 博文：“The data only covers traffic that goes through OpenRouter, so Claude Code on an Anthropic subscription and Cursor on its own models don’t count. Token counts come from each provider’s own tokenizer, so they don’t line up exactly across providers. And we didn’t run the agents side by side on the same task, which is why quality isn’t part of the ranking.” | `14-openrouter-methodology-bias.png`、`19-openrouter-session-methodology.png` | 真实会话样本存在自选择偏差：开发者可能把简单常规任务派给 DeepSeek、把高难复杂任务派给 Sonnet/Opus，且不含 Anthropic 订阅与直连用户，也未统一质量或相同题目 | 已找到 |
| B3-2 | 通用推理基准差距（Artificial Analysis Intelligence Index）与限定 | L1 | `b-openrouter-blog.txt`（Table 1）；对照 12/7 模型页 `b-openrouter-ds-model.txt` | 博文：“Every Claude 5.5 model scores higher than both current DeepSeek models on the Artificial Analysis Intelligence Index, a composite of Artificial Analysis’s model evaluations. Each score is the model’s highest listed reasoning setting.” 表：`Claude Opus 5.5 (Max) 59.1`、`Claude Sonnet 5.5 (Max) 54.5`、`Claude Haiku 5.5 (Max) 36.5`、`DeepSeek V4.1 Flash 1017 (High) 28.6`、`DeepSeek V4 Pro 0813 (Max) 23.1`。下段：“Claude Sonnet 5.5 scores almost twice DeepSeek V4.1 Flash 1017 at High, its highest listed setting, and Claude Haiku 5.5 sits ahead of both DeepSeek models while costing less. The index measures general reasoning, so we expect the gap to matter most on ambiguous, multi-step tasks, though we didn’t test that here.” | `14-openrouter-methodology-bias.png` | 博文数值抓取自 2026-11-04（`Scores pulled November 4, 2026`）；注：2026-12-07 抓取的 OpenRouter 实时模型页 `b-openrouter-ds-model.txt` 显示 `DeepSeek V4.1 Flash 1017` 的 AA Intelligence Index 已更新为 `(High) 29.0`、`(Max) 32.0` | 已找到 |
| B3-3 | 编程 Token 份额与排名（10/5–11/3） | L1 | `b-openrouter-blog.txt`（Table 2） | “The table shows our daily ranking data for October 5 to November 3, 2026, with all versions of each model summed, out of 781.6 trillion tokens.”<br>`DeepSeek V4.1 Flash`: Rank `1`, `215.48 trillion`, `27.6%`<br>`Claude Opus 5.5`: Rank `9`, `28.28 trillion`, `3.6%`<br>`Claude Sonnet 5.5`: Rank `18`, `10.66 trillion`, `1.4%`<br>`Claude Haiku 5.5`: Rank `19`, `9.34 trillion`, `1.2%`<br>`DeepSeek V4 Pro`: Rank `23`, `6.95 trillion`, `0.9%` | `14-openrouter-methodology-bias.png` | 仅统计全站 781.6T tokens 的 OpenRouter 流量（2026-10-05 至 2026-11-03 UTC，截止 2026-11-04 抓取），DeepSeek V4.1 Flash 合并了 0910 与 1017 两版 | 已找到 |

### B4 单一账本任务（ledger task）实验细节

| # | 说法 | 级 | 一手来源 | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B4-1 | 任务设定、环境版本与测试规模（3 可见 + 10 隐藏测试） | L1 | `b-openrouter-blog.txt` | “For this test we ran each model twice in Claude Code through OpenRouter (version 2.1.294), changing only the model slug (the model ID string)... The task was to implement a small multi-currency ledger from a written spec. The spec asks for Decimal money with 2 places, banker’s rounding (round half to even) on currency conversion, atomic transfers, idempotency keys so a repeated request applies once, and statements filtered by date in a given IANA time zone. The repo had a buggy float-based starting file, 3 visible tests and 10 hidden tests for the spec’s edge cases. In one, 10.50 USD at 151.37 JPY must credit 1589.38.” | `15-openrouter-ledger-task.png` | OpenRouter 自测小规模受控任务；使用 Claude Code v2.1.294 经 `https://openrouter.ai/api` 运行 | 已找到 |
| B4-2 | 5 个模型各跑 2 次全部通过 10 个隐藏测试及完整费用表 | L1 | `b-openrouter-blog.html`（Table 5）、`b-openrouter-blog.txt` | “Model \| Hidden tests passed \| Turns \| Time \| Cost at maker’s list price”：<br>`DeepSeek V4.1 Flash 1017`: `10/10, 10/10 \| 9, 9 \| 52 s, 57 s \| $0.020, $0.019`<br>`DeepSeek V4 Pro 0813`: `10/10, 10/10 \| 11, 19 \| 98 s, 132 s \| $0.095, $0.88`<br>`Claude Haiku 5.5`: `10/10, 10/10 \| 10, 5 \| 66 s, 58 s \| $0.016, $0.012`<br>`Claude Sonnet 5.5`: `10/10, 10/10 \| 8, 9 \| 35 s, 47 s \| $0.17, $0.13`<br>`Claude Opus 5.5`: `10/10, 10/10 \| 4, 4 \| 55 s, 52 s \| $0.29, $0.19` | `15-openrouter-ledger-task.png` | 表注：“Internal run on one task, two runs per model (run 1, run 2). Costs are computed from token counts at each maker’s list price on November 4, 2026. DeepSeek costs use its peak rate.” | 已找到 |
| B4-3 | DeepSeek (`$0.020/$0.019`) 高于 Haiku (`$0.016/$0.012`) 的原因与“厂商峰值价”口径 | L1 | `b-openrouter-blog.txt`（TL;DR 与正文） | TL;DR：“Haiku 5.5 was the cheapest at DeepSeek’s peak rate, and DeepSeek V4.1 Flash 1017 at DeepSeek’s off-peak rate.” 正文：“Opus 5.5 took the most direct path at 4 turns, and Sonnet 5.5 had the shortest times on both runs. DeepSeek V4 Pro was the least predictable, since its second run took 19 turns and sent 640,934 uncached input tokens, which is why that run cost $0.88. Haiku 5.5 read 210,630 to 233,016 cached tokens per run, billed at $0.01 per million, which kept its cost low.” | `15-openrouter-ledger-task.png`、`17-openrouter-blog-header-tldr.png`、`23-deepseek-pricing-peak.png` | 11/4 厂商峰值标价中 Haiku (`$0.10/$0.50`) 低于 DeepSeek Flash 峰值 (`$0.30/$1.20`)；加上 Haiku 大量命中缓存 (`$0.01/1M`) 压低总费。若按 DeepSeek 非高峰半价（`$0.15/$0.60/$0.003`），Flash 费用约减半，低于 Haiku | 已找到 |
| B4-4 | Claude Code 客户端计费显示偏差与单一测试局限 | L1 | `b-openrouter-blog.txt` | “Claude Code’s own cost field can differ from what OpenRouter bills for non-Anthropic models, so read your billed cost on the OpenRouter activity page.”<br>“One passing task says little about overall quality. It shows DeepSeek V4.1 Flash 1017 can do spec-driven work, and our advice to use Claude for hard reasoning rests on the benchmark gap.” | `15-openrouter-ledger-task.png` | `b-openrouter-cc-cost.txt`（10/30 博文）也举例称 Claude Code 内置 `total_cost_usd` 会按 Anthropic 内置表猜测未知模型价格 | 已找到 |

### B5 Claude Code 官方集成限制与接入条件

| # | 说法 | 级 | 一手来源 | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B5-1 | Anthropic 官方：Claude Code 不支持通过任何网关路由到非 Claude 模型 | L1（Anthropic 官方文档） | https://code.claude.com/docs/en/llm-gateway ；`b-claude-llm-gateway.txt` | “Any gateway that exposes a supported API format works. Anthropic doesn’t endorse, maintain, or audit third-party gateway products, and doesn’t support routing Claude Code to non-Claude models through any gateway.” | `16-openrouter-claude-code-compat.png` | 2026-12-07 抓取存档；页面未标最后更新日期 | 已找到 |
| B5-2 | Anthropic 官方：改用自定义网关后的功能受限 | L1（Anthropic 官方文档） | https://code.claude.com/docs/en/feature-availability ；`b-claude-feature-avail.txt` | “These require signing in with a claude.ai account and are not reachable with an Anthropic Console API key or from a third-party provider: Cloud sessions and Claude Code on mobile / Claude Code Desktop / Cloud scheduled tasks (/schedule) / Ultrareview / Code Review / PR Steward / Claude Approvals / Remote Control / Chrome extension / Computer use / Artifacts / Voice dictation / The /access command” 又：“Whenever ANTHROPIC_BASE_URL points at a host other than api.anthropic.com, Claude Code turns off features such as Remote Control, whatever the gateway forwards. Some features, such as the Advisor, work only if the gateway forwards requests intact.” | — | 另据 `b-claude-gateway-protocol.txt`，若网关使用未识别的 model ID，Claude Code 会对其发送自适应推理等假设字段或预设 1M 上下文（v2.1.323 起），部分特性依赖网关透传 `anthropic-beta` 与 SSE 流 | 已找到 |
| B5-3 | OpenRouter 官方：Claude Code 集成仅官方支持 / 仅保证 Anthropic 模型 | L1（OpenRouter 博文与集成文档） | `b-openrouter-blog.txt`、`b-openrouter-cc-guide.txt`、`b-openrouter-cc-tutorial.txt` | 博文：“We support only Anthropic models through our Claude Code integration, so other models may not work correctly.” FAQ：“You can point Claude Code at a DeepSeek model through OpenRouter, but we support only Anthropic models through the Claude Code integration, so other models may not work correctly... Test your own workflow before you rely on it.” 指南页顶部警告：“Claude Code with OpenRouter is only guaranteed to work with the Anthropic first-party provider.” | `15-openrouter-ledger-task.png`、`20-openrouter-cc-guide-compat.png`、`21-openrouter-faq-compat.png` | OpenRouter 本身文档也明确将非 Anthropic 模型排除在支持保证之外 | 已找到 |
| B5-4 | 经 OpenRouter（或 DeepSeek 直连）接入 Claude Code 的实操条件 | L1 | `b-openrouter-blog.txt`、`b-openrouter-cc-guide.txt`、`b-deepseek-cc-guide.txt` | OpenRouter 环境变量：`export ANTHROPIC_BASE_URL="https://openrouter.ai/api"`（文档特别强调不能加 `/v1`）、`export ANTHROPIC_AUTH_TOKEN="$OPENROUTER_API_KEY"`、`export ANTHROPIC_API_KEY=""`（必须显式置空）、`export ANTHROPIC_MODEL="deepseek/deepseek-v4.1-flash-1017"`；如曾登录 Anthropic 账号需先运行 `/logout` 清除缓存会话；OpenRouter 购买额度收 `5.5%` 费用（最低 `$0.80`）。另 DeepSeek 官方文档也提供直连 Anthropic 兼容端点配置：`ANTHROPIC_BASE_URL=https://api.deepseek.com/anthropic`、`ANTHROPIC_MODEL=deepseek-flash[1m]` | `15-openrouter-ledger-task.png`、`20-openrouter-cc-guide-compat.png`、`23-deepseek-pricing-peak.png` | 均需使用按 token 计费的 API Key，不走 Claude Pro/Max/Team/Enterprise 订阅额度；且 DeepSeek 端点直连或第三方端点同样不受 Anthropic 官方支持 | 已找到 |

### B6 社区 / 媒体传播与夸大实例

| # | 说法 | 级 | 来源 | 内容与结果 | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B6-1 | Hacker News 与 Reddit 讨论热度 | L6 检索 | `b-heat.json`、`b-hn-search-url.json`、`b-hn-openrouter-recent.json`、`b-hn-deepseek-recent.json`、`b-reddit-search.json`、`b-reddit-openrouter.json` | `barking heat`（2026-12-07 22:59 +08）对 `deepseek-vs-claude`、`openrouter deepseek claude` 均命中 0 条；直查 HN Algolia 最新 story 列表（23:01 +08）无该博文提交；OpenCLI 浏览器检索 Reddit 过去一周搜索与 `r/openrouter/new/`（23:02–23:03 +08）均未见针对该博文的讨论帖 | — | 博文发布于 UTC 2026-12-07 00:00（北京时间 08:00），截至 23:03 +08 尚无 HN/Reddit 热帖 | 已找到（0 命中记录） |
| B6-2 | 英文媒体报道代表（Superpower Daily） | L4/L5（AI 资讯媒体） | https://www.superpowerdaily.com/posts/deepseek-undercuts-sonnet-on-coding-session-costs-in-openrouter-comparison ；`b-superpowerdaily-post.html/.txt` | 标题：“DeepSeek undercuts Sonnet on coding-session costs in OpenRouter comparison”；发布时间：`2026-12-07T01:08:49.463Z`（页面标 `Dec 6, 2026, 5:08 PM PST` = 北京时间 `2026-12-07 09:08:49`）。正文保留了大部分限定条件（样本仅 OpenRouter 流量、单任务不代表整体能力、仅支持 Anthropic 模型），但把 Sonnet 5.5 账本耗时 `35 s, 47 s` 写成全对：正确，未失真 | — | 截至取证结束未见把此文写成“同质量便宜 49 倍”或“完美平替”的英文报道 | 已找到（克制转述，非夸大例） |
| B6-3 | AIHOT 与中文媒体 / 自媒体转述检索 | L5/L6 | `b-aihot-raw.json`；web 搜索 | `https://aihot.news` 在本机浏览器与 curl 下均报 TLS 协议错误（`ERR_SSL_PROTOCOL_ERROR` / `tlsv1 alert protocol version`）无法抓取；Google 搜索摘要可见 `aihot.news` 索引了 `$0.027 / $0.043 / $0.53 / $1.33` 条目但未能打开原页；未检索到把本博文写成“同质量便宜 49 倍”或“Claude Code 平替”的独立可存档中文文章 | — | `aihot.news` 因传输层 TLS 错误未取到原文 | 未找到一手/完整可存档夸大实例 |

---

## 2. 可能的吠点（说法 vs 证据）

1. **“便宜 49 倍 / 50 倍” vs “非同题、非同质量、且 Opus 是最高档对照”**
   - 说法：派工线索/常见转述把 `$0.027` vs `$1.33` 概括为“便宜 49 倍”（或直接拿来当同任务省钱幅度）。
   - 证据：原文并没有写“49x”，而是写 `about a fiftieth as much as one on Opus 5.5`（50 倍基线是对 Opus 5.5）。但更重要的是：这组中位价来自真实用户流量（`30 days ending November 1, 2026`），OpenRouter 在同系列博文 `ai-coding-agents/` 明确声明 `we didn't run the agents side by side on the same task`，本文也写 `the rankings leave out why developers pick a model`。用户本身就会把简单脚本交给 DeepSeek、把难题留给 Opus；且在通用推理基准 Artificial Analysis Intelligence Index（11/4）上，`Opus 5.5 (Max) 59.1`、`Sonnet 5.5 (Max) 54.5` 远高于 `DeepSeek V4.1 Flash 1017 (High) 28.6`。
   - 来源：`b-openrouter-blog.txt`、`b-openrouter-ai-agents.txt`。

2. **“真实会话 DeepSeek 更省（$0.027 < Haiku $0.043）” vs “同题账本实验 Haiku 更省（$0.012/$0.016 < DeepSeek $0.019/$0.020）”**
   - 说法：若只看 10–49 轮真实会话表，容易得出“DeepSeek 比 Haiku 5.5 也更便宜”的结论。
   - 证据：按 11/4 厂商官网标价，`anthropic/claude-haiku-5.5`（`$0.10 / $0.50` per 1M）反而比 `deepseek/deepseek-v4.1-flash-1017` 峰值价（`$0.30 / $1.20`）低 2/3。在同一道“多币种账本”测试中（按 11/4 厂商标价 + DeepSeek 高峰价算），Haiku 5.5 两次分别花 `$0.016, $0.012`（读取 210,630–233,016 缓存 token，缓存读仅 `$0.01/1M`），反而低于 DeepSeek V4.1 Flash 1017 的 `$0.020, $0.019`；原文 TL;DR 补充仅当使用 DeepSeek 非高峰半价（`$0.15 / $0.60`）时，DeepSeek 才最便宜。
   - 来源：`b-openrouter-blog.txt`、`b-deepseek-pricing.txt`。

3. **“账本任务 5 个模型 10/10 全过，DeepSeek 能替代 Claude 写代码” vs “单一明确规格小任务 + V4 Pro 失控翻倍 + 官方不支持”**
   - 证据：第一，账本任务是写好 `README.md` 规格、只有 3 个可见测试 + 10 个隐藏测试的单文件修复（`ledger/core.py`），原文自限 `One passing task says little about overall quality`，且未测“需求模糊、多步骤推理”；第二，同表里的 `DeepSeek V4 Pro 0813` 第二次跑了 19 轮、发送 `640,934` 未缓存输入 token，单次成本跳到 `$0.88`（是第一次 `$0.095` 的 9.3 倍，甚至高于 Opus 5.5 的 `$0.19/$0.29`）；第三，Anthropic 官方明确**不支持**通过任何网关把 Claude Code 路由到非 Claude 模型，OpenRouter 自己也写明仅官方支持 Anthropic 模型，非 Anthropic 模型“may not work correctly”。
   - 来源：`b-openrouter-blog.txt`、`b-claude-llm-gateway.txt`、`b-openrouter-cc-guide.txt`。

4. **“仅统计 OpenRouter 流量 + 未计工具费与平台费 + 客户端显示失真”**
   - 证据：OpenRouter 数据完全不包含使用 Claude Pro/Max/Team 订阅或直连 Anthropic API 的主力 Claude Code 用户；真实会话成本仅含模型推理费，不含网页搜索或文件工具费用（`b-openrouter-ai-agents.txt`）；经 OpenRouter 买额度另有 `5.5%` 平台费（最低 `$0.80`）；且跑非 Anthropic 模型时，Claude Code 客户端自身显示的费用字段可能失真（10/30 博文实测其按内置表估算，甚至把半分钱的 Haiku 报成 `$0.16–$0.31`）。
   - 来源：`b-openrouter-blog.txt`、`b-openrouter-ai-agents.txt`、`b-openrouter-cc-cost.txt`、`b-openrouter-cc-tutorial.txt`。

---

## 3. HN / 社区评论线索（L6）

- 截至北京时间 `2026-12-07 23:03`，HN（`b-heat.json`、`b-hn-openrouter-recent.json`、`b-hn-deepseek-recent.json`）与 Reddit（`b-reddit-search.json`、`b-reddit-openrouter.json`）均**未发现**针对 `https://openrouter.ai/blog/insights/deepseek-vs-claude/` 的帖子或讨论，故无高赞评论可摘。

---

## 4. 夸大说法实例（B6）

| # | 发布方（级） | 链接 | 原文逐字 | 发布时间 | 说明 |
|---|---|---|---|---|---|
| 1 | Superpower Daily（L4/L5，英文 AI 资讯站） | https://www.superpowerdaily.com/posts/deepseek-undercuts-sonnet-on-coding-session-costs-in-openrouter-comparison ；`b-superpowerdaily-post.txt` | 标题：“DeepSeek undercuts Sonnet on coding-session costs in OpenRouter comparison”；副题：“All five models passed a small coding experiment. But observed bills, controlled task costs and general reasoning scores answer different questions.” | `2026-12-07T01:08:49.463Z` = 北京时间 `2026-12-07 09:08:49`（页面写 `Dec 6, 2026, 5:08 PM PST`） | **反例（未夸大）**：保留了 OpenRouter 原文的口径限制、账本小实验局限与 Claude Code 仅支持 Anthropic 模型的提示。 |
| 2 | `aihot.news`（L5 聚合线索） | https://aihot.news | 无法打开（本机环境 TLS 报错 `ERR_SSL_PROTOCOL_ERROR` / `tlsv1 alert protocol version`） | 未取到 | 仅在 Google 搜索摘要中见到其索引了 `$0.027 / $0.043 / $0.53 / $1.33`，未拿到原文页面，不作夸大例引用。 |

（截至 `2026-12-07 23:05 +08`，未通过公开网页搜索找到把该 12/7 博文写成“同质量便宜 49 倍”或“Claude Code 无损平替”的可存档报道。）

---

## 5. 扫描说法勘误

对照派工单“已知情况”逐条复核：

1. **“OpenRouter 博客比较 DeepSeek 与 Claude 5.5 的真实 Claude Code 会话成本与基准表现”** → **已找到**，博文标题为 `DeepSeek vs Claude: Price, Quality and Real Usage Compared`，发布日 `12/7/2026`（`2026-12-07 08:00 +08`）。
2. **“10–49 轮真实付费 Claude Code 会话中位价：DeepSeek V4.1 Flash 1017 `$0.027`、Claude Haiku 5.5 `$0.043`、Claude Sonnet 5.5 `$0.53`、Claude Opus 5.5 `$1.33`”** → **已找到**，四数完全准确；但需注意原文未写“49x”，而是写 `about a fiftieth as much as one on Opus 5.5`；且同数据集 12/4 博文显示 `Sonnet 5.5` 精确到三位为 `$0.534`、`Opus 5.5` 为 `$1.331`，另 `GPT-6 Luna` 为 `$0.024`。
3. **“统计周期为截至 11 月 1 日的 30 天、每单元至少 200 会话和 50 用户”** → **已找到**，完全准确（`30 days ending November 1, 2026, as of November 2, 2026`，仅计 OpenRouter 上付费会话）。
4. **“单一账本任务 5 种模型各跑 2 次均过 10 个隐藏测试，DeepSeek 两次按厂商峰值价 `$0.020/$0.019`，Haiku `$0.016/$0.012`”** → **已找到**，数字完全准确。5 模型名单为 `DeepSeek V4.1 Flash 1017`、`DeepSeek V4 Pro 0813`、`Claude Haiku 5.5`、`Claude Sonnet 5.5`、`Claude Opus 5.5`。
5. **“OpenRouter 还指出 Claude Code 官方集成只支持 Anthropic 模型”** → **已找到并补齐双向出处**：不仅 OpenRouter 自己声明（`We support only Anthropic models through our Claude Code integration` / `only guaranteed to work with the Anthropic first-party provider`），**Anthropic 官方文档**（`code.claude.com/docs/en/llm-gateway`）也明确写出 `doesn’t support routing Claude Code to non-Claude models through any gateway`。

---

## 6. 对读者

以下均为已核实事实（供正文“对你”句参考）：

1. **接 OpenRouter 跑 Claude Code 需走 API 按量付费，且非 Anthropic 模型无官方支持**：需在环境变量设置 `ANTHROPIC_BASE_URL="https://openrouter.ai/api"`（不要加 `/v1`）、`ANTHROPIC_AUTH_TOKEN="<OpenRouter Key>"`、并显式置空 `ANTHROPIC_API_KEY=""`；若此前登录过 Anthropic 账号，须先在 Claude Code 中执行 `/logout` 再重启（来源：`b-openrouter-blog.txt`、`b-openrouter-cc-guide.txt`）。Anthropic 与 OpenRouter 官方均声明仅支持 Anthropic 模型，用 DeepSeek 等模型需自行测试兼容性（来源：`b-claude-llm-gateway.txt`、`b-openrouter-blog.txt`）。
2. **改网关后部分官方功能自动关闭**：根据 Anthropic 官方文档，只要 `ANTHROPIC_BASE_URL` 指向 `api.anthropic.com` 以外的地址，Remote Control 等功能就会被关闭；而云端会话、桌面版部分功能、`/schedule`、Code Review、Chrome 扩展等均要求登录 `claude.ai` 订阅账号，走 API Key 或第三方网关不可用（来源：`b-claude-feature-avail.txt`）。
3. **计费显示与手续费坑**：在 OpenRouter 跑非 Anthropic 模型时，Claude Code 终端内自带的费用统计可能不准确，应以 OpenRouter 后台 Activity 页面实际扣费为准（来源：`b-openrouter-blog.txt`、`b-openrouter-cc-cost.txt`）；另 OpenRouter 充值买额度有 `5.5%` 平台费（最低 `$0.80`）（来源：`b-openrouter-cc-tutorial.txt`）。
4. **选型与成本避坑**：DeepSeek 官方端点在工作日高峰时段（北京时间 `09:00–12:00` 及 `14:00–18:00`，中国法定节假日除外）价格是非高峰时段的两倍（`b-deepseek-pricing.txt`）；且 OpenRouter 建议明确规格的常规编码才试 DeepSeek Flash，需求模糊或高风险改动仍用 Sonnet/Opus（`b-openrouter-blog.txt`）。若对数据出境地区有合规要求，OpenRouter 上 DeepSeek V4.1 Flash 1017 在 11/24 有 30/35 个端点位于中国大陆以外，可配合 Provider Routing 与 Zero Data Retention，但物理推理地保证需 Business/Enterprise 套餐的 In-Region Routing（`b-openrouter-blog.txt`）。

---

## 7. 假设与限制（给主执行方）

- 取证时点为 `2026-12-07 22:59–23:10 +08`，网页现时价格（如 OpenRouter 模型页实时端点价）在此后可能波动。
- `openrouter.ai/blog/insights/deepseek-vs-claude/` 网页默认深色背景，为保证图表黑字清晰且与批注卡片白底一致，截图 `13/14/15/17/18/21` 均通过页面官方 `Toggle theme` 按钮切换为 Light mode 后截取；`20-openrouter-cc-guide-compat.png`（OpenRouter 文档站）保持深色模式，已在 `capture-log-b.md` 注明。
- `22-deepseek-pricing-peak.png` 因 `barking shot stack` 自动采样背景色成了蓝色分隔条，已重出白底版本 `23-deepseek-pricing-peak.png`，`22` 列入待删除清单。
- `aihot.news` 因本地 TLS 协议报错未抓到原文；HN 与 Reddit 截至 `23:03 +08` 无相关热帖。
