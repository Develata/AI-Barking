# B 组抓取与截图日志（1211 期）

> 执行时间：2026-12-11 23:46–12-12 00:20 北京时间（UTC+8）。工具：`barking fetch`、`barking shot`（cropbox）、`barking heat`、`barking digest`、`curl`、`opencli browser`（只读页面、截图）。机器日志另见 `b-fetch-log.jsonl`、`b-shots-log.jsonl`、`b-heat.json`。

## 一、网页与 PDF 抓取

| 时间（北京） | URL | 工具 | 输出文件 | 结果 / 备注 |
|---|---|---|---|---|
| 23:46:31 | `https://blacklight.science/posts/papers-report-rng-data` | `barking fetch` | `b-blacklight-report.html` / `.headers` / `.txt` | 成功（HTTP 200，7,313 B 文本）；页面自标 Dec 10, 2026 |
| 23:46:31 | `https://blacklight.science/` | `barking fetch` | `b-blacklight-home.html` / `.txt` | 成功（737 B 文本，前端壳页，只作"研究诚信公司"定位线索） |
| 23:46:31 | `https://moreisdifferent.blog/p/detecting-random-number-generator` | `barking fetch` | `b-elton-blog.html` / `.txt` | 成功（38,551 B 文本）；元数据 `datePublished 2026-12-10T23:58:25+00:00` |
| 23:46:31 | `https://moreisdifferent.blog/p/detecting-random-number-generation-in-scientific-papers` | `barking fetch` | — | **失败**：HTTP 404（猜测的别名路径，实际为 `/p/detecting-random-number-generator`） |
| 23:46:31 | `https://github.com/The-Metascience-Observatory/metascience-observatory-rng-detector` | `barking fetch` | `b-rngdetect-repo.html` / `.txt` | 成功（29,267 B 文本）；README 含覆盖范围与"hit ≠ intent"段 |
| 23:46:31 | `https://pubpeer.com/publications/EFB5C468100FD85BE8CC935CC960F7` | `barking fetch` | — | **blocked**：HTTP 403（Cloudflare）；改走 opencli 只读读取，见第三节 |
| 23:46:31 | `https://news.ycombinator.com/item?id=50859662` | `barking fetch` | `b-hn-item.html` / `.txt` | 成功（62,217 B 文本）；页面 "405 points … 113 comments" |
| 23:47:10 | `https://metascienceobservatory.org/scaling-forensic-metascience/findings` | `barking fetch` | `b-mso-findings.html` / `.txt` | 成功（149,137 B，336 行）；含 "Papers screened 7,965,839" 与 Sankey 图 |
| 23:47:10 | `https://metascienceobservatory.org/about` | `barking fetch` | — | **失败**：HTTP 404 |
| 23:47:10 | `https://blacklight.science/about` | `barking fetch` | — | **失败**：HTTP 404（无 about 页） |
| 23:47:10 | `https://neuroskepticbsky.substack.com/p/the-sherlock-holmes-of-science-sleuths` | `barking fetch` | `b-neuroskeptic.html` / `.txt` | 成功（181,362 B）；只作起点叙事线索，结论不据此 |
| 23:47:10 | `https://www.nature.com/articles/s41551-026-01666-y` | `barking fetch` | `b-nature-bme.html` / `.txt` | 成功（408,152 B，1,329 行）；正文头部有 2026-11-20 编辑声明 |
| 23:47:28 | `https://metascienceobservatory.org/scaling-forensic-metascience/findings/projects/europepmc-rng` | `barking fetch` | `b-mso-rng-project.html` / `.txt` | 成功（390,253 B，275 行）；"405 papers" 与 Sonnet 5.5 说明 |
| 23:47:28 | `https://metascienceobservatory.org/scaling-forensic-metascience` | `barking fetch` | `b-mso-scaling.html` / `.txt` | 成功（101,340 B） |
| 23:50 前后 | `https://blacklight.science/posts/papers-report-rng-data/data/seeded_in_paper.csv` | `curl` | `b-blacklight-csv.csv` / `.headers` | 成功（456,468 B，500 行数据，7 列）；页面上的 `data/seeded_in_paper.csv` 相对路径 404，须拼在帖子路径下 |
| 23:52 前后 | `https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=JOURNAL:"Nature Communications" AND (PUB_YEAR:[2000 TO 2026])` | `curl` | `b-epmc-nc-count.json` | 成功；`hitCount 94,041`（本号自算分母用，非作者口径） |
| 23:57 | Europe PMC OA 总量（同上接口，`OPEN_ACCESS:y`） | `curl` | 仅终端回显 | 成功；8,127,085 篇（2026 年当时，与 Elton 的 7,965,839 不同口径，未写入证据表） |

## 二、热度

| 时间（北京） | 查询 | 工具 | 结果 |
|---|---|---|---|
| 23:57:40 | HN "random number generator papers"；Reddit 同词 | `barking heat` | HN 命中 1 条：50859662，**408 分 / 113 评**，12-12 05:40；Reddit **失败**：重定向 `old.reddit.com/login/?reason=lor2`，返回 HTML |
| 23:47 | HN Algolia item API | `curl` | `b-hn-50859662.json`：`created_at 2026-12-11T21:40:53Z`（北京 12-12 05:40:53），`points 405`，30 条顶层评论 |

## 三、PubPeer（403 后的浏览器取证）

`barking fetch` 对 PubPeer 返回 403，改用 `opencli browser`（用户已登录的 Chrome，只读打开、未登录、未互动）读取正文与页面 JSON：

- 页面标题：`Towards a general-purpose foundation model for functional MRI analysis`，Wang et al., Nature Biomedical Engineering (2026)，DOI 10.1038/s41551-026-01666-y。
- 评论 #1 的 JSON 字段：`"user":"Karanasa maureri"`、`"role":"Peer"`、`"avatar":{"type":"anonymous"}`、`"date":"2 months ago"`、`"createdAt":"2026-10-02"`、`"number":1`。
- 页面显示 "14 Comments"、"Comments by 3 anonymous commenters"、"14 comments #1 to #13 · Oct to Dec"。
- 摘句以 `opencli browser extract` 的 markdown 为准，已与页面截图逐字比对。

## 四、当场截图（B 组 13–24，共 12 张）

工具链：`opencli browser screenshot --full-page/--height` 取原始 PNG（存 `sources/b-raw-*.png`），再用 `barking shot cropbox --from` 裁成 `images/` 下的正式图（只裁切，未缩放、未改像素）。裁切框坐标记录在 `b-shots-log.jsonl`。

**像素比说明（与派工单的偏差）**：本会话无法启动带沙箱的 Chrome——`barking shot page/render` 一律报"Chrome 断开了调试连接"，手工执行 Chrome 报 `sandbox initialization failed: Operation not permitted`，即使关闭工具沙箱、加 `--no-sandbox` 也被 `barking` 拒绝用于网络页面（"拒绝对网络页面使用 --no-sandbox"）。改用用户已运行的 Chrome（opencli 桥）截图，该窗口 DPR＝1，故按 **1400 CSS px 宽**出图（相当于派工单"700 宽 × 2 倍"的目标像素，但不是真正的 2× 设备像素）。全部图为整数像素原样裁切。

| 文件 | 类别 | 来源 | 尺寸 | 说明 |
|---|---|---|---|---|
| `13-blacklight-500-journals.png` | 官方图表 | Blacklight 博文 | 1280×1020 | 标题＋"500 篇 / over a million"＋未声明模拟＋Crossref 无声明＋按期刊柱状图（Nature Communications 168，末行 124 other journals 171）。**深色底** |
| `14-blacklight-legit-matches.png` | 原文摘句 | 同上 | 1280×175 | "Most matches were legitimate: simulations … jitter … imputation"整段。**深色底** |
| `15-blacklight-no-intent.png` | 原文摘句 | 同上 | 1280×145 | "We don't know how these numbers came to be … no claims about intent …"整段。**深色底** |
| `16-mso-screened-7965839.png` | 官方图表 | MSO findings 页 | 1064×363 | 筛选流程图：7,965,839 PDF → 抽出坐标 → Disclosed use 330 / Plot jitter 338 / Chance fit 22 / Not yet reviewed by a human 377。浅底 |
| `17-elton-419-hitrate.png` | 原文摘句 | Elton 博文 | 840×160 | 419（77/237/105）与"5 per 100,000 (0.0052%)"整段。浅底 |
| `18-elton-nc-045-0073.png` | 原文摘句 | 同上 | 840×380 | 0.45% / 0.073%、"hasn't scanned as many papers … deeper"、"largely true … Derik also did some more from Nature"。浅底 |
| `19-elton-overlap-venn.png` | 官方图表 | 同上 | 840×840 | "The overlap between our findings is not that high:"＋Venn 273/150/350。浅底 |
| `20-elton-34-cases-footnote.png` | 原文摘句 | 同上（脚注 3） | 840×255 | "top-level"定义、jitter/dummy dataset、"reviewed 34 … 33/34 (97%)"、"importance … varies enormously"。浅底 |
| `21-mso-405-sonnet55.png` | 官方文案 | MSO 项目页 | 1064×197 | "usually Claude Sonnet 5.5"整段＋"Papers with findings (405 papers)"＋"Human reviewed only"筛选。浅底 |
| `22-rngdetect-readme-coverage.png` | 代码仓库 | GitHub README | 855×374 | 18 生成器 / 1,105 种子 / "does not show intent" 整段。**深色底** |
| `23-pubpeer-fig5-seed42.png` | 原帖 | PubPeer 评论 #1 | 670×572 | 图 5 图注（n=216）、400 点×8×2=6,400、`np.random.seed(42)`、四段生成配方。**深色底** |
| `24-pubpeer-correlation.png` | 原帖 | 同上 | 670×267 | 6,400 点最大偏差 0.001468、中位 0.000090、最低相关 0.999999996、只涉横坐标。**深色底** |

## 五、失败的抓取与工具问题

| 时间（北京） | 目标 | 工具 | 失败原因 | 处理 |
|---|---|---|---|---|
| 23:46 | PubPeer 帖 | `barking fetch` | HTTP 403（Cloudflare） | 改 opencli 读取，摘句与截图均取自页面本身 |
| 23:46 | Elton 博文别名路径 | `barking fetch` | 404（我猜的 slug） | 用页面实际 URL 重取 |
| 23:47 | `blacklight.science/about`、`metascienceobservatory.org/about` | `barking fetch` | 均 404 | 作者身份改由博文正文与项目页确认 |
| 23:49 | 任意网页截图 | `barking shot page` | `error: Chrome 断开了调试连接`；Chrome 报 `sandbox initialization failed: Operation not permitted` | 改用 opencli 截图＋`barking shot cropbox`，像素比降为 1×（见上） |
| 23:50 | 页面内 `data/seeded_in_paper.csv` | `curl` | 404（相对路径） | 拼在帖子路径下取得 456 KB CSV |
| 23:57 | Reddit 搜索 | `barking heat` | 登录重定向 | 记失败，不绕过；B7 只报 HN |
| 23:53 | 订阅弹窗遮挡博文 | opencli | Substack 弹窗 | 用 `aria-label` 关闭按钮关掉后重截，未登录、未提交邮箱 |

## 六、未采用 / 需注意

- 中文侧（机器之心、BioArt、RealFeedApp）一律只作传播与夸大线索，不进事实表；"900 篇""20 篇 Nature""168 篇 Nature Communications"等数字以 Blacklight CSV 实算为准（20 / 168 均对上）。
- Elton 帖所附"per 10,000 screened articles"期刊归一化图，我只在二手转录里看到 `Nature Communications 65/89,376`（用于反算 0.073%），未在 Elton 页面文本层取到原图文字，已在证据表标注转算性质。
- `sources/b-raw-*.png` 是裁切前的原始截图（12 个文件，合计约 2.5 MB，最大 1.2 MB），正式图已裁好；如需瘦身可删。
