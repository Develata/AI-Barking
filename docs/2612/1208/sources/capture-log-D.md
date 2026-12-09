# 1208 期 D 组（速览）抓取日志

时区：北京时间（UTC+8）。本组未截图。所有网页与 PDF 存档在 `docs/2612/1208/sources/d-*`；结构化日志见 `d-fetch-log.jsonl`（barking fetch）、`d-heat.json` / `d-hn2-heat.json` / `d-hn3-heat.json`（barking heat）。HTML 与 PDF 原件只存本地，不入库；文本（txt/json/md/py）可入库。

## 一、抓取与存档

| 序 | URL | 工具 | 结果 | 北京时间 | 存档 |
|---|---|---|---|---|---|
| 1 | https://www.nianticspatial.com/blog/vega | barking fetch（清单 d2-niantic-vega） | 200 ok，21852 字节文本 | 12-10 00:02:26 | `d-d2-niantic-vega.html/.txt/.headers` |
| 2 | https://raw.githubusercontent.com/google/anneal/main/README.md | barking fetch（d5-anneal-readme） | 200 ok | 00:02:26 | `d-d5-anneal-readme.txt/.headers` |
| 3 | https://www.anthropic.com/research/new-dwarf-planet-hidden-in-public-data | barking fetch（d6-anthropic-dwarf） | 200 ok | 00:02:26 | `d-d6-anthropic-dwarf.html/.txt/.headers` |
| 4 | https://arxiv.org/abs/2611.18452 | barking fetch（d6-mit-arxiv） | 200 ok | 00:02:26 | `d-d6-mit-arxiv.html/.txt/.headers` |
| 5 | https://arxiv.org/abs/2612.12517 | barking fetch（d7-sophon-arxiv） | 200 ok | 00:02:26 | `d-d7-sophon-arxiv.html/.txt/.headers` |
| 6 | https://github.com/adventists-ai/sophon-realtime | barking fetch（d7-sophon-github） | 200 ok | 00:02:26 | `d-d7-sophon-github.html/.txt/.headers` |
| 7 | https://www.londonstockexchange.com/news?tab=news-explorer&search=Bloomsbury%20Anthropic | barking fetch（d1-rns-search，URL 选择失误：搜索页，无用） | 200 ok，无正文 | 00:02:26 | `d-d1-rns-search.html/.txt/.headers`（待删除） |
| 8 | https://arxiv.org/pdf/2611.18452 | barking fetch（d6-mit-pdf；PDF 按 180 秒限时重取） | 200 ok，81775 字节文本 | 00:03:07 | `d-d6-mit-pdf.pdf/.txt/.headers`（PDF 只存本地） |
| 9 | https://arxiv.org/pdf/2612.12517 | barking fetch（d7-sophon-pdf） | 200 ok，62440 字节文本 | 00:03:07 | `d-d7-sophon-pdf.pdf/.txt/.headers`（PDF 只存本地） |
| 10 | https://www.londonstockexchange.com/en/news/article/BMY/anthropic-settlement/e6fd-21-ee-b8-e7-42cb96 | barking fetch（d1-rns-lse） | 200 ok；页面仅含元数据，正文未出现在 HTML | 00:04:10 | `d-d1-rns-lse.html/.txt/.headers` |
| 11 | https://www.ticker.app/lse/BMY/rns/2026-12-07/Anthropic-Settlement/0765G | barking fetch（d1-rns-ticker） | **403 blocked**，无 .txt | 00:04:10 | `d-d1-rns-ticker.html/.headers`（待删除，失败响应） |
| 12 | https://www.bloomsbury-ir.co.uk/media/press_releases/2026/071226.asp | barking fetch（d1-bloomsbury-ir） | 200 ok；含 RNS 正文（与 LSE RNS 0765G 同文） | 00:04:10 | `d-d1-bloomsbury-ir.html/.txt/.headers` |
| 13 | https://authorsguild.org/news/anthropic-settlement-update-91-percent-of-books-claimed/ | barking fetch（d1-guild-apr-update） | 200 ok | 00:04:10 | `d-d1-guild-apr-update.html/.txt/.headers` |
| 14 | https://authorsguild.org/news/anthropic-settlement-update-check-your-claim-by-november-20/ | barking fetch（d1-guild-nov-update） | 200 ok | 00:04:10 | `d-d1-guild-nov-update.html/.txt/.headers` |
| 15 | https://blog.github.com/ai-and-ml/copilot-fusion-1-among-coding-agents-at-one-third-the-cost/ | barking fetch（d3-github-blog） | 200 ok | 00:04:10 | `d-d3-github-blog.html/.txt/.headers` |
| 16 | https://docs.github.com/en/copilot/concepts/models/copilot-fusion | barking fetch（d3-github-docs） | 200 ok；套餐矩阵在文本中为图标 | 00:04:10 | `d-d3-github-docs.html/.txt/.headers` |
| 17 | https://artificialanalysis.ai/agents/coding-agents | barking fetch（d3-aa-coding-agents） | 200 ok；榜单行数据嵌在 JSON 中（静态文本无表格） | 00:04:10 | `d-d3-aa-coding-agents.html/.txt/.headers` |
| 18 | https://artificialanalysis.ai/agents/coding-agents/copilot-cli | barking fetch（d3-aa-copilot-cli） | 200 ok | 00:04:10 | `d-d3-aa-copilot-cli.html/.txt/.headers` |
| 19 | https://hai.stanford.edu/news/benchmarking-is-central-to-ai-but-you-might-be-sued-for-it | barking fetch（d4-hai-news） | 200 ok | 00:04:10 | `d-d4-hai-news.html/.txt/.headers` |
| 20 | https://dho.stanford.edu/wp-content/uploads/Benchmark_Gags.pdf | barking fetch（d4-paper-pdf；PDF） | 200 ok，178142 字节文本 | 00:04:10 | `d-d4-paper-pdf.pdf/.txt/.headers`（PDF 只存本地） |
| 21 | https://huggingface.co/papers/2612.12517 | barking fetch（d7-hf-paper） | 200 ok | 00:06:31 | `d-d7-hf-paper.html/.txt/.headers` |
| 22 | https://authorsguild.org/advocacy/artificial-intelligence/what-authors-need-to-know-about-the-anthropic-settlement/ | barking fetch（d1-guild-need-to-know） | 200 ok | 00:09:16 | `d-d1-guild-need-to-know.html/.txt/.headers` |
| 23 | https://api.github.com/repos/google/anneal | curl --max-time 60（只为取仓库元数据） | 200 | 约 00:06:10–00:06:30 之间 | `d-d5-anneal-repo-api.json` |
| 24 | https://api.github.com/repos/google/anneal/releases?per_page=3 | curl --max-time 60 | 200 | 约 00:06:10–00:06:30 之间 | `d-d5-anneal-releases-api.json` |

## 二、热度（barking heat，HN 与 Reddit）

| 批次 | 文件 | 查询 | 结果 | 北京时间 |
|---|---|---|---|---|
| 1 | `d-heat.json` | "Niantic Vega" | 0 命中 | 00:05:23 |
| 1 | `d-heat.json` | "Anneal Rust Lean" | 3 命中：item 50818064（593 分、179 评，12-09 11:30）；50810262、50810649（低分） | 00:05:23 |
| 1 | `d-heat.json` | "Copilot Fusion" | 2 命中：item 50811663（215 分、127 评，12-09 01:50）；50797640（1 分） | 00:05:23 |
| 1 | `d-heat.json` | "Benchmark gag clauses" | 0 命中 | 00:05:23 |
| 1 | `d-heat.json` | "Bloomsbury Anthropic" | 2 命中：item 50809692（156 分、104 评，12-08 23:34）；item 50793930（22 分、8 评，12-07 19:27） | 00:05:23 |
| 1 | `d-heat.json` | "dwarf planet Claude" | 0 命中 | 00:05:23 |
| 1 | `d-heat.json` | "Sophon-Realtime" | 1 命中：item 50808263（2 分、0 评，12-08 21:51） | 00:05:23 |
| 1 | `d-heat.json` | Reddit "Niantic Vega"、"Copilot Fusion" | **失败**：两次都被重定向到 old.reddit.com 登录页，返回 HTML 而非 JSON | 00:05:23 |
| 2 | `d-hn2-heat.json` | "Introducing Vega" 0；"nianticspatial" 1：item 50813095（466 分、116 评，12-09 03:19，标题 "Vega"）；"Niantic Spatial" 同上 | | 00:05:46 |
| 2 | `d-hn2-heat.json` | "dwarf planet" 1、"Anthropic dwarf" 2：item 50813261（11 分、1 评，12-09 03:29，标题 "A new dwarf planet, hidden in public data"） | | 00:05:46 |
| 2 | `d-hn2-heat.json` | "gag clauses"、"benchmarking terms of service"、"Copilot Fusion Max"、"Bartz settlement" | 无相关命中（"gag clauses" 的 6 条均与该话题无关） | 00:05:46 |
| 2 | `d-hn2-heat.json` | "Sophon" 2 命中：item 50808263（同上）与无关帖 | | 00:05:46 |
| 3 | `d-hn3-heat.json` | "Benchmarking Is Central to AI" 0；"Bloomsbury" 2（同批次 1）；"Anthropic settlement payout" 0；"Bartz" 7（均无关，除 Bartz 字样偶合）；"TESS trans-Neptunian" 0；"Claude dwarf planet candidate" 0 | | 00:06:07 |

HN 时间即工具输出的北京时间。热度为取样时刻（12-10 00:05–00:06）的快照，扫描回贴中的旧数字（Vega 419、Anneal 342、Copilot 170、Sophon 49 票）已随时间变化。HF 论文页：Upvote 50（取样 00:06:31）。

## 三、检索（找一手 URL，不作为证据）

- 使用 web_search_exa 查找 D1（RNS、作者公会）、D3（GitHub 博文、AA 榜单、GitHub 文档）、D4（HAI 新闻与论文）的一手 URL；检索摘要中的数字只用来定位页面，正文全部以存档文本为准。
- 检索摘要中出现但本组未抓取的页面：Euronews（14,087 部作品，见 evidence-D D1）、sxz.io / atlas.village.dev / onlysota.ai（第三方对 AA 榜单的转述，L5，未采信）、LinkedIn 帖（GitHub 30% 折扣公告，仅作线索）。

## 四、AA 排行榜行数据抽取

`d-extract-aa-rows.py`（`python3 -I d-extract-aa-rows.py <html> "<displayLabel 子串>"...` 运行）从 `d-d3-aa-coding-agents.html` 的 RSC 载荷中解析 72 行（默认 17 行）。Copilot Fusion (max)：indexScore 0.601443，mean.costUsd 4.133176，mean.agentWallTimeSec 1787.29，totalTokens 7.73M，isRouter 真。Opus 5.5 (Max, Default Fallback)：indexScore 0.581586，mean.costUsd 12.613183，agentWallTimeSec 3919.21，totalTokens 15.89M。

套餐矩阵：`d-d3-github-docs.html` 的 aria-label 读取（Fusion Standard 全部 Included；Fusion Max 对 Free、Student、Pro 为 Not included）。

## 五、失败与跳过

1. ticker.app RNS 镜像：403（`d-d1-rns-ticker.*`，已弃用；RNS 正文改用 Bloomsbury IR 页面的同文副本与 LSE 元数据）。
2. LSE 页面：只有元数据，正文未在 HTML 中（取 Bloomsbury IR 页面的 RNS 正文作为一手副本，两者同文）。
3. Reddit 热度：两次搜索返回登录页，未取得。
4. D3 Copilot 套餐矩阵：官方 HTML 的表格为图标，文本层无法核实。
5. D1 Euronews、D3 第三方站点：未抓取（非一手）。
6. 工具限制：barking heat 无法把两个查询放在同一输出文件里覆盖，因 `d-heat.json` 已存在，第二、三批改用组前缀 `d-hn2`、`d-hn3`，输出 `d-hn2-heat.json`、`d-hn3-heat.json`（未覆盖，未删除）。

## 六、待删除文件（由主执行方收尾时一次删除，本组未调用 rm）

- /Users/develata/gitclone/AI-Barking/docs/2612/1208/sources/d-d1-rns-search.html
- /Users/develata/gitclone/AI-Barking/docs/2612/1208/sources/d-d1-rns-search.txt
- /Users/develata/gitclone/AI-Barking/docs/2612/1208/sources/d-d1-rns-search.headers
- /Users/develata/gitclone/AI-Barking/docs/2612/1208/sources/d-d1-rns-ticker.html
- /Users/develata/gitclone/AI-Barking/docs/2612/1208/sources/d-d1-rns-ticker.headers

以上为误选 URL 与 403 失败响应，无证据价值。`d-fetch-log.jsonl` 中对应两条记录保留（作为日志），不删。

## 七、隐私与截图检查

- 未登录、未使用浏览器会话；所有抓取为匿名 HTTP 请求。
- 响应头只保留 URL 与 Date 等字段，其余已由 barking fetch 标注“未存档”。
- 本组无截图（D 组不截图）。
- 交付前对 `sources/d-*.txt` 与两份交付表做了 rg 检查（login、handle、@、profile 等）：只命中公开页面的导航链接（"Login"、"Member Profiles"）、公开的官方社交账号与律师/管理人公开联系邮箱（原文公开，不是个人账号）；未发现登录态账号信息、头像或抓取者 handle。X 平台未抓取。
