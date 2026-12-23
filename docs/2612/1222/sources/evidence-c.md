# 1222 期 C 组取证：速览一手核验（7 条入卡）

> - **取证范围**：非主帖速览条目（不入正文）。C 组由主执行方用 `barking fetch` 直接完成（未派子代理），存档名 `c-*`，无截图。
> - **取证时间**：北京时间 2026-12-24 01:49–01:50（UTC+8）。
> - **本地存档根目录**：`docs/2612/1222/sources/`；抓取日志 `c-fetch-log.jsonl`（12 条，全部 ok 200）。
> - **超 1 MB 检查**：`c-claude-resumption.html` 1,343,119 B 超 1 MiB（被 `.gitignore` 忽略，走 OpenList）；其余原件与全部派生文本小于 1 MiB（最大 `c-mistral-pricing.html` 637,920 B）。
> - **合规声明**：只抓公开页面；`c-mistral-pricing`、`c-grok-android`、`c-anthropic-cal`、`c-waymo-2026-review`、`c-cloudflare-ir` 为官方页；`c-cloudflare-responsible-ai-1208` / `-1215` 为 Wayback `id_` 快照，返回 200 且非 429。

## 条目核对表

| # | 条目（cards.toml 逐字） | 级 | 来源与存档 | 原语言逐字摘句 | 单位、条件、时区 | 状态 |
|---|---|---|---|---|---|---|
| C1 | 据存档，Cloudflare责任AI页删“不自训LLM”句，仍称不提供训练GPU | L1 | 现页 https://www.cloudflare.com/trust-hub/responsible-ai/ （`c-cloudflare-responsible-ai.txt` L119、L115、L131、L175、L191）；Wayback `20261208220914id_`（`-1208.txt` L486、L518、L522、L530、L504）；Wayback `20261215221651id_`（`-1215.txt`，与现页同 MD5 28e21bc08ca10137afa50e79806985aa） | 旧句 L486 `we do not train large language models (LLMs) ourselves, so customers never need to worry that their data is used to train LLMs`；L518 `we do not use our customers’ content to train any LLMs`；L530 `In addition, we do not train large language models (LLMs).`；现页 L119 `Cloudflare does not provide GPU access for training.` | 删句发生在 12-08 22:09 UTC（北京 12-09 06:09）与 12-15 22:16 UTC（北京 12-16 06:16）两份快照之间；12-08 快照 FAQ L504 已有同类“不提供训练用 GPU”句，故用“仍称”；现页仍写用 WAF 过境样本训练（L115）、用客户历史流量训练定制邮件安全模型（L115）、Network Data 归 Cloudflare（L131）、微调 Qwen 做 Clef/Clairic 分类模型（L175、L191）；卡面 40 字，“据存档，”开头明示系对本地两份 Wayback 快照的比对（第 2 轮 NEEDS_VERIFICATION 处置） | 已找到 |
| C2 | Grok称2名工程师带7个智能体项目，一个月为Android合并6,806个PR | L1 | https://grok.com/news/how-we-built-grok-android （`c-grok-android.txt` L21、L25、L197、L57、L75；HTML `datePublished 2026-12-22T00:00:00Z`） | L21 `Two engineers, seven coordinated Grok Build Projects`；L25 `Over the course of a month those Projects merged 6,806 PRs, about 220 a day.`；L197 `The app is split into 302 Bazel modules under core/ and feature/` | 一天约 220 PR；合并主体是 7 个 Grok Build Projects（工程师带队），302 个 Bazel 模块是 Android 应用结构（L197），不再写进卡片；另称每 Project 平均 5–20 个 worker、峰值 500（L75）、17% 提交落于太平洋时间 0–6 点（L57）；发布日期 UTC 12-22（北京 12-22 08:00 起） | 已找到 |
| C3 | Mistral定价页：Max档税前$74.99/月，Vibe用量为Pro的5倍 | L1 | https://mistral.ai/pricing/ （`c-mistral-pricing.txt` L235、L269、L273、L281、L283） | Pro `$14.99` `/mo`（L235）；Max `$74.99` `/mo`（L269）；`Excluding taxes`（L273）；`5x Pro's usage in Vibe, in the CLI, IDE, or on web.`（L283）；`Faster responses and priority access at peak times.`（L281） | 页面无发布/更新日期；卡面“税前”对应 `Excluding taxes`（第 2 轮 SHOULD_FIX 后补）；全页无 `1.8k`、`1,800`、`1800` 字样（扫描称 HN 标题含“$1.8k in Vibe usage”，官方页未写；卡片按复核不写 1.8k，只写定价页逐字对应的 Vibe 用量为 Pro 的 5 倍） | 已找到 |
| C4 | Claude API测试版：部分模型及停止条件下获令牌后可续写，前次输出计入输入 | L1 | https://platform.claude.com/docs/en/build-with-claude/resumption （`c-claude-resumption.txt` L182、L190、L206、L1039、L1045） | beta 头 `resumption-2026-10-08`（L182）；`Resumable Messages are in beta.`（L190）；`When a response stops at max_tokens, at the server timeout, or with pause_turn, the API can pause the turn and return a resumption token. The client can send the complete blocks back with the token, and Claude continues from where it stopped.`（L206）；`the last token, which expires after 24 hours`（L1039）；`Each resuming request counts the earlier output as input`（L1045） | 仅三类停止返回续写令牌，非每次中断都有；每个续写请求均计费（L212、L595）；卡面“获令牌后可续写”对应 L206 `return a resumption token … Claude continues from where it stopped`（第 2 轮 SHOULD_FIX 后补）；平台与模型支持差异表未逐条核对 | 已找到 |
| C5 | Waymo称11/15城至9月同里程较人驾，致伤事故少84%，重伤及以上少95% | L1 | https://waymo.com/blog/2026/12/2026-year-in-review/ （`c-waymo-2026-review.txt` L89；HTML `datePublished 2026-12-22`） | `Based on miles driven through September 2026, across eleven of the fifteen cities where we are serving the public the Waymo Driver was involved in 84% fewer crashes that caused an injury and 95% fewer crashes that caused serious injury or worse compared to human drivers over the same distance, regardless of who was at fault.` | 截至 2026 年 9 月的行驶里程；15 个有公开服务的城市中 11 城（卡面省字写 11/15城）；同里程较人驾、不论责任归属；84% 为致伤事故、95% 为致重伤及以上事故（卡面“重伤及以上”省 2 字，后分句承前省“事故”）；公司自报；卡面“事故”单位与“至9月”系第 2 轮 SHOULD_FIX 后改 | 已找到 |
| C6 | Safdi称Claude助轴子探测器设计估算成本约为文献领先方案一半，装置未建成 | L2 | https://www.anthropic.com/research/will-claude-discover-dark-matter （`c-anthropic-cal.txt` L63、L73、L105、L149、L185、L206、L218；`article:published_time 2026-12-22T00:00:00Z`） | L63 `Ben Safdi is a theoretical particle physics professor at UC Berkeley`；L149 `finding an optimum at roughly half the cost of the leading design in the literature`；L105 `CAL is not yet funded, but thanks to Claude, we have a design we’re confident in.`；L73 `building a half-meter version of the detector at Berkeley, which will first run in early 2027` | 署名个人第一人称（归 L2）；成本为设计估算（`roughly half`）；全尺寸 CAL 未获资助未建成，半米版 Pathfinder 在建；L185 模型自行加假设（`they priced in a steel support structure weighing tens of tons, and they assumed, for reasons I still don’t understand, a 12-meter ceiling.`；初版误引 `tens of tons of steel support`，第 2 轮 NICE_TO_HAVE 后改）；“装置未建成”指全尺寸 CAL；L206/L218 披露作者 2027 年 1 月起与 Anthropic 以 contractor 合作 | 已找到 |
| C7 | REACT团队称12月1日以来事件响应请求增3,000%，未给绝对数与基期（tag = Cloudflare） | L1 | https://blog.cloudflare.com/defending-against-ai-powered-cyber-attacks/ （`c-cloudflare-ir.txt` L1689；HTML `article:published_time 2026-12-22T17:10:18.602Z`、`dateModified 2026-12-23T17:00:22Z`） | `Our REACT Incident Response Unit has seen a 3,000% increase in incident response calls since December 1.` | 自 12 月 1 日起的环比增长表述；原文未给绝对数、未给对比基期；`calls` 译“请求”；同段称按 AI 驱动攻击上升背景 | 已找到（缺分母） |

## 扫描说法勘误

- C1：扫描称“12/08 存档返回 429，旧句仅见 HN 帖引用”；本轮用 Wayback `id_` 原始快照两次均 200 抓到旧句，旧句为 Cloudflare 官方页原文，不必依赖 HN 转述。删除时间只能定位在 12-08→12-15 两份快照之间；第 2 轮 NEEDS_VERIFICATION 后卡面以“据存档，”开头，明示系对本地两份快照的比对。
- C2：扫描标题“xAI 复盘”，官方域名为 grok.com/news、文署 Grok 团队；卡面写 `Grok称`（归 Grok 团队自述），并按复核改写为“带7个智能体项目，一个月为Android合并6,806个PR”。
- C3：扫描“HN 标题称含 $1.8k Vibe 额度”，官方页未写 `$1.8k`；初版卡面曾写“未写$1.8k额度”，首轮反向核验要求删去或限定，现卡面只写定价页逐字对应的“Max档税前$74.99/月，Vibe用量为Pro的5倍”（“税前”系第 2 轮 SHOULD_FIX 后补，对应 L273 `Excluding taxes`），该数仅见于第三方标题的核查保留在本行与 fact-check；未采用扫描所称 $300/$1,500 推算。
- C4：扫描称“发布日 12-22”，官方文档页未标发布日期，只标 beta 头 `resumption-2026-10-08`；卡片不写日期。
- C5：扫描说“15 城中 11 城”，原文为 15 个提供公开服务的城市中的 11 个；卡片加“Waymo称”。
- C6：扫描说“装置尚未完成验证”，现卡片写“装置未建成”（指全尺寸 CAL，避免与在建的 Pathfinder 混）；L185 原句为 `they priced in a steel support structure weighing tens of tons, and they assumed, for reasons I still don’t understand, a 12-meter ceiling.`（初版误记“数吨”、后误引 `tens of tons of steel support`，均已改）；文章为厂商刊载署名研究者自述，作者披露 2027 年起任 Anthropic contractor。
- C7：扫描/邮件作“事件响应来电”，原文 `incident response calls`（主语为其 REACT Incident Response Unit），译文用“事件响应请求”，tag 用 `Cloudflare`，卡面读作“Cloudflare REACT团队称……”；邮件已自注缺绝对数与基期。

## 未采用与排除

- 扫描候选「Claude Sonnet 5.6 (Max) 登 Agent Arena 第 4」：`arena.ai/leaderboard/agent` 返回 403 质询，未绕过，不采入。
- 扫描候选「蚂蚁 inclusionAI 开源 Agent-Venus」：自评为主、缺独立复测（邮件本身 hold），本期未抓取，不采入。
- 扫描候选「Pluto CVE-2026-70094」：1221 期已发主帖一，查重排除。
- 扫描“不建议发”四条（Ask HN 非 AI 首页、Gemini 前沿访谈、LangChain 报告 404、Elon Musk 转评 METR、Senior SWE-bench 旧题重提）：均无一手新进展或无实质新进展，不采。
