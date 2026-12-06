# 1205 B 组取证：Doomers AI 付费刷屏发布

执行方：claude-sonnet-5-5。取证时间 2026-12-06 23:42 至 2026-12-07 00:10（北京时间，下同；原始时区写在括号里）。
派工单：`.handoff/2026-12-06-1205-evidence.md` 的“B 组”。逐条抓取记录见 `capture-log-b.md`。本文件所有 `b-*` 文件都在本目录 `docs/2612/1205/sources/`，截图在 `docs/2612/1205/images/`。
状态词只用：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。

## 0. 结论先行

1. 博文（tornikeo，L6 个人博客）的核心句 “they paid Doomers AI $100,000 (actually $200,000 now)” 是**部分支持**：Doomers 官网确实把四家都列为自家发布客户，价目页起步价确实从 $100,000（2026-10-10 09:31:35 快照）变成 $200,000（2026-12-06 23:42 现页）。但“起步价”不是“成交价”：Doomers 全站没有写任何一家客户实付多少；博文的 $100,000 本身来自 HN 评论者 cootsnuck 的推断（“at least $100K”）。**没有合同、发票或客户自述**，公开渠道无法得知四家各付了多少。
2. 官网确认的是“起步价翻倍”，不是“这四场各花了 20 万”。10 月那场（TypeSafe）发生在 2026-09-15，当时的价目未存档（Wayback 最早的价目页快照是 10-10）。
3. “付费合作标签”：Doomers 在官网、常见问题、服务条款里反复承诺“每条有偿创作者帖都带 X 的付费合作标签”；公开渠道（fxtwitter 与匿名嵌入）无法验证这些创作者帖带没带标签，因为 Doomers 页面没有列出任何一条具体的创作者帖。四位创始人/公司自己的发布帖，公开 JSON 里没有标签字段（但那些是创始人自己的帖，不属于“有偿创作者帖”，不能由此推出什么）。
4. 博文自相矛盾：正文转述 “FAQ says every paid post carries X’s Paid Partnership label”，但作者在 HN 回复里写 “Marking it as sponsored defeats the purpose”（HN 50774041，12-05 22:42:30 +08）。这是同一作者对“有没有标签”的两种口径，可作吠点。
5. 扩散里出现了几处放大：把“起步价”写成“客户需支付”、把“seeded 80–100 accounts（TypeSafe 一场）”写成“付费账号同时转发”并推广到所有发布（详见 §4）。

## 1. 证据表

字段：说法 | 级 | 一手来源 | 原文摘句（verbatim） | 截图 | 条件/口径/时区 | 状态

### B1 博文原文与发布时间

| # | 说法 | 级 | 一手来源 | 原文摘句 | 截图 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B1-1 | 博文发布时间与作者 | L6（个人博客，作者 Tornike Onoprishvili，HN 用户名 tornikeo，公开署名） | https://tornikeo.com/your-attention-costs-100k/ ；存档 `b-blog.html`、`b-blog.txt`、`b-blog.headers` | 页面日期 “December 5, 2026”；meta `article:published_time` 为 2026-12-05T11:20:00+04:00 | `13-tornikeo-blog.png` | 北京时间 2026-12-05 15:20；原始 +04:00。HN 提交时间 2026-12-05 18:41:53 +08（unix 1796467313，`b-hn-item.json`） | 已找到 |
| B1-2 | 博文断言四场发布是花钱买的 | L6 | 同上 | “It looks like someone built a great demo and went viral on their own. In reality, they paid Doomers AI $100,000 (actually $200,000 now) to organize it. All four of these are listed on Doomers AI’s homepage as their client launches.” | `13-tornikeo-blog.png` | 句子是事实陈述口吻，没有“据推断/至少”之类限定 | 部分支持：“列在首页”已找到（B3）；“paid ... $100,000/$200,000”未找到一手来源（见 B2） |
| B1-3 | 四个名字 | L6 | 同上 | “Four recent AI launches on X: TypeSafe AI (Jev), Tavus (Griffin), Tacit, and Truffle.” | `13-tornikeo-blog.png` | 配图注明 “Screenshots from doomers.ai” | 已找到 |
| B1-4 | 博文把 $100K 推断来源写为 HN 评论 | L6 | 同上；HN 评论 https://news.ycombinator.com/item?id=50028445 | 博文：“a Hacker News commenter (cootsnuck) pointed out that Doomers AI ran the Jev launch and linked to their agency pricing guide, noting that TypeSafe paid at least $100K for the “organic” buzz.” | `20-tornikeo-cootsnuck-inference.png` | 评论者原话见 B5-1；推断，不是 Doomers 或 TypeSafe 披露 | 已找到（引用关系）；金额部分属推断 |
| B1-5 | “80 到 100 个账号 + 几百到几千美元一条 + 服务费 + 视频 = 10 万或 20 万” | L6（作者自算） | `b-blog.txt` | “On the TypeSafe AI launch page, Doomers AI says they seeded the post to 80 to 100 accounts in the first hour. At a few hundred to a few thousand dollars a post, plus the agency fee and a produced video, you reach $100K or $200K fast.” | `22-tornikeo-creator-rates.png`（同页创作者费率段） | 作者没有披露服务费、视频制作费，也没有说 80–100 个账号全部有偿；这是估算，不是披露 | 部分支持（单价区间在 Doomers 页面，见 B2-4；总额是作者估算） |
| B1-6 | 发布流程描述 | L6（转述 Doomers 页面） | `b-blog.txt` ；与 Doomers 页面核对见 B2-6 | “Compress launch day into one hour. The founder posts first from their personal account, usually with a 2+ minute demo video. Fifteen minutes later, Wave 1 of paid creators drops quote-tweets and replies. At 30 minutes, the founder stays in the replies ... A second wave lands six hours later, plus a follow-up post the next day.” | `21-tornikeo-launch-flow.png` | 与 `b-svc-launch.txt`、`b-playbook.txt` 逐项对上（T-12 天定卖点、T-10 天创作者名单“You strike anyone”、T-0 创始人先发、+15 分钟 carrier wave、+30 分钟创始人在回复里、+6 小时第二波、T+1 跟进） | 已找到（转述与 Doomers 自述一致） |
| B1-7 | 标签说法 | L6 | `b-blog.txt` | “Doomers AI’s FAQ says every paid post carries X’s Paid Partnership label.” | `23-doomers-faq-label.png` | 作者写的是“FAQ 说”，没有说自己验证过 | 已找到（FAQ 原文见 B4-1） |

### B2 价目变化（Doomers 自己页面）

| # | 说法 | 级 | 一手来源 | 原文摘句 | 截图 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B2-1 | 现价：起步 $200,000 | L1（Doomers 官网） | https://doomers.ai/guides/ai-marketing-agency ；`b-ds-rates.html/.txt` | “Doomers AI launches start at $200,000 and are scoped to the announcement, so the number is known before the brief is written.” | `14-doomers-price-now.png` | 抓取时间 2026-12-06 23:42:27 +08；页面无“更新日期” | 已找到 |
| B2-2 | 10-10 价：起步 $100,000 | L1（Wayback 存档的 Doomers 官网） | `http://web.archive.org/web/20261010013135id_/https://doomers.ai/guides/ai-marketing-agency` ；`b-wb-agency-20261010013135.html/.txt` | “Doomers launches start at $100,000 and are scoped to the announcement, so the number is known before the brief is written.” | `15-doomers-price-oct.png`（与 14 同一页面段落；Wayback 查看器渲染，备用字体，文字未改） | 快照 2026-10-10 01:31:35 UTC = 09:31:35 +08，比 cootsnuck 评论（01:03:04 UTC = 09:03:04 +08）晚 28 分钟。当时品牌名写 “Doomers”，现写 “Doomers AI” | 已找到 |
| B2-3 | 价格何时改的 | — | CDX 查询 `b-cdx.json` 只返回上面这一条快照 | — | — | 现价页与 10-10 快照之间没有其他快照；前缀查询多次 “Internet Archive: Temporarily Offline”。改价日期只能说“在 2026-10-10 09:31 +08 之后、2026-12-06 23:42 +08 之前” | 未找到一手来源（改价日期） |
| B2-4 | 创作者费率 | L1 | https://doomers.ai/guides/b2b-creator-rates ；`b-ds-creator-rates.txt` | “Tech creators on X charge $250 to $5,000 per sponsored post at 10K to 50K followers, $500 to $5,000 and up at 50K to 250K, and $2,000 to $10,000 or more above 250K. Measured per thousand views, founders, engineers and technical creators usually price at a $40 to $50 CPM.” | `22-tornikeo-creator-rates.png`（博文转述段） | 这是行业费率描述，不是 Doomers 给某客户的实付；博文转述数字与页面一致。Wayback 9-26 版本（`b-wb-rates-20260925210338.txt`，09-26 05:03:38 +08）没有分档美元数字，所以“费率”也是后来才写上的，具体时间未知 | 已找到 |
| B2-5 | 首页价 | L1 | https://doomers.ai/ ；`b-ds-home.txt` | “Launches start at $200,000.” | `16-doomers-clients.png` | 2026-12-06 23:42 +08。Wayback 首页 10-14 / 10-30 / 11-03 版本（`b-wb-home-*.txt`）里没有这句 | 已找到 |
| B2-6 | “80 到 100 个账号” | L1 | https://doomers.ai/work/typesafe-ai-case-study ；`b-cs-typesafe.txt`；10-10 版 `b-wb-typesafe-20261010023215.txt`（10:32:15 +08）与 `b-wb-launch-typesafe-20261010023352.txt` | “Doomers AI seeded the announcement to between 80 and 100 specific accounts... They were reading it, and answering it, in the window the ranker grades a post on.” 随后：“From there the launch travelled on its own. It was picked up organically around the world...” | `18-launch-seeding.png` | 这句只涉及 TypeSafe 一场；没写这 80–100 个账号是否全部有偿，也没写这些账号是否带标签。10-10 版已有同一句，不是事后补写。Tavus 页写的是 “more than 150 founders, creators and builders matched to the brief” 和 “more than 30,000 organic posts”（Doomers 自己的分类，无独立核验方法） | 已找到 |
| B2-7 | 客户实付金额 | — | 上面全部 Doomers 页面 | Doomers 页面没有任何一句写某客户付了多少。`b-g-launch-cost.txt` 只写预算由五项构成：“A launch budget buys five things: creator placements, amplification, narrative and briefing, creative, and your own time.” 并称创作者位 “Usually the largest line” | — | 不要把“起步价”等同于四场的成交价 | 未找到一手来源 |

### B3 四家客户是否在 Doomers 自己页面上

| # | 说法 | 级 | 一手来源 | 原文摘句 | 截图 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B3-1 | 首页客户名单含四家 | L1 | https://doomers.ai/ ；`b-ds-home.txt` | 标题 “AI companies we have launched”，名单含 TypeSafe AI、Truffle、Tacit、Tavus（另有 Glean、micro1、Higgsfield 等约 30 家） | `16-doomers-clients.png` | 2026-12-06 23:42 +08。ScaleDown **不在**首页名单，只在 /work 案例里 | 已找到 |
| B3-2 | 案例页写“Doomers AI ran the launch” | L1 | `b-cs-typesafe.txt`、`b-cs-truffle.txt`（“Doomers AI ran the launch.”）、`b-cs-tacit.txt`（“Doomers AI ran the launch.”）、`b-cs-scaledown.txt`（“Doomers AI ran the launch.”）、`b-cs-tavus.txt`（“Doomers AI handled the amplification”） | 逐字见左 | `16-doomers-clients.png` | Tavus 页写 “Tavus ran the launch with partners it brought in.” 和 “Doomers AI handled the amplification”，措辞不是“ran the launch”，与另外几家略有区别 | 已找到 |
| B3-3 | 10 月就已列出 TypeSafe、Tavus | L1 | Wayback 10-10 `b-wb-work-20261010072412.txt`（15:24:12 +08）、首页 10-14 07:03:38 +08 `b-wb-home-20261013230338.txt` | 10-14 首页快照里 TypeSafe 出现 14 行、Tavus 14 行；10-10 /work 快照里 TypeSafe 12 行、Tavus 9 行；Truffle、Tacit、ScaleDown 在所有 10 月至 11-03 快照中均为 0（这三场发生在 11-30、12-01，晚于这些快照）（这三场发生在 11-30、12-01，晚于这些快照） | — | 所以四家并非博文发表后才补挂 | 已找到 |
| B3-4 | 各家自己的发布帖与数据（fxtwitter 公开 JSON，2026-12-06 23:49 +08 取） | L1（平台公开数据，当日读数） | `b-fx-typesafe.json`（帖 2099925682726002904，@CompleteSkeptic，2026-09-16 02:17:52 +08，views 40,258,119，likes 76,384）、`b-fx-tavus.json`（2105704169009246248，@tavus，2026-10-02 00:59:30 +08，views 21,336,732）、`b-fx-truffle.json`（2127462674107859063，@itsalltruffles，2026-12-01 02:00:02 +08，views 2,546,215）、`b-fx-tacit.json`（2127779433050501417，@tbenst，2026-12-01 22:58:43 +08，views 10,962,778）、`b-fx-scaledown1.json` / `-2.json`（@neal_k_patel，10-13 20:04:40 / 12-01 22:00:52 +08，1,793,558 / 1,605,629） | 例：Tacit “We’ve raised $93.5M from @khoslaventures, @generalcatalyst ...”；TypeSafe “After co-inventing ChatGPT, I kept asking myself: why have superhuman chat models not led to AGI?” | `19-x-embed-typesafe.png`、`24-x-embed-tavus-truffle-tacit.png`（官方匿名嵌入渲染） | 浏览数是读取时点的累计值，Doomers 页面上的 40.2M / 21.3M 与此一致；Doomers 首页写 “Tacit 20M+ impressions” 指整条时间线的总曝光，主帖本身 10.96M，口径不同 | 已找到 |
| B3-5 | 创始人粉丝数 | L1 | Doomers：“40.2M views from a founder account that had 1,500 followers.” fxtwitter 现读：@CompleteSkeptic 159,357 followers | — | — | 1,500 是发布前，159,357 是 2026-12-06 现读，发布后涨粉；两者不矛盾，但引用“从 1500 粉到 4000 万”时要写明是发布前 | 已找到 |
| B3-6 | Doomers 与 ScaleDown 的利益关系 | L1 | `b-cs-scaledown.txt` | “Doomers AI is also an investor in ScaleDown.” 另 `b-facts.txt`：“Doomers AI has invested close to $1M of its own money in companies it launched.” | — | 其余三家是否有 Doomers 投资，页面没写 | 已找到 |

### B4 付费合作标签

| # | 说法 | 级 | 一手来源 | 原文摘句 | 截图 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B4-1 | Doomers 承诺每条有偿帖都带标签 | L1 | https://doomers.ai/faq ；https://doomers.ai/work/typesafe-ai-case-study ；https://doomers.ai/terms §9；https://doomers.ai/about；https://doomers.ai/services/launch | FAQ：“Yes, every time. Every creator post we place carries X’s paid partnership label.” 案例页：“The creators in a Doomers AI launch are paid for their posts, and every compensated post carries X's paid partnership label.” Terms §9：“Every creator post placed through a Doomers AI launch carries X's paid partnership label ...”；About：“Every post is paid, disclosed with X’s paid partnership label and approved by the client before it ships.” 服务页：“creators who will not tag do not run in our launches.” | `17-doomers-label.png`、`23-doomers-faq-label.png` | 这是 Doomers 对自己服务的**承诺**，不是第三方核验。10-10 Wayback FAQ（19:30:26 +08）已有同样措辞，10-24 的 paid-disclosure 指南（Wayback 10-25 05:46:07 +08）也已存在，不是被曝光后才补 | 已找到（承诺原文）；承诺是否兑现：未找到一手来源 |
| B4-2 | 四家公司自己的发布帖有无标签 | L1（公开 JSON / 嵌入） | `b-fx-*.json`（七个文件）逐个检查，无 paid-partnership / promoted / sponsored 字段；嵌入渲染见截图 | — | `19-x-embed-typesafe.png`、`24-x-embed-tavus-truffle-tacit.png`：渲染里可见帖文、浏览量，未见付费合作标记 | 只能说“公开渠道看不到标签”。但这些是创始人/公司自己的帖，本来就不是“有偿创作者帖”；Doomers 的承诺只覆盖创作者帖。fxtwitter 是否会输出标签字段未验证，因此不能把“没看到”写成“没有” | 公开渠道无法判断 |
| B4-3 | 创作者波次帖（第一波 +15 分钟的引用/回复）有无标签 | — | Doomers 页面没有列出任何一条具体的创作者帖的链接或帐号；Tavus 页只写 “more than 150 founders, creators and builders matched to the brief”，Truffle/Tacit/ScaleDown 页只写 “the creator wave” | — | — | 没有已知的有偿帖 ID，无法抽样。HN 评论里的说法都是个人印象：seizethecheese “the ‘boosters’ don’t generally disclose it”（12-05 21:57:57 +08，50773610），后又写 “I think some do and some don’t. I previously looked at the Jev launch and saw a mix”（12-06 00:32:10 +08，50775138；匿名可见的个人观察，无帖子链接，不可核）；jefftk “I haven’t checked whether they actually do”（12-06 00:39:57 +08，50775226）；nrmitchi 推断“business model wouldn’t work if they were adding disclosures”（50775202），均无证据 | 公开渠道无法判断 |
| B4-4 | X 官方规则：有偿合作帖必须带标签 | L1（X 官方帮助页） | https://help.x.com/en/rules-and-policies/paid-partnerships-policy ；`b-x-policy.txt`（opencli 读取，已删除登录账号信息行） | “Posts that are part of a Paid Partnership published as an organic Post must have the “Paid Partnership” disclosure on.” “Paid partnerships are when brands compensate creators or users to promote their products or services.” | — | `curl` 取该页被 Cloudflare 403（`b-x-paid-help.html` 存的是挑战页）；正文是浏览器渲染后取得，页面无明确“更新日期” | 已找到 |
| B4-5 | 美国 FTC 规则：对读者的含义 | L1（联邦法规 16 CFR Part 255） | https://www.ecfr.gov/current/title-16/chapter-I/subchapter-B/part-255 ；`b-ftc-ecfr255.txt`（§255.5 在第 557 行，§255.1(f) 在第 410 行） | §255.5(a)：“... such connection must be disclosed clearly and conspicuously. Material connections can include a business, family, or personal relationship. They can include monetary payment ...” §255.1(f)：“Advertising agencies, public relations firms, review brokers, reputation management companies, and other similar intermediaries may be liable for their roles ... by hiring and directing endorsers who fail to make necessary disclosures.” | — | eCFR “current” 版本，2026-12-06 23:58:54 +08 取。条文本身不涉及 Doomers，是否违规需要看具体帖子，**这里不判断**。FTC 另一页 Disclosures 101 的猜测 URL 404，没有取到；NMS 文章引用了该指南，是转引（`b-m-nms.txt`），未核到原页 | 已找到（法规原文）；对具体帖子是否合规：未找到一手来源 |

### B5 回应与反驳

| # | 说法 | 级 | 来源 | 内容 | 状态 |
|---|---|---|---|---|---|
| B5-1 | cootsnuck 的原始评论 | L6 | https://news.ycombinator.com/item?id=50028445 ；`b-hn-cootsnuck.json`、`b-hn-cootsnuck-fb.json` | 评论时间 2026-10-10T01:03:04Z = 09:03:04 +08（所在帖 story 50023450，回复 50025232）。原文：“> On top of that they have very strong marketing muscle that took the AI world by storm. Not them per se, but doomers.ai [0] which is a uh... "launch virality agency". So less that Typesafe has a strong marketing muscle, and more that they paid at least $100K [1] for "organic" buzz.” [0] 链到 `doomers.ai/work/typesafe-ai-case-study`，[1] 链到 `doomers.ai/guides/ai-marketing-agency`。 | 已找到 |
| B5-2 | Doomers 本身的公开回应 | — | 对 doomers.ai 全站取证页、HN 评论、四家公司发布帖均未发现针对该博文的声明或回复；HN 评论作者名里没有以 doomers 开头的账号（只按用户名前缀查） | 12-07 00:10 +08 前未找到。**只检索到上述范围，不排除 X 上的回应（未登录 X，没查）** | 未找到一手来源 |
| B5-3 | 四家公司/创始人的回应 | — | 同上 | 未发现回应 | 未找到一手来源 |
| B5-4 | 博文作者在 HN 的补充（作者本人，L6） | L6 | 50774041（12-05 22:42:30 +08）：“I’m afraid that’s the entire point. Marking it as sponsored defeats the purpose.” 50774199（22:59:53）：“I don’t know if it’s illegal, but it damn sure feels immoral.” 50774055（22:44:04）：“> Your post is #1 on HN, did you pay for that? Lol, I wish. I have no products to market to HN.” | 作者自称“有点酸”（“I’m feeling a bit bitter”）；对标签的态度与正文转述 FAQ 不一致（见 §0 第 4 点） | 已找到 |
| B5-5 | HN 讨论规模 | L6 | https://news.ycombinator.com/item?id=50772169 ；`b-hn-item.json`、`b-hn-algolia.json` | 2026-12-06 23:42 +08 读数：score 1196、descendants 484（Algolia 展开 484 条评论）；`barking heat --hn` 关键词检索 0 命中，所以直接用 Firebase/Algolia | 已找到 |

### B6 扩散与夸大

见 §4。

## 2. 可能的吠点（说法 vs 证据）

每条写清：说法、证据、数字/单位/基线/来源。

1. **“花了 10 万 / 20 万美元买的” vs “官网写的是起步价”**
   - 说法：博文与多篇转载，“they paid Doomers AI $100,000 (actually $200,000 now)”。
   - 证据：Doomers 价目页起步价 $100,000（2026-10-10 09:31:35 +08 快照）→ $200,000（2026-12-06 23:42 +08），均写 “start at”，并写 “scoped to the announcement”（按公告定范围）。四家实付金额没有任何公开来源。$100,000 的“实付”来自 HN 评论者 cootsnuck 的推断，博文引用时在 “at least $100K” 之外删去了 “at least”，并把推断写成事实。
   - 基线：Doomers 的预算说明里创作者位 “Usually the largest line”，所以总价可高于起步价；也可能因合同条款不同而异（价格页未写）。我们不推断。
   - 来源：`b-wb-agency-20261010013135.txt`、`b-ds-rates.txt`、`b-hn-cootsnuck.json`、`b-blog.txt`。

2. **“起步价翻倍” 与 “这四场当时也贵了一倍”**
   - 现价页是 12-06 的价目；TypeSafe 发布在 09-15，Tavus 在 10-01，Truffle 在 11-30，Tacit/ScaleDown 在 12-01。Wayback 最早价目页是 10-10 $100,000，之后改价日期未知，所以 11-30 / 12-01 那三场适用哪一档价目无法判断。

3. **“看似自发的热度其实是 80–100 个付费账号” vs “官网写的是 seeded 80–100 个账号（TypeSafe 一场）”**
   - 证据：TypeSafe 案例页 “seeded the announcement to between 80 and 100 specific accounts”，随后 “From there the launch travelled on its own. It was picked up organically around the world”。Doomers 自己说前 80–100 个是布置的、后面是自发传播；Tavus 页是 150+ 个账号和 30,000+ 条“自然”帖（口径是 Doomers 自己的，无独立核验）。
   - 吠点是反差：Doomers 一边卖“让你的发布出现在每个操盘者的信息流”（“We ENGINEER the X algorithm to put your launch on every operator's feed.”首页原文），一边在案例页把大部分浏览量归为“organic pickup”。两者的比例没有公开数据，不能量化。

4. **“每条有偿帖都有付费合作标签” vs 无法验证**
   - Doomers 承诺 5 处（FAQ、案例页、条款 §9、About、服务页）；X 官方规则要求；博文作者在 HN 说 “Marking it as sponsored defeats the purpose”；HN 评论者 seizethecheese 称看过 Jev 的发布，“saw a mix”（有的带有的不带，50775138，无链接，不可核）。公开渠道没有一条具体创作者帖可核。吠点是“承诺很强，证据为零”，不要写成“没有标签”。

5. **“利益相关” vs “案例页自己写了”**
   - ScaleDown 案例页：“Doomers AI is also an investor in ScaleDown.”；Doomers 称自己投了接近 $1M 的资金到发布过的公司（`b-facts.txt`）。案例页同时拿 ScaleDown 的 OpenRouter token 量当“发布成果”。

6. **口径对比（给卡片用时要自己核）**：Doomers 首页 “Tacit 20M+ impressions” 是整条时间线总曝光；主帖 10,962,778 views（fxtwitter，12-06 23:49 +08）。博文/转载写的“两千多万”如果指主帖，口径不符。

7. **博文自己也在做“被买的注意力”**：HN 评论 50772467（agnosticmantis）：“Ironically TFA (inadvertently) serves as marketing content for the marketing agency”；kshri24 怀疑是否 Doomers 付费的元营销（50772536）。无证据，只是社区猜测，L6。

## 3. HN / 社区评论（L6）

时间均为北京时间，HN 原文 UTC 已换算。无逐条分数（Algolia 的评论 `points` 为空）。链接格式 `https://news.ycombinator.com/item?id=<id>`。

| id | 用户 | 时间 (+08) | 要点（原文摘句） |
|---|---|---|---|
| 50772323 | idiliv | 12-05 19:13:52 | “Wondering now if - Jev topping HN happened organically, or - Jev going viral on Twitter/X helps to boost your HN rank ..., or - doomers.ai (secretly) covers more than just X virality?”（提出 HN 排名是否也受影响；Doomers 页面没有提 HN） |
| 50772497 | robertjwebb | 12-05 19:40:11 | 用 “payola” 类比：此类付费推广与未披露的电台付费点播相似 |
| 50772535 | padolsey | 12-05 19:44:58 | 问是否违反 X 条款，称“a secondary illicit ad marketplace”（评论者的看法，无证据） |
| 50775140 | nrmitchi | 12-06 00:32:21 | “this is just coordinated influencer marketing ... the vast majority of that budget is influencer spend.”（反对博文夸大；并推断无标签。后由 50775467 更正：“You’re right; I read the article multiple times and don’t know how I missed that”，指文章说 FAQ 承诺有标签） |
| 50775226 | jefftk | 12-06 00:39:57 | “The article says ‘Doomers AI’s FAQ says every paid post carries X’s Paid Partnership label’, but I haven’t checked whether they actually do. I think maybe what’s happening is that the initial post from the founder’s account is not paid, and then the influencer boosting posts are paid.”（最接近本文证据口径的推理：创始人主帖不是有偿帖） |
| 50778092 | xpayer（自称小型 AI 创业公司 CEO，一次性账号） | 12-06 05:36:23 | “First off, they work. About 80% of our cash burn is spent on advertising ... it’s been the #2 most successful allocation of marketing capital”（匿名自述，不可核；说明确有创业公司买此类服务） |
| 50774906 / 50780639 | BobaFloutist / HWR_14 | 12-06 00:09:36 / 12-06 11:32:34 | “Isn’t this explicitly illegal in the US?” / “It violates FTC rules. I don’t know whether that makes it a criminal matter or just a civil one.”（评论者对法律的判断，本文只引 §255.5 原文，不判案） |
| 50775138 | seizethecheese | 12-06 00:32:10 | “I think some do and some don’t. I previously looked at the Jev launch and saw a mix”（关于标签的个人观察，无链接，不可核；这位用户另在 50773811 贴了四家在 HN 的最高分帖：“Jev — 1,989 points, 520 comments / Griffin — 15 points, 6 comments / Truffle — 4 points, 0 comments / Tacit — 5 points, 0 comments”，自称按 X 帖后 24 小时内取最高帖，我们未复核；可用来说明“X 上的火不等于 HN 上的火”） |
| 50772964 | jacmilts | 12-05 20:49:44 | 称 MiniMax M4 也有约 20 个账号发类似帖且“Strangely they’re not marked as sponsored”（与 Doomers 无关，个人观察，未核） |
| 50774041 / 50774199 | tornikeo（博文作者） | 12-05 22:42:30 / 22:59:53 | 见 B5-4 |
| 50780459 | Aeroi | 12-06 11:00:45 | “this dude got his x account banned for soliciting and breaking x tos with shady practices paid undisclosed ads, telegram groups etc.”（指谁不清，无证据，**不引用**） |

## 4. 夸大说法实例（B6）

下列是各转载对“起步价/80–100 账号/标签”的处理。原文均存档于本目录。

| # | 发布方（级） | 链接 | 原文 | 发布时间 | 与证据的差距 |
|---|---|---|---|---|---|
| 1 | 微博 @爱可可-爱生活（L6，自媒体） | https://weibo.com/2/detail/5373021256155461 ；新浪镜像 https://www.sina.cn/news/detail/5373021256155461.html（`b-m-weibo.txt`、`b-m-sina.txt`） | “表面看像是创业者靠硬核Demo自然出圈，实际上是营销机构Doomers AI用重金运作的结果。有网友扒出，这类看似自发的传播背后起价就是十万美元，如今甚至涨到了二十万。” 又：“虽然这些推广帖按规定带有付费合作标签” | 2026-12-06 06:59:16 +08（页面时间；新浪 “26-12-06 06:59”） | “起价”与“用重金运作的结果”并置；“带有付费合作标签”是把 Doomers 的承诺当成事实陈述，公开渠道未核。“两千多万的 Tavus 以及 Tacit”：Tavus 主帖 21.3M 符合，Tacit 主帖 10.96M，20M+ 是整条时间线曝光 |
| 2 | 鉴川智库网 mediamp（媒体，L5） | https://www.mediamp.cn/article/6b13f1de8e9f09773034666a | 标题“X平台热度可购买：Doomers AI起步价涨至20万美元”；正文：“此前，客户需支付 10 万美元，而目前这一费用已涨至 20 万美元。”“总费用迅速累积至 10 万至 20 万美元区间。” | 2026-12-05T10:41:53Z = 12-05 18:41:53 +08（meta datePublished；与 HN 提交时间同秒，疑似自动聚合，未核） | 把“起步价”写成“客户需支付”，并把博文的自算（估算）写成“总费用”事实 |
| 3 | PithWire（英文聚合，L6） | https://pithwire.com/en/articles/your-attention-costs-100k/ | “Doomers AI charges startups $200K to manufacture viral X launches, coordinating 80–100 paid creator accounts within one hour to game the platform's engagement algorithm.” | 2026-12-05T18:07:41Z = 12-06 02:07:41 +08 | “paid creator accounts” 与 “80–100” 连用：Doomers 页面只对 TypeSafe 一场写 seeded 80–100 个账号，未写全部有偿；并推广到“所有发布” |
| 4 | 听懂AI #121（terry.so，自动流水线生成，L6） | https://blog.suchuanyi.dev/posts/your-attention-costs-100k | “一场发布 10 万美元起步、现已涨到 20 万。80 到 100 个付费账号一小时内同时转发。”“HN 948 分，420 条评论。” | 页面日期 2026-12-06；时刻未标 | 同上；标题“10万美元，买一次热搜”；HN 分数是较早快照（我们 23:42 读 1196 / 484），差异来自时间点，不算错误 |
| 5 | Glonce（英文，L6） | https://glonce.com/doomers-ai-charges-200-000-to-stage-viral/ | 标题 “Doomers AI charges $200,000 to stage viral X launches, blog says” | 2026-12-06T09:00:00+03:00 = 12-06 14:00:00 +08 | 标题把“starts at”写成“charges”，但带“blog says” |
| 6 | **反例：措辞谨慎** ic.work（L5） | https://www.ic.work/article/doomers-ai-launch-pricing-and-the-jev-viral-launch | 标题“Doomers AI 发布套餐20万美元起，Jev爆款的账还算不清”；摘要：“报价不能当成交价，主帖浏览也不能全记到推广头上。” | 2026-12-05T11:39:30Z = 12-05 19:39:30 +08 | 作者署名 “Evan Neural”（疑似自动生成站点，未核）；其论点与本文证据一致 |
| 7 | **反例：量化分析** NoticeMeSenpai（L6） | https://noticemesenpai.com/news/doomers-ai-x-launch-200k-creator-cpm/ | “Against a $10 promoted-post CPM, that fee needs roughly 20 million launch views to break even on reach” | 2026-12-05T22:20:01Z = 12-06 06:20:01 +08（页面写 “05 Dec 2026, 5:20 PM”，时区不明） | 用 $10 CPM 假设与 Doomers 的 $200,000 起步价计算盈亏平衡浏览量；假设不是 Doomers 披露。注意这是作者的估算 |

## 5. 扫描说法勘误

扫描（派工单“已知情况”）与取证核对：

- “博文说四家各付 10 万，现价 20 万”：只**部分支持**。官网价目页确认的是“起步价从 100,000 到 200,000”，没有任何一家的实付金额。
- “80–100 个付费账号同时转发”：不对应官网写法。官网（TypeSafe 一场）写 “seeded the announcement to between 80 and 100 specific accounts”，没写“付费”也没写“同时转发”；创作者波次的时间表写在服务页（T+15 分钟 carrier wave，T+6 小时第二波）。
- “四家全是 Doomers 客户”：**已找到**，官网首页名单与案例页都有；Tavus 案例页措辞是 “Doomers AI handled the amplification”（分发/放大），其他三家是 “ran the launch”。
- “带付费合作标签”：Doomers 说有；公开渠道无法验证。
- 博文写 “When TypeSafe AI announced an $870M raise in October 2026”，我未去核融资本身（不属于 B 组）。

## 6. 对读者

每条给来源；无来源写“无”。

1. 你在 X 上看到的“某个演示帖突然到处都是”，**可能**是有偿推广的结果；Doomers 自己的页面承认他们为客户组织“创作者波次”，并写明创作者“are paid for their posts”（`b-cs-typesafe.txt`、`b-cs-tavus.txt` 末段）。
2. 官方规则要求有偿合作帖带“Paid Partnership”标签（X：`b-x-policy.txt`；FTC 16 CFR 255.5(a)）。看到的帖子有没有标签，自己点开看；本取证无法替你判断具体帖子。
3. 不要把“起步价 20 万美元”读成“四家各付了 20 万”：这是价目页的起步价，不是成交价（来源：B2）。
4. 点赞/浏览数大不等于“自发”：Doomers 自己把 TypeSafe 的浏览量拆成“seeded 80–100 个账号”和“organic pickup”两部分，但没有给比例（来源：`b-cs-typesafe.txt`）。无独立数据。
5. 创始人自己的帖不是“有偿创作者帖”，不带标签并不说明违规（来源：Doomers 承诺范围仅限 “creator post”，`b-faq.txt`）。
6. 法律层面的判断（是否违反 FTC 规则、是否违反 X 条款）：无来源，本文不判断。

## 7. 假设与限制（给主执行方）

- 12-06 23:42 +08 起取证，所有“现页”读数在该时点后可能变化。
- 不登录 X；创作者波次帖无法抽样；fxtwitter 是否输出标签字段未验证，故 B4-2/B4-3 写“公开渠道无法判断”。
- Wayback 只有价目页 1 个快照（10-10）；改价日期未知。
- 博文作者是个人；本文只记录其公开用户名与原话，不推断其动机。HN 评论者同样只记用户名与原话。
- 截图说明：`13` 博文页眉与首段；`14` Doomers 现价段；`15` Wayback 10-10 价目段（同裁切范围）；`16` Doomers 首页客户名单；`17` TypeSafe 案例页标签句；`18` 80–100 账号段；`19` TypeSafe 帖官方嵌入；`20` 博文引用 cootsnuck 推断段；`21` 博文发布流程段；`22` 博文创作者费率段；`23` FAQ 标签答；`24` Tavus/Truffle/Tacit 帖官方嵌入。Doomers 站点本身是深色主题，照截未改。
