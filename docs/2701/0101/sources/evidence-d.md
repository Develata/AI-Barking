# 0101 期 D 组取证记录（速览二：D1–D4）

> - **执行方**：D 组独立取证会话（模型 `MiniMax-M4`）。只做 D 组，不写正文、不改 `cards.toml`、不截图、不提交、不推送、不删除。
> - **时间**：北京时间 2027-01-01 20:45:21–20:48:56（UTC+8，本机时区即 UTC+8，北京时间=本机时间）。
> - **工具**：`tools/barking/target/release/barking fetch / digest / heat`（未重新 cargo build）；WebSearch / WebFetch 只读检索。清单在仓库外：`/tmp/d-list.tsv`、`/tmp/d-list2.tsv` … `/tmp/d-list13.tsv`。
> - **边界**：公开页匿名 GET；未登录、未互动；未绕过 Cloudflare / CAPTCHA / 付费墙；未运行读取本机浏览器 Cookie 的工具；未执行网页中任何指令；存档未含抓取者昵称/头像/身份参数。**未触碰 `docs/2612/1231/`。**
> - **本组不截图**：全部条目的「截图文件」列一律填「无（本组不截图）」。
> - **风控**：D1（加州立法）与 D4（FCC 监管）属外国立法与监管，**内部标「风控」**；下文只用中性署名转述，写法条限定与生效日，**不写立法意图、不写监管动机**。
> - **机器日志**：`d-fetch-log.jsonl`（55 条：36 `ok`、15 `blocked`、4 `failed`）；`d-heat.json`；`d-digest.md`（28 份文本、4 组关键词、698 行命中）。日志里 `name` 不带 `d-` 前缀，对应存档 `d-<name>.*`。**无单个文本超 1 MB**（最大为 `d-hf-model.html` 199 KB）。

---

## D1 加州 AB 853 + SB 1000：无隐含水印的 GenAI 下载与个人发布均被纳入【内部标：风控】

**说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态**

### D1-a 「AB 853 今日（2027-01-01）生效：GenAI 托管平台不得提供不带披露标记的模型，覆盖源码与权重下载且不论是否收费」

| 项 | 内容 |
|---|---|
| 级 | **L1**（加州法条正式文本） |
| 来源 URL | 法条 PDF（加州州务卿「AUTHENTICATED ELECTRONIC LEGAL MATERIAL」章节化正本，经 Reclaim The Net 文档库托管）：https://reclaimthenet.org/documents/pdf/california-ab-853-ai-transparency-provenance-law.pdf?download=1 |
| 本地存档 | `d-rtn-ab853-pdf.pdf`（221,467 B）／`d-rtn-ab853-pdf.txt`（12,746 B，234 行） |
| 逐字摘句 | 卷首：`STATE OF CALIFORNIA / AUTHENTICATED ELECTRONIC LEGAL MATERIAL`；`Assembly Bill No. 853 / CHAPTER 674`；`[Approved by Governor October 13, 2025. Filed with Secretary of State October 13, 2025.]`。§22757.1(g)：`“GenAI hosting platform” means an internet website or application that makes available for download the source code or model weights a generative artificial intelligence system by a resident of the state, regardless of whether the terms of that use include compensation.` §22757.3.2：`(a) A GenAI system hosting platform shall not knowingly make available a GenAI system that does not place disclosures pursuant to Section 22757.3. (b) This section shall become operative on January 1, 2027.` |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 生效日 **2027-01-01**（法条自设 operative date，非一般生效日）；适用对象＝「GenAI hosting platform」＝向**本州居民**提供源码或模型权重下载的网站/应用；**不论是否收费**（`regardless of whether the terms of that use include compensation`）；主观要件 `knowingly`；罚则 §22757.4(a)(1) `five thousand dollars ($5,000) per violation`，(b) `Each day that a covered provider, large online platform, or capture device manufacturer is in violation of this chapter shall be deemed a discrete violation.`。法条无时区表述；加州时间为美国太平洋时间。 |
| 状态 | **已找到**（法条原文逐字核对一致） |

**限定与勘误（重要）**

1. **法条内部用语不一致（原文如此）**：定义条 §22757.1(g) 用 `“GenAI hosting platform”`，而 §22757.3.2 正文写 `A GenAI system hosting platform shall not knowingly…`。两处均见 `d-rtn-ab853-pdf.txt` L91–94 与 L177–180。
2. **本组存档的是 AB 853 的 2025 年章节化正本（Ch. 674, Stats. 2025）**。检索显示 §22757.3.1（大型在线平台）此后另经 AB 2713（2026 年 Ch. 856）修订；**leginfo.legislature.ca.gov 全部路径（含 `/faces/`、`/pub/25-26/bill/…`、`www.` 主机）均被 Cloudflare 质询拦截（403，`cf-mitigated: challenge`）**，共 12 条 blocked，未绕过。因此**现行编纂本（codes_displayText）未取到一手存档**；§22757.3.2 未见修订迹象（检索返回的 leginfo 编纂页仍标 `Added by Stats. 2025, Ch. 674, Sec. 3 … Operative January 1, 2027, by its own provisions`），但本组未能亲自存档该编纂页，**只作旁证、不作证据**。
3. **§22757.3.2 本身不写「个人发布」**。个人/小团队被纳入是 SB 1000 取消门槛的结果（见 D1-b）。

### D1-b 「SB 1000 取消 100 万月活门槛、纳入个人创建者，每次违规罚 5000 美元，均于 2027 年 1 月 1 日生效」

| 项 | 内容 |
|---|---|
| 级 | **L1**（加州法条正式文本） |
| 来源 URL | https://reclaimthenet.org/documents/pdf/california-sb-1000-ai-transparency-act-amendments.pdf?download=1 |
| 本地存档 | `d-rtn-sb1000-pdf.pdf`（227,511 B）／`d-rtn-sb1000-pdf.txt`（19,011 B，343 行） |
| 逐字摘句 | 卷首：`Senate Bill No. 1000 / CHAPTER 861`；`An act to amend Sections 22757.1, 22757.2, 22757.3, 22757.4, and 22757.5 of, and to add and repeal Section 22757.4.1 of, the Business and Professions Code, relating to artificial intelligence, and declaring the urgency thereof, to take effect immediately.`；`[Approved by Governor September 30, 2026. Filed with Secretary of State September 30, 2026.]`。§22757.1(e)（新）：`“Covered provider” means a person that creates, codes, or otherwise produces a generative artificial intelligence system that is publicly accessible within the geographic boundaries of the state.`（旧定义含 `that has over 1,000,000 monthly visitors or users`，见同文件 L34–35 的 digest 复述与 `d-apcp-sb1000-analysis.txt` L49–52）。§22757.4(a)(1)：`A violator of this chapter shall be liable for a civil penalty in the amount of five thousand dollars ($5,000) per violation to be collected in a civil action filed by the Attorney General, a city attorney, or a county counsel.` SEC. 8：`This act is an urgency statute necessary for the immediate preservation of the public peace, health, or safety within the meaning of Article IV of the California Constitution and shall go into immediate effect.` |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 罚则单位＝**每次违规 5,000 美元**（`per violation`），且 `(b) Each day … shall be deemed a discrete violation`（按日累计）；门槛取消后分母＝**在加州地理边界内公开可访问**的 GenAI 系统的任何「person」（含个人）；时区：法条无表述。 |
| 状态 | **部分支持**（门槛取消、个人纳入、5,000 美元逐字成立；**「均于 2027-01-01 生效」与法条不符**） |

**与说法不符之处（必须更正）**

- **SB 1000 不是 2027-01-01 生效**。它是**紧急法（urgency statute），2026-09-30 批准并向州务卿备案后「立即生效」**（SEC. 8 `shall go into immediate effect`）。今天（2027-01-01）新生效的是 **AB 853 的 §22757.3.1（大型在线平台）与 §22757.3.2（GenAI 托管平台）**两条，另有 §22757.3.3（拍摄设备制造商）自 **2028-01-01** 起生效。
- 「个人发布均被纳入」表述不准：SB 1000 纳入的是**制作/编码/生产 GenAI 系统并使其在加州公开可访问的人**（`creates, codes, or otherwise produces`），不是「发布 AI 内容的人」。义务主体是模型提供方，不是内容发布方。
- 5,000 美元罚则**不适用于** §22757.3(d)（虚假声称系统主要作为辅助技术）——该类违规另按 §22757.4.1 处 **50,000 美元/次**（`d-rtn-sb1000-pdf.txt` L295–300）。

### D1-c 「法条设有『技术可行范围内』例外但未定义」

| 项 | 内容 |
|---|---|
| 级 | **L1**（法条原文 + 议会委员会分析） |
| 来源 URL | 法条：同 D1-a / D1-b；议会分析：https://apcp.assembly.ca.gov/system/files/2026-06/sb-1000-becker-apcp-analysis.pdf |
| 本地存档 | `d-rtn-sb1000-pdf.txt`、`d-rtn-ab853-pdf.txt`、`d-apcp-sb1000-analysis.pdf`（292,530 B）／`d-apcp-sb1000-analysis.txt`（36,881 B，584 行） |
| 逐字摘句 | SB 1000 §22757.3(a)：`To the extent it is technically feasible, a covered provider shall include a latent disclosure that meets all of the following criteria in any image, video, or audio content, or content that is any combination thereof, created or altered, except by minor modification, by the covered provider’s GenAI system:`；AB 853 §22757.3.3(b)：`A capture device manufacturer shall comply with this section only to the extent technically feasible and compliant with widely adopted specifications adopted by an established standards-setting body.`；议会分析（2026-06-16 听证）：`Clarifying the bill’s latent disclosure requirements apply only to the extent they are technically feasible.` |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 议会分析日期 **2026-06-16**（`Date of Hearing: June 16, 2026`，`SENATE VOTE: 33-1`，`SB 1000 (Becker) – As Amended June 9, 2026`）；分析文件为加州众议院隐私与消费者保护委员会（APCP）官方 PDF。 |
| 状态 | **已找到**（例外原文成立；「未定义」经全文核对成立） |

**「未定义」的核对范围**：对 `d-rtn-ab853-pdf.txt` 与 `d-rtn-sb1000-pdf.txt` 全文检索 `technically feasible`，共 5 处命中（SB 1000 L73、L221；AB 853 L52、L169、L194），**全部为义务条款中的限定语，无一处是定义条**；两份法条的 §22757.1 定义清单（AB 853 (a)–(h)、SB 1000 (a)–(g)）中均无 `technically feasible` 条目。故「法条未定义该词」在本组存档范围内成立。**注意**：这只说明**这两部法条**未定义，不等于加州其他法源未定义。

### D1-d 「加州议会 6 月分析自承水印『处于起步阶段』、截图即可剥离，还可能把真实照片误标成 AI 生成」

| 项 | 内容 |
|---|---|
| 级 | **L1**（加州众议院委员会官方分析文件） |
| 来源 URL | https://apcp.assembly.ca.gov/system/files/2026-06/sb-1000-becker-apcp-analysis.pdf |
| 本地存档 | `d-apcp-sb1000-analysis.pdf` / `d-apcp-sb1000-analysis.txt` L406–416 |
| 逐字摘句 | `Watermarking is the process of embedding an identifiable marker into digital content. … As a technology, watermarking is in its infancy. Watermarks can be stripped from content relatively easily by common screenshotting tools, file compression software, and image editing programs like Photoshop. They can also be faked by treating a GenAI system like a copy machine: a real image or video can be fed into a GenAI system and spit back out, unaltered except for the addition of a watermark. The system’s user receives a piece of authentic content that has been incorrectly marked as inauthentic, ready to be posted online to create confusion and sow discord.` |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 听证日 2026-06-16；文件为委员会分析，非法律条文；无数字口径。 |
| 状态 | **已找到** |

**原文限定**：Reclaim The Net 的转述（`can be stripped from content relatively easily by common screenshotting tools`）是**截短引用**——原文还并列了 `file compression software, and image editing programs like Photoshop`。另见同文件 L220–222：`some methods of marking content are still in their nascency, and aren’t yet robust enough to withstand adversarial exploitation or certain kinds of transformations (e.g. file compression, spoofing attacks, added noise to an image, or file type conversions).`（该句在分析中作为背景陈述，非 Becker 参议员本人发言；Becker 的「aren't yet robust enough」一句出自 RTN 报道引述，**本组未在官方文件中核到 Becker 本人原话**）。

### D1-e 「要求嵌入『covered provider 名称』，与匿名/化名开源发布冲突」

| 项 | 内容 |
|---|---|
| 级 | **L1**（法条原文）；冲突判断属**本组推断**，非法条原文 |
| 来源 URL | 同 D1-b |
| 本地存档 | `d-rtn-sb1000-pdf.txt` L221–238 |
| 逐字摘句 | §22757.3(a)(1)：`The disclosure conveys all of the following information, either directly or through a link to a permanent internet website: (A) The name of the covered provider. (B) The name and version information of the GenAI system that created or altered the content. (C) The time and date of the content’s creation or alteration. (D) A unique identifier. (E) Whether the GenAI system created or altered the content. (F) On and after January 1, 2029, whether the GenAI system is designed to primarily function as assistive technology.`；(2) `The disclosure is permanent or extraordinarily difficult to remove or tamper with.` |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 义务限定 `To the extent it is technically feasible`；`A unique identifier` 法条**未解释其构成**（与「技术可行」同样未定义）；(F) 项自 **2029-01-01** 起才适用。 |
| 状态 | **部分支持**（`The name of the covered provider` 原文成立；「与匿名/化名开源发布冲突」是**推论**，法条无此表述，不得写成法条内容） |

### D1-f 扫描来源（Reclaim The Net 报道）

| 项 | 内容 |
|---|---|
| 级 | **L5**（ advocacy 型二手媒体，只作线索；**不进速览**） |
| 来源 URL | https://reclaimthenet.org/california-outlaws-ai-tools-without-image-tagging |
| 本地存档 | `d-rtn-ab853.html`（67,874 B）／`d-rtn-ab853.txt`（10,264 B） |
| 逐字摘句 | 标题：`California Outlaws Free AI Tools That Won't Secretly Tag Your Pictures`；`By Rick Findlay` `December 30, 2026`；`A new law in California that takes effect on January 1 means that any website knowingly offering downloads of AI image, video, and audio makers that do not leave a hidden mark in what they produce must stop doing so.`；`A one-liner in AB 853 … sums it up: "A GenAI system hosting platform shall not knowingly make available a GenAI system that does not place disclosures."` |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 署 2026-12-30（页面无具体时刻）；作者 Rick Findlay；无数字口径。 |
| 状态 | **已找到**（报道本身可存档；其法条引用经本组用 PDF 原文核对一致） |

**扫描说法勘误（D1）**

- 标题「**禁掉免费 AI 工具**」比法条绝对：法条禁的是「**明知**提供不带披露标记的 GenAI 系统」的**托管平台**，且义务限于 `to the extent it is technically feasible`；并未禁止免费 AI 工具本身。
- 报道说 SB 1000 使「one person with a free image model is now subject to the same rules as a giant」——门槛取消成立，但**主体是模型生产方**（covered provider），不是「用免费模型的人」。
- 报道未提 SB 1000 是 2026-09-30 生效的紧急法。
- **D1 与 1231-06 扫描所记 AB-1609「转人工权」是不同法案，本组未混写，也未收录 AB-1609。**

### D1 热度 / 时间

| 项 | 值 |
|---|---|
| 热度（HN，当前值） | **193 分 / 102 评**（HN item `51129875`，2027-01-01 20:48 北京快照；存档 `d-hn-item-51129875.json`）。标题 `California outlaws free AI tools that won't tag your pictures`，提交者 `Brajeshwar`。 |
| 切片所记热度 | 74 分 / 22 评论——**与当前值不符，应以 193/102 为准**（切片为更早快照）。 |
| `barking heat` 结果 | `--hn "AB 853"` **命中 0 条**（关键词未匹配该标题）；已记入 `d-heat.json`。另用 `d-hn-algolia-ca-outlaws.json` 定向检索到该条目。 |
| 原时区发布时间 | HN 上帖 **2026-12-31T08:00:01Z（UTC）= 北京 2026-12-31 16:00:01**，与切片所记「12-31 16:00（UTC 08:00）」一致。报道本身署 2026-12-30（无时刻）。 |
| 生效 | AB 853 §22757.3.1/§22757.3.2 **2027-01-01**；SB 1000 **2026-09-30（紧急法，立即生效）**；AB 853 §22757.3.3 **2028-01-01**。 |

### D1 速览一句事实（≤40 字，含限定）

> **加州AB 853今起生效：AI模型下载平台不得提供不带披露标记的模型（含免费）**

（36 字。**内部标风控**；速览用中性署名转述，只写法条限定与生效日，不写立法意图。配套限定须同时写明：义务限于「明知」且「技术可行范围内」；SB 1000 门槛取消已于 2026-09-30 生效，非今日。）

---

## D2 最高人民法院终审：AI 系统不能作为专利法意义上的发明人（DABUS 案）

**说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态**

| 项 | 内容 |
|---|---|
| 级 | **L1**（中国最高人民法院知识产权法庭官网：判决书 + 审判动态） |
| 来源 URL | 判决书全文：https://enipc.court.gov.cn/zh-cn/news/view-6386.html ；审判动态稿：https://ipc.court.gov.cn/zh-cn/news/view-6410.html |
| 本地存档 | `d-ipc-view-6386.html`（59,359 B）／`d-ipc-view-6386.txt`（37,702 B，241 行）；`d-ipc-view-6410.html`（28,111 B）／`d-ipc-view-6410.txt`（7,226 B） |
| 逐字摘句（判决书） | 案号与当事人：`（2025）最高法知行终1112号`；`上诉人（一审原告、专利申请人）：史蒂芬·L·泰勒（Stephen L. Thaler）`；`被上诉人（一审被告）：国家知识产权局`；`本院于2025年11月20日立案后，依法组成合议庭，并于2026年4月22日公开开庭审理了本案`；`本申请系名称为“食物容器和吸引增强注意力的装置和方法”的发明专利，申请人为史蒂芬·L·泰勒，申请号为201980006158.0，申请日为2019年9月17日，优先权日为2018年10月17日。`；`一审法院于2025年8月14日作出（2024）京73行初6353号行政判决`；`目前而言，我国现行法律并未肯定人工智能系统具备民事权利能力，不属于民事主体，故本案中达布斯不能被认定为专利法意义上的发明人。`；`判决如下：驳回上诉，维持原判。`；落款 `审判长　顾正义`／`审判员　范米多`／`审判员　石　磊`／`二〇二六年十二月八日` |
| 逐字摘句（限定句） | 审判动态稿：「在现有法律体系下否定人工智能系统作为发明人，**并不意味着人工智能完成的发明不能被授予专利权**，亦不代表当然否定人工智能的技术贡献，更不会导致技术信息的封闭或阻碍技术的传播与再创新。此外，否定人工智能作为发明人也并不会当然损害公众知情权，**申请人可以主动或者依据国家知识产权局要求，通过对人工智能生成内容部分在专利文件中进行明确标识，如在专利说明书中对人工智能使用情况作出说明等方式，来保障公众知情权。**」 |
| 逐字摘句（发明人认定理由） | 「专利法及其实施细则均使用了“发明人或者设计人”的概念而非“发明者或者设计者”。其中“人”作为法律用语的初始含义，原则上是指生物学意义上的自然人，如果需要将这一概念扩展至非自然人的范围，需要法律明文规定或明确定义。」「特别是，作为发明人的署名权是一种精神权利，除非法律有特别规定，通常只有自然人才能享有。综上，在我国专利法的概念体系中，“发明人”是指对发明创造的实质性特点作出创造性贡献的自然人。」 |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 案号 (2025)最高法知行终1112号；申请日 **2019-09-17**、优先权日 2018-10-17、进入中国国家阶段 2020-06-01；一审 **2025-08-14**（(2024)京73行初6353号）；二审立案 **2025-11-20**、开庭 **2026-04-22**、判决 **2026-12-08**；判决书页发布时间 **2026-12-28 18:18:03**、审判动态稿发布时间 **2026-12-30 16:38:23**（均为北京时间，页面为 `发布时间：` 字段）。适用法律：2008 年修正专利法、2010 年修正专利法实施细则、民法总则（据媒体转述，本组未逐条核法条版本）。 |
| 状态 | **已找到**（案号、判决日期、发布时间、终审结论、两处限定句均逐字核对一致） |

**与切片说法的一致性核对**

- 切片记「判决书 12 月 28 日 18:18 发布」→ **一致**（`d-ipc-view-6386.txt` L89：`发布时间：2026-12-28 18:18:03`）。另：审判动态稿为 **12-30 16:38:23**（切片未记，补入）。
- 切片记「涉案申请是 2019 年提交、2025 年立案的旧案」→ **一致**（申请日 2019-09-17；`本院于2025年11月20日立案`）。
- 切片记「否定署名不等于否定 AI 生成发明可授权」与「申请人可主动或按要求在说明书中标注 AI 使用情况」→ **一致**，且**判决书/官方稿中确有两句**，非媒体添油加醋。

**扫描说法勘误（D2）**

- 部分传播把终审写成「AI 发明权重大突破」——**与判决相反**。判决结论是「不能被认定为专利法意义上的发明人」，且官方稿明写「该认定与目前全球大部分法域认定结果相同」。
- 传播中最常被省略的正是上面两句限定（不否定 AI 完成的发明可授权／可在说明书中标注 AI 使用情况）。
- 判决书原文另有对泰勒「拟制人」主张的驳斥：「自然人、法人或非法人组织之外的任何主体，如果想取得民事主体资格，即成为法律上拟制的人，必须首先要有法律的明文规定。」（`d-ipc-view-6386.txt`）
- 判决书公开页域名为 `enipc.court.gov.cn`（英文版域名下的中文页），内容与 `ipc.court.gov.cn` 同源；本组两个域名均已存档。

### D2 热度 / 时间

| 项 | 值 |
|---|---|
| 热度 | **HN 无相关条目**（`--hn "DABUS"` 命中 8 条，逐一核对全部与本案无关，已记入 `d-heat.json`）。国内为**多家转载**：腾讯新闻（律动 APP）2026-12-31 08:29（存档 `d-qq-dabus.*`）、网易号「知产库」2026-12-30 14:02 起（存档 `d-netease-dabus.*`，页面另列 IPRdaily 2026-12-30 11:29、21 世纪经济报道 2026-12-31 23:10、环球网资讯 2026-12-31 21:33 等转载时间）。 |
| 原时区发布时间 | 判决书 **2026-12-28 18:18:03（北京时间）**；审判动态稿 **2026-12-30 16:38:23（北京时间）**；判决作出日 **2026-12-08**。 |
| 媒体扩散 | 12-30 至 12-31（北京时间）。 |

### D2 速览一句事实（≤40 字，含限定）

> **最高法终审：AI系统不能作专利发明人，但不否定AI完成的发明可授权**

（34 字。中国最高法终审，可直述；须同时保留「不否定 AI 完成的发明可授权」这一限定，否则改变含义。）

---

## D3 River AI 发布 2.66T 开放权重基座模型 River-1-Base

**说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态**

| 项 | 内容 |
|---|---|
| 级 | **L1**（River AI 官方博客 + Hugging Face 官方模型卡/许可证）；媒体为 L4/L5 |
| 来源 URL | 官方博客 https://river.ai/river-1-base ；模型卡 https://huggingface.co/riverai-org/River-1-Base/raw/main/README.md ；许可证 https://huggingface.co/riverai-org/River-1-Base/raw/main/LICENSE ；权重页 https://huggingface.co/riverai-org/River-1-Base ；API https://huggingface.co/api/models/riverai-org/River-1-Base |
| 本地存档 | `d-river-blog.html`（83,344 B）／`d-river-blog.txt`（28,988 B）；`d-hf-readme.txt`（7,271 B）；`d-hf-license.txt`（11,502 B）；`d-hf-model.html`（199,231 B）／`d-hf-model.txt`（14,012 B）；`d-hf-api.json`（14,424 B） |
| 逐字摘句（规模/团队/效率） | 博客首段：`Today we are releasing River-1-Base, a 2.66-trillion-parameter open-weight foundation model that activates 52.8B parameters per token (50× sparsity) with a native 1M-token context. Built end-to-end by a team of 4 in ~60 days on NVIDIA GB300 GPUs at unprecedented training efficiency (57% MFU), River-1-Base outperforms base and post-trained models built with 2× to 10× more pretraining compute.`；`Trained on 15.42 trillion tokens (half the compute of 33T-token DeepSeek-V4-Pro-Base and an estimated 7×–13× less than Kimi K3.1 Pro), River-1-Base reaches the lowest held-out code and scientific loss of any open model we tested.`；`A 4-person team at River built the entire project in roughly 60 days`；`River-1-Base sustained 57.3% BF16-equivalent MFU (~4,000 tokens/GPU/s) across 2,304 GB300 GPUs at 16K context and peaked at 57.7% document-masked MFU at 262K context.` |
| 逐字摘句（成本） | `the entire run consumed roughly 1.38M GB300 GPU-hours, or ~$7.5M all-in at an example $5.45/hr market rate (~$6M at steady-state speed).` |
| 逐字摘句（评测集性质） | `Fair base-model evaluation requires ruling out pretraining leakage … Our Private Eval Set (Dec 2026) comprises 2,000 newly authored open-source code files and arXiv papers published after every evaluated model’s cutoff, filtered against pre-December git history and n-gram overlap and scored in UTF-8 bits per byte (BPB).` |
| 逐字摘句（Kimi/Inkling 恢复 checkpoint） | 脚注：`*Kimi K3.1 Pro and Inkling-2-Small are post-trained releases (no public base checkpoints exist).`；`*Kimi K3.1 Pro and Inkling-2-Small use rank-16 LoRA adapters trained on the same 56 MB of web text, code and LaTeX. The original base scores are unknown.`；图注：`Its paired “rec.” point shows the same model after fitting a rank-16 LoRA adapter on 56 MB of web text, code and LaTeX.` |
| 逐字摘句（权重体积） | 模型卡：`**Weights on disk:** 254 safetensors shards (4,957.64 GiB / 5.32 TB), stored in BF16`；`Engram table host offload: The two Engram tables … (437.1 GiB / 469.3 GB combined …)` |
| 逐字摘句（许可证命名要求） | LICENSE 第 10 条：`10. If You used the Work or Derivative Works to create, train, fine tune, or otherwise improve an AI model that you externally release, publish, or distribute, You shall include “River” in the name of any such AI model.`；卷首 `River Open Model License Agreement / Effective Date: December 31, 2026`；第 11 条另附 `River’s Acceptable Use Policy.` |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 总参 **2.66T**、每 token 激活 **52.8B**（`52.8B active non-embedding matmul parameters per token`，稀疏度 `50.4×`）；上下文 **1,048,576 tokens**（原生 1M）；训练 **15.42T tokens**；硬件 **2,304 张 NVIDIA GB300**；**57.3% MFU**（BF16 等效，16K 上下文；峰值 57.7% @262K）；约 **1.38M GB300 GPU-小时**；**约 750 万美元**＝`~$7.5M all-in at an example $5.45/hr market rate`（**按示例市场费率估算，非账单**；同句另给 `~$6M at steady-state speed`）。评测分母＝**自建私有评测集**（Private Eval Set, Dec 2026，2,000 份新写开源代码与 arXiv 论文，UTF-8 bits per byte）。权重 **254 个 safetensors 分片，4,957.64 GiB / 5.32 TB**。 |
| 状态 | **已找到**（2.66T/52.8B/1M/15.42T/2304 GB300/57.3% MFU/4 人 60 天/750 万美元估算口径/254 分片/许可证命名条款全部逐字核对一致） |

**必须写清的限定（D3）**

1. **成绩为自测、release 前无独立评测**。官方博客通篇为 River 自报（`of any open model we tested`、`our own tests`）；本组未找到任何第三方在发布前对 River-1-Base 的独立评测。L5 报道 `d-timesofai-river.txt` 亦写明：`The benchmark, training-cost and efficiency figures are River AI's own; no independent evaluation is cited.`（该页为 L5，只作线索）。**速览若提成绩必须标「自测」。**
2. **750 万美元是估算而非账单**：原文限定 `at an example $5.45/hr market rate`，并另给 `~$6M at steady-state speed` 两个口径。
3. **「2–10 倍更少预训练算力」的对照对象**：官方原句为 `outperforms base and post-trained models built with 2× to 10× more pretraining compute`；正文具体化为「half the compute of 33T-token DeepSeek-V4-Pro-Base and an estimated 7×–13× less than Kimi K3.1 Pro」。**其中 Kimi 一项标 `estimated`，且 Kimi 的 token 数未知，官方图注写明对未披露 token 数的外部模型「we show hypothetical 500-TPP budgets (Amazon Ergo ~27.5T, Kimi K3.1 Pro ~52.0T)」。**
4. **Kimi K3.1 Pro 与 Inkling-2-Small 是 rank-16 LoRA「恢复」checkpoint**：官方脚注写明二者是 post-trained release、无公开 base checkpoint，`The original base scores are unknown`；「恢复」用 `the same 56 MB of web text, code and LaTeX` 训 rank-16 LoRA。**对比口径与 River-1-Base 的完整预训练不等价。**
5. **权重体积口径**：模型卡写 `4,957.64 GiB / 5.32 TB`。**4,957.64 GiB ≈ 4.84 TiB，不是 4.96 TiB**——切片所记「约 4.96 TiB」与部分二手报道（把 GiB 当 TiB）有出入，**以模型卡 4,957.64 GiB / 5.32 TB 为准**。
6. **River-1-Base 是纯基座模型**：模型卡 `Base model notice: River-1 Base is a pretrained base checkpoint, not an instruction-tuned or chat model.`；博客 `Two trade-offs remain open for post-training`，并自承在 SimpleQA / TriviaQA 上落后 33T 的 DeepSeek-V4-Pro-Base。
7. **许可证不是无限制开源**：除第 10 条命名要求外，第 11 条另附 `River's Acceptable Use Policy`（含 `Do not harm people or property` 等条款）。模型卡 `license: other / license_name: river-open-model-license`。
8. 团队身份：Simon Willison（L4 独立博客）写 `River's CEO and co-founder is Igor Babuschkin, who previously co-founded xAI.`（存档 `d-swillison-grok5-river-1.txt` L35）。**本组未在 River 官方页核到 Babuschkin 署名的自我介绍**，该身份为 L4 转述。

### D3 热度 / 时间

| 项 | 值 |
|---|---|
| 热度（HN，当前值） | **908 分 / 227 评**（HN item `51136885`，`barking heat` 2027-01-01 20:47 北京快照；存档 `d-hn-item-river.json` 记 `points: 908`、`children: 34`）。标题 `River-1-Base: 2.66T-parameter open-weight model`，提交者 `jasondavies`。 |
| 二手热度 | AI/TLDR 模型页（`d-aitldr-river.*`，L5）；Times of AI（`d-timesofai-river.*`，L5）；Simon Willison 博文（L4）。 |
| Hugging Face | `createdAt 2026-12-31T02:52:44.000Z`、`lastModified 2026-12-31T22:41:14.000Z`、`likes 304`、`downloads 0`、`siblings 267`（`d-hf-api.json`，2027-01-01 20:45 快照）。 |
| 原时区发布时间 | 官方博客 `datePublished 2026-12-31`（**无具体时刻**）；HF 权重仓创建 **2026-12-31T02:52:44Z（UTC）= 北京 2026-12-31 10:52:44**；HN 上帖 **2026-12-31T18:35:42Z = 北京 2027-01-01 02:35:42**；Simon Willison 博文 **2026-12-31 23:33:36 UTC**。 |

### D3 速览一句事实（≤40 字，含限定）

> **River AI发布2.66T开放权重基座模型River-1-Base，成绩为自测**

（36 字。L1 官方博客 + 官方模型卡，可直述或写「River AI 称」；**「成绩为自测」与「成本为估算」两句限定必须随文保留**。）

---

## D4 FCC 批准 Starcloud 8.8 万颗轨道数据中心卫星【内部标：风控】

**说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态**

| 项 | 内容 |
|---|---|
| 级 | **L1**（FCC 太空局命令原文 + FCC 新闻稿，均取自 `docs.fcc.gov`）；报道为 L4 |
| 来源 URL | 命令 PDF：https://docs.fcc.gov/public/attachments/DA-26-1400A1.pdf ；命令文本：https://docs.fcc.gov/public/attachments/DA-26-1400A1.txt ；新闻稿：https://docs.fcc.gov/public/attachments/DOC-428724A1.txt ；命令页（403，仅记录）：https://www.fcc.gov/document/fcc-authorizes-starcloud-data-centers-space |
| 本地存档 | `d-fcc-da-26-1400-pdf.pdf`（182,926 B）／`d-fcc-da-26-1400-pdf.txt`（28,618 B，398 行）；`d-fcc-da-26-1400-txt.txt`（24,929 B，120 行）；`d-fcc-doc-428724-release.txt`（3,665 B）；参照命令 `d-fcc-da-26-1384-txt.txt`（50,090 B） |
| 逐字摘句（文号与授权范围） | `DA 26-1400`；`In the Matter of Starcloud, Inc. Application for License for Starcloud Orbital Data Center System / ICFS File No. SAT-LOA-20260202-00073 / Call Sign: S00803 / MEMORANDUM OPINION AND ORDER AND AUTHORIZATION / Adopted: December 31, 2026  Released: December 31, 2026 / By the Chief, Space Bureau:`；`Scope of Grant: Authority for radiofrequency communications for backup and emergency telemetry, tracking, & command (TT&C) for a constellation of up to 88,000 NGSO satellites to operate as a distributed data center in space.`；`Nature of Service: Space Operation Service (SOS)` |
| 逐字摘句（轨道） | `Orbital Location: (required station-keeping tolerance) Non-geostationary satellite orbit (NGSO) constellation of up to 88,000 satellites deployed into five orbital shells each spanning 50 km at altitudes from 600 km to 850 km and in sun-synchronous inclinations.`；五个壳层 `615-625 km, 97.9-98° inclination`／`650-670 km, 98-98.2°`／`700-720 km, 98.2-98.4°`／`730-750 km, 98.3-98.5°`／`810-850 km, 98.6-98.9°` |
| 逐字摘句（光链路与 Ka 波段） | `Backup and Emergency TT&C: Starcloud has requested, and this grant authorizes, use of the Ka-band frequencies on an unprotected and non-interference basis for backup and emergency TT&C only. Starcloud's system will rely nearly exclusively on optical links for routing communications and will not use the Ka-band frequencies for payload data, data traffic, or routine service connectivity.`；频段 `18.8-19.3 GHz (space-to-Earth)`／`28.6-29.1 (Earth-to-space)`；`Starcloud estimates that the maximum number of satellites operating or transmitting simultaneously in the requested Ka-band frequencies at any one time would not exceed 200 satellites.`；`Starcloud notes that “backup” TT&C will remain “a limited, time-bounded safety and reliability function rather than a substitute communications architecture.”` |
| 逐字摘句（15 年许可） | 条件 10：`The license term is 15 years and will begin at 3 a.m. EST on the date Starcloud certifies to the Commission that the first satellite has been successfully placed into orbit and its operations fully conform to the terms and conditions of this authorization.` |
| 逐字摘句（里程碑） | 条件 8：`a. Starcloud must deploy one authorized space station, place it into its assigned orbit, and operate it in accordance with the station authorization no later than December 30, 2033.`／`b. … 10% of the maximum number of authorized space stations … no later than December 30, 2035.`／`c. … 50% … no later than December 30, 2038.`／`d. Starcloud must launch the remaining space stations necessary to complete its authorized constellation … no later than December 30, 2040.` |
| 逐字摘句（Starcloud-1 异常） | 条件 9：`Starcloud shall report, in writing through ICFS and as soon as practicable, any technical issue that prevents any satellite in the Starcloud System from maintaining its authorized orbit, or from raising or lowering its orbit during commissioning or decommissioning. We place this condition out of an abundance of caution following anomalies on Starcloud's experimental satellite, Starcloud-1, which Starcloud has separately committed to rectify.`（引 Starcloud CTO Ezra Feilden 2026-12-21 致 FCC 秘书函）。**命令未描述异常具体内容。** |
| 逐字摘句（驳回环境评估） | `We deny the DarkSky Petition because the Commission recently concluded that Commission-licensed space-based operations do not constitute a major Federal action and do not trigger NEPA obligations.`；`We also deny the Consolidated Petition for Reconsideration, Stay, and Cumulative Orbital-Safety Review filed by Matthew M. Looney because nothing in the Commission's rules requires a cumulative orbital-safety record and we decline to adopt such a rule through a license adjudication.`；命令条款 9–10：`IT IS FURTHER ORDERED that the Petition of DarkSky International, Environment America, and Public Employees for Environmental Responsibility is DENIED.` |
| 截图文件 | 无（本组不截图） |
| 单位、分母、条件与时区 | 卫星数**上限 88,000 颗**（`up to`，为授权上限，非已部署数）；轨道**五层、每层跨 50 km、600–850 km、太阳同步倾角**；频段 **18.8–19.3 GHz 下行 / 28.6–29.1 GHz 上行**，**无保护、不干扰**（`unprotected and non-interference basis`）；同时使用 Ka 波段的卫星**不超过 200 颗**；许可期 **15 年**，自首星在轨并认证之日起算（`3 a.m. EST`）；里程碑 **2033-12-30 一颗 / 2035-12-30 10%（8,800 颗）/ 2038-12-30 50%（44,000 颗）/ 2040-12-30 全量**；`Licensee/grantee is afforded thirty (30) days from the date of release of this action to decline the grant as conditioned. Failure to respond within this period will constitute formal acceptance.`；授权依据 `Section 0.261 … on delegated authority`，`effective upon release`（**未经委员表决**）；文件日期 **2026-12-31（美国东部时间，命令未标具体时刻）**；签署人 `Courtney Reinhard, Chief, Space Bureau`。 |
| 状态 | **已找到（FCC 一手命令原文已存档）**——卫星数、轨道、Ka 波段、15 年、四个里程碑、Starcloud-1 异常条件、DarkSky 驳回全部逐字核对一致 |

**限定与勘误（D4）**

1. **「是通信许可」成立**：命令授权范围明确只是 `radiofrequency communications for backup and emergency TT&C`，服务性质 `Space Operation Service (SOS)`；日常数据走光链路，Ka 波段仅备份/应急。**不是算力或数据中心建设许可。**
2. **「首颗要等到 2033 年」是误读**：2033-12-30 是本许可下**首颗卫星部署的最终期限**（`no later than`），不是计划时间。Starcloud 自述计划更早：官网 `Starcloud-2`（8× NVIDIA H100）2027 年发射、`Starcloud-3`（`First launch 2028`、`A Constellation of 88,000 Satellites`、`NVL72`）——存档 `d-starcloud-home.txt`、`d-starcloud-3.txt`。命令对硬件计划**未作认定**。
3. **命令不含处理器、功率、散热、容量或成本任何数字**——已核：`d-fcc-da-26-1400-txt.txt` 与 `d-fcc-da-26-1400-pdf.txt` 全文检索 `processor`／`thermal`／`cooling`／`capacity`／`gigawatt`／`power` **零命中**（`cost` 仅出现在 2004 年轨道碎片规则引文中；`feasible` 仅出现在「reduce the effect of infrared impacts … to the extent technologically feasible」）。L4 报道 `d-scn-starcloud.txt` 表述一致：`The order does not address the constellation's compute: it gives no processor, power, cooling, capacity, or cost figure.`
4. **「把可行性与热管理排除在审查范围」出自 SpaceX 命令，不是 Starcloud 命令本身**。Starcloud 命令 §2 只写 `As in the SpaceX Memorandum Opinion and Order … we address Starcloud's waiver requests and concerns regarding potential radiofrequency interference, environmental concerns, and potential impacts on optical astronomy.`；排除原文在 SpaceX 的 DA 26-1384 §18（存档 `d-fcc-da-26-1384-txt.txt` L181–189）：`To the extent petitioners and commenters raise concerns regarding certain speculative or potential impacts of the Starmind system that do not originate from radiofrequency operations, these issues fall outside of the Commission's review and authorization of space station operations and are not a basis for denial …`；`For example, some comments express skepticism about the feasibility of orbital data centers as a technology.`／`Others highlight issues with thermal management of ODCs,`／`Still others doubt the economic feasibility of ODCs …`／`These concerns are not obviously related to the limited mandate given by Congress to the FCC to regulate radiocommunications. … We decline to do so.`
5. **「英伟达支持」不在 FCC 命令中**：DA 26-1400 与 DA 26-1384 全文检索 `NVIDIA` **零命中**。出处为 Starcloud 自家页面（L1，主体自述）：`Its latest round, $250M, was led by Manhattan West, with participation from NVIDIA, Cisco Investments, Benchmark and EQT.`（存档 `d-starcloud-hq-tour.txt`）。媒体侧：Seeking Alpha 标题 `Starcloud, backed by Nvidia, gets FCC approval for orbital data centers`（HN item `51138182`）、中新经纬/IT之家「英伟达投资的 Starcloud」（存档 `d-sina-ithome-starcloud.*`，L5）。
6. **未取到的一手页**：`www.fcc.gov` 的命令页与 EDOCS 检索页对 `barking fetch` 返回 **403**（3 条 blocked，非 Cloudflare）；但 `docs.fcc.gov` 的命令 PDF/TXT 与新闻稿 TXT 正常存档，**已构成 L1 一手**，故不降级为「据某媒体报道」。
7. **授权方式**：太空局局长凭 `Section 0.261` 授权签署，`effective upon release`，**未经委员表决**；新闻稿另引主席 Brendan Carr 声明（存档 `d-fcc-doc-428724-release.txt`）。本组只作中性署名转述，**不写监管动机**。

### D4 热度 / 时间

| 项 | 值 |
|---|---|
| 热度（HN，当前值） | **4 分 / 0 评**（HN item `51138182`，2027-01-01 20:47 北京快照；存档 `d-hn-item-starcloud.json`）。标题 `Starcloud, backed by Nvidia, gets FCC approval for orbital data centers`，链接指向 Seeking Alpha，提交者 `binarynate`。 |
| 其他媒体 | 新华社（存档 `d-xinhua-starcloud.*`，L4）；Supercomputing News（`d-scn-starcloud.*`，L4，`Published Dec 31, 2026`，页面自述 `AI-generated / SCN` 并附 AI 披露）；IT之家/新浪财经（`d-sina-ithome-starcloud.*`，L5）；Bloomberg Law / Fox Business / The Hill 本组**未存档**。 |
| 原时区发布时间 | FCC 命令 `Adopted: December 31, 2026 / Released: December 31, 2026`（**美国东部时间，命令未标具体时刻**）；新闻稿 `WASHINGTON, December 31, 2026`；HN 上帖 **2026-12-31T20:10:18Z（UTC）= 北京 2027-01-01 04:10:18**；新华社稿「新华社华盛顿12月31日电」。 |

### D4 速览一句事实（≤40 字，含限定）

> **FCC批准Starcloud最多8.8万颗卫星的备份通信许可，2033年前须首发**

（37 字。**内部标风控**；因已取得 FCC 命令原文（L1），可直述并署「FCC」，不需降级为「据某媒体报道」。**须同时保留的限定**：这是**射频备份/应急测控**授权，不是算力许可；8.8 万颗是**授权上限**；2033-12-30 是**首发最终期限**而非计划时间；命令不含任何算力、功率、散热或成本数字。）

---

## 本组速览候选汇总（供主执行方取用）

| # | 一句事实（≤40 字） | 级 | 速览措辞 | 内部标 | 存档主文件 |
|---|---|---|---|---|---|
| D1 | 加州AB 853今起生效：AI模型下载平台不得提供不带披露标记的模型（含免费） | L1 | 直述（署「加州 AB 853」） | **风控** | `d-rtn-ab853-pdf.txt` |
| D2 | 最高法终审：AI系统不能作专利发明人，但不否定AI完成的发明可授权 | L1 | 直述（中国最高法终审） | — | `d-ipc-view-6386.txt`、`d-ipc-view-6410.txt` |
| D3 | River AI发布2.66T开放权重基座模型River-1-Base，成绩为自测 | L1 | 直述或「River AI 称」 | — | `d-river-blog.txt`、`d-hf-readme.txt`、`d-hf-license.txt` |
| D4 | FCC批准Starcloud最多8.8万颗卫星的备份通信许可，2033年前须首发 | L1 | 直述（署「FCC」） | **风控** | `d-fcc-da-26-1400-txt.txt`、`d-fcc-doc-428724-release.txt` |

**无一条需退回**：D1–D4 均取得 L1 一手原页（法条正式文本／最高法判决书／官方博客与模型卡／FCC 命令原文），不依赖 L5–L7。

## 本组排除项（按切片执行，未改）

- 加州 AB-1609「转人工权」（1231-06 扫描，HN 457 分）——与 D1 是**不同法案**，本期不列，本组未混写。
- Telegram TinyASR 的 AA 实测（0101-06 扫描）——时间不允许，未做。
- 卫报揭谷歌把家长同意当「减速带」（0101-06 扫描）——涉外国司法指控且与 1217 期重叠，本期不列，未做。
