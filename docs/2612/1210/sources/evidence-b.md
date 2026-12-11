# B 组事实清单：HarnessTax（arXiv 2612.05657）

> 取证执行：2026-12-12 01:32–02:05 北京时间（UTC+8）。一手材料全部落在本目录（`b-arxiv-abs.*`、`b-arxiv-pdf.*`、`b-minimax-*`、`b-openrouter-harness.*`、`b-harnesstax-site.*`、`b-arena-blog.*`、`b-hn-49733726.*`）。抓取细节见 `capture-log-b.md`，逐条动作见 `b-fetch-log.jsonl`、`b-shots-log.jsonl`、`b-heat.json`。
>
> 论文 PDF 共 60 页；页码写作 `p.N` 指 PDF 页序（p.1 为标题页）。论文正文与附录都在同一 PDF，arXiv v1 未改版。

## 事实清单

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| B1.1 论文为 arXiv v1，2026-12-03 提交 | L1 | https://arxiv.org/abs/2612.05657 | `[v1] Thu, 3 Dec 2026 13:15:15 UTC (827 KB)` | — | 提交时刻 UTC 13:15:15 = 北京 2026-12-03 21:15:15；abs 页只标 `[Submitted on 3 Dec 2026]` | 已找到 |
| B1.2 是否经同行评审 | L1 | https://arxiv.org/abs/2612.05657 | `arXiv:2612.05657v1 [cs.AI] 3 Dec 2026`（页面无 Journal reference、无 DOI 以外的出版信息） | — | 预印本、未评审；同期另有同组博客（Arena，2026-09-16 首发、09-18 更新），见 B1.6 | 已找到 |
| B1.3 作者 6 人，含 Stoica 与 Zaharia | L1 | https://arxiv.org/abs/2612.05657 | `Authors:Melissa Z. Pan, Shuo Yang, Negar Arabzadeh, Wei-Lin Chiang, Ion Stoica, Matei Zaharia` | — | 与 PDF 首页一致（`Melissa Z. Pan 1 Shuo Yang 1 Negar Arabzadeh 1 Wei-Lin Chiang 2 Ion Stoica 1 Matei Zaharia 1`） | 已找到 |
| B1.4 单位「UC Berkeley + Arena」都对 | L1 | https://arxiv.org/pdf/2612.05657 p.1 脚注 | `1 University of California, Berkeley, CA, USA 2 Arena.` | — | 6 位作者中 5 人标 1（Berkeley）、Chiang 标 2（Arena）；通讯作者 `melissapan@berkeley.edu` | 已找到 |
| B1.5 数据集与代码 | L1 | https://harnesstax.github.io/ | `Dataset↗ [https://huggingface.co/datasets/melissapan/harnesstax] Code↗ [https://github.com/HarnessTax/harnesstax]` | — | 项目页另有 Cost Accountant 与 Traces 入口、benchmark canary 声明 | 已找到 |
| B1.6 同一研究另有较早的官方博客版本 | L1 | https://arena.ai/blog/coding-agents-harness-tax | `Published on 16 Sept 2026` / `Last updated on 18 Sept 2026` | — | 该版只测 SWE-bench Lite 与 TB2（30 题×3 次），价格表 `dated September 1, 2026`；arXiv 版扩到 4 个基准 | 已找到 |
| B2.1 主实验 7,092 次运行 | L1 | https://arxiv.org/pdf/2612.05657 p.2 | `...and Terminal-Bench Science 0.1 (TB-Science, six models; Terminal-Bench-Science team, 2026a), totaling 7,092 runs.` | `16-table1-runs-tbl.png`（官方表格） | 「次」= 一条被打分的 run；SWE-bench Lite 与 TB2 每任务 3 次、TB4 与 TB-Science 每任务 1 次 | 已找到 |
| B2.2 「组」与「次」的定义 | L1 | https://arxiv.org/pdf/2612.05657 Table 1（p.4） | `Runs: tasks × scored runs per task for each model–harness pair (7,092 runs in all).` | `16-table1-runs-tbl.png`（官方表格） | 7,092 = 2,160+2,160+1,512+1,260（Table 4） | 已找到 |
| B2.3 「72 组对比」 | L1 | https://arxiv.org/pdf/2612.05657 p.5、Table 11（p.24） | `Across SWE-bench Lite, TB2, and TB4, cost gaps are statistically detectable (as defined above) in 51 of 72 comparisons`；Table 11：`Comparisons ... All three 72` | `18-table10-counts.png`（官方表格） | 72 = 8 模型 × 3 对 harness × 3 个基准（SWE-bench Lite/TB2/TB4）；TB-Science 另计 18 项，全表共 90 项。**不是** 8×3×4=96 的「模型×harness×基准」格子 | 部分支持 |
| B2.4 完整版 11,887 次运行 | L1 | https://arxiv.org/pdf/2612.05657 Table 4（p.17）、p.3 | `All runs ... 11,887`；`We release all 11,887 runs, with their available trajectories, per-call records, and analysis scripts` | `15-table4-budget.png`（官方表格） | 11,887 = 7,092（主实验）+ 1,075（Cursor CLI）+ 3,480（Codex 组件实验）+ 75（Codex 子智能体 TB-Science）+ 165（Claude Code 压缩）；不是「同一实验的完整版」 | 已找到 |
| B3.1 成本 51 组显著、成功率仅 2 组显著 | L1 | https://arxiv.org/pdf/2612.05657 p.5 | `51 of 72 comparisons (37 after Holm correction), compared with only 2 of 72 for success-rate gaps and none after Holm correction (Appendix B.1.5)` | `18-table10-counts.png`（官方表格） | 分基准：SWE-bench Lite 16/16、TB2 16/9、TB4 19/12（differ / after Holm）；成功率 differ 1/0/1（合计 2），Holm 后 0 | 已找到 |
| B3.2 显著性判据与阈值 | L1 | https://arxiv.org/pdf/2612.05657 p.4–5、Appendix G.3 | `We call a gap statistically detectable when a paired sign-flip test over tasks is significant at the 5% level.`；`report which gaps survive Holm correction` | — | 两项检验：成本差与成功率差各自做任务层面精确符号翻转检验（双侧、α=0.05），再在每个基准内做 Holm 校正；区间为 95% 任务 bootstrap | 已找到 |
| B3.3 比较基线是「同模型、两两 harness」，不是统一相对 Pi | L1 | https://arxiv.org/pdf/2612.05657 Table 13（p.25） | `Cost: mean cost per run of the first harness divided by that of the second on tasks where both runs have a recorded cost` | `14-table13-all.png`（官方表格） | 三个 harness 两两配对（CC/Codex、CC/Pi、Codex/Pi），共 3 对/模型/基准 | 已找到 |
| B3.4 「成功率无可测差异」≠「成功率相同」 | L1 | https://arxiv.org/pdf/2612.05657 p.5 | `Failing to detect a gap does not prove two harnesses perform alike, since our test detects a true 10% success-rate gap only about half the time on SWE-bench Lite, TB2, and TB4 (30–63 tasks). We therefore call two success rates similar only when the data rule out a gap larger than 10%, meaning the 90% interval of their difference lies within ±10%` | — | 「similar」是 TOST 等效判定（±10 pp），与「not detectable」是两件事；36 个「similar」比较 = 15+11+10 | 已找到 |
| B4.1 2.1×：Claude Fable 5 / TB4 / Claude Code vs Pi | L1 | https://arxiv.org/pdf/2612.05657 摘要、Table 13 | `With Claude Fable 5 on Terminal-Bench 4.0, for example, Claude Code costs 2.1× as much as Pi, with no statistically detectable gap in success rate.`；Table 13 对应格 `2.14×` / `−4.8` | `13-fig2-pareto.png`、`14-table13-all.png`（官方图表/表格） | 方向：Claude Code 更贵（=Pi 的 2.14 倍）；成功率 Claude Code 28.6%、Pi 33.3%，差 −4.8 pp，未达可检测（不是「两者相等」） | 部分支持 |
| B4.2 5.1×：GPT-5.6 Luna / SWE-bench Lite / Claude Code vs Pi | L1 | https://arxiv.org/pdf/2612.05657 摘要、Table 13、Table 2 | `yet costs differ by up to 5.1× (median 1.33×)`；Table 13：`5.09×` / `+2.2`；`With GPT-5.6 Luna on SWE-bench Lite, Claude Code’s subagents account for most of its 5.1× harness tax over Pi.` | `14-table13-all.png`（官方表格） | 5.09 为单例最大值（成功率 +2.2 pp，亦属 36 个「similar」之一）；论文未把 5.1 当作典型值 | 已找到 |
| B4.3 中位 1.33× | L1 | https://arxiv.org/pdf/2612.05657 p.5、p.6、Table 10 | `In the 36 comparisons with similar success rates, the harness tax has a median of 1.33× and reaches up to 5.1×`；`The harness tax has a median of 1.33× (geometric mean 1.43×) across the 36 comparisons with similar success rates on SWE-bench Lite, TB2, and TB4. It reaches 5.09× [4.44, 5.82] for Claude Code over Pi with Luna on SWE-bench Lite. The more expensive harness is Claude Code in 17 of the 36 comparisons, Codex in 12, and Pi in 7.` | `18-table10-counts.png`（官方表格） | 只对 36 个「成功率相近（±10 pp TOST）」比较取中位；同一段另给几何平均 1.43× 与 5.09× 的 95% 区间；分基准中位：SWE 1.44、TB2 1.33、TB4 1.52、TB-Science 1.41（Table 10） | 已找到 |
| B4.4 3.0×：Codex 开子智能体 / TB2 | L1 | https://arxiv.org/pdf/2612.05657 摘要、§8.1 | `Enabling subagents in Codex, for instance, increases the cost by 3.0× on Terminal-Bench 2.0 without improving the success rate.` | — | 受控单变量实验：GPT-5.6 Sol、high effort；成功率 63.3%→60.0%，差不可检测；TB-Science 上同一改动为 14.2×（见附录 D） | 已找到 |
| B4.5 Pi 并非总是便宜的一方 | L1 | https://arxiv.org/pdf/2612.05657 §4 | `Pi costs more than Claude Code by a statistically detectable amount in four comparisons: Kimi K3 on TB4 and TB-Science, Opus 4.8 on TB-Science, and Sonnet 4.6 on TB4` | `14-table13-all.png`（官方表格） | 例：TB4 上 Kimi K3，Pi 是 Claude Code 的 1/0.44 = 2.27 倍 | 已找到 |
| B5.1 成本口径：只算 token，排除沙箱算力 | L1 | https://arxiv.org/pdf/2612.05657 p.4、Appendix G.2 | `We price each run’s recorded tokens using a single official price list, excluding sandbox compute (Appendix G).`；`Reported cost reflects only a run’s model token cost and excludes VM and sandbox charges.` | — | 计入项：fresh input、cache write、cache read、output（Table 41 单价）；不计 VM/沙箱/网关等 | 已找到 |
| B5.2 价格来源与取值日期 | L1 | https://arxiv.org/pdf/2612.05657 Appendix G.2 + Table 41（p.60） | `using a single fixed list of public API rates (Table 41) so provider price changes never affect comparisons`；`Discounts and billing terms never enter any comparison` | `17-table41-prices.png`（官方表格） | 论文正文**未给**该价目表的取值日期；同组 9 月博客写 `a fixed direct-API price list dated September 1, 2026`（不同版本，不能当作 arXiv 版日期） | 部分支持 |
| B5.3 是否给出「把沙箱算力计入」的敏感性分析 | L1 | https://arxiv.org/pdf/2612.05657 Appendix G.2、§9.3 | `excludes VM and sandbox charges`（全文仅此口径；另在 Figure 8 单列 `Wall-clock time per run`，未折成钱） | — | 检索 `sandbox`、`sensitivity`、`total cost`、`TCO` 无「计入沙箱」的替代口径（即论文未给出此类敏感性分析）；§9.3 限制只写未测用户体验、安全与真实会话 | 已找到 |
| B6.1 TB-Science 上 Pi（Opus 5.5）5 次因模型外限制结束，Claude Code 0 次 | L1 | https://arxiv.org/pdf/2612.05657 p.8、Table 35 | `Five of Pi’s 70 runs with Opus 5.5 on TB-Science end at a limit outside the model, compared with none of Claude Code’s (Table 35). Four hit the provider’s 30 MB request-size cap` | 后补 | 5 次 = 4 次撞 30 MB 请求上限 + 1 次命令挂起（Pi 的 bash 无默认超时），不是 5 次都因图片 | 已找到 |
| B6.2 「第 18 张图就撞 30MB」 | L1 | https://arxiv.org/pdf/2612.05657 p.8、Appendix E.3、Table 36 | `On cell-lineage-reconstruction, for example, Pi crashes after 18 images, whereas Claude Code caps each image at about 0.7 MB, reads 437 images, and passes (Appendix E.3).` | 后补 | 该题 124K context、18 张图、请求 30.69 MB；四次崩溃分别 30.25/30.69/30.43/30.69 MB | 已找到 |
| B6.3 「撞上限」的机制 | L1 | https://arxiv.org/pdf/2612.05657 Appendix E.3 | `Pi’s requests cross the provider’s 30 MB request-size cap because Pi keeps images unchanged up to 2,000 px and 4.5 MiB of base64 (about 3.4 MiB raw) and compacts by tokens only, whereas the cap counts bytes.` | 后补 | 上限按**字节**计，Pi 的压缩按 **token** 计，两者不同量纲；Claude Code 把每图压到约 0.7 MB | 已找到 |
| B6.4 Claude Code 同题 0 次撞上限 | L1 | https://arxiv.org/pdf/2612.05657 Appendix E.2 | `Across its 70 runs with Opus 5.5, Claude Code never hits either limit: it caps each image it reads at about 0.7 MB and compacts at about 167K tokens, reaching a maximum request size of 28.06 MB` | 后补 | 最高 28.06 MB（上限的 93.5%） | 已找到 |
| B7.1 MiniMax 报告称「子智能体省 55%–80%」 | L1 | https://arxiv.org/abs/2612.13801 | `a 111-task coordinator–worker study showing that pairing an M4 coordinator with M3.1-Flash or DeepSeek-V4.1-Flash-1017 workers cuts price-weighted cost by 55%–77% vs. M4 High + M4 Medium under the API pricing scenario` | — | 是 M4 协调 + Flash 干活的**非对称模型搭配**，111 题，基准为 M4 High+M4 Medium；上限 77%，无 80% 出处 | 与说法不符 |
| B7.2 MiniMax 的主结果（230 题、8 harness、57.1%） | L1 | https://arxiv.org/pdf/2612.13801 p.1–2 | `the top six finish within 1.31 percentage points of one another (56.87%–58.18%) while spending up to 2.3× as many tokens (20.68M vs. ...)`；`−57.1% raw tokens vs. Claude Code on M4 (230 tasks, −0.59 pt)` | — | 同一条 M4 checkpoint、8 款 harness 各自默认配置、统一自动判分器、单次快照；MiniMax Code 57.59% vs Claude Code 58.18%，非劣检验 | 已找到 |
| B7.3 OpenRouter 的同期实测 | L1 | https://openrouter.ai/blog/insights/what-is-an-agent-harness | `In our small test, adding 40 unused tools increased Haiku’s median session cost from $0.00082 to $0.00277 without caching.`；`Without caching, Haiku’s 44-tool session cost about 3.4 times the four-tool version.`；`Different harnesses serve different users and tasks, so these are not controlled comparisons.` | — | 同一「修两个 bug」任务、每配置 5 次、30 次全过；40 个工具为未被调用的合成定义；跨 harness 的会话费快照明确「非受控比较」 | 已找到 |
| B7.4 分歧是否在「谁派谁」 | L1 | 上述两份一手材料 | HarnessTax：`Enabling subagents in Codex ... increases the cost by 3.0× ... without improving the success rate`（同一模型派自己）；MiniMax：`pairing an M4 coordinator with M3.1-Flash ... workers cuts price-weighted cost by 55%–77%`（贵模型拆活、便宜模型干活） | — | 两边测的不是同一件事：一个测「同模型加子智能体」，一个测「协调者用旗舰、执行者换 Flash」 | 已找到 |
| B8.1 HN 热度 | L6 | https://news.ycombinator.com/item?id=49733726 | `233 points by matt_d` / `99 comments` | 后补 | 该帖指向项目页 harnesstax.github.io，发帖 2026-09-16T22:10:13Z（北京 09-17 06:10），早于 arXiv 提交；近 7 天 HN 无 2612.05657 的帖子（`barking heat` 0 命中），故这条热度属于 9 月旧帖 | 已找到 |
| B8.2 Reddit 热度 | — | https://old.reddit.com/search.json?q=HarnessTax | — | — | `barking heat` 被重定向到 `old.reddit.com/login/?reason=lor2...`，返回 HTML 非 JSON；按规则不绕过登录 | 未找到一手来源 |
| B8.3 中文侧解读（3 家） | L5 | 机器之心 https://www.163.com/dy/article/LDNRRM110511AQHO.html ；AGI Hunt https://agihunt.info/papers/2612.05657 ；模真真 https://m.mozhenzhen.com/en/news/coding-agent-harness-tax-cost-20261211 | 机器之心：`仅仅换一套 Harness，运行成本最高就能相差 5.1 倍`；AGI Hunt 标题：`同一模型换外壳,成功率几乎不动,成本差 5.1 倍`（正文写 `中位数 1.33 倍`）；模真真：`账单差出 2 到 5 倍`、`可 MiniMax 和 OpenRouter 却说子 Agent 能省 55% 到 80%？` | — | 发布时间：机器之心 2026-12-09 19:05:04（页面时间）；AGI Hunt 页面只给 2026-12-03（应为论文日，未给时刻）；模真真 2026-12-11（URL 日期，未给时刻） | 已找到 |

| B8.4 HN 里两条有理有据的质疑（L6） | L6 | https://news.ycombinator.com/item?id=49734986 ；https://news.ycombinator.com/item?id=49737697 | `Much of the extra weight of Claude Code and Codex harness are (ostensibly?) for security and alignment purposes. Whether they are effective is an open question, but leaving those dimensions out and calling it a tax is disingenuous`（jswelker）；`Most people use a harness because of its subscription (most companies pay Anthropic)`（general_reveal） | — | 均为 2026-09-16 那帖（85 天前）的评论，页面不显示评论分；第一条针对成本口径（安全/护栏未计价），第二条针对「按 token 折价」与真实订阅账单的落差，与 B5 同向 | 已找到 |

## 可能的吠点（说法 vs 证据）

- **「换 harness 成本最高差 5.1 倍」vs 同一句里的中位数**：5.1× 是 36 个「成功率相近」比较里的**最大值**（GPT-5.6 Luna / SWE-bench Lite / Claude Code vs Pi，成功率 +2.2 pp），这 36 个比较的**中位数是 1.33×**（p.5；Table 10）。把 5.1 写成「平均」「普遍」即失真。
- **「成功率无可测差异」vs「成功率相同」**：论文的「similar」是 TOST 等效判定（差值 90% 区间落在 ±10 pp 内），而「not detectable」只说明这次 30–63 题没测出来——原文自陈「检验只有约一半概率检出真实 10% 差距」（p.5）。两句话不能互换。
- **「Claude Code 贵 2.1 倍」的方向**：TB4 上 Fable 5 的成功率是 Claude Code 28.6%、Codex 42.9%、Pi 33.3%；Claude Code 贵 2.14 倍的同时成功率**低** 4.8 pp（只是未达可检测），不是「一样好但更贵」（Table 13、Figure 1）。
- **「成本 51 组显著、成功率 2 组」的校正后数字**：51 与 2 都是 Holm 校正**前**；校正后是 37 与 0（p.5、Table 10）。只报 51/2 会被读成「有 2 组成功率真的不同」。
- **5.1× 不是账单，也不是总拥有成本**：成本只含 token（fresh input、cache read/write、output），原文两处写明 `excludes VM and sandbox charges`（p.4、Appendix G.2）。Pi 便宜的机制之一是「不压图」，这换来的是 4 次撞 30 MB 请求上限、跑不完题（p.8、Appendix E.3）；「Pi 不内置沙箱/护栏」只见于 HN 讨论（L6，`jswelker`，见 B8），论文未把沙箱折成钱，也没有把这部分算进「税」。
- **「子智能体省钱」vs「子智能体烧钱」**：MiniMax 的 55%–77% 是「M4 协调 + Flash 执行」的**跨模型**搭配（111 题，对比 M4 High+M4 Medium），不是「加子智能体」本身；HarnessTax 测的是**同一模型**开子智能体，TB2 上 3.0×、TB-Science 上 14.2×，成功率无可测提升（摘要、§8.1）。两边结论相反是因为变量不同，不是谁测错。
- **Pi 不一定最便宜**：4 组比较里 Pi 显著更贵（Kimi K3 的 TB4/TB-Science、Opus 4.8 的 TB-Science、Sonnet 4.6 的 TB4）；TB4+Kimi K3 时 Pi 是 Claude Code 的 2.27 倍（§4、Table 13）。
- **样本只有 30–63 题、全部公开基准**：§9.3 自陈「All four benchmarks are public, so models may have seen their tasks in training」；成功率结论的检出力有限。

## 夸大说法实例

| 发布方 | 时间 | URL | 原句（逐字） | 问题 |
|---|---|---|---|---|
| AGI Hunt | 页面标 2026-12-03（未给时刻） | https://agihunt.info/papers/2612.05657 | 标题：`Berkeley 实测三大 coding agent:同一模型换外壳,成功率几乎不动,成本差 5.1 倍` | 标题把**最大值**当整体结论；同文正文写 `中位数 1.33 倍`，标题未带 |
| 模真真 | 2026-12-11（未给时刻） | https://m.mozhenzhen.com/en/news/coding-agent-harness-tax-cost-20261211 | `同一个模型换套编程外壳，账单差出 2 到 5 倍？`；`可 MiniMax 和 OpenRouter 却说子 Agent 能省 55% 到 80%？` | ①「2 到 5 倍」不是论文口径（论文是中位 1.33、最高 5.1，且逐基准中位 1.33–1.52）；②把 MiniMax 的 55%–77%（跨模型搭配、111 题）写成「子 Agent 省 55% 到 80%」，并安到 OpenRouter 头上——OpenRouter 原文无此说法 |
| 机器之心（网易号） | 2026-12-09 19:05:04 | https://www.163.com/dy/article/LDNRRM110511AQHO.html | `仅仅换一套 Harness，运行成本最高就能相差 5.1 倍` | 措辞本身准确（「最高」）；列此仅作对照，说明中文侧并非都在夸大 |

英文侧未找到把 5.1× 写成平均值的公开文章（英文讨论主要在 HN 旧帖与论文页）；X 检索被限流（见抓取失败）。

## 扫描说法勘误

1. **「8 模型 × 3 harness × 4 基准 = 72 组」不成立**：72 是「8 模型 × 3 对 harness × 3 个基准」（不含 TB-Science）；TB-Science 另 18 项，全部两两比较共 90 项（Table 11、Table 13）。整体设计是 8×3×4，但 72 这个数只覆盖 SWE-bench Lite/TB2/TB4。
2. **「完整版 11887 次」说法含糊**：11,887 不是「完整版」，而是主实验 7,092 + Cursor CLI 1,075 + Codex 组件实验 3,480 + Codex 子智能体（TB-Science）75 + Claude Code 压缩 165（Table 4）。
3. **「51 组显著 / 2 组显著」需补校正后数字**：Holm 校正后为 37 / 0；「2 组」里没有一组在校正后仍显著（p.5、Table 10）。
4. **「2.1 倍且成功率无可测差异」方向要写清**：Claude Code 成功率比 Pi 低 4.8 pp（28.6% vs 33.3%），不是「一样」。
5. **「Claude Fable 5 在 TB4 上 2.1 倍」正确，但同一摘要另有一处 2.0×（SWE-bench Lite，+1.1 pp）**，两处别混：2.00× / +1.1 与 2.14× / −4.8（Table 13）。
6. **「Pi 5 次撞系统上限（4 次因不压图）」基本对，但第 5 次不是图片**：是 bash 无默认超时导致命令挂起至截止时间（p.8、Appendix E.4）。「第 18 张图」指 cell-lineage-reconstruction 一题，不是全部 4 次的共同原因。
7. **「MiniMax 称子智能体省 55%–80%」不符**：原文是 `55%–77%`，且是 coordinator（M4）+ worker（M3.1-Flash / DeepSeek-V4.1-Flash-1017）的**非对称模型搭配**，111 题，对照为 M4 High+M4 Medium；上限 80% 无一手出处。
8. **「OpenRouter 同期另有实测结论」需限定**：OpenRouter 给的是「40 个未被调用的工具定义 → 无缓存时中位会话费 3.4×」的小实验，并明确其跨 harness 会话费快照「not controlled comparisons」；不能当作对 HarnessTax 的反驳或佐证。
9. **「作者含 Stoica、Zaharia」「UC Berkeley + Arena」都对**；论文为 arXiv v1、未评审，但同一研究 9 月已以 Arena 博客形式发布（2 个基准），10 月起被 HN 讨论。

## 对读者

- **能自己核对**：论文 PDF、全部 11,887 条运行记录、逐调用记录与分析脚本公开；数据集在 `https://huggingface.co/datasets/melissapan/harnesstax`，代码在 `https://github.com/HarnessTax/harnesstax`，项目页 `https://harnesstax.github.io/` 有 Traces 浏览与 Cost Accountant（来源：B1.5、Table 4）。
- **换 harness 对账单的影响取决于计费方式**：论文把所有运行按固定公开 API 单价折价，并写明 `Discounts and billing terms never enter any comparison`——订阅制用户的实际账单不按这个口径结算，不能把 1.33×/5.1× 直接当自己的账单倍数（来源：Appendix G.2）。
- **省钱的开关是具体的**：Pi 只有 4 个工具（read、write、edit、bash），代码开源可自建；把工具输出截到 2,000 token 在 Sol/Luna 上分别省 14%/26%；Codex 关掉子智能体在 TB2 上省到 1/3（来源：§2、§8）。
- **不需要改模型**：同一个模型换 harness，成功率跨 harness 的标准差 1.8 pp，跨模型 15.9 pp；模型仍决定能力上限（来源：Figure 4、§4）。
- **哪些人不受影响**：只用固定价订阅、不按 token 付费的读者，这项「harness 税」不直接体现在月费上；论文也未测真实用户会话与交互功能的价值（来源：Appendix G.2、§9.3）。
- **没有可开的开关或价格变动**：本事件不涉及任何产品价格、套餐或开放范围变化。
