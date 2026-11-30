# 1129 期 C 组（速览）事实清单

取证时间：2026-11-30 23:05–23:30（北京时间，UTC+8）。时间一律北京时间，括号内为原时区。存档文件均在 `docs/2611/1129/sources/`，前缀 `c-`。HTML 原件只存本地，txt/json 入库。热度由 `barking heat` 取得（HN 与 Reddit），取到的写“分/评/发帖时刻（北京时间）”；Reddit 搜索被登录墙拦截（响应为登录页），全部失败，见 `capture-log-c.md`，因此 Reddit 热度一律“未取到”。

级别说明：arXiv 摘要页与作者自有页按 L1（作者本人发布的一手文本，非同行评审）；公司新闻稿 L1；GitHub 仓库按其自述归属记 L1，归属存疑处单列。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C1 | 部分支持 | “Qwen-Audio-Jev turns audio, a natural-language question, and an explicit answer space into a structured decision. A dedicated decision head returns probabilities or a rating in one question-conditioned forward pass, without autoregressive answer generation or free-text answer parsing.” 代码 MIT；权重许可原文未能核到（见下）。 | GitHub 仓库 `https://github.com/QwenAudio/Qwen-Audio-Jev`：`c-c1-gh-repo.html/.txt`、`c-c1-gh-api-repo.json`、`c-c1-readme.md`、`c-c1-docs-huggingface.md`、`c-c1-commits.tsv`；组织页 `c-c1-gh-api-org.json`；论文 `https://arxiv.org/abs/2610.21614`：`c-c1-arxiv-v1-abs.*`、`c-c1-arxiv-v1-html.*`、`c-c1-arxiv-html.*`（v2）、`c-c1-arxiv-2610.21614.*`；演示页 `https://qwenaudio.github.io/qwen-audio-jev/`：`c-c1-demo-page.*`；HF 页 `c-c1-hf-model.html`（HTTP 401）、`c-c1-hf-model-opencli.json`（浏览器 404）、`c-c1-hf-user-goodwin71.*`、`c-c1-hf-funaudiollm-models.json`；媒体 `c-c1-pandaily.html`、`c-c1-aiaffairs.*`、`c-c1-iamag.*` | GitHub 仓库 created_at 2026-11-29T15:18:00Z（11-29 23:18），首个提交 2026-11-29T17:59:48Z（11-30 01:59），README 更新 2026-11-30T11:26:29Z（19:26）；论文 arXiv v1 2026-10-15 09:59:07 UTC（10-15 17:59:07），v2 2026-10-22 02:34:31 UTC（10-22 10:34:31） | 仓库与论文 L1（归属存疑，见下）；媒体 L4/L5 |

C1 细节：

- 代码许可：仓库 LICENSE 为 MIT（GitHub API `license.spdx_id = MIT`，LICENSE 文件首行 “MIT License / Copyright (c) 2026 Qwen-Audio-Jev Contributors”）；THIRD_PARTY_NOTICES 写 “application code and modifications, distributed under the [MIT License](LICENSE)”，并说明上游代码保留各自许可。
- 权重许可：**未能在一手页面核到**。README 与 `docs/huggingface.md` 指向 `huggingface.co/goodwin71/Qwen-Audio-Jev-Base` 与 `-Tiny`；匿名 curl 取该页与 HF API 均为 HTTP 401，已登录会话的浏览器打开为 “404 – Hugging Face”（`c-c1-hf-model-opencli.json`）。`goodwin71` 的 HF 用户页显示 “Qing Gu”，“models 0 / None public yet”，所属组织 FunAudioLLM；HF API 对该作者返回空列表。因此权重当前对匿名用户不可见（私有、已删或未公开，原因未知）。扫描称“权重 CC BY-NC-SA 4.0 禁商用”：只在一次网页搜索摘要中出现（称模型卡写 “licensed under CC BY-NC-SA 4.0”），我无法打开模型卡核对，**不引用，状态：未核实**。媒体的说法相反：Pandaily 页面元描述 “Qwen-Audio-Jev code, demos and decision-only weights arrived on November 29 under an MIT license, with checkpoints hosted on the Hugging Face account goodwin71.”（`c-c1-pandaily.html`，页面正文为前端渲染，只取到元描述）；AI Affairs（11-30 08:40 +04，即 12:40）转述同一说法并写 “The downloadable weights omit the component used to generate text. They are hosted on the Hugging Face account goodwin71 rather than the official Qwen organisation account.”。两种说法冲突，均不能以一手核实，不得写入正文。
- 权重托管：属实，README 的徽章与 `docs/huggingface.md` 的下载表均指向 goodwin71；goodwin71 即论文作者之一 Qing Gu（arXiv 作者列表含 Qing Gu；GitHub 首位 README 更新提交者也是 Qing Gu）。
- QwenAudio 组织与阿里关系：GitHub 组织 QwenAudio 简介 “Open-source speech and audio language models from the QwenAudio Team（千问语音团队）”，博客链接 `https://www.funasr.com`，`is_verified: false`（GitHub 未验证域名）；演示页页脚 “Alibaba · Qwen Audio”；HF 组织 FunAudioLLM 的显示名为 “QwenAudio”，所列模型多为 FunASR 系（Apache-2.0 为主）。论文基座为 “Qwen-Audio-3.1-ASR-Flash-Next”。**未找到阿里或通义千问官方渠道（官网、官方 HF 组织 Qwen、官方社媒）宣布 Qwen-Audio-Jev 的页面**：搜索中文关键词只命中 Qwen-Audio-3.1-Live 等其他发布，未命中 Jev。官方背书状态：未找到。
- “约 20 倍提速”：**只出现在 arXiv v1 摘要**，原句 “Compared with the original Qwen-Audio-3.1-ASR-Flash-Next, Qwen-Audio-Jev achieves an approximately 20x inference speedup.”（`c-c1-arxiv-v1-abs.txt`，v1 2026-10-15）；v2（2026-10-22，当前版本）摘要与正文均已无此句，v2 摘要同时改了数字（MMAU 78.40%、MMSU 83.14%，v1 为 78.70%、84.06%）。仓库 README、演示页、论文 v2 中没有 20 倍。IAMAG（2026-10-16）称 “Tests highlight an acceleration of approximately 20x compared to the base model”，是对 v1 的转述。写入时须注明基线是自家基座模型的自回归生成且来自已被删除的 v1 摘要，或不写。
- “160ms”：README 原句 “Compact Tiny supports both full-clip inference and streaming decisions at 160 ms audio steps.” 与 “Speech activity probability and rolling SNR levels, updated every 160 ms”；是 Tiny 模型的流式决策更新间隔，不是延迟。Base 不支持流式（README 表：Base 流式为 “—”）。
- 规模：Base 为 Qwen3.5-35B-A3B MoE（约 35B 总参、约 3B 激活，音频编码器约 636M）；Tiny 为 Qwen3.5-0.8B（音频编码器约 160M）。README：“Each checkpoint must be a complete local HF Jev directory”。

C1 能改变含义的限定词原句：“Qwen-Audio-Jev-Base … General-purpose audio decisions”；“Both variants use decision-only checkpoints containing the audio encoder, …”（权重不含文本生成部分，不能自由生成文字）；“It replays recorded outputs from the interactive audio demo; setup timing is illustrative.”（README 对演示动图的说明）。

热度：HN 查询 “Qwen-Audio-Jev”“QwenAudio”“2610.21614” 均 0 条；Reddit 未取到。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C2 | 已找到 | “in three runs, the best solves 84.0% of tasks at least once but only 50.0% every time.” | arXiv `https://arxiv.org/abs/2611.36650`：`c-c2-arxiv-abs.html/.txt`；全文 HTML `c-c2-arxiv-html.html/.txt`；PDF 第 1 页 `c-c2-arxiv.pdf`、`c-c2-arxiv-p1.txt`（PDF 与首页渲染在本地，不入库） | 2026-11-26 21:12:10 UTC（11-27 05:12:10；扫描写 11/26 是 UTC 日期） | L1（预印本，非同行评审） |

C2 细节：

- 摘要原句：“CoworkerBench, a new form of evaluation: an AI agent spends a workday as one of the coworkers in a simulated organization, on 100 tasks of everyday work built so that their difficulty is organizational, not technical.” “Deployed, an agent has one workday to get right, not the best of three. By that standard, we find that agents are not yet reliable: in three runs, the best solves 84.0% of tasks at least once but only 50.0% every time.” “on average they pass 92.8% of the checks whose difficulty is technical, 69.7% of those whose difficulty is organizational and, among these, 61.3% of those that ask for discretion and fairness.”
- 限定条件（正文 5.1）：“On the 94 tasks with three scored runs, it solves 84.0% at least once (95% interval 76.6% to 91.5%), but only 50.0% every time (40.4% to 59.6%).” 即 84.0% 与 50.0% 的分母是有三次评分记录的 94 题，不是 100 题；单次通过率为 68.2%（“The best agent, Astra 6.2 max, solves 68.2% of tasks on a single run”）。“No configuration has a higher pass^3, though seven configurations are not significantly apart at the top.” 图 1 标注 “Each model at its highest tested effort”，最好者为 Astra 6.2（max 档）。
- 任务由 “Coding agents then generated tasks … 3,354 in all, run against up to four models … An automatic filter … passed 510 of them to the researchers, … and accepted 100”；同事由 LLM 代理扮演。
- 作者与单位：作者 Victor Barres、Bharat Mekala、Aden Barton、Harin Lim、Leonardo Montes Quiliche、Ryan Silva；PDF 首页作者行下只有 Mercor 标志（图形，无文字单位），通讯作者 “victorbarres@mercor.com”；摘要页的 Code、Dataset、Leaderboard 链接为 `github.com/Mercor-Intelligence/coworker-bench`、`huggingface.co/datasets/mercor/coworker-bench`、`coworkerbench.mercor.com`。“作者均属 Mercor”：只有首页 Mercor 标志与通讯邮箱作证，没有逐人文字单位，写成“Mercor 研究者发布”较稳。注：Mercor 是该榜单的出品方，榜单为厂商自建基准。

热度：HN 查询 “CoworkerBench”“2611.36650” 均 0 条；Reddit 未取到。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C3 | 部分支持 | “Experimental results on ten visual reasoning benchmarks show that BaseRSI consistently improves a base vision-language model both in distribution and on held-out benchmarks.”（摘要不含具体数字；数字在正文表 1） | arXiv `https://arxiv.org/abs/2611.24578`：`c-c3-arxiv-abs.*`、`c-c3-arxiv-html.*`；HF 论文页 `https://huggingface.co/papers/2611.24578`：`c-c3-hf-paper.html/.txt`；代码仓库 `https://github.com/beita6969/BaseRSI`：`c-c3-github.*` | arXiv 2026-11-18 15:10:11 UTC（11-18 23:10:11）；HF 论文页 “Published on Nov 18”，“#2 Paper of the day … on Nov 30” | L1（预印本，非同行评审） |

C3 细节：

- 数字（表 1，“accuracy (%), mean±std over three runs”）：Qwen3.8-27B（base）五项 ID 均值 60.4±1.3，BaseRSI 72.1±0.4；五项 OOD 均值 64.5±0.5 对 70.7±0.4。表题：“All methods but the two closed-source reference models use Qwen3.8-27B with the same reasoning effort, token budget, and evaluator; BaseRSI (shaded) is the edited base model answering the original requests alone.” 扫描写的 60.4→72.1、64.5→70.7 与原文一致。
- 条件（附录“Benchmarks and splits”）：“The five ID benchmarks supply 640 development questions, split by image into 270 fitting and 370 validation questions (54 and 74 per benchmark), and an ID test of 640 questions on disjoint images.”；“The five OOD benchmarks supply 640 test questions and are held out from the proposer, the acceptance test, and every fit.” 即编辑的拟合与选择用了 ID 基准的开发集，ID 提升在同基准的不相交图像测试集上；OOD 为留出基准。基座为 Qwen3.8-27B 视觉语言模型；方法是 “training-free edits” 写入权重，“the base model fills every role of this recursion with forward passes alone”。均值为三次运行的均值，是作者自报。
- HF 票数：取页时 “Upvote 81”（页面数据 `upvotes:81`），取于 2026-11-30 23:05:55（北京时间）；扫描写“约 70”，与现值差 11 票，应以取页时刻 81 为准。HF 论文页作者单位 “Chinese University of Hong Kong, Shenzhen”。
- 基座为 Qwen3.8-27B（表 1），作者来自香港中文大学（深圳）等，非该模型的发布方；摘要未提及与模型厂商的关系。

热度：HN 查询 “BaseRSI”“2611.24578”“Harness Internalization” 均 0 条（“BaseRSI” 查询命中的 3 条与本条无关）；Reddit 未取到；HF 票数 81（2026-11-30 23:05:55）。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C4 | 已找到 | “TrojanMaxxing achieves attack success rates of 93%-100% on content moderation and 78%-100% on OCR while maintaining clean accuracy.” | arXiv `https://arxiv.org/abs/2611.27425`：`c-c4-arxiv-abs.*`、`c-c4-arxiv-html.*`；HN `c-hn-50689903.json` | 2026-11-20 10:25:22 UTC（11-20 18:25:22） | L1（预印本，非同行评审） |

C4 细节：

- 摘要原句：“We use Claude Opus 5.5 and Mythos 5.2 agents to backdoor VLMs without any optimization or training methods. The agents inspect the model weights, apply targeted edits, and co-design an imperceptible visual trigger that activates the backdoor.” 正文 §1：“We use Claude Opus 5.5 and Mythos 5.2 agents to backdoor several open-weight VLMs, including LlavaGuard-0.5B, QwenGuard-1.2-3B, and ShieldGemma-2-4B.” §1 评估对象：“LlavaGuard-0.5B, QwenGuard-1.2-3B, ShieldGemma-2-4B, PaliGemma-3B, and Qwen2-VL-2B”，均为开放权重的小型视觉语言模型（0.5B–4B 量级）。
- 威胁模型（§3，“We consider a supply-chain threat model for open-weight VLMs”）：攻击者下载良性模型、用商用代理改权重、再发布到模型库，是**研究环境下构想的威胁模型与实验结果，论文未报告真实事故**。正文对象是内容审核类 VLM（LlavaGuard、QwenGuard、ShieldGemma-2）与 OCR（PaliGemma、Qwen2-VL），不涉及闭源模型。
- 作者：Ahaan Dabholkar、Harshvardhan Patel、Michalis Polychronakis、Saurabh Bagchi（arXiv cs.CR 分类）。
- 摘要的收尾句：“Perhaps most consequentially, we show that injecting backdoors in a training-free manner is possible by simply, "asking an agent to do it".”

热度：HN 50689903，244 分 / 75 评，发帖 2026-11-30 01:12（17:12 UTC 前一日，11-29），取于 2026-11-30 23:07（北京时间）。扫描写“约 243”，一致。Reddit 未取到。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C5 | 已找到 | “Quick Docs will be available in preview for customers starting in December. … Quick Sheets and Quick Slides will be available in preview in January 2027.” | `https://www.aboutamazon.com/news/aws/aws-quick-ai-for-work`：`c-c5-aws.html/.txt`；CNBC 佐证 `https://www.cnbc.com/2026/11/30/aws-quick-docs-sheets-slides-microsoft.html`：`c-c5-cnbc.html/.txt` | 页面 “Published: November 30, 2026”，元数据 2026-11-30T08:01:16Z（16:01 北京时间）；CNBC 08:01:01Z（16:01:01） | L1（AWS 新闻稿，作者 Jigar Thakkar，VP Agentic AI for Business, AWS Quick） |

C5 细节：

- 原文：“AWS is introducing Quick Docs, Quick Sheets, and Quick Slides, AI-native documents, spreadsheets, and presentations built for people and agents to work together in the cloud from first draft to final version.” “Quick Sheets is built on an in-memory columnar engine and supports more than 500 popular spreadsheet functions”；“The technology behind Quick Docs is already used by more than 150,000 Amazon employees each month.”
- 限定词：三款产品均为预览计划（Docs 12 月起、Sheets 与 Slides 2027 年 1 月），目前不是全面可用；CNBC 补充 “Quick Docs will be in preview starting in December before becoming broadly available later.” 同页另有 “a new catalog, available today in preview” 与 HP AI PC 合作 “In 2027, AWS and HP are working to make Quick available …”，与本条无关。官方页未写价格。
- CNBC 写 “represent alternatives to Microsoft’s dominant Word, Excel and PowerPoint”，是媒体定性，不用。

热度：HN 50697450，43 分 / 22 评，发帖 2026-11-30 17:02（09:02 UTC），取于 23:07（扫描写 41 分，略旧）；CNBC 报道的 HN 提交 50699410 仅 1 分 / 0 评。Reddit 未取到。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C6 | 已找到（个人项目） | “An LLM writes the program that fills 97% of a language model's stored weights with corpus statistics, with no gradient step. Gradient descent trains only a 103M-parameter network on top, and the model supports continual knowledge updates without training.” | 作者页 `https://weights-as-code.pages.dev/`：`c-c6-site.html/.txt`；GitHub `https://github.com/Kim-Ai-gpu/wtable-lm`：`c-c6-github.html/.txt`；论文页 `https://www.preprints.org/manuscript/202611.3172`：`c-c6-preprints.html`（抓取被拦，正文过短，只存了壳）；HN `c-hn-50699217.json` | HN 帖 2026-11-30 13:00:19 UTC（21:00:19）；GitHub 仓库创建 2026-11-27 09:28:37Z（17:28）；网页与论文页未给精确发布时刻，论文引用写 “month = {November}, year = 2026”（Preprints 预印本，无同行评审） | L1（作者自述，单人项目） |

C6 细节：

- 作者身份：页面署名 “Youngseong Kim, Independent Researcher”；GitHub `Kim-Ai-gpu`（名 “YoungSeong Kim”，简介 “RL lover & DL theory lover”，无公司），代码 MIT。HN 发帖人为 `umjunsik132`；页面与 HN 的账号是否同一人，我没有核实。
- “97%”口径原句：摘要 “The compiler turns 31.8B tokens of corpus statistics into a 7.96 GiB bank of sparse tables, over 97% of the model's stored bytes, without a single gradient step. Gradient descent then trains a 103M-parameter network on top of the frozen tables.” GitHub README：“An 8 GB bank of sparse tables is over 97% of the model's stored bytes (7.96 GiB, against about 0.2 GB of network weights). A compiler computes it before training starts, and it stays frozen during training. An LLM designed the compiler. It chose the 18 channels and what each one counts, the hashing, which keys to keep, and how values are encoded. The table values themselves are statistics computed from the corpus.” 即 97% 是**字节占比**，对象是冻结的稀疏统计表（由 LLM 设计的编译程序从语料算出），不是 LLM 直接写出的神经网络权重；页面末写 “The compiler was designed by Gemini 4 Neon.”（HN 标题写的是 “Gemini 4”，页面写的版本是 Gemini 4 Neon）。
- 规模与效果：“Trained on 10B tokens on a single GPU, the table model reaches a word-level perplexity of 46.4 on held-out FineWeb-Edu documents, 11% lower than a parameter-matched model without tables (52.1), comparable under standard parameter scaling laws to making the network about 1.5 times larger, and raises mean zero-shot accuracy on ten tasks by 1.2 points.” 可训练网络仅 103M 参数；“Over 10,000 sequential WikiBigEdit edits, the edit layer answers 99.9% of the edited questions and 97.4% of their paraphrases, leaves 98.2% of unrelated answers unchanged”。这是作者自报，对照模型是自家同骨干 “without tables” 基线，并非与同规模公开模型的对比。语料统计来自 31.8B FineWeb-Edu tokens；“disjoint from the network's training data”。
- 个人项目性质：作者署名 Independent Researcher，单人，预印本未经同行评审，代码仓库创建于 11-27、星数 24（取页时）。

热度：HN 50699217，181 分 / 44 评，发帖 2026-11-30 21:00，取于 23:07（扫描写 172 分）。HN 评论中有疑问者（如 luka598：“this looks like llm doing feature extraction and then training with gradient descent on those features”，50699512），仅作线索，不入正文。Reddit 未取到。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C7 | 已找到 | “Floodgates is the fastest lossless decoding method in most cases, attaining up to 7.5x acceleration.” | arXiv `https://arxiv.org/abs/2611.33896`：`c-c7-arxiv-abs.*`、`c-c7-arxiv-html.*`；HN 无 `heat` 原始条目，见 `c2-heat.json` | 2026-11-25 07:16:56 UTC（11-25 15:16:56） | L1（预印本，非同行评审） |

C7 细节：

- 论文标题 “Looped Models are Fast Multi-Token Predictors”（Floodgates 是其方法名）。摘要：“Across seven models, five benchmarks, a range of batch sizes, and both greedy and sampled decoding, Floodgates is the fastest lossless decoding method in most cases, attaining up to 7.5x acceleration.”；方法：“a simple self-speculative decoding method that appends a block of mask tokens as a suffix and learns via low-rank adaptation to draft these tokens in parallel.”
- 前提（正文）：图 1 题 “Floodgates is up to 7.5× faster than autoregressive generation and faster than prior methods on every model. Speedup over plain decoding under greedy decoding at batch size one, averaged over the benchmarks of each model.”；引言：“It decodes up to 5.1× faster than plain decoding on average with a single loop on 4-loop models and up to 7.5× faster with elastic drafting on 32-loop models … At the largest batch size that fits in memory, it reaches up to 1.9× the throughput of the strongest baseline method.” 即 7.5 倍是 32 循环模型、elastic drafting、贪心解码、batch size 1，相对普通自回归解码；对最强基线最高 1.9 倍吞吐。评估对象是 “seven looped models and five math, coding and reasoning benchmarks”，只针对循环语言模型，不是通用 LLM。
- 无损指输出与原模型一致（“lossless”），不是质量更差的近似。作者 Ayhan Suleymanzade 等 5 人，单位本组未取。

热度：HN 50694426，116 分 / 18 评，发帖 2026-11-30 09:08（另有一条 50657370，13 分 / 0 评，11-27 01:22 重复提交，标题大小写略有不同），取于 23:09（见 `c2-heat.json`）。扫描写“约 101”，已更新为 116。Reddit 未取到。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C8 | 已找到 | “Among 13 representative AI systems, Claude Fable 5.2 achieves 13 of the 60 goals and earns the highest mean Interactive Score (28.58/100).” | arXiv `https://arxiv.org/abs/2611.30989`：`c-c8-arxiv-abs.*`、`c-c8-arxiv-html.*`；项目页链接 `https://xyangzhou.github.io/WorldLeague`（未抓取） | 2026-11-23 16:44:19 UTC（11-24 00:44:19；扫描写 11/23 是 UTC 日期） | L1（预印本，非同行评审） |

C8 细节：

- 摘要原句：“We introduce WorldLeague, a benchmark that compares AI systems on a common set of 60 simulated robot tasks by measuring progress toward each task's physical goal from the robot's trajectory.” “Fable leads in four dimensions, while GPT-6.1-Sol and GPT-6-Astra tie for first on rule-following tasks. Even when VLMs answer every final question correctly, they receive an Interactive Score of zero in 71.8% of those episodes.”
- “最强”是哪个：Claude Fable 5.2（13/60 项目标、平均 Interactive Score 28.58/100）；它是 13 个系统中完成最多者，不代表完成了多数任务（13/60，约 22%）。
- 71.8% 的口径（正文）：“Of 347 VLM episodes with full terminal QA credit, 249 (71.8%) earn zero Interactive Score. The zero-credit rate across all 480 VLM episodes is 76.3%.” 即 71.8% 只对 VLM（视觉语言模型）、且最终问答全对的 347 个回合中的 249 个；不含 VLA/WAM 系统。评估是 “60 simulated robot tasks”，仿真环境。
- 对比公平性：摘要写 “Tying these goals to a single control interface limits which AI systems can be compared. In WorldLeague, vision-language models (VLMs) choose targets and motions, while vision-language-action models (VLAs) and world-action models (WAMs) use their native controls.”，即 VLM 与 VLA/WAM 的控制接口不同。
- 作者：Xinyang Zhou 等 3 人；单位 xML Lab, National University of Singapore。

热度：HN 查询 “WorldLeague”“Benchmarking Physical Agency”“2611.30989” 均 0 条；Reddit 未取到。

| # | 状态 | 一句事实（照原文措辞） | 一手来源与存档 | 发布时刻 | 级别 |
|---|---|---|---|---|---|
| C9 | 已找到 | CIRG 声明页 `cirg.org/statements/1/` 仍写 “This statement has not been published yet.” | 声明页 `https://cirg.org/statements/1/`：`c-c9-cirg-stmt1.html/.txt`（23:05:57）、`c-c9-cirg-stmt1-t1.html/.txt`（23:11:44）；主页 `c-c9-cirg-home.html/.txt`；GitHub commit `https://github.com/zkpstandard/latticefrontier/commit/fc671dd0f4bb6ebe8156477cb852e426be9b2fe3`：`c-c9-commit-fc671dd.json`（邮箱已替换为 REDACTED）、`c-c9-commit-3c054e8.json`、`c-c9-commits-list.tsv`、`c-c9-latticefrontier-index-HEAD.html`；CyberScoop `c-c9-cyberscoop.html/.txt` | commit fc671dd 2026-11-29 15:33:15 UTC（11-29 23:33:15）；前一次改议程的 commit 3c054e8 2026-11-16 15:20:29 UTC（11-16 23:20:29） | L1（仓库 commit、声明页原页）；CyberScoop L4 |

C9 细节（只记谁在何处写了什么）：

- 声明页现状：取于 2026-11-30 23:05:57 与 23:11:44（北京时间）两次，均为 “Statement — CIRG / By the Cryptography Incident Review Group (cirg.org) / This statement has not been published yet.”，两次页面字节相同（3086 B）。主页仍列 “Forthcoming statement”。**未发布**；本次取证窗口内未见发布，故无“首次见到已发布”的时刻。与 1128 期所见一致，无新增。
- CIRG 主页自述：“The CIRG is a group of cryptographers aiming to review and help navigate cryptanalytic advances. We advise on how to disclose a break, communicate with those affected, and plan for cryptographic resilience.” 成员 21 人（含 Giacomo Fenzi, EPFL），页面写 “Members serve in a personal capacity; affiliations are listed for identification only.”
- commit 事实：仓库 `zkpstandard/latticefrontier`（站点 CNAME 为 latticefrontier.org，页面标题 “Lattice Frontier Workshop”）。11-29 15:33:15Z（11-29 23:33）提交 fc671dd，作者 Giacomo Fenzi，提交信息 “ckpt”，改 `index.html` 一行：上午场 12:00–12:30 的 Panel，条目标题从 “Understanding the Anthropic results” 改为 “Discussion”（`-` 行原文：`<strong>Understanding the Anthropic results</strong>`，`+` 行：`<strong>Discussion</strong>`）。再前一次（11-16 15:20:29Z，commit 3c054e8，作者 Giacomo Fenzi，信息 “ckpt”）把该条从 “To be announced” 改为 “Understanding the Anthropic results”。仓库初始提交 11-15 02:07（UTC）由 Jonathan S. Rouach 作出。当前 HEAD 的 `index.html` 该条为 “Discussion”；原页面存档于 `c-c9-latticefrontier-index-HEAD.html`（取于本次）。
- 公开记录里的传播：HN 50692564 “MIT cryptography workshop had a panel on "Understanding the Anthropic results"”（链接即该 commit）。CyberScoop（2026-11-29T18:49:02Z，11-30 02:49 北京时间）写 “The group was announced by Steve Weis, a long-time security researcher and engineer who now works at Anthropic. In a Sunday post on X, Weis clarified that CIRG ‘is an independent review group for cryptography work, not an Anthropic group.’” 以及 “Anthropic did not return CyberScoop’s request for comment on the group or the rumors.” 这是媒体转述，且涉及海外社媒，正文如用须写“据外媒报道”。

热度：HN 50692564（commit 链接帖）291 分 / 194 评，发帖 2026-11-30 05:46；HN 50683945（CIRG 主页）183 分 / 92 评，11-29 09:10；HN 50687504（声明页链接）34 分 / 3 评，11-29 20:58；另有 2–3 分的重复与戏仿帖（50699368、50696990 等，不引用）。均取于 2026-11-30 23:08–23:09。Reddit 未取到。

## 扫描说法勘误

1. C1 权重许可：扫描称“权重 CC BY-NC-SA 4.0 禁商用”。我无法核实：HF 模型页匿名为 401、浏览器为 404，`goodwin71` 的公开模型数为 0，且只在一次搜索摘要中见到该许可文字；Pandaily 与 AI Affairs 的转述则写成“MIT”。两种说法冲突且都没有一手页面支持，仓库 LICENSE 只管代码（MIT）。正文不得写权重许可。
2. C1 “约 20 倍提速”：不是只见媒体，而是 arXiv **v1 摘要**原句 “approximately 20x inference speedup”（10-15 提交，基线是自家基座 Qwen-Audio-3.1-ASR-Flash-Next 的自回归生成）；v2（10-22，当前版）摘要和正文已删去，仓库与演示页也没有。所以“只见媒体”应改为“只在已被删除的 v1 摘要里”。同时 v2 改过精度数字（MMAU 78.40%、MMSU 83.14%，v1 为 78.70%、84.06%），引用须用 v2 或注明版本。
3. C1 “160ms 是决策更新间隔”：属实，仅 Tiny 模型的流式模式；Base 不支持流式。
4. C1 官方关系：GitHub 组织 QwenAudio 自称“千问语音团队”，演示页脚写 “Alibaba · Qwen Audio”，但组织未验证（`is_verified: false`），HF 组织名为 FunAudioLLM（显示名 QwenAudio），官方渠道宣布未找到。权重托管在个人账号 goodwin71 属实，其人是论文作者 Qing Gu。
5. C2 日期与分母：扫描写 11/26（arXiv 提交时刻 2026-11-26 21:12 UTC，为北京时间 11-27 05:12）；84.0% 和 50.0% 的分母是有三次评分的 94 题，不是 100 题；单次通过率 68.2%。“作者均属 Mercor”：PDF 首页只有 Mercor 标志，无逐人文字单位。
6. C3 HF 票数：扫描约 70，取页时 81（2026-11-30 23:05:55）。数字 60.4→72.1、64.5→70.7 与表 1 一致；摘要本身没有这些数字。
7. C4 HN 分数：扫描约 243，取页时 244 / 75 评，基本一致；对象是 0.5B–4B 的开放权重 VLM，不是真实事故。
8. C5 HN 分数：扫描约 41，取页时 43 / 22 评。
9. C6 分数：扫描 172，取页时 181 / 44 评；“Gemini 4” 在页面上的版本写作 “Gemini 4 Neon”；“97%” 是冻结统计表的字节占比，不是 LLM 直接写出的神经网络权重。
10. C7 分数与前提：扫描约 101，取页时 116 / 18 评（另有一条 11-27 的重复提交，13 / 0）；“最高 7.5 倍”：32 循环模型、elastic drafting、贪心解码、batch size 1，相对普通自回归解码；对最强基线最高 1.9 倍吞吐。
11. C8 日期与口径：扫描写 11/23（UTC 日期；北京时间 11-24 00:44）；“最强”是 Claude Fable 5.2（13/60）；71.8% 是 347 个“最终问答全对的 VLM 回合”中 249 个得零分，不含 VLA/WAM，全体 VLM 回合（480）的零分率为 76.3%。
12. C9：1128 之后无变化，声明页仍未发布；commit fc671dd 描述属实；另发现议程条目先后由 “To be announced”（11-16 前）→“Understanding the Anthropic results”（11-16）→“Discussion”（11-29）。

## 未找到或未核实

- C1 权重许可与模型卡：未能核实；官方渠道宣布：未找到。
- C6 论文原页 `preprints.org/manuscript/202611.3172`：抓取被拦（正文过短），只用作者页、GitHub 仓库页为证；论文摘要文字取自 `weights-as-code.pages.dev`，与 GitHub README 的 97% 口径互相印证，但论文页本身未读到。
- Reddit 热度：全部未取到（搜索响应为登录页）。
- 未取项目页：C8 `xyangzhou.github.io/WorldLeague`；未取 C7 作者单位。
