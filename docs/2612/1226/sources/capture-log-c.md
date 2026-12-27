# 1226 期取证抓取记录（C 组：速览）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证时间 2026-12-28 00:11–00:30。
- **工具与边界**：`barking fetch|heat|digest`（现成二进制 `tools/barking/target/release/barking`）；公开页直接抓取，未登录、未用 Cookie、未互动、未绕过任何付费墙或 Cloudflare 质询。社交原帖经公开镜像 `api.fxtwitter.com`，只保留文字、时间与互动数，不带抓取者昵称/头像/身份参数。**本组不截图、不写 `images/`、不改 `b-*`、不写正文/标题/fact-check、不提交。**
- **机器日志**：`c-list.tsv`–`c-list6.tsv`（6 份清单，共 29 条）；`c-fetch-log.jsonl`（29 条：22 ok、3 blocked、4 failed）；`c-heat.json`（58 行；HN 8 组、Reddit 0 组、6 个请求失败）；`c-digest.md`（39 行，4,640 B；索引全部已存档文本）。
- **超 1 MB 检查**：**无单个文本超 1 MB**。最大文件 `c-aa-models.html` 833,660 B（814 KB）；其次 `c-ainvest-anthropic.html` 595,693 B、`c-jpost-wsj-facestealer.html` 317,379 B。最大文本 `c-xinzhiyuan-anthropic.txt` 42,229 B；`c-*` 全部 < 1 MB。
- **输出根目录**：`docs/2612/1226/sources/`；存档名前缀 `c-`。

## 一、文本抓取（`barking fetch`）

清单对应关系：`c-list.tsv`（10 条：C1/C2/C3/C4 首批）、`c-list2.tsv`（4 条：Nature/Crossref/EPMC/FBI 镜像）、`c-list3.tsv`（7 条：C3/C4 中文二手与 AA 榜单）、`c-list4.tsv`（5 条：X 原帖公开镜像）、`c-list5.tsv`（1 条：WSJ 原链）、`c-list6.tsv`（2 条：HN 条目页），合计 29 条，与 `c-fetch-log.jsonl` 29 条一致。

| # | 存档名 | URL | 时间（北京） | HTTP | 响应字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|---|
| 1 | `c-fbi-facestealer` | https://www.fbi.gov/investigate/cyber/facestealer-cryptocurrency-theft-scheme | 00:11:37 | 403 | 5,481 | — | **blocked**：Cloudflare 质询（cf-mitigated: challenge，含 `_cf_chl_opt`），未绕过；改用 #13 公开镜像 |
| 2 | `c-haas-fakecites` | https://newsroom.haas.berkeley.edu/fake-citations-are-spreading-through-academic-research-and-peer-review-misses-nearly-half-of-them/ | 00:11:37 | 200 | 75,048 | 14,502 B / 268 行 | ok；C1 一手机构稿（UC Berkeley Haas），页署 December 23, 2026 |
| 3 | `c-cornell-fakecites` | https://news.cornell.edu/stories/2026/12/ai-sometimes-gives-credit-where-its-not-due-research-citations | 00:11:37 | 200 | 50,636 | 9,762 B / 216 行 | ok；C1 一手机构稿（Cornell Chronicle），页署 December 23, 2026；其 2.5M 篇与 Nature 摘要 5.5M 篇冲突，已在证据表注明 |
| 4 | `c-jpost-wsj-facestealer` | https://www.jpost.com/international/article-919428 | 00:11:37 | 200 | 317,379 | 9,405 B / 301 行 | ok；C2 L4 转述，页时 DECEMBER 27, 2026 05:45；称 WSJ “reported on Thursday” |
| 5 | `c-tovima-wsj-facestealer` | https://www.tovima.com/wsj/north-koreas-hackers-used-american-ai-to-steal-faces-files-and-crypto/ | 00:11:37 | 200 | 187,169 | 27,763 B / 496 行 | ok；C2 WSJ 全文转载（署名 Sam Kessler & Emma Scott, The Wall Street Journal），页时 26.12.2026 15:39 |
| 6 | `c-decoder-fakecites` | https://the-decoder.com/ai-generated-more-than-100000-fake-citations-in-scientific-papers-last-year-and-peer-review-missed-nearly-half/ | 00:11:37 | 200 | 171,070 | 13,536 B / 331 行 | ok；C1 L4 报道（按派工单分级），Dec 26, 2026，作者 Manuel Uth；标题“AI generated”为加码口径 |
| 7 | `c-xinzhiyuan-anthropic` | https://www.163.com/dy/article/LF5PKE7N0511ABV6.html | 00:11:37 | 200 | 200,257 | 42,229 B / 1,267 行 | ok；C3 L5 主线索，2026-12-27 15:08:09 来源新智元；HTML 内嵌 Polymarket Money 截图与巴克莱图表截图（未单独存图） |
| 8 | `c-ithome-grok48` | https://www.ithome.com/1/048/139.htm | 00:11:39 | 200 | 28,947 | 8,827 B / 154 行 | ok；C4 L5 中文报道，2026/12/27 14:47:24，作者远洋 |
| 9 | `c-aa-grok48` | https://artificialanalysis.ai/models/grok-4-8 | 00:11:39 | 404 | 90,803 | — | **failed**：HTTP 404 Not Found；AA 官方无 Grok 4.8 页面 |
| 10 | `c-aa-models` | https://artificialanalysis.ai/models | 00:11:40 | 200 | 833,660 | 20,972 B / 553 行 | ok；C4 AA 榜单页；全文检索无 “Grok 4.8”，唯一 Grok 为 `Grok 4.7 (xhigh)`（L298） |
| 11 | `c-crossref-fakecites` | https://api.crossref.org/works/10.1038/s41586-026-11457-9 | 00:12:39 | 404 | 19 | — | **failed**：HTTP 404（产出 `c-crossref-fakecites.bin`）；改用 Europe PMC |
| 12 | `c-epmc-fakecites` | https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:10.1038/s41586-026-11457-9&format=json&resultType=core | 00:12:39 | 200 | 4,890 | JSON，无 txt | ok；C1 论文元数据/摘要（DOI、作者、2026-12-23、5.5M papers、摘要） |
| 13 | `c-fbi-facestealer-archive` | https://web.archive.org/web/2026id_/https://www.fbi.gov/investigate/cyber/facestealer-cryptocurrency-theft-scheme | 00:12:41 | 200 | 45,465 | 8,256 B / 252 行 | ok；FBI 官方页公开镜像，最终 URL 快照 `20261226074750id_`；全文 AI/chatbot/厂商名 0 命中 |
| 14 | `c-nature-fakecites` | https://www.nature.com/articles/s41586-026-11457-9 | 00:12:41 | 503 | 8,739 | — | **failed**：首次 503，重试仍 503；未取得 Nature 全文，保留失败页；改用 EPMC + Haas + Cornell |
| 15 | `c-c114-grok48` | https://www.c114.net.cn/industry/163617.html | 00:13:00 | 200 | 26,423 | 7,852 B / 168 行 | ok；C4 转载 IT之家全文（重复口径），作交叉核对 |
| 16 | `c-ithome-cost-grok` | https://www.ithome.com/1/047/920.htm | 00:13:01 | 200 | 26,899 | 7,242 B / 158 行 | ok；C4 背景（3.6T 训练成本），2026/12/26 16:38:22；不单列条目 |
| 17 | `c-sohu-grok48-two6th` | https://m.sohu.com/a/1120570643_123060214 | 00:13:02 | 200 | 21,055 | 3,859 B / 75 行 | ok；C4 L5 分析（机智的鹿，2026-12-27 21:07），指出柱名 1.8T frontrunner、Neon 2 为传闻 |
| 18 | `c-sohu-barclays-anthropic` | https://www.sohu.com/a/1117417011_121885030 | 00:13:02 | 200 | 20,862 | 2,650 B / 50 行 | ok；C3 L5 格隆汇稿转载（2026-12-20 17:08），称 Terence Malone 12-18 首次超配、目标 148 美元 |
| 19 | `c-em-barclays-anthropic` | https://emcreative.eastmoney.com/app_fortune/article/index.html?artCode=20261220171128930530210 | 00:13:02 | 200 | 6,421 | — | **blocked**：正文过短（0 个非空白字符），疑 JS 渲染；未绕过 |
| 20 | `c-aihot-grok48` | https://aihot.virxact.com/items/fi92x83f9cm19m8708uzcvx7e | 00:13:08 | — | — | — | **failed**：首次连接失败，重试仍失败，无响应；仅留 headers |
| 21 | `c-ainvest-anthropic` | https://www.ainvest.com/news/the-510-000-claude-story-is-a-receipt-the-2-trillion-number-is-an-invoice-2612/ | 00:13:10 | 200 | 595,693 | 23,025 B / 425 行 | ok（首次连接失败，重试成功）；C3 L5 AI 生成稿（L247），提供 $900.9B/$81B/Q3 $16.956B 等二手引述 |
| 22 | `c-x-musk-grok48-reply` | https://api.fxtwitter.com/elonmusk/status/2137043760143814680 | 00:22:29 | 200 | 1,672 | JSON，无 txt | ok；C4 Musk 回复原帖，创建 2026-12-27 04:31:51 UTC，互动数已存 |
| 23 | `c-x-musk-grok48-chart` | https://api.fxtwitter.com/elonmusk/status/2137052839180681674 | 00:22:30 | 200 | 2,152 | JSON，无 txt | ok；C4 图表帖原帖（创建 05:07:56 UTC），含原图 URL `pbs.twimg.com/media/HahWOt3WYAAZrkc.jpg?name=orig` |
| 24 | `c-x-tim-sweeney-neon` | https://api.fxtwitter.com/TimSweeneyEpic/status/2137031870064054607 | 00:22:30 | 200 | 4,658 | JSON，无 txt | ok；C4 Tim Sweeney 原帖（03:44:36 UTC）及被引 Neon 2 帖社区注释 |
| 25 | `c-x-musk-grok48-dec25` | https://api.fxtwitter.com/elonmusk/status/2136222634945790377 | 00:22:31 | 200 | 1,925 | JSON，无 txt | ok；C4 Musk 12-25 原帖（2026-12-24 22:08:59 UTC）：1.8T looped 选为 Grok 4.8、在 RL、3.6T 另训约 20 天 |
| 26 | `c-x-vikas-neon2-leak` | https://api.fxtwitter.com/vikasjkn/status/2136701995386064907 | 00:22:31 | 200 | 3,337 | JSON，无 txt | ok；C4 Neon 2 泄露基准原帖（12-26 05:53:48 UTC）及 `tweet.community_note`（指伪造 AI 图、无 Neon 2） |
| 27 | `c-wsj-facestealer` | https://www.wsj.com/tech/cybersecurity/north-koreas-hackers-used-american-ai-to-steal-faces-files-and-crypto-64824c5b | 00:23:46 | 401 | 770 | — | **blocked**：HTTP 401 Unauthorized（WSJ 原链，经 HN 51057648 定位）；未绕过，全文用 Tovima/JPost |
| 28 | `c-hn-facestealer` | https://news.ycombinator.com/item?id=51057648 | 00:23:52 | 200 | 4,432 | 1,332 B / 15 行 | ok；C2 HN 条目页（3 分 0 评，标题与 WSJ 原链） |
| 29 | `c-hn-fakecites` | https://news.ycombinator.com/item?id=51048102 | 00:23:52 | 200 | 8,444 | 2,829 B / 37 行 | ok；C1 HN 条目页（4 分 3 评，贴 Haas 原稿） |

**手工辅助请求（未写入 `c-fetch-log.jsonl`，仅用于定位/视觉核对；临时文件在 `/tmp/c-fx/`，不入 Git）**

- `api.fxtwitter.com` 预检：`elonmusk` 时间线、`TimSweeneyEpic` 单帖、`PolymarketMoney` 时间线（最近 20 条，覆盖 12-26 18:58 UTC 至 12-27 13:23 UTC；`?cursor=` 分页返回 HTTP 500）；`/2/profile/ellev3n11/statuses` 返回 500/404。最终 5 条原帖均通过 `c-list4.tsv` 用 `barking fetch` 正式存档。
- 原图下载：`https://pbs.twimg.com/media/HahWOt3WYAAZrkc.jpg?name=orig` → `/tmp/c-fx/chart.jpg`（2048×1002，211,179 B），用于核对图上文字/柱值；**未复制进 `docs/`、未写 `images/`**。
- 新智元 HTML 内嵌图 11 张下载至 `/tmp/c-fx/xz/` 作视觉核对（含 Polymarket Money 截图、Barclays FIGURE 9、Q&A 表）；未入 Git、未做截图。
- `https://artificialanalysis.ai/models/grok-4-8` 仅通过 `barking fetch` 取得 404 页（#9），无额外手工绕过。

## 二、热度（`barking heat`）

取得时刻 2026-12-28T00:23:20+08:00；HN 搜索自 2026-12-24T00:00:00+08:00 起（`--since 1798041600`）；HN 8 组、Reddit 0 组、6 个 Reddit 请求失败；写入 `c-heat.json`（58 行）。

| 查询 | 结果 | 备注 |
|---|---|---|
| HN `hallucinated citations` | 0 条 | — |
| HN `fake citations` | 1 条：`51048102`，4 分 3 评，12-25 18:36，标题 `Fake citations are spreading in academic research, peer review misses nearly 50%`，链接 Haas 稿 | C1 唯一同口径热度（`c-heat.json` L5–13；`c-hn-fakecites.txt` L5/L7） |
| HN `FaceStealer` | 0 条 | — |
| HN `North Korea hackers AI` | 1 条：`51057648`，3 分 0 评，12-26 13:09，标题同 WSJ 原题，链接 WSJ 原链 | C2 唯一同口径热度，并据此定位 WSJ 原链（`c-heat.json` L16–24；`c-hn-facestealer.txt` L5/L7） |
| HN `Anthropic Barclays` | 0 条 | C3 无同口径热度 |
| HN `Anthropic revenue` | 0 条 | C3 无同口径热度 |
| HN `Grok 4.8` | 0 条 | C4 无同口径热度 |
| HN `Gemini Neon` | 2 条，均无关：`51057430` `Show HN: Scuro – A lightweight, security-focused MicroVM engine for Linux`（10 分 2 评，12-26 12:32）；`51030757` `Tell HN: Gemini auto degrades conversations to Helium for temporary chats`（2 分 0 评，12-24 07:40） | 近似词噪声（`c-heat.json` L29–46） |
| Reddit `hallucinated citations` / `FaceStealer` / `North Korea AI hackers` / `Anthropic Barclays` / `Grok 4.8` / `Gemini Neon` | 全部失败（6 条 error） | old.reddit.com 重定向登录页，返回 HTML（~340 KB）非 JSON（`c-heat.json` L50–56）；未登录、未绕过 |

## 三、截图

**无（C 组不截图）。** 未创建 `images/`；原图/内嵌图仅临时下载至 `/tmp/c-fx/` 做文字核对，未提交。

## 四、派生文件与交付清单

- 清单：`c-list.tsv`（10）、`c-list2.tsv`（4）、`c-list3.tsv`（7）、`c-list4.tsv`（5）、`c-list5.tsv`（1）、`c-list6.tsv`（2），共 29 条。
- 日志/索引：`c-fetch-log.jsonl`（29 条：22 ok / 3 blocked / 4 failed；最大字节 833,660）、`c-heat.json`（58 行）、`c-digest.md`（39 行，4,640 B）。
- 交卷文档：`evidence-c.md`、`capture-log-c.md`（本文件）。
- 主要存档对应：
  - **C1**：`c-haas-fakecites.*`、`c-cornell-fakecites.*`、`c-decoder-fakecites.*`、`c-epmc-fakecites.json`、`c-hn-fakecites.*`；失败页 `c-nature-fakecites.*`（503）、`c-crossref-fakecites.*`（404）。
  - **C2**：`c-tovima-wsj-facestealer.*`、`c-jpost-wsj-facestealer.*`、`c-fbi-facestealer-archive.*`、`c-hn-facestealer.*`；blocked 页 `c-fbi-facestealer.*`（403）、`c-wsj-facestealer.*`（401）。
  - **C3**：`c-xinzhiyuan-anthropic.*`、`c-sohu-barclays-anthropic.*`、`c-ainvest-anthropic.*`；blocked 页 `c-em-barclays-anthropic.*`（0 字）。
  - **C4**：`c-x-musk-grok48-reply.json`、`c-x-musk-grok48-chart.json`、`c-x-tim-sweeney-neon.json`、`c-x-musk-grok48-dec25.json`、`c-x-vikas-neon2-leak.json`、`c-ithome-grok48.*`、`c-sohu-grok48-two6th.*`、`c-c114-grok48.*`、`c-ithome-cost-grok.*`、`c-aa-models.*`；失败/无页 `c-aa-grok48.*`（404）、`c-aihot-grok48.headers`（连接失败）。

## 五、失败、未完成与待清理

- **抓取失败/blocked**：#1 FBI 403 Cloudflare（用 #13 web.archive.org 公开快照替代）；#9 AA Grok 4.8 404（AA 官方无条目）；#11 Crossref 404（用 EPMC 替代）；#14 Nature 503（用 EPMC + 机构稿替代）；#19 东方财富 JS 0 字（用搜狐转载替代）；#20 aihot 连接失败（用 IT之家/搜狐/C114 替代）；#27 WSJ 401（用 Tovima 全文转载 + JPost 转述替代）；Reddit 热度 6 个查询全部登录重定向失败。
- **未完成/缺口**：C2 WSJ 原站全文与原发布时间不可得（401）；FBI 直连被 Cloudflare 拦截（用公开镜像）；每工具访问天数不在 Tovima 转载全文、未存档，不采用。C3 巴克莱报告/研报原文、L4 报道、Polymarket Money 原帖均未找到（镜像最近 20 条无、cursor 分页 HTTP 500）；招股书原件未抓取；230 亿美元未检到出处；分析师/日期冲突未解；14% 是巴克莱估算还是 Q4 指引换算未解；#DeClaude 是否计入预测未解。C4 英文 L4 主流报道未找到；Federico Cassano 原帖/Musk 回复原帖经 FxTwitter profile 接口 500/404 未取得（仅 IT之家 L86 转述）；Neon 2 原图未下载（仅存元数据/社区注释）。
- **待清理（工作区外，勿入 Git）**：`/tmp/c-fx/`（`chart.jpg`、`poly.json`、`polyprof.json`、`elon.json`、`tim.json`、`ell.json`、`ell2.json`、`st-first.json`、`st-chart.json`、`st-tim.json`、`st-dec25.json`、`xz/img1–img10.*`）。工作区内本组仅新增 `docs/2612/1226/sources/c-*` 及 `evidence-c.md`、`capture-log-c.md`；未触碰 `b-*`、`images/` 及其他既有文件。
