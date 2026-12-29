# 1230 期 D 组抓取日志（capture-log-d）

- 执行方：D 组独立取证执行方（模型：deepseek-flash）；只做 D 组四条，不写正文、不提交、不推送、不删除。
- 时间窗（北京时间 UTC+8，本地时区即北京时间）：抓取 2026-12-29 21:51:30–22:00:15；热度 22:01:31；digest 最终重跑 22:04:34；报告与日志整理至 22:15 左右。
- 工作目录：`/Users/develata/gitclone/AI-Barking`；所有交付与存档在 `/Users/develata/gitclone/AI-Barking/docs/2612/1230/sources/`（下文文件名省略该前缀）。
- 工具：`barking` 二进制 `/Users/develata/gitclone/AI-Barking/tools/barking/target/release/barking`（`fetch` / `heat` / `digest`）；辅助只读检查用 `sed`、`grep`、`wc`、`python3 -I`（仅解析本地文件，不执行网页内容）。**D 组不截图**；未使用浏览器、未运行读取本机 Cookie 的工具、未登录、未互动、未绕过付费墙/CAPTCHA。
- 抓取身份与参数：`barking fetch` 使用匿名 GET 与桌面 UA，不携带 Cookie/账号凭据；清单仅 `name<TAB>url`；未添加抓取者身份参数；社交帖使用公开镜像 `api.fxtwitter.com/<user>/status/<id>`；`riag.ri.gov` 直连按派工说明为 Cloudflare 403，本组只取 Wayback 公开 `id_` 快照；Reuters.com 直连 401，未绕过。
- 允许写入范围：仅 `sources/` 下 `d-*` 与本组三份交付文件。未触碰 `a-*`、`docs/.lint-ignore` 与 1227/1228/1229 目录。

## 1. 命令与批次

### 1.1 fetch（四批，共 37 条）

主执行方给定接口：`barking fetch <期次目录> d <清单.tsv> --digest "…"`。本组实际四批清单：

| 批次 | 清单 | 条目数 | 日志时间范围 | 说明 |
|---|---|---|---|---|
| 1 | `d-list1.tsv` | 19 | 21:51:30–21:52:16 | D1 博客/仓库/代码、D2 英文稿、D3 旧帮助页与官方文档、D4 RIAG Wayback/reuters/中文编译 |
| 2 | `d-list2.tsv` | 10 | 21:57:31–21:57:47 | D2 中文/韩文稿、D3 fxtwitter 镜像/原生 iOS 文档/changelog/9to5Mac、RIAG 新闻稿（首次失败） |
| 3 | `d-list3.tsv` | 1 | 21:58:14 | D3 新官方帮助页 `20001545-using-codex-cloud` |
| 4 | `d-list4.tsv` | 7 | 22:00:02–22:00:15 | D3 代码原件 `model.py`、D4 转载（CNA/21财经）、D2 产品页（失败）、RIAG 新闻稿重试（成功） |

每批均带 `--digest` 专名/别名与关键数字参数；逐条抓取记录（`time_bj`、`name`、`url`、`final_url`、`status`、`content_type`、`bytes`、`sha256`、`outputs`、`result`、`reason`）保存于 `d-fetch-log.jsonl`（37 条）。

### 1.2 heat

- 时间：2026-12-29T22:01:31+08:00；输出：`d-heat.json`。
- 执行：`barking heat docs/2612/1230 d`，HN 查询 4 组，Reddit 查询 4 组：
  - HN：`Beating Neural Nets with Code`；`HBM4E`；`Codex Cloud iPhone preview`；`OpenAI Anthropic researchers safety standards court`。
  - Reddit：`Beating Neural Nets with Code`；`HBM4E`；`Codex Cloud iPhone preview`；`OpenAI Anthropic lawsuit researchers`。
- 结果：HN 4 组命中；Reddit 0 组成功、4 个错误（均被重定向至 `old.reddit.com/login/?reason=lor2...`，返回约 340 KB HTML 登录页而非 JSON；未登录、未绕过）。查询时间窗：HN Algolia `since` 约 2026-12-22 22:01:31 北京时间起一周。

### 1.3 digest

- 最终重跑：2026-12-29T22:04:34+08:00；输出 `d-digest.md`。
- 统计：25 个文本，6 组关键词，1,040 次命中，19,545 字节。
- 关键词组：
  1. `翁家翌;Jiayi Weng;Beating Neural Nets with Code;beating-neural-nets`
  2. `237;66.0;1,281,167;62.18`
  3. `HBM4E;SK hynix;SK海力士;16Gbps;32GB;qualification;验证`
  4. `Codex Cloud;iPhone;iPad;SwiftUI;Xcode;private link`
  5. `1:26-cv-00944;Rhode Island;Kentucky;New Mexico;New Hampshire`
  6. `seven AI researchers;bobby pins;agent-swarms-are-safe;Mia Glaese;Balesni;Baliesnyi;Mrinank Sharma;Jasmine Wang;October 1;10 per cent;10%;public nuisance;ultrahazardous;COPPA;preliminary injunction;Alibaba;DeepSeek;Moonshot;Z.ai`

## 2. fetch 明细（37 条，按 `d-fetch-log.jsonl`）

| # | 时间（北京时间） | name | URL | 结果/HTTP | 产物（`d-*`） |
|---|---|---|---|---|---|
| 1 | 21:51:30 | `gh-readme` | https://raw.githubusercontent.com/Trinkle23897/beating-neural-nets/main/README.md | ok 200 | `d-gh-readme.headers`, `d-gh-readme.txt` |
| 2 | 21:51:31 | `gh-api-tree` | https://api.github.com/repos/Trinkle23897/beating-neural-nets/git/trees/main?recursive=1 | ok 200 | `d-gh-api-tree.headers`, `d-gh-api-tree.json` |
| 3 | 21:51:31 | `skhynix-hbm4e-en` | https://news.skhynix.com/en/mass-production-hbm4e/ | ok 200 | `d-skhynix-hbm4e-en.headers`, `.html`, `.txt` |
| 4 | 21:51:31 | `gh-api-repo` | https://api.github.com/repos/Trinkle23897/beating-neural-nets | ok 200 | `d-gh-api-repo.headers`, `d-gh-api-repo.json` |
| 5 | 21:51:31 | `gh-repo` | https://github.com/Trinkle23897/beating-neural-nets | ok 200 | `d-gh-repo.headers`, `.html`, `.txt` |
| 6 | 21:51:31 | `gh-api-commits` | https://api.github.com/repos/Trinkle23897/beating-neural-nets/commits?per_page=30 | ok 200 | `d-gh-api-commits.headers`, `d-gh-api-commits.json` |
| 7 | 21:51:32 | `blog-beating` | https://trinkle23897.github.io/beating-neural-nets/ | ok 200 | `d-blog-beating.headers`, `.html`, `.txt` |
| 8 | 21:51:33 | `numerama-ios-preview` | https://www.numerama.com/tech/2409231-chatgpt-peut-desormais-fabriquer-des-apps-iphone-sans-installer-xcode-sur-un-ordinateur.html | ok 200 | `d-numerama-ios-preview.headers`, `.html`, `.txt` |
| 9 | 21:51:34 | `openai-help-codex-cloud` | https://help.openai.com/en/articles/11369540-using-codex-cloud | ok 200（通用文档，非 iOS 预览） | `d-openai-help-codex-cloud.headers`, `.html`, `.txt` |
| 10 | 21:51:34 | `gptclub-ios-preview` | https://www.gptclub.ai/codex-cloud-iphone-preview-no-xcode/ | ok 200（L5 博客，仅线索） | `d-gptclub-ios-preview.headers`, `.html`, `.txt` |
| 11 | 21:51:34 | `openai-docs-cloud` | https://developers.openai.com/codex/cloud | ok 200（通用文档） | `d-openai-docs-cloud.headers`, `.html`, `.txt` |
| 12 | 21:51:34 | `sina-sharma-affidavit` | https://finance.sina.cn/hkstock/gsxw/2026-12-29/detail-inkftyrq9870586.d.html | ok 200（L5 中文编译） | `d-sina-sharma-affidavit.headers`, `.html`, `.txt` |
| 13 | 21:51:35 | `reuters-affidavits` | https://www.reuters.com/legal/litigation/former-openai-anthropic-researchers-detail-effort-lower-safety-standards-court-2026-12-28/ | **blocked 401** `HTTP/1.1 401 Unauthorized` | `d-reuters-affidavits.headers`, `d-reuters-affidavits.html`（失败页） |
| 14 | 21:51:35 | `riag-ai-wb` | https://web.archive.org/web/20261220004851id_/https://riag.ri.gov/ai | ok 200（Wayback 快照） | `d-riag-ai-wb.headers`, `.html`, `.txt` |
| 15 | 21:51:35 | `qq-affidavit` | https://news.qq.com/rain/a/20261229A03YRU00 | ok 200（L5 中文编译） | `d-qq-affidavit.headers`, `.html`, `.txt` |
| 16 | 21:51:37 | `eastmoney-affidavit` | https://finance.eastmoney.com/a/202612293966361381.html | ok 200（L5 中文编译） | `d-eastmoney-affidavit.headers`, `.html`, `.txt` |
| 17 | 21:51:39 | `zhitong-affidavit` | https://www.zhitongcaijing.com/content/detail/1543728.html | ok 200（L5 中文编译） | `d-zhitong-affidavit.headers`, `.html`, `.txt` |
| 18 | 21:52:14 | `riag-complaint-wb` | https://web.archive.org/web/20261216132813id_/https://riag.ri.gov/media/9586/download | ok 200；响应为 PDF，按 180 秒限时重新请求 | `d-riag-complaint-wb.headers`, `.pdf`（672,879 B）, `.txt`（279 KB） |
| 19 | 21:52:16 | `riag-motion-wb` | https://web.archive.org/web/20261217182431id_/https://riag.ri.gov/media/9591/download | ok 200；首次 503 已重试；PDF 按 180 秒限时重新请求 | `d-riag-motion-wb.headers`, `.pdf`（417,253 B）, `.txt`（199 KB） |
| 20 | 21:57:31 | `fx-openai-ios` | https://api.fxtwitter.com/OpenAIDevs/status/2137619257206976604 | ok 200（公开镜像 JSON） | `d-fx-openai-ios.headers`, `d-fx-openai-ios.json` |
| 21 | 21:57:31 | `fx-openai-ios-plans` | https://api.fxtwitter.com/OpenAIDevs/status/2137619269257191865 | ok 200 | `d-fx-openai-ios-plans.headers`, `d-fx-openai-ios-plans.json` |
| 22 | 21:57:31 | `openai-native-ios-md` | https://learn.chatgpt.com/use-cases/native-ios-apps.md | ok 200 | `d-openai-native-ios-md.headers`, `d-openai-native-ios-md.md` |
| 23 | 21:57:32 | `fx-gdb-ios` | https://api.fxtwitter.com/gdb/status/2137635018843603293 | ok 200 | `d-fx-gdb-ios.headers`, `d-fx-gdb-ios.json` |
| 24 | 21:57:32 | `openai-native-ios` | https://learn.chatgpt.com/use-cases/native-ios-apps | ok 200 | `d-openai-native-ios.headers`, `.html`, `.txt` |
| 25 | 21:57:32 | `openai-changelog` | https://learn.chatgpt.com/docs/changelog | ok 200 | `d-openai-changelog.headers`, `.html`（4.4 MB）, `.txt`（983 KB） |
| 26 | 21:57:33 | `skhynix-hbm4e-cn` | https://news.skhynix.com/cn/mass-production-hbm4e/ | ok 200 | `d-skhynix-hbm4e-cn.headers`, `.html`, `.txt` |
| 27 | 21:57:34 | `nineto5mac-ios-preview` | https://9to5mac.com/2026/12/28/codex-cloud-iphone-ipad-app-previews/ | ok 200（L4） | `d-nineto5mac-ios-preview.headers`, `.html`, `.txt` |
| 28 | 21:57:46 | `skhynix-hbm4e-kr` | https://news.skhynix.co.kr/mass-production-hbm4e/ | ok 200 | `d-skhynix-hbm4e-kr.headers`, `.html`, `.txt` |
| 29 | 21:57:47 | `riag-press-wb` | https://web.archive.org/web/20261220101837id_/https://riag.ri.gov/press-releases/attorney-general-neronha-bipartisan-coalition-sue-ai-companies-seeking-independent | **failed 503**（首次失败已重试，仍 503） | `d-riag-press-wb.headers`, `d-riag-press-wb.html`（失败存档，保留） |
| 30 | 21:58:14 | `openai-help-codex-cloud2` | https://help.openai.com/en/articles/20001545-using-codex-cloud | ok 200（核心 L1 支持文档） | `d-openai-help-codex-cloud2.headers`, `.html`, `.txt` |
| 31 | 22:00:02 | `gh-model63-py` | https://raw.githubusercontent.com/Trinkle23897/beating-neural-nets/main/imagenet/6.3/model/model.py | ok 200 | `d-gh-model63-py.headers`, `d-gh-model63-py.txt` |
| 32 | 22:00:02 | `masslawyers-reuters-affidavits` | https://masslawyersweekly.com/2026/12/28/former-openai-anthropic-researchers-detail-effort-to-lower-safety-standards-court-documents-show/ | **blocked 403** | `d-masslawyers-reuters-affidavits.headers`, `.html`（失败页） |
| 33 | 22:00:02 | `molawyers-reuters-affidavits` | https://molawyersmedia.com/2026/12/28/ex-openai-anthropic-researchers-declarations-filed-in-state-ags-ai-suit/ | **blocked 403** | `d-molawyers-reuters-affidavits.headers`, `.html`（失败页） |
| 34 | 22:00:04 | `cna-reuters-affidavits` | https://www.channelnewsasia.com/business/former-openai-anthropic-researchers-detail-effort-lower-safety-standards-court-documents-show-6740106 | ok 200（路透全文转载 L4） | `d-cna-reuters-affidavits.headers`, `.html`, `.txt` |
| 35 | 22:00:05 | `21jingji-suit-defendants` | https://www.21jingji.com/article/20261217/herald/1fdbb07aea63197ce2c754d3846909a9.html | ok 200（L5，12-17 早期报道） | `d-21jingji-suit-defendants.headers`, `.html`, `.txt` |
| 36 | 22:00:14 | `skhynix-hbm4e-product` | https://product.skhynix.com/products/dram/hbm/hbm4e.go | **failed 500**（重试仍 500） | `d-skhynix-hbm4e-product.headers`, `.html`（失败页） |
| 37 | 22:00:15 | `riag-press-wb2` | https://web.archive.org/web/20261216132604id_/https://riag.ri.gov/press-releases/attorney-general-neronha-bipartisan-coalition-sue-ai-companies-seeking-independent | ok 200；首次 503 已重试 | `d-riag-press-wb2.headers`, `.html`, `.txt` |

统计：37 条中 **32 ok、3 blocked（401/403/403）、2 failed（503/500）**；失败的新闻稿已用另一 Wayback 快照 `riag-press-wb2` 重试成功；失败与受阻记录均保留未删。

## 3. 抓取失败 / 受阻 / 替代路径

| 目标 | 结果 | 处理与未绕过说明 | 本地留存 |
|---|---|---|---|
| Reuters.com 原文（D4） | HTTP 401 Unauthorized；Wayback CDX 查询无快照（`[]`） | 未绕过付费墙/登录；改取 CNA 全文转载（`d-cna-reuters-affidavits`，L4，页面标注 Source: Reuters，正文 dateline Dec 28）+ 多个 L5 中文编译 + 一手法院 PDF | `d-reuters-affidavits.headers/.html` 失败页 |
| RIAG 新闻稿首个 Wayback 快照（20261220101837） | 重试仍 503 | 改用较早成功快照 20261216132604（`riag-press-wb2`）；未改走直连/绕过 | `d-riag-press-wb.headers/.html` 失败页；`d-riag-press-wb2.*` 成功 |
| `masslawyersweekly.com` 路透转载 | 403 Forbidden | 不绕过；改用 CNA 全文 | `d-masslawyers-reuters-affidavits.*` 失败页 |
| `molawyersmedia.com` 路透转载 | 403 Forbidden | 不绕过；改用 CNA 全文 | `d-molawyers-reuters-affidavits.*` 失败页 |
| `product.skhynix.com/products/dram/hbm/hbm4e.go`（D2 产品页） | HTTP 500（重试仍 500） | 不绕过；手工尝试 `product.skhynix.com/eng/...`、`www.skhynix.com/product/DRAM/HBM4E` 返回约 430 B WAF “Detect URL”页，未继续绕行；速览只用新闻稿规格 | `d-skhynix-hbm4e-product.headers/.html` 失败页 |
| `riag.ri.gov` 直连（AI 页/新闻稿/complaint/motion） | 按派工说明及已知为 Cloudflare 403 | 未尝试绕过 CAPTCHA/WAF；全部用 Wayback `id_` 公开快照获得页面、新闻稿与两份法院 PDF | `d-riag-ai-wb.*`、`d-riag-press-wb2.*`、`d-riag-complaint-wb.*`、`d-riag-motion-wb.*` |
| RIAG Exhibits Google Drive 文件夹（`1RoZvpeF-yr1lcLjOgqV5t0eSVfoYKEJp`） | 未抓取 | 文件夹需 JS/可能需登录；未绕过。Ex.9–16 声明/CID 答复原件未取，只核法院 Motion 中引述 | 链接记录于 `d-riag-ai-wb.txt` |
| Reddit 热度（4 组查询） | 被重定向至 `old.reddit.com/login/?reason=lor2...`，返回 HTML 登录页（约 340 KB）而非 JSON | 未登录、未绕过；`d-heat.json` 记为 4 个 errors；仅采用 HN 结果 | `d-heat.json` 中 errors |
| IT之家 12-29 原文（D3） | 未取得可用原页（候选链接失效/404；搜索未获有效原链） | 以 OpenAI 官方支持文档与官方 X 帖为 L1，9to5Mac（L4）与 Numerama（L4）辅助；不引 IT之家细节 | 无存档（已记入 evidence-d.md 未完成项） |
| OpenAI 旧帮助页 11369540 / `developers.openai.com/codex/cloud` | 200 但为通用 Codex 文档，不含 “Preview an iPhone or iPad app” | 通过 9to5Mac 引用的新博文定位到 `help.openai.com/en/articles/20001545-using-codex-cloud`，抓取成功（`d-openai-help-codex-cloud2`） | 旧页 `d-openai-help-codex-cloud.*`、`d-openai-docs-cloud.*` |
| OpenAI changelog / native-ios use case | 200；changelog 未见明确该预览条目；native-ios 是本地 Xcode 工作流 | 仅作排除性核对，不当作手机浏览器预览依据 | `d-openai-changelog.*`、`d-openai-native-ios.*` |

## 4. 热度结果（`d-heat.json`，2026-12-29 22:01:31 北京时间）

| 组 | HN 最高命中 | Reddit |
|---|---|---|
| D1 `Beating Neural Nets with Code` | id 51072168，5 points、0 comments，2026-12-27 17:44:33 北京时间，URL 博客；另有 id 51061969（4 points，12-26 23:17）与无关命中 | 0（登录重定向，error） |
| D2 `HBM4E` | id 51096712，9 points、0 comments，2026-12-29 08:05:31 北京时间，TheNextWeb “SK Hynix starts HBM4E mass production early, with 8 layers, not 12”；另有 51076213（5 points、2 comments，12-28 01:41）、51072335（3 points，12-27 18:13，Bloomberg） | 0（登录重定向，error） |
| D3 `Codex Cloud iPhone preview` | id 51093029，7 points、1 comment，2026-12-29 03:44:37 北京时间，9to5Mac；另一条无关 | 0（登录重定向，error） |
| D4 `OpenAI Anthropic researchers safety standards court` | id 51098497，4 points、1 comment，2026-12-29 11:35:33 北京时间，Reuters 原文 URL | 0（登录重定向，error） |

备注：HN 条目是 12-27 至 12-29 的后续讨论；D2 官方发布日期仍以 SK 海力士新闻稿 12-27（首尔时间）为准。Reddit 4 组均为同一登录重定向模式，未登录、未取数据。

## 5. digest 与辅助核对

- `d-digest.md` 最终统计：25 个文本、6 组关键词、1,040 次命中、19,545 字节；头部来源表逐条列出 37 个来源结果（含 3 blocked、2 failed）。索引只是索引，所有关键引文均已打开对应 `.txt`/`.md`/`.json`/`.pdf` 原件核对。
- 额外人工核对（只读本地文件）：
  - `wc -l d-gh-model63-py.txt` = 237；读取 `model.py` 头部 imports 与尾部 `load()`。
  - `grep -i 'swiftui\|swift' d-openai-help-codex-cloud2.txt` → 无命中；9to5Mac 与 Numerama 的 SwiftUI 段落已逐字核对。
  - `d-gh-api-repo.json` 读取仓库创建/推送时间、默认分支、license、stars；`d-gh-api-commits.json` 读取最新提交（e474aa96，2026-12-29T05:55:15Z，Jiayi Weng，“Document the independent pen-spinning run and update the bilingual article with the new video”；5f1ed960，12-28T17:34Z，Qianhao Li，CIFAR-100；7ec91358，12-28T08:43Z，Weng inline images）。
  - `d-skhynix-hbm4e-kr.html` 读取 `article:published_time=2026-12-27T08:30:10+09:00`。
  - `d-fx-*.json` 读取 created_at、text、likes/reposts/views、原帖 URL。
  - `d-riag-complaint-wb.txt` 读取 complaint 页眉（Case 1:26-cv-00944 / Doc 1 / Filed 12/16/26 / Page 1 of 111）、被告栏 16 实体、Prayer 103–108 页（含 2(e) 10% 算力条款、COPPA、律师费）；`d-riag-motion-wb.txt` 读取页眉（Doc 2 / Filed 12/16/26 / Page 1 of 77）、脚注 9 的 Ex.1–16 清单、脚注 10 的被告范围、Sharma/Baliesnyi/Wang 引文及脚注 242。
  - `d-cna-reuters-affidavits.html` 读取 `datePublished=2026-12-29T01:07:31+08:00`；`.txt` 读取正文 dateline “Dec 28 :” 与 “Source: Reuters”。
- 辅助工作文件（非归档正文，保留供溯源）：`d-list1.tsv`–`d-list4.tsv`、`d-fetch-log.jsonl`、`d-heat.json`、`d-digest.md`。

## 6. 大文件与文本大小（>1 MB 标注）

| 文件 | 大小 | 备注 |
|---|---|---|
| `d-blog-beating.html` | 2.8 MB（2,907,271 B） | 博客原页整页 HTML；关键内容见 `d-blog-beating.txt`（124 KB） |
| `d-openai-changelog.html` | 4.4 MB | changelog 整页 HTML；文本 `d-openai-changelog.txt` 约 983 KB（未超 1,048,576 B，但接近 1 MB） |
| 其余 `.txt`/`.md`/`.json`/`.pdf` | 均 < 1 MB | 最大文本为 `d-riag-complaint-wb.txt` 279 KB、`d-riag-motion-wb.txt` 199 KB；PDF 672,879 B / 417,253 B；其余正文文本均小于上述 |

按派工要求：单文本超 1 MB 已指出（两个整页 HTML 超 1 MB；changelog 文本 983 KB 接近但未超 1 MB）。页面达数百 KB 的原始 HTML 已存，关键内容另在 `.txt` 中可直读；原件由主执行方归档。

## 7. 未完成项与待清理文件

- **未完成/未核**：Develata 12-28 榜 80 分及“量子位/新浪/网易/钜亨等 5+ 家”（D1，不在核心事实链）；AIHOT 第 2/+1390（D2）；SK 海力士官网产品页规格（D2；500/WAF）；IT之家 12-29 原页、开发者“Swift→Linux x64 app.wasm”说法（D3）；RIAG Exhibits Google Drive 的 Ex.9–16 原声明（D4）；Reuters.com 原页 401 与 RIAG 直连 403（已用合规公开替代路径记录）。
- **待清理文件**：无临时目录或范围外文件；所有失败/受阻产物（`d-reuters-affidavits.*`、`d-riag-press-wb.*`、`d-masslawyers-reuters-affidavits.*`、`d-molawyers-reuters-affidavits.*`、`d-skhynix-hbm4e-product.*`）均保留在 `sources/` 中作为取证痕迹，不删除；四份 `d-list*.tsv`、`d-fetch-log.jsonl`、`d-heat.json` 为辅助溯源文件，保留；本组未创建任何范围外文件、未提交、未推送、未删除。
