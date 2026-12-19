# 1218 期事实核验清单

口径：时间按原文标注时区（Anthropic、OpenAI、Google、Hugging Face、General Reasoning、EFF、arXiv、Modestas Valauskas 均记原时区与北京时间），正文统一写官网署日。级与结果按 `EDITORIAL.md`「事实分级」与「核验与纠错」：✅ 已对照一手 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。三组抓取完成于 2026-12-20 01:34–01:40 北京时间；存档见 `docs/2612/1218/sources/`，逐字摘句与行号见 `evidence-a.md`、`evidence-b.md`、`evidence-c.md` 及对应 `capture-log-*.md`。主执行方：Antigravity（Gemini 家族）；独立复核：Codex（GPT 家族，`gpt-6.2-sol`）。

## 主帖一：下代 Opus 将拦预训练请求（Anthropic 扩大 AI 研究防护，跟进 1126）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 官网署12月18日，Anthropic 联合创始人称，自下代 Opus 起默认拦各规模大模型预训练请求 | L1 | ✅ | `a-anthropic-expanding-safeguards.txt` L51、L55、L87、L89 | 署名 Sam McCandlish（Co-Founder and Responsible Scaling Officer），标题《Expanding our safeguards on AI research》，页面署 `Dec 18, 2026`（元数据 `datePublished: 2026-12-18T00:00:00Z`，不推定时区；`dateModified: 2026-12-19T16:01:24Z`＝北京 12-20 00:01）。L55 `"Starting with our next Opus model, we will block research on pretraining, the first stage of building large language models (LLMs)."`；L87 `"we’ll block work on LLM pretraining data, tokenizers, model architectures, optimizers, and scaling, at all model sizes."`；L89 `"The blocks will apply to all users by default"`。生效起点为下代 Opus，限定用户侧请求拦截 |
| 应用默认提示自动回退旧版，API 回退需开启；Fable-5.2 起另改公开模型训练 | L1 | ✅ | `a-anthropic-expanding-safeguards.txt` L55、L57、L87、L91；`a-platform-refusals-fallback.txt` L182–184、L318、L430 | 长文 L87 `"The blocks will be visible. Blocked work will fall back to an earlier Claude model automatically in our apps, and API developers can opt in."`（API 端开启对象明确为服务端回退，需 beta 头 `server-side-fallback-2026-07-01` 与 `fallbacks`）；L55 `"Since launching Claude Fable 5.2, we’ve also made targeted changes to how we train publicly released models, in order to slow how quickly each new model improves at LLM research and development."` |
| 文中承认6月隐形削弱回复有误，内部研究模型不受此限 | L1 | ✅ | `a-anthropic-expanding-safeguards.txt` L61、L65、L103 | L61 `"in June, we launched a safeguard that weakened Claude’s responses without telling users when it affected their requests. ... We quickly updated it to visibly fall back to an earlier model, but triggering the safeguard invisibly was the wrong choice."`（超链指向 2026-06-11 官号道歉帖，1126 期已存档）；L65 `"Our internal research models do not have these limits"`；L103 `"our research models don’t have the limits described above"`（豁免范围限于上述针对公开模型的两项措施，非无条件不受任何内部约束） |
| 对你：常规编程与非大模型机器学习不在目标内，仍可能误判 | L1 | ✅ | `a-anthropic-expanding-safeguards.txt` L57、L87、L89 | L57 `"Coding and machine-learning work on models other than LLMs (e.g., financial models, recommendation systems, or fraud prevention tools) aren’t targeted. But the blocks won’t be perfect and may flag some work we didn’t mean to block, especially work related to LLM training."`（严格对应 `aren’t targeted`，不写成行为保证） |
| 现有支持型号应用可关自动回退；现行 API 前沿研发类零输出拒答仍计费 | L1 | ✅ | `a-support-opus-switched.txt` L120–126；`a-support-switched-models.txt`；`a-platform-refusals-fallback.txt` L364、L396、L400 | 现行帮助页（针对 Opus-5.5、Fable-5.2 等已列支持型号）写明在 Settings > Capabilities（Claude Code 为 Config > MODEL & OUTPUT）可关闭 `Switch models when a message is flagged`，关闭后触发拦截暂停对话；现行 API 文档 L364/L396 写明 `frontier_llm` 类零输出前拒答（Billed before any output: Yes）照常计费并计入速率限制，开启回退时原拒答与回退回答两头计费 |
| 吠点① 不是自己停训：新浪财经把请求拦截写成 Anthropic 暂停下代 Opus 预训练，该拦截针对用户请求 | L5（媒体失真核对）＋ L1 | ✅ | `a-cn-sina-usstock.txt` L73、L93（新浪财经/环球市场播报 12-19 09:55）；对照 `a-anthropic-expanding-safeguards.txt` L55、L87 | 新浪财经标题逐字：`Anthropic将暂停下一代Opus大模型预训练工作`，L93 首句写“Anthropic将停止大语言模型预训练相关研发”，反转用户侧请求拦截与官方自训主客体；公开模型另做训练调整已在正文事实段并列说明 |
| 吠点② 内部豁免有缺口：所引12月10日报告称，下轮主预训练推迟至少6周，小规模与实验继续；试行14天能力研究等待期未适用报告模型，监控仍有缺口 | L1 | ✅ | `a-anthropic-expanding-safeguards.txt` L107；自链 `a-anthropic-aird-risk-update.txt` L89–95、L116–117、L141–145 | 12/18 长文 L107 引三项自愿措施；12/10 风险报告写明：L89–91 `"Delayed our next major pretraining run by at least six weeks... (smaller-scale AI R&D, sub-frontier or experimental training runs, and post-training of existing base models continue)"`；L94–95 `"Adopted an experimental 14-day wait before using new frontier models for capabilities research. This was not in effect for the models in this report and may be revised."`；L116–117 `"(though important gaps in our monitoring remain)"` |
| 吠点③ 编码仅内部自测：最高档自测 Fable-5.2 较未改版两项编码点估计略低（DeepSWE 为75.9对77.3、内部 PR 为82.9对85.0），差值95%区间跨零；未公开对照权重 | L1（自家评测，已注明自报） | ✅ | `a-anthropic-expanding-safeguards.txt` L93–97；官方原图 `a-anthropic-fig2-coding-ml.png`、`a-anthropic-fig1-honesty.png` | 核对官方原图 Fig. 2（注脚 `Internal runs at maximum effort. Lines are 95% confidence intervals across tasks.`）：DeepSWE 75.9 vs 未改训练对照版 77.3（差 −1.4）、Internal pull requests 82.9 vs 85.0（差 −2.1），副标题称 `Every difference interval crosses 0, so each gap is within noise.`；全为 Anthropic 内部最高 effort 自测、未给样本量 N、公告未公开未改版对照权重供复验 |

**口径记录（主帖一）**：① 标题「下代Opus将拦预训练请求，内部模型豁免」（20 字），严格限定「下代 Opus」「预训练请求」与内部研究模型豁免前述公开限制；② 小节标题与速览主条「下代 Opus 将拦预训练请求」（15 字）；③ 正文写官网署日「官网署12月18日」；④ 全文避开原稿第 59/81 行的地缘与敏感政治表述及境外平台名；⑤ 型号连字符写 `Fable-5.2`。

## 主帖二：OpenAI 称内核达预估上限97%（OpenAI 与 Etched 合作演示）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 官网署12月18日，OpenAI 称与 Etched 合作，架构不在训练数据时凭文档与实测，墙钟28小时写出 Kimi-K3 的 MLA 内核达预估上限97% | L1（厂商自报） | ✅ | `b-openai-etched.txt` L37、L51、L53、L63、L65、L83；`b-openai-etched.html` 图 1 `vegaLiteSpec` | 官网页面署 `December 18, 2026`（社区提交与聚合时间线显示对外可见约北京 12-19 06:30，正文仅写官网署日）。L53 `"Given documentation for Etched’s programming model and architecture, our models created a numerically accurate Kimi-K3 Gated MLA kernel and optimized it to 97% of roofline in 28 hours."`；L63 `"Roofline estimates the performance ceiling for a workload given the hardware’s compute and memory-bandwidth limits."`；L65 余弦相似度 >0.999；L83 明确说明结合实测反馈（`using measured feedback`）；图 1 X 轴为 `Wall time (hours)`，16 个数据点末点 `(28, 0.97)` |
| 另在既有基线将 DeepSeek-V3.1 并发1、16、256解码提速27%、49%、116% | L1（厂商自报） | ✅ | `b-openai-etched.txt` L55、L75、L77；`b-openai-etched.html` 图 3 `vegaLiteSpec` | L75 `"For DeepSeek-V3.1 671B, we improved decode performance across concurrencies C=1 (27%), C=16 (49%), and C=256 (116%)."`（图注 L77 精度口径为 KL 散度 ≤0.015）；图 3 三柱精确为 `0.27 / 0.49 / 1.16`，适用范围限 Etched 硬件上相对既有实现 |
| 对你：结果限 Etched 第一代系统演示，公告未附代码或复测，未披露官网部署或显卡测试 | L1 | ✅ | `b-openai-etched.txt` L57、L87 及正文 L35–L92 全文排查；`b-etched-home.txt` L15；`b-etched-zero-to-one.txt` L13 | OpenAI L57 称 `early results`，L87 称 `"on their first-gen system as they scale into mass production"`；OpenAI 公告正文与链接未附内核代码、接口或第三方复测，亦未披露两款模型官网部署或普通 GPU 显卡测试；Etched 2026-08-18 公告（`b-etched-zero-to-one.txt` L13）称首批机柜交付 Jane Street |
| 吠点① 条件缺失：博客未披露优化所用 OpenAI 模型、芯片型号、绝对速度、序列长度与数值格式，未写28小时算力人工 | L1（全文排查） | ✅ | `b-openai-etched.txt` L35–L92 全文检索；`b-etched-home.txt`、`b-etched-progress.txt` | 核查范围：OpenAI 博客正文 L35–L92 与 4 张内嵌图表 JSON。通篇仅称 `our models`/`OpenAI models` 与 `Etched hardware`/`first-gen system`，未披露执行优化的 OpenAI 模型型号；对 `gpt`/`codex`/`astra`/`sol`/`sohu`/`tokens/s`/`latency`/`fp8`/`bf16`/`batch`/`cost`/`token`/`human` 检索均为 0；明确区分未披露的「数值格式」与已给的输出一致性指标（MLA 余弦相似度 >0.999、DeepSeek KL ≤0.015） |
| 吠点② 97%非整机速度：仅指算力带宽估算的该内核上限；鉅亨转载 BlockBeats 标题以问句联想 CUDA，原文未提 GPU | L1 ＋ L5（媒体核对） | ✅ | `b-openai-etched.txt` L63 及全文检索；`b-cnyes.txt` L1、L119、L121、L139 | 97% 仅针对 Etched 上 Kimi-K3 Gated MLA 单内核、由硬件算力与内存带宽估算的 roofline 上限（L63）；原文对 `nvidia`/`gpu`/`cuda` 检索为 0；鉅亨网（12-19 12:05 北京）转载 BlockBeats 律动财经文章，标题以问句写「OpenAI模型撬動英偉達CUDA護城河？28小時在陌生晶片寫出近極限性能Kimi-K3算子」，正文为生态评论而非 OpenAI 原文实验对比 |
| 吠点③ 据 OpenAI 公告：DeepSeek-V3.1 未给优化耗时；Kimi KDA 并发8较工程师基线快21.25%，未给输出误差；未附代码复测 | L1 | ✅ | `b-openai-etched.txt` L75–81；`b-openai-etched.html` 图 3、图 4 `vegaLiteSpec` | 图 3 为柱状图未披露该项优化耗时；图 4 横轴 43 小时、L79–81 写 `Kimi KDA Decode kernel at concurrency 8 ... 21.25% improvement over the engineer-optimized baseline`，正文与图注均无余弦相似度或 KL 散度等输出误差指标；公告未附公开代码或第三方复测 |

**口径记录（主帖二）**：① 小节标题与速览主条「OpenAI 称内核达预估上限97%」（18 字），自带分母「预估上限」；② 正文明确墙钟 28 小时、执行优化的 OpenAI 模型型号缺失、数值格式与输出误差区别、BlockBeats 问句归因与公告检索范围。

## 速览（6 条非主帖条目，逐条结果）

口径：每条「文中事实」与 `images/cards.toml` 的 `[[roundup]]` 文字逐字一致（忽略空白），字数上限 40；全部为 L1/L3 并 ✅。

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| Anthropic 开源预览，称勿用于生产；开发者指3处语法规范缺陷 | L1 + L3 | ✅ | `c-rattle-repo.txt` L296、L300、L339、L387、L450；`c-rattle-threat-model.txt` L22、L63、L67；`c-rattle-syntax-readme.txt` L3；`c-rattle-bugs.txt` L18、L32、L40–79、L95–109 | 卡片 tag 为 `Rattle`；仓库（Apache 2.0，初提交 2026-12-17T18:59Z）声明研究预览、不维护、未安全审计、有已知漏洞、勿用于生产，源码到 MIR 前端属可信基；外部开发者 Modestas Valauskas（2026-12-19 00:00 CET）给出 3 个语法反例，指证明符合规范但可执行规范偏离设计意图，并附社区用户编译复现 |
| 谷歌自测 M4-Pro 跑 E2B 长文摘要，NPU 约默认 GPU 2/3用时 | L1 | ✅ | `c-litert-gemma4.txt` L41、L77、L109、L113–116 | 卡片 tag 为 `LiteRT`；页面署 `DEC. 17, 2026`；Google 内部自测 MacBook Pro M4 Pro（48 GB、macOS 27.2.1）跑 Gemma-4 E2B（INT4 QAT、关 MTP、16,000 输入/128 输出长文摘要），Apple Core AI NPU 较 LiteRT 默认 Metal GPU 后端快 1.5 倍（即用时约为 2/3）、高于空闲态 SoC 能耗低 13.2 倍；同文另添 NVIDIA TensorRT RTX 与 Intel OpenVINO 后端 |
| 团队自测 Pro 难题共同解出项：高档较原低档成功次均输出 token 少21% | L1 | ✅ | `c-qwen4-adapters.txt` L78–79、L182–184、L198、L561–565；`c-qwen4-hf-card.txt` L201、L269 | 卡片 tag 为 `Qwen4`（规避境外平台名作可见标签）；Hugging Face 博客 2026-12-18 00:00Z 发布面向 Pi 编码代理（`pi 1.8.0`）的 Qwen4-35B-A3B 单份 LoRA 适配器（Apache 2.0，覆三档）；自报 SWE-bench Pro Hard（51 题、图 1 各模型均解出任务交集口径）适配器 high 档每次成功尝试平均输出 token（含推理）比基础模型 low 档少 21%，high 档解题率均为 69.3%，6 组精度差 95% 区间均含 0 |
| 开放20B对话版权重，称预训练语料截至1999年底，称尚难做重大发现 | L1 | ✅ | `c-relic-y2k.txt` L64、L68、L82、L139、L187、L215、L263；`c-gr-news.txt` L18、L28；`c-relic-hf-org.txt` L124–140；`c-relic-hf-chat.txt` L363–365、L409–566、L752–758 | 卡片 tag 为 `Relic-Y2K`；General Reasoning 公开 `Relic-Y2K-20B-Chat` 权重（Apache 2.0，未公开 Base 权重），官网新闻页（`c-gr-news.txt` L18、L28）署 `13 December 2026`、HF 建库 `2026-12-17T10:34:34Z`；称预训练 1 万亿 token 语料截至 1999 年底（含重复），中训练掺约 6.1–6.2B 现代模型合成轨迹、模型卡承认可能残留 1999 年后知识；发布页 L82 称 `not capable enough to make big scientific discoveries (yet!)` |
| 开源 Just the Links：隐两家搜索顶部 AI 概览，称扩展不收集数据 | L1 | ✅ | `c-eff-just-the-links.txt` L204、L210、L222、L228；`c-eff-just-links-page.txt` L206–222、L259、L275、L291；`c-eff-dec17-schools.txt` L210、L216 | 卡片 tag 为 `EFF`；首发于 2026-12-14 09:00 PST，12-17 借 Google/FTC 学校无 AI 搜索协议续文重推；通过改写 Google（`tbs=1`）和 Bing（`noAI=1`）URL 隐藏两家搜索顶部 AI 概览；工具页 FAQ（`c-eff-just-links-page.txt` L259）声明扩展在本地运行、不收集也不分享用户或搜索信息 |
| 作者报混合模型单核验证子集0.76ms/token，准33.3%，语法弱于原版 | L1（未同行评审） | ✅ | `c-arxiv-2612-28930.txt` L27、L29、L36、L63；`c-arxiv-2612-28930-html.txt` L333–362、L428–433、L492、L661–694、L707 | 卡片 tag 为 `预印本`；Antal van den Bosch 2026-12-17 15:31Z 提交 arXiv:2612.28930；双记忆＋14M 冻结小 Transformer（4 簇配置）在 AMD EPYC 7313P 单核（128 GB RAM）FineWeb-edu 验证子集（前 200 篇/71,277 计时位置）平均端到端 0.759ms/token（摘要 0.76ms）、下一 token 首位准确率 33.3%（0.333，去重 696 处重叠片段后 32.8%）；BLiMP 语法基准混合 14M 64.8% 弱于原编码器 67.8% |

**口径记录（速览）**：主帖两条在前（`下代 Opus 将拦预训练请求`、`OpenAI 称内核达预估上限97%`，与正文小标题忽略空格后逐字一致，≤20 字）；非主帖 6 条全部 L1/L3 并 ✅，均 ≤40 字；总 8 条（2 主帖＋6 速览），符合 7–10 条；全部不含境外平台名与敏感政治词。

## 未采用但已评估

- **A 组 Anthropic 原文地缘竞争表述（L59、L81）**：原文列出三类风险中含地缘/中国条目；按编辑规范主帖标题、封面与正文避开敏感政治词，仅存档于 `evidence-a.md` 备查。
- **A 组联合早报误读、API `"frontier_llm"` 释义双时点变化与 METR 评估细节**：联合早报把旧参照线 Opus-5.5 错写成被改训练对象；11/27 存档写「竞争模型/商业条款」、12/20 存档改为「加速前沿 AI 研发」；METR 6 名人员接入默认排除模型架构信息且 Anthropic 对敏感删节有终审权。因 1000 字上限未入正文，已记入 `evidence-a.md`。
- **A 组 Fig. 1 诚实度与幻觉数字及 Fig. 2 传统 ML 数字**：Fig. 1 内部编码诚实度 Elo 1,137 vs 1,118、AA-Omniscience 86.7 vs 87.3；Fig. 2 Applied ML 73.1 vs 72.1、ML methods 61.4 vs 61.0；因 1000 字未写入正文。
- **A 组 HN 热度与 Alpöge 帖**：HN `50960304` 642 分 / 678 评（动态快照不入正文）；Alpöge 12/18 帖系针对密码学/数论护栏而非本次预训练护栏，不混入。
- **B 组 Kimi-K3-2.8T 预填充 14.2%/14.21%、Interesting Engineering 标题与搜狐 ITBEAR 抄错**：OpenAI 另报 30 小时把 Kimi-K3-2.8T 预填充提速 14.2%（图注 14.21%）；Interesting Engineering H1 写成芯片 `97% of peak speed`；搜狐 ITBEAR 把并发 1/16 的 27%/49% 抄错为「并发 12 提 7%、并发 64 提 49%」；Etched 官网首页列三位 OpenAI 人员为天使投资人。均已留档，因字数未入正文。
- **C 组备选 C7（路透社：舒默 AI 护栏表态，L4 风控）**：确认系纯记者会口头表态、无成文法且需总统批准，路透原页 401 经 KFGO 与《海峡时报》两家完整转载核实；因 L1/L3 速览已满 6 条，本期不收。
- **C 组备选 C8（Ars Technica：马里兰母亲诉 Google/Gemini，L4 风控）**：属单方起诉指控、DocumentCloud 诉状 PDF 403 未打开核对案号，涉青少年心理危机敏感题材，本期不收。
- **排除项**：Perplexity for Engineering、GPT-Live-1.2、Mistral 5 Nano/Flash（1217 期速览已收）；Muse Video 2（1216 速览已收）；Grok 非正常死亡诉讼（仅 L4 转述且涉自杀方法敏感表述）；Anthropic 状态页短暂错误率升高（无根因与影响数据）。

## 复核处置（读者稿检查＋反向核验）

**首轮（草稿）**：`barking review docs/2612/1218 --draft --reviewer codex --executor gemini --run`（2026-12-20 01:49–01:53 北京）。读者稿报告存 `sources/style-review.md`；反向报告 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1218/reverse-report.md`（10,965 字节），复核方 Codex／`gpt-6.2-sol`，主执行方 Gemini。反向结论 **BLOCKER 2（其中 1 项为起草阶段尚无 `images/`）、SHOULD_FIX 11、NICE_TO_HAVE 1、NEEDS_VERIFICATION 1**。全部采纳后进入成图。

**二轮（成图后反向核验）**：`barking review docs/2612/1218 --reverse --reviewer codex --executor gemini --run`（2026-12-20 02:00–02:05 北京），报告 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1218/reverse-report-2.md`，结论 **BLOCKER 1、SHOULD_FIX 7、NICE_TO_HAVE 1、NEEDS_VERIFICATION 1**。逐条处置如下：

| 轮次/意见（摘要） | 级 | 处置 | 理由与落点 |
|---|---|---|---|
| 二轮：主标题、封面与开头「内部研究不限」把 *the limits described above* 扩成无条件豁免（与 12/10 风险报告的 6 周推迟、14 天等待期冲突） | BLOCKER | **采纳** | 标题与封面第二行同步改为「下代Opus将拦预训练请求，内部模型豁免」（20 字），开头句改为「内部研究模型不受这两项约束」，正文写「内部研究模型不受此限」 |
| 二轮：应用默认自动回退、现有支持型号、「该拦截针对用户请求」与对照版/差值区间口径 | SHOULD_FIX（×2） | **采纳** | 正文与卡片同步改「应用默认提示自动回退旧版」「现有支持型号应用可关自动回退」「该拦截针对用户请求」「较未改版两项编码点估计略低…差值95%区间跨零」 |
| 二轮：`07` 批注译注与 `evidence-b.md`、`sources/README.md` 写「仅凭文档」排除实测反馈 | SHOULD_FIX | **采纳** | 改「在获得 Etched 编程模型与架构文档后（同文另写明结合实测反馈）」，同步修正 `evidence-b.md` 与 `sources/README.md` |
| 二轮：「全文未提模型」与 Kimi/DeepSeek 冲突、DeepSeek 缺「优化」二字、对你外推部署效果 | SHOULD_FIX | **采纳** | 正文与卡片同步改「博客未披露优化所用 OpenAI 模型」「DeepSeek-V3.1 未给优化耗时」「结果限 Etched 第一代系统演示，公告未附代码或复测，未披露官网部署或显卡测试」 |
| 二轮：速览 LiteRT（补长文与谷歌自测）、Qwen4（补 token 单位且 tag 改 `Qwen4` 规避境外平台名）、预印本（验证子集、语法弱于原版、作者报混合模型） | SHOULD_FIX（×3） | **采纳** | `cards.toml` 与清单速览表同步修订，全部 ≤40 字并重渲 `09-roundup.png` |
| 二轮：EFF 加「顶部」、Relic 加「称」与「重大发现」 | NICE_TO_HAVE | **采纳** | 同步修订 `cards.toml` 与清单速览表并重渲 `09-roundup.png` |
| 二轮：阶段状态口径不一致；Relic 官网新闻页日期出处缺失 | NEEDS_VERIFICATION | **采纳** | 更新 `sources/README.md` 与 `images/README.md` 为实际阶段与复核回执；清单速览 Relic 行补齐 `c-gr-news.txt` L18、L28 出处（原文署 `13 December 2026`） |

## 视觉复核

**首轮**：`barking review docs/2612/1218 --visual --brief --reviewer codex --executor gemini --run`（2026-12-20 02:00–02:03 北京），复核方 Codex／`gpt-6.2-sol`，主执行方 Gemini。附图 9 张（封面 `00` + 4 张批注图 `03/04/07/08` + 4 张原始底图），5 张文字卡（`01/02/05/06/09`）由主执行方 `barking sheet` 自检、复核方核 `cards.toml` 文字。报告 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1218/visual-report.md`：**视觉检查全部 PASS / no blocker**；事实核对 **BLOCKER 1**（`07-openai-etched-roofline.png` 译注「仅凭文档」排除实测反馈）＋ SHOULD_FIX 若干（与二轮反向意见重合，已于上表一并采纳并同步更新 `03/04/07/08` 译注与全部 9 张卡片；封面第二行文字同步编辑为「内部模型豁免」）。

**二轮（终验）**：`barking review docs/2612/1218 --visual --brief --reviewer codex --executor gemini --run`（2026-12-20 02:09–02:13 北京），报告归档于 `sources/visual-report.md`（7,683 字节，原路径 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1218/visual-report-2.md`）。结论：**事实与视觉均为 `PASS / no blocker`**。二轮另提 7 条非阻断 `SHOULD_FIX` 与 2 条 `NICE_TO_HAVE`（Qwen4「高档较原低档」补明适配器对基础模型、预印本补「预测下个词元」与「原编码器」、事件/吠点卡拆写「提示与自动回退」/补 14 天等待期适用对象/补「第三方复测」与「OpenAI 博客」/补 Etched 上 Gated MLA 完整定语、批注 04/08 措辞微调），因正文已 998/1000 字且速览已贴近 40 字上限，未再改动已过审的文案与卡片，全部列于终审回报供 Develata 酌定。
