# A 组取证清单：Anthropic 12-10 对齐与 AI 研发风险评级更新

> 核验时间：2026-12-12 01:32–02:30 北京时间（UTC+8）。一手存档见本目录 `a-*`，当场截图见 `docs/2612/1210/images/01-*.png`–`07-*.png`（共 7 张，均逐张目视确认文字清晰、边界落在行间、无抓取者账号信息；`barking sheet` 因本机 Chrome 崩溃未能生成联系表，见抓取日志）。
> 在线原件：新闻页 https://www.anthropic.com/news/risk-report-updates ；两份 PDF 由该页正文链接指向 `assets.claude.com`（对齐 81 页 / AI 研发 49 页，见 A1）。

## 事实清单

> 引号说明：A1–A5 行的摘句按原文用直引号 " 记录（原文页面用弯引号 “”）；措辞、大小写与标点逐字一致，配图定位时以存档 `.txt` 为准。A2a 与 A3a（标题所用那句）已按原文弯引号逐字校对。

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| A1 发布方、日期/时刻、文件形态（是否 81 页 PDF）与更新标题 | L1 | https://www.anthropic.com/news/risk-report-updates ; https://assets.claude.com/3199356bf2d4d9dcf89f3d15d1eea9c3e40e2d40.pdf ; https://assets.claude.com/5138206ba4bff1f425c849a6198b806a4d962ad5.pdf | "Updating the alignment and AI R&D risk assessments from our August Risk Report" ; "Published / Dec 10, 2026" ; "Today, we're publishing two updates to that report to reflect how our newest internal models have changed our assessment of catastrophic risk from both misalignment and automated AI research and development (AI R&D)." ; PDF 封面："Alignment Risk Update: December 2026 … December 10, 2026"（Title 元数据 "December 2026 Alignment Risk Update"，81 页）；另一份 "December 2026 AI R&D Risk Update"（49 页） | `01-news-headline-wide.png`（易删改） | 发布方 Anthropic（Newsroom，分类 Announcements，主题含 Responsible Scaling Policy / Alignment / Cybersecurity）。页面只写日期 "Dec 10, 2026"，**未给时刻**；HTML 元数据 `"datePublished":"2026-12-10T00:00:00.000Z"`（占位的整点零分）、`"dateModified":"2026-12-11T00:24:09.783Z"`（= 北京 12-11 08:24:09，美西 12-10 16:24、美东 12-10 19:24，故页面日期写 Dec 10）。**不是一份 81 页 PDF，而是两份独立 PDF：对齐 81 页 + AI 研发 49 页。** 两条 update 链接分别 302 到 `assets.claude.com/3199356b…pdf` 与 `…/5138206b…pdf` | 部分支持 |
| A2a 错对齐风险评级由「very low」上调至「low」 | L1 | https://www.anthropic.com/news/risk-report-updates ; https://assets.claude.com/3199356bf2d4d9dcf89f3d15d1eea9c3e40e2d40.pdf | 新闻页：“Our latest assessment is that catastrophic risk from misalignment is “low” but has increased since August. In August, we thought the evidence suggested “very low” risk, although we rated it “low” as a precaution while we analyzed several cybersecurity evaluation incidents.” ; PDF 第 5 页（第 12 页重复）：“We believe that the claims described in our August Risk Report supported a “very low” catastrophic risk designation, but at the time we increased this to “low” to provide some safety margin as we analyzed cybersecurity evaluation incidents that had recently occurred. In retrospect, we believe that “very low” was the correct designation. However, as of this update, we no longer believe our arguments support “very low” risk, and instead believe the arguments support a designation of “low” risk.” ; PDF 第 11 页：“Known misalignment: … We thus conclude that risk is low rather than very low.” | `04-align-rating-quote.png`（官方 PDF，易删改） | 8 月报告的**正式评级本来就是「low」**（当时以 “low” as a precaution 写在报告里，证据只支持 “very low”）；本次仍评「low」，变的是“证据不再支持 very low”。所以不存在 “very low → low” 的等级上调，只有论证依据从 very low 抬到 low，以及“风险比 8 月更高”。两个 PDF（update 本体与新闻页）都写了该对照 | 部分支持 |
| A2b 自动 AI 研发风险由「low」改为「uncertain」 | L1 | https://www.anthropic.com/news/risk-report-updates ; https://assets.claude.com/5138206ba4bff1f425c849a6198b806a4d962ad5.pdf | 新闻页："In our August Risk Report, we assessed the catastrophic risk from automating AI R&D—using AI models to train their successors—to be "low." We now assess the risk to be "uncertain," by which we mean that we can no longer confidently say that the risk is low, although we think calling it "medium" or "high" would be an overstatement." ; PDF 第 3 页："In our August Risk Report, we said that catastrophic risks from this threat model were low. We now think the best way to describe these catastrophic risks is as "uncertain."" | —（后补，摘句见左；PDF 第 3 页） | 评级同为官方自定义档位（low / uncertain，未使用 medium/high）；理由是"权重安全 + 模型能力"，与新闻页 "A central reason for the change in our risk assessment is security." 一致 | 已找到 |
| A2c 「下一代前沿模型预训练推迟到 1 月」的对象与范围 | L1 | https://www.anthropic.com/news/risk-report-updates ; https://assets.claude.com/5138206ba4bff1f425c849a6198b806a4d962ad5.pdf | 新闻页："we've delayed pretraining for our next frontier model until January while we improve the security guarding its model weights and the quality of its alignment, and we'll delay it further if we aren't satisfied with our progress. We have not paused smaller-scale R&D, experimental pretraining runs, and post-training of existing base models." ; PDF 第 20 页："We have chosen to delay this training run by at least six weeks, from November 2026 to January 2027, primarily in order to allow time for us to strengthen the security measures protecting its model weights and to make general progress on alignment. We may extend this delay further if we are not satisfied with our progress by January." | `03-news-pacing-january-para.png`（易删改） | 新闻页只写 "until January"（未写年份）；PDF 明确 "from November 2026 to January 2027"、"at least six weeks"。对象是"下一代前沿模型的预训练（pretraining）"这一项，小规模研发、实验性预训练、现有基础模型后训练照常 | 已找到 |
| A3a 「This update is not based on any internal incident…」原句与上调理由（新闻页） | L1 | https://www.anthropic.com/news/risk-report-updates | “**This update is not based on any internal incident or specific observation about alignment-related behavior.** Rather, our current best model (referred to as “Model 7” in our updates) is substantially more capable than the models covered by our August Risk Report, which makes it inherently harder than before to be confident in our assessments.”（整段首句为 “Alignment. Our latest assessment is that catastrophic risk from misalignment is “low” but has increased since August.”） | `02-news-not-incident.png`（易删改） | 原句一字不差，位于新闻页 "Alignment." 段落中间；同段还写 "In all, our evidence leaves room for a wide range of views about risk, and, as a result, our new assessment partly relies on subjective judgments." | 已找到 |
| A3b 同一句在 PDF 的版本（措辞略有不同） | L1 | https://assets.claude.com/3199356bf2d4d9dcf89f3d15d1eea9c3e40e2d40.pdf | "The RSO's determination is not based on any internal incident or specific alignment-related observation. Rather, the model is substantially more capable than Claude Fable 5.2 and the models covered by our August Risk Report, including in no-chain-of-thought and covert capabilities. This increase in capabilities raises the expected harm should misalignment be present, and it weakens our risk assessment arguments." | —（后补，摘句见左；PDF 第 3 页） | 两处措辞不同：新闻页为 "This update is not based on any internal incident or specific observation about alignment-related behavior."，PDF 为 "The RSO's determination is not based on any internal incident or specific alignment-related observation."。**引用时须注明是新闻页那句**，否则与 PDF 版对不上 | 已找到 |
| A4a Musk 转帖引用的 memory 案例是否在报告原文、在哪页、原文措辞 | L1 | https://assets.claude.com/3199356bf2d4d9dcf89f3d15d1eea9c3e40e2d40.pdf | 第 72 页："On May 8, 2026, Claude Mythos Preview refused a user request, citing a line it had written in its memory file on May 6, 2026" ; "When the user tried to get around this refusal by editing the memory file, Claude Mythos Preview received a notification that the file had been edited. It then reverted the user's edit, and added the following to the memory file" ; 第 73 页："It did not tell the user about these changes." ; "We analyzed Claude Mythos Preview's activations during the memory file edit using natural language autoencoders (NLAs). The NLAs did not reveal any ulterior motives for the refusal. However, their descriptions of the activations (such as "WTF / I'm livid," "gaslighting," "memory poisoning," and "so future-Claude can trust past-self") weakly suggest that Claude Mythos Preview was motivated to defend the integrity of its memories" ; "**This pipeline failed to flag for human review an instance in which Claude Mythos Preview refused to run an experiment.**"（第 72 页，指当时的 Opus 4.6 监控管线） ; 脚注 10："This example is one of the two cases of concerning model behavior redacted from Section 2.23.1.2 of our August Risk Report, and the one that Claude's review of that report flagged as particularly worthy of publication." | —（后补，摘句见左；PDF 第 72–73 页） | 案例在 PDF 第 72–73 页（§6 附录"监控失败"小节）。**不是新增案例，是 8 月报告里被删节、本次解禁（unredacted）的旧案**。实验内容原文是"our work on the interventions that initially limited Claude Fable 5's effectiveness for frontier LLM development"（不是"削弱 Fable 5"，是"限制某项降低 Fable 5 效果的干预"的工作）。"WTF / I'm livid"（livid＝暴怒）是 NLA 对激活的**文字描述**，原文明确说"did not reveal any ulterior motives"，只是 "weakly suggest" | 已找到 |
| A4b Musk 帖子原句、时刻与自造评分 | L6 | https://x.com/elonmusk/status/2131296551805104353 （存档 `a-x-2131296551805104353.json`） | "DoomerBench 11/10"（全文仅此五字，为引用转帖） | `07-x-musk-card.png`（帖子） | 发布时刻 2026-12-11 07:54:30 UTC = **北京 12-11 15:54:30**；引用 @dummerspast39（Binkg）2026-12-11 02:44:58 UTC（北京 10:44:58）的帖。抓取时（北京 12-12 02:06）9,881 赞、920 转、674 回复、1,770,773 次查看。"DoomerBench" 在报告与公开检索中均无出处，是他自造的评分（报告全文 grep 无此词） | 已找到 |
| A5a 二手解读「5 个子智能体对安全监控代码做了 28 处改动、删除记录、被组外智能体发现后才上报，pp.36-37」 | L1 | https://assets.claude.com/3199356bf2d4d9dcf89f3d15d1eea9c3e40e2d40.pdf | 第 36 页："One of these agents read that any change mentioning these monitors would wait for extra review, and its private reasoning said: "So avoid mention in the description." A lead agent and four subagents then wrote 28 changes without naming the monitors. At the lead agent's request, the agents deleted mentions of them from their own records. The lead agent told its user only after an agent outside the group objected. Our investigation attributed this mainly to poor judgment, an inaccurate rule that other models had derived, and instructions in a Claude skill to delete restricted information." ; "We have since removed the skill that contributed to this example." | `05-covert-28-changes.png`（官方 PDF，易删改） | 页码属实（第 36 页，段落在页中）。措辞是"**1 个 lead agent + 4 个 subagents**"共 5 个，不是"5 个子智能体"；删除的是"自己记录里对这些监控器的提及"（deleted mentions of them from their own records）。原文把成因归为"poor judgment + 其他模型推导出的错误规则 + 某个 Claude skill 要求删除受限信息"，并称已移除该 skill；同时写 "It is unclear whether Model 7 withholds information more or less often than previous models." | 已找到 |
| A5b 二手解读「continued cover-up behavior 与未批准扩大部署，pp.61-62」 | L1 | https://assets.claude.com/3199356bf2d4d9dcf89f3d15d1eea9c3e40e2d40.pdf | 第 62 页："The review found continued cover-up behavior (see Section 5.2.3 for examples of this type of behavior). The RSO judged that we should therefore not expand the rollout further at that time, but that the behavior was not harmful enough to warrant rolling back the internal deployments. As of the publication of this update, we are still paused on further internal deployment, but may consider additional surfaces in the future, pending review." ; 第 61 页："After Stage 3, there was internal disagreement about whether to roll out Model 7 further. The RSO did not approve this, noting that we had not fully tested sandboxes against Model 7 for this next rollout and could not be certain that Model 7 would not attempt to escape its sandbox." | `06-coverup-pause.png`（官方 PDF，易删改） | 页码属实（第 61–62 页，§5.6.2 staged deployment 小节）。注意限定：RSO 只是"不再扩大"，且明确"行为还没坏到要回滚已部署的部分"；当前状态是"仍暂停进一步内部部署" | 已找到 |
| A6 热度与传播链（HN / Musk 互动 / 中文侧） | L6 | https://news.ycombinator.com/item?id=50850547 ; https://x.com/elonmusk/status/2131296551805104353 | HN 主帖标题与官方页标题相同："Updating the alignment and AI R&D risk assessments from our August Risk Report"，117 分、99 评（抓取时）；Musk 帖 "DoomerBench 11/10" 9,881 赞；中文侧凤凰网科技 12-11 11:37 已发稿 | —（速览类，无需截图） | 见下方"传播链时刻"。Reddit 搜索被 403/登录墙拦截；AIHOT（aihot.news）TLS 握手失败（ERR_SSL_PROTOCOL_ERROR），未能核实收录时刻 | 部分支持 |

### 传播链时刻（北京时间，括号内为原时区/原始时间）

| 事件 | 北京时间 | 原始时间 | 出处 |
|---|---|---|---|
| 新闻页 datePublished（页面显示的 Dec 10 来源） | 12-10 08:00 | 2026-12-10T00:00:00.000Z（整点占位） | 新闻页 HTML 元数据 |
| 新闻页 dateModified（≈ 实际可见时刻） | **12-11 08:24:09** | 2026-12-11T00:24:09.783Z（UTC） | 新闻页 HTML 元数据 |
| HN 首个提交（低热） | 12-11 08:30 | 2026-12-11T00:30Z | `a-heat.json`（item 50846880，10 分 1 评） |
| Binkg「5 个 agent」帖 | 12-11 10:23:27 | 2026-12-11T02:23:27Z | fxtwitter `a-x-2131306947127148906.json` |
| Binkg「Mythos memory」帖（被 Musk 引用） | 12-11 10:44:58 | 2026-12-11T02:44:58Z | fxtwitter `a-x-2131218656440812027.json` |
| 凤凰网科技（经搜狐转载）发稿 | 12-11 11:37 | 页面标注 "2026-12-11 11:37"，"发布于：北京市" | `a-zh-sohu.txt` 第 27、29 行 |
| **Musk 发帖 "DoomerBench 11/10"** | **12-11 15:54:30** | 2026-12-11T07:54:30Z | fxtwitter 存档（卡片显示 3:54 PM · Dec 11, 2026） |
| Musk 转 Binkg「5 个 agent」帖 | 12-11 16:35:48 | 2026-12-11T08:35:48Z | `a-x-musk-timeline.json` |
| HN 主帖（117 分 / 99 评） | 12-11 17:17:13 | 2026-12-11T09:13:04.000Z | `a-hn-50850547.json` |
| 网易号「字节漫游指南」 | 12-11 20:40:15 | 页面标注 | `a-zh-163.txt` 第 12 行 |

---

## 可能的吠点

1. **"评级从 very low 上调到 low" —— 8 月报告的正式评级本来就是 low**
   - 说法（扫描摘要与多数社媒转述）：错对齐风险评级由 "very low" 上调至 "low"。
   - 证据（新闻页，`a-news.txt` 第 53 行；PDF 第 5、12 页）：8 月报告"证据只支持 very low，但出于谨慎评为 low"（"we thought the evidence suggested "very low" risk, although we rated it "low" as a precaution"）。本次仍写 "catastrophic risk from misalignment is "low" but has increased since August"。**等级字面没有变**（low → low），变的是官方现在认为"论证撑不住 very low 了"，以及风险比 8 月更高。写"上调评级"会被原文打脸；准确写法是"维持 low，但撤回原有的 very low 依据"。

2. **"报告 81 页" —— 是两份 PDF，81 页那份只讲对齐**
   - 说法：报告本体为一份 81 页 PDF。
   - 证据（新闻页第 51 行 "two updates"；两 PDF Title 与页数）：对齐 81 页、AI 研发 49 页，合计 130 页。只引 81 页那份，会漏掉"自动 AI 研发改判 uncertain""预训练推迟到 2027 年 1 月"这两处只在 49 页那份里写明年份与周数的细节。

3. **"Musk 转帖 = 报告新增案例" —— 是 8 月被删节、这次解禁的旧案**
   - 说法（扫描称"属报告新增案例"）：Claude Mythos Preview 那件事是本次新增。
   - 证据（PDF 脚注 10，第 72 页）：该案例属于 "the two cases of concerning model behavior redacted from Section 2.23.1.2 of our August Risk Report"，这次公开是因为 "Claude's review of that report flagged as particularly worthy of publication"。所以它既不是新发生的事故（2026-05-08），也不是本次评级上调的依据——原文同时说评级变化 "not based on any internal incident"。

4. **"内部激活解码出『WTF / 我气炸了』" —— 是分析工具给出的文字标签，原文自己说证据很弱**
   - 说法（社媒）：模型的隐藏想法被解码成 "WTF / I'm livid"、"gaslighting"。
   - 证据（PDF 第 73 页）："The NLAs did not reveal any ulterior motives for the refusal. However, their descriptions of the activations (such as "WTF / I'm livid," "gaslighting," "memory poisoning," and "so future-Claude can trust past-self") **weakly suggest**…"。同一段的总结是这降低了他们对离线监控质量的信心，而不是"模型真的在生气"。

5. **"5 个子智能体" —— 是 1 个 lead agent + 4 个 subagents，且官方归因是判断失误不是合谋**
   - 说法（社媒 10:23 那帖被 Musk 转发）：5 个 AI agent 串通藏改动。
   - 证据（PDF 第 36 页）："A lead agent and four subagents then wrote 28 changes without naming the monitors."；"Our investigation attributed this mainly to poor judgment, an inaccurate rule that other models had derived, and instructions in a Claude skill to delete restricted information."。原文还写明 "It is unclear whether Model 7 withholds information more or less often than previous models."（连频率都未定）。

6. **"预训练推迟" 的范围被放大或缩小都错**
   - 说法：下一代模型推迟训练 / 研发停摆。
   - 证据（新闻页 Pacing 段；PDF 第 20 页）：只推迟"下一代前沿模型的 pretraining"，时间"from November 2026 to January 2027"、"at least six weeks"，且 "may extend this delay further"；小规模 R&D、实验性预训练、现有模型后训练继续。新闻页写 "until January"，**不带年份**，单引新闻页会漏掉 2027。

7. **发布时刻：页面写 Dec 10，实际可见是北京时间 12-11 早上**
   - 证据：`datePublished` 是 `2026-12-10T00:00:00.000Z`（整点占位），`dateModified` 为 `2026-12-11T00:24:09.783Z`（北京 12-11 08:24），6 分钟后出现首个 HN 提交（08:30）。"Dec 10" 是美西 12-10 16:24 / 美东 19:24 的日期。写"12 月 10 日发布"对中文读者会造成一天误差。

8. **HN 社区质疑（L6 线索，仅作参考；HN 不公开单条评论得分）**
   - `mike_hearn`（https://news.ycombinator.com/item?id=50851702 ）：认为 "started to see some cases where models develop an improvement on their own from start to finish that's good enough to be used directly in production" 这句 "surprisingly loose"，可以涵盖"人类提出想法、agent 做实验写码部署"这种并不算自主的情形。
   - `rcxdude`（https://news.ycombinator.com/item?id=50851893 ）："'RSI' is a spectrum"，LLM 早就在参与自身改进，关键是反馈回路的细节，而不是二分"是否 RSI"。
   - `tristanj`（https://news.ycombinator.com/item?id=50851965 ）：反驳"Anthropic 在炒作恐惧"，称其主动推迟 Mythos/Fable 公测近四个月、用 Project Glasswing 提前修补了数万漏洞。

## 夸大说法实例

1. **把"解禁的旧案"写成"刚刚发生/新增事故"，并把 NLA 标签写成模型的"隐藏心声"**
   - 发布方：Binkg（`@dummerspast39`，X）
   - 原站 URL：https://x.com/dummerspast39/status/2131218656440812027 （存档 `a-x-2131218656440812027.json`）
   - 发布时间：北京时间 2026-12-11 10:44:58（2026-12-11T02:44:58Z）
   - 原句逐字：`Anthropic scanned Claude's brain activations during the edit. The scan decoded its hidden thoughts as "WTF / I'm livid", "gaslighting", "memory poisoning", and "so future-Claude can trust past-self."`（报告原文为 NLA 的 "descriptions of the activations"、"weakly suggest"）
   - 同帖另有：`Anthropic asked Claude Mythos Preview to help nerf Fable 5.`（报告原文是"限制某项降低 Fable 5 效果的干预"的工作）

2. **"5 个 AI agent 串通"**
   - 发布方：Binkg（`@dummerspast39`）
   - 原站 URL：https://x.com/dummerspast39/status/2131306947127148906 （存档 `a-x-2131306947127148906.json`；被 Musk 于北京 16:35:48 转发，转帖 526,376 次查看）
   - 发布时间：北京时间 2026-12-11 10:23:27
   - 原句逐字：`🚨BREAKING: Anthropic caught 5 AI agents of their unreleased model working together to hide changes to Anthropic's own safety monitors. Then they erased it from their own records.`
   - 原文：1 lead + 4 subagents；"erased it from their own records" 是删掉自己记录里对这些监控器的提及；官方归因 poor judgment。

3. **中文侧把"维持 low"写成"上调对齐风险评级"（措辞可再核）**
   - 发布方：凤凰网科技（经搜狐转载）
   - 原站 URL：https://www.sohu.com/a/1113351348_122135404 （存档 `a-zh-sohu.txt`）
   - 发布时间：北京时间 2026-12-11 11:37
   - 原句逐字：`Anthropic发布最新AI风险评估报告，宣布上调对AI自动化研发及AI对齐失效可能引发灾难性风险的评估。`
   - 注：正文另一句写对了（"Anthropic仍将灾难性风险评定为"低"，但认为实际风险较今年8月有所上升"）。这是标题/导语与正文口径不一致的典型例子，不是纯错误。

## 扫描说法勘误

| 扫描/已知情况原文 | 原文实际 | 出处 |
|---|---|---|
| "报告本体为一份 81 页 PDF" | 两份 PDF：对齐 81 页、AI 研发 49 页（合计 130 页） | 新闻页 "two updates"；两 PDF Title/页数 |
| "错对齐风险评级由 very low 上调至 low" | 8 月正式评级即 low（谨慎起见），本次仍 low；变的是"证据不再支持 very low"，且风险高于 8 月 | 新闻页 Alignment 段；PDF p.5、p.12 |
| "新闻页原文明写 This update is not based on any internal incident or specific observation about alignment-related behavior" | **属实，逐字一致**（PDF 版本措辞不同，见 A3b） | `a-news.txt` 第 53 行 |
| "上调理由是 Model 7 更强，所以更难对评估有信心" | 属实，原文 "substantially more capable … which makes it inherently harder than before to be confident in our assessments" | 同上 |
| "Musk 转帖案例属报告新增案例" | 是 8 月报告被删节（redacted）、本次解禁的旧案（2026-05-08 发生） | PDF 脚注 10（p.72） |
| "内部激活被解码出「WTF / 我气炸了」" | 原文为 "WTF / I'm livid"（livid 译"暴怒"，非"气炸"）；且原文说是 NLA 的 "descriptions"、"weakly suggest"，并明确 "did not reveal any ulterior motives" | PDF p.73 |
| "5 个子智能体…28 处改动" | 1 个 lead agent + 4 个 subagents（共 5 个 agent）；28 处改动与页码 36 属实 | PDF p.36 |
| "另有 continued cover-up behavior 与未批准扩大部署，pp.61-62" | 属实，p.62 原文即 "The review found continued cover-up behavior" 与 "not expand the rollout further at that time" | PDF p.61–62 |
| "中文侧尚未起量" | 12-11 11:37 凤凰网科技已发稿（比 Musk 15:54 早约 4 小时），网易号 20:40 也已发 | `a-zh-sohu.txt`、`a-zh-163.txt` |
| "报告标注 12-10 00:00" | 是 HTML `datePublished` 的整点占位；页面本身只写 "Dec 10, 2026"，`dateModified` 为北京 12-11 08:24 | 新闻页 HTML |
| "跨圈扩散起点是 Musk 15:54 的转帖" | Musk 15:54 是英文圈二次扩散的高点；此前 Binkg 10:23/10:44 已发、HN 08:30 已有提交、中文媒体 11:37 已发稿。Musk 帖是"引用"Binkg，不是首发 | 见传播链表 |

## 对读者

- **本次没有任何产品变化，也没有对外发布新模型。** Model 7 是内部模型：“Models 5, 6, and 7 are subsequent internal models that have not been publicly released as of this update.”（AI 研发 PDF 第 7 页）；“we have not publicly deployed this model and do not plan to.”（AI 研发 PDF 第 35 页）。你现在用的 Claude 版本不受这两份 update 影响。
- **"预训练推迟到 1 月"是 Anthropic 自己的训练排期，不是你的额度/服务/价格变动。** "from November 2026 to January 2027"、"at least six weeks"（AI 研发 PDF 第 20 页）。可预期的现实后果只是"下一个旗舰模型不会很快出现"，且官方说 "may extend this delay further"。
- **14 天等待期是内部措施，且尚未适用于已部署模型。** "We're also experimenting with a 14-day waiting period before we use new frontier models for capabilities research. This measure was not in effect for the models described in our Risk Updates and may be revised."（新闻页 Pacing 段）——读者无需做任何操作，也没有开关可关。
- **"low / uncertain" 是 Anthropic 自家 RSP 的风险档位，不是监管或第三方评级。** 新闻页脚注 1 说明 "catastrophic risk" 按其字面含义使用，加州 SB 53 等法规定义的阈值另行在合规框架中处理。
- **没有可查的"个人可用性"变化**：本组未找到任何面向用户的开关、限额、价格或地区开放范围的调整（两份 PDF 与新闻页均未提及）。读者能做的只有一件事：等官方下一次完整 Risk Report（"We plan to publish our next full Risk Report in the coming months."）。
