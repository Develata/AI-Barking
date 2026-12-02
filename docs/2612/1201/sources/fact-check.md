# 1201 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。取证：A 组 `evidence-a.md`、B 组 `evidence-b.md`（Claude Sonnet 5.5）、C 组 `evidence-c.md`（Claude Haiku 5.5）。主执行方（Gemini）于 2026-12-03 00:30–00:35 对高风险数字与引文回 `sources/` 一手文本存档及截图逐字核对（含官方稿、基准表渲染图、LICENSE.md、Bedrock 模型卡、AA 页面、量子位原稿、CellGemma 博客、预印本、HF 模型卡、IT 之家原稿及 C 组各一手存档）。

**级别写法**：Amazon 官方稿/AWS 产品页/Bedrock 模型卡/HF 模型卡/LICENSE.md、Google DeepMind 博客/模型页/预印本/HF 模型卡、各公司官方发布页与论文一手为 L1；Artificial Analysis 独立评测页为 L3；量子位、IT 之家等中文媒体稿件标 L4/⚠️（仅支持“该媒体标题如此”的归属，研究与产品结论均由 L1/L3 一手来源支持；`evidence-b.md` 将报道集合标为 L5，此处单列媒体原稿为被纠正说法）。

## 一、亚马逊：开放权重模型 Ergo（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：亚马逊发开放模型，自报表里8项输Kimi | L1 | ✅ | 官方稿 `a-official.txt` 基准表（图 `04-table-a.png`）：12 行中 8 行低于 Kimi-K3.1-Pro（均为公开基准） | 第一轮反向核验 BLOCKER 1 与读者稿检查后定稿；第二轮反向核验逐行重算确认成立 |
| 省流：亚马逊发 Ergo，称所报7项编程居参评美开放模型第一；同表9项公开基准（含自测）8项低于 Kimi-K3.1-Pro | L1 | ✅ | `a-official.txt`（图 `01-official-top.png`）“It ranks first among U.S. open-weights models on all seven coding benchmarks we report”；AWS 产品页 `a-awsproduct.txt` 列明 7 项 = 4 项公开 + 3 项内部 FMR-Bench；基准表（图 `04-table-a.png`）表注 “Unmarked cells: our runs” | 9 项公开基准中仅 FrontierSWE v2（31.5 vs 29.3）高于 Kimi，其余 8 项均低于 Kimi |
| 12月2日凌晨，亚马逊发 Ergo（总参1.1万亿、每词元用550亿），权重上 Hugging Face | L1 | ✅ | `a-official.html` 元数据 `article:published_time` 2026-12-01T17:45:05.191Z（北京 12-02 01:45:05）；`a-official.txt` “1.1 trillion parameters in total but uses only 55 billion of them for each token”；HF 仓库 `Amazon-FMR/Ergo`（`a-hfcommits.json` 提交北京 12-02 01:33:36） | 第二轮反向核验与视觉复核后补“每词元” |
| Bedrock 标准档官方称超400词元/秒，全球跨区每百万词元1/3美元；官方称 Turbo 2200词元/秒、有限预览价待定 | L1 | ✅ | `a-official.txt`（图 `02-official-speed-price.png`、`03-official-turbo.png`）“over 400 output tokens per second … $1 per million input tokens and $3 per million output tokens”；“reaches 2,200 output tokens per second … Turbo mode is available in limited preview, and its pricing will be announced later.”；Bedrock 模型卡 `a-bedrockcard.txt` Global CRIS $1.00/$3.00 | US CRIS 价 $1.10/$3.30（高 10%）；不支持 In-Region；第二轮后补“每百万词元”与 Turbo“官方称” |
| 对你：Ergo 不支持 Bedrock 中国区；官方 MXFP4 权重包626 GB | L1 | ✅ | `a-awswhatsnew.txt` “Amazon Ergo is not available in China.”；HF 模型卡与 SGLang 文档 `a-sglang.txt`（图 `10-sglang-hardware.png`）“MXFP4 Amazon-FMR/Ergo 626 GB” | SGLang 标最小 NVIDIA 配置 4× GB300 / 8× B200 等 |
| 吠点①：官方称所报7项编程居参评美开放模型第一；同表领先 Kimi-K3.1-Pro 的4项中3项属内部，9项公开（含自测）8项落后，自测 Terminal-Bench-4.0 为46.2%对63.3% | L1 | ✅ | `a-official.txt` 与基准表（图 `04-table-a.png`）：Ergo 领先 Kimi 的 4 项 = 内部 FMR-Bench 3 项（AI SWE 65.4 vs 58.6、Ultra Long Horizon 20.5 vs 13.1、Code Quality 32.1 vs 28.1）+ 公开 1 项（FrontierSWE v2 31.5 vs 29.3）；Terminal-Bench 4.0（无 †，our runs，pass@1）46.2 对 63.3 | |
| 吠点②：量子位文首标“万亿参数，2200 Token/s”，正文提 Turbo 未写有限预览 | L4 | ⚠️ | 量子位 `a-qbitai.txt`（图 `12-zh-title-qbitai.png`，2026-12-02 14:22:10 北京）文首标签行逐字“万亿参数，2200 Token/s”；正文写开启 Turbo 模式速度翻近 5 倍，全文未写有限预览与价格待定 | 被纠正的媒体说法，仅核标题/文首归属 |
| 吠点②：标准档官方称超400词元/秒（未给条件），AA 五日端到端均值277词元/秒 | L1 / L3 | ✅ | 官方稿同上（未披露并发、输入长度与测量位置）；Artificial Analysis 模型页 `a-aa.txt`（图 `11-aa-model-page.png`，12-02 23:46 北京读）“Output speed 277 tok/s”（含推理词元与首词元等待、Performance v3 五日均值） | 第二轮反向核验与视觉复核后补“（未给条件）”与“词元/秒” |
| 吠点③：官方称守政策即免费商用；第3条定，被许可方或其关联方做模型服务且任一连续12个月合营收超2000万美元，对外供 Ergo 或定制版前须与亚马逊另签书面协议 | L1 | ✅ | 官方稿与 HF README “The license is free of charge … as long as you follow the acceptable use policy.”；`a-licenseraw.txt`（图 `08-license-s3-s4.png`）第 3 条：“If Licensee or any of its affiliates operates a Model as a Service business (defined below), and the aggregate gross revenue of Licensee and its affiliates exceeds US$20,000,000 (or the equivalent in other currencies) during any consecutive 12 month period, Licensee must enter into a separate written agreement with Amazon before offering the Model or any customized versions as part of that Model as a Service business.” | 第二轮反向核验与视觉复核 BLOCKER 后将误写的“许可方”改为“被许可方”，补“对外供 Ergo 或定制版前须与亚马逊另签书面协议”；内部使用、研究及非 MaaS 自家产品组件豁免 |

未进正文：WorkBuddy 扫描称 AA 排“第 10”未找到出处（AA 同类 #2/35，精选表第 16 行）；算力效率 19.6× 对比对象为旧代 Kimi K2 Base 且为私有数据集；WIRED 称比 Opus 5.5 省十倍在官方稿中未找到对应句。

## 二、谷歌：细胞响应模型 CellGemma（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：谷歌发 CellGemma，称助癌症研究；候选体外验证只在3种甲状腺癌细胞系做过 | L1 | ✅ | 博客 `b-blog.txt`（图 `13-blog-header.png`）“CellGemma: Predicting cell responses to help accelerate cancer research”；预印本 `b-report.txt` §3（图 `24a-preprint-p13-five-compounds.png`）在 4 种细胞系基线（含 FTC-133 阳性对照）中选 3 种低/阴性甲状腺癌细胞系 B-CPAP、IHH-4、TPC-1 做候选化合物体外验证；§4（图 `24b-preprint-p16-limitations.png`）“The prospective experiments were conducted in established tumor cell lines” | 第二轮反向核验 SHOULD_FIX 后收紧为“候选体外验证”，区分 FTC-133 阳性对照 |
| 12月2日凌晨，谷歌按 Apache-2.0 发 CellGemma，预测细胞对药物的基因表达反应 | L1 | ✅ | `b-blog.html` `datePublished` 2026-12-01T17:00:00+00:00（北京 12-02 01:00:00）；HF 模型卡 `b-hfreadme.txt` `license: apache-2.0`、`base_model: google/gemma-4-E4B-it`（总参数 8B 含嵌入、有效 4.5B）；预印本标题 “Predicting Transcriptional Responses to Diverse Perturbations with CellGemma” | |
| 官网称助发现新癌症疗法；团队测5种药于3种甲状腺癌细胞系，3种提表面蛋白，部分体外增强免疫杀伤 | L1 | ✅ | 模型页 `b-modelpage.txt`（图 `16-modelpage-tagline.png`）“built to help accelerate discovery of new cancer therapies”；预印本 §3 p.13（图 `24a-preprint-p13-five-compounds.png`）选 5 种化合物（NVP-BHG712、tesaglitazar、TGX-221、marimastat、DMH-1），3 种提高表面 GPNMB，2 种无可辨效果；p.14–15（图 `19c-preprint-fig6.png`）NVP-BHG712 在 B-CPAP 与 IHH-4 增强 GPNMB CAR T 杀伤，TPC-1 增益有限；marimastat 与 DMH-1 仅在 B-CPAP 有效 | 合作机构：宾夕法尼亚大学与密歇根大学 |
| 对你：模型卡严禁临床诊断或医疗决策；BF16 需约18 GB 显存及基因排序、扰动、均值偏移 | L1 | ✅ | HF 模型卡 `b-hfreadme.txt`（图 `20-hf-limitations.png`）“Not for Clinical Use … must not be used for clinical diagnosis, patient care, or medical decision-making.”；推理页 `b-inference.txt` “Running CellGemma in full bfloat16 takes roughly 18 GB of VRAM”（16 GB T4 可用 4-bit 演示但精度未正式评测）；输入需基线前 1,000 基因排序、扰动条件与数据集级均值偏移预测 | |
| 吠点①：IT 之家标题称“有望破解癌细胞对 CAR-T 疗法耐药难题” | L4 | ⚠️ | IT 之家 `b-cn-ithome.txt`（图 `21-cn-ithome-headline.png`，2026-12-02 10:08 北京）标题逐字“谷歌 DeepMind 发布开放模型 CellGemma，有望破解癌细胞对 CAR-T 疗法耐药难题” | 仅支持标题归属（同文把 27B 误写成“2700 亿参数”，图 `23-cn-ithome-2700.png`，不进正文） |
| 吠点①：预印本候选体外验证仅测3种甲状腺癌细胞系，5药3种提表面蛋白，复杂环境与健康组织待确立 | L1 | ✅ | 预印本 §3 p.13–14、§4 p.16（图 `24b-preprint-p16-limitations.png`）“The prospective experiments were conducted in established tumor cell lines, leaving activity in more complex tumor and immune environments to be established.”；“Further work is needed to establish how these interventions affect antigen expression in healthy tissues” | |
| 吠点②：博客称比均值多捕近50%信号；预印本32设置相关性归一化均值48.9%对32.7%（差16.2百分点），距该指标重复上限约51% | L1 | ✅ | 博客 `b-blog.txt`（图 `14-blog-nearly-50.png`）“captures nearly 50% more true biological signal than a simple statistical average”；预印本摘要与 §2.2（图 `17-preprint-abstract.png`、`18-preprint-fig1b.png`）“On Pearson Δ, CellGemma recovers 48.9% of achievable signal averaged across all 32 settings … compared to 32.7% for the mean-shift baseline.” | 第二轮反向核验 SHOULD_FIX 后将约 51% 限定为“距该指标重复上限”；48.9 / 32.7 ≈ 1.495；100% − 48.9% = 51.1% |
| 吠点③：博客称32项评测全胜均值；预印本称32项按相关性比，19项总分排名中6项排序指标未居首，且以均值偏移作输入 | L1 | ✅ | 博客 `b-blog.txt`（图 `15-blog-32-evals.png`）“beat the population average across all 32 benchmark evaluations”；预印本 §2.2 `b-report.txt`：32 项设置按 Pearson Δ 均超均值基线；19 项指标中按 Benchmark Score 13 项居首，其余 6 项排序指标（significance recall、PR-AUC、ROC-AUC、Overlap@200/500/N）未居首；HF 模型卡输入含 “a dataset-wide mean-shift prediction” | 第二轮反向核验 SHOULD_FIX 后标明“19项总分（Benchmark Score）排名” |

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| Requesty 编码样本：过期缓存估占该样本 Claude 账单23.1% | L1 | ✅ | `c-c1-requesty.txt` “Across 30 days of coding-agent traffic (October 24 to November 22, 2026), 23.1% of the total Claude bill … went to rebuilding prompt caches that had expired while the developer was away.”（方法段按停顿超 5 分钟后可避免的重写减读取差额估算） | 第三轮反向核验 SHOULD_FIX 后保留“编码样本”“估算”“Claude 账单”；GPT 为 9.3%；Dec 1, 2026（官方未给时刻）；HN 50717029 436 分/197 评 |
| Claude 手表端：watchOS 26+，不能建改日历事件或提醒，企业默认关 | L1 | ✅ | `c-c4-claude-watch.txt` 要求 “watchOS 26 or later” 与配对已更新 Claude 的 iPhone、“Claude can't create or change calendar events or reminders from the watch.”；`c-c4-release-notes.txt` “It's off by default on Enterprise plans and isn't available in Claude for Intune or to some organizations.” | 第三轮反向核验 SHOULD_FIX 后区分“日历事件或提醒”并单留准确的“企业默认关”（部分组织/Intune 不可用与配对 iPhone 前提记此）；Dec 1, 2026（官方未给时刻） |
| Freehand 自测11前沿设置均胜第一方；TB4 三较弱参测模型反超 | L1 | ✅ | `c-c5-arxiv-abs.txt` “outscores the first-party harness of every model … in all 11 settings, by 5.1 points on average at 49% lower cost”；`c-c5-arxiv-pdf.txt` TB4 上三款 lower-tier 模型（GPT-6 Sol、Sonnet 5.5、DeepSeek V4.1 Flash）第一方反超 5.7/6.7/5.1 pp | arXiv 2612.02442（arXiv 提交时间 2026-12-01 18:59:11 UTC = 北京 12-02 02:59:11）；第三轮后改为“三较弱参测模型”；HF 133 票 |
| FrontierCS 2 每题一次：Opus-5.5 组合过28/48 | L3 | ✅ | `c-c6-bair-fcs2.txt` “each paired with its own harness … and run once on every task.”；“Claude Opus 5.5 in Claude Code passes 28 of 48 tasks (58%). Gemini 4 Carbon and Gemini 4 Argon follow at 26” | 第三轮反向核验 SHOULD_FIX 后标明“组合”（Opus-5.5 + Claude Code；官方榜单另注 Progent 一题因拒答切换 Opus 4.8 完成），级别改 L3（第三方原始评测）；Dec 2, 2026（官方未给时刻） |
| 英伟达 Cerebras 首期：GB300 预填 CS-3 生成，公告未给性能数 | L1 | ✅ | `c-c7-nvidia.txt` “Initial deployment pairs NVIDIA GB300 NVL72 racks for prompt processing with Cerebras CS-3 systems for ultrafast token generation. NVIDIA Dynamo coordinates both stages.”；联合新闻稿正文未见性能数字 | 第二轮反向核验与视觉复核 SHOULD_FIX 后补“首期”“公告未给性能数”（机架全名 GB300 NVL72 受 40 字上限略）；Dec 1, 2026（官方未给时刻） |
| 谷歌 Search Console 生成式 AI 报告新增点击与平均点击率 | L1 | ✅ | `c-c9-gsc-genai-insights.txt` “Starting today, we are adding clicks and average CTR to both reports.” | 博客 Dec 1, 2026（官方未给时刻）；扫描所述“50%站点AI点击率高于整体”与“CMA 12/3 期限”均未找到一手来源，不写 |

不收：C2 shubs 博客（个人观点博客 L2，java4shell 9/22 未报 Oracle 为单方自述）；C3 OpenAI × AWS（Daybreak 8 月已上线，GPT-6.2 Cyber 仅“coming soon”，且 HN 1 分）；C8 OpenAI 张量论文（11/25 旧提交，Lichtman 帖带 “may be” 限定，已于 1123 报过同仓库，优先级低于上述 6 条）。

## 四、批注译注

五张批注底图的原始截图均捕获于北京时间 2026-12-02 23:50–23:55（见 `capture-log-a.md`、`capture-log-b.md`）；`cell-limit-raw.png` 为 2026-12-03 00:37 对 12-02 原始截图 `24b-preprint-p16-limitations.png` 裁去顶边 12 px 所得（`m-shots-log.jsonl`），故五张页脚存档日期均记 `2026-12-02 存档`。

| 批注 · 译注 | 原句 | 印图译注 | 结果 | 备注 |
|---|---|---|---|---|
| ergo-table 图题与页脚 | — | 图题「Amazon 官方稿 · 基准测试表与表注」；页脚「来源：aboutamazon.com 原文截图（2026-12-02 存档）」 | ✅ | 底图 `ergo-table-raw.png` = `04-table-a.png`（12-02 23:53 截） |
| ergo-table ① | Bold: best open-weights score in each row. | 加粗：每行开放权重模型最高分。 | ✅ | `a-official.txt` 与渲染表 `04-table-a.png` |
| ergo-table ② | Unmarked cells: our runs. | 未标 † 的单元格：我们的自行运行结果。 | ✅ | 同上 |
| ergo-turbo 图题与页脚 | — | 图题「Amazon 官方稿 · Turbo 模式说明」；页脚「来源：aboutamazon.com 原文截图（2026-12-02 存档）」 | ✅ | 底图 `ergo-turbo-raw.png` = `03-official-turbo.png`（12-02 23:54 截） |
| ergo-turbo ① | Running on both chips, Ergo reaches 2,200 output tokens per second, | Trainium3 与专用 SRAM 芯片协同运行时，Ergo 达到每秒输出 2,200 个词元。 | ✅ | 第三轮反向核验 SHOULD_FIX 后补芯片角色名称 |
| ergo-turbo ② | Turbo mode is available in limited preview, and its pricing will be announced later. | Turbo 模式目前处于有限预览阶段，其定价将另行公布。 | ✅ | 同上 |
| ergo-license 图题与页脚 | — | 图题「Amazon Ergo 许可证 · 第 3 条」；页脚「来源：huggingface.co 原文截图（2026-12-02 存档）」 | ✅ | 底图 `ergo-license-raw.png` = `08-license-s3-s4.png`（12-02 23:55 截） |
| ergo-license ① | If Licensee or any of its affiliates operates a Model as a Service business (defined below), and the aggregate gross revenue of Licensee and its affiliates exceeds US$20,000,000 (or the equivalent in other currencies) during any consecutive 12 month period, Licensee must enter into a separate written agreement with Amazon before offering the Model or any customized versions as part of that Model as a Service business. | 若被许可方或其任一关联方经营模型即服务业务（定义见下文），且被许可方与关联方任一连续 12 个月总营收超过 2,000 万美元（或其他货币等值），须在通过该业务提供该模型或其定制版前与亚马逊另签书面协议。 | ✅ | 第二轮反向核验与视觉复核 BLOCKER 后补齐“（定义见下文）”“（或其他货币等值）”“须在通过该业务提供该模型或其定制版前与亚马逊另签书面协议” |
| ergo-license ② | This Section 3 does not apply to (a) Licensee's internal use, research, or any commercial activity that is not part of a Model as a Service business, | 第 3 条不适用于内部使用、研究，或不属于模型即服务业务的其他商业活动。 | ✅ | 同上 |
| cell-abstract 图题与页脚 | — | 图题「CellGemma 预印本 · 摘要」；页脚「来源：storage.googleapis.com 原文截图（2026-12-02 存档）」 | ✅ | 底图 `cell-abstract-raw.png` = `17-preprint-abstract.png`（12-02 23:53 截） |
| cell-abstract ① | it recovers 49% of the achievable biological signal on differential expression correlation, compared with 33% for a population-mean baseline | 在差异表达相关性上复原了 49% 的可达生物学信号，群体均值基线为 33%。 | ✅ | `b-report.txt` 摘要与 §2.2 |
| cell-abstract ② | Prospective testing of perturbations absent from the training and evaluation data identified compounds that increased surface GPNMB expression and enhanced GPNMB CAR T cell killing, with effects varying across cell lines. | 对训练和评估数据中均未出现的扰动进行前瞻测试，识别出可提高细胞表面 GPNMB 表达并增强 GPNMB CAR T 细胞杀伤的化合物，效果因细胞系而异。 | ✅ | 第二轮反向核验与视觉复核 SHOULD_FIX 后补“对训练和评估数据中均未出现的扰动进行前瞻测试” |
| cell-limit 图题与页脚 | — | 图题「CellGemma 预印本 · 局限性」；页脚「来源：storage.googleapis.com 原文截图（2026-12-02 存档）」 | ✅ | 底图 `cell-limit-raw.png`（裁自 12-02 23:55 捕获的 `24b-preprint-p16-limitations.png`，`m-shots-log.jsonl`） |
| cell-limit ① | The prospective experiments were conducted in established tumor cell lines, leaving activity in more complex tumor and immune environments to be established. | 本次前瞻实验在已建立的肿瘤细胞系中进行，在更复杂肿瘤与免疫环境中的活性仍有待确立。 | ✅ | 视觉复核 NICE_TO_HAVE 后改“已建立的肿瘤细胞系” |

## 卡片日期

`date = "12月3日"`：预计发布日（北京）。

## 反向核验与视觉复核

复核方：GPT（Codex CLI，`gpt-6.2-sol`，`barking review --reverse/--visual --reviewer codex --run`，medium），与主执行方（Gemini）不同家族；取证三组为 Claude 家族，复核方已按跨家族要求逐行核对事实清单与存档。

### 第一轮反向核验（北京 12-03 00:40）

报告存于系统临时目录 `barking-review/1201/reverse-report.md`（2 BLOCKER、9 SHOULD_FIX），逐条处理：

- BLOCKER 1（标题“美国第一”漏参评、开放权重、七项编程边界，且缺亚马逊同表限定）：采纳。结合读者稿检查定稿为「亚马逊发开放模型，自报表里8项输Kimi」；省流、吠点①同步补齐“所报7项编程”“参评”“含自测”。
- BLOCKER 2（缺 `images/cards.toml`、`images/README.md` 与第四节批注译注）：采纳。已补齐两份文件与第四节。
- SHOULD_FIX 3–11：全部采纳（补齐公开基准含自测与 Terminal-Bench-4.0 自测口径、量子位缺口收紧与 AA 口径、Ergo 中国区与 MXFP4 626 GB、许可证第 3 条边界、CellGemma 体外验证与表面目标蛋白终点、BF16 与必要输入、32 设置与 19 指标拆分、速览 C1/C4/C5/C6 条件）。

### 第二轮反向核验（北京 12-03 00:59）

报告存于 `barking-review/1201/reverse-report-2.md`（1 BLOCKER、10 SHOULD_FIX、1 NEEDS_VERIFICATION）：

- BLOCKER（第 3 条误写“许可方”且漏掉“通过该业务对外提供 Ergo 或定制版前须与亚马逊另签书面协议”及等值外币条件）：采纳。正文、吠点卡、许可证译注①与事实清单全部同步修正。
- SHOULD_FIX 1（超 400 未给测速条件、AA 277 漏单位）：采纳。补“（未给条件）”与“277词元/秒”。
- SHOULD_FIX 2（550 亿漏每词元、1/3 美元漏词元单位）：采纳。改为“每词元用550亿”“每百万词元1/3美元”。
- SHOULD_FIX 3（CellGemma 3 种细胞系与 FTC-133 阳性对照区分）：采纳。收紧为“候选体外验证”。
- SHOULD_FIX 4（约 51% 距该指标重复上限、19 项排名按 Benchmark Score）：采纳。改为“距该指标重复上限约51%”“19项总分排名”。
- SHOULD_FIX 5（摘要译注②漏“训练和评估数据中均未出现的扰动”）：采纳。
- SHOULD_FIX 6（Turbo 译注①“两款芯片”改“两颗芯片协同运行时”）：采纳。
- SHOULD_FIX 7（速览 C1 明确 Requesty 网关样本与该样本 Claude）：采纳。
- SHOULD_FIX 8（速览 C6 补评测名 FrontierCS 2 与“每题一次”）：采纳（40 字内保留 Opus-5.5 28/48，Gemini 两版成绩记事实表）。
- SHOULD_FIX 9（速览 C7 补“首期”“公告未给性能数”）：采纳（40 字内用 GB300，全名 GB300 NVL72 记事实表）。
- SHOULD_FIX 10（IT 之家 L4/L5 分工）：采纳，在顶部“级别写法”与该行备注写明。
- NEEDS_VERIFICATION（5 张批注底图原始截图日期）：已核对 `capture-log-a.md` 与 `capture-log-b.md`，全部 5 张原图均于 12-02 23:50–23:55 捕获，已记入第四节表头。

### 视觉复核第一轮（北京 12-03 00:57）

报告存于 `barking-review/1201/visual-report.md`（2 BLOCKER、6 SHOULD_FIX、3 NICE_TO_HAVE）：

- BLOCKER 1（`04-bark-1.png` 第③条误写“许可方”）：采纳，与第二轮反向核验一并改为“被许可方”及完整触发条件。
- BLOCKER 2（`07-ergo-license.png` 译注①漏“与亚马逊另签书面协议”、前置触发动作及外币等值）：采纳，已补全。
- SHOULD_FIX（`10-cell-abstract.png` 译注②、`02-roundup.png` 第 4/7 条、`03-event-1.png` 550 亿与 Turbo 归属、`04-bark-1.png` 277 单位）：全部采纳并重渲。
- SHOULD_FIX（封面黑板圈外 2 行与皇冠易被读成 10 项表）：不改（标题冻结后仅 BLOCKER 改封面，且圈内正好 8 行与标题“8项输Kimi”对应，交付终审时向 Develata 注明）。
- NICE_TO_HAVE（`11-cell-limit.png` 译注①“既定”→“已建立的”）：采纳；`01-tldr.png` 换行与 `05-ergo-table.png` ②号标微偏移属工具自动排版，不改动模板。

### 第三轮反向核验（北京 12-03 01:07）

报告存于 `barking-review/1201/reverse-report-3.md`（1 BLOCKER、9 SHOULD_FIX）：

- BLOCKER（第 3 条“对外供 Ergo”未限定为“经该模型即服务业务提供”，且“合营收”宜明确为双方总营收）：采纳。正文与吠点卡改为“被许可方或关联方做模型即服务且双方任一连续12个月总营收超2000万美元，经该业务供 Ergo 或定制版前须与亚马逊另签书面协议”。
- SHOULD_FIX：全部采纳（补回“输入1、输出3美元”与“双芯片 Turbo”、Turbo 译注①写明 Trainium3 与专用 SRAM 芯片、AA 去掉五日均值改为“端到端277词元/秒”、CellGemma 改“5种候选化合物”与“CAR-T 杀伤”、分开全 BF16 显存与数据集均值偏移输入、速览 C1/C4/C5/C6 同步收紧并把 FrontierCS 2 标 L3）。本轮返修仅收紧措辞与限定词、未新增事实，按 `EDITORIAL.md` 收敛规则由主执行方对照事实清单自查并重渲卡片后收尾，不再送审。
