# 1208 期 A 组取证：Knuth 暂停审新勘误

取证子代理模型 ID：`claude-sonnet-5-5`。存档与读取时刻：2026-12-10 00:02–00:20（北京时间，本机 UTC+8）。所有“存档”文件在 `docs/2612/1208/sources/a-*`（HTML/PDF 原件只存本地）。抓取过程见 `capture-log-A.md`。

## 一句话结论（只陈述证据，不下结论）

- Knuth 本人页面（L1）只说：2026-11-25 之后提交的勘误报告他“不会看”，直到他为相关书册发布更新后的已知错误清单；标题称之为“Temporary New Policy”。页面全文**没有**出现 2.56、check、reward、bounty，**没有**写日期。
- 页面 Last-Modified 为 2026-11-26 19:46:24（北京时间）（Thu, 26 Nov 2026 11:46:24 GMT）；Wayback 最早快照 2026-11-27 04:38:35（北京时间）（2026-11-26 20:38:35 UTC）；HN 上公告页本身 2026-11-28 11:49:21（北京时间）就有 629 分帖。即 12-09 的中文稿是在公告页公开约 12–13 天后。“25 November”是提交截止日，不是公告日。
- 讲座内的 17 / 91 / 200+ 封邮件数字只见于一位现场听众的博客转述（L6，单一信源）。没有找到“Knuth 宣布让 AI 帮忙写后几卷”的任何来源；两位现场听众（L6）称他本人没有用 AI 做研究/编程。

## 事实清单

| # | 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| A1a | 暂停范围与恢复条件 | L1 | https://www-cs-faculty.stanford.edu/~knuth/moratorium.html | “Therefore, I shall not be able to look at any error reports submitted after 25 November, 2026, until I've posted an updated list of the known errors in whatever book is involved.”（页面此句为粗体，位于小标题 “The Temporary New Policy” 下） | `images/01-knuth-moratorium.png` | 暂停的是“查看”新报告；25 November 2026 是报告提交日的分界，页面未写时区。恢复条件是按书册发布更新后的已知错误清单，页面未给时间表。存档 `a-moratorium.html/.txt/.headers` | 已找到 |
| A1b | 原因：LLM 使报告增多 | L1 | 同上 | “Alas, the rise of LLMs has increased the productivity of my readers so greatly that error reports are now being submitted much faster than I can read them!” | `images/01-knuth-moratorium.png` | 页面原词是 “LLMs”；Recent News 页同事写作 “the rise of “AI””。页面另有：“Therefore I insist on verifying everything carefully. // That takes time. But the amount of available time is now less than zero.” | 已找到 |
| A1c | “绝大多数是重复” | L1 | 同上 | “Random sampling indicates that the vast majority of errors that have been reported in recent weeks are repeats of issues already submitted by others.” | `images/01-knuth-moratorium.png` | 无具体比例、样本量或时间窗（只说 “recent weeks”），自述的随机抽样，无法外部核验 | 已找到 |
| A1d | 当前是否有书册接受勘误 | L1 | 同上 | “Books for which errata are now welcome” 下唯一一项：“(At the moment I'm swamped, but hoping to add items to this list soon.]” | `images/01-knuth-moratorium.png` | 2026-12-10 00:02（北京时间）存档时清单为空；页面未写时间表 | 已找到 |
| A1e | 公告为临时性质，已收到的报告仍会处理 | L1 | 同上 | “I shall do my best to get through the existing reports as soon as humanly possible.”；小标题 “The Temporary New Policy”；Recent News 页：“Therefore a temporary moratorium has become necessary.” | `images/01-knuth-moratorium.png`、`images/02-knuth-news-drowning.png` | 页面 HTML 注释 “Changed by: Ursula N. Owen, 16 November 2022” 是模板遗留，不是本页日期 | 已找到 |
| A2 | 2.56 美元支票/奖励是否取消 | L1 | https://www-cs-faculty.stanford.edu/~knuth/moratorium.html（全文 grep）；https://www-cs-faculty.stanford.edu/~knuth/taocp.html（奖励说明）；https://www-cs-faculty.stanford.edu/~knuth/boss.html | moratorium 页：全文无 “2.56”“check”“reward”“bounty”“cheque”（本组对 `a-moratorium.txt/.html` 逐词 grep）→ **原文未说取消**。taocp 页 Rewards 一节：“The first finder of any error in my books receives 0x$1.00 (\$2.56), deposited to their account at the Bank of San Serriffe; significant suggestions are also worth 0x$0.20 (\$0.32) each.”（Last-Modified 2026-11-07，页面没有提 moratorium）。boss 页：“These account balances reflect only the rewards for errors reported since the beginning of 2006. Many reward checks were issued during 1968--2005, too numerous to mention here.” 与 “To request early withdrawals, please contact D. E. Knuth at Stanford University.”（Account balances as of 21 June 2026） | `images/07-knuth-taocp-rewards.png` | 奖励在 Knuth 自己的说明里是“记入 Bank of San Serriffe 账户”的 0x$1.00（=$2.56），而不是页面上写“支票”；Wikipedia 与媒体说“支票”。暂停期间不审阅新报告，所以新报告的奖励实际上无法确认——这是推论，原文没写 | 已找到（原文未说取消；奖励说明页仍是原样） |
| A3 | 公告精确发布时间 | L1 元数据 + 档案 | 同 A1；Wayback CDX：`web.archive.org/cdx/search/cdx?url=www-cs-faculty.stanford.edu/~knuth/moratorium.html`（只用来判断时间）；HN 条目 50674452 | 页面未写日期（官方未给日期）。响应头 `Last-Modified: Thu, 26 Nov 2026 11:46:24 GMT`；Wayback 最早快照 20261126203835（该快照字节与本组 12-10 存档逐字节相同，`cmp` 一致）；Recent News 页 Wayback：20261120064145 无 “Help, I'm drowning!”，20261126203716 有 | 无 | Last-Modified = **2026-11-26 19:46:24（北京时间）**（11:46:24 GMT）；Wayback 最早快照 = 2026-11-27 04:38:35（北京时间）（2026-11-26 20:38:35 UTC）；Recent News 增补处于 2026-11-20 14:41:45 至 11-27 04:37:16（北京时间）之间；HN 公告页帖 created 2026-11-28 11:49:21（北京时间）（2026-11-28T03:49:21Z）。Last-Modified 是服务器文件时间，不等于“公告面向公众的时刻”，但与 Wayback 吻合。另：Will Steere 评论（L6）转述讲座中 Knuth 说 “On Thanksgiving I called a moratorium on errors for my books”（2026 年感恩节 = 11-26） | 部分支持（官方未给日期；元数据与档案给出 11-26 的区间） |
| A4a | Recent News 页 “Help, I'm drowning!” 段 | L1 | https://www-cs-faculty.stanford.edu/~knuth/news.html | “Help, I'm drowning! // It is wonderful to have volunteers all over the world who are continually helping me to improve my books by ferreting out mistakes. However, the rise of “AI” has meant that I'm now receiving more reports than I can possibly handle. Therefore a temporary moratorium has become necessary.” | `images/02-knuth-news-drowning.png` | 该段无日期；页面 Last-Modified 2026-12-02 12:51:45（北京时间）（04:51:45 GMT）。该段排在页面最上，下一条是 “Happy 2026” | 已找到 |
| A4b | 讲座简介原话（Knuth 自己的页面） | L1 | https://www-cs-faculty.stanford.edu/~knuth/musings.html | “Significant advances in “artificial intelligence” during recent months have produced new tools that were unthinkable five years ago and unreliable a year ago. But now they are becoming amazingly helpful. I'll try to explain the current status, based on my own experiences as I continue to create new copy for The Art of Computer Programming and to revise the existing volumes of that series of books.” | `images/03-knuth-musings-lecture.png` | 这是讲座**预告**（页面 Last-Modified 2026-10-05 11:17:09（北京时间）），不是讲座结论。原词是 “amazingly helpful”（不是“惊人好用”的比较级措辞）。预告写的是 “create new copy for TAOCP and revise the existing volumes”，没有写让 AI 写作 | 已找到 |
| A4c | 讲座简介原话（Stanford Online 报名页） | L1 | https://learn.stanford.edu/Don-Knuth-2026-Registration-Livestream.html | “Significant advances in “artificial intelligence” during recent months have produced new tools that were unthinkable five years ago and unreliable a year ago. But now they are becoming amazingly helpful.” | `images/04-stanford-online-lecture-abstract.png` | 同页：“Thursday, December 3, 2026, at 5:00 PM PT”（太平洋标准时间，UTC-8）= **2026-12-04 09:00（北京时间）**；同页另有笔误 “Thursday, December 3, 2065”，页面下半是 Lorem ipsum 占位。主执行方若引用此页，注意是模板页 | 已找到 |
| A4d | 讲座录像是否已公开 | L1 | https://online.stanford.edu/donald-e-knuth-lectures | “Note: Thank you for joining us for the December 3, 2026 lecture. It will be uploaded to this page after editing.” | `images/06-stanford-online-lectures-note.png` | 存档与截图时（2026-12-10 00:0x 北京时间）该页只有 2025-12-04 的 “Adventures with Knight's Tours” 视频，2026 讲座尚未上传。官方未给上传日期。YouTube 直播页 `watch?v=-1AajkwngqM` 在 2026-12-10 00:16（北京时间）显示“这是私享视频”（opencli 匿名会话读到页面文字，未存档）。“年底前公开”只见于现场听众博客（见 A5）；HN 评论（L6）称因含私人邮件需剪辑（kneekoo，HN 50778424：“Apparently some private info was shared, and they have to edit that out.”） | 已找到 |
| A5a | 17 / 91 / 200+ 的出处 | L6（单一信源） | https://www.lesswrong.com/posts/g4fRpj6S9joAhSkWk/donald-knuth-near-the-end（作者 hiblick，LessWrong 日期 “4th Dec 2026”；原载 https://www.oblomovka.com/wp/2026/12/03/donald-knuth-near-the-end/，页面日期 2026-12-03） | “From about May of this year, instead of the usual trickle, Knuth started receiving more and more emails. One had 17 errors attached, another 91 errors. Then over two hundred. He's had to suspend his bounty, so he can actually work on anything but errors in his own past.” | `images/08-lw-error-counts.png` | 这是博主对讲座中投影内容的叙述，不是 Knuth 原话；博主自述讲座末尾睡着（“I began to drift off to sleep”）。“suspend his bounty” 是博主措辞，Knuth 页面未用 bounty 一词。36氪转载的 InfoQ 稿（L5，见夸大一节）把这组数字写成 Knuth 在演讲中展示的，并无新信源 | 部分支持（数字存在但单一信源，转述） |
| A5b | 讲座录像“年底前公开” | L6 | 同上 | “When I woke up, Knuth had gone. The YouTube page had finished, the screen turned black, and the stream switched to private, until Stanford copies it over for public viewing closer to the end of the year.” | `images/09-lw-stream-private.png` | 官方（A4d）只写 “after editing”，没写日期；“closer to the end of the year”是博主的说法 | 部分支持 |
| A5c | 讲座中 Knuth 的原话（听众笔记） | L6 | LessWrong 评论区，Will Steere 评论（显示 “5d*”，28 分，截图时刻） | “On Thanksgiving I called a moratorium on errors for my books — I'd never be able to catch up”；“After September 1, it became hard for me to distinguish the work from the best graduate student I've ever had.”；“I'm hoping people will be too busy playing Grand Theft Auto.” | `images/10-lw-comment-knuth-quotes.png` | 听众手写笔记的转述（“some rough impressions from my cow composition book”），不是逐字记录。LessWrong 评论分数会变 | 部分支持（L6） |
| A5d | Knuth 本人是否用 AI / “让 AI 帮忙写后几卷” | L6 | 同上（Will Steere）；HN 50755200 评论 erwincoumans（自称在场）：https://news.ycombinator.com/item?id=50757269 | Will Steere 记 Q&A：“Had he personally used AI to work through problems? … “I haven't. I don't want my brain to rot. All my life I've done things the hard way.”” erwincoumans：“Up until last week he still manually checked each error, even though hundreds of them came in through Claude. … He doesn't use Claude for programming himself, to make sure he doesn't loose his capability (he answered that question from the audience)”（HN 原文拼写 “loose”） | `images/10-lw-comment-knuth-quotes.png` | 两位自称在场的人独立给出一致说法，但都是 L6。“宣布让 AI 帮忙写后面几卷”：本组在 LessWrong 全文、36氪/InfoQ 全文、Knuth 的 musings/news/taocp 页、Stanford Online 页中**均未找到**，百度/WebSearch 搜该句也无结果 | 未找到一手来源（“宣布让 AI 写后几卷”）；反证为 L6 |
| A6 | “Claude's Cycles” 日期与首句 | L1 | https://www-cs-faculty.stanford.edu/~knuth/papers/claude-cycles.pdf | 标题下：“(28 February 2026; revised 14 April 2026)”；首句：“Shock! Shock! I learned yesterday that an open problem I'd been working on for several weeks had just been solved by Claude Opus 4.6 — Anthropic's hybrid reasoning model that had been released three weeks earlier!” | 无（已有存档 `a-cycles-pdf.pdf/.txt`，按任务不截图） | PDF Last-Modified 2026-04-15 05:34:48 GMT（= 04-15 13:34:48 北京时间）；本组 12-10 存档的是 4 月 14 日修订版，不是 2 月 28 日原版；文中有 “Breaking news: The problem for even values of m is no longer in doubt!”（存档文本第 264 行） | 已找到 |
| A7 | HN 热度 | L6 | https://news.ycombinator.com/item?id=50809071；https://news.ycombinator.com/item?id=50674452 | 见下表 | 11（HN 公告页帖头部与一条评论） | 读取时刻 2026-12-10 00:02:54（北京时间）等，见下 | 已找到 |

### A7 热度（Algolia API，`barking heat`；读取时刻 2026-12-10 00:02:54 与 00:03:20，北京时间）

| HN 条目 | item 标题（逐字） | 链接指向 | 分 | 评论 | 发布（北京时间） |
|---|---|---|---|---|---|
| 50809071 | On Donald Knuth’s lecture “Claude and The Art of Computer Programming” | LessWrong 博文（上述 hiblick），**不是** Knuth 公告页 | 992 | 647 | 2026-12-08 22:48:53 |
| 50674452 | Moratorium | Knuth moratorium 页本身 | 629 | 426 | 2026-11-28 11:49:21 |
| 50680168 | Moratorium | `https://cs.stanford.edu/~knuth/moratorium.html` | 482 | 13 | 2026-11-29 01:53:02 |
| 50683063 | Knuth pauses bug bounty because of too many LLM submissions | moratorium 页 | 4 | 4 | 2026-11-29 06:58:04 |
| 50755200 | Stanford Lecture: Dr. Don Knuth – Claude and the Art of Computer Programming | YouTube 直播（现为私享） | 272 | 91 | 2026-12-04 09:36:36 |

扫描称“890 分 579 评”的是 50809071，当前读数 992 / 647；扫描的标题归属无误，但它是博文帖而非公告帖。HN 搜索 “Knuth moratorium” 命中 3 条（上表 3 条）。Reddit 搜索两次均被重定向到登录页，失败，未取得 Reddit 数据。HN Algolia 不提供评论分数（children 的 points 为 null），所以下面“社区质疑”按子树回复数选。

## 可能的吠点（说法 vs 证据）

1. **说法**：“Knuth 取消/关掉 2.56 美元悬赏”（控场AI 标题“$2.56赏金被迫暂停”、赢政天下“暂停50年勘误赏金”、HN 帖 50683063 “pauses bug bounty”）。**证据**：moratorium 页全文无 2.56/check/reward/bounty；只写“2026-11-25 之后提交的报告我暂时不看，直到更新已知错误清单”；taocp 页的奖励说明（0x$1.00 = $2.56）仍在，Last-Modified 2026-11-07。出处：A1a、A2。
2. **说法**：“被迫闭门谢客”。**证据**：页面写的是 “The Temporary New Policy”，并说 “I shall do my best to get through the existing reports as soon as humanly possible”；暂停的只是“新报告”，且是等清单更新为止。他也没拒绝其他联系，只是不看 25 Nov 之后的错误报告。出处：A1a、A1e。
3. **说法**：“Knuth 11 月 25 日公布暂停”（36氪/InfoQ：“最终在 11 月 25 日，Knuth 正式公布…”；赢政天下：“On November 25, 2026 … posted an announcement”）。**证据**：25 November 是页面里的提交分界日；页面 Last-Modified 为 11-26 19:46:24（北京时间）；Wayback 最早快照 11-27 04:38:35（北京时间）。官方未给公告日。出处：A1a、A3。
4. **说法**：中文稿 12-09 当作新消息。**证据**：HN 上公告页本身 11-28 11:49:21（北京时间）就 629 分 426 评；公告页至少 11-26 就在线。12-09 的新增是 12-03 圣诞讲座（及其听众记述）。出处：A3、A7。
5. **说法**：“随机抽样显示近几周绝大多数是别人已报过的重复”读成有统计依据。**证据**：页面只写 “Random sampling indicates that the vast majority…”，无比例、样本量、时间窗，自述。出处：A1c。
6. **说法**：“一封 17 个、另一封 91 个、后来两百多个”像 Knuth 公布的数据。**证据**：只有现场听众 hiblick 的叙述（博主自称听到一半睡着），Knuth 页面与 Stanford 页面都没有这组数字；InfoQ 稿是二手转写。出处：A5a。
7. **说法**：“讲座说 AI 好用得惊人”。**证据**：讲座简介（Knuth 讲座前写的预告，页面 Last-Modified 2026-10-05）原话是 “unthinkable five years ago and unreliable a year ago. But now they are becoming amazingly helpful”，主语是“新工具”，不是“AI 取代人”；讲座内容只有听众转述（L6）。出处：A4b。
8. **说法**：“Knuth 宣布让 AI 帮忙写后面几卷”。**证据**：没有找到来源；听众转述（L6）是他本人没用 AI（“I haven't. I don't want my brain to rot.”；“He doesn't use Claude for programming himself”）；简介写的是 “create new copy for TAOCP and to revise the existing volumes”。出处：A5d、A4b。
9. **说法**：“最新讲座录像已公开 / 年底前公开”。**证据**：官方只写 “It will be uploaded to this page after editing”；YouTube 直播页已是私享；HN 评论称因含私人邮件需剪辑；日期无官方说法。出处：A4d、A5b。
10. **说法**：“Knuth, near the end”式标题读成“Knuth 快不行了”。**证据**：HN 50809071 评论 madcaptenor：“The title is a bit misleading - he's not dying.”（https://news.ycombinator.com/item?id=50809531，评论分数 API 不提供；L6，仅线索）。博文标题是 “Donald Knuth, Near The End”，指的是他对 TAOCP 完成度的担心（“Will he live long enough to see the end of the Art of Programming?”）。
11. **说法**：“Knuth 的新政策是针对 LLM”。**证据**：Recent News 页与 moratorium 页对原因的措辞不同——前者 “the rise of “AI””，后者 “the rise of LLMs”；Knuth 在 Claude's Cycles（A6）与 Recent News 页中同时在欢迎 AI 的结果（如 “‘AI’ greatly surprised me for the first time”）。出处：A4a、A6。

### 社区质疑（HN，仅线索 L6，进正文前须回一手来源）

评论分数 API 不提供，按子树大小选。均取自 `a2-hn-50674452.json`（读取 2026-12-10 00:03 北京时间）。

- mmahemoff（https://news.ycombinator.com/item?id=50675924，子树约 10 条回复）：“Knuth is not closing shop on submissions (as some comments here imply). He's getting too many repeats of the same issues, not surprising when everyone's discovering them with the same technology.” 这条反驳“关门”说法，与页面一致。
- hackermailman（https://news.ycombinator.com/item?id=50675910）：“The problem isn't LLMs it's idiots spamming Knuth errata that's already known because they aren't even bothering to read the output.” 观点性，重复报告的主体是未去重的提交。
- thephyber（https://news.ycombinator.com/item?id=50675996，子树 41 条）：把此类批量提交比作对维护者的 DDoS，并说用代理过滤是对开源维护者新增的负担；是类比，不是对 Knuth 事件的证据。
- 另有 glimshe（HN 50675924 子树）：“Ideally, an AI could check the known errors list he plans to create and flag it to the prompter. Right now that's not possible.” 指出“清单在更新之前，重复无法自动过滤”。

## 夸大说法实例

本组已取到的把本事写歪的稿件（逐字，原站 URL，发布时间，发布方）：

| 稿件 | 原句（逐字） | 与事实的差别 |
|---|---|---|
| 36氪转载 InfoQ，https://36kr.com/p/4104605490464513，2026-12-09 16:09（北京时间，36氪页面所示），极客邦科技InfoQ（作者褚杏娟）；存档 `a-cn-36kr.txt`、截图 `images/05-36kr-infoq-title.png` | 标题：“50多年编程神作遭 AI 疯狂纠错，88岁图灵奖得主被迫“闭门谢客”：“我永远也追不上了””；正文：“Knuth 在演讲中展示了今年以来勘误报告数量的变化。从 5 月左右开始，报告规模明显扩大，单封邮件中的错误数量从 17 个增加到 91 个，后来甚至超过 200 个。”；“最终在 11 月 25 日，Knuth 正式公布…” | 正文自己说的是“暂不审阅此后提交的新错误报告”，标题“闭门谢客”是修辞，正文无对应事实；“17/91/200”写成 Knuth 展示，实际只有听众转述（A5a）；“11 月 25 日正式公布”与页面（25 November 是提交分界、Last-Modified 11-26）不符。正文后半段还引用了讲座听众转述的 “I haven't. I don't want my brain to rot.”，与“让 AI 写”相反 |
| 控场AI，https://kongchang.com/articles/aigong-po-gao-de-na-50nian-xuan-shang-cuo-wu-bao-gao-duo-dao-du-bu-wan-2-56shang，2026-12-09，控场AI（页面未给时刻）；存档 `a-cn-kongchang.txt` | 标题：“AI攻破高德纳50年悬赏：错误报告多到读不完，$2.56赏金被迫暂停”；摘要：“Knuth 暂停 50 年纠错赏金，因 LLM 让错误报告泛滥淹没验证环节。” | Knuth 页面没有写暂停赏金，只写不看 11-25 之后的新报告（A2）；“攻破”是修辞 |
| 赢政天下（winzheng.com），https://www.winzheng.com/article/knuth-suspends-error-bounty-llm-generated-reports，2026-11-29，署名 “News Factory”，页面标注“已核实”；存档 `a-cn-winzheng.txt`；英文版 https://www.winzheng.com/en/article/knuth-suspends-error-bounty-llm-generated-reports，Nov 29, 2026 | 中文标题：“计算机泰斗Knuth暂停50年勘误赏金：LLM轰炸让可用时间归零”；正文：“宣布暂停接受其著作的所有勘误报告”；“这一决定终止了一项延续逾五十年的技术传统。”；“2026年11月25日…宣布即日起停止审阅任何新提交的书籍勘误报告”。英文标题：“Computer Science Titan Knuth Suspends 50-Year Errata Bounty as LLM Barrage Drives Available Time Below Zero”；正文：“The decision ends a technical tradition that has lasted more than fifty years.” | 页面写的是临时政策、只涉及 25 Nov 之后的新报告、等清单更新即恢复；“终止”“所有”“即日起”“赏金”均为文章添加；11-25 不是公告日（A3） |
| Hacker News 帖 50683063（提交者标题），https://news.ycombinator.com/item?id=50683063，2026-11-29 06:58:04（北京时间），4 分 4 评 | “Knuth pauses bug bounty because of too many LLM submissions” | 同上，“bug bounty”是提交者措辞，页面无此词 |

“让 AI 帮忙写后面几卷”“AI 打败了他”两类原句：**本组未找到**。百度结果摘要（AI 摘要，L5，未存档）提到一条腾讯新闻稿，没有给出稿件 URL，本组未能取到腾讯新闻原文，未归档。36氪搜索与 WebSearch 都没有返回“AI 打败 Knuth”类标题。

## 扫描说法勘误

| 扫描说法 | 本组核查 | 判定 |
|---|---|---|
| 暂缓处理 11-25 之后提交的新报告，直到对应卷册勘误表更新 | 页面原文如此 | 相符 |
| “绝大多数是别人已报过的重复” | 页面原文：“the vast majority of errors … are repeats of issues already submitted by others” | 相符（无比例） |
| 暂停的是审阅，不是取消 2.56 美元奖励 | 页面未提奖励；taocp 页奖励说明仍在 | 相符（原文未说取消） |
| 公告精确日期不明（11-25 是截止口径） | 页面无日期；Last-Modified 11-26 19:46:24（北京时间）；Wayback 11-27 04:38:35（北京时间） | 相符；补充了区间 |
| Recent News 页有 “Help, I'm drowning!” 一段 | 存在，原文见 A4a | 相符 |
| 圣诞讲座 12-03 17:00 PT，北京 12-04 09:00 | Stanford Online 与 Knuth musings 页均写 Thursday, December 3, 2026，5pm（PT）；北京 12-04 09:00 | 相符 |
| 简介原话“工具五年前难以想象、一年前还不可靠、现在好用得惊人” | 原话 “unthinkable five years ago and unreliable a year ago. But now they are becoming amazingly helpful”，“amazingly helpful” 译作“惊人地有用”更贴近，不是“好用得惊人”的结论性表述 | 大意相符；措辞见 A4b |
| 录像被转为私密、年底前公开 | “私密”属实（YouTube 页显示私享，2026-12-10 00:16 北京时间）；“年底前”是博主的话，Stanford Online 官方只写 “after editing”，无日期 | 部分与说法不符 |
| 17/91/200+ 只有一位现场听众记述 | 属实：LessWrong/Oblomovka 博主 hiblick；Knuth 页面无此数字 | 相符 |
| 背景：Claude's Cycles 首句 “Shock! Shock!”，2 月 28 日 | PDF 题注 “(28 February 2026; revised 14 April 2026)”，首句 “Shock! Shock! I learned yesterday…” | 相符；补充：存档的是 4 月修订版 |
| HN 相关帖 50809071：890 分 579 评 | 当前 992 分 647 评；标题 “On Donald Knuth’s lecture …”，链接是 LessWrong 博文而非公告。公告页本身的 HN 帖是 50674452（629 分 426 评，11-28） | 数字已更新；归属：这是博文帖。另有 12-04 的 YouTube 直播帖 50755200（272 分 91 评） |
| 中文稿标题“88 岁图灵奖得主被迫闭门谢客”“AI 打败了他” | 前者在 36氪/InfoQ 找到（A8）；后者未找到 | 前者已找到；后者未找到 |
| 另有稿称 Knuth“宣布让 AI 帮忙写后面几卷”，简介里没有这句 | 全部来源均无此句；L6 听众转述相反 | 未找到来源 |

## 对读者

读者能做什么、受不受影响的已核实事实：

- 想给 TAOCP 报错的读者：25 November 2026 之后提交的报告，Knuth 暂不查看，等他发布对应书册更新后的已知错误清单为止（出处 A1a，https://www-cs-faculty.stanford.edu/~knuth/moratorium.html）。2026-12-10 00:02（北京时间）存档时，“Books for which errata are now welcome”清单为空（A1d）。提交前先看该页的清单是否已有对应书册（出处同上）。
- 想拿 $2.56 奖励的读者：奖励规则的官方说明未改——第一位发现者得 0x$1.00（= $2.56），记入 Bank of San Serriffe 账户（https://www-cs-faculty.stanford.edu/~knuth/taocp.html，页面 Last-Modified 2026-11-07）。暂停期间新报告不被查看，奖励能否兑现取决于 Knuth 恢复审阅，原文无时间表（推论，原文没写）。
- 不受影响的人：只是读书、买书的读者；公告只涉及“向 Knuth 提交勘误”（出处同 A1a）。已收到的报告他会尽快处理（“I shall do my best to get through the existing reports as soon as humanly possible.”）。
- 想看圣诞讲座录像的人：官方说编辑后上传到 https://online.stanford.edu/donald-e-knuth-lectures，无日期（A4d）；目前该页仍只有 2025 年的 “Adventures with Knight's Tours”，YouTube 直播页显示私享（2026-12-10 00:16 北京时间）。
- 想报告“已经被别人报过”的错误：奖励只给第一位发现者（taocp 页：“The first finder of any error”）；暂停期间 Knuth 也无法确认谁先谁后。

## 本组未做 / 受限

- 腾讯新闻稿未取到（见夸大一节）。
- Reddit 搜索两次失败（见 `capture-log-A.md`）。
- 公告日期与讲座日期只能给到区间/官方预告；不把 Wayback 快照时间当作发布时刻。
- A1 要求“页面是否写了日期或 last updated”：页面无日期、无 “last updated”，只有 HTML 注释 “Changed by: Ursula N. Owen, 16 November 2022”（模板）与响应头 Last-Modified。
