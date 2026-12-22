# 1221 期取证抓取与截图记录（B 组）

时间均为北京时间（UTC+8，本机时区）。入口使用预编译绝对路径二进制 `/Users/develata/gitclone/AI-Barking/tools/barking/target/release/barking`（记为 `$B`），全程未用 `cargo run`，避免与并行 A/C 组抢编译锁。原始抓取日志：`b-fetch-log.jsonl`；存档清单：`b-list.tsv`；热度快照：`b-heat.json`；关键词索引：`b-digest.md`；截图记录：`b-shots-log.jsonl`；批注文字层：`text-layer/*-raw.tsv`。

## 一、文本与原件抓取（`$B fetch`）

- 命令形式：`$B fetch docs/2612/1221 b /tmp/b-batch-<n>.tsv`（共 7 个增量批次；`b-list.tsv` 保存全部 34 行累计清单）。
- 工具行为说明：`fetch` 会自动在名称前加 `b-` 组前缀，且若任一目标文件已存在会整批拒绝（除非 `--force`）。因此 `b-list.tsv` 中 `name` 列一律写**不带 `b-` 前缀**的名称（例如 `wayback-cdn`），各批次用 `/tmp/b-batch-<n>.tsv` 只放该批新增条目；最终落盘文件均为干净的 `b-<name>`，未产生 `b-b-*` 冗余文件。未做删除操作。
- 抓取时段：`2026-12-23T00:49:33+08:00` 至 `2026-12-23T00:53:46+08:00`（北京时间），共 **34** 条记录：`ok` 29 条、`blocked` 4 条、`failed` 1 条。
- `b-digest.md` 最终刷新：`$B digest docs/2612/1221 b "far fewer people;contract;Cloud CDN;editorial lapse" "relatively stable;year-over-year;Pew;flawed methodology" "expectation is not an agreement;fundamental bargain;Mehta" "appeal;Penske" --brief`。
  - 刷新结果行（文件第 1 行）：`# b 组取证索引（barking digest，2026-12-23T01:00:02+08:00）`

| 本地存档前缀 | URL（最终跳转见说明） | HTTP 状态 | 结果 | 原始字节 | `.txt` 行数 / 字节 | 抓取时刻（北京） | 用途与失败原因 |
|---|---|---|---|---|---|---|---|
| `b-tc-editorial-lapse` | `https://techcrunch.com/2026/12/21/google-blames-editorial-lapse-for-deleted-blog-post-on-ai-search-and-traffic-declines/` | 200 | ok | 236,726 | 309 行 / 17,497 B | 2026-12-23 00:49:33 | B2 核心 L4 报道：Google 声明（editorial lapse）、Penske/Mehta 背景；TechCrunch 静态抓取 HTTP 200 成功，无需绕过反爬 |
| `b-justia-penske-order` | `https://law.justia.com/cases/federal/district-courts/district-of-columbia/dcdce/1:2025cv03192/284823/32/` | 403 | blocked | 5,592 | —（无 .txt） | 2026-12-23 00:49:52 | blocked：HTTP 403 Cloudflare 交互质询（cf-mitigated: challenge），按纪律未绕过；已用 CourtListener RECAP L1 PDF 替代（工具原因：`HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt）`） |
| `b-ser-roundtable` | `https://www.seroundtable.com/google-far-fewer-people-click-through-to-see-the-source-42804.html` | 200 | ok | 111,072 | 357 行 / 13,777 B | 2026-12-23 00:49:52 | B2 SER 首篇报道（Barry Schwartz，L4/L5 行业媒体）：完整引用两段博客原文、Wayback 链接、两次 Update |
| `b-liz-reid-202508` | `https://blog.google/products-and-platforms/products/search/ai-search-driving-more-queries-higher-quality-clicks/` | 200 | ok | 434,021 | 828 行 / 20,848 B | 2026-12-23 00:49:52 | B3 L1 官方博客：Liz Reid 2025-08-06（美西）原文 |
| `b-google-9to5-pew` | `https://9to5google.com/2025/07/23/google-ai-overview-link-click-study/` | 200 | ok | 167,814 | 329 行 / 12,153 B | 2026-12-23 00:49:52 | Pew 争议转载对照（L5）：刊出 Google 声明全文，但 L221 把分母误写为 8% of users |
| `b-wayback-cdn` | `https://web.archive.org/web/20261221010113/https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn` | 200 | ok | 272,459 | 319 行 / 23,767 B | 2026-12-23 00:49:53 | B1 核心 L1 原文存档：Wayback 20261221010113 快照，正文完整加载 |
| `b-reuters-penske` | `https://www.reuters.com/legal/litigation/google-wins-dismissal-chegg-penske-media-lawsuits-over-ai-overviews-2026-10-01/` | 401 | blocked | 774 | —（无 .txt） | 2026-12-23 00:49:53 | blocked：HTTP 401 Unauthorized（路透拒绝匿名抓取），未绕过（工具原因：`HTTP/1.1 401 Unauthorized`） |
| `b-tc-oct-earnings` | `https://techcrunch.com/2026/10/28/google-expands-ai-search-ads-globally-as-core-ad-growth-slows/` | 200 | ok | 231,797 | 306 行 / 14,747 B | 2026-12-23 00:49:53 | TC 2026-10-28 Q3 财报报道（L4）：Google Search revenue 同比 +12%（Q2 +17%、Q1 +19%） |
| `b-gcloud-cdn-live` | `https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn` | 200 | ok | 177,636 | 135 行 / 4,246 B | 2026-12-23 00:49:54 | 被删原文 URL 实时抓取：HTTP 200 但正文为 Google 404 错误页（软 404） |
| `b-wayback-cdx` | `https://web.archive.org/cdx/search/cdx?url=cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn&output=json` | 200 | ok | 12,041 | —（JSON，未产 .txt） | 2026-12-23 00:49:54 | Wayback CDX JSON：43 条记录（42 条 statuscode 200、1 条 301），用于上线与删稿窗口夹逼 |
| `b-ser-google-clicks-stable` | `https://www.seroundtable.com/google-clicks-stable-with-ai-overviews-39900.html` | 200 | ok | 125,134 | 406 行 / 20,470 B | 2026-12-23 00:50:29 | SER 2025-08-07 对 Liz Reid 文章的报道（L5）：指出 Google 未公布具体数字或图表 |
| `b-ser-pew-flawed` | `https://www.seroundtable.com/pew-google-ai-overviews-39808.html` | 200 | ok | 113,609 | 370 行 / 14,591 B | 2026-12-23 00:50:29 | SER 2025-07-23 Pew 研究报道 + Update 刊出 Google 直接发给 Barry Schwartz 的声明全文（声明为 L4） |
| `b-pew-study` | `https://www.pewresearch.org/short-reads/2025/07/22/google-users-are-less-likely-to-click-on-links-when-an-ai-summary-appears-in-the-results/` | 200 | ok | 403,807 | 414 行 / 18,240 B | 2026-12-23 00:50:29 | Pew 研究原始页（L3）：900 名美国成年人、68,879 次搜索、8% vs 15% of visits、1% AI 摘要内点击 |
| `b-wayback-cdn-first` | `https://web.archive.org/web/20261215173508/https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn` | 200 | ok | 237,099 | 319 行 / 23,861 B | 2026-12-23 00:50:30 | 最早 Wayback 快照 20261215173508：正文与点击/契约原句已完整上线 |
| `b-theregister-pew` | `https://www.theregister.com/2025/07/22/google_ai_overviews_suppress_search/` | 200 | ok | 189,837 | 527 行 / 23,074 B | 2026-12-23 00:50:31 | The Register Pew 报道（L4）：L269 记录 Google 在发稿后向该刊提供质疑声明，含声明全文（最终 URL `https://www.theregister.com/software/2025/07/22/google-ai-overviews-are-killing-the-web-pew-study/857001`） |
| `b-wayback-cdn-404snap` | `https://web.archive.org/web/20261221024109/https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn` | 200 | ok | 202,746 | 174 行 / 7,475 B | 2026-12-23 00:50:40 | Wayback 20261221024109 快照：正文已变为 404 错误页（L142），HTTP 归档状态仍记为 200 |
| `b-sina-ser-repost` | `https://k.sina.cn/article_1084407072_40a2bd2000101k0p4.html` | 200 | ok | 41,708 | 76 行 / 3,810 B | 2026-12-23 00:51:07 | 新浪自媒体账号「SEO_SEM营销顾问大师」转载改写 SER（L5）：标题「谷歌证实」，正文有「合同正在解除」等机翻失真 |
| `b-avclub-penske` | `https://www.avclub.com/google-ai-antitrust-lawsuit-dismissed-penske-chegg` | 200 | ok | 325,246 | 173 行 / 7,183 B | 2026-12-23 00:51:08 | A.V. Club 报道（L5）：链接 CourtListener RECAP L1 判决书 PDF（B 组由此定位到 L1 PDF） |
| `b-ithome-deleted-blog` | `https://www.ithome.com/html/it/1045431.htm` | 200 | ok | 27,865 | 170 行 / 8,839 B | 2026-12-23 00:51:09 | IT之家 12 月 22 日报道（L5）：中文标题与转述样本，meta 时间见 pubtime_baidu（最终 URL `https://www.ithome.com/1/045/431.htm`） |
| `b-aihot-verge-penske` | `https://aihot.virxact.com/items/ixuti69kocq9f3wkvh2lgyry9` | 200 | ok | 55,753 | 109 行 / 5,602 B | 2026-12-23 00:51:23 | AIHOT 聚合页（Penske 案，L5 聚合）：辅助背景，不作核心事实依据（最终 URL `https://aihot.news/items/ixuti69kocq9f3wkvh2lgyry9`） |
| `b-cl-search-penske` | `https://www.courtlistener.com/?q=Penske+Media+Google&type=o&filed_after=2026-09-25&filed_before=2026-10-05` | —（超时） | failed | — | —（无 .txt） | 2026-12-23 00:52:07 | failed：CourtListener HTML 搜索页 60s 超时（预算不足未重试）；API 需认证，未继续重试（工具原因：`未取得响应：请求失败：超时（预算不足，未重试）`） |
| `b-documentcloud-penske` | `https://www.documentcloud.org/documents/28712400-penske-and-chegg-v-google-dismissal/` | 403 | blocked | 2,931 | —（无 .txt） | 2026-12-23 00:52:21 | blocked：HTTP 403 Forbidden，未绕过（工具原因：`HTTP/1.1 403 Forbidden`） |
| `b-mlex-penske` | `https://www.mlex.com/mlex/articles/2532386/google-defeats-chegg-penske-media-us-antitrust-claims` | 200 | ok | 185,295 | 499 行 / 9,902 B | 2026-12-23 00:52:21 | MLex 公开摘要页（L4/L5）：L98 公开摘要列出 reciprocal dealing、standing 等驳回理由；全文付费墙未绕过 |
| `b-verge-penske` | `https://www.theverge.com/tech/1003589/google-ai-overviews-chegg-penske-lawsuits-dismissed` | 200 | ok | 407,127 | 580 行 / 15,760 B | 2026-12-23 00:52:21 | The Verge 2026-10-01 Penske/Chegg 驳回报道（L4）：含上诉背景未提（仅 TC 提上诉），L288 披露 The Verge 属 Penske Media |
| `b-courtlistener-opinion-pdf` | `https://storage.courtlistener.com/recap/gov.uscourts.dcd.284823/gov.uscourts.dcd.284823.32.0.pdf` | 200 | ok | 356,592 | 2224 行 / 92,128 B | 2026-12-23 00:52:22 | B4 核心 L1：法院判决书 PDF（Doc. 32，41 页，Chegg 与 PMC 合并意见），CourtListener RECAP 公开存储直下，HTTP 200 |
| `b-sina-ithome-repost` | `https://finance.sina.cn/tech/2026-12-22/detail-inkeyaua8377345.d.html` | 200 | ok | 35,305 | 79 行 / 5,420 B | 2026-12-23 00:53:08 | 新浪财经转载 IT之家（L5）：核实转载链与同一发布时间 2026-12-22 07:25:55（北京） |
| `b-hn-50998921-api` | `https://hn.algolia.com/api/v1/items/50998921` | 200 | ok | 421 | —（JSON，未产 .txt） | 2026-12-23 00:53:09 | HN Algolia API JSON：item 50998921 元数据（points=3，children=[]） |
| `b-cryptobriefing-penske` | `https://cryptobriefing.com/court-dismisses-google-ai-overviews-antitrust-suits/` | 403 | blocked | 6,028 | —（无 .txt） | 2026-12-23 00:53:09 | blocked：HTTP 403 Forbidden，未绕过（工具原因：`HTTP/1.1 403 Forbidden`） |
| `b-aihot-item` | `https://aihot.virxact.com/items/rr0j3jfeyqdcvctrgrg1ihnmr` | 200 | ok | 57,122 | 101 行 / 7,177 B | 2026-12-23 00:53:24 | AIHOT 公开条目页（virxact.com 跳转 aihot.news）：公开核实「AI 评分77」（L41、L89）（最终 URL `https://aihot.news/items/rr0j3jfeyqdcvctrgrg1ihnmr`） |
| `b-hn-51007698-web` | `https://news.ycombinator.com/item?id=51007698` | 200 | ok | 5,514 | 22 行 / 1,608 B | 2026-12-23 00:53:45 | HN 网页存档：item 51007698（The Verge 链接帖） |
| `b-hn-51007665-web` | `https://news.ycombinator.com/item?id=51007665` | 200 | ok | 5,468 | 22 行 / 1,597 B | 2026-12-23 00:53:45 | HN 网页存档：item 51007665（SER 链接帖） |
| `b-verge-deleted-blog` | `https://www.theverge.com/tech/1060907/google-admits-ai-reducing-search-traffic-websites` | 200 | ok | 406,681 | 564 行 / 15,567 B | 2026-12-23 00:53:46 | The Verge 2026-12-22 报道（L4）：标题「Google admits…」，具名 Google 发言人 Laura Wheeler 声明版本 |
| `b-hn-50983766-web` | `https://news.ycombinator.com/item?id=50983766` | 200 | ok | 4,332 | 15 行 / 1,242 B | 2026-12-23 00:53:46 | HN 网页存档：item 50983766（直链被删 Cloud CDN 博客） |
| `b-hn-50998921-web` | `https://news.ycombinator.com/item?id=50998921` | 200 | ok | 4,471 | 15 行 / 1,361 B | 2026-12-23 00:53:46 | HN 网页存档：item 50998921（TC 链接帖） |

其他只读辅助核对：
- 对原链接 `https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn` 另执行过一次公开匿名 `curl -s -o /dev/null -w "%{http_code}"`，返回 `200`，与 `b-gcloud-cdn-live.headers` 首行 `HTTP/1.1 200 OK` 一致（软 404 确认）。
- Wayback CDX 另以查询参数过滤 `statuscode:404` 返回 `[]`（原因是 404 错误页被按 HTTP 200 收录），已据未过滤的 `b-wayback-cdx.json` 全量 43 条记录核实真实时间戳。
- 曾尝试匿名 `curl` 访问 CourtListener v4 搜索 API，返回 `{"detail":"Authentication credentials were not provided."}`（需鉴权，按要求未登录、未配置凭据，放弃该路径）。

## 二、热度检索（`$B heat`）

- 最终生效快照：`b-heat.json`，`fetched_bj` = **`2026-12-23T00:53:32+08:00`**（北京时间 `2026-12-23 00:53:32`），`errors` = `[]`（0 个请求错误）。
- 执行的查询词（`b-heat.json` `hn` 字段）：`Google deleted blog`、`Google editorial lapse`、`Cloud CDN AI`、`Google blog clicks`（0 命中）、`far fewer people click`、`Google AI search traffic`。
- 过程记录（如实说明）：首次单独 `heat` 调用已生成过一版 `b-heat.json`；追加第二次 `heat` 时工具按防覆盖规则报错拒绝（`已有 b-heat.json，拒绝覆盖`）。本组将自己的旧 `b-heat.json` 移至 `/tmp/b-heat-1.json`（未删除），再一次性合并跑上述 6 个 HN 关键词查询生成当前单一完整的 `b-heat.json`（保持组前缀 `b` 不变）。早前带 `--item 50998921` 调用留下的 `sources/b-hn-50998921.json` 仍在原位（`points: 3`、`children: []`），与最终 `b-heat.json` 数值一致。

| HN item id | 标题（链接指向） | 分数 | 评论数 | 提交时间（北京时间 / UTC） | 热度快照北京时间 | 本地存档与行号 |
|---|---|---|---|---|---|---|
| `50983766` | `Make your website AI-crawler ready with Cloud CDN`（直链被删 Cloud CDN 原 URL） | 3 | 0 | `2026-12-21 08:53:24` / `2026-12-21T00:53:24Z` | `2026-12-23 00:53:32` | `b-heat.json`（`Cloud CDN AI` 首条）；`b-hn-50983766-web.txt` L5、L7（可见 `3 points by alwillis`）；`b-hn-50983766-web.html` |
| `50998921` | `Google blames 'editorial lapse' for deleted blog post on AI search and traffic`（链接 TechCrunch） | 3 | 0 | `2026-12-22 07:07:22` / `2026-12-21T23:07:22Z` | `2026-12-23 00:53:32` | `b-heat.json`（多个查询命中）；`b-hn-50998921-web.txt` L5、L7；`b-hn-50998921-api.json`（JSON 原始体）；`b-hn-50998921.json` |
| `51007665` | `Google Confirms: Far Fewer People Click Through to See the Source`（链接 SER） | 4 | 1 | `2026-12-22 23:00:40` / `2026-12-22T15:00:40Z` | `2026-12-23 00:53:32` | `b-heat.json`（`far fewer people click`）；`b-hn-51007665-web.txt` L5、L7、L12–14（唯一评论问是否影响 Google 广告收入） |
| `51007698` | `Google admits AI search is making 'far fewer people' visit websites`（链接 The Verge） | 6 | 1 | `2026-12-22 23:02:41` / `2026-12-22T15:02:41Z` | `2026-12-23 00:53:32` | `b-heat.json`（`Google AI search traffic`）；`b-hn-51007698-web.txt` L5、L7、L12–14（唯一评论 `Truth is, I normally don't want to "visit websites"...`） |

- Reddit 未单独配置有效命中项（`b-heat.json` `reddit` 字段记录见原文件），本题 Reddit 数据非必须项，未用登录态抓取。

## 三、失败与拦截项汇总（均未绕过）

1. **`justia-penske-order`**（`https://law.justia.com/cases/federal/district-courts/district-of-columbia/dcdce/1:2025cv03192/284823/32/`）：HTTP 403 Forbidden，响应头含 Cloudflare 质询（`cf-mitigated: challenge`）。按纪律**未绕过 Cloudflare 交互质询**，仅留 `.headers` 与拦截页 `.html`（5,592 B），无 `.txt`。已由 CourtListener RECAP 直下 L1 PDF（`b-courtlistener-opinion-pdf.pdf`）完整替代，判决内容反而升级到一手级别。
2. **`reuters-penske`**（Reuters 2026-10-01 报道）：HTTP 401 Unauthorized（774 B），无 `.txt`。未登录/未绕过，判决事实由 L1 PDF + TechCrunch + The Verge + A.V. Club + MLex 公开摘要覆盖；「Penske 上诉中」保留为 TC L4 报道限定。
3. **`documentcloud-penske`**（HTTP 403，2,931 B）与 **`cryptobriefing-penske`**（HTTP 403，6,028 B）：防爬拒绝，无 `.txt`，未绕过。
4. **`cl-search-penske`**（CourtListener HTML 搜索 URL）：请求超时（`failed`，60s 预算不足未重试，无响应状态码、无 `.txt`）。另匿名调用 CourtListener v4 API 返回需认证，未登录，未再重试；改用从 A.V. Club 正文直接提取 RECAP PDF 静态直链成功。
5. **TechCrunch 静态抓取未受阻**：本组 `$B fetch` 对 TechCrunch 两篇报道（`b-tc-editorial-lapse`、`b-tc-oct-earnings`）及 `$B shot page` 在线渲染均直接成功（HTTP 200、全文 `.txt` 17,497 B 与 14,747 B），无需动用 WebFetch 降级或特殊绕过。TechCrunch `shot page` 截图时 Chrome 提示 `30 秒内页面没有触发 load`（页内广告/视频资源挂起所致），但 DOM 文字块已完整提取并核对（`b-shots-log.jsonl` 有记录）。
6. **未找到的一手来源（非抓取报错，属客观上未见公开发布）**：Google 官网独立发布本次删文声明或 2025-07 Pew 回应声明的原帖；Penske 上诉独立案卷号。

## 四、截图与批注底图记录（`$B shot`）

所有截图与裁切均使用预编译 `$B shot`（headless Chrome，无登录态、未读 Cookie），未使用 `opencli`。完整操作流水见 `sources/b-shots-log.jsonl`；最终成品均写入 `docs/2612/1221/images/`（仅 `-raw.png` 底图），对应文字层在 `docs/2612/1221/sources/text-layer/`。

| 底图文件 | 尺寸 | 制作路径与块号 | 中间图名 / 来源 | 文字层核验 | 目视检查（Read 工具） |
|---|---|---|---|---|---|
| `images/google-wayback-click-raw.png` | 1914×961 px | 从 `sources/b-wayback-cdn.html` 原样抽取 H1/日期/作者/正文段落生成 `/tmp/b-wayback-local.html`（去 archive.org 工具栏、脚本与失效 SVG，加内联 CSS）→ `$B shot page file:///tmp/b-wayback-local.html wayback-clean-local --width 1024 --height 2600 --scale 2 --chrome-arg=--no-sandbox` → `$B shot block wayback-clean-local google-wayback-click-raw.png 2-9 --pad 24 --bg "#ffffff" --url <Wayback URL>` | `wayback-clean-local`（DOM 文字层，1024 CSS px，DPR 2）；来源标为 Wayback `20261221010113` URL；日志时间 `2026-12-23T00:58:58+08:00` | `text-layer/google-wayback-click-raw.tsv`（141 词）；L169、L171 整段及 `quote`/`underline` 经 `tokens()` 规则唯一匹配 | 已用 Read 检查底图与联系表 `/tmp/b-sheet.png`：标题、日期、两位作者职务、两段引文完整清晰，无 archive.org 工具栏，无截断 |
| `images/liz-reid-clicks-raw.png` | 1253×1850 px | `$B shot page https://blog.google/... liz-reid-full --width 700 --height 8000 --scale 2` → `$B shot block liz-reid-full liz-reid-clicks-raw.png 7-13,16-17,19 --pad 24 --gap 20 --bg "#ffffff" --url <官方 URL>`（三段竖向拼接，省略原页块 14–15 与 18，已在证据表披露） | `liz-reid-full`（在线官方页 DOM 文字层，700 CSS px，DPR 2）；日志时间 `2026-12-23T00:58:58+08:00` | `text-layer/liz-reid-clicks-raw.tsv`（262 词）；L675、L679 整段及 `quote`/`underline` 均唯一匹配 | 已用 Read 检查底图与联系表：排版连贯、白底拼接自然、英文弯撇号清晰、无截断 |
| `images/google-editorial-lapse-raw.png` | 1166×1034 px | `$B shot page https://techcrunch.com/... tc-editorial-full --width 900 --height 9000 --scale 2` → `$B shot block tc-editorial-full google-editorial-lapse-raw.png 11-13 --pad 24 --bg "#ffffff" --url <TC URL>`（块 11–13 单框连续裁切，避开块 10 广告 iframe） | `tc-editorial-full`（在线 TechCrunch DOM 文字层，900 CSS px，DPR 2） | `text-layer/google-editorial-lapse-raw.tsv`（162 词）；L168 与 `quote`/`underline` 经 `tokens()` 唯一匹配 | 已用 Read 检查底图与联系表 `/tmp/b-sheet-all.png`：L166/L168/L170 三段完整清晰，无广告、无截断 |

- 过程性未采用中间截图（均只在 `$TMPDIR/barking-shot/26121221-b/` 临时目录，未写入 `images/` 成品）：`wayback-cdn-full`（普通 Wayback URL，未达正文且带工具栏）、`wayback-raw-full` 与 `wayback-body`（`id_` 原生存档 URL，CSS 相对路径失效致 `svg` 块拉伸至约 2289 px 高，正文块被分隔，弃用直裁改为本地清理重排）。这些探索记录同样保留在 `b-shots-log.jsonl` 中，保证过程可追溯。
- 联系表：`$B sheet /tmp/b-sheet.png images/google-wayback-click-raw.png images/liz-reid-clicks-raw.png --cols 2 --width 2400`；`$B sheet /tmp/b-sheet-all.png ... --cols 3 --width 2700`。联系表保存在 `/tmp`（不占用仓库交付目录），已逐一 Read 打开核对。
- 批注兼容核验：用 Python 复现 `tools/barking/src/card.rs` 的 `tokens()`（仅保留字母数字并转小写）与 `locate` 唯一性语义，验证 3 张底图全部推荐 `quote` 在各自 TSV 中命中次数恰为 1，且每个 `underline` 在对应 `quote` 内唯一出现。未运行 `card` 生成正式卡片（遵守不改卡片配置/成品边界）。

## 五、文件体积与合规核对

- **派生 `.txt` 是否超 1 MB**：**否，没有任何一个 B 组派生 `.txt` 超过 1 MB**。最大为 `b-courtlistener-opinion-pdf.txt`（92,128 B，约 90.0 KiB / 0.092 MB），其余 `.txt` 均在 25 KB 以下（如 `b-liz-reid-202508.txt` 20,848 B、`b-pew-study.txt` 18,240 B、`b-tc-editorial-lapse.txt` 17,497 B、`b-verge-deleted-blog.txt` 15,567 B）。
- **全部 B 组文件排查**：用 `find docs/2612/1221/sources -maxdepth 1 -name "b-*" -size +1048576c` 检查，命中 **0 个**（含 `.html`、`.pdf`、`.json`、`.jsonl` 在内亦无任何文件超过 1 MiB；最大单文件为 `b-liz-reid-202508.html` 434,021 B，约 424 KiB）。本组三张底图 PNG 分别为 207,378 B、351,413 B 和 232,055 B，均远小于 1 MB。
- 说明：`sources/` 下其他 `a-*` / `c-*` 文件属其他并行组，本组未读取改动或删除（亦未对非本组文件做清理）。`sources/b-fetch-log.jsonl` 记录的单文件体积见第一节表格。
- **交付边界合规**：写入仅限 `docs/2612/1221/sources/`（`b-*`、`evidence-b.md`、`capture-log-b.md`、`b-digest.md`、`text-layer/*-raw.tsv`）与 `docs/2612/1221/images/` 本组 `*-raw.png` 底图，以及 `/tmp` 临时清单/本地重排 HTML/联系表。未改 `daily-scan.md`、`docs/INDEX.md`、正文、事实核验总表、`cards.toml`，未触碰 A/C 组文件，未执行任何 `git add` / `commit` / `push` / `checkout` / `clean` 或 `rm` 删除。原稿 HTML 与 PDF 原件走 OpenList 上传及 `offsite.tsv` 汇总由主执行方统一安排（B 组按要求保留本地原件并提交 `b-list.tsv` 清单）。
- **公开来源合规**：所有材料均公开访问；无登录、无 Cookie 读取、无付费墙绕过、无 Cloudflare/CAPTCHA 绕过、无 `opencli`。底图与 `sources/` 原文里出现的境外社交平台分享链接/名称仅作存档原貌与内部核验记录，证据表已注明不得进入正文与卡片文字。

