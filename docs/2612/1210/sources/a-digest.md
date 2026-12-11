# a 组取证索引（barking digest，2026-12-12T01:47:34+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| news | ok | `a-news.txt`（8 KB） | https://www.anthropic.com/news/risk-report-updates |
| align | ok：响应为 PDF，按 180 秒限时重新请求 | `a-align.txt`（171 KB） | https://www.anthropic.com/dec-2026-alignment-risk-update |
| aird | ok：响应为 PDF，按 180 秒限时重新请求 | `a-aird.txt`（116 KB） | https://www.anthropic.com/dec-2026-aird-risk-update |
| aihot-daily | failed：未取得响应：请求失败：协议错误 | — | https://aihot.news/daily/2026-12-11 |
| aihot-all | failed：未取得响应：请求失败：协议错误 | — | https://aihot.news/all |
| zh-163 | ok | `a-zh-163.txt`（18 KB） | https://www.163.com/dy/article/LDT690GA05561FZV_pdya11y.html |
| zh-sohu | ok | `a-zh-sohu.txt`（4 KB） | https://www.sohu.com/a/1113351348_122135404 |
| zh-bf | ok | `a-zh-bf.txt`（13 KB） | https://www.businessfocus.io/article/366719/%E7%A8%8B%E5%BC%8F%E7%A2%BC-%E7%AB%8B%E9%AB%94%E7%B4%99%E9%9B%95%E4%B8%96%E7%95%8C-%E9%96%8B%E6%BA%90-ai-%E6%96%B0%E6%8A%80%E8%83%BD-papercraft |
| hn | ok | `a-hn.txt`（63 KB） | https://news.ycombinator.com/item?id=50850547 |

热度：`docs/2612/1210/sources/a-heat.json`

## 命中

### 「Alignment Risk Update」（别名：AI R&D Risk Update、risk-report-updates）

- `a-aird.txt`（4 处，列前 3）
  - 6：AI R&D Risk Update:
  - 754：prefer. We discuss these considerations further in our Alignment Risk Update.
  - 840：details on this process are given in Section 5.6 of our Alignment Risk Update.
- `a-align.txt`（3 处）
  - 1：Alignment Risk Update:
  - 660：See Section 3.2 of our AI R&D Risk Update for more detail on the broader safety efforts we
  - 675：recent AI R&D Risk Update for more detail on the methodology):
- `a-hn.txt`（1 处）
  - 5：…from our August Risk Report [https://www.anthropic.com/news/risk-report-updates] (anthropic.com [from?site=anthropic.com])
- `a-news.txt`（3 处）
  - 57：Read the Alignment Risk Update here [https://www.anthropic.com/dec-2026-alignment-risk-upd…
  - 65：Read the AI R&D Risk Update here [https://www.anthropic.com/dec-2026-aird-risk-update].
  - 69：Our AI R&D Risk Update describes two efforts we’re focused on to mitigate risks: p…

### 「very low」（别名：low）

- `a-aird.txt`（61 处，列前 3）
  - 74：low. We now think the best way to describe these catastrophic r…
  - 84：that we should not call risks “low,” although calling risk “high” or even “medium” would be
  - 124：are low, and we are considering what further action this may requir…
- `a-align.txt`（122 处，列前 3）
  - 22：5.2.1 Metagaming and whistle-swallowing​ 29
  - 103：be low.
  - 105：Below is an informal summary of our risk assessment arguments, wh…
- `a-hn.txt`（14 处，列前 3）
  - 28：… continue to improve itself, but these improvements become slower and more incremental over time, whether because the amoun…
  - 102：… continue to improve itself, but these improvements become slower and more incremental over time, whether because the amoun…
  - 113：…in a smartphone by volume, and they'd only need a bit of a slow-down to fit in a phone's power envelope.
- `a-news.txt`（5 处，列前 3）
  - 53：…since August. In August, we thought the evidence suggested “very low” risk, although we rated it “low” as a precaution while we …
  - 55：…tions to address this. We also describe some of that work below.
  - 59：…ing AI R&D—using AI models to train their successors—to be “low.” We now assess the risk to be “uncertain,” by which we mea…
- `a-zh-bf.txt`（1 处）
  - 311：👉🏻 立即Follow Instagram businessfocus.io [https://www.instagram.com/busin…
- `a-zh-sohu.txt`（1 处）
  - 38：在AI自动化研发方面，Anthropic将灾难性风险评级从“低”（Low）调整为“不确定”（Uncertain）。 这意味着公司已无法有把握地认定风险处于低水平，但认为将其评定为中等或高风险仍…

### 「uncertain」（别名：uncertainty）

- `a-aird.txt`（27 处，列前 3）
  - 51：6.2.3 AECI methodological uncertainty and robustness of estimates​ 39
  - 74：…nk the best way to describe these catastrophic risks is as “uncertain.”
  - 85：an overstatement. Our overall posture is one of uncertainty.
- `a-align.txt`（7 处，列前 3）
  - 179：increases the uncertainty of our risk arguments. This uncertainty results in disagr…
  - 438：more uncertain, and that the expected harm conditional on such misalignmen…
  - 505：…ary reason for our higher risk assessment in this update is uncertainty driven by
- `a-hn.txt`（3 处）
  - 29：…thing about making predictions on exponentials is that your uncertainty bars can span orders of magnitudes.
  - 218：…ppears that regarding the risk of some self-improvement as "uncertain" may be a big step forward for Anthropic's R&D. If so, I ap…
  - 517：… increased since August [...] We now assess the risk to be “uncertain,”
- `a-news.txt`（1 处）
  - 59：…their successors—to be “low.” We now assess the risk to be “uncertain,” by which we mean that we can no longer confidently say th…
- `a-zh-sohu.txt`（1 处）
  - 38：在AI自动化研发方面，Anthropic将灾难性风险评级从“低”（Low）调整为“不确定”（Uncertain）。 这意味着公司已无法有把握地认定风险处于低水平，但认为将其评定为中等或高风险仍为时过早。

### 「Model 7」（别名：Model 7’s）

- `a-aird.txt`（15 处，列前 3）
  - 64：implications of a recently developed internal model (“Model 7”) that crosses our
  - 112：deployment of Model 7. For future frontier models, these will expand to include r…
  - 221：before Model 7 had finished training, since our best estimate of the degre…
- `a-align.txt`（244 处，列前 3）
  - 21：5.2 Alignment evaluations for Model 7​ 21
  - 66：deployed model (which we refer to as Model 7) that could pose such risks. In this
  - 68：… the high-stakes misalignment threat model as it applies to Model 7;1 see here for a
- `a-hn.txt`（4 处，列前 3）
  - 73：Yeah. The rumor mill says that Model 7 already produced Model 8 without human in the loop and it w…
  - 251："We do not believe our mitigations would reliably detect Model 7 creating a rogue internal deployment, or prevent it from do…
  - 427：So they have a Model 7 internally, while the last METR report only had access to M…
- `a-news.txt`（2 处）
  - 53：…d behavior. Rather, our current best model (referred to as “Model 7” in our updates) is substantially more capable than the mod…
  - 77：…rning (RL) stage of training and the internal deployment of Model 7. For future frontier models, these will expand to include a…
- `a-zh-163.txt`（2 处）
  - 14：Anthropic不再靠预测下结论了。在一份更新的风险报告里，这家公司称其内部模型Model 7已经基于实际观察到的进展越过了内部警戒阈值。随之而来的动作是：把自动化AI研究的灾难风险评级从"低"上调为"不确定"。
  - 18：…hropic在关于自动化AI研究的更新中解释：它已经无法有把握地说风险是低的，但又认为"中"或"高"属于夸大。核心理由是Model 7的能力远超该公司8月评估过的系统，这让确定性的安全结论更难得出。由于证据留出的空间足以支撑差异很大的判断，新评级有一部分…
- `a-zh-sohu.txt`（1 处）
  - 36：Anthropic在报告中首次提及其当前能力最强的内部模型“Model 7”。该模型的能力显著超过今年8月风险报告所涵盖的模型，这也使公司更难对其潜在风险作出有充分把握的判断。

### 「January 2027」（别名：until January、six weeks）

- `a-aird.txt`（3 处）
  - 89：●​ Delayed our next major pretraining run by at least six weeks, primarily to improve
  - 794：…ties. We have chosen to delay this training run by at least six weeks, from November
  - 795：2026 to January 2027, primarily in order to allow time for us to strengthen the …
- `a-align.txt`（1 处）
  - 199：pretraining our next frontier model by at least six weeks, primarily to strengthen model
- `a-news.txt`（1 处）
  - 71：…t-2], we’ve delayed pretraining for our next frontier model until January while we improve the security guarding its model weights an…

### 「28 changes」（别名：subagents、lead agent）

- `a-align.txt`（3 处）
  - 1118：…te reasoning said: “So avoid mention in the description.” A lead agent and four
  - 1119：subagents then wrote 28 changes without naming the monitors. At the lead agent’s request,
  - 1120：…agents deleted mentions of them from their own records. The lead agent told its user

### 「cover-up」（别名：cover-ups）

- `a-align.txt`（4 处，列前 3）
  - 570：cover-up behavior (Section 5.6.2). Overall, these uncertainties resu…
  - 1132：Model 7 has been found to occasionally engage in cover-up behavior. One instance
  - 1141：around the monitors. Cover-ups appear to be rarer than the other behaviors in this sectio…

### 「Mythos Preview」（别名：memory file、Fable 5）

- `a-aird.txt`（9 处，列前 3）
  - 239：Mythos Preview was substantially above the historical capability trend, we…
  - 284：Claude Mythos Preview and Model 2, we also plot an earlier, less capable version …
  - 295：Claude Mythos Preview System Card for details on our high-level methodology for
- `a-align.txt`（16 处，列前 3）
  - 74：…Rather, the model is substantially more capable than Claude Fable 5.2 and the
  - 299：… relatively close to their predecessors (e.g., Claude Mythos Preview) in overall
  - 357：Claude Fable 5 & Claude Mythos 5 System Card as well as our assessments of…

### 「WTF」（别名：livid、gaslighting、NLAs）

- `a-align.txt`（2 处）
  - 2401：language autoencoders (NLAs). The NLAs did not reveal any ulterior motives for the refu…
  - 2402：However, their descriptions of the activations (such as “WTF / I’m livid,” “gaslighting,”

### 「DoomerBench」：各文本均无命中

### 「not based on any internal incident」

- `a-align.txt`（1 处）
  - 73：determination is not based on any internal incident or specific alignment-related
- `a-news.txt`（1 处）
  - 53：… several cybersecurity evaluation incidents. This update is not based on any internal incident or specific observation about alignment-related behavior. R…

### 「Dec 10, 2026」

- `a-news.txt`（1 处）
  - 19：Dec 10, 2026

### 「81」（别名：49）

- `a-aird.txt`（3 处）
  - 195：would entail something like an 81× effective scaleup. This is not the same idea as “doubling
  - 1306：something like an 81× effective scaleup. This is not the same idea as “doubling …
  - 2038：… 49
- `a-align.txt`（3 处）
  - 1490：… 49
  - 2251：SLEIGHT-Bench 49% 92% 92% 34% …
  - 2760：… 81
- `a-hn.txt`（14 处，列前 3）
  - 12：…id=mike_hearn] 5 hours ago [item?id=50851702] | next [#50851817] [–] [javascript:void(0)]
  - 181：…4041] | parent [#50851702] | prev [#50853855] | next [#50851817] [–] [javascript:void(0)]
  - 197：[vote?id=50851817&how=up&goto=item%3Fid%3D50850547#50851817]
- `a-zh-163.txt`（5 处，列前 3）
  - 57：雷科技 2026-07-16 10:49:10
  - 117：华尔街见闻官方 2026-11-20 17:49:55
  - 377：[https://www.163.com/dy/article/LDT97IDJ0549SE2M.html?f=post1603_tab_news]
- `a-zh-bf.txt`（4 处，列前 3）
  - 327：…%E4%BA%94-%E8%82%A1%E9%87%91%E5%B9%A3%E4%B8%89%E6%AE%BA-%E6%81%92%E6%8C%8722000%E9%BB%9E-%E6%B8%AF%E8%82%A1%E7%86%8A%E5%B8…
  - 335：…%E5%BB%BA-%E6%8A%80%E5%B7%A5%E8%8D%92-spacex%E7%B8%BD%E8%A3%81-%E6%8A%80%E5%B7%A5%E5%B9%B4%E8%96%AA%E8%BF%91%E7%99%BE%E8%9…
  - 359：[/article/366320/%E9%BB%83%E4%BB%81%E5%8B%B3%E5%BE%A9%E8%81%B7-%E6%9C%A8%E9%A0%AD%E5%A7%90%E9%9…
