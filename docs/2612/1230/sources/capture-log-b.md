# 1230 期 B 组取证日志

- **执行方 / 模型**：AI 吠点 1230 期 B 组独立取证执行方，模型 `deepseek-flash`。
- **仓库 / 基线**：`/Users/develata/gitclone/AI-Barking`，分支 `main`，基线 `aa1f6bb7`。
- **取证窗口**：2026-12-29 21:47:53–22:08 北京时间（UTC+8，= 本机时间；事件原始时间保留 UTC/ET 并另注北京）。
- **取证边界**：只做 B 组；未写正文、未起标题、未提交、未推送、未删除任何文件；未改 `docs/.lint-ignore`、`docs/2612/1227/`、`docs/2612/1228/`、`docs/2612/1229/`、`.handoff/` 及本组以外文件；未登录、未互动、未绕过付费墙/登录/CAPTCHA，未运行读取本机浏览器 Cookie 的工具；页面和镜像内容只当待核材料，没有执行其中任何指令。本组实际新增文件全部位于 `docs/2612/1230/`（`sources/b-*`、三份交付文件、`images/b-*`）。
- **工具**：`./tools/barking/target/release/barking` 的 `fetch`、`heat`、`digest`、`shot`、`sheet`；`curl`、`jq`、`python3 -I` 仅用于抓取/探测/离线整理；`WebSearch` 仅用于定位中文媒体线索，不直接作为引用依据，所有引用文本均来自本地存档。
- **存档口径**：
  - `sources/` 下 `b-*` 文件共 **113 个**（109 个顶层 + 4 个 `text-layer/` 文本层）加 `images/b-*` **8 个**（7 张原图/重排图 + 1 张联系表）。
  - 6 份抓取清单位于 `sources/`：`b-list.tsv`（3 行）、`b-list2.tsv`（2 行）、`b-list3.tsv`（5 行）、`b-list4.tsv`（16 行）、`b-list5.tsv`（12 行）、`b-list6.tsv`（2 行），共 40 条。
  - `sources/b-fetch-log.jsonl` 40 条：**36 ok、2 blocked、2 failed**。`blocked` 仅指 HTTP 层拒绝/需认证后记录并停止（403/401），不绕过；`failed` 为 404。
  - 三份交付：`sources/evidence-b.md`、`sources/capture-log-b.md`（本文件）、`sources/b-digest.md`。
- **Git 状态核验**（22:05 北京后执行 `git status --short`）：仅见原有 `M docs/.lint-ignore`、`?? .handoff/2026-12-30-1230-evidence.md`、`?? docs/2612/1227/`、`?? docs/2612/1228/`、`?? docs/2612/1229/`，以及本组新建的 `?? docs/2612/1230/`；既有未提交改动未触碰。

## 1. barking fetch（6 份清单，共 40 条，按 `sources/b-fetch-log.jsonl` 顺序）

> 时间均为 `time_bj`（北京时间）；字节数为响应体字节数。`fetch` 对 HTML 自动生成 `.txt` 并索引；JSON/图片/404 页不生成 `.txt`；`b-*-md.md` 为 Markdown 原文，不是 `.txt`，不被 digest 索引。清单与日志中的 `tokenId`、`author` 查询值被 `barking fetch` 脱敏为 `[REDACTED]`（实际值见 `b-list3.tsv`、`b-list5.tsv` 及存档 JSON；均为公开查询参数）。

| # | 时间（北京） | 名称 | URL | HTTP / 字节 | 结果与存档 |
|---|---|---|---|---|---|
| 1 | 21:47:53 | `fx-musk-codebench` | https://api.fxtwitter.com/status/2137706627075809637 | 200 / 1,537 | ok；`b-fx-musk-codebench.json` + `.headers`；马斯克 Codebench 回复 JSON |
| 2 | 21:47:54 | `fx-musk-beta` | https://api.fxtwitter.com/status/2137710054447194571 | 200 / 1,535 | ok；`b-fx-musk-beta.json` + `.headers`；马斯克 beta 回复 JSON |
| 3 | 21:47:55 | `fx-polymarket` | https://api.fxtwitter.com/status/2137698108465111404 | 200 / 2,541 | ok；`b-fx-polymarket.json` + `.headers`；Polymarket 90% 帖、卡片字段 |
| 4 | 21:48:06 | `fx-elonmusk-profile` | https://api.fxtwitter.com/elonmusk | 200 / 766 | ok；`b-fx-elonmusk-profile.json` + `.headers`；账号身份辅助核对 |
| 5 | 21:48:07 | `fx-aidesk` | https://api.fxtwitter.com/status/2137541325549383786 | 200 / 2,347 | ok；`b-fx-aidesk.json` + `.headers`；@theaidesk_ 传闻帖 |
| 6 | 21:49:56 | `poly-hist-dec29` | https://data-api.polymarket.com/v2/prices-history?tokenId=[REDACTED]&interval=1d&bucketSeconds=300 | 200 / 18,582 | ok；`b-poly-hist-dec29.json` + `.headers`；287 点 5 分钟序列 |
| 7 | 21:49:57 | `poly-market-dec29` | https://gamma-api.polymarket.com/markets/7518571 | 200 / 4,894 | ok；`b-poly-market-dec29.json` + `.headers`；12-29 市场详情/规则 |
| 8 | 21:49:57 | `card-image` | https://pbs.twimg.com/card_img/2137696368726626304/bi-Ab4Po?format=png&name=800x419 | 200 / 53,287 | ok；`b-card-image.png` + `.headers`；798×418，卡片图（90%） |
| 9 | 21:49:57 | `poly-event` | https://gamma-api.polymarket.com/events?slug=next-grok-model-4pt8-released-onptptpt-20261201 | 200 / 144,657 | ok；`b-poly-event.json` + `.headers`；事件 1492177、30 个市场、规则 |
| 10 | 21:49:57 | `aidesk-chart` | https://pbs.twimg.com/media/HaoNO_DXgAAPjoR.jpg?name=orig | 200 / 112,636 | ok；`b-aidesk-chart.jpg` + `.headers`；2048×1280 传闻原图 |
| 11 | 21:54:15 | `xai-news-direct` | https://x.ai/news | 403 / 6,014 | **blocked**（`HTTP/1.1 403 Forbidden`，Cloudflare 风格拦截页）；保存 `b-xai-news-direct.html` + `.headers` 留证，不绕过；官网新闻改存 `spacexsi.com/news` |
| 12 | 21:54:15 | `docs-grok-models-md` | https://docs.grok.com/developers/models.md | 200 / 5,082 | ok；`b-docs-grok-models-md.md` + `.headers`（91 行 Markdown） |
| 13 | 21:54:15 | `docs-grok-models` | https://docs.grok.com/developers/models | 200 / 231,573 | ok；`b-docs-grok-models.html` + `.headers`；`b-docs-grok-models.txt` 5,728 B / 211 行 |
| 14 | 21:54:15 | `spacexsi-news` | https://spacexsi.com/news | 200 / 257,584 | ok；`.html` + `.headers`；`b-spacexsi-news.txt` 5,492 B / 239 行 |
| 15 | 21:54:15 | `spacexsi-home` | https://spacexsi.com/ | 200 / 333,547 | ok；`.html` + `.headers`；`b-spacexsi-home.txt` 4,871 B / 250 行 |
| 16 | 21:54:16 | `docs-grok-pricing-md` | https://docs.grok.com/developers/pricing.md | 200 / 10,780 | ok；`b-docs-grok-pricing-md.md` + `.headers`（189 行） |
| 17 | 21:54:16 | `docs-grok-pricing` | https://docs.grok.com/developers/pricing | 200 / 296,039 | ok；`.html` + `.headers`；`b-docs-grok-pricing.txt` 15,528 B / 596 行 |
| 18 | 21:54:16 | `aa-models` | https://artificialanalysis.ai/models | 200 / 831,605 | ok；`.html` + `.headers`；`b-aa-models.txt` 21,048 B / 553 行（内嵌 JSON 精确值以 `.html` 核对） |
| 19 | 21:54:16 | `spacexsi-grok47` | https://spacexsi.com/news/grok-4-7 | 200 / 238,757 | ok；`.html` + `.headers`；`b-spacexsi-grok47.txt` 7,563 B / 309 行 |
| 20 | 21:54:16 | `spacexsi-modelcard-47` | https://spacexsi.com/safety/model-cards/grok-4-7 | 200 / 657,014 | ok；`.html` + `.headers`；`b-spacexsi-modelcard-47.txt` 43,211 B / 1,042 行 |
| 21 | 21:54:16 | `docs-grok-llms` | https://docs.grok.com/llms.txt | 200 / 75,786 | ok；`b-docs-grok-llms.txt` + `.headers`（原文本 674 行；`text/plain`） |
| 22 | 21:54:16 | `aa-xai-provider` | https://artificialanalysis.ai/providers/xai | 200 / 642,202 | ok；`.html` + `.headers`；`b-aa-xai-provider.txt` 20,455 B / 859 行 |
| 23 | 21:54:16 | `spacexsi-modelcard-48` | https://spacexsi.com/safety/model-cards/grok-4-8 | 404 / 57,358 | **failed**（`HTTP/1.1 404 Not Found`）；存 `b-spacexsi-modelcard-48.html` + `.headers` 作为 404 留证 |
| 24 | 21:54:17 | `spacexsi-modelcard-46` | https://spacexsi.com/safety/model-cards/grok-4-6 | 200 / 919,425 | ok；`.html` + `.headers`；`b-spacexsi-modelcard-46.txt` 52,550 B / 1,540 行 |
| 25 | 21:54:17 | `aa-grok48` | https://artificialanalysis.ai/models/grok-4-8 | 404 / 90,803 | **failed**（`HTTP/1.1 404 Not Found`）；存 `b-aa-grok48.html` + `.headers` 作为 404 留证 |
| 26 | 21:54:18 | `cursor-grok` | https://cursor.com/grok | 200 / 251,023 | ok；`.html` + `.headers`；`b-cursor-grok.txt` 9,362 B / 401 行 |
| 27 | 21:54:26 | `cn-sina-finance` | https://finance.sina.com.cn/stock/usstock/c/2026-12-29/doc-inkfumfn5661857.shtml | 200 / 99,090 | ok；`.html` + `.headers`；`b-cn-sina-finance.txt` 21,975 B / 427 行（L5） |
| 28 | 21:54:27 | `cn-guandian` | https://www.guandian.cn/article/20261229/649526.html | 200 / 26,880 | ok；`.html` + `.headers`；`b-cn-guandian.txt` 6,963 B / 171 行（L5） |
| 29 | 21:54:27 | `cn-163` | https://m.163.com/dy/article/LFAM0MGF0519D45U.html | 200 / 65,830 | ok；`.html` + `.headers`；`b-cn-163.txt` 6,078 B / 193 行（L5 转载） |
| 30 | 21:54:27 | `hf-xai-org-api` | https://huggingface.co/api/models?author=[REDACTED]&limit=100 | 200 / 533 | ok；`b-hf-xai-org-api.json` + `.headers`；实际 `author=xai-org`，仅 grok-1/grok-2 |
| 31 | 21:54:28 | `cn-xinzhiyuan` | https://cj.sina.cn/articles/view/5703921756/m153faf05c03305adrz | 200 / 40,349 | ok；`.html` + `.headers`；`b-cn-xinzhiyuan.txt` 8,778 B / 225 行（L5） |
| 32 | 21:54:28 | `gh-search-repos-org-codebench` | https://api.github.com/search/repositories?q=org%3Axai-org+Codebench | 200 / 73 | ok；`b-gh-search-repos-org-codebench.json` + `.headers`；`total_count: 0` |
| 33 | 21:54:28 | `hf-search-grok48-api` | https://huggingface.co/api/models?search=grok-4.8&limit=20 | 200 / 2,109 | ok；`b-hf-search-grok48-api.json` + `.headers`；社区蒸馏模型，无 xai-org |
| 34 | 21:54:28 | `gh-xai-org-repos` | https://api.github.com/orgs/xai-org/repos?per_page=100 | 200 / 74,310 | ok；`b-gh-xai-org-repos.json` + `.headers`；12 个公开 repo |
| 35 | 21:54:28 | `hf-xai-org-page` | https://huggingface.co/xai-org | 200 / 139,707 | ok；`.html` + `.headers`；`b-hf-xai-org-page.txt` 2,616 B / 132 行 |
| 36 | 21:54:28 | `gh-search-issues-org-codebench` | https://api.github.com/search/issues?q=Codebench+org:xai-org | 200 / 101 | ok；`b-gh-search-issues-org-codebench.json` + `.headers`；`total_count: 0` |
| 37 | 21:54:28 | `gh-search-code-org-codebench` | https://api.github.com/search/code?q=Codebench+org:xai-org | 401 / 120 | **blocked**（`HTTP/1.1 401 Unauthorized`；GitHub code search 需要认证，未使用 token/未绕过）；存 `b-gh-search-code-org-codebench.headers` + `.json` 留证 |
| 38 | 21:54:30 | `gh-search-repos-codebench` | https://api.github.com/search/repositories?q=Codebench | 200 / 188,878 | ok；`b-gh-search-repos-codebench.json` + `.headers`；全局 200 条头部为无关项目（`kohana/codebench` 等） |
| 39 | 22:05:22 | `fx-musk-aa-chart` | https://api.fxtwitter.com/status/2137052839180681674 | 200 / 2,154 | ok；`b-fx-musk-aa-chart.json` + `.headers`；马斯克 12-27 AA 图帖 |
| 40 | 22:05:22 | `musk-aa-chart-image` | https://pbs.twimg.com/media/HahWO3tWYAAZrkc.jpg?name=orig | 200 / 211,179 | ok；`b-musk-aa-chart-image.jpg` + `.headers`；2048×1002 |

**结果汇总**：36 ok、2 blocked（#11 x.ai/news 403；#37 GitHub code search 401）、2 failed（#23 spacexsi 4.8 模型卡 404；#25 AA Grok 4.8 页 404）。共生成 16 个可索引 `.txt`（含 `b-docs-grok-llms.txt` 原文）与 2 个 `.md`（不参与 digest）。

## 2. 手工探测与前置尝试（未计入 fetch 日志的部分）

- **Polymarket 历史接口**：先尝试 CLOB 历史端点，返回 HTTP 410（接口已下线）；改用 `data-api.polymarket.com/v2/prices-history` 时误传 `market` 参数返回 400；改为公开 `tokenId` + `interval=1d&bucketSeconds=300` 成功（即清单 #6 的 URL；完整 tokenId 存于 `b-list3.tsv` 与 `b-poly-hist-dec29.json`）。未使用登录态。
- **xAI 官方域名**：`x.ai/news` 直连 403（已按 #11 存档留证）；`docs.x.ai` 跳转到 `docs.grok.com`，改为抓取 `docs.grok.com` 的 models/pricing/llms.txt（#12/#13/#16/#17/#21）。
- **公开镜像 profile 探测**：尝试官方品牌账号 profile 路径（xai/spacexsi）在镜像返回 404；未存档官方机构 profile 页，仅存档 `@elonmusk` profile（#4）作账号 id 一致性辅助核对。
- **Polymarket 帖子短链**：`https://polymarket.com/r/20Rqsow` 会带 `dub_id` 跟踪参数跳转；探测页保存于 `/tmp/poly-probe.html`（1,424,317 B，>1 MB，不归档）；随后改用无跟踪参数的规范事件 URL 做实时页面截图（见第 5 节）。
- **Polymarket 搜索探测**：`/tmp/poly-search.json` 1,088,906 B（>1 MB），不归档；仅用作查找事件 slug 的过渡数据，最终事件以 #9 的公开 Gamma API 存档为准。
- **WebSearch**：只用于定位 4 篇中文媒体（新智元、新浪财经/环球市场播报、观点网、网易转载）与 12-27 原帖/舆情线索；正文引用均来自本地存档，未把搜索摘要当来源。
- **跨期一致性**：`b-musk-aa-chart-image.jpg` SHA-256 为 `324e0417b8cf3683531906e6df99e0f0cf933bb0687854d99dd8bf2a3a052098`，与 1226 期存档 `docs/2612/1226/images/c-grok48-chart-raw.jpg` 完全相同；说明本次抓到的是同一张 12-27 原图，不是新图。
- **原图复制校验**：
  - `sources/b-card-image.png` → `images/b-polymarket-90-card-raw.png`，SHA-256 `3cd5030b84dd000b278ef1c8478a09b68890f202d252f13e2f03515687c78256`（798×418）。
  - `sources/b-aidesk-chart.jpg` → `images/b-aidesk-rumor-chart-raw.jpg`，SHA-256 `cbcebfd6c4733985d6e5a3aafe1bf190cd9fe9623c59e7fe21275cf2ffc4a8b5`（2048×1280）。
  - `sources/b-musk-aa-chart-image.jpg` → `images/b-aa-56pt8-chart-raw.jpg`，SHA-256 同上（2048×1002）。

## 3. barking heat（热度探测，2 份快照）

- 首次运行（21:54:36 北京）命令：
  `./tools/barking/target/release/barking heat docs/2612/1230 b --hn "Grok 4.8" --hn "Codebench v5" --hn "Codebench" --hn "CursorBench 4.1" --hn "Grok 4.8 beta" --hn "Grok 4.8 release" --hn "Polymarket Grok" --reddit "Grok 4.8"`
  工具默认拒绝覆盖同名快照，故将首次产物改名为 `sources/b-heat1.json`（本组自有中间文件，非既有工作区改动）后重跑。
- 最终运行（21:54:51 北京）命令：
  `./tools/barking/target/release/barking heat docs/2612/1230 b --hn "Grok" --hn "Grok 4.8" --hn "Codebench" --hn "CursorBench" --hn "Grok beta" --hn "SpaceXAI" --hn "xAI" --hn "Polymarket Grok" --reddit "Grok 4.8" --reddit "Codebench"`
  产物 `sources/b-heat.json`。两份 JSON 字段：`fetched_bj`、`hn`（关键词 → 条目列表）、`reddit`、`items`、`errors`。
- **`b-heat1.json`（21:54:36 北京）**：7 个 HN 查询全部 0 条：`Grok 4.8`、`Codebench v5`、`Codebench`、`CursorBench 4.1`、`Grok 4.8 beta`、`Grok 4.8 release`、`Polymarket Grok`；Reddit 1 个错误：`Reddit 搜索「Grok 4.8」：响应不是 JSON（最终 URL https://old.reddit.com/login/?reason=lor2&dest=…，Content-Type text/html; charset=utf-8，339870 字节）：expected value at line 2 column 5`。
- **`b-heat.json`（21:54:51 北京）**：8 个 HN 查询：
  - `Grok 4.8` 0；`Codebench` 0；`CursorBench` 0；`Polymarket Grok` 0。
  - `Grok` 20 条，多为旧/无关话题（头部如 `Tell HN: Tesla is installing Grok in Tesla cars. I don't want that shit`，id 51055881，56 分、50 评，2026-12-26 08:55:47 北京）。
  - `Grok beta` 4 条，均无关。
  - `SpaceXAI` 20 条，其中 1 条相关旧闻 `SpaceX is training a 3.6T looped model on 220k GB300s`（id 51056117，39 分、17 评，2026-12-26 09:23:46 北京，链接 `https://twitter.com/elonmusk/status/2136508265571721228`），不是 12-29 表态/Codebench。
  - `xAI` 20 条，多为旧/无关（如 `How did xAI models fall so behind?`，id 51030896，2 分、3 评，2026-12-24 07:55:55 北京）。
  - Reddit：`reddit: {}`（0 组），`errors` 2 条：`Grok 4.8` 登录重定向，339,841 字节；`Codebench` 登录重定向，339,811 字节；最终 URL 均为 `https://old.reddit.com/login/?reason=lor2&dest=…search.json…`，Content-Type 为 `text/html; charset=utf-8`，故 JSON 解析失败（`expected value at line 2 column 5`）。未登录、未绕过。
- 结论：本组在该时点未找到 12-29 表态的 HN 显著热度；Reddit 数据因登录重定向不可得。0 命中只代表检索当时结果，不推断全站不存在讨论。

## 4. barking digest（关键词索引）

- 命令（`barking digest` 不接受 `--help` 选项，实际语法以工具输出为准；共 8 个查询组）：
  - `barking digest docs/2612/1230 b "Codebench;Codebench v5;CursorBench;CursorBench 4.1;CursorBench 4.0" "Grok 4.8;Grok 4.7;1.8T;56.8;47" "Polymarket;90% chance;beta testing;trusted partners" "Codebench v5" "Grok 4.8" "CursorBench 4.1" "beta testing" "90% chance" --brief`
- 产物：`sources/b-digest.md`，头部时间 `2026-12-29T22:00:26+08:00`，13,825 字节。
- 统计：索引文本 16 个（仅 `sources/b-*.txt`；JSON、图片、`b-*-md.md`、404/403/401 页未生成 `.txt`，不参与 digest）；8 个关键词组；命中文件-词块 35 个、工具统计匹配总数 256 处、实际列出 83 行（每文件每词至多列 3 处）。其中 `beta testing`、`90% chance` 在纯文本中无命中（它们只在 JSON/卡片图里，需直接读 `b-fx-musk-beta.json`、`b-fx-polymarket.json`/`b-card-image.png`）；`Codebench v5` 命中均来自中文媒体转述与 CursorBench 名称的混淆命中（已人工区分），官方文本无 Codebench v5。
- 使用提醒：JSON 里的原文、AA HTML 内嵌精确数值、卡片图和原图文字不在 digest 索引内；本组均另行 `jq`/`rg`/目检原件核对。digest 生成后新增的 #39/#40 与图片未刷新索引（不影响任何 `.txt`），如主执行方需要可再跑一次 `digest`。

## 5. 截图、重排页与文本层

### 5.1 `barking shot` 操作（`sources/b-shots-log.jsonl` 共 10 条）

| 时间（北京） | 动作 | 页面/来源 | 结果 |
|---|---|---|---|
| 21:56:46 | `page` | `docs/2612/1230/sources/b-codebench-reflow.html`（本地重排页） | `codebench-reflow`，700 CSS px / DPR 2，1400×3200，150 words、5 blocks |
| 21:57:02 | `block` | `codebench-reflow` blocks 1–5 | `images/b-codebench-reply-raw.png`，1309×1137（裁自 1400×3200） |
| 21:57:35 | `page` | `b-beta-reflow.html` | `beta-reflow`，136 words、6 blocks，1400×3200 |
| 21:58:03 | `page` | `b-polymarket-reflow.html` | `polymarket-reflow`，146 words、6 blocks，1400×3200 |
| 21:58:09 | `block` | `beta-reflow` blocks 1–6 | `images/b-beta-reply-raw.png`，1309×906 |
| 21:58:09 | `block` | `polymarket-reflow` blocks 1–6 | `images/b-polymarket-post-raw.png`，1319×951 |
| 22:01:17 | `page` | `https://polymarket.com/event/next-grok-model-4pt8-released-onptptpt-20261201/will-the-next-grok-model-4pt8-be-released-on-december-29-2026` | `poly-event-page`，1100 CSS px / DPR 2，2200×3200，464 words、182 blocks，`page_height` 4094；工具提示“30 秒内页面没有触发 load，按当前状态截图”，只截取顶部 1600 CSS px（视口） |
| 22:01:31 | `blocks` | `poly-event-page` 元数据 | 182 hits（`find:false`） |
| 22:01:34 | `blocks` | `poly-event-page` 元数据 | 182 hits（重查） |
| 22:01:39 | `block` | `poly-event-page` blocks 25–44 | `images/b-polymarket-event-live-raw.png`，1392×1015 |

### 5.2 重排页（去身份/头像）

- 3 个重排 HTML 由 `python3 -I` 从已存档的 `api.fxtwitter.com` JSON 离线生成，写入 `sources/b-codebench-reflow.html`（1,838 B）、`sources/b-beta-reflow.html`（1,797 B）、`sources/b-polymarket-reflow.html`（1,848 B）。
- 内容仅包含：账号显示名与 `@handle`、原帖时间（原始 UTC 日期串 + 北京换算）、原帖逐字文本（保留 @ 提及与链接）、被回复帖的上下文（被回复账号、时间、原文，非全文转发）、Polymarket 卡片字段（`card.title` / `card.description` 文本）、页脚（公开镜像存档本地重排渲染时间、互动快照、北京换算、“未改字、未加头像附图”）。
- **不包含**：抓取者昵称、头像、身份参数、任何登录信息；原帖作者头像；原帖附图（避免把传闻图直接并入马斯克回复图）；追踪参数。`b-polymarket-post-raw.png` 页脚列出的交易量字段来自 `card.description`（`$116,898`），与卡片图（`$27,227`）不同源，图中已注明字段边界。
- 3 张重排 PNG 的页脚均带“互动快照 2026-12-29 21:47 北京”等时点标注；均已目检，文字完整、未截断、无头像/杂物。

### 5.3 原始图片复制（非屏幕截图）

- `images/b-polymarket-90-card-raw.png`（798×418）：`sources/b-card-image.png` 逐字节复制；Polymarket 卡片原图，含 `$27,227 Vol.`、标题截断 `Decemb...`、`90% chance ▲43%`、`Yes 90¢`、`No 10¢`。
- `images/b-aa-56pt8-chart-raw.jpg`（2048×1002）：`sources/b-musk-aa-chart-image.jpg` 逐字节复制；马斯克 12-27 帖附图原图，v5.1.1、`1.8T frontrunner` 56.8、47 款重点模型口径、两个 #6。
- `images/b-aidesk-rumor-chart-raw.jpg`（2048×1280）：`sources/b-aidesk-chart.jpg` 逐字节复制；@theaidesk_ 原图，**深色背景**，自标 `Not official`；图无数据标签。

### 5.4 实时页面截图备注

- `images/b-polymarket-event-live-raw.png`：公开 Polymarket 事件页（中文界面）在未登录浏览器由 `barking shot page` 无头 Chrome 渲染，22:01:17 北京截取页面顶部 1600 CSS px（完整页高 4094，未展开/未滚动其余部分），再按 DOM 块 25–44 裁切；页面加载 30 秒未触发 `load`，工具按当前状态截图，故可能缺少懒加载区块；图内数据为 22:01 北京动态值（12/29 2.6%、12/30 10.5%、12/31 12.6%、无发布 77.3%、交易量 `$244,370`），与 API 21:47 快照（2.1%、`$244,241`）时点不同；引用必须标时点，不得当静态页面。
- 网页交互限制：仅打开公开事件页，无登录、无点击下单、无钱包连接。

### 5.5 文本层与联系表

- `sources/text-layer/b-codebench-reply-raw.tsv`（153 行 / 4,463 B；对应 150 words 裁剪区）、`b-beta-reply-raw.tsv`（139 行 / 3,985 B）、`b-polymarket-post-raw.tsv`（149 行 / 4,244 B）、`b-polymarket-event-live-raw.tsv`（78 行 / 2,174 B；块 25–44 裁剪区）。
- `images/b-sheet.png`（650×890，188,752 B）：用 `barking sheet` 将 #1–#5 五张 PNG 拼成联系表（`barking sheet` 不写 `b-shots-log.jsonl`，故手工记录）；已目检，5 格顺序为 codebench → beta → polymarket 帖 → 90% 卡片 → 实时页。两张原始 JPG（AA 图、传闻图）未入联系表，避免深色图和联系表缩小后不可读。
- **B 组候选编号 13–24 说明**：派工切片给 B 组预留 12 个编号槽位；本组实交 `images/b-*` 8 个文件（7 张原始/重排图 + 1 张联系表），未凑满 12 张；其余编号空置，不伪造图片。所有图已目检。

## 6. 待清理的临时文件（未删除，留给主执行方/收尾）

> 以下文件均为本组在工作区外创建；按“不删除”约束未清理。无仓库内临时文件。

1. `barking shot` 临时目录 `$TMPDIR/barking-shot/26121230-b/`（本机 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-shot/26121230-b/`）：4 个页面 × 6 个文件（`-chrome.log`、`.blocks.tsv`、`.lines.tsv`、`.png`、`.tool.txt`、`.words.tsv`），共 24 个：
   - `codebench-reflow-*`（21:56）
   - `beta-reflow-*`（21:57）
   - `polymarket-reflow-*`（21:57–21:58）
   - `poly-event-page-*`（22:01；其中 `poly-event-page.png` 638,880 B，均 <1 MB）
2. `/tmp` 探测文件（13 个）：
   - 超 1 MB：`/tmp/poly-probe.html` **1,424,317 B**、`/tmp/poly-search.json` **1,088,906 B**（未归档进仓库）。
   - 其余：`/tmp/poly-hist-1d.json`（18,582 B）、`/tmp/poly-event.json`（144,640 B）、`/tmp/poly-market.json`（4,894 B）、`/tmp/gr-models.html`（231,211 B）、`/tmp/spacexsi-news.html`（257,584 B）、`/tmp/grok47.html`（238,757 B）、`/tmp/aa-models.html`（831,605 B）、`/tmp/aa-xai.html`（642,202 B）、`/tmp/gr-pricing.html`（295,679 B）、`/tmp/docs-llms.txt`（75,786 B）、`/tmp/g47card.html`（657,014 B）。

## 7. 超 1 MB 文本/文件检查

- **交付与仓库存档**：无任何 `docs/2612/1230/` 下 `b-*` 文件或交付文本超 1 MB。`sources/` 最大的几个是 HTML（不是纯文本）：`b-spacexsi-modelcard-46.html` 919,425 B、`b-aa-models.html` 831,605 B、`b-spacexsi-modelcard-47.html` 657,014 B、`b-aa-xai-provider.html` 642,202 B；纯文本最大为 `b-docs-grok-llms.txt` 75,786 B（以及 `.txt` 派生文本最大 52,550 B），均远低于 1 MB。
- 交付三份：`sources/evidence-b.md` 约 55 KB、`sources/capture-log-b.md` 约 26 KB、`sources/b-digest.md` 13,825 B，均 <1 MB。
- **仅临时文件超 1 MB**（不在仓库、未归档）：`/tmp/poly-probe.html` 1,424,317 B、`/tmp/poly-search.json` 1,088,906 B。若按切片“超 1 MB 文本须指出”口径，特此列明。

## 8. 抓取失败 / 阻塞与未完成项

- **HTTP 403 阻塞**：`x.ai/news`（清单 #11）→ 官网新闻改用 `spacexsi.com/news`（官方 DBA 域，模型卡明确 xAI/SpaceXAI 可互换）。
- **HTTP 401 阻塞**：GitHub code search（清单 #37，需登录/token，未绕过）；公开的 repo 搜索与 issue 搜索均 200（0 结果）。
- **HTTP 404**：`spacexsi.com/safety/model-cards/grok-4-8`（#23）、`artificialanalysis.ai/models/grok-4-8`（#25）；均为“截至抓取时无公开条目”的证据，不是执行错误。
- **Reddit 热度不可得**：两次 `barking heat` 均被重定向到 `old.reddit.com/login/?reason=lor2`（HTML 而非 JSON），按边界停止；已在 `b-heat1.json`/`b-heat.json` 的 `errors` 中留证。
- **镜像 profile 探测**：官方品牌账号 profile 路径在公开镜像 404，未存档官方机构 profile；账号身份只用 `@elonmusk` profile 与两帖 author/facet 的 id 一致性辅助核对，未登录原站。
- **未找到的一手来源**（不等于不存在）：英文 L4 权威媒体原报道（本组只找到并存档 4 篇中文 L5）；`Codebench v5`/`v4` 的任务规格、题库、分数、发布说明；Grok 4.8 的公开 API 条目、模型卡、公开权重、开放 beta/waitlist；AA 官方 Grok 4.8 页面（404）。
- **未完成项**：本组三项交付（`evidence-b.md`、`capture-log-b.md`、`b-digest.md`）与 B 组候选截图/存档均已完成；未做正文撰写（按任务边界）。B 组候选编号未用满 12 个（实交 8 个图）。无其他未完成项。
