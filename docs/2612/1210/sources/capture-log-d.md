# 1210 期 D 组抓取与操作日志

工具：`barking fetch`（批量存档，限时 60 秒/PDF 180 秒）、`opencli browser`（无头/后台 Chrome，取 JS 渲染页正文）、`barking heat`（HN/Reddit 热度）、`curl`（HN Firebase API 补条目时刻）。D 组不截图，未调用 `barking shot`。

所有时间均为北京时间（UTC+8）。

## 一、barking fetch

| 时间 | 条目 | URL | 结果 |
|---|---|---|---|
| 2026-12-12 01:32 | d1-zyphra | https://www.zyphra.com/our-work/zaya1.5-8b-diffusion | ok，84,900 B / 261 行 |
| 2026-12-12 01:32 | d2-verge | https://www.theverge.com/ai-artificial-intelligence/1054318/chamberlain-myq-tos-jan-6-dec-10-revisions-opt-in-ai-training-intellectual-property | ok，403,647 B / 588 行 |
| 2026-12-12 01:32 | d3-arxiv-abs | https://arxiv.org/abs/2612.11280 | ok，41,069 B / 235 行 |
| 2026-12-12 01:32 | d3-arxiv-pdf | https://arxiv.org/pdf/2612.11280 | ok（PDF），6,312,198 B / 3,627 行；pdftotext 版存 d-d3-arxiv-pdf.txt |
| 2026-12-12 01:32 | d4-kimi | https://www.kimi.com/academy/kimi-work-office-plugin-update | ok，292,349 B / 278 行 |
| 2026-12-12 01:32 | d5-minimax-company | https://platform.minimax.cn/activity/MIM_Companies_Institutions | blocked（正文过短 14 字符，JS 渲染），改 opencli |
| 2026-12-12 01:32 | d5-minimax-individual | https://platform.minimax.cn/activity/MIM_Individual | blocked（同上），改 opencli |
| 2026-12-12 01:32 | d6-house-chair | https://intelligence.house.gov/2026/12/10/chairman-crawford-statement-on-jensen-huang-testimony-before-house-intel-committee | ok，63,897 B / 140 行 |
| 2026-12-12 01:32 | d6-hindustan | https://www.hindustantimes.com/world-news/us-news/jensen-huang-hearing-read-nvidia-ceo-s-prepared-statement-before-us-house-intelligence-committee-101796936356720.html | ok，539,978 B / 935 行（含证词全文） |
| 2026-12-12 01:32 | d7-time | https://time.com/article/2026/12/10/person-of-the-year-2026-dario-amodei/ | ok，842,962 B / 504 行 |
| 2026-12-12 01:32 | d8-ir-institutional | https://jobs.ashbyhq.com/openai/090d599d-20cc-4bf8-a3a7-aa3841f6d2e4 | blocked（正文过短 24 字符，Ashby 为 JS 渲染），改 opencli |
| 2026-12-12 01:32 | d8-ir-retail | https://jobs.ashbyhq.com/openai/da6cbe58-b388-4ea4-98e7-649b757fb5cd | blocked（正文过短 31 字符），改 opencli |
| 2026-12-12 01:33 | d2-myq-tos | https://www.myq.com/terms-of-use-2027 | ok，210,520 B / 538 行（条款全文） |
| 2026-12-12 01:33 | d6-ithome | https://www.ithome.com/1/040/421.htm | ok，25,805 B / 146 行 |
| 2026-12-12 01:33 | d6-huxiu | https://www.huxiu.com/article/4912775.html | ok，121,893 B / 200 行 |
| 2026-12-12 01:33 | d6-verge-huang | https://www.theverge.com/tech/1054033/jensen-huang-nvidia-house-intelligence-hearing | ok，429,803 B / 617 行 |
| 2026-12-12 01:33 | d6-tx-first | https://news.qq.com/rain/a/20261211A07VPE00 | ok，271,735 B / 31 行 |
| 2026-12-12 01:33 | d3-github | https://github.com/SakanaAI/AutoSim | ok，312,142 B / 572 行 |
| 2026-12-12 01:33 | d5-minimax-io | https://www.minimax.io/news | ok，81,003 B / 108 行（仅新闻索引，无 MIM 条目） |
| 2026-12-12 01:36 | d6-anyscale | https://www.anyscale.com/blog/building-a-multi-cloud-full-stack-ai-platform | ok，103,607 B / 135 行 |
| 2026-12-12 01:36 | d6-nscale-news | https://nscale.com/news | failed，HTTP 404（无 Nscale 官网新闻页，未再重试） |

明细见 `sources/d-fetch-log.jsonl`。

## 二、opencli（JS 渲染页）

| 时间 | 目标 | 命令要点 | 结果 |
|---|---|---|---|
| 2026-12-12 01:34 | OpenAI 机构 IR 岗 | `opencli browser --session dbrowser8 open <url> --window background` → `eval "document.title+'\n'+document.body.innerText"` | 成功，正文存 `sources/d-d8-ir-institutional.txt` |
| 2026-12-12 01:35 | OpenAI 零售 IR 岗 | 同上（另一 session 复用） | 成功，正文存 `sources/d-d8-ir-retail.txt`（首次保存用 unicode_escape 导致中文破码，已用 `json.loads` 重存覆盖） |
| 2026-12-12 01:35 | MiniMax MIM 企业/机构申请页 | `opencli browser --session dminimax open …` → `eval` | 成功，正文存 `sources/d5-minimax-apply-company.txt`（3,188 B） |
| 2026-12-12 01:35 | MiniMax MIM 个人申请页 | 同上 | 成功，正文存 `sources/d5-minimax-apply-individual.txt`（3,195 B） |

## 三、热度

- 2026-12-12 01:36 运行 `barking heat docs/2612/1210 d --since 1765000000 --hn … --reddit …`，写入 `sources/d-heat.json`。
- HN 命中：ZAYA1.5（167 分/20 评）、AutoSim（2/0）、Chamberlain 推文（2/0）、Nscale 停工（17/6）、TIME（25/15）、Kimi Work 产品页（678/279，非本次更新）。
- 补时刻：`curl https://hacker-news.firebaseio.com/v0/item/<id>.json`（6 次，单次 20 秒超时），取 50843159 / 50851198 / 50811151 / 50837761 / 50840526 / 48981703。
- **失败**：Reddit 4 组查询（Zyphra、AutoSim、myQ、MiniMax）全部被重定向到 `old.reddit.com/login`，返回 HTML 而非 JSON，未取到任何分数。未改用其他入口。

## 四、其他失败与放弃

- 2026-12-12 01:35 `opencli weixin search "MiniMax 内部模型 MIM 小范围内测"` → `COMMAND_EXEC`：搜狗微信未返回文章卡片。官方公众号原文（稀宇科技，2026-12-10 23:52）因此**未存档**，D5 改用官方申请页 + 媒体转述。
- Nscale 官网（nscale.com/news）404，停工声明只能经路透/财联社转述；Anyscale 侧取消收购有官方博客可存档。
- 未使用 WebFetch 抓 theverge/businessinsider/arstechnica（按既定坑位说明）；Business Insider 原文只作线索，未存档（D8 以招聘页为一手）。
- 未打开 The Information 付费墙（D6 只作线索，未绕过）。

## 五、假设

1. D5 官方公众号原文无法存档时，以 `platform.minimax.cn` 两个申请页作为 L1 一手，媒体转述只作口径补充，并在 evidence 表注明。
2. D6 证词全文取自媒体逐字刊出的文本，委员会未发布记录，故按"一手文件、经 L4 载体传播"记，级别标 L4 并写明载体。
3. D4 页面日期自相矛盾，按"官方未给时刻"处理，两个日期并列写入条件列。
4. 未对 Zyphra / AutoSim 的评测做第三方复现检索以外的验证（时间所限），"无第三方复现"仅表示本次未找到。
