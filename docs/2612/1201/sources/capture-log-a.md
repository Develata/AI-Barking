# 1201 期 A 组抓取日志

执行方 Claude Sonnet 5.5（claude-sonnet-5-5）。时间为北京时间（UTC+8），2026-12-02。`barking fetch` 逐条结果见 `a-fetch-log.jsonl`；截图动作见 `a-shots-log.jsonl`（含若干中间渲染记录）；热度见 `a-heat.json`、`a-hn-<id>.json`。

## 一、文本与页面存档

| 时刻 | URL | 工具 | 结果 | 存档 |
|---|---|---|---|---|
| 23:46 | aboutamazon.com/amazon-ergo；HF LICENSE.md（blob 与 raw）；HF 模型卡与 raw README；HF API（模型、commits、tree）；techcrunch.com 首页（误取，非文章页）；artificialanalysis.ai/models/amazon-ergo；aws.amazon.com/bedrock/pricing/ | `barking fetch`（前缀 a） | 11 条 ok | `a-official`、`a-license`、`a-licenseraw`、`a-hfcard`、`a-hfreadme`、`a-hfapi`、`a-hfcommits`、`a-hftree`、`a-techcrunch`（首页，无用）、`a-aa`、`a-bedrock`（Bedrock 定价页为动态页，文本中 Ergo 只有菜单项，无价格数值，价格取自模型卡与产品定价页） |
| 23:47 | techcrunch 文章页、cnbc、wired、AWS What’s New、aws.amazon.com/products/ergo/、Bedrock 模型卡、Raschka 博客、SGLang、vLLM、HF collection、AA providers | `barking fetch` | 11 条 ok | `a-tc-article`、`a-cnbc`、`a-wired`、`a-awswhatsnew`、`a-awsproduct`、`a-bedrockcard`、`a-raschka`（未读，仅存）、`a-sglang`、`a-vllm`、`a-hfcollection`、`a-aabench` |
| 23:47 | aws.amazon.com/products/ergo/pricing/；Bedrock 定价页（重复一次） | `barking fetch --force` | ok | `a-awspricing`；`a-bedrockpricing2`（与 `a-bedrock` 重复） |
| 23:46 | HN 50718402、50718410、50718454 与关键词 “Amazon Ergo” | `barking heat` | HN 成功；Reddit 搜索被 old.reddit.com 登录页拦截（响应非 JSON） | `a-hn-50718402.json`、`a-hn-50718410.json`、`a-hn-50718454.json`、`a-heat.json` |
| 23:48 | `opencli reddit search "Amazon Ergo"`、`opencli reddit subreddit LocalLLaMA` | opencli（只读命令） | 失败：两次均 SECURITY_BLOCK（Reddit 返回 HTTP 403 “blocked by network security”），未重试，未登录 | 无；r/LocalLLaMA 分数未取到 |
| 23:57 | artificialanalysis.ai/leaderboards/models；/models/open-source | `barking fetch` | 2 条 ok | `a-aalb`、`a-aaopen` |
| 23:58 | qbitai 文章、caixin、panews；coindesk 中文页 | `barking fetch` | 3 条 ok；coindesk 中文页 429 blocked，未重试 | `a-qbitai`、`a-caixin`、`a-panews` |
| 23:58 | WebSearch、Exa 搜索（中文关键词） | WebSearch / `web_search_exa` | WebSearch 无相关结果；Exa 给出官方页元数据与中文稿线索（财新、量子位、TechNews、PANews、CoinDesk 中文、NewToken） | 仅用于找 URL；TechNews、CoinDesk、NewToken 未存档 |
| 23:50 | cn.bing.com 搜索页 | curl | 无可解析结果 | 无（临时文件在 scratchpad，不入仓库） |
| 23:55 | `a-official.html` 元数据 | grep | `article:published_time` 2026-12-01T17:45:05.191Z | — |

## 二、截图（A 组 01–12）

所有页面均匿名渲染，截图内无账号信息；opencli 的会话是公开页面（aboutamazon.com、HF LICENSE.md、SGLang 文档），页面未登录。浏览器翻译插件图标（粉色圆形）出现在 opencli 截图右缘，已在裁切时排除。裁切一律用 `barking shot cropbox`（只裁切不改像素）。

| 文件 | 来源 URL | 工具与参数 | 备注 |
|---|---|---|---|
| 01-official-top.png | aboutamazon.com/amazon-ergo | `barking shot render --width 700 --height 3000 --scale 2`（匿名 headless Chrome，DPR 2），cropbox [0,250,1400,1905] | 标题、副标题、作者、“Published: December 01, 2026”、前三段含 “first among U.S. open-weights” 句；页面顶部通知条与导航栏已裁掉；浅色底 |
| 02-official-speed-price.png | 同上 | opencli 后台窗口，隐藏固定定位的页头与目录栏（仅消除截图遮挡，不改正文），`document.documentElement.style.zoom=1.6`，`--width 1400 --height 1500`，cropbox [0,50,1336,1255] | “Built for speed” 段 + Bedrock 价格卡 + Turbo 段开头。像素比约 1.6，非 2（见下方说明） |
| 03-official-turbo.png | 同上 | 同上，cropbox [0,20,1336,420]（取自 700 高的视口截图） | Turbo 段全文，下接 “How we built Ergo” 段 |
| 04-table-a.png | 同上 | 同上；表格容器 `.tablewrap` 横向滚动位置 0；cropbox [30,0,1336,1375] | 表头、固定列（Benchmark、Ergo）与 Kimi K3.1 Pro、GLM 5.3、Mistral Large 4、Muse Spark Open，含表注；“Open weights” 组 |
| 05-table-b.png | 同上 | 同上，`scrollLeft`=441.6 | Beam、Inkling 2 Small、Nemotron 3 Ultra、Fable 5.2（表头 “Open weights” 分组名可见，“Closed weights” 分组名在右侧，本张只见 Fable 5.2 列头） |
| 06-table-c.png | 同上 | 同上，`scrollLeft`=883.4（最右） | Opus 5.5、GPT-6 Astra、GPT-5.5、Opus 4.8，表头 “Closed weights (reference)” |
| 07-official-ai-swe-cost.png | 同上 | 同 02，cropbox [0,40,1336,420] | AI SWE 速度/成本对比图：14.3 / 21.7 分钟，$1.41 / $1.58，“50% faster and 10% lower cost vs Kimi K3.1 Pro” |
| 08-license-s3-s4.png | huggingface.co/Amazon-FMR/Ergo/blob/main/LICENSE.md | opencli：取页面渲染后的 `article`/`.prose` 克隆到空白页以去掉 HF 页头（含登录态区域），强制深字白底（HF 页为深色主题，克隆后文字色为浅灰，故统一设为 #1a1a1a），zoom 1.6，`--width 1400 --height 1500`，cropbox [60,40,1336,1215] | 文字与编号由页面原样渲染；版式为克隆后版式，不是 HF 页原貌；含开头授权句与第 1–4 条（第 3 条全文含 “Model as a Service business” 定义与豁免） |
| 09-license-exhibit-a.png | 同上 | 同 08，滚动到 “EXHIBIT A - Acceptable Use Policy”，`--height 2000`，cropbox [60,0,1336,2000] | “Dated: December 1, 2026”、Prohibitions 全部条目（含 “intentionally circumvent safety measures”）、Responsible AI Requirements（“under the age of 18”） |
| 10-sglang-hardware.png | docs.sglang.io/cookbook/autoregressive/Amazon/Ergo | `barking shot render --width 700 --height 7500 --scale 2`，cropbox [0,6320,1400,7110] | “Official checkpoints” 表：权重精度、仓库、下载大小、最小 NVIDIA GPU 配置；深色底页面；下缘露出下一行文字的上半（Resources 行被截断，不影响表格） |
| 11-aa-model-page.png | artificialanalysis.ai/models/amazon-ergo | `barking shot render --width 700 --height 3000 --scale 2`，cropbox [0,230,1400,2400] | 指数 38（#2/35）、性能 8.5 分钟/277 tok/s、成本 $1.67、输出 171M token 与 AA 文字摘要；页面右上有 “Premium / Log in” 按钮（匿名），已裁掉顶栏；浅色底 |
| 12-zh-title-qbitai.png | qbitai.com/2026/12/514404.html | `barking shot render --width 700 --height 3000 --scale 2`，cropbox [0,170,1400,640] | 标题、“十三”、2026-12-02 14:22:10、来源 量子位、标签行 “万亿参数，2200 Token/s”；作者头像为站点默认占位图 |

说明与限制：
- 04–06、02、03、07、08、09 来自 opencli 的 zoom 1.6（视口截图，DPR 1），有效像素比约 1.6，低于要求的 2；表格宽 1733 CSS px，在 1400 px 宽度上限内无法以 2 倍整表呈现，故分三张并保留固定列。如需 2 倍版，可对每张单独缩小范围另截。
- 官方稿页面用 opencli 的整页截图（`--full-page`）会错位（只渲染了页面中段），故改用 headless render 与分段视口截图；记录在案，未留下试验文件于 images/。
- 截图 01 与 12、10、11 取自匿名 headless Chrome 渲染（`barking shot render`）。
- AWS Bedrock 模型卡价格表、Bedrock 区域表未截图（文本存档 `a-bedrockcard.txt` 可引）；HF 模型卡 “Download size” 表未单独截图（SGLang 的 Official checkpoints 表含下载大小）；Turbo 与速度见 02、03。

## 三、未完成与限制

- Reddit：未取到（两路均被拦截），r/LocalLLaMA 分数未记。
- Turbo 申请方式与条件：Bedrock 模型卡、产品页、定价页、What’s New 均未写，记为未找到。
- 中文“开源最强”“全面开源”类标题：未找到字面标题；中文稿只深读了量子位与财新（财新只读到开头）。TechNews、CoinDesk 中文页（429）、NewToken 未取全文。
- Wired 对 Opus 5.5 成本 “a tenth” 的说法在官方稿中未找到对应句（只核了官方稿文本，未核其他 Amazon 材料）。
- Raschka 博客 `a-raschka.*` 已存档，未阅读，未引用。
- 官方发布时刻来自页面元数据，未核 re:Invent 日程与官方 X 帖。
- 泄露自查：对 `docs/2612/1201/` 下 `a-` 前缀文件与 A 组图片 grep 维护者姓名与本机路径，无命中；shots 日志只记仓库内相对路径与 URL。HN 存档为公开评论文本。

## 四、本组产生的待删除文件

- `docs/2612/1201/sources/a-bedrockpricing2.html`、`a-bedrockpricing2.headers`、`a-bedrockpricing2.txt`（与 `a-bedrock.*` 重复）
- `docs/2612/1201/sources/a-techcrunch.html`、`a-techcrunch.headers`、`a-techcrunch.txt`（误取首页，文章已存为 `a-tc-article.*`）
- 超过 1 MB 的文件均为 HTML 原件（`a-official.html` 2.9 MB、`a-aalb.html`、`a-wired.html`、`a-aa.html` 等），按规则不入库，只传网盘；文本存档均小于 1 MB。
