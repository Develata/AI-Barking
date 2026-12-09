# 1208 期 C 组取证：OpenRouter「State of AI, 2026」年度报告

执行：Sonnet 5.5（claude-sonnet-5-5）；取证时间 2026-12-10 00:02–00:25（北京时间）。所有引文逐字取自本地存档（`sources/c-*.txt`、`c-report-figures.txt`、`c-report-tabs.txt`），不取自搜索摘要，除非明确标注。
报告页是客户端渲染：`barking fetch` 得到的 `c-report.txt` 里图表全是占位，图中数字与 Definitions 页（FIG. VIII.2）来自浏览器渲染后的 `c-report-figures.txt`（opencli 滚动加载后抓 `figure.innerText`）与 `c-report-tabs.txt`（点标签后抓）。

## 先读：本组最重要的 8 条发现（与“已知情况”的出入）

1. **73%→78% 不是“全年”变化**：原文是 11 月 9 日当周 73%、11 月 23 日当周 78%，相隔两周；“全年”的对照是 2025-12-01 当周 31%。图 FIG. IV.1 副标题仅写“Excludes stealth models.”，没有写是否只含付费流量（见 C2）。
2. **84% 与 Shapley 分解不是同一个区间**：84% 是 1 月第一个完整周 $0.88 → 11 月 23 日当周 $0.14；Shapley 图（FIG. V.2）和 Definitions 的分解区间是 1 月 5 日当周 $0.88 → 11 月 9 日当周 $0.17（报告自己写作 −81%）。33/28/16/3 加起来 80，图上还有“List price cuts +1%”和“Billed vs list price <1%”；单位是“占 1 月 5 日价格的百分点，按对数变化分摊”。把它们说成“84% 的分解”不符原文（见 C4）。
3. **“前十有 7 家中国、83%、近八周 87%”的时间窗不是到 11 月底**：FIG. IV.2 标签写“Full period = Dec 2025–Nov 9”“Last 8 weeks = Weeks of Sep 21–Nov 9”；母体是开源权重 token，不是全平台（见 C6）。
4. **“Stripe 旗下”有一手依据，但报告正文一个字没提 Stripe**：8 月 19 日 Stripe 与 OpenRouter 官方都只说“已同意收购 / 加入”，且“subject to customary closing conditions”；完成交割的一手证据是 Stripe Japan 的 11 月 16 日新闻稿（写明 11 月 10 日美国时间宣布完成）和 stripe.com 全站导航把 OpenRouter 列为产品（见 C7）。
5. **Agent 是“按 key 行为打分”，不是按人/机器**：≥0.5 为 agentic，<0.25 为 human，中间为 mixed；报告自己写“A person could be closely supervising an agentic key”。79%/54%/21% 是 11 月值；分类表和 24 倍请求长度是 10 月值（见 C3）。
6. **发布日期**：报告页本身没有日期。可核的一手时刻是 @OpenRouter 官方帖 2026-12-08 16:01:02 UTC = 北京时间 2026-12-09 00:01:02（fxtwitter 元数据，推文 ID 与 mlq.ai 引用的链接一致）。数据集截止 11 月 30 日，周序列止于 11 月 9 日或 23 日那一周。
7. **同一指标的不同窗口或舍入（不是矛盾，不要写成“报告自相矛盾”）**：推理服务商 78→131 是同比（Dec 2024–Nov 2025 → Dec 2025–Nov 2026，II 章与 FIG. VIII.1），65→108 是 2025 年 12 月 → 2026 年 11 月（VI 章）；“84% 的 token 流向不足 3 个月的模型”是 11 月，正文“By October, 82%”是 10 月；副标题与 meta 的“3.1 quadrillion”是 3.13 的舍入；Definitions 的“39× tokens, 7.6× spend, −81% price per token”截止 11 月 9 日当周，正文 52×/8.4×/−84% 截止 11 月 23 日当周。
8. **“Paid usage”只在价格章声明**：Definitions 里“Paid usage (Part III)”排除免费模型、BYOK、转售、内部与封禁账号、stealth 模型。页面内部章号比显示章号小 2（页面数据里 FIG. V.2 的内部 id 为 III.2、FIG. IV.2 为 II.2），所以这里的“Part III”就是显示的 Part V 价格章，与 V.11 的方法说明一致。FIG. IV.1 与 FIG. III.3 的图注都没有写“paid”：“开源占 token 78%”“agent 占 token 79%”的分母是否含免费/BYOK 流量，**原文未写明，本组不下结论**（FIG. IV.1 只写“Excludes stealth models.”）。

## 扫描说法勘误

| 扫描/已知情况的说法 | 原文所示 | 出处 |
|---|---|---|
| 开源 token 占比“73%→78%” | 两个周值：11-09 当周 73%、11-23 当周 78%（相隔两周）；年初对照是 2025-12-01 当周 31%；FIG. IV.1 只写“Excludes stealth models.”，分母是否含免费/BYOK 原文未写 | C2a |
| “84% 降价的 Shapley 分解：缓存 33、流向开源 28、输入占比 16、新模型 3” | 分解区间 Jan 5（$0.88）→ Nov 9（$0.17），约 −81%；84% 是 Jan 第一个完整周（$0.88）→ Nov 23 当周（$0.14）；另有 List price cuts +1%、Billed vs list price <1%；单位是占 1 月 5 日价格的百分点（对数变化分摊） | C4a/C4b |
| “前十有 7 家中国、合计 83%，近八周 87%”（只写母体是开源 token） | 窗口：全期 = Dec 2025–Nov 9，近八周 = Weeks of Sep 21–Nov 9；母体 = 开源权重 token（stealth 除外） | C6a |
| “数据截至 11-23 当周” | 数据集到 11 月 30 日；周序列止于 11-09 或 11-23 当周，月序列止于 11 月；各图自注窗口 | C1c |
| “DeepSeek 占编程 token 36%（峰值在 11-09 当周）” | 一致：36% 是末点，峰值 38% 在 11-09 当周；母体 = programming 分类 token，十大实验室 4 周滚动平均 | C6b |
| “OpenRouter 由 Alex Atallah 于 2023 年创办” | Stripe 新闻稿称 Atallah 为 cofounder and CEO；OpenRouter 博客“started OpenRouter in early 2023”，落款 Alex、Chris、Louis；报告页没有创办人信息 | C7d |
| “后被 Stripe 收购”“财联社写 Stripe 旗下” | 8 月 19 日官方稿只说 agreed to acquire / subject to customary closing conditions；交割完成见 Stripe Japan 稿（11 月 10 日美国时间）；报告页本身不提 Stripe | C7 |
| 中文报道是“12-09 上午” | 页面时间：凤凰网 12:28:58、腾讯新闻 14:40、财联社 16:50、每经网 19:01:15；12-09 上午只有凤凰网一篇；另有 BlockBeats 10:49、同花顺转载 13:30 | C8 |
| “包揽”（中国厂商包揽开源八成）出自财联社一类 | 出自凤凰网科技 h1 与其同花顺转载；财联社正文写“合计贡献了这一阵营83%的用量”，无“包揽” | C8 |
| 报道口径“智能体吃掉 79% Token” | 报告原文是 agentic API keys 在 11 月发出 79% 的 token，且 key 按行为打分；“吃掉”见凤凰网 h1 | C3 |
| HN 477 分 164 评 | 采样 2026-12-10 00:16：551 分 / 190 评（较早快照的数字，不算错） | C9 |
| 发布 12-08 美西 | @OpenRouter 官方帖 2026-12-08 16:01:02 UTC = 美西 08:01 PST = 北京 12-09 00:01:02；报告页自身无日期 | C1d |

## 事实清单

级别：报告页、OpenRouter 官方博客、Stripe 官方新闻稿与官方帖均为 L1；媒体为 L4/L5；HN 评论为 L6。

| # | 说法 | 级 | 一手来源 URL | 原文摘句（逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| C1a | 报告自称不是整个市场 | L1 | https://openrouter.ai/state-of-ai/2026 （存档 `c-report.txt`、`c-report.html`） | “This report covers 3.13 quadrillion tokens and 209 billion requests from December 2025 through November 2026. While OpenRouter isn't the whole market, we see a broad, cross-model swath of AI usage.” | `25-report-scope.png`（引言末两段，含 52×/8.4×/84% 一段与本段） | 页面抓取 2026-12-10 00:02（北京时间）。原文是“isn't the whole market” | 已找到 |
| C1b | 付费统计排除项 | L1 | 同上，FIG. VIII.2 Definitions（`c-report-figures.txt`） | “Paid usage (Part III)”→“Completions API only; excludes free models, BYOK, resellers, internal and banned accounts, and stealth models”；V.11 方法说明：“Paid usage only: excludes free models, bring-your-own-key (BYOK) traffic, resellers, and internal accounts” | `26-definitions.png`（Definitions 全表，截全） | 页面内部章号比显示章号小 2，“Part III”即显示的 Part V 价格章；Spend 定义：“What users were billed for inference, excluding BYOK” | 已找到 |
| C1c | 数据截止时间 | L1 | 同上，FIG. VIII.2 “Cutoff” | “Each chart states its window: weekly series end at the last full week analyzed (week of Nov 9 or Nov 23) and monthly series at the last full month; the dataset runs through Nov 30” | `26-definitions.png` | 图脚“DATA THROUGH NOV 30”。扫描说“截至 11-23 当周”只对部分周序列成立 | 已找到 |
| C1d | 发布日期/时刻 | L1 | 官方帖 https://x.com/OpenRouter/status/2130331829920207278 （存档 `c-x-openrouter-report.json`，fxtwitter 公开 JSON） | “Our State of AI report is live - the story of 2026 told through 3.1 quadrillion tokens. Read it in full: https://openrouter.ai/state-of-ai/2026” | 未截（见失败抓取） | `created_at` = Tue Dec 08 16:01:02 +0000 2026，即 **北京时间 2026-12-09 00:01:02**（美西 12-08 08:01）。报告页与 `/blog/feed.xml` 均无该报告的日期（feed 里只有 2025 版，2025-12-04）；本组无法证明报告页上线时刻早于此帖 | 部分支持（官方帖时刻已找到；报告页自身时刻官方未给） |
| C2a | 开源权重 token 占比 73%→78% | L1 | 报告正文 Intro 与 Part IV；FIG. IV.1（Tokens 标签） | “Open-weight models handled 73% of tokens in the week of November 9 (78% by the week of November 23), up from 31% in the week of December 1, 2025.”；“reaching 73% by the week of November 9 and 78% by the week of November 23”；图上末点标签“Open-weight 78%”“Closed 22%” | `27-openweight-tokens.png`（浅色，700 px 版式）；`28-openweight-spend.png`（Spend 标签，深色） | **73% 是 11-09 当周，78% 是 11-23 当周（周值，不是月值）**；对照点 31% 是 2025-12-01 当周。副标题“Excludes stealth models.”；Definitions：“Open-weight: Model with public weights”。分母是否含免费、BYOK 流量：原文未写（因此“母体”只部分支持） | 部分支持 |
| C2b | 闭源仍占支出近四分之三 | L1 | 同上 | “Closed-weight models still take nearly three-quarters of every dollar spent on OpenRouter.”；FIG. IV.1 Spend 标签末点：“Closed 71%”“Open-weight 29%” | `28-openweight-spend.png` | Spend = “What users were billed for inference, excluding BYOK”（Definitions）。“nearly three-quarters”对应图上 71%。7 月前后开源支出占比从 15% 翻到 29%（正文）；3 月前约 10% | 已找到 |
| C3a | Agent 79% token / 54% 支出 / 21% 请求 | L1 | 报告 Part III；FIG. III.3 | “In December 2025, agentic keys accounted for about a fifth of both tokens and spend. By November, they accounted for 79% of tokens and 54% of spend, all while making just 21% of request generations.”；图上末点标签：Tokens 79%、Spend 54%、API keys 42%、Generations 21% | `29-agentic-share.png` | 月份：11 月。“request generations”= Definitions 中 Generations（“each API call that returns a response counts as one generation”）。**API keys 42%** 是同图第四条线（扫描没提）。79% 的上一数据点是“up from 19% in December 2025”（Intro） | 已找到 |
| C3b | “Agent”的分类方法 | L1 | FIG. III.2 与正文 | “We give every API key with classified traffic a score from 0 to 1 across a weighted 7-signal classifier. These signals include tool-call rate, time gap between requests, turns per request, and average input tools. Keys that score 0.5 or higher are agentic, keys below 0.25 are human, and the rest are mixed. It's worth noting these labels describe how a key behaves, not specifically who or what is behind it. A person could be closely supervising an agentic key, for example.” | `30-agentic-classifier.png`（分布直方图 + 表，截全） | 表为 **10 月** 数据：Human/Mixed/Agentic 的 key 数 937,239 / 353,369 / 1,003,090；含工具调用请求 1% / 23% / 80%；每次对话轮数 6 / 22 / 112；请求间隔中位数 47.0s / 10.5s / 8.5s；缓存命中率 14% / 41% / 77%。“只有有分类流量的 key 才打分”。报告另写：“It's possible that some of what we're labeling human is really software handling simpler tasks.” | 已找到 |
| C3c | Agent 请求长度与周倍数 | L1 | Intro；FIG. III.1 / III.4 | “In October, the average agentic request carried 86,200 tokens, compared with about 3,500 for API keys we classify as human, a gap of about 24×.”；“reaching 8.3× in the week of November 23” | 后补（III.1、III.4） | 24× 是 10 月；8.3× 是 11-23 当周“agent-to-human token gap”。“first day agents used more tokens than humans”= 2 月 6 日；周口径“the week of February 2” | 已找到 |
| C4a | 均价跌 84% | L1 | Intro、Part V、FIG. V.1 | “In the first full week of January 2026, a million paid tokens on OpenRouter cost users an average of $0.88. By the week of November 23, that same million tokens cost $0.14, a drop of 84%.” | `32-price-weekly.png`（总体曲线，截至末点标签 Blended price $0.14） | **仅付费 token**（图题注“Weekly spend per 1M paid tokens, Jan–Nov.”）；Blended price = “Spend ÷ tokens, per 1M tokens”。同来源另一窗口：Definitions“−81% price per token, calendar 2026 to the week of Nov 9”。V.4：开源 −79%、闭源 −58% 而平台 −84%（报告写“the shift of traffic toward them pulled the platform average down faster than either group's own price fell”）。V.1 “Open / Closed”标签末点：Closed-weight $0.50、Open-weight $0.057（`c-report-tabs.txt`，周未标） | 已找到 |
| C4b | Shapley 分解四项 33/28/16/3 | L1 | FIG. V.2 与正文 | 正文：“prompt caching accounted for 33 percentage points of decline (as the cached share of paid input jumped from 28% to 85%), traffic migrating to open-weight models accounted for 28 points, and a more input-heavy traffic mix accounted for 16 points. Newer models launching at lower prices shaved just 3 points off the total.”；图：$0.88 (Jan 5) → −33% Caching → −28% Shift to open-weight → −16% Input-heavy mix → −3% Newer models → +1% List price cuts → <1% Billed vs list price → $0.17 (Nov 9) | `31-price-shapley.png`（700 px 版式，方法说明折叠）；`35-price-shapley-note.png`（方法说明展开，深色） | **区间 Jan 5 → Nov 9（$0.88→$0.17），不是 84% 的 Nov 23 终点**；方法说明：“each driver's effect is averaged over every order of applying the drivers, then shown as its share of the log change in % of the Jan 5 price”；“Covers text models with list prices, about 99% of tokens.”。33+28+16+3 = 80，图上另有 +1 与 <1。正文用“percentage points”，图上用“%”。“Billed vs list price”是余项 | 与说法不符 |
| C5 | 总量与增长 | L1 | Intro、Part II、FIG. II.1、FIG. VIII.1 | “This report covers 3.13 quadrillion tokens and 209 billion requests from December 2025 through November 2026.”；“Total tokens rose 25×, from 127 trillion to 3.13 quadrillion.”；FIG. VIII.1：Tokens 127.1T → 3.13Q +2,365%；Generations 30.1B → 209.3B +595% | 后补（FIG. II.1、VIII.1） | quadrillion = 10^15，中文“3130 万亿”/“3.13 千万亿”换算无误。FIG. II.1 卡片标 24.6×；Definitions：“Platform: 25× tokens, 9× spend, Dec–Nov year over year”——这个 **9× 支出（同比，Y1→Y2）** 与正文 **8.4× 付费支出（1 月 5 日当周→11 月 23 日当周）** 是不同指标。副标题与 meta 写“3.1 quadrillion tokens” | 已找到 |
| C6a | 中国开源份额：前十有 7 家、83%、近八周 87% | L1 | FIG. IV.2 与正文 | “Seven of the top ten open-weight labs by tokens are based in China. Together they accounted for 83% of open-weight tokens over the full period and 87% in the last eight weeks.” | `33-openweight-labs.png`（Full period 标签，含表头与图脚） | **母体 = 开源权重 token（stealth 除外），不是全平台**。窗口：Full period = “DEC 2025–NOV 9”，Last 8 weeks = “WEEKS OF SEP 21–NOV 9”（`c-report-tabs.txt`）。表内七家中国厂商：DeepSeek 46.1、Z.ai 16.5、Xiaomi 5.9、MiniMax 5.6、Moonshot AI 4.1、Tencent 2.9、Qwen 2.3，和 83.4；近八周 55.0+17.6+4.8+3.3+3.2+1.9+1.7 = 87.5。报告：“Where a model was developed is separate from where it runs.” | 已找到 |
| C6b | DeepSeek 占编程 token 36% | L1 | FIG. IV.7 | “DeepSeek climbed from 3% to 36% over the year, peaking at 38% in the week of November 9, and has led since late September.” | `34-coding-share.png`（Tokens 标签；图例与图脚完整） | **母体 = 被分类为 programming 的 token，十大实验室的 4 周滚动平均**（图题注“Share of programming tokens (or spend) by lab, 4-week rolling average. Ten largest labs.”）；36% 是末点，峰值 38% 在 11-09 当周，与扫描一致。同图 Spend 标签末点（`c-report-tabs.txt`）：Anthropic 34%、Moonshot AI 14%、OpenAI 13%、Google 11%、Z.ai 10%、DeepSeek 9.7%、Other 2.9%。Tokens 标签末点标签（`c-report-figures.txt` 的 fig-IV.7 DOM 文本）：DeepSeek 36%、Other 32%、Z.ai 9.2%、OpenAI 5.9%、Anthropic 4.1%、Moonshot AI 3.7%、Xiaomi 3.4% | 已找到 |
| C6c | DeepSeek 份额的三种说法（供对读者区分） | L1 | FIG. IV.2、IV.3 与正文 | “DeepSeek led on both volume (46% of open-weight tokens) and spend (31%)”；“Its open-weight share plunged from 30% in January to 17% in March … That release kicked off a run of Flash models that carried DeepSeek to 65% by November.” | 后补（IV.3） | 46.1%（Dec–Nov 9 全期）、55.0%（Sep 21–Nov 9）、65%（11 月，IV.3 按月份额）——窗口各不相同 | 已找到 |
| C7a | OpenRouter 被 Stripe 收购：宣布 | L1 | https://stripe.com/newsroom/news/stripe-agrees-to-acquire-openrouter （`c-stripe-agrees.txt`）；https://openrouter.ai/blog/announcements/openrouter-is-joining-stripe （`c-or-joining-stripe.txt`） | Stripe（August 19, 2026）：“Stripe, the programmable financial services company, today announced that it has agreed to acquire OpenRouter, a leading AI model gateway and routing platform.”；OpenRouter：“we are joining forces with Stripe”…“The transaction is subject to customary closing conditions. We expect to close in the coming weeks.” | 后补 | 日期 2026-08-19，两份官方页均只给日期，**官方未给时刻**。OpenRouter 承诺：“OpenRouter will continue to operate as it is: same mission, same name, same product, same roadmap.” | 已找到 |
| C7b | 交割完成 | L1 | Stripe Japan 新闻稿 https://prtimes.jp/a/?c=77879&f=d77879-142-e0398a2a9def0a9aebf02b3414004edc.pdf&r=142 （`c-prtimes-stripe-jp.pdf/.txt`）；stripe.com 导航（`c-stripe-news.txt` 第 265–269 行） | “2026 年 11 月 10 日 (米国時間) サンフランシスコおよびダブリン発表 — プログラマブルな金融サービスを提供する Stripe は、AI モデルの選択とトークン利用の最適化を支援する OpenRouter の買収を完了したことを発表しました。”（ストライプジャパン株式会社，2026 年 11 月 16 日；pdftotext 的换行已并，`c-prtimes-stripe-jp.txt` 第 12–14 行；已 rg 核对）；Stripe 全站导航：“OpenRouter — AI model access, routing, and governance” | 后补 | Stripe 美国新闻稿页 8 月 19 日那篇未更新为完成稿（第三方 aitoolranked/sulat 称完成通知来自 11 月 10 日 Stripe 与 OpenRouter 官方帖，帖 ID 与时刻我**未亲自核**，L5，不用）。完成日 = 11 月 10 日（美国时间）。价格官方未披露；Reuters/Bloomberg/NYT 的 $7B–$8B 数字为匿名消息源（L4，未存档） | 已找到 |
| C7c | “报告页提到 Stripe” | L1 | `c-report.txt`、`c-report-figures.txt` | rg 搜 Stripe 零命中；报告页脚与正文均无“Stripe”字样 | — | 报告发布晚于交割约 4 周；报告自称“OpenRouter isn't the whole market”，没有披露所有权 | 与说法不符（若有人称“报告里写 Stripe 旗下”） |
| C7d | “Alex Atallah 于 2023 年创办” | L1 | Stripe 新闻稿；OpenRouter 博客；`https://openrouter.ai/about` | Stripe：“said Alex Atallah, cofounder and CEO of OpenRouter”；OpenRouter 博客：“We started OpenRouter in early 2023”，落款“— Alex, Chris, Louis, and the OpenRouter team”；About：“Started in early 2023 as the first LLM marketplace” | — | 是联合创始人（cofounder）兼 CEO，不是唯一创办人；“2023 年初”有一手依据 | 部分支持 |
| C8 | 夸大说法实例 | L4/L5 | 见下节 | 见下节 | 后补 | 见下节 | 已找到 |
| C9 | 热度 | L6 | https://news.ycombinator.com/item?id=50810899 （`c-hn-50810899.json`、`c-heat.json`） | 标题“State of AI, 2026”，链接 openrouter.ai/state-of-ai/2026 | — | `barking heat` 采样 2026-12-10 00:16（北京时间）：**551 分 / 190 评**（扫描称 477/164，是较早快照）；发帖 2026-12-08T17:00:16Z（北京 12-09 01:00）。Reddit 搜索被 old.reddit 登录页拦截（无 JSON），未取得 | 已找到 |

## 可能的吠点（说法 vs 证据）

1. **“开源占 78%”≠“全市场开源占 78%”**：说法“开源 token 占比 73%→78%”；证据是 OpenRouter 单平台、周值（11-09 当周 73%、11-23 当周 78%），母体为含免费/BYOK 与否原文未写，stealth 除外（FIG. IV.1 副标题）。同图 Spend 标签：开源占支出 29%、闭源 71%。报告自己说“OpenRouter isn't the whole market”。
2. **“84% 降价”与“分解”的区间错位**：说法“84% 降价，缓存 33、开源 28、输入占比 16、新模型 3”；证据：84% = $0.88→$0.14（1 月第一个完整周→11-23 当周，仅付费 token）；分解 = $0.88→$0.17（1 月 5 日→11-09 当周，约 −81%），单位是“占 1 月 5 日价格的百分点、按对数变化分摊”，四项之和 80，另有“List price cuts +1%”和“Billed vs list price <1%”。报告正文有一句关键限定：“Across all AI usage, though, these cheaper successors did little to move prices.”；分解覆盖“text models with list prices, about 99% of tokens”。
3. **同一平台两个“降价”口径**：V.4 报告写开源均价 −79%、闭源 −58%，平台 −84%；平台降幅大于两组各自降幅，是混合占比变化（报告自述“the shift of traffic toward them pulled the platform average down faster than either group's own price fell”）。V.1 末点：闭源 $0.50 / 开源 $0.057（每百万付费 token，混合有效价）。
4. **“Agent”不是“智能体软件”的计数**：79% 的主体是按 key 行为打分归类的 token；报告自述这些标签“describe how a key behaves, not specifically who or what is behind it”，并承认可能有“software handling simpler tasks”被归为 human。agentic key 数 1,003,090 / 全部有分类的 key 约 229 万（10 月，按表 937,239+353,369+1,003,090 = 2,293,698），agentic 占 key 约 44%（10 月）；FIG. III.3 图上 11 月 API keys 为 42%。21% 的“请求”是 generations（每个返回响应的 API 调用）。agent 每个请求 86,200 token（输入占 99%，10 月）。推断（非报告原话）：token 占比高与“每次请求长”有关，而请求数占比只有 21%。
5. **“闭源赚走四分之三收入”**：原文是“every dollar spent on OpenRouter”，即 OpenRouter 用户在该平台上被计费的 spend（不含 BYOK）。不是闭源实验室的收入，也不是全市场。FIG. IV.1 Spend：Closed 71% / Open-weight 29%（周值，末点）。
6. **中国开源份额的母体和窗口**：83% = 中国七家占 **开源权重 token**（不是全部 token）的份额，窗口 Dec 2025–Nov 9；87% 是 Sep 21–Nov 9。七家里 DeepSeek 一家 46.1%（全期）、55.0%（近八周）。不含国外开源权重 token 之外的任何东西。开源权重 token 占全平台 73–78%（周），所以中国七家占“全平台 token”的粗算不是报告给出的数，不要自己乘。
7. **DeepSeek “编程 token 36%”和“编程支出”**：同图 Spend 标签 DeepSeek 9.7%，Anthropic 34%。报告题目本身就写“but Anthropic still takes the most coding spend”。Tokens 标签末点 Anthropic 4.1%（`c-report-figures.txt`）。
8. **报告自带的“基准 vs 真实流量”提醒**：“Of the ten highest-scoring models on the Artificial Analysis Intelligence Index, only Claude Opus 5.5 and Claude Sonnet 5.5 took more than 1% of OpenRouter tokens in November.”；DeepSeek V4.1 Flash 1017 价格 $0.02 对 Opus 5.5 $0.59 每百万（blended effective），约 30×。
9. **支出增速落后 token 增速**：正文：“Weekly paid spend reached 8.2× January in the week of October 5 and then flattened for six weeks, sitting at 7.6× on November 16 even as paid tokens rose from 31× to 44×.”；月环比：“spend growth hovered in low-single digits by late November while token growth stayed at 33%”。报告自己说“It's possible that developers and businesses began managing AI costs with more urgency”。
10. **企业侧的反例**：2,734 个 6 月消费≥$100 且 11 月仍付费、日 token 量变动≥10% 的企业账户中，57% 11 月 token 更多，其中 31% 花钱持平或更少；“startups: 52% … a third of those growing startups spent the same or less”。样本是被筛选后的账户，不是全体企业。
11. **所有权**：Stripe 于 2026-11-10 完成收购；报告 12-08 发布，正文不披露。属事实陈述；是否构成利益相关，推断，不进正文。
12. **HN 质疑线索（L6，仅线索；HN 公开 API 不提供评论分数，无法给“得分”，只给链接与时刻）**：
   - https://news.ycombinator.com/item?id=50811757 （iririririr，2026-12-08T17:56Z）：“by openrouter? if i know anything about who uses it, i think we are looking at the "state of food by analysing the Walmart frozen food section sales".”（样本代表性）
   - https://news.ycombinator.com/item?id=50812633 （throwa356262，2026-12-08T18:50Z）：“Comparing open and closed models on Openrouter is not a good idea. Most people using closed models do that through the original provider not Openrouter.”
   - https://news.ycombinator.com/item?id=50814364 （jascha_eng，2026-12-08T20:47Z）：“We cannot be sure about any of the statements in a general market sense, even though openrouter tries to claim that. There is going to be a lot of bias towards open weights models in their data.”
   - 反方：https://news.ycombinator.com/item?id=50812552 （applicanofbeans，2026-12-08T18:45Z）：Ramp 的 AI Index 从另一端也显示同趋势，“by all indicators it is representative”（只是评论者说法，未核 Ramp）。
   - https://news.ycombinator.com/item?id=50819091 （omcnoe，2026-12-09T06:20Z）：“it's not at all a reasonable snapshot of the industry. It's a snapshot of folks who are very price sensitive …”（提到 2025 版“roleplay”，与 2026 版无关，未核）。

## 夸大说法实例（C8）

均为本地存档逐字；时间取自页面自身。

1. 华尔街见闻（经长桥证券转载，原站 wallstreetcn 页未取到；`c-longbridge-wscn.*` 为 403，`c-longbridge-wscn-opencli.txt` 为浏览器取到的转载页文本）。标题：“OpenRouter 年度报告：Agent 消耗近八成 Token，中国大模型拿下流量，闭源巨头赚走 75% 收入”。正文：“开源权重模型在 11 月拿下 73% 至 78% 的 Token 份额，中国实验室贡献了其中八成以上；收入结构上，闭源模型仍拿走约四分之三的支出。” 时间：页面只写“12 小时前”（2026-12-10 00:19 取），搜索摘要为 2026-12-09 04:12，时区未确认。问题：①“支出”在标题变“收入”；②把 73/78%（两个周值）并成“11 月 73% 至 78%”；③“中国实验室贡献了其中八成以上”把 83%（占开源权重 token、窗口到 11 月 9 日）接到 73–78% 后面，读成“中国占全平台 token 的八成”。
2. 腾讯科技/腾讯新闻 https://news.qq.com/rain/a/20261209A08K2U00 ，2026-12-09 14:40（北京）。标题：“过去一年，人类“烧掉”3130万亿Token丨OpenRouter年度报告”；导语：“Stripe旗下AI模型聚合平台OpenRouter刚刚发布《State of AI，2026》年度报告”；“七家中国厂商进入开源模型Token使用量前十，合计占据最近八周87%的开源调用量，DeepSeek一家便拿下65%。”；“2026年11月，开源权重模型贡献了约78%的Token调用量”。问题：①标题“人类烧掉”与报告的 79% agentic 矛盾（正文自己写“人类自主+Agent调用”）；②“DeepSeek一家便拿下65%”紧跟在 87%（Sep 21–Nov 9）之后，但 65% 是 FIG. IV.3 的 11 月份额，近八周内部为 55.0%；③11 月 23 日当周的 78% 写成“2026年11月…约78%”。“Stripe旗下”有一手依据（C7b），不算夸大。
3. 每经网 https://www.nbd.com.cn/articles/2026-12-09/4673866.html ，2026-12-09 19:01:15。标题：“十张图一览2026年AI竞赛：Token消耗一年暴涨25倍，智能体贡献是人类的8.3倍，中国模型拿走开源赛道83%流量，闭源厂商赚走近四分之三收入”；正文：“刚于上月完成被Stripe以逾70亿美元收购的AI模型路由平台OpenRouter”；“闭源模型则赚利润”。问题：①“收入”“赚利润”是 OpenRouter 用户支出，不是实验室收入或利润；②“逾70亿美元”官方从未披露，是匿名消息源（路透/彭博/纽约时报，L4）；③“一年暴涨25倍”是同比 24.6×；“8.3×”是 11-23 当周 agent 对 human 的 token 比，不是全年；④“83%流量”缺“开源权重 token、到 11 月 9 日”。
4. 财联社 https://www.cls.cn/detail/2557321 ，2026-12-09 16:50，赵昊。导语：“可编程金融服务商Stripe旗下的AI模型聚合平台OpenRouter发布了《2026年AI现状报告》”；正文：“Stripe认为，中国AI企业全球采用规模的扩大，也对其商业化与运营能力提出了更高要求。”（后接 Stripe 观察与 Stripe 的 Maia Josebachvili 的发言，来自 Stripe 自己的观点，不是报告内容。）；“七家来自中国，合计贡献了这一阵营83%的用量，DeepSeek排名第一”。问题：把报告数据和 Stripe 的商业观点接在同一节，读者易当成报告结论；83% 未写窗口。该文对 agent 写“约五分之一的生成请求来自智能体，却消耗了近八成的token（…也包括有人在旁监督的任务）”，限定保留较完整，不算夸大。
5. 凤凰网科技 https://tech.ifeng.com/c/8yiFQfwvGAa ，2026-12-09 12:28:58（页面）。页面 `<title>`：“OpenRouter年度报告：智能体占79%词元用量，中国厂商占开源模型用量83%”；正文标题（h1）：“OpenRouter年度报告：智能体吃掉79%的token，中国厂商包揽开源模型超八成用量”。问题：h1 把“占 83%（开源权重 token，窗口到 11 月 9 日）”写成“包揽…超八成”，并去掉“按 key 行为分类的 agentic”“平台”。同站另一篇 https://tech.ifeng.com/c/8yigTiEnsCc （2026-12-09 18:41:06）：标题“中国大模型杀进美国最赚钱的编程付费市场，三家开源厂商份额距Anthropic只差5个百分点”；正文：“截至11月9日当周（四周滚动平均），月之暗面（13%）、智谱（12%）和DeepSeek（9%）三家中国开放权重厂商，合计拿下了34%的编程支出份额。”——三家合计 34% 对一家 Anthropic 39%（FIG. IV.7 与正文有同一组数字）。
6. 至顶网 https://www.zhiding.cn/ai-economy/2026/1209/3209097.shtml ，2026-12-09。标题：“OpenRouter年度报告：AI商业化现“二八倒挂”，开源占近八成流量，钱却进了闭源的“口袋””。问题：“二八倒挂”“钱进了闭源口袋”是平台 spend 份额（71/29），不是 AI 商业化整体。正文写了“2025年12月至2026年11月9日”窗口，较严谨。
7. 同花顺行业动态转载凤凰网 https://field.10jqka.com.cn/20261209/c682693369.shtml ，2026-12-09 13:30:03，标题同 5 的 h1（“中国厂商包揽开源模型超八成用量”），即扫描提到的“包揽”措辞的出处。

## 对读者

- 报告免费公开阅读：https://openrouter.ai/state-of-ai/2026 （页面有“View as deck”“Copy for agent”按钮；出处：`c-report.txt`）。
- 在 OpenRouter 上用 API 的人：8 月 19 日官方博客写“OpenRouter will continue to operate as it is: same mission, same name, same product, same roadmap. If you build on OpenRouter today, nothing about your integration changes.”（`c-or-joining-stripe.txt`，2026-08-19）。该页是 8 月稿，交割后的新承诺我未取到一手页。
- 报告里的可操作信息（均为报告平均值，不是任一模型的价格表）：“Compared with a cached input token, the average uncached input token costs the end user nearly 8× as much, and the average output token costs a staggering 28× as much.”；开源模型 DeepSeek V4.1 Flash 1017 一百万 token 混合有效价 $0.02，Opus 5.5 为 $0.59；同一开源模型在不同推理服务商之间价差近 17×（$0.0064–$0.107，加权均价 $0.019，Oct 31–Nov 30，FIG. VI.2）。
- 用量控制：43% 的 247,000 个 guardrail 设了花费上限；10 月“95% of spend-limited API keys stayed below 80% of their ceiling and only 2% actually hit it”（FIG. VII.4）。零数据留存（ZDR）账户占 token 16%、占支出 22%（FIG. VII.5）。
- 不受影响的人：不用 OpenRouter 的读者不受影响；该报告只统计 OpenRouter 一个平台，报告自己写“OpenRouter isn't the whole market”。

## 截图清单（本组区间 25–36）

| 文件 | 内容 | 工具与说明 |
|---|---|---|
| `25-report-scope.png` | 引言末两段：52×/8.4×/84% 与“3.13 quadrillion … isn't the whole market” | barking shot page + block（700 CSS px，浅色，1218×1084） |
| `26-definitions.png` | FIG. VIII.2 Definitions 全表 | 同上（1224×2644，截全） |
| `27-openweight-tokens.png` | FIG. IV.1，Tokens 标签 | 同上（1224×1038） |
| `28-openweight-spend.png` | FIG. IV.1，**Spend 标签**（Closed 71% / Open-weight 29%） | opencli 浏览器（已登录会话，**深色主题**）：点 SPEND、隐藏页面其余元素、zoom=2 后截屏，再 cropbox 裁掉右侧浏览器翻译插件浮标；该浏览器里页面的“Share”按钮显示为“占比”（疑为站点按浏览器语言本地化的字符串，/ja、/ko 页同位置为 シェア、비중；匿名英文版为 Share），截图前用脚本还原为英文；图内数据未动。脚本 `c-isolate-fig.js` |
| `29-agentic-share.png` | FIG. III.3 | barking shot page + block（1224×1052） |
| `30-agentic-classifier.png` | FIG. III.2 直方图与分类表 | 同上（1224×1355） |
| `31-price-shapley.png` | FIG. V.2（方法说明折叠） | 同上（1224×897） |
| `32-price-weekly.png` | FIG. V.1（Overall 标签） | 同上（1224×983） |
| `33-openweight-labs.png` | FIG. IV.2（Full period 标签） | 同上（1224×1395） |
| `34-coding-share.png` | FIG. IV.7（Tokens 标签） | 同上（1224×1237） |
| `35-price-shapley-note.png` | FIG. V.2，方法说明展开 | opencli 浏览器，深色，同 28 的处理（1316×1606） |
| 36 | 官方帖截图 | **未做**：X 官方嵌入 `platform.twitter.com/embed/Tweet.html` 两次在 headless Chrome 里渲染为空白（见失败抓取）。官方帖内容与时刻已由 fxtwitter JSON 存档 |

27/28 是同一图的两个标签但主题与版式不同（27 浅色窄版、28 深色宽版）：出图时二选一风格。我曾试把 Tokens 标签也用深色宽版截，但切换版式后纵轴标签被裁，故作废；27 的浅色版完整。

后补（出图时按这些摘句找块，`sources/c-report.txt` 与 `c-report-figures.txt` 里逐字可查）：FIG. II.1（“Total tokens rose 25×, from 127 trillion to 3.13 quadrillion.”）、FIG. VIII.1 表（“Tokens 127.1T 3.13Q +2,365%”）、FIG. III.1、FIG. III.4（“Agentic generations are 24× longer than human ones”）、FIG. IV.3（DeepSeek 65% 一段）、FIG. V.4、FIG. VI.2；Stripe 新闻稿与 OpenRouter 加入公告（公开页，C7a）。

## 抽样核对（已做 / 未做）

- 已做：数字对 DOM 文本（`c-report-figures.txt`、`c-report-tabs.txt`）核对；7 家中国开源合计 83.4% 与近八周 87.5% 自行相加；Shapley 各项相加；24.6×；$0.17/$0.88 = −80.7%；$0.14/$0.88 = −84.1%。
- 未做：Stripe 与 OpenRouter 11 月 10 日官方帖的原帖（只有第三方转引，不采信）；华尔街见闻原站页；Reddit 评论；Ramp AI Index。
