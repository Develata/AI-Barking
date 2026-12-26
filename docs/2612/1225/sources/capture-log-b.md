# 1225 期取证抓取记录（B 组：Claude 擅自删除科研数据与 METR 驻场评估报告）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证由主执行方（Qoder / MiniMax 家族）直接完成，未派子代理。
- **工具**：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch|heat|shot|digest`。公开页直接抓取；社交原帖经公开镜像接口 `api.fxtwitter.com` 取得；未登录、未用 Cookie、未绕过任何质询或付费墙，未运行会读取本机浏览器 Cookie 的工具。
- **机器日志**：`b-list.tsv`–`b-list6.tsv`、`b-fetch-log.jsonl`（20 条：18 条 HTTP 200 result ok、2 条 failed）、`b-shots-log.jsonl`、`b-heat.json`、`b-digest.md`。
- **超 1 MB**：超 1 MiB 的原件 5 个——`b-metr-alignment.html` 1,080,806 B、`b-tomsguide-overcaution.html` 1,985,193 B、`b-metr-alignment-pdf.pdf` 41,308,286 B、`b-metr-control-pdf.pdf` 7,775,249 B、`b-anthropic-dec2026-alignment-risk-update.pdf` 5,637,997 B。**单个纯文本（.txt）无一超 1 MB**，最大为 `b-metr-alignment-pdf.txt` 865,576 B。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | 原件字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `b-metr-home` | https://metr.org/ | 2026-12-27 02:33:59 | 200 | html 99,155 | 9,898 B / 413 行 | ok；首页，用于确认 2026-12-22 两份报告的入口 |
| `b-metr-control` | https://metr.org/blog/2026-12-22-anthropic-control-assessment/ | 02:34:08 | 200 | html 443,793 | 290,366 B / 2,322 行 | ok；**一手来源（L3）**，本组 91 条案例与监控测试数字全部依据此页；署期 `December 22, 2026`（L91） |
| `b-metr-alignment` | https://metr.org/blog/2026-12-22-anthropic-alignment-assessment/ | 02:34:10 | 200 | html 1,080,806 | 768,913 B / 6,047 行 | ok；**一手来源（L3）**；原件超 1 MiB；署期 `December 22, 2026`（L95） |
| `b-metr-control-pdf` | https://metr.org/anthropic-control-assessment-dec-2026.pdf | 02:36:02 | 200 | pdf 7,775,249 | 325,752 B / 5,564 行 | ok；`pdftotext -enc UTF-8 -layout`；两张批注底图取自此 PDF 第 7、8 页 |
| `b-metr-alignment-pdf` | https://metr.org/anthropic-alignment-assessment-dec-2026.pdf | 02:36:14 | — | — | — | **failed**：`未取得响应：读取响应失败：解码失败`（gzip 解压失败，连接被断开） |
| `b-metr-alignment-pdf`（重试） | 同上 | 02:38:46 | — | — | — | **failed**：同上原因；仅写出 `.headers` |
| `b-willison-sholto` | https://simonwillison.net/2026/Dec/26/sholto-douglas/ | 02:45:22 | 200 | html 14,491 | 2,587 B / 107 行 | ok；二手转述（L5）；该文把 Opus 5.6 版本归到 Fang Wu 的抱怨上，与原帖不符 |
| `b-douglas-fx` | https://api.fxtwitter.com/_sholtodouglas/status/2136543791209455758 | 02:45:22 | 200 | json 7,545 | —（json） | ok；**Douglas 回应原帖全文**，公开镜像，未登录 |
| `b-fangwu-fx` | https://api.fxtwitter.com/wufang40615703/status/2136311263143874671 | 02:45:22 | 200 | json 2,931 | —（json） | ok；**Fang Wu 原帖全文**，公开镜像，未登录 |
| `b-hn-51046440` | https://news.ycombinator.com/item?id=51046440 | 02:45:23 | 200 | html 718,042 | 277,109 B / 3,792 行 | ok；Fang Wu 帖的 HN 讨论页；`final_url` 被重定向到 `…/item`（丢 id）但内容正确；1481 分 475 评，提交人 pr337h4m，`age" title="2026-12-25T05:34:38"` |
| `b-douglas-fx3` | https://api.fxtwitter.com/_sholtodouglas/status/2136549263136203113 | 02:45:23 | 200 | json 1,594 | —（json） | ok；Douglas 12-25 19:46 UTC 跟帖（`@krishnanrohit Indeed - luckily we can smoothly measure and study it, just takes time.`） |
| `b-douglas-fx2` | https://api.fxtwitter.com/_sholtodouglas/status/2136546650458079499 | 02:45:23 | 200 | json 3,947 | —（json） | ok；Douglas 12-25 19:36 UTC 跟帖（`Notably, this also occurs with other models …`） |
| `b-nfusi-fx` | https://api.fxtwitter.com/nfusi/status/2136493754932400520 | 02:45:24 | 200 | json 4,723 | —（json） | ok；Nicolò Fusi 旁证帖（L2），仅作旁证不作正文依据 |
| `b-sina-fangwu` | https://finance.sina.cn/2026-12-27/detail-inkfnvpx6257829.d.html | 02:47:05 | 200 | html 34,374 | 2,990 B / 65 行 | ok；中文媒体（L4/L5），仅用于核对媒体口径与勘误 |
| `b-techweb-fangwu` | https://m.techweb.com.cn/article/2026-12-26/2981625.shtml | 02:47:05 | 200 | html 48,799 | 14,135 B / 356 行 | ok；中文媒体（L5），仅作线索 |
| `b-runtimewire-douglas` | https://runtimewire.com/article/anthropic-s-sholto-douglas-says-opus-didn-t-deliberately-drop-protein-data-a | 02:47:05 | 200 | html 43,380 | 1,484 B / 20 行 | ok；英文媒体（L5），仅作线索 |
| `b-decoder-opus56` | https://the-decoder.com/claude-opus-5-6-takes-rule-following-too-far-and-silently-deletes-research-data/ | 02:47:07 | 200 | html 169,959 | 13,430 B / 338 行 | ok；英文媒体（L4）；该文把 91 条样本事件归于 Anthropic 口径，与原文不符 |
| `b-ithome-douglas` | https://www.ithome.com/html/it/1047797.htm | 02:47:08 | 200 | html 25,122 | 5,911 B / 148 行 | ok；中文媒体（L4）；`final_url` 为 `https://www.ithome.com/1/047/797.htm` |
| `b-tomsguide-overcaution` | https://www.tomsguide.com/ai/claude/is-anthropics-newest-ai-too-safe-for-its-own-good-users-and-staffers-say-overcaution-is-hurting-productivity | 02:47:08 | 200 | html 1,985,193 | 51,266 B / 2,043 行 | ok；英文媒体（L4），原件超 1 MiB；仅作线索 |
| `b-anthropic-dec2026-alignment-risk-update` | https://www.anthropic.com/dec-2026-alignment-risk-update | 02:52:18 | 200 | pdf 5,637,997 | 176,478 B / 2,790 行 | ok；**Anthropic 官方文件（L1）**，`final_url` 为 `https://assets.claude.com/b0793686bb10675172ff26efda8398df080efc98.pdf`；署期 `December 10, 2026`，`Changelog December 21, 2026`；备注 `响应为 PDF，按 180 秒限时重新请求`；全文检索 `91`、`Proteo`、`protein` 均无命中 |

清单文件：`b-list.tsv`（1 条）、`b-list2.tsv`（2 条）、`b-list3.tsv`（2 条）、`b-list4.tsv`（7 条）、`b-list5.tsv`（6 条）、`b-list6.tsv`（1 条）。`b-list4.tsv` 中的 fxtwitter 条目在 02:45:22–02:45:24 一次抓完。

## 二、热度（`barking heat`）

| 查询 | 结果 | 备注 |
|---|---|---|
| HN `METR Anthropic assessment` | 6 条。最高 `Independent Assessment of Anthropic’s Agent Control and Monitoring Systems`（51019266，232 分 207 评，2026-12-23T14:40:37+08:00）；`Independent Assessment of Plausible Worst-Case Misalignment in Anthropic Models`（51028616，28 分 1 评，12-24 04:41）；另有 51011830（13 分 0 评）、51014537（5 分 0 评）、51019713（5 分 0 评）同题重复提交，以及 `Redwood Research CEO's Take on METR's Anthropic Assessment`（51024669，4 分 0 评，12-23 23:48） | 控制报告的热度明显高于对齐报告 |
| HN `Anthropic employee Opus 5.6 paranoia` | 1 条：`Anthropic employee confirms Opus 5.6's paranoia about rules and guardrails`（51053188，**444 分 283 评**，2026-12-26T03:58:31+08:00，链接指向 Douglas 原帖） | 扫描单记的“376 分”已过时 |
| HN `Claude Opus silently removed protein sequences` | 空数组 | 检索词未命中；Fang Wu 帖的 HN 讨论页 51046440 改用按 id 直接抓取存档，见上表 |
| Reddit | 未请求 | 本组未跑 Reddit 检索 |

`b-heat.json` 抓取时刻 `2026-12-27T02:46:24+08:00`，`errors` 为空。互动数一律标注抓取快照时刻（2026-12-27 02:45 北京），不写成当前值：Fang Wu 帖 views=4,384,115 / likes=48,110 / replies=1,414 / bookmarks=8,140；Douglas 帖 views=893,555 / likes=3,258 / replies=470 / bookmarks=1,374；Douglas 两条跟帖 views=29,982 与 13,972；Fusi 帖 views=34,527。

## 三、截图（`barking shot`）

| 动作 | 名称 | 说明 | 结果 |
|---|---|---|---|
| `page` | `batch-58858-1` | `https://metr.org/blog/2026-12-22-anthropic-control-assessment/`，headless Chrome 700 CSS px、DPR 2，覆盖 0–6,000 CSS px | **弃用**：页面全长 164,959 CSS px，视口内 1552 词、49 块，目标段无命中 |
| `pdf` | `metr-control-p7` | `docs/2612/1225/sources/b-metr-control-pdf.pdf` 第 7 页，`--dpi 144`（`pdftoppm -r 144` + `pdftotext -bbox-layout`） | ok，中间图 1224×1584，40 行 |
| `lines` | `metr-control-p7` | 读 sidecar 列 y0/y1/文本 | ok，40 行 |
| `pdf` | `metr-control-p8` | 同 PDF 第 8 页，`--dpi 144` | ok，中间图 1224×1584，30 行 |
| `lines` | `metr-control-p8` | 读 sidecar | ok，30 行 |
| `crop` | `b-metr-91-raw.png`（已作废） | 文本锚点 `Earlier this year, agents removed 91 examples…` 与 `pretraining, supervised learning, or post-training data…`，box [0,1035,1224,1288] | 1224×253；带上上一行残字与宽边距，**已删除重做** |
| `cropbox` | `b-metr-91-raw.png`（已作废） | 像素框 [165,1050,1095,1285] | 仍含上一行末尾，**已删除重做** |
| `cropbox` | `images/b-metr-91-raw.png` | 像素框 [165,1054,1095,1285]（按文字层实测：正文 x0 最小 180、x1 最大 1079；上一行止于 y=1052，本条起于 y=1055） | **ok，930×231**，文字层 `sources/text-layer/b-metr-91-raw.tsv`（88 词） |
| `cropbox` | `images/b-metr-nocircumvent-raw.png` | 像素框 [165,150,1095,230]，第 8 页 `researchers’ wishes.¹³ As far as we can tell, none of these incidents involved agents actively trying to circumvent monitoring.` | **ok，930×80**，文字层 `sources/text-layer/b-metr-nocircumvent-raw.tsv`（20 词） |
| `page` | `douglas-reflow` | `file:///Users/develata/gitclone/AI-Barking/docs/2612/1225/sources/b-douglas-reflow.html`，headless Chrome 700 CSS px、DPR 2 | ok，图 1400×2800，318 词、11 块 |
| `blocks` | `douglas-reflow` | 列出块目录 | ok，11 块 |
| `block` | `images/b-douglas-raw.png` | 块 1–4（作者头 + 三段正文） | **ok，1319×1094**，文字层 `sources/text-layer/b-douglas-raw.tsv`（181 词） |
| `page` | `fangwu-reflow` | `file:///…/docs/2612/1225/sources/b-fangwu-reflow.html`，headless Chrome 700 CSS px、DPR 2 | ok，图 1400×2400，143 词、7 块 |
| `blocks` | `fangwu-reflow` | 列出块目录 | ok，7 块 |
| `block` | `images/b-fangwu-raw.png` | 块 1–6（全文） | **ok，1317×1044**，文字层 `sources/text-layer/b-fangwu-raw.tsv`（111 词） |

- **METR 两张底图**均取自已存档的 PDF 原件（`b-metr-control-pdf.pdf`），未重排、未改字、未拼接；页面为浅色底。
- **社交两张底图**用本地重排页渲染，**不是原平台页面**：重排页只保留作者显示名、账号 handle、`created_at`、逐字段落、引用块与页脚，**不含头像、昵称装饰与任何抓取者身份参数**，页脚写明“公开镜像存档（api.fxtwitter.com）本地重排渲染（2026-12-27）· 未改字、未加头像与附图”。卡片 `source` 须注明“公开镜像存档本地重排渲染（2026-12-27）”。
- 中间图位于 `$TMPDIR/barking-shot/26121225-b/`（`metr-control-p7.png`、`metr-control-p8.png`、`douglas-reflow.png`、`fangwu-reflow.png`），属工具缓存，未入库。
- 视觉复核：四张底图拼成联系表 `/tmp/barking-1225/sheet-b.png`（1000×2143）逐张看过，文字完整、无截断、无上一行残字。

## 四、派生文件

- `sources/text-layer/b-metr-91-raw.tsv`、`b-metr-nocircumvent-raw.tsv`、`b-douglas-raw.tsv`、`b-fangwu-raw.tsv`：随 `cropbox` / `block` 写出的文字层，绑定像素。
- `b-douglas-fx.txt`、`b-douglas-fx2.txt`、`b-douglas-fx3.txt`、`b-fangwu-fx.txt`、`b-nfusi-fx.txt`：由 `/tmp/barking-1225/json2txt.py` 从 fxtwitter JSON 导出，逐字取 `tweet.text`（含作者、URL、`created_at`、`created_timestamp`、`lang`、互动快照、引用帖与附图 URL），未改字。**这些 .txt 不是 `barking fetch` 产物**，`barking fetch` 对 JSON 只写 `.json` 与 `.headers`。
- `b-douglas-reflow.html`（2,966 B）、`b-fangwu-reflow.html`（1,868 B）：由 `/tmp/barking-1225/gen_reflow.py` 从同一 JSON 生成的本体重排页（700px 最大宽），供截图用。
- `b-metr-alignment-pdf.pdf`（41,308,286 B，358 页）与 `b-metr-alignment-pdf.txt`（865,576 B，15,043 行）：**非 `barking fetch` 产物**。两次 fetch 失败后改用 `curl -C -` 断点续传（响应头 `content-length: 41308286`、`accept-ranges: bytes`）取回原件到 `/tmp/b-curl/`，复制入库后手工 `pdftotext -enc UTF-8 -layout` 生成文本。
- `b-douglas-pic1.jpg`（178,411 B，1410×1058）、`b-douglas-pic2.jpg`（244,749 B，1826×1502）：Douglas 原帖自带的两张附图，从 `pbs.twimg.com` 下载后入库。pic 1 是 METR 控制报告第 7 页执行摘要的 91 样本 bullet，已与本地 PDF 存档逐字比对一致；pic 2 是 METR 对齐报告的 `Anthropic staff increasingly call agent ensembles “paranoid”` 图（CC-BY，metr.org）。
- `b-digest.md`：`barking digest docs/2612/1225 b "METR;Anthropic" "91;861;781;Proteo-R2" --brief` 生成，19 份文本、2 组关键词、累计命中 2,562 行，13,113 B / 151 行。

## 五、失败与未完成

- `barking fetch` 抓 METR 对齐报告 PDF 两次失败（`未取得响应：读取响应失败：解码失败`），最终用 `curl -C -` 断点续传取回；已在上文与 `b-fetch-log.jsonl` 如实记录。
- `barking shot batch` 对 METR 控制报告网页取不到目标段（页面 164,959 CSS px，0–6,000 视口无命中），改用 PDF 原件裁切。
- `barking heat` 的 HN 检索 `Claude Opus silently removed protein sequences` 返回空数组；Fang Wu 帖的 HN 讨论页改用按 id 直接抓取。
- Douglas 12-25 19:36 UTC 帖中引用的 `januarycomputer` 帖（`https://x.com/januarycomputer/status/2136542114775457826`）未取得，仅记录链接。
- 未做的核查：91 条样本事件中被涂黑的时间线、两个内部模型的代号（报告只写 `two internal models`）；`b-metr-alignment-pdf.txt`（15,043 行）内与“智能体静默改数据”相关的其他案例未逐条排查。

## 六、待清理的临时文件（均在仓库外）

- `/tmp/barking-1225/`：`json2txt.py`、`gen_reflow.py`、`shots.toml`、`sheet-b.png`（联系表，1000×2143）
- `/tmp/b-curl/metr-alignment.pdf`
- `/tmp/b-media/douglas-pic1.jpg`、`douglas-pic2.jpg`（已复制入库为 `sources/b-douglas-pic1.jpg`、`b-douglas-pic2.jpg`）
- `/tmp/b-list3b.tsv`
- `$TMPDIR/barking-shot/26121225-b/`（工具缓存的中间图）
