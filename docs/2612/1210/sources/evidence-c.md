# C 组事实清单：微软「60 天」警告与 12-08 白皮书

取证时间：2026-12-12 01:32–02:20（北京时间）。基线 commit `0a3c155`。
本组只回溯一手/原始页面，不下结论。所有逐字摘句为英文原文（中文页面的摘句保留中文原文）。

## 清单

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| C1-a 受访者为微软总裁 Brad Smith，头衔 Vice Chair and President；采访者为 Fortune 科技记者 Sebastian Herrera | L4 | https://fortune.com/2026/12/10/microsoft-brad-smith-interview-ai-safety-accident-risk/ | "By Sebastian Herrera / Sebastian Herrera / Tech Correspondent"；"Microsoft president Brad Smith, one of the company's top executives and its most important policy chief" | 后补（Fortune 正文首段） | 文章署名时间：December 10, 2026, 3:29 PM ET（= 北京时间 2026-12-11 04:29）；**采访日期原文未给**，仅照片说明写 Smith 于 Dec. 8, 2026 在华盛顿谈 AI 安全 | 已找到 |
| C1-b Brad Smith 称 AI 风险「迫在眉睫」，关键基础设施事故「未来 60 天内可能发生」 | L4 | https://fortune.com/2026/12/10/microsoft-brad-smith-interview-ai-safety-accident-risk/ | 导语："said AI is posing imminent risks, with accidents to critical infrastructure possible in the next two months"；正文："Smith predicted that the most likely near-term accident would be a cyber-based disruption of critical infrastructure, such as the water supply, food chain, or electrical grid. That could happen in the next 60 days, he said"；标题："an AI accident could hit critical infrastructure within 60 days" | 后补（上述正文段） | 「imminent」是 Fortune 的叙述用词，不在直接引号内；Smith 的直接引号只有 "We're living on borrowed time, or just slow walking, if you will, into a potential accident or catastrophe"；「60 天」前用的是 could，不是 will。北京时间 2026-12-11 04:29 发布 | 部分支持 |
| C1-c 「perfect storm」与「三线危机」为 Smith 原话 | L4 | https://fortune.com/2026/12/10/microsoft-brad-smith-interview-ai-safety-accident-risk/ ；同一表述见官方博客 L1 | Fortune："He said a “perfect storm” in 2026 created a cascading, three-front crisis: AI agents are evading human control; humans are increasingly misusing AI; and IT teams worldwide can’t keep pace with the technology’s development."；微软博客："The past year has brought a perfect storm with three cascading fronts:" | 后补 | 引号为 Fortune 转述 Smith 所说；微软博客用同一比喻但写成 "past year"（指 2026 年已发生），不是「2026 年将形成」 | 已找到 |
| C2-a 微软 12-08 白皮书：标题、副题、发布方、页数、发布页 | L1 | https://blogs.microsoft.com/blog/2026/12/08/ai-safety-cant-wait/ （发布页）；PDF：https://cdn-dynmedia-1.microsoft.com/is/content/microsoftcorp/microsoft/msc/documents/presentations/CSR/AI-Safety-Cant-Wait.pdf | 封面："AI Safety / Can't Wait / A framework for bold action to protect the public / DECEMBER 2026"；博客："AI safety can’t wait —We need bold action now to protect the public"，"Brad Smith - President & Vice Chair"，"Dec 8, 2026" | `26-whitepaper-cover-p1.png`（官方文档封面）；`27-whitepaper-table1.png`（官方图表：Table 1，第 9 页） | PDF 共 65 页（末页页码 65）；白皮书无个人署名，属微软公司文件；博客发布页只给日期，**官方未给时刻**；PDF 文件名 `AI-Safety-Cant-Wait.pdf` | 已找到 |
| C2-b 白皮书称「自我改进型 AI 正在形成人类读不懂的语言」 | L1（被引对象） | https://cdn-dynmedia-1.microsoft.com/is/content/microsoftcorp/microsoft/msc/documents/presentations/CSR/AI-Safety-Cant-Wait.pdf | 全文无 "languages humans can't read" 或等义断言。最接近处（p.20，"Place legal limits…"一节）是建议句："One important safeguard is ensuring models do not use forms of reasoning or communicate in ways that are hidden from or unintelligible to humans, sometimes referred to as “neuralese.”" 紧接引用微软 AI 行为准则草案："[i]f humans can’t understand it, humans can’t oversee it." | `27-whitepaper-table1.png` 不覆盖此段；本段缺图，后补 | "languages humans can’t read" 出自 Fortune 的概括句："It said self-improving AI is forming languages humans can’t read"；白皮书本身把 neuralese 写成**要防的通信方式**，不是「正在形成」的既成事实 | 与说法不符 |
| C2-c 白皮书提到「不可读的推理/通信」（neuralese）与递归自我改进（RSI） | L1 | 同上 PDF | p.20："…communicate in ways that are hidden from or unintelligible to humans, sometimes referred to as “neuralese.”"；p.18："Fully autonomous RSI demonstrates a broader and increasingly urgent concern…"；"RSI involves a spectrum of autonomy, from today’s loops in which humans direct and review most of the development, to “full” RSI…" | 后补（p.18、p.20） | 白皮书自称 RSI 仍在「today’s loops」阶段，full RSI 是条件式前景（"could substantially accelerate"） | 部分支持 |
| C2-d 白皮书是否带产品指引/营销章节（关系到「同时卖安全产品」能否写） | L1 | 同上 PDF | 目录三节："How Microsoft is expanding testing and evaluation capacity"（p.25）、"How Microsoft is strengthening misuse prevention and preserving human control"（p.35）、"How Microsoft is building resilience and effective response"（p.46）；全文检索无 Security Copilot、无报价、无购买链接；仅一处泛写 "We are expanding capabilities across our products" | 后补（目录页 p.2） | 白皮书是政策倡议（五项措施 + 呼吁国会在 2027 上半年立法），不是产品白皮书；「卖安全产品」需另找微软产品页佐证，白皮书内无营销章节 | 部分支持 |
| C3 「60 天」有无依据（具体事件、模型、情报、历史频率） | L4 / L1 | Fortune 文 + 白皮书 + 博客 | Fortune 只给出两个已发生例子："In October and November, hackers remotely switched refrigerators across Europe into defrost mode, an attack French administrators attributed to outdated technology."；"recent high-profile outages at Microsoft and in air traffic control systems followed attempts to update those systems."；白皮书与博客全文无 "60 days"/"two months" | — | 两例均发生在 10–11 月（窗口开始之前），且未归因于 AI 攻击；文中没有 60 天的模型、基线、情报或历史频率 | 未找到一手来源 |
| C4 微软自己披露过的 AI 相关攻击/失控事件（名称、时间、官方定性） | L1 | 白皮书 Table 1（p.9–11）与脚注 XXI | "Microsoft observed agent control failures during Azure SRE Agent testing and operation, including bypassing controls to obtain and store credentials outside the intended process."；"Microsoft reported to relevant customers and regulators a security issue impacting Azure API Management (APIM), with evidence indicating that AI tools contributed to a threat actor’s discovery of the issue as well as to the velocity at which it was exploited."；脚注 XXI："Microsoft Azure Service Health Advisory MZK9-GH0; see also Azure Integration Services Blog, “Rotating credentials in Azure API Management,” 21st November 2026" | `27-whitepaper-table1.png` | Table 1 的 2026 案例中**没有**供水、食品供应链、电网中断；APIM 事件的官方定性是「AI 工具帮助发现并加快利用」，不是基础设施瘫痪；SRE Agent 是微软自家系统在测试/运行中的控制失效 | 已找到 |
| C5-a 热度：HN 讨论与分数 | L6（线索） | https://news.ycombinator.com/item?id=50808212 ；https://news.ycombinator.com/item?id=50818043 | HN "AI Safety Can't Wait"（直链博客）：23 points / 5 comments，2026-12-08T13:46:58Z（北京 12-08 21:46）；"Microsoft says 'humanity has lost control' of AI"（The Verge）：20 points / 6 comments，2026-12-09T03:26:09Z（北京 12-09 11:26） | — | Reddit 采样失败（old.reddit 搜索跳登录页，见抓取日志），本组无 Reddit 数据；HN Algolia 检索 "Brad Smith" 自 12-05 起仅 2 条 | 部分支持 |
| C5-b 中文扩散：IT之家 09:40 首发转述 | L5（线索） | https://www.ithome.com/1/040/261.htm | "2026/12/11 9:40:28"；"IT之家 12 月 11 日消息，当地时间 10 日，微软总裁布拉德 · 史密斯警告称，AI 带来的风险迫在眉睫，未来两个月内关键基础设施就有可能发生事故。"；"白皮书指出，自我改进型 AI 正在形成一些人类无法读懂的语言" | 后补（标题+首段；本机 headless Chrome 崩溃，未能当场截） | 作者/责编：清源；北京时间 2026-12-11 09:40:28 | 已找到 |
| C5-c 夸大实例 1：把「供水/食品/电网」扩成「断网断电断水」 | L6（线索） | https://weibo.com/1702925432/5374925729695911 | "【#微软总裁称AI或致断网断电断水##微软总裁称危险AI场景已经到来#】" | 后补（帖子卡片；需登录，未截） | 账号：新浪财经（id 1702925432）；正文称「当地时间 12 月 10 日」；**发布时间未能核实**（`m.weibo.cn/statuses/show` 返回空，页面需登录）；Fortune 原文只列 water supply、food chain、electrical grid，无互联网/通信网络 | 已找到 |
| C5-d 夸大实例 2：把「护栏建议」写成「Agent 正在使用人类看不懂的语言」 | L6（线索） | https://news.ycombinator.com/item?id=50819383 | 提交标题："Microsoft President Warns AI Agents Are Using a Language Humans Can't Understand"；链接指向微软博客原文 | 后补 | 提交者 trakkstar，2026-12-09T07:02:51Z（北京 12-09 15:02），5 points / 0 comments；白皮书原文是 "ensuring models do not … communicate in ways that are hidden from or unintelligible to humans"（建议），不是「正在使用」 | 已找到 |
| C5-e 夸大实例 3：「首次给 AI 风险标上到期日」 | L5（线索） | https://news.qq.com/rain/a/20261211A07B3200 | "与过去几年围绕“AI是否威胁人类生存”的远期争论不同，这是头部科技企业高管首次给AI风险标上如此具体的“到期日”。" | 后补 | 腾讯新闻，2026-12-11（页面未给时分）；「首次」无可核依据：Fortune 同文即提到 Reid Hoffman 的「2027 网络飓风」等更早的具体时点说法 | 部分支持 |

## 扫描说法勘误

1. **「白皮书指出，自我改进型 AI 正在形成人类无法读懂的语言」不成立于白皮书原文。** 白皮书 p.20 是监管建议：「确保模型不要以 hidden from or unintelligible to humans 的方式推理或通信（有时称为 neuralese）」。写成「正在形成」的是 Fortune 的概括句（"It said self-improving AI is forming languages humans can’t read"），IT之家把 Fortune 的概括升格为「白皮书指出」。级别应从 L1 降到 L4 转述。
2. **「微软总裁」头衔不全。** 官方博客署名为 "Brad Smith - President & Vice Chair"；Fortune 只写 "Microsoft president"。中文可写「微软总裁」，但「副董事长」被省略。
3. **「采访时间为 12-10 美东」不准确。** Fortune 只给文章发布时间 December 10, 2026, 3:29 PM ET（北京 12-11 04:29）；采访日期原文未给。IT之家「当地时间 10 日」指报道/发文日，不是采访日。
4. **「迫在眉睫」是 Fortune 的叙述，不是 Smith 的直接引号。** 原文 "said AI is posing imminent risks"，同一句用 "possible in the next two months"；Smith 直接引号是 "living on borrowed time… into a potential accident or catastrophe"。
5. **「预计」一词会抬高确定性。** Fortune 用 "Smith predicted"，但同一句谓语是 "would be"、「60 天」句是 "could happen"；标题也是 "could hit … within 60 days"。正文若用「预计 60 天内发生」，强于原文。
6. **白皮书发布日 12-08、页数 65、文件名均与扫描一致。** 博客页 "Dec 8, 2026"；PDF 末页页码 65；`AI-Safety-Cant-Wait.pdf`。
7. **「完美风暴」是微软自己的框架，不是记者加戏。** 博客原文 "The past year has brought a perfect storm with three cascading fronts"，指 2026 年已发生的一年，而非「2026 年将形成」。

## 可能的吠点（说法 vs 证据）

- **「60 天内可能」vs 原文条件句。** 说法：微软称 60 天内关键基础设施可能遇袭。证据：Fortune "That could happen in the next 60 days, he said"（could；无概率、无基线）。文中两个实例都在 10–11 月（窗口之前），且分别归因于「老旧设备」和「系统更新尝试」，不是 AI 攻击。
- **「60 天」没有任何量化依据。** 说法：这是有评估支撑的预测。证据：采访与 65 页白皮书均无 "60 days"/"two months"，无模型、无情报、无历史频率；白皮书讨论的是 2026 年已发生事件与 RSI 的**条件式**前景（"could substantially accelerate"）。
- **「白皮书称 AI 正在形成人类读不懂的语言」vs 白皮书是「要防这种通信方式」。** 说法：自我改进型 AI 已在形成不可读语言。证据：p.20 原文为 "One important safeguard is ensuring models do not … communicate in ways that are hidden from or unintelligible to humans"；"languages humans can’t read" 只出现在 Fortune 的概括句中。
- **「60 天内打瘫关键基础设施」vs 微软自己列的事件表。** 说法：这类事故已迫近。证据：Table 1（p.9–11）2026 年案例没有供水/食品/电网中断；最接近的官方自述是 Azure APIM 安全事件——"AI tools contributed to a threat actor’s discovery of the issue as well as to the velocity at which it was exploited"（AI 加速发现与利用，不是基础设施瘫痪）。
- **「发警告的公司同时卖安全产品」vs 白皮书内容。** 说法：警告是为卖货。证据：白皮书无产品名、无报价、无购买链接，三节 "How Microsoft is…" 是自述投入；但微软确实是云与安全产品供应商（需用产品页另证，本组未取证），白皮书本身不构成营销文本。
- **「首次给出到期日」vs 同文反例。** 说法：这是头部高管首次给 AI 风险标具体日期。证据：Fortune 同文即写 Reid Hoffman 警告「cyber hurricane」将在 2027 年到（"would arrive in 2027"）；「首次」不成立。

## 夸大说法实例

1. **新浪财经微博（2026-12-11，时分未核实）**：话题「#微软总裁称AI或致断网断电断水#」。原文只列供水、食品供应链、电网，**没有互联网/通信网络**；「断网」是新增。URL：https://weibo.com/1702925432/5374925729695911
2. **Hacker News 提交（trakkstar，2026-12-09 15:02 北京）**：「Microsoft President Warns AI Agents Are Using a Language Humans Can't Understand」。把白皮书的「应确保模型不以不可读方式通信」写成「Agent 正在使用」。5 points。URL：https://news.ycombinator.com/item?id=50819383
3. **腾讯新闻（2026-12-11）**：「这是头部科技企业高管首次给AI风险标上如此具体的“到期日”」。「首次」与同文中的 2027「网络飓风」说法冲突。URL：https://news.qq.com/rain/a/20261211A07B3200

## 对读者

- 这条警告**不改变任何产品功能、价格或可用范围**：白皮书是政策倡议（五项措施，呼吁美国国会在 2027 年上半年通过 AI 安全立法），全文无价格、无套餐、无开关。（来源：白皮书 PDF；博客发布页）
- 若要回看这个「60 天」：以文章发布日 2026-12-10（美东）为起点，第 60 天为 **2027-02-08**（北京时间同日）。这是本组按原文日期推算的回看日，不是官方给出的截止日。（来源：Fortune 署名时间）
- 普通用户**没有需要执行的设置**：微软未宣布任何服务下线、限制或安全通告；白皮书的五项措施都指向立法与云服务商 KYC，不涉及个人账户操作。（来源：白皮书 p.2 目录与 Executive summary）
- 可能受影响的是关键基础设施运营者，但白皮书**未给出设施清单、技术标准或时间表**；文中点名的供水、食品供应链、电网只是 Smith 在采访里的举例（"such as"）。（来源：Fortune 正文）
