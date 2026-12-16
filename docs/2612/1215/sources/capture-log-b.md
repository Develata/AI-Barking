# B 组抓取与截图日志（1215 期）

> 执行时间：2026-12-17 00:30–00:42 北京时间（UTC+8，本机时区即 UTC+8）。工作目录 `/Users/develata/gitclone/AI-Barking`，分支 `main`，基线 `c9e782bf`。本组只新增 `sources/b-*`、`sources/evidence-b.md`、`sources/capture-log-b.md` 与 `images/13-*`–`images/23-*`（及本组早期裁切版本 `16*`、`17*`，见文末）。不提交、不推送、不删除。
> 未登录任何站点、未读取浏览器 Cookie、未互动；全部为公开页面。`barking fetch` 保存的 `.headers` 已由工具剔除抓取者身份参数。`barking doctor`：Chrome、poppler、Tesseract、oxipng、opencli 等均 ok。
> 截图：按环境说明建立临时包装 `/tmp/chrome-nosandbox.sh`（`exec "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --no-sandbox "$@"`），以 `BARKING_CHROME=/tmp/chrome-nosandbox.sh` 运行 `barking shot page/blocks/block`；headless Chrome 截图及 DOM 文字层均正常，未使用 opencli 浏览器。全部截图为浅色底，无深色底页面。

## 一、网页、RSS、文档抓取记录

自动记录另见 `sources/b-fetch-log.jsonl`；清单见 `b-manifest.tsv`、`b-manifest2.tsv`、`b-manifest3.tsv`、`b-manifest4.tsv`。

| 序号 | 北京时间 | URL | 工具 | 输出文件（均在 `sources/`） | 结果/备注 |
|---|---|---|---|---|---|
| 1 | 12-17 00:31:00 | https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-decision-2/ | `barking fetch` | `b-b-google-blog.html`（459,998 B）、`b-b-google-blog.txt`（954 行）、`.headers` | HTTP 200 ok；页面署 Dec 15, 2026（txt 第 629 行），作者 Felix Yu、Sarah McCarthy（第 649–655 行） |
| 2 | 12-17 00:31:00 | https://artificialanalysis.ai/decision-models/gemini-decision-2 | `barking fetch` | `b-b-aa-gemini-d2.html`（530,870 B）、`.txt`（252 行）、`.headers` | HTTP 200 ok；页面可见 #2 / 34、79、#29 / 34、$341、#7 / 34、123 ms、262k、$0.10；同页 Next.js flight 内嵌 34 个 decisionModel + 4 个 llm 的完整分项数据，已另存 `b-aa-decisions-data.json` |
| 3 | 12-17 00:31:00 | https://artificialanalysis.ai/evaluations/artificial-analysis-decision-index | `barking fetch` | `b-b-aa-decision-index.html`（563,573 B）、`.txt`（307 行）、`.headers` | HTTP 200 ok；含“All evaluations are conducted independently by Artificial Analysis.”（第 36 行）与六项评测权重（第 40–50 行） |
| 4 | 12-17 00:31:00 | https://aistudio.google.com/docs/decisions-api | `barking fetch` | `b-b-aistudio-decisions.html`（128,011 B）、`.headers`（无 `.txt`） | HTTP 200，但 `barking` 判 **blocked**（“正文过短（37 个非空白字符）”）：内容在 `<noscript><pre>` 内，通用正文提取看不到 |
| 5 | 12-17 00:31:05 | https://ai.google.dev/gemini-api/docs/changelog | `barking fetch` | `b-b-gemini-changelog.html`（161,199 B）、`.headers`（无 `.txt`） | HTTP 200，final URL 重定向为 `https://aistudio.google.com/docs/changelog`；**blocked** 同上（noscript）。人工从存档 HTML 的 `<pre>` 抽全文 → `b-changelog-fulltext.txt`（2,149 行，89,170 B；未经清洗仅去标签与实体解码） |
| 6 | 12-17 00:31:06 | https://ai.google.dev/gemini-api/docs/decisions | `barking fetch` | `b-b-decisions-doc.html`（128,002 B）、`.headers`（无 `.txt`） | HTTP 200，final URL 重定向为 `https://aistudio.google.com/docs/decisions-api`；**blocked** 同上（noscript）。人工抽全文 → `b-decisions-doc-fulltext.txt`（1,402 行，48,249 B） |
| 7 | 12-17 00:31:27 | https://artificialanalysis.ai/decision-models/glide-v1-3 | `barking fetch` | `b-b-aa-glide.html`（531,468 B）、`.txt`（252 行）、`.headers` | HTTP 200 ok；slug 确认 `glide-v1-3`（先由 WebFetch 核对显示 #1 / 34、79、$142、$0.04、351 ms，再按 URL 抓取） |
| 8 | 12-17 00:31:27 | https://artificialanalysis.ai/decision-models/gemini-decision-1 | `barking fetch` | `b-b-aa-gemini-d1.html`（530,432 B）、`.txt`、`.headers` | HTTP 200 ok；用于核对“上代 66 分”与分项对比 |
| 9 | 12-17 00:32:06 | https://blog.google/innovation-and-ai/models-and-research/gemini-models/rss/ | `barking fetch` | `b-b-blog-rss.xml`（32,670 B）、`.headers` | HTTP 200 ok；含本篇 `<item>`：标题 “Gemini Decision 2: A frontier decision model”、`<pubDate>Tue, 15 Dec 2026 21:00:00 +0000</pubDate>`，作者 Felix Yu（Principal Scientist, Google DeepMind）、Sarah McCarthy（Product Manager, Google DeepMind） |
| 10 | 12-17 00:32:06 | https://blog.google/feed/ | `barking fetch` | `b-b-blog-feed.html`（444,263 B）、`.txt`（649 行）、`.headers` | HTTP 200 ok；备用全站 feed，未含可用的本篇条目时间，仅留档 |
| 11 | 12-17 00:32:06 | https://developers.googleblog.com/feeds/posts/default?alt=rss 与 `/feeds/posts/default` | `barking fetch` | `b-b-devblog-rss.xml`（15,511 B）、`b-b-devblog-feed.xml`（15,511 B）、`.headers` | HTTP 200；两者同内容（feed 重定向到 `/feeds/posts/default/`），**不含 Decision 2 条目**，未用于发布时间 |
| 12 | 12-17 00:32:38 | https://artificialanalysis.ai/evaluations/aa-omniscience-decision | `barking fetch` | `b-b-aa-omni-eval.html`（362,416 B）、`.txt`（239 行）、`.headers` | HTTP 200 ok；500 道私有题（txt 第 34 行）、十种“I don't know”措辞（第 36 行）、“All evaluations are conducted independently…”（第 40 行） |
| 13 | 12-17 00:32:38 | https://artificialanalysis.ai/evaluations/hle-multichoice | `barking fetch` | `b-b-aa-hle-eval.html`（372,619 B）、`.txt`（276 行）、`.headers` | HTTP 200 ok；509 道文本选择题（txt 第 35 行）、新增可弃答选项（第 37 行） |
| 14 | 12-17 00:32:39 | https://artificialanalysis.ai/evaluations/aa-paperclip | `barking fetch` | `b-b-aa-paperclip-eval.html`（363,727 B）、`.txt`（326 行）、`.headers` | HTTP 200 ok；1,500 份文档、每类 500（txt 第 35 行）、每份 15 个答案作为一次决策（第 37 行） |
| 15 | 12-17 00:32:39 | https://artificialanalysis.ai/methodology/decision-index | `barking fetch` | `b-b-aa-gemini-d2-methodology.html`（270,174 B）、`.txt`（799 行）、`.headers` | HTTP 200 ok；方法论备用，未另摘句 |

### 人工派生文件（均在 `sources/`）

- `b-decisions-doc-fulltext.txt`（48,249 B，1,402 行）：从 `b-b-decisions-doc.html` 的 `<noscript><pre>` 提取的 Decisions API 文档全文。`b-decisions-doc.txt`（46 B，仅 1 行标题）是 `barking html2txt` 因 noscript 只留标题的产物，**不用于摘句**。
- `b-changelog-fulltext.txt`（89,170 B，2,149 行）：从 `b-b-gemini-changelog.html` 的 `<noscript><pre>` 提取的 Release notes 全文。`b-changelog.txt`（46 B，仅标题）同样不用。
- `b-aa-decisions-data.json`（7,983 B）：从存档的 AA 模型页 HTML 内 Next.js flight payload 中提取的 4 个目标模型（`glide-v1-3`、`gemini-decision-2`、`gemini-decision-1`、`nemotron-3-5-decision`）的 `indexScore`、`accuracyIndexScore`、`scores`、`costPerTaskUsd`、`timePerTaskMs`、`brier`、`byDataset` 明细；附全量 `contestants` 的 34 个 decisionModel / 4 个 llm 计数与前 6 排名。**这些未取整小数来自 AA 页面自带的内嵌数据，不是可见渲染文字；可见图表只显示取整整数。**

## 二、检索与去重

| 时间 | 工具/命令 | 结果 |
|---|---|---|
| 00:39:28 | `barking heat docs/2612/1215 b --hn "Gemini Decision 2" --reddit "Gemini Decision 2"` | HN 命中 1 条：id `50911482`，549 分、162 评，2026-12-16 06:07:20（北京），指向 Google 博客；Reddit **失败**：302 到 `old.reddit.com/login/…`，返回 HTML 非 JSON。已写入 `b-heat.json`（含 errors） |
| 00:39:xx | `barking digest docs/2612/1215 b …`（3 组关键词） | 写入 `b-digest.md`：14 份文本，3 组关键词，累计 277 行，9,132 B |
| 00:41:xx | `barking dedup "Gemini Decision 2" "Google Decisions API"` | 均为 **0 处**（比对范围：已发过、近 3 天速览已收与各期标题，共 182 行） |

## 三、页面截图记录（B 组 13–23；上限 13–24）

自动记录另见 `sources/b-shots-log.jsonl`；文字层在 `sources/text-layer/<输出名>.tsv`（工具自动生成）。所有 URL 即下方来源 URL。

| 文件（`images/`） | 来源 URL | 截取方式与块 | 像素 | 说明 |
|---|---|---|---|---|
| `13-blog-ties-top-79-latency.png` | Google 博客 | `b-blogfull` 块 20–21（小节标题 “Faster and more accurate” + 整段） | 1239×347 | 含逐字句 “ties for the top spot … score of 79” 与 “lowers end-to-end API latency to 120-170 ms”，同段带 256K 语境 |
| `14-blog-30b-decisions.png` | Google 博客 | `b-blogfull` 块 19（整段） | 1253×377 | 段首为 “Unlike generative models …”，段末含 “Since we launched the Gemini Decisions API last month … more than 30 billion decisions through the API.”；保留全段上下文 |
| `15-blog-pricing.png` | Google 博客 | `b-blogfull` 块 48–49（“Start building today” + 整段） | 1244×347 | 含 $0.10/1M 输入、$0 输出、AI Studio no-cost tier、shared input billed once per request；保留整段 |
| `16c-aa-gemini-d2-header.png`（**最终采用**） | https://artificialanalysis.ai/decision-models/gemini-decision-2 | `b-aa-d2x`（1280 CSS px 宽）块 13–33 | 2528×1376 | 标题、三张指标卡（#2/34、79；#29/34、$341；#7/34、123 ms）、Comparison Summary 四段（含 “particularly expensive”、median 199 ms、$0.10、$341、median $137）、Technical specifications（Creator Google、Provider Google AI Studio、Input modality、Context window 262k、Input price $0.10 per 1M tokens）完整无右裁 |
| `17c-aa-glide-v13-header.png`（**最终采用**） | https://artificialanalysis.ai/decision-models/glide-v1-3 | `b-aa-glidex`（1280 CSS px 宽）块 11–32 | 2528×1376 | 标题、三张指标卡（#1/34、79；#22/34、$142；#32/34、351 ms）、Comparison Summary（含 “somewhat expensive”、median 199 ms、$0.04、$142、median $137）、Technical specifications（Creator Fastino、Context window 66k、Input price $0.04）完整无右裁 |
| `18-aa-eval-methodology.png` | https://artificialanalysis.ai/evaluations/artificial-analysis-decision-index | `b-aa-eval` 块 5–10（标题、Methodology、权重表） | 1366×1196 | 含 “Artificial Analysis Decision Index v2.1”、方法论说明、六项权重表（30%/15%/15%/15%/15%/10%）；说明 AA 独立评测口径 |
| `19-blog-google-benchmark-table.png` | Google 博客 | `b-blogfull` 块 22（文章内嵌基准表图片） | 1256×728 | Google **自家**基准表（含 AA Decision Index 79 vs 66 等），属 Google 自报，非 AA 原始页；原表小字见图，Tesseract 初读仅作辅助 |
| `20-aa-d2-benchmark-charts.png` | https://artificialanalysis.ai/decision-models/gemini-decision-2 | `b-aa-d2bench`（向下滚动 2300 CSS px）块 6–29 | 1320×3766 | AA “Benchmarks” 区前五张分项图：AA-Paperclip、EvalSafe-O*NET-AA、When2Call、AA-Omniscience-Decision v1.1、HLE-MultiChoice v1.1；含图表标题、坐标标签 “Decision Score”、图例、页内 “21 of 34 models”；柱顶数字为取整整数（如 D2 80/91/96/79/47），未取整值见 `b-aa-decisions-data.json` |
| `21-aa-d2-omniscience-chart.png` | 同上 | `b-aa-d2bench` 块 22–25（单图放大） | 1318×662 | AA-Omniscience-Decision v1.1 Decision Score 柱状图：Gemini Decision 2 **79**、Gemini Decision 1 **66**、GLiDE v1.3 **62**、d1.3-ultra 61、Solon 1.0 61…；保留标题、图表库署名与柱顶数字 |
| `22-aa-d2-hle-chart.png` | 同上 | `b-aa-d2bench` 块 26–29 | 1318×662 | HLE-MultiChoice v1.1 Decision Score：Bison 31B 51、Drex Max v2 50、Gemini Decision 1 49、GLiDE v1.3 45、Gemini Decision 2 **47**；保留标题与柱顶数字 |
| `23-aa-d2-paperclip-chart.png` | 同上 | `b-aa-d2bench` 块 10–13 | 1318×662 | AA-Paperclip Decision Score：GLiDE v1.3 86、Gemini Decision 2 80、Gemini Decision 1 57；保留标题与柱顶数字 |

### 早期裁切版本（未删除，均不用于正文）

| 文件（`images/`） | 来源/方式 | 像素 | 缺陷与处理 |
|---|---|---|---|
| `16-aa-gemini-d2-header.png` | `b-aa-d2`（700 CSS px 宽）块 4–24 | 1344×1656 | 右侧 Technical specifications 列被视口边缘截断；已由 `16c` 取代，作废待清理 |
| `16b-aa-gemini-d2-header.png` | `b-aa-d2w`（1100 CSS px 宽）块 4–25 | 2144×1456 | 右缘仍轻微截断（规格值列）；已由 `16c` 取代，作废待清理 |
| `17-aa-glide-v13-header.png` | `b-aa-glide`（700 CSS px 宽）块 4–23 | 1344×1616 | 同上，右侧截断；已由 `17c` 取代，作废待清理 |
| `17b-aa-glide-v13-header.png` | `b-aa-glidew`（1100 CSS px 宽）块 4–24 | 2144×1376 | 同上，右缘仍轻微截断；已由 `17c` 取代，作废待清理 |

### 截图说明与落盘状态

- 共 11 张有效图（13、14、15、16c、17c、18、19、20、21、22、23），另 4 张早期裁切版本（16、16b、17、17b）待清理；未超 B 组 13–24 上限。
- 截图时均保留表头、单位、图例与上下文；AA 的 Decision Score 为 0–100（AA 图表未单列单位，轴标题即 “Decision Score”）；AA 模型页摘要段落中的价格单位为 USD，延迟单位为 ms。
- 临时中间图与文字层缓存位于 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-shot/26121215-b/`（`b-blogfull.png`、`b-aa-d2x.png`、`b-aa-glidex.png`、`b-aa-eval.png`、`b-aa-d2bench.png` 等）以及 `/tmp/chrome-nosandbox.sh`；均在库外，可清理。
- 所有 `sources/b-*` 文本均 < 1 MB；最大文本为 `b-b-aa-decision-index.html`（563,573 B），最大 `.txt` 为 `b-changelog-fulltext.txt`（89,170 B）。无单个文本超 1 MB。

## 四、失败与限制汇总

1. `ai.google.dev/gemini-api/docs/decisions` 与 `/changelog` 的 `barking fetch` 均被判 **blocked**（页面内容在 `<noscript><pre>`，非 JS 正文）；已从保存的 200 HTML 人工抽取全文到 `b-*-fulltext.txt`，可正常核对。`barking html2txt` 生成的 `b-decisions-doc.txt`、`b-changelog.txt` 只有标题，弃用。
2. Reddit 热度搜索失败（302 到登录页，非 JSON），仅有 HN 1 条；不将热度作论据。
3. AA 页面的未取整分数（78.6278 / 79.1375 等）与准确率、弃答率、Brier 中位数只存在于同页内嵌数据；页面可见柱状图只显示整数。已在 `evidence-b.md` 标明来源层次。
4. AA 页面为动态渲染页，数值随抓取时点变化；本日志数值均为 2026-12-17 00:31–00:39 北京时间快照。
5. Google 官方 `/docs/pricing#gemini-decision-2` 定价锚页未单独抓取；定价与免费层依据 Google 博客（官方）两处原句及 changelog/文档的计费说明，未绕过任何付费墙。
