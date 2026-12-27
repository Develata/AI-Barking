# 1226 期取证抓取记录（B 组：美国 TRACE Act / H.R. 11301 模型上传下载实名登记）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证时间 2026-12-28 00:11–00:35，执行会话模型 `deepseek-flash`。
- **工具**：现成 release 二进制 `tools/barking/target/release/barking fetch|heat|shot|digest`（版本与 `cargo run --release --manifest-path tools/barking/Cargo.toml --` 相同）。公开页面直接抓取；`shot` 用本机 headless Chrome（700 CSS px、DPR 2、DevTools 截图 + DOM 文字层），未依赖 opencli。全程未登录、未用 Cookie、未绕过付费墙或质询；未运行会读取本机浏览器 Cookie 的工具；未重排或抓取任何社交平台登录页内容。
- **机器日志**：`b-list.tsv`–`b-list5.tsv`（3 + 8 + 6 + 1 + 5 = 23 条）；`b-fetch-log.jsonl`（23 条：18 条 ok、3 条 blocked、2 条 failed）；`b-shots-log.jsonl`（18 条，含 2 条作废截图尝试）；`b-heat.json`（最终快照）、`b-heat1.json`（首次快照）；`b-digest.md`（17 份文本、3 组关键词、累计命中 159 行，11,011 B / 128 行）。
- **超 1 MB**：本组入库文件无一个超过 1 MiB。最大文件为 `b-hn-50852005.json` 583,722 B；单个纯文本（.txt）最大为 `b-hn-51068225.txt` 40,968 B；PDF 最大 `b-govinfo-hr11301-ih-pdf.pdf` 258,106 B。仓库外工具缓存中间图 `gottheimer-release.png` 1,156,148 B（$TMPDIR）超过 1 MiB，未入库。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | 原件字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `b-congress-hr11301` | https://www.congress.gov/bill/119th-congress/house-bill/11301 | 00:11:24 | 403 | html 5,397 | — | **blocked**：Cloudflare 质询（`cf-mitigated: challenge`；HTML 含 `_cf_chl_opt`），仅存 `.headers`、`.html`，未绕过 |
| `b-govinfo-hr11301-ih` | https://www.govinfo.gov/content/pkg/BILLS-119hr11301ih/xhtml/BILLS-119hr11301ih.html | 00:11:24 | 200 | html 50,979 | 10,772 B / 176 行 | ok；**法案原文（L1）**，本组 B1–B7、B10 法条引文的首要底本 |
| `b-govinfo-hr11301-ih-pdf` | https://www.govinfo.gov/content/pkg/BILLS-119hr11301ih/pdf/BILLS-119hr11301ih.pdf | 00:11:24 | 200 | pdf 258,106 | 41,063 B / 401 行 | ok；同一法案 PDF 原件（`pdftotext` 文本），用于交叉核对；行号与 HTML 版不同 |
| `b-thenewstack-trace` | https://thenewstack.io/trace-act-chinese-open-weight/ | 00:13:07 | 403 | html 5,374 | — | **blocked**：Cloudflare 质询（`cf-mitigated: challenge`；含 `_cf_chl_opt`），未绕过 |
| `b-fftf-trace` | https://www.fightforthefuture.org/actions/trace-act | 00:13:07 | 200 | html 29,655 | 4,442 B / 51 行 | ok；Fight for the Future 行动页（机构主张）；标题 `Tell Congress: Don't Help Big AI Kill Open Source, Stop The TRACE Act` |
| `b-osaidefense` | https://osaidefense.org/ | 00:13:07 | 200 | html 159,490 | 10,475 B / 362 行 | ok；OSAI Defense 官网首页；含 tracker 条目（H.R. 11301 `Proposed` / `In committee` / `OSAI: Oppose`） |
| `b-hn-51068225` | https://news.ycombinator.com/item?id=51068225 | 00:13:07 | 200 | html 109,767 | 40,968 B / 609 行 | ok；HN 讨论页 `US bill would require identity checks to download certain AI models`；`132 points by rasengan0` / `71 comments`（L5–7）。`final_url` 被站点重定向为 `…/item`（丢 id），正文内容正确 |
| `b-gottheimer-release` | https://gottheimer.house.gov/posts/release-gottheimer-moolenaar-introduce-bipartisan-legislation-to-stop-cybercriminals-from-using-open-source-ai-hacking-tools | 00:13:08 | 404 | html 37,574 | — | **failed**：实网原址返回 404；后改用 Wayback 公开快照（见 `b-gottheimer-release-wayback`） |
| `b-biomedupdate-trace` | https://www.biometricupdate.com/202612/us-bill-would-require-identity-checks-to-download-certain-ai-models | 00:13:08 | 200 | html 124,435 | 33,409 B / 566 行 | ok；英文媒体（L4，⚠️），用于核对报道口径、OSAI/FFTF 背景和纠错，不作法条依据；署 `Dec 17, 2026, 2:50 pm EST`（L234） |
| `b-hn-51070257` | https://news.ycombinator.com/item?id=51070257 | 00:13:08 | 200 | html 80,356 | 38,632 B / 408 行 | ok；HN 讨论页 `OSAI Defense`（链接 osaidefense.org）；`154 points by simonpure` / `41 comments`（L5–7）。`final_url` 同样重定向为 `…/item` |
| `b-uscode-18741` | https://uscode.house.gov/view.xhtml?req=granuleid:USC-prelim-title42-section18741&num=0&edition=prelim | 00:13:09 | 404 | html 6,046 | — | **failed**：HTTP 404，`final_url` 被截为 `https://uscode.house.gov/view.xhtml`；后改用 govinfo USCODE 2024 HTML（`b-uscode-18741-gov`） |
| `b-fftf-statement` | https://www.fightforthefuture.org/news/2026-12-15-statement-congress-is-trying-to-kill-open-source-we-wont-let-them | 00:13:41 | 200 | html 27,956 | 4,678 B / 107 行 | ok；**Fight for the Future 官方声明（L1，只证明其主张）**；`For immediate release: December 15, 2026`，含 `a Trojan Horse for Big AI` 原文 |
| `b-osai-who` | https://osaidefense.org/who-we-are/ | 00:13:41 | 200 | html 70,176 | 8,377 B / 255 行 | ok；人物页，Eric S. Raymond 为 President（L145） |
| `b-globenewswire-osai` | https://www.globenewswire.com/news-release/2026/12/14/3421079/0/en/open-source-ai-defense-launches-to-keep-ai-open-affordable-and-in-everyone-s-hands.html | 00:13:42 | 403 | html 591 | — | **blocked**：HTTP 403；未绕过。OSAI 发起行动的新闻稿未取得 |
| `b-osai-campaign-trace` | https://osaidefense.org/campaigns/stop-the-trace-act/ | 00:13:42 | 200 | html 100,059 | 12,711 B / 343 行 | ok；OSAI 反 TRACE Act 行动页；`Tell Congress: No ID Checks for Open Models`，`Updated Dec 12, 2026` |
| `b-osai-about` | https://osaidefense.org/about/ | 00:13:42 | 200 | html 71,902 | 9,001 B / 321 行 | ok；OSAI 自述（`advocacy and education organization` 等） |
| `b-osai-tracker-trace` | https://osaidefense.org/policy-tracker/us-119-hr-11301/ | 00:13:43 | 200 | html 112,390 | 18,146 B / 432 行 | ok；OSAI 对 H.R. 11301 的追踪页（`Proposed: not law`、`In committee`、`Position: Oppose`）；属机构解读，不是法案原文 |
| `b-billstatus-119hr11301` | https://www.govinfo.gov/bulkdata/BILLSTATUS/119/hr/BILLSTATUS-119hr11301.xml | 00:14:26 | 200 | xml 6,337 | — | ok；**govinfo BILLSTATUS 官方状态 XML（L1）**；`barking fetch` 不对 XML 生成 `.txt`，原文直接保存在 `.xml` |
| `b-uscode-18741-gov` | https://www.govinfo.gov/content/pkg/USCODE-2024-title42/html/USCODE-2024-title42-chap162-subchapII-sec18741.htm | 00:16:05 | 200 | html 34,187 | 23,714 B / 521 行 | ok；42 U.S.C. 18741（含 (a)(5) `Foreign entity of concern` 定义及重编号编辑注）；替代 `uscode.house.gov` 的 404 |
| `b-uscode-4872-gov` | https://www.govinfo.gov/content/pkg/USCODE-2024-title10/html/USCODE-2024-title10-subtitleA-partV-subpartI-chap385-subchapIII-sec4872.htm | 00:16:05 | 200 | html 16,315 | 10,846 B / 169 行 | ok；10 U.S.C. 4872，含 `(2) Covered nation` 四国名单与 §2533c(d) 重编号说明 |
| `b-osai-press` | https://osaidefense.org/resources/press/ | 00:16:06 | 200 | html 70,474 | 7,512 B / 310 行 | ok；OSAI 新闻资料页，含 `founder`、`advocacy and education organization` 表述 |
| `b-osai-github` | https://github.com/OSAIDefense | 00:16:06 | 200 | html 202,366 | 9,476 B / 497 行 | ok；OSAI GitHub 组织页，用于核对公开足迹（`OSAIDefense`、仓库列表） |
| `b-gottheimer-release-wayback` | http://web.archive.org/web/20261217035323/https://gottheimer.house.gov/posts/release-gottheimer-moolenaar-introduce-bipartisan-legislation-to-stop-cybercriminals-from-using-open-source-ai-hacking-tools | 00:16:07 | 200 | html 233,352 | 7,491 B / 144 行 | ok；**提案人官方新闻稿的 Wayback 公开快照（20261217035323，L1 存档，只证明提案人主张）**；实网原址 404 见上 |

清单文件：`b-list.tsv`（3 条）、`b-list2.tsv`（8 条）、`b-list3.tsv`（6 条）、`b-list4.tsv`（1 条）、`b-list5.tsv`（5 条）。

## 二、热度（`barking heat`）

首次快照 `b-heat1.json` 抓取时刻 `2026-12-28T00:11:26+08:00`，仅查 4 个 HN 词（`TRACE Act`、`H.R.11301`、`OSAI Defense`、`Eric S Raymond`）。随后补查全部关键词与相关帖子 JSON，生成最终快照 `b-heat.json`，抓取时刻 `2026-12-28T00:16:43+08:00`。

| 查询 | 最终快照结果 | 备注 |
|---|---|---|
| HN `TRACE Act` | 14 条；仅 1 条相关：`Trace Act – Tracking users of AI models developed by foreign adversaries`（51063411，3 分 2 评，2026-12-27T00:53:41+08:00，链接 govinfo 法案页）；其余为含 trace/log 等词的无关帖 | 该帖标题不含 “TRACE Act”，故报道帖 51068225 不由此词命中 |
| HN `H.R.11301` | 0 条 | 空数组 |
| HN `OSAI Defense` | 1 条：51070257（154 分 41 评，2026-12-27T12:16:32+08:00，`OSAI Defense`，https://osaidefense.org/ ） | 即 12-27 链接帖 |
| HN `Eric S Raymond` | 0 条 | 空数组 |
| HN `US bill would require identity checks to download certain AI models` | 2 条：51068225（132 分 71 评，2026-12-27T07:38:35+08:00，biometricupdate 链接）+ 重复帖 51059077（2 分 0 评，2026-12-26T17:13:51+08:00） | 报道帖主贴；标题不含 TRACE Act，需用标题原文查 |
| HN `identity checks AI models` | 2 条，同上 51068225 与 51059077 | — |
| HN `open source AI registration` | 0 条 | 空数组 |
| HN `Big AI Trojan Horse` | 0 条 | 空数组 |
| HN `--item` 51068225 | 见 `b-hn-51068225.json`（39,421 B） | 作者 `rasengan0`，`created_at` `2026-12-26T23:38:35.000Z` = 北京 2026-12-27 07:38:35；`children` 15（顶层树，不是全站评论总数） |
| HN `--item` 51070257 | 见 `b-hn-51070257.json`（38,348 B） | 作者 `simonpure`，`created_at` `2026-12-27T04:16:32.000Z` = 北京 2026-12-27 12:16:32；`children` 6 |
| HN `--item` 51063411 | 见 `b-hn-51063411.json`（1,398 B） | 作者 `IAmGraydon`，`created_at` `2026-12-26T16:53:41.000Z` = 北京 2026-12-27 00:53:41；`children` 2 |
| HN `--item` 50852005 | 见 `b-hn-50852005.json`（583,722 B，本组最大入库文件） | 2026-12-11 早前高热度帖：`Dario Amodei wants to destroy open LLMs through the TRACE Act?`，2114 分，作者 `theorchid`，`created_at` `2026-12-11T12:28:05.000Z` = 北京 2026-12-11 20:28:05，链接 impidev.substack.com；`children` 150 |
| HN `--item` 50911093 | 见 `b-hn-50911093.json`（786 B） | 2026-12-15 帖：`Tell Congress: Don't Help Big AI Kill Open Source, Stop the Trace Act`，7 分，作者 `spacebear`，`created_at` `2026-12-15T21:34:41.000Z` = 北京 2026-12-16 05:34:41，链接 FFTF 行动页；`children` 1 |
| Reddit 搜索 `TRACE Act` | 无数据；`b-heat.json` 与 `b-heat1.json` 的 `errors` 各 1 条 | `old.reddit.com/search.json` 被重定向到 `https://old.reddit.com/login/?reason=lor2&dest=...`，返回 HTML（约 339,870–339,915 B）非 JSON：`expected value at line 2 column 5`。未登录，不绕过 |

- **快照与时间**：所有分数/评论数均为快照值。最终快照 2026-12-28 00:16:43 北京：51068225 = **132 分 / 71 评**；51070257 = **154 分 / 41 评**。派工单记的是 126 分/62 评（报道）与 133 分/26 评（OSAI），已过时，以本快照及 `b-hn-*.txt` 页面文字为准，不写成“当前值”。两帖页面 `comments` 是抓取时计数；`--item` JSON 只保存 `points` 与部分 `children` 树，未记录全站总评论数。
- 页面文字交叉核对：`b-hn-51068225.txt` L5/L7 为 `132 points by rasengan0` / `71 comments`；`b-hn-51070257.txt` L5/L7 为 `154 points by simonpure` / `41 comments`。
- 日志版本：首次运行 `barking heat` 已写 `b-heat.json`，补查时工具拒绝覆盖；将首次快照移存为 `b-heat1.json`，再写入完整最终快照 `b-heat.json`，两份均保留。

## 三、截图（`barking shot`）

| 动作 | 名称 | 说明 | 结果 |
|---|---|---|---|
| `page` | `govinfo-hr11301` | 法案 HTML 文本页（govinfo，官方 `BILLS-119hr11301ih.html`），headless Chrome 700 CSS px、DPR 2，初始视口 | ok，1400×3200，页面全长 7,716 CSS px，19 块 / 262 词；此轮仅覆盖顶部，目标条款被截，故继续下滚分段截图 |
| `blocks` | `govinfo-hr11301` | 列首屏块目录 | ok，19 块 |
| `page` | `govinfo-hr11301-s1000` | 同页跳过 1000 CSS px，视口内分段 | ok，1400×3200，19 块 / 355 词；中间页，未直接用于最终裁切 |
| `page` | `govinfo-hr11301-s3300` | 同页跳过 3300 CSS px | ok，1400×3200，18 块 / 365 词；用于 (d) 罚则裁切 |
| `page` | `govinfo-hr11301-s5600` | 同页跳过 5600 CSS px | ok，1400×3200，19 块 / 348 词；中间页，未直接用于最终裁切 |
| `page` | `govinfo-hr11301-s960` | 同页跳过 960 CSS px | ok，1400×3200，19 块 / 347 词；用于 (a) 登记义务裁切 |
| `page` | `govinfo-hr11301-s1500` | 同页跳过 1500 CSS px | ok，1400×3200，18 块 / 347 词；用于 (b)(6) 删除期限裁切 |
| `page` | `govinfo-hr11301-s6200` | 同页跳过 6200 CSS px（实际 scroll_y 6116） | ok，1400×3200，19 块 / 339 词；用于 (f)(8) `derived from` 与 (f)(11) `foreign entity of concern` 裁切 |
| `block` | `images/b-trace-registration-raw.png` | 源 `govinfo-hr11301-s960`，块 2–10（SEC. 2 起至 (a)(2)(B)(iii)），框 [82,57,1310,1533] | **ok，1228×1476**，文字层 `sources/text-layer/b-trace-registration-raw.tsv`（159 词） |
| `block` | `images/b-trace-derived-raw.png` | 源 `govinfo-hr11301-s6200`，块 2，(f)(8) DERIVED FROM，框 [157,88,1317,351] | **ok，1160×263**，文字层 `sources/text-layer/b-trace-derived-raw.tsv`（30 词） |
| `block` | `images/b-trace-penalty-raw.png` | 源 `govinfo-hr11301-s3300`，块 3–5，(d)(1)(2) 罚则，框 [157,433,1308,880] | **ok，1151×447**，文字层 `sources/text-layer/b-trace-penalty-raw.tsv`（43 词） |
| `block` | `images/b-trace-retention-raw.png` | 源 `govinfo-hr11301-s1500`，块 13，(b)(6) RETENTION AND DELETION，框 [157,2107,1309,2370] | **ok，1152×263**，文字层 `sources/text-layer/b-trace-retention-raw.tsv`（32 词） |
| `block` | `images/b-trace-feoc-raw.png` | 源 `govinfo-hr11301-s6200`，块 5，(f)(11) FOREIGN ENTITY OF CONCERN，框 [157,738,1293,1001] | **ok，1136×263**，文字层 `sources/text-layer/b-trace-feoc-raw.tsv`（33 词） |
| `page` | `osaidefense-hr11301` | OSAI 政策追踪页 `https://osaidefense.org/policy-tracker/us-119-hr-11301/`，初始视口 | ok，1400×3200，页面全长 9,487 CSS px，24 块 / 300 词 |
| `page` | `osaidefense-hr11301-s1300` | 同页跳过 1300 CSS px | ok，1400×3200，17 块 / 479 词；用于拼接下半段 |
| `stack` | `images/b-osai-tracker-raw.png` | 同页两段纵向拼接：`osaidefense-hr11301.png` 框 [20,405,1380,950] + `osaidefense-hr11301-s1300.png` 框 [20,345,1380,1620]；间隔 24 px，底色 `#fbf8f1` | **ok，1360×1844**，文字层 `sources/text-layer/b-osai-tracker-raw.tsv`（225 词）；页面上半为深海军蓝页眉、下半为浅米色正文 |
| `page` | `gottheimer-release` | Wayback 快照页（`20261217035323`），headless Chrome 等 30 秒仍被固定弹层覆盖 | **作废**：页面全长 2,839 CSS px，32 块 / 418 词；但视口出现固定 “Welcome to the website of Congressman Josh Gottheimer” 弹层，遮挡正文；中间图仅缓存，未入库 |
| `block` | `b-gottheimer-release-raw.png`（已删除） | 源 `gottheimer-release`，块 24–30，框 [24,1014,1376,2602]，原计划 1352×1588 | **作废**：弹层覆盖提案人引语，不可用作批注底图；已删除该图与 `sources/text-layer/b-gottheimer-release-raw.tsv`，仅保留 `b-shots-log.jsonl` 两条记录。改以 OSAI 追踪页截图 `images/b-osai-tracker-raw.png` 作备选；新闻稿引语以 `b-gottheimer-release-wayback.txt` 文字存档为准 |

- **最终 6 张入库底图**（均在 `docs/2612/1226/images/`，均为原始页面截图/裁切或同页两段拼接，未改字、未重排、未使用社交频道页面）：
  - `b-trace-registration-raw.png` 222,507 B（1228×1476，159 词）——首选：登记义务 (a) 与字段。
  - `b-trace-derived-raw.png` 46,571 B（1160×263，30 词）——备选：`derived from` 定义。
  - `b-trace-penalty-raw.png` 62,010 B（1151×447，43 词）——备选：5 万/1 万美元罚则。
  - `b-trace-retention-raw.png` 40,132 B（1152×263，32 词）——备选：账户最后访问后 2 年删除。
  - `b-trace-feoc-raw.png` 45,428 B（1136×263，33 词）——备选：FEOC 交叉引用。
  - `b-osai-tracker-raw.png` 464,711 B（1360×1844，225 词）——备选：OSAI 立场页（ advocacy，不是法案文本；拼接上下两段，中间有同色间隔条）。
- **底图口径**：5 张法案图为 govinfo 官方 HTML 文本页在本机 Chrome 的渲染截图（不是 PDF 扫描件，也不是国会官网 congress.gov 页面；congress.gov 403 未绕过）；OSAI 图为该组织政策追踪页的渲染截图，只证明 OSAI 的立场与页面自述，不能作为法条或官方状态依据。
- **视觉复核**：6 张最终图均逐张用 Read 打开检查，文字完整、无截断、无上一行残字、无弹层遮挡；文字层与画面逐项核对。作废的 Gottheimer 图因弹层遮挡未通过复核，已删除。
- 中间页/缓存位于 `$TMPDIR/barking-shot/26121226-b/`（不在仓库内），包括 `govinfo-hr11301*.png`、`osaidefense-hr11301*.png`、`gottheimer-release.png` 等 60 个文件。

## 四、派生文件

- `sources/text-layer/b-trace-registration-raw.tsv`（159 词）、`b-trace-derived-raw.tsv`（30 词）、`b-trace-penalty-raw.tsv`（43 词）、`b-trace-retention-raw.tsv`（32 词）、`b-trace-feoc-raw.tsv`（33 词）、`b-osai-tracker-raw.tsv`（225 词）：随 `block` / `stack` 写出的文字层，绑定像素，供复核与卡片批注引用。
- `b-list.tsv`（3 条）、`b-list2.tsv`（8 条）、`b-list3.tsv`（6 条）、`b-list4.tsv`（1 条）、`b-list5.tsv`（5 条）：`fetch` 输入清单，每条 `name<TAB>url`，`name` 不含组前缀；生成的存档统一加 `b-` 前缀。
- `b-digest.md`：`barking digest docs/2612/1226 b "TRACE Act;11301;Gottheimer;Moolenaar" "foreign entity of concern;derived from;fine-tuning;distilling;merging;quantizing" "50,000;10,000;2 years;30 days;10 business days" --brief` 生成；目录时间 `2026-12-28T00:24:24+08:00`，17 份文本、3 组关键词、累计命中 159 行，11,011 B / 128 行。仅为子串命中索引，不当作否定证据。
- `b-heat1.json`（首次快照 00:11:26，仅 4 词 + Reddit 报错）与 `b-heat.json`（最终快照 00:16:43，8 词 + 5 个 `--item` + Reddit 报错）；`b-hn-51068225.json`、`b-hn-51070257.json`、`b-hn-51063411.json`、`b-hn-50852005.json`、`b-hn-50911093.json`：HN 原帖/Algolia item 原始 JSON。
- `b-billstatus-119hr11301.xml`：govinfo BILLSTATUS XML，直接保存为 `.xml`；`barking fetch` 对 `text/xml` 不生成 `.txt`，因此无同名 `.txt`，不是抓取失败。
- **过程更正（透明记录）**：首次 `fetch` 时前三条清单误把 `b-` 写进 `name`，工具按“前缀 + name”输出成 `b-b-*` 文件；已改为标准 `b-*` 文件名，并手工把 `b-fetch-log.jsonl` 前三条的 `name`、`outputs` 字段中的重复前缀改正（时间、URL、HTTP 状态、字节数、sha256、result、reason 均未改），同时修正 `b-list.tsv` 的 `name`。其余 20 条日志未动。

## 五、失败与未完成

- **抓取失败（均未绕过）**：
  - `congress.gov` 法案页 403（Cloudflare `cf-mitigated: challenge`，含 `_cf_chl_opt`），只存到质询 HTML；法案身份与状态改用 govinfo 法案原文 + BILLSTATUS XML 交叉确认。
  - `thenewstack.io` 文章 403（Cloudflare 质询），未取得正文，未用于结论。
  - `globenewswire.com` 的 OSAI 启动新闻稿 403，未取得原文；OSAI 背景只引其官网、追踪页、新闻页与 Biometric Update（L4）转述。
  - `gottheimer.house.gov` 提案人新闻稿实网 404，改用 Wayback 公开快照 `20261217035323`；属于存档副本而非实网当前页，已在 `evidence-b.md` 标注。
  - `uscode.house.gov` 法案条文查询 404（`final_url` 被截为 `view.xhtml`），改用 govinfo USCODE-2024 的 42 U.S.C. 18741 与 10 U.S.C. 4872 HTML。
  - `barking heat` 的 Reddit 搜索被重定向到登录页，返回 HTML 非 JSON，无 Reddit 数据；未登录、未改走其他接口。
  - `barking shot` 对 Gottheimer Wayback 快照页的两次尝试（页面 + 块裁切）均被固定欢迎弹层遮挡，判为作废；已删除 `images/b-gottheimer-release-raw.png` 与 `sources/text-layer/b-gottheimer-release-raw.tsv`，日志两条保留。
- **未完成/未独立核验**：
  - **参议院对应版本**：在官方 BILLSTATUS XML 与 OSAI 追踪页均未见；因 congress.gov 403 无法查全，不能断言绝对不存在，只能记“未找到一手来源”。
  - **微软云 KYC 倡议**：仅见 Biometric Update（L4，L248–250）转述，未取得微软一手声明，不作为法案或提案事实。
  - **提案人新闻稿中关于中国国家支持黑客、十余州水务系统、Google 首次全自动端到端网络攻击的说法**（`b-gottheimer-release-wayback.txt` L98）：仅记录为提案人主张，本组未独立核验。
  - **HN 评论内容**：仅保留快照分数、评论数与 item JSON 部分评论树，未逐条分析评论观点；50852005、50911093 等早前高热帖只存 JSON，未做正文分析。
  - **FFTF 行动页外链**：页面列举的 FIRE、Crypto Briefing 等二手链接未逐一抓取。
  - **法案后续状态**：BILLSTATUS XML `updateDate` 为 2026-12-16T22:30:41Z，只反映该 XML 抓取时记录；此后是否有新行动因 congress.gov 403 未查，不声称“截至目前只有这些行动”。
  - **42 U.S.C. 18741(a)(5)(E) 中 “the Secretary” 的具体官员**：该条本身未在本组抓取的节选中定义，法案 (f)(14) 的“商务部长”不能直接套用；已在 `evidence-b.md` B6 标注为待核歧义。
  - **daily-scan 查重**：只核对本地 `docs/2612/1226/daily-scan.md`（无 TRACE/11301/Gottheimer/Moolenaar/OSAI/KYC/实名命中）；未核对 `daily-scan.md` 之外的历史台账或其他组文件。
  - **未做的其它核查**：`thenewstack` 403 文章内容、Gottheimer 新闻稿实网现况、OSAI tracker 其他条目（Frontier Model Visibility Act、S. 2938）是否含 KYC 条款、`b-govinfo-hr11301-ih-pdf.txt` 与 HTML 全文的逐字差异核对。

## 六、待清理的临时文件（均在仓库外）

- `/tmp/barking-1226/gottheimer-home.html`（75,481 B）、`/tmp/barking-1226/list1.tsv`（294 B）。
- `$TMPDIR/barking-shot/26121226-b/`（本机 `TMPDIR=/var/folders/hp/f92qcy13vl60r97clcqkv8w0000gn/T/`）：`barking shot` 缓存中间页及文字层共 60 个文件，包括 `govinfo-hr11301*.png`、`osaidefense-hr11301*.png`、`gottheimer-release.png`（1,156,148 B，超 1 MiB，未入库）及其 `.blocks.tsv`/`.words.tsv`/`.lines.tsv`/`.tool.txt`/`-chrome.log`。属工具缓存，可整体删除。
- 已删除的仓库内作废文件：`docs/2612/1226/images/b-gottheimer-release-raw.png`、`docs/2612/1226/sources/text-layer/b-gottheimer-release-raw.tsv`（弹层遮挡，作废）；`b-shots-log.jsonl` 保留对应两条记录以备审计。
