# 1208 期 B 组取证：Nano Banana 3 模型卡（主帖第二条）

取证时间：2026-12-10 00:02–00:30（北京时间，本机 UTC+8）。执行：Sonnet 5.5（claude-sonnet-5-5）。所有存档在 `docs/2612/1208/sources/b-*`，抓取记录见 `capture-log-B.md`。

文件名对应：`b-card`（模型卡 HTML）、`b-cardpdf`（模型卡 PDF，仅本地）、`b-blog`（官方博客）、`b-modelpage`（DeepMind 产品页）、`b-geminiapp` / `b-flow` / `b-cloud` / `b-antigravity`（各产品官方博客）、`b-pricing-opencli.txt`（Gemini API 价格页，opencli 取）、`b-arena-edit-opencli.txt` / `b-arena-t2i-opencli.txt` / `b-arena-multiedit-opencli.txt`（Arena 榜单页文本）、`b-hn*`（HN 页与 Algolia JSON）、`b-x-*`（媒体与第三方页）。

## 事实清单

状态口径：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。截图列的“后补”表示正文定稿后由主执行方按“原文摘句”在存档 `.txt` 里找块出图。

### B1 发布时间、产品名、上线范围、价格、开放范围

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| 产品名 Nano Banana 3（官方页面写“Gemini Nano Banana 3”于 API 与合作方引文；API 模型 ID `gemini-nano-banana-3`） | L1 | https://blog.google/innovation-and-ai/models-and-research/gemini-models/nano-banana-3/ ；https://ai.google.dev/gemini-api/docs/pricing | “Nano Banana 3 brings precise creative control to your images”；价格页：“gemini-nano-banana-3” | 后补（博客首屏） | 价格页需 opencli 取（匿名 curl 只得空壳），已存 `b-pricing-opencli.txt`（已把页面里的账号邮箱替换为占位符） | 已找到 |
| 发布时刻 | L1 | 同上（页面 JSON-LD） | 页面元数据 `"datePublished": "2026-12-08T17:00:00+00:00"`；页面可见日期 “Dec 08, 2026”；`"dateModified": "2026-12-08T18:57:28.179257+00:00"` | 后补 | UTC 2026-12-08 17:00 = 北京时间 2026-12-09 01:00（美西 2026-12-08 09:00 PST）。官方可见页面只写日期，精确时刻来自页面元数据（推断为发布时刻）。博客在发布后约 2 小时被修改过（dateModified），改了什么未知。Gemini app 博客 `datePublished` 同为 17:00 UTC、Flow 博客同；Google Cloud 博客页面文字 “December 8, 2026”，元数据只有日期 `2026-12-09`，官方未给时刻。模型卡页面顶部 “Published 8 December 2026”，另一处 “Published: December 2026”，无时刻 | 已找到 |
| 上线产品 | L1 | 博客 “Try Nano Banana 3” 一节 | “Starting today, Nano Banana 3 is rolling out globally:” “For everyone: Try it in the Gemini app, Google Search, and Gemini Notebook. If you’re a Google AI Pro, Ultra, or AI Pro for Education subscriber, try it in the Google Pics app and inside Google Docs, Slides, and Drive.” “For creatives and designers: Try it in Google Flow … with access to additional tools for Google AI Pro and Ultra subscribers, or try it in the creative tools you already use like Adobe, Comfy, Figma Weave, and many more.” “For builders: Try it in Google Antigravity, build with the Gemini API paid tier, and try it in Google AI Studio with a paid API key or if you’re a Google AI Pro or Ultra subscriber.” “For enterprises: Try it in Gemini for business via the API and rolling out to the agent, in the Google Pics app and inside Google Docs, Slides, and Drive for select Google Workspace Business and Enterprise subscriptions, and in Google Ads.” | 后补 | 分批推送（“rolling out”）。脚注 1：“Disclaimer: Available to users 18+ in certain products” | 已找到 |
| 开放范围（Gemini app） | L1 | https://blog.google/innovation-and-ai/products/gemini-app/nano-banana-3-gemini-app/ | “All Gemini users 18 and older have access to Nano Banana 3, though limits vary depending on your subscription.”；“You can create up to four images at once — or up to 10 for Google AI Pro and Ultra subscribers” | 后补 | 额度“因订阅而异”，官方未给具体张数上限（只给一次 4 张/10 张） | 已找到 |
| 价格（Gemini API） | L1 | https://ai.google.dev/gemini-api/docs/pricing | “Input price Not available $1.50 (text/image/video)”（Free Tier 列 Not available，Paid Tier 列 $1.50）；“Output price … $30.00 (images) Equivalent to $0.0336 per 1K image, $0.0504 per 2K image, $0.113 per 4K image, and $0.3402 per 8K image.” | 后补（价格页需 opencli 登录态页，**不入配图**；可引文字） | Standard；Batch 为半价（1K $0.0168）。免费层“Not available”。同页 Nano Banana 2.1：同样 $0.0336 / $0.0504 / $0.113（无 8K）；Nano Banana Pro $0.134 per 1K/2K、$0.24 per 4K。价格页取于登录会话（Google 开发者账号），仅存文字并已脱敏 | 已找到 |
| 价格（Google Cloud / Gemini for business） | L1 | https://cloud.google.com/blog/products/ai-machine-learning/announcing-nano-banana-3 | “at the same price as Nano Banana 2.1 ($0.034 / image at 1K)” | 后补 | 与 API 页 $0.0336 四舍五入一致 | 已找到 |
| 精确时刻 | — | — | 官方可见页面均只写日期 | — | “官方未给时刻”（可见页面）；元数据 17:00 UTC | 部分支持 |

### B2 模型来源

| 说法 | 级 | 一手来源 URL | 原文摘句 | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| 由 Gemini 3.6 Flash 改造，部分新能力由其他 Gemini 模型（如 Gemini 4 Hydrogen）提供 | L1 | https://deepmind.google/models/model-cards/nano-banana-3/ | “Nano Banana 3 is a member of the Gemini 3 series of models” ；“Nano Banana 3 is adapted from Gemini 3.6 Flash.” ；“Certain new extended capabilities are enabled by other Gemini models, e.g. Gemini 4 Hydrogen.” ；训练数据/硬件/软件各节：“Nano Banana 3 is adapted from Gemini 3.6 Flash. For more information about …, see the Gemini 3.6 Flash model card” | `images/13-card-model-deps.png` | 卡里归入“Gemini 3 series”，因此不能写成“底座是 Gemini 4”；“其他 Gemini 模型”启用哪些“新扩展能力”，卡里未说明。Frontier Safety 一节：“we rely on our evaluations of Gemini 3.1 Pro and Gemini 3.7 Flash”，并“Certain new extended capabilities are enabled by other Gemini models, e.g. Gemini 4 Hydrogen. For more information on our frontier safety for these capabilities, read Gemini 4 Hydrogen Model Card” | 已找到 |

### B3 内部评测数字与方法

方法（卡内原文，`images/14-card-eval-method.png`）：“SxS human eval to get Elo across diverse T2I, Editing on overall preference, design quality, etc.” ；“Single sided AutoRater on factuality, text rendering, transparency and agentic tasks.” ；“Capabilities / Benchmarks … diverse Text-to-Image (T2I) and editing internal evals” ；“Regression sets: popular use cases observed on Gemini 2.5 Flash Image (Nano Banana), Gemini 3 Pro Image (Nano Banana Pro), and Nano Banana 2.1 to ensure Nano Banana 3 does not show any noticeable regressions.” ；“Results as of December, 2026 are listed below:”。表头“Nano Banana 3 (Thinking) / Nano Banana 2.1 (Thinking) / GPT-Image-2.5 Sunburst”，“Notes”列为空。**卡里没有写：样本量、评审人数与来源、提示词数量与来源、± 的含义（是否 95% 置信区间）、GPT-Image-2.5 Sunburst 的 effort/质量档、这些 Elo 的基准点。** 这是 Google 自家内部评测（L1 自家），不是独立第三方评测。

逐项核对（模型卡 `b-card.txt` / PDF `b-cardpdf.txt` 一致）：

| 说法（扫描） | 级 | 一手来源 URL | 原文摘句（逐字，表内行） | 截图文件 | 条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 透明度 NB3 0.930 / NB2.1 0.429 / Sunburst 0.922 | L1 | 同模型卡 | “Transparency0.930.4290.922”（HTML 表格单元：0.93 / 0.429 / 0.922） | `images/15-card-results-t2i.png` | 单侧 AutoRater 分数（非 Elo），0–1 量纲；卡里写作 “0.93”（扫描写 0.930，数值一致）；NB3 比 Sunburst 高 0.008 | 已找到 |
| 颜色控制 Elo 1033±20.5（旧版 879±14.5，Sunburst 1146±17） | L1 | 同 | “Color Control1033 ± 20.5879 ± 14.51146 ± 17.0” | `images/15-card-results-t2i.png`、`images/20-card-chart-t2i-elo.png` | 人工并排（SxS）Elo。**NB3 低于 Sunburst 113 分**，高于旧版 154 分。此行是 NB3 在卡中对 Sunburst 落后最多的一项 | 已找到 |
| 角色一致性 1053±14（旧版 960±20，Sunburst 1016±9） | L1 | 同 | “Character Consistency1053 +/- 14960 +/- 201016 +/- 9” | `images/16-card-results-edit.png`、`images/22-card-chart-edit-elo.png` | SxS Elo | 已找到 |
| **风格化 1040±17.5 低于旧版 1098±13**（Sunburst 970±11.5） | L1 | 同 | “Stylization1040 ± 17.51098 ± 13.0970 ± 11.5” | `images/16-card-results-edit.png`、`images/22-card-chart-edit-elo.png`（图中 Stylization 一组，NB2.1 柱最高） | **已确认**：NB3 比 NB2.1 低 58 分（两者误差 ±17.5 / ±13），比 Sunburst 高 70 分。卡里 “Regression sets … to ensure Nano Banana 3 does not show any noticeable regressions” 与此行并存；卡里没有解释该项为何低于旧版 | 已找到 |
| 图层分解 1109±24（Sunburst 997±17，旧版无数据） | L1 | 同 | “Layer Decomposition1109 +/- 24-997 +/- 17” | `images/16-card-results-edit.png` | 旧版栏为 “-”。此行及 Layered SVG（“1093 ±14 / - / 994 ± 18”）NB2.1 均无数据，等于没有可比的旧版基线 | 已找到 |
| 其余各项（便于对照） | L1 | 同 | Visual Design “1015 ± 19.5 / 993 ± 13.0 / 1012 ± 13.0”；Font Control “1034 ± 19.5 / 926 ± 15.0 / 1045 ± 14.0”；World Knowledge “0.776 / 0.600 / 0.738”；Text Rendering “0.716 / 0.592 / 0.652”；Agentic Thinking “0.601 / 0.201 / 0.450”；Mask/Ink-Based Editing “1072 +/- 16 / 972 +/- 14 / 1065 +/- 16”；Product Consistency “1053 +/- 15 / 979+/- 12 / 1003 +/- 11”；Precise Edit “0.824 / 0.701 / 0.794” | `15-`、`16-` | 字体控制 NB3 低于 Sunburst 11 分、视觉设计高 3 分，均在各自 ± 范围内（推断：看不出差别）；蒙版/墨迹编辑高 7 分，误差 ±16，同理 | 已找到 |
| 官方图表版（含误差线） | L1 | https://deepmind.google/models/nano-banana/nano-banana-3/（“Model evaluations”） | 图 alt：“A bar chart comparing Text-to-Image Elo ratings for Nano Banana 3 (Thinking), Nano Banana 2.1 (Thinking), and GPT-Image-2.5 Sunburst across Visual Design, Color Control, Font Control, and Layered SVG.” ；“Image Editing … Higher is better”，纵轴 700–1200 | `images/20-card-chart-t2i-elo.png`、`images/22-card-chart-edit-elo.png` | 产品页 4 个标签：Text-to-Image (Elo Intervals)、(AR)、Image Editing (Elo Intervals)、(AR)。**图的纵轴从 700 起**，不是从 0 起，柱高差被放大（图内可见）。截图方式：从页面取该图片的 URL 渲染（w1440 图缩到 1320 px 宽），不是页面整页截图，已在 capture-log 说明 | 已找到 |

关于“图中柱高与 Elo 差”的概率含义：卡与产品页都没有定义 Elo 量纲。若按常用 Elo 公式（400 分 = 10 倍胜率比）推断：113 分约对应 66% 对 34% 的胜率；这是**推断，非官方口径**，不要写进正文，只供吠点估量。

### B4 模型卡写明的限制与已知问题

| 说法 | 级 | 一手来源 URL | 原文摘句 | 截图文件 | 条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 限制：小文字、长段落、角色一致性、遮罩编辑 | L1 | https://deepmind.google/models/model-cards/nano-banana-3/ “Known Limitations” | “Nano Banana 3 may exhibit some of the general limitations of foundation models, such as hallucinations. There may also be occasional slowness or timeout issues.” ；“Nano Banana 3 still has room for quality improvements in several areas:” ；“Poor text rendering in small text (often blurry in 1K outputs), long paragraphs, page length” ；“Character consistency is not always perfect between input images and generated output image” ；“Partial instruction following and ink persistence in masked/doodle based editing” ；“During image editing, we observe rare instances of persistent subject pose, where structural alignment from the input image is retained in the generated output image” ；“Occasional confusion around spatial localisation (e.g. left/right etc.)” ；“Limitations in using advanced capabilities with world knowledge, 3D reasoning and factuality” ；“In addition to this, we are continually working to improve jailbreak resistance and have recently strengthened the mitigations across Frontier Safety.” ；“The knowledge cutoff date for Gemini 3.6 Flash is March 2026 – users can expect updated information for some domains while in others they may find that the model’s knowledge is limited to January 2025 (in line with the Gemini 3 Model Family).” | `images/17-card-limitations.png`（含 “Known Limitations” 全段至 jailbreak 一句；知识截止一句在其后，存档 `.txt` 里有，要截另补） | 扫描称“小文字、长段落、角色一致性、遮罩编辑”：与原文一致，且原文另有 3 项扫描未提：persistent subject pose、left/right 空间定位混淆、世界知识/3D/事实性高级能力受限，以及 jailbreak 抗性仍在改进 | 已找到 |

### B5 Arena 独立榜单

读取：Arena（arena.ai）2026-12-10 约 00:05–00:08 北京时间；页面标注日期 “Dec 9, 2026”（页面首次加载时短暂显示 “Dec 8, 2026”，同一会话内刷新后变为 Dec 9，说明站点日期随更新滚动）；Arena 页面不显示具体更新时刻。表中只有“排名、分数、单张成本（P50）”，页面“View all”展开后仍未显示票数与置信区间列（柱状图上有误差线，无数值）。

| 说法 | 级 | 一手来源 URL | 原文摘句（页面文本，逐字） | 截图文件 | 条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 单图编辑榜 NB3 第 4 | L3 | https://arena.ai/leaderboard/image/image-edit/single-image | “Dec 9, 2026 / 32,863,427 votes / 66 models”；榜：“1 GPT-Image-2.5 Sunburst 1,518 $0.05；2 GPT-Image-2.5 Flare 1,485；3 GPT-Image-2.6 Sunburst (Medium) 1,481；4 Gemini Nano Banana 3 1,480 N/A；5 MAI-Image-2.7 1,474；6 GPT-Image-2 (Medium) 1,461；7 GPT-Image-2.6 Flare (Medium) 1,458；8 Grok Imagine Image 2.0 1,438；9 MAI-Image-2.6 1,427；10 Grok Imagine Image 2.0 (20260801) 1,419；11 Seedream 5.5 1,417；12 Gemini Nano Banana 2.1 1,416” | `images/18-arena-edit-top.png`（深色底页面；含标题、日期/票数/模型数行、柱状图、前 12 行，已裁掉浏览器翻译插件图标） | **第 4，与扫描一致**。前三名均为 OpenAI GPT-Image 系列（2.5 Sunburst、2.5 Flare、2.6 Sunburst Medium）。NB3 与第 3 名只差 1 分（1,480 vs 1,481），与第 5 名差 6 分，本页无置信区间数值，不能判断统计上是否可分。NB3 比 NB2.1（1,416，第 12）高 64 分。成本栏 NB3 为 “N/A”。总票数是该榜整体票数，不是 NB3 的票数。另：榜首页 chart 区域标签与表格相差一行（图表标注 1,474 对应 NB3 位置），以下方“MODEL RANKING”表为准 | 已找到 |
| 文生图榜名次 | L3 | https://arena.ai/leaderboard/image/text-to-image （Overall 标签） | “Dec 9, 2026 / 7,281,712 votes / 89 models”；榜：“1 GPT-Image-2.5 Sunburst 1,429；2 GPT-Image-2.6 Sunburst (Medium) 1,415；3 GPT-Image-2.5 Flare 1,399；4 GPT-Image-2 (Medium) 1,381；5 MAI-Image-2.7 1,377；6 GPT-Image-2.6 Flare (Medium) 1,375；7 Gemini Nano Banana 3 1,356；8 MAI-Image-2.6 1,329；9 Grok Imagine Image 2.0 1,317；10 Gemini Nano Banana 2.1 1,305” | `images/19-arena-t2i-top.png`（Overall 标签；深色底） | **第 7 / 89**；比第 1 名低 73 分；NB2.1 第 10（1,305），NB3 高 51 分 | 已找到 |
| 多图编辑榜（顺手） | L3 | https://arena.ai/leaderboard/image/image-edit/multi-image | “10,057,153 votes / 51 models；1 GPT-Image-2.5 Sunburst 1,527；2 Gemini Nano Banana 3 1,498；3 GPT-Image-2.6 Sunburst (Medium) 1,491” | 后补（如需；文本在 `b-arena-multiedit-opencli.txt`） | 第 2 | 已找到 |
| 另一独立榜 Artificial Analysis 文生图（顺手） | L3 | https://artificialanalysis.ai/image/leaderboard/text-to-image | 页面摘要句：“The top models on AA-Image-T2I v2.1 by Elo rating are: 1. GPT Image 2.6 Sunburst (max) (Elo 1266), 2. GPT Image 2.6 Flare (max) (Elo 1227), 3. GPT Image 2.5 Sunburst (max) (Elo 1227), 4. Nano Banana 3 (Elo 1212), and 5. GPT Image 2.5 Flare (max) (Elo 1211).” | 后补（本组未截） | 抓取时刻 2026-12-10 00:09；第 4；Elo 刻度与 Arena 不同，不可混比 | 已找到 |

### B6 官方宣传说法 vs 模型卡

| 说法 | 级 | 一手来源 URL | 原文摘句 | 截图文件 | 对照（卡内） | 状态 |
|---|---|---|---|---|---|---|
| “最好/最精确” | L1 | 博客；DeepMind 产品页 | 博客：“Nano Banana 3 is our best and most precise image model yet.”；“our most capable image model built for precise creative control and editing”；产品页：“Our best and most precise image model yet.” | 后补（博客首屏） | “yet”是对 Google 自己此前模型的比较；官方未写“超过 GPT-Image”。卡内唯一对外对手是 GPT-Image-2.5 Sunburst；Arena 上 2.6 Sunburst (Medium) 位次反而在 NB3 之上（单图编辑第 3 名） | 已找到 |
| 颜色控制 | L1 | 博客；Gemini app 博客 | 博客：“Recolor an object with a specific hex code, or restyle text by naming a font.”；Gemini app 博客：“The experiences in the image gallery and editor are unlocked by Nano Banana 3: elegant typographic control, color accuracy, transparency, character consistency and real-world knowledge.” | 后补 | 卡：Color Control 1033 对 Sunburst 1146（落后 113）；Font Control 1034 对 1045 | 已找到 |
| 文字渲染 | L1 | 博客 | “Render crisp, legible text, or translate copy inside existing visuals.” | 后补 | 卡：“Poor text rendering in small text (often blurry in 1K outputs), long paragraphs, page length”；但卡内 Text Rendering AutoRater NB3 0.716 对 Sunburst 0.652（领先）。两者并存 | 已找到 |
| 角色一致性 | L1 | 博客 | “directly addresses top user feedback from the past year, introducing more granular controls, transparent backgrounds, reliable character consistency, and high-quality multi-turn edits.” | 后补 | 卡 Limitations：“Character consistency is not always perfect between input images and generated output image” | 已找到 |
| 局部编辑“其余不动” | L1 | 博客 | “This lets users target and edit a single object while keeping the rest of the scene completely untouched.”；“edit it while the rest of the scene stays intact” | 后补 | 卡：“Partial instruction following and ink persistence in masked/doodle based editing”；“rare instances of persistent subject pose” | 已找到 |
| 补全被遮挡内容 | L1 | 博客 | “Nano Banana 3 fills in what was hidden behind each piece” | 后补 | 卡未讨论；HN rafram 评论指出这是“猜”（见 B7） | 已找到 |
| 风格化 | L1 | 博客 / Gemini app 博客 | 博客 “Brand and style control: Keep a style consistent across images using multiple reference images”；Gemini app：“Create your custom style” | 后补 | 卡：Stylization 1040 低于旧版 1098；博客与产品页未提这一项 | 已找到 |
| 分辨率 | L1 | 博客 | “improved instruction following across native 1K and 2K outputs, with options to upscale up to 4K and 8K.” | 后补 | 原生 1K/2K，4K/8K 是放大选项；API 价格页把 8K 单独定价 $0.3402/张 | 已找到 |
| 世界知识 | L1 | 博客 | “Real-world knowledge: Grounded in the Gemini model’s real-world knowledge and web search, Nano Banana 3 more accurately renders specific subjects and real-world concepts.” | 后补 | 卡 Limitations：“Limitations in using advanced capabilities with world knowledge, 3D reasoning and factuality” | 已找到 |

### B7 热度与社区质疑

`barking heat` 取于 2026-12-10 00:02:59（北京时间）：HN 主帖 50810966 “Nano Banana 3”，**1211 分 / 556 评**（Algolia 口径；页面头部 1210 分 / 556 评，抓取时间 00:02），发布于 12-09 01:03（北京时间），距发帖约 23 小时；同题另有 3 条低热度条目（50810916 7 分、50811210 5 分、50822308 2 分 “HN voters liked Nano Banana 3 the more they were exposed to it” micjm.com）。扫描称“1080 分 512 评”是更早的读数，数值差异是时间增长，非错误。Reddit 搜索 `old.reddit.com` 返回登录页（失败，见日志），Reddit 热度未取。

HN **不显示评论分数**（Algolia 的 points 为空）；下面用“回复数”代替热度，仅作线索 L6，进正文前须核实。

| 评论 | 回复数 | 内容 | 判断 |
|---|---|---|---|
| rafram，https://news.ycombinator.com/item?id=50811146 | 7 | 引博客句 “Nano Banana 3 fills in what was hidden behind each piece”，称 “No it doesn't! It guesses what was most likely hidden behind each piece!” | 对博客用词的质疑，有道理（生成式补全是推测），可作吠点线索；官方博客原句见 B6 |
| seizethecheese，https://news.ycombinator.com/item?id=50812110 | 81 | 自建 HN 盲投页对比 NB3 与 2.1：7k 票时 NB3 胜率约 60%，并说“很多图里 2.1 获胜”，见其 https://micjm.com/blog/nano-banana-v3-vs-v2-1/ | 非官方、投票者为 HN 读者、提示词为评论者自选；样本数与胜率均为评论者自述，未复核；可说明“NB3 对 2.1 多数赢、但不是全赢” |
| AM1010101，https://news.ycombinator.com/item?id=50812346 | 18 | “Still fails my knot test”（水手结图，图为 imgur 外链） | 单个提示的轶事 |
| vunderba，https://news.ycombinator.com/item?id=50814152 | 2 | “proprietary models such as the gpt-image series have supported alpha transparency since v1. And recently we got open-weight models like Qwen-Image 2.1, which supports RGBA.” | 针对“透明背景是新能力”的反驳；链接指向 Qwen-Image-2.1 GitHub 与 OpenAI cookbook，未复核。注意卡内 NB2.1 透明度 AutoRater 为 0.429（非零），NB3 的“新”是相对 Google 自己旧版 |
| minimaxir，https://news.ycombinator.com/item?id=50811960 | 3 | 称自己的测试里 NB3“substantially better/more realistic”，同时说此前各家实验室“overfitting on RLHF and paired ELO signals” | 评论者个人测试；其价格数字“OpenRouter $0.04 per 1K image”未复核（官方 API 价为 $0.0336） |
| beernet，https://news.ycombinator.com/item?id=50811533 | 14 | 价格表：NB3 与 NB2.1 同价（1K $0.0336 / 2K $0.0504 / 4K $0.1130），8K $0.3402，较 Pro（$0.134/1K）便宜约 75% | 与官方价格页一致（已核，见 B1）；“75%”为 1K 价格比（0.0336/0.134 ≈ 0.25）自算成立，仅限 1K/2K；4K 为 $0.113 对 $0.24（约便宜 53%） |

### B8 夸大说法实例

| 发布方 | 标题与原句（逐字） | URL | 发布时间 | 与证据的出入 |
|---|---|---|---|---|
| 新浪新闻（来源标注“AI信息Gap”）；Google 官方外的转述 | 标题：“刚刚，谷歌「大香蕉3」封神！拆图层、真透明、8K超清，全员免费”；正文：“角色一致性、蒙版编辑、产品一致性，大香蕉 3 也都排在第一。” “几乎是全方位碾压。” “Gemini App，全员免费可用。” | https://k.sina.cn/article_5952915720_162d24908067058p52.html （存档 `b-x-sina.txt`） | 页面标注 2026-12-09 05:15（北京时间，元数据 `2026-12-09 05:15:13`） | 同一份模型卡里颜色控制 NB3 1033 < Sunburst 1146、字体控制 1034 < 1045、风格化 1040 < 旧版 1098，文中未提；“蒙版编辑”1072±16 对 1065±16 在误差内不可分；“全员免费”只对 Gemini app（额度因订阅而异）成立，API 无免费层 |
| 新智元（搜狐号） | 标题：“谷歌Nano Banana 3来了！反杀GPT，全球免费用”；正文：“从今儿起，所有人免费就能用。”；同文后部：“Gemini API付费档定价维持与前代Nano Banana 2.1一致，暂未设立免费档。” | https://m.sohu.com/a/1112186307_473283 （存档 `b-x-sohu.txt`） | 2026-12-09 06:37（北京时间） | “反杀GPT”：Arena 单图编辑 NB3 第 4、文生图第 7，GPT-Image 系列多个型号在上；正文自己又写“单张人像直出的光影华丽度仍是GPT略占上风”；标题“全球免费”与同文 API 无免费层、官方“limits vary depending on your subscription”并存 |
| 对照（较准确的报道，供对比用） | 腾讯科技：“Color Control项目中，GPT-Image-2.5 Sunburst得分1146，明显高于Nano Banana 3的1033 …… 风格化能力方面，Nano Banana 2.1得分1098，反而超过Nano Banana 3的1040。” ；什么值得买标题“……审美还没赢过 GPT” | https://news.qq.com/rain/a/20261209A05P2M00 ；https://post.smzdm.com/p/apqwx0r0/ | 腾讯 2026-12-09 08:49；什么值得买 2026-12-09 13:07 | 同一批数字，有的写“碾压”，有的写落后项（对比用，L4） |

英文夸大标题：用两轮网络搜索（英文、中文各一）没有找到“crushes / dominates / tops all”类标题；英文报道多为“编辑可控性”叙述（如 Latent Space “Nano Banana 3: Editability is All You Need”）。**未找到**英文夸大实例，不凑。

## 可能的吠点（说法 vs 证据，线索，进正文前核实）

1. **“最好/最精确” vs 对手与榜单**。说法：官方 “our best and most precise image model yet”（博客与产品页）。证据：Google 自家卡里只比较 GPT-Image-2.5 Sunburst；颜色控制 1033 对 Sunburst 1146（落后 113 Elo），字体控制 1034 对 1045；独立榜 Arena 单图编辑 NB3 第 4（1,480，榜首 1,518），文生图第 7（1,356，榜首 1,429）；多图编辑第 2（1,498 对 1,527）。出处：模型卡、Arena 三榜（2026-12-10 读取）。
2. **“风格化”在卡里低于旧版**。说法：产品页与博客只讲新增能力、“Nano Banana 3 does not show any noticeable regressions”（卡内回归集目的句）。证据：Stylization 1040 ± 17.5 对 NB2.1 1098 ± 13.0，NB3 低 58 分（Sunburst 970 ± 11.5）。出处：模型卡编辑表。
3. **“Elo 图纵轴不从 0 起”**。证据：产品页官方 Elo 图纵轴 700–1200，柱高差被放大；以 NB3 1015 对 Sunburst 1012 为例，三个柱几乎等高。出处：`images/20-`、`22-`。
4. **内部评测，不是独立评测**。证据：卡里写 “internal evals”、“SxS human eval”、“Single sided AutoRater”，未公布样本量、评审构成、± 的含义；对手是 GPT-Image-2.5 Sunburst，而 Arena 单图编辑榜上排在 NB3 前一位的是 GPT-Image-2.6 Sunburst (Medium)（1,481，NB3 1,480）。出处：模型卡；Arena。
5. **没有旧版基线的“领先”**。证据：Layer Decomposition 1109 对 Sunburst 997（NB2.1 栏 “-”）；Layered SVG 1093 对 994（NB2.1 “-”）。图层是新能力，旧版没有数字，卡里“领先”只相对 GPT-Image-2.5 Sunburst；Sunburst 是否支持这些任务（评测怎么对待“不支持”）卡里没写。出处：模型卡。
6. **博客的“可靠/保持不变”措辞 vs 卡里的已知限制**。说法：“reliable character consistency”；“keeping the rest of the scene completely untouched”；“Render crisp, legible text”。证据：“Character consistency is not always perfect”、“Partial instruction following and ink persistence in masked/doodle based editing”、“Poor text rendering in small text (often blurry in 1K outputs), long paragraphs, page length”。出处：博客；模型卡 Known Limitations。
7. **“4K/8K”是放大选项**。说法：博客 “upscale up to 4K and 8K”。证据：“native 1K and 2K outputs”；API 价格：1K $0.0336、2K $0.0504、4K $0.113、8K $0.3402/张。出处：博客；价格页。
8. **“Gemini 4 Hydrogen”只是“某些新扩展能力”**。说法：部分扫描/媒体把 NB3 与 Gemini 4 绑在一起。证据：卡写 “adapted from Gemini 3.6 Flash”，“Certain new extended capabilities are enabled by other Gemini models, e.g. Gemini 4 Hydrogen”；未说明是哪些能力。出处：模型卡。
9. **“免费”口径**。说法：中文媒体“全员免费/全球免费”。证据：官方：Gemini app 全部 18+ 用户可用但“limits vary”；Gemini API “Free Tier: Not available”；AI Studio 需付费 API key 或 AI Pro/Ultra。出处：Gemini app 博客；API 价格页；博客。
10. **模型卡页面“只标月份”的扫描说法**：卡页顶部其实写 “Published 8 December 2026”（另一处 “Published: December 2026”），见勘误。

## 扫描说法勘误

- 扫描称模型卡“只标月份”：不完全对。页面标题区有 “Published 8 December 2026”，正文处 “Published: December 2026” 与 “Results as of December, 2026”。无时刻。
- 扫描称透明度 “NB3 0.930”：卡内印的是 “0.93”（数值相同）。
- 扫描称“内部比较”：官方方法是 SxS 人工评测的 Elo + 单侧 AutoRater；透明度、文字渲染、世界知识、智能体思考、Precise Edit 是 AutoRater 分数（0–1 量纲），颜色/字体/角色一致性/风格化/图层分解等是 Elo，不是同一种量。
- 扫描称 HN 1080 分 512 评：我读到 1210–1211 分 / 556 评（2026-12-10 00:02）；差异来自读取时刻。
- 扫描称 Arena 单图编辑 NB3 第 4：**与我读到的一致**（1,480；第 1–3 名为 GPT-Image-2.5 Sunburst 1,518、GPT-Image-2.5 Flare 1,485、GPT-Image-2.6 Sunburst (Medium) 1,481）。
- 扫描其余数字（颜色控制 1033±20.5 / 879±14.5 / 1146±17、角色一致性 1053±14 / 960±20 / 1016±9、风格化 1040±17.5 / 1098±13、图层分解 1109±24 / 997±17、旧版无对应数据）全部与模型卡逐字一致；限制项也一致，但扫描漏了 persistent subject pose、left/right 空间定位、世界知识/3D/事实性等条目。
- 价格：扫描（B 组已知情况）未给价格；官方为 Gemini API 付费层 $0.0336 / $0.0504 / $0.113 / $0.3402 每张（1K/2K/4K/8K），与 NB2.1 同价（1K–4K）。HN 评论里的 OpenRouter $0.04/1K 为评论者自述，未核。
- 博客页面发布后 `dateModified` 晚于发布约 2 小时（18:57 UTC），可能有文字改动；本组只存了抓取时刻（2026-12-10 00:02 北京时间）的版本，无法比较发布时的原文。

## 对读者（已核实事实，每条注出处）

- Gemini app：所有 18 岁以上 Gemini 用户可用，额度因订阅而异；一次最多生成 4 张图，AI Pro / Ultra 订阅者最多 10 张（Gemini app 官方博客，2026-12-09 01:00 北京时间，同日分批推送；https://blog.google/innovation-and-ai/products/gemini-app/nano-banana-3-gemini-app/）。
- Google 搜索 AI Mode、Gemini Notebook：官方博客称“For everyone”（上述博客页）。
- Google Pics 与 Docs / Slides / Drive：AI Pro、Ultra、AI Pro for Education 订阅者；企业侧为“select Google Workspace Business and Enterprise subscriptions”（Nano Banana 3 官方博客 “Try Nano Banana 3”）。
- Google Flow：网页与手机端（Flow 可用的地区）；新 Image Editor 与 Flow Tools 仅网页端；更高级功能给 AI Pro / Ultra（Flow 官方博客 `b-flow.txt` “Starting today, Nano Banana 3 is rolling out on web and mobile where Google Flow is available, while our new Image Editor and Flow Tools are web-only, with more advanced capabilities for Google AI Pro and Ultra subscribers.”）。
- 开发者：Gemini API 仅付费层，无免费层；模型 ID `gemini-nano-banana-3`；单价 1K $0.0336、2K $0.0504、4K $0.113、8K $0.3402 每张（Standard；Batch 半价），与 Nano Banana 2.1 在 1K–4K 同价（https://ai.google.dev/gemini-api/docs/pricing，2026-12-10 00:11 北京时间读取）。AI Studio：付费 API key 或 AI Pro / Ultra 订阅者（官方博客）。企业 Gemini for business：同 NB2.1 价（$0.034/张，1K）（Google Cloud 官方博客）。
- 所有输出带 SynthID 水印与 C2PA Content Credentials；可在 Gemini app、Google 搜索、Gemini in Chrome 或 SynthID Detector 查验（官方博客）。
- 对多数只想“出一张好看的图”的用户：Arena 文生图综合榜上 NB3 第 7、前 6 名均非 Google（GPT-Image 系列 5 个、MAI-Image-2.7）；编辑榜第 4（Arena，2026-12-10 读取，用户投票口径，不等于个人使用体验）。
- 不受影响：没有 Gemini 账号、不用 Google 产品、不满 18 岁的用户（官方“18 and older”）。官方页面未给出需要用户自己开启的开关；Gemini app 新图像界面“rolling out in Gemini today”（Gemini app 官方博客），是否自动切换模型官方未明说。
