# 1201 期 A 组证据：Amazon Ergo 开放权重模型

执行方 Claude Sonnet 5.5（claude-sonnet-5-5）。读取时刻均为北京时间（UTC+8），2026-12-02 23:45–23:59。官方稿页面元数据发布时刻为 2026-12-01T17:45:05Z，即北京时间 2026-12-02 01:45:05（页面正文只写 “Published: December 01, 2026”）。

截图文件均在 `docs/2612/1201/images/`。表中“级”按 EDITORIAL.md 事实分级：官方稿、许可证、模型卡、文档为 L1，独立榜单 AA 页面为 L3（第三方实测，写作时按 AA 原口径署名），媒体为 L4–L5，社区评论为 L6（仅线索）。

## 一、逐条证据表

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| A1-1 官方稿与发布时刻 | L1 | https://www.aboutamazon.com/amazon-ergo | “Introducing Amazon Ergo”；“A fast, cost-effective frontier open-weights model for software engineering and agentic workflows.”；“Written by Amazon Frontier Model Research (FMR)”；“Published: December 01, 2026” | 01-official-top.png | 页面元数据 `article:published_time` 与 `datePublished` 均为 2026-12-01T17:45:05.191Z = 北京 12-02 01:45:05；TechCrunch 署 9:45 AM PST、CNBC 元数据 17:45:01Z、Wired 元数据 17:35:16Z，三者一致。页面正文只给日期 | 已找到 |
| A1-2 “U.S. 开放权重第一” 原句 | L1 | 同上 | “It ranks first among U.S. open-weights models on all seven coding benchmarks we report, and first or second among all the open-weights models we compare against.” | 01-official-top.png | 该句紧跟 “Ergo performs strongly on common agentic benchmarks, such as DeepSWE, AutomationBench-AA, and Terminal-Bench Science 0.1.”（这三项里 Ergo 分别为第 2、第 2、第 4，见 A2）。“U.S.” 与 “seven coding benchmarks” 均无页内定义，AWS 产品页给了清单（见 A1-3） | 已找到 |
| A1-3 “七项编码基准”的清单与“全部开放权重”口径 | L1 | https://aws.amazon.com/products/ergo/ | “At launch, we tested it on four public coding benchmarks, DeepSWE, FrontierSWE v2, Terminal-Bench 4.0, and ProgramBench, and on our three internal FMR-Bench benchmarks, AI SWE, Ultra Long Horizon, and Code Quality. Among U.S. open weight models, Ergo ranks first on all seven coding benchmarks. Among all open weight models we compared, it ranks first on four of those seven benchmarks.” | 无（文本存档 a-awsproduct.txt） | 七项 = 4 项公开 + 3 项内部（FMR-Bench）。“全部开放权重里第一”只有 4/7，对应表中 Ergo 加粗的 AI SWE、Ultra Long Horizon、Code Quality（内部）与 FrontierSWE v2（公开）。官方稿 “first or second” 是更宽的说法 | 已找到 |
| A1-4 速度与价格卡 | L1 | 官方稿 “Built for speed” | “Ergo runs at over 400 output tokens per second on Amazon Bedrock, where it is served on AWS Trainium3. That’s more than twice as fast as comparable models. It costs $1 per million input tokens and $3 per million output tokens, a fraction of the cost of models with similar capabilities.” 价格卡：“$1 Input / $0.03 Cached input / $3 Output”，“400+ Tokens per second” | 02-official-speed-price.png | 无测速条件说明（并发、输入长度、测量位置均未给）。AA 实测 277 tok/s（见 A6） | 已找到 |
| A1-5 Turbo 段 | L1 | 官方稿 “Turbo mode.” | “Running on both chips, Ergo reaches 2,200 output tokens per second, nearly 5x its already industry-leading standard speed. Turbo mode is available in limited preview, and its pricing will be announced later.” | 03-official-turbo.png | 2200/400 = 5.5，官方写 “nearly 5x”；Wired 写 “about 5.5 times”。Turbo 跑在 “Trainium3SR”（Trainium3 配 SRAM 芯片）。Bedrock 模型卡与定价页均无 Turbo 条目 | 已找到 |
| A1-6 任务速度/成本对比 | L1 | 官方稿 | “On AI SWE, it averages 14.3 minutes and $1.41 per task: 50% faster than Kimi K3.1 Pro, at about 10% lower cost.” 图：Ergo 14.3 min、$1.41；Kimi K3.1 Pro 21.7 min（“1.52x Ergo”）、$1.58（“1.1x Ergo”） | 07-official-ai-swe-cost.png | AI SWE 属内部 FMR-Bench（“Unmarked cells: our runs”）；自算：21.7→14.3 少 34% 时间，Kimi 约为 Ergo 的 1.52 倍时间，$1.58→$1.41 低 10.8%。“50% faster” 对应 1.52x 速度比，而非时间减半 | 已找到 |
| A1-7 参数与上下文 | L1 | 官方稿、HF 模型卡 | “1.1 trillion parameters in total but uses only 55 billion of them for each token”；“1M Context window, tokens”；“128K Maximum output, tokens” | 无 | 模型卡：256 routed experts（每 token 8 个）+ 1 shared；Precision MXFP4；Knowledge cutoff June 2026 | 已找到 |
| A1-8 算力效率 | L1 | 官方稿 “Compute efficiency” | “By our estimate, Ergo’s base model is 19.6 times as efficient as Kimi K2 Base on code, and 5.9 times as efficient on documents.” | 无 | “Neither is publicly available” 的两份自家数据集（代码与文档）；对比对象是 Kimi K2 Base，不是 K3.1 Pro；单位为达到固定 loss 所需算力之比（nats per byte） | 已找到 |
| A2 基准表与列对应 | L1 | 官方稿 “Benchmark results” 表 | 表注：“Higher scores are better. The metric is under each benchmark name. Bold: best open-weights score in each row. Closed-weights models are shown for reference. † (gray italic): result from an independently run public leaderboard. Unmarked cells: our runs.” | 04-table-a.png、05-table-b.png、06-table-c.png | 渲染后逐格核对，列对应与主执行方读出的数值完全一致（见第二节全表）。表宽 1733 px 需横向滚动，故分三张（固定列：Benchmark、Ergo）；表头分 “Open weights”“Closed weights (reference)” 两组。加粗：Ergo 4 行（AI SWE、Ultra Long Horizon、Code Quality、FrontierSWE v2），Kimi K3.1 Pro 8 行（DeepSWE、Terminal-Bench 4.0、ProgramBench、Terminal-Bench Science 0.1、FrontierML、AutomationBench-AA、GDPval-AA 1.0、Briefcase-AA 1.1） | 已找到 |
| A3 许可证 | L1 | https://huggingface.co/Amazon-FMR/Ergo/raw/main/LICENSE.md | 第 3 条：“If Licensee or any of its affiliates operates a Model as a Service business (defined below), and the aggregate gross revenue of Licensee and its affiliates exceeds US$20,000,000 (or the equivalent in other currencies) during any consecutive 12 month period, Licensee must enter into a separate written agreement with Amazon before offering the Model or any customized versions as part of that Model as a Service business.” 第 4 条：“Licensee must not use, or facilitate others to use, Amazon Ergo to attempt to reverse engineer or reconstruct the data used to train Amazon Ergo” | 08-license-s3-s4.png | 门槛是 “aggregate gross revenue of Licensee and its affiliates”（被许可方及关联方的总收入，不限于 MaaS 业务收入）；定义 “Model as a Service business” = 向第三方提供模型推理或微调（API 或托管端点），第三方控制输入/训练数据并取得输出；第 3 条不适用于 “internal use, research, or any commercial activity that is not part of a Model as a Service business” 与作为自家产品组件 | 已找到 |
| A3-2 附录 A | L1 | 同上 | Prohibitions 末项：“to intentionally circumvent safety measures or model alignment to enable model functionality disabled by Amazon or that otherwise violates this Policy.”；Responsible AI Requirements：“Amazon Ergo is not intended for individuals under the age of 18.”；“Dated: December 1, 2026” | 09-license-exhibit-a.png | 还含 “not intended, designed, or validated for any use classified as high-risk under Article 6 of the EU AI Act”，及 consequential decisions（医疗诊断、司法、住房、招聘、信贷、法律/金融/医疗建议）须人工监督 | 已找到 |
| A3-3 许可证提交时间 | L1 | HF API `/api/models/Amazon-FMR/Ergo/commits/main` | 提交 “Amazon Ergo release”：2026-12-01T17:33:36Z（北京 12-02 01:33:36）；其后 “Update README.md”：2026-12-02T07:22:36Z（北京 12-02 15:22:36）。仓库 createdAt 2026-11-23T19:59:25Z（北京 11-24 03:59） | 无（a-hfcommits.json、a-hfapi.json） | 只有 2 次提交；LICENSE.md 大小 6416 字节，随发布提交进入，未见后续单独修改记录（API 只给到提交级别） | 已找到 |
| A3-4 模型卡对许可的描述 vs 许可证 | L1 | https://huggingface.co/Amazon-FMR/Ergo（README） | “The license is free of charge. You can run, fine-tune, modify, and redistribute Ergo, and build it into commercial products, as long as you follow the acceptable use policy.”（官方稿、模型卡同句）；AWS 产品页 FAQ：“Yes. Amazon Ergo is available under the Amazon Ergo Open Weight License, which allows commercial use subject to its acceptable use policy.” | 无 | 三处描述都只提 “acceptable use policy”，未提第 3 条的 MaaS 与 US$20,000,000 条件，也未提第 4 条；HF 元数据 `license: other`，`license_name: amazon-ergo-open-weight-license` | 部分支持（描述属实但不完整） |
| A4 权重与部署门槛 | L1 | HF README；SGLang 文档 https://docs.sglang.io/cookbook/autoregressive/Amazon/Ergo；vLLM https://recipes.vllm.ai/Amazon-FMR/Ergo | HF 表：“MXFP4 Amazon-FMR/Ergo 626 GB；MXFP8 Amazon-FMR/Ergo-mxfp8 1.17 TB；BF16 Amazon-FMR/Ergo-bf16 2.22 TB”；“SGLang and vLLM support Ergo from day one.”；SGLang 表 “Minimum NVIDIA GPU footprint”：MXFP4 “4× GB300, 8× Vera Rubin / B300 / B200 / GB200, or 2× DGX Station (host-backed)”；MXFP8 “8× GB300 / B300 / GB200 / B200”；BF16 “16× GB300 / B300 / GB200 / B200” | 10-sglang-hardware.png | HF API 主仓库 safetensors 文件 65 个，合计 626.1 GB。vLLM 页有 H200 预设 “one 8 x H200 node”（MXFP4）。TechCrunch：“it’s a little unclear how easy that will be to do at first”。HF README 本身没给 GPU 数量，GPU 数来自 SGLang/vLLM 文档。普通消费级电脑是否可跑：官方未写，不推断 | 已找到 |
| A5 Bedrock 价格、区域与档位 | L1 | https://docs.aws.amazon.com/bedrock/latest/userguide/model-card-amazon-ergo-1-0.html；https://aws.amazon.com/products/ergo/pricing/ | 模型卡：“Global CRIS (Standard tier) $1.00 / $3.00 / Cache read $0.03 / Cache write (TTL 30 mins) $1.25”；“US CRIS (Standard tier) $1.10 / $3.30 / $0.033 / $1.375”；“Amazon Ergo-1.0 is available through US Geo cross-Region inference ... and Global cross-Region inference ... In-Region inference is not supported.”；What’s New：“Amazon Ergo is not available in China.” | 无 | 官方稿的 $1/$3 是 Global 跨区推理价；US 跨区推理价高 10%（$1.10/$3.30）。Standard、Flex、Batch 三档 “at the same rate”。模型卡区域表中 Global 覆盖欧洲、亚太、美洲等多数区域，ap-east-1（香港）、me-central-1/2、me-south-1 无勾。模型 ID：amazon.ergo-1.0、us.amazon.ergo-1.0、global.amazon.ergo-1.0 | 已找到 |
| A5-2 Turbo 申请方式与价格 | L1 | 官方稿、HF README、AWS 产品页 | “Turbo mode is available in limited preview, and its pricing will be announced later.”（官方稿）；“In Turbo mode, available in limited preview, Ergo generates 2,200 output tokens per second.”（产品页） | 03-official-turbo.png | Bedrock 模型卡、产品页、定价页、What’s New 均未写 Turbo 的申请方式、资格或区域；全文检索 “turbo” 仅官方稿、HF README、AWS 产品页、TechCrunch、SGLang 文档出现 | 未找到一手来源（申请方式与条件） |
| A6 独立评测（Artificial Analysis） | L3 | https://artificialanalysis.ai/models/amazon-ergo | “Amazon Ergo scores 38 on the Artificial Analysis Intelligence Index, placing it well above average among comparable models (median: 23). When evaluating the Intelligence Index, it generated 171M tokens, which is very verbose in comparison to the median of 107M.”；“On average, it costs $1.67 per task to evaluate Amazon Ergo on the Intelligence Index.”；“At 8.5 minutes per Intelligence Index task”；页面指标 “Output speed 277 tok/s”、“Time to first answer token 17.81s”、Intelligence “#2 / 35” | 11-aa-model-page.png | 读取 12-02 23:46–23:57。“#2 / 35” 是与同类（开放权重、>150B 的 Large 类）比较的排名；AA 榜单页同日写 “Kimi K3.1 Pro is the highest-ranked open weights model with an Intelligence Index score of 47”，开放权重前三：Kimi K3.1 Pro 47、Amazon Ergo 38、Tencent Hy4 35；总榜 129 个模型，第 1 为 Claude Fable 5.2 (Max) 65。榜单页精选表里 Ergo 排在 Fable 5.2、GPT-6.2 Astra 等 15 个条目之后（第 16 行，该表非完整榜单）。AA 页面称 “somewhat expensive when comparing to other open weight model of similar size”，输出 token 数 “#33 / 35”。指数 v5.0.2，含 Terminal-Bench 4.1、FrontierCode-AA 2.0 等，与亚马逊自选基准不同；effort 档位页面未单列（模型 “Fixed reasoning effort”，见 HF 模型卡） | 已找到 |
| A7 社区热度 | L6 | HN | 见第四节 | 无 | 北京 12-02 23:46 `barking heat`：50718402 1668 分/653 评；50718410 176 分/4 评；50718454 80 分/2 评。Reddit 失败（见捕获日志） | 部分支持（Reddit 未取到） |
| A8 报道 | L4–L5 | 见第五节 | 见第五节 | 12-zh-title-qbitai.png | 见第五节 | 已找到 |

## 二、基准全表（渲染页逐格核对，括号内为表中加粗/† 标记）

列顺序：Ergo | Kimi K3.1 Pro | GLM 5.3 | Mistral Large 4 | Muse Spark Open | Beam | Inkling 2 Small | Nemotron 3 Ultra || 闭源参照：Fable 5.2 | Opus 5.5 | GPT-6 Astra | GPT-5.5 | Opus 4.8。Ergo 与 Kimi 以外各列只作记录。† = 独立榜单，其余 “our runs”。

| 行 | Ergo | Kimi | GLM | Mistral | Muse | Beam | Inkling | Nemotron | Fable | Opus5.5 | GPT-6 | GPT-5.5 | Opus4.8 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AI SWE pass@1（内部） | **65.4** | 58.6 | 44.3 | 39.4 | 28.1 | 26.4 | 51.3 | 4.1 | 78.7 | 85.3 | 80.8 | 55.3 | 40.8 |
| Ultra Long Horizon pass@1（内部） | **20.5** | 13.1 | 9.7 | 7.5 | 1.2 | 0.8 | 6.0 | 0.0 | 72.6 | 60.1 | 44.9 | 7.3 | 5.7 |
| Code Quality Rubric（内部） | **32.1** | 28.1 | 19.7 | 20.4 | 8.3 | 5.4 | 26.6 | 1.4 | 51.6 | 49.6 | 45.2 | 22.4 | 16.7 |
| DeepSWE pass@1 | 74.2 | **77.9** | 69.5 | 59.1 | 56.6 | 42.0 | 67.3 | 3.7 | 75.2 | 71.3 | 71.2 | 69.2 | 60.1 |
| FrontierSWE v2 Score | **31.5** | 29.3 | 30.2† | 15.8 | 11.1 | 9.0 | 25.9† | 3.6 | 69.9† | 62.3† | 65.5† | 9.3 | 31.2 |
| Terminal-Bench 4.0 pass@1 | 46.2 | **63.3** | 36.9 | 30.1 | 5.1 | 4.5 | 12.9 | 0.0 | 65.2† | 65.2† | 58.3 | 13.1 | 20.8 |
| ProgramBench Almost resolved | 23.5 | **24.1** | 14.8 | 12.7 | 2.0 | 2.5 | 12.2 | 0.0 | 63.5† | 68.8 | 54.8 | 10.1 | 21.7 |
| Terminal-Bench Science 0.1 pass@1 | 21.3 | **35.7** | 5.7† | 3.1 | 1.0 | 1.0 | 2.9 | 0.2 | 70.2 | 61.2 | 67.9 | 6.3 | 9.0 |
| FrontierML Score | 24.5 | **29.6†** | 19.6† | 12.7 | 2.3 | 4.1 | 8.8 | 0.0 | 53.5 | 57.5 | 42.9 | 6.4 | 16.9 |
| AutomationBench-AA AA score | 70.0† | **73.3†** | 62.2† | 57.8† | 49.7† | 48.5† | 45.6† | 3.0† | 76.4† | 69.5† | 68.5† | 47.3† | 45.6† |
| GDPval-AA 1.0 Weighted | 86.2 | **89.0** | 87.4 | 86.7 | 86.3 | 81.9 | 88.4 | 78.7 | 84.4 | 90.8 | 87.5 | 83.3 | 86.5 |
| Briefcase-AA 1.1 Elo | 1615† | **1672†** | 1498† | 1347† | 1281† | 976† | 1527† | 879† | 1783† | 1797† | 1570† | 1135† | 1321† |

对读表的事实（自算，来自上表）：
- Ergo 领先 Kimi 的 4 行：AI SWE +6.8（65.4 vs 58.6）、Ultra Long Horizon +7.4（20.5 vs 13.1）、Code Quality +4.0（32.1 vs 28.1），均为内部 FMR-Bench；公开行只有 FrontierSWE v2 +2.2（31.5 vs 29.3，GLM 5.3 为 30.2†）。
- Kimi 领先 Ergo 的 8 行均为公开基准：DeepSWE 77.9 vs 74.2；Terminal-Bench 4.0 63.3 vs 46.2（差 17.1）；ProgramBench 24.1 vs 23.5；Terminal-Bench Science 0.1 35.7 vs 21.3（差 14.4）；FrontierML 29.6† vs 24.5；AutomationBench-AA 73.3† vs 70.0†；GDPval-AA 89.0 vs 86.2；Briefcase-AA 1672† vs 1615†。
- 官方稿的三张开头图中 Ergo 排名：DeepSWE #2、AutomationBench-AA #2、Terminal-Bench Science 0.1 #4（后者含闭源参照；开放权重里 #2）。
- GDPval-AA 1.0 一行：在八个开放权重模型里 Ergo 86.2 低于 Kimi 89.0、Inkling 88.4、GLM 87.4、Mistral 86.7、Muse 86.3（自算为第 6）；该行不属于“七项编码基准”，官方 “first or second” 句若指全部基准则与此行不符，若只指编码基准则成立（官方稿未写明范围）。
- Opus 4.8（上一代闭源）FrontierSWE v2 为 31.2，与 Ergo 31.5 相近；FMR-Bench 三行 Ergo 均高于上一代闭源 GPT-5.5 与 Opus 4.8（AI SWE 65.4 vs 55.3 / 40.8；Ultra Long Horizon 20.5 vs 7.3 / 5.7；Code Quality 32.1 vs 22.4 / 16.7），但低于当代闭源 Opus 5.5 / GPT-6 Astra / Fable 5.2（AI SWE 65.4 vs 85.3 / 80.8 / 78.7；Ultra Long Horizon 20.5 vs 60.1 / 44.9 / 72.6）。官方稿原句：“On this held-out set, Ergo outperforms every open-weights model we tested, as well as the previous generation of proprietary models, GPT-5.5 and Opus 4.8.”（句末由渲染页文本核对，AI SWE 图小标题 “… and in the mix with the frontier”）。
- “Kimi K3.1 Pro” 的开发方页内未写；Wired 写 “China-based Moonshot AI’s Kimi”。

## 三、可能的吠点（说法 vs 证据；原文里有而线索摘要没提或说反的条件，均注出处）

1. 说法：“first among U.S. open-weights”。证据：同表上 Kimi K3.1 Pro（Wired 称 Moonshot AI，China-based）在 12 行中 8 行高于 Ergo（8 行全是公开基准），Ergo 领先的 4 行里 3 行是亚马逊自家 FMR-Bench（内部、“our runs”）；AWS 产品页自述 “Among all open weight models we compared, it ranks first on four of those seven benchmarks”。出处：官方稿表、AWS 产品页。
2. 说法：“2,200 output tokens per second”。证据：只在 Turbo 模式，且 “limited preview, and its pricing will be announced later”；$1/$3 价格与 400+ tok/s 对应标准档（Bedrock，Trainium3）；AA 实测输出速度 277 tok/s（与官方 “over 400” 并列记录，AA 口径为 Performance v3 工作负载 5 天平均）。出处：官方稿、AA 模型页。
3. 说法：“Ergo costs $1 / $3”。证据：这是 Global 跨区推理价；US 跨区推理价 $1.10/$3.30（高 10%）；Ergo 只提供跨区推理，不支持 In-Region。出处：Bedrock 模型卡。AA 另称 “somewhat expensive when comparing to other open weight models of similar size”（输入中位数 $0.53、输出 $2.10），测得每任务 $1.67、输出 171M token（同类中位数 107M，“very verbose”）。
4. 说法：“fully open-weights / free”。证据：许可证第 3 条对 “Model as a Service business” 且 “aggregate gross revenue of Licensee and its affiliates exceeds US$20,000,000” 的被许可方要求另签协议；第 4 条禁止用 Ergo 重建训练数据；附录 A 禁止 “intentionally circumvent safety measures or model alignment to enable model functionality disabled by Amazon”（与 “可修改权重” 的关系见下条 HN 评论）；“not intended for individuals under the age of 18”。官方稿、模型卡、产品页三处描述都只写 “as long as you follow the acceptable use policy”。出处：LICENSE.md、官方稿 “License” 段。
5. “Ergo’s base model is 19.6 times as efficient as Kimi K2 Base on code”：对比对象是上一代 Kimi K2 Base，数据集为亚马逊自有、不公开的代码与文档保留集，是估计（“By our estimate”）。出处：官方稿 “Compute efficiency”。
6. “held-out tasks ... we believe they are the most objective measure”（官方稿原句）：AI SWE / Ultra Long Horizon / Code Quality 的数据集为亚马逊内部，外界无法复核；官方稿 “Among open-weights models, Ergo ranks first across our held-out evals”。
7. 自述局限：HF 模型卡 “Text only”“Fixed reasoning effort ... uses more output tokens on simple ones”“First-attempt accuracy: Trails the strongest closed models”“Narrower focus ... expect lower relative scores on general knowledge and scientific reasoning benchmarks”。出处：HF README “Bias, Risks and Limitations”。
8. 自托管门槛：MXFP4 权重 626 GB，SGLang 文档给的最小 NVIDIA 配置 “4× GB300, 8× Vera Rubin / B300 / B200 / GB200, or 2× DGX Station (host-backed)”；官方稿 “Run Ergo on your own hardware”。TechCrunch：“it’s a little unclear how easy that will be to do at first”；Wired：“it requires specialized hardware to run”。
9. 安全报告：HF 模型卡写 “For more information, refer to the forthcoming Ergo Frontier Model Safety Report.”（尚未发布）。
10. 社区质疑（L6，仅线索，须回一手核实）：
    - HN 评论 50722288（peri-cl，该评论下共 157 条嵌套回复；Algolia 不给评论得分）：“This isn't an open-weight license. Not even by the generous neo-definitions of "open". Because it disallows modifiying its weights to disable refusals” 并引用附录 A。一手核对：附录 A 原文禁止 “to intentionally circumvent safety measures or model alignment to enable model functionality disabled by Amazon or that otherwise violates this Policy”，评论的引文属实，“disallows modifying its weights” 是评论者的解读（第 3 条许可正文写明可 “fine-tune or otherwise modify”）。https://news.ycombinator.com/item?id=50722288
    - HN 评论 50719717（jauntywundrkind，4 条回复）：引第 3 条 “Leave it to Amazon to invent a new definition of open.” https://news.ycombinator.com/item?id=50719717
    - HN 评论 50720522（charm137，90 条嵌套回复）：“Looking at its architecture on Huggingface, it's such a...vanilla model! 8192 hidden dimensions, 262k vocab size, standard MoE and vanilla attention” https://news.ycombinator.com/item?id=50720522（SGLang 文档写其为 48 层 512-token 滑动窗口 + 16 层 global NoPE attention，并非完全 vanilla；仅记录）
    - HN 评论 50718898（aabdi）：“Real competitor to cerebras/etched if price is reasonable.”（对应 Turbo 价格未公布）。https://news.ycombinator.com/item?id=50718898
    - HN 评论 50724183（jedbrooke，实测印象）：“instruction following is slightly worse than sonnet 5.5. The speed is really nice though”（单人主观印象）。https://news.ycombinator.com/item?id=50724183

## 四、热度（`barking heat`，北京 2026-12-02 23:46；`a-heat.json`、`a-hn-<id>.json`）

| 帖 | 分数 | 评论 | 时刻（北京） | 标题与链接 |
|---|---|---|---|---|
| 50718402 | 1668 | 653 | 12-02 01:52 | Amazon Ergo: A fast, cost-effective open-weights model → aboutamazon.com |
| 50718410 | 176 | 4 | 12-02 01:52 | Amazon releases its first open-weight model, Ergo → TechCrunch |
| 50718454 | 80 | 2 | 12-02 01:55 | Amazon Ergo → HF collection |
| 其他命中 | 26 / 10 / 7 / 5 / 4 | — | — | 50718441（AWS What’s New）、50719437（Bezos 推文）、50719522（CNBC）、50719905（AWS 产品页）、50718308（Wired） |

HN 帖 50718402 分数与评论数在读取间有变化（23:00 读 1651/645，23:46 读 1668/653，Algolia 条目接口 1666/644）。Reddit r/LocalLLaMA：未取到（见捕获日志），不记分数。

## 五、报道与夸大说法实例

| 发布方 | 标题（逐字） | URL | 时间 | 与一手来源的差异（原句逐字） |
|---|---|---|---|---|
| TechCrunch（Julie Bort） | Amazon releases its first open-weight model, Ergo, to protect enterprise ‘exhaust’ | https://techcrunch.com/2026/12/01/amazon-releases-its-first-open-weight-model-ergo-to-protect-enterprise-exhaust/ | “9:45 AM PST · December 1, 2026”（= 北京 12-02 01:45） | 引 AWS 芯片副总裁 Ron Diamant：“We also have turbo mode that achieves more than a 2,000 output tokens per second — 2,200 output tokens per second. That’s an insane speed”；正文未写 “limited preview” 与价格待定。同文：“it’s a little unclear how easy that will be to do at first” |
| WIRED（Will Knight） | Amazon Says Its Open-Weight Ergo AI Model Is the ‘Most Capable’ to Date | https://www.wired.com/story/amazon-says-its-open-weight-ergo-ai-model-is-the-most-capable-to-date/ | 页面 “Dec 1, 2026 12:35 PM”（时区未标）；元数据 17:35:16Z | “Amazon released several benchmark scores that showed Ergo to be either the top or second-best open-weight model after China-based Moonshot AI’s Kimi.”；“On one public benchmark that scores a model’s ability to write code, Amazon says Ergo is 10 percent cheaper to run than Kimi K3.1 Pro and costs a tenth of Claude Opus 5.5.”（官方稿里该 10% 来自内部 FMR-Bench AI SWE，不是公开基准；官方稿未给对 Opus 5.5 的成本比，此处无法在官方稿核到）；“Amazon says Ergo runs at 2,200 output tokens per second, about 5.5 times the standard speed” |
| CNBC（Jordan Novet） | AWS releases open-weight Ergo AI model after China crackdown reports（页面 H1；链接标题 “Amazon releases open-weight AI model as potential China crackdown looms”） | https://www.cnbc.com/2026/12/01/aws-ergo-open-weight-ai-model.html | “Published Tue, Dec 1 2026 12:45 PM EST”（= 北京 12-02 01:45） | “People can download and modify Ergo's weights from startup Hugging Face under a free license and incorporate the model into commercial products.”（未提第 3 条）；“Amazon is also testing a high-speed option for Ergo” |
| 量子位（十三，中文） | 刚刚，「云计算一哥」首个开源大模型发布！有美版DeepSeek那味儿了 | https://www.qbitai.com/2026/12/514404.html | “2026-12-02 14:22:10”（页面，北京时间） | 页面标签行 “万亿参数，2200 Token/s”；“在开启Turbo模式之后，速度还能再往上翻将近5倍”（全文无 “有限预览”）；“Ergo全部拿下了参评美国开放权重模型的第一名” 与 “两项测试中均拿下了参评模型中的第二名，仅次于Kimi K3.1 Pro”（二者都写了）；全文未提第 3 条许可门槛 |
| 财新网（杜知航） | 亚马逊发布1.1万亿参数开源模型 称比Kimi K3更有性价比 | https://www.caixin.com/2026-12-02/102510718.html | “2026年12月02日 08:24” | 引 Matt Garman：“我知道很多人一直在期待一款美国自研的优秀开放权重模型，现在有了。”（财新原稿正文只取到开头部分，全文未逐段核对） |
| TechNews 科技新报 | 亞馬遜發表 1.1 兆參數開放權重模型 Ergo，低成本、推動企業 Agent | https://technews.tw/2026/12/02/aws-introduces-amazon-ergo/ | 2026-12-02（搜索摘要，未取全文） | 仅作线索 |
| PANews | 亚马逊推出开源权重模型 Ergo，并发布 Trainium 3SR | https://www.panewslab.com/zh/articles/01a232dd-1f82-73c3-9dc8-11730ec6925f | 12 月 2 日 | “权重按 Amazon Ergo Open-Weights License 免费提供，可用于运行、微调、修改、再分发及商用（须遵守可接受使用政策）”（同样只提 AUP） |

“亚马逊开源最强模型”“全面开源”类中文标题：本次检索没有找到字面如此的标题；找到的中文稿里最接近的是量子位标题的 “首个开源大模型” 与 “有美版DeepSeek那味儿”，英文侧是 Wired 标题里的 “‘Most Capable’ to Date”（引号内为 Amazon 高管 Peter DeSantis 的原话 “We think this is the most capable open-weight model on day one”）。其余中文稿取证不全（见捕获日志的未覆盖项）。

## 六、扫描说法勘误

| 扫描说法 | 查证 | 结论 |
|---|---|---|
| ChatGPT：AA 综合指数 38、每任务 1.67 美元 | AA 模型页：38；$1.67 per task | 属实；注意 AA 另给 “#2 / 35”（同类开放权重大模型内排名），总榜 129 个模型，榜首 65（Claude Fable 5.2 Max） |
| ChatGPT：Turbo 跑在 Trainium3SR | 官方稿：“Ergo can also run on Trainium3SR, which pairs Trainium3 with a specialized SRAM-based chip” | 属实 |
| WorkBuddy：AA 第 10 | AA 模型页写 “#2 / 35”；总榜精选表里 Ergo 位于第 16 行；未找到“第 10”的出处 | 未找到一手来源（与读取到的页面不符） |
| WorkBuddy：“1.71 亿 token 冗余” | AA 页面：“it generated 171M tokens, which is very verbose in comparison to the median of 107M”，指 Intelligence Index 评测中产生的输出 token 数 | 数字属实（171M = 1.71 亿 token）；“冗余”为 AA 的 verbose 评价，口径是 AA 评测总输出量，不是对用户的浪费量 |
| 主执行方：基准表列对应 | 渲染页逐格核对 | 与主执行方读出的 Ergo vs Kimi 全部数值一致，无不符 |
| 主执行方：ChatGPT 扫描只提附录 A、漏了第 3、4 条 | 许可证原文存在第 3、4 条与附录 A | 属实 |
| 主执行方已知情况：“first or second among all the open-weights models we compare against” | AWS 产品页给出更窄的口径 “ranks first on four of those seven benchmarks” | 两句都存在；后一句是产品页自己的更具体说法，不算勘误但应并列 |
| 主执行方：价格 $1/$3 | Bedrock 模型卡：Global CRIS $1.00/$3.00；US CRIS $1.10/$3.30 | 官方稿的价格只对应 Global；补充 US 价 |
| 主执行方：HN 1651 分/645 评 | 23:46 读 1668 分/653 评 | 随时间增长，非错误 |
| 主执行方：Kimi K3.1 Pro 为 “中国开放模型” | 页内未写；Wired：“China-based Moonshot AI’s Kimi” | 有 L4 出处 |

## 七、对读者

- 在 Bedrock 上用：价格 $1 / $3 / 缓存读 $0.03（每百万 token，Global 跨区推理）；US 跨区推理 $1.10 / $3.30 / $0.033；Standard、Flex、Batch 同价；不支持 In-Region；模型 ID amazon.ergo-1.0、us.amazon.ergo-1.0、global.amazon.ergo-1.0。出处：Bedrock 模型卡。Bedrock 不提供中国区。出处：AWS What’s New。
- 数据处理：Bedrock 上 “zero data retention”，提示与输出不用于训练（“subject to automated abuse detection”，What’s New）；自托管者自己负责 “protecting their own runtime data”。出处：官方稿、What’s New。
- 在编码工具里用：官方稿写 “Works with Claude Code, Codex, OpenCode, and Kiro”；Kiro “today”。出处：官方稿。
- 自己下载运行：权重在 Hugging Face（MXFP4 626 GB / MXFP8 1.17 TB / BF16 2.22 TB）；SGLang 文档给的 MXFP4 最小 NVIDIA 配置为 4× GB300 或 8× Vera Rubin / B300 / B200 / GB200 或 2× DGX Station（host-backed）；官方未给消费级电脑方案。出处：HF README、SGLang 文档。
- 许可：免费、可商用、可修改、可再分发；第 3 条只约束 “Model as a Service business” 且自身及关联方总收入超 2000 万美元者（须与亚马逊另签书面协议才能把 Ergo 作为 MaaS 对外提供）；内部使用、研究、作为自家产品的组件不受第 3 条约束；第 4 条禁止用其重建训练数据；附录 A 含 18 岁以下不适用、禁止规避亚马逊设置的安全措施。出处：LICENSE.md。个人开发者与多数公司（非 MaaS 业务）按原文不受第 3 条约束。
- 模型本身：只能处理文本，不读图；总是推理（无法关闭推理）；官方自述通用知识与科学推理基准相对较弱。出处：HF README。
- Turbo（2200 tok/s）：仅 limited preview，价格未公布，申请方式官方未写。出处：官方稿。
