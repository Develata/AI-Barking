# 1216 期事实核验清单

口径：时间一律北京时间（UTC+8），括号内保留原时区；正文时间按编辑规范写北京时间（Replit 新闻稿美区 12-16 16:00Z 换算为北京 12-17 00:00；Cline 公告只给日期 Dec 16 未给时区，正文保留原日期「自12月16日起」），时点换算写在各表备注。级与结果按 `EDITORIAL.md`「事实分级」与「核验与纠错」：✅ 已对照一手 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。抓取与截图 2026-12-18 01:02–01:15 北京；返修补下技术报告 PDF（01:26）、官方指南（01:29）、Perplexity 定价页、底模配置与 WANDR 题号索引（01:45）；视觉复核返修时于 01:58 窄视口重拍 Vals 模型页（480 CSS px，`valsnarrow` 块 7，883×168，日志 `b-shots-log.jsonl`）；存档在 `docs/2612/1216/sources/`，逐字摘句与行号见 `evidence-a.md`、`capture-log-a.md`。

## 主帖一：Cline 停新注册，代码仍开源（Replit 收购 Cline）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 北京时间12月17日 Replit 公告收购 Cline | L1 | ✅ | `a-replit-acquires.txt` L155、L157 及副标题；html meta `article:published_time` `2026-12-16T16:00:00.000Z` | 新闻稿署 "SAN FRANCISCO, December 16, 2026"，L155 "today announced it has acquired Cline"；meta 16:00Z＝北京 12-17 00:00，正文按编辑规范写北京时间；副标题 "Replit's largest acquisition to date"，L157 "Replit's fourth and largest it has made to expand its engineering and AI teams"（第四笔限扩大工程与 AI 团队，正文不写「第四笔」；「称迄今最大」初稿与一轮稿曾用，视觉复核返修时为 1000 字上限删去，事实仍成立）；两份公告均未列收购交易金额 |
| Cline 公告写“加入 Replit” | L1 | ✅ | `a-cline-announcement.txt` L1、L21、L23 | 标题 "Cline is joining Replit!"，正文 "Today, we are joining a larger platform at Replit"；与 Replit 用词 acquired 不同，两处均照原文，不写成矛盾或欺骗 |
| 自12月16日起关闭新注册（Cline 公告） | L1 | ✅ | `a-cline-announcement.txt` L37（问题）、L39 "As of Dec 16, 2026, new account sign ups are closed." | 原文在 Q&A 折叠区（默认不展开，`aria-hidden="true"`），本地存档 HTML 含原文；原文只给日期 Dec 16, 2026，未给时点或时区；截图 `05-cline-join` 只截到公告标题与第一段，译文也只译该句，不复述折叠区内容 |
| Cline provider、ClinePass 用户次月不自动续费 | L1 | ✅ | `a-cline-announcement.txt` L41 "For users of Cline provider and ClinePass, your subscription will not auto-renew next month." | 对象为 Cline provider 与 ClinePass 用户；只写 next month（次月），不扩大为永久停续；正文用「、」并列，语义同「与」 |
| 积分、ClinePass 可用至2027年1月15日 | L1 | ✅ | `a-cline-announcement.txt` L41 "Your existing Cline Credits and ClinePass subscriptions are still available to use in the next 30 days, until Jan 15, 2027." | 公告日 12-16，next 30 days＝至 2027-01-15；保留原日期不写「明年」；「积分」＝Cline Credits |
| 代码文档仍按 Apache 2.0在 GitHub 提供 | L1 | ✅ | `a-cline-announcement.txt` L47、L49 "Cline is Apache 2.0 licensed. The source code and documentation remain available on GitHub." | 含文档；"remain" 对应「仍」；许可为 Apache 2.0，非权重许可；按 lint 数字紧贴汉字规则，`2.0在` 无空格 |
| 对你：新注册已停；1个月免费 Replit Pro 券限 ClinePass 用户；开源代码可获取 | L1 | ✅ | `a-cline-announcement.txt` L39、L43 "We will also provide 1 month free Replit Pro coupon for ClinePass users…"、L45、L49 | L43 为 coupon（优惠券）且仅 ClinePass 用户；正文因字数写「券」，清单与译注保留「优惠券」；开源代码与文档在 GitHub；退款政策见账户页（L43） |
| 吠点① “加入”实为收购：Replit 写“acquired”，双方公告未列交易金额 | L1 | ✅ | `a-replit-acquires.txt` L155；`a-cline-announcement.txt` L23 | L155 用 acquired，「Replit 写」指 Replit 公告用词；「双方公告」＝Replit 与 Cline 两份，全文（L151–171、L1–53）无收购金额/对价字样（Cognition 那类赏金数字不在此）；写「交易金额」以区别于赏金、融资等数字；不推断外部报道或传闻金额 |
| 吠点② 开源仅代码文档；新注册已关、现有积分可用至2027年1月15日 | L1 | ✅ | `a-cline-announcement.txt` L39、L41、L47、L49 | 开源继续限于代码与文档（Apache 2.0），不含托管服务；新注册自 12-16 关闭；L41 "existing Cline Credits and ClinePass subscriptions are still available to use … until Jan 15, 2027"，「现有积分可用至」对应 existing 与 available；此处只写「积分」，期限同 L41 |
| 吠点③ Cline 称公告后60天内按隐私声明删用户数据，法律、安全等正当业务所需除外 | L1 | ✅ | `a-cline-announcement.txt` L51、L53 "All user data will be deleted in accordance with the privacy notice over the 60 day period following the announcement, except to the extent retention is required for legal, regulatory, tax, accounting, security, or other legitimate business purposes." | 60 天自公告（announcement）起算；对象为全部用户数据（All user data），正文写「用户数据」；L53 例外为 to the extent retention is required（所需范围内保留），正文压缩为「法律、安全等正当业务所需除外」；完整例外：法律、监管、税务、会计、安全或其他正当业务目的 |

**口径记录（主帖一）**：① 标题「Cline被收购，新注册已关闭」（15 字）去掉了「当天」以避免与美区/北京时间换算混淆；② 小节标题与速览主条「Cline 停新注册，代码仍开源」，不写「账户关停」；③ Replit 公告按北京时间为 12 月 17 日，Cline 公告只给日期且未给时区，写「自12月16日起」并冠「Cline 公告写」；④ 第二轮删「第四笔」，视觉复核返修再删「称迄今最大」与「Cline 另联企业迁出」以守 1000 字（两条事实见本表与「未采用但已评估」）；⑤ 续费对象写全「Cline provider、ClinePass 用户」；⑥ 代码文档句内 `2.0在` 紧贴，避免 lint 空格错误；⑦ 「优惠券」正文压缩为「券」，其余保留；⑧ 数据删除写明「Cline 称」「公告后」；吠点②补「现有积分可用至」，③补「用户数据」「所需除外」（视觉复核返修）。

## 主帖二：厂商称 Hydra 部分题追平 Opus（Perplexity 开放 Hydra 1 Flash 权重）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月16日 Perplexity 开放 Hydra 1 Flash 权重 | L1 | ✅ | `a-hf-hydra.txt` L128；`a-vals-hydra.txt` L402、L404；`a-hf-hydra.html` `createdAt` `2026-12-15T21:06:56.000Z`、`lastModified` `2026-12-16T16:36:43.000Z` | HF 权重与模型卡（`perplexity-ai/hydra-1-flash`）；Vals 写 "released December 16, 2026"、页面字段 "Release Date: Dec 16, 2026"；HF 仓库创建 12-15 21:06Z＝北京 12-16 05:06；「开放权重」指权重按 MIT 发布（HF L144），不是训练数据或代码开源 |
| 底模 GLM-5.3-Flash，321B 总参数、每 MoE 层288个路由专家中每 token 选8个，MIT 许可 | L1 | ✅ | `a-hf-hydra.txt` L128 "321B-parameter MoE model (8 of 288 experts active per token) post-trained from GLM-5.3-Flash"；L140 "Base model: zai-org/GLM-5.3-Flash (321B total parameters; 288 experts per layer, 8 active per token)"；L142 "Merged FP8-GPTQ quantized weights"；L144 "License: MIT"；L102 "License: mit"；`a-glm-config-excerpt.txt`（`zai-org/GLM-5.3-Flash/config.json` `n_routed_experts=288`、`num_experts_per_tok=8`、`n_shared_experts=1`） | 321B 为总参数（非激活参数，吠点①写明）；每 MoE 层从 288 个路由专家中为每 token 选 8 个（底模配置另列 1 个共享专家，故不写「只激活 8 个」）；权重 FP8-GPTQ 量化；MIT 仅为权重许可 |
| 厂商称 WANDR 99题子集上，单代理平均召回率比底模同档高逾35个百分点、高/最高档约等 Opus 5.5的高档 | L1（厂商自报） | ✅ | `a-hf-hydra.txt` L160；`a-hydra-report-excerpt.txt` L155–165、L353–357、L1223–1226、L1236–1246、L1286–1292；`a-wandr-index-excerpt.txt`（`count=99`） | 报告 L353–357："all WANDR evaluations in this paper use a fixed 99-task subset from the public release (Table 4; exact task IDs are listed in Appendix A.3); going forward, references to WANDR denote this subset."；题号索引 `count=99`，公开数据集 `perplexity-ai/wandr` test.jsonl。模型卡 L160："Mean reward on WANDR across low, high, and max reasoning effort (low, medium, and high for Claude models). Single-agent Hydra (K=1) improves over GLM-5.3-Flash by more than 35 percentage points at matched effort, outscores Claude Sonnet 5.5, and matches Claude Opus 5.5 at a lower cost per task."；报告 L1239–1242 "Mixed-effort RL improves mean recall by more than thirty-five percentage points at each effort… at high and max effort it matches Claude Opus 5.5 (high) at under a fifth and under a third of the cost, respectively."、L1223–1224 "matches Claude Opus 5.5 at both high and max effort on WANDR, with much lower model-token costs"；指标为 WANDR 平均奖励/平均召回率；「追平/约等」限定 Hydra 高/最高档对 Opus 5.5 高档；档位 Hydra=low/high/max、Claude=low/medium/high；「lower cost」模型卡写 cost per task、报告写 model-token 成本；WANDR 为公开基准（报告 ref [60]），并非厂商自设，成绩均自报，无第三方复现 |
| 同策略高档1→4代理均分65.5%→80.6% | L1（厂商自报） | ✅ | `a-hf-hydra.txt` L160；`a-hydra-report-excerpt.txt` L161–165、L1686–1690；`a-hydra-guide-excerpt.txt` L224–226 | 条件：high effort、同一共享策略团队规模 K=1→4、WANDR 平均得分（mean reward）；报告 L163–165 "At high effort, increasing K from 1 to 4 raises the score from 65.5% to 80.6% while reducing modeled latency from 97 to 69.3 minutes."；K=4 含协调者（指南 L224）；K=1 是单代理、K=4 是四个 peer（含协调者），不是另加四个代理；培训最多 K=4、每代理固定预算（报告 L1686–1690）；延迟 97→69.3 分钟为 modeled latency（建模值，仅入吠点②） |
| Vals 榜12月18日：法律 v2 全对率55.77%、第10/47，金融 v2.1 准确率63.52%、第23/54 | L3 | ✅ | `a-vals-hydra.txt` L402 "Its best result is #10 of 47 on Legal Research Bench v2"、L450–455（63.52%，23/54）、L461/464（55.77%，10/47）；`a-vals-legal.txt` L257 表头 "Rank Model All-Pass Cost / Test…"、L277 "10 Perplexity Hydra 1 Flash … 55.77% $0.09"；`a-vals-finance.txt` L303 "23 Perplexity Hydra 1 Flash … 63.52% $0.06"（表头 "Accuracy"） | 总榜名次；法律 v2＝Legal Research Bench v2，指标 All-Pass（正文压缩「全对率」）；金融 v2.1＝Finance Agent v2.1，指标 Accuracy（「准确率」）；两榜抓取于 2026-12-18 01:02–01:03 北京（快照；视觉复核后正文补「12月18日」「第」；「快照」二字因 1000 字上限未入正文，日期即抓取快照日），法律榜页 as of Dec 17, 2026（第一 Gemini 4 Carbon 63.94%）、金融榜页 as of Dec 15, 2026 仅述榜首（第一 Claude Fable 5.2 69.47%），榜表本身含 12-16 发布模型，故榜单快照统一标 12-18 抓取；±区间法律 ±3.45、金融 ±2.05（模型页 L456–464）；两榜指标与成本不可横比（每题成本 $0.09 对 $0.06） |
| 对你：权重在 Hugging Face；官方 API 与内置检索需 key，自建推理鉴权可选，可关 | L1 | ✅ | `a-hf-hydra.txt` L181 "You can also serve the FP8-GPTQ weights locally with an OpenAI-compatible inference engine (such as vLLM or SGLang) and point the Hydra CLI at your endpoint."；`a-hydra-repo.txt` L366、L368；`a-hydra-guide-excerpt.txt` L21–23、L165–181、L176–181、L200–204；`a-vals-hydra.txt` L402 权重 Open、L416 Token Costs $0.15/0.50 | HF 模型页 Inference Providers 显示 "This model isn't deployed."；HF 权重可直接下载；「官方 API 需 key」＝Perplexity API 默认需 `PERPLEXITY_API_KEY`（指南 L21–23 的 Orchestrator、L200 检索）；Custom `--base-url` 自建端点 `HYDRA_API_KEY` 为 optional（指南 L165–181）；检索启用时需 Perplexity key、`--no-search` 可关闭（指南 L200–204），故写「官方 API 与内置检索需 key，自建推理鉴权可选，可关」（合写省字；二轮视觉复核建议分开写清「可关闭」，受 1000 字限制未改，见残余风险） |
| 吠点① 321B 是总参数，每 MoE 层288个路由专家按 token 选8个；MIT 是权重许可，开放权重不等于免费 API；本地可跑 vLLM/SGLang | L1 | ✅ | `a-hf-hydra.txt` L140、L142、L144、L181；`a-glm-config-excerpt.txt`；`a-hydra-repo.txt` L366；`a-vals-hydra.txt` L416；`a-hydra-guide-excerpt.txt` L165–181 | 321B 总参数（L140）、每层 288 路由专家每 token 选 8（L140、底模配置）；MIT 权重许可（L144）；API 侧 Vals 列 token 价、仓库注明「API calls may incur charges」（L366）；本地推理模型卡将 vLLM/SGLang 列为示例（such as vLLM or SGLang），「可跑」不是必需；未写 GPU 需求（存档页未逐字给显存条件）；共享专家配置记在本表 |
| 吠点② WANDR 取99题子集，厂商自报；K=8/16 同权重零样本；延时是建模值 | L1（厂商自报） | ✅ | `a-hf-hydra.txt` L160；`a-hydra-report-excerpt.txt` L161–165、L353–357、L1686–1690；`a-wandr-index-excerpt.txt` | WANDR 固定 99 题子集（报告 L353–357、索引 count=99）、成绩均自报；K=8/16 用同一共享策略（训练最多 K=4）零样本评测（"generalizes zero-shot to K=8 and K=16 peers"，报告 L1686–1690 注明同一 shared policy、每代理固定预算，属实际评测非纯推算）；"modeled latency" 逐字（L160），97→69.3 分钟为建模值；「厂商自报」指 Perplexity 模型卡自报；为省 2 字未写「评测」「Perplexity」，二轮视觉复核指出单读略缺，见残余风险 |
| 吠点③ Vals 单代理据模型卡；法律榜每题成本$0.09，非 token 价（官方每百万非缓存输入$0.15、输出$0.50） | L3＋L1 | ✅ | `a-vals-legal.txt` L257 "Cost / Test"、L277 "$0.09"；`a-vals-hydra.txt` L416 "$0.15/0.50"、L402 权重 Open；`a-hf-hydra.txt` L160、L168 "comparing Hydra (K=1) … under external harnesses and retrieval tools"；`a-hydra-report-excerpt.txt` L1236–1237；`a-pplx-pricing-excerpt.txt`（`docs.perplexity.ai/docs/agent-api/models`，perplexity/hydra-1-flash：Input $0.15/1M、Output $0.50/1M、Cache read $0.03/1M） | $0.09 为法律榜 Cost / Test 列（每题成本，含模型 token 用量与检索等；金融榜 $0.06）；不是单价；Perplexity 官方定价页确认每百万输入 $0.15（非缓存）、输出 $0.50、缓存读取 $0.03；Vals 模型页 Token Costs $0.15/0.50 与官方一致；「单代理（K=1）」出自 Perplexity 模型卡的对比说明，Vals 模型页只列默认参数（Temperature 1、Top P 1、Reasoning Effort high）并未自称单代理，故正文写「Vals 单代理据模型卡」；「官方」指 Perplexity 定价页（`docs.perplexity.ai`），二轮视觉复核建议写明 Perplexity 与 Hydra 单代理，受 1000 字限制未改，见残余风险 |

**口径记录（主帖二）**：① 小节标题与速览主条「厂商称 Hydra 部分题追平 Opus」（20 字），保留主张者与「部分题」范围；② 事件段明确「WANDR 99题子集上」、「321B 总参数」与「每 MoE 层288个路由专家中每 token 选8个」；③ 「开放权重」不写「开源」；④ WANDR 数字（逾35个百分点、约等 Opus 5.5的高档）只写平均召回率/平均奖励口径，限定 Hydra 高/最高档对 Opus 5.5 高档；⑤ 4 代理句写「同策略高档1→4代理均分65.5%→80.6%」，K=4 含协调者、每代理固定预算写在清单；⑥ K=8/16 写「同权重零样本」；⑦ Vals 两榜写版本 v2/v2.1、全对率/准确率、第 10/47 与第 23/54，日期写「Vals 榜12月18日」（抓取快照）；因 1000 字限制事件段榜名缩写为「法律 v2」「金融 v2.1」；⑧ $0.09 写清法律榜每题成本、非 token 价；括号写「官方每百万非缓存输入$0.15、输出$0.50」，出处为 Perplexity 定价页摘录；⑨ 单代理口径写「Vals 单代理据模型卡」；⑩ 内置检索 key 与 `--no-search` 写入「对你」（合写「官方 API 与内置检索需 key，自建推理鉴权可选，可关」）；⑪ 「开放权重第1」不入正文、速览与批注译注。

## 速览（5 条非主帖条目，逐条结果）

口径：每条「文中事实」与 `images/cards.toml` 的 `[[roundup]]` 文字逐字一致（lint 要求），字数上限 40。

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| Opensky：开源桌面代理，GitHub 4.5k 星（12月18日快照） | L1 | ✅ | `a-opensky-github.txt` L198 "The best open-source alternative to OpenAI Skydive for macOS, Windows and Linux. Control your desktop by voice or text with ChatGPT or Gemini Live, or run offline with Ollama and Whisper."、L210 "MIT license"、L224 "4.5k stars"、L392 "free AI desktop agent for macOS, Windows and Linux"；`a-opensky-hn.txt` L7 "581 points by alfanick … | 151 comments" | GitHub 星数为 2026-12-18 01:03 北京抓取时页面显示 4.5k（动态计数，卡片标「12月18日快照」；线上值可能变动）；卡片句只引 L1 仓库原页；HN 581 分、151 评论为同时间快照（L6 线索，未入卡片）；帖子标题 L5 "Opensky – Open-source alternative to OpenAI Skydive"；「桌面代理」取自仓库自述；与 OpenAI Skydive 的对比为项目自述，未独立核 |
| Gemini Live Duplex 1：全双工，称首登 AA 语音指数第1 | L1（Google 自述） | ✅ | `a-gemini-live.txt` L647、L695、L701 "On the Artificial Analysis Speech-to-Speech Index … Gemini Live Duplex 1 debuts at #1 overall while Gemini Live 1 climbs to #3."、L693；html meta `published_time` `2026-12-16T20:00:00+00:00` | 「称首登」对应 Google 博客自述 "debuts at #1"；AA＝Artificial Analysis，该榜未在 AA 原页独立核；L695 主优化英语、2000+ 声音；L693 Live 1 支持 70+ 语言；发布 12-16 20:00Z＝北京 12-17 04:00；同文另有 Full-Duplex-Bench v1.5 88.4%（L731）与 Tau-Bench 3.0 Voice 88.0%（L763）未入 |
| Meta 发 Muse Video 2：单段最长30秒，音画同步 | L1 | ✅ | `a-meta-muse.txt` L435、L445 "Muse Video 2 can generate individual clips up to 30 seconds long, with audio synchronized to what’s happening on screen."、L449；html meta `article:published_time` `2026-12-16T10:00:38+00:00` | 30 秒为单个 clip 上限，长故事可多场景拼接（L445 后句）；发布 12-16 10:00Z＝北京 12-16 18:00；同文发布 Muse Image 2（L435、L459）未入；页面日期行 L424 兼有 12-16 与 12-17（修改时间 12-17T16:14Z） |
| Cognition 宣布收购 Zellic 及其 V12，公告未列交易金额 | L1 | ✅ | `a-cognition-zellic.txt` L38 "Cognition is acquiring Zellic and V12"、L44、L66；html meta `article:published_time` `2026-12-16T09:00:00-08:00` | 原文用进行时 "is acquiring"，未称交割完成；L44 "V12 is their autonomous security system"（Zellic 的安全系统）；公告全文（L38–L66）未列收购交易金额/对价，但列有 $2.5M（V12 漏洞赏金，L60）与 $100M+（安全风险资金，L58），故正文限定「交易金额」，避免与赏金/资金数字冲突；L46 perfect blue CTF 2020/2021/2023 世界第一、2026 DEF CON CTF 冠军；L64 近六个月向 100+ 组织披露；发布 12-16 09:00 -08:00＝北京 12-17 01:00 |
| Google 发 Gemini Titanium：首批对外仅限获批伙伴 | L1 | ✅ | `a-titanium-blog.txt` L697 "Titanium is available to approved partners through the new Fairwind Beacon tier…"、L723、L777；html meta `published_time` `2026-12-16T16:00:00+00:00` | 「首批对外」对应 L697/L723 的 Fairwind Beacon 审查门槛与 L777 "have access to Titanium now through Fairwind Beacon"；公告另称后续经 Gemini for business API 逐步扩围；内部团队已用（Chrome L707、Mandiant L711、SecOps L713）；L723 限获批关键基础设施运营者、盟国政府、授权红队与安全研究提供者；定价 $6/$30 每百万输入/输出 token（L777）；L707 Chrome 测出 140 个未知漏洞与 5 倍已核实漏洞、97% 补丁；L711 Mandiant 99.05% 逐字节重建；L713 SecOps 85.2%/79.9%；L717 五名研究者 48 小时报 100+ 零日；均为 Google 自述；发布 12-16 16:00Z＝北京 12-17 00:00 |

**口径记录（速览）**：主帖两条在前（`Cline 停新注册，代码仍开源`、`厂商称 Hydra 部分题追平 Opus`，与正文小标题逐字一致且 ≤20 字）；非主帖 5 条全为 L1–L3（Opensky 卡片句按 L1 仓库页直述并标快照日（HN 热度 L6 只记清单））；Cognition 限定「交易金额」；未收 L4 媒体与社交转述。总条数 7（2 主帖＋5 速览），符合 7–10 条。

## 未采用但已评估

- **腾讯混元 Hy Image 3.5**：`hunyuan.tencent.com` 抓取为 JS 壳（6318 字节无正文），AIHOT 条目协议错误，仅检索摘要（L5 线索），无一手存档，未进速览；见 `evidence-a.md`「未采用但已评估」。
- **Databricks Omnigent 700 家 AI 工厂**：仅聚合标题，无一手公告，未用。
- **AWS Quick × Listen Labs**：厂商博客，热度弱、查重命中旧扫描 1 处，未用。
- **Gemini API changelog（ai.google.dev）**：抓到 AI Studio 壳页，`gemini-live-1` GA、`gemini-live-dup1` 等文字只见检索摘要，未入正文；正文只用 Google 博客。
- **Hydra「#1 open-weight model」**：`a-hf-hydra.txt` L168 为 Perplexity 模型卡援引 Vals；Vals 榜单页正文只列第 10/47，模型页有开放权重筛选开关（L444），正文、速览与批注译注均未采用。
- **Hydra 训练规模与 K=8/16 细节**：约 212B tokens、12,000 沙箱、1,000 张 GB300、约 5 天（L148）；纯 RL、rank-32 LoRA、CISPO；K=4 含协调者、同一策略、固定每代理预算（指南 L224、报告 L1686–1690）；WANDR 训练与评测固定 99 题子集（报告 L353–357、L2597–2599）；未入正文。
- **Vals 模型页其余指标**：综合 Accuracy 59.64%（L426）、Latency 3 min 8 s（L440）、Context 1M（L410）、Max Output 33k（L413）、金融榜每题成本 $0.06（L303）、法律榜 $0.09（L277），除正文用到的外未展开。
- **Replit 新闻稿 Terminal-Bench 2.1**：Cline 通过 agent harness 改进把开放权重模型分数 77.5%→88.8%（`a-replit-acquires.txt` L167），为 Replit 内部评测自述，未入正文。
- **Cline 企业用户另行联系迁出**：`a-cline-announcement.txt` L45 "For enterprise users, we will reach out separately to ensure a smooth transition off our platform."；第二轮曾写「Cline 另联企业迁出」，视觉复核返修时为 1000 字上限删去，不入正文与卡片。
- **「称迄今最大」**：Replit 副标题 "Replit's largest acquisition to date" 支持；视觉复核返修时为 1000 字上限从正文删去，只留本清单与 `evidence-a.md`。
- **Replit 新闻稿「第四笔」与范围**：L157 "fourth and largest … to expand its engineering and AI teams"；第二轮复核删「第四笔」（统计范围易省略），只保留副标题支持的「迄今最大」。
- **Cognition 数据**：$2.5M 赏金、100+ 组织披露、CTF 战绩等只留作备注，未入速览（40 字上限）；交割状态未见公告。
- **Meta Muse Image 2、Gemini Live 1**：与入选项同文发布，按一条一事未入速览。

## 复核处置（读者稿检查＋反向核验）

**首轮**：`barking review docs/2612/1216 --draft --reviewer codex --executor deepseek --run`（2026-12-18 01:17–01:25 北京），读者稿检查与反向核验均返回 `codex`／`gpt-6.2-sol`；读者稿报告存 `sources/style-review.md`（文末已补「采纳」表），反向报告回显、全文并入下表处置。反向结论 **BLOCKER 4、SHOULD_FIX 8、NEEDS_VERIFICATION 1**；返修后见第二轮。

**第二轮（返修后）**：`barking review docs/2612/1216 --reverse --reviewer codex --executor deepseek --run`（01:29–01:34 北京），报告 `…/barking-review/1216/reverse-report-2.md`；结论 **BLOCKER 2、SHOULD_FIX 8、NEEDS_VERIFICATION 1**。逐条处置如下（二轮结束时 999/1000 字、标题 15 字；视觉复核返修改写后最终正文 1000/1000 字、标题 15 字）：

| 轮次/意见（摘要） | 级 | 处置 | 理由与落点 |
|---|---|---|---|
| 二轮：WANDR 实为固定 99 题子集，正文/标题/批注写成未限定范围；批注丢失档位 | BLOCKER | **采纳** | 小节标题与速览主条改「厂商称 Hydra 部分题追平 Opus」（20 字）；事件段写「WANDR 99题子集上」；吠点②写「WANDR 取99题子集」；批注 `09-hf-wandr` 标题改「HF 模型卡 · 厂商称部分题追平 Opus 5.5」，译注补「WANDR 固定 99 题子集」与「报告限定 Hydra 高/最高档对 Opus 5.5 高档」；下载并保存 `a-wandr-index-excerpt.txt`（count=99）、报告 L353–357 核对；`06/07/09` 重渲 |
| 二轮：`images/README.md` 缺失（交付说明） | BLOCKER | **采纳** | 已补写 `images/README.md`：封面抽签（选中 B）、A/B 提示词、正式配图表（00–10）、底图来源/裁切/文字层、版式与工具记录；`sources/README.md` 同步补摘录与执行者记录 |
| 二轮：4 个代理只写终点、易误读为另一组模型或「增加 4 个」 | SHOULD_FIX | **采纳** | 事件段改「同策略高档1→4代理均分65.5%→80.6%」；「K=1→4、含协调者、同共享策略、每代理固定预算、mean reward」写入清单；`06` 重渲 |
| 二轮：「第四笔」缺范围；续费对象与企业联系主体不清 | SHOULD_FIX | **采纳** | 删「第四笔」，保留「称迄今最大」；写「Cline provider、ClinePass 用户次月不自动续费」「Cline 另联企业迁出」；`03/06` 重渲 |
| 二轮：每 token「只激活每层 8 个专家」过强（底模另有 1 共享专家） | SHOULD_FIX | **采纳** | 删「只」「激活」；事件改「每 MoE 层288个路由专家中每 token 选8个」，吠点①改「每层288个路由专家按 token 选8个」；下载 `a-glm-config-excerpt.txt`（`n_shared_experts=1`）；批注 08 译注改「每 token 从 288 个路由专家中选 8 个」；`06/07/08` 重渲 |
| 二轮：两榜指标与快照日期口径；金融榜 as-of 不能给整表定日 | SHOULD_FIX | **采纳** | 事件写「法律 v2 全对率55.77%、10/47，金融 v2.1 准确率63.52%、23/54」；清单写明 All-Pass/Accuracy、两榜均为 12-18 北京抓取快照、金融页 as-of 只述榜首；`06` 重渲 |
| 二轮：token 单价缺官方出处、无「非缓存」口径 | SHOULD_FIX | **采纳** | 吠点③括号改「Perplexity 每百万非缓存输入$0.15、输出$0.50」；抓取官方定价页存 `a-pplx-pricing-excerpt.txt`（Input $0.15/1M、Output $0.50/1M、Cache read $0.03/1M）；清单补出处；`07` 重渲 |
| 二轮：自建推理免 key 不涵盖内置检索 | SHOULD_FIX | **采纳** | 「对你」改「官方 API 需 key，自建推理鉴权可选，内置检索需 key，可关」；指南 L21–23、L200–204 入清单；`06` 重渲 |
| 二轮：Cognition「未列金额」与同文赏金/资金数字冲突 | SHOULD_FIX | **采纳** | 速览改「公告未列交易金额」；清单写明 $2.5M 赏金、$100M+ 风险资金属另一类，交易对价未列；`02` 重渲 |
| 二轮：四条批注的截图、译注与原句缺逐条验收记录 | NEEDS_VERIFICATION | **采纳** | 见下节「批注成图对照」四行；正式成图已逐张打开核对，视觉复核结论见文末 |
| 一轮 BLOCKER：「代码开源，账户关停」误导；数据删除例外不全、缺起算；「追平 Opus」无限定；API key/GPU 写成必需 | BLOCKER×4 | **全部采纳并保留** | 已并入现稿（小节「Cline 停新注册，代码仍开源」；数据「公告后60天内…法律、安全等正当业务除外」；WANDR 限定 99 题子集与档位；「官方 API 需 key，自建推理鉴权可选…」）；首轮后追加技术报告摘录与指南摘录，第二轮再补题号索引与定价/配置 |
| 一轮 SHOULD_FIX：标题「当天」歧义；「第四笔」范围；优惠券对象；未列金额范围；4 代理口径；开放权重；Vals 版本；$0.09 口径；译注超画面；Opensky 星数动态；README 14→13 份；日期/执行者记录 | SHOULD_FIX×8＋NEEDS×1 | **全部采纳（部分压缩表述）** | 标题改「Cline被收购，新注册已关闭」；删「第四笔」；「券」限 ClinePass 用户（清单注明优惠券）；「两份公告未列金额」；「同策略高档1→4代理均分」；「开放 Hydra 1 Flash 权重」；两榜写版本（事件因字数简称法律 v2/金融 v2.1）；$0.09 写法律榜每题成本；四张批注只译可见句且 `09` 补报告限定；Opensky 标「12月18日快照」并删 HN 分；README 改 13 份＋5 份摘录；`images/README.md` 写明 `date = "12月17日"` 为刊期页脚日期、取证与成图在 2026-12-18 北京凌晨 |
| 读者稿检查（01:17–01:19）：标题「当天」、省流五名字、账户关停、托管服务、数据删除、acquired 难懂、术语密集、AI 句式和口号 | 读者反馈 | **部分采纳** | 已改：标题去「当天」、小节改「停新注册，代码仍开源」、「对你」改「新注册已停」、数据删除加「公告后」与例外、事件去「托管」「美区」；保留固定开场/省流/结尾口号（栏目格式与 lint），术语解释受 1000 字限制未展开；读者稿检查报告见 `sources/style-review.md` |

**视觉复核**：`barking review docs/2612/1216 --visual --reviewer codex --executor deepseek --run --brief` 两轮，复核方 `codex`／`gpt-6.2-sol`，主执行方 DeepSeek。首轮 2026-12-18 01:49–01:53 北京（报告原稿另存 `/tmp/visual-report-1.md`）：成图视觉 **PASS / no blocker**，事实核对 **BLOCKER 1、SHOULD_FIX 5、NICE_TO_HAVE 3**；返修后第二轮 01:55–02:02（终稿 `sources/visual-report.md`）：成图可读性 **PASS / no blocker**，事实核对 **BLOCKER 1（09 标题）＋SHOULD_FIX 3**，另指 `sources/offsite.tsv` 字节数为返修前旧值（交付 BLOCKER）。处置如下：

| 轮次/意见（摘要） | 级 | 处置 | 理由与落点 |
|---|---|---|---|
| 二轮：`09-hf-wandr.png` 标题「厂商称 WANDR 均分追平 Opus 5.5」未限定 99 题子集 | BLOCKER | **采纳** | 标题改「模型卡 · 厂商称 Hydra 在 WANDR 99题子集追平 Opus 5.5」（去「HF」以适配一行标题宽度，译注保留平均奖励与双方档位）；`09` 重渲并打开核对；正文与卡片其余不变 |
| 一轮：`09` 标题/译注缺指标「平均奖励」与档位 | BLOCKER | **采纳** | 译注开头补「WANDR 平均奖励；Hydra 低/高/最高档，Claude 低/中/高档」，标题两轮迭代后以二轮限定子集版为准；`09` 重渲 |
| 一轮：`01-tldr.png` 第 2 条缺榜单版本与分母；页脚「原文依据见后续截图」过宽 | SHOULD_FIX | **部分采纳** | 省流与省流卡改「Vals 法律研究 v2 第10/47」（正文同步，+7 字）；页脚在共享模板 `templates/cards/tldr.html`，单期不改模板，留待 Develata 决定；`01` 重渲 |
| 一轮：`03-event-1.png` Replit 日期应按北京时间；Cline 关闭注册应署「Cline 公告」 | SHOULD_FIX | **采纳** | 事件段改「北京时间12月17日 Replit 公告收购 Cline；Cline 公告写“加入 Replit”，自12月16日起关闭新注册」；`03` 重渲 |
| 一轮：`04-bark-1.png` ①公告主体与交易金额、②「现有积分」、③对象与例外边界 | SHOULD_FIX | **部分采纳** | ①改「双方公告未列交易金额」；②改「现有积分可用至2027年1月15日」；③改「删用户数据，法律、安全等正当业务所需除外」；「Cline 公告称」与完整例外清单因 1000 字未逐字入正文；`04` 重渲 |
| 一轮：`06-event-2.png` 「321B 总参数」「MIT 权重许可」、名次与快照、1→4 归属 | SHOULD_FIX | **部分采纳** | 改「321B 总参数」「每 MoE 层」「第10/47」「第23/54」「Vals 榜12月18日」「官方 API 与内置检索需 key，自建推理鉴权可选，可关」；「快照」二字、「Perplexity 同报」因 1000 字未入；`06` 重渲 |
| 一轮：`07-bark-2.png` ①每层→每 MoE 层；②自报主体、评测二字；③主张者与定价方 | SHOULD_FIX | **部分采纳** | ①「每 MoE 层」；②「厂商自报」，删「评测」省 2 字；③「官方」代 Perplexity；「Perplexity 模型卡称，Hydra 在 Vals 用单代理」未逐字采纳（1000 字上限），口径留在本表；`07` 重渲 |
| 一轮：`10-vals-hydra.png` 原文缩略后字小 | SHOULD_FIX | **采纳** | 01:58 以 480 CSS px 窄视口重拍 `https://www.vals.ai/models/perplexity_hydra-1-flash`（`valsnarrow`，960×3200），裁 `shot block` 块 7 得 `images/vals-hydra-raw.png`（883×168，三行，字相对放大）；文字层重生成（27 词）；`10` 重渲并打开核对；`b-shots-log.jsonl` 记录，`images/README.md` 同步 |
| 二轮：`06` 事实段「12月18日」跨行；`01`/`06` 补「快照」 | SHOULD_FIX | **未采纳** | 正文已 1000/1000 字；「快照」入正文/省流需再删事实；换行由共享卡片模板自动断行，单期不改模板；日期与快照口径已在本表写明，列残余风险 |
| 二轮：`07` ②改「Perplexity 自报……零样本评测」、③改「Perplexity 模型卡称，Hydra 在 Vals 用单代理」及「Perplexity 每百万」 | SHOULD_FIX | **未采纳** | 合计需加约 30 字，正文硬上限 1000 字；现文「厂商自报」「据模型卡」「官方」在卡头与上下句可解析，完整归属见本表与 `evidence-a.md`；如终审放宽字数可回补 |
| 二轮：`01` 第 2 条「权重」跨行；`04` 圈号与引号贴紧；`05`/`09` 下划线与高亮含标点；`10` quote 未含句点 | NICE_TO_HAVE | **未采纳** | 换行、编号间距与引号/标点归属由共享模板与词框几何决定；文字范围与高亮已核对，不改词句；列残余风险 |
| 二轮：`sources/offsite.tsv` 的 8 条图片字节数与本地成品不符（交付 BLOCKER）；Vals 底图尺寸说明过期 | BLOCKER | **采纳** | 09/10 及全部重渲完成后重新运行 `barking offsite docs/2612/1216`（30 个文件，0 失败，SHA-256 全部重算）；`images/README.md`、本表改记 883×168、块 7、`valsnarrow` 与 01:58 重拍 |
| 二轮：Opensky 行级别混入 L6 | 提示 | **采纳** | 速览表该行改 L1（仓库原文），HN 热度 L6 仅记本表；卡片句不变 |

**残余风险**：① WANDR 与多代理/团队数字全部为 Perplexity 自报，仅核对与其模型卡、技术报告、底模配置一致，无独立复现；② Vals 两榜为单次抓取快照（2026-12-18 01:02–01:03 北京），榜单会更新，±区间与榜首可能变化；③ `hunyuan.tencent.com`、`ai.google.dev` 为 JS 壳，AIHOT 抓取失败，相关候选未用；④ Replit 新闻稿无头 Chrome 截图为 Cloudflare 拦截页，只有文本存档；⑤ Cline 公告的注册关闭/续费/积分/删除条款在折叠 Q&A，批注截图不可见，仅文本存档与正文引用，译注已不越界复述；⑥ Perplexity 定价与底模配置、WANDR 题号索引为 01:45 临时抓取，仅存摘录，原件未入库；Vals 底图为 01:58 窄视口重拍（`b-shots-log.jsonl`），原 700 CSS px 版已弃用；⑦ 正文因 1000 字压缩至 1000/1000 字（余量 0），榜名简称「法律 v2」「金融 v2.1」、券名写「券」；视觉复核提出的「快照」二字、Perplexity 归属与「评测」二字、「06 日期同行」未纳入正文（改需删事实）；⑧ 共享卡片模板的页脚「原文依据见后续截图」、自动断行（`01` 权重、`06` 日期）、圈号贴合与词框标点归属未改（单期不改模板）；⑨ 视觉复核只核对最终成图与文本一致性，不替代事实核验；⑩ 「称迄今最大」与「Cline 另联企业迁出」因字数未入正文，仅存本表与 `evidence-a.md`。

## 批注成图对照（第二轮 NEEDS_VERIFICATION）

| 批注 | 正式成图 | 底图 / 块 | 截图原句（文字层） | 返修译注核对 | 视觉状态 |
|---|---|---|---|---|---|
| Cline 公告 | `publish/05-cline-join.png` | `images/cline-join-raw.png`＝`clinepage` 块 2–3（1338×497） | `sources/text-layer/cline-join-raw.tsv`："Today, we are joining a larger platform at Replit, to continue our mission to enable anyone to build with AI." | 译注只译此句（下划线 "joining a larger platform at Replit"）；不涉及折叠 Q&A | 已重渲并逐张打开（未改动） |
| HF 321B MoE | `publish/08-hf-hydra.png` | `images/hf-hydra-raw.png`＝`hfpage` 块 27（1239×210） | `sources/text-layer/hf-hydra-raw.tsv`："Perplexity Hydra 1 Flash is a 321B-parameter MoE model (8 of 288 experts active per token) post-trained from GLM-5.3-Flash…" | 译注改「每 token 从 288 个路由专家中选 8 个」，其余按可见首段 | 已重渲并逐张打开（2026-12-18 01:47 北京） |
| HF WANDR 段 | `publish/09-hf-wandr.png` | `images/hf-wandr-raw.png`＝`hfpage` 块 40（1264×387） | `sources/text-layer/hf-wandr-raw.tsv`："Mean reward on WANDR … matches Claude Opus 5.5 at a lower cost per task." | 标题（二轮视觉复核 BLOCKER 后）「模型卡 · 厂商称 Hydra 在 WANDR 99题子集追平 Opus 5.5」；译注写明平均奖励、档位、固定 99 题子集与 Hydra 高/最高档对 Opus 5.5 高档；下划线 "matches Claude Opus 5.5 at a lower cost per task" | 已重渲并逐张打开（2026-12-18 02:03 北京） |
| Vals 模型页 | `publish/10-vals-hydra.png` | `images/vals-hydra-raw.png`＝`valsnarrow` 块 7（883×168，480 CSS px 窄视口重拍 01:58） | `sources/text-layer/vals-hydra-raw.tsv`："Perplexity Hydra 1 Flash is an open-weight model from Perplexity, released December 16, 2026. Its best result is #10 of 47 on Legal Research Bench v2" | 译注不变（只译此句；不含分数、金融名次与「开放权重第1」）；重拍后三行原文完整，字相对放大 | 已重渲并逐张打开（2026-12-18 02:05 北京） |

- 截图日志 `a-shots-log.jsonl` 记录四次裁切（clinepage#2-3、hfpage#27、hfpage#40、valspage#7）；`b-shots-log.jsonl` 记录 01:58 窄视口重拍 `valsnarrow`（page 与块 7）；四条批注均已按最终译注渲染并逐张打开核对，`barking card` 引文定位均命中文字层且未超画面。

## 视觉复核

两轮 `barking review docs/2612/1216 --visual --reviewer codex --executor deepseek --run --brief`（2026-12-18 01:49–01:53、01:55–02:02 北京）。首轮报告原稿 `/tmp/visual-report-1.md`，第二轮终稿 `sources/visual-report.md`（9,290 字节）。两轮均逐张核对 11 张正式图与 4 张批注底图，并给出原尺寸、180/270 px 缩略与 360 px 手机宽度预览。

## 视觉复核结论

- 成图可读性：两轮均 **PASS / no blocker**（01–11 齐全；标题、高亮、译注、页脚无截断、无遮挡、无规避平台名；封面 B 选中符合抽签，标题逐字一致）。
- 事实核对：首轮 BLOCKER 1（`09` 标题/译注缺平均奖励与档位限定）、SHOULD_FIX 5、NICE_TO_HAVE 3；第二轮 BLOCKER 1（`09` 标题未限定 99 题子集）、SHOULD_FIX 3（`06`/`07` 口径与 `01`/`06` 快照、`06` 换行、`01`/`06` 视觉细节）、交付 BLOCKER 1（`offsite.tsv` 字节数为返修前旧值）。逐条处置见上「视觉复核」表。
- 已落地：`09` 标题定稿「模型卡 · 厂商称 Hydra 在 WANDR 99题子集追平 Opus 5.5」，译注含平均奖励/档位/99 题子集；`01` 省流卡补「v2 第10/47」；`03` 写北京时间 12 月 17 日与 Cline 公告；`04` 补「双方公告」「现有积分」「用户数据/所需除外」；`06` 写「321B 总参数」「第10/47」「第23/54」「Vals 榜12月18日」；`07` 写「每 MoE 层」「厂商自报」；`10` 底图 01:58 窄视口重拍（883×168，三行，字相对放大）；`offsite.tsv` 在全部重渲后重生成（30 个文件）。
- 未落地（受 1000 字上限或共享模板限制）：`01`/`06` 的「快照」二字、`07` 的 Perplexity 归属扩展、`06` 日期同行、`01` 权重同行、`04` 圈号间距、`05`/`09`/`10` 下划线/高亮标点归属；完整口径见本表与残余风险。
- 成图最终核对：2026-12-18 02:03–02:06 北京逐张打开确认（11 张，含重渲后的 `01/03/04/06/07/09/10`）；`barking lint` 0 错误（5 条型号名空格警告为预期）。
