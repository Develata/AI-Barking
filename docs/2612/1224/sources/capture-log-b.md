# 1224 期取证抓取记录（B 组：Altman 提议联邦 AI 监管机构与智能上限）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证由主执行方（Qoder / MiniMax 家族）直接完成，未派子代理。
- **工具**：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch|heat|shot`；公开页直接抓取，未登录、未绕过任何质询，未运行会读取本机浏览器 Cookie 的工具。原帖逐字正文取自公开镜像接口 `api.fxtwitter.com`（无需登录、不绕过付费墙）。
- **机器日志**：`b-list.tsv`–`b-list4.tsv`、`b-fetch-log.jsonl`（11 条：6 条 ok、4 条 blocked、1 条 failed）、`b-shots-log.jsonl`、`b-heat.json`。
- **超 1 MB**：本组无超 1 MiB 文件（最大 `b-unite-altman.html` 587,150 B）。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `b-sama-post` | https://x.com/sama/status/2135841878721589325 | 2026-12-26 02:47:44 | 200 | 17,150 | — | blocked：正文仅 1 个非空白字符（脚本壳），未重试 |
| `b-sama-post-xcancel` | https://xcancel.com/sama/status/2135841878721589325 | 2026-12-26 02:47:44 | 451 | 2,117 | — | failed：HTTP 451 |
| `b-techcrunch-altman` | https://techcrunch.com/2026/12/23/sam-altman-proposes-a-new-federal-agency-says-ai-safety-requires-the-attention-of-the-federal-government/ | 2026-12-26 02:47:44 | 200 | 209,385 | 11,034 B / 313 行 | ok；L4，`2:19 PM PST · December 23, 2026`（L144），Amanda Silberling（L148）；L164–L167 内嵌原帖卡片，独立复现前两段逐字正文 |
| `b-unite-altman` | https://www.unite.ai/sam-altman-proposes-federal-ai-agency-with-capability-limits/ | 2026-12-26 02:47:44 | 200 | 587,150 | 18,523 B / 484 行 | ok；L4，Published December 23, 2026（L354）、Updated December 24, 2026（L358），By Sophie Denar |
| `b-aihot-altman-post` | https://aihot.virxact.com/items/xca9yhc4as0bozcvqhc3r7am7 | 2026-12-26 02:47:53 | 200 | 70,303 | 8,404 B / 135 行 | ok；聚合站（L5），仅作线索 |
| `b-aihot-altman-tc` | https://aihot.virxact.com/items/v5ukqry4d6ny3iomrrwxec5cl | 2026-12-26 02:47:56 | 200 | 57,103 | 5,081 B / 101 行 | ok；聚合站（L5），仅作线索 |
| `b-sama-embed` | https://platform.twitter.com/embed/Tweet.html?id=2135841878721589325 | 2026-12-26 02:48:15 | 200 | 429 | — | blocked：正文过短 |
| `b-sama-syndication` | https://cdn.syndication.twimg.com/tweet-result?id=2135841878721589325&token=… | 2026-12-26 02:48:15 | 403 | 22 | — | blocked：HTTP 403；token 值在日志中已记为 `[REDACTED]` |
| `b-sama-fxtwitter` | https://api.fxtwitter.com/sama/status/2135841878721589325 | 2026-12-26 02:50:40 | 200 | 6,885 | — | ok；一手来源，JSON 存档含 `raw_text` 全文 2,792 字符、`is_note_tweet: true`、`created_at: Wed Dec 23 20:56:00 +0000 2026`；互动快照 53,322 赞 / 15,294,973 浏览 / 10,806 回复 |
| `b-musk-grok48-fxtwitter` | https://api.fxtwitter.com/elonmusk/status/2136222634945790377 | 2026-12-26 02:50:40 | 200 | 1,925 | — | ok；C2 用，`created_at: Thu Dec 24 22:08:59 +0000 2026`；互动快照 50,395 赞 / 7,281,342 浏览 |
| `b-ap-altman` | https://apnews.com/article/sam-altman-openai-safety-legislation-3d10f19c663c16ac63dac554bcf4830f | 2026-12-26 02:53:00 | 403 | 5,578 | — | blocked：Cloudflare 质询，未绕过 |

## 二、热度（`barking heat`）

| 查询 | 结果 | 备注 |
|---|---|---|
| HN `Altman agency` | 3 条：19 分 4 评（12-24 05:03）、9 分 4 评（12-24 15:28）、4 分 1 评（12-24 23:50），三条均指向同一原帖 | 抓取时刻 2026-12-26T02:52:52+08:00 |
| HN `Altman federal AI` | 2 条：19 分 4 评（同上）、5 分 0 评（12-25 02:00，AP 稿 `Altman warns AI has reached a turning point, urges stronger federal oversight`） | — |

HN 分数不高，热度主要在原帖互动量（1,529 万浏览）与媒体报道。

## 三、截图（`barking shot`）

原帖页面无法直连（见上表），批注底图改用从 `b-sama-fxtwitter.json` 逐字抽出的本地重排稿。

| 动作 | 名称 | 说明 | 结果 |
|---|---|---|---|
| 派生 | `sources/b-sama-reflow.html` | 由 `/tmp/barking-1224/gen_reflow.py` 从 `b-sama-fxtwitter.json` 生成：作者名与账号、原时间戳、9 段逐字正文、页脚“sama/status/2135841878721589325 · 公开镜像存档本地重排渲染（2026-12-26）”；未改字、未加头像、未加图片 | 3,758 B，非抓取所得 |
| `page` | `sama-reflow` | `file:///Users/develata/gitclone/AI-Barking/docs/2612/1224/sources/b-sama-reflow.html`，headless Chrome 800 CSS px、DPR 2；页面全长 1,371 CSS px，本图覆盖 0–1,200 | ok，图 1600×2400，422 词、10 块 |
| `block` | `b-limits-raw.png` | 块 9 = 原则 3 整段（`place limits on how smart AI can be relative to people` 至 `but other legislative approaches could work`） | ok，1440×360，文字层 `sources/text-layer/b-limits-raw.tsv`（77 词） |
| `block` | `b-slowed-raw.png` | 块 4 = 第 2 段整段（`To be clear, OpenAI's commitment to safety does not depend on …` 至 `confidence in their safety cases.`） | ok，1412×306，文字层 `sources/text-layer/b-slowed-raw.tsv`（59 词） |

`fxtwitter.com` 网页版截图尝试失败（`net::ERR_HTTP_RESPONSE_CODE_FAILURE`），故改用本地重排稿；卡片 `source` 须注明“公开镜像存档本地重排渲染（2026-12-26）”。

## 四、派生文件

- `sources/text-layer/b-limits-raw.tsv`、`sources/text-layer/b-slowed-raw.tsv`：随 `block` 写出的文字层，绑定像素。
- `b-sama-fxtwitter.txt`、`b-musk-grok48-fxtwitter.txt`：由 `/tmp/barking-1224/json2txt.py` 从同名 `.json` 存档逐字导出（作者、账号、`created_at`、互动快照、`tweet.text` 全文），未改字；导出目的是让 `barking digest` 与全文检索能覆盖一手正文。
- `b-digest.md`：`barking fetch … --digest` 生成的全文索引，导出上述两份文本后刷新为 6 份文本。

## 五、失败与未完成

- `x.com`、`xcancel.com`、`platform.twitter.com/embed`、`cdn.syndication.twimg.com` 四条路径全部失败，blocked/failed 存档保留未删。
- AP 稿 Cloudflare 403，未绕过。
- 未做的核查：原帖是否附图或视频（接口 `media` 字段为空）；未查 OpenAI 官网是否同步发布这五项原则的正式页面；未核实扫描所写“白宫同日备忘录”“Tim Sweeney 与黄仁勋已公开质疑”，这两项不进正文。
