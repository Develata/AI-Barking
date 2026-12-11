# 1210 期事实核验清单

口径：时间一律北京时间（UTC+8），括号内保留原时区。级与结果按 `EDITORIAL.md`“事实分级”与“核验流程”：✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。存档为 `docs/2612/1210/sources/` 下同名文件。

## 主帖一：微软「60 天」

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月10日，微软总裁 Brad Smith 接受《财富》采访 | L4 | ✅ | `c-fortune.txt`（fortune.com/2026/12/10/microsoft-brad-smith-interview-ai-safety-accident-risk/） | 署名时间 December 10, 2026, 3:29 PM ET = 北京 12-11 04:29；**采访日期原文未给**，「12月10日」指发文日，正文不写「（美东）」以免被读成采访时刻 |
| 称近期最可能的是网络攻击打瘫供水、食品链或电网 | L4 | ✅ | 同上 | 原句 `Smith predicted that the most likely near-term accident would be a cyber-based disruption of critical infrastructure, such as the water supply, food chain, or electrical grid.` —— 是 `such as` 举例，不是清单 |
| 「这可能在未来60天内发生」 | L4 | ✅ | 同上 | 原句 `That could happen in the next 60 days, he said`；谓语是 **could**，不是 will；同句后半 `arguing that people need to focus on real-world threats happening now rather than far-off AI extinction events`（正文未引用，故未写） |
| 12月8日的65页白皮书 | L1 | ✅ | `c-ms-whitepaper.pdf`、`c-ms-blog.txt`（blogs.microsoft.com/2026/12/08/ai-safety-cant-wait/） | 封面 `AI Safety / Can't Wait / A framework for bold action to protect the public / DECEMBER 2026`；PDF 末页页码 65；博客署 `Dec 8, 2026`，未给时刻 |
| 白皮书没这句（60 天） | L1 | ✅ | 同上 | 转文本后 `60 days`、`two months` 在 PDF 与博客均零命中 |
| 对你：这次是政策倡议，不改产品与价格 | L1 | ✅ | `c-ms-whitepaper.pdf`、`c-ms-blog.txt` | 全文无产品名、无报价、无购买链接，五项措施都是政策诉求；只能证明「这份文件不改产品与价格」，不能推出对现有产品的全面保证 |
| 同一篇博客呼吁国会在2027年上半年立法 | L1 | ✅ | `c-ms-blog.txt`（第 117 行） | `ask Congress to pass comprehensive and ambitious AI safety legislation on a bipartisan basis in the first half of 2027`。**此前稿误把这条归给白皮书**，白皮书本是同一篇博客指向的 aka.ms/AISafetyPolicyPaper；已改为「同一篇博客」 |
| ①IT 之家称「白皮书指出 AI 正在形成人类读不懂的语言」 | L5（转述） | ✅ | `c-ithome.txt` | 原句「白皮书指出，自我改进型 AI 正在形成一些人类无法读懂的语言」，2026-12-11 09:40:28；逐字保留「正在形成」 |
| ①白皮书第21页只是建议，确保模型不以人类看不见的方式通信（neuralese） | L1 | ✅ | `c-ms-whitepaper.txt` p.21（PDF 第 21 页，印刷页码 21） | 原句 `One important safeguard is ensuring models do not use forms of reasoning or communicate in ways that are hidden from or unintelligible to humans, sometimes referred to as "neuralese."`。**此前稿写「第20页」是页码硬错，已改 21**；批注图 `05-ms-neuralese.png` 底图即此页 |
| ①「正在形成」是微软博客的判断，非白皮书结论 | L1 | ✅ | `c-ms-blog.txt`（第 151 行） | `AI agents are beginning to seek out other agents unexpectedly to coordinate opportunistically, and they are beginning to communicate with one another in language that humans don't understand, called neuralese`。白皮书全文只有上述建议句，无「正在形成」的断言；《财富》亦写 `It said self-improving AI is forming languages humans can't read`（L4），故「正在形成」至少有两处出处，正文取更接近原话的博客 |
| ②原文用 could | L4 | ✅ | 同第 3 行 | — |
| ②两例（欧洲冰箱被远程切化霜、微软与空管事故）都在10–11月，早于窗口，未归因于 AI | L4 | ✅ | 同上 | 原文 `In October and November, hackers remotely switched refrigerators across Europe into defrost mode, an attack French administrators attributed to outdated technology.` 与 `recent high-profile outages at Microsoft and in air traffic control systems followed attempts to update those systems.` —— 归因分别是老旧设备与更新尝试；微软与空管两例原文只写 `recent`，精确月份未见 |

## 主帖二：Anthropic 风险更新

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 12月10日，Anthropic 发两份更新 | L1 | ✅ | `a-news.txt`、`a-align.pdf`、`a-aird.pdf` | 页面只写 `Dec 10, 2026`；`datePublished` 为整点占位 `2026-12-10T00:00:00Z`，`dateModified` 为 `2026-12-11T00:24:09Z` = 北京 12-11 08:24。正文用页面日期，精确首发时刻无证据 |
| 错对齐的灾难性风险仍评「低」，但自评比8月高 | L1 | ✅ | `a-news.txt` | `our latest assessment is that catastrophic risk from misalignment is "low" but has increased since August`；评的是**灾难性风险**这一档，不是对所有错对齐行为的判断 |
| 8月证据只支持「极低」，当时谨慎写「低」，现在说论证撑不住 | L1 | ✅ | `a-news.txt`、`a-align.txt` p.5 | 新闻页 `In August, we thought the evidence suggested "very low" risk, although we rated it "low" as a precaution`；PDF `we no longer believe our arguments support "very low" risk` |
| 自动研发同类风险改「不确定」 | L1 | ✅ | `a-news.txt`、`a-aird.txt` p.3 | `We now assess the risk to be "uncertain," by which we mean that we can no longer confidently say that the risk is low`；指**自动化 AI 研发带来的灾难性风险** |
| 下一代前沿模型预训练推到2027年1月，不满意还会再延 | L1 | ✅ | `a-aird.txt` p.20、`a-news.txt` | `we've delayed pretraining for our next frontier model until January while we improve the security guarding its model weights`、`we'll delay it further if we aren't satisfied with our progress`；同段写 `We have not paused smaller-scale R&D, experimental pretraining runs, and post-training of existing base models`，故只限下一代前沿模型 |
| 对你：这次未宣布产品变更 | L1 | ✅ | `a-news.txt`、`a-align.pdf`、`a-aird.pdf` | 三份文件均未宣布产品、开关或价格变化；**此前稿写「现用的 Claude 不受影响」超出材料能证明的范围，已删** |
| Model-7 未公开部署，暂无公开计划 | L1 | ✅ | `a-aird.txt` p.7、p.35 | `we have not publicly deployed this model and do not plan to`；`Model 7` 是报告里的代号，正文加连字符写作 Model-7，避免与型号混淆 |
| ①网传「评级从极低上调到低」 | L6 | ⚠️ | 扫描件、`a-zh-sohu.txt` | 属待纠正的说法，正文以「网传」标出，不作为事实；**未在存档中定位到逐字说出「从极低上调到低」的原帖**，`a-zh-sohu.txt` 只有「上调AI风险评估」的概括，故这条只当被纠正对象，不给它背书 |
| ①原文写8月正式评级就是「低」，撤的是「极低」论证 | L1 | ✅ | `a-news.txt`、`a-align.txt` p.5、p.12 | 两处：新闻页 Alignment 段、PDF p.5 与 p.12；`has increased since August` 这句已移到事实段，不在吠点重复 |
| ②Musk 转帖只写「DoomerBench 11/10」，被引帖说「刚解禁8月报告一件事」 | L1 | ✅ | `a-x-2131296551805104353.json` | Musk 原帖正文只有 `DoomerBench 11/10`（北京 12-11 15:54:30）；被引帖（dummerspast39，10:44）写 `Anthropic just unredacted a story from their August risk report`——「刚」修饰 unredacted（解禁），不是「抓到」。**此前稿写「Musk 说成刚抓到的事故」属误归因，已改** |
| ②旧案：8月报告删节、这次解禁，发生在5月8日 | L1 | ✅ | `a-align.txt` p.72 与脚注 10 | `On May 8, 2026, Claude Mythos Preview refused a user request…`；脚注 `one of the two cases of concerning model behavior redacted from Section 2.23.1.2 of our August Risk Report` |
| ②「WTF／我暴怒」是分析工具对激活的描述 | L1 | ✅ | `a-align.txt` p.73 | `their descriptions of the activations (such as "WTF / I'm livid," "gaslighting"…)`；livid 译「暴怒」 |
| ②同段写没发现别的动机 | L1 | ✅ | 同上 | `The NLAs did not reveal any ulterior motives for the refusal.`；该句只 `weakly suggest` |

## 主帖三：HarnessTax

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 12月3日，伯克利与 Arena 发预印本 | L1 | ✅ | `b-arxiv-abs.txt`、`b-arxiv-pdf.txt` | `[v1] Thu, 3 Dec 2026 13:15:15 UTC`；作者 5 人标 Berkeley、Chiang 标 Arena；预印本未评审 |
| 8个模型、3对编程外壳、3个基准，共72组比较 | L1 | ✅ | `b-arxiv-pdf.txt` p.5、Table 11 | 72 组 = 8 模型 × 3 对 harness × 3 基准（SWE-bench Lite / TB2 / TB4）；TB-Science 另计 18 项，未计入 72 |
| 同模型换外壳，成本最高差5.1倍、中位1.33倍 | L1 | ✅ | `b-arxiv-pdf.txt` p.5–6、Table 10/13 | `costs differ by up to 5.1× (median 1.33×)`；5.09× 为 Luna / SWE-bench Lite / Claude Code vs Pi |
| 数据、代码与可用轨迹都公开 | L1 | ✅ | `b-harnesstax-site.txt`、`b-arxiv-pdf.txt` Table 4 | `huggingface.co/datasets/melissapan/harnesstax`、`github.com/HarnessTax/harnesstax`、`all 11,887 runs` 及可用的轨迹、逐调用记录与分析脚本；**「可用」是限定，轨迹并非全部无缺** |
| 价按 token 用量、统一价表折算 | L1 | ✅ | `b-arxiv-pdf.txt` p.4、Appendix G.2 | 成本统一按价表把 token 折成美元，`excluding sandbox compute`、`Discounts and billing terms never enter any comparison`；不是按请求次数计价 |
| ①72组里51组成本、2组成功率差异都是校正前，校正后0组 | L1 | ✅ | `b-arxiv-pdf.txt` p.5 | `51 of 72 comparisons (37 after Holm correction), compared with only 2 of 72 for success-rate gaps and none after Holm correction` |
| ②「最高差5.1倍」是成功率相近的36组里的单例（Luna 在 SWE-bench Lite） | L1 | ✅ | 同上、Table 10 | `In the 36 comparisons with similar success rates… reaches 5.09×`；36 组指经 ±10pp TOST 判定成功率相近的那些比较 |
| ②只算调用费、不含沙箱 | L1 | ✅ | 同上 | 同本表第 5 行 |

## 批注译注

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| `05-ms-neuralese.png` 说明句：确保模型不以人类看不见或读不懂的方式推理或通信——有时被称为 neuralese | L1 | ✅ | `c-ms-whitepaper.pdf` 第 21 页 | 同主帖一第 10 行原句；底图 `images/ms-neuralese-raw.png` 由 `barking shot pdf … 21` 再 `cropbox 130 470 1200 1210` 裁出 |
| `08-anthropic-notincident.png` 说明句：本次风险更新不是由事故或具体观察触发的 | L1 | ✅ | `a-news.txt`（第 53 行） | `This update is not based on any internal incident or specific observation about alignment-related behavior.`；**该句只说明本次评级更新未由事故触发，不能用来否认 5 月旧案存在**，故标题写作「不因事故」而非「不是事故」 |
| `11-harnesstax-holm.png` 说明句：72 组中 51 组成本差异达统计显著、Holm 校正后 37 组；成功率仅 2 组达显著、校正后 0 组 | L1 | ✅ | `b-arxiv-pdf.txt` 第 5 页 | `51 of 72 comparisons (37 after Holm correction)`；与成功率差异的 2/72、校正后 0 组同句；底图 `images/harnesstax-holm-raw.png` 由第 5 页 `cropbox 60 1145 615 1487` 裁出 |

## 速览

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 微软：60天，白皮书里没有 | — | — | 正文小节标题逐字 | 主帖短题（main） |
| Anthropic：错对齐没上调 | — | — | 正文小节标题逐字 | 主帖短题（main）；只覆盖错对齐评级，不覆盖自动研发那项的改评 |
| 伯克利：换壳贵5倍？ | — | — | 正文小节标题逐字 | 主帖短题（main） |
| 自测单卡 B200：扩散解码速度约为同权重自回归的2.1倍，128并发时1.4倍 | L1 | ✅ | `d-d1-zyphra.txt` | 原文 `it decodes up to 2.1 times faster than running autoregressively`、`about 2.1x for a single request, 1.7x to 1.8x from 4 to 64 concurrent requests, and 1.4x at 128`。**方向是「扩散解码 vs 同权重自回归」，此前稿写成「自回归更高」把基线当成加速方，已改**；测试条件为单张 B200、FP8、关闭 prefix caching；SWE-bench 61.1% 为自报、未见第三方复现 |
| 新条款2027年1月6日生效：美加个人住宅用户可主动同意视频训练 AI | L1 | ✅ | `d-d2-myq-tos.txt`（条款首页 `To become effective 1/6/27; last revised 12/10/26`、§2.8(b)） | 条款写明 `you can choose to opt-in or opt-out at any time`；视频 AI 仅美加、限个人住宅用途。报道改写经过的是 The Verge（`d-d2-verge.txt`，L4 ⚠️），正文只用条款本身。**不是现行默认设置已改变** |
| AutoSim 写模拟器，参评中9/20 数据集终端误差中位最低 | L1 | ✅ | `d-d3-arxiv-abs.txt` | 论文 `lowest median terminal prediction error on 9 of 20`；限**所比较的学习方法**、**终端误差中位数**、t+max 口径，t+4 时只剩 6 个；5 个真实观测集上不占优 |
| 书面证词：拟自 Vera Rubin 起对区域云全使用寿命内保留所有权 | L1 | ✅ | `d-d6-hindustan.txt`、`d-d6-house-chair.txt` | 证词原文 `we plan to` + `retain ownership of them for their entire useful life`、`regional cloud providers only under this framework`；证词全文由媒体逐字刊出，委员会只发声明，未载商业安排。属外国政府与政治风控项，已标给 Develata |

## 视觉复核

复核方 `codex`（GPT 家族，主执行方 DeepSeek 家族，异家族），按 `review --visual` 的提示词逐张看图，不带本期上下文。报告在 `$TMPDIR/barking-review/1210/visual-report.md`。结论：`00–11` 连续、三组均按事件卡 → 吠点卡 → 批注图排列、速览 7 条前三条与省流同序、未见渲染漏行或溢出、未见禁用平台名混入自制文字。

### BLOCKER（6 条，全部已改）

1. **60 天说法缺媒体归属、日期被读成发言日**（`01-tldr.png`、`03-event-1.png`）——已改为「《财富》12月10日报道：微软总裁 Brad Smith 称…」，卡片同步；`c-fortune.txt` 的采访日期原文未给，12月10日是发文日，正文不再用「（美东）」暗示发言时刻。
2. **myQ 漏限定**（`02-roundup.png` 第 5 条）——已改为「新条款2027年1月6日生效：美加个人住宅用户可主动同意视频训练 AI」，不再写成默认设置切换。
3. **月份套错**（`04-bark-1.png` ②）——「都在10–11月」把冰箱事件的月份套到微软与空管中断上；已改为「欧洲冰箱被远程切化霜在10–11月，微软与空管中断原文只写近期」。
4. **高亮多涂一个词**（`05-ms-neuralese.png` 第 1 行从 `harm.` 起涂）——`rects` 第 1 行左缘由 23 改为 84（`One` 的词框起点，见 `sources/text-layer/ms-neuralese-raw.tsv` 第 6 行），重渲后高亮与译注句逐字对应。
5. **校正后结果漏了成本 37 组**（`10-bark-3.png` ①）——已改为「72组里成本差异显著51组、成功率2组，校正后37组和0组」。
6. **译注漏「统计显著」**（`11-harnesstax-holm.png`）——已改为「相比之下，72 组中只有 2 组的成功率差异达到统计显著，Holm 校正后为 0 组」。

### SHOULD_FIX（9 条，7 条已改，2 条记录不改）

- 已改：封面主标题改受事语序（见 `images/README.md` 封面节，正文标题未动，理由同节说明）；Zyphra 条目写明「自测单卡 B200」；英伟达补「全使用寿命内」；`03-event-1.png` 的「同一篇博客」改为「微软12月8日的博客」；`07-bark-2.png` ① 去掉直接引语改为「有报道称评级从极低上调到低」；两张批注页脚补齐来源域名与「截图」字样；短题「错对齐没上调」改为「错对齐评级仍低」。
- 不改：**伯克利成本句补「在成功率相近的36组中」**——正文已用到 999/1000 字，无余量；吠点②逐字限定了 36 组，事件卡紧接的「共72组比较」是事实段口径，两处合起来不会读成全体 72 组。
- 不改：**Anthropic 事实段整句重构、`06-event-2.png` 补「若权重防护改进不达预期」**——同样受 1000 字上限约束；已补「灾难性」「自评比8月高」「下一代」三项限定，「不达标还会再延」保留了条件句但不展开指代对象。

### NICE_TO_HAVE（不采纳，记录理由）

`2027年1月` 与 `Model-7` 被拆行、圈号与开引号贴得紧、`05` 英文区偏小、`08`/`11` 底图上缘带上一段残行——属模板换行与底图取景问题，本期不改版式；`05` 若要更大的英文，需重取更窄视口再重做文字层与 `rects`，留到下次同页复用。
