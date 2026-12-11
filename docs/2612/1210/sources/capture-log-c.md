# C 组抓取日志（2026-12-12）

全部时间为北京时间（UTC+8）。工具：`barking fetch` / `barking shot` / `opencli browser` / `curl`（一次性请求）。

## 1. 批量存档（`barking fetch docs/2612/1210 c c-manifest.tsv`，开始 2026-12-12 01:32:38）

| name | URL | 结果 | 备注 |
|---|---|---|---|
| ms-blog | https://blogs.microsoft.com/blog/2026/12/08/ai-safety-cant-wait/ | 200 ok，158923 B，353 行文本 | 正文完整；发布日 Dec 8, 2026；署名 Brad Smith - President & Vice Chair |
| ms-whitepaper | https://cdn-dynmedia-1.microsoft.com/is/content/microsoftcorp/microsoft/msc/documents/presentations/CSR/AI-Safety-Cant-Wait.pdf | 200 ok，2206617 B，2568 行文本 | 65 页；pdftotext 直出，无需 OCR |
| ithome | https://www.ithome.com/1/040/261.htm | 200 ok，24680 B，144 行文本 | 发布时间 2026/12/11 9:40:28；作者/责编 清源 |
| fortune | https://fortune.com/2026/12/10/microsoft-brad-smith-interview-ai-safety-accident-risk/ | 200 ok，472433 B，263 行文本 | **正文完整，无付费墙拦截**；curl 直接访问返回 403，`barking fetch` 的 UA 拿到全文 |
| benzinga | https://www.benzinga.com/markets/tech/26/12/64065410/... | 403 blocked | 未改 opencli 重取（本组只作旁证，Fortune 已有一手原文） |
| 21jingji | https://www.21jingji.com/article/20261211/herald/2f7f9992484ad458f67eee35657db87e.html | 200 ok，37550 B，221 行文本 | 中文扩散旁证 |
| tencent-news | https://news.qq.com/rain/a/20261211A06RGD00 | 200 ok，89044 B，29 行文本 | TechWeb 转述，文本较短 |

清单文件：`sources/c-manifest.tsv`；逐条结果：`sources/c-fetch-log.jsonl`。

## 2. 截图

| 输出 | 类别 | 来源 | 时刻 | 说明 |
|---|---|---|---|---|
| `images/26-whitepaper-cover-p1.png`（1224×1560） | 官方文档封面 | `barking shot pdf` 第 1 页，144 dpi | 01:37:21 渲页 / 01:37:55 裁切 | 2 倍像素比（72 dpi 的 2×），宽度 1224 ≤ 1400；保留 Microsoft 标、标题、副题、DECEMBER 2026；底边 24 px 黑条已去掉 |
| `images/27-whitepaper-table1.png`（1120×1150） | 官方图表 | `barking shot pdf` 第 9 页，144 dpi，裁框 [60,70,1180,1220] | 01:37:22 渲页 / 01:37:46 裁切 | Table 1 全表：标题、三列列头、Control/containment failed 与 Agents acted against real-world targets 两组全部条目与脚注上标 |

未当场截图、标「后补」的：
- IT之家标题与首段（易删改）：`barking shot page` 报 `Chrome 断开了调试连接`；`barking shot render` 报 Chrome SIGTRAP（见下）。改用 opencli 截图时页面固定 1360 CSS px 宽，700 CSS px 视口下标题右端被裁；多次调整容器宽度后仍不能同时保住标题首尾，**主动放弃**，不作半张图交差。摘句已逐字记在 evidence-c.md（C5-b）。
- Fortune 正文段（易删改）：未截。curl 直连 403，`barking fetch` 能取全文但 headless Chrome 崩溃；不为一张图去绕付费墙/反爬。
- 白皮书 p.18（RSI）与 p.20（neuralese）：后补，正文定稿后按摘句出图。
- 微博帖子卡（帖子）：需登录，未截。

联系表：`barking sheet` 同样依赖 Chrome，报 `渲染联系表失败`；改为逐张 `ViewImage` 目视核对，两张图文字清晰、边界未切到文字行。

## 3. 失败与偏差

| 时刻 | 动作 | 结果 |
|---|---|---|
| 01:34:15 | `barking shot page https://www.ithome.com/1/040/261.htm c-ithome` | `Chrome 断开了调试连接`，无中间图 |
| 01:34:39 | `barking shot render … c-ithome` | Chrome SIGTRAP（crashpad `small size 0`）；日志 `…/barking-shot/26121210-c/c-ithome-chrome.log` |
| 01:36 | `shot render --chrome-arg --no-sandbox` / `--chrome-arg=--no-sandbox` | 参数解析失败，打印用法，未执行 |
| 01:45–01:55 | opencli 截图 IT之家（zoom 2、逐步收窄 `.post_content`、隐藏 `.fr` 侧栏、`margin-left:40px` 抵消水平偏移） | 标题首端可见、右端仍被 1080 宽预览裁掉；放弃该图 |
| 01:33:23 | `barking heat --hn "Brad Smith 60 days" --reddit …` | HN 0 命中；Reddit 跳 `old.reddit.com/login`（非 JSON），失败 |
| 01:33:5x | `barking heat` 二次运行 | 拒绝覆盖已有 `c-heat.json`，未执行；改用 HN Algolia 一次性 curl 查询 |
| 01:35 | `curl https://m.weibo.cn/statuses/show?id=5374925729695911` | 返回空，微博发布时间未能核实 |

## 4. 热度（L6，仅线索）

- HN `AI Safety Can't Wait`（直链微软博客，item 50808212）：23 points / 5 comments，2026-12-08T13:46:58Z（北京 12-08 21:46）。
- HN `Microsoft says 'humanity has lost control' of AI`（The Verge，item 50818043）：20 points / 6 comments，2026-12-09T03:26:09Z（北京 12-09 11:26）。
- HN `Microsoft President Warns AI Agents Are Using a Language Humans Can't Understand`（item 50819383，trakkstar）：5 points / 0 comments，2026-12-09T07:02:51Z（北京 12-09 15:02）——夸大实例。
- 检索 `Brad Smith` 自 2026-12-05 起仅上述 2 条相关故事。
- Reddit：无数据（采样失败）。

## 5. 身份与泄露自查

- 存档 `c-*.txt` 与截图均为公开页面内容；截图只含微软官方 PDF 页面，无账号、头像、登录栏。
- 未在 `docs/2612/1210/` 写入任何抓取者昵称、handle、头像链接或本地绝对路径（`c-shots-log.jsonl` 由工具生成，记的是仓库相对路径）。
- 浏览器未登录任何站点、未发帖、未点赞。
