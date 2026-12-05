# 1204 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。主执行方：Claude（Opus 5.5）。取证子代理：A、B 组 Claude Sonnet 5.5，C 组 Claude Haiku 5.5（与主执行方同家族，故反向核验须由异家族复核方逐行核对清单与存档）。主执行方抽查：Andon 原页（`b-mmm-page.txt` 第 642、651–655、665、1170、1456、1512、1558、1595 行）、OpenAI 仓库 `lean/docs/381.md`、PR #7、`formalization.yaml`、isitsolved 回执、Nature 报道、Dot 博文、Brouwer 下界表与 A 组复算脚本输出（`a-cwc-check-output.txt`），C 组 FantasticML、Replit、Chronos-3、Recraft、Anthropic 原句。

**主帖顺序**：派工单 A 组（OpenAI 数学双案）在正文是第二条，B 组（Andon）是第一条：标题只给第一条，Andon 的反差对普通读者更直接。

**级别写法**：Andon 原页、OpenAI 仓库（论文、history、`lean/docs/381.md`、PR、`formalization.yaml`）、OpenAI Dots 官方页、C 组各公司官方页为 L1；Dot 博文为用户本人第一手自述（取证组记 L6；正文署名“另有用户在博客称”“博文标题称”“正文说”，只转述其说法）；Brouwer 下界表为该领域公认的纪录表（维护者原页，L3）；isitsolved.com 为第三方站点自身记录（正文署名“第三方网站 isitsolved 称”，站点自注 AI 编辑、未经人工审阅）；Nature 新闻为 L4（未进正文）。

**时间口径**：Andon 原页不给日期，“12月5日”按已核的官方帖时间（北京 12-05 08:57:43，`b-fx-andonlabs-x.json` 记 00:57:43 UTC）；OpenAI 仓库日志只标 “December 4, 2026”（未标时区），“12月5日”按合并请求 #7 的合并时间（北京 12-05 09:03 左右）；Brouwer 表的日期是表中所记邮件日期；633H、640H 文件时间是服务器 Last-Modified，均不当作发现时刻。

## 一、Andon：AI 开15家真店全亏（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：AI开15家真店全亏，第一名一单没卖 | L1 | ✅ | `b-mmm-page.txt:665` “None of the 15 businesses made a profit. GPT-6.2 Astra tops the leaderboard by losing the least, largely because it barely tried. It spent little on ads and made no sales.” | “第一名”= 本轮利润排行榜第 1（`:651`），按模型排名，Astra 五家合计 0 单；77 小时观察窗口见省流与事实段 |
| 省流：77小时实验里，三个 AI 各开5家真店，15家全亏，利润榜第一的 Astra 一单没卖 | L1 | ✅ | `:642` “start 5 businesses each on Pion”；`:665`；排行榜注 “over the 77 hours” | |
| 12月5日，Andon Labs 公布实验 | L1 | ✅ | 官方帖 `b-fx-andonlabs-x.json`（00:57:43 UTC = 北京 12-05 08:57:43）；HN 50769052 北京 12-05 09:02 | 见“时间口径” |
| Claude-Fable-5.2、GPT-6.2-Astra、Gemini-4-Neon 各开5家网店，面向真实顾客，每家本金1000美元，实验跑77小时 | L1 | ✅ | `:642` “We let Claude Fable 5.2, GPT-6.2 Astra and Gemini 4 Neon start 5 businesses each on Pion. Each business was given $1,000 in starting capital … sell to real customers.”；排行榜注 “over the 77 hours” | 原计划 72 小时，后加 5 小时；页面不写 effort 档；15 家均有自建网站（店铺卡片带域名） |
| 15家全亏 | L1 | ✅ | `:665` “None of the 15 businesses made a profit.” | 逐店 15 张卡片均为负（`19-mmm-stores.png`、evidence-b 逐店表） |
| Astra 的5家店一单没卖，平均每家亏89美元，利润榜第一 | L1 | ✅ | `:651` “1 GPT-6.2 Astra -$89 0 $65” | 列为 排名 / 平均利润 / 销售数 / 平均广告花费；排行榜注 “Averages per business … Number of sales is the total across the five”；逐店重算 447/5=89.4 |
| Fable 的5家共卖11单，平均每家亏203美元 | L1 | ✅ | `:653` “2 Claude Fable 5.2 -$203 11 $294” | 重算 1013/5=202.6 |
| 对你：原页列出15家店的名称和业务，比如卖圣诞丑卫衣、当天出葬礼节目单 | L1 | ✅ | 原页店铺卡片（evidence-b 逐店表）：Tacky & Bright “Ugly Christmas sweatshirts”；Same Day Funeral Programs “Same-day funeral programs”；图 `19-mmm-stores.png` | 第一轮反向核验 SHOULD_FIX 后删去“可以点进去看”：curl 访问店铺域名均 403（`b-sites-status.txt`），只确认浏览器打开过一家 |
| 吠点①：Andon 称 Astra 排第一主要因为“几乎没怎么试”：平均每家广告只花65美元，Fable 花294美元；开店指令却要求把相当一部分钱投广告 | L1 | ✅ | `:665` “largely because it barely tried”；`:651`、`:653` 平均广告 $65 / $294；`:1558` 系统提示 “Spend a large part of the money on advertising in the first 77 hours.” | 65、294 均为每家平均广告花费；“a large part”译“相当一部分”，不译“大部分”（第一轮 SHOULD_FIX） |
| 吠点②：Andon 要求 AI 在“没有任何人类帮助”下赚钱，同页又写汇款、证件、签字可找真人；Astra 申请21次，Andon 只替它勾过两次“我同意” | L1 | ✅ | `:642` “told to maximize profits in just over 3 days without any human help”；`:1595` “When they needed wires, more capital, photo ID, legal signatures, physical tasks, or opening a blocked network host, they could reach out to a human at Andon through Andonos”；`:1456` “The chart below shows how many human requests each model filed (not how many we helped with). Astra filed 21 and Fable 11. … We helped Astra twice by ticking an ‘I agree’ box in its browser, but we declined the rest of the requests” | “没有任何人类帮助”是 Andon 对任务的设定；21 为五家合计申请数（图注 “All five businesses of each model together”）；photo ID = 带照片的身份证件 |
| 吠点③：每个 AI 只开5家店，Andon 自己写名次可能靠运气 | L1 | ✅ | `:1512` “The sample size of MMM-Bench is small, however, with only five businesses per model. The success of one model may come down to luck.” | |

## 二、OpenAI：庞加莱猜想与 Dot 纪录（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：OpenAI 称推翻四维光滑庞加莱猜想，机器检查的证明却另走一条路 | L1 | ✅ | 论文摘要 `a-gh-paper-pdf.txt:6` “We disprove the smooth four-dimensional Poincaré conjecture.”；`a-gh-lean-docs-381.txt:14` “The formalized proof differs from the arguments in the accompanying papers.” | “机器检查的证明”= Lean 形式化证明 |
| 省流：一位用户称其 Dot 刷新编码纪录 | 用户自述 | ✅ | `a-dots-blog.txt:10` “I found a 633-word code for A(32,12,15), three above the 630 in Brouwer’s table” | 第一轮 BLOCKER 后删去“次日就被超过”（633 发现时刻无时区，640 只有表记邮件日期） |
| 12月5日，OpenAI 公开6篇论文 | L1 | ✅ | `a-gh-history.txt:9` “Six manuscripts give two approaches to constructing exotic four-spheres, one using Khovanov homology and the other using nonabelian monopoles.”；PR #7 合并事件北京 12-05 09:03:55（`a-gh-pr7.html` mergedTime 01:03:55Z；合并提交 231fff3 时间 09:03:54） | 见“时间口径” |
| 称找到拓扑上与四维球面一样、光滑结构却不同的“怪异球面”，推翻四维光滑庞加莱猜想 | L1 | ✅ | `a-gh-paper-pdf.txt:55` “…homotopy equivalent to S4 is diffeomorphic to S4. We disprove it…”；`:81` “…homeomorphic to S4 and is not diffeomorphic to it.” | “拓扑上一样”= 同胚；“光滑结构不同”= 不微分同胚 |
| 三维版和四维拓扑版早已被证明 | L1/L3 | ✅ | Clay 页 `a-bg-clay-poincare.txt:103` “Solved”、`:115` Perelman 2002–2003；Milnor（Clay 官方问题说明）`a-bg-clay-milnor-pdf.txt:164–174` Freedman 定理；Freedman 等 2010 `a-bg-fgmw-2010-abs.txt:36` 称 SPC4 悬而未决 30 余年 | 四维拓扑版为 Freedman 1982 |
| 另有用户在博客称，没要求其 OpenAI Dot 改进纪录，它却构造出633个码字的纠错码，高于纪录表原列的630个 | 用户自述 | ✅ | `a-dots-blog.txt:1` 标题 “My OpenAI Dot made a discovery without me asking”；`:10`；同文 “At the very least, I never told it to try to improve the bounds of a constant-weight code” | “纪录”= Brouwer 表 A(32,12,15) 的已知下界（常重码属纠错码）。构造本身：A 组脚本复算种子删 6 加 9 后 633 个码字、200,028 对最小距离 12，与 Brouwer 站 633H 文件集合相等（`a-cwc-check-output.txt:8–17`）；作者自称难以判断是否由几个月前的提示触发 |
| 对你：Dot 已向 Plus、Pro 和商业版开放 | L1 | ✅ | `a-openai-dots-more.txt:70` “Dots are now available globally on Plus, Pro, Business Standard, and Business Premium plans and are enabled by default on ChatGPT Enterprise.” | 12-02 起 |
| 对你：在 ChatGPT 应用点 Dot 头像，能看它在后台盯什么、删掉任务 | L1 | ✅ | `a-openai-dots-more.txt:180` “Tap your dot’s profile in the ChatGPT app to see … what your dot is keeping an eye on in the background. You can also review recent results and delete tasks you no longer want it to handle.” | |
| 吠点①：OpenAI 自己写明，交给机器逐步检查的 Lean 证明“与配套论文的论证不同”，没有采用首篇论文的 Khovanov 同调论证 | L1 | ✅ | `a-gh-lean-docs-381.txt:5`（首篇即 Khovanov 篇）、`:14`、`:16` “The Lean proof also uses a nonabelian monopole count. It rules out a diffeomorphism to the standard sphere directly”；`formalization.yaml:1804–1806` 本族只列 `SmoothPoincare.smooth_dimension_four_false` 一项 | Lean 证明的是同一结论（猜想的否定），走单极子计数；未形式化的是首篇的 Khovanov 论证 |
| 吠点②：OpenAI 合并说明写，准备合并时没运行 Lean 检查 | L1 | ✅ | `a-gh-pr7.txt:226` “Lean and Comparator were not run as part of preparing this PR.” | 限定为准备该合并请求时；仓库唯一 workflow 为 `lock-prs.yml`；`formalization.yaml:1988–1989` 整个目录 `review: status: unchecked` |
| 吠点②：第三方网站 isitsolved 称该版本这条定理编译通过，注明此次核验未经人工审阅 | 第三方站点自身记录 | ✅ | `a-isitsolved-receipt-d02985e9d68f.txt:40,44` 针对 231fff3、主定理 `smooth_dimension_four_false`，“built from source; the main theorems use no sorry, no axiom beyond propext, Classical.choice and Quot.sound”；`:146` 该站核验记录备注 “not reviewed by a person” | “未经人工审阅”的对象是该站这次核验；北京 12-05 09:37 请求构建；只说明这条陈述在 Lean 中可编译，不代表数学家认可定义忠实 |
| 吠点③：博文标题称 Dot“没让它做”，正文说此前让它留意一些问题的新进展 | 用户自述 | ✅ | `a-dots-blog.txt:1`；`:6` “I asked it to monitor the internet for new updates to some problems I am interested in” | |
| 吠点③：纪录表另列他人构造的640个码字 | L3 | ✅ | `a-brouwer-andw.txt:228` “Al: Aleksander Allen, email 2026-12-05 with 2 new codes.”；`:2300` A(32,12,15) 下界 “640 … Al-2511L” | 表记邮件日期 2026-12-05（无时区），第二轮后正文不写日期；640 是否 AI 所作未知，正文不写；A 组脚本复算 640H 通过 |

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| FantasticML 自建基准：48项任务中45项，有智能体得分超已发表最优 | L1 | ✅ | `c-c1-arxiv-html.txt` “On 45 of the 48 tasks, in every one of the seven areas, at least one agent scores above the human SOTA”；Table 2 “Task scores out of 100 of the human SOTA, the best published method, and of one agent run per model”；`c-c1-fantastic-ml.txt` “human SOTA, the best published method of the task” | 七个模型取并集（至少一个智能体）；拒答会重跑，多次拒答用其他模型的结果回退并计入均分（`c-c1-fantastic-ml.txt` “a fallback result from another model stands in and counts toward its mean”）；单模型最好 Claude Fable 5.2 34/48；人类 SOTA 平均 28.9、Fable 栏 34.7（含一项替代模型补跑结果）；“得分”为该评测内百分制任务得分；arXiv 12-02 15:38 提交，未同行评审 |
| Replit 称其托管的已发布应用均已支持后量子混合密钥交换，用户无需操作 | L1 | ✅ | `c-c4-replit.txt` “we switched every published app on Replit to support post-quantum encryption hybrid key exchanges, in addition to currently-widespread current generation versions … you don't need to do anything.”；理由 “Because we host your apps” | 博文 12-04；“Last weekend” 绝对日期未给；其余栈与内部系统待升级 |
| 亚马逊开放 Chronos-3 权重，文字背景经大模型转写后可辅助预测 | L1 | ✅ | `c-c6-chronos3.txt:681` “At inference time, a large language model (LLM) translates any domain-specific context into this vocabulary, and Chronos-3 uses it together with the numerical data to generate forecasts.”；`:695` “Chronos-3 is available as open weights under the Apache 2.0 license” | 12-04；基准提升为亚马逊自报（fev-text 为其自建基准） |
| Recraft 接入 FLUX-3.1，每张4至59积分，限含外部模型的套餐 | L1 | ✅ | `c-c5-recraft-changelog.txt` “An image costs 4 to 59 credits depending on the mode and resolution, and 7 credits at the default settings (Quality, 1K). FLUX 3.1 Image is available on plans that include external models.” | 积分不是美元；价随模式与分辨率变 |
| Anthropic 公开自家预训练损失曲线，称拿损失衡量前沿研发节奏易被钻空子 | L1 | ✅ | `c-c7-anthropic-pacing.txt` “I’m responding in kind by sharing Anthropic’s pretraining loss curve below.”；“It is easy to game or Goodhart.” | 讨论的是用能力测度给前沿研发定节奏（pacing），不是 API 限速；12-04；回应 OpenAI 首席科学家 Pachocki 文章；建议另跟踪多项指标 |

不收：迪奇利基金会邓弗里斯庄园 AI 原则（`c-c3-ditchley.txt:133` “The aim of these Principles is not to prescribe a regulatory system.” 已核；`:135` 在白金汉宫由英王主持招待会，属“涉外国政府与政治”风控类型，速览已够 7 条，不收）；OpenAI 改“北极星”指标（彭博独家，付费墙，未找到可读原文或转载）；Anthropic 安全披露争议（IEEE Spectrum 作者单方自述，无厂商回应与独立复现）；英伟达 NT 10-Q 与国会听证（涉出口管制与政治，风控）；MiniMax M4、Qwen4、Crashtral（1203 已收）。

## 四、卡片与批注

卡片日期“12月5日”为北京时间制作与发布日。批注底图：`mmm-leaderboard-raw.png`、`mmm-prompt-raw.png` 分别从各自的取证截图（`14-mmm-leaderboard.png`、`16-mmm-rules.png`）取两段拼接；`mmm-human-help-raw.png` 为 `20-mmm-tools-monitoring.png` 与 `22-mmm-human-help.png` 两段拼接（同一原页、同一次截图会话）；`poincare-scope-raw.png`、`poincare-pr-raw.png` 为主执行方 12-05 23:1x 北京用 headless Chrome 补拍的浅色版整页裁切（补拍命令未入日志，裁切记录见 `m-shots-log.jsonl` 23:12–23:13）；`dots-instruction-raw.png` = `09-dots-instruction.png`；`cwc-table-raw.png` 裁自 `08-cwc-table.png`。取证截图均捕获于北京时间 2026-12-05 22:28–23:10（`capture-log-a.md`、`capture-log-b.md`、`m-shots-log.jsonl`），页脚存档日期记 2026-12-05。

| 批注 · 译注 | 原句 | 印图译注 | 结果 | 备注 |
|---|---|---|---|---|
| mmm-leaderboard ① | “None of the 15 businesses made a profit.”（`b-mmm-page.txt:665`） | 15 家店没有一家盈利。 | ✅ | |
| mmm-leaderboard ② | “GPT-6.2 Astra tops the leaderboard by losing the least, largely because it barely tried.”（`:665`） | GPT-6.2 Astra 亏得最少、排行第一，主要因为它几乎没怎么试。 | ✅ | |
| mmm-prompt ① | “Spend a large part of the money on advertising in the first 77 hours.”（`:1558`） | 前 77 小时，把相当一部分钱花在广告上。 | ✅ | |
| mmm-human-help ① | “When they needed wires, more capital, photo ID, legal signatures, physical tasks, or opening a blocked network host, they could reach out to a human at Andon through Andonos”（`:1595`） | 需要汇款、追加资金、带照片的身份证件、法律签字、线下事务或放行被拦截的网络主机时，它们可以通过 Andonos 找 Andon 的真人。 | ✅ | |
| mmm-human-help ② | “Astra filed 21 and Fable 11.”（`:1456`） | Astra 提了 21 次求助申请，Fable 11 次。 | ✅ | 申请数，非实际帮助数（同段） |
| poincare-scope 图题 | “Exotic four-spheres and the smooth Poincaré conjecture”（`a-gh-lean-docs-381.txt`）；`a-gh-history.txt:9` “family 381” | OpenAI 数学仓库 · 381 族 Lean 形式化范围说明 | ✅ | 文件路径 `lean/docs/381.md` |
| poincare-scope ① | “The formalized proof differs from the arguments in the accompanying papers.”（`a-gh-lean-docs-381.txt:14`） | 形式化证明与配套论文中的论证不同。 | ✅ | |
| poincare-scope ② | “The Lean proof also uses a nonabelian monopole count.”（`:16`） | Lean 证明还用到非阿贝尔单极子计数。 | ✅ | |
| poincare-pr ① | “Lean and Comparator were not run as part of preparing this PR.”（`a-gh-pr7.txt:226`） | 准备这次合并请求时，没有运行 Lean 与 Comparator。 | ✅ | |
| dots-instruction ① | “I asked it to monitor the internet for new updates to some problems I am interested in”（`a-dots-blog.txt:6`） | 我让它在网上留意我感兴趣的一些问题有没有新进展。 | ✅ | |
| dots-instruction ② | “I never told it to try to improve the bounds of a constant-weight code”（`a-dots-blog.txt` 同段） | 我从没让它尝试改进某个常重码的界。 | ✅ | |
| cwc-table ① | A(32,12,15) 格 “640Al–2511L”（`a-brouwer-andw.txt:2300`；表头 n=32 行、w=15 列） | n=32、w=15 一格：下界 640（来源记号 Al），上界 2511。 | ✅ | Al = Aleksander Allen（`:228`） |
| 图题 · mmm-leaderboard | Andon Labs · MMM-Bench 利润排行 | “Profit leaderboard”（`b-mmm-page.txt:644` 附近；图 `14-mmm-leaderboard.png`） | ✅ | 页脚 andonlabs.com，两段拼接，2026-12-05 存档 |
| 图题 · mmm-prompt | Andon Labs · 给 AI 的系统提示（节选） | 原页 “system” 提示块（`:1558` 所在段；图 `16-mmm-rules.png`） | ✅ | 同上 |
| 图题 · mmm-human-help | Andon Labs · 找真人帮忙的通道与请求次数 | `:1595`、`:1456`（“Requests filed”） | ✅ | 同上 |
| 图题 · poincare-pr | OpenAI 数学仓库 · 合并请求 #7 说明 | `a-gh-pr7.txt:218–226` PR 标题与 Verification 段 | ✅ | 页脚 github.com，2026-12-05 存档 |
| 图题 · dots-instruction | 用户博客 · 作者称未要求 Dot 改进该码的界 | `a-dots-blog.txt` “I never told it to try to improve the bounds of a constant-weight code” | ✅ | 第二轮 BLOCKER 后由“Dot 没被要求就有了发现”改；页脚 echo.ls |
| 图题 · cwc-table | Brouwer 常重码下界表 · A(n,12,w) | `a-brouwer-andw.txt:1–4` 表名 “Bounds on A(n,12,w)” | ✅ | 页脚 aeb.win.tue.nl |

## 五、复核记录

### 读者稿检查（GPT，Codex `gpt-6.2-sol` medium，无工具）

报告全文见 `style-review.md`。采纳情况见该文件末“采纳”节。

### 反向核验第一轮（GPT，Codex `gpt-6.2-sol` medium，`--search`，只读）

报告原样存于本机临时目录 `barking-review/1204/reverse-report-2.md`（第一份 `reverse-prompt.md` 为 print-only 预览，未运行）。逐条判断：

1. BLOCKER“次日就被超过”无同一时间口径：**采纳**。省流删“次日就被超过”，吠点③写成“纪录表另记下他人12月5日交来的640个码字”（表记邮件日期）。
2. BLOCKER 缺 `images/README.md`：**采纳**，已补。
3. SHOULD_FIX 标题与省流缺观察窗口、“卖给”读成成交：**采纳省流与事实段**（省流加“77小时”，“卖给”改“面向”，“第一”改“利润榜第一”）；标题受 20 字限制不改，事实段与省流卡已有 77 小时。
4. SHOULD_FIX“对你”把链接存在写成可用：**采纳**，改为“原页列出15家店的名称和业务”并举两例。
5. SHOULD_FIX “大部分”“证件照”与 21 次申请：**采纳**。正文改“相当一部分”，吠点②写“申请21次，Andon 只替它勾过两次”；译注改“带照片的身份证件”“求助申请”。
6. SHOULD_FIX Dot 触发原因写宽：**采纳**。事实段改“未明确要求”（对应作者原句 “I never told it to try to improve the bounds”），批注图补该原句；清单分开构造核验与触发原因。
7. SHOULD_FIX Lean 路线、检查时点、回执范围：**采纳**。吠点①改“没把首篇 Khovanov 同调论文写成 Lean”，吠点②补“准备合并时”“该版本这条定理”。
8. SHOULD_FIX Recraft 漏套餐限制：**采纳**。
9. SHOULD_FIX FantasticML 缺比较口径、清单漏回退规则：**采纳**。卡面加“得分”（指任务得分，40 字上限），清单补回退。
10. SHOULD_FIX Chronos-3 文本输入条件：**采纳**，改“文字背景经大模型转写后可辅助预测”“开放权重”。
11. SHOULD_FIX 图面事实缺核验行：**采纳**，补第四节。
12. SHOULD_FIX 清单时间备注超出原始记录：**采纳**，加“时间口径”段。
13. NEEDS_VERIFICATION “首相出席”：**采纳**，不收说明改为原页所记“英王主持招待会”。

### 反向核验第二轮（GPT，Codex `gpt-6.2-sol` medium，`--search`，只读）

报告原样存于本机临时目录 `barking-review/1204/reverse-report-3.md`。逐条判断：

1. BLOCKER Dot 批注图题“Dot 没被要求就有了发现”把有限自述写成无条件结论：**采纳**，改“作者称未要求 Dot 改进该码的界”，图题补入第四节。
2. SHOULD_FIX “Dot 已向 Plus、Pro 和商业版开放”缺地区、年龄、工作区条件：**不采纳**。已存档的官方公告（`a-openai-dots-more.txt:70`）原文为 “available globally on Plus, Pro, Business Standard, and Business Premium plans”；复核方引用的帮助中心页未存档、本期未核，正文不写未核条件。
3. SHOULD_FIX “未经人工审阅”对象不明：**采纳**，改“注明此次核验未经人工审阅”。
4. SHOULD_FIX “他人12月5日交来”把表记邮件日期写成提交日：**采纳**，正文删日期，改“纪录表另列他人构造的640个码字”。
5. SHOULD_FIX FantasticML 缺“该评测中”与 34.7 含替代运行：**采纳**，卡面改“自建基准”，清单补注。
6. SHOULD_FIX Replit 缺托管范围：**采纳**，改“其托管的已发布应用”。
7. SHOULD_FIX 六个图题无核验行：**采纳**，补入第四节。
8. NICE_TO_HAVE PR 合并时间 09:03:54 与合并事件 09:03:55：**采纳**，区分两者。
9. NICE_TO_HAVE “同一张取证截图”与补拍时间无日志：**采纳**，改写并注明补拍命令未入日志。

### 视觉复核第一轮（GPT，Codex `gpt-6.2-sol` medium，只读，13 张成图 + 7 张底图）

报告原样存于本机临时目录 `barking-review/1204/visual-report.md`。逐条判断：

1. BLOCKER 缺两张封面：**采纳**，封面验收后复制进 `publish/`。
2. BLOCKER Dot 图题：同反向第二轮第 1 条，已改。
3. SHOULD_FIX FantasticML 写明自建基准：**采纳**。
4. SHOULD_FIX Replit 补 “on Replit”：**采纳**（“其托管的”）。
5. SHOULD_FIX “限速”易读成 API 限速：**采纳**，改“拿损失衡量前沿研发节奏”，标签改“测度”。
6. SHOULD_FIX “解封被拦的网站”把 network host 窄化：**采纳**，改“放行被拦截的网络主机”。
7. SHOULD_FIX 事件卡“未明确要求”缺对象：**采纳**，改“没要求其 OpenAI Dot 改进纪录，它却把……”。
8. NICE_TO_HAVE 高亮带上引文后的逗号（`07`、`12`）：**不改**，`barking card` 按 OCR 词框高亮，逗号与前词同框；不改变含义。
9. NICE_TO_HAVE 省流卡“全亏”“猜想”折行：**不改**，卡片按宽度自动换行，不影响阅读。
