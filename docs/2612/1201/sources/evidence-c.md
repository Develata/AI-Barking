# 1201 期 C 组证据：速览（取证，未定性）

取证子代理模型 ID：claude-haiku-5-5。时间均为北京时间（UTC+8）；官方页只有日期的，写“官方未给时刻”。存档在 `docs/2612/1201/sources/`，前缀 `c-`；抓取过程见 `capture-log-c.md`。C 组不需要截图，本组未截图。

状态用词：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。

## 0. 每条一句事实（照原文措辞，保留限定词）

- C1：Requesty 称，在 2026-10-24 至 11-22 的 30 天编码代理生产流量中，过期缓存重建占 Claude 账单的 23.1%、GPT 为 9.3%；5 至 30 分钟停顿造成的损失，Claude 为 15.2%，GPT 为 0.8%。
- C2：作者 shubs（页面 slug 对应 Shubham Shah，据 LinkedIn 链接推断）称，java4shell 所涉同一缺陷其团队 “as early as September 22nd” 已识别，但 “did not report it to the Oracle security”。
- C3：OpenAI 称，符合条件的 AWS 客户可通过 Daybreak Red 使用 GPT-6 Cyber；“GPT‑6.2 Cyber is coming soon to Bedrock”；额度为最高 2,500 万美元 OpenAI 出资的 AWS 额度，面向关键服务行业中的符合条件客户，每位符合条件客户可获 $50,000，2027-03-31 到期。
- C4：Anthropic 称，Claude for Apple Watch 可开始或继续语音对话、批准操作、退出登录；手表端 “can't create or change calendar events or reminders from the watch”；Enterprise 计划默认关闭，所有者可开启。
- C5：论文称，Freehand 在 11 个设置上 “outscores the first-party harness of every model … in all 11 settings, by 5.1 points on average at 49% lower cost”；另称 “in a controlled side-by-side rerun, each of the other harnesses takes 17-62% longer”。
- C6：BAIR 称，FrontierCS 2 中 Claude Opus 5.5 在 Claude Code 下通过 28/48（58%），Gemini 4 Carbon 与 Gemini 4 Argon 各 26，Claude Sonnet 5.5 为 24，GPT-6 Astra 为 22；每模型每题运行一次。
- C7：NVIDIA 与 Cerebras 称，初始方案由 GB300 NVL72 做 prompt processing、CS-3 做 token generation，由 NVIDIA Dynamo 协调；“expected to be available through Cerebras Cloud this year”；新闻稿未给性能数字。
- C8：OpenAI 论文《Euclidean geometry in the asymptotic spectrum of tensors》（页码 86）收录于 openai/math 仓库；仓库 README 称其为 “raw research data”；Lichtman 称 “A consensus is emerging that the OpenAI paper on tensors may be the first instance of AI theory-building outside math's ‘convex hull.’”
- C9：Google 称，Search Console 的 Search generative AI 报告 “Starting today, we are adding clicks and average CTR to both reports”；AI 查询组与展示份额卡 “rolling out … gradually to a global subset of properties”。

## 1. 逐条证据

| # | 说法（线索） | 级 | 一手来源 URL | 原文摘句（逐字） | 存档文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| C1 | Requesty 缓存过期费用 23.1% / 9.3%，5–30 分钟 15.2% / 0.8% | L1（厂商自家数据，非独立评测） | https://www.requesty.ai/blog/claude-5-minute-prompt-cache | “Across 30 days of coding-agent traffic (October 24 to November 22, 2026), 23.1% of the total Claude bill across Claude Code, OpenCode, Codex, Pi, and Kilo went to rebuilding prompt caches that had expired while the developer was away.”；“On breaks between 5 and 30 minutes, Claude loses 15.2% of the bill and GPT loses 0.8%.” | `c-c1-requesty.html`、`.txt`、`.headers` | 发布：页面元数据 2026-12-01T00:00:00Z（整点，疑为日期占位，不作时刻；正文写 “Dec 1, 2026”，官方未给时刻）。作者 Daniel Van den Berghe，页脚 Requesty Ltd（网关厂商）。口径：Requesty 网关生产流量（Anthropic API、Bedrock、Vertex、OpenAI、Azure）的 token 与账单计数器；23.1% 含 5 分钟以上全部停顿（其中 30 分钟以上为 7.8%）；前提为 Claude 默认 5 分钟 TTL。 | 已找到 |
| C2 | “别再炒漏洞恐慌”：判据与 java4shell 9/22 未报 Oracle；作者属 Searchlight Cyber | L2（个人博客，作者自述） | https://shubs.io/can-we-stop-with-the-vulnerability-fear-uncertainty-and-doubt-please/ | 判据原句：“mass exploitation risk (how likely is this vulnerability going to lead to mass compromise)?”；“ease of exploitation (do I need to send 100gb to my target and pray, or is it a request or two?)”。java4shell：“We had identified the same flaw in Java as early as September 22nd. It's a shame that we did not report it to the Oracle security, at the time, but instead we were focused on impact.” 所属：“my research team at Searchlight Cyber is doing”；页眉 “Co-founder of Assetnote, security researcher.” | `c-c2-shubs.html`、`.txt`、`.headers` | 发布：页面元数据 2026-12-02T00:40:17Z（北京 08:40:17），页面写 “December 2 2026”。原文只写 “September 22nd”，未写年份。Assetnote 与 Searchlight Cyber 的关系本页未载，未核。作者姓名据 LinkedIn 链接 slug 推断。“未报 Oracle” 为作者自述，未独立核实。 | 已找到 |
| C3 | OpenAI × AWS：GPT-6 Cyber 与 6.2；额度 2,500 万美元、每家 5 万、2027-03-31 到期、关键服务行业 | L1（OpenAI 官方页） | https://openai.com/index/openai-aws-reinvent-2026/ | “Eligible AWS customers can now access GPT‑6 Cyber through Daybreak Red and GPT‑6 Sol and GPT‑6 Luna through Daybreak Blue …”；“GPT‑6.2 Cyber is coming soon to Bedrock, with stronger performance on cyber tasks and more efficient token use.”；“we’re offering up to $25 million in OpenAI-funded AWS credits to eligible AWS customers in essential services industries. Each eligible customer can receive $50,000 in credits toward qualifying Daybreak models on Amazon Bedrock. Credits expire March 31, 2027.” | `c-c3-openai-aws.html`、`.txt`、`.headers`；对照 `c-c3-aws-daybreak-blog.html`、`.txt`（AWS 2026-08-11 博文） | 发布：页面标注 “December 1, 2026”，官方未给时刻。“up to” 只修饰 2,500 万美元总额；每位客户为 “can receive $50,000”。对照：AWS 2026-08-11 博文写 Daybreak Red 为 GPT-5.6 Cyber、Daybreak Blue 为 GPT-5.6 Sol 上 Bedrock，与本页 GPT-6 Cyber 型号与时间需分开写。中文稿检索：两次（WebSearch，美国区域，英文与中英混合），未找到把 6.2 写成“正式推出”的稿件；未覆盖中文站点。 | 已找到 |
| C4 | Claude Apple Watch：语音、不能改日历/提醒、Enterprise 默认关 | L1 | https://support.claude.com/en/articles/18637277-use-claude-for-apple-watch ；https://support.claude.com/en/articles/12138966-release-notes | release notes：“You can now have voice conversations with Claude from your Apple Watch.”；“It's off by default on Enterprise plans and isn't available in Claude for Intune or to some organizations.” 支持页：“Claude can't create or change calendar events or reminders from the watch.”；“It isn't available in Claude for Intune, or for organizations that: Have enabled HIPAA; Use customer-managed encryption keys (CMEK); Are set up for FERPA; Have turned off Chat; Block Claude Mobile.”；“About every 14 days, your watch needs your iPhone nearby to sign in again.”；“Location isn't available on Team and Enterprise plans.” | `c-c4-claude-watch.html`、`.txt`、`.headers`；`c-c4-release-notes.html`、`.txt`、`.headers` | 发布：release notes 条目日期 “December 1, 2026”，官方未给时刻；页面 “Updated today” 标记为 2026-12-01T19:19:21Z（北京 12-02 03:19:21），是页面更新时刻，不是条目发布时刻。支持页 dateModified 2026-12-01T19:14:28Z（北京 03:14:28），亦非发布时刻。需 “watchOS 26 or later”；套餐覆盖 Free 至 Enterprise。 | 已找到 |
| C5 | Freehand：11 设置平均高 5.1 分、成本低 49%；其他 harness 用时多 17%–62% | L1（论文一手，作者自测，非独立第三方评测） | https://arxiv.org/abs/2612.02442 | 摘要：“Freehand is better, cheaper, and faster at the same time.”；“It outscores the first-party harness of every model (Codex, Claude Code, and Gemini CLI) in all 11 settings, by 5.1 points on average at 49% lower cost, and runs fastest on average: in a controlled side-by-side rerun, each of the other harnesses takes 17-62% longer.” | `c-c5-arxiv-abs.html`、`.txt`；`c-c5-arxiv-pdf.txt`（PDF 本地 `c-c5-arxiv-pdf.pdf`，不入库）；`c-c5-hf-paper.html`、`.txt` | 发布：arXiv 摘要页提交历史 “Tue, 1 Dec 2026 18:59:11 UTC”，即北京 2026-12-02 02:59:11；页面 “Submitted on 1 Dec 2026”。作者与机构（PDF 首页）：Zezi Zeng 等 10 人，机构 Xi’an Jiaotong、Zhejiang、Fudan、Microsoft Research。代码 github.com/microsoft/FreeHand。逐设置耗时（Table 2，时间为归一化净耗时，定义见 Appendix H.1）：Freehand 慢于第一方的有两处——Terminal-Bench Science（GPT-6-astra）Freehand 58.9 min vs Codex 35.3 min；Agents’ Last Exam（GPT-6-astra）14.3 vs 13.4。Gemini 4 Carbon 上 TB4 为 107.9 vs 108.1，基本持平。全 11 设置的平均归一化净耗时为 31.7 min vs 第一方 33.0 min（正文 4.2 节）。费用口径：“Every trial’s cost is computed through a single unified accounting pipeline at official list prices”（Appendix）。弱模型三个反例见下条。 | 已找到 |
| C5a | 弱模型（作者称 lower-tier）上第一方 harness 反超 5.1–6.7 分 | L1（同 C5，作者自测） | 同上 | “Codex leads Freehand by 5.7 pp on GPT-6 Sol (34.9% vs. 29.2%), Claude Code leads by 6.7 pp on Claude Sonnet 5.5 (41.6% vs. 34.9%), and DeepSeek Harness leads by 5.1 pp on DeepSeek V4.1 Flash (28.9% vs. 23.8%).”（TB4，63 题，5 轮） | `c-c5-arxiv-pdf.txt` | 显著性（正文）：Sonnet 5.5 配对检验 p = 0.024（Holm 调整后 0.047）；GPT-6 Sol p = 0.057（配对 t 检验 p = 0.043）。DeepSeek 为自托管，无公开 API 单价。 | 已找到 |
| C6 | FrontierCS 2：28/48、26、26、24、22，每模型每题一次 | L1（基准作者官方博客，基准为作者自建） | https://bair.berkeley.edu/blog/2026/12/02/fcs2/ | “Claude Opus 5.5 in Claude Code passes 28 of 48 tasks (58%). Gemini 4 Carbon and Gemini 4 Argon follow at 26, Claude Sonnet 5.5 at 24, and GPT-6 Astra at 22.”；“The leaderboard now covers 20 models, each paired with its own harness … and run once on every task.”；“It passes only if its final patch beats the authors’ code on every metric and every held-out workload.”；“Five hours of wall-clock time per run.” | `c-c6-bair-fcs2.html`、`.txt`、`.headers` | 发布：页面标注 “Dec 2, 2026”，官方未给时刻。成本：“The top cluster … all spend roughly $17–40 per run”；“A full 48-task evaluation of Claude Opus 5.5 runs about $1,000 in API fees, $300 in GPU time and $100 in CPU.”（推断 “per run” 指单题一次运行，约合每题 $29）。排名不确定：FCI 前三 51.3 / 51.0 / 50.7，博文称 “a three-way gap of 0.6 points is far inside the bootstrap intervals”。 | 已找到 |
| C7 | 英伟达 × Cerebras：GB300 做 prefill、CS-3 做 decode，参考设计，无性能数字 | L1（两家联合新闻稿） | https://nvidianews.nvidia.com/news/cerebras-and-nvidia-collaborate-to-accelerate-agentic-inference | “The initial solution pairs NVIDIA GB300 NVL72 systems for prompt processing with Cerebras CS-3 systems for token generation, coordinated by NVIDIA Dynamo.”；“The initial solution is expected to be available through Cerebras Cloud this year. Deployments in customers’ data centers have also begun.”；“The Cerebras reference design enables data center operators to deploy NVIDIA GPUs and Cerebras systems in a single interconnected cluster for disaggregated inference.” | `c-c7-nvidia.html`、`.txt`、`.headers` | 发布：页面标注 “December 1, 2026”（dateline GTC Washington, D.C.），官方未给时刻。性能：正文未见性能数字，仅有 “ultrafast”、“greater throughput per megawatt” 等定性表述。Cerebras 为 NASDAQ: CBRS。 | 已找到 |
| C8 | OpenAI 张量论文：仓库收录、README 原句、Lichtman 原话 | 论文与仓库 L1；Lichtman 帖 L2（个人公开发言） | https://github.com/openai/math ；论文 `preprints/Euclidean-geometry-in-the-asymptotic-spectrum-of-tensors-November-24-2026/paper.pdf`；Lichtman https://twitter.com/jdlichtman/status/2127576567090188736 | README：“These manuscripts are best understood as a form of raw research data, rather than polished academic papers.”；“The repository has ~42% top-line results formalized.”（仓库层面）；“Some of the unformalized results could have issues.” Lichtman：“A consensus is emerging that the OpenAI paper on tensors may be the first instance of AI theory-building outside math's ‘convex hull.’” 另有 “In 80+ pages it develops a framework …” | `c-c8-openai-math.html`、`.txt`、`c-c8-openai-math-README.md`、`c-c8-commits.json`、`c-c8-formalization.yaml`、`c-c8-tensor-paper.pdf`（本地）、`c-c8-lichtman-fx.json` | 论文：PDF 首页 “November 24, 2026”，署名 OpenAI，`pdfinfo` 86 页。仓库提交 92b516ef8，2026-11-25T00:04:41Z（北京 2026-11-25 08:04:41），信息 “Add November 24 mathematics manuscripts and Lean formalizations”。形式化：`lean/formalization.yaml` 文件头自述 “Catalog of papers with a formalized main result”，本论文列于其中，但条目只有 title / authors / id / type，未列 Lean 文件路径，具体形式化范围未核。Lichtman 帖 2026-12-01 01:32:36 UTC（北京 09:32:36 Dec 1），浏览 529,676、点赞 3,374、转发 413、回复 146。限定词：“may be”、“A consensus is emerging”，非断言共识。跟进 1123 期已发 VP≠VNP（同仓库，非同一篇）。 | 已找到 |
| C9a | Search Console 新增 AI 点击与 CTR | L1（Google 官方） | https://developers.google.com/search/blog/2026/12/search-generative-ai-insights | “AI clicks and CTR: See how many clicks your content receives from generative AI features in Search and Discover, alongside impressions and click-through rate (CTR).”；“Starting today, we are adding clicks and average CTR to both reports.” | `c-c9-gsc-genai-insights.html`、`.txt`、`.headers`；`c-c9-gsc-genai-reports-june.*`（2026-06 首发报告，当时只有展示量）；`c-c9-gsc-blog.*`（博客索引）；`c-c9-gsc-ai-conversation.*`（同日 Danny Sullivan 文） | 发布：页面标注 “Tuesday, December 1, 2026”，官方未给时刻。平台属性（官方页列出 Instagram、TikTok、X、YouTube）按平台名规则不入正文。AI 查询组与展示份额卡 “rolling out the generative AI features query groups card gradually to a global subset of properties first”。 | 已找到 |
| C9b | “50% 的站点 AI 点击率高于整体” | — | 检索范围：官方 12 月两篇、6 月报告页 | 三篇全文中未见 “50%”、“half”、“majority”、“higher than” 等表述（逐行 grep 4440–4700 行）。 | 同 C9a | 同上 | 未找到一手来源 |
| C9c | CMA 12 月 3 日期限（扫描说法） | — | https://www.gov.uk/government/news/cma-secures-fairer-deal-for-publishers-and-improves-google-search-services-in-uk | 官方页（发布于 2026-06-03）：“It will have nine months to implement all changes but the CMA expects important parts of the controls to become available to publishers well before that deadline.”；另有每六个月一次合规报告的安排。全文未见 12 月 3 日或任何具体日期。 | `c-c9-cma-gov-uk.html`、`.txt`、`.headers` | 发布：页面元数据 2026-06-03T06:03:56+01:00（北京 13:03:56）。“nine months” 自 6 月公告起推算约在 2027 年 3 月，与 12 月 3 日期限不一致（推断）。 | 未找到一手来源 |

## 2. 热度（barking heat / HN 与 Reddit）

| # | 条目 | HN 主帖（分 / 评 / 创建时刻，北京） | 其他 |
|---|---|---|---|
| C1 | Requesty | 50717029：436 / 197（2026-12-02 00:27:59）；取数 23:48 北京 | Reddit 未取得 |
| C2 | shubs | 50723511：311 / 238（2026-12-02 08:52:21） | Reddit 未取得 |
| C3 | OpenAI × AWS | 50717106 “OpenAI and AWS expand partnership at re:Invent”：1 / 0（2026-12-02 00:34:33），URL 匹配官方页 | Reddit 未取得 |
| C4 | Apple Watch | 50720021：8 / 1（2026-12-02 03:45:27）；50726604 “Anthropic Launches Claude App for Apple Watch”：1 / 0（2026-12-02 16:24:26） | Reddit 未取得 |
| C5 | Freehand | 未找到相关主帖（标题与 URL 检索无对应项；50726114 URL 匹配但标题无关，不计）；HF 论文页 “Upvote 133”，“#1 Paper of the day”（2026-12-02，首次抓取约 23:46） | Reddit 未取得 |
| C6 | FrontierCS 2 | 未找到博文主帖（URL 检索 0 条）；相关线索 50723682 “Pumpkin … How we run FrontierCS 2 tasks now”：3 / 0（2026-12-02 09:11:29） | Reddit 未取得 |
| C7 | NVIDIA × Cerebras | 50725924：2 / 0（2026-12-02 14:41:22）；50730357：1 / 0（2026-12-02 23:30:46） | Reddit 未取得 |
| C8 | 张量论文 | 50670088（论文 PDF 帖）：43 / 8（2026-11-28 02:28:29） | Reddit 未取得 |
| C9 | GSC AI 点击 | 50719123 “Insights into Search generative AI and property group performance in Search Console”：2 / 0（2026-12-02 02:41:00） | Reddit 未取得 |

注：`c-heat.json` 仅含 HN 50717029、50723511、50670088 三条（首次写入）；其余 HN 条目以 `c-hn-<id>.json` 直接存档，`barking heat` 无覆盖选项，未改动已存在的 `c-heat.json`。

## 3. 扫描说法勘误

| 条目 | 扫描说法 | 原文核对 |
|---|---|---|
| C1 | HN 50717029，430 分 / 194 评 | 取数 23:48 北京为 436 分 / 197 评，以此为准 |
| C2 | HN 50723511，309 分 / 236 评 | 取数时为 311 分 / 238 评，以此为准 |
| C2 | 作者属 Searchlight Cyber 研究团队 | 正文 “my research team at Searchlight Cyber”；页眉 “Co-founder of Assetnote”。二者关系未核 |
| C3 | 额度最高 2,500 万美元、每家最高 5 万、2027-03-31 到期、限关键服务行业 | 总额 “up to $25 million” 正确；每家原文为 “can receive $50,000”，“最高”是误读：“up to” 只修饰总额 |
| C5 | 11 种设置平均高 5.1 分、成本低 49% | 核实一致（摘要与正文） |
| C5 | 弱模型在 TB4 上官方 harness 领先 5.1–6.7 | 核实一致（5.7 GPT-6 Sol、6.7 Sonnet 5.5、5.1 DeepSeek），但 GPT-6 Sol 的 p 为 0.057（t 检验 0.043） |
| C5 | HF 论文页 90 票 | 首次抓取时 “Upvote 133”，以 133 为准 |
| C6 | 28/48、26、26、24、22，每模型每题一次 | 核实一致；“per run” 为单题一次运行（推断） |
| C7 | GB300 NVL72 做 prefill、CS-3 做 decode，参考设计，无性能数字 | 核实一致 |
| C8 | openai/math 11/25 00:04 UTC 提交，README 三句 | 核实一致（提交 92b516ef8） |
| C8 | Lichtman X 帖 | 原话含 “A consensus is emerging” 与 “may be”，扫描未提限定词 |
| C9 | 12/1 公告含 AI 点击、曝光、CTR | 核实一致（C9a） |
| C9 | “50% 的站点 AI 点击率高于整体” | 未找到一手来源（C9b） |
| C9 | CMA 12/3 期限前两天 | 未找到一手来源（C9c）；官方页只写 nine months |

## 4. 未取得与失败

- Reddit：4 个查询（Claude 5-minute cache、FrontierCS 2、Freehand harness、Claude Apple Watch）返回非 JSON，未取得数据，未重试。
- 中文报道：C3 仅两次 WebSearch（美国区域），未找到中文稿；其余条目未做中文报道检索。
- 派工单“不收”清单未取证，按派工单不做。
