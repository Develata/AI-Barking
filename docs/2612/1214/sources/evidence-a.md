# 1214 期 A 组取证（Anthropic Institute 内部 agent 规模化实测）

口径：行号为 `docs/2612/1214/sources/` 下存档文本的行号，逐字摘句，供起草与复核回查。网页抓取时间 2026-12-15 23:25（北京）；完整报告 PDF 于 23:43 补抓。存档：`a-anthropic-scaling.html`（802,052 B）、`a-anthropic-scaling.txt`（38,517 B，462 行）、`a-anthropic-scaling-full.pdf`（1,989,168 B，23 页）、`a-anthropic-scaling-full.txt`（627 行）；另抓 `a-anthropic-institute.{html,txt}` 与页面内全文/一页摘要 PDF 链接。

## 一手：Anthropic Institute 研究页（`a-anthropic-scaling.txt` / `a-anthropic-scaling-full.pdf`）

- 标题：`Evidence from scaling agents at Anthropic`，副题「What eight months of agents at work tells us about the future of AI in scientific research.」（页首），日期 `Dec 15, 2026`（第 15、51 行）。署名：第 403 行「Zhengdong Wang authored this piece, with research direction from Marina Favaro and Jack Clark.」引文元数据第 410 行 `Wang, Zhengdong and Favaro, Marina and Clark, Jack`。
- 全文与摘要：第 77 行「Full report [PDF] … One-page summary [PDF]」，分别对应 `assets.claude.com/0cc541ea…pdf` 与 `…cf59910693c2c7a052a0ba62959907ca1ec2fcc3.pdf`（本轮只归档前者）。
- 第 83 行（摘要首条）：「Agents now substantially outnumber employees at Anthropic. By October 2026, our most-used internal agent platform had about 43,000 agents running at any one time, compared with about 5,300 employees. About three-quarters of agents now work in teams of 10 or more.」
- 第 113 行（正文）：「As of October 2026, our most-used internal agent platform had about 43,000 agents running at any one time, up from about 30,000 in August… By comparison, we had about 5,300 employees this fall. In October, the median employee on a research team had a daily peak of about 10 agents working at once, up from about three in March. For the top 10%, the daily peak was at least 50 agents, up from seven.」← 批注底图 `scaling-43k-raw.png`（PDF 第 3 页）
- 第 125 行：「The share of agents working on projects in teams of 10 or more rose from 1% in March to 72% in October.」
- 第 141 行：「In March, 97% of messages in public channels at the company were sent to or from a person; by October, over 99% were sent to or from an agent.」第 143 行图注：「97% to or from a person in March, 99.3% to or from an agent in October.」
- 第 173 行：「Given this, the volume of messages and new code almost certainly overstates how much more productive agents are.」前文例子：第 171 行「In one day, the team asked another agent for permission 61,435 times. It had also brought on 11 more agents to process the paperwork…」← 批注底图引句
- 第 193 行 / 第 209 行 / 第 233 行图 8 注：「For about 20,000 sampled sessions a month, Claude Sonnet 5.5 estimated how long each session's work would take a person, using the median of five estimates (15 for work over eight hours).」
- 第 211 行：「By this measure, agents completed roughly 200 times as much work in October as in March.」第 213 行：「We shouldn't conclude that AI capabilities improved as fast as the volume of work grew, though.」后列三条：任务需按序、产品与科研对前沿能力推进间接、未计等待与决策时间。第 231 行图 8：「October, 3.8 hours, 195× volume」。← 批注底图 `scaling-200x-raw.png`（PDF 第 11 页）
- 第 237 行：「We know that Anthropic's research progress sped up from March to October 2026. But it is hard to prove how far agents are responsible for this acceleration, or to know which changes to agents mattered most.」
- 第 257 行：「Many tasks have a team scaling factor between 0 and 1…」；范围句「Across 14 internal tests, the team scaling factor varied widely by task, from 0.38 to 0.91.」在完整报告 PDF 派生文本 `a-anthropic-scaling-full.txt` 第 365–366 行（同日网页 HTML 正文段亦含）；第 389 行是图 10 注（Fable 5.2、10/30/100 个 agent、180/60/18 小时）。
- 第 89 行：「a team of 100 agents matched the predicted antibody design quality of a team of 10 in about half the time」；第 315 行：「A 100-agent team matched a 10-agent team's final score in about half the time—a team scaling factor of about 0.3.」
- 第 327 行：「Still, with only one microscope to share, going from eight agents to 32 yielded only about 20% more observations, likely because the hardware limited how much they could do at once.」同段：16 个 agent 10 分钟对 4 个 agent 24 分钟；两台显微镜时 16 个 agent 多三分之二。
- 第 85 行：一周以上工作量占比从 4% 到约 70%，口径是 agents’ **output tokens**（输出 token 占比）；无明确规格会话从 5% 到 41%，分母是「agents successfully collaborated with people」的成功会话。第 421–423 行脚注：延迟幂律拟合（数学证明 setup 0.3h 后 λ≈0.89，优化 0.4h 后 0.66）。

## 缺口与限制

- 原始数据未公开；所有工时、产出与因子均为 Anthropic 自算、自评，全文无外部审计表述。
- 报告自述部分已成功会话有人参与；200 倍为按人时估计折算，非实际交付。
- 网页为滚动叙事，headless Chrome 只截到首屏 34 词 8 块；故批注底图改取同一页面链接的完整报告 PDF（第 3、11 页），像素与文字层来自 PDF，不改变内容。

## 扫描说法勘误

- 扫描稿写「10 月内网单平台同时在跑的 Agent 数约 4.3 万，是员工数的 8 倍」：原文限定为 most-used internal agent platform、at any one time，未说「内网」；正文照原文写「最常用内部平台」。
- 扫描稿写「72%≠四分之三」：摘要另有「About three-quarters of agents now work in teams of 10 or more」，正文与卡片只用精确的 72% 与 1%，不写四分之三以免两个口径混用。
- 扫描稿写「产出量几乎肯定夸大」：原文宾语是 volume of messages and new code，不是全部产出；正文写「消息与新代码量」。
