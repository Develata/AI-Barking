# 1224 期 B 组取证：Altman 提议联邦 AI 监管机构与智能上限

> - **取证范围**：主帖二（不起标题，标题归 A 组）。B 组由主执行方（Qoder / MiniMax 家族）用 `barking fetch` / `barking heat` / `barking shot` 直接完成（未派子代理），存档名 `b-*`。
> - **取证时间**：北京时间 2026-12-26 02:47–02:56（UTC+8，本机时区）。
> - **本地存档根目录**：`docs/2612/1224/sources/`。
> - **抓取日志**：`b-fetch-log.jsonl`（11 条：6 条 ok、4 条 blocked、1 条 failed）、`b-shots-log.jsonl`、`b-list.tsv`–`b-list4.tsv`、`b-heat.json`。
> - **原文时间**：原帖 `created_at` 为 `Wed Dec 23 20:56:00 +0000 2026`，即北京时间 2026-12-24 04:56。
> - **超 1 MB 检查**：`b-unite-altman.html` 587,150 B，未超；本组无超 1 MiB 文件。
> - **查重**：`daily-scan.md` 无 Altman 监管提案条目；1223 速览收的是 EIM-1 事件与 golden library，与本条不重叠。
> - **风控**：涉外国政府监管提案，内部标“风控”。正文与卡片中性转述，只写主张者、提案性质、覆盖范围与尚缺要件；自有文字不出现境外平台名与敏感政治词。
> - **取证方式说明**：原帖逐字正文取自公开镜像接口 `api.fxtwitter.com`（无需登录、不绕过付费墙），存档 `b-sama-fxtwitter.json`（含 `raw_text` 全文 2,792 字符，`is_note_tweet: true`）。直连 `x.com`、嵌入页与 syndication 接口均失败，留档见下。TechCrunch 页面内嵌的原帖卡片独立复现了前两段逐字正文，作为旁证。

## 说法核对表

| # | 说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B1 | 原帖开头称模型在某些重要方面已比人聪明，需要联邦政府介入 | L1 | `https://api.fxtwitter.com/sama/status/2135841878721589325` ；`b-sama-fxtwitter.json`（`tweet.text` 第 1 段）；旁证 `b-techcrunch-altman.txt` L154、L164 | `This is an urgent moment for AI. Models are now smarter than people in some important ways, and this is a qualitative shift that requires the attention of the federal government.` | — | 限定语 `in some important ways`（在某些重要方面）必须保留；`qualitative shift`（质变）为原文判断 | 已找到 |
| B2 | 自述已主动大幅放缓能力提升速度，且安全承诺不取决于政府是否监管 | L1 | 同上（`tweet.text` 第 2 段）；旁证 `b-techcrunch-altman.txt` L166、`b-unite-altman.txt` L402 | `To be clear, OpenAI's commitment to safety does not depend on whether or how governments regulate AI. On our own initiative, we have substantially slowed the rate of our capability improvement to focus on safety and security, and our perspective is that proceeding with increasingly intelligent models—at OpenAI and across the industry—depends primarily on confidence in their safety cases.` | `images/b-slowed-raw.png`（第 2 段整段） | `substantially slowed`（大幅放缓）无幅度、无起始时间、无对照指标；全帖 2,792 字符内未出现任何量化口径（已逐段核对 9 段）；同句限定 `at OpenAI and across the industry`（本公司与全行业） | 已找到 |
| B3 | 主张设立有双重任务的联邦机构：防止 AI 造成严重伤害，同时确保人们普遍获得技术及其益处 | L1 | 同上（`tweet.text` 第 3 段）；旁证 `b-unite-altman.txt` L378 | `That is why we are proposing a federal agency with a dual mandate: protecting people from the serious harms AI could cause and ensuring that people everywhere have abundant access to the technology and its benefits.` | — | `proposing`（提议）为原文用词；双重任务并列，不写成“监管机构”单义 | 已找到 |
| B4 | 原则 1：只管少数几家最前沿公司，且只管可能造成灾难性伤害的系统 | L1 | 同上（`tweet.text` 原则 1）；旁证 `b-techcrunch-altman.txt` L158 | `1. Such an agency should focus exclusively on the handful of companies developing the most advanced AI systems, and only on systems reasonably capable of causing catastrophic harm.` | — | `exclusively`（只）与 `only on`（仅限）双重限定；`reasonably capable of causing catastrophic harm`（合理可能造成灾难性伤害）为原文措辞 | 已找到 |
| B5 | 原则 2：设共同能力上限，越线需安全论证；括号内列四种可能度量；并称应能检查开发过程 | L1 | 同上（`tweet.text` 原则 2）；旁证 `b-techcrunch-altman.txt` L158 | `2. It should set common capability limits for the most powerful AI systems, with safety case requirements for advancing beyond them (this could include a general measure of model intelligence, a measurement of specific capabilities, confidence in the model's alignment, and security of data centers). It should be able to inspect development at the companies it regulates, with appropriate safeguards to ensure objectivity, neutrality, and accountability of evaluators.` | — | 括号内四项原样保留（智能总体度量、特定能力、对齐置信度、数据中心安全）；`this could include`（可能包括）表明四项是举例不是定稿；检查权带 `appropriate safeguards`（客观性、中立性、问责）限定 | 已找到 |
| B6 | 原则 3：最终要限制 AI 相对人类的聪明程度，且上限可随人类能力提升而上调；并称设机构优于固定立法 | L1 | 同上（`tweet.text` 原则 3）；旁证 `b-techcrunch-altman.txt` L160 | `3. Eventually, we believe this agency will have to place limits on how smart AI can be relative to people to ensure that people stay in control of the future (these limits can go up over time as human capability increases). We believe an agency is best because both the technology and the underlying science are evolving so rapidly that it will be hard to write durable guidelines in fixed legislation, but other legislative approaches could work.` | `images/b-limits-raw.png`（原则 3 整段） | 括号内“上限可随人类能力提升而上调”为原文；`We believe`（我们认为）为原文判断；句末 `but other legislative approaches could work`（其他立法路径也可能可行）必须一并保留，不写成“只能设机构” | 已找到 |
| B7 | 原则 4：全国框架优于各州逐个立法，仍与加州等州沟通；原则 5：最终由该机构牵头国际标准 | L1 | 同上（`tweet.text` 原则 4、5） | `4. We firmly believe that a national framework is better than a state-by-state approach. In the absence of a federal framework to engage with and given the importance of this moment, we will continue to engage with California and other states to develop workable approaches that respect federal authority over key sectors of the U.S. economy and matters of national security.`；`5. Eventually, this federal agency should lead the development of international standards to promote safety, security, and the broad benefits of superintelligence.` | — | 原则 4 同时写“继续与加州等州沟通”，不写成“反对州立法”；原则 5 用 `Eventually`（最终） | 已找到 |
| B8 | 提案性质：五项原则，不是法案或行政令，无文本、提案人、预算与时间表 | L4 | https://www.unite.ai/sam-altman-proposes-federal-ai-agency-with-capability-limits/ ；`b-unite-altman.txt` L376、L378（Published December 23, 2026；Updated December 24, 2026；By Sophie Denar） | `Altman is outlining a possible regulatory structure, not announcing the creation of an agency or the enactment of federal limits.`；`They build on a proposal OpenAI took to Washington on December 15, which already called for a federal agency with the same dual mandate, capability limits and inspections.` | — | ⚠️ 媒体报道，署媒体名；同页写明该方案建立在 OpenAI 12 月 15 日带去华盛顿的提案之上，即本次不是首次提出 | 已找到 |
| B9 | 其他 AI 公司负责人尚未回应 | L4 | https://techcrunch.com/2026/12/23/sam-altman-proposes-a-new-federal-agency-says-ai-safety-requires-the-attention-of-the-federal-government/ ；`b-techcrunch-altman.txt` L162（`2:19 PM PST · December 23, 2026`，Amanda Silberling） | `Other AI leaders have yet to respond to Altman's proposition, but opinions will likely vary as to how involved the government should be in AI regulation, and how that regulation would affect international labs.` | — | ⚠️ 媒体报道；时点为 12-23 20:19 UTC 前后，不写成“至今无人回应” | 已找到 |
| B10 | 互动数据快照 | L1 | `b-sama-fxtwitter.json`（`tweet.likes` / `views` / `replies`） | 抓取时刻快照：53,322 赞 / 15,294,973 浏览 / 10,806 回复 | — | 快照时刻 2026-12-26 02:50 前后；数值为接口返回值，不是当前值，正文若用须写“抓取时” | 已找到 |
| B11 | 热度：HN 有 4 条相关帖 | — | `b-heat.json`（HN 检索 `Altman agency`、`Altman federal AI`） | 最高 `Sam Altman Calls for Federal AI Agency as Models Surpass Human Intelligence`（19 分 4 评，12-24 05:03）；另有 9 分 4 评（12-24 15:28）、4 分 1 评（12-24 23:50）、5 分 0 评（12-25 02:00，AP 稿） | — | 抓取时刻 2026-12-26T02:52:52+08:00；HN 分数不高，热度主要在原帖互动量与媒体报道 | 已找到 |

## 关键发现与夸大点

1. **“已主动大幅放缓”是全帖唯一没有数字的主张**：L2 段写 `we have substantially slowed the rate of our capability improvement to focus on safety and security`，全帖 9 段、2,792 字符内没有任何幅度、起始时间或对照指标；同段还写 `at OpenAI and across the industry`（本公司与全行业），把范围扩大到全行业。正文只写“未给口径”，不引同期发布作对照。
2. **“限制 AI 相对人类的聪明程度”自带两个松动条款**：括号里写 `these limits can go up over time as human capability increases`（上限可随人类能力提升而上调）；后半句写 `but other legislative approaches could work`（其他立法路径也可能可行）。只引前半句会把它读成硬上限。
3. **提案性质**：原帖用 `we are proposing`；Unite.AI 写 `not announcing the creation of an agency or the enactment of federal limits`，并指出它建立在 OpenAI 12 月 15 日已带去华盛顿的方案之上。TechCrunch 写其他公司负责人尚未回应。正文的“对你”据此写：目前没有约束力，覆盖范围按原则 1 只限少数公司与少数系统。
4. **措辞边界**：`Models are now smarter than people in some important ways` 带 `in some important ways`；`reasonably capable of causing catastrophic harm` 带 `reasonably`；原则 2 的四项度量是 `this could include`（可能包括）。三处限定在正文与卡片译注里都要保留。
5. **截图**：原帖页面无法直连（见下），批注底图改用从 `b-sama-fxtwitter.json` 逐字抽出的本地重排稿 `b-sama-reflow.html`（只放原文字段与原时间戳，未改字、未加头像），`barking shot page file://…` 渲染后按块裁切，卡片 `source` 注明“公开镜像存档本地重排渲染（2026-12-26）”。
6. **扫描勘误**：选题扫描写“原帖 8 小时 3.48 万赞/692 万浏览”，为 12-24 的旧快照；本次抓取时刻为 5.33 万赞 / 1,529 万浏览，正文若用须写“抓取时”。

## 抓取失败 / 未完成

- `b-sama-post`（`x.com/sama/status/2135841878721589325`）：HTTP 200 但 blocked，正文仅 1 个非空白字符（脚本壳）。
- `b-sama-post-xcancel`（`xcancel.com`）：HTTP 451，failed。
- `b-sama-embed`（`platform.twitter.com/embed/Tweet.html`）：HTTP 200 但 blocked，429 B。
- `b-sama-syndication`（`cdn.syndication.twimg.com/tweet-result`）：HTTP 403，blocked（token 值在日志中已记为 `[REDACTED]`）。
- `b-ap-altman`（apnews.com）：HTTP 403，Cloudflare 质询，未绕过。
- `fxtwitter.com` 网页版截图失败（`net::ERR_HTTP_RESPONSE_CODE_FAILURE`），改用本地重排稿。
- 未做的核查：原帖是否附图或视频（接口 `media` 字段为空）；未查 OpenAI 官网是否同步发布这五项原则的正式页面。
