# 0101 期 A 组取证交卷：Anthropic 确认 Sift 外传聊天标题始于 2024 年 6 月

- 组：A（主帖第一条）。执行：独立取证会话（模型 Claude Fable 5.2）。时间：2027-01-01 北京时间（本机 UTC+8，北京时间＝本机时间）。
- 工具：`tools/barking/target/release/barking`（fetch / digest / heat / shot）。未登录、未互动、未绕过付费墙或人机校验，未运行读取浏览器 Cookie 的工具。
- 截图限制（务必先读）：本环境 Chrome 无法初始化自身沙箱（`sandbox initialization failed: Operation not permitted`），`barking shot page`（网络页）一律失败；`barking` 按设计拒绝对网络页使用 `--no-sandbox`。因此本组截图全部改为**对已存档 HTML 的 `file://` 离线渲染**（`shot render … --chrome-arg=--no-sandbox`，工具允许 file:// 用该参数），再 OCR 定位裁切。图像内容与存档页逐字一致，但**不是实时原页截图**，CSS 由网络加载、JS 未执行。
- 文字层：裁图来自 OCR（`--from`），未生成 `sources/text-layer/*.tsv`；后续 `barking card` 定位 quote 时会走 OCR。
- 索引：`sources/a-digest.md`（17 份文本，3 组关键词）；抓取日志 `sources/a-fetch-log.jsonl`；截图日志 `sources/a-shots-log.jsonl`；热度 `sources/a-heat.json`（`a-heat1.json` 为同一快照的备份副本，内容相同）。

---

## A1 两份官方支持文档：聊天/项目/artifact 标题与页面地址发给 Sift 的时间为 2024 年 6 月至 2026 年 12 月，覆盖 web 与 Claude Desktop 全套餐

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
两份官方支持文档确认：聊天/项目/artifact 标题与页面地址发给 Sift 的时间为 2024 年 6 月至 2026 年 12 月，覆盖 web 与 Claude Desktop 全套餐 | L1 官方支持文档 | ① https://support.claude.com/en/articles/19350237-chat-titles-and-location-data-erroneously-shared-with-our-fraud-prevention-provider → `sources/a-a-sift-support.html` / `.txt`（主执行方 2027-01-01 20:38:55 抓取，200，213,320 字节，sha256 9e253fc98c164f01393826f1011137b11808e5c79cc8083a48029e88adc4adf2）② https://support.claude.com/en/articles/19289096-removing-a-fraud-prevention-test-from-claude → `sources/a-umber-finch.html` / `.txt`（本组 20:46:58，200，224,237 字节） | ① "We recently discovered that we unintentionally sent chat, project, and artifact titles to Sift, a vendor we use to detect fake accounts and fraud. In some limited cases we also shared mobile location data. Sift doesn't need all this data, and we shouldn't have sent it. We're fixing the issue for all users, and Sift is working with us to promptly delete the relevant data from their systems." ／ "Titles were not shared from the Claude API, Amazon Bedrock, Google Vertex AI, Microsoft Foundry, Claude Code in the terminal (CLI), Claude Desktop in third-party (3P) mode, or Claude for Government. Affected surfaces are:" ／ "Claude on the web and Claude Desktop, all plans: June 2024 to December 2026" ／ "Claude Code on the web: January to May 2026" ／ "Claude Code on Claude Desktop: January to December 2026" ／ "Claude Duet on the web and in Claude Desktop: September to December 2026" | `images/a-02-sift-surfaces.png`（首选批注底图：标题＋Updated today＋排除项＋四条受影响表面）；`images/a-01-sift-title-surfaces.png`（备选，第二段顶行被裁半行，不建议用） | 时间区间为文档自述的「受影响表面＋月份区间」，无具体日；"all plans" 未逐项列套餐名（文档全文未出现 Free/Pro/Max/Ultra/Team/Enterprise 字样，Team/Enterprise 不在排除名单内）；文档未给受影响用户数；① JSON-LD `dateModified` = 2027-01-01T02:04:16Z（北京 2027-01-01 10:04:16），页面显示 "Updated today"，抓取时间北京 20:38:55 | 已找到（套餐逐项名单与受影响规模官方未给）

补充（与 1230 期旧版逐字比对）：

- ② 本期抓取版本的 `dateModified` 仍是 **2026-12-29T00:52:55Z**（北京 12-29 08:52:55），与 1230 期存档 `docs/2612/1230/sources/a-claude-support-fraud-test.html` 的 `dateModified` 完全相同。
- 正文逐字一致；差异只有两处：相对时间标签 "Updated today" → "Updated this week"；相关文章列表去掉「Claude Haiku 4.5 was removed from the model selector」、新增本文 ① 的链接。
- 结论：**「两份文档同日更新」不成立**。① 是 2027-01-01 02:04 UTC 更新；② 的时间戳仍停在 2026-12-29 00:52 UTC，覆盖范围与措辞未改。

## A2 移动位置数据在 2025 年 9 月至 2026 年 7 月被「有限收集」

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
移动位置数据在 2025 年 9 月至 2026 年 7 月被「有限收集」 | L1 | 同 A1 ① → `sources/a-a-sift-support.txt` | "Location, in limited cases. If a user had given the Claude mobile app location access, Sift may have collected your device's location on apps released between September 2025 and July 2026." ／ 首段 "In some limited cases we also shared mobile location data." | `images/a-03-sift-location.png`（首选批注底图：标题＋Updated today＋该段） | 适用平台＝Claude 移动应用；条件＝用户已授予位置权限；区间＝**2025 年 9 月至 2026 年 7 月之间发布的应用版本**（文档写的是应用版本发布窗口，不是「收集发生时段」的逐日区间）；"limited cases" 的具体含义与规模**官方未给**（已全文检索 `a-a-sift-support.txt`，无数量、百分比或用户数） | 已找到（「有限」的确切含义与规模官方未给）

## A3 Umber Finch 设备检查仅 12 月 15–27 日、覆盖不到 10% 个人账户

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
Umber Finch 设备检查仅 12 月 15–27 日、覆盖不到 10% 个人账户 | L1 | 同 A1 ② → `sources/a-umber-finch.txt` | "The test ran in Claude Desktop from December 15 to 27 and reached fewer than 10% of Free, Pro, Max and Ultra accounts using the app. It never ran on Team or Enterprise plans, API accounts, or Claude Code in the terminal. You may have been included if you used a personal plan, even on a work device." ／ 首段 "We've updated Claude Desktop to remove a recent fraud prevention test we ran across fewer than 10% of Free, Pro, Max, and Ultra accounts. We did not run this test on Team or Enterprise accounts. The test did not read your chats, documents, or anything you typed." | `images/a-07-umber-finch-scope.png`（标题＋Updated this week＋What this means for you 段） | 分母＝**使用 Claude Desktop 的 Free/Pro/Max/Ultra 账户**（账户占比，非用户占比）；排除＝Team、Enterprise、API 账户、终端 Claude Code；年份由同页 "In December 2026, we ran a test designed to help us better identify the accounts behind this activity" 给出；这组数字**只属设备检查这一起，不适用于 Sift 共享** | 已找到

## A4 聊天标题「可能逐字引用提示词」，页面地址可能含预填提示词

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
聊天标题「可能逐字引用提示词」，页面地址可能含预填提示词 | L1（官方文档）＋L3（研究者仓库 README） | ① 同 A1 ① → `sources/a-a-sift-support.txt`；② https://raw.githubusercontent.com/DavidBellamy/claude-sift-beacon-evidence/main/README.md → `sources/a-bellamy-readme.txt`（20:46:57，200，3,089 字节） | ① "Chat titles. In most cases these are short summaries automatically generated by Claude, but they can also quote prompts word-for-word, and be edited by users directly. Sift has assured us it does not use this title data to train its models. Full conversations were not shared." ／ "Page addresses. If you opened Claude from a link with a pre-filled prompt, the address may have included that prompt. On Claude Console, page addresses may have included search text, usage filters, or the start of a prompt from a shared Playground link. API requests and responses were not shared." ／ ② "Message body text was **not** in this beacon." | `images/a-06-sift-chat-titles.png`（Chat titles 段，下沿不压行）；`images/a-04-sift-chat-titles.png`（同一段，下沿压到下一行，不建议用） | 标题可能携带：Claude 自动生成的短摘要、逐字引用的提示词、用户自行编辑的文本；页面地址可能携带：预填提示词、Console 搜索词、使用筛选条件、共享 Playground 链接的提示词开头；**消息正文与 API 请求/响应不在范围内**（官方文档与研究者 README 口径一致）；这是官方陈述，不是媒体推断 | 已找到

## A5 Rahul Patil 致歉，承诺发布隐私运营原则、审计供应商与自身数据收集；自认「你们大概先从别处读到」

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
Rahul Patil 致歉，承诺发布隐私运营原则、审计供应商与自身数据收集；自认「你们大概先从别处读到」 | L1/L2：官方账号 @AnthropicAI 发帖、署名员工 Rahul Patil（原文经公开镜像取得） | https://x.com/AnthropicAI/status/2138823724597948788 → 公开镜像 `sources/a-fx-anthropic-2138823724597948788.json`（api.fxtwitter.com，20:49:24，200，6,357 字节）；全文另见 `sources/a-aihot-item-apology.txt`（AIHOT 原文转载，含原推链接）与 `sources/a-post-en-163.txt` | "Hi, I am Rahul Patil and I lead engineering here at Anthropic. I've been going deep with the team on all the questions around user privacy and our anti-fraud systems the past few days. It's been a tough process, and we've found some mistakes. I feel those deeply as the head of engineering, and I want to personally apologize for them." ／ "We didn't meet that bar on this front - we disclosed two privacy incidents in the past week, you probably read about them somewhere else before you heard from us directly, and we were too slow in our communication with you." ／ "We'll publish a set of principles on how we'll operate around user privacy that you can hold us to. These might start small but will grow." ／ "We're auditing all our vendor relationships right now, and will report any findings." ／ "We're auditing our own data collection practices and removing anything we don't need, and we'll be transparent with our users about what we need and how we collect it." ／ "We're increasing our staffing and infrastructure investments in this area so we no longer run into this entire class of problems." | `images/a-08-apology-aihot.png`（AIHOT 条目页：来源 @AnthropicAI · X、发布时间 2027-01-01 10:24、原推链接与英文原文；非 X 原站截图） | 发帖时间 `created_at` = Fri Jan 01 02:24:48 +0000 2027（北京 2027-01-01 10:24:48）；镜像快照 20:49 记 10,034 赞 / 929 转 / 5,354 回复 / 3,869,737 次浏览（抓取时点数字）；**职务两种称谓并存**：帖内自述 "I lead engineering here at Anthropic"／"as the head of engineering"，Business Insider 与路透（经中新经纬）称 Chief Technology Officer／首席技术官 | 已找到（原文一手已取得，不再是「仅见转述」）

## A6 致歉与媒体把两起并称「过去一周披露」，而 Sift 共享持续两年半

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
致歉与媒体把两起并称「过去一周披露」，而 Sift 共享持续两年半 | L1/L2（致歉帖）＋L4（Business Insider）＋L1（官方文档） | 致歉帖同 A5；https://www.businessinsider.com/anthropic-collected-sent-user-data-to-vendor-for-2-years-2026-12 → `sources/a-bi-sift.html` / `.txt`（20:46:59，200，402,249 字节；付费墙未绕过，存档含可见段落）；官方文档同 A1 ① | 致歉帖 "we disclosed two privacy incidents in the past week" ／ BI "Anthropic spent the final hours of 2026 apologizing for anti-fraud testing that critics have compared to spyware — which the company now says affected some Claude users' data going back to 2024." ／ 官方文档不写「过去一周」，只写月份区间（见 A1） | `images/a-09-bi-headline.png`（BI 标题、署名与前六段） | 「并称」是致歉与媒体的表述，不是文档的表述；「两年半」只对应 web 与 Claude Desktop 全套餐那一条（June 2024 to December 2026），Claude Code on the web 仅 January to May 2026、Claude Code on Claude Desktop 仅 January to December 2026、Claude Duet 仅 September to December 2026；BI 页面时间戳 2027-01-01T04:53:16.581Z（北京 12:53），署名 Tracy Connor | 已找到（口径差成立）

## A7 Sift 是 Anthropic 公开子处理商名单内既有供应商，用于反欺诈

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
Sift 是 Anthropic 公开子处理商名单内既有供应商，用于反欺诈 | 名单原页 L1 未取得；现有 L4 转述＋L3 研究者 README＋搜索引擎返回的该页渲染文本 | https://trust.anthropic.com/subprocessors → `sources/a-trust-subprocessors.html`（20:46:57，HTTP 200 但 **blocked**：正文仅 20 个非空白字符，Vanta 单页应用；其 GraphQL 端点 https://trust.anthropic.com/graphql 返回 `{"errors":[{"message":"Missing \`signature\` or \`signedAt\`"}]}`，需签名，未绕过）；L4：https://www.tomshardware.com/tech-industry/cyber-security/claude-desktop-sent-plaintext-chat-titles-to-third-party-tracker-sift-through-a-cloaked-subdomain-telemetry-included-hardware-details-timestamps-and-chat-urls-with-zero-exemptions-for-enterprise-customers → `sources/a-toms-sift.txt`（20:46:58，200，1,905,369 字节） | 搜索索引返回的该页渲染文本："Sift Products: All products except Claude for Government Fraud and abuse detection United States www.sift.com"（同页另列 Arkose Labs，用途同为 Fraud and abuse detection） ／ Tom's Hardware："Anthropic's subprocessor page states that Sift assists fraud detection in \"all products except Claude for Government.\"" ／ Bellamy README："Anthropic lists Sift on its public Subprocessor List for *\"Fraud and abuse detection.\"* What these raw files demonstrate is **(1)** first-party CNAME cloaking behind `s-cdn.anthropic.com`, and **(2)** that Sift's default page-view beacon received **plaintext private conversation titles**…" | 无（名单页需浏览器渲染，本环境无法截图） | 用途与覆盖范围三处独立转述一致；**列出时间官方未给**（渲染文本无日期，原页未取得）；「名单内既有」与「两年半外传」的关系按字面写：名单写明用途为反欺诈且覆盖除 Claude for Government 外全部产品，官方文档另称 Sift 不需要全部这些数据、不应用于训练其模型；是否属秘密收集不作推断 | 部分支持（名单原页与列出时间未取得一手）

## A8 热度：AIHOT 单条 +18162、事件榜 165（17:25 峰值）；HN 96 分 + 23 分

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
热度：AIHOT 单条 +18162、事件榜 165（17:25 峰值）；HN 96 分 + 23 分 | L3 平台自报（AIHOT）＋L3 HN Algolia | AIHOT：https://aihot.news/story/04dfcb3a-9bea-416c-a139-98388dbd2128 → `sources/a-story-apology.txt`；https://aihot.news/story/495b3317-b5db-4630-aea2-d05b6bd04e6f → `sources/a-story-sift.txt`；https://aihot.news/ → `sources/a-aihot-home.txt`；https://aihot.news/hot → `sources/a-aihot-hot.txt`；https://aihot.news/items/th0gh5mso7daz27hdl1hs9fve → `sources/a-aihot-item-apology.txt`（均 20:47–20:49，200）。HN：`sources/a-heat.json`（20:49:34 快照，6 组查询，0 失败）、`sources/a-hn-item-*.json`（20:50:34–36 存档） | AIHOT 致歉事件页："榜单热度 159 1月1日 20:45"／"区间峰值 165 1月1日 17:25"；首页 "2Anthropic 工程负责人就隐私事件致歉+19159 热度"；Sift 事件页："榜单热度 52 1月1日 20:45"／"区间峰值 56 1月1日 18:30" | 无 | 全部为抓取时点快照，AIHOT 页面注明「活跃期间每 5 分钟记录一次热度，最多可回看 7 天」。**扫描数字与当前快照分开**：扫描记单条 +18162、事件榜 165（17:25 峰值）；本组 20:47 快照为单条 +19159、事件榜 159（20:45）、峰值 165（17:25）。HN 现值：51141937（支持文档）98 分／5 评，提交 2027-01-01T02:25:31Z（北京 10:25:31）；51141938（致歉帖）18 分／5 评，02:25:45Z；51143717（Business Insider）30 分／4 评，06:52:09Z（北京 14:52）；51134890（Bellamy 仓库）918 分／613 评（heat 20:49；条目 JSON 20:50 记 917 分），提交 2026-12-31T16:22:24Z；51130170（同仓库另一提交）1357 分／2 评，2026-12-31T08:50:46Z；51128617（Bellamy 帖）33 分／8 评，2026-12-31T04:22:46Z。扫描记 96 分 + 23 分，现为 98 分 + 30 分 | 已找到

## A9 说法与证据、夸大原句、扫描勘误、读者影响

说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态
---|---|---|---|---|---|---
A9 汇总：说法与证据、夸大原句、扫描勘误、读者影响 | L1 官方文档＋L2 署名员工＋L4 媒体 | 见 A1–A8；媒体标题存档：`sources/a-huxiu-sift-b.txt`（虎嗅，20:49:02，200）、`sources/a-ifeng-sift.txt`（凤凰网）、`sources/a-sohu-sift.txt`（搜狐）、`sources/a-cnyes-sift.txt`（鉅亨）、`sources/a-sina-post-cn.txt`（新浪 7×24 全文中译）、`sources/a-post-en-163.txt`（网易，含英文原句）、`sources/a-bi-apology.txt`（BI 致歉稿，付费墙未绕过） | 夸大原句（逐字，均出自本组存档）：虎嗅《Claude 承认，他们把你和AI 的聊天全扬了》；凤凰网《偷扫电脑、外传数据，Anthropic跨年夜道歉》；Business Insider 标题 "Anthropic says it 'unintentionally' sent 2 years of user data to outside firm" 与另一篇 "Anthropic Staffer Apologizes for Claude Test Likened to Spyware"；Tom's Hardware 标题 "…with zero exemptions for enterprise customers"；BI 导语 "anti-fraud testing that critics have compared to spyware"（媒体转述社区说法，非官方表述）。另：检索结果中另见网易稿标题《Anthropic承认在两年多时间里与外部公司共享Claude用户数据》，该稿未存档，仅作线索 | `images/a-09-bi-headline.png`、`images/a-08-apology-aihot.png`、`images/a-02-sift-surfaces.png` | 官方文档能支持：标题与页面地址外发、web 与 Claude Desktop 全套餐 2024-06 至 2026-12、少数情况的位置数据。**不能支持**「聊天内容外泄」：文档写 "Full conversations were not shared." 与 "API requests and responses were not shared."；「两年半」不能套到 Claude Code 与 Claude Duet | 已找到

补充：

- 扫描勘误：
  1. 「两份支持文档同日更新」不成立（见 A1）：Umber Finch 文档 `dateModified` 仍是 2026-12-29T00:52:55Z。
  2. 「致歉原文仅见转述」已纠正：官方帖原文已取得（A5）。
  3. HN 96 分 + 23 分已过时，现为 98 分 + 30 分（A8）。
  4. 子处理商名单原页未取得一手，只有多源转述（A7）。
  5. 1231-18 扫描所记 GitHub 缓存证据与本期官方文档不冲突：仓库 `DavidBellamy/claude-sift-beacon-evidence`（`sources/a-bellamy-repo-api.json`：建仓 2026-12-31T04:38:19Z，20:47 快照 568 星／37 fork，默认分支 main）README 写明 "Message body text was **not** in this beacon."，与官方 "Full conversations were not shared." 口径一致；该证据是研究者对 macOS Claude Desktop 本地缓存的取证，官方文档是公司自述的受影响范围，两者互补。
- 读者影响（对你）：
  - 官方给的入口：`sources/a-a-sift-support.txt` 的 "What happens next" 段——"If you use Claude on iOS or Android, make sure your app is version 1.260709 or later. If you use Claude or Claude Duet on the web or in Claude Desktop, refresh any open tabs and restart Claude Desktop. We're auditing the data we share with all other vendors and will share any further updates."（截图 `images/a-05-sift-what-next.png`）
  - 官方仍未给：Sift 受影响用户规模（**官方未给，不推断**）、逐套餐名单、个人自查入口、删除完成时间表。核查范围：Sift 文档全文、Umber Finch 文档全文、致歉帖全文、Business Insider 可见段落。
  - 研究者给的自查方法（macOS Claude Desktop 缓存 grep 命令，见 `sources/a-bellamy-readme.txt`），非官方；README 要求分享输出前抹掉 `S=`、`ui=`、`uu=`。
- 表述约束：全文只用官方支持文档与署名员工致歉的中性表述，不使用定性词；Sift 受影响规模一律写「官方未给」。
