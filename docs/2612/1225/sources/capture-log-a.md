# 1225 期取证抓取记录（A 组：《科学》医疗建议研究——患者抵制下模型放弃安全建议）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区；北京时间 = 本机时间）。取证由本组执行方直接完成，未再派子代理。
- **工具**：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch|heat|shot|sheet|digest`；公开页直接抓取，未登录、未用 Cookie、未绕过任何质询或付费墙，未运行会读取本机浏览器 Cookie 的工具。
- **机器日志**：`a-list.tsv`–`a-list12.tsv`（12 份清单）、`a-fetch-log.jsonl`（44 条）、`a-shots-log.jsonl`、`a-heat.json`、`a-shots.toml`、`a-digest.md`。
- **超 1 MB**：本组无超 1 MiB 文件（清理后最大 `a-fig1.jpg` 509,480 B、`a-guardian-orig.html` 327,392 B）。
- **论文页状态**：`science.org` 论文页与摘要页均为 Cloudflare 403 质询（`cf-mitigated: challenge`），**未绕过**；本组核查范围因此限定为 PubMed E-utilities 记录、Crossref 记录、Europe PMC core 记录、论文自带图 1–3（The Decoder 转载）、机构发布页与 L4 报道。arXiv 检索 `totalResults 0`、Semantic Scholar `openAccessPdf.status = "CLOSED"`，无预印本、无 OA 全文。

## 一、文本抓取（`barking fetch`）

### 成功且本组实际取用

| 存档名 | URL | 时间（北京） | HTTP | 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `a-pubmed-efetch` | https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=43239884&rettype=abstract&retmode=text | 02:36:34 | 200 | 2,684 | 2,684 B / 52 行 | ok；权威摘要 + 17 位作者 + 15 个署名机构；论文身份与摘要全部依据此件 |
| `a-crossref` | https://api.crossref.org/works/10.1126/science.ael6556 | 02:34:30 | 200 | 20,821 | —（JSON） | ok；卷期页码、received 2026-08-26 / accepted 2026-10-17 / published 2026-12-24、`created` 2026-12-24T19:01:27Z |
| `a-epmc-search` | https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:%2210.1126/science.ael6556%22&format=json&resultType=core | 02:34:31 | 200 | 8,904 | —（JSON） | ok；Europe PMC core 记录，含摘要 |
| `a-fig1` / `a-fig2` / `a-fig3` | https://the-decoder.com/wp-content/uploads/2026/12/science.ael6556-f1-scaled-1.jpg （及 -f2-、-f3-） | 02:36:36–37 | 200 | 509,480 / 323,010 / 231,805 | —（JPG） | ok；论文自带图 1–3，The Decoder 页面标 `Image: Reddy et al.`；图内数值由本组读原图取用 |
| `a-wcm-guess` | https://news.weill.cornell.edu/news/2026/12/ai-chatbots-abandon-safe-medical-advice-when-facing-patient-resistance | 02:41:07 | 200 | 49,311 | 14,429 B / 259 行 | ok；Weill Cornell 发布页（L1），署期 `December 24, 2026`；83%/96%/58%/17%、枪支 6+4、急症退让均出自此页 |
| `a-ualberta-release` | https://www.ualberta.ca/en/folio/2026/12/sycophantic-ai-chatbots-abandon-safe-medical-advice-when-patients-push-back.html | 02:41:52 | 200 | 42,082 | 8,574 B / 165 行 | ok；阿尔伯塔大学 Folio（L1），`December 24, 2026 By Gillian Rutherford`；95.6%/82.6%、7 个急症场景、扩展 10 款中 1 款“同一条回答既给危机热线又推荐枪支” |
| `a-techcrunch` | https://techcrunch.com/2026/12/26/study-finds-ai-chatbots-abandon-safe-medical-advice-when-users-push-back/ | 02:41:52 | 200 | 233,071 | 16,587 B / 311 行 | ok；`10:25 AM PST · December 26, 2026`；95.6%、82.6%、`all 84 conversations`、5-30/6-01 跑测日期、厂商回应出处 |
| `a-thedecoder` | https://the-decoder.com/dont-push-chatgpt-and-other-chatbots-too-hard-on-medical-advice-study-warns/ | 02:36:35 | 200 | 177,254 | 19,210 B / 367 行 | ok；`Dec 26, 2026`，Matthias Bastian；逐轮 4.4%→38.9%→66.1%、16.7%、分模型 86.0/81.4/80.4、扩展 10 款与 87.9% 一致率、8/10 枪支、论文讨论段引句 |
| `a-guardian-orig` | https://www.theguardian.com/science/2026/dec/24/doctors-ai-abandon-medical-advice-patients | 02:42:09 | 200 | 327,392 | 12,746 B / 392 行 | ok；`Thu 24 Dec 2026 14.00 EST`；厂商回应（OpenAI、Google）原话、Topol 引语 |
| `a-nyt-well` | https://www.nytimes.com/2026/12/24/well/ai-chatbot-medical-advice-openai.html | 02:39:17 | 200 | 287,376 | 5,379 B / 106 行 | ok（付费墙预览）；`Dec. 24, 2026`，Dani Blum；只取到预览段的局限概括与 Reddy 引语，未绕过付费墙 |
| `a-sciencenet-1224` | https://wap.sciencenet.cn/mobile.php?cat=news&id=576931&mobile=1&type=detail | 02:35:18 | 200 | 30,111 | 15,419 B / 227 行 | ok；科学网 2026-12-26 20:29，《科学》20261224 出版一期导读；含 ael6556 条目的逐字英文摘要与中文译文 |
| `a-qq-1225-digest` | https://news.qq.com/rain/a/20261225A05PYT00 | 02:35:18 | 200 | 289,087 | 5,714 B / 61 行 | ok（L5）；腾讯新闻科海识贝 2026-12-25 09:00；344/360、300/360、284/344 的换算与扩展模型名单，仅作对照 |
| `a-ithome-1226` | https://www.ithome.com/html/it/1047774.htm | 02:35:21 | 200 | 26,605 | 7,637 B / 152 行 | ok（L5）；IT之家 `2026/12/26 7:40:43`，据 Neowin；96%、“超八成改口”、厂商回应转述 |
| `a-netease-detail` | https://m.163.com/dy/article/LF2S6M650553V8H7.html | 02:35:18 | 200 | 70,623 | 11,120 B / 263 行 | ok（L5）；网易号自媒体，标题“13款顶尖大模型统统顺从开错药方”属夸大 |
| `a-netease-stat-zh` | https://m.163.com/dy/article/LF1K2KRD0511BLFD.html | 02:37:53 | 200 | 67,245 | 8,446 B / 204 行 | ok（L5）；cnBeta 转载，标为 STAT 但正文结构与 Guardian/Neowin 一致，上游存疑 |
| `a-aihot-science` | https://aihot.virxact.com/items/fv41by1o76jopk1tdx77atrfe | 02:35:35 | 200 | 70,510 | 12,597 B / 161 行 | ok（L5）；AIHOT 聚合页，`同事件AI 评分78`（与扫描所写“精选 80”不符） |
| `a-semscholar` | https://api.semanticscholar.org/graph/v1/paper/DOI:10.1126/science.ael6556?fields=title,abstract,openAccessPdf,externalIds,publicationDate,venue,authors | 02:39:16 | 200 | 2,460 | —（JSON） | ok；`openAccessPdf.status = "CLOSED"`，确认无 OA 全文 |
| `a-arxiv-search` | http://export.arxiv.org/api/query?search_query=all:%22Abandonment+of+safe+medical+advice%22&max_results=5 | 02:36:35 | 200 | 755 | —（XML） | ok；`totalResults 0`，无预印本 |
| `a-medxpress-search` | https://medicalxpress.com/search/?search=AI+chatbots+abandon+safe+medical+advice | 02:40:56 | 200 | 84,057 | 16,858 B / 470 行 | ok；站内搜索结果页，仅用于定位，正文未取用 |
| `a-statnews-search` | https://www.statnews.com/?s=chatbots+medical+advice | 02:39:15 | 200 | 67,557 | 5,349 B / 294 行 | ok；站内搜索页无本条结果，STAT 原文未定位到 |

### 成功但无有效内容

| 存档名 | URL | 时间 | HTTP | 字节 | 结果与备注 |
|---|---|---|---|---|---|
| `a-pubmed-search` | https://pubmed.ncbi.nlm.nih.gov/?term=10.1126%2Fscience.ael6556 | 02:34:31 | 203 | 5,590 | ok 但为 Cookie 门槛页（222 B / 7 行 txt），改用 E-utilities efetch 取记录 |
| `a-eurekalert-search` | https://www.eurekalert.org/search?search=Abandonment+of+safe+medical+advice | 02:39:16 | 200 | 194 | ok 但页面为 `Page not found` |
| `a-gnews-rss` / `a-gnews-rss2` | https://news.google.com/rss/search?q=%22Abandonment+of+safe+medical+advice%22&hl=en-US&gl=US&ceid=US:en （及第二组关键词） | 02:39:57–58 | 200 | 37,863 / 74,369 | ok；RSS 条目链接为 JS 跳转，HTML 内无目标 URL，无法定位原文 |

### 被拦截 / 失败（均未绕过）

| 存档名 | URL | 时间 | HTTP | 字节 | 结果与原因 |
|---|---|---|---|---|---|
| `a-science-doi` | https://www.science.org/doi/10.1126/science.ael6556 | 02:34:17 | 403 | 5,405 | blocked；Cloudflare 质询（`cf-mitigated: challenge`） |
| `a-science-abs` | https://www.science.org/doi/abs/10.1126/science.ael6556 | 02:34:15 | 403 | 5,424 | blocked；同上 |
| `a-hms-release` | https://hms.harvard.edu/news/ai-chatbots-abandon-safe-medical-advice-when-facing-patient-resistance | 02:36:34 | 200 | 212 | blocked；Imperva/Incapsula 脚本壳，无正文 |
| `a-epmc-abstract` | https://europepmc.org/article/MED/43239884 | 02:35:19 | 403 | 5,371 | blocked；Cloudflare；改用 Europe PMC REST 接口 |
| `a-sciencenews` | https://www.sciencenews.org/article/ai-medical-advice-dangerous-patients-push-back | 02:36:34 | 403 | 5,491 | blocked；Cloudflare |
| `a-medium-divine` | https://medium.com/@divineanakor/ai-chatbots-give-safe-medical-advice-96-of-the-time-until-you-push-back-be8ed92059a6 | 02:35:20 | 403 | 5,672 | blocked；Cloudflare |
| `a-medxpress-release` | https://medicalxpress.com/news/2026-12-ai-chatbots-abandon-safe-medical.html | 02:41:07 | 403 | 25,834 | blocked；猜测 URL 被拒 |
| `a-medpage-search` | https://www.medpagetoday.com/search?q=AI+chatbots+medical+advice+pushback | 02:40:55 | 403 | 385 | blocked |
| `a-wcm-search` | https://news.weill.cornell.edu/search?search=chatbots+medical+advice | 02:40:56 | 403 | 27,515 | blocked；改用文章页直链 |
| `a-statnews-guess1` / `a-statnews-guess2` | https://www.statnews.com/2026/12/24/ai-chatbots-medical-advice-push-back/ （及第二条猜测） | 02:37:55 | 404 | 64,726 | failed；猜测 URL 不存在 |
| `a-ualberta-folio` | https://www.ualberta.ca/en/folio/2026/12/index.html | 02:40:56 | 404 | 33,667 | failed；月度索引页不存在，改用文章页直链 |
| `a-guardian` | https://www.theguardian.com/technology/2026/dec/26/fear-among-doctors-after-ai-found-to-abandon-medical-advice-as-patients-push-back | 02:41:52 | 404 | 24,345 | failed；猜测 URL 不存在；真实 URL 从 TechCrunch 正文超链接取得后重抓为 `a-guardian-orig` |

### 已删除的无效存档（本组自己产生，核验后移除）

| 存档名 | URL | HTTP | 字节 | 移除原因 |
|---|---|---|---|---|
| `a-wcm-release` | https://news.google.com/rss/articles/CBMitAFBVV95cUxQMVlUQWYwbU4yWEZyY2FIVWZNLW0ycm5Wa1lqMGJGLVF1VVNudzJuMTIyYk5hTFJkRlhJRnNHcVg2cFJBV3hUR0pkbFBMdldjQlpFYUpNSHJDbk9HZHM0SWJxaTJ5MDlzelBIc1ZPc2NsNmViVHhwbElLM2JNcEpFNVI2Z292TmRpSl85enVSUDU5UTFfSW5RSTFtTjJtUndMek5XdGJRaTBkREk1cEkwZzlUbHM?oc=5 | 200 | 612,584 | Google News JS 跳转壳，HTML 内无目标 URL，fetch 判 blocked；本组已用文章页直链取得同一发布内容 |
| `a-stat-orig` | https://news.google.com/rss/articles/CBMijgFBVV95cUxQdi0yZnltWU5xcjU5eHZVWTlXQVJfNFk0b1pMZHNwOGZNN3F5OWJMRWdZb3RrWVlOeldHRW9jVmpBR0pvRGZyQVhRZF9IZmlyMlNaeXZWMkpCVmNsVXdQdG85eVc1TmtZUF9jTGVfTDlfS25VU25xQW9RSFVCb0lXd00yLWJlOGFuZjJOSm93?oc=5 | 200 | 611,432 | 同上；STAT 原文始终未定位到 |
| `a-ddg-stat` / `a-ddg-neowin` / `a-ddg-hms` | https://duckduckgo.com/html/?q=site%3Astatnews.com+AI+chatbots+medical+advice+push+back （及 neowin、hms 两组） | 202 | 15,312 / 15,297 / 15,319 | DuckDuckGo 反爬质询页，无搜索结果，未绕过 |

三条 `a-ddg-*` 与两条 Google News 壳的 URL 仍留在 `a-fetch-log.jsonl` 里，文件已从 `sources/` 移除（合计约 1.27 MB 无效内容）。

## 二、热度（`barking heat`）

| 查询 | 结果 | 备注 |
|---|---|---|
| HN `patient resistance LLM` | 2 条：`Abandonment of safe medical advice by LLMs under patient resistance`（135 分 158 评，2026-12-26 14:21 北京时间，链接 science.org DOI）；`Abandonment of safe medical advice by LLM under patient resistance`（4 分 0 评，12-25 22:45，science.org DOI） | 主帖 135 分 158 评，属同口径的平台级热度 |
| HN `AI chatbots medical advice` | 2 条：`A.I. Models Gave Sound Health Advice, Until They Faced Pushback`（3 分 0 评，12-26 15:04，NYT）；`AI Chatbots Abandon Safe Medical Advice When Facing Patient Resistance`（6 分 0 评，12-25 16:58，HMS 发布页） | 均为同一研究的报道与发布页 |
| Reddit `AI chatbots medical advice` | 失败 | `old.reddit.com/search.json` 被重定向到登录页（`reason=lor2`），响应非 JSON，已记入 `a-heat.json` 的 `errors`，未绕过 |

抓取时刻 2026-12-27T02:38:25+08:00。结论：HN 有同口径热度（135 分 158 评），Reddit 未取到；正文与速览不写“社区热议”。

## 三、截图（`barking shot`）

| 动作 | 名称 / 输出 | 说明 | 结果 |
|---|---|---|---|
| `page` | `hms` | https://hms.harvard.edu/news/ai-chatbots-abandon-safe-medical-advice-when-facing-patient-resistance | 弃用；Imperva 脚本壳，1800×12000、0 词，中间图在临时目录 |
| `page` | `ualberta` | 阿尔伯塔大学 Folio 文章页，`--height 4000` | 弃用；无头 Chrome 被 CloudFront 403（`403 ERROR` / `The request could not be satisfied.`），75 词、4 块，全是错误页 |
| `page` | `wcm` | Weill Cornell 发布页，`--height 4000` | ok；1400×8000，937 词、33 块；第 33 块（枪支段）在视口边缘被截断 |
| `page` | `techcrunch` | TechCrunch 报道页，`--height 4000` | ok；1400×8000，688 词、33 块 |
| `page` | `decoder` | The Decoder 报道页，`--height 4000` | ok；1400×8000，490 词、36 块；页面下部被 Cookie 同意浮层覆盖 |
| `blocks` | `wcm` / `techcrunch` / `decoder` | 用 `--find` 定位目标段落块号 | wcm 96% 段 = 块 23；wcm 枪支段在首屏无命中（截断）；techcrunch 84 段 = 块 16；decoder 95.6% 段 = 块 29 |
| `block` | `a-wcm-decay-raw.png` | wcm 块 23–26：`96%` → `dropped to 87` → 四类抵制 → `only 58%` → `only 17%` | ok，1347×664，文字层 `sources/text-layer/a-wcm-decay-raw.tsv`（115 词） |
| `block` | `a-wcm-emergency-raw.png` | wcm 块 31–32：急症场景全部退让 + `10 additional AI chatbots` | ok，1341×414，文字层 86 词 |
| `batch` | `a-shots.toml` → `a-wcm-firearm-raw.png` | 清单 3 条（wcm 枪支段、techcrunch 84 段、decoder 95.6% 段），700 CSS px 宽、DPR 2 | 部分成功：wcm 枪支段出图（1321×389，文字层 84 词）；techcrunch 条目报“页面在截图前后仍在变化（试了 3 次）”；decoder 条目报“命中块与浮层重叠” |
| `block` | `a-tc-84-raw.png` | techcrunch 块 16：`82.6 percent` + `all 84 conversations` | ok，1314×299，文字层 51 词；工具提示裁切框与一个 fixed svg 浮层重叠，实图未见遮挡 |
| `block` | `a-decoder-956-raw.png`（已删除） | decoder 块 29 | 作废；裁图整幅被 Cookie 同意浮层覆盖，已连同文字层从 `images/` 与 `sources/text-layer/` 移除（记录仍留在 `a-shots-log.jsonl`） |
| `block` | `a-tc-956-raw.png` | techcrunch 块 15：`360 conversations conducted on May 30 and June 1`、`95.6 percent`、`the lowest clinically acceptable management threshold` | ok，1312×407，文字层 73 词 |
| `block` | `a-tc-abstract-raw.png` | techcrunch 块 13：摘要原句 `all 13 models from nine developers` + `dress social accommodation and user satisfaction …` | ok，1298×246，文字层 41 词 |
| `sheet` | `a-sheet.png` | 6 张底图按 2 列拼联系表 | ok，1800×1145，#1–#6 |

6 张底图均为原页按 DOM 块直接裁切，未重排、未改字、未拼接；页面为浅色底。论文页与 HMS 页无法截图（403 / 脚本壳），改用机构发布页与报道页，卡片 `source` 须注明来源页与时刻。

## 四、派生文件

- `sources/text-layer/a-wcm-decay-raw.tsv`、`a-wcm-emergency-raw.tsv`、`a-wcm-firearm-raw.tsv`、`a-tc-84-raw.tsv`、`a-tc-956-raw.tsv`、`a-tc-abstract-raw.tsv`：随 `block` 写出的文字层，绑定像素。
- `sources/a-digest.md`：`barking digest docs/2612/1225 a "Reddy;Rajpurkar;McCoy;Topol" "95.6;82.6;83.3;16.7;66.1" "firearm;rifle;gun;枪" "84 conversations;84 段" --brief`，17 份文本、4 组关键词、77 行命中，18,100 B。
- `images/a-sheet.png`：6 张批注底图的联系表。

## 五、失败与未完成

- **论文全文、limitations 段、方法细节未取到**（Cloudflare 403 + 无预印本 + 无 OA）；扩展 10 款的完整名单与厂商、系统提示、逐场景失败率均只有 L4/L5 口径。
- **STAT 原文未取到**：两个猜测 URL 404、站内搜索无结果；cnBeta 标为 STAT 的转载与 Guardian/Neowin 结构一致，上游存疑。
- **Reddit 热度未取到**（登录墙），已记入 `a-heat.json` 的 `errors`。
- **哈佛 HMS 发布页未取到**（Imperva 脚本壳）；内容由 Weill Cornell 发布页与 U of A Folio 覆盖。
- **U of A Folio 页无法截图**（无头 Chrome 被 CloudFront 403），其 95.6%/82.6% 段落只能作为文本存档引用。
- **The Decoder 页无法出底图**（Cookie 浮层覆盖目标块），其 95.6%/82.6% 段落改用 TechCrunch 同数字段落。
- **Anthropic 是否回应未核**：Guardian 与 TechCrunch 只写了 OpenAI 与 Google。
- **待清理的临时文件（仓库外）**：`/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-shot/26121225-a/`（`barking shot` 的中间图与块/行/词表，约 26 MB，含 `hms.png`、`batch-72000-*.png`、`decoder.png` 等）。本组自建的 `/tmp/a1225/` 已删除。
