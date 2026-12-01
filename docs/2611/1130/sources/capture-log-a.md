# 1130 期 A 组抓取日志

执行方：Claude Sonnet 5.5（claude-sonnet-5-5）。时间北京时间（UTC+8），2026-12-01。`barking fetch` 的逐条结果另见 `a-fetch-log.jsonl`、`a-c-fetch-log.jsonl`、`a-d-fetch-log.jsonl`、`a-n-fetch-log.jsonl`；截图动作见 `a-shots-log.jsonl`；热度见 `a-hn-heat.json`。

## 一、文本与 PDF 存档

| 时刻 | URL | 工具 | 结果 | 存档 |
|---|---|---|---|---|
| 22:04 | https://github.com/anthropics/formal-math（`lattices/`，commits、pulls/66、branches/lattice-papers） | `gh api` | 成功；`lattices/` 单次提交 44431b0b，PR #66 | 数值写入 evidence-a.md |
| 22:04 | https://github.com/anthropics/formal-math/tree/main/lattices/README.md | `gh api` contents | 成功 | `a-readme-lattices.md` |
| 22:04 | …/lattices/docs/departures.md | `gh api` contents | 成功 | `a-departures.md` |
| 22:04 | …/lattices/papers/01…04 四篇 PDF | curl `--max-time 180`（raw.githubusercontent.com） | 成功，283/114/95/49 页 | `a-papers/a-0N-*.pdf`（不入库）与 `.txt`（`pdftotext -enc UTF-8 -layout`；论文 1 的 txt 1.08 MB，超 1 MB） |
| 22:05 | cloudflare-pq、aaronson、cirg 主页、cirg 声明、anthropic.com/news、/research、nist csrc PQC 项目页、ncsc.gov.uk 首页 | `barking fetch`（组前缀 a） | 8 条 ok；虎嗅 4909923 超时（global timeout）failed | `a-<name>.html/.headers/.txt` |
| 22:05 | https://www.huxiu.com/article/4909923.html | curl（UA Mozilla）+ opencli | curl 得 10 KB JS 外壳（`a-huxiu.html`，`a-huxiu.txt` 仅 117 字节，无正文）；opencli 渲染后取到正文 | `a-huxiu-opencli.txt`（含页面时间 2026-12-01 17:06、作者“每日天使”） |
| 22:07 | https://www.anthropic.com/sitemap.xml | curl | 成功，仅 grep 关键词，未存 | — |
| 22:08 | https://www.anthropic.com/research/discovering-cryptographic-weaknesses | `barking fetch`（前缀 a-n） | ok；页面日期 Jul 28, 2026，是更早的 HAWK/AES 工作 | `a-n-anth-crypto-weak.*` |
| 22:07 | HN 50707834、50707904、50701252、50709585、50704958 | `barking heat --item`（前缀 a-hn） | 成功；Reddit 两次搜索被 old.reddit.com 登录页拦截（响应非 JSON），未取到 Reddit | `a-hn-hn-<id>.json`、`a-hn-heat.json` |
| 22:07 | 第一次 `barking heat --hn "…ID…"` | `barking heat` | 把 ID 当关键词搜，命中 0 条（用法错误），产生空文件 | `a-heat.json`（待删除，无内容） |
| 22:07 | https://api.fxtwitter.com/status/2127538548119339339 | curl `--max-time 40` | 成功（公开账号，无抓取者信息） | `a-anth-x-fx.json` |
| 22:07 | `opencli twitter search "from:AnthropicAI lattice"` | opencli（浏览器已登录会话，只读） | 成功，得官方帖 ID 与全文；输出未存盘（含维护者会话相关字段的 JSON 未写入仓库） | — |
| 22:09 | https://api.fxtwitter.com/status/2127543051232907656、…2127564186905694499 | curl | 成功（Peikert、Noah 各一条） | `a-fx-2127543051232907656.json`、`a-fx-2127564186905694499.json` |
| 22:10 | `opencli twitter thread 2127543051232907656` | opencli（只读） | 成功，仅读屏上摘录，未存盘 | — |
| 22:11 | pedaily、网易 163、虎嗅 4909826（机器之心）、凤凰 8vHhBBQDaNy（HAWK 旧文，非本事件）、Odaily | `barking fetch`（前缀 a-c） | 全 ok | `a-c-<name>.*`（凤凰 8vHhBB… 是 8 月 HAWK 稿，不引用；Odaily 未用） |
| 22:12 | 凤凰 8yV3WkptflK（`ifeng-pwn`）、8yUdrFYyFCF（`ifeng-calm`）、8yUlmF09oNd（`ifeng-sig`）、澎湃 34601027 | `barking fetch`（前缀 a-d） | 全 ok | `a-d-<name>.*` |
| 22:15 | https://www.theguardian.com/technology/2026/nov/30/anthropic-to-announce-it-has-cracked-… | curl / opencli | curl 403（`a-guardian.html` 只有 9 字节，待删除）；opencli 渲染成功 | `a-guardian-opencli.txt`（标题、meta 时间、前 3500 字） |
| 22:16 | https://www.reuters.com/technology/anthropic-plans-announcement-… | curl | 401，未取；不绕过 | 无 |
| 22:18 | https://www.bsi.bund.de/EN/Home/home_node.html 、 https://csrc.nist.gov/news 、 https://www.ncsc.gov.uk/section/keep-up-to-date/ncsc-news | curl（UA Mozilla） | 200，grep 无 Anthropic / lattice 条目 | `a-bsi-home.html`、`a-nist-news.html`、`a-ncsc-news.html` |
| 22:05 | `m-cirg-stmt1-20261201-1804.txt` 与 `a-cirg-stmt.txt` | `diff` | 无差异 | — |

## 二、截图（A 组 01–12）

均 2 倍像素比或以上，除 08（1.4 倍）与 09（1.8 倍）。所有截图已逐张打开目视，文字清楚，范围正确。

| 文件 | 来源 URL | 工具与参数 | 备注 |
|---|---|---|---|
| 01-readme-discovered.png | github.com/anthropics/formal-math/tree/main/lattices | opencli 后台窗口，eval 把 `article` 单独留在页面、强制浅色、zoom 2，`--width 1400 --full-page`，`barking shot cropbox` 取 [0,0,1345,570] | 只留 README 正文（页面框架、侧栏、登录栏已去除）；标题与前三段在图内 |
| 02-readme-notpractical.png | 同上 | 同上，cropbox [0,3285,1345,3425] | 单句，带上下文空白；含上一代码块之后。若需代码块，见 README 存档 |
| 03-paper1-abstract.png | 论文 1 PDF | `barking shot pdf … 1 p1 --dpi 200`，cropbox [150,150,1500,1300] | 标题、作者、日期、摘要全在 |
| 04-cirg-conclusion.png | https://cirg.org/statements/1/ | opencli，zoom 2，`--width 1400 --full-page`，cropbox [0,1790,1325,2620] | 页面为深色底；右侧浏览器翻译图标已裁出（图外） |
| 05-cirg-footnote2.png | 同上 | 同上，cropbox [0,4255,1325,4445] | 同上 |
| 06-cirg-fn3.png | 同上 | 同上，cropbox [0,4448,1325,4704] | 同上 |
| 07-cloudflare-73.png | https://blog.cloudflare.com/pq-is-still-safe/ | `barking shot render --width 700 --height 6200`（匿名 headless Chrome，DPR 2），stack 三段（日期标题作者、首段、73% 段） | 深色页面；三段之间有 20 px 间隔，是拼接，非连续原页 |
| 08-aaronson-update.png | https://scottaaronson.blog/?p=10405 | `barking shot render --width 1000 --scale 1.4`，stack 两段（标题、更新与方括号补记） | 页面最小宽度大于 700 CSS px，700 宽会截断右侧文字，故用 1000 CSS px × 1.4（成图 1060 px 宽，低于 2 倍） |
| 09-aaronson-comment84.png | 同上 #comment-2045420 | opencli，zoom 1.8，scrollIntoView，视口截图，cropbox [40,20,1320,690] | 约 1.8 倍；右侧翻译图标已裁出 |
| 10-anthropic-x-post.png | https://x.com/AnthropicAI/status/2127538548119339339 | opencli：展开 “Show more”，把推文 `article` 克隆到空白页面（去掉登录态侧栏与回复框），zoom 2.2，`--full-page`，cropbox [0,0,1300,2350] | 深色；图内只有 Anthropic 官方账号帖子卡片，含时刻与互动数；已确认图内无抓取者头像、昵称、handle；X 嵌入页 `platform.twitter.com/embed` 的文本被截断（Show more），故改用上法 |
| 11-zh-title-ifeng.png | https://tech.ifeng.com/c/8yV3WkptflK | opencli，zoom 2，视口截图，cropbox [0,290,1290,840] | 凤凰网标题区与“新智元 2026年12月01日 13:38:59 来自北京”；页面无登录信息 |
| 12-cloudflare-2x.png | 同 07 | 同 07，cropbox [0,4415,1400,5135] | “2^x, x>1000”段；深色页面 |

## 三、未完成与限制

- Reddit 无结果：old.reddit.com 搜索被登录页拦截，未取到；未使用浏览器登录态。
- NIST / NCSC / BSI 只查了官网首页或新闻页，未查邮件列表与社交账号；“未找到”仅限所查页面。
- Hoskinson 哈希推文与 DeBono 还原推文本身未取（只引 Aaronson 博文转述）。
- 未验证 Anthropic 官方 Lean 仓库构建；未下载 Lean 构建产物。
- 未用 web.archive.org 核对 CIRG 声明页首次上线时刻。
- 论文 1 txt 1.08 MB 超 1 MB，PDF 三份超 1 MB（不入库）。
- 泄露自查：对 `docs/2611/1130/` 下本组文件与 `images/` grep 维护者账号 / 昵称，无命中。

## 四、本组产生的待删除文件

见最终回报。
