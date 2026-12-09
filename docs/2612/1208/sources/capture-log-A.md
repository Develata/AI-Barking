# A 组抓取日志（Knuth 暂停审新勘误）

取证子代理模型 ID：`claude-sonnet-5-5`。时间一律北京时间（UTC+8，本机时区即 UTC+8，不需要换算）；`barking fetch` 的时刻取自 `a-fetch-log.jsonl`，其余为本组工作时的本机时钟（标“约”的为估计到分钟）。每条外部请求都设了超时（curl `--max-time 60`，`barking fetch` 自带 60 秒/PDF 180 秒）。opencli doctor 由主执行方先行通过；本组全程使用匿名/默认浏览器会话 `a-shot`（background），未登录、未发帖、未输入凭据。

## 1. 批量存档（`barking fetch`，组前缀 a）

清单放在临时目录（未入库）；逐条结果见 `sources/a-fetch-log.jsonl`。

| 北京时间 | name | URL | 工具 | 结果 |
|---|---|---|---|---|
| 2026-12-10 00:02:13 | moratorium | https://www-cs-faculty.stanford.edu/~knuth/moratorium.html | barking fetch | ok，2,346 字节，48 行文本；Last-Modified: Thu, 26 Nov 2026 11:46:24 GMT |
| 00:02:13 | news | https://www-cs-faculty.stanford.edu/~knuth/news.html | barking fetch | ok，20,288 字节；Last-Modified: Wed, 02 Dec 2026 04:51:45 GMT |
| 00:02:13 | boss | https://www-cs-faculty.stanford.edu/~knuth/boss.html | barking fetch | ok；Last-Modified: Wed, 15 Jul 2026 22:12:37 GMT（Bank of San Serriffe 余额页） |
| 00:02:13 | errata-home | https://www-cs-faculty.stanford.edu/~knuth/taocp.html | barking fetch | ok；Last-Modified: Sat, 07 Nov 2026 19:51:14 GMT（TAOCP 勘误与奖励说明页，没有提 moratorium） |
| 00:02:15 | cycles-pdf | https://www-cs-faculty.stanford.edu/~knuth/papers/claude-cycles.pdf | barking fetch | ok，133,726 字节，312 行文本；Last-Modified: Wed, 15 Apr 2026 05:34:48 GMT |
| 00:02:41 | learn-reg | https://learn.stanford.edu/Don-Knuth-2026-Registration-Livestream.html | barking fetch | ok，61,808 字节（Stanford Online 报名页；下半是 Lorem ipsum 占位） |
| 00:02:41 | musings | https://www-cs-faculty.stanford.edu/~knuth/musings.html | barking fetch | ok；Last-Modified: Mon, 05 Oct 2026 03:17:09 GMT |
| 00:03:39 | lesswrong | https://www.lesswrong.com/posts/g4fRpj6S9joAhSkWk/donald-knuth-near-the-end | barking fetch | ok，503,566 字节，322 行文本 |
| 00:05:32 | wikipedia-reward | https://en.wikipedia.org/wiki/Knuth_reward_check | barking fetch | **blocked**：HTTP 429。非一手来源，不再重试，不影响结论 |
| 00:05:33 | oblomovka | https://www.oblomovka.com/wp/2026/12/03/donald-knuth-near-the-end/ | barking fetch | ok；页面日期 2026-12-03 |
| 00:05:33 | stanford-online-knuth | https://online.stanford.edu/donald-e-knuth-lectures | barking fetch | ok（匿名 headless Chrome 截图时同一页返回 403，见第 4 节） |
| 00:05:33 | hn-moratorium-page | https://news.ycombinator.com/item?id=50674452 | barking fetch | ok，243,619 字节文本（本期最大的 txt，<1 MB） |
| 00:07:07 | cn-winzheng | https://www.winzheng.com/article/knuth-suspends-error-bounty-llm-generated-reports | barking fetch | ok |
| 00:07:07 | cn-36kr | https://36kr.com/p/4104605490464513 | barking fetch | **blocked**：HTTP 200 但正文仅 54 个非空白字符（JS 渲染）。改用 opencli，见第 3 节 |
| 00:07:09 | cn-kongchang | https://kongchang.com/articles/aigong-po-gao-de-na-50nian-xuan-shang-cuo-wu-bao-gao-duo-dao-du-bu-wan-2-56shang | barking fetch | **blocked**：HTTP 429。改用 opencli，见第 3 节 |
| 00:17:10 | en-winzheng | https://www.winzheng.com/en/article/knuth-suspends-error-bounty-llm-generated-reports | barking fetch | ok |
| 00:17:10 | en-aiweekly | https://aiweekly.co/alerts/knuth-halts-book-error-reports-as-llm-submissions-outpace-him | barking fetch | ok（只作为英文报道线索，未入证据表） |

## 2. 热度与 API（curl / barking heat）

| 北京时间 | 动作 | 结果 |
|---|---|---|
| 00:02:5x | `curl https://hn.algolia.com/api/v1/items/50809071` → `a-hn-item-50809071.json` | ok；与 `barking heat --item` 产出的 `a-hn-50809071.json` 内容相同（重复，待删） |
| 00:02:54 | `barking heat docs/2612/1208 a --item 50809071 --hn "Knuth moratorium" --hn "Knuth errata LLM" --hn "Knuth Claude Art of Computer Programming" --reddit "Knuth moratorium" --reddit "Knuth Christmas lecture Claude"` → `a-heat.json`、`a-hn-50809071.json` | HN ok：50809071（992 分 647 评，标题 “On Donald Knuth’s lecture “Claude and The Art of Computer Programming””，链接 LessWrong）、50755200（272 分 91 评）。默认 HN 搜索窗口自 2026-12-03，所以 “Knuth moratorium” 命中 0 条。**Reddit 两次失败**：响应被重定向到 `old.reddit.com/login`，不是 JSON；按规则不再重试 |
| 00:03:20 | `barking heat docs/2612/1208 a2 --item 50674452 --item 50680168 --item 50683063 --item 50755200 --hn "Knuth moratorium" --hn "Knuth Christmas lecture" --since 1795000000` → `a2-heat.json`、`a2-hn-*.json` | ok（改用前缀 a2，因 a 组前缀已有 heat 文件，工具拒绝覆盖）。“Knuth moratorium” 命中 3 条：50674452（629 分 426 评）、50680168（482 分 13 评）、50683063（4 分 4 评） |
| 约 00:03 | `curl https://hn.algolia.com/api/v1/search_by_date?query=moratorium.html …`（及 “knuth moratorium”“Knuth drowning”“knuth error reports”，`created_at_i>1795000000`） | ok；结果与上相同，“Knuth drowning”“knuth error reports” 无结果。Algolia 的评论没有分数字段（points 为 null） |
| 约 00:03 | `curl https://www.youtube.com/oembed?url=…MKiRte-tnMY` 与 `…-1AajkwngqM` | MKiRte-tnMY（2025 年 Knight's Tours）正常；-1AajkwngqM（2026 圣诞讲座）返回 HTTP 403 “Forbidden” |
| 约 00:04 | `curl https://web.archive.org/cdx/search/cdx?url=www-cs-faculty.stanford.edu/~knuth/moratorium.html&output=json&limit=20&from=2026` → `a-wayback-cdx-moratorium.json` | ok；最早 20261126203835（200，其后为 warc/revisit）。这些只用于判断时间 |
| 约 00:04 | `curl https://web.archive.org/web/20261126203835id_/…moratorium.html` → `a-wayback-moratorium-20261126.html` | ok（gzip 回包，已解压覆盖原文件）；与 `a-moratorium.html` 字节相同（`cmp` 一致） |
| 约 00:05 | Wayback：news.html 20261120064145 / 20261126203716 / 20261202170812 → `a-wayback-news-20261120.html`、`a-wayback-news-20261126.html`（12-02 版只在临时目录核对，未入库） | ok；11-20 版无 “drowning”，11-26 版与 12-02 版有。Wayback 快照只用于判断“某页面以前写了什么” |
| 约 00:01 起 | 一次 `curl` 取 learn.stanford.edu 页验证 HTTP 200 | ok（先于 fetch，内容丢进临时目录，未入库） |

## 3. opencli / 浏览器（匿名会话 `a-shot`，background）

| 北京时间 | 动作 | 结果 |
|---|---|---|
| 约 00:06 | `opencli 36kr search "高德纳 勘误"`（及 “高德纳”“高德纳 悬赏”“Knuth 暂停”“高德纳 圣诞讲座”“高德纳 被AI”） | ok；命中 https://36kr.com/p/4104605490464513 |
| 约 00:07 | `opencli 36kr article https://36kr.com/p/4104605490464513` → `a-cn-36kr-opencli.json` | ok 但正文被截为 800 字（作者 极客邦科技InfoQ，日期 2026年12月09日 16:09） |
| 约 00:08 | `opencli browser … open` 该页 + `eval document.body.innerText` | ok，7,155 字；截去页眉导航存为 `a-cn-36kr.txt`（页眉含“登录”，无登录态） |
| 约 00:08 | `opencli weixin search "高德纳 暂停 勘误"` | **失败**：“weixin search did not expose article result cards”（搜狗微信搜索页版式变化）。不再重试 |
| 00:09 | opencli browser 打开 baidu.com/s（“高德纳 闭门谢客 腾讯新闻”）与资讯 tab | ok，页面上的 AI 摘要提到“腾讯新闻有报道”，没有给稿件 URL；摘要为 L5，**未存档、未引用进证据**。百度资讯 tab 无相关稿。**腾讯新闻原文未取到** |
| 约 00:11 | opencli browser 打开 kongchang 文章，eval innerText → `a-cn-kongchang.txt` | ok |
| 约 00:12 | opencli browser 打开 https://online.stanford.edu/donald-e-knuth-lectures，zoom=2，`screenshot --width 1400 --full-page`（临时目录），再用 `barking shot cropbox --from` 裁 | ok（见第 4 节 `06`） |
| 00:16:13 | opencli browser 打开 https://www.youtube.com/watch?v=-1AajkwngqM，eval 页面文字 | “视频无法播放 / 这是私享视频”。会话可能带有维护者的浏览器状态，页面文字只读出了这一句，没有存档、没有截图 |
| 已调用 | Claude WebSearch 共 6 次（“高德纳 暂停 勘误 AI 悬赏 闭门谢客”“Knuth moratorium …”“88岁 图灵奖得主 …”“Knuth “让 AI” 写…”“高德纳 被迫 闭门谢客 …news.qq.com”“高德纳 宣布 AI 帮忙写 第5卷…”） | 仅用来找线索与 URL；结果里的聚合站（pasqualepillitteri、remio、ai-tldr、fourweekmba 等）全是 L5，未存档；唯一入证据表的是 winzheng、kongchang、36氪三篇 |

## 4. 截图（`barking shot`，匿名 headless Chrome，2 倍像素，浅色模式）

命令前缀：`export BARKING_CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"`；动作逐条记在 `sources/a-shots-log.jsonl`；文字层在 `sources/text-layer/`。

| 文件（`docs/2612/1208/images/`） | 来源页 | 做法 | 结果 |
|---|---|---|---|
| `01-knuth-moratorium.png` | moratorium 页 | `page` → `blocks` → `block 1-14` | ok，1400×1800，浅色（页面本身米色底）；页面本身无日期 |
| `02-knuth-news-drowning.png` | news 页 | `block 3-6` | ok，1381×672 |
| `03-knuth-musings-lecture.png` | musings 页 | `block 2-9` | ok，1386×1493 |
| `04-stanford-online-lecture-abstract.png` | learn.stanford.edu 报名页 | `block 2-9` | ok，1315×1524；含页面笔误 “December 3, 2065” |
| `05-36kr-infoq-title.png` | 36氪 InfoQ 稿 | `page --width 1200` → `block "21-23,25-26"` | ok，1436×704；第一次用 700 CSS px 宽度被右侧裁切（见 `12`），改宽度重截 |
| `06-stanford-online-lectures-note.png` | online.stanford.edu 讲座页 | **headless `page` 返回 403**（“403 Forbidden” 页），改用 opencli 浏览器 full-page 截图，再 `cropbox --from` 裁出 note 段 | ok，1320×620，不含页眉/登录栏；窗口右侧悬浮的 “FEEDBACK” 条已在裁切范围之外 |
| `07-knuth-taocp-rewards.png` | taocp 页 | `page --skip 20000` → `block 7-8` | ok，1392×331 |
| `08-lw-error-counts.png` | LessWrong 博文（hiblick） | `page --skip 1900` → `block 2-3` | ok，1296×561；浅色 |
| `09-lw-stream-private.png` | 同上 | `block 10` | ok，1262×213 |
| `10-lw-comment-knuth-quotes.png` | 同上，评论区 Will Steere | `page --skip 4300` → `block 12-28` | ok，1251×1415；评论头部含公开用户名与分数（28）；LessWrong 浅色 |
| `11-hn-moratorium-thread.png` | HN 50674452 | `page` → `lines` → `stack` 两段（标题行与 mmahemoff 评论） | ok，1400×359；两段之间的间隔是 HN 橙色（#ff6600，自动取色）；含公开用户名 ultraficial / mmahemoff（HN 公开页，非抓取者） |
| `12-36kr-infoq-title.png` | 36氪 InfoQ 稿 | `block "18-20,22-23"`（700 CSS px 宽） | **有缺陷**：标题与正文右侧被裁掉（页面最小宽度大于 700 CSS px）。已由 `05-36kr-infoq-title.png` 取代，待删 |

联系表（临时目录，未入库）：`check.png`（01–04、06、07）、`a-chk2.png`（08–12）、`a-chk3.png`（05），均已目视确认文字清楚、范围正确。

### 本组没有截图而标“后补”的页面

- A6 的 PDF 首页（任务说明“不必截图”）：摘句见 evidence-A.md 的 A6 行，文字取自 `a-cycles-pdf.txt` 第 3–7 行。
- 夸大稿件中的 winzheng、kongchang：只存档文字（`a-cn-winzheng.txt`、`a-cn-kongchang.txt`），原句见 evidence-A.md；正文定稿后由主执行方统一出图。

## 5. 隐私与存档自查

- 存档里的响应头只保留 URL、Date、Last-Modified、Content-Type 等（`barking fetch` 已省略其余响应头）。
- HN / LessWrong 评论里的用户名是公开页面上的公开用户名，非抓取者；本组没有登录任何平台，没有在 X/微博/Reddit 等写入或存档带登录态的页面。
- 讲座听众转述中提到 Knuth 在讲座上展示的是私人邮件与住址（HN 评论 erwincoumans）；本组没有取得也没有保存这些内容。
- 交付前对 `docs/2612/1208/` 本组文件 grep “develata”“handle”等，见回报。

## 6. 本组产生的待删除文件（不调用 rm，列给主执行方）

- `docs/2612/1208/images/05-stanford-online-lectures-note.png`（裁切在一行文字中间，被 `06-…` 取代）
- `docs/2612/1208/images/12-36kr-infoq-title.png`（右侧被裁，被 `05-36kr-infoq-title.png` 取代）
- `docs/2612/1208/sources/text-layer/12-36kr-infoq-title.tsv`
- `docs/2612/1208/sources/a-hn-item-50809071.json`（与 `a-hn-50809071.json` 重复）
- 可选：`docs/2612/1208/sources/a-wikipedia-reward.headers`、`a-wikipedia-reward.html`（429 页）、`a-cn-kongchang.headers`/`a-cn-kongchang.html`（429 页，文字另存 `a-cn-kongchang.txt`）
