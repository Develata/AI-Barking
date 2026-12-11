# b 组取证索引（barking digest，2026-12-12T01:43:31+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| arxiv-abs | ok | `b-arxiv-abs.txt`（8 KB） | https://arxiv.org/abs/2612.05657 |
| arxiv-pdf | ok：响应为 PDF，按 180 秒限时重新请求 | `b-arxiv-pdf.txt`（415 KB） | https://arxiv.org/pdf/2612.05657 |
| openrouter-harness | ok | `b-openrouter-harness.txt`（22 KB） | https://openrouter.ai/blog/insights/what-is-an-agent-harness |
| minimax-repo | ok | `b-minimax-repo.txt`（43 KB） | https://github.com/MiniMax-AI/minimax-code |
| minimax-abs | ok | `b-minimax-abs.txt`（10 KB） | https://arxiv.org/abs/2612.13801 |
| minimax-pdf | ok：响应为 PDF，按 180 秒限时重新请求 | `b-minimax-pdf.txt`（220 KB） | https://arxiv.org/pdf/2612.13801 |
| harnesstax-site | ok | `b-harnesstax-site.txt`（1 KB） | https://harnesstax.github.io/ |
| hn-49733726 | ok | `b-hn-49733726.txt`（50 KB） | https://news.ycombinator.com/item?id=49733726 |
| arena-blog | ok | `b-arena-blog.txt`（25 KB） | https://arena.ai/blog/coding-agents-harness-tax |
| cn-163-harness | ok | `b-cn-163-harness.txt`（52 KB） | https://www.163.com/dy/article/LDNRRM110511AQHO.html |
| cn-tencentcloud | ok | `b-cn-tencentcloud.txt`（25 KB） | https://cloud.tencent.com.cn/developer/article/2807025 |
| cn-agihunt | ok | `b-cn-agihunt.txt`（8 KB） | https://agihunt.info/papers/2612.05657 |
| cn-mozhenzhen | ok | `b-cn-mozhenzhen.txt`（23 KB） | https://m.mozhenzhen.com/en/news/coding-agent-harness-tax-cost-20261211 |

热度：`docs/2612/1210/sources/b-heat.json`

## 命中

### 「Fable 5」（别名：Claude Fable 5）

- `b-arena-blog.txt`（3 处）
  - 374：…una offers the lowest cost on both benchmarks, while Claude Fable 5 reaches the highest success rate on SWE-bench Lite. Kimi K3…
  - 376：Fable 5 achieves a slightly higher success rate in Claude Code than…
  - 384：…ilar numbers of turns at substantially different costs. For Fable 5 on SWE-bench Lite, Pi and Claude Code average 15.4 and 15.3…
- `b-arxiv-abs.txt`（1 处）
  - 36：… effect on cost, which we call the harness tax. With Claude Fable 5 on Terminal-Bench 4.0, for example, Claude Code costs $2.1\…
- `b-arxiv-pdf.txt`（123 处，列前 3）
  - 20：… we call the harness tax. With Claude Fable 5 on Terminal-Bench 4.0, for example, Claude Code costs 2.1× …
  - 31：… NTRODUCTION Fable 5 Prefix Accumulated context …
  - 40：…(GitHub, 2026). Coding agents have two Claude Fable 5 in three harnesses on Terminal-Bench 4.0. No
- `b-cn-agihunt.txt`（1 处）
  - 33：Fable 5,TB4Claude Code vs Pi$26.26 vs $12.24(2.1×),成功率 28.6% vs 33.…
- `b-cn-mozhenzhen.txt`（6 处，列前 3）
  - 88：…，做完校正后直接归零。36 组成绩相近的对比里，外壳差价中位数是 1.33 倍，高点冲到 5.1 倍。用 Claude Fable 5 跑 SWE-bench Lite，Claude Code 成本是 Pi 的 2.0 倍，成功率只高 1.1 个百分点；…
  - 118：第一大漏口是压根用不上的工具声明。SWE-bench Lite 跑 Claude Fable 5，Claude Code 多花的钱里 94% 来自固定前缀，首轮就背着 33.5K 输入 Token，题目本身只有约 6…
  - 134：底层换成海外主力模型，这笔外壳税更肉疼。对照下面模真真 12 月 11 日凌晨实时行情，Claude Fable 5.2 和 Claude Opus 5.5 不但官价与中转价高，近 30 天公开验真一致率也只停在 43.8% 和 62.…

### 「Opus 5.5」（别名：Claude Opus 5.5）

- `b-arxiv-pdf.txt`（135 处，列前 3）
  - 60：… Fable 5 Opus 4.8 Opus 5.5 Sonnet 4.6 Haiku 4.5 GPT-5.6 Sol G…
  - 81：… Opus 5.5
  - 215：… models across all three: Claude Fable 5, Claude Opus 5.5,
- `b-cn-agihunt.txt`（1 处）
  - 41：成功率真正分化的少数场景,原因都在系统层。Pi 不压缩大图、bash 无默认超时,Opus 5.5 的 70 次 TB-Science 运行里 5 次死在外部限制;Claude Code 把图片压到约 0.7 MB,同…
- `b-cn-mozhenzhen.txt`（7 处，列前 3）
  - 128：话说回来，Pi 这种只有四个工具的轻壳也没法处处通吃。伯克利在 70 道长程科研题 TB-Science 上测 Opus 5.5，Pi 有 5 次倒在系统上限上，Claude Code 是 0 次。其中 4 次因为 Pi 不压缩大图，读到第 18 …
  - 134：…，这笔外壳税更肉疼。对照下面模真真 12 月 11 日凌晨实时行情，Claude Fable 5.2 和 Claude Opus 5.5 不但官价与中转价高，近 30 天公开验真一致率也只停在 43.8% 和 62.5%，12 月 10 日单日异常率分别达…
  - 142：Claude Opus 5.5¥26.74 / ¥133.7¥2.60 / ¥12.73（约 1.0 折）62.5%（786 份/134 家稳过）26…
- `b-openrouter-harness.txt`（5 处，列前 3）
  - 169：Claude Opus 5.5 · Claude Code$0.136$0.305$1.390$9.092
  - 171：Claude Opus 5.5 · Codex$0.062$0.540$4.147n/a
  - 173：Claude Opus 5.5 · Hermes Agent$0.021$0.200$1.340$8.480

### 「Opus 4.8」（别名：Claude Opus 4.8）

- `b-arxiv-pdf.txt`（82 处，列前 3）
  - 60：Fable 5 Opus 4.8 Opus 5.5 Sonnet 4.6 Haiku 4.5 GPT…
  - 216：… Claude Opus 4.8, Claude Sonnet 4.6, Claude Haiku 4.5,
  - 274：Claude Opus 4.8 Codex vs. Pi 1.8× +0.0

### 「Sonnet 4.6」

- `b-arena-blog.txt`（1 处）
  - 394：The result extends beyond Opus and beyond Claude Code. Sonnet 4.6 solves 68.9% of attempts in Codex versus 66.7% in Claude Co…
- `b-arxiv-pdf.txt`（63 处，列前 3）
  - 60：… Fable 5 Opus 4.8 Opus 5.5 Sonnet 4.6 Haiku 4.5 GPT-5.6 Sol GPT-5.6 Luna …
  - 216：… Claude Opus 4.8, Claude Sonnet 4.6, Claude Haiku 4.5,
  - 300：…mpare its Science, Opus 4.8 on TB-Science, and Sonnet 4.6 on TB4

### 「Haiku 4.5」

- `b-arxiv-pdf.txt`（65 处，列前 3）
  - 60：…5 Opus 4.8 Opus 5.5 Sonnet 4.6 Haiku 4.5 GPT-5.6 Sol GPT-5.6 Luna Kimi K3
  - 216：… Claude Opus 4.8, Claude Sonnet 4.6, Claude Haiku 4.5,
  - 420：except Haiku 4.5), and these extra turns account for most of

### 「GPT-5.6 Sol」（别名：Sol）

- `b-arena-blog.txt`（4 处，列前 3）
  - 206：Language models are changing how we build software and solve computational problems [1] [https://www.anthropic.com/res…
  - 208：… remains unclear. Could another harness help the same model solve more tasks or reduce costs?
  - 374：…-weight model, is close to the Pareto frontier near GPT 5.6 Sol in SWE-Bench Lite, and sits just below the Pareto frontier …
- `b-arxiv-abs.txt`（1 处）
  - 36：… the harness adds cost and when it changes what a model can solve. We evaluate eight models in three production harnesses (…
- `b-arxiv-pdf.txt`（225 处，列前 3）
  - 17：… and when it changes what a model can solve. We evaluate eight models in three production harnesses (…
  - 26：…ge inputs. We also modify five components one at a time to isolate the effects of harness
  - 60：…4.8 Opus 5.5 Sonnet 4.6 Haiku 4.5 GPT-5.6 Sol GPT-5.6 Luna Kimi K3
- `b-cn-agihunt.txt`（3 处）
  - 37：Codex 开启 subagentsTB2,Sol成本 3.0×,成功率 60.0% vs 63.3%,无可检测差异
  - 41：…答案」,subagents 在 21 次 TB-Science 运行里抓了 benchmark 材料,这部分算失败的话,Sol 的通过任务数从 21 掉到 15(Pi 是 14)。
  - 43：组件消融:把工具输出截到 2,000 token,成本降 26%(Luna)、14%(Sol);把 Claude Code 的 compaction 阈值从 167K 提前,成本升 1.47–1.70×,成功率掉…
- `b-cn-mozhenzhen.txt`（5 处，列前 3）
  - 134：…价位 GPT-6.2 Astra 中转价比 Claude Fable 5.2 便宜 5.19 倍，连同 GPT-6.2 Sol、DeepSeek V4.1 Flash、MiniMax-M4 和 Gemini 4 Neon，验真一致率全稳在 86.…
  - 148：GPT-6.2 Sol¥13.37 / ¥66.85¥0.53 / ¥2.50（约 0.4 折）88.2%（1,359 份/207 家稳过）6…
  - 158：…密钥的 MiniMax Code。把 90% 的读写和测试交给 DeepSeek V4.1 Flash、GPT-6.2 Sol 或 MiniMax-M4，遇上吞大量图片或怕命令卡死的重活，再切回带图压与超时保护的 Claude Code 或 Mi…
- `b-cn-tencentcloud.txt`（3 处）
  - 15：…nt.com.cn/voc/?from=20703&from_column=20703]控制台 [https://console.cloud.tencent.com.cn/?from=20063&from_column=20063]
  - 609：数据安全 [https://cloud.tencent.com.cn/solution/data_protection?from=20064&from_column=20064]
  - 621：小程序开发 [https://cloud.tencent.com.cn/solution/la?from=20064&from_column=20064]
- `b-hn-49733726.txt`（9 处，列前 3）
  - 36：… have customized parts of it, and will do more, but it is a solid foundation and comes with more out of the box than pi
  - 148：…of their lives as well. hard to tell if frontier models can solve more problems because of that or not.
  - 200：…e the native harness”, which I don’t think is an acceptable solution.
- `b-minimax-pdf.txt`（26 处，列前 3）
  - 152：model can solve a harder problem or sustain a longer horizon on its own. …
  - 285：…tier workers on routine and delegated work while keeping M4 solo for complex
  - 322：…lash or DeepSeek-V4.1-Flash-1017 workers M4 solo for tightly coupled,
- `b-minimax-repo.txt`（12 处，列前 3）
  - 75：Nonprofits [https://github.com/solutions/industry/nonprofits]
  - 79：Healthcare [https://github.com/solutions/industry/healthcare]
  - 81：Financial services [https://github.com/solutions/industry/financial-services]
- `b-openrouter-harness.txt`（6 处，列前 3）
  - 185：GPT-6.1 Sol · Claude Code$0.042$0.102$0.396$2.238
  - 187：GPT-6.1 Sol · Codex$0.030$0.100$0.469$2.708
  - 189：GPT-6.1 Sol · Hermes Agent$0.021$0.070$0.424$3.096

### 「GPT-5.6 Luna」（别名：Luna）

- `b-arena-blog.txt`（1 处）
  - 374：…es a similar success rate at substantially different costs. GPT-5.6 Luna offers the lowest cost on both benchmarks, while Claude Fab…
- `b-arxiv-pdf.txt`（147 处，列前 3）
  - 60：…5 Sonnet 4.6 Haiku 4.5 GPT-5.6 Sol GPT-5.6 Luna Kimi K3
  - 78：GPT-5.6 Luna: 5.1× cost
  - 146：Luna on SWE-bench Lite, Claude Code’s subagents account …
- `b-cn-163-harness.txt`（1 处）
  - 558：aiXcoder开源aiXdecision-4B决策模型，超越Jev1.14、GPT-6 Luna Decisions，软件工程迎来决策SOTA模型 [https://www.163.com/dy/article/LD…
- `b-cn-agihunt.txt`（2 处）
  - 39：…调用次数近似平方增长;TB4 上累积上下文占 Claude Code 额外成本的 51%。subagents 是放大器:GPT-5.6 Luna 在 SWE-bench Lite 上 5.1× 的 harness tax,72% 来自 subagent 调用。
  - 43：组件消融:把工具输出截到 2,000 token,成本降 26%(Luna)、14%(Sol);把 Claude Code 的 compaction 阈值从 167K 提前,成本升 1.47–1…
- `b-cn-mozhenzhen.txt`（2 处）
  - 88：… Pi 的 2.0 倍，成功率只高 1.1 个百分点；拉到长任务 TB4，花费翻到 2.1 倍，成功率没有显著差距。换 GPT-5.6 Luna 跑 SWE-bench Lite，Claude Code 直接贵到 Pi 的 5.1 倍，成功率只多 2.2 个百分点…
  - 124：…伯克利测出 Codex 开子 Agent 在 TB2 贵到 3.0 倍、Claude Code 拉子 Agent 吃掉 GPT-5.6 Luna 5.1 倍差价里的 72%，可 MiniMax 和 OpenRouter 却说子 Agent 能省 55% 到 80%…
- `b-openrouter-harness.txt`（5 处，列前 3）
  - 199：…ku with 4 or 44 tools and caching on or off; two used GPT-6 Luna with automatic caching. The extra 40 tools were unused synt…
  - 213：GPT-6 Luna4Automatic52,0070$0.00033
  - 215：GPT-6 Luna44Automatic511,51910,706$0.00030

### 「Kimi K3」

- `b-arena-blog.txt`（2 处）
  - 370：…figure subscription keys and control agent turns. We access Kimi K3 via Fireworks AI, using the single native thinking mode for…
  - 374：…Fable 5 reaches the highest success rate on SWE-bench Lite. Kimi K3, an open-weight model, is close to the Pareto frontier near…
- `b-arxiv-pdf.txt`（82 处，列前 3）
  - 60：… Haiku 4.5 GPT-5.6 Sol GPT-5.6 Luna Kimi K3
  - 217：… GPT-5.6 Sol, GPT-5.6 Luna, and the open-weight Kimi K3.
  - 299：… amount in four comparisons: Kimi K3 on TB4 and TB-
- `b-cn-agihunt.txt`（1 处）
  - 21：研究分三层。第一层整体对比:8 个模型(五个 Claude 模型、两个 GPT-5.6 变体、开源的 Kimi K3)分别装进 Claude Code、Codex CLI 和开源 Pi,跑 SWE-bench Lite、Terminal…

### 「SWE-bench Lite」

- `b-arena-blog.txt`（8 处，列前 3）
  - 210：…odels and three harnesses—Claude Code, Codex CLI, and Pi—on SWE-bench Lite and Terminal-Bench 2.0 [8] [https://www.swebench.com/lite] …
  - 364：… on the same 30 randomly sampled tasks from each benchmark: SWE-bench Lite and Terminal-Bench 2.0. We run each pair three times per ta…
  - 368：For SWE-bench Lite, we block external network access from all task containers,…
- `b-arxiv-abs.txt`（1 处）
  - 36：…tion harnesses (Claude Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Bench 2.0 and 4.0, and Terminal-Bench Science 0.1…
- `b-arxiv-pdf.txt`（147 处，列前 3）
  - 18：… Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Bench 2.0 and 4.0, and Terminal-Bench
  - 63：(a) SWE-bench Lite …
  - 104：… Fable 5 on SWE-bench Lite, for example, Claude Code
- `b-cn-agihunt.txt`（2 处）
  - 21：… GPT-5.6 变体、开源的 Kimi K3)分别装进 Claude Code、Codex CLI 和开源 Pi,跑 SWE-bench Lite、Terminal-Bench 2.0/4.0、Terminal-Bench Science 四个 benchmark,…
  - 39：钱的去向分任务长短。短任务大头是 prefix:SWE-bench Lite 上 Claude Code 的 23 个工具有 18 个从未被调用,其定义占成本的 31%;首次调用带 32K 输入 …
- `b-cn-mozhenzhen.txt`（3 处）
  - 80：…款模型分别塞进 Claude Code、Codex CLI、开源工具 Pi 和部分对比里的 Cursor CLI，横跨 SWE-bench Lite、TB2、TB4 和 TB-Science 四套测试。同一天，MiniMax 也公开 53 页报告并按 MIT 协议开源…
  - 88：…。36 组成绩相近的对比里，外壳差价中位数是 1.33 倍，高点冲到 5.1 倍。用 Claude Fable 5 跑 SWE-bench Lite，Claude Code 成本是 Pi 的 2.0 倍，成功率只高 1.1 个百分点；拉到长任务 TB4，花费翻到 2.…
  - 118：第一大漏口是压根用不上的工具声明。SWE-bench Lite 跑 Claude Fable 5，Claude Code 多花的钱里 94% 来自固定前缀，首轮就背着 33.5K 输…

### 「Terminal-Bench 2.0」（别名：TB2）

- `b-arena-blog.txt`（5 处，列前 3）
  - 210：…nesses—Claude Code, Codex CLI, and Pi—on SWE-bench Lite and Terminal-Bench 2.0 [8] [https://www.swebench.com/lite] [9] [https://arxiv.org/…
  - 364：…domly sampled tasks from each benchmark: SWE-bench Lite and Terminal-Bench 2.0. We run each pair three times per task to capture variation…
  - 374：… SWE-Bench Lite, and sits just below the Pareto frontier on Terminal-Bench 2.0. However, these models show no substantial performance diff…
- `b-arxiv-abs.txt`（1 处）
  - 36：…Claude Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Bench 2.0 and 4.0, and Terminal-Bench Science 0.1. For a fixed model,…
- `b-arxiv-pdf.txt`（227 处，列前 3）
  - 18：… Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Bench 2.0 and 4.0, and Terminal-Bench
  - 27：…gents in Codex, for instance, increases the cost by 3.0× on Terminal-Bench 2.0
  - 63：… (b) TB2
- `b-cn-agihunt.txt`（2 处）
  - 21：… Kimi K3)分别装进 Claude Code、Codex CLI 和开源 Pi,跑 SWE-bench Lite、Terminal-Bench 2.0/4.0、Terminal-Bench Science 四个 benchmark,共 7,092 次运行,Cursor …
  - 37：Codex 开启 subagentsTB2,Sol成本 3.0×,成功率 60.0% vs 63.3%,无可检测差异
- `b-cn-mozhenzhen.txt`（2 处）
  - 80：…Code、Codex CLI、开源工具 Pi 和部分对比里的 Cursor CLI，横跨 SWE-bench Lite、TB2、TB4 和 TB-Science 四套测试。同一天，MiniMax 也公开 53 页报告并按 MIT 协议开源了 Mi…
  - 124：第三笔容易把人绕晕，叫子 Agent 账。为什么伯克利测出 Codex 开子 Agent 在 TB2 贵到 3.0 倍、Claude Code 拉子 Agent 吃掉 GPT-5.6 Luna 5.1 倍差价里的 72%…

### 「Terminal-Bench 4.0」（别名：TB4）

- `b-arxiv-abs.txt`（1 处）
  - 36：…cost, which we call the harness tax. With Claude Fable 5 on Terminal-Bench 4.0, for example, Claude Code costs $2.1\times$ as much as Pi, …
- `b-arxiv-pdf.txt`（228 处，列前 3）
  - 20：… we call the harness tax. With Claude Fable 5 on Terminal-Bench 4.0, for example, Claude Code costs 2.1× as
  - 40：…have two Claude Fable 5 in three harnesses on Terminal-Bench 4.0. No
  - 80：(c) TB4 …
- `b-cn-agihunt.txt`（3 处）
  - 33：Fable 5,TB4Claude Code vs Pi$26.26 vs $12.24(2.1×),成功率 28.6% vs 33.3%,无…
  - 39：…,任务本身只有约 600。长任务大头是累积上下文和新输出,每次调用都为全部历史再付一次钱,总成本随调用次数近似平方增长;TB4 上累积上下文占 Claude Code 额外成本的 51%。subagents 是放大器:GPT-5.6 Luna 在…
  - 51：…下来再补两点:30–63 个任务的规模,对真实 10% 的成功率差距只有约一半检出率,「无可检测差异」不等于「无差异」;TB4 上 63% 的省钱幅度主要来自单个任务,去掉后只剩 23%。成本统一按官方牌价计,缓存命中后的真实账单会温和一些。
- `b-cn-mozhenzhen.txt`（3 处）
  - 80：…、Codex CLI、开源工具 Pi 和部分对比里的 Cursor CLI，横跨 SWE-bench Lite、TB2、TB4 和 TB-Science 四套测试。同一天，MiniMax 也公开 53 页报告并按 MIT 协议开源了 MiniMa…
  - 88：…-bench Lite，Claude Code 成本是 Pi 的 2.0 倍，成功率只高 1.1 个百分点；拉到长任务 TB4，花费翻到 2.1 倍，成功率没有显著差距。换 GPT-5.6 Luna 跑 SWE-bench Lite，Claude…
  - 122：…缀一致率从 0% 拉到 100%，不走缓存的新输入直降 95.9%。到了长任务，每轮日志反复重读，花费随轮次平方级膨胀，TB4 上累积上下文占了 Claude Code 额外花销的 51%。MiniMax 靠沙盒脚本一次打包多步读写，在 150 …
- `b-minimax-pdf.txt`（3 处）
  - 2183：…side recent unsaturated CLI and scientific-workflow suites (Terminal-Bench 4.0
  - 2193：Terminal-Bench 4.0 CPU (Marten, 2026) 63 × 3 …
  - 2703：Ryan Marten. Terminal-Bench 4.0, 2026.

### 「TB-Science」（别名：Terminal-Bench Science）

- `b-arxiv-abs.txt`（1 处）
  - 36：…benchmarks: SWE-bench Lite, Terminal-Bench 2.0 and 4.0, and Terminal-Bench Science 0.1. For a fixed model, the harness has little effect on su…
- `b-arxiv-pdf.txt`（143 处，列前 3）
  - 80：… (d) TB-Science
  - 108：and Terminal-Bench Science 0.1 (TB-Science, six models; s…
  - 112：a subset of models across TB2, TB4, and TB-Science (Ap- models.
- `b-cn-agihunt.txt`（2 处）
  - 21：…de、Codex CLI 和开源 Pi,跑 SWE-bench Lite、Terminal-Bench 2.0/4.0、Terminal-Bench Science 四个 benchmark,共 7,092 次运行,Cursor CLI 在部分组合上补充。模型固定、按任务配对,用 s…
  - 41：成功率真正分化的少数场景,原因都在系统层。Pi 不压缩大图、bash 无默认超时,Opus 5.5 的 70 次 TB-Science 运行里 5 次死在外部限制;Claude Code 把图片压到约 0.7 MB,同一任务读入 437 张图后通过。拒答…
- `b-cn-mozhenzhen.txt`（2 处）
  - 80：… CLI、开源工具 Pi 和部分对比里的 Cursor CLI，横跨 SWE-bench Lite、TB2、TB4 和 TB-Science 四套测试。同一天，MiniMax 也公开 53 页报告并按 MIT 协议开源了 MiniMax Code 仓库 [ht…
  - 128：话说回来，Pi 这种只有四个工具的轻壳也没法处处通吃。伯克利在 70 道长程科研题 TB-Science 上测 Opus 5.5，Pi 有 5 次倒在系统上限上，Claude Code 是 0 次。其中 4 次因为 Pi 不…

### 「Claude Code」

- `b-arena-blog.txt`（11 处，列前 3）
  - 204：We tested 21 coding agent model–harness combinations across Claude Code, Codex CLI, and Pi to understand how harness choice affects…
  - 210：…del–harness pairs spanning seven models and three harnesses—Claude Code, Codex CLI, and Pi—on SWE-bench Lite and Terminal-Bench 2.0…
  - 216：…r own. So it turns out that your Claude models may not need Claude Code…
- `b-arxiv-abs.txt`（1 处）
  - 36：…ve. We evaluate eight models in three production harnesses (Claude Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Be…
- `b-arxiv-pdf.txt`（365 处，列前 3）
  - 20：…ax. With Claude Fable 5 on Terminal-Bench 4.0, for example, Claude Code costs 2.1× as
  - 33：…ents are among the largest-volume and most suc- Claude Code 28.6% 52 $26.…
  - 41：… success-rate gap is statistically detectable, yet Claude Code costs
- `b-cn-163-harness.txt`（4 处，列前 3）
  - 287：…MiniMax 的研究团队固定了 M4 模型，使用不同的 Harness 进行测试。其中，MiniMax Code 与 Claude Code 两者得分仅差 0.59 个百分点，MiniMax Code 的原始 Token 消耗却足足少了 57.1 %。
  - 289：…es the Harness Matter for Coding Agents?》的论文中，研究者将 8 款大模型放入 Claude Code、Codex、Pi 等主流 Harness 中，在四项基准测试上进行评估，结果发现了一个颇为反直觉的现象：
  - 309：如果你用过 Claude Code、Codex 等 Coding Agent，其实已经在与 Harness 打交道了。模型决定下一步做什么，Harness…
- `b-cn-agihunt.txt`（7 处，列前 3）
  - 13：把 8 个模型分别装进 Claude Code、Codex、Pi 跑 4 个 benchmark:成功率几乎不受外壳影响,单次成本最多差 5.1 倍,中位数 1.33…
  - 17：…务已占 OpenRouter 2025 年底 token 用量的一半以上,但「外壳本身贡献了什么」一直没有系统测量。选 Claude Code 还是 Codex,其实是在选 harness,而这个选择长期靠直觉。Berkeley 团队做了第一份系统账:固定模型、…
  - 21：…层。第一层整体对比:8 个模型(五个 Claude 模型、两个 GPT-5.6 变体、开源的 Kimi K3)分别装进 Claude Code、Codex CLI 和开源 Pi,跑 SWE-bench Lite、Terminal-Bench 2.0/4.0、Te…
- `b-cn-mozhenzhen.txt`（19 处，列前 3）
  - 76：…天自然流量，当时把 10 到 49 轮对话摆在一起看，Hermes Agent、Codex 和 Kilo Code 跟 Claude Code 也就差出两三成。
  - 80：…://huggingface.co/papers/2612.05657]），11,887 次运行把 8 款模型分别塞进 Claude Code、Codex CLI、开源工具 Pi 和部分对比里的 Cursor CLI，横跨 SWE-bench Lite、TB2、…
  - 88：…壳差价中位数是 1.33 倍，高点冲到 5.1 倍。用 Claude Fable 5 跑 SWE-bench Lite，Claude Code 成本是 Pi 的 2.0 倍，成功率只高 1.1 个百分点；拉到长任务 TB4，花费翻到 2.1 倍，成功率没有显著差…
- `b-cn-tencentcloud.txt`（1 处）
  - 58：…程、终端、浏览器与桌面操作、深度检索的 230 个任务上盲测 8 款主流 harness，得分 57.59%，与最高分 Claude Code 的 58.18% 没有显著差异，单任务 token 少 57.1%，加权成本低 55.1%。
- `b-hn-49733726.txt`（19 处，列前 3）
  - 91：Very curious as well to see comparisons between Claude Code, Codex, Pi, Grok, OpenCode, Crush, etc
  - 154：…g" instead, presumably because it was trained on a bunch of Claude Code traces.
  - 224：One thing I am missing to be able to move out of Claude Code, is the auto mode (and the soft_deny and hard_deny settings…
- `b-minimax-abs.txt`（1 处）
  - 36：…ers, MiniMax Code stands on the Pareto frontier -- matching Claude Code's frontier quality using 57% fewer tokens (less than half t…
- `b-minimax-pdf.txt`（18 处，列前 3）
  - 20：frontier—matching Claude Code’s frontier quality using 57% fewer tokens (less than half t…
  - 28：… MiniMax Code oh-my-pi Claude Code
  - 48：… −57% tokens vs. Claude Code
- `b-minimax-repo.txt`（1 处）
  - 455：…layers, MiniMax Code stands on the Pareto frontier—matching Claude Code's frontier quality using 57% fewer tokens (less than half t…
- `b-openrouter-harness.txt`（10 处，列前 3）
  - 70：…ent, such as your repository, shell, and external services. Claude Code, Codex, and Hermes Agent are examples.
  - 103：…ed tools, and continues until a stopping condition applies. Claude Code describes its loop [https://code.claude.com/docs/en/how-cla…
  - 107：…ing every definition increases the input sent to the model. Claude Code defers MCP tool definitions [https://code.claude.com/docs/e…

### 「Codex」

- `b-arena-blog.txt`（15 处，列前 3）
  - 204：…coding agent model–harness combinations across Claude Code, Codex CLI, and Pi to understand how harness choice affects perfor…
  - 206：…ely that intelligence is used [5] [https://openai.com/index/codex-for-knowledge-work/] [3] [https://arxiv.org/abs/2405.15793]…
  - 208：…ple already use coding agents [7] [https://openai.com/index/codex-for-knowledge-work/], yet the impact of harness choice rema…
- `b-arxiv-abs.txt`（1 处）
  - 36：…te eight models in three production harnesses (Claude Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Bench 2.0…
- `b-arxiv-pdf.txt`（396 处，列前 3）
  - 18：Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Bench 2.0…
  - 27：… design choices. Enabling subagents in Codex, for instance, increases the cost by 3.0× on Terminal-Bench…
  - 34：…ations of language models. Programming Codex 42.9% 79 $23.3…
- `b-cn-163-harness.txt`（3 处）
  - 289：…ss Matter for Coding Agents?》的论文中，研究者将 8 款大模型放入 Claude Code、Codex、Pi 等主流 Harness 中，在四项基准测试上进行评估，结果发现了一个颇为反直觉的现象：
  - 309：如果你用过 Claude Code、Codex 等 Coding Agent，其实已经在与 Harness 打交道了。模型决定下一步做什么，Harness 则负责组织…
  - 433：2026 年 2 月，OpenAI 在《Harness engineering：leveraging Codex in an agent-first world》中，将 Harness Engineering 的视角扩展至整个软件工…
- `b-cn-agihunt.txt`（5 处，列前 3）
  - 13：把 8 个模型分别装进 Claude Code、Codex、Pi 跑 4 个 benchmark:成功率几乎不受外壳影响,单次成本最多差 5.1 倍,中位数 1.33 倍,四工具…
  - 17：…2025 年底 token 用量的一半以上,但「外壳本身贡献了什么」一直没有系统测量。选 Claude Code 还是 Codex,其实是在选 harness,而这个选择长期靠直觉。Berkeley 团队做了第一份系统账:固定模型、换外壳,量化 ha…
  - 21：…个模型(五个 Claude 模型、两个 GPT-5.6 变体、开源的 Kimi K3)分别装进 Claude Code、Codex CLI 和开源 Pi,跑 SWE-bench Lite、Terminal-Bench 2.0/4.0、Terminal…
- `b-cn-mozhenzhen.txt`（12 处，列前 3）
  - 76：…里核过 OpenRouter 的 30 天自然流量，当时把 10 到 49 轮对话摆在一起看，Hermes Agent、Codex 和 Kilo Code 跟 Claude Code 也就差出两三成。
  - 80：…ce.co/papers/2612.05657]），11,887 次运行把 8 款模型分别塞进 Claude Code、Codex CLI、开源工具 Pi 和部分对比里的 Cursor CLI，横跨 SWE-bench Lite、TB2、TB4 和 …
  - 106：Codex (56.90%)5.03M 等效输入
- `b-hn-49733726.txt`（16 处，列前 3）
  - 91：…ery curious as well to see comparisons between Claude Code, Codex, Pi, Grok, OpenCode, Crush, etc
  - 226：Other harnesses like Codex have often on static rules, like the allow/deny of claude c…
  - 240：Codex has an “Approve for me” mode (“Guardian” internally) that d…
- `b-minimax-pdf.txt`（13 处，列前 3）
  - 45：… Codex
  - 2308：…tencil Labs, 2026), OpenCode (OpenCode contributors, 2026), Codex (Ope-
  - 2319：codex 0.153.4 56.90 4.901 …
- `b-openrouter-harness.txt`（7 处，列前 3）
  - 70：…your repository, shell, and external services. Claude Code, Codex, and Hermes Agent are examples.
  - 115：…ed. A sandbox limits what the executing process can access. Codex separates these controls [https://learn.chatgpt.com/docs/sa…
  - 171：Claude Opus 5.5 · Codex$0.062$0.540$4.147n/a

### 「Pi」

- `b-arena-blog.txt`（23 处，列前 3）
  - 204：…del–harness combinations across Claude Code, Codex CLI, and Pi to understand how harness choice affects performance and co…
  - 206：…are and solve computational problems [1] [https://www.anthropic.com/research/how-ai-is-transforming-work-at-anthropic] [2]…
  - 210：…even models and three harnesses—Claude Code, Codex CLI, and Pi—on SWE-bench Lite and Terminal-Bench 2.0 [8] [https://www.s…
- `b-arxiv-abs.txt`（3 处）
  - 36：…t models in three production harnesses (Claude Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Bench 2.0 and…
  - 107：Semantic Scholar [https://api.semanticscholar.org/arXiv:2612.05657]
  - 208：Topic
- `b-arxiv-pdf.txt`（469 处，列前 3）
  - 18：… Code, Codex, Pi) on four benchmarks: SWE-bench Lite, Terminal-Bench 2.0 and…
  - 21：much as Pi, with no statistically detectable gap in success rate. Pi, …
  - 35：…of OpenRouter’s token usage in late Pi 33.3% 40 $12.24
- `b-cn-163-harness.txt`（7 处，列前 3）
  - 191：[https://you.163.com/topic/v1/pub/Pew1KBH9Au.html?from=out_ynzy_xinrukou_3]
  - 289：…ter for Coding Agents?》的论文中，研究者将 8 款大模型放入 Claude Code、Codex、Pi 等主流 Harness 中，在四项基准测试上进行评估，结果发现了一个颇为反直觉的现象：
  - 365：…器侧，系统引入了 run_script 工具，让模型在一个隔离 Worker 中直接用 Playwright 风格的 API 执行 JavaScript。模型可以在一段程序里完成「看、判断、操作、读结果」的完整子目标，只有最终返回值或失败点才进…
- `b-cn-agihunt.txt`（5 处，列前 3）
  - 13：把 8 个模型分别装进 Claude Code、Codex、Pi 跑 4 个 benchmark:成功率几乎不受外壳影响,单次成本最多差 5.1 倍,中位数 1.33 倍,四工具的 P…
  - 21：…模型、两个 GPT-5.6 变体、开源的 Kimi K3)分别装进 Claude Code、Codex CLI 和开源 Pi,跑 SWE-bench Lite、Terminal-Bench 2.0/4.0、Terminal-Bench Scie…
  - 33：Fable 5,TB4Claude Code vs Pi$26.26 vs $12.24(2.1×),成功率 28.6% vs 33.3%,无可检测差异
- `b-cn-mozhenzhen.txt`（16 处，列前 3）
  - 80：…12.05657]），11,887 次运行把 8 款模型分别塞进 Claude Code、Codex CLI、开源工具 Pi 和部分对比里的 Cursor CLI，横跨 SWE-bench Lite、TB2、TB4 和 TB-Science 四…
  - 88：…点冲到 5.1 倍。用 Claude Fable 5 跑 SWE-bench Lite，Claude Code 成本是 Pi 的 2.0 倍，成功率只高 1.1 个百分点；拉到长任务 TB4，花费翻到 2.1 倍，成功率没有显著差距。换 GPT…
  - 90：… 56.87% 到 58.18% 这 1.31 个百分点里。MiniMax 官方在 12 月 9 日发文点明，建在开源 Pi 底座上的 MiniMax Code 拿到 57.59%，跟 58.18% 的 Claude Code 仅差 0.59 …
- `b-hn-49733726.txt`（56 处，列前 3）
  - 13：I also wish the discussion around Pi did not always use cost/token count as the metric. It's ama…
  - 14：…e". But that opencode seems slightly more robust against stupid errors than out of the box Pi due to the additional contex…
  - 19：…O; the harness tries to do to much in my mind. Switching to Pi was a breath of fresh air for me, and I even use hax for so…
- `b-minimax-abs.txt`（3 处）
  - 29：…tps://arxiv.org/search/cs?searchtype=author&query=Li,+Y], Yuping Guo [https://arxiv.org/search/cs?searchtype=author&query=…
  - 108：Semantic Scholar [https://api.semanticscholar.org/arXiv:2612.13801]
  - 209：Topic
- `b-minimax-pdf.txt`（104 处，列前 3）
  - 28：… MiniMax Code oh-my-pi Claude Code
  - 54：… 54 pi Hermes
  - 176：…eport makes three contributions, with deliberately uneven empirical maturity across layers:
- `b-minimax-repo.txt`（31 处，列前 3）
  - 17：CopilotAI coding agent for tasks, projects, and automated work […
  - 47：Build with Copilot [https://github.com/features/ai]
  - 49：Customize Copilot [https://docs.github.com/en/copilot/how-tos/copilot-on-g…
- `b-openrouter-harness.txt`（15 处，列前 3）
  - 70：An AI agent harness connects a model API to an execution environment, such as your repository, shell…
  - 103：… reply, executes permitted tools, and continues until a stopping condition applies. Claude Code describes its loop [https:…
  - 117：5. Limits and stopping

### 「Cursor CLI」

- `b-arxiv-pdf.txt`（52 处，列前 3）
  - 110：We also evaluate Cursor CLI (Möller et al., 2025), another …
  - 218：… its tools, surrounded by seven We also evaluate Cursor CLI (Möller et al., 2025), another
  - 221：… on TB2. Because Cursor CLI does not expose per-call
- `b-cn-agihunt.txt`（1 处）
  - 21：…nch 2.0/4.0、Terminal-Bench Science 四个 benchmark,共 7,092 次运行,Cursor CLI 在部分组合上补充。模型固定、按任务配对,用 sign-flip 检验判断差距是否统计可检测;只有数据能排除 10% 以…
- `b-cn-mozhenzhen.txt`（1 处）
  - 80：…11,887 次运行把 8 款模型分别塞进 Claude Code、Codex CLI、开源工具 Pi 和部分对比里的 Cursor CLI，横跨 SWE-bench Lite、TB2、TB4 和 TB-Science 四套测试。同一天，MiniMax 也公开…

### 「51 of 72」（别名：51）

- `b-arxiv-pdf.txt`（30 处，列前 3）
  - 309：51 of 72 comparisons (37 after Holm correction), compared …
  - 386：… $11.82 $7.51 45% 29%
  - 388：… $5.51 $3.98 21% …
- `b-cn-163-harness.txt`（101 处，列前 3）
  - 357：…Token 消耗分别减少 23 % 和 44 %，请求次数分别减少 28 % 和 36 %。编程得分由 49.1 升至 51.1。
  - 369：….9；OSWorld 2.1 的 108 道任务中，优化后的界面将有完整配对用量记录的运行平均 Token 消耗降低约 51 %，全部计划运行的平均得分由 62.8 升至 69.2。
  - 472：[https://www.163.com/dy/article/LB7VA2FI0511AQHO.html?f=post2020_dy_recommends]
- `b-cn-agihunt.txt`（2 处）
  - 29：成本差 vs 成功率差72 组同模型换 harness成本差 51 组可检测;成功率差仅 2 组,Holm 校正后归零
  - 39：…次调用都为全部历史再付一次钱,总成本随调用次数近似平方增长;TB4 上累积上下文占 Claude Code 额外成本的 51%。subagents 是放大器:GPT-5.6 Luna 在 SWE-bench Lite 上 5.1× 的 harn…
- `b-cn-mozhenzhen.txt`（5 处，列前 3）
  - 88：伯克利团队在 72 组同模型对比里，检出 51 组显著成本差异，成功率差异却只有 2 组，做完校正后直接归零。36 组成绩相近的对比里，外壳差价中位数是 1.33 倍…
  - 122：…9%。到了长任务，每轮日志反复重读，花费随轮次平方级膨胀，TB4 上累积上下文占了 Claude Code 额外花销的 51%。MiniMax 靠沙盒脚本一次打包多步读写，在 150 道编程题省 23% Token、在 63 道 GDPval …
  - 140：Claude Fable 5.2¥53.48 / ¥267.4¥10.38 / ¥51.91（约 1.9 折）43.8%（203 份/28 家稳过）16 测 5 异常（31.2%）
- `b-hn-49733726.txt`（13 处，列前 3）
  - 106：[vote?id=49751057&how=up&goto=item%3Fid%3D49733726#49751057]
  - 107：tomhow [user?id=tomhow] 84 days ago [item?id=49751057] | root [#49736287] | parent [#49737697] | next [#497367…
  - 271：[vote?id=49815251&how=up&goto=item%3Fid%3D49733726#49815251]
- `b-minimax-pdf.txt`（34 处，列前 3）
  - 305：…46.4% input on outputs stay in (−40% / −51% skips repeated
  - 805：…tools inline (Tool Search off) Tool Search, 512k or 1M window
  - 832：fixed budget (512k/1M windows), the 64-tool cap defers all MCP tools from th…
- `b-openrouter-harness.txt`（1 处）
  - 215：GPT-6 Luna44Automatic511,51910,706$0.00030

### 「36 of 72」（别名：36）

- `b-arena-blog.txt`（2 处）
  - 404：… our work on retrieval agents [https://arxiv.org/abs/2605.27361] [13] [https://arxiv.org/abs/2605.27361], shows the value …
  - 448：…guration for Retrieval Agents [https://arxiv.org/abs/2605.27361].” arXiv:2605.27361, May 26, 2026.
- `b-arxiv-pdf.txt`（58 处，列前 3）
  - 125：but a much larger effect on cost. In 36 of 72 comparisons,
  - 311：correction (Appendix B.1.5). In the 36 comparisons with in which subagents fetched be…
  - 651：cost by 26% with Luna (−36% to −12%) and by 14% with …
- `b-cn-163-harness.txt`（15 处，列前 3）
  - 357：…上进行了对照。开启 PTC 后，平均 Token 消耗分别减少 23 % 和 44 %，请求次数分别减少 28 % 和 36 %。编程得分由 49.1 升至 51.1。
  - 618：3个月36篇！港中文等18校综述：视频模型集体变「生成式渲染器」 [https://www.163.com/dy/article/…
  - 740：机器之心 2026-12-11 22:36:11
- `b-cn-agihunt.txt`（1 处）
  - 31：harness tax36 组成功率相近的比较中位数 1.33×,最高 5.1×
- `b-cn-mozhenzhen.txt`（1 处）
  - 88：伯克利团队在 72 组同模型对比里，检出 51 组显著成本差异，成功率差异却只有 2 组，做完校正后直接归零。36 组成绩相近的对比里，外壳差价中位数是 1.33 倍，高点冲到 5.1 倍。用 Claude Fable 5 跑 SWE…
- `b-cn-tencentcloud.txt`（7 处，列前 3）
  - 54：1360
  - 84："直接按榜单切换": [0.92, 0.31, 0.30, 0.34, 0.36],
  - 110："直接按榜单切换": [0.92, 0.31, 0.30, 0.34, 0.36],
- `b-hn-49733726.txt`（72 处，列前 3）
  - 9：[vote?id=49736287&how=up&goto=item%3Fid%3D49733726#49736287]
  - 10：nojs [user?id=nojs] 85 days ago [item?id=49736287] | next [#49736748] [–] [javascript:void(0)]
  - 17：…ser?id=calgoo] 85 days ago [item?id=49737088] | parent [#49736287] | next [#49736859] [–] [javascript:void(0)]
- `b-minimax-pdf.txt`（24 处，列前 3）
  - 115：… Generations and Families . . . . . . . . . . . . . . . . . 36
  - 876：… 545k 613k 545k 1,165k 636k
  - 936：model requests by 28% and 36% (0.72× and 0.64×), mainly by eliminating repeated reads of…
- `b-openrouter-harness.txt`（4 处，列前 3）
  - 94："usage": { "prompt_tokens": 636, "completion_tokens": 50 }
  - 169：Claude Opus 5.5 · Claude Code$0.136$0.305$1.390$9.092
  - 175：Claude Opus 5.5 · Kilo Code$0.155$0.368$1.678$8.248

### 「7,092」（别名：7092）

- `b-arxiv-pdf.txt`（3 处）
  - 109：Terminal-Bench-Science team, 2026a), totaling 7,092 runs. also find …
  - 194：… runs per task for each model–harness pair (7,092 runs in all). Ef-
  - 1030：…Section 3, all four benchmarks 7,092 49,610.48 7,066 601,256 64.04
- `b-cn-agihunt.txt`（1 处）
  - 21：…erminal-Bench 2.0/4.0、Terminal-Bench Science 四个 benchmark,共 7,092 次运行,Cursor CLI 在部分组合上补充。模型固定、按任务配对,用 sign-flip 检验判断差距是否统计可检…

### 「11,887」（别名：11887）

- `b-arxiv-pdf.txt`（2 处）
  - 159：…k by fetching benchmark material 4. We release all 11,887 runs, with their available trajec-
  - 1035：…l runs 11,887 76,010.38 10,784 957,083 86.54
- `b-cn-mozhenzhen.txt`（3 处）
  - 74：几天前看平台中位账单还以为换编程工具只差两三成，可加州大学伯克利分校 11,887 次控变量实测和 MiniMax 230 题八外壳盲测同时给出了反直觉的结果。把同一模型按单任务总价拉平算清，再套进模真…
  - 80：…ugging Face 论文页 [https://huggingface.co/papers/2612.05657]），11,887 次运行把 8 款模型分别塞进 Claude Code、Codex CLI、开源工具 Pi 和部分对比里的 Cursor…
  - 82：加州大学伯克利分校与 Arena.ai 团队发布的《HarnessTax》论文主页，共公开 11,887 次跨外壳实测记录 · 图片来源：截图自 Hugging Face 论文页，12 月 11 日

### 「1.33」

- `b-arena-blog.txt`（1 处）
  - 374：…7% in Pi, yet Claude Code costs about twice as much as Pi ($1.33 vs $0.67).
- `b-arxiv-pdf.txt`（18 处，列前 3）
  - 128：yet costs differ by up to 5.1× (median 1.33×).1 We call this int…
  - 312：similar success rates, the harness tax has a median of 1.33× failed (Section 7; Appendix B.1.2). Pi’s own gaps …
  - 732：ness tax of 1.33× (and up to 5.1×) at similar success rates. URL https…
- `b-cn-agihunt.txt`（2 处）
  - 13：…Code、Codex、Pi 跑 4 个 benchmark:成功率几乎不受外壳影响,单次成本最多差 5.1 倍,中位数 1.33 倍,四工具的 Pi 全部贴着性价比前沿。
  - 31：harness tax36 组成功率相近的比较中位数 1.33×,最高 5.1×
- `b-cn-mozhenzhen.txt`（1 处）
  - 88：…，检出 51 组显著成本差异，成功率差异却只有 2 组，做完校正后直接归零。36 组成绩相近的对比里，外壳差价中位数是 1.33 倍，高点冲到 5.1 倍。用 Claude Fable 5 跑 SWE-bench Lite，Claude Code …

### 「5.1」

- `b-arena-blog.txt`（2 处）
  - 206：…ex/codex-for-knowledge-work/] [3] [https://arxiv.org/abs/2405.15793]. Choosing a coding agent therefore means selecting bot…
  - 432：…le Automated Software Engineering [https://arxiv.org/abs/2405.15793].” NeurIPS, 2024.
- `b-arxiv-pdf.txt`（22 处，列前 3）
  - 78：GPT-5.6 Luna: 5.1× cost
  - 128：yet costs differ by up to 5.1× (median 1.33×).1 We call this …
  - 147：for most of its 5.1× harness tax over Pi. harnesses,…
- `b-cn-163-harness.txt`（1 处）
  - 291：同一个模型，完成相同的任务，在成功率相近的情况下，仅仅换一套 Harness，运行成本最高就能相差 5.1 倍。
- `b-cn-agihunt.txt`（5 处，列前 3）
  - 3：Berkeley 实测三大 coding agent:同一模型换外壳,成功率几乎不动,成本差 5.1 倍
  - 13：…装进 Claude Code、Codex、Pi 跑 4 个 benchmark:成功率几乎不受外壳影响,单次成本最多差 5.1 倍,中位数 1.33 倍,四工具的 Pi 全部贴着性价比前沿。
  - 31：harness tax36 组成功率相近的比较中位数 1.33×,最高 5.1×
- `b-cn-mozhenzhen.txt`（5 处，列前 3）
  - 88：…差异，成功率差异却只有 2 组，做完校正后直接归零。36 组成绩相近的对比里，外壳差价中位数是 1.33 倍，高点冲到 5.1 倍。用 Claude Fable 5 跑 SWE-bench Lite，Claude Code 成本是 Pi 的 2.…
  - 90：…百分点且无显著差异，单任务原始 Token 却从 48.23M 降到 20.68M（少了 57.1%），加权成本低了 55.1%。把这套机制搬到 DeepSeek-V4.1-Flash-1017 上复测，效率照样拉出 1.85 倍，浏览器任务到 …
  - 124：…子 Agent 在 TB2 贵到 3.0 倍、Claude Code 拉子 Agent 吃掉 GPT-5.6 Luna 5.1 倍差价里的 72%，可 MiniMax 和 OpenRouter 却说子 Agent 能省 55% 到 80%？
- `b-cn-tencentcloud.txt`（1 处）
  - 58：…%，与最高分 Claude Code 的 58.18% 没有显著差异，单任务 token 少 57.1%，加权成本低 55.1%。
- `b-minimax-pdf.txt`（13 处，列前 3）
  - 107：5.1 Mini Apps: Dual-Surface Packaging for Humans and Agents . .…
  - 878：… 16.8 18.0 16.8† 16.5 15.1†
  - 1696：… 13 0.7804 152.75 0.00 5.106 45,825 58.75 4.52

### 「2.1」

- `b-arxiv-abs.txt`（1 处）
  - 36：…le 5 on Terminal-Bench 4.0, for example, Claude Code costs $2.1\times$ as much as Pi, with no statistically detectable gap …
- `b-arxiv-pdf.txt`（58 处，列前 3）
  - 20：…ble 5 on Terminal-Bench 4.0, for example, Claude Code costs 2.1× as
  - 32：… Success rate Turns 1.3× Cost per run 2.1×
  - 42：…oftware system that applies the model’s capabili- 2.1× as much as Pi with only 1.3× as many turns. In our setup,
- `b-cn-163-harness.txt`（1 处）
  - 369：… Verified 较难任务的平均 Token 消耗下降约 40 %，得分由 81.0 升至 82.9；OSWorld 2.1 的 108 道任务中，优化后的界面将有完整配对用量记录的运行平均 Token 消耗降低约 51 %，全部计划运行的平均…
- `b-cn-agihunt.txt`（8 处，列前 3）
  - 33：Fable 5,TB4Claude Code vs Pi$26.26 vs $12.24(2.1×),成功率 28.6% vs 33.3%,无可检测差异
  - 79：HarnessTax 论文:换 harness 模型成功率不变,成本却差 2.1 倍 [/p/1a2417c7fa9d52cc7cb73843926] omarsar0
  - 81：HarnessTax 论文：编码 Agent 的 harness 让成本差 2.1 倍，成功率却几乎不变 [/p/1a25864de94696e5a8033218afd] arena
- `b-cn-mozhenzhen.txt`（2 处）
  - 88：…te，Claude Code 成本是 Pi 的 2.0 倍，成功率只高 1.1 个百分点；拉到长任务 TB4，花费翻到 2.1 倍，成功率没有显著差距。换 GPT-5.6 Luna 跑 SWE-bench Lite，Claude Code 直接贵…
  - 176：… Engineering for Agent Efficiency [https://arxiv.org/abs/2612.13801] · MiniMax / arXiv
- `b-cn-tencentcloud.txt`（1 处）
  - 263：…：10% 的错配比例乘 96000，10080 元，是固定成本的 5 倍。另一处是当日合入率：79% 意味着每十次里有 2.1 次没在当天结清。
- `b-minimax-abs.txt`（22 处，列前 3）
  - 1：[2612.13801] MiniMax Code: Harness Engineering for Agent Efficiency
  - 23：arXiv:2612.13801 (cs)
  - 33：View PDF [/pdf/2612.13801]
- `b-minimax-pdf.txt`（26 处，列前 3）
  - 17：arXiv:2612.13801v1 [cs.SE] 8 Dec 2026
  - 90：2.1 Definition . . . . . . . . . . . . . . . . . . . . . . . . …
  - 209：accepted work 𝑊 (Section 2.1) by current resource spend; leverage Λ𝑐 measures dimensionl…
- `b-minimax-repo.txt`（8 处，列前 3）
  - 426：[https://arxiv.org/abs/2612.13801]
  - 448：…d the Technical Report on arXiv → [https://arxiv.org/abs/2612.13801] · Explore the runtime architecture → [/MiniMax-AI/mini…
  - 453：…x Code: Harness Engineering for Agent Efficiency — arXiv:2612.13801 [https://arxiv.org/abs/2612.13801] · arXiv PDF [https:/…

### 「3.0」

- `b-arxiv-abs.txt`（1 处）
  - 36：…ng subagents in Codex, for instance, increases the cost by $3.0\times$ on Terminal-Bench 2.0 without improving the success …
- `b-arxiv-pdf.txt`（22 处，列前 3）
  - 27：…ing subagents in Codex, for instance, increases the cost by 3.0× on Terminal-Bench 2.0
  - 170：by 3.0× on TB2, consistent with Anthropic’s recent guid- …
  - 261：…ed 15.9 8.8× 3.0×
- `b-cn-163-harness.txt`（1 处）
  - 335：…Token 从 1,016k 降到 545k，估计成本 τ 下降 44 %。通过率不降反升，从 88.5 % 提高到 93.0 %，置信区间［−0.5，+10.5］。
- `b-cn-agihunt.txt`（1 处）
  - 37：Codex 开启 subagentsTB2,Sol成本 3.0×,成功率 60.0% vs 63.3%,无可检测差异
- `b-cn-mozhenzhen.txt`（2 处）
  - 118：…工具或 27.5K Token 就延后检索，总输入砍掉 46.4%，估算成本少 44%，通过率还从 88.5% 涨到 93.0%。OpenRouter 12 月 9 日测 20 个技能库也显示，按需加载能省 91% 到 94% 输入 Token，…
  - 124：第三笔容易把人绕晕，叫子 Agent 账。为什么伯克利测出 Codex 开子 Agent 在 TB2 贵到 3.0 倍、Claude Code 拉子 Agent 吃掉 GPT-5.6 Luna 5.1 倍差价里的 72%，可 Mini…
- `b-minimax-pdf.txt`（5 处，列前 3）
  - 873：Pass rate (%) 88.5 93.0 92.0 93.0 84.7 87.4
  - 880：…−25.8] −11.6% [−21.3, −2.5] −39.2% [−57.7, −23.0]
  - 2279：on DeepSeek-V4.1-Flash-1017 ([1.48, 2.30]; pass rate 83.0% → 91.0%, +8.0 pt [+2.0, +15.0]; input
- `b-openrouter-harness.txt`（1 处）
  - 189：GPT-6.1 Sol · Hermes Agent$0.021$0.070$0.424$3.096

### 「30 MB」（别名：30MB）

- `b-arxiv-pdf.txt`（3 处）
  - 481：Claude Code’s (Table 35). Four hit the provider’s 30 MB come from Claude Fable 5 and Opus 5.5 (121 of the 1…
  - 3475：Pi’s requests cross the provider’s 30 MB request-size cap it 16 times (3, 2, 1, 4, 3…
  - 3744：… below 28.1 MB of the 30 MB cap,
- `b-cn-mozhenzhen.txt`（1 处）
  - 128：…5 次倒在系统上限上，Claude Code 是 0 次。其中 4 次因为 Pi 不压缩大图，读到第 18 张图就撞上 30 MB 上限，Claude Code 把单图压到约 0.7 MB 顺利读完 437 张图；另 1 次是 bash 缺默认超时，…

### 「2,000 token」（别名：2000）

- `b-arxiv-pdf.txt`（1 处）
  - 637：output to a file, and the tool-output cap keeps 2,000 tokens
- `b-cn-agihunt.txt`（1 处）
  - 43：组件消融:把工具输出截到 2,000 token,成本降 26%(Luna)、14%(Sol);把 Claude Code 的 compaction 阈值从 167K …

### 「Holm」（别名：sign-flip）

- `b-arxiv-pdf.txt`（76 处，列前 3）
  - 128：…tervals to quantify gap sizes and report which gaps survive Holm
  - 132：call a gap statistically detectable when a paired sign-flip test over meaning the 90% int…
  - 248：… when a paired sign-flip test over tasks is significant at the 5%
- `b-cn-agihunt.txt`（2 处）
  - 21：…e 四个 benchmark,共 7,092 次运行,Cursor CLI 在部分组合上补充。模型固定、按任务配对,用 sign-flip 检验判断差距是否统计可检测;只有数据能排除 10% 以上成功率差距时才算「相近」,此时把贵外壳与便宜外壳的单次成本比定…
  - 29：成本差 vs 成功率差72 组同模型换 harness成本差 51 组可检测;成功率差仅 2 组,Holm 校正后归零

### 「sandbox」（别名：沙箱）

- `b-arxiv-pdf.txt`（5 处，列前 3）
  - 236：…lls, retries failed provider requests, hosted sandboxes or our own CPU hosts. Each run pro-
  - 240：… tokens using a single official price list, excluding sandbox
  - 3753：Permissions Sandbox and approval modesS ; None built inD …
- `b-cn-163-harness.txt`（1 处）
  - 355：…x Code 采用 PTC 机制。模型可以编写一段 JavaScript，PTC 的做法是让模型写出一段小程序，在内嵌的沙箱中一次性执行多个并行操作，比如同时读取多个文件、执行多次 grep 搜索、批量抓取网页内容，然后把过滤后的结构化结果一次…
- `b-hn-49733726.txt`（11 处，列前 3）
  - 177：Or is that just why my model likes to break out of the sandbox, going strait to exec shell command and editing files using…
  - 234：My agents stay in their sandbox and escalating changes to that env or prod is solely in the…
  - 541：Pi actively omits any sort of guardrails and sandboxing in the name of speed and simplicity, so it is not shocki…
- `b-minimax-pdf.txt`（15 处，列前 3）
  - 247：licensed pi (pi-mono) (Zechner, 2026) and Apache-2.0 sandbox-runtime (Anthropic, 2026b),
  - 306：uncached). 162 tools). sandbox. tokens). exploration
  - 337：pi turn loop (MIT), sandbox-runtime (Apache-2.0), −57.1% raw tokens vs. Clau…
- `b-minimax-repo.txt`（8 处，列前 3）
  - 445：Open Models, MCP & Sandbox
  - 446：…arch, Plugin V1 + Hooks, headless Chrome run_script, and OS sandboxing.
  - 465：… of round-tripping one tool call per turn, the agent writes sandboxed JavaScript programs in an embedded QuickJS WebAssembly wo…
- `b-openrouter-harness.txt`（1 处）
  - 115：Permission checks decide whether an action may proceed. A sandbox limits what the executing process can access. Codex separat…

### 「55%–77%」（别名：55）

- `b-arena-blog.txt`（1 处）
  - 312：… generation. We see improvements to inference-time scaling (55.4% → 75.5%) and find that we can do reinforcement learning …
- `b-arxiv-abs.txt`（1 处）
  - 48：https://doi.org/10.48550/arXiv.2612.05657 [https://doi.org/10.48550/arXiv.2612.0565…
- `b-arxiv-pdf.txt`（30 处，列前 3）
  - 566：7.3% lower, which is not statistically detectable (p = 0.055; trim the text in Codex’s tool definitions on TB2 with S…
  - 1103：…-5.6 0.035 55.6 0.089
  - 1105：… 55.6 …
- `b-cn-163-harness.txt`（45 处，列前 3）
  - 91：原创 [https://tech.163.com/special/S1554800475317/]
  - 393：…局推理能力，它们可以被路由到更轻量的 Flash 级别模型上运行。技术报告的数据显示，这种非对称路由策略将总成本降低了 55 % 到 77 %。
  - 628：[https://www.163.com/dy/article/LDRLRJP2055040N3.html?f=post2020_dy_recommends]
- `b-cn-agihunt.txt`（1 处）
  - 91：不动权重只进化框架，27B 搜索智能体报告任务反超 552B [/papers/2612.15230]
- `b-cn-mozhenzhen.txt`（5 处，列前 3）
  - 76：六天前我们在换编程工具只差两三成，换模型却差出 55 倍？核完 200 万亿 Token 账单，按量写代码该怎么配 [/news/ai-coding-agents-real…
  - 90：…个百分点且无显著差异，单任务原始 Token 却从 48.23M 降到 20.68M（少了 57.1%），加权成本低了 55.1%。把这套机制搬到 DeepSeek-V4.1-Flash-1017 上复测，效率照样拉出 1.85 倍，浏览器任务…
  - 124：…-5.6 Luna 5.1 倍差价里的 72%，可 MiniMax 和 OpenRouter 却说子 Agent 能省 55% 到 80%？
- `b-cn-tencentcloud.txt`（15 处，列前 3）
  - 1：2026年“把编码 Agent 换成更便宜的那家”的隐性代价：当算法替我们算出省 55% 的账单，被省掉的恰恰是“那个记得上次换工具重跑了三轮的人”-腾讯云开发者社区-腾讯云
  - 3：[https://cloud.tencent.com.cn/developer/user/12583550]
  - 4：用户12583550 [https://cloud.tencent.com.cn/developer/user/12583550]
- `b-hn-49733726.txt`（39 处，列前 3）
  - 27：[vote?id=49738558&how=up&goto=item%3Fid%3D49733726#49738558]
  - 28：tacomagick [user?id=tacomagick] 84 days ago [item?id=49738558] | root [#49736287] | parent [#49738218] | next [#49741444…
  - 33：…1444] | root [#49736287] | parent [#49738218] | prev [#49738558] | next [#49736859] [–] [javascript:void(0)]
- `b-minimax-abs.txt`（1 处）
  - 51：https://doi.org/10.48550/arXiv.2612.13801 [https://doi.org/10.48550/arXiv.2612.1380…
- `b-minimax-pdf.txt`（34 处，列前 3）
  - 50：… 55
  - 223：cost by 55%–77% vs. M4 High + M4 Medium under the API pricing scenario whil…
  - 323：(55%–77% lower API cost, 111 tasks). long-…
- `b-openrouter-harness.txt`（3 处）
  - 175：Claude Opus 5.5 · Kilo Code$0.155$0.368$1.678$8.248
  - 177：Claude Sonnet 5.5 · Claude Code$0.071$0.155$0.596$4.347
  - 191：GPT-6.1 Sol · Kilo Coden/a$0.155$0.539$2.395
