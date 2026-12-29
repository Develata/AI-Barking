# A 组取证抓取日志（capture-log-a.md）

- 期次：AI 吠点 1230 期 A 组（Anthropic 确认 Umber Finch 设备检查代码超所需）。
- 执行时间：2026-12-29 21:47–21:59（北京时间，UTC+8；本机时区即 UTC+8，未做换算）。
- 工具：`./tools/barking/target/release/barking`（`fetch`、`heat`、`shot`、`sheet`、`digest`）；`barking shot` 使用本机 headless Chrome，DPR 2，带 DOM 文本层；`python3` 仅用于本地校验 JSON/尺寸与生成联系表输入列表，不用于联网抓取。
- 存档前缀：`docs/2612/1230/sources/a-*`、`docs/2612/1230/images/a-*.png`。未写正文、未提交、未推送、未删除；未碰 `docs/.lint-ignore`、`docs/2612/1227/`、`docs/2612/1228/`、`docs/2612/1229/`。未登录、未互动；未绕过 Cloudflare/CAPTCHA/付费墙；未运行读取本机浏览器 Cookie 的工具；`fetch` 自动剥离抓取者身份参数，社交镜像 URL 不含身份参数。

## 1. fetch 抓取（机器日志 `a-fetch-log.jsonl`，共 50 条）

汇总：**200 ok 46 条；failed 2 条（aihot.virxact.com、m.huxiu.com）；blocked 2 条（51cto.com 正文过短 0 字符；neowin.net 403 Cloudflare 质询）**。每条成功记录同时保存 `a-<name>.headers`、`a-<name>.html`（或 `.json`）以及派生 `.txt`（部分 JSON 接口无 .txt）。下表为全部 50 条，时间均为北京时间：

| # | 时间 | name | URL | 结果 | 字节/备注 |
|---|---|---|---|---|---|
| 1 | 21:47:41 | `claude-support-fraud-test` | <https://support.claude.com/en/articles/19289096-removing-a-fraud-prevention-test-from-claude> | 200 ok | 223853 |
| 2 | 21:48:39 | `fx-addy-2137276318526148657` | <https://api.fxtwitter.com/addyosmani/status/2137276318526148657> | 200 ok | 2883 |
| 3 | 21:48:39 | `liteloadercc-conclusions` | <https://raw.githubusercontent.com/LiteLoaderCC/LiteloaderCC/main/docs/device-check-umber-finch-conclusions.md> | 200 ok | 21550 |
| 4 | 21:48:40 | `risk-report-readme-en` | <https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/README.en.md> | 200 ok | 34278 |
| 5 | 21:48:40 | `risk-report-tree` | <https://api.github.com/repos/LiteLoaderCC/claude-risk-control-report/git/trees/main?recursive=1> | 200 ok | 11935 |
| 6 | 21:48:40 | `risk-report-repo-api` | <https://api.github.com/repos/LiteLoaderCC/claude-risk-control-report> | 200 ok | 7774 |
| 7 | 21:48:40 | `risk-report-readme` | <https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/README.md> | 200 ok | 44330 |
| 8 | 21:48:40 | `fx-wildvariable-2137028909870858703` | <https://api.fxtwitter.com/WildVariable01/status/2137028909870858703> | 200 ok | 10565 |
| 9 | 21:48:41 | `hn-item-51097445` | <https://hacker-news.firebaseio.com/v0/item/51097445.json> | 200 ok | 1873 |
| 10 | 21:48:42 | `hn-page-51097445` | <https://news.ycombinator.com/item?id=51097445> | 200 ok | 899716 |
| 11 | 21:49:33 | `aihot-news-home` | <https://aihot.news/> | 200 ok | 317756 |
| 12 | 21:49:34 | `aihot-virxact-home` | <https://aihot.virxact.com/> | failed（无 HTTP 状态） | 0；请求失败：连接失败（已重试 1 次），TLS/连接失败；改用可访问的 `aihot.news` |
| 13 | 21:49:47 | `aihot-story-31782d44` | <https://aihot.news/story/31782d44-e2cc-46b1-9d47-55369435914c> | 200 ok | 72766 |
| 14 | 21:49:49 | `aihot-story-66cbd83d` | <https://aihot.news/story/66cbd83d-3929-4340-a0e4-9c3e5091a1f2> | 200 ok | 128317 |
| 15 | 21:49:58 | `aihot-item-kwz3hh43554` | <https://aihot.news/items/kwz3hh43554ffd6dieom9wro6> | 200 ok | 57687 |
| 16 | 21:50:13 | `aihot-item-fwwd3r7iy5` | <https://aihot.news/items/fwwd3r7iy5rssfny87gn9cblp> | 200 ok | 48691 |
| 17 | 21:50:13 | `aihot-item-v2mf6hb2b6l` | <https://aihot.news/items/v2mf6hb2b6l1463si8x8vmzw5> | 200 ok | 56578 |
| 18 | 21:50:22 | `aihot-hot` | <https://aihot.news/hot> | 200 ok | 443685 |
| 19 | 21:50:32 | `fx-addy-2137717905844519226` | <https://api.fxtwitter.com/addyosmani/status/2137717905844519226> | 200 ok | 3508 |
| 20 | 21:50:38 | `aihot-item-k8hn8oclherk` | <https://aihot.news/items/k8hn8oclherk5nylat44sszat> | 200 ok | 52911 |
| 21 | 21:50:50 | `fx-addy-2137782466043654191` | <https://api.fxtwitter.com/addyosmani/status/2137782466043654191> | 200 ok | 7975 |
| 22 | 21:51:03 | `hn-item-51080837` | <https://hacker-news.firebaseio.com/v0/item/51080837.json> | 200 ok | 1655 |
| 23 | 21:51:03 | `hn-item-51093851` | <https://hacker-news.firebaseio.com/v0/item/51093851.json> | 200 ok | 632 |
| 24 | 21:51:03 | `fx-addy-2137628884996886744` | <https://api.fxtwitter.com/addyosmani/status/2137628884996886744> | 200 ok | 1856 |
| 25 | 21:51:04 | `claude-support-install-desktop` | <https://support.claude.com/en/articles/10065433-install-claude-desktop> | 200 ok | 260816 |
| 26 | 21:51:05 | `risk-report-evidence-readme` | <https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/README.md> | 200 ok | 8788 |
| 27 | 21:51:05 | `hn-page-51080837` | <https://news.ycombinator.com/item?id=51080837> | 200 ok | **1182036（>1 MB，见 §5）** |
| 28 | 21:51:05 | `risk-report-asks` | <https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/20.3155.1/asks.txt> | 200 ok | 7570 |
| 29 | 21:51:05 | `claude-desktop-updates-doc` | <https://claude.com/docs/third-party/claude-desktop/updates> | 200 ok | 202446 |
| 30 | 21:51:05 | `risk-report-summary` | <https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/20.3155.1/summary.json> | 200 ok | 2238（响应 Content-Type 为 text/plain，barking 存为 `.txt`，内容为 JSON） |
| 31 | 21:51:05 | `claude-support-release-notes` | <https://support.claude.com/en/articles/12138966-release-notes> | 200 ok | 886837（重定向至 claude.com/changelog） |
| 32 | 21:51:05 | `risk-report-verification` | <https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/20.3155.2/verification.json> | 200 ok | 7824（Content-Type text/plain，存为 `.txt`，内容为 JSON） |
| 33 | 21:51:05 | `risk-report-sha256` | <https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/SHA256SUMS> | 200 ok | 1405 |
| 34 | 21:54:32 | `n163-spyware` | <https://www.163.com/dy/article/LFA8CKPI05198NMR.html> | 200 ok | 153406 |
| 35 | 21:54:32 | `qq-136` | <https://news.qq.com/rain/a/20261229A0CU9800> | 200 ok | 248772 |
| 36 | 21:54:33 | `ithome-1228-1048431` | <https://www.ithome.com/1/048/431.htm> | 200 ok | 26981 |
| 37 | 21:54:34 | `ithome-1229-1049283` | <https://www.ithome.com/html/it/1049283.htm> | 200 ok | 27072 |
| 38 | 21:54:34 | `verge-umber` | <https://www.theverge.com/ai-artificial-intelligence/1063167/anthropic-claude-umber-finch-module-device-scanner> | 200 ok | 392005 |
| 39 | 21:54:34 | `n163-metadata` | <https://m.163.com/dy/article/LFB6QVQV05118UGF.html> | 200 ok | 65888 |
| 40 | 21:54:34 | `register-metadata` | <https://www.theregister.com/security/2026/12/28/anthropic-under-fire-for-hoovering-up-metadata-on-claude-users/5318502> | 200 ok | 186823 |
| 41 | 21:54:34 | `cto-trojan` | <https://www.51cto.com/article/865313.html> | 200 blocked | 25021；正文过短（0 个非空白字符），可能需 JavaScript 渲染或被拦截；未取得正文，仅作搜索线索 |
| 42 | 21:54:35 | `neowin-checks` | <https://www.neowin.net/news/claude-desktop-quietly-ran-hidden-system-checks-on-users-pcs/> | 403 blocked | 5542；HTTP/1.1 403 Forbidden；Cloudflare 质询（`cf-mitigated: challenge`，含 `_cf_chl_opt`）；未绕过 |
| 43 | 21:54:35 | `twn-device-check` | <https://thenextweb.com/news/claude-desktop-hidden-device-check-umber-finch-anthropic> | 200 ok | 212721 |
| 44 | 21:55:32 | `huxiu-spyware` | <https://m.huxiu.com/article/4917985.html> | failed（无 HTTP 状态） | 0；未取得响应：读取响应失败：超时（预算不足，未重试）；未绕过 |
| 45 | 21:57:25 | `hn-item-51097445-2158` | <https://hacker-news.firebaseio.com/v0/item/51097445.json> | 200 ok | 1882 |
| 46 | 21:57:25 | `xnhy-153` | <https://www.163.com/dy/article/LF8KMBKI0511ABV6.html> | 200 ok | 195598 |
| 47 | 21:57:26 | `hn-item-51093851-2158` | <https://hacker-news.firebaseio.com/v0/item/51093851.json> | 200 ok | 632 |
| 48 | 21:57:26 | `symbolic-spyware` | <https://symbolic.software/blog/2026-12-29-umber-finch/> | 200 ok | 370798 |
| 49 | 21:57:26 | `qbit-trojan` | <https://k.sina.cn/article_6105753431_16bee675701901fbij.html> | 200 ok | 50132 |
| 50 | 21:57:26 | `hn-item-51080837-2158` | <https://hacker-news.firebaseio.com/v0/item/51080837.json> | 200 ok | 1655 |

补注：
- 抓取清单文件：`a-list.tsv`（官方文档）、`a-list2.tsv`（LiteLoaderCC/Osmani/HN）、`a-list3.tsv`–`a-list7.tsv`（AIHOT 及 Osmani 后续）、`a-list8.tsv`（HN 条目/Claude 文档/报告证据）、`a-list9.tsv`（媒体）、`a-list10.tsv`（补抓媒体、Symbolic 博客、HN 21:57 快照）。
- `a-fetch-log.jsonl` 为 `barking fetch` 自动追加的机器日志；失败/blocked 的 `.headers` 亦已保存（`a-aihot-virxact-home.headers`、`a-cto-trojan.headers`、`a-huxiu-spyware.headers`、`a-neowin-checks.headers`）。
- `a-risk-report-summary.txt` 与 `a-risk-report-verification.txt` 实际内容是 JSON，因 raw.githubusercontent 以 `Content-Type: text/plain` 返回，工具按 `.txt` 保存；引用时按 JSON 读取。
- 社交帖优先使用公开镜像 `api.fxtwitter.com/status/<id>`（无抓取者身份参数）；`a-osmani-*-reflow.html` 由镜像 JSON 本地重排，未加头像与附图，页脚注明公开镜像来源；截图见 §3。
- `aihot.virxact.com` 连接失败，未使用其数据；AIHOT 数据均来自 `aihot.news`。

## 2. heat 查询（`a-heat.json`）

- 命令：`./tools/barking/target/release/barking heat docs/2612/1230 a --hn "Umber Finch" --hn "Claude Desktop fraud test" --hn "Anthropic Claude Desktop" --reddit "Umber Finch"`
- 取得时刻：`2026-12-29T21:56:49+08:00`；HN 搜索自 `2026-12-22T21:56:49+08:00` 起。
- 结果：
  - HN「Umber Finch」命中 5 条：51081082（40 分/10 评，12-28 11:00:08）、51102803（2/0，12-29 20:41:59）、51093851（1032/346，12-29 04:36:56）、51101985（204/77，12-29 19:12:53）、51102892（2/0，12-29 20:49:58）。
  - HN「Claude Desktop fraud test」命中 0 条。
  - HN「Anthropic Claude Desktop」命中 3 条：51080837（3030/798，12-28 10:32:15）、51016198（6/1，12-23 08:10:44，非本事件）、51039415（1/2，12-25 00:15:40，非本事件）。
  - Reddit「Umber Finch」失败：被重定向到 `https://old.reddit.com/login/?reason=lor2&dest=...`，响应 `Content-Type: text/html; charset=utf-8`、339,851 字节，不是 JSON；按规则未登录、未绕过。`a-heat.json` 的 `errors` 已记录。
- 说明：HN 查询结果为动态值（21:57 另存 item JSON：51097445 = 866 分/621 评；51093851 = 1033 分/346 评；51080837 = 3030 分/798 评）；Reddit 无数据。

## 3. 截图（`a-shots-log.jsonl`，`docs/2612/1230/images/a-*.png`）

全部为**浅色底**页面/重排页；`a-sheet.png`（324,154 B，联系表）用于快速初看，难辨处核对原图。中间原始整页与文本层在 `$TMPDIR/barking-shot/26121230-a/`（仓库外，见 §6 清理项）。正式交付的区块裁切图如下：

| 文件 | 尺寸 | 来源/区块 | 内容与备注 |
|---|---|---|---|
| `a-01-support-top.png` | 1367×970 | 官方支持文档原页（blocks 5–10） | 标题、Updated today、首段、测试关闭/自动更新/Linux/组织管理/下载更新段 |
| `a-02-support-broader.png` | 1367×737 | 官方支持文档（blocks 11–14） | About this update、滥用背景、“broader than the test required / could have allowed for access to data that we did not collect”、透明度承诺 |
| `a-03-support-scope.png` | 1341×319 | 官方支持文档（blocks 15–16） | What this means for you：12/15–27、<10%、排除 Team/Enterprise/API/终端 Claude Code、工作设备个人计划可能被纳入 |
| `a-04-support-collected.png` | 1372×942 | 官方支持文档（旧截取 blocks 17–26） | **备选/部分裁切**：收集清单（末段 block 26 有裁切）；按不删除要求保留，正文配图请用 `a-04b` |
| `a-04b-support-collected-full.png` | 1372×1130 | 官方支持文档（`support-top2` blocks 17–27） | **主用**：7 类收集清单、哈希/例外、What we did not collect、更新移除 inactive code |
| `a-05-support-faq-versions.png` | 1368×779 | 官方支持文档 FAQ（blocks 12–18） | FAQ：Was my account included、三通道版本号、Team/Enterprise 排除 |
| `a-06-support-faq-chats-delete.png` | 1354×551 | 官方支持文档 FAQ（blocks 21–26） | 未读聊天/文档、无法控制电脑、数据删除无需操作与法律保留例外 |
| `a-07-support-faq-mobile-umber.png` | 1375×629 | 官方支持文档 FAQ（blocks 27–30） | iOS/Android 同类测试代码、Umber Finch 文件 FAQ |
| `a-08-osmani-reply.png` | 1406×650 | 本地重排 `a-osmani-reply-reflow.html`（blocks 1–4） | Addy Osmani 回复原文、bio、时间（UTC 与北京）、公开镜像页脚；无头像/附图 |
| `a-09-osmani-followup.png` | 1406×618 | 本地重排 `a-osmani-followup-reflow.html`（blocks 1–3） | Osmani 跟进：未参与上线、overzealous；时间 2026-12-29 03:16:56 北京 |
| `a-10-osmani-apology.png` | 1440×1462 | 本地重排 `a-osmani-apology-reflow.html`（blocks 1–8） | Osmani 道歉全文；时间 2026-12-29 13:27:12 北京 |
| `a-11-liteloader-conclusions.png` | 1449×1399 | GitHub 结论文档原页（blocks 23–30；commit c07c526，WJZ-P） | 标题、整理日期 2026-12-25、范围、一页结论 1–5（含 153 次/136 字段、离线不等于真实上报） |
| `a-12-liteloader-removal.png` | 920×1274 | GitHub 仓库首页原页（blocks 4–6,11–14；skip 350） | 标题、简介、重要更新 2026-12-28：20.3155.2 已移除 umber-finch（含 DMG/安装包大小与 0 命中） |

截图日志文件 `a-shots-log.jsonl` 记录了每次 `page`/`block` 的 URL、区块（blocks）、裁剪框、原始尺寸、最终尺寸、时间（北京时间 21:52–21:54）。文本层在 `docs/2612/1230/sources/text-layer/a-*.tsv`（每个截图对应一个 TSV：首行像素/哈希与截取工具、随后为带坐标的文本行；例如 `a-01-support-top.tsv`）。

说明：
- 官方支持文档与 GitHub 页按浏览器原页截取，保留标题、正文、日期/更新时间（官方页显示 `Updated today`，无发布日期；页面 meta 更新时间见证据文件）。
- 社交帖优先公开镜像：因原平台页面需脚本/登录，截图采用 `api.fxtwitter.com` 公开镜像 JSON 的本地重排页（`a-osmani-*-reflow.html`），页脚明确标注“公开镜像存档（api.fxtwitter.com）本地重排渲染（2026-12-29）· 未改字、未加头像与附图”；未保留抓取者身份参数。原镜像 JSON 与 headers 另存（`a-fx-*.json`、`.headers`）。
- 候选批注底图首选：`a-01`（“We've updated…/deleted information/off”）、`a-02`（“broader than the test required / could have allowed for access to data that we did not collect”）；备选 `a-04b`（收集清单）、`a-05`（FAQ 版本号）、`a-08`（Osmani 回复）。

## 4. digest 索引（`a-digest.md`）

- 命令：`./tools/barking/target/release/barking digest docs/2612/1230 a "Umber Finch;fraud prevention test;broader than the test required;Addy Osmani;LiteLoaderCC" "10 percent;20.3155.2;20.9373.0;19.39161.8;153;136;26;637;436;196;208" --brief`
- 结果（2026-12-29 21:58:26）：33 份文本、2 组关键词、累计命中 1323 行、索引 30,370 字节；`a-digest.md` 30 KB。
- 说明：索引是子串命中提示，不代表“原文没有”；本组对未命中/否定性结论均在证据文件中说明检索范围与可归档反证。`barking fetch` 未加 `--brief`（工具无该选项；`--brief` 仅用于 `digest`）。

## 5. 单个文本超过 1 MB 的存档（须指出）

- **`docs/2612/1230/sources/a-hn-page-51080837.html` = 1,182,036 字节（约 1.13 MiB / 1.18 MB），超过 1 MB。** 该文件为 HN item 51080837 页面 HTML（“Anthropic engineer confirms putting a trojan in Claude Desktop”）；对应纯文本 `a-hn-page-51080837.txt` 为 438,556 字节（未超 1 MB）。原件由主执行方归档，需按大文件处理。
- 其余 A 组文件均小于 1 MB；最接近的是 `a-hn-page-51097445.html`（899,716 B）、`a-claude-support-release-notes.html`（886,837 B）、`a-aihot-hot.html`（443,685 B）、`a-hn-page-51080837.txt`（438,556 B），均未超过 1 MB。

## 6. 失败、未完成项与待清理文件

### 抓取失败 / blocked（均未绕过，记录原因）

1. `https://aihot.virxact.com/`（21:49:34）：连接失败（已重试 1 次），无响应；改用 `https://aihot.news/` 获取 AIHOT 页面与热度。仅留 `a-aihot-virxact-home.headers`。
2. `https://www.51cto.com/article/865313.html`（21:54:34）：HTTP 200 但正文过短（0 个非空白字符），判 blocked（可能需 JavaScript 渲染或被拦截）；留 `a-cto-trojan.headers`、`a-cto-trojan.html`，未取得正文，只用搜索标题作线索、未引正文。
3. `https://www.neowin.net/news/claude-desktop-quietly-ran-hidden-system-checks-on-users-pcs/`（21:54:35）：HTTP 403，Cloudflare 质询（`cf-mitigated: challenge`，含 `_cf_chl_opt`），判 blocked；留 `a-neowin-checks.headers`、`a-neowin-checks.html`，未绕过。
4. `https://m.huxiu.com/article/4917985.html`（21:55:32）：读取响应超时（预算不足，未重试），failed；仅留 `a-huxiu-spyware.headers`，未取得正文。
5. `barking heat` 的 Reddit「Umber Finch」查询（21:56:49）：被重定向到 old.reddit.com 登录页，非 JSON，failed；未登录、未绕过，无 Reddit 数据（已记入 `a-heat.json.errors`）。

### 未完成项 / 未复现项（不影响 A1–A8 主体）

- 扫描给的历史值 **HN 637 分/436 评**、**AIHOT 热度 196**：本组取得的是更晚时点的动态值（HN 21:48 856/619、21:57 866/621；AIHOT 21:45 当前 188、峰值 208、+110%），未能取得扫描时点快照；证据文件按“旧快照 vs 当前值”并列，未把 196/637/436 当作当前值。
- **“每2秒回传”**：未找到该短语的一手或原文出处；已找到最接近的 12-25 单次抓包“约 2 秒完成请求→提交”（`a-liteloadercc-conclusions.txt` L102–L115）及约 24 小时节流记录（L70），已在 A8 勘误中说明；“偷传数据”亦未找到归档原文逐字出处，已说明最接近表述与证据边界。
- 51CTO/虎嗅/Neowin 未取得正文（见上）；未再重试，避免绕过限制。
- 官方文档未标独立发布日期（仅 meta `dateModified`/`lastUpdatedDate` 与页面 `Updated today`）；官方未提供逐账号查询“是否被纳入”的入口，无法核实具体读者个人是否被纳入；此属来源限制，非本组漏抓。
- 标题仅为候选（见 evidence-a.md A8-7），最终由主执行方定。

### 待清理文件（按不删除要求保留，交由主执行方决定）

- 仓库外临时目录：`$TMPDIR/barking-shot/26121230-a/`（含 `support-page.png`、`support-top2.png`、`support-faq.png`、`github-conclusions.png`、`github-report.png`、`osmani-reply.png`、`osmani-followup.png`、`osmani-apology.png` 及 `.blocks.tsv/.lines.tsv/.words.tsv` 等中间截图与文本层）；`$TMPDIR` 实际路径以本机环境为准，未写入仓库。
- 仓库内备选/中间产物：
  - `docs/2612/1230/images/a-04-support-collected.png`（旧截取，末段 block 26 有裁切；**请用 `a-04b-support-collected-full.png`**；因不删除要求保留备选，主执行方可清理或仅作对照）。
  - `docs/2612/1230/sources/a-sheet.png`（工作联系表，可留作复核记录，也可清理）。
  - `docs/2612/1230/sources/a-osmani-reply-reflow.html`、`a-osmani-followup-reflow.html`、`a-osmani-apology-reflow.html`（社交公开镜像本地重排页，为截图来源与文字留档，建议保留）。
  - `docs/2612/1230/sources/a-list*.tsv`（抓取清单，建议保留作来源记录）。
  - 失败/blocked 的 `a-cto-trojan.html`、`a-neowin-checks.html`、`a-huxiu-spyware.headers`、`a-aihot-virxact-home.headers`（失败证据，可留档）。
- 未改动/未创建其他组文件；未提交、未推送、未删除。
