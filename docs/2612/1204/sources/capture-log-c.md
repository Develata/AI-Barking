# 1204 期 C 组抓取与热度记录

时间均为北京时间（+08）。工具：`barking fetch`（curl 层）、`barking heat`（HN Algolia / HN item API）、WebSearch（只用于线索，不作为一手来源）。日志文件：`sources/c-fetch-log.jsonl`、`sources/c-heat.json`、`sources/c-hn-*.json`。

## 抓取（`barking fetch docs/2612/1204 c -`，批次一 22:29:01–22:29:04，并发 6）

| name | URL | 结果 | 字节 | 北京时间 | 备注 |
|---|---|---|---|---|---|
| c1-arxiv-abs | https://arxiv.org/abs/2612.03329 | ok | 55321 | 22:29:01 | 摘要与提交信息 |
| c1-github | https://github.com/imbernoulli/fantastic-ml | ok | 307941 | 22:29:02 | 排行榜、说明 |
| c1-fantastic-ml | https://fantastic-ml.com | ok | 99933 | 22:29:02 | 项目页（最终跳转 https://fantastic-ml.com/） |
| c3-ditchley | https://www.ditchley.com/news/ditchley-launches-the-dumfries-house-principles-on-ai | ok | 87650 | 22:29:02 | 新闻稿 |
| c4-replit | https://replit.com/blog/encryption-y2k-moment | ok | 148646 | 22:29:01 | 博文 |
| c5-recraft | https://www.recraft.ai/blog/flux-3-1-image | ok | 117246 | 22:29:01 | 对照测试博文 |
| c5-recraft-changelog | https://feedback.recraft.ai/changelog | ok | 122762 | 22:29:03 | 更新日志（credits 原句） |
| c6-chronos3 | https://www.amazon.science/blog/introducing-chronos-3-steering-forecasts-with-natural-language | ok | 319057 | 22:29:03 | 博文 |
| c7-anthropic-pacing | https://www.anthropic.com/research/measuring-capabilities-pacing-frontier | ok | 337591 | 22:29:03 | 研究页 |
| c8-ieee-anthropic | https://spectrum.ieee.org/anthropic-ipo-security | ok | 487376 | 22:29:04 | 文章 |

批次二（单条）：

| name | URL | 结果 | 字节 | 北京时间 | 备注 |
|---|---|---|---|---|---|
| c1-arxiv-html | https://arxiv.org/html/2612.03329v1 | ok | 1908410 | 22:29:19 | 为核“shortcut”与 Table 2 说明而取；txt 677 KB |
| c5-bfl-flux31 | https://bfl.ai/blog/flux-3-1 | ok | 600472 | 22:29:44 | 原厂发布页，核发布日与价格 |
| c3-principles-pdf | https://theditchleyfoundation.my.salesforce.com/sfc/p/8d000001zOYI/a/Q500000AiZ5x/GHU2HtAmuE3rJMkrOG0qXJ367SdpOQnBhszEADYcLFs | blocked（正文过短，10 个非空白字符，判为拦截或需 JS） | 1359 | 22:29:31 | 未取得原则 PDF；`c-c3-principles-pdf.html` 为拦截页，未入库 |

未抓：C2 彭博（付费墙，不绕过；仅 WebSearch 找转载，未找到）；C7 中所引 OpenAI 文章与 METR 博文（线索）；C6 模型卡与 GitHub（未取，只引 URL）。

## 热度（`barking heat docs/2612/1204 c`，22:30:03）

- 条目：HN 50765700（C7，174 分，90 评，12-05 03:32）；HN 50764475（C8，381 分，225 评，12-05 02:03）。输出 `sources/c-hn-50765700.json`、`sources/c-hn-50764475.json`。
- 关键词搜索（HN）：
  - "FantasticML"：4 条，相关 50754201（C1 arXiv，2 分，0 评，12-04 07:47）。
  - "Dumfries House Principles"：0 条。
  - "Replit post-quantum"：0 条。
  - "FLUX 3.1"：50750293（184 分，76 评，12-04 02:30）。
  - "Chronos-3"：50770136（3 分，0 评，12-05 12:04）。
  - "Anthropic pacing the frontier"：50765700（同上）。
- Reddit：未查询（本期 C 组热度只记 HN，无 Reddit 命中）。
- 错误：0 个请求失败（`c-heat.json` errors 为空）。
- HN 评论分数：item API 对评论不给 points，表中无评论分数，只记链接。

## 搜索（WebSearch，仅线索）

1. 查询 `OpenAI Brockman memo "time-discounted revenue" IPO north star metric Bloomberg`：未找到彭博原文，未找到该短语。返回结果中的媒体报道（TNW、Letsdatascience 等）为二手线索，未抓取，未作为事实使用。
2. 查询 `Bloomberg OpenAI Brockman "time-discounted" revenue weekly users IPO memo December 2026`：同上，未找到。

## 未完成与失败

- C2：未找到一手或可读转载。
- C3：原则全文 PDF 未取得（blocked）。
- 无 X 平台内容，无需抓取者信息脱敏。无登录态页面被存档。

## 时间

- 22:28 开工；22:29 批次一抓取；22:30 热度；随后两次 WebSearch；交回时本机时间 22:32（以 `date` 为准）。
