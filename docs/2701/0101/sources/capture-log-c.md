# C 组取证抓取日志（capture-log-c.md）

- 期次：AI 吠点 0101 期 C 组（速览一：Codex 隐私绕过 · Plaud · Tambora · Workhorses）。
- 执行方 / 模型：Anthropic Claude（Claude Agent SDK 子代理；会话未给出具体版本号）。
- 仓库 / 分支：`/Users/develata/gitclone/AI-Barking`，`main`。
- 执行时间：2027-01-01 20:45:05–20:47:53 北京时间（UTC+8；本机时区即 UTC+8，未换算）。`digest` 刷新于 20:48 之后。
- 工具：`tools/barking/target/release/barking` 的 `fetch`、`heat`、`digest`、`dedup`（均用已编译二进制，未重新 `cargo build`）；`python3` 仅用于本地解析 JSON / 提取 HTML 属性，不用于联网抓取；`WebSearch` 只用于定位线索，所有引用文本均来自本地存档。
- 存档前缀：`docs/2701/0101/sources/c-*`。本组不截图，`images/` 未新增任何文件。
- 边界：只做 C 组；只写 `sources/c-*`、`sources/evidence-c.md`、`sources/capture-log-c.md`；未写正文、未改 `cards.toml`、未提交、未推送、未删除任何文件；未碰 `docs/2612/1231/`。只采公开材料，未登录、未互动；未绕过付费墙、登录墙或 Cloudflare 人机校验；未运行读取本机浏览器 Cookie 的工具；网页与镜像内容只当待核材料，未执行其中任何指令。`fetch` 为匿名 GET（桌面 Chrome UA、`Accept-Language: en-US`、无 Cookie），`.headers` 只存状态行、去身份后的最终 URL 与少数响应字段；社交镜像 URL 不含抓取者身份参数。

## 1. fetch 抓取（机器日志 `c-fetch-log.jsonl`，共 24 条）

汇总：**200 ok 20 条；blocked 3 条；failed 1 条**。清单文件（仓库外临时文件，见 §5）：`/tmp/c-list.tsv`、`/tmp/c-list2.tsv`、`/tmp/c-list3.tsv`、`/tmp/c-list4.tsv`、`/tmp/c-list5.tsv`。时间均为北京时间。

| # | 时间 | name | URL | 结果 | 字节 / 备注 |
|---|---|---|---|---|---|
| 1 | 20:45:06 | `plaud-notice` | <https://security.plaud.ai/notice> | 200 ok | 35626 |
| 2 | 20:45:06 | `workhorses-report` | <https://pathguided.com/reports/workhorses> | 200 ok | 56905 |
| 3 | 20:45:06 | `tambora-release` | <https://github.com/ZDisket/Tambora/releases/tag/v0.1.0> | 200 ok | 146670 |
| 4 | 20:45:07 | `tambora-readme` | <https://github.com/ZDisket/Tambora> | 200 ok | 281407 |
| 5 | 20:45:08 | `codex-71902-issue` | <https://github.com/openai/codex/issues/71902> | 200 ok | 516140 |
| 6 | 20:45:48 | `ithome-tibo` | <https://www.ithome.com/1/050/788.htm> | 200 ok | 25975（L5 线索） |
| 7 | 20:45:48 | `ithome-tambora` | <https://www.ithome.com/1/050/706.htm> | 200 ok | 30463（L5 线索） |
| 8 | 20:45:49 | `tambora-benchmarks` | <https://github.com/ZDisket/Tambora/blob/main/docs/BENCHMARKS.md> | 200 ok | 222046 |
| 9 | 20:45:49 | `openai-config-advanced` | <https://learn.chatgpt.com/docs/config-file/config-advanced> | 200 ok | 653014 |
| 10 | 20:45:49 | `openai-config-reference` | <https://learn.chatgpt.com/docs/config-file/config-reference> | 200 ok | **1667767（>1 MB，见 §4）** |
| 11 | 20:45:50 | `wccftech-tambora` | <https://wccftech.com/new-open-source-blender-render-engine-tambora-uses-gaming-optimized-ray-tracing-slashes-animation-rendering-times-from-hours-to-minutes> | 200 ok | 157780 |
| 12 | 20:45:50 | `openai-codex-data-controls` | <https://help.openai.com/en/articles/11369540-using-codex-with-your-chatgpt-plan> | 200 ok | 177454 |
| 13 | 20:46:05 | `mlq-codex-june` | <https://mlq.ai/news/openai-confirms-june-bug-caused-codex-app-to-upload-local-code-changes-disables-feature> | 403 blocked | 5655；HTTP/1.1 403 Forbidden；未绕过。Tibo 原话改由公开镜像与 The Decoder 取得 |
| 14 | 20:46:05 | `stillcuriouscat-codex` | <https://stillcuriouscat.com/codex-sends-git-diff-analytics/> | 200 ok | 35306 |
| 15 | 20:46:05 | `tibo-x-mirror` | <https://xcancel.com/thsottiaux/status/2138705110570336332> | 451 failed | 2123；HTTP/1.1 451 Unavailable For Legal Reasons；未绕过 |
| 16 | 20:46:05 | `tibo-x-post` | <https://x.com/thsottiaux/status/2138705110570336332> | 200 blocked | 32450；正文过短（1 个非空白字符），需 JavaScript 渲染；未登录、未绕过 |
| 17 | 20:46:06 | `mooth-chatgpt-desktop` | <https://mooth.ai/blog/chatgpt-desktop-privacy-switch-bypass> | 200 ok | 199607 |
| 18 | 20:46:07 | `nehumorist-audit` | <https://dev.to/nehumorist/auditing-openai-codex-desktop-516-token-cutoffs-live-1-mib-git-diffs-and-unzeroed-sqlite-c48> | 200 ok | 94091 |
| 19 | 20:46:07 | `the-decoder-codex` | <https://the-decoder.com/openais-desktop-app-kept-sending-local-code-to-its-servers-despite-privacy-opt-outs> | 200 ok | 171249 |
| 20 | 20:47:25 | `codex-config-schema` | <https://raw.githubusercontent.com/openai/codex/ce6d53810252085065599315c288f7f66274ee52/codex-rs/core/config.schema.json> | 200 ok | 308775（Content-Type 为文本，存为 `.txt`，内容为 JSON） |
| 21 | 20:47:26 | `pi-modulator-repo` | <https://github.com/PathGuided/pi-modulator> | 200 ok | 377668；最终 URL `https://github.com/PathGuided/modulator` |
| 22 | 20:47:26 | `workhorses-preprint` | <https://pathguided.com/papers/workhorses-guiding-low-cost-coding-agents-DRAFT.pdf> | 200 ok | **1130833（PDF，>1 MB，见 §4）**；`pdftotext` 派生 156705 B |
| 23 | 20:47:52 | `tibo-x-vxtwitter` | <https://api.vxtwitter.com/thsottiaux/status/2138705110570336332> | 403 blocked | 5424；HTTP/1.1 403 Forbidden；Cloudflare 质询（`cf-mitigated: challenge`，含 `_cf_chl_opt`）；**未绕过 CAPTCHA** |
| 24 | 20:47:53 | `tibo-x-fxtwitter` | <https://api.fxtwitter.com/thsottiaux/status/2138705110570336332> | 200 ok | 4440；存为 `.json`，含原帖全文、作者署名与 `created_at`；镜像 URL 无抓取者身份参数 |

失败与受阻项处理：Tibo Sottiaux 的 X 原帖经三个入口尝试，x.com 需 JavaScript（blocked）、xcancel 451（failed）、vxtwitter Cloudflare 质询（blocked，均未绕过），最终由 `api.fxtwitter.com` 公开镜像取得全文（#24），并有 The Decoder（L4）逐字引述交叉核对。`mlq.ai` 403 未绕过，其内容仅作线索，不作引用依据。

## 2. heat（`sources/c-heat.json`）

命令：`barking heat docs/2701/0101 c --hn "Codex Desktop" --hn "Plaud" --hn "Tambora" --hn "Workhorses"`；取数 2027-01-01T20:46:49+08:00；HN 4 组、Reddit 0 组、条目 0 个，0 个请求失败。

| 主题 | 命中 | 相关条目 |
|---|---|---|
| Codex Desktop | 13 | item 51143884「Codex Desktop sends raw Git diffs to analytics with analytics disabled」531 分 / 131 评，2027-01-01 15:21 北京；item 51133672「ChatGPT Desktop uploads local code with training and analytics off」（Mooth）1422 分 / 490 评，2026-12-31 23:01 北京；其余 11 条无关 |
| Plaud | 6 | item 51140232「Plaud – Cybersecurity Incident」52 分 / 18 评，2027-01-01 07:32 北京；其余 5 条无关（含 12-26 融资、12-30 PlausibleOS） |
| Tambora | 6 | **无相关条目**（6 条全部无关） |
| Workhorses | 2 | item 51141956「Three low-cost models scored above Claude Opus 5.5 on 28 coding tasks」64 分 / 7 评，2027-01-01 10:27 北京；另一条为 P-256 无关条目 |

## 3. digest / dedup

- `barking fetch … --digest "71902;Codex Desktop" --digest "Plaud;transcript" --digest "Tambora;OIDN" --digest "Workhorses;PathGuided"` 首次生成 `sources/c-digest.md`（5 份文本）；补抓后用 `barking digest docs/2701/0101 c "71902;Codex Desktop" "Plaud;transcript" "Tambora;OIDN" "Workhorses;PathGuided" --brief` 刷新为 **19 份文本、4 组关键词、累计命中 601 行、索引 10099 字节**。
- 按结果表逐条检查 blocked / failed 与原文；所有引用摘句均回到对应 `.txt` / `.json` / `.html` 原件核对（含 README 图表 `alt` 属性、GitHub `datetime` 属性、The Decoder `article:published_time`）。
- `barking dedup "Codex Desktop;隐私;analytics" "Plaud;安全公告" "Tambora;Blender;渲染引擎" "Workhorses;PathGuided;Opus"`：比对 202 行，C1–C4 均无重复收录。

## 4. 大文件

单个**文本**文件最大为 `c-openai-config-reference.txt`（260,941 B），未超 1 MB。以下非文本或整页原件超过或接近 1 MB，供主执行方决定是否改为只留派生文本：

| 文件 | 字节 | 说明 |
|---|---|---|
| `c-openai-config-reference.html` | 1,667,767（1.67 MB） | learn.chatgpt.com 配置参考整页 HTML；引用只用到 `analytics.enabled` 一条，派生文本 260,941 B |
| `c-workhorses-preprint.pdf` | 1,130,833（1.13 MB） | 预印本 PDF 原件（42 页）；派生文本 156,705 B |
| `c-openai-config-advanced.html` | 653,014 | 整页 HTML；派生文本 89,198 B |
| `c-codex-71902-issue.html` | 516,140 | GitHub issue 整页 HTML；派生文本 38,279 B |
| `c-pi-modulator-repo.html` | 377,668 | 仓库整页 HTML；派生文本 33,186 B |
| `c-codex-config-schema.txt` | 308,775 | 仓库 `config.schema.json` 全文（文本） |
| `c-tambora-readme.html` | 281,407 | 仓库首页整页 HTML；派生文本 16,965 B |

（本组未删除任何文件；切片要求「页面达几百 KB 时不另存整页 HTML」，上述整页 HTML 为 `barking fetch` 默认产物，如需精简请由主执行方处理。）

## 5. 仓库外临时文件（待清理）

- `/tmp/c-list.tsv`、`/tmp/c-list2.tsv`、`/tmp/c-list3.tsv`、`/tmp/c-list4.tsv`、`/tmp/c-list5.tsv`（`name<TAB>url` 存档清单，共 24 行）
- 未在仓库外留下其它文件；未在仓库内留下本组以外的改动。

## 6. 未完成 / 未做

- 未截图（本组按切片不截图）。
- 未抓取 Plaud 公告页所链 `security.plaud.ai/advisories` 其它条目（公告页未列出其它事件，本条不涉及）。
- 未抓取 AIHOT 原页，故 C3 的「AIHOT 61 分」与 C1 的「AIHOT 单条 81 分」未能核实，已在记录中写明未采用。
- 未核实 Tibo Sottiaux 的 OpenAI 官方职务页（无公开官方职务页可查），身份按 The Decoder、X 简介与 IT之家三种口径并列记录。
