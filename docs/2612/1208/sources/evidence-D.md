# 1208 期 D 组（速览）取证清单

执行方：Haiku 5.5（claude-haiku-5-5），取证时段 2026-12-10 00:02–00:10（北京时间）。时间一律北京时间（UTC+8），括号内为原时区。本组不截图，只存档与摘句。状态只用：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。工具与失败见 `capture-log-D.md`。

级别口径同 `EDITORIAL.md`“事实分级”：L1 官方发布；L2 员工署名发言；L3 合作机构官方与第三方评测原始页面（仅限其自身数据）；L4 权威媒体；L5 二手。

## 一、逐条清单

### D1 Bloomsbury 收到 Anthropic 版权和解首笔款

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 存档文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 收到首笔 720 万英镑（约 930 万美元） | L1（公司 RNS；本组取 Bloomsbury IR 页面的同文副本，LSE 页面只有元数据，正文未在其 HTML 中） | https://www.bloomsbury-ir.co.uk/media/press_releases/2026/071226.asp ；https://www.londonstockexchange.com/en/news/article/BMY/anthropic-settlement/e6fd-21-ee-b8-e7-42cb96（RNS 0765G） | "Bloomsbury Publishing Plc (LSE: BMY) confirms it has received £7.2m ($9.3m) as the first payment in the settlement from the class action lawsuit of Bartz et al vs. Anthropic PBC." | `d-d1-bloomsbury-ir.html/.txt`；`d-d1-rns-lse.html/.txt` | RNS "Released On 07:00:07 07 December 2026"，即伦敦时间 12-07 07:00:07（GMT），北京 12-07 15:00:07。RNS 只说“首笔”，未说 7.2m 占任何比例，未写总额与每部作品金额 | 已找到 |
| 每部作品约 2,932 美元（作者公会估算） | L3（美国作者维权组织的估算，非法院或公司文件，正文须注明“作者公会估算”） | https://authorsguild.org/news/anthropic-settlement-update-91-percent-of-books-claimed/ | 正文 "an estimated base payout of approximately $2,931 per work; however, this figure does not include interest that is already accruing on the settlement funds"；表格 "$2,931.62 prior to accrued interest or cost reductions; final amount likely higher" | `d-d1-guild-apr-update.html/.txt` | 页面 datePublished UTC 2026-04-17 19:38:20（北京 04-18 03:38）。口径：每部作品，扣律师费与成本后，未计利息。“约 2,932”是表格 2,931.62 的四舍五入，正文写“约 2,931” | 部分支持（原文两处数字不同，且只到未计利息之前） |
| 首笔约七成（$2,203.56） | L3 | https://authorsguild.org/news/anthropic-settlement-update-check-your-claim-by-november-20/ | "Only approximately 70 percent ($2,203.56) will be paid out now. This is just the first installment per work. The remainder will be paid out at a later time." | `d-d1-guild-nov-update.html/.txt` | 页面 datePublished UTC 2026-11-23 20:46:34（北京 11-24 04:46）。“七成”是 Guild 的说法，RNS 未提。2,203.56 只约为 2,931.62 的 75%；按 70% 反推总额约 3,148（本组推算，Guild 未写），两个 Guild 数字不能拼成“2,932 × 七成” | 部分支持（数字关系不成立，见勘误 1） |
| 按作品而非按作者；默认 50-50 | L3 | https://authorsguild.org/advocacy/artificial-intelligence/what-authors-need-to-know-about-the-anthropic-settlement/ | "Each title will be paid an equal amount." ；"The primary default is a 50/50 division of the approximately $3,000-per-work award between the author side and the publisher side." | `d-d1-guild-need-to-know.html/.txt`；`d-d1-guild-apr-update.txt` 表格 "Non-Educational Works (Default Option selected by all claimants) 50-50 split" | 默认选项只适用于非教育类；教育类与其他选项按合同。页面 dateModified UTC 2026-11-24 22:53 | 已找到 |
| 和解总额 15 亿美元 | L3（Guild） | 同上 | "The $1.5 billion award will be split among the rightsholders—which includes both authors and publishers—of all of the books included in the class after administration fees, lawyers’ fees, and expenses are paid." | `d-d1-guild-need-to-know.txt` | 总额为 gross，扣费用后分配；尾款约 4.5 亿美元在 Anthropic IPO 后 30 天内到位（Guild 原文 "about $450 million"，见 `d-d1-guild-nov-update.txt`）。RNS 未写总额 | 已找到（来源是 Guild，非 RNS） |
| Bloomsbury 有 14,087 部作品，每部约 3,000 美元 | L4（Euronews 转述，RNS 中未见） | https://www.euronews.com/2026/12/07/harry-potter-publisher-gets-initial-86m-payout-from-anthropic-in-record-copyright-settleme （只见检索摘要，本组未抓取） | "said it had 14,087 titles listed within the settlement, with a proposed compensation of about $3,000 a title." | 未存档 | 媒体页 UTC 2026-12-07 10:42:33（北京 18:42） | 未找到一手来源 |

### D2 Niantic Spatial 发布 Vega

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 存档文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 发布 Vega（真实世界三维重建与定位的物理 AI 基础模型） | L1 | https://www.nianticspatial.com/blog/vega | "Today we're introducing Vega, our foundation model for physical AI." | `d-d2-niantic-vega.html/.txt` | 页面日期 "December 8, 2026"；JSON-LD datePublished UTC 2026-12-08 18:00:00（北京 12-09 02:00）。页面本身只给日期 | 已找到 |
| 15 倍更快 | L1 | 同上 | "Vega produces more accurate reconstructions than our previous state-of-the-art pipeline and runs 15 times faster on average – 1 minute reconstruction time per minute of panoramic video." | 同上 | 基线是 Niantic 自家上一代流水线；“平均”（on average）；图注 "Timings on a single GPU" | 已找到（基线与“平均”须写明） |
| 500 倍更快（城市尺度） | L1 | 同上 | "Reconstruct a city with street-level detail more than 500× faster. A 15-billion-Gaussian splat of San Francisco was built in a weekend." | 同上 | 原句无比较基线。标 "ILLUSTRATIVE" 的是成本增长曲线图（"Vega's cost grows in step with the place"），不是 500 倍数字本身 | 部分支持（无基线） |
| 早期访问，2027 年 1 月 GA | L1 | 同上 | "Vega is available today through custom integrations. General availability is planned for January 2027." | 同上 | 通过定制集成提供；GA 为计划（planned） | 已找到 |

热度：HN item 50813095 "Vega"，466 分、116 评，发帖北京 12-09 03:19（`d-hn2-heat.json`，取样 12-10 00:05）。

### D3 GitHub Copilot Fusion 登 Artificial Analysis 编码智能体榜第一

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 存档文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| Copilot Fusion Max 排名第一 | L1 | https://blog.github.com/ai-and-ml/copilot-fusion-1-among-coding-agents-at-one-third-the-cost/ | "On the independent Artificial Analysis Coding Agent Index, Copilot Fusion Max ranks first, at about a third of the cost per task of Claude Code with Claude Opus 5.5 (max)." | `d-d3-github-blog.html/.txt` | 页面日期 "December 7, 2026"；JSON-LD datePublished UTC 2026-12-07 16:54:29（北京 12-08 00:54:29）。AA 数据日期 "December 4, 2026" | 已找到 |
| 60 分，第一（AA，v2.1，17 个默认行） | L3 | https://artificialanalysis.ai/agents/coding-agents （榜单，行数据嵌在页面 JSON 中）；https://artificialanalysis.ai/agents/coding-agents/copilot-cli （详情） | "GitHub Copilot with Copilot Fusion (max) scores 60 on the Artificial Analysis Coding Agent Index, placing it well above average among coding agents (median: 49)." | `d-d3-aa-coding-agents.html/.txt`；`d-d3-aa-copilot-cli.html/.txt`；抽取脚本 `d-extract-aa-rows.py` | 抽取 indexScore：Copilot Fusion (max) 0.601443（isRouter 为真）；Gemini 4 Neon (Xhigh) 0.586395；Fable 5.2 (Xhigh) 0.584719；Devin Fusion CLI（Opus 5.5 Max + GPT-6 Luna High，isRouter 为真）0.584031；Opus 5.5 (Max, Default Fallback) 0.581586。领先第二名约 1.5 分 | 已找到（须写明：Copilot Fusion 与 Devin Fusion 是路由器模型，AA 标记为 isRouter） |
| 每任务成本 4.13 美元，对 Opus 5.5 (max) 的 12.61 美元 | L3 | 同上 | "On average, it costs $4.13 in API usage per task to run GitHub Copilot with Copilot Fusion (max) on the Coding Agent Index (moderately priced, median: $4.63)." ；博文："Costs use list API pricing and exclude promotional discounts and subscription plans." | `d-d3-aa-copilot-cli.txt`、`d-d3-github-blog.txt` | AA 行数据：mean.costUsd 4.1332（Fusion）与 12.6132（Opus 5.5 Max）；Fusion 平均墙钟 1787 秒（约 29.8 分），Opus 3919 秒（约 65.3 分）；totalTokens 7.73M 与 15.89M。成本口径：按 API 标价，含缓存写入与缓存折扣（AA 原文 "cache write pricing and cache discounts"），不是订阅价 | 已找到 |
| 30% 折扣到 2026-12-31 | L1 | https://docs.github.com/en/copilot/concepts/models/copilot-fusion | "Through December 31, 2026, users on paid Copilot plans receive a 30% discount on model costs when using Copilot Fusion." | `d-d3-github-docs.html/.txt` | 只写到日期，未写时刻；只适用于付费套餐，只适用于使用 Copilot Fusion 时的模型费用 | 已找到 |
| Fusion 可用于所有套餐；Fusion Max 只在 Pro+、Max、Business、Enterprise | L1 | 同上（套餐矩阵为图标，本组读取 aria-label） | 博文："Copilot Fusion is available on all Copilot plans." ；矩阵 Fusion Standard 全部 "Included"，Fusion Max 对 Copilot Free、Student、Pro 为 "Not included" | `d-d3-github-blog.txt`、`d-d3-github-docs.html` | 博文的“all plans”对 Standard 成立；Max 不含 Free、Student、Pro。第三方（sxz.io，L5）同样结论，未采信其他说法 | 已找到（“all plans”须与矩阵一起读） |

热度：HN item 50811663 "Copilot Fusion"，215 分、127 评，北京 12-09 01:50（`d-heat.json`，取样 12-10 00:05）。

### D4 Stanford HAI：服务条款里“禁止发布基准测试”条款增长约 70%

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 存档文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 增长约 70% | L3（斯坦福 HAI 机构官方新闻页；论文作者为斯坦福学者） | HAI：https://hai.stanford.edu/news/benchmarking-is-central-to-ai-but-you-might-be-sued-for-it ；论文：https://dho.stanford.edu/wp-content/uploads/Benchmark_Gags.pdf | HAI："In a subsample of contracts available from 2019-26, the team found that the share of documents with gag clauses grew by about 70%." 论文："the share of documents containing at least one of the five clauses rose from 4.2% (238 documents) in 2019 to 7.0% (403 documents) in 2026, a relative increase of about 70%." | `d-d4-hai-news.html/.txt`；`d-d4-paper-pdf.pdf/.txt` | HAI 页面 "Date December 08, 2026"，只有日期，官方未给时刻。母体：5,731 份在 2019 与 2026 两年都有版本的 product-term 文件（"product-term documents present for observation in both 2019 and 2026"）。是相对增长；论文 4.B 段未写绝对差值，本组按 4.2%→7.0% 核算约 +2.8 个百分点 | 部分支持（母体与相对口径须写明，不能说成“70% 的合同”） |
| 1,500 多份含此类条款，母体约 10 万份 | L3 | 同上 | HAI："The team identified over 1,500 documents with benchmark gag clauses." 论文："Overall, 1,538 documents (5.13%) contained at least one of the five clause restrictions." 论文 "Our project database contains 30,003 documents from 28,843 companies" | 同上 | 1,538 的分母是 30,003 份（最新版本，2026-09-22）。“nearly 100,000 terms of service and related documents”是整个数据集（TermTrove）的规模，不是分母 | 与说法不符（分母错配，见勘误 8） |

热度：HN 查询 "Benchmarking Is Central to AI"、"gag clauses"、"benchmarking terms of service" 均无相关命中。

### D5 Google 开源 Anneal（Rust 程序验证，证明交给 Lean 检查）

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 存档文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| Google 开源，Rust 形式化验证，证明由 Lean 检查 | L1 | https://github.com/google/anneal ；README：https://raw.githubusercontent.com/google/anneal/main/README.md | "**Anneal** is a formal verifier for Rust." ；"Every verification obligation is stated in [Lean 4][Lean 4], a proof assistant whose small typechecking kernel checks proof terms from first principles." | `d-d5-anneal-readme.txt`；仓库元数据 `d-d5-anneal-repo-api.json`（owner: google） | 仓库创建 UTC 2026-11-24 18:24:40（北京 11-25 02:24）；最新预发布 anneal-v0.2.0-alpha.16 UTC 2026-12-04 05:31:29（北京 12-04 13:31，`d-d5-anneal-releases-api.json`）。README 不写发布日期 | 已找到 |
| alpha | L1 | 同上 | "> [!WARNING] > Anneal is alpha quality software in rapid development. While it is not yet a trustworthy oracle for program correctness, it *is* a useful oracle for program bugginess. Proceed with cautious excitement." | 同上 | 原文限定：不是可信的正确性裁判，是有用的 bug 裁判 | 已找到 |
| 支持范围 | L1 | 同上 | 脚注 4："On `main` today, universal `lean-miri` refinement and fault-equivalence proofs cover the default pointer-free scalar profile (Profile v1)." ；"The experimental Profile v2 semantics ... are not yet universally bridged" | 同上 | 范围仅限 Profile v1 的通用证明；Profile v2 为实验性 | 已找到（范围须写明） |

热度：HN item 50818064 "Anneal – Formal verification for Rust programs in Lean 4"，593 分、179 评，北京 12-09 11:30（`d-heat.json`，取样 12-10 00:05）。

### D6 Anthropic：研究者用 Claude 在公开天文数据中找到矮行星候选

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 存档文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 研究者用 Claude 在近五小时内找到一个“候选”矮行星 | L1（作者署名的官方研究页） | https://www.anthropic.com/research/new-dwarf-planet-hidden-in-public-data | "In just under five hours, Claude found an exceptionally bright new dwarf planet candidate. It was not Planet 9, but it ranks around 20th by estimated size among known dwarf planets and candidates." | `d-d6-anthropic-dwarf.html/.txt` | 页面 "Published Dec 8, 2026"；JSON-LD datePublished 为 "2026-12-08T00:00:00.000Z"（日期占位），官方未给时刻 | 已找到（限定词：候选，非确认天体；“约第 20 位”为作者表述，本组未核） |
| 另有 MIT 团队独立找到同一对象 | L3（arXiv 预印本，MIT 团队） | https://arxiv.org/abs/2611.18452 ；PDF：https://arxiv.org/pdf/2611.18452 | 官方："It was found in parallel by a team of scientists at MIT and by Nolan Koblischke, a PhD student in astrophysics at the University of Toronto who studies galaxies." MIT 论文表 1 行 "TESS TNO-2 ... sectors 19, 59, 73 ... HV 3.6 ... D 520–1300" | `d-d6-mit-arxiv.html/.txt`；`d-d6-mit-pdf.pdf/.txt` | arXiv "Submitted on 13 Nov 2026 17:23:55 UTC"（北京 11-14 01:23:55）。MIT 论文正文未提 Koblischke；“TESS TNO-2 就是作者的对象”是作者声明（"the one named TESS TNO-2 was my object!"），扇区年份与官方描述的 2019 年首现、2022–2023 年再现一致 | 部分支持（同一对象是作者声明，MIT 表中 TNO-2 吻合，未见独立互证） |
| 估算 700–900 km | L1 | 同官方页 | "Given its brightness and distance, we estimate that it’s 700–900 kilometers across, depending on how reflective its surface is." 脚注 9："We estimate about 700 kilometers for an albedo of 0.11. The MIT team quotes about 910 kilometers for 0.08." | 同上 | 限定词：取决于反照率；MIT 对同一对象的区间为 520–1300 km（albedo 0.04–0.25），并写明 "This illustrative range ... is not a measured size interval." | 部分支持（区间窄于 MIT 给出的范围） |

与 1129 期 Wolk 条目不是同一天体：1129 为 Rubin 数据中约 590 km、轨道 32–79 au 的候选（`docs/2611/1129/sources/b6-toolnavs.txt`）；本条为 TESS 数据中的 TNO-2（MIT 命名），直径 700–900 km（官方估算）。已核清。

热度：HN item 50813261 "A new dwarf planet, hidden in public data"，11 分、1 评，北京 12-09 03:29（`d-hn2-heat.json`）。

### D7 Sophon-Realtime v2 语音模型论文

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 存档文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 同一权重上，承诺策略把正确率从 83.1% 提到 97.6% | L1（公司技术报告，Adventists.ai） | https://arxiv.org/abs/2612.12517 ；PDF：https://arxiv.org/pdf/2612.12517 | "On the same weights and 1,000 Big Bench Audio questions, with thinking while speaking already in place, this policy alone raises the accuracy of the spoken answer from 83.1% to 97.6%" | `d-d7-sophon-arxiv.html/.txt`；`d-d7-sophon-pdf.pdf/.txt` | arXiv "Submitted on 8 Dec 2026 05:43:01 UTC"（北京 12-08 13:43:01）。对照是“边说边想”已开启、去掉承诺策略；97.6% 是论文配置，表 1 注："the release, which prepares short turns earlier, scores 97.1" | 部分支持（97.6% 不是发布版数字；“换推理结构”不准，对照的是承诺策略） |
| 整体结构相对标准模式 52.7%→97.6% | L1 | 同 PDF | "A large gain from the structure as a whole (§2). On the same weights, adding the anchor–EP structure raises Big Bench Audio from 52.7 to 97.6% (+44.9 points, 95% interval [41.6, 48.1])" | `d-d7-sophon-pdf.txt` | 与 83.1→97.6 的区别：前者是整套结构，后者只是承诺策略 | 已找到 |
| 判分方式（自测） | L1 | 同 PDF | "Our score is self-measured with the leaderboard’s protocol (spoken reply, transcription, strict LLM judge; §6), not by Artificial Analysis." | 同上 | 作者自测，按榜单协议：语音回复、转写、严格 LLM 判分 | 已找到（须写“作者自测”） |
| 参数规模 | L1 | 同上；GitHub https://github.com/adventists-ai/sophon-realtime | 摘要："a single 27B model on one GPU judges when the user has finished" ；正文："With 29B parameters on one GPU" ；"The released 29B system (97.1%)" ；README："29B, one GPU, Apache-2.0." | `d-d7-sophon-arxiv.txt`、`d-d7-sophon-pdf.txt`、`d-d7-sophon-github.txt` | 论文摘要写 27B，正文与发布版写 29B，原文并存 | 部分支持（写明是 27B 架构或 29B 发布版） |
| 代价 | L1 | 同 PDF | 表 1 "Instruction following VoiceBench IFEval (345) 66.9 50.1 67.6 −16.8" ；摘要："for 0.34 s of extra delay to the first sound" | 同上 | Anchor–EP（承诺策略所在配置）IFEval 50.1，低于 Standard 66.9 与 Think first 67.6；Big Bench Audio 上 Think first 为 98.1，高于 97.6；首声中位数 Standard 0.93 s、Anchor–EP 1.22 s、Think first 5.58 s | 已找到（可能的吠点素材） |

热度：HF 论文页 "Upvote 50"（取样北京 12-10 00:06，扫描称 49）；论文页 "Published on Dec 8"，"Submitted by Jie Jin on Dec 9"（`d-d7-hf-paper.html/.txt`）。HN item 50808263 "Sophon-Realtime v2: an open 29B voice model that thinks while it talks"，2 分、0 评，北京 12-08 21:51（`d-hn2-heat.json`）。

## 二、速览可用一句事实（照原文措辞、保留限定词、≤40 字）

| # | 一句事实 |
|---|---|
| D1 | Bloomsbury 公告收到 Anthropic 和解“首笔”£7.2m（$9.3m），公告未写每部作品金额 |
| D2 | Niantic Spatial 发布 Vega，官方称平均快 15 倍（对比自家上一代），早期访问，GA 计划 2027 年 1 月 |
| D3 | GitHub 称 Copilot Fusion Max 在 AA 编码智能体指数排第一，每任务成本约为 Opus 5.5 (max) 的三分之一 |
| D4 | 斯坦福 HAI 称含“禁止基准测试”类条款的文件在 2019 至 2026 年相对增长约 70%（固定样本） |
| D5 | 谷歌开源 Anneal，Rust 形式化验证，证明在 Lean 4 中检查，官方标注 alpha 质量 |
| D6 | Anthropic 称研究者用 Claude 近五小时找到一个“候选”矮行星，估直径 700–900 公里 |
| D7 | Sophon-Realtime v2 论文称同一权重上承诺策略把语音答对率从 83.1% 提到 97.6%（论文配置） |

## 三、扫描说法勘误（与 D 组原文不符之处）

1. **D1 数字关系不成立**：扫描写“每部作品约 2,932 美元、首笔约七成”。作者公会 4 月估算为 $2,931.62（表格）、正文 “approximately $2,931”（未计利息）；11 月首笔 $2,203.56 为 “approximately 70 percent”。$2,203.56 约为 $2,931.62 的 75%，按 70% 反推总额约 $3,148（本组推算，Guild 未写）。两个 Guild 数字不能拼成“2,932 的七成”，正文应分别注明出处与时点。
2. **D1 按作品不按作者**：Guild 的数字是每部作品（per work），作者与出版社按默认 50-50 或合同分配，作者实得远少于“每部作品”金额。
3. **D1 RNS 未写的内容**：RNS 只写首笔 £7.2m / $9.3m，未写 15 亿美元总额、“七成”或每部作品金额。14,087 部与“每部约 3,000 美元”出自 Euronews 转述（L4），RNS 中未见。
4. **D2 “15 倍”与“500 倍”**：15 倍的基线是 Niantic 自家上一代流水线，且为“平均”。500 倍原句无比较基线，ILLUSTRATIVE 标在成本曲线图上，不是 500 倍的数字。
5. **D3 “all plans”**：博文写 "Copilot Fusion is available on all Copilot plans."，对 Standard 成立；官方矩阵显示 Fusion Max 对 Free、Student、Pro 不包含。
6. **D3 路由器与版本**：AA 页面把 Copilot Fusion 与 Devin Fusion 标为路由器模型（isRouter）；榜单日期为 12 月 4 日（v2.1）。第三方（sxz.io）说 10 月 v2.0 时 Fusion 落后 Opus 5.5，属旧版本，正文应写明版本。Opus 行在 AA 数据中的标签为 "Claude Opus 5.5 (Max, Default Fallback)"，正文应注明。
7. **D4 “1,500 多份 / 近 10 万份”**：1,538 份的分母是论文项目数据库的 30,003 份文件（最新版本，2026-09-22），“近 10 万份”是整个数据集（TermTrove）的规模，不是分母。扫描把两者合并，属分母错配。
8. **D4 “约 70%”**：是 5,731 份固定样本上的相对增长（4.2% 到 7.0%），不是“约 70% 的合同含此条款”；绝对增幅约 2.8 个百分点。
9. **D6 “MIT 独立找到同一对象”**：MIT 论文有 TESS TNO-2，扇区与官方描述的年份吻合，但 MIT 论文未提 Koblischke；“同一对象”是官方作者的声明，属部分支持。
10. **D6 直径区间**：官方 700–900 km（取决于反照率，0.11 对应 700 km）是窄区间；MIT 对同一对象给出 520–1300 km（albedo 0.04–0.25），并标注 illustrative、非测量值。扫描未提。
11. **D7 “同权重换推理结构”**：论文对照的是承诺策略开关（“边说边想”已开启），83.1→97.6 是“只加承诺策略”；整套结构相对标准模式为 52.7→97.6。97.6% 为论文配置，发布版 97.1%（表 1 注）。
12. **D7 参数规模与代价**：摘要写 27B，正文与发布版写 29B；同一表中 IFEval 从 Standard 的 66.9 降到 Anchor–EP 的 50.1，扫描未提。
13. **D7 判分**：97.6% 为作者自测（按榜单协议），不是 Artificial Analysis 的测试结果。
14. **热度已变化**：扫描的旧数字（Vega 419、Anneal 342、Copilot 170、Sophon 49 票）与取样时（12-10 00:05）不同：Vega 466、Anneal 593、Copilot 215、Sophon HF 50 票。

## 四、失败与未取得

- Reddit 热度（两次搜索）：被重定向到登录页，无 JSON，失败。
- 伦交所 RNS 镜像 ticker.app：HTTP 403，失败（已弃用）。
- D1 Euronews、D3 第三方站点：只见检索摘要，未抓取，不作证据。
