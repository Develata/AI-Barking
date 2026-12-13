# A 组取证：AA 与官方对「持续模式」的两把尺子

一手存档：`a-aa-article.*`（Artificial Analysis 文章，2026-12-11）、`a-a3-intro.*`（OpenAI 发布页 Introducing GPT-6.3 Astra）、`a-aopenai-docs.*`、`a-a3-persistent.*`（持续模式 API 指南）、`a-a3-codex-whatsnew.*`、`a-adep-safety.*`（系统卡 Deployment Safety Hub）。

## AA 原文逐字摘句（`a-aa-article.txt`）

- 标题行：`OpenAI's GPT-6.3 Astra is 1 point behind Claude Fable 5.2 at ~4x lower Cost per Task`（2026-12-11）
- `With max effort, GPT-6.3 Astra gains 2 points over GPT-6.2 Astra to 64, behind only Claude Fable 5.2 (65) and still ahead of Gemini 4 Neon (62)`
- `New persistent reasoning mode: Persistent reasoning replaces effort levels and lets the model work on a task for up to 24 hours. GPT-6.3 Astra scores 63 in this mode, between xhigh and max, at 3x the cost of max`
- `At max it costs $6.13 per Intelligence Index task against $26.54 for Claude Fable 5.2`；`cache reads and writes account for $4.28`
- `in Terminal-Bench-Science, GPT-6.3 Astra scores 79% in persistent reasoning, 4 points below max (83%), though still ahead of GPT-6.2 Astra (78%)`
- `In persistent reasoning, the model gets a deadline instead of an effort level. We set the deadline to each evaluation's time limit, which is often below the 24-hour maximum, so these results don't test the mode's longest runs`
- `in FrontierCode-AA 2.0 ... Codex with GPT-6.3 Astra scores 48 in persistent reasoning, up 3 points from max (45)`
- 价格分层：`Below 272K input tokens ... $8/$40`；`above 272K input tokens priced at $16/$60 (2× input, 1.5× output), applied to the full request`

## 官方原文逐字摘句（`a-a3-intro.txt` 第 444 行）

- `Given up to 24 hours per problem, GPT‑6.3 Astra in persistent mode scored 78.5% on a set of difficult mathematical research problems that were open when first posed, up from 67.3% at max effort. On our KernelGen 1P benchmark ... it scored 76.5%, up from 60.8% at max effort`
- `Persistent mode gives Astra more time to work on a single request than it would typically spend, even at max effort. It can work independently for hours, sometimes for more than a day`
- 价格：`In the API, prices per million tokens are unchanged from GPT-6.2 Astra ($8 for input, $0.40 for cached input, and $40 for output)`
- 安全段：`it completed more tasks when alternative approaches were permitted. However, in some evaluations, it was also more likely to continue past warnings or take actions beyond what the user had asked it to do. These regressions were primarily in lower-severity behaviors`

## 持续模式 API 口径（`a-a3-persistent.txt`）

- `set reasoning.experimental.persistent.deadline to "24h", the only supported value. Include the hosted clock tool and leave reasoning effort unset`
- `You can use a fixed reasoning effort or persistent reasoning, but not both in the same request`
- 请求需 `background: true`

## 结论与口径

1. 官方 78.5%（内部数学研究题）与 AA 的 63 分不是同一把尺子，不能并列比较。正文把两者分开写，各自标主张者。
2. 「持续模式更差」的可比说法只有一处能在 AA 内部成立：同一张榜上 63 < max 的 64，成本约 3 倍；Terminal-Bench-Science 79% < 83%。
3. AA 自己承认没测到 24 小时上限——这是本条最硬的一半，且出自 AA 原文而非转述。
4. KernelGen 1P 在系统卡表 5 里最高 90.04%（`a-adep-safety.txt` 1480 行附近，跨持久模式与固定档取最高），与发布页 76.5% 不是同一取数法；正文只用发布页的 60.8→76.5 并标「官方」。
