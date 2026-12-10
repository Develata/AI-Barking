# A 组取证清单：Anthropic 49万份AI访谈

> 核验时间：2026-12-11 01:59–02:10 北京时间（UTC+8）。所有一手存档见本目录 `a-*` 文件，当场截图见 `docs/2612/1209/images/01-*.png`–`06-*.png`（共 6 张，均已通过 `barking sheet` 目视确认清晰、完整、无抓取者账号信息）。

## 事实清单

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| A1a 发布方、发布日期/时刻与项目总规模（490,074 份访谈、187,098 份公开、180 个国家） | L1 | https://institute.anthropic.com/your-thoughts-on-ai/analysis/ ; https://x.com/AnthropicAI/status/2131077830750732795 | "Societal Impacts, The Anthropic Institute · Dec 10, 2026" ; "We received responses from 180 countries, in what we believe is the largest qualitative study ever conducted. Our analysis draws on all 490,074 interviews. With participants’ permission, we’ve made 187,098 of them public,1 and you can explore or download those transcripts." ; "We thank the 490,074 people who gave us their thoughts and time. Together, they spent the equivalent of over 14 years talking with us." | `05-x-anthropic-announce.png`（帖子）；正文页“后补” | 报告页与下载页标注发布日期 Dec 10, 2026（官方未给时刻；PDF 文件 CreationDate 为 2026-12-10 01:31:48 北京时间 / UTC 2026-12-09 17:31:48）；官方 X 账号 `@AnthropicAI` 发布公告时刻为北京时间 2026-12-11 01:25:23（Thu Dec 10 17:25:23 +0000 2026）。语言数量官方未给出总数，仅说明公开数据含 `language` 字段且非英语记录由 Claude 翻译。 | 已找到 |
| A1b 访谈时间窗口、时长与受访者募集方式（弹窗邀请 Claude / Claude Code 用户） | L1 | https://institute.anthropic.com/your-thoughts-on-ai/analysis/ ; https://institute.anthropic.com/your-thoughts-on-ai/about/ ; https://www.anthropic.com/research/your-thoughts-on-ai | "Between September 29 and October 6, 2026, we showed people on Claude a pop-up inviting them to participate." ; "Each interview took roughly 15 minutes and was conducted by Anthropic Interviewer, a tool that uses Claude to run conversational interviews. The study ran from September 29 to October 7, 2026, and was open to Free, Pro, and Max users on Claude.ai and Claude Code whose accounts were at least two weeks old." | 后补 | 官方内部日期口径存在 1 天差异：`/analysis/` 与 9 月 29 日招募博客写 Sep 29 – Oct 6, 2026，`/about/`（第 30、242 行）与 `/download/` 写 Sep 29 – Oct 7, 2026，主页概述笼统写 "In October 2026"。门槛为注册满两周的 Claude.ai 与 Claude Code Free/Pro/Max 用户，经弹窗自愿参加，约 15 分钟、9 个主问题加追问。 | 已找到 |
| A2a 图 6：谈自己经济变化 76% 正面 / 24% 负面 vs 谈身边人 18% 正面 / 82% 负面（分母 22,285 与 9,062 则叙述） | L1 | https://institute.anthropic.com/your-thoughts-on-ai/analysis/ ; https://institute.anthropic.com/your-thoughts-on-ai/analysis/what-half-a-million-people-want-from-ai.pdf | "AI’s economic effects on themselves 24% AI hurt AI helped 76%" ; "AI’s economic effects on those around them 82% AI hurt AI helped 18%" ; "Figure 6. Of the 22,285 anecdotes about AI’s effect on the interviewee’s own economic circumstances and the 9,062 about its effect on the economic circumstances of those around them, the percentage in which the effect was positive vs. negative." | `01-fig6-economic-effects.png`（官方图表） | 分母是“anecdotes（事例/叙述）”，不是独立受访者数，更不是 490,074 总体（22,285 约占 490,074 份访谈的 4.5%，9,062 约占 1.8%）；且属于 ad hoc 由 Claude 分类的专项分析。脚注 2 注明："The difference may come from our study population or from negative news about others being more memorable than positive news." | 已找到 |
| A2b 图 8：谈 AI 让事情变好 vs 变糟时，提及自己 vs 他人/泛指 AI 的比例（分母 394,655 与 338,388 则叙述） | L1 | https://institute.anthropic.com/your-thoughts-on-ai/analysis/ ; https://institute.anthropic.com/your-thoughts-on-ai/analysis/what-half-a-million-people-want-from-ai.pdf | "When sharing negative anecdotes, people were six times as likely to talk about other people’s AI use, or AI in general, compared to when sharing positive ones" ; "AI made something better 96% Their own AI use Other people’s AI use, or AI in general 4%" ; "AI made something worse 76% Their own AI use Other people’s AI use, or AI in general 24%" ; "Figure 8. Of the 394,655 anecdotes about AI making something better and the 338,388 about it making something worse, the percentage about the person’s own AI use vs. other people’s use or AI in general." | `02-fig8-own-vs-others.png`（官方图表） | 分母同样是 anecdotes（394,655 与 338,388）；脚注 3 提及可能与心理学“第三人效应（third-person effect）”有关。 | 已找到 |
| A2c 其他高反差数据（图 5 职业流动性、图 12 师生对课堂 AI 态度、图 10 过度依赖、图 7 任务差异、图 4 地区加速/减速） | L1 | https://institute.anthropic.com/your-thoughts-on-ai/analysis/ ; https://institute.anthropic.com/your-thoughts-on-ai/analysis/what-half-a-million-people-want-from-ai.pdf | "Figure 5. We analyzed 10,585 anecdotes in which AI affected the interviewee’s economic situation, grouped by their starting occupation."（Trades, manual, service +79; Software, IT, data +5; Self-employed: software, IT, data −3; Arts, design, media −14; Self-employed: arts, design, media −39） ; "Figure 12. The percentage of firsthand accounts of students using AI that were positive, broken down by the role of the interviewee."（Students, on their own use 74% said it helped; Parents, on their children’s use 62% said it helped; Students, on classmates’ use 34% said it helped; Teachers, on their students’ use 14% said it helped） ; "Figure 10. Of the 215,038 people who mentioned relying on AI too much, the percentage in each group."（62% had seen it happen [30% Only to themselves, 22% Only to other people, 10% To both], 38% worried it would） | `03-fig5-occupation-mobility.png`（官方图表）；`04-fig12-classroom-gap.png`（官方图表） | 图 5 分母为 10,585 则可推断初始职业的经济事例，职业系由 Claude 从访谈自述中推断而非结构化问卷填报；图 12 未标注分母数量；图 10 为未直接提问但有 215,038 人主动提及过度依赖；图 7 中 8 类任务平均正面 76%，但代码审查（code review）约三分之二为负面。 | 已找到 |
| A3a 官方自述样本偏差、自报局限与提问引导偏差 | L1 | https://institute.anthropic.com/your-thoughts-on-ai/about/ | "Sample bias. We ran the study on Claude and Claude Code, so we could only draw from people on our platforms, who aren’t a representative sample of the public. People on Claude may be more likely to find AI helpful or have had positive experiences with the technology. Furthermore, they had to opt in to taking a 15‑minute interview, so there is self-selection bias: for example, people with more time or stronger feelings about AI may have been more likely to participate. Published interviews have further self-selection bias, since people who chose to make their interview public may differ from those who didn’t." ; "Self-reports. Our findings rely on what people said about themselves. For example, where we describe someone’s occupation or circumstances, we inferred this from the information they provided in their interview... there’s a chance that these claims don’t reflect the ground truth." ; "Questioning and analysis bias. As with any interview, the questions we asked shaped what people shared. For example, our question about what people would like AI to help change listed work, school, healthcare, and government as examples, which may have led people to think of those first." | 后补 | 官方明确承认三重偏差：平台限定（仅 Claude / Claude Code 用户）、自愿 15 分钟访谈的自选择偏差、以及同意公开子集的二次自选择偏差；且未公布受访者年龄/学历/收入等结构化人口学分布（未在访谈中询问，并主动劝阻分享可识别个人信息）。标签分布显示“Software development”在“上次用 AI 做什么”占全集 31.3%（公开集 34.0%），在“最难忘时刻”占全集 33.4%（公开集 36.2%），样本显著偏向软件开发人群。 | 已找到 |
| A3b 自动分类所用 Claude 模型版本、人工抽检一致性/误差率及公开子集与全集对比 | L1 | https://institute.anthropic.com/your-thoughts-on-ai/about/ | "Claude-based analysis. Our categories and tags come from Claude. Although we spot-checked a small subset of them, they are imperfect. As such, there is likely some noise in the numbers we report. Some answers could also reasonably be tagged in more than one way." ; "Across the 315 tags compared, we found the public interviews to be very similar to the full set. For 97% of tags, the percentage of interviews assigned that tag was nearly the same in both sets (within two percentage points)." ; "We found that the most common answer was the same across both sets in 31 of 36 instances" | 后补 | **未披露项**：官方通篇只写“Claude”，未说明访谈、过滤、翻译与打标分别使用哪款具体模型（如 Sonnet/Opus/Haiku 及版本号），也未公布人工抽检样本量、一致性指标（如 Cohen's kappa）或误差率。公开集 vs 全集在 315 个标签中有 97% 差异在 2 个百分点内，最大差异为开放题“AI’s future”（全集 15.1% vs 公开集 18.6%，+3.5pp），软件开发标签在公开集高出 2.7pp；36 项地区第一顺位中有 5 项在公开集与全集不同（如拉美/中东/大洋洲“不愿改变”第一顺位、东欧“希望改变”第一顺位）。 | 部分支持 |
| A4 187,098 份公开访谈托管位置、脱敏方式、许可协议与普通读者可访问性 | L1 | https://institute.anthropic.com/your-thoughts-on-ai/download/ ; https://institute.anthropic.com/your-thoughts-on-ai/about/ ; https://www.anthropic.com/research/your-thoughts-on-ai ; https://huggingface.co/datasets/Anthropic/AnthropicInterviewer | "Version 1, released December 10, 2026: Download as Parquet 275 MB [transcripts.parquet] / Download as JSON Lines 480 MB [transcripts.jsonl.zip]" ; "The dataset’s license is CC BY 4.0. You can use it in your own work, including commercially, as long as you give credit, link to the license, and say whether you changed anything." ; "By downloading the data, you agree not to try to identify or contact anyone in it." ; "We won’t attach your name or account information, but we don’t edit interviews, so we can’t guarantee you won’t be re-identified from what you say." ; "We asked Claude to filter out interviews we didn’t think were responsible to publish, such as those with contact details, information about identifiable third parties, confidential business information, or violations of our Terms of Service or Usage Policy." | 后补 | 直接托管在 Anthropic Institute 官网（`/download/` 免费直链下载，无需登录；`/explore/` 在线按问题/国家交互浏览）。截至 2026-12-11 02:01 北京时间，Hugging Face `Anthropic` 组织下**尚未上架**本次 187,098 份数据集（`Anthropic/AnthropicInterviewer` 仍为 2026-01-06 更新的旧版 1K–10K 英文 CSV，MIT 许可）。脱敏采用“不编辑原文、用 Claude 整篇过滤掉含敏感/可识别信息记录 + 去除账号名/邮箱”策略，并附 6 类内容警告标签。 | 已找到 |
| A5 社区热度、代表性质疑与夸大说法实例 | L6 | https://news.ycombinator.com/item?id=50840859 ; https://x.com/Harshit_io777/status/2131083292133007566 ; https://x.com/alexmichael/status/2131080775554437608 ; https://x.com/Vincent_AINotes/status/2131084535140159739 | HN 主帖（50840859，12-11 01:04 北京时间发帖）：截至 12-11 01:59 北京时间 64 分、69 评；`@AnthropicAI` 官方推文（12-11 01:25 北京时间）：截至 02:02 为 1,264 赞、89,522 浏览。夸大实例见下方专节。 | `06-x-exag-harshit.png`（帖子） | 因发布刚满约 1 小时，主流中英文科技媒体尚未见已索引报道，已有扩散主要在 HN 与海外社媒（X）。Reddit 搜索被 403/登录墙拦截，已记入抓取日志。 | 已找到 |

---

## 可能的吠点

1. **“76% 正面 vs 82% 负面”的分母不是 49 万人，也不是独立受访者，只是极少数提及经济影响的“事例数”**
   - **说法（海外社媒转述）**：`76% of people said AI had improved their own economic situation. But when discussing its impact on other people, 82% described negative outcomes.`（紧接在“interviewed nearly half a million people”之后，见 `@Harshit_io777`、`@alexmichael`）。
   - **证据（官方图 6 脚注，`a-analysis.txt` 第 140 行）**：分母是 **22,285 则**关于自身经济状况的事例（anecdotes）与 **9,062 则**关于身边人经济状况的事例，分别仅相当于 490,074 份访谈的约 4.5% 与 1.8%，且原文计的是“事例（anecdotes）”而非去重受访者，更不能外推为全员或全球打工人的收入变化。

2. **“全球近 50 万人怎么看 AI”实际只是注册满两周、愿花 15 分钟跟弹窗聊天的 Claude / Claude Code 用户**
   - **说法（官方标题及社媒转述）**：报告标题为 *What half a million people want from AI*，部分中文转述写“调查了全球近 49 万人，看看现在的人类究竟怎么看待 AI”。
   - **证据（`/about/`，`a-about.txt` 第 30、97、99、234 行）**：抽样框完全限于注册满两周的 Claude.ai 与 Claude Code（Free/Pro/Max）活跃用户，且需自愿点进弹窗聊 15 分钟。在全部 490,074 份访谈中，“上次用 AI 做什么”被打标为 `Software development` 的高达 **31.3%**（公开集 34.0%），“最难忘时刻”达 **33.4%**（公开集 36.2%）。官方在“Study limitations”明言其并非公众代表性样本，且 Claude 用户本身更可能觉得 AI 有用。

3. **“用 Claude 采访、用 Claude 过滤、用 Claude 翻译、用 Claude 打标”，且未披露模型版本与人工校验误差率**
   - **说法（方法页）**：报告称通过 Anthropic Interviewer 进行访谈并给出精确到小数点后一位的分类占比、相关系数（如 r = 0.886 / r = −0.894）与职业净差值。
   - **证据（`/about/`，`a-about.txt` 第 63、65、71–77、238–240 行）**：所有环节均由未具名版本的“Claude”完成；官方未公布所用具体模型版本，也未公布人工抽检规模、标注一致性或错误率，仅写“spot-checked a small subset of them, they are imperfect. As such, there is likely some noise in the numbers we report”。此外，受访者职业（图 5）并非问卷填报，而是由 Claude 从自由对话中推断，官方承认未提职业者不会被计入，结论可能偏离真实情况。

4. **公开子集虽号称“97% 标签差在 2 个百分点内”，但 36 项地区第一顺位里有 5 项直接换了榜首**
   - **说法（`/about/` 标题）**：“The public interviews closely match the full set”。
   - **证据（`/about/`，`a-about.txt` 第 115–133 行）**：在 36 个“地区 × 问题”榜首对比中，公开集（187,098 份）与全集（490,074 份）有 5 处第一顺位不一致——例如“不愿 AI 改变什么”在拉美、中东由“工作”变成“友谊”，东欧由“艺术”变成“友谊”，大洋洲由“工作”变成“艺术”；“希望 AI 改变什么”在东欧由“教育（28.5%）”变成“政府（31.7%）”。且公开集软件开发与“AI 未来”标签占比均系统性偏高（+2.7pp 至 +3.5pp）。

5. **访谈起止日期在官方页面自身不一致（10 月 6 日 vs 10 月 7 日）**
   - **证据**：`/analysis/` 第 48 行与招募博客写 `Between September 29 and October 6, 2026`；`/about/` 第 30、242 行与 `/download/` 第 12 行写 `from September 29 to October 7, 2026`；主页导语笼统写 `In October 2026`。

6. **HN 社区代表性质疑（L6 线索，仅作参考，HN 页面不公开单条评论得分）**
   - **质疑“全球头号诉求是更安全”的样本与叙事偏差**：`user43928`（https://news.ycombinator.com/item?id=50841107 ）质疑第一条结论“Globally, the top ask of Anthropic was safer AI”难以置信；`pigpag`（https://news.ycombinator.com/item?id=50841519 ）附议称身边听到的全是失业担忧；`skipants`（https://news.ycombinator.com/item?id=50841239 ）认为这是安全叙事长期影响自家用户群体的结果。
   - **质疑自选择样本与“幸存者/未被封号者偏差”**：`rtq3rqZ`（https://news.ycombinator.com/item?id=50841021 ）指出这只是自选择群体的零散故事；`egorfine`（https://news.ycombinator.com/item?id=50841047 ）讽刺称报告里没人抱怨“账号被随意封禁”，因为被封号的用户根本收不到弹窗。
   - **对“2025 vs 2026 对比”的方法提醒（源自官方自述）**：官方在 `/about/` 第 137、145、183 行已承认 2026 年问题更直接追问担忧与亲身经历，且受众与 2025 年（81,000 人研究）不同，两年数据**不可直接对比**（`these results aren’t directly comparable`），但社媒帖已开始直接写成“过去一年担忧从 27% 涨到 41%”。

---

## 夸大说法实例

> 注：报告于北京时间 2026-12-11 01:04（HN）/ 01:25（`@AnthropicAI`）刚刚发布约 1 小时，主流中英文科技媒体尚未见已索引文章；以下 3 条均为发布后首小时内海外社媒（X）上的典型失真转述，均已通过 `fxtwitter` 存档原文 JSON（不含抓取者信息）。

1. **把“22,285 / 9,062 则经济事例”写成“76% 的人 / 82%”，并省去“Claude 自愿用户”限定**
   - **发布方**：Harshit（`@Harshit_io777`）
   - **原站 URL**：https://x.com/Harshit_io777/status/2131083292133007566 （存档：`a-x-exag-harshit.json`，截图：`06-x-exag-harshit.png`）
   - **发布时间**：北京时间 2026-12-11 01:47:05（Thu Dec 10 17:47:05 +0000 2026）
   - **原句逐字**：`Omg , Anthropic interviewed nearly half a million people about AI, and one finding is particularly interesting. 76% of people said AI had improved their own economic situation. But when discussing its impact on other people, 82% described negative outcomes.`

2. **省略分母与 Claude 用户限定，紧接 490,074 人写“76% 说改善了自己财务”**
   - **发布方**：`@alexmichael`
   - **原站 URL**：https://x.com/alexmichael/status/2131080775554437608 （存档：`a-x-exag-alexmichael.json`）
   - **发布时间**：北京时间 2026-12-11 01:37:05（Thu Dec 10 17:37:05 +0000 2026）
   - **原句逐字**：`Anthropic interviewed 490,074 people in 180 countries about AI and published 187,098 of the full transcripts ... > 76% said AI made their own finances better, yet over 80% of their stories about other people were about AI making someone worse off`

3. **中文导语泛化为“现在的人类”，并将正负面经济事例渲染为“AI 让自己赚钱，却让别人失业”（注：该帖文末有补一句“自愿 Claude 用户、非随机抽样”说明，但未补 22,285/9,062 分母）**
   - **发布方**：`@Vincent_AINotes`
   - **原站 URL**：https://x.com/Vincent_AINotes/status/2131084535140159739 （存档：`a-x-exag-vincent.json`）
   - **发布时间**：北京时间 2026-12-11 01:52:01（Thu Dec 10 17:52:01 +0000 2026）
   - **原句逐字**：`Anthropic 调查了全球近 49 万人，看看现在的人类究竟怎么看待 AI？` ；`9️⃣ AI 让自己赚钱，却让别人失业： 在描述自身经济变化的案例中，76% 是正面的，24% 是负面的；但在描述身边其他人经济变化的案例中，82% 却是负面的。`

---

## 扫描说法勘误

对照派工单“已知情况”逐项独立复核：

1. **数字核对一致**：490,074 份访谈、187,098 份公开、图 6 的 22,285 则（76% 正面 / 24% 负面）与 9,062 则（18% 正面 / 82% 负面）、HN 50840859 链接与标题均与一手原件完全一致。
2. **补充关键事实与内部不一致**：
   - 派工单“已知情况”未提及**日期窗口的官方内部矛盾**：`/analysis/` 与招募贴写 Sep 29 – Oct 6, 2026，`/about/` 与 `/download/` 写 Sep 29 – Oct 7, 2026，主页写 "In October 2026"。
   - 派工单 A4 猜测公开数据可能托管在 Hugging Face；实测 Anthropic 组织 Hugging Face 页面（API 校验）**并无此数据集**，187,098 份数据仅托管在 Anthropic Institute 官网 `/download/` 与 `/explore/`（Hugging Face 上的 `Anthropic/AnthropicInterviewer` 是 2026-01-06 的旧版 1K–10K 数据集）。
   - 派工单 A3 要求查“使用哪款 Claude 模型自动分类及其人工抽检一致性/误差率”；经逐字核对 `/about/` 与 30 页 PDF 附录，**官方并未披露具体模型版本，也未公布任何定量人工抽检一致性或误差率**。
   - 扫描摘要称 HN 50840859 北京时间 12-11 01:49 为 62 分 / 61 评；本组于 12-11 01:59 实测已升至 64 分 / 69 评（提交时刻为北京时间 12-11 01:04:23）。

---

## 对读者

- **谁可以直接免费看和下载数据**：普通读者无需注册或登录 Claude，即可在 Anthropic Institute 官网交互页（`https://institute.anthropic.com/your-thoughts-on-ai/explore/`）按问题或国家浏览全部 187,098 份公开访谈原文，或在下载页（`https://institute.anthropic.com/your-thoughts-on-ai/download/`）免费下载完整数据集（Version 1，2026-12-10 发布：Parquet 格式 275 MB 或 JSON Lines 压缩包 480 MB，含对话轮次、国家、语言代码、Claude 标签及 6 类内容警告标签）。出处：`a-download.txt` 第 14–45 行。
- **使用许可与禁止事项**：公开数据集采用 **CC BY 4.0** 协议，允许个人及商业使用（需署名、附协议链接并说明是否修改）；但下载即视为同意**不得尝试识别或联系数据集中的任何受访者**。出处：`a-download.txt` 第 20、1145–1147 行。
- **如果你曾参与 2026 年 9 月底–10 月初的弹窗访谈**：当时未同意公开的记录不会对外公布原文（仅纳入聚合分析）；若当时勾选了公开，Anthropic 称虽可应要求删除官网副本，但**无法撤回已被他人下载保存的拷贝**，且原文未经编辑，存在被他人结合细节反推身份的风险（官方在招募 FAQ 中也引用了相关去匿名化研究）。出处：`a-blog-announce.txt` 第 97、101、117、121 行。
- **哪些人不受这份样本代表**：不用 Claude / Claude Code、账号注册不满两周、或没时间/没意愿做 15 分钟英文/多语 AI 弹窗访谈的普通人都不在样本中；报告里的百分比反映的是“自愿受访的 Claude 用户群体”，不能直接当成全社会或自己所在行业的真实就业/收入概率。出处：`a-about.txt` 第 30、234、238 行。
