# 1128 期 A 组抓取日志

- 期次目录：`docs/2611/1128/`；取证时间 2026-11-29 23:11–23:45（北京时间，本机 macOS 系统时区即北京时间）。
- 工具：`barking`（`tools/barking/target/release/barking`：fetch、heat、shot）、`opencli 2.0.3`（会话名 `a-shot`，Browser Bridge 已连接，匿名视图，未登录、未输入凭据、未点击 Cookie 同意；遮挡用的弹窗与固定条用 JS 设为 `display:none`，只改显示，不改正文）、`curl`、`whois`、`dig`、`WebSearch`（只用于发现 URL，不作证据）、`fxtwitter` 公开 JSON。
- 本组自写的清单文件放在 scratchpad（不入库）：`a-list1.tsv`–`a-list8.tsv`；未写站点专用脚本入库。
- 截图缩放（站点页面版式在 700 CSS px 下会横向溢出；若要 2 倍可再调 `--width` 并裁正文列，未重做）：Aaronson 博客、Guardian（1.4）、Nature（1.4）、Axios（1.4）、新浪（1.3）、腾讯（1.15）、ePrint（1.4）、Coinbase（1.0）、CIRG（1.6）均用 CSS `zoom` 后经 opencli `--width 1400` 截；这些站点页面最小版式宽度大于 700 CSS px，按模板 2 倍（700 CSS px）会横向溢出，所以实际像素比为 1.0–1.6 倍（页面文字在 1220 px 宽的截图里清晰可读），**未做到 2 倍**。

## 一、`barking fetch`（日志 `a-fetch-log.jsonl`，共 31 条）

| 时间（北京） | 名称 | URL | 结果 |
|---|---|---|---|
| 23:11:40 | aaronson / cirg-home-t0 / cirg-stmt1-t0 / eprint / guardian | scottaaronson.blog/?p=10387；cirg.org；cirg.org/statements/1/；eprint.iacr.org/2026/3020；theguardian.com（11-28 稿） | ok（Guardian 484,973 B） |
| 23:11:40 | axios | axios.com/2026/11/28/ai-math-breakthroughs-encryption-p-vs-np | **blocked**：403，Cloudflare 质询；改用 opencli（见下），`a-axios.html/.headers` 是质询页，无用 |
| 23:12:38 | nature / aaronson-10379 / aaronson-rss / cn-sina-wm / cn-sina-k / heise | nature.com/articles/d41586-026-03875-6 等 | ok（Nature 后半付费墙渐隐，不绕过） |
| 23:12:38 | cn-longbridge / cn-bannedbook / eprint-pdf / ft | longbridge.com/zh-CN/news/307035903；bannedbook.org；eprint.iacr.org/2026/3020.pdf；ft.com/content/450920b9… | **blocked**：403（Cloudflare 或类似），同来源不重试 |
| 23:13:30 | aaronson-10362 | scottaaronson.blog/?p=10362 | ok |
| ~23:26 | cn-cls-sina / cn-qq / cn-secrss / cn-me | sina.cn/weibo/detail/5370503443515020；news.qq.com/rain/a/20261126A0F62C00；secrss.com/articles/96043；me.news/contents/332405 | 前三 ok；cn-me **blocked**（正文过短，需 JS 渲染；opencli 打开后仍空白） |
| 23:26:54 | cn-blockweeks-bomb / cn-blockweeks-btc / cn-sina-weibo-poly | blockweeks.com/view/346801；/news/345979；sina.cn/weibo/detail/5370397709304130 | ok |
| ~23:30 | coinbase / agihunt-zju | coinbase.com/blog/ai-and-cryptography-…；agihunt.info/p/1a21e3b2705f853f99c93627697 | **blocked**：403 Cloudflare；Coinbase 改用 opencli 取页面文字（`a-coinbase-opencli.txt`）；AGI Hunt 不再取 |
| 23:30:34 | nist-ir8547 / nist-pqc-std / nist-fips203 / boe-fsr | csrc.nist.gov、bankofengland.co.uk（FSR 2026-11） | ok（`a-boe-fsr.html` 约 3.3 MB，不入库） |
| ~23:31 | ncsc-pqc | ncsc.gov.uk/guidance/pqc-migration-timelines | ok |

`ok` 条目已逐个打开 `.txt` 确认是正文（Nature 与 Axios 另有付费墙/懒加载，见 evidence）。

## 二、`curl` 与其他个别请求

| 时间（北京） | 工具 | 目标 | 结果 |
|---|---|---|---|
| 23:13 | fxtwitter | https://api.fxtwitter.com/status/2125617998228840954（Aaronson 页嵌入的 @no_earthquake 帖） | 成功（3873 赞/327 转/22 回复/84,672 浏览） |
| 23:14 | whois / RDAP | cirg.org；rdap.publicinterestregistry.org | 成功（见 evidence A3-c） |
| 23:14–23:15 | curl | web.archive.org CDX 与 `…/web/<ts>id_/<url>`：cirg.org、cirg.org/statements/1/ | 成功；存 `a-cirg-wayback-stmt1-20261127203734.html`、`a-cirg-wayback-home-20261128014316.html`、`a-cirg-wayback-home-20261129011145.html`、`a-cirg-wayback-www-20260101030453.html`（**均为快照**） |
| 23:16 | curl | api.github.com/orgs/Cryptography-Incident-Advisory-Group（+ /repos） | 成功：created_at 2026-11-19T00:57:10Z，public_repos 0 |
| 23:16 | dig | cirg.org A/AAAA、www.cirg.org CNAME | A 为 198.18.x.x（本机代理的虚拟地址，不用）；CNAME 返回 cryptography-incident-advisory-group.github.io |
| 23:17 | curl | api.fxtwitter.com/status/2126930542960455867、2126956656768799014、2127045712923779100 | 成功（Joi Ito、Steve Weis、@solidintel_x 的帖，见 evidence） |
| 23:15 | curl | hacker-news.firebaseio.com/v0/item/50687504、50683945、50671046；HN Algolia 查询（“theguardian.com encryption”等 6 次） | 成功 |
| 23:32:42 / 23:36:56（仅字节数）/ 23:46:24 | curl | cirg.org、cirg.org/statements/1/ 第二、三、四次读取（23:36:56 只比较字节数：3086 / 8062；23:46:24 存 `a-cirg-*-t2.html`，首页与 t1 逐字节相同） | 成功；`a-cirg-home-t1.html`、`a-cirg-stmt1-t1.html`；与 23:11:40 版字节与文本均相同；声明页仍为 “This statement has not been published yet.” |
| 23:32 | opencli twitter search | “AARONSON NOW SAYS SPECIFIC INFORMATION”（首次，输出只读了前 1500 字符，读到的两条是无关帖） | 首次不完整 |
| 23:4x | opencli twitter search（每次 20 条，全部解析） | “AARONSON NOW SAYS”；“Aaronson specific information labs breakthrough cryptanalysis”；“BREAKING Aaronson labs major breakthrough”；“exaggerated or outright false cryptography” | 没有一条含 “BREAKING—AARONSON NOW SAYS HE HAS ‘SPECIFIC INFORMATION’…” 全句；找到 Polymarket（2126443258159255811）与 @dummerspast39（2126421197336240278）两条改写帖、Ledger CTO 的引用链（2125651061390127523 → 2125633815519354949）、@247Wire/@solidintel_x 的聚合帖；全部再经 fxtwitter 取原文与互动数。**搜索结果原样不存盘**（含他人头像等字段） |
| 23:4x | fxtwitter | …/status/2126443258159255811、2126421197336240278、2125651061390127523、2125734459479662710、2126856274004353453、2125633815519354949 | 成功 |
| 23:4x | curl | https://blog.cryptographyengineering.com/ （Matthew Green 博客首页） | 200，379 KB；最新一篇 2026-10-11；无 CIRG 字样（未入库） |

## 三、`opencli browser`（会话 `a-shot`）

| 时间（北京） | 目标 | 用途 / 结果 |
|---|---|---|
| 23:19–23:20 | scottaaronson.blog/?p=10387、?p=10362#comment-2044494、?p=10387#comment-2045143 | 截图 01、02、03、12；评论 #23 页面确认原句被 `<strike>` 划线 |
| 23:21 | cirg.org、cirg.org/statements/1/ | 截图 04、05（深色页；声明页截于 23:21） |
| 23:22 | theguardian.com 稿 | 截图 06（先隐藏页面底部固定的募捐条，只改显示） |
| 23:23 | nature.com 稿 | 截图 07（隐藏底部固定的 Nature Briefing 订阅条；未点击任何 Cookie 选项） |
| 23:24–23:25 | axios.com 稿 | 全文取回（下拉触发懒加载，`a-axios-opencli.json`、`a-axios-fulltext.txt`）；截图 08 |
| 23:27 | finance.sina.com.cn 观察者网稿 | 截图 09（隐藏新浪客户端弹窗） |
| 23:28 | news.qq.com 机器之心稿 | 截图 10（暗色主题） |
| 23:29 | eprint.iacr.org/2026/3020 | 截图 11 |
| 23:30–23:31 | coinbase.com 博客 | 页面文字（`a-coinbase-opencli.txt`）与截图 12b |
| ~23:26 | me.news/contents/332405 | 页面不渲染（空白），放弃 |

## 四、`barking heat`

| 时间（北京） | 参数 | 结果 | 存档 |
|---|---|---|---|
| 23:15:52 | `--item 50671046 --item 50683945 --item 50687504 --hn "guardian AI labs bombshell encryption" --hn "axios p vs np encryption" --hn "Nature Has AI just cracked Internet encryption" --hn "Aaronson bombshell" --reddit "AI labs RSA encryption Aaronson" --since 1795500000` | 3 个条目取到（50671046：29 分/1 评；50683945：102 分/46 评；50687504：12 分/3 评）；Nature 查询命中 4 条；Guardian/Axios/Aaronson 查询 0 条（Guardian 转帖另用 Algolia 找到 50675303）；Reddit 搜索**失败**：重定向到 old.reddit.com 登录页，JSON 解析失败 | `a-heat.json`、`a-hn-50671046.json`、`a-hn-50683945.json`、`a-hn-50687504.json` |
| 23:16:23 | 第二次（前缀 `a-h2`）`--item 50675303 --item 50645915 --item 50675878 --item 50665938` | 全部取到（40 分/1 评；21 分/17 评；17 分/6 评；9 分/9 评） | `a-h2-heat.json`、`a-h2-hn-*.json` |

第一次运行的 `a-heat.json` 已存在，第二次用另一前缀 `a-h2` 避免覆盖（不删文件）。

## 五、截图（`barking shot`，日志 `a-shots-log.jsonl`）

全部先用 opencli 截原页（临时图在 scratchpad，不入库），再 `barking shot … cropbox / stack` 裁出；每次动作自动记入 `a-shots-log.jsonl`。stack 的间隔颜色由工具自动取底色，部分图（06、10）间隔为深色条。已逐张打开确认（01–12b，终稿图）：文字清楚、范围正确；每张被省略的部分见下表“省略”列。

| 文件 | 来源 | 内容 | 目视确认 |
|---|---|---|---|
| `01-aaronson-specific-info.png` | Aaronson 博客 p=10387（1.6 倍） | 页眉、标题 “Every call”、对话开头到 “specific information … will not lead to imminent danger” 整段 | 已打开；省略：该段之后的对话 |
| `02-aaronson-update-breaking.png` | 同上 | 最后一句台词、Update 全段、页脚发布时间（中间嵌入的 @no_earthquake 推文卡不入图） | 已打开；省略：嵌入的推文卡与 “Twitter isn’t all bad” 一段 |
| `03-aaronson-factoring-in-p-comment.png` | p=10362 评论 #22–#23 | 划线的原评论与 “Added later” 更正 | 已打开 |
| `04-cirg-home-statements-members.png` | cirg.org（深色页） | 简介、Statements、21 位成员与脚注 | 已打开 |
| `05-cirg-statement1-not-published.png` | cirg.org/statements/1/（深色页；截于 23:21） | “This statement has not been published yet.” | 已打开 |
| `06-guardian-headline-and-no-announcements.png` | Guardian | 标题、副标题、署名与日期、导语与 Aaronson 段；后半 “No concrete announcements…” 到 “Anthropic and OpenAI were approached for comment.” | 已打开；省略：中段（“Depending…”“If this happened…” 之后至 “No concrete…” 之前的段落，含 Murdoch/du Sautoy 引语）。两段间的深蓝条是拼接间隔 |
| `07-nature-explainer-not-confirmed.png` | Nature | 栏目与日期、标题、副标题、导语与 Aaronson 引语、“could not be confirmed” 段、n^10000 与 Aaronson 引语 | 已打开；无缝拼接（白底）：省略 “What are the rumours?” 小节全文与题图、右栏；4 段按原顺序，最后一段起自 “Would these algorithms immediately threaten…” 小节 |
| `08-axios-headline-reality-check.png` | Axios | 日期与 H1、署名、“might deem it too dangerous to publish”、“Reality check”、“AI has yet to publicly demonstrate…” | 已打开；无缝拼接（白底）：省略导语 “AI’s rampage…”、“Why it matters”、“Driving the news”、“The intrigue:” 句（紧邻 Aaronson 那条要点之上）与 Mouha 要点之后的 “Between the lines” 起 |
| `09-cn-guanchazhe-sina-title-vs-body.png` | 新浪财经（观察者网） | 标题、时间、导语、“传闻的导火索”、“《自然》杂志采访了…”、“没有任何实质证据” | 已打开；无缝拼接（白底）：省略 RSA 介绍段、嵌入的 Nature 页面截图与万亿美元估算段 |
| `10-cn-jiqizhixin-qq-title-and-comment-screenshot.png` | 腾讯新闻（机器之心，暗色） | 标题、发布方与时间、“曝出了一则重磅消息…”与嵌入的评论 #23 截图 | 已打开 |
| `11-eprint-2026-3020-abstract-assuming.png` | ePrint | 标题、作者、摘要（含 “assuming the Cauchy--Hermite…”）、History | 已打开（左栏摘要与右栏 History 拼接；History 条在图的最下方；右栏作者邮箱、Category、Keywords 已省略） |
| `12-aaronson-comment60-labs-sitting.png` | p=10387 评论 #60 | 全文 | 已打开 |
| `12b-coinbase-no-immediate-threat.png` | Coinbase 博客 | TL;DR、Facts vs. Rumors、Staying Safe | 已打开；**图里没有标题 H1、署名与日期（“Nov 28, 2026”）**，只有蓝色题图里的标题；省略：TL;DR 之后的蓝色题图下半、“Coinbase custody is safe…” 句、“Why we’re built for this” |

**编号偏离**：A2 的推特原帖未找到，03 号改用 A1-e 的评论 #23 截图；另有 `12` 用于评论 #60、`12b` 用于 Coinbase（超出 01–12 的计划，但没有进入 B 组的 13–24）。深色/暗色页：04、05（CIRG 页自带深色底）、10（腾讯）。截图宽度均 ≤1400 px。

## 六、WebSearch（仅作 URL 发现，不作证据）

约 12 次：Nature 报道（未直接返回 URL，线索 `d41586-026-03875-6`，随后直接取 nature.com 页）、中文稿（找到观察者网/新浪、机器之心/腾讯、财联社微博转帖、量子位转载；未找到财联社原页与 36 氪）、CIRG 缘由、Coinbase、Bank of England、NIST/NCSC、ZJU 新闻稿（未找到）。搜索摘要内的结论一律未采用，只用存档页原文。

## 七、未完成与失败项

- A2：推特 “BREAKING” 原帖未找到。
- A3-d：成员本人对 CIRG 成立缘由的公开说明未找到。
- A4-d / FT：付费墙 + 403，未取。
- A5：36 氪、财联社原稿未找到；me.news 与 Longbridge 打不开。
- A6-a：ePrint PDF 取不到（403），只存了摘要页。A6-b：浙大新闻稿未找到。
- A7：OpenAI/Anthropic/Google 官方表态、Ledger CTO 原帖未找到；Reddit 热度取不到。
- A9：NIST IR 8547 的具体弃用年份未取到（PDF 未取）。

## 八、待删除文件（建议主执行方收尾时一次删除；本组没有执行任何 `rm`）

- `docs/2611/1128/sources/a-axios.headers`、`a-axios.html`（Cloudflare 质询页，无用；正文在 `a-axios-opencli.json`、`a-axios-fulltext.txt`）
- `docs/2611/1128/sources/a-cn-me.headers`、`a-cn-me.html`（空白渲染页）
- `docs/2611/1128/sources/a-cn-longbridge.*`、`a-cn-bannedbook.*`、`a-eprint-pdf.*`、`a-ft.*`、`a-coinbase.*`、`a-agihunt-zju.*`（403 质询页，无 `.txt`，无证据价值）
- `docs/2611/1128/sources/a-cn-secrss.*`（同机器之心稿，重复；可保留）、`a-heise.*`（VP≠VNP 背景页，非本组必需）
- 单文件超 1 MB：`a-boe-fsr.html`（约 3.3 MB，HTML 原件，仅存本地）；`a-boe-fsr.txt`、`a-guardian.html`（约 485 KB）、`a-aaronson-10379.html`（约 267 KB）均未超过 1 MB 或为文本；`a-boe-fsr.txt` 大小见下“自查”。

## 九、违规与例外披露

- 无 `rm`；未写 `/tmp`。`a-h2-` 前缀是第二次 `barking heat` 不能覆盖 `a-heat.json` 而选用的。
- `opencli twitter search` 的返回含无关账号的头像链接与简介，我只读取、未写盘。

## 十、隐私与泄露自查

- 23:37 grep（`develata`、`/Users/`、`@gmail`、`@qq.com`、`@163`、`@icloud`，对 `a-*`、`evidence-A.md`、`capture-log-A.md`）：命中 `a-cn-secrss.txt`（第 183 行，发布方“安全内参”的版权/联系声明，不是抓取者信息）与本日志里描述 grep 的那句话；无抓取者信息泄露。
- 页面均为匿名视图；截图不含登录栏或账号头像；11 号图已裁掉作者邮箱；02 号图没有包含 @no_earthquake 推文卡。
- 存档 JSON `a-hn-*.json` 含 HN 评论者用户名（公开）；`a-axios-opencli.json` 不含抓取者信息。
| 23:54 | api.fxtwitter.com/status/2126443258159255811 → sources/a-fx-polymarket.json；X 官方嵌入截图（会话 main1128，--width 1400，sips 裁去右侧插件浮标） | 成功 → images/12c-polymarket-post.png（主执行方补截；浏览 507,010、赞 5,367） |
| 11-30 00:13 | 主执行方重截：上一条 sips 居中裁切切掉了帖子左侧与顶部（作废，原图移至草稿目录）；X 官方嵌入重新截图后用 `barking shot a cropbox` 取框 [0,0,1105,560] | 成功 → images/12c-polymarket-post.png；底图 polymarket-post-raw.png 为其副本 |
