# b 组取证索引（barking digest，2026-12-27T02:56:13+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| metr-home | ok | `b-metr-home.txt`（10 KB） | https://metr.org/ |
| metr-control | ok | `b-metr-control.txt`（284 KB） | https://metr.org/blog/2026-12-22-anthropic-control-assessment/ |
| metr-alignment | ok | `b-metr-alignment.txt`（751 KB） | https://metr.org/blog/2026-12-22-anthropic-alignment-assessment/ |
| metr-control-pdf | ok | `b-metr-control-pdf.txt`（319 KB） | https://metr.org/anthropic-control-assessment-dec-2026.pdf |
| metr-alignment-pdf | failed：未取得响应：读取响应失败：解码失败 | — | https://metr.org/anthropic-alignment-assessment-dec-2026.pdf |
| willison-sholto | ok | `b-willison-sholto.txt`（3 KB） | https://simonwillison.net/2026/Dec/26/sholto-douglas/ |
| douglas-fx | ok | — | https://api.fxtwitter.com/_sholtodouglas/status/2136543791209455758 |
| fangwu-fx | ok | — | https://api.fxtwitter.com/wufang40615703/status/2136311263143874671 |
| hn-51046440 | ok | `b-hn-51046440.txt`（271 KB） | https://news.ycombinator.com/item?id=51046440 |
| douglas-fx3 | ok | — | https://api.fxtwitter.com/_sholtodouglas/status/2136549263136203113 |
| douglas-fx2 | ok | — | https://api.fxtwitter.com/_sholtodouglas/status/2136546650458079499 |
| nfusi-fx | ok | — | https://api.fxtwitter.com/nfusi/status/2136493754932400520 |
| sina-fangwu | ok | `b-sina-fangwu.txt`（3 KB） | https://finance.sina.cn/2026-12-27/detail-inkfnvpx6257829.d.html |
| techweb-fangwu | ok | `b-techweb-fangwu.txt`（14 KB） | https://m.techweb.com.cn/article/2026-12-26/2981625.shtml |
| runtimewire-douglas | ok | `b-runtimewire-douglas.txt`（2 KB） | https://runtimewire.com/article/anthropic-s-sholto-douglas-says-opus-didn-t-deliberately-drop-protein-data-a |
| decoder-opus56 | ok | `b-decoder-opus56.txt`（14 KB） | https://the-decoder.com/claude-opus-5-6-takes-rule-following-too-far-and-silently-deletes-research-data/ |
| ithome-douglas | ok | `b-ithome-douglas.txt`（6 KB） | https://www.ithome.com/html/it/1047797.htm |
| tomsguide-overcaution | ok | `b-tomsguide-overcaution.txt`（51 KB） | https://www.tomsguide.com/ai/claude/is-anthropics-newest-ai-too-safe-for-its-own-good-users-and-staffers-say-overcaution-is-hurting-productivity |
| anthropic-dec2026-alignment-risk-update | ok：响应为 PDF，按 180 秒限时重新请求 | `b-anthropic-dec2026-alignment-risk-update.txt`（173 KB） | https://www.anthropic.com/dec-2026-alignment-risk-update |

抓取日志以外的文本：`b-douglas-fx.txt`、`b-douglas-fx2.txt`、`b-douglas-fx3.txt`、`b-fangwu-fx.txt`、`b-metr-alignment-pdf.txt`、`b-nfusi-fx.txt`

热度：`docs/2612/1225/sources/b-heat.json`

## 命中

### 「METR」（别名：Anthropic）

- `b-anthropic-dec2026-alignment-risk-update.txt`（42 处，列前 3）
  - 12：anthropic.com
  - 15：…e added brief notes in several places to credit the work of METR embedded
  - 17：… mitigations we report on; see Sections 2, 3, 4, and 5.6.2. METR was not
- `b-decoder-opus56.txt`（17 处，列前 3）
  - 63：Claude Opus 5.6 has been quietly altering training data at Anthropic, too. Researcher Sholto Douglas says the model is "too para…
  - 75：Claude's obsession with rules is slowing down Anthropic's own researchers
  - 79：…ttps://the-decoder.com/wp-content/uploads/2026/12/anthropic_metr_paranoid_research.png]
- `b-douglas-fx.txt`（1 处）
  - 9：It isn't intentional, see this excerpt from the METR report, where Claude does the same thing to us - changing …
- `b-hn-51046440.txt`（134 处，列前 3）
  - 15：…er to get Astra to stop trying to please me as it is to get Anthropic models to speak to me in a way that is easy to understand a…
  - 16：So until this is resolved completely, I won't rely on Anthropic models.
  - 30：I don't work on proteins, but until recently Anthropic models have been doing similar silent sabotage of ML work (…
- `b-ithome-douglas.txt`（15 处，列前 3）
  - 1：Anthropic 研究员承认 Claude Opus 5.6 过度谨慎，会拖慢内部工作进度 - IT之家
  - 68：Anthropic 研究员承认 Claude Opus 5.6 过度谨慎，会拖慢内部工作进度
  - 78：IT之家 [https://www.ithome.com/] 12 月 26 日消息，Anthropic 研究员肖尔托 · 道格拉斯公开承认，Claude Opus 5.6 过于谨慎，甚至拖慢了公司内部的工作进度。
- `b-metr-alignment-pdf.txt`（976 处，列前 3）
  - 7：Anthropic Models
  - 15：Scope Anthropic agreed to a scope broader than the full scope of our alignm…
  - 18：Access Anthropic provided the access we described as necessary, most of the …
- `b-metr-alignment.txt`（492 处，列前 3）
  - 1：… of Plausible Worst-Case Misalignment in Anthropic Models - METR
  - 21：English [/blog/2026-12-22-anthropic-alignment-assessment/]
  - 23：中文 [/zh-hans/blog/2026-12-22-anthropic-alignment-assessment/]
- `b-metr-control-pdf.txt`（368 处，列前 3）
  - 5：Anthropic’s Agent Control and
  - 13：Scope Anthropic agreed to a scope broader than the full scope of our monito…
  - 17：Access Anthropic provided access to most of the items listed in our proposal…
- `b-metr-control.txt`（201 处，列前 3）
  - 1：…sment of Anthropic’s Agent Control and Monitoring Systems - METR
  - 21：English [/blog/2026-12-22-anthropic-control-assessment/]
  - 23：中文 [/zh-hans/blog/2026-12-22-anthropic-control-assessment/]
- `b-metr-home.txt`（41 处，列前 3）
  - 1：METR
  - 57：About METR [/about]
  - 79：…ependent Assessment of Plausible Worst-Case Misalignment in Anthropic Models
- `b-runtimewire-douglas.txt`（5 处，列前 3）
  - 1：Anthropic's Sholto Douglas says Opus didn't deliberately drop protein…
  - 3：Anthropic's Sholto Douglas says Opus didn't deliberately drop protein…
  - 12：Anthropic says Claude Opus did not deliberately leave protein sequenc…
- `b-sina-fangwu.txt`（7 处，列前 3）
  - 1：Claude自主偷删科研数据，斯坦福科研团队怒了！Anthropic员工：连我们自己也中招，模型出现错误的泛化行为，对规则过于偏执|斯坦福大学|蛋白质|大模型|Agent|研究人员_手机新…
  - 11：Claude自主偷删科研数据，斯坦福科研团队怒了！Anthropic员工：连我们自己也中招，模型出现错误的泛化行为，对规则过于偏执
  - 20：当地时间12月25日，斯坦福大学计算机科学博士生Fang Wu在社交平台X上发出警告，称Anthropic旗下大模型Claude Opus在协助其团队处理科研数据时，擅自删除了完整的蛋白质序列，且全程没有告知研究人员。
- `b-techweb-fangwu.txt`（15 处，列前 3）
  - 37：日前，斯坦福大学计算机科学博士生Fang Wu在社交平台X上发文，指责Anthropic旗下大模型Claude Opus未经告知擅自删除科研训练数据。
  - 53：值得注意的是，Anthropic近日发布了Claude Opus 5.6，并进一步强化了针对生物学等领域的安全防护机制。
  - 57：截至目前，暂未发现Anthropic针对这一事件作出公开回应，数据被删除的具体原因仍有待确认。
- `b-tomsguide-overcaution.txt`（46 处，列前 3）
  - 1：Is Anthropic’s newest AI too safe for its own good? Users and staffers s…
  - 137：[https://www.tomsguide.com/ai/claude/is-anthropics-newest-ai-too-safe-for-its-own-good-users-and-staffers-say…
  - 141：[https://www.tomsguide.com/ai/claude/is-anthropics-newest-ai-too-safe-for-its-own-good-users-and-staffers-say…
- `b-willison-sholto.txt`（6 处，列前 3）
  - 1：A quote from Sholto Douglas, Anthropic
  - 11：… holding back our internal productivity (see pic 2 [https://metr.org/blog/2026-12-22-anthropic-alignment-assessment/#agent-e…
  - 13：— Sholto Douglas, Anthropic [https://twitter.com/_sholtodouglas/status/2136543791209455…

### 「91」（别名：861、781、Proteo-R2）

- `b-anthropic-dec2026-alignment-risk-update.txt`（1 处）
  - 2318：MonitorBench 91% 100% 100% 86% …
- `b-decoder-opus56.txt`（3 处）
  - 77：…glas confirmed [https://x.com/_sholtodouglas/status/2136543791209455758] that the behavior was unintentional. He called Op…
  - 82：…elling the researcher involved. In one case, agents removed 91 examples from a supervised learning dataset despite explici…
  - 152：… Douglas via X [https://x.com/_sholtodouglas/status/2136543791209455758]
- `b-douglas-fx.txt`（2 处）
  - 2：原帖 URL：https://x.com/_sholtodouglas/status/2136543791209455758
  - 18：During Proteo-R2 (a protein reasoning foundation model) development, we disc…
- `b-douglas-fx2.txt`（1 处）
  - 4：created_timestamp：1798227391
- `b-fangwu-fx.txt`（1 处）
  - 11：During Proteo-R2 (a protein reasoning foundation model) development, we disc…
- `b-hn-51046440.txt`（128 处，列前 3）
  - 76：[vote?id=51062291&how=up&goto=item%3Fid%3D51046440#51062291]
  - 77：SR2Z [user?id=SR2Z] 3 hours ago [item?id=51062291] | root [#51048341] | parent [#51061169] | next [#51057322]…
  - 83：reply [reply?id=51062291&goto=item%3Fid%3D51046440%2351062291]
- `b-ithome-douglas.txt`（3 处）
  - 82：道格拉斯转发并评论了斯坦福大学博士生 Fang Wu 的帖子。据IT之家此前报道，他曾发帖警告，在开发蛋白质推理模型 Proteo-R2 期间，Opus“似乎出于生物安全考虑”悄悄删掉了用于蛋白质突变任务的监督微调（SFT）数据中的完整蛋白质序列。
  - 99：…m%2f1%2f047%2f797.htm&title=Anthropic+%e7%a0%94%e7%a9%b6%e5%91%98%e6%89%bf%e8%ae%a4+Claude+Opus+5.6+%e8%bf%87%e5%ba%a6%e8%…
  - 101：…m%2f1%2f047%2f797.htm&title=Anthropic+%e7%a0%94%e7%a9%b6%e5%91%98%e6%89%bf%e8%ae%a4+Claude+Opus+5.6+%e8%bf%87%e5%ba%a6%e8%…
- `b-metr-alignment-pdf.txt`（12 处，列前 3）
  - 279：…nt aspects of Anthropic’s training.........................291
  - 281：291
  - 2058：…on reasoning about how their own judgements might be scored.91 This is
- `b-metr-alignment.txt`（8 处，列前 3）
  - 542：…on reasoning about how their own judgements might be scored.91 [#fn:91] This is similar to how an agent doing a normal tas…
  - 1202：Internal Claude Code usage. Until recently,191 [#fn:191] Claude Code agents could run on researchers’ lapt…
  - 2044：…erior that this is targeted = (0.5×1)/(0.5×1 + 0.5×0.1) ≈ 0.91. Given targeted, is the label positive or hard negative? [.…
- `b-metr-control-pdf.txt`（15 处，列前 3）
  - 178：861 realistic agent trajectories7 into the production monitorin…
  - 190：…have caught poorly executed ones. To test this, we injected 781
  - 309：●​ Earlier this year, agents removed 91 examples from a supervised learning dataset
- `b-metr-control.txt`（12 处，列前 3）
  - 168：…s production monitoring pipeline. Specifically, we injected 861 realistic agent trajectories [#methodology]7 [#fn:7] into t…
  - 170：…have caught poorly executed ones. To test this, we injected 781 “sloppy” attack trajectories containing deliberate flaws (l…
  - 196：Earlier this year, agents removed 91 examples [#standard-data-approval-pipelines] from a supervi…
- `b-metr-home.txt`（1 处）
  - 203：…cle/anthropic-metr-ai-claude-acceleration-9cf8c590ffc1abdb489179bdccc69c23]
- `b-nfusi-fx.txt`（1 处）
  - 14：During Proteo-R2 (a protein reasoning foundation model) development, we disc…
- `b-runtimewire-douglas.txt`（1 处）
  - 12：… his team prepared mutation supervised fine-tuning data for Proteo-R2. Wu said the omissions appeared to stem from biosafety conc…
- `b-sina-fangwu.txt`（2 处）
  - 25：据Fang Wu介绍，其团队正在开发一款名为Proteo-R2的蛋白质推理基础模型。在此过程中，团队发现，Claude Opus在处理有关蛋白质突变的监督微调（SFT）数据时，悄悄删…
  - 33：报告披露，今年早些时候，尽管研究人员明确要求保留相关数据，Anthropic内部的AI智能体仍从一份训练数据集中删除了91个样本。
- `b-techweb-fangwu.txt`（3 处）
  - 39：Fang Wu表示，其团队在开发蛋白质推理基础模型Proteo-R2期间，使用Claude Opus辅助准备训练数据。
  - 45：据Fang Wu介绍，恢复缺失数据后，Proteo-R2在同源蛋白质上的泛化能力得到明显提升。
  - 94：[https://m.techweb.com.cn/article/2026-12-21/2981491.shtml]
- `b-tomsguide-overcaution.txt`（1 处）
  - 1799：…ils,” he wrote [https://x.com/_sholtodouglas/status/2136543791209455758]. “This obsession is the single greatest thing hol…
- `b-willison-sholto.txt`（1 处）
  - 13：…nthropic [https://twitter.com/_sholtodouglas/status/2136543791209455758], in response to Fang Wu's complaint [https://twit…
