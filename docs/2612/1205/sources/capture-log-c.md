# 1205 期 C 组抓取与热度日志

时间一律北京时间（UTC+8）。机器可读的逐条记录在 `c-fetch-log.jsonl`（`barking fetch` 自动追加）；HN 主帖热度在 `c-heat.json` 与 `c-hn-<id>.json`；HN 搜索热度在 `c2-heat.json`、`c3-heat.json`、`c4-heat.json`。本组未运行截图命令，`c-shots-log.jsonl` 不存在。

清单文件放在 scratchpad（`/private/tmp/claude-501/s/344930055103/scratchpad/c-manifest.tsv`、`c-manifest2.tsv`、`c-manifest3.tsv`），不入库。

## 一、网页存档（`barking fetch docs/2612/1205 c <清单>`）

全部为匿名 GET，本机无 Cookie，未登录。输出在 `sources/c-c-<name>.*`（清单 name 为 `c-…`，前缀 `c-` 再叠加一次，因此文件名为 `c-c-…`；这是 `barking fetch` 的命名结果，未改名）。

第一批（2026-12-06 23:42:43–23:42:48，并发 6，共 13 条）：

| name | URL | 状态 | 结果 | 备注 |
|---|---|---|---|---|
| c-mai-news | `https://microsoft.ai/news/mai-transcribe-2-5/` | 200 | ok | 387,550 字节，501 行文本 |
| c-mai-model | `https://microsoft.ai/models/mai-transcribe-2-5/` | 200 | ok | 571,319 字节，1,081 行文本 |
| c-hatchery | `https://hatchery.build/blog/the-bitter-lesson-for-agent-memory` | 200 | ok | |
| c-freehand | `https://microsoft.github.io/FreeHand/` | 200 | ok | 页面无 `datePublished`，日期取自正文 “December 2026” |
| c-drone | `https://oleksgorpynich.com/blog/claude-drone` | 200 | ok | 图与视频未进文本 |
| c-pipedream-status | `https://status.pipedream.com/incidents/b0z0nrj3gdk9` | 200 | ok | |
| c-perplexity-status | `https://status.perplexity.com/incidents/01M915PACNW98P5015NZ4NTQHE` | 200 | ok | 页面 HTML 内含 ISO 时间戳，用于核时区 |
| c-metr | `https://metr.org/notes/2026-12-05-possible-explanation-for-trend-break-discrepancies/` | 200 | ok | |
| c-clay-update | `https://www.claymath.org/news/millennium-prize-problems-update/` | 200 | ok | |
| c-clay-podcast | `https://www.claymath.org/news/podcast-interview-what-next-for-the-millennium-prizes/` | 200 | ok | |
| c-folha | `https://www1.folha.uol.com.br/internacional/en/scienceandhealth/2026/12/sao-paulo-court-orders-google-to-pay-for-keeping-ai-generated-fake-doctor-channels-on-youtube.shtml` | 200 | **failed** | 解码失败（UTF-8 下有无效字节），未生成 `.txt`。见“失败与补救” |
| c-lavoz | `https://www.lavozdegalicia.es/noticia/sociedad/2026/12/03/condenan-google-brasil-publicar-videos-falsos-medicos-ia-dirigidos-mayores/00031796323505616159924.htm` | 200 | ok | 按 windows-1252 解码 |
| c-sina-police | `https://finance.sina.com.cn/wm/2026-12-06/doc-inkcemsp7635614.shtml` | 200 | ok | |

第二批（2026-12-06 23:43:58–23:44:04，共 3 条）：

| name | URL | 状态 | 结果 |
|---|---|---|---|
| c-qq-clay | `https://news.qq.com/rain/a/20261206A06FU500`（IT之家转载） | 200 | ok |
| c-arxiv-freehand | `https://arxiv.org/abs/2612.02442` | 200 | ok |
| c-clay-rules | `https://www.claymath.org/millennium-problems/rules/` | 200 | ok |

第三批（2026-12-06 23:50:25–23:50:27，共 2 条，针对后续核实）：

| name | URL | 状态 | 结果 | 备注 |
|---|---|---|---|---|
| c-numberphile | `https://www.numberphile.com/videos/what-next-for-the-millennium-prizes` | 200 | ok | 只有简介与列表，未见 Bridson 原话，视频未转写 |
| c-pt-folha-eq | `https://www1.folha.uol.com.br/equilibrioesaude/2026/12/justica-condena-google-a-pagar-r-2-mi-por-manter-no-youtube-canais-de-falsos-medicos-criados-por-ia.shtml` | 200 | ok | Folha 葡文原文；给出 118 地址、94 已删、10 在其他平台、14 在线、108 YouTube 地址的口径 |

汇总：18 条中 17 条 ok，1 条 failed（Folha 英文），0 条 blocked。

### 失败与补救

- **Folha 英文（c-c-folha）**：`barking fetch` 报 “UTF-8 下有无效字节”。页面 `<meta charset="utf-8">`，原始字节中有 6 处无效序列。补救：在 scratchpad 用 `python3 -I` 按 `utf-8` + `errors='replace'` 解码，写出临时 HTML，再用 `barking html2txt` 转为 `c-c-folha-replaced.txt`（275 行，写入时刻约 23:44:10）。文本中替换字符出现在 3 处（第 189、199、209 行），均位于页面底部的“Share this”分享标题与相关文章标题；正文与日期、数字段无替换字符。该 `.txt` 是手工转换产物，不是 `barking fetch` 生成的。
- 没有用 opencli 补取：正文已可得，无需绕过。

## 二、HN 热度

### 主帖热度（`barking heat docs/2612/1205 c --item …`，fetched_bj 2026-12-06T23:44:35）

- 第一次执行误带了两个不在 C 组的 HN id：50772169（B 组博文的 HN 条目）与 50776000（误填，与本期无关）。这两个 id 的 `c-hn-<id>.json` 已生成，`c-heat.json` 的 `items` 列表于 23:45:05 手工删去这两项（JSON 编辑，未动其他字段）。
- 随后用正确 id 重跑时，工具因同名文件已存在而拒绝覆盖（工具行为，非错误）。最终 `c-heat.json` 的 `items` 为 6 个 C 组 id：50780836、50779419、50770612、50778976、50770684、50777949。
- `errors` 为空，0 个请求失败。

### HN 搜索热度（`barking heat docs/2612/1205 <前缀> --hn …`）

| 前缀 | 查询 | 时刻（北京） | 结果 |
|---|---|---|---|
| c2 | “METR perplexity trend break ECI”；“Millennium Prize Problems Riemann Clay”；“Brazil Google fake AI doctors YouTube”；“Chinese public security AI model supervision inspection” | 23:50:28 | METR 0 条、CMI 0 条、C9 0 条；巴西 1 条：50777949，193 分、78 评、12-06 05:20 |
| c3 | “Riemann”；“METR”；“Millennium” | 约 23:50:4x | “Millennium”命中 50769114（Millennium Prize Problems Update，38 分、15 评、12-05 09:15）与 50763706（同一 URL，6 分、0 评、12-05 01:13）；“METR”的 149 条命中为无关主题，未采信 |
| c4 | “perplexity trend break”；“log-perplexity” | 23:50:52 | 0 条 |

Reddit 未采样。

## 三、以下文件为误产生，待主执行方收尾时删除（精确路径）

1. `docs/2612/1205/sources/c-hn-50772169.json`（B 组 HN 条目，误取）
2. `docs/2612/1205/sources/c-hn-50776000.json`（误填的 id，与本期无关）

HN 搜索产生的 `c2-heat.json`、`c3-heat.json`、`c4-heat.json` 保留，作为“未命中”与“命中”的记录，不删。本组没有其他待删文件；scratchpad 中的清单与 `folha-utf8.html`、`folha-replaced.html` 不在仓库内。

## 四、隐私与存档备注

- `c-c-drone.txt` 含博文作者的公开联系邮箱（页面末尾 “message me on X or email”）。该文件是文本存档，会随仓库入库。这属于个人联系方式，本组未改动原文，请主执行方决定入库前是否替换为占位符。
- `c-c-hatchery.txt` 含博文作者的 X 个人主页链接（公开署名），保留。
- `c-c-lavoz.txt` 含报社的读者来信邮箱页面链接（机构公开页），保留。
- 本组未抓取 X 平台页面，没有抓取者的头像、昵称或 handle 需要替换。
- 未触发付费墙或登录页。Folha 页面有 `paywall.folha.uol.com.br` 的登录跳转链接，只是页面链接，未访问。

## 五、时间记录（北京时间，取自日志与文件修改时间）

| 动作 | 时刻 |
|---|---|
| 第一批网页存档 | 23:42:43–23:42:48 |
| 第二批网页存档 | 23:43:58–23:44:04 |
| HN 主帖热度（首次，误带 2 个 id） | 23:44:35 |
| Folha 英文手工解码并写入 `.txt` | 23:44:10 |
| `c-heat.json` 删除误带 id | 23:45:05 |
| 第三批网页存档（Numberphile、PT Folha） | 23:50:25–23:50:27 |
| HN 搜索热度（c2、c3、c4） | 23:50:28–23:50:52 |
| 本组交付 | 约 23:52 |
