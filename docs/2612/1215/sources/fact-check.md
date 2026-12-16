# 1215 期事实核验清单

口径：时间一律北京时间（UTC+8），括号内保留原时区。级与结果按 `EDITORIAL.md`「事实分级」与「核验与纠错」：✅ 已对照一手 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。存档在 `docs/2612/1215/sources/`，逐字摘句见 `evidence-a.md`、`evidence-b.md`、`evidence-c.md`。AA 页面为 2026-12-17 00:31–00:39 北京抓取快照，精确未取整值来自页面内嵌数据（`a-aa-model.html`、`b-aa-decisions-data.json`），页面可见柱图仅整数；正文只用可见排名与整数。

## 主帖一：厂商说18毫秒，AA 测98毫秒（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月15日 NVIDIA 博客发布其首个决策模型 Nemotron 3.5 Decision | L1 | ✅ | `a-nvblog.txt` 第 36、38、59 行；`a-nvblog.html` 元数据 `2026-12-15T16:00:00+00:00` | 页面署 "Dec 15, 2026"（美区日期；元数据＝北京 12-16 00:00）；"The first decision model from NVIDIA" 为厂商自称，正文用「其首个」承接，未见独立确认此前无 NVIDIA 决策模型。12-15 为首发页日期，北京时间已跨至 12-16 |
| 开放权重 8B，读 state、问题与选项即返概率，不写文本 | L1 | ✅ | `a-nvblog.txt` 第 69–77 行；`a-hf-nvfp4.txt` 第 116、209–210、219、222、268 行；`a-aa-article.txt` 第 41–43 行 | 8B 为四舍五入：HF 总参数 8.49B（量化前）；131,072 tokens（128K）每次模型读取；输入文本或 JSON；返回每选项概率、不生成文本（"without generating any text"）；许可证 OpenMDW 1.1，可商用 |
| 厂商称单卡 RTX PRO 6000中位18毫秒 | L1（厂商） | ✅ | `a-nvblog.txt` 第 61、87 行；`a-hf-nvfp4.txt` 第 314–316、377–379 行 | 原文 "median latency is about 18 ms per decision on one NVIDIA RTX PRO 6000"；语境为 Hugging Face 的 Decision Index（0.4.1），HF 卡记测试配置 NVFP4、throughput mode、1×RTX PRO 6000。厂商自报，未独立复现；同一段承认榜上只有更小模型更快 |
| AA 指数66分、10B 以下开放权重并列第一 | L3 | ✅ | `a-aa-article.txt` 第 26、28、33、37 行 | "tying for #1 among open weights decision models under 10B parameters"、"level with Base Labs' Elephant 9B (66)"。按显示整数并列；内嵌未取整 Elephant 9B 66.3893 略高于 Nemotron 66.3879，同为 66 |
| 总榜第22/34 | L3 | ✅ | `a-aa-model.txt` 第 35–39、65 行；内嵌 34 条 `decisionModel` 复算 | 模型页 "#22 / 34"、66 分；"below average … (median: 68)"；内嵌 34 条中位 68.308。分组第一与总榜第 22 分属不同口径 |
| AA 测98毫秒/任务、第4 | L3 | ✅ | `a-aa-article.txt` 第 35、47 行；`a-aa-model.txt` 第 53–57、197、203 行 | 98 ms 是 Time per Task（各评测每任务中位耗时按指数权重平均），模型页 "#4 / 34"、98 ms（内嵌 97.7）、页面中位 199 ms（内嵌 198.875）；文章（12-15）全榜中位 206 ms。测试于预发布 DeepInfra 端点、NVFP4 权重。榜上更快：Celeris-1.1 61.1、Elephant 9B 78.75、Jev 1.14 92.05 |
| 对你：权重在 Hugging Face，可自部署/托管 | L1 | ✅ | `a-nvblog.txt` 第 133–137 行；`a-hf-nvfp4.txt` 第 116、268 行；`a-hf-bf16.txt` 第 114 行；`a-build.txt` 第 15–16 行 | 权重在 Hugging Face 两个仓库（NVFP4 推荐、BF16），许可证 OpenMDW 1.1、可商用；博客另列 OpenRouter、BLACKBOX.AI、Baseten、Crusoe、DeepInfra、GMI Cloud、Lambda 等托管/推理商（未给价）；build.nvidia.com 为 Prototype 免费端点（近 30 天 109 次调用）。适用条件：自部署需自有 GPU，托管价目各异 |
| 吠点① 18毫秒是厂商在 Hugging Face 榜的单卡中位、5–10B 组内最快，98毫秒是 AA 在预发布 DeepInfra（NVFP4）的 Time per Task，不能相除 | L1＋L3 | ✅ | 同上四行 | 榜单（HF Decision Index 0.4.1 vs AA Decision Index v2.1）、硬件/端点、统计量（单卡 median latency per decision vs 各评测每任务中位按权重平均）、测试方均不同，不得相除或写"快5倍"；「5–10B 组内最快」对应原文 "the lowest of any model with 5 billion to 10 billion parameters"，同段承认更快的模型更小、分更低 |
| 吠点② “并列第一”限 10B 以下开放权重（与 Elephant 9B 均66），第22/34低于中位68；成本$0非免费托管 | L3 | ✅ | `a-aa-article.txt` 第 28、33 行；`a-aa-model.txt` 第 65、69、75 行 | AA 模型页 $0.00/输入、$0/百万任务为开放权重无 API 定价的展示；同页 Provider 列 DeepInfra（评测端点），正式托管端点另列价目；不能写成免费 API。第 22/34 的总榜名次已写于事件段，本句承前省略「总榜」 |
| 吠点③ 合作方均系厂商转述自测：CrowdStrike 约1/5算力准确率相对升15%，SAP 4,062条98.7%，Thoughtworks 每消息14.2→0.48秒 | L1（厂商转述） | ✅ | `a-nvblog.txt` 第 95–125 行（第 99、103、113 行） | 全为 NVIDIA 博客转述的早期合作方自测，无合作方一手页或独立复现。CrowdStrike 原文 "15% relative improvement in accuracy at approximately one-fifth of the compute on an evaluation dataset"（微调后，无对照模型）；SAP 业务规则写在 prompt 中，4,062 条 held-out 决策答对 98.7%；Thoughtworks 对照 Nemotron 3.5 Lightning 跑同一检查，0.48 秒/条消息 vs 14.2 秒（59/66、72/72）。其余 Docusign、Plurai、WRITER、Harvey、Factory、ServiceNow 未入正文（见 evidence-a） |

**口径记录**：① 标题取备选「厂商说18毫秒，AA 测98毫秒」（16 字）——反向核验与读者稿检查均指出原题「18毫秒对98毫秒」易被读成同条件测速，本标题把两个数字的归属写明；② 小标题二改为「二、Google 称并列第一」，保留主张者；③ 「并列第一」保留引号与"均66"，不写成精确并列，内嵌精确差写入批注 `aa-article`；④ 18 ms 与 98 ms 口径不同，不相除；⑤ 合作方数据句首统括"均系厂商转述自测"，补入"相对""约""每消息"；⑥ 「第22/34低于中位68」、成本$0 非免费托管保留在吠点②；⑦ 「数个/数百题」无一手出处，不写；⑧ 12 月 15 日为博客页面日期（美区），北京已 12-16，正文沿用页面日期，批注 source 标 2026-12-16 存档；⑨ 视觉复核后按 1000 字上限修订：吠点①「（限5–10B）」改「、5–10B 组内最快」，吠点③补「约」，字数与口径细节见「视觉复核与复核结论」。

## 主帖二：Google 称并列第一（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月15日 Google 博客发布 Gemini Decision 2 | L1 | ✅ | `b-b-google-blog.txt` 第 629、679 行；`b-b-blog-rss.xml`（`pubDate Tue, 15 Dec 2026 21:00:00 +0000`）；`b-changelog-fulltext.txt` 第 24–27 行 | 页面署 "Dec 15, 2026"；RSS 原时区 UTC 12-15 21:00＝北京 12-16 05:00；changelog 记 Released |
| AI Studio 可用，Gemini for business 公开预览 | L1 | ✅ | `b-b-google-blog.txt` 第 675、679 行 | "You can access it today through the Gemini Decisions API … in Google AI Studio … and in public preview in Gemini for business"；Gemini for business 为 public preview 非 GA |
| 输入文本、图像、音频、视频、PDF，256K | L1 | ✅ | `b-b-google-blog.txt` 第 679、681、691 行；`b-decisions-doc-fulltext.txt` 第 728、1362 行 | "up to 256K tokens in a single request"；API 文档：262,144 tokens across shared input and all questions（共享输入与全部题合计上限）；正文「256K」单位 token 因字数上限未加，口径见批注 `aa-gemini-d2` |
| 每请求1–1,000题，一步返概率、不写文本 | L1 | ✅ | `b-decisions-doc-fulltext.txt` 第 16、1314、1357 行；`b-b-google-blog.txt` 第 681 行 | API 文档：`questions` 1 to 1,000（受 262,144-token 上下文约束）；"It generates zero text tokens"；博客写 "hundreds" |
| 输入$0.10/百万 token、输出免费 | L1 | ✅ | `b-b-google-blog.txt` 第 679、778 行；`b-decisions-doc-fulltext.txt` 第 16、1337 行 | $0.10/1M 输入 tokens、$0 输出 tokens；共享输入每请求只计一次；AI Studio 有 no-cost tier 供原型（额度/限速细则未给） |
| Google 称 AA 指数79分并列第一、比上代高13分 | L1（Google 口径） | ✅ | `b-b-google-blog.txt` 第 647、685 行；`b-b-aa-gemini-d2.txt` 第 35、37 行；`b-b-aa-glide.txt` 第 33、35 行 | Google 原文 "ties for the top spot … score of 79"、"up 13 points"；AA 独立页：GLiDE v1.3 #1/34、Gemini Decision 2 #2/34，可见分同为 79；内嵌未取整 79.1375 对 78.6278（D1 65.9770，差约 12.65） |
| 对你：AI Studio 有免费原型层，企业公开预览 | L1 | ✅ | `b-b-google-blog.txt` 第 675、679、778 行 | "no-cost tier in Google AI Studio for prototyping"；Gemini for business 为 public preview。适用条件：Google AI Studio 账号可用；企业公开预览未 GA，条款与额度未公布 |
| 吠点① AA 模型页 GLiDE v1.3 #1、Gemini #2，均显示79分；每百万任务142对341美元，输入价0.04对0.10美元 | L3 | ✅ | `b-b-aa-glide.txt` 第 33、35、42–44、67、81 行；`b-b-aa-gemini-d2.txt` 第 35、37、44–46、69、83 行 | GLiDE v1.3 #1/34、$142/百万任务（#22/34）、输入 $0.04；Gemini Decision 2 #2/34、$341/百万任务（#29/34）、输入 $0.10；全榜中位 $137。AA 每百万任务成本为按各评测每任务平均成本估算，非厂商 token 价；「输入价」单位为每百万输入 token（字数所限正文未加，批注 `aa-glide`／`aa-gemini-d2` 写全） |
| 吠点② 120–170毫秒是 Google 自报端到端；AA 的 Time per Task 123毫秒（#7/34） | L1＋L3 | ✅ | `b-b-google-blog.txt` 第 685 行；`b-b-aa-gemini-d2.txt` 第 53–57、67、197、203 行 | Google 自报端到端 API 延迟，未给样本/分位/环境；AA Time per Task 123 ms（#7/34，页面中位 199 ms；内嵌 123.4），定义为各评测每任务中位按权重平均。两口径不可互换 |
| 吠点③ AA 分项：知识题79对66、文档题80对57；HLE 决策分47对49唯一下降，答对率18%对13% | L3 | ✅ | `b-b-aa-omni-eval.txt` 第 34–36、91 行；`b-b-aa-hle-eval.txt` 第 35–37、92 行；`b-b-aa-paperclip-eval.txt` 第 35–37 行；`b-aa-decisions-data.json` | AA 柱图可见整数：AA-Omniscience-Decision 79 对 66（内嵌 79.44／66.28）、AA-Paperclip 80 对 57（80.42／56.83）、HLE-MultiChoice 47 对 49（47.35／48.71，六项中唯一下降）；各对为 Gemini Decision 2 对 Decision 1；HLE 答对率 18.27% 对 13.16%（内嵌），Decision Score 下降伴随 Brier 0.269 对 0.197（校准变差） |

**口径记录**：① 79 与 13 分均为 Google 口径；AA 独立页列 GLiDE #1、Gemini #2，可见分同 79，内嵌精确差 0.51，正文、吠点与批注分开写，不写"AA 并列第一"；② 300 亿次未入正文与卡片：`b-b-google-blog.txt` 第 681 行"more than 30 billion"为 Gemini Decisions API 自 2026-11-11 上线来累计、含 Google 内部团队与外部开发者，非 Decision 2 单独（见「未采用但已评估」与批注 `blog-30b`）；③ 定价、256K、1–1,000 题均按 Google 博客与 Decisions API 官方文档，前者写 256K/数百题、后者写 262,144 tokens/1,000 题上限；④ 吠点③ 初稿为 300 亿次归属说明，复核指出正文未提该数、独读突兀，改为 AA 分项对照（L3）；⑤ 视觉复核后修订：补「自报」「决策分」「唯一下降」，输入价改为「$0.10/百万 token」，并在批注补「同榜中位 68」、共享输入合计上限、每百万任务成本中位 $137。

## 速览（7 条，逐条结果）

口径：每条「文中事实」与 `images/cards.toml` 的 `[[roundup]]` 文字逐字一致（lint 要求），字数上限 40。

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| Lyria 4：约45秒–5分钟；API 付费层限器乐，每请求$0.10 | L1 | ✅ | `c-lyria4-blog.txt` 第 687、727、735、778、783 行；`c-gemini-changelog-md.txt` 第 35–38、51–52 行 | 官方博客 2026-12-15T18:00Z＝北京 12-16 02:00，页面署 Dec 15, 2026；48kHz、45 秒–5 分钟；定价与 C2PA 出自官方 changelog：paid tier（无免费层）$0.10/请求，含每次编辑轮次；Gemini API 仅器乐上传，人声上传按产品/地区、该途径不允许；翻译 6 语言；Ultra 早期预览；SynthID+C2PA |
| Claude Science 并入 Claude：独立版12/16、企业版1/8 | L1 | ✅ | `c-claude-science.txt` 第 277、289、301、305、315 行 | 页面署 December 15, 2026；两个日期均为独立应用可用截止日：Pro/Max/Ultra/Team 至 2026-12-16、Enterprise 至 2027-01-08（企业版不是服务停服，是独立应用对 Enterprise 的截止日）；工作存本机/服务器、Anthropic 无法自动迁移（`claude.ai/move-claude-science`）；beta 含在付费套餐、价格不变；三例为 Anthropic 自述案例。40 字上限内未再加「止」与「2027 年」 |
| METR：隐藏推理实验至 Opus 5，监控检测与隐藏副任务进步相近、差异不确定 | L3 | ✅ | `c-metr-monitorability.txt` 第 131–135、145–149、160–163、328–330、379–381 行 | METR 2026-12-15（PST）原始博文；13 个 agent 模型、27 个 monitor 模型、491 任务对、四种推理条件、约 367,000 组合、164 万条观测；比较的是监控模型检测副任务与 agent 隐藏副任务的进步速率，原文限定 in our setup、为被要求隐藏副任务的能力非自发；部分模型因拒答与提供商内容过滤未测；每任务 5–10 次运行 |
| OpenAI：前沿/典型企业每活跃用户输出token4.9→8.1倍 | L1 | ✅ | `c-openai-enterprise-2027.txt` 第 64、74、76、80、86、120、137、177 行 | 页面署 December 15, 2026；指标为每位活跃用户输出 token 之比；前沿=前 10% 企业、典型=第 45–55 百分位 ChatGPT Enterprise 组织；5 月 4.9×→11 月 8.1×。同页另载 agent 产品（ChatGPT Work、Codex、Dots）占企业输出 token 76%（半年前 38%、一年前 3%），因 40 字上限未入速览，见「未采用但已评估」；自述已修订算法；页内 1× 基准有 2025-09 与 2026-11 两说 |
| 阿里 HappyOyster 1.5 加实时文字控制，称连续会话至少3分钟 | L1 | ✅ | `c-alibaba-happyoyster.txt` 第 62、64、70、72、74 行 | 阿里云社区博客署 December 16, 2026；Alizila 原文署 Dec 15, 2026（403 未存本地）；"within seconds"、"three minutes or longer, a 50% increase from its previous version"；同文发布 Qwen-Audio-3.1-Live 与 Harness、TTS-Plus 称登顶 AA Provider Voice Arena（厂商转述，未独立核）；无价格/权重 |
| KDDI 称日本商用网已部署模型设计 Agent，模型设计由约一月减至一周 | L1 | ✅ | `c-kddi-ai-designs.txt` 第 107、109、111、133、144 行 | 稿头 Tokyo, December 16, 2026；部署于 KDDI 日本商用网络；对象为用于分布式 AI 模型设计的 agent；80% 为设计模型所需时间降幅，注 3：约一个月→约一周；仅内部验证 agent，无第三方验证 |
| ElevenLabs 配音 v2.5：内测较 v2 词错率降60%，支持歌曲人声 | L1 | ✅ | `c-eleven-dubbing-v25.txt` 第 93、95、99、101–107、117、129、139 行 | JSON-LD 2026-12-15T12:00Z＝北京 12-15 20:00；四项为内部评估相对 Dubbing v2：WER -60%、未配音片段 -64%、重复配音 -96%、口音泄漏 -51%；90+ 支持语言；"as far as we know, the first dubbing model that can sing"；可传整混音直接处理歌曲；发布伙伴 Vimeo、monday.com、eToro |

## 未采用但已评估

- **Google「Decisions API 累计超 300 亿次决策」**：`b-b-google-blog.txt` 第 681 行，L1；为 API 上线（changelog 2026-11-11）以来含内部团队与外部开发者的累计，非 Decision 2 单独、非 12 月新增。正文与卡片未列（1000 字上限、且非产品能力），批注 `blog-30b` 保留原文与口径说明（标题改「完成超 300 亿项决策评分」）。
- **OpenAI「agent 产品占企业输出 token 76%」**：`c-openai-enterprise-2027.txt` 第 80、86、137 行，L1；与另一组数字并列超 40 字上限，速览保留每活跃用户输出 token 4.9→8.1 倍，本数留在本清单备注与 evidence-c。
- **NVIDIA「OpenRouter 决策模型占超 20% 请求」**：`a-nvblog.txt` 第 57 行厂商表述；`a-openrouter-oct.txt` 第 325、327 行原始口径为"到 10 月 26 日当周升至 21% 的请求份额"，且按 token/花费远小于此。厂商压缩为自 9 月中旬至 10 月下旬持续超过 20%，未入正文。
- **AA 分项精确值与校准指标**（内嵌）：Omniscience 79.44／66.28／61.71、答对率 70.8%／44.8%／26.2%、未答对中弃答 20.55%／49.64%／81.03%；HLE 47.35／48.71／45.20、Brier 0.269／0.197；Paperclip 80.42／56.83／85.78；总指数 Brier 0.1384／0.1752／0.1395。正文与卡片只用可见整数，精确值留作核查依据。
- **Docusign、Plurai、WRITER、Harvey、Factory、ServiceNow 合作方自测**：`a-nvblog.txt` 第 101、107、109、121、123、125 行，L1 厂商转述，无一手材料；篇幅所限未用。
- **EXO Labs local.ai 基准（NVIDIA 称"two independent leaderboards"之一）**：`a-nvblog.txt` 第 61 行，未抓取存档，未用。
- **Google 博客内嵌基准表（MMLU-Pro、AA-Omniscience-Decision 79 等）**：`b-b-google-blog.txt` 第 647、695 行，为 Google 自报表格，非 AA 原始页，未直接引用。

## 复核处置（读者稿检查＋反向核验）

读者稿检查与反向核验（`codex`／`gpt-6.2-sol`，主执行方 DeepSeek 家族）见 `sources/style-review.md`；视觉复核见 `sources/visual-report.md` 与下节。首轮反向核验的 BLOCKER 为本清单/README 尚未落盘，现已补齐；各条处置如下。

| 复核意见 | 级 | 处置 | 理由 |
|---|---|---|---|
| 缺 `fact-check.md`、`README.md`、`images/README.md`，两条「对你」无出处与适用条件 | BLOCKER | **采纳** | 已补三份文件；「对你」两行各挂一手来源与适用条件（见两表） |
| 标题「18毫秒对98毫秒」易读成同条件测速 | SHOULD_FIX | **采纳** | 改用备选「厂商说18毫秒，AA 测98毫秒」（16 字），写明归属；封面随新标题 |
| 小标题「79分并列第一」丢 Google 署名 | SHOULD_FIX | **采纳** | 改「二、Google 称并列第一」 |
| 「10B 以下开放权重并列第一」应写为 AA 文章整数分口径 | SHOULD_FIX | **部分采纳** | 正文与吠点已带"均66"与引号"并列第一"；批注 `aa-article` 注明文章按整数并列、内嵌未取整 Elephant 9B 66.3893 略高；未再加字（1000 字上限） |
| 吠点①价格顺序易读反、缺计费单位 | SHOULD_FIX | **采纳** | 改「每百万任务142对341美元，输入价0.04对0.10美元」按 GLiDE→Gemini 顺序；单位由"每百万任务/输入价"承载，批注 `aa-gemini-d2`／`aa-glide` 写全 token 口径 |
| 合作方三项自测缺条件 | SHOULD_FIX | **部分采纳** | 句首保留「均系厂商转述自测」，补「相对」「每消息」；held-out 4,062、对照 Lightning、F1 等条件写入本清单与 evidence-a |
| 256K 缺单位、300 亿次缺来源与下界 | SHOULD_FIX | **部分采纳** | 256K 单位与共享上限写入本清单与批注 `aa-gemini-d2`；300 亿次经复核改为 AA 分项吠点，该数字移入「未采用但已评估」与 `blog-30b` 批注 |
| 12-15 与 12-16 日期口径混用 | NICE_TO_HAVE | **部分采纳** | 正文沿用博客页面日期 12 月 15 日，本清单与批注 source 标明存档日与 UTC/北京换算 |
| 速览 Claude Science 未写 Enterprise 至 1 月 8 日 | SHOULD_FIX | **采纳** | 改「Claude Science 并入 Claude：独立版12/16、企业版1/8」；两日均为独立版截止日、企业版写明「企业版」，40 字上限内不再加「止」 |
| 速览 METR 缺实验范围 | SHOULD_FIX | **采纳** | 改「METR：隐藏推理实验至 Opus 5，监控检测与隐藏副任务进步相近、差异不确定」 |
| 速览 OpenAI 缺样本与指标口径 | SHOULD_FIX | **采纳** | 改「OpenAI：前沿/典型企业每活跃用户输出token4.9→8.1倍」；agent 占 76% 因 40 字上限移入「未采用但已评估」 |
| 速览 KDDI 缺"称"与对象 | SHOULD_FIX | **采纳** | 改「KDDI 称日本商用网已部署模型设计 Agent，模型设计由约一月减至一周」 |
| 速览 Lyria／HappyOyster／ElevenLabs 口径收紧 | NICE_TO_HAVE | **采纳** | Lyria 改「API 付费层限器乐，每请求$0.10」；HappyOyster 补「称」；ElevenLabs 改「内测较 v2 词错率降60%，支持歌曲人声」 |
| 批注译注：98 ms 写"每题"、$0 推断规则、"分别"歧义 | SHOULD_FIX | **采纳** | `aa-article` 改「每任务」；`aa-model` 改为「AA 显示 $0…正式托管端点另列价目」；`aa-glide` 改为「AA 对 GLiDE 评为 somewhat expensive、notably slow」 |

## 视觉复核处置（`codex`／`gpt-6.2-sol`，14 张成图＋7 张底图）

报告存档 `sources/visual-report.md`（事实核对 1 项 BLOCKER，视觉检查 `PASS / no blocker`）。逐条处置如下。

| 复核意见 | 级 | 处置 | 理由 |
|---|---|---|---|
| `11-blog-30b` 标题与译注①未写计数对象「决策评分」 | BLOCKER | **采纳** | 标题改「Google 博客 · 经 Decisions API 完成超 300 亿项决策评分」；译注保留「自 2026-11-11 上线、含 Google 内部团队与外部开发者、既非 Decision 2 单独也非 12 月新增、每请求可问数百题（文档上限 1,000 题）」 |
| `02-roundup` ①② 短标题与正文小标题不一致 | SHOULD_FIX | **部分采纳** | 速览短标题为索引体摘要（主条 20 字上限）；② 已保留 Google 主张的「称」与 79 分；未改用分节标题「8B 的66分」「Google 称并列第一」原文，理由：分节标题是评论式标题，不概括事实，速览条目需可独立阅读 |
| `02-roundup` ③ Lyria 4「每次」计费口径 | SHOULD_FIX | **采纳** | 改「API 付费层限器乐，每请求$0.10」，写明付费层与每请求 |
| `02-roundup` ④ Claude Science 两日期归属 | SHOULD_FIX | **部分采纳** | 改「独立版12/16、企业版1/8」：加「版」区分企业版，两日为独立应用可用截止日；40 字上限内未再加「止」与「2027 年」，口径写入本清单备注 |
| `02-roundup` ⑤ METR 限定在该实验中 | SHOULD_FIX | **部分采纳** | 改「隐藏推理实验至 Opus 5，监控检测与隐藏副任务进步相近、差异不确定」；「在该实验中」限定写入本清单备注（原文 in our setup） |
| `02-roundup` ⑥ OpenAI 样本、指标与 76% 分母 | SHOULD_FIX | **部分采纳** | 改「前沿/典型企业每活跃用户输出token4.9→8.1倍」保留样本与指标；40 字上限无法并存 agent 占 76% 及其分母，按复核建议「版面不够只留一组数字」删去 76%，详见「未采用但已评估」与本清单备注 |
| `02-roundup` ⑦⑧⑨ | ⑧ SHOULD_FIX | **部分采纳** | ⑧ KDDI 改「已部署模型设计 Agent，模型设计由约一月减至一周」补主语与对象；⑦ 阿里、⑨ ElevenLabs 复核为 PASS，未改 |
| `03-event-1` 「首个」归属、「并列第一」口径与页面日期 | SHOULD_FIX | **部分采纳** | 「发布其首个决策模型」已写（「其」承接厂商自称，本清单备注记 "The first decision model from NVIDIA" 为厂商自称）；「按 AA 显示整数分」因正文 999/1000 字上限未再加字，口径见吠点②（与 Elephant 9B 均 66）及批注 `aa-article`／`aa-model`；页面日期 12-15 与北京时间 12-16 的换算记于本清单 |
| `04-bark-1` ① 5–10B 为比较组、非 18 ms 限定 | SHOULD_FIX | **采纳** | 改「单卡中位、5–10B 组内最快，98毫秒是…」，与原文 "lowest of any model with 5–10B parameters" 对应 |
| `04-bark-1` ② 补 AA 整数分与模型页 $0 署名 | SHOULD_FIX | **部分采纳** | 保留「（与 Elephant 9B 均66）」即整数分口径；「AA 显示整数分」未加（字数上限，批注 `aa-article` 已写）；「AA 模型页显示 $0」保留为「成本$0非免费托管」，Provider/端点说明在批注 `aa-model`；因字数上限正文删「总榜」二字（事件段保留「总榜第22/34」） |
| `04-bark-1` ③ 恢复「约 1/5 算力」等条件 | SHOULD_FIX | **部分采纳** | 已补「约」（原文 approximately one-fifth of the compute）；SAP 留出 4,062 条、Thoughtworks 对照 Lightning 等条件写入本清单与 evidence-a（字数上限） |
| `06-aa-article` 译注①②③ 核心句与整数分口径 | SHOULD_FIX | **采纳** | ① 补「文章分组口径（按显示整数分）」；② 恢复高亮核心句「不到文章全榜中位 206 毫秒一半；快照中位 199」；③ 保持「预发布 DeepInfra 端点、NVFP4 权重；与厂商单卡 18 毫秒不同源」 |
| `07-aa-model` 译注①② 两项 $0 单位 | SHOULD_FIX | **采纳** | ② 已为「$0 为 AA 显示的每百万输入 token 与每百万任务成本；Provider 列为 DeepInfra 评测端点，托管价目以提供方为准」；① 保留 22/34、中位 68、98 ms、128k |
| `08-event-2` 256K 单位与共享上限、1–1,000 题 | SHOULD_FIX | **部分采纳** | 改「一步返概率」「企业公开预览」；「256K」的 token 单位因字数上限未加，共享输入与全部题目合计、262,144 tokens 上限写入本清单与批注 `aa-gemini-d2` |
| `09-bark-2` ①②③ 归属、口径与「唯一下降」 | SHOULD_FIX | **部分采纳** | ② 补「自报」；③ 改「HLE 决策分47对49唯一下降」；① 输入单价未加「每百万输入 token」（字数上限，批注 `aa-glide`／`aa-gemini-d2` 写全）；「对 Decision 1」未写，正文「比上代高13分」与清单表说明对比对象 |
| `12-aa-gemini-d2`／`13-aa-glide` 译注补中位 68 等 | SHOULD_FIX | **部分采纳** | 两图译注均补「同榜中位 68」；`aa-gemini-d2` ① 补「共享输入与全部题目合计」；`aa-glide` ② 补「每百万输入 token」与「每百万任务成本中位 $137」；复核建议的分块放大未做（版面压印，重排会裁断高亮上下文） |
| `05-nv-18ms` 灰底宜重截 | SHOULD_FIX | **不采纳** | 灰底为原页留存底图自带（非标注叠加）；重截需重跑 `shot` 并重核文字层，高亮与下划线已完整对位，保留原底图 |
| `04-bark-1` ② 圈号与引号间距、`12/13` 小字放大 | NICE_TO_HAVE | **不采纳** | 圈号间距为全期统一版式、不影响识读；长图缩印小字在原尺寸可核对，重排会破坏批注定位 |

**结论**：视觉复核事实核对仅 1 项 BLOCKER（`11-blog-30b` 已改标题与译注），视觉检查 `PASS / no blocker`；其余 SHOULD_FIX 按 1000 字上限与 40 字速览上限尽量采纳，未加字的单位／限语均落在本清单备注、`evidence-*.md` 与批注中，正文不再增字。

**证据缺口（与三轮复核一致）**：NVIDIA 18 ms 未独立复现（HF Decision Index 榜页与 EXO local.ai 未抓）；AA 文章 206 ms 与模型页 199 ms 差异原因未核实；合作方自报无一手材料；AA 分项精确值为页面内嵌数据非可见正文；Alizila 原文 403 未存本地；Reddit 热度全部失败（跳登录页，记录于各组 heat 文件）；Google 官方定价锚页与 Gemini for business 公开预览细则未单独抓取；正式托管价目、免费层额度未核；Google 博客 YouTube/Shopping 等产品接入 Decisions API 的切换日期未核。

**`barking lint` 终态**：0 错误、7 警告（均为型号名空格启发式：Nemotron 3.5×2、Decision 2×2、RTX PRO 6000、Elephant 9B，以及「Time per Task 123毫秒」被误判为「Task 123」；均为原文写法，可接受）；正文 999/1000 字、标题 16/20 字，13 张卡片晚于 `cards.toml`。

## 视觉复核与复核结论

- 事实核对：1 项 BLOCKER（`11-blog-30b` 标题与译注未写计数对象「决策评分」），已采纳改标题与译注；其余 SHOULD_FIX 按 1000 字正文上限、40 字速览上限与批注版面尽量采纳，未加字的单位与限语全部写入本清单备注、`evidence-*.md` 与批注。
- 视觉检查：`PASS / no blocker`；14 张成图逐张核对，重渲 10 张后 `publish/` 与 `cards.toml` 一致，无截断、溢出、漏行或平台名问题；`05-nv-18ms` 灰底为原页自带、圈号间距与 `12/13` 小字放大未改（版式统一与批注定位所限）。
- 残余风险见上「证据缺口」：18 ms 未独立复现、AA 206/199 中位差异未核实、合作方自报、Alizila 403、Reddit 热度失败、正式托管价目与免费层额度未核、AA 分项精确值出自页面内嵌数据。
- 报告原文：`sources/visual-report.md`；读者稿检查与反向核验：`sources/style-review.md`。
