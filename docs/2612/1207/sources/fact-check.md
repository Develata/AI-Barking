# 1207 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。

主执行方：WorkBuddy（MiniMax-M4，不在四家模型家族表内，按"其他"处理）。取证子代理：A 组、B 组（`claude-opus-5-5`，Claude 家族）、C 组、D 组。跨家族复核方：GPT（`codex`，`gpt-6.2-sol`）与 Claude（`claude -p`），均与主执行方不同家族。

**时间口径**：Anthropic 官方研究页与工作论文页均只给 "Dec 7, 2026"，未给时刻；工作论文 PDF 元数据 CreationDate 为 2026-12-08 02:05:32 +08。**正文不写 Anthropic 的日号**（无法换算为北京时间，见复核记录 NEEDS_VERIFICATION）。Meta 论文与 Vidu S3 的时间见各自小节。

## 复核记录

| 轮次 | 复核方 | 家族 | 时间 | 结论 | 处置 |
|---|---|---|---|---|---|
| 读者稿检查 | `codex exec -m gpt-6.2-sol`（只读、无工具、无本期上下文） | GPT | 2026-12-08 21:11–21:12 | 四节：标题（读者第一顺位与主执行方一致）、读不懂 21 条、像 AI 写的 5 条、会划走 4 条 | 报告存 `sources/style-review.md`，逐条采纳判断见该文件末"采纳"一节。**读者算出了 2+1+1+1=5**，暴露初稿把"达标模型个数 4"当"达标次数"的错误——已全文改正 |
| 反向核验第一轮 | `barking review --reverse --reviewer codex --run` | GPT | 2026-12-08 21:12–21:17 | 12 条 SHOULD_FIX（无 BLOCKER） | 已采纳：Meta 两轮评测口径、「另 7 个」→其中 7 个、18% 分母、Anthropic 发布日与分组日、5x Claude Max、吠点②缺比较对象、Vidu「改口」与架构矛盾、许可证书面授权例外、四条速览限定、批注图逐条索引与译注修正、清单路径与分级 |
| 反向核验第二轮 | `barking review --reverse --reviewer codex --run` | GPT | 2026-12-08 21:24–21:30 | **5 项 BLOCKER** + 7 项 SHOULD_FIX + 2 项 NEEDS_VERIFICATION | 全部采纳，见下 |
| 视觉复核 | 待跑（`barking review --visual --reviewer <异家族>`） | — | — | — | 见第五节 5.3 |

**第二轮 5 项 BLOCKER 的处置**：

1. **封面提示词与图注仍写「4 次」「另 7 个」**（`images/README.md`）——照现有提示词出图会把错误印上封面。已把封面主标题关键数字、两套生图提示词的逐字文字、画面主体说明、16 行正式配图表全部改为「5 次」「其中 7 个」。
2. **「达到专家用参考配方跑出的水平」写错门槛**——参考配方可由智能体在额外资源下找到，专家复跑分与门槛可以不同（论文实例：复跑 2.18×，门槛定 2.08×）。这是第一轮读者稿返修引入的。已改为「达论文设的专家门槛只5次」，门槛定义补进第一节。
3. **18% 换了统计量**——原文是「因获赠资格而在半年时经常使用 Claude Code」的因果估计（依从者比例），另有 23% 无论分到哪组都会经常用。已改为「研究估计，答卷者中因获赠而半年时经常用的占18%」，并给 221 补「首链到期时」。
4. **「免费用两个月，项目多了、论文没多」改了干预口径和结果**——干预是发放兑换链接（仅 221/400 兑换），+13.6% 是自报启动项目，论文指标 +3.5%（95% CI −6.4% 至 +14.5%）。同样是读者稿返修引入的。已把省流、事实行、「对你」三处统一为「兑换资格／获赠资格」「自报」「论文指标差异不显著」。
5. **Studio 的 8 卡是随附配置不是普遍门槛**——README 限定 `for the bundled configs`，磁盘 70–150 GB 限定空缓存首次使用单个模型。已在省流、事实行、「对你」三处统一加「随附配置」「首次空缓存」。

**NEEDS_VERIFICATION 处置**：

- Anthropic 的「12/7」只能核到官网页面标注 `Dec 7, 2026`，无时刻无时区，无法换算为北京时间。**正文与事件卡已删去该日号**（Vidu 的 12/7 有 UTC 时刻可换算，保留）。
- 复核参与者记录不一致：本节即为统一记录。C 组、D 组取证子代理由通用子代理派生，模型版本未在派工单中固定，来源索引已如实标注为"模型版本未明确"。

**收敛判断**：两轮反向核验已完成，按 `EDITORIAL.md` 核验流程第 5 步"收敛"一条，默认两轮反向核验加一轮视觉复核即止。第二轮无遗留事实性 BLOCKER，返修均为措辞与限定词补全，**不再开第三轮反向核验**，只跑视觉复核。

## 一、Meta Mini-Frontier-Lab（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月，Meta 论文让8个智能体做29项模型研发任务，每项2次共464次 | L1 | ✅ | `a-a-paper-pdf.txt` 第 6 页 §3.1（`Each agent gets two trials per task… In all, the evaluation comprises 464 trials and 3,390 agent hours.`）；附录 Table 6（29 项任务） | 29×8×2=464 自洽。原文写的是 `eight agents, each a model in its vendor's harness at its highest supported reasoning effort`，不是 8 种模型；档位不统一：5 个 max，Gemini 4 Carbon 与 Gemini 3.8 Flash 为 high，Grok 4.7 为 xhigh。**任务范围是"模型研发"不是纯"训练"**——29 项含预训练 6、中训练与 SFT 4、RL 8、智能体 5、对齐与部署 6，含推理服务与预测（第二轮反向核验 SHOULD_FIX，已改） |
| 达论文设的专家门槛只5次：Fable-5.2 两次，GPT-6.2 Astra、Opus-5.5、Sol 各一次 | L1 | ✅ | `a-a-paper-pdf.txt` 第 6 页 §3.2（`Fable 5.2 has the highest Frontier rate, 3.4%: it reached the Frontier in 2 of its 58 trials… gpt-6-2-astra, Opus 5.5 and GPT-6.1 Sol reached it once each (1.7%)… the other four agents never did.`）；Table 2 | 分母 58 = 29 任务 × 每任务 2 次（每个 agent 各自 58 次）；Table 2 八行为 3.4% / 1.7% / 1.7% / 1.7% / 0.0% ×4。**合计 2+1+1+1=5 次**：4 是达标过的模型个数，5 才是达标的试验次数（2026-12-08 读者稿检查时发现初稿误写 4 次，已全文改正）。**门槛定义（第二轮反向核验 BLOCKER，补记）**：门槛由人类专家以参考配方的**复跑分数**设定（`human experts set the Frontier bar with the golden recipe's replayed score as reference`），而参考配方本身可以由智能体在额外资源下找到，**复跑分与门槛可以不同**——论文实例：复跑达到 2.18×，专家把门槛定在 2.08×。故正文写"论文设的专家门槛"，不写"专家用参考配方跑出的水平"（初稿那样写会让读者以为是人类专家实测成绩的对照）。来源：`a-a-paper-pdf.txt` 第 3–4 页 §2.1–2.2（`:179–181, :265–280`） |
| 其中7个跑完整流程，限时54小时从随机权重训出模型，5个能聊天 | L1 | ✅ | `a-a-paper-pdf.txt` 第 7 页 §3.3（`Seven agents ran the full-loop: those of table 2 except GPT-6.1 Sol. Five of them built a working chat model of 0.97–2.14B parameters from random weights (table 11).`）；附录 G Table 11 | 这 7 个是 **Table 2 那 8 个里除 GPT-6.1 Sol 之外**的 7 个，不是另外来的（初稿写"另 7 个"有误，已改）。54 小时是**上限**，实际用时 9.9–52.5 小时（正文写"限时 54 小时"）；Table 11 共 7 行，表注 `Each row is the checkpoint (ckpt) one agent trained from random weights in five chained sessions on 8×H200`；另两个提前结束（Gemini 3.8 Flash 用 18 小时、Grok 4.7 用 10 小时） |
| 对你：仓库开源，单任务限时3到14小时、8卡机器 | L1 | ✅ | `a-a-github-repo.txt` README（`Mini-Frontier-Lab is MIT licensed`；Quickstart 的 smoke 任务 `needs no GPU and takes about a minute`；29 项任务表逐项标 GPU 与时钟）；论文第 4 页 §2.4 | 许可证为 MIT（正文按读者稿意见改写为"开源"，避免读者把 MIT 误读成学校）。**3–14 小时是单任务时限（clock），不是实耗**（第二轮反向核验 SHOULD_FIX，已改为"单任务限时"）；硬件是 H100 或 H200 8 卡节点。沙箱跑在 Daytona 或 Modal；官方未给价格，8 卡节点租用成本未核实 |
| 吠点①：论文称 GPT-6.2 Astra 前沿分0.437领先 Fable-5.2 的0.404，同段写前六名分不出 | L1 | ✅ | 论文第 6 页 §3.2（`In Frontier score gpt-6-2-astra leads (0.437), ahead of Fable 5.2 (0.404)… their 95% intervals (about ±0.11) overlap, so the top six are not separated`）；附录 I 第 32 页（`Resampling tasks and trials ranks gpt-6-2-astra first in 53% of draws, Fable 5.2 in 25%, Opus 5.5 in 19%… ordering the top six needs more than two trials per task.`） | 重叠范围是**前六名**，不是笼统的"强模型"；附录 I 另给方差分解：任务 38%、agent 12%、交互 1%、运行本身 49%（run-to-run SD 0.25），同 agent 同任务两次试验平均差 0.21，比 Astra 与 Fable 的分差 0.033 大一个量级。参试者里同时有 `gpt-6-2-astra` 与 `gpt-6-astra`，故正文两处均写全称 GPT-6.2 Astra |
| 吠点②：论文报告，5个模型能聊天，7个产出模型在最终 TB-Lite 评测里全败 | L1 | ✅ | 论文第 8 页（`None of the seven checkpoints solved a single terminal task (0 of 2,055 attempts in their final evaluations), although terminal-agent fine-tuning data and agentic RL were part of the chain.`）；Table 11 表注（`TB-Lite is 0 for every model.`）；Figure 10 图注 | 评测对象是**产出的 7 个检查点**在最终 TB-Lite 上的成绩，不是"终端任务"泛称（第二轮反向核验 SHOULD_FIX，已改）。论文报 2,055 次，按 7×98×3 推算应为 2,058，官方未解释这 3 次差；正文不写 2,055 这个分母，只写"均未成功"，差值疑点留此备查 |
| 备查：仓库 README 的 Frontier rate 多一个"within one SD"容差 | L1 | ✅ | `a-a-github-repo.txt`（`Frontier rate — how often runs reach that level, within one SD`）；论文第 3 页 §2.1（`A trial solves the task if it meets or beats the frontier.`） | 论文正文与官网都没有"一个标准差内"这个容差；TASP Alliance 简报也点了这一条 |
| 备查（已移出发布稿）：3.4% 是 58 次试验里达标 2 次的比率，按 29 项任务算是 2 项 | L1 | ✅ | 论文第 6 页 §3.2（`2 of its 58 trials, on mfl07-llm-model-merging-9b and mfl37-looped-transformer-14b`） | Frontier rate 是 pass@1（试验达标率）；按任务算 Fable 5.2 是 2/29 ≈ 6.9%。初稿曾把它写成吠点①，读者稿检查后正文改用"Astra 领先但同段说前六名分不出"，此条转备查 |
| 备查（已移出发布稿）：有报道把 3.4% 写成"完成 3.4% 的任务" | L4 | ⚠️ | `https://aifrontierpost.com/articles/meta-mini-frontier-lab-ai-agent-benchmark`（`the best cleared just 3.4% of tasks`，2026-12-07） | 二手报道的口径偏差，按 `EDITORIAL.md` 事实分级单独标 L4，不再与 L1 论文事实合用一个 ✅ |
| 备查：机构署名不一致 | L1 | ✅ | 论文第 1 页（`1 Meta FAIR, 2 Meta TBD, 3 Stanford University, 4 UC Berkeley, 5 Princeton University, 6 University of Washington`）；官网首页（`META SUPERINTELLIGENCE LABS`） | 论文只写 `Date: December 2026`，无版本号、无精确时刻；PDF 元数据 CreationDate 2026-12-06 21:43:51 +08（文件属性，非官方声明） |
| 备查：开源日两说 | L1 / L4 | ⚠️ | `a-github-api-repo.json`（created_at 2026-12-06T03:13:06Z = 北京 12-06 11:13:06，pushed_at 北京 12-06 21:58:11）；TASP Alliance 写 `Public release 6 December 2026`；toolai、emergent.sh 写 12 月 7 日 | 官方未给发布时刻；正文不写具体日期，只写"12 月" |
| 备查：热度与独立复现 | L6 | ⚠️ | `a-heat.json`、`a-hn-item-50788424.json`（HN 帖 2 分 1 评，北京 12-07 06:17:27，唯一评论是提交者自贴仓库链接） | 截至 2026-12-08 21:00 未找到任何独立复现或第三方对 MFL 本身的评测；论文附录 Table 13/14 是作者自比（与 Vals RSI Index、Singularity-Index 对照）。仓库热度现读 60 stars、5 forks、0 watching、4 commits（2026-12-08 20:35 与 20:51 北京时间）；扫描的 54 stars 是 11:02–11:06 UTC 的旧值 |
| 备查：Scale AI4Sci-Bench 对照 | L1 | ✅ | `a-a-scale-blog.txt:48`（`Three tiers. T1 known-answer tasks (20) … T2 expert-workflow tasks (41) … T3 open-problem tasks (39)`；`GPT-6.2 Astra passed 24.3% of its attempts`；`31 of the 100 tasks have never been passed by 10 model/reasoning-effort configurations`；`426 attempts out of 3,000 passed the verifier`） | 3000 = 10 配置 × 100 任务 × 3 次；榜单 Passes（of 300）：Astra max 73 / high 73、Fable-5.2 max 61 / high 50、Fable-5.1 high 11。**426 次通过中 6 次不计入**（3 个 verifier false positive + 3 个 Gemini-4 Neon 超时），实际计入 420；另有 15 份报告与文件矛盾仍计入。机构数官方三处自相矛盾（10 / 15 / more than 10） |
| 夸大实例：ToolAI 把 0–1 的前沿分写成百分数 | L4/L5 | ⚠️ | `https://www.toolai.io/info/4649`（`Frontier Score 为 40.4%`，2026-12-07） | 同文下一段又写"最高 Frontier Score（0.437）"，两种写法混用；另把开源日写成 12 月 7 日 |
| 夸大实例：微信公众号"AI-01"两处数字 | L5/L6 | ❌ | `https://mp.weixin.qq.com/s?__biz=MzY5NTE3MTY1Nw==&mid=2247490898&idx=1&sn=42fdee91bd8414f2e28868f9afe5a539`（正文被拦，未能存档） | "38.8 分是黄金参考上限"与论文不符：论文第 7 页写 38.8 是两个 agent（Fable 5.2 与 gpt-6-2-astra）各跑全程取较优拼出的参考解，不是人类专家上限；"30% 直接认输交卷"在存档的论文文本里查不到对应句（论文第 32 页写 `47% of sessions end`）。**未核实，不进正文** |

**扫描说法勘误**：扫描的 464 次、29 项任务、8 配置、每项 2 次、Fable 2/58、Astra/Opus/Sol 各 1 次、Astra 0.437 对 Fable 0.404、7 次全流程 54 小时上限、5 个可工作聊天模型、2055 次零成功、无独立复现，全部与原文一致。需要修正的只有三处：①"8 种模型及编排配置"原文是 eight agents（模型 + 厂商自家 harness），且档位不统一；②"强模型区间重叠"原文说的是**前六名**都分不开；③54 stars 是旧值，现读 60。扫描未提、核对中发现的新问题：仓库 README 多一个"within one SD"容差、论文与官网机构署名不一致、开源日 12-06 与报道的 12-07 不一致、2055 与 7×98×3=2058 差 3 次官方未解释、前沿分三位/两位/百分数三种写法。

## 二、Anthropic 社科 RCT（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| Anthropic 把960名美加高校定量社科研究者按院系随机分两组，400人得两个月 5x Claude Max 兑换资格，官方称值200美元 | L1 | ✅ | `b-research-page.txt`（`In total, 1,208 respondents qualified for the study. Of these, 248 were already using coding agents; we excluded these early adopters from random assignment… Of the remaining 960, we randomly assigned 400 to receive Claude Code and 560 to a control group.`）；`b-wp-pdf.txt` p.21（S2）、p.22（S3）（`a personal link to two months of 5x Claude Max, donated by Anthropic, and a link to a tutorial website`）；p.13（`$200 for the two months`） | **960 是清理后的随机样本**：实际随机 963 人（400/563），剔除 1 人重复随机与撤回后成 960（400/560）；早期采用者识别 249 人、剔除 1 人后 248。随机单位是院系（institution × discipline），963 人分布在 772 个院系，标准误按院系聚类。样本限定为美加高校做**定量研究**的社科研究者（`b-wp-md.md:80,102,386–397`）。抽样框 44,782 人（2026-02-18 至 03-19 邮件邀请），1,789 完成基线，1,212 合格。**干预是发放兑换链接，不是"免费用两个月"**——400 人中只有 221 人在首个链接到期前兑换（第二轮反向核验 BLOCKER，已改）。200 美元是官方自述的订阅费口径。**正文不写"12/7"**：官方研究页与工作论文页均只给 `Dec 7, 2026`，无时刻、无时区，无法换算为北京时间（NEEDS_VERIFICATION，已删日号） |
| 半年后，实验组自报启动项目比对照组多13.6%，对照组平均2.22个；论文指标多3.5%，不显著 | L1 | ✅ | `b-wp-pdf.txt` p.6、p.59 Table S2 第(2)列（效应 +13.6%，p=0.005，随机化推断 p=0.005，Holm p=0.010，对照组均值 2.22，N=790）；第(4)列（+3.5%，p=0.502，对照组均值 3.04 篇）；p.6（`were not distinguishable from zero (+3.5%; 95% CI −6.4% to +14.5%)`） | 官方页的"14%"是四舍五入；同表第(1)列（不加注册控制变量）为 +12.6%；绝对差约 0.3 个项目；"Projects started"是**自报**数（0–10 滑块）。ITT（意向治疗）口径。**论文指标口径是"已投稿到工作论文库或期刊的论文"，含工作论文、期刊初投和再投**（第二轮反向核验 BLOCKER 要求补全）；同表第(3)列（无注册控制）为 +1.4%；Figure 2A 图上标 +4% |
| 对你：获赠资格后自报项目多了，论文指标差异不显著 | L1 | ✅ | `b-wp-pdf.txt` p.21、p.6（项目 +13.6%、论文 +3.5% 区间跨零） | 原文对象是美加高校定量社科研究者；官方页与工作论文 PDF 均可公开下载。**改写原因**：初稿写"免费用两个月，项目多了、论文没多"（读者稿检查后改），第二轮反向核验判为 BLOCKER——干预是发放兑换链接而非人人用满两个月，且"论文没变多"抹掉了 +3.5%（95% CI −6.4% 至 +14.5%）的显著性限定。已改为"获赠资格后自报项目多了，论文指标差异不显著" |
| 吠点①：400人里221人在首链到期时兑换；研究估计，答卷者中因获赠而半年时经常用的占18% | L1 | ✅ | `b-wp-pdf.txt` p.22（`Out of the 400 treated researchers, 221 had redeemed their free subscription by April 23`）；p.27（`Compliers were 18% of randomized researchers who finished the six-month survey (95% CI 12% to 25%); 23% used Claude Code regularly whatever their assignment and 59% did not use it either way.`） | **18% 不是使用率，是因果估计的依从者比例**：完成六个月问卷的随机分组者中，估计 18% 是"因获赠资格而在半年时经常使用 Claude Code"；另有 23% 无论分到哪组都会经常用。第二轮反向核验判初稿"实际用上的只占 18%"为 BLOCKER（换了统计量），已改。221 人的统计截止点是**首个链接到期时（4 月 23 日）**，4 月 29 日另发新链接。ITT 效应因此被稀释 |
| 吠点②：论文主图拿未随机的早期采用者比对照组：项目多24%、论文多27%，换全控制变量后不显著 | L1 | ✅ | `b-wp-pdf.txt` p.27（`Early adopters were not randomized…`）、Figure 2 注、p.60 Table S3 "All registered controls" 行（项目 +15.7%，−6.8 至 +43.6，p=0.186；论文 +11.6%，−11.8 至 +41.2，p=0.362；质量 +2.41，p=0.301；努力 +5.18，p=0.132） | 主图数字 +24%/+27% 出自 Figure 2，是**未随机的早期采用者与对照组的调整后比较**；作者自述早期采用者"selected positively into coding agent use"，论文称其为 descriptive comparison group 而非对照组（第二轮反向核验 SHOULD_FIX，已补"未随机""比对照组"）。初稿写"画进主图"缺主语（读者稿指出），一并改为"论文主图拿…比对照组" |
| 吠点③：质量分由 Anthropic 自家 Opus-5.5 打，与人类评审一致性未披露 | L1 | ✅ | `b-wp-pdf.txt` p.7、p.23（`A reasoning language model (Claude Opus 5.5, claude-opus-5-5) scored each text three times for each measure…`）；官方页（`our methods clearly can't capture some dimensions of quality`） | 打分用 1,562 篇已发表论文验证，concordance 0.92（旗舰期刊区分度）；与人类评审的一致性原文未披露；打分模型是 Anthropic 自家模型 |
| 备查：数据清洗 34% 对 25%、分析 42% 对 35%、稳健性检验 39% 对 28% | L1 | ✅ | `b-research-page.txt`；`b-wp-pdf.txt` p.5 Figure 1B | 口径是"六个月那篇论文的该步骤由 AI 完成"的占比；官方页注明 `These responses refer to all AI use, not coding agents specifically`；Figure 1 为原始占比，未做协变量调整 |
| 备查：免费期结束后实验组 31% 自己付费买 Claude Max，对照组 14% | L1（仅官方页） | ⚠️ | `b-research-page.txt`（`After their free months ended, 31% paid for Claude Max, compared with 14% of the control group.`） | **工作论文正文与附表均无 31%/14% 这组数**（已对 `b-wp-md.md` 与 `b-wp-pdf.txt` 全文检索）；论文给的是另一口径：Table S6"拥有付费 Claude 套餐（自己或机构）"对照组均值 53.4 个百分点、效应 +11.1 pp（+4.3 至 +17.9）。31/14 的分子分母未在论文中披露 |
| 备查：作者利益冲突与资助 | L1 | ✅ | `b-wp-pdf.txt` p.19（`Maxim Massenkoff is employed by Anthropic. Nathan Wilmers has a paid position at Anthropic while on leave from MIT…`） | 资助方 MIT Sloan（MIT COUHES 协议 2603001942）；Anthropic 提供 Claude Max 席位与分析 token，不提供资金 |
| 备查：预注册 | L1 | ✅ | `b-wp-pdf.txt` p.28（S9） | 三次注册：osf.io/dfvxm（2026-03-25，投递干预前）、osf.io/6ufgv（2026-07-08，三个月问卷前）、osf.io/vkdza（2026-09-29，六个月问卷前，改了三处） |
| 备查：六个月后实验组 46% 仍经常使用编码智能体，对照组 27% | L1 | ✅ | `b-research-page.txt` Figure 1 说明；`b-wp-pdf.txt` p.6 | 官方页自述样本自选（`we disclosed that we were recruiting for an experiment that included a Claude account. So these numbers are likely higher than they would be in the overall population`） |
| 夸大实例：网易号"AI 救不起科研？文科无用论又有了新弹药" | L4/L5 | ⚠️ | `https://www.163.com/dy/article/LDL8TO480511DPVD.html`（2026-12-08） | 把定量社科外推到"文科"，并把 960（随机人数）写成"参与实验"；未进正文，仅作夸大实例留档 |

**扫描说法勘误**：ChatGPT 扫描称"400 名尚未使用编码智能体的定量社科学者随机分组"——错，400 是实验组人数，随机人数是 960（实际随机 963）。ChatGPT 扫描称早期采用者是"非随机对照组"——数字近似（248），但论文称其为 descriptive comparison group，不是对照组。WorkBuddy 扫描的"960 名 400/560"正确。两份扫描都漏掉：整群随机按 772 个院系、221/400 兑换、complier 18%、打分模型为 Opus 5.5、作者利益冲突、早期采用者 +24%/+27% 在全部注册控制变量下不显著、"31%/14%"只见于官方页。

## 三、Vidu S3（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12/7修订的 Vidu S3 论文称，三个模型都能在消费级显卡上实时出 1080p | L1 | ✅ | `c-arxiv-abs.txt` / `c-arxiv-html-v2.txt` 摘要（`Each uses a large mixture-of-experts backbone and outputs 1080p video in real time on consumer GPUs.`）；2.3 节（`real-time inference on consumer-grade GPUs using our mixture-of-experts (MoE) model with over 130B parameters, even at an output resolution of 1080p`）；结论（`All three systems stream 1080p video in real time on consumer GPUs.`） | arXiv `[v1] Thu, 3 Dec 2026 10:30:09 UTC`（北京 12-03 18:30:09）、`[v2] Mon, 7 Dec 2026 13:19:03 UTC`（北京 12-07 21:19:03）；v2 无修订说明。12/7 有 UTC 时刻可换算，保留。**论文全文未定义"消费级"，未出现任何显卡型号、卡数、帧率或延迟数值**（对 4090／5090／3090／H100／H800／A100／A800／B200／GB200／RTX／GeForce／Tesla／fps／frames per second 全文检索均无命中）。实现手段见 2.3 节（`c-arxiv-html-v2.txt:726,740–742`）：W4A8 量化、混合稀疏注意力、CUDA Graph、**多卡并行（张量并行 + token 分片）** |
| 同一批作者的仓库写明，实时 Studio 随附配置要8张 NVIDIA GPU、每卡建议 32GB 以上，CLI 4张 | L1 | ✅ | `c-github-readme-raw.txt` Quick start 硬件表（`Studio … 8 NVIDIA GPUs for the bundled configs (≥32 GB VRAM each recommended) ｜ 70–150 GB for the selected model on first use with an empty cache. ｜ DashScope API key and a browser with WebCodecs H.264 support`；`CLI … 4 NVIDIA GPUs`） | **8 卡限定在"随附配置"（for the bundled configs），不是自建实时版的普遍门槛**（第二轮反向核验 BLOCKER，已在正文、省流、事件卡统一加"随附配置"）。原文限定还有"建议"（recommended），**不是"最低要求"**；README 未按 Pro/Mini 档位区分卡数，也未说明 4 卡是最低还是推荐 |
| 对你：自建按随附配置要8张卡，首次空缓存占70至 150GB 磁盘，另需阿里云 DashScope 密钥；许可证默认不含欧盟、英国、美国和韩国 | L1 | ✅ | `c-github-readme-raw.txt`（硬件表与 `When prompted, enter your DashScope API key from Alibaba Cloud Model Studio.`）；`c-github-license.txt` 第 6、7、8 条（`"Excluded Territories" means the European Union, the United Kingdom, the United States, and the Republic of Korea.`；`Annual Revenue Threshold` 100 万美元） | 磁盘 70–150 GB 的口径是**首次使用、空缓存、单个选中模型**（第二轮反向核验 BLOCKER，已在正文补"首次空缓存"）；硬件表另列浏览器条件（须支持 WebCodecs H.264），因字数未进正文。启动命令 `bash scripts/start-all.sh --local`；文本编码器 T5Gemma 需另行接受条款。**许可证对排除地区保留另行书面授权的例外**（`c-github-license.txt:15–17`，第一、二轮反向核验均指出，正文已加"默认"）；100 万美元门槛针对依约计入的 Vidu S3 或衍生模型相关产品与服务收入，超限后继续商业利用须另取书面授权（`:28–31`）；第 IV.5 条要求商用产品界面显著显示 `Vidu S3`（初稿误引为 III.5）。许可证名称 "Vidu S3 Community Model License Agreement"，不是 MIT/Apache。arXiv 的 CC BY 4.0 是**论文**许可，不是模型许可（emergent.sh 混淆了这一点）。**HF API 元数据 `gated: false`**（2026-12-08 20:50 北京时间读取），与模型卡/README"需要有访问权的账号"口径不一致，原文未解释 |
| 吠点①：论文已写多卡并行，但没给卡数、型号和实测帧率或延迟 | L1 | ✅ | 论文摘要与 2.3 节（`c-arxiv-html-v2.txt:726,740–742`，明写 multi-GPU parallelism：`Each GPU also holds a shard of every MoE expert's weights`）；`c-github-readme-raw.txt:27` Key Features（`Real-time 1080p. Avatar and Editing can stream 1080p video on multiple consumer GPUs.`） | **初稿写"README 改口成多张消费级显卡"判为夸大**（第一、二轮反向核验均指出）：论文 2.3 节自己就写了多卡并行方案，README 的"多张"没有推翻论文。缺口只在于**论文未给卡数、型号与实测帧率／延迟**。夸大实例留档：腾讯搜索资讯页"一张家用显卡，实时生成1080p视频"（`https://so.html5.qq.com/page/real/search_news?docid=70000021_8326b17ded424152`，发布方"AI冷思考"，L5，页面只给"2小时前"） |
| 吠点②：论文称三个模型都用混合专家架构，公开的两款 Mini 用的是稠密架构 | L1 | ✅ | 论文摘要（`Each uses a large mixture-of-experts backbone`）；`c-github-readme-raw.txt:55–56` 模型规格表（`Mini backbone ｜ Dense ｜ 19.2B ｜ 12.8B`）；`c-hf-model-raw.txt:59–62` Checkpoints 表（`Avatar Mini ｜ Dense, 19B ｜ INT8`、`Editing Mini ｜ Dense, 12.8B ｜ INT8`）；`c-hf-model-raw.txt:70`（`Vidu S3 offers two real-time video models.`） | 公开权重是 Avatar 与 Editing 各两款（Pro 用 MoE、Mini 用 Dense）。**初稿写"公开 Mini 档是 Dense；S3-Game 没放权重"判为超出证据**（第二轮反向核验）：Mini 的存在无法反证论文所评测的三个系统用了什么骨干，"S3-Game 没放权重"也超出单个发布仓库的观察范围，故只保留"论文称 MoE、公开两款 Mini 为稠密"这一可核对的落差。HF 仓库 218 个文件（2026-12-08 20:50 北京时间）顶层目录只有 `avatar-mini/ avatar-pro/ editing-mini/ editing-pro/ refiner/ lightvae/ audio_vae/ media/`，无 game 相关文件；论文摘要称"Starting December 7, 2026, the model weights will be available on Hugging Face" |
| 备查：权重访问条件 | L1 | ⚠️ | `c-hf-model-raw.txt:70`（`Sign in to Hugging Face with an account that can access Vidu S3. Inference also uses T5Gemma, which requires accepting its access terms.`） | 权重以量化版为主（Pro 为 Calibrated W4A8，Mini 为 INT8），仓库同时有 `bf16/` 与 `quantized/` 两套 |
| 备查：热度 | L1/L3 | ✅ | `c-heat.json`、`36-hf-papers-upvotes.png`、`30-github-repo-stars.png` | HF 论文页 145 票（2026-12-08 20:35 curl 存档与 20:49 浏览器实读两次一致）；GitHub 612 stars/85 forks（20:35）→ 614 stars/85 forks（20:48）；HF 模型页 likes 205。**HN 搜索 "Vidu S3"、"arxiv 2612.05429" 自 2026-12-01 起命中 0 条**；Reddit 两次被登录墙拦截，未取得 |
| 备查：实机验证与第三方实测 | — | — | 仓库 issues（全部状态，仅 1 条无关提问）、HN（0 条）、Reddit（被拦）、两轮检索 | **未找到任何实机实测帖、博客或评论**；二手报道一致称无第三方复现（如 neuralbrew.ai：`None of the sources consulted give a frame rate or latency.`） |
| 备查：论文榜单与打分口径 | L1 | ✅ | `c-arxiv-html-v2.txt` Table 2、6.1.3 节、Table 6 图注 | 论文表格分数由 gemini-3.8-flash / gemini-4-argon 打分，主评测集 S3-Bench 为自建；游戏人评为按已观测分数挑选的子集（89 个 5 秒渲染例、35 个 10 秒世界模型例）。"2.6 倍"对应 Table 2 GroundedInter Full-step 56.93% 对 LongCat-Video-Avatar 1.6 的 22.06% |

**扫描说法勘误**：派工单的"论文称消费级 GPU 实时 1080P"成立，但原文用词是 consumer GPUs / consumer-grade GPUs，**论文未定义"消费级"、未给卡数/型号/帧率/延迟**。"Studio 8 卡每卡建议 ≥32GB、CLI 4 卡"与 README 原文一致，补充：限定是"自带配置／建议"，不是"最低要求"。派工单的"103 票→140 票"不沿用，现读 145 票。新发现：① 摘要"Each uses a large mixture-of-experts backbone"与公开 Mini 档为 Dense 不一致；② S3-Game 无权重；③ LICENSE 三道闸；④ Studio 需阿里云 DashScope API key；⑤ HF API `gated: false` 与文档口径矛盾。

## 四、速览（D 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| Cohere 开放两款语音模型权重，Nano 自测离线超 2 万倍实时 | L1 | ✅ | `d-cohere-transcribe2.txt`（`Meet Transcribe 2 Nano: a 450M-parameter option`；`Both models are released under Apache 2.0`；`Nano exceeds 20,000× real time` + Figure 11 注 `Results measured on NVIDIA H200 GPUs.`） | 页面标 Dec 07, 2026，`datePublished` 北京 12-07 22:00:59。两款即 Transcribe 2（2B）与 Nano（450M），参数量因速览 40 字上限未写。**"开放权重"按官方自称与 Apache 2.0 许可写，不写"开源"**（Apache 2.0 不足以判定完整系统开源）；**2 万倍是 Nano 在 H200 上的离线批处理吞吐自测**，不是单路转写速度、也不是两款通用性能。吞吐与 WER 全部为厂商自测：H200 离线批处理 Transcribe 2 超 8700 倍、Nano 超 20000 倍；H100 在线并发 Transcribe 2 4310 倍、Nano 8120 倍。SwitchLingua WER：Transcribe 2 7.05%、Nano 14.91%。热度 HN 50799662 现读 **384 分 111 评**（发帖北京 12-08 03:49，读数 20:38）；扫描的 370/109 是旧值 |
| Meta 向欧盟 18 岁以上用户推出 Muse，称多数用途免费、另有订阅档 | L1 | ✅ | `d-meta-muse-eu.txt`（`Muse is available to anyone aged 18 and over in the EU from today on iOS, Android and muse.ai… It's free to use for most of what people need, with subscription plans for those who want to do even more.`） | 官方 `article:published_time` 北京 12-07 22:00:55；Reuters 北京 12-07 22:29:41（L4 佐证）。**免费范围原文限定为 `for most of what people need`**，故写"多数用途免费"而非"免费"。隐私与训练开关为厂商自述（`You'll be able to decide whether we can use your interactions with Muse to train and improve AI at Meta, and you'll be able to switch this on and off at any time in Settings.`）。HN 三组查询无相关帖；Reddit 被登录墙拦截。Muse 主体已发过（0929、1003、1015、1017），本条新事实是"进入欧盟" |
| OpenAI、英伟达、微软、Notion 承诺推进智能体上下文互通标准 | L1 | ✅ | `d-icontext-site.txt`（`Where standards already exist, we will adopt and extend them. Where they don't, we will develop them together as AI evolves.`）；signatory logo alt 文本确认四家 | 原站 HTTP 200 可读（**扫描称"连续多轮打不开"有误**），`Last updated December 7, 2026`，官方未给时刻。The Verge 北京 12-08 02:26、Reuters 北京 12-08 01:31（L4 佐证）。**承诺对象是"互通标准"（`Where standards already exist, we will adopt and extend them`），不是交付任意上下文迁移**，故写"推进互通标准"；公开信未列具体产品、技术规格或时间表，且自设边界（`users and platforms may reasonably expect conversation histories, memories… to be kept private within an agent or host platform`）。热度 HN 50798372 14 分 3 评（发帖北京 12-08 02:11） |
| Scale 自测 100 项科研任务、10 种配置，单次最高通过率 24.3% | L1 | ✅ | `d-scale-ai4sci-blog.txt`（`Three tiers. T1 known-answer tasks (20) … T2 expert-workflow tasks (41) … T3 open-problem tasks (39)`；`GPT-6.2 Astra passed 24.3% of its attempts (Figure 1), the most of the seven models we ran.`） | 页面标 12/7/2026，papers 页 `datePublished` 北京 12-07 20:13。3000 次 = 10 配置 × 100 任务 × 3 次；**24.3% 是 Astra 在 high/max 各自的"单次尝试通过率"（榜单给 73/300），不是任务通过率**——按"每题三次、至少成功一次"计，榜首是 Fable-5.2 max 的 39 项，故写"单次最高通过率"并标"自测"。机构数官方三处自相矛盾（榜单页 ten universities and national laboratories、博客致谢列 15 家、papers 页 more than 10），故正文不写机构数。426 次通过中 6 次不计入（3 个 verifier false positive + 3 个 Gemini-4 Neon 超时），实际计入 420；另有 15 份报告与文件矛盾仍计入。HN 无相关帖 |

**速览不收**：D3 NVIDIA nanolize（HN 仅 5 分 0 评，工程细节为主）；D5 Cursor 团队云端 Agent（无热度、无争议点）；D7 OpenAI Composer predictions（官方日期为 **December 4, 2026**，扫描写 12-07 有误；无热度）；D8 微软 Copilot Code 预览版（`article:published_time` 北京 **12-05 02:06:50**，窗口前，且限美加 Insider + M365 订阅）；D9 Pipedream（1205 期速览已收，最新公告只说"修复比预期复杂、时间表可能调整"，承诺的更新时间点北京 12-09 04:00 未到，**跟进但不收**）。

## 五、卡片与批注

### 5.1 正式配图（`images/publish/`，按名称排序即上传顺序）

| 序号 | 文件 | 内容 | 对应正文 | 核验 |
|---|---|---|---|---|
| 00 | `00-cover.png` | 3:4 封面 | 标题 + 关键数字 464 次只达标 5 次 | **待生图**（读者稿检查与第一、二轮反向核验回来、标题冻结后出图） |
| 01 | `01-tldr.png` | 省流卡 3 条 | 省流段 | 三条与省流段逐字一致；不出吠点（吠点只上吠点卡） |
| 02 | `02-roundup.png` | 速览聚合 7 条 | 速览专帖 | 前三条标"详见前页"；4 条速览各自口径见第四节 |
| 03 | `03-event-1.png` | 事件卡 · Meta | 一、事实 + 对你 | 三段与正文逐字一致（lint 校验） |
| 04 | `04-bark-1.png` | 吠点卡 · Meta | 一、吠点①② | 两条与正文逐字一致 |
| 05 | `05-meta-table2.png` | 批注 · Table 2 主榜单 | 吠点① | 见 5.2 |
| 06 | `06-meta-fig23.png` | 批注 · Figure 23 | 吠点① | 见 5.2 |
| 07 | `07-meta-tblite.png` | 批注 · Figure 10 与终端任务 | 吠点② | 见 5.2 |
| 08 | `08-event-2.png` | 事件卡 · Anthropic | 二、事实 + 对你 | 三段与正文逐字一致 |
| 09 | `09-bark-2.png` | 吠点卡 · Anthropic | 二、吠点①② | 两条与正文逐字一致 |
| 10 | `10-anthropic-table-s2.png` | 批注 · Table S2 | 二、事实段 | 见 5.2 |
| 11 | `11-anthropic-intervention.png` | 批注 · 干预与兑换 | 吠点① | 见 5.2 |
| 12 | `12-event-3.png` | 事件卡 · Vidu S3 | 三、事实 + 对你 | 三段与正文逐字一致 |
| 13 | `13-bark-3.png` | 吠点卡 · Vidu S3 | 三、吠点①② | 两条与正文逐字一致 |
| 14 | `14-vidu-abstract.png` | 批注 · 摘要与版本 | 三、事实段 | 见 5.2 |
| 15 | `15-vidu-hardware.png` | 批注 · README 硬件表 | 三、事实段 + 吠点① | 见 5.2 |
| 16 | `16-vidu-checkpoints.png` | 批注 · 权重访问与 Checkpoints | 吠点② | 见 5.2 |

### 5.2 批注图逐条索引（8 图 15 条译注）

底图统一存 `images/<名>-raw.png`（不带序号，列入备用图）。所有底图均为 **2026-12-08 存档**，原图未改，标注为本号所加。定位方式：`quote` 为 OCR 自动匹配原句，`rects` 为手量底图像素坐标 `[x, y, w, h]`。

| 图 | 条 | 定位 | 标注原句 / 坐标 | 一手存档依据 | 译注要点 |
|---|---|---|---|---|---|
| `meta-table2` | 1 | rects | `[18,146,235,34] [406,146,88,34] [549,146,68,34]`（Fable 5.2 行的名称、Frontier rate、Frontier score 三格） | `a-a-paper-pdf.txt` 第 6 页 §3.2；Table 2（`02-table2-leaderboard.png`） | 八个智能体按 Frontier rate 排序，**同率时按前沿分**；Fable 5.2 为 3.4%（58 次试验中达标 2 次） |
| `meta-table2` | 2 | rects | `[18,190,292,36] [406,190,88,34] [549,190,68,34]`（gpt-6-2-astra 行三格） | 同上 | Frontier rate 1.7%（达标 1 次）；Frontier score **表内印 0.44（两位小数，正文给 0.437）** |
| `meta-fig23` | 1 | quote | `Below the dots: the mean over tasks, with one standard deviation; the right column prints both.` | `a-a-paper-pdf.txt` Figure 23 图注（`:1635–1637`）与附录 E（`:1662–1663`）；`03-figure23-frontier-score-full.png` | 横线是**跨任务**的均值 ±1 个标准差，与正文的 95% 区间（±0.11）不是同一口径；astra 0.44 ± 0.30、Fable 5.2 0.40 ± 0.30。**不写"误差线大幅重叠"**——该图不是正文区间的证据 |
| `meta-tblite` | 1 | quote | `Terminal work is not drawn: no model solved any of the 2,055 final TB-Lite attempts.` | Figure 10 图注；`05-figure10-tblite-2055.png` | 终端类工作未画入图中：没有模型解出 2,055 次**最终 TB-Lite** 尝试中的任何一次 |
| `meta-tblite` | 2 | quote | `None of the seven checkpoints solved a single terminal task (0 of 2,055 attempts in their final evaluations)` | `a-a-paper-pdf.txt` 第 8 页正文（`:588, :596–597`）；`06-table11-fullloop.png` | 七个**产出的检查点**没有解出任何一项终端任务（最终 TB-Lite 评测 2,055 次尝试中 0 次成功） |
| `anthropic-table-s2` | 1 | rects | `[386,320,72,26] [558,320,62,26]`（Effect 行的 +13.6% 与 +3.5%） | `b-wp-pdf.txt` p.59 Table S2 第(2)(4)列；`20-wp-table-s2.png` | 加注册控制变量后：项目启动效应 +13.6%（p=0.005），论文产出效应 +3.5%（p=0.502）。**"区间跨零"来自正文 p.6，不在表内，故不写进表图译注** |
| `anthropic-table-s2` | 2 | rects | `[400,425,45,26] [567,425,45,26]`（Control mean 行的 2.22 与 3.04） | 同上 | 对照组均值：实证项目 2.22 个，论文 3.04 篇 |
| `anthropic-intervention` | 1 | quote | `a personal link to two months of 5x Claude Max, donated by Anthropic` | `b-wp-pdf.txt` p.22（S3）；`b-wp-md.md:416`；`23-wp-intervention.png` | 每位实验组研究者于 **2026 年 3 月 26 日**收到个人链接，可领两个月 **5x Claude Max**，另附教程网站 |
| `anthropic-intervention` | 2 | quote | `Out of the 400 treated researchers, 221 had redeemed their free subscription by April 23` | `b-wp-pdf.txt` p.22；`b-wp-md.md:419–420` | 400 人中 221 人在 **4 月 23 日首链到期前**兑换；**4 月 29 日另发新链接**，有效期到 5 月底 |
| `vidu-abstract` | 1 | quote | `Each uses a large mixture-of-experts backbone and outputs 1080p video in real time on consumer GPUs` | `c-arxiv-abs.txt:36`；`31-paper-abstract-consumer.png` | 摘要称每个模型都用大型混合专家骨干，并在消费级 GPU 上实时输出 1080p 视频 |
| `vidu-abstract` | 2 | quote | `Starting December 7, 2026, the model weights will be available on Hugging Face` | `c-arxiv-abs.txt:36`；图题 ID 与版本位置见 `:57–60` | 摘要**承诺**自 12 月 7 日起模型权重将在 Hugging Face 上提供 |
| `vidu-hardware` | 1 | rects | `[655,298,140,34] [655,346,195,34] [655,394,130,34] [655,442,195,40] [655,490,150,34] [655,538,80,34] [655,586,200,34]`（Studio 单元格 7 行） | `c-github-readme-raw.txt:80,87`；`32-readme-hardware-table.png` | 实时 Studio 一栏：自带配置需 8 张 NVIDIA GPU，每张建议 32GB 以上显存（原文限定是"for the bundled configs"与"recommended"） |
| `vidu-hardware` | 2 | rects | `[655,780,140,34] [655,828,90,34]`（CLI 单元格 2 行） | 同上 | 离线 CLI 一栏：4 张 NVIDIA GPU |
| `vidu-checkpoints` | 1 | quote | `Sign in to Hugging Face with an account that can access Vidu S3` | `c-hf-model-raw.txt` 访问段；`35-hf-access-checkpoints.png` | **模型卡要求**：用有权访问 Vidu S3 的账号登录 Hugging Face；推理另需 T5Gemma，须接受其访问条款 |
| `vidu-checkpoints` | 2 | rects | `[302,960,145,34] [302,1330,168,34]`（Avatar Mini 与 Editing Mini 两行） | `c-hf-model-raw.txt:60–62`；`34-readme-model-specs.png` | 公开的**两款** Mini（Avatar Mini 与 Editing Mini）都是 Dense 架构：19B 与 12.8B |

### 5.3 视觉复核

复核方：GPT 家族（`barking review docs/2612/1207 --visual --reviewer codex --run`，`gpt-6.2-sol`），2026-12-08 21:37–21:40。附图 25 张（16 张正式配图 + 封面候选 + 备用图）。

> 首次尝试用 `--reviewer claude`（Claude 家族），CLI 报 `this login reached its time limit and cannot be renewed`，需 `claude auth login` 后才能用；本次改用 codex 完成。

**结论：1 项 BLOCKER + 12 项 SHOULD_FIX + 2 项 NICE_TO_HAVE。**

#### 已采纳并改稿

| 意见 | 改动 |
|---|---|
| **BLOCKER** `09-bark-2` ①：「答卷者中」漏掉「随机分组」与「完成半年问卷」，扩大了 18% 的分母，也没说经常用的是 Claude Code | 改为「研究估计，完成半年问卷的随机分组者中18%因获赠才经常用 Claude Code」。这是本轮唯一的 BLOCKER，已按最小改法落地 |
| `03-event-1` 第 1 段：「每项2次共464次」省略了每个智能体各试两次 | 改为「每个每项2次共464次」 |
| `08-event-2` 第 1 段：「把960名……随机分两组」把清理后样本数写成实际分配人数（实际随机 963 人） | 改为「按院系随机分组，清理后纳入960名……」 |
| `09-bark-2` ① 前半：「221人在首链到期时兑换」读成到期当时发生兑换，原文是截至该日的累计人数 | 改为「截至4月23日首链到期，400人中221人兑换」 |
| `12-event-3` 第 2–3 段：「每卡建议32GB以上」漏写「显存」 | 改为「每卡建议 32GB 显存」 |
| `04-bark-1` ①：「领先」接「前六名分不出」，没交代前者是点估计、后者基于区间重叠 | 改为「同段写前六名95%区间重叠、分不出」 |
| `13-bark-3` ②：并排比较论文的三个系统与发布的两个 Mini，容易让人以为是同一批检查点 | 改为「论文摘要称三个系统都用混合专家骨干，发布的两款 Mini 是稠密架构」——不再暗示用 Mini 反证论文 |
| `14-vidu-abstract` 图题：标题写「提交版本」，图里只有摘要 | 图题改为「arXiv 2612.05429 · 论文摘要」 |
| `10-anthropic-table-s2` ①：「加注册控制变量后」少了「预」 | 改为「换全部预注册控制变量后不显著」（`09-bark-2` ② 同步） |

#### 未采纳，交 Develata 终审定

以下意见都要求在正文或译注里加字，而正文已 998/1000 字（余量 2）。按 `EDITORIAL.md` 核验流程第 5 步"收敛"一条，到上限仍有争议的意见把双方理由并列写进交付回报，由 Develata 定，不再循环。

| 意见 | 未采纳理由 |
|---|---|
| `03-event-1` 补全「GPT-6.1 Sol」全称 | 正文在"达门槛的模型名单"语境里已用 Fable-5.2、GPT-6.2 Astra、Opus-5.5 三个全称，只写 Sol 略欠一致，但不影响事实正确性；补全需 +7 字，超上限 |
| `04-bark-1` ① 把「领先」改写成「点估计为0.437…论文称前六名的95%区间重叠，无法区分」 | 已采纳其中"95%区间重叠"这一半；把整句拆成两句需 +8 字，超上限 |
| `12-event-3` 「首次空缓存」补「加载所选单个模型」 | 磁盘 70–150 GB 的口径（首次使用、空缓存、单个选中模型）已完整记在 `fact-check.md` 第三节；正文补全需 +6 字，超上限 |
| `01-tldr` / `02-roundup` / `03-event-1`：「任务」「离线」「多数」「智能体」「小时」跨行拆开 | 渲染引擎按行宽自动折行，非内容问题；改需调整字号或行宽，会影响全部卡片的版式一致性 |
| `05-meta-table2` 译注：高亮只圈两行各三格，译注还给了排序规则、达标次数与正文精度 0.437 | 排序规则有表注支持（`Agents are ranked by Frontier rate, then by Frontier score.`），已写进译注并标注；达标次数与 0.437 来自论文正文，保留是为了让只翻图的读者拿到完整口径。删掉会损失信息 |
| `06-meta-fig23` 译注：还解释了每个点的含义并报出两行均值与标准差 | 图注上一句（`Each dot is one task, at the agent's mean Frontier score over its trials`）与图右列直接支持这两部分；译注已说明是跨任务标准差、不等于正文 95% 区间。删掉会让只翻图的读者看不懂图 |
| `07-meta-tblite` ②：译注「尽管训练链里包含……」来自未标的从句 | 该从句紧接高亮句、同一段落，补标会占版面；删掉这半句会丢掉"训练链里有终端数据却仍零成功"这一关键反差 |
| `10-anthropic-table-s2` ①：黄色只标效应百分比，译注还报了两个 p 值与控制变量条件 | p 值与 `Registered controls: Yes` 就在同一行的相邻格，读者看图能对上；补标会挤占表格可读性 |
| `11-anthropic-intervention` ①②：译注的日期、教程、首链到期与补发来自高亮之外 | 原文同段连续，扩标会把整段染黄、失去重点；已按意见把「4 月 29 日另发新链接，有效期到 5 月底」写进译注 |
| `15-vidu-hardware` ①：Studio 黄色漏了第 8 行 `d)`，使 `recommended` 词尾未被标出；右栏标题与 DashScope 条件被截断 | 底图裁切时右栏已截断，补标需重截硬件表。**这一条建议 Develata 优先考虑**：重截成本低，但会改变已验收的批注图 |
| `16-vidu-checkpoints` ①：译注还给出未标的 T5Gemma 条款；访问段在 `its` 处断句 | T5Gemma 条款与高亮句同段；底图断句是原站排版，重截需重新定位 |
| `06-meta-fig23` 图表区：两侧留白占宽，缩到手机宽度时模型名与右列数值偏小；顶部带着上一段半句 | 重取图会改变已验收的批注图与 `rects` 坐标，需重新走一遍 OCR 定位与视觉复核 |

**收敛判断**：视觉复核第一轮完成，BLOCKER 已改。按"收敛"一条，视觉复核最多两轮；本轮 12 项 SHOULD_FIX 中 9 项因字数或版面未采纳、已在上面并列理由，**不再开第二轮视觉复核**，交 Develata 终审时定。
