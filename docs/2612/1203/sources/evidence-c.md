# 1203 期 C 组（速览）取证表

执行：claude-haiku-5-5，2026-12-05 00:48–00:56（北京时间 UTC+8）。C 组不截图，只存档、摘句、记热度。抓取与热度记录见 `capture-log-c.md`；存档文件在 `docs/2612/1203/sources/c-*`。级别按 `EDITORIAL.md`“事实分级”。热度为 2026-12-05 查得的 Hacker News 数字，分数会变。

## 汇总

| 说法 | 级 | 一手来源 URL | 原文摘句（关键句，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| C1 Axel Labs：单台机器跑 748B DeepSeek-V4.1-Flash（单张 RTX 4090） | L1（厂商自测，非第三方评测） | https://axel-labs.com/research/deepseek-v4-1-flash-on-one-rtx-4090 （`c-c1-axel.html/.txt`） | "with a single active 24 GB RTX 4090 and one AMD EPYC 9534 CPU socket" | 无（C 组不截图） | 页面标 December 3, 2026，未给时刻；单次 6,862 token SVG 生成；另有同机短提示 42.81 tok/s | 部分支持 |
| C2 Tailscale v1.106 混合后量子密钥交换 | L1 | https://tailscale.com/blog/pqc-key-exchange （`c-c2-tailscale.*`）；changelog https://tailscale.com/changelog （`c-c2-tailscale-changelog.*`） | "Two devices that run version 1.106 or later automatically use a hybrid handshake" | 无 | 博客标 December 03, 2026，未给时刻；changelog 2026-12-02 条目为 v1.106.3（1.106.0–1.106.2 为候选版） | 部分支持 |
| C3 OpenEuroLLM Prelude 9B | L1 | https://openeurollm.eu/blog/prelude-announcement （`c-c3-openeurollm.*`）；博客索引 https://openeurollm.eu/blog （`c-c3-openeurollm-blog.*`） | "all under Apache 2.0" | 无 | 博客索引标 Dec. 2, 2026，未给时刻；HN 首帖 12-04 01:32 | 部分支持 |
| C4 开放权重落后闭源的天数（Raschka） | 作者个人博客的自算分析（不属 L1–L3，视同 L4，交主执行方定）；所用指数数据 L3 | https://sebastianraschka.com/blog/2026/how-far-behind-are-open-weight-models.html （`c-c4-raschka.*`）；指数定义 https://artificialanalysis.ai/evaluations/artificial-analysis-progress-index （`c-c4-aa-progress-index.*`） | "Several flagship open-weight releases were roughly 2 to 6 months behind at launch." | 无 | 页面标 Dec 3, 2026，未给时刻；所用指数为 AA Progress Index v1 | 部分支持 |
| C5 OpenAI 年化营收未达 Q4 内部目标（WSJ，经 CNBC、Guardian 转述） | L4（据 WSJ 报道）；OpenAI 发言人原话为转述 | WSJ 原文未取得（`https://www.wsj.com/tech/ai/anthropic-ipo-openai-funding-a98add56`，401 人机验证）；CNBC https://www.cnbc.com/2026/12/04/openai-revenue-target-wsj.html （`c-c5-cnbc.*`）；Guardian https://www.theguardian.com/technology/2026/dec/04/openai-missing-revenue-targets-tech-sell-off （`c-c5-guardian.*`） | "OpenAI ended November with about $50 billion in annualized revenue, nearly 20% below its internal fourth-quarter target, the Wall Street Journal reported." | 无 | CNBC 标 Dec 4 2026 4:13 AM EST（北京 17:13）；Guardian 首发 Fri 4 Dec 2026 04.02 EST（北京 17:02）；WSJ 时刻未知 | 部分支持 |
| C6 Meta：AI 辅助 AEGIS-128L 密码分析 | L1 | https://engineering.fb.com/2026/12/02/security/using-ai-to-expand-the-cryptanalytic-frontiers-of-aegis-128l/ （`c-c6-meta-aegis.*`） | "The full 10-round cipher came through the campaign with no cryptanalytic finding against it" | 无 | 页面 POSTED ON DECEMBER 2, 2026，未给时刻 | 已找到 |
| C7 Anthropic 可解释性团队调整研究优先级 | L1 | https://transformer-circuits.pub/2026/priorities-update/index.html （`c-c7-anthropic-priorities.*`） | "focusing more on research which we believe is likely to impact AI safety work either immediately or in the medium term (6 to 18 months)" | 无 | 页面 Published December 3rd, 2026，未给时刻 | 已找到 |
| C8 MiniMax M4：参数、价格、权重开放 | L1（官方博客、GitHub README、价格页） | https://www.minimax.io/blog/m4 （`c-c8-minimax-blog.*`）；https://github.com/MiniMax-AI/MiniMax-M4 （`c-c8-minimax-github.*`）；https://platform.minimax.io/docs/pricing/overview （`c-c8-minimax-pricing.*`） | "We hope to complete this within the next few weeks." | 无 | 博客正文无可见日期（见下文时刻说明） | 部分支持 |

Reddit 两个关键词检索均返回登录页（`reason=lor2`），未取得数据，见 `capture-log-c.md`。

---

## C1 Axel Labs：单台机器跑 748B 模型

- 一句事实（原文措辞）：We ran the full 748-billion-parameter DeepSeek-V4.1-Flash model on one machine with a single active 24 GB RTX 4090 and one AMD EPYC 9534 CPU socket.
- 中文（约 40 字）：Axel Labs称：一张活跃的4090跑通748B模型，主机常驻内存占468.1 GiB。
- 时刻：官方页面只标 December 3, 2026，未给时刻。
- 级别：L1，厂商自家测试（非独立第三方评测），正文需点明。
- 限定词与数字原句（逐字）：
  - "One active NVIDIA GeForce RTX 4090. The filmed dashboard shows 22.7 of 24.0 GiB of VRAM in use. The other three installed GPUs show 1 MiB each and zero utilization."
  - "The Axel Engine used 468.1 GiB of resident host RAM while serving the original FP8 + MXFP4 weights at their release precision."
  - "It generated 6,862 output tokens in 91.61 seconds, averaging 78.76 tokens per second during decode and 74.91 tokens per second end to end, including the 4.50-second wait for the first token."
  - "In a separate benchmark on the same machine, 18 shorter prose and coding requests, each with a 256-token output limit, averaged 42.81 committed decode tok/s in aggregate."
  - 128K 测试："With thinking enabled, DeepSeek returned all three values exactly, each under the correct JSON key. The first token arrived after 196.90 seconds." 输出 183 token。
- 热度：HN 50751970，379 分 / 95 评（12-04 04:30）。Reddit 失败。
- 状态说明：扫描线索的数字（22.7 GiB、468.1 GiB、EPYC 9534、74.91 tok/s、约 196.9 秒首 token）与原文一致。“单张”须带“活跃”，同机另有三张闲置；74.91 tok/s 只对应这一次长输出，同机短提示基准为 42.81 tok/s（解码，聚合）。

## C2 Tailscale v1.106 混合后量子密钥交换

- 一句事实（原文措辞）：Two devices that run version 1.106 or later automatically use a hybrid handshake when establishing a tunnel between them.
- 中文（约 40 字）：Tailscale称两端均为1.106及以上时，隧道自动加入ML-KEM-768混合握手。
- 时刻：博客标 "December 03, 2026"，未给时刻。changelog 中该功能首次出现在 "Dec 2, 2026" 条目（v1.106.3）；1.106.0–1.106.2 为候选版，"intended for testing only"；12-03 条目为 v1.106.4。
- 级别：L1（官方博客与官方 changelog）。
- 限定词与原句（逐字）：
  - "If either device runs an earlier version, the connection falls back to the standard WireGuard handshake."
  - "Any attacker would have to break both WireGuard and ML-KEM-768 to recover keys from traffic recorded from updated Tailscale clients."
  - "This is the first concrete step of our PQC transition, which will continue into the next year."
  - changelog（链接标记已去除）："WireGuard handshakes between peers on Tailscale v1.106 or later include ML-KEM-768 (Noise IKhfs), protecting against store now, decrypt later post-quantum attacks." 平台标注 All Platforms。
  - 可验证字段：`tailscale status --json` reports "Protocol": "wg-v1-ts-pqh-v1"（changelog 12-03 条目）。
- 热度：HN 50750276，486 分 / 94 评（12-04 02:29）。
- 状态说明：版本、自动启用、旧版回退、ML-KEM-768 均已找到。“覆盖身份认证”原文未提，只写保护已录制流量不被未来攻击解密。未见关闭开关。

## C3 OpenEuroLLM Prelude 9B

- 一句事实（原文措辞）：We're proud to announce Prelude 9B, the first official model from the OpenEuroLLM consortium: a dense, text-only base model and the opening note of a new model family.
- 中文（约 40 字）：OpenEuroLLM首个官方模型Prelude 9B：稠密纯文本基座，Apache 2.0，约10T token。
- 时刻：博客索引标 "Dec. 2, 2026"，未给时刻；HN 首帖 12-04 01:32。
- 级别：L1。
- 摘句（逐字）：
  - "This release includes the base model, pre-anneal and post-anneal checkpoints (instruct pending), intermediate checkpoints, the training data, the training configuration and code, W&B training logs, and evaluation results — all under Apache 2.0."
  - "It was trained on the European supercomputer Leonardo (CINECA) with 1,024 GPUs on approximately 10 trillion tokens"
  - "It was trained with a context length of 4K which was extended to support 256k tokens."
  - 数据限定（脚注）："Data available for pre-annealing phase, still being packed for the annealing phase (coming soon)."
  - 指令版："prelude-instruct (WIP, coming soon)"；"We will be releasing a post-trained version in the next few weeks."
  - 能力限定："Prelude has not been instruction-tuned, aligned, or safety-filtered."
- 热度：HN 50749376，945 分 / 259 评（12-04 01:32）；模型卡 HN 50758965，1 分（18:27）。
- 状态说明：Apache 2.0、约 10T token、1,024 GPU、256k 上下文、检查点与代码、日志均已找到。“开放训练数据”只对预退火阶段成立，退火阶段数据 "coming soon"；指令版未发布。

## C4 开放权重落后闭源的天数（Raschka）

- 一句事实（原文措辞）：Several flagship open-weight releases were roughly 2 to 6 months behind at launch.
- 中文（约 40 字）：作者按AA Progress Index v1估算，开源旗舰发布时落后约2–6个月。
- 时刻：页面 "Dec 3, 2026"，未给时刻。
- 作者身份：个人站作者，自称 "LLM Research Engineer"（`c-c4-raschka-about.*`）。本帖是其个人博客的自算分析，不属于 L1–L3 任一类，本表按 L4 处理，最终级别交主执行方定。
- 所用指标：AA Progress Index v1（页面原句 "To compare models over time on a common scale, I used the Artificial Analysis Progress Index v1."）。AA 定义页（L3）："We recommend the Intelligence Index for choosing a model today, and the Progress Index v1 for comparing models over longer time periods."
- 计算方法（逐字）："For each major pen-weight model release listed there [sic], it takes the day its weights became public and then looked back to the first day a (publicly available) proprietary model matched or exceeded its score."
- 天数口径（逐字）：
  - "64 days in the plot is the lag when Kimi’s weights became public on November 4."（Kimi K3.1 Pro，发布时）
  - "93 days in the table is the lag as of December 3, 29 days after the weights release."（Kimi K3.1 Pro，截至 12-03）
  - "The gap was 175 days when Ergo’s weights came out on December 1."（Amazon Ergo，发布时）
  - "a level Claude Fable 5 had reached 177 days earlier (about 6 months)"（Ergo 的分数，截至 12-03）
- 作者的局限（逐字）："Labs may have reached these scores earlier with private models."
- 热度：HN 50748168，764 分 / 597 评（12-04 00:22）。
- 状态说明：扫描的“64/93/177 天”混用了两种时点：64 与 93 是 Kimi 的数，177 是 Ergo 截至 12-03 的落后，Ergo 发布时是 175 天。正文引用须分开写。

## C5 OpenAI 年化营收未达 Q4 内部目标（WSJ，经转述）

- 一句事实（原文措辞）：OpenAI ended November with about $50 billion in annualized revenue, nearly 20% below its internal fourth-quarter target, the Wall Street Journal reported.
- 中文（约 40 字）：据WSJ报道（经CNBC转述）：OpenAI年化营收约500亿美元，低于Q4内部目标近20%。
- 一手来源：WSJ 原文未取得（`https://www.wsj.com/tech/ai/anthropic-ipo-openai-funding-a98add56`，401 人机验证页，未绕过）。转述：CNBC `c-c5-cnbc.*`，Guardian `c-c5-guardian.*`。
- 时刻：CNBC 页面标注发布于 2026 年 12 月 4 日美东时间 4:13 AM（北京 17:13），更新于美东 5:35 AM（北京 18:35）。Guardian "First published on Fri 4 Dec 2026 04.02 EST"（北京 17:02）。WSJ 时刻未知。
- 级别：L4（据 WSJ 报道），消息源为匿名知情人士。
- 口径（CNBC 转述，逐字）：
  - "The company combines revenue from active subscriptions with an estimate of what customers would spend over a year at their recent rate of product usage."
  - "OpenAI ended the month of November with $50 billion in its measure of annualized revenue — about the same as where it was two months ago -- according to people familiar with the matter cited by the Journal."
  - "The total is almost 20% lower than OpenAI's internal target, the WSJ said."
- 背景数字（同一篇 CNBC，逐字，须并列，不取舍）："The company told investors that it hit roughly $50 billion in annualized revenue at the end of September, lower than the $68 billion previously widely reported."（CNBC 引用 2026/09/29 DevDay 直播页）。这是此前广泛报道的 680 亿与公司自述的 9 月底 500 亿之间的口径差，与 11 月底 500 亿不构成冲突。
- OpenAI 回应：CNBC 更新时 "OpenAI did not immediately respond to CNBC's request for comments."；Guardian 引述发言人原话（转述）："We are still in the very early stages of realising the economic potential of this technology," an OpenAI spokesperson said. "Our advertising business is scaling rapidly, and we’re unlocking significant new commercial opportunities in areas like cybersecurity."（该回应未直接回应营收数字。）
- 热度：HN 50760716（Guardian 页）117 分 / 15 评（12-04 21:52，查询 12-05 00:55）；WSJ 链接帖 HN 50755479 3 分（10:15）、HN 50759372 2 分（19:26）。
- 状态说明：数字与“近 20%”均有 CNBC 转述支持，WSJ 原文不可读，本条为 L4 转述。

## C6 Meta：AI 辅助 AEGIS-128L 密码分析

- 一句事实（原文措辞）：We beat the best published cryptanalysis results on two distinct fronts: Our attacks went further into the cipher than earlier published work, and they needed only a tiny fraction of the data.
- 中文（约 40 字）：Meta称AI辅助下，简化4轮结果超过已发表工作，完整10轮无发现。
- 时刻：页面 "POSTED ON DECEMBER 2, 2026"，未给时刻。
- 级别：L1（官方工程博客）。
- 摘句（逐字）：
  - "we reach four of 10 rounds where the best published result (Shiraya et al., IET Information Security, 2023) reaches 2, and we do it with 2¹⁶ queries — 65,536 encryptions — against their 2¹²⁸"（链接标记已去除）
  - "On an internal level, we match the published six-round reach using 2⁹⁶ times less data"
  - "The full 10-round cipher came through the campaign with no cryptanalytic finding against it;"
  - 限定："all of them assume an adversary who chooses the nonce, which real deployments do not grant."
  - 证明状态："In this work the four-round observable result is a measurement; a separate proof by Shay Gueron is forthcoming."；"The six-round internal result carries our proof for every key."
  - AI 反向审查："It found four genuine defects"（第三组，对抗式模型）
  - 错误一例："The first review found a genuinely confounded control in the proof ... concluded the proof claim should be refuted. That overarching conclusion was wrong."
  - 模型："Campaigns 1 and 2 ran on Anthropic’s Claude Opus 5; Campaign 3 ran on an internal Meta model; Campaign 4 combined Claude Opus 5 and OpenAI Codex GPT-5.6."
  - 非基准："Because each model worked on different tasks, this is not a benchmark of AI models."
  - 全文："The full paper, including the proof and the complete limitations discussion, is in preparation."
- 热度：HN 关键词 "AEGIS-128L" 检索无本帖（仅一条 2018 年论文）。Reddit 失败。
- 状态说明：已找到。4 轮结果是测量，证明待发表；"not a benchmark" 为原文自述。

## C7 Anthropic 可解释性团队调整研究优先级

- 一句事实（原文措辞）：Over the past year, our priorities have shifted substantially, focusing more on research which we believe is likely to impact AI safety work either immediately or in the medium term (6 to 18 months).
- 中文（约 40 字）：Anthropic可解释团队：重心转向6–18个月内可影响安全工作的研究。
- 时刻：页面 "Published December 3rd, 2026."，未给时刻。作者 Jack Lindsey（页面署名）。
- 级别：L1（官方研究页）。
- 对照原句（逐字）："Historically, the primary focus of Anthropic's interpretability team has been a long-term research agenda aimed at fully understanding the mechanisms of neural network models"
- 新方向（页面列出的六项，首句逐字）：
  - White-box monitoring. "Detect unverbalized misaligned reasoning in frontier models if and when it occurs, while building confidence that our methods would reliably catch such reasoning."
  - Root-causing problematic behaviors. "When we see Claude behaving in misaligned ways, what factors (in the context, or in training) drove the behavior?"
  - Mechanistic localization. "Identify the model components involved in specific behavioral and alignment problems."
  - Generalization science. "Understand how training affects behavior, so that we can better predict how different training algorithms and data mixtures will contribute to model alignment."
  - Metamodel development. "Build more accurate and informative tools for decoding model internals."
  - Basic science of LLM cognition. "Improve the conceptual frameworks we use to reason about model cognition."
- 限定（逐字）："our current assessment is that these white-box monitoring methods are not yet reliable enough to serve as a primary line of defense"
- 热度：HN 50756467（检索 "Interpretability Team Priorities Update"，标题为 HN 记录），1 分 / 0 评（12-04 12:31）。
- 状态说明：已找到。"(6 to 18 months)" 是页面对“中期”的定义，不是完成时限。

## C8 MiniMax M4：参数、价格与权重开放

- 一句事实（原文措辞）：Natively multimodal with 2.74 trillion total parameters, 66 billion active parameters per token, and a 1-million-token context window, it is the most intelligent model we have ever trained.
- 中文（约 40 字）：MiniMax称M4总参2.74T、激活66B、1M上下文；权重“希望”数周内开放。
- 时刻说明：
  - 博客正文无可见日期。页面结构化数据 datePublished 为 2026-12-04T12:00:00Z（北京 20:00），与 HN 上 12-04 00:08 已有博客链接冲突，不作为发布时刻。
  - GitHub API：仓库 created_at 2026-12-03 15:05 北京（`c-c8-github-api-repo.json`）；HN 首个 GitHub 链接 12-03 23:52；README 最近一次提交 12-04 15:22（"Remove duplicate README title"，`c-c8-github-api-commits.json`）。
  - 因此官方发布时刻仍待核；下界可取仓库创建时刻 12-03 15:05，上界不能确定。
- 级别：L1（官方博客、GitHub README、价格页）。
- 价格（官方价格页，表格）：MiniMax-M4 输入 $0.80、输出 $3.10、Prompt caching Read $0.05，单位 $ / M tokens。博客原句："API pricing is $0.80 per million input tokens, $3.10 per million output tokens, and $0.05 per million cached input tokens."，两处一致。
- 权重时间（逐字，关键限定）：
  - 博客："Following the completion of internal and third-party safety evaluations, we will continue to open-source the model weights. We hope to complete this within the next few weeks."
  - GitHub README（抓取时版本）："We will release the weights soon."
- 公开版限定（博客，逐字）："we have attenuated certain cybersecurity capabilities in the publicly released general-purpose version, and will separately offer a dedicated Cyber edition to compliant security research institutions."
- 热度：HN 50747624（HN 标题为 MiniMax-M4, an open-weight, natively multimodal Mixture-of-Experts model，指向 GitHub 页）549 分 / 189 评（12-03 23:52）；博客帖 HN 50747918 4 分（12-04 00:08）；价格页帖 HN 50752142 1 分（12-04 04:42）。
- 往期核对：`daily-scan.md` 的“已发过”与“近 3 天速览已收”中未见 M4 条目。
- 状态说明：参数、上下文、价格已找到。“数周内”是原文的 "hope" 与 "soon"，不是确定承诺；且须在内外部安全评估完成后。HN 标题写 "open-weight"，但原页写明权重尚未发布。

---

## 待复核（主执行方注意）

- C5 的 WSJ 原文未取得；如要以 WSJ 为一手来源，需在可访问的渠道人工核对，不绕过付费墙或人机验证。
- C8 发布时刻须以官方公告或博客修订时间核对；现有证据只给出仓库创建的下界。
- C3 指令版与退火阶段数据发布后需回查。
- C4 级别（L4 或其他）交主执行方定。
