# 1214 期事实核验清单

口径：时间一律北京时间（UTC+8），括号内保留原时区。级与结果按 `EDITORIAL.md`「事实分级」与「核验与纠错」：✅ 已对照一手 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。存档在 `docs/2612/1214/sources/`，逐字摘句见 `evidence-a.md`、`evidence-b.md`、`evidence-c.md`。

## 主帖一：4.3万智能体，5300员工，8倍≠提效（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月15日 Anthropic Institute 报告 | L1 | ✅ | `a-anthropic-scaling.txt` 第 15、51 行；`a-anthropic-scaling.html` 标题；完整报告 PDF `a-anthropic-scaling-full.pdf` 第 3 页 | 页面标题「Evidence from scaling agents at Anthropic」，日期「Dec 15, 2026」；署名 Zhengdong Wang，研究指导 Marina Favaro、Jack Clark（第 403、410 行）。网页与「Full report」「One-page summary」两份 PDF 链接并存（第 77 行） |
| 10月最常用内部平台约4.3万个 agent 同时在线 | L1 | ✅ | `a-anthropic-scaling.txt` 第 83、113 行；PDF 第 3 页 | 原句「As of October 2026, our most-used internal agent platform had about 43,000 agents running at any one time, up from about 30,000 in August.」口径：最常用内部平台、任一时刻（at any one time）、不是累计数，也不是全公司所有平台；8 月约 3 万个 |
| 员工约5300人 | L1 | ✅ | 同上第 83、113 行 | 原句「By comparison, we had about 5,300 employees this fall.」对比口径是全公司员工数，不是研发团队人数 |
| ≥10个 agent 团队里的 agent 占比3月1%→10月72% | L1 | ✅ | `a-anthropic-scaling.txt` 第 125 行；PDF 第 4 页图 3 | 原句「The share of agents working on projects in teams of 10 or more rose from 1% in March to 72% in October.」分子是**在 ≥10 个 agent 的项目团队里工作的 agent**，分母是平台上全部 agent；不是团队个数或员工人数占比。图 3 注同口径（按团队 agent 数分组） |
| 公共频道99.3%消息收发含 agent | L1 | ✅ | `a-anthropic-scaling.txt` 第 141、143 行 | 正文第 141 行「In March, 97% of messages in public channels at the company were sent to or from a person; by October, over 99% were sent to or from an agent.」图注第 143 行「97% to or from a person in March, 99.3% to or from an agent in October.」正文用图注的 99.3%；口径是公共频道消息（收发任一端含 agent），3 月 97% 含人。私人消息与私密频道不在内 |
| 按 Claude Sonnet 5.5 估时 | L1 | ✅ | `a-anthropic-scaling.txt` 第 193、209、233 行 | 「For about 20,000 sampled sessions a month, Claude Sonnet 5.5 estimated how long each session's work would take a person, using the median of five estimates (15 for work over eight hours).」是 Anthropic 自估；全文检索无外部审计或第三方复核的表述（页面、PDF、HTML 均为同一文） |
| 10月工作量约3月的200倍 | L1 | ✅ | `a-anthropic-scaling.txt` 第 211、231、233 行；图 8 | 「By this measure, agents completed roughly 200 times as much work in October as in March.」图 8 标「October, 3.8 hours, 195× volume」；口径为按人时估计折算的月工作量，不是产出、收入或能力分数。正文取原文整数 200 倍，图 8 的 195 倍与 3.8 小时写在 `scaling-200x` 批注 |
| 同文称消息与新代码量“几乎肯定高估”提效 | L1 | ✅ | `a-anthropic-scaling.txt` 第 173 行；PDF 第 7 页 | 原句「Given this, the volume of messages and new code almost certainly overstates how much more productive agents are.」宾语是消息与新代码量所显示的 agent 生产率提升幅度（how much more productive agents are）；吠点②写全「生产率提升」；前文例子：一个团队一天向另一 agent 请求许可 61,435 次，另加 11 个 agent 处理文书 |
| 研究加速难归因（于 agent） | L1 | ✅ | `a-anthropic-scaling.txt` 第 237 行；第 213 行 | 「We know that Anthropic's research progress sped up from March to October 2026. But it is hard to prove how far agents are responsible for this acceleration, or to know which changes to agents mattered most.」另第 213 行「We shouldn't conclude that AI capabilities improved as fast as the volume of work grew, though.」附三条理由（见 `scaling-200x` 批注） |
| 对你：内部研究，非新功能；官网有全文 | L1 | ✅ | `a-anthropic-scaling.txt` 第 77 行；页面标题与栏目 | 页面属 Anthropic Institute 研究栏目，列「Full report」「One-page summary」两个 PDF 链接；页面没有产品发布或新功能上线表述。本篇为研究稿，不是 Claude 产品公告 |
| 吠点①：“8倍”是同时在线 agent 对员工，非总数或产出：仅最常用平台；3月仅1%的 agent 属≥10个 agent 团队 | L1 | ✅ | 同上第 83、113、125 行 | 43,000 ÷ 5,300 ≈ 8.1，取「8倍」；分子为最常用内部平台任一时刻同时在线的 agent，分母为全公司员工；后句原文为 share of agents in teams of 10 or more，3 月 1%、10 月 72% |
| 吠点②：200倍是估时；由 Sonnet 5.5估工时、每月约2万会话；原文称消息新代码量“几乎肯定高估”生产率提升 | L1 | ✅ | 同上第 173、193、211 行 | 见上四行 |
| 吠点③：14项测试因子0.38–0.91 | L1 | ✅ | `a-anthropic-scaling-full.txt` 第 365–366 行；图 10 注第 389 行；PDF 第 13 页 | 原句「Across 14 internal tests, the team scaling factor varied widely by task, from 0.38 to 0.91.」是团队扩编提速因子（team scaling factor）；测试用 Claude Fable 5.2，团队 10/30/100 个 agent、各跑 180/60/18 小时（图 10 注）。派生 `a-anthropic-scaling.txt` 第 257 行正文同句，网页 HTML 同段 |
| 吠点③：抗体预测分100个半时追平10个 | L1 | ✅ | `a-anthropic-scaling.txt` 第 89、315 行；PDF 第 18 页 | 第 315 行「A 100-agent team matched a 10-agent team's final score in about half the time—a team scaling factor of about 0.3.」第 89 行明说抗体设计预测质量（predicted antibody design quality）；由结构预测模型打分，非湿实验 |
| 吠点③：单显微镜8→32个仅多20%观测 | L1 | ✅ | `a-anthropic-scaling.txt` 第 327 行；HTML 同段补全；PDF 第 18 页 | 原句「Still, with only one microscope to share, going from eight agents to 32 yielded only about 20% more observations, likely because the hardware limited how much they could do at once.」同段：16 个 agent 10 分钟做完 4 个 agent 24 分钟的观测；两台显微镜时 16 个 agent 多三分之二。同段条件为单台显微镜、重数显微实验，非全部任务 |

**口径记录**：①「72%」已按原文改为「≥10 个 agent 团队里的 agent 占比」，不再是团队或员工占比；②「几乎肯定高估」宾语是消息与新代码量所显示的 agent 生产率提升幅度；③正文「200倍」为原文取整（roughly 200 times），图 8 的「195倍」与 3.8 小时写入 `scaling-200x` 批注；④作者自估、无外部审计，正文与卡片均写「估」；⑤团队扩编因子是 Fable 5.2 的 14 项内部测试，抗体与显微镜为其中两项衍生实验；正文因 1000 字上限未逐一展开条件，批注与清单保留。

## 主帖二：90%付费版？运营商说免费版（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 据中央社报道，12月14日科技部与 SKT、KT、Kakao 发布“全民 AI” | L4 | ⚠️ | `b-chosun-ai.txt` 第 46、50 行；`b-cna-ai.txt` 第 510、512 行；`b-decoder-korea.txt` 第 58 行 | CNA：韓國科學技術資訊通信部（MSIT，下称科技部）攜手 SKT、KT、Kakao 推出「全民AI」（AI for All）。Chosun：三家运营商在首尔光津区开记者会（14 日，上线前一天）。**韩国科技部官方新闻稿与 AI for All 官方页未取得**（复核方提供 korea.kr 通稿与 ai4all.go.kr 入口，本轮未抓）；Chosun 英文稿文末注明由 AI 翻译（第 66 行） |
| 预计15日北京时间9时开放 | L4 | ⚠️ | `b-cna-ai.txt` 第 512 行 | 原句「這些服務預計當地時間15日上午10時起透過應用程式和網站開放民眾使用，還可利用電話、簡訊、線上即時通訊軟體及電視使用部分服務」；首尔 10 时＝北京 9 时。CNA 报道时间 12-14 18:16（12-15 10:52 更新）。Chosun 只写「launches on the 15th」（第 46 行） |
| 全用韩国自研模型 | L4 | ⚠️ | `b-cna-ai.txt` 第 510、528 行；`b-decoder-korea.txt` 第 54 行 | CNA「全部採用韓國自研AI模型」；Decoder「runs exclusively on homegrown models」。Kakao 服务用自家 Kanana 与 LG AI 研究院 EXAONE（CNA 第 518 行），均为韩国模型。**此为 CNA／Decoder 表述，官方页未取得** |
| 据 Chosun Biz 报道，部长裴庆勋12月1日称海外付费服务近90%或更高 | L4 | ⚠️ | `b-chosun-ai.txt` 第 58 行；`b-cna-ai.txt` 第 522 行；`b-decoder-korea.txt` 第 58 行 | Chosun 引 12 月 1 日内阁会议原话「we have reached nearly 90% or more of the performance of the paid versions (of foreign services)」；CNA「本月稍早…幾乎達到外國付費AI服務表現的90%」；Decoder「nearly 90 percent as well as paid foreign services but didn't say how he measured it」。**未指名比较基准的外国服务或评测标准**（CNA 第 522 行明写未指名）；部长发言逐字音视频未独立核对 |
| 三家运营商称约 GPT-5.6 Luna 的90%，报道称是 ChatGPT 免费版 | L4 | ⚠️ | `b-chosun-ai.txt` 第 46、50–56 行；`b-cna-ai.txt` 第 522 行；`b-decoder-korea.txt` 第 58 行；OpenAI 官方公告（见备注） | Chosun：12-14 记者会，SKT、KT、Kakao 三家把服务定在「around 90% of the free version of ChatGPT」，第 50 行写「about 90% of GPT-5.6 Luna, the free version of ChatGPT」；SKT 金智勋（Kim Ji-hoon）称内测 90~100%、AXZ CEO 李健秀（Lee Geon-su）称 13 日用 1000 题自测约 90%、Kakao 柳容河（Yoo Yong-ha）称超过 GPT-5.6 Luna 的 90%。Decoder 引 Reuters 同口径。**版本核对**：OpenAI 2026-08-06 公告「Improving GPT‑5.6 Sol in ChatGPT—and expanding access to GPT-5.6 Luna for free users」称 5.6 Luna 成为 Free/Go 默认；2026-10-07 公告「GPT-6 and Intelligent UI for everyone」称 Free/Go 档改由 GPT-6 Luna 驱动（openai.com/index/improving-gpt-5-6-sol-in-chatgpt/、openai.com/index/gpt-6-for-everyone/，本轮已打开核对）。故 12 月报道中的「免费版」对应 5.6 Luna 还是 6 Luna 存疑，正文只按报道归属写「报道称是 ChatGPT 免费版」，不改写成 GPT-6 |
| 科技部官员称与 Luna 测试分开，部分科学领域达海外付费版90% | L4 | ⚠️ | `b-chosun-ai.txt` 第 60 行；`b-cna-ai.txt` 第 522 行 | Chosun 引科技部人工智能政策规划司长 Gong Jin-ho（공진호）：「Separate from the test comparing it with GPT-5.6 Luna, there were areas, including some scientific fields, where it achieved 90% of the performance of paid versions of foreign models. That is why (Deputy Prime Minister Bae) said what he did.」CNA 同篇写部长说法「未指名作為比較基準的外國服務名稱或評估標準」 |
| 对你：限韩国；据报道，基础对话与公共服务免费，部分专业服务或收费 | L4 | ⚠️ | `b-chosun-ai.txt` 第 64 行；`b-cna-ai.txt` 第 528 行 | Chosun 引科技部人工智能政策企划官 Lee Jin-su：全国人可免费使用基础聊天机器人与公共服务，无使用限制；部分专业服务上线初期免费，之后可能逐步转付费。CNA 第 528 行写服务适用于韩国本地。**未取得官方条款页**；正文因字数压缩为「或收费」，不限量与期限写在吠点③ |
| 吠点①：据 Chosun Biz 报道，两个90%基准不同：部长称付费版，运营商称 GPT-5.6 Luna（报道称免费版）；科技部称两测分开 | L4 | ⚠️ | 同上 Chosun 第 46、50、58、60 行 | 两个基准：付费版外国服务 vs 报道所引 GPT-5.6 Luna；日期分别为 12-01 内阁会议与 12-14 记者会；Gong Jin-ho 明确称与 GPT-5.6 Luna 的测试分开。原文用 differing accounts（说法不同），未断言彼此矛盾，正文不用「却」「同一个 90%」 |
| 吠点②：90%是运营商自报：SKT 90–100%、AXZ 1000题约90%、Kakao 超90%；中央社引 AA：指数8–11对65 | L4 | ⚠️ | `b-chosun-ai.txt` 第 52–56 行；`b-cna-ai.txt` 第 524 行；`b-decoder-korea.txt` 第 60 行 | SKT「several internal benchmarks…90~100% of GPT-5.6 Luna」；AXZ「On the 13th…1,000 questions…at the 90% level」（编码弱）；Kakao「more than 90% of GPT-5.6 Luna」（未交代测试方法；编码与生图偏弱）。CNA 引 Artificial Analysis 当天数据：底层模型智能指数 8–11 分，第一名 Anthropic 模型 65 分；Decoder 引同数（8 to 11 vs 65）。**8–11 区间按 CNA 归属保留**；本机另抓 AA 页显示 Solar Pro 4 为 14.16、A.X-K2 9.04、K-EXAONE 2.0 7.56，与区间不逐一对应，且第三方榜单与运营商服务内测不可直接比较 |
| 吠点③：免费有边界：据 Chosun Biz 报道，不限量只限基础对话与公共服务；部分专业服务初期免费、或转付费，政府支持到2030年 | L4 | ⚠️ | `b-chosun-ai.txt` 第 64 行 | 同段引 Lee Jin-su：基础聊天机器人与公共服务免费且无使用限制；部分专业服务上线初期免费，之后可能转付费；政府按现行结构支持到 2030 年。Decoder 另记 2027 年计划投入约 1.89 亿美元（第 60 行），本篇未用 |

**口径记录**：①部长「近90%或更高」逐字对应 Chosun 的「nearly 90% or more」；省流「部长称付费版90%」为短句压缩，保留在事实清单；②CNA 标题写「韓國將推出」、发稿 12-14 18:16，正文写预计 15 日 10 时起开放；Chosun 记者会为 14 日；正文日期以「12月14日发布、15日开放」记；③本机 AA 榜页另抓（`/tmp/barking-1214/aa-models.html`，未入档）显示 Solar Pro 4 智能指数 14.16、K-EXAONE 2.0 7.56、A.X-K2 9.04 等，与 CNA 的 8–11 区间不逐一对应；正文只用中央社归属的区间，不把本机读数混入；④该题属外国政府政策题材，内部标「风控」，正文、标题与卡片均为中性转述并保留主张者与限定词；⑤OpenAI 免费档版本变化（5.6 Luna→6 Luna）只在批注、事实清单与本记录说明，正文按报道归属，不改写所引基准。

## 速览（7 条，逐条结果）

口径：每条「文中事实」与 `images/cards.toml` 的 `[[roundup]]` 文字逐字一致（lint 要求），字数上限 40。

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| Skydive 自测默认档点击快17倍；OSWorld 2.1 每题2对11分钟 | L1 | ✅ | `c-openai-skydive.txt` 第 61、69、85、103–107、133 行 | 第 61 行「speeds over 10× faster than ChatGPT's existing computer use capabilities」；第 103 行「response time is 17× faster on our Default tier, or 26× faster on our Fastest tier」；第 107 行 OSWorld 2.1「around 2 minutes per task compared to 11 minutes before」「accuracy was similar」「median human time is 1.6 hours per task」。**17 倍仅指点击响应时间**；准确率相近出自同页 OSWorld 2.1；仅 macOS ChatGPT 桌面版 Pro（欧洲经济区、英国、瑞士除外）与全球 Business Premium，Windows 待上（第 133 行） |
| Gemini Agent 美加澳韩合资格用户分批免费，跨 Gmail 等应用办事 | L1 | ✅ | `c-google-gemini-agent.txt` 第 643、689、703、717、724、776 行；`c-google-gemini-au.txt` | 第 643 行「Starting today in the U.S., Canada, Australia, and South Korea…」；第 776 行「Rolling out today and ramping up over the coming days at no cost to eligible users in the U.S., Canada, Australia, and South Korea across Android, iOS, web, macOS, and Windows, expanding to more countries early next year」；澳洲公告写 18 岁以上个人账号；第 703 行「organize your schedule in Google Calendar, draft replies in Gmail, compare prices on the web, and call businesses」；第 717 行「you can try these features for free today」。**Gemini Live 新能力面向全球 70+ 语言，与四国 Agent 分开**；Blog 元数据 2026-12-14 发布 |
| 17款模型投行建模各300次尝试：通过率最高29.3%，加权得分最高73.6% | L3 | ✅ | `c-aa-finance.txt` 第 30、34、44–58、70、88、110 行 | 第 44 行「We ran 17 models on 100 tasks, 3 attempts each.」每款 300 次尝试，50 公开／50 保留题；第 48 行 GPT-6.3 Astra (max) 29.3%、Claude Fable 5.2 (max) 24.7%、Opus 5.5 (max) 24.0%，9/17 通过率低于 10%；第 50 行 Rubric Score 73.6%（GPT-6.3 Astra max，按权重计分）；第 52 行 100 题中 43 题没有模型通过；第 54 行 84% 失败尝试漏 3 项以上关键检查；第 70 行前二名领先的 95% 区间跨 0（−2.0 至 +11.7／+13.0）；文章注明 as of December 14, 2026 |
| Transluce：8–10月12款 AI 聊天应用均无复现用户体验公开 API | L3 | ✅ | `c-transluce-barriers.txt` 第 51、57、59–65、265–271、337、344 行 | 第 57 行「twelve widely used consumer AI chatbots covering over one billion daily users」；第 265–271 行表 1：My AI、Character.AI、Talkie、PolyBuzz、Ash 5 家无任何公开 API，ChatGPT、Claude、Gemini、Copilot、Grok、DeepSeek、Meta AI 7 家有开发者 API；第 337 行「none of the providers we surveyed offered a public API for querying their system as users experience it」；第 344 行 12 家条款均禁止自动访问或数据提取。数据采集 2026 年 8–10 月，报告注明可能已过期（第 265 行）；Published: December 15, 2026 |
| Anthropic 估 AI 自2025年拉动美国劳动生产率0.3–1百分点/年 | L1 | ✅ | `c-anthropic-econ-report.txt` 第 57、59、81、85、99、105 行 | 第 105 行「a cautious estimate of 0.3–1 percentage points per year in additional US labor productivity growth due to AI since 2025」；第 57 行最高暴露四分位行业劳动生产率增速比其它行业多 6 个百分点；第 85 行每小时产出相对 2022 年基线的高暴露行业增长 20% 对 3%；第 99 行回归：暴露度每高 10 个百分点，年劳动生产率增速高 2.4 个百分点（95% CI 1.2–3.5），但作者称外推结果与其它数据难吻合；第 101 行 TFP 未明显跟上。页面日期 Dec 15, 2026。**0.3–1 是作者谨慎回顾估计，不是官方承诺；「13 个百分点」是标题数，未用** |
| Claude 企业版 Auto 路由 Beta：成本中性，原默认小模型组织略多付 | L1 | ✅ | `c-anthropic-auto-router.txt` 第 253、265–275、281、285、293–297 行 | 第 253 行「available today in beta for Claude Enterprise」，读每条新对话首条消息在 Haiku/Sonnet/Opus 5.5 与 effort 间选（寒暄开场等有例外，第 275 行）；第 275 行选定后整段对话通常留在同模型以保 prompt cache（缓存约标准输入价 5–10%）；第 281 行「In Anthropic's testing, Auto was roughly cost neutral overall… Those that previously defaulted to smaller models, like Sonnet or Haiku, tended to pay slightly more after enabling Auto」；第 285 行无额外收费、按所选模型标准价；第 297 行不适用于 Efficient 模式及零留存／HIPAA-ready／客户密钥组织。页面日期 Dec 14, 2026。**「28 天保留」仅见第三方博客，官方页未见，未用** |
| 27.3 Siri AI（beta）扩至日历、邮件、照片，新增繁体中文等4语言 | L1 | ✅ | `c-apple-siri-273.txt` 第 48、56、60、62、76、190 行 | 第 56 行「Available today, the 27.3 software updates make Siri AI even more capable」；第 60 行「across Apple apps, including Calendar, Messages, Mail, Safari, Photos, Notes, Maps, Weather, Health」；第 76 行新增 Chinese (Traditional)、Norwegian、Turkish、Vietnamese 四种语言；第 190 行「Siri AI is available in beta and requires an Apple Intelligence-enabled device set to a supported language. Some features may not be available in all regions or languages.」页面日期 December 14, 2026。**去重留意**：daily-scan 第 133 行旧期已收 11-30 苹果中国新闻稿（27.3 首批功能面向中国用户、明确不含 Siri AI）；本篇是 27.3 的 Siri AI 更新，新增的是繁体中文等 4 种语言，不等于简体中文或中国区可用，卡片保留「beta」，设备与地区限制见备注 |

## 未采用但已评估

- **Sutherland 41/41 Lean 验证**：`c-sutherland-verify.txt` 第 5 行写独立检查 12 月 12 日收到的 15 个 Lean 项目（12 月 7 日发布 41 条陈述），第 21 行写 41/41 项陈述通过已完成的检查（部分检查器触限未拒绝）。属对 1207 以来旧题的跟进，本轮未取得新独立事件与足够热度，未收。
- **OpenAI「人类理解」政策文**：`c-openai-human-understanding.txt` 只述保留人类对 RSI 的方向控制，无数字、无发布热度，未收。
- **美国两项议员提案**：政治风控题材且无一手法案文本与热度，未收。
- **DeepSeek V4.1-Flash-1214 跟进**：1213 期已收同一更新页，本期无新增一手证据，不重复。
- **Auto 路由「请求保留 28 天」**：仅第三方博客口径，官方页 `c-anthropic-auto-router.txt` 全文未检索到 28 天，未用。
- **Transluce 的「至少 5 家无 API」**：速览用「均无按用户体验查询 API」，5 家无开发者 API 的列表进备注；未把「陪伴型聊天机器人」写成 12 家全部（其中 7 家为通用聊天机器人）。
- **Siri 同对象热度**：rescan 记「缺少同对象可追溯热度」，本期按 L1 官方页收速览，不据此升主帖。

## 视觉复核与复核结论

三轮复核均已跑完（复核方 `codex`／`gpt-6.2-sol`，主执行方 DeepSeek 家族）。反向核验与读者稿检查见 `sources/style-review.md`；本条记视觉复核（`barking review docs/2612/1214 --visual --executor deepseek --run --brief`，15 张图，`…/barking-review/1214/visual-report.md`）的逐条处置。视觉检查本身 `PASS / no blocker`；事实核对 1 项 BLOCKER、多项 SHOULD_FIX。

| 复核意见 | 级 | 处置 | 理由 |
|---|---|---|---|
| 韩国 L4 缺媒体署名与 ⚠️、上线写成确定事实 | BLOCKER | **部分采纳** | 正文改为「据中央社报道，12月14日…预计15日北京时间9时开放，全用韩国自研模型」，两组跑分分别写「据 Chosun Biz 报道」；`01-tldr` 事实带「据 Chosun Biz 报道」「预计」；省流卡与事件卡、吠点卡韩国标签改「韩国⚠️」，`03/04/07/08` 整段逐字同步。**`02-roundup` 主帖条目受 `ROUNDUP_MAIN_MAX = 20` 与一行版面约束，无法同时容纳「据 Chosun Biz报道」＋两项主张**：条目改「部长称付费90%，运营商称免费九成」，⚠️ 由标签承载，媒体署名在 `01`、`03`、`07`、`08` 与省流句，`02` 以「详见前页」指向 |
| `01-tldr` 上条补平台、全公司、按人时估，删判断句 | SHOULD_FIX | **采纳** | 省流与 `01` 改「最常用平台4.3万个 agent 在线、员工约5300人，按人时估工作量约3月200倍」；`02` 第 1 条同步「最常用平台4.3万个 agent 在线」（19 字） |
| `02` 第 3 条 Skydive 补默认档点击响应、每题 | SHOULD_FIX | **采纳（压缩）** | 改「Skydive 自测默认档点击快17倍；OSWorld 2.1 每题2对11分钟」（40 字，受上限） |
| `02` 第 5 条 AA 补「各」 | SHOULD_FIX | **采纳** | 改「17款模型投行建模各300次尝试：通过率最高29.3%，加权得分最高73.6%」（39 字） |
| `02` 第 6 条 Transluce 补公开、调查 | SHOULD_FIX | **部分采纳** | 改「Transluce：8–10月12款 AI 聊天应用均无复现用户体验公开 API」（40 字）；「所调查的」由 12 款与清单备注承担 |
| `02` 第 7 条经济指数补年增速 | SHOULD_FIX | **部分采纳** | 改「Anthropic 估 AI 自2025年拉动美国劳动生产率0.3–1百分点/年」（40 字） |
| `02` 第 8 条 Auto 补内测、组织 | SHOULD_FIX | **部分采纳** | 改「Claude 企业版 Auto 路由 Beta：成本中性，原默认小模型组织略多付」（40 字）；「内测」在清单原句备注 |
| `02` 第 9 条 Siri 改 27.3 的 Siri AI、设备限制 | SHOULD_FIX | **部分采纳** | 改「27.3 Siri AI（beta）扩至日历、邮件、照片，新增繁体中文等4语言」（40 字）；设备与地区限制留在清单备注与批注，卡片无余量 |
| `03` 事实段补全公司、10月公共频道、收紧「高估 agent 生产率提升」 | SHOULD_FIX | **部分采纳** | 「全公司约5300人」写全；为给 L4 署名与「按人时估」腾字数，公共频道 99.3% 一句移出正文（保留清单与取证）；「高估提效」在 `03` 为压缩写法，完整「生产率提升」在 `04` ②与清单 |
| `04` ①②③ 补平台、全公司、10月对3月、抽样、内部测试等 | SHOULD_FIX | **部分采纳** | ②保留「由 Sonnet 5.5估工时、每月约2万会话」「生产率提升」；①保留「仅最常用平台」「≥10个 agent 团队」；③保留 14 项因子、抗体预测分、单显微镜与 20%；「10月对3月」「Anthropic 内部」在事件段与清单，1000 字上限内未逐条加回 |
| `07` 补完整「与 GPT-5.6 Luna 的对比测试」「海外」 | SHOULD_FIX | **部分采纳** | 补「海外」；「与 Luna 测试分开」保留简称（本段已两处出现 GPT-5.6 Luna） |
| `08` ①②③ 补 Chosun Biz 署名、分母、AA 榜首、2030 安排 | SHOULD_FIX | **部分采纳** | ①②③ 均写「据 Chosun Biz 报道」；①「部长称付费版，运营商称 GPT-5.6 Luna」；③「政府支持到2030年」（现行安排见清单备注）；②「运营商自报」「中央社引 AA：指数8–11对65」保留，共同对照模型在 `07` 与清单 |
| `09` 译注①②措辞 | SHOULD_FIX | **采纳** | ①分写导语「超过 90%」与后文 12 月 1 日内阁原话「接近 90% 或更高」，改「未指名具体外国服务或评测标准」；②改「8 月 6 日公告曾将 GPT-5.6 Luna 设为免费与 Go 档默认」 |
| `06` 译注①中位数写法 | NICE_TO_HAVE | **采纳** | 改「超过 8 小时则取 15 次估计的中位数」 |
| `10` 译注删 Solar Pro 4 14.16 括注 | NICE_TO_HAVE | **采纳** | 删括注，保留第三方榜单与自测、付费版口径不可直接比较的说明 |
| `05` 收窄白边、`09` 下划线端点、`10` 句号与留白、`04` 编号间距 | NICE_TO_HAVE | **不采纳** | 底图按锚点整段裁切并保留统一留边，下划线与高亮按 `underline` 字符边界；单期改版式会与同组卡片不一致 |

**证据缺口（与复核一致）**：韩国官方通稿与 AI for All 官网、上线实况、服务条款页面、部长发言逐字音视频、三家运营商实际调用模型版本及测试题、AA 当日原始榜单快照均未独立取得；OpenAI 免费档 8 月→10 月变更为官方公告页本轮已打开核对，仅写入清单与译注，不改写报道所引基准。外国政府政策题材继续按内部风控中性转述。

**`barking lint` 终态**：0 个错误；5 个警告均为型号名空格启发式误报（`Sonnet 5.5`、`GPT-5.6 Luna`、`SKT 90–100%`、`AXZ 1000题` 是官方／原报道写法）。
