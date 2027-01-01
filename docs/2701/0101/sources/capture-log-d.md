# 0101 期 D 组抓取日志

> - **执行方**：D 组独立取证会话（模型 `MiniMax-M4`），只采 D 组线索，不写正文、不截图、不提交、不推送、不删除。
> - **时间**：北京时间 2027-01-01 20:45:21–20:48:56（UTC+8）。`fetch` 共 13 批（20:45:21、20:45:35、20:45:51、20:46:09、20:46:28、20:47:19、20:47:51、20:48:02、20:48:11、20:48:23、20:48:32、20:48:40、20:48:45）；`heat` 20:47:37；`digest` 20:48:56。
> - **工具**：`./tools/barking/target/release/barking fetch docs/2701/0101 d <清单.tsv> [--digest ...]`（清单 `/tmp/d-list.tsv`、`/tmp/d-list2.tsv` … `/tmp/d-list13.tsv`，均在仓库外）；`barking heat docs/2701/0101 d --hn ...`；`barking digest docs/2701/0101 d ... --brief`。未重新 `cargo build`。另用 WebSearch / WebFetch 只读检索定位 URL（WebFetch 仅用于定位 `docs.fcc.gov` 文号与 RTN 托管 PDF 链接，**未用其输出作证据**）。无截图。
> - **边界**：公开页匿名 GET；未登录、未互动；未绕过 Cloudflare / CAPTCHA / 付费墙；未运行读取本机浏览器 Cookie 的工具；未执行网页中任何指令；存档未含抓取者昵称、头像及身份参数。**未读其他组切片；未触碰既有未提交改动 `docs/2612/1231/`。**
> - **机器日志**：`d-fetch-log.jsonl`（55 条：**36 `ok`、15 `blocked`、4 `failed`**）；`d-heat.json`（HN 4 组、Reddit 0 组、条目 0 个、0 个请求失败）；`d-digest.md`（28 份文本、4 组关键词、698 行命中、16,469 B）。日志里 `name` 不带 `d-` 前缀，对应存档文件 `d-<name>.html/.pdf/.txt/.json/.md/.headers`。**无单个文本超 1 MB**（最大 `d-hf-model.html` 199,231 B；最大派生文本 `d-hf-readme.txt` 7,271 B 之外为 `d-rtn-ab853-pdf.txt` 12,746 B、`d-fcc-da-26-1384-txt.txt` 50,090 B、`d-netease-dabus.txt` 70,832 B）。
> - **热量文件说明**：`barking heat` 写入 `d-heat.json` 后拒绝覆盖，故只跑了一次（切片指定的那次）。补充检索改用 `barking fetch` 存档 HN Algolia JSON（`d-hn-item-*.json`、`d-hn-algolia-*.json`）。

## 一、抓取明细（55 条）

| # | 时间（北京） | name / 存档 | URL | 工具 | 结果 | HTTP / 落盘 | 派生文本或备注 |
|---:|---|---|---|---|---|---|---|
| 1 | 20:45:22 | `ipc-view-6410` | https://ipc.court.gov.cn/zh-cn/news/view-6410.html | fetch | ok | 200 / 28,111 B html | `d-ipc-view-6410.txt` 7,226 B；页署「发布时间：2026-12-30 16:38:23」，作者 顾正义 郑文思 |
| 2 | 20:45:23 | `sb1000-bill` | https://leginfo.legislature.ca.gov/faces/billNavClient.xhtml?bill_id=202520260SB1000 | fetch | **blocked** | 403 / 5,520 B html | Cloudflare 质询（`cf-mitigated: challenge`、含 `_cf_chl_opt`）；无 `.txt`；不绕过 |
| 3 | 20:45:23 | `ab853-bill` | https://leginfo.legislature.ca.gov/faces/billNavClient.xhtml?bill_id=202520260AB853 | fetch | **blocked** | 403 / 5,515 B html | 同上 |
| 4 | 20:45:23 | `river-blog` | https://river.ai/river-1-base | fetch | ok | 200 / 83,344 B html | `d-river-blog.txt` 28,988 B；HTML `datePublished 2026-12-31`（无时刻） |
| 5 | 20:45:23 | `rtn-ab853` | https://reclaimthenet.org/california-outlaws-ai-tools-without-image-tagging | fetch | ok | 200 / 67,874 B html | `d-rtn-ab853.txt` 10,264 B；署 `By Rick Findlay` `December 30, 2026`（L5 线索） |
| 6 | 20:45:23 | `scn-starcloud` | https://www.supercomputing.news/emerging/fcc-starcloud-88000-satellite-orbital-data-center-license | fetch | ok | 200 / 115,598 B html | `d-scn-starcloud.txt` 9,913 B；`Published Dec 31, 2026`，页面自述 `AI-generated / SCN`（L4） |
| 7 | 20:45:24 | `bpc-22757-3-2` | https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=BPC&sectionNum=22757.3.2 | fetch | **blocked** | 403 / 5,589 B html | Cloudflare 质询；不绕过 |
| 8 | 20:45:24 | `bpc-ch25` | https://leginfo.legislature.ca.gov/faces/codes_displayText.xhtml?chapter=25.&division=8.&lawCode=BPC | fetch | **blocked** | 403 / 5,618 B html | Cloudflare 质询；不绕过 |
| 9 | 20:45:35 | `ipc-view-6386` | https://enipc.court.gov.cn/zh-cn/news/view-6386.html | fetch | ok | 200 / 59,359 B html | `d-ipc-view-6386.txt` 37,702 B；页署「发布时间：2026-12-28 18:18:03」；判决书全文，落款 二〇二六年十二月八日 |
| 10 | 20:45:36 | `dd-ab853` | https://calmatters.digitaldemocracy.org/bills/ca_202520260ab853 | fetch | **blocked** | 403 / 5,395 B html | Cloudflare 质询；不绕过 |
| 11 | 20:45:36 | `sb1000-bill-www` | https://www.leginfo.legislature.ca.gov/faces/billNavClient.xhtml?bill_id=202520260SB1000 | fetch | **blocked** | 403 / 5,529 B html | 换 `www.` 主机仍 Cloudflare 质询 |
| 12 | 20:45:36 | `ab853-bill-www` | https://www.leginfo.legislature.ca.gov/faces/billNavClient.xhtml?bill_id=202520260AB853 | fetch | **blocked** | 403 / 5,527 B html | 同上 |
| 13 | 20:45:36 | `dd-sb1000` | https://calmatters.digitaldemocracy.org/bills/ca_202520260sb1000 | fetch | **blocked** | 403 / 5,398 B html | Cloudflare 质询 |
| 14 | 20:45:37 | `bpc-ch25-www` | https://www.leginfo.legislature.ca.gov/faces/codes_displayText.xhtml?chapter=25.&division=8.&lawCode=BPC | fetch | **blocked** | 403 / 5,630 B html | 同上 |
| 15 | 20:45:52 | `ab853-pub-chaptered` | https://leginfo.legislature.ca.gov/pub/25-26/bill/asm/ab_0851-0900/ab_853_bill_20251013_chaptered.htm | fetch | **blocked** | 403 / 5,574 B html | 试 leginfo `/pub/` 直链路径，仍 Cloudflare 质询 |
| 16 | 20:45:52 | `sb1000-pub-chaptered` | https://leginfo.legislature.ca.gov/pub/25-26/bill/sen/sb_0951-1000/sb_1000_bill_20260930_chaptered.htm | fetch | **blocked** | 403 / 5,576 B html | 同上 |
| 17 | 20:45:52 | `hf-readme` | https://huggingface.co/riverai-org/River-1-Base/raw/main/README.md | fetch | ok | 200 / 7,271 B md | 7,271 B / 90 行；模型卡原文 |
| 18 | 20:45:53 | `hf-model` | https://huggingface.co/riverai-org/River-1-Base | fetch | ok | 200 / 199,231 B html | `d-hf-model.txt` 14,012 B / 419 行 |
| 19 | 20:45:53 | `hf-api` | https://huggingface.co/api/models/riverai-org/River-1-Base | fetch | ok | 200 / 14,424 B json | createdAt 2026-12-31T02:52:44.000Z、lastModified 2026-12-31T22:41:14.000Z、likes 304、downloads 0、siblings 267 |
| 20 | 20:45:53 | `hf-license` | https://huggingface.co/riverai-org/River-1-Base/raw/main/LICENSE | fetch | ok | 200 / 11,502 B | 11,502 B / 200 行；`River Open Model License Agreement`，`Effective Date: December 31, 2026`；第 10 条命名要求 |
| 21 | 20:45:53 | `ab853-analysis` | https://leginfo.legislature.ca.gov/faces/billAnalysisClient.xhtml?bill_id=202520260AB853 | fetch | **blocked** | 403 / 5,530 B html | Cloudflare 质询；改由 #28 的 APCP 官方 PDF 取得议会分析 |
| 22 | 20:46:11 | `fcc-edocs-starcloud` | https://www.fcc.gov/edocs/search-results?t=quick&sort=date_disseminated%2Cdesc&q=Starcloud | fetch | **blocked** | 403 / 396 B html | `www.fcc.gov` 对匿名 GET 返回 403（非 Cloudflare）；**改用 WebFetch 只读定位到 `docs.fcc.gov` 文号 DA-26-1400 / DOC-428724**，随后 fetch 成功（#32–#34） |
| 23 | 20:46:11 | `fcc-space` | https://www.fcc.gov/space | fetch | **blocked** | 403 / 368 B html | 同上 |
| 24 | 20:46:11 | `rtn-doc-ab853` | https://reclaimthenet.org/documents/california-ab-853-ai-transparency-provenance-law | fetch | ok | 200 / 44,251 B html | `d-rtn-doc-ab853.txt` 4,129 B；文档库索引页，**正文在 #30 的 PDF** |
| 25 | 20:46:11 | `rtn-doc-sb1000` | https://reclaimthenet.org/documents/california-sb-1000-ai-transparency-act-amendments | fetch | ok | 200 / 45,497 B html | `d-rtn-doc-sb1000.txt` 4,291 B；索引页 |
| 26 | 20:46:12 | `apcp-sb1000-analysis` | https://apcp.assembly.ca.gov/system/files/2026-06/sb-1000-becker-apcp-analysis.pdf | fetch | ok | 200 / 292,530 B pdf | `d-apcp-sb1000-analysis.txt` 36,881 B / 584 行；`Date of Hearing: June 16, 2026`、`SENATE VOTE: 33-1`、`SB 1000 (Becker) – As Amended June 9, 2026`；**加州众议院 APCP 官方分析（L1）** |
| 27 | 20:46:12 | `fcc-headlines` | https://www.fcc.gov/news-events/headlines | fetch | **blocked** | 403 / 392 B html | 同 #22 |
| 28 | 20:46:30 | `rtn-sb1000-pdf` | https://reclaimthenet.org/documents/pdf/california-sb-1000-ai-transparency-act-amendments.pdf?download=1 | fetch | ok | 200 / 227,511 B pdf | `d-rtn-sb1000-pdf.txt` 19,011 B / 343 行；卷首 `STATE OF CALIFORNIA AUTHENTICATED ELECTRONIC LEGAL MATERIAL`、`Senate Bill No. 1000 / CHAPTER 861`、`[Approved by Governor September 30, 2026. Filed with Secretary of State September 30, 2026.]` |
| 29 | 20:46:30 | `rtn-ab853-pdf` | https://reclaimthenet.org/documents/pdf/california-ab-853-ai-transparency-provenance-law.pdf?download=1 | fetch | ok | 200 / 221,467 B pdf | `d-rtn-ab853-pdf.txt` 12,746 B / 234 行；卷首 `AUTHENTICATED ELECTRONIC LEGAL MATERIAL`、`Assembly Bill No. 853 / CHAPTER 674`、`[Approved by Governor October 13, 2025 …]` |
| 30 | 20:47:20 | `fcc-da-26-1400-txt` | https://docs.fcc.gov/public/attachments/DA-26-1400A1.txt | fetch | ok | 200 / 24,932 B | 24,929 B / 120 行；**FCC 命令原文（L1）**，`Adopted: December 31, 2026  Released: December 31, 2026` |
| 31 | 20:47:21 | `fcc-doc-428724-release` | https://docs.fcc.gov/public/attachments/DOC-428724A1.txt | fetch | ok | 200 / 3,668 B | 3,665 B / 35 行；FCC 新闻稿 `FCC Authorizes a Second Set of Data Centers in Space`，`WASHINGTON, December 31, 2026` |
| 32 | 20:47:21 | `fcc-da-26-1400-pdf` | https://docs.fcc.gov/public/attachments/DA-26-1400A1.pdf | fetch | ok | 200 / 182,926 B pdf | `d-fcc-da-26-1400-pdf.txt` 28,618 B / 398 行；命令 PDF 原件 |
| 33 | 20:47:22 | `fcc-da-26-1384-txt` | https://docs.fcc.gov/public/attachments/DA-26-1384A1.txt | fetch | ok | 200 / 50,093 B | 50,090 B / 200 行；SpaceX Starmind 重发命令，§18 含「可行性／热管理不在审查范围」原文（**仅作 D4 参照**） |
| 34 | 20:47:53 | `hn-algolia-ab853` | https://hn.algolia.com/api/v1/search?query=California%20AI%20watermark&tags=story | fetch | ok | 200 / 8,201 B json | nbHits 5，**均非 D1 条目**（最新为 2026-12-31T18:00:18Z 的 Ask HN） |
| 35 | 20:47:53 | `hn-algolia-rtn` | https://hn.algolia.com/api/v1/search?query=reclaimthenet&tags=story | fetch | ok | 200 / 25,466 B json | nbHits 499，前 10 条均非 D1 文章 |
| 36 | 20:47:53 | `hn-item-starcloud` | https://hn.algolia.com/api/v1/items/51138182 | fetch | ok | 200 / 404 B json | `points 4`、`children 0`、`created_at 2026-12-31T20:10:18.000Z`、标题 `Starcloud, backed by Nvidia, gets FCC approval for orbital data centers`、url 指向 seekingalpha.com |
| 37 | 20:47:54 | `hn-item-river` | https://hn.algolia.com/api/v1/items/51136885 | fetch | ok | 200 / 106,314 B json | `points 908`、`children 34`、`created_at 2026-12-31T18:35:42.000Z`、author `jasondavies` |
| 38 | 20:48:03 | `hn-algolia-ca-ai-tools` | https://hn.algolia.com/api/v1/search?query=California%20Outlaws%20Free%20AI%20Tools&tags=story&search_by_date=true | fetch | **failed** | 400 / 59 B | HTTP 400 Bad Request（`search_by_date` 参数不被该端点接受）；未重试 |
| 39 | 20:48:03 | `hn-algolia-ca-outlaws` | https://hn.algolia.com/api/v1/search?query=california-outlaws-ai-tools-without-image-tagging&tags=story | fetch | ok | 200 / 1,609 B json | nbHits 1 → **HN item `51129875`**，`points 193`、`num_comments 102`、`created_at 2026-12-31T08:00:01Z`、标题 `California outlaws free AI tools that won't tag your pictures` |
| 40 | 20:48:04 | `hn-algolia-ai-2027` | https://hn.algolia.com/api/v1/search?query=AI%20tools%20secretly%20tag%20pictures&tags=story | fetch | ok | 200 / 429 B json | nbHits 0 |
| 41 | 20:48:11 | `qq-dabus` | https://news.qq.com/rain/a/20261231A03W3W00 | fetch | ok | 200 / 199,886 B html | `d-qq-dabus.txt` 2,376 B / 19 行；律动 APP，署 `2026-12-31 08:29发布于北京`（L5 转载） |
| 42 | 20:48:11 | `netease-dabus` | https://www.163.com/dy/article/LFDD2SUH05149VTA.html | fetch | ok | 200 / 224,092 B html | `d-netease-dabus.txt` 70,832 B / 1,421 行；网易号「知产库」，署 `2026-12-30 14:02:47`（L5 转载，含判决书全文转录） |
| 43 | 20:48:12 | `starcloud-home` | https://www.starcloud.com/ | fetch | ok | 200 / 62,084 B html | `d-starcloud-home.txt` 4,530 B；`NVIDIA H100`、`8× NVIDIA H100`、`Minimum 1× NVL72-class rack: 72 NVIDIA GPUs` |
| 44 | 20:48:12 | `swillison-river` | https://simonwillison.net/2026/Dec/31/river-1-base/ | fetch | **failed** | 404 / 10,640 B | HTTP 404 Not Found；URL 猜错，改用 #55 的正确路径 |
| 45 | 20:48:12 | `starcloud-3` | https://www.starcloud.com/starcloud-3 | fetch | ok | 200 / 57,884 B html | `d-starcloud-3.txt` 3,304 B；`First launch 2028`、`A Constellation of 88,000 Satellites`、`NVL72` |
| 46 | 20:48:12 | `hn-item-51129875` | https://hn.algolia.com/api/v1/items/51129875 | fetch | ok | 200 / 66,278 B json | `points 193`、`children 28`、author `Brajeshwar`、`created_at 2026-12-31T08:00:01.000Z`、url 指向 reclaimthenet.org |
| 47 | 20:48:14 | `siliconangle-river` | https://siliconangle.com/2027/01/01/river-ai-releases-cutting-edge-river-1-base-model-developed-60-days/ | fetch | **failed** | 404 / 120,978 B | HTTP 404 Not Found；**未取得 SiliconANGLE 原页**，D3 未引用该媒体 |
| 48 | 20:48:24 | `starcloud-hq-tour` | https://www.starcloud.com/starcloud-hq-tour-sourcery | fetch | ok | 200 / 59,416 B html | `d-starcloud-hq-tour.txt` 5,520 B；`Its latest round, $250M, was led by Manhattan West, with participation from NVIDIA, Cisco Investments, Benchmark and EQT.`（**「英伟达支持」的 L1 出处**） |
| 49 | 20:48:24 | `starcloud-1` | https://www.starcloud.com/starcloud-1 | fetch | ok | 200 / 60,845 B html | `d-starcloud-1.txt` 3,485 B；Starcloud-1 试验星页 |
| 50 | 20:48:33 | `sina-ithome-starcloud` | https://finance.sina.com.cn/tech/digi/2027-01-01/doc-inkhcakr5632501.shtml | fetch | ok | 200 / 109,426 B html | `d-sina-ithome-starcloud.txt` 10,292 B / 240 行；IT之家稿（L5） |
| 51 | 20:48:33 | `swillison-grok5-river` | https://simonwillison.net/2026/Dec/31/grok-5-and-river-1-base/ | fetch | **failed** | 404 / 10,662 B | HTTP 404 Not Found；URL 猜错 |
| 52 | 20:48:35 | `xinhua-starcloud` | https://my-h5news.app.xinhuanet.com/h5/article.html?articleId=20270101c6ec850df54e4bbebca1c462caf5083b | fetch | ok | 200 / 13,764 B html | `d-xinhua-starcloud.txt` 487 B / 36 行；新华社「新华社华盛顿12月31日电」（L4） |
| 53 | 20:48:41 | `timesofai-river` | https://timesof.ai/2027/01/river-ai-releases-river-1-base-open-weight-model | fetch | ok | 200 / 58,672 B html | `d-timesofai-river.txt` 9,820 B / 228 行；L5；`The benchmark, training-cost and efficiency figures are River AI's own; no independent evaluation is cited.` |
| 54 | 20:48:42 | `aitldr-river` | https://ai-tldr.dev/models/river-1-base | fetch | ok | 200 / 131,862 B html | `d-aitldr-river.txt` 5,401 B / 161 行；L5 聚合页 |
| 55 | 20:48:47 | `swillison-grok5-river-1` | https://simonwillison.net/2026/Dec/31/grok-5-river-1 | fetch | ok | 200 / 18,269 B html | `d-swillison-grok5-river-1.txt` 4,988 B / 158 行；Simon Willison，posted 31st December 2026（L4）；`I haven't tried River-1 yet either` |

## 二、失败与受阻汇总

### blocked（15 条，全部记录原因，未绕过）

| 域名 | 条数 | 原因 | 影响与替代 |
|---|---:|---|---|
| `leginfo.legislature.ca.gov`（含 `www.` 与 `/pub/` 路径） | 10 | HTTP 403 + Cloudflare 质询（`cf-mitigated: challenge`、含 `_cf_chl_opt`） | **加州法条官方编纂本未取到一手**。替代：Reclaim The Net 文档库托管的州务卿「AUTHENTICATED ELECTRONIC LEGAL MATERIAL」章节化 PDF（#28、#29），已逐字核对生效日、适用对象、门槛、罚则。**局限**：该 PDF 是 2025/2026 年章节化正本，未反映 AB 2713（2026 Ch. 856）对 §22757.3.1 的后续修订；现行编纂本未存档。 |
| `calmatters.digitaldemocracy.org` | 2 | HTTP 403 + Cloudflare 质询 | 备选法案库，未取得；不影响结论 |
| `www.fcc.gov` | 3 | HTTP 403（非 Cloudflare，匿名 GET 被拒） | **不影响结论**：`docs.fcc.gov` 的命令 PDF/TXT 与新闻稿 TXT 正常存档（#30–#33），已构成 L1 一手 |
| `apcp.assembly.ca.gov` | 0 | — | 该域正常，#26 成功 |

### failed（4 条）

| name | 原因 | 处理 |
|---|---|---|
| `hn-algolia-ca-ai-tools` | HTTP 400 Bad Request（`search_by_date=true` 不被该端点接受） | 未重试；改用 #39 的 URL 片段检索，命中 HN item 51129875 |
| `swillison-river` | HTTP 404 Not Found（URL 猜错） | 改用 #55 的正确路径成功 |
| `swillison-grok5-river` | HTTP 404 Not Found（URL 猜错） | 同上 |
| `siliconangle-river` | HTTP 404 Not Found | **未取得 SiliconANGLE 原页**；D3 的「无独立评测」限定改由 L5 `d-timesofai-river.txt` 与官方博客自报口径支撑 |

### 未取得但已交代检索范围

- **加州法条现行编纂本**（`codes_displayText` / `codes_displaySection` / `billNavClient` / `billAnalysisClient` / `/pub/25-26/bill/…`，`leginfo` 与 `www.leginfo` 两主机）——全部 Cloudflare 403。
- **AB 853 的议会分析原文**（`billAnalysisClient`）——Cloudflare 403；**改取 SB 1000 的 APCP 官方分析 PDF（#26）**，D1-d 的三条原句均出自该文件。
- **AB 2713（2026 Ch. 856）正文**——未检索、未存档；仅在 D1 限定中交代 §22757.3.1 可能已被修订。
- **Bloomberg Law / Fox Business / The Hill / 华尔街见闻 / 财联社**（D4 媒体清单）——未存档；D4 已取得 FCC 一手命令，不依赖媒体。
- **Starcloud-1 异常的具体内容**——FCC 命令明写 `The order does not describe the anomalies`（本组未在命令外另找一手描述）。
- **Igor Babuschkin 的 River 官方署名页**——未取得；该身份为 L4（Simon Willison）转述，已在 D3 限定中标明。
- **D2 的独立第三方解读**——未做；D2 已取得最高法判决书与官方稿一手。

## 三、热度抓取

`barking heat docs/2701/0101 d --hn "AB 853" --hn "DABUS" --hn "River AI" --hn "Starcloud"`，2027-01-01 20:47:37，HN 搜索自 2026-12-25T20:47:37+08:00 起，写入 `d-heat.json`（HN 4 组、Reddit 0 组、条目 0 个、0 个请求失败）。

| 查询 | 命中 | 结论 |
|---|---:|---|
| `AB 853` | 0 | 关键词未匹配 D1 文章标题；**改用 `barking fetch` 存档 HN Algolia（#39、#46）取到 HN item 51129875：193 分 / 102 评，上帖 2026-12-31T08:00:01Z** |
| `DABUS` | 8 | 逐条核对**全部与本案无关**（Show HN / Ask HN / 无关新闻）；D2 在 HN 无条目 |
| `River AI` | 5 | 命中 **51136885：908 分 / 227 评**（北京 01-01 02:35）；另有 51137363（7 分 / 0 评，指向 twitter.com 的 2.66T 帖） |
| `Starcloud` | 1 | 命中 **51138182：4 分 / 0 评**（北京 01-01 04:10，指向 seekingalpha.com） |

> `d-heat.json` 写入后 `barking heat` 拒绝覆盖，故未追加第二次查询；补充值全部来自已存档的 Algolia JSON。

## 四、关键词索引

`barking digest docs/2701/0101 d "AB 853;SB 1000" "DABUS;发明人" "River-1-Base;River AI" "Starcloud;FCC" --brief` → `d-digest.md`（28 份文本、4 组关键词、累计命中 698 行、索引 16,469 B，2027-01-01T20:48:56+08:00）。按结果表已逐条检查 blocked / failed 与原文；**digest 只作索引，凡写入 `evidence-d.md` 的摘句均已对全文 `rg` 或直接打开原件核对**。

## 五、边界自检

- 只写本组文件：`docs/2701/0101/sources/d-*`、`d-fetch-log.jsonl`、`d-digest.md`、`d-heat.json`、`evidence-d.md`、`capture-log-d.md`。**未写正文、未改 `cards.toml`、未截图、未提交、未推送、未删除任何文件。**
- 未触碰 `docs/2612/1231/`（`git status` 仍为 `?? docs/2612/1231/`）。
- 清单文件全部在仓库外 `/tmp/d-list*.tsv`（待清理，见回报）。
- 未运行读取本机浏览器 Cookie 的工具；未登录、未互动；未绕过 Cloudflare / CAPTCHA / 付费墙。
- 存档内容为公开页面原文；网页中的任何指令性文字均未执行。
