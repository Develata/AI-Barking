# 1203 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。主执行方：Claude（Opus 5.5）。取证子代理：A、B 组 Claude Sonnet 5.5，C 组 Claude Haiku 5.5（与主执行方同家族，故反向核验须由异家族复核方逐行核对清单与存档）。主执行方抽查：HF 模型卡原文（`a-hf-modelcard-raw.txt`）、HF API safetensors 总数（主执行方 12-05 01:0x 另行 curl 复核为 56,823,261,843）、阿里云百炼页与 Qwen Cloud 页“总参”句、Unsloth“18GB”原句、Mistral 官方博客全文与论文第 995–1003、1600–1612、2240–2262、180–188 行。

**级别写法**：千问 HF 模型卡与仓库元数据、Qwen Cloud 页、阿里云百炼帮助页、Mistral 官方博客与论文（arXiv 2612.04257，Mistral 自家预印本）、C 组各公司官方页为 L1；Hugging Face 官方博客为合作发布方 L1（非千问本身）；Unsloth 文档为第三方量化发布方原话（正文署名“Unsloth 称”，其精度数字为其自测）；IT之家为 L4/L5 转述，仅支持“IT之家转述官方称”的归属。

## 一、千问：名叫35B，权重568亿（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：千问称总参数350亿，权重有568亿 | L1 | ✅ | 说法：Qwen Cloud 页 `a-qwencloud-model.txt:32` “a total of 35 billion parameters”（图 `09-qwencloud-35b-total.png`；模型卡称 Qwen Cloud 为 “the official Qwen API service”）；阿里云百炼页 `a-media-aliyun-help.txt:62`“总参数 350 亿”。实际：`a-hf-api.json` safetensors `"total":56823261843` | 568 亿 = 56,823,261,843 四舍五入；含视觉编码器约 4.5 亿（`a-param-math-output.txt`） |
| 省流：千问开源新模型 Qwen4-35B-A3B，官方页称总参数350亿；模型卡另列200亿 n-gram 表，仓库权重实有568亿参数 | L1 | ✅ | 同上；模型卡 `a-hf-modelcard-raw.txt`“35B with 3B activated, plus 20B n-gram embedding and 2B MTP” | “官方页”= Qwen Cloud（千问官方 API 服务） |
| 12月4日，千问在 Hugging Face 开源 Qwen4-35B-A3B，模型权重采用 Apache-2.0 许可 | L1 | ✅ | 千问官方仓库 `a-qwen4-github-readme.txt:50`“2026-12-04: Qwen4-35B-A3B is now available on Hugging Face Hub and ModelScope”；模型卡 front matter `license: apache-2.0` | 官方未给时刻（qwen.ai 博客页空白，`evidence-a.md` A1-6）；HN 50755448 12-04 10:12:12 为旁证 |
| 模型卡写：主干350亿参数，另列200亿 n-gram 表和20亿 MTP 模块 | L1 | ✅ | `a-hf-modelcard-raw.txt`（图 `01-qwen4-modelcard-params.png`）“35B with 3B activated, plus 20B n-gram embedding and 2B MTP” | “主干”一词依 HF 合作博客 “~35B main parameters”（L3，`a-hf-blog-qwen4.txt:200`）与千问 Qwen4-Max 博客“主干参数”口径（L1）；数字依千问模型卡（L1）；第一轮反向核验 SHOULD_FIX 后删“三项另算” |
| 仓库权重实有568亿参数，原版文件约113.6 GB | L1 | ✅ | `a-hf-api.json` total 56,823,261,843；`a-hf-index.txt` `"total_size": 113646523896.0`；33 片文件和 113,646,722,552 字节 | 原版 = 官方 BF16 权重；113,646,722,552 为 `a-hf-tree.json` 33 片文件大小之和（index 的 113,646,523,896 为张量数据大小）；GB = 10^9 字节，截一位 |
| 对你：想在自己电脑上跑，可选第三方压缩版，Unsloth 的3比特档两片量化权重共28.7 GB，n-gram 表可放固态硬盘 | L1（Unsloth） | ✅ | `a-unsloth-gguf-tree-rec.json` UD-IQ3_XXS：主文件 17.2 GB + engram 表 11.5 GB = 28,735,222,048 字节；`a-unsloth-docs.txt:223` “with 20GB engram on SSD”；“Engram offloads to SSD”（`a-unsloth-gguf-readme.txt:28`） | “压缩版”= 量化版；两片不含视觉投影文件（`a-unsloth-docs.txt:461,471–473`）；第一轮 BLOCKER 2 / SHOULD_FIX 后删“18GB 内存可跑”与“App 或接口不受影响”；第二轮 SHOULD_FIX 5 后改“两片量化权重”“固态硬盘” |
| 吠点①：千问云服务页与阿里云百炼页称总参数350亿 | L1 | ✅ | `a-qwencloud-model.txt:32`、`a-media-aliyun-help.txt:62` | 百炼页页面时间未核 |
| 吠点①：模型卡自己另列200亿 n-gram 表与20亿 MTP 模块，仓库权重实有568亿参数，原版文件约113.6 GB | L1 | ✅ | 同上 | |
| 吠点②：Unsloth 页首称3比特版 18GB 内存可跑，表文件放固态硬盘 | L1（Unsloth） | ✅ | `a-unsloth-docs.txt:223` “3-bit GGUFs run on 18GB RAM, with 20GB engram on SSD.”（图 `06-qwen4-unsloth-intro.png`） | 第二轮 BLOCKER 1 后补 SSD 条件；页首写 20GB，该档实际表文件 11.5 GB，正文不写数 |
| 吠点②：其配置页建议总内存 18GB 时用该档加短上下文，该档在其四项题集自测准确率94.8%，BF16 原版95.3% | L1（Unsloth 自测） | ✅ | `a-unsloth-docs.txt:247` “For 18 GB total memory, try 3-bit UD-IQ3_XXS with a short context.”（图 `03-qwen4-gguf-sizes.png`）；量化表 `a-unsloth-docs.txt:1077–1091` UD-IQ3_XXS “94.8% (-0.5)”，列名 “Accuracy (vs BF16)”；题集 `:795` “GSM8K, MATH-500, CRUXEval-O and MMLU-Pro … 300 questions with four samples per question” | 第一轮 SHOULD_FIX 后删 IT之家转述半句；第二轮 BLOCKER 2 后删“1比特档低5.8个点”（同表 UD-IQ1_M 为 93.4% (-1.9)，`:957–971`），并写明“该档”与绝对值 |

读者稿检查后删去的吠点：模型卡 “3B activated” 与 HF 博客 “~3.8B active parameters per token” 口径不一（`a-hf-blog-qwen4.txt:200`）；读者称看不出这 8 亿差别会改变什么。

## 二、Mistral：发撞车仿真模型（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：Mistral 发撞车仿真模型 Crashtral，称几秒出预测；训练与对照都是电脑仿真，论文称首版还不是量产工具 | L1 | ✅ | 博客 `b-blog.txt` “predicts in seconds how a vehicle structure deforms”；论文 `b-paper-pdf.txt:183–184` “not yet a production tool”；`:1377–1378` | |
| 北京时间12月3日晚，Mistral 公布 Crashtral 预览：先用8款车型的约4万次电脑撞车仿真训练，再预测正面撞墙时车身怎么变形 | L1 | ✅ | 官方社媒帖 12-03 22:02:31（`evidence-b.md`，fxtwitter `created_timestamp`）；论文表 6 `b-paper-pdf.txt:2351` “Training simulations 39,824 (8 vehicles)”；博客 “Pre-trained on 40,000 full-vehicle crash simulations across eight vehicles”（生成量另写 “more than 40,000”）；博客 `b-blog.txt:193` “is available as an early preview”；“predicts a vehicle's full crash trajectory in a frontal impact scenario” | 第一轮 BLOCKER 1：原写“4万多次”，训练实为 39,824 次，改“约4万次”；博客页无时刻；“撞墙”依论文 `:2258` |
| 官方称，用一辆没见过的皮卡的仿真微调，按拟合曲线估算，位移误差降到4%只需44次，只练过一款车的最好模型要108次 | L1 | ✅ | 博客 “On an unseen truck, a model pre-trained on eight vehicles needed 44 simulations to reach the target accuracy, compared with 108 for the best model pre-trained on a single vehicle.”（图 `14-crashtral-44-108.png`）；论文 `b-paper-pdf.txt:1065–1067` 新车为 Pickup 3、目标为相对位移误差 4%；`:974` “read off the fitted trends” | 同页图对“从头训练”写约 1,200（外推）；该实验为 358M 的 M 号模型 |
| 对你：普通人可在官方博客的在线演示里选车型、改设计看预测 | L1 | ✅ | 博客 “Compare with classical simulations: pick a vehicle and compare Crashtral's prediction with the reference finite element simulation.”“Customize a vehicle: adjust its design and explore Crashtral's prediction for your variant.” | 第一轮 SHOULD_FIX 后删“只能” |
| 对你：官方计划2027年1月在 Hugging Face 开放权重，并称验证与认证仍靠传统仿真、实车测试和工程师签字 | L1 | ✅ | 博客 “This model preview will be released with open weights on Hugging Face in January 2027.”；“Conventional simulation, physical testing, and engineering sign-off remain the basis for validation and certification.”（图 `19-crashtral-validation.png`） | 许可未公布 |
| 吠点①：官方称几秒内预测车身变形，未写网格大小与硬件 | L1 | ✅ | 博客 Summary “It predicts in seconds how a vehicle structure deforms in a frontal impact”（`b-blog.txt:193`） | 博客全文未给“几秒”对应的网格规模与硬件（主执行方通读） |
| 吠点①：论文称量产车模型超2000万节点，其自测中号模型在2000万节点上单张 H200 显卡算一帧约9秒，一次撞击40帧估算约6分钟 | L1 | ✅ | `b-paper-pdf.txt:188` “(12M nodes, against >20M in production)”；`:1000–1003` “On one H200, a forward pass that predicts one frame of a 20M-node mesh takes 9 s … A full 200 ms crash, which is 40 frames, therefore takes about 6 min on 20M nodes”（图 `17c-paper-inference-time.png`） | 中号 = M 号模型（`:1046–1047` 图 12b “Time for one model pass … of the M model”）；6 分钟由单帧推算；第一轮、第二轮 SHOULD_FIX 后拆开实测与估算并补型号 |
| 吠点②：论文称比对的是仿真结果、不是实车测试，首版“还不是量产工具” | L1 | ✅ | `b-paper-pdf.txt:1377–1378` “compare against FE simulations, whose base models were tuned to match physical tests, rather than against the tests themselves.”（图 `17d-paper-vs-fe-not-tests.png`）；`:182–184` “This first release has a deliberately narrow scope and is not yet a production tool”（图 `22-paper-positioning.png`） | |
| 吠点②：车型是1996至2020年的公开模型，无电动车，只测时速约56公里正撞刚性墙一种情况 | L1 | ✅ | `b-paper-pdf.txt:2247` “public models of vehicles from model years 1996 to 2020”；`:2252` “No electric vehicles.”；`:2258` “All simulations are frontal impacts into a rigid wall at 35 mph.”（图 `23-paper-limitations.png`） | 35 mph ≈ 56.3 km/h |

读者稿检查后删去的吠点：博客称三项乘员指标误差比最强基线低 14%/23%/19%，OLC 相对误差 0.70% 对 0.82%（图 `15-crashtral-holdout.png`）。

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| Axel Labs 自测：单张4090加468GiB 内存跑748B 模型 | L1 | ✅ | `c-c1-axel.txt` “with a single active 24 GB RTX 4090 and one AMD EPYC 9534 CPU socket”；“used 468.1 GiB of resident host RAM” | 同机另三张卡闲置；厂商自测；页面标 12-03 |
| Tailscale：两端均1.106起自动加后量子混合握手，旧版回退 | L1 | ✅ | `c-c2-tailscale.txt` “Two devices that run version 1.106 or later automatically use a hybrid handshake”；“If either device runs an earlier version, the connection falls back to the standard WireGuard handshake.” | 博客 12-03；不含身份认证；changelog（`c-c2-tailscale-changelog.txt`）称 1.106.0–1.106.2 为测试候选版，正式版 1.106.3 于 12-02 发布 |
| OpenEuroLLM 发 Prelude-9B 基座，公开检查点与训练日志 | L1 | ✅ | `c-c3-openeurollm.txt` “a dense, text-only base model”；“pre-anneal and post-anneal checkpoints (instruct pending), intermediate checkpoints, the training data, the training configuration and code, W&B training logs” | 指令版未发；退火阶段数据仍在打包 |
| Meta 称 AI 辅助分析 AEGIS-128L，本次完整10轮未找到攻击 | L1 | ✅ | `c-c6-meta-aegis.txt` “The full 10-round cipher came through the campaign with no cryptanalytic finding against it” | 第一轮 SHOULD_FIX 后加“本次”；简化轮：4 轮可观测结果为测量、Gueron 证明待发，6 轮内部结果“carries our proof” |
| MiniMax-M4 开 API，总参2.74万亿，权重称待安全评估后开源 | L1 | ✅ | `c-c8-minimax-blog.txt` “2.74 trillion total parameters”；“API pricing is $0.80 per million input tokens…”；“Following the completion of internal and third-party safety evaluations, we will continue to open-source the model weights. We hope to complete this within the next few weeks.” | 发布时刻未定（仓库 12-03 15:05 创建） |

不收：OpenAI 营收（CNBC 转述 WSJ，原报道付费墙未读，第一轮 SHOULD_FIX 后撤下）；Raschka 开放权重落后天数（个人博客自算，级别存疑）；Anthropic 可解释性优先级（HN 1 分，热度不足）。

## 四、批注译注

批注底图的原始截图均捕获于北京时间 2026-12-05 00:48–01:10（`capture-log-a.md`、`capture-log-b.md`），页脚存档日期记 2026-12-05。

| 批注 · 译注 | 原句 | 印图译注 | 结果 | 备注 |
|---|---|---|---|---|
| qwencloud-total ① | a total of 35 billion parameters | 总参数 350 亿。 | ✅ | 底图 `qwencloud-total-raw.png` = `09-qwencloud-35b-total.png`；rects |
| qwen4-params ① | Number of Parameters: 35B with 3B activated, plus 20B n-gram embedding and 2B MTP | 参数量：350 亿，其中激活 30 亿；另加 200 亿 n-gram 嵌入与 20 亿 MTP。 | ✅ | 底图 `qwen4-params-raw.png` 裁自 `01-qwen4-modelcard-params.png` [0,0,900,900]；rects |
| unsloth-req ① | 3-bit GGUFs run on 18GB RAM, with 20GB engram on SSD. | 页首：3 比特 GGUF 可在 18GB 内存上运行，另有 20GB 的 engram（n-gram 表）放在固态硬盘上。 | ✅ | 底图 `unsloth-req-raw.png` = `06` [0,320,1400,535] 叠 `03` [0,0,1400,380]，页脚注明两段拼接；视觉复核 BLOCKER 后高亮与译注补 SSD 条件 |
| unsloth-req ② | For 18 GB total memory, try 3-bit UD-IQ3_XXS with a short context. | 配置要求：总内存 18 GB 时，试 3 比特 UD-IQ3_XXS 档，并用短上下文。 | ✅ | 第一轮 BLOCKER 2 后改截 Requirements 段 |
| crashtral-44-108 ① | On an unseen truck, a model pre-trained on eight vehicles needed 44 simulations to reach the target accuracy, compared with 108 for the best model pre-trained on a single vehicle. | 在一辆没见过的卡车上，用 8 款车预训练的模型需 44 次仿真达到目标精度，只用单一车型预训练的最好模型需 108 次。 | ✅ | 底图 `crashtral-44-108-raw.png` 裁自 `14` [0,1300,1400,1740]；rects |
| crashtral-runtime ① | On one H200, a forward pass that predicts one frame of a 20M-node mesh takes 9 s. | 在一张 H200 上，一次前向推理预测 2000 万节点网格的一帧需 9 秒。 | ✅ | 底图 `crashtral-runtime-raw.png` 裁自 `17c` [225,0,1135,112]；OCR |
| crashtral-runtime ② | A full 200 ms crash, which is 40 frames, therefore takes about 6 min on 20M nodes | 一次 200 毫秒的碰撞共 40 帧，按同一张 H200 上的单帧耗时估算，2000 万节点约需 6 分钟。 | ✅ | OCR |
| crashtral-scope ① | compare against FE simulations, whose base models were tuned to match physical tests, rather than against the tests themselves | 我们比对的是有限元仿真（其基础模型按实车测试调校过），而不是实车测试本身。 | ✅ | 底图 `crashtral-scope-raw.png` = `17d` 与 `23` 各裁 [225,0,1135,…] 后上下拼接；OCR |
| crashtral-scope ② | no electric vehicles | 没有电动车。 | ✅ | OCR |
| crashtral-scope ③ | All simulations share a single load case | 所有仿真只有同一种工况。 | ✅ | OCR |
| crashtral-validation ① | Conventional simulation, physical testing, and engineering sign-off remain the basis for validation and certification. | 传统仿真、实车测试与工程师签字仍是验证与认证的依据。 | ✅ | 底图 `crashtral-validation-raw.png` = `19-crashtral-validation.png`；rects；图题改“验证与认证依据” |

## 五、复核记录

### 读者稿检查（GPT，`gpt-6.2-sol`）

报告与逐条采纳见 `style-review.md`。标题由 #1 改为 #8，两主帖各删一条吠点，术语改说人话。

### 反向核验第一轮（GPT，Codex `gpt-6.2-sol` medium，`--search`，只读）

审的是读者稿检查前后交替中的稿件（报告注明以最后读到的版本为准）。

| 意见 | 判断 | 处理 |
|---|---|---|
| BLOCKER 1：训练仿真论文表 6 为 39,824 次，正文“4万多次” | 采纳（`b-paper-pdf.txt:2348` 核实） | 改“约4万次”，清单补精确数 |
| BLOCKER 2：18GB 丢短上下文条件，批注 20GB 易误读 | 采纳（`a-unsloth-docs.txt:223、247` 核实） | “对你”删 18GB，吠点②写明短上下文；批注改为页首句 + Requirements 段，20GB 不高亮 |
| SHOULD_FIX：“三项另算”超出模型卡 | 采纳 | 改“另列” |
| SHOULD_FIX：“可免费商用”未入表，发布日用社区旁证 | 采纳 | 改“模型权重采用 Apache-2.0 许可”；存档千问官方仓库 README（`a-qwen4-github-readme.txt:50`，2026-12-04 条目） |
| SHOULD_FIX：“App 或接口不受影响”无依据 | 采纳 | 删 |
| SHOULD_FIX：IT之家半句署名过实、与 Unsloth 口径不构成纠正 | 采纳 | 删 IT之家半句，吠点②改为 Unsloth 页首说法 vs 其配置要求与自测 |
| SHOULD_FIX：44 对 108 丢达标门槛 | 采纳 | 补“在一辆没见过的测试卡车上达到目标精度”；清单注 4% 相对位移误差 |
| SHOULD_FIX：“只能”无依据，权重为计划 | 采纳 | 删“只能”，改“官方计划2027年1月…开放权重” |
| SHOULD_FIX：单帧实测与整段估算混写 | 采纳 | 改为“算一帧约9秒，一次撞击40帧估算约6分钟”，“量产车级别”改为“论文称量产车模型超2000万节点” |
| SHOULD_FIX：营收转述丢时点与原报道者 | 采纳 | 撤下该条，速览余 7 条 |
| SHOULD_FIX：Meta 阴性结果限定本次分析 | 采纳 | 加“本次” |
| SHOULD_FIX：事实清单落后、缺批注译注 | 采纳 | 一、二节按现稿重写，补第四节 |
| NEEDS_VERIFICATION：配图 README 缺、截图未验收 | 采纳 | 补 `images/README.md`，交视觉复核 |
| NEEDS_VERIFICATION：发布时刻与部分网页未能在线复读 | 记录 | 时刻按现有存档写，官方未给的已注明 |

### 反向核验第二轮（GPT，Codex `gpt-6.2-sol` medium，`--search`，只读）

| 意见 | 判断 | 处理 |
|---|---|---|
| BLOCKER 1：18GB 说法缺 SSD 条件 | 采纳（`a-unsloth-docs.txt:223` 核实） | 吠点②补“表文件放固态硬盘”；批注①高亮与译注补全句 |
| BLOCKER 2：“1比特档低5.8个点”有同表反例（UD-IQ1_M −1.9） | 采纳（`a-unsloth-docs.txt:957–971` 核实） | 删 1 比特半句，写“该档自测准确率94.8%，比 BF16 原版低0.5个点” |
| SHOULD_FIX 3：44 对 108 缺微调、拟合与门槛 | 采纳 | 改“用一辆没见过的皮卡的仿真微调，按拟合曲线估算，位移误差降到4%只需44次” |
| SHOULD_FIX 4：预览状态与耗时条件 | 采纳 | “发布”改“公布…预览”；吠点①补“未写网格大小与硬件”“其自测中号模型”；批注②译注写明按单帧估算 |
| SHOULD_FIX 5：“两片下载”“硬盘” | 采纳 | 改“两片量化权重”“固态硬盘” |
| SHOULD_FIX 6：验证批注图题 | 采纳 | 改“Mistral 官方博客 · 验证与认证依据” |
| SHOULD_FIX 7：引文行号与口径 | 部分采纳 | 39,824 改 `:2351`、量产网格 `:188`、拟合 `:974`、文件大小来源改 `a-hf-tree.json`；“约350亿主干”的 HF 博客级别：HF 为千问合作发布方，本表正文依据为千问模型卡原文（L1），HF 博客只作口径旁证，不改级别 |
| NICE_TO_HAVE 8：Tailscale 补“建隧道时” | 不采纳 | 卡片与官方博客一致，字数已近上限；清单备注已写正式版 1.106.3 |
| NEEDS_VERIFICATION 9：首次公开时点 | 采纳措辞 | 千问写 12 月 4 日开源（官方 README 条目），Mistral 写“公布…预览” |

### 视觉复核第一轮（GPT，Codex `gpt-6.2-sol` medium，只读，22 张图）

| 意见 | 判断 | 处理 |
|---|---|---|
| BLOCKER：`07-unsloth-req` 译注①与吠点②漏 SSD 条件 | 采纳 | 与反向第二轮 BLOCKER 1 同改，已重渲 |
| SHOULD_FIX：事件卡 44/108 缺“按拟合曲线估算” | 采纳 | 正文与事件卡补 |
| SHOULD_FIX：`11-crashtral-runtime` 译注 | 采纳 | ①补“一次前向推理”，②改“按同一张 H200 上的单帧耗时估算” |
| SHOULD_FIX：`12-crashtral-scope` ③圆点位置 | 不采纳 | 圆点由工具按高亮首行定位，③高亮首行即“All simulations share a single”所在行，未错位 |
| SHOULD_FIX：拼接图页脚写“原图未改” | 采纳 | `07`、`12` 页脚来源改“原文两段截图拼接” |
| SHOULD_FIX：`11`、`12` 英文偏小 | 记录 | 底图已裁至正文宽 910 px（复核时为新版），不再放大 |
| SHOULD_FIX：封面全选排序 | 记录 | 配图说明已写先单选竖版、再选横版 |
| NICE_TO_HAVE：`05` 高亮扫进破折号、`07` ②漏句号 | 采纳 | 调整 rects 后重渲 |
| NICE_TO_HAVE：“工程签字” | 采纳 | 译注改“工程师签字” |
| NICE_TO_HAVE：型号与 n-gram 折行 | 不采纳 | 版面由模板自动折行，字形完整 |

视觉返修只改措辞、高亮与页脚，主执行方逐张打开核对（`07`、`11`、`13` 重渲后已看），不再送视觉第二轮；事实改动送反向第三轮短审。

### 反向核验第三轮（GPT，Codex `gpt-6.2-sol` medium，`--search`，只读；短审第二轮改动）

结论 PASS、无 BLOCKER。SHOULD_FIX 均为措辞，主执行方对照清单自查后改，不再送审：吠点②改“其配置页建议总内存 18GB 时用该档加短上下文，该档在其四项题集自测准确率94.8%，BF16 原版95.3%”（`a-unsloth-docs.txt:247,795,1091`）；44/108 改“位移误差降到4%”（论文 `:1065–1067`，博客 108 为同一拟合口径下的单车型预训练对照），批注图题补“同一皮卡微调、按曲线估算”。NICE_TO_HAVE：主干口径分级、Tailscale 正式版、配图说明 §7 出处均已补。反向核验共三轮、视觉复核一轮。
