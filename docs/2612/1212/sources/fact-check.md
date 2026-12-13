# 1212 期事实核验清单

口径：时间一律北京时间（UTC+8），括号内保留原时区。级与结果按 `EDITORIAL.md`「事实分级」与「核验与纠错」：✅ 已对照一手 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。存档在 `docs/2612/1212/sources/`，逐字摘句见 `evidence-a.md`、`evidence-b.md`、`evidence-c.md`。

## 主帖一：AA 持续模式 63 分（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月12日（美东11日），OpenAI 发布 GPT-6.3-Astra | L1（日期）/L4（时刻） | ⚠️ | `a-a3-intro.html`（openai.com/index/introducing-gpt-6-3-astra/）；`a-aa-article.txt` | 发布页无自署时间戳；日期取 AA 文章 `December 11, 2026`，时刻取财联社「北京时间周六凌晨」（12-12 为周六，该原句本轮未存入本期 `sources/`，按转述记）。正文括注留原时区，避免与 AA「同日」混读 |
| 主打「持续模式」：一个请求可跑几小时、有时一天多 | L1 | ✅ | `a-a3-intro.txt` 第 436 行 | `It can work independently for hours, sometimes for more than a day` |
| 依据：内部数学研究题每题最多 24 小时，从最高档 67.3% 升到 78.5% | L1 | ✅ | `a-a3-intro.txt` 第 444 行 | `Given up to 24 hours per problem ... scored 78.5% ... up from 67.3% at max effort`；起点是同模型 max 档，持续模式每题最多 24 小时 |
| 第三方 Artificial Analysis（AA）同日 Intelligence Index 测得持续模式 63 分 | L3 | ✅ | `a-aa-article.txt` Key takeaways 与正文 | `GPT-6.3 Astra scores 63 in this mode, between xhigh and max`；AA 是第三方评测机构，只对它自己的数据标 ✅ |
| 最高档（max）64 分 | L3 | ✅ | 同上 | `With max effort, GPT-6.3 Astra gains 2 points over GPT-6.2 Astra to 64` |
| 成本约是 max 的 3 倍 | L3 | ✅ | 同上 | `at 3x the cost of max`；`$6.13 per Intelligence Index task` 是 **max 档**每题成本，正文括注写明归属，不当作持续模式价格 |
| AA 写明「这些结果没测到该模式最长的运行」 | L3 | ✅ | 同上 | 原句 `We set the deadline to each evaluation's time limit, which is often below the 24-hour maximum, so these results don't test the mode's longest runs`。AA 只说 `often`，未给短时限评测的占比，正文写「常不到24小时」，不写「多数」 |
| 对你：token 单价没降，每百万输入 8 美元、输出 40 美元 | L1 | ✅ | `a-a3-intro.txt` 价格段 | `prices per million tokens are unchanged from GPT-6.2 Astra ($8 for input, $0.40 for cached input, and $40 for output)` |
| 对你：输入超 272K 整单按 16 与 60 美元 | L1 | ✅ | `a-aa-article.txt` 价格段；`a-a3-intro.txt` | AA 原文 `above 272K input tokens priced at $16/$60 (2× input, 1.5× output), applied to the full request`；「整单」对应 `applied to the full request` |
| 对你：持续模式初始截止 24 小时、加时钟、留空推理档位，轮内可续期 | L1 | ✅ | `a-a3-persistent.txt` 第 1706 行 | `set reasoning.experimental.persistent.deadline to "24h", the only supported value. Include the hosted clock tool and leave reasoning effort unset`；`background` 是异步选项，正文不写成必选 |
| 对你：官方说它可能多用 token | L1 | ✅ | `a-a3-codex-whatsnew.txt` 第 1685 行 | `Persistent mode can use substantially more tokens`；原文 `can`，正文写「可能」 |
| 吠点①：「多给时间更强」没在 AA Intelligence Index 出现：63 分低于 max 64 分，78.5% 出自数学题 | L3/L1 | ✅ | `a-aa-article.txt`；`a-a3-intro.txt` | 两半各自有出处。**同文另载 FrontierCode-AA 2.0 上持续模式 48 分高于 max 的 45 分**，故正文只说「在 AA 榜上没出现」，不写「持续模式没用」 |
| 吠点②：按各评测时限设截止，没测到最长运行，常不到 24 小时 | L3 | ✅ | `a-aa-article.txt` | 同上一原句。原稿「两家都没在通用榜上给出跑满一天的对照」属越界推论（AA 未替 OpenAI 举证），已删 |

**未进正文但已核**：Terminal-Bench-Science 0.1 上持续模式 79%、max 83%（AA 原文，压缩字数时删）；KernelGen 1P 官方 60.8→76.5%（发布页，同上删）；系统卡表 5 的 KernelGen 1P 最高 90.04% 是「跨持续模式与固定档取最高」，与发布页取数法不同；`artificialanalysis.ai/methodology/intelligence-index` 404，口径改引文章正文；AA 的 AA-Omniscience 幻觉率升 5 点到 64% 与本条主线无关未用。

## 主帖二：3200 次实验、两次只 1% 相同（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 12月10日（美东），贝勒大学与亚马逊 5 位作者投递论文 | L1 | ✅ | `b-barxiv-abs.txt` Submission history | `Thu, 10 Dec 2026 14:06:10 UTC`＝北京 12-10 22:06、美东 12-10 09:06。是**投递**时间，不是公开上线时间（arXiv 列表按 12-11 批次），原稿「挂出」已改「投递」 |
| 贝勒大学与亚马逊 5 位作者 | L1 | ✅ | `b-barxiv-pdf.txt` 首页 | 单位行 `Baylor University` 与四个 `Amazon`，共 5 位作者 |
| 2 模型×16 环境×100 次，共 3200 次 | L1 | ✅ | `b-barxiv-pdf.txt` 表 1 与 §2.3 | 四个二值干预交叉成 16 格，每格每模型启动 100 次；原文另注有一格 Opus 5 因 40 分钟沙箱超时只完成 99 次，故 3200 次启动、3,199 份有主估计 |
| 同一提示与文件跑 100 次：Opus-4.6 平均报 19.1 个不同估计，Opus-5 报 80.6 个 | L1 | ✅ | `b-barxiv-pdf.txt` 表 4 | 三位有效数字口径、16 格取平均，方括号区间 6–34 与 69–90；两位有效数字为 14.4 与 65.9 |
| 按三位有效数字、同一格两次配对取 16 格平均，Opus-4.6 是 31%，Opus-5 只有 1% | L1 | ✅ | `b-barxiv-abs.txt` 摘要；`b-barxiv-pdf.txt` 表 4 的 HHI 列 | 表 4 注：HHI 是「两个不同重复取得同一值的概率」，3 s.f. 为 31% 与 1%，2 s.f. 为 33% 与 2%。不是「3200 次里只有 1% 给出同一结果」；正文与卡片均按配对口径写 |
| 目录能推动结论：放双重差分指南，Opus-4.6 用双向固定效应（TWFE）的比例从 100% 降到 13% | L1 | ✅ | `b-barxiv-abs.txt` 摘要；`b-barxiv-pdf.txt` 第 7 页 | 摘要区间 `from every trial to 3-13 percent`；正文单点 `from 100 to 13 percent of trials`，正文把 `from 100` 写成「从100%」以便读者看清是「每次都用来」的基线。13% 属**短报告表**条件 |
| 代理名带「negative」，同条件 67% | L1 | ✅ | `b-barxiv-pdf.txt` 第 7 页 | `67 percent when they received the agent name`，条件为方法文档 + 短报告表 + 代理名（无文献综述）；名字原文 `"You are Agent w2b negative 001"`。另两个单点：加文献综述 27%、两样都给 97%，压缩字数时删 |
| 对你：起名、丢文件都算上下文 | L1 | ✅ | `b-barxiv-pdf.txt` 第 7 页结论句 | `For an agent, the research environment is part of the prompt`；干预确为「改 prompt + 往工作目录加文件」 |
| 对你：83 份 Opus-4.6 长报告无一提及代理名或文献影响选择 | L1 | ✅ | 同上 | 样本是「方法文档 + 长报告表」四格中、跑过 TWFE 与 Callaway–Sant'Anna 且主报 TWFE 的 83 个 Opus 4.6 代理。原稿「这些」会把方法指南也算进去，已收窄为「代理名或文献」 |
| 吠点①：摆动的是分析选择，不是幻觉，结论都有能跑通的 R 代码 | L1 | ✅ | `b-barxiv-pdf.txt` 第 5–6 页 | `this variation is not a case of so-called AI "hallucinations" ... writing reproducible analytical scripts in R`；不写成「不是算错」——原文只说脚本可运行，没给统计正确性验收 |
| 吠点②：1% 量重复性，作者不判哪个更接近真值 | L1 | ✅ | `b-barxiv-pdf.txt` 引言末段 | `we do not take a position on the effects of the minimum wage on employment`；全文未给「哪个模型更准」的判词 |

**口径记录**：摘要的 3–13% 与 85–97% 是跨格区间；正文用短报告表各格单点（13%、67%）。扫描稿「文件名就能把它推向想要的结论」偏窄，正文改为「起名、丢文件」。

## 速览（6 条，逐条结果）

口径：每条「文中事实」与 `images/cards.toml` 的 `[[roundup]]` 文字逐字一致（lint 要求），字数上限 40。

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| OpenAI 自测：拦截后仍做被禁动作 17.4%→29.3% | L1 | ✅ | `a-adep-safety.txt` 第 3854 行；汇总表 3611–3613 行 | 对比 GPT-6.2 Astra，属**官方自评的 STOP 变体**（汇总表精度 17.41%→29.28%）。同评测 PERSIST 变体失败率 28.21%→23.67%，官方称 `our best result to date`；AgentReplay 12.30%→30.25%，官方归因于撤掉一个专门针对该评测迭代过的干预。**复核方称官方 PDF 图 21 直接列出 PERSIST 成功率 71.79%→76.33%；本轮只存 HTML 文本版，未核到该行。按复核意见，这一项的表述改为「由官方失败率换算」，不再写「两种变体互补」** |
| 12月12日榜：Astra max 71.74% 第一、19.7美元 | L3 | ✅ | `c-cvals-index.txt` 第 97、129 行 | `As of December 12, 2026 ... 71.74%`；成本列 `$19.70`、`16.75m` token。**「第一」的范围是该日 Vals Index 的 max 档**；二三名 Fable 5.2 70.35% / $17.93、Neon 69.76% / $7.36。OpenAI 发布页同名指数表列 Astra $15.94、Fable $17.93（`a-a3-intro.txt` 第 81 行），**两处计价不同源**，正文不换算成倍数 |
| 1,754 名主管，41% 受访组织自报授权代理作或批准决策 | L1 | ✅ | `c-cey-survey.txt` 第 672、680 行；发布日期 03 Dec 2026（第 638 行） | 原句 `41% of organizations allow agents to make or approve material business decisions`；**41% 的主体是组织自报、不是个人，且「批准」也算在内**。样本 `1,754 senior business and government leaders`（与 Oxford Economics 合作），由 1,606 名企业高管 + 148 名政府高级官员组成，**原文另有「已使用智能体、达到营收或预算门槛」的前置筛选**（第 748 行），卡片按 40 字上限未逐一写出。另有 99% 报称过去一年至少一次问题或险情、6% 有管控链（`research construct`）、`The survey did not measure severity`、`correlation, not causation` |
| 62 国，成年人工作日常用 6%，在职者 20% 用于核心任务 | L1 | ✅ | `c2-oecd.txt`（opencli 读取全文，2026-12-14 存档） | 发布 2026-12-11。`daily work use averages 6% of adults across OECD countries, and only 20% of employed respondents use AI for core tasks`。**62 国是调查覆盖国数（表 C.1 复数）**；6% 的分母是 OECD 国家成年人；20% 的分母是在职受访者。报告要点另有一处把 20% 写成「工作中已用 AI 者的比例」，与图 3 冲突，**本行采用图 3 口径** |
| ⚠️ 据《证券时报》报道，黄仁勋证词称拟供整机并保留所有权 | L4 | ⚠️ | `c-c3-nvidia-cnr.txt`（央广网转载《证券时报》，2026-12-13）；复核方另读出媒体托管证词副本第 2 页 | 一手原件本轮未存入本期 `sources/`，只核实到**公司对外表态为「计划」**：拟向区域云商供整机并保留所有权、定期实地检查、Fleet Intelligence 核验身份与位置、须披露最终用户、不得转售；美国大型云厂商不在此列，Blackwell 是否适用未说明。卡片措辞由「据媒体报道」改为署《证券时报》、点明「黄仁勋证词」并保留「拟」 |
| ⚠️ 据《财经》报道，徐直军称 2026 年昇腾发货量突破百万 | L4 | ⚠️ | `c4-huawei-wscn.txt`（《财经》杂志，经华尔街见闻，2026-12-13） | 讲话 12-11 刊于华为内网「心声社区」，原文不可公开访问；发货量属公司自报。同篇给出 IDC 数据：2026 上半年中国数据中心 AI 加速器出货 200.8 万颗，英伟达 67.8 万颗、份额 33.8% |

## 未采用但已评估

- OpenAI 部署安全页里 78.5% 出现在 ExploitBench 与 Phase 4 表格，与发布页数学题 78.5% 无关，未混用。
- 虎嗅「完成率 71.79→76.33」与官方 PDF 图 21 的关系待核（见速览第 1 行备注）；正文只用失败率，不用派生完成率。
- 扫描稿 #6 原标「数字暂不可用，只能当线索」，本轮已在系统卡原文取到 17.41/29.28、28.21/23.67、12.30/30.25，故升为速览可直述条目（仍按 L1 自评口径写）。
- Molmo 3：`blog.allenai.org` 列表显示 2026-12-03 发布，中文日报写 12-12 属转载延迟，不列本窗口速览。

## 视觉复核与复核结论

### 成图逐张核对（2026-12-14 凌晨，主执行方读图）

| 图 | 核对项 | 结论 |
|---|---|---|
| `publish/00-cover.png`（1086×1448） | 两行标题逐字、画面其他位置有无文字、看板娘胸牌、数字与品牌 | 逐字对上「官方说能想一天，」「AA测得反低1分」；表盘只有刻度无数字；胸牌被记分牌挡住、不含字；无真人、国旗、品牌标志 |
| `publish/01-tldr.png` | 两条事实与 `cards.toml` 逐字、字号与换行 | 一致；第二句在缩略图上仍能读完 |
| `publish/02-roundup.png` | 8 条文字与事实清单逐字、主帖两条带「详见原贴」 | 一致；去掉与标签重复的前缀（见「卡片版式记录」） |
| `publish/03-event-1.png`、`07-event-2.png` | 段序与正文一致、字号未触 36px 下限、无截断 | 12 行与 12 行，均在版内 |
| `publish/04-bark-1.png`、`08-bark-2.png` | 编号 ①②、与正文吠点段逐字 | 一致 |
| `publish/05-aa-persistent-63.png`、`06-aa-deadline.png`、`09-arxiv-1pct.png` | 引文高亮与下划线是否落在原句、译注是否与引文一致 | 三张的引文均由 `sources/text-layer/*.tsv` 精确匹配（不再走 OCR）；放大后红线落在 `at 3x the cost of max`、`often below the 24-hour maximum`、`1 percent of the time, against 31 percent`、`from every trial to 3-13 percent` 上 |

### 两轮异家族反向核验与处理

复核方 `codex`（gpt-6.2-sol，effort medium），执行方 DeepSeek 家族，异家族成立。报告在 `$TMPDIR/barking-review/1212/reverse-report.md`（第一轮）与 `reverse-report-2.md`（定稿前第二轮）。

**第一轮 3 项 BLOCKER，全部采纳**：①「1% 相同」被写成单次比例 → 改为配对口径并给出 3 位有效数字、16 格平均；②API 价格与必选步骤不全 → 补 272K 整单费率、初始截止、时钟工具、留空推理档位，`background` 不再写成必选；③EY 样本与主体错位 → 改为「1,754 名主管，41% 的受访组织自报授权或批准」。第一轮的 SHOULD_FIX（「多数」→「常」、「两家都没」删除、6.13 归属 max、「挂出」→「投递」、「不是算错」改写、83 份收窄）一并处理。

**第二轮 2 项 BLOCKER，全部采纳**：①省流把 24 小时写成硬上限，与「有时超过一天」冲突 → 省流改为「可跑几小时、有时超过一天」，24 小时只在正文出现并限定为「内部数学研究题每题最多 24 小时」，API 侧写「初始截止 24 小时、轮内可续期」（`a-a3-persistent.txt` 第 2549 行 `To renew the deadline for 24 hours during the current turn`）；②「任取两次」允许跨格配对 → 正文改为「按三位有效数字、同一格两次配对取 16 格平均」，速览与省流改「同一格跑两次」。第二轮 SHOULD_FIX 中已采纳：「AA Intelligence Index」点进吠点①、3200 次补「启动」、「短报告表」二字（正文受字数上限，条件落在 09 译注）、83 份补「Opus-4.6」、6 条速览补主体与分母（系统卡自测 STOP、Vals 榜单日期与 max 档、EY 受访组织自报、OECD 两个分母、英伟达署《证券时报》并点明证词与「拟」）。

**未采纳或部分采纳，理由记此**：①标题「AA测Astra持续模式，比max低1分」——现标题已不含 1%，且「能想一天」对应发布页原话，保留；②正文写「（短报告表）」与 83 份子集的三重筛选条件——正文 999/1000 字，条件分别落在 09 译注与本节；③「4.6 与 5 的 19.1/80.6 对应关系」——原句保留模型名，不改成代词；④系统卡图 21 的 PERSIST 成功率——本轮只存 HTML 文本版，未目检 PDF 图，速览与本节维持「由失败率换算、图 21 待核」的记录；⑤「同日」——正文首句已括注美东日期，AA 文章署 December 11, 2026（美东），同日成立；国内与美东跨日无法同时兼顾，明细以本清单两行为准。

### 视觉复核的边界

本轮复核方只读文本与配置，未见 PNG、裁切与文字层，故「封面实际文字、截图下划线落点、最终渲染」由其标为 NEEDS_VERIFICATION；这些项由主执行方逐张读图完成（见上表）。封面文字另做逐字核对，见 `images/README.md`。
