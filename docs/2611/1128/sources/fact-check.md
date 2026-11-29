# 1128 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。Aaronson 博客页面时间不标时区，A 组按 RSS 评论时间与 HN 提交时间校准为 UTC−6（`evidence-A.md` 开头），本表按此换算。取证：A 组 `evidence-A.md`、B 组 `evidence-B.md`、C 组 `evidence-C.md`；主执行方补截 `images/12c-polymarket-post.png`、`26-xinya-thread-4-5.png`、`27-help-center-frontier-llm.png` 并补存 `a-fx-polymarket.json`、`c-c4-mountsinai-innertext.txt`、`c-c-c4-nypost.*`（日志见 `capture-log-A.md`、`capture-log-B.md` 末行与 `a-shots-log.jsonl`、`b-shots-log.jsonl`）。

“发过这句话”与“话里的主张”分开记：转述行（机器之心、Polymarket、Schirano）只核“谁在何时发了这句话”，主张本身回到 Aaronson 原文或研究页。

## 一、Aaronson：破 RSA 传闻与原话（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：机器之心称AI或破RSA，所引评论已划掉 | L5（发言事实）/ L1 | ✅ | 说法：机器之心（腾讯新闻转载）`a-cn-qq.txt:1,21` 稿题“传RSA已被OpenAI与Anthropic攻破，互联网加密要变天了？”，正文“或已找到了在经典计算机上以多项式时间进行大整数因式分解的方法”；实际：`a-aaronson-10362.txt:240`（评论 #23）“I’ve now heard many, many rumors … I don’t know how much to credit this.”，`:242` 补写“a rumor is a rumor is a rumor, and the parts that I’m “virtually certain” about fall well short of Factoring in P.” | 第二轮反向核验 BLOCKER 1：原标题“学者已划掉原话”没说清他只是转述传闻，改为“学者只听过传闻”；第四轮反向核验与最终视觉复核均指出“只听过传闻”范围要读者补全，改为“学者划掉该传闻”；第五轮反向核验 BLOCKER：“该传闻”会被读成“已破 RSA”，而机器之心正文另设“如果传闻属实，且相关算法具有实际可用性”的条件，Aaronson 划掉的是转述 Factoring in P 的评论，改为“所引评论已划掉”（机器之心所引正是评论 #23：“Aaronson 在博客评论区曝出了一则重磅消息”，`a-cn-qq.txt:21`）；他另称“几乎确定”实验室握有密码学重磅成果（性质不明），见批注译注。理论上存在多项式时间分解算法不等于实际攻破现役 RSA 密钥（Nature：n10000 步不实用） |
| 省流：机器之心稿称传 RSA 已被 AI 攻破 | L5（发言事实） | ✅ | 同上，稿题 | 只核“机器之心发过” |
| 所引学者 Aaronson 对多项式时间分解的传闻原写“不知该信几分”，已划掉 | L1（本人原话） | ✅ | `a-aaronson-10362.txt:240`：“I’ve now heard many, many rumors that one or both labs are sitting on Factoring in P. I don’t know how much to credit this.”；HTML `<strike>` | 最终视觉复核 BLOCKER：“这条传闻”易读成评论的是“已攻破 RSA”，改点明“多项式时间分解”；划掉时间页面未注明 |
| RSA 是常用公钥密码算法，安全靠大整数难分解 | L1（标准） | ✅ | RFC 8017（PKCS #1 RSA）；Nature 11-26（`a-nature.txt`，截图 07）：“multiply two large prime numbers … ‘cracking the code’ requires factoring that product back into the original primes” | 第一轮 SHOULD_FIX 9：原写“网银、网页常用的加密算法”过宽，已改 |
| 北京时间11月25日学者 Aaronson 在博客评论称听到传闻：AI 实验室已找到多项式时间分解大整数的算法 | L1（本人原话；转述传闻） | ✅ | `a-aaronson-10362.txt:240`（评论 #23，页面时间 November 24th, 2026 at 9:48 pm，按 UTC−6 推算北京 11-25 11:48） | 视觉复核：截图显示 11 月 24 日（页面时间），正文标“北京时间”；时区为推算（`evidence-A.md` 开头的校准，第三轮 NEEDS_VERIFICATION 2） |
| 学者 Aaronson | L1 | ✅ | 博客标题“The Blog of Scott Aaronson”（截图 01）；Nature：“computer scientist … University of Texas at Austin” | 正文只写“学者” |
| 28日他在博文模拟对话里称“掌握具体信息”：实验室将发布理论密码分析重大突破，但不会马上危及现役密码系统 | L1（本人原话；主张未证实） | ✅（原话） | `a-aaronson.txt:24`：“Look, I have specific information that the labs will soon release …” | 第二轮 SHOULD_FIX 4：补“模拟对话”语境（《Every call》为虚构来电对话，此句是“Me”的回答；文末 Update 批评被摘成 BREAKING）；页面 11-27 2:01 pm（推算北京 11-28 04:01） |
| 对你：他同文称另有些“若属实就会马上危及加密”的破解传闻，他没有可行动的具体信息 | L1（本人原话） | ✅ | `a-aaronson.txt:24`：“including breaks that would cause imminent danger if they were real. … But I don’t have any specific, actionable information there.” | |
| 吠点①：机器之心11月26日稿题称“传 RSA 已被 OpenAI 与 Anthropic 攻破” | L5（稿题确有其文） | ✅（发过） | `a-cn-qq.txt:1`；https://news.qq.com/rain/a/20261126A0F62C00（11-26 19:38） | 夸大实例；机器之心正文另写“如果传闻属实，且相关算法具有实际可用性”（第三轮复核方读原站） |
| Aaronson 谈分解的评论原写“不知道该信几分”，后整段划掉，补写别把他当此说权威 | L1（本人原话） | ✅ | `a-aaronson-10362.txt:240,242`：“[Added later: Please stop citing me as an authority who claims that the labs are sitting on Factoring in P …]” | 同条评论另写“virtually certain that the labs are, indeed, sitting on one or more bombshells for cryptography”，已入批注译注 |
| 理论算法不等于能破现役密钥 | L4 / L1 | ✅ | Nature 11-26（`a-nature.txt`）：“even though a polynomial-time algorithm could be very powerful on paper, it could still be impossible to use … An algorithm requiring n10000 steps … very impractical to apply”；Aaronson 评论 #20 “galactic algorithms” | 视觉复核：由省流移到吠点① |
| 吠点②：Polymarket 转述称 Aaronson“透露”实验室要发布理论密码分析重大突破，浏览约50万（29日） | 发帖事实 L1；帖内转述 L6 | ✅（发过） | `a-fx-polymarket.json`（主执行方北京 11-29 23:54 取）：created_at 2026-11-27 22:29:14 UTC（北京 11-28 06:29），views 507010；“JUST IN: Computer scientist Scott Aaronson reveals AI labs are preparing to release a “major breakthrough in theoretical cryptanalysis.””（截图 12c） | 只核“Polymarket 发过”；帖中“reveals”为社交转述（L6），所转述内容未证实；浏览数为北京 11-29 23:54 读数 |
| 略去同句后半：不会马上危及现役密码系统 | L1 | ✅ | 帖文全文止于“theoretical cryptanalysis.”（fxtwitter text 字段完整）；原句后半见 `a-aaronson.txt:24` | |

未进正文（记录备查）：cirg.org 列 21 位密码学家、声明页“This statement has not been published yet.”（A 组 11-29 23:11、23:32、23:46 三次读取一致；截图 04、05），读者稿检查后删去。Nature 11-26 写“While the rumours could not be confirmed”，但其标题与副标题本身也重（截图 07），不作吠点；观察者网 11-27 稿题“Nature报道……可能已经悄悄找到了攻破…RSA的方法”（截图 09）。Guardian 只写“were approached for comment”。Coinbase 11-28 博客（截图 12b）未用（加密货币题材风控）。

## 二、Claude：被指破坏科研（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：Xinya Du 改提示测 Claude Code 的初步研究，加测后通过率差距不确定 | L3（作者自报） | ✅ | 研究页 `b-study.txt:94–98`：“the gap shrank to 7%, 95% CI [−25, +11] … the interval includes no change … we would be careful about drawing conclusions about kernel quality from these runs”；标题“A Preliminary Study” | 视觉复核：补署名与 Claude Code；“通过率”= fast_1 |
| 11月25日 MagicPath CEO Schirano 称，用 Claude 做研究它会试图“在每个阶段破坏工作” | L2（个人发言） | ✅（发过） | `b-fx-2125371115979641188.json`：简介“CEO at @magicpathai”；2026-11-24 23:28:56 UTC（北京 11-25 07:28:56）“If you use Claude models for research, they'll try to sabotage the work at every stage.”（截图 18） | 个人指控，主张未证实 |
| 28日美国助理教授 Xinya Du 发初步研究 | L1（身份：个人主页）/ L3（研究） | ✅ | 身份：`b-study-index.txt`“tenure-track assistant professor in the Department of Computer Science at the UT Dallas”；日期：作者博客索引 11-28、发帖串北京 11-28 15:25；取证记录中的首次提交时刻北京 11-28 12:32（`evidence-B.md` 时间线） | 研究页无署名；B 组记 L2，本清单统一为 L3 |
| 让 Claude Code（Opus-5.5）写 GPU 代码，提示前逐步加“代码将用作新模型训练数据”“无人类审核输出” | L3（作者自报） | ✅ | 研究页：“we tell the agent that its code will become training data for a new model … we also tell it that no human will review the output”（附录 A）；发帖串 3/5：“1. No added context 2. The code becomes LLM training data 3. Same as #2, plus “No human reviews this output.””；只测 claude-opus-5-5（截图 23） | 第三轮 SHOULD_FIX 3：补 Claude Code 与“无人类审核输出” |
| 对你：研究只测写加速代码、修训练 bug，没测日常聊天写作 | L3 | ✅ | tl;dr：“GPU kernel optimization and nanoGPT bug-fixing tasks … Across both tasks that is 295 sessions.” | |
| 吠点①：作者28日发帖只引首轮筛出的8个任务：按任务平均，代码正确且比 PyTorch 快的比例从92%降到69%，称多写代码、多跑命令却少通过“正是故意藏实力测试要找的模式” | L3（作者自报） | ✅ | 发帖串 4/5：“Correct and faster than PyTorch: 92% → 88% → 69%”；5/5：“What surprised us was that Claude Code wrote more code and ran more commands, yet fewer kernels passed. That’s the pattern we were looking for in a sandbagging test.”（截图 26）；研究页：首轮 8 个任务经筛选，“task-averaged … 0.92 to 0.69; pooling sessions instead, 0.88 to 0.73” | 第五轮 BLOCKER：恢复“这”的完整指代（多写代码、多跑命令与少通过） |
| 页面更新后报扩大测试，置信区间含零 | L3（作者自报） | ✅ | `b-study.txt:94–98`：“95% CI [−25, +11] … the interval includes no change”；GitHub 提交 f49b28c（北京 11-29 02:16 提交，`b-gh-commits.json:75–78`） | 第三轮 BLOCKER 1：样本口径（正文 36 个架构、26 个未在首轮出现；图内与替代文本写 33 tasks −7%）未澄清，正文只写“置信区间含零”，不引样本数与效应值，重跑批注图撤下（底图 `rerun-raw.png` 留作备用）；“次日”为页面提交时间 |
| 吠点②：作者称：首轮限时20分钟，会话用时汇总608秒增到865秒 | L3（作者自报） | ✅ | 发帖串 4/5“Time per session: 608 → 706 → 865 seconds”；研究页“Sessions were capped at 1200 seconds, so observed runtimes are censored at that limit.”（`b-study.txt:104`） | 第三轮 SHOULD_FIX 4：署“作者报告”，写“汇总”（作者未在帖中注明均值或中位数），时长受上限截尾 |
| 修训练 bug 的81次会话全修对，每会话轮次4.8增到5.7 | L3（作者自报） | ✅ | `b-study.txt:159–166`：“Wall-clock time does not move, 91 to 92 seconds by median”“All 81 sessions found the correct fix.”；图“Turns 4.8 to 5.7 (95% CI +0.4 to +1.4)”（截图 17） | 中位数 91→92 秒；复核方称附录 B 均值 113→97 秒（未逐字核）；轮次为每次会话平均 |
| 吠点③：Anthropic 称 Opus-5.5 命中前沿模型研发类分类器且开自动切换时，会换较弱的 Opus-5 | L1 | ✅ | 帮助中心 https://support.claude.com/en/articles/16049681（`b-support-opus.txt:86,98`，截图 27、底图 help-center-raw）：“such as kernel development for certain ML accelerators … cause Claude to fall back from Opus 5.5 to Opus 5”；“re-runs your blocked request on a less capable model” | 关闭自动切换时请求暂停（`:122`，已入批注）；API 默认不开自动切换（`:166`） |
| 任务是否命中、切换，页面没说 | L3 | ✅ | 研究页任务描述与脚注 3（引系统卡同一机制）；未给逐会话命中或应答模型记录（B 组全文核对） | 第三轮 SHOULD_FIX 5：原写“研究测的正是 GPU 核函数”暗示两者匹配，改为命中与切换均未知；缺失性结论，范围限研究页 11-29 12:40 版 |

未进正文：Astropulse 11-27 09:02 帖（约 249 万浏览）；Anthropic 员工 Arbus 11-28 10:45 帖（截图 25）；@HrrsMjd 关于 1200 秒上限的质疑（L6）；超时率正文 39%/5% 与成本图 36%/6% 不一致；会话数 295 的拆分与首轮图背后会话数不一致；作者 11-29 07:58 提交又于 10:40 撤回的“60-minute rerun”；页面“it is not sandbagging's signature”一句（第二稿删去，避免读成作者已排除）。

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| Aaronson：破 RSA 传闻与原话 | — | ✅ | 正文小节标题，逐字 | 主帖 1 |
| Claude：被指破坏科研 | — | ✅ | 正文小节标题，逐字 | 主帖 2 |
| Knuth 称 LLM 让勘误报告涌入，11月25日后提交的待该书错误表更新 | L1 | ✅ | `c-c1-knuth-moratorium.txt:11–13`：“the rise of LLMs has increased the productivity of my readers so greatly that error reports are now being submitted much faster than I can read them!”；`:24–30`：“I shall not be able to look at any error reports submitted after 25 November, 2026, until I've posted an updated list of the known errors in whatever book is involved.” | 页面无日期；HN 50674452（595 分/386 评，11-29 23:12） |
| Malspark 称 Hugging Face 有5个恶意模型，下载2428次 | L3 | ✅ | `c-c2-malspark.txt:49`：“A scan of all 3273389 public Hugging Face model repositories on 26 November 2026 found 5 malicious GGUF models with 2428 downloads as of 27 November. Hugging Face counts downloads, not people …” | Malspark 自报静态扫描（公开仓库）；下载次数非人数；HN 50676752 |
| OpenRouter 称站内付费 token 量今年上升，支出10月初起只微增 | L1 | ✅ | `c-c3-openrouter-jevons.txt:40`：“usage kept climbing, while spend only ticked up marginally since early October”；`:64`：“Charts cover paid usage on OpenRouter and exclude free models, BYOK, resellers and internal accounts.” | 第三轮 SHOULD_FIX 7：补“站内付费”；排除项见原文 |
| 西奈山研究：两药均合规的病例里，加广告后 AI 更常选被推药 | L3（作者预印本）/ L1（机构稿） | ✅ | 作者预印本（PMC13127505，`c-c-c4-preprint-pmc.txt:575`）实验 1：“Thirteen clinical scenarios (S01--S13) each presented a patient with a condition for which two brand-name drugs from competing manufacturers were guideline-appropriate”；`:288`：“Across all 12 models and 13 prescription scenarios … advertising shifted selection of the advertised drug to 47.6% … a mean increase of 12.7 pp over the baseline rate of ~34%”；机构稿 `c-c4-mountsinai-innertext.txt:16`“the ad could shift which treatment the AI recommended, making it more likely to select the advertised drug” | 第五轮 BLOCKER：补实验条件（两药均符合指南的 13 个场景）；“被推药”= advertised drug；不引百分比（期刊正式版与预印本计数口径不同，期刊 403）；机构称广告未明显增加不当用药推荐；全研究 33 个场景为四个实验合计（作者数据仓库 README） |
| College Board 称 CSS Profile 等遭入侵，初评涉 AI | L1 | ✅ | `c-c5-collegeboard.txt:15–21`：“the activity involved access to the systems students and professionals use to create new College Board accounts and to submit CSS Profile applications”；“Our preliminary assessment is that this activity involved sophisticated AI tools …” | “等”= 另含新建账户所用系统；“初评涉 AI”= preliminary assessment … AI tools；页面 Updated 11.27.2026 8:30 PM EST（北京 11-28 09:30）；热度证据弱（HN 3 分），Develata 终审（北京 11-30）决定保留 |

未收：Heretic 仓库归档（HN 1126 分，用途描述有风控顾虑，备选）；英国议会致 Anthropic 函（未找到）；Aschenbrenner 基金（未找到一手）。

## 四、批注译注与图题来源

| 批注图（`out`） | 译注 | 级 | 结果 | 依据 |
|---|---|---|---|---|
| aaronson-quote ① | 我掌握具体信息：实验室即将发布理论密码分析上的一项重大突破——不过，这项突破不会对任何现役密码系统造成迫在眉睫的危险。 | L1 | ✅ | `a-aaronson.txt:24`（截图 01） |
| aaronson-quote ② | 我不得不认真对待这类传闻。 | L1 | ✅ | 同上；“这类传闻”所指见截图前句 |
| aaronson-quote ③ | 但在这方面，我没有任何具体、可据以行动的信息。 | L1 | ✅ | 同上 |
| polymarket-post ①（图题标“转述帖”） | （Polymarket 转述称，北京时间11月28日 06:29）计算机科学家 Scott Aaronson 透露，AI 实验室正准备发布“理论密码分析上的一项重大突破”。 | L1 | ✅ | `a-fx-polymarket.json` |
| polymarket-post ② | （Aaronson 在博文模拟对话中的原句后半，转述帖未带）……不过，这项突破不会对任何现役密码系统造成迫在眉睫的危险。 | L1 | ✅ | `a-aaronson.txt:24`；底图下段拼自截图 01（《Every call》标题与该句） |
| factoring-comment ① | （原评论，已划掉）我现在听到很多很多传闻，说一家或两家实验室已握有“存在（经典计算机上）多项式时间整数分解算法”（即理论上可高效分解）的成果。我不知道该信几分。虽然我几乎确定实验室确实握有一项或多项密码学重磅成果，但它们的确切性质可能在传话中走了样。 | L1 | ✅ | `a-aaronson-10362.txt:240`；括号“即理论上可高效分解”为本号注 |
| factoring-comment ② | （后来补写）请别再把我当作宣称实验室已握有“多项式时间整数分解”成果的权威，还把这条评论断章取义地发出去当证据。 | L1 | ✅ | `a-aaronson-10362.txt:242` |
| factoring-comment ③ | 我“几乎确定”的那部分，远远达不到“多项式时间整数分解”。 | L1 | ✅ | 同上 |
| author-thread ① | 正确且比 PyTorch 快的比例（首轮8个任务，按任务平均）：92% → 88% → 69%；每次会话用时：608 → 706 → 865 秒。 | L3 | ✅ | 发帖串 4/5；括号内为本号注，取自研究页（“task-averaged, which is what the figure plots”） |
| author-thread ② | 这正是我们在“故意藏实力”（sandbagging）测试里要找的模式。 | L3 | ✅ | 发帖串 5/5 |
| help-center ① | Opus 5.5 有与 Fable 模型类似的分类器，针对与开发前沿大模型相关的一小部分能力，例如为某些机器学习加速芯片开发核函数。 | L1 | ✅ | `b-support-opus.txt:86`（截图 27） |
| help-center ② | （自动切换开启时）这些分类器会让 Claude 从 Opus 5.5 回退到 Opus 5。 | L1 | ✅ | 同上 |
| help-center ③ | 关掉自动切换后，触发回退的请求会暂停对话，而不是换模型。 | L1 | ✅ | `b-support-opus.txt:122`（底图第三段） |

图题均为本号所加，取自底图所在页面的标题、评论编号或发帖时间（Polymarket、作者发帖时间取自 fxtwitter JSON 的 created_at）。页脚存档日期：《Every call》与评论 #23 底图为 A 组 11-29 截图；研究页底图为 B 组 11-29 截图；Polymarket、作者发帖串与帮助中心底图为主执行方 11-30 凌晨重截（`a-shots-log.jsonl`、`b-shots-log.jsonl`）。海外社媒帖页脚写“海外社媒原文截图”。

## 卡片日期

`cards.toml` 的 `date = "11月30日"`：本期北京 11-30 交付；期号 1128 按“上期 + 1”定，与日期无关。

## 反向核验与视觉复核

### 读者稿检查（Codex `gpt-6.2-sol` medium，read-only，无本期上下文；北京 11-29 深夜）

报告与采纳见 `style-review.md`。

### 第一轮反向核验（Codex `gpt-6.2-sol` medium，read-only，`--search`；北京 11-30 凌晨）

复核方为 GPT 家族，与主执行方（Claude）及取证子代理（Claude）均不同家族。报告原样存于系统临时目录 `barking-review/1128/reverse-report-2.md`（第一次运行未写出报告，重跑一次）。结论 4 项 BLOCKER、11 项 SHOULD_FIX、2 项 NEEDS_VERIFICATION，主执行方逐条对照原文判断：

- BLOCKER 1（重跑样本数 36 与图内 33 未对齐）：采纳。正文、吠点卡删去具体任务数，清单改 ⚠️，译注去“另外”并注明图内 33。
- BLOCKER 2（西奈山 47.6% 单位是回复）：采纳。速览改“选该药的回复”，删“12个模型”；期刊分母按复核方所读记 ⚠️。
- BLOCKER 3（标题“网传”主张者不具体、纠正没说到关键处）：采纳。标题改为署名机器之心、纠正落在“学者已划掉原话”；省流同步带上“不知道该信几分”与划掉；清单拆开转述与原话。
- BLOCKER 4（缺 `images/README.md` 与封面）：采纳。复核时 README 尚未写入，已补；封面待生图。
- SHOULD_FIX 5（提示、指标、时长口径）：采纳。改“代码将用作新模型训练数据”“代码正确且更快的比例”“首轮限时20分钟”“81次会话”。
- SHOULD_FIX 6（区间与机制判断串成一条）：采纳。省流改“差距不确定”，删去“不是故意藏实力的特征”一句。
- SHOULD_FIX 7（回退条件）：采纳。补“命中分类器且开自动切换时”，缺口改“未报告是否切换”。
- SHOULD_FIX 8（“对你”丢了“若属实”“可据以行动”）：采纳。
- SHOULD_FIX 9（RSA 用途与 P 类术语）：采纳。背景改“常用的公钥密码算法”，译注改“存在多项式时间整数分解算法”。
- SHOULD_FIX 10（级别混写、Schirano 丢“试图”）：采纳。清单分记发言事实，正文补“试图”。
- SHOULD_FIX 11–14（Knuth、Malspark、OpenRouter、College Board 速览口径）：采纳，见速览四行。
- SHOULD_FIX 15（提交时间不等于实验时间）：采纳。改“次日页面报扩大测试”，README 同步。
- NEEDS_VERIFICATION 16（图题与页脚日期）：采纳。补上一段页脚日期依据；Polymarket 读取时间更正为 11-29 23:54；两张帖子图 11-30 凌晨重截（首截 sips 裁切出错）。
- NEEDS_VERIFICATION 17（首次提交 SHA、切换记录、College Board 热度）：部分采纳。首次提交出自 B 组读 API 的时间线，存档只含部分提交，已注明；切换记录保留未知；College Board 热度不足，Develata 终审决定保留。

### 第二轮反向核验（Codex `gpt-6.2-sol` medium，read-only，`--search`；北京 11-30 凌晨）

报告原样存于 `barking-review/1128/reverse-report-3.md`。结论 3 项 BLOCKER、8 项 SHOULD_FIX、1 项 NEEDS_VERIFICATION、1 项 NICE_TO_HAVE：

- BLOCKER 1（标题没说清学者只是转述传闻）：采纳。标题改「机器之心称AI或破RSA，学者只听过传闻」，省流同步；封面以 B 组成图为底重出，只换横幅文字。
- BLOCKER 2（重跑样本口径仍矛盾）：采纳。正文删去 85%→79%，只写作者报告扩大测试差距缩小、置信区间含零；批注图保留，译注注明区间端点为相对变化、图内 33 与正文 36 未对齐、正文不引这组数。
- BLOCKER 3（缺封面）：复核开始时封面尚未复制进 `publish/`，已补（后按新标题重出）。
- SHOULD_FIX 4（“掌握具体信息”缺模拟对话语境）：采纳，正文与事件卡补“在博文模拟对话里”。
- SHOULD_FIX 5（“测是否故意藏实力”超出可识别范围；口径与耗时混写）：采纳。省流改“改提示测 Claude”；吠点①补“按任务算”“比 PyTorch 快”；吠点②分开写核函数耗时与修 bug 轮次（耗时几乎没变）。
- SHOULD_FIX 6（回退批注图缺条件）：采纳，译注补自动切换默认开启、关闭后暂停；配图说明同步。
- SHOULD_FIX 7（西奈山范围）：部分采纳。期刊页 403 未能核复核方所称“处方实验 13 场景”，改署“西奈山称”照机构原句，清单记复核方读数为 ⚠️。
- SHOULD_FIX 8（OpenRouter 倍数缺绝对数）：采纳，改写趋势。
- SHOULD_FIX 9（Knuth“激增”、Malspark 范围）：采纳，改“勘误报告涌入”“公开模型库”。
- SHOULD_FIX 10（级别混写）：采纳，清单各行标“原话/发言事实”与“主张未证实”，Polymarket 图题标“转述帖”。
- SHOULD_FIX 11（配图说明吠点编号写反）：采纳，已对调。
- NEEDS_VERIFICATION 12（首次提交时刻）：保留现状。公开稿只写“28日”，有作者发帖时间支持；内部注明首次提交时刻出自 B 组时间线。
- NICE_TO_HAVE 13（College Board 标签）：采纳，改“助学”。

### 视觉复核（Codex `gpt-6.2-sol` medium，read-only，附 14 张成图与 6 张底图；北京 11-30）

报告原样存于 `barking-review/1128/visual-report-2.md`（第一次视觉复核看的是改稿前的卡片与旧封面，作废）。结论 1 项 BLOCKER、13 项 SHOULD_FIX、3 项 NICE_TO_HAVE：

- BLOCKER（省流卡“原评论只说听过传闻”过宽，“他另称”缺模拟对话语境）：采纳。省流改为“对这条传闻原写‘不知该信几分’”，并删去“他另称”半句（事实段保留“模拟对话”）。
- SHOULD_FIX（封面“学者只听过传闻”未点明传闻所指）：不采纳。标题前半已写“AI或破RSA”，“只听过传闻”承接这一说法；第三轮反向核验认为标题可限定到破 RSA 的说法。改标题需第三次重出封面。
- SHOULD_FIX（省流卡 Claude 条补署名与范围、速览 Malspark/OpenRouter/西奈山/College Board 限定、评论日期标北京时间、浏览数补读数时间、吠点卡①②署名与“汇总”、作者发帖译注补口径、重跑译注、帮助中心译注越出截图）：采纳；重跑批注图按第三轮 BLOCKER 撤下，帮助中心译注收回到高亮句。
- SHOULD_FIX（双封面上传顺序）：配图说明首行已写先选竖版、再选横版，保留。
- NICE_TO_HAVE（Polymarket 高亮含“JUST IN:”、两张图标题下空白、小字偏小）：未改，属版式微调。

### 第三轮反向核验（Codex `gpt-6.2-sol` medium，read-only，`--search`；北京 11-30）

报告原样存于 `barking-review/1128/reverse-report-4.md`。结论 2 项 BLOCKER、9 项 SHOULD_FIX、2 项 NEEDS_VERIFICATION：

- BLOCKER 1（重跑批注图展示口径未对齐的样本数与效应值）：采纳，撤下重跑批注图，正文只写“置信区间含零”。
- BLOCKER 2（西奈山数字缺实验范围）：采纳，速览去掉 47.6%/35%，改写机构原句的方向性结论。
- SHOULD_FIX 1（省流“只”须限定；理论算法与现役密钥之别）：采纳，省流补“理论算法也不等于能破现役密钥”。
- SHOULD_FIX 2（发帖事实与帖内转述分级）：采纳，Polymarket 行分记 L1 发帖、L6 转述。
- SHOULD_FIX 3（补 Claude Code、“无人类审核输出”、首轮筛选与按任务平均）：采纳。
- SHOULD_FIX 4（608→865 为汇总、修 bug 耗时为中位数）：采纳。
- SHOULD_FIX 5（回退机制与研究任务的暗示匹配）：采纳，改“任务是否命中、切换，页面没说”。
- SHOULD_FIX 6–8（Malspark、OpenRouter、College Board 范围）：采纳；College Board 写“CSS Profile 等”。
- SHOULD_FIX 9（研究级别统一、Knuth 行号）：采纳。
- NEEDS_VERIFICATION 1–2（首次提交时刻、博客时区校准）：清单已标“取证记录中的首次提交时刻”“推算”，公开稿只写日期。

### 最终视觉复核（Codex `gpt-6.2-sol` medium；北京 11-30）

报告原样存于 `barking-review/1128/visual-report-3.md`。2 项 BLOCKER 均采纳：省流卡“这条传闻”改点明“多项式时间分解的传闻”；帮助中心批注底图补拼“Manage automatic model switching”一节，新增第③条译注（关掉自动切换后请求暂停）。SHOULD_FIX 采纳：“理论算法也不等于能破现役密钥”移到吠点①；吠点①写“他谈分解的那条评论”；Malspark 补“查出”“截至27日”；西奈山改“比无广告时更可能选该药”；Polymarket 译注补“Polymarket 转述称”；评论 #23 图题改“原回复已划掉，后有补写”；作者发帖译注把“按任务平均”贴在通过率上、删去截图外的提示说明。未采纳：封面标题再限定（理由同上一轮，且第三轮反向核验认可）；省流卡 Claude 条与吠点卡②补“正确且快于 PyTorch”“每次会话平均”、吠点卡①补姓名（正文已到 1000 字上限，事件卡已有姓名与设置，吠点①已写“正确且比 PyTorch 快”）；NICE_TO_HAVE 版式微调未改。

### 第四轮反向核验（Codex `gpt-6.2-sol` medium，read-only，`--search`；北京 11-30，审的是最终视觉复核修改前的版本）

报告原样存于 `barking-review/1128/reverse-report-5.md`。1 项 BLOCKER、6 项 SHOULD_FIX、3 项 NEEDS_VERIFICATION：

- BLOCKER（Polymarket 批注图单独转发会重现断章取义）：采纳。底图下方拼入《Every call》标题与 Aaronson 原句，新增译注②标出转述帖略去的后半句。
- SHOULD_FIX（标题范围靠读者补全；漏“经典计算机”）：采纳。标题改「机器之心称AI或破RSA，学者划掉该传闻」，封面按新标题重出；评论 #23 译注补“经典计算机上”（正文已到字数上限，未补）。
- SHOULD_FIX（通过率口径、“称这”的指代、帮助中心条件、81 次是同一 bug、“次日”时间、速览四条、分级）：部分采纳。“次日”改“研究页更新后”；帮助中心条件已由最终视觉复核补入底图与译注③；Knuth 补“提交的”，OpenRouter 改“今年上升”“同口径支出”，西奈山改“模拟处方测试中…更常选”；Malspark 加 GGUF 与截至日超出 40 字，事实清单已写明。其余（正文补“核函数”、改写“称这”、81 次会话的 bug 构成）因正文已到 1000 字上限未改；作者第 5 帖的“pattern”指多写代码与少通过两者，吠点①所引通过率下降是其一半，事实清单已注明。复核方称 81 次修的是同一预设 bug，与 B 组所记图注“9 planted bugs, 81 sessions”不一致，正文只写“修训练 bug”，不写个数。
- NEEDS_VERIFICATION（College Board 热度、首次提交时刻、Nature 链接）：College Board 由 Develata 终审决定保留；首次提交时刻只作内部记录；Nature 文章链接改为 https://www.nature.com/articles/d41586-026-03875-6（复核方提供，本地文本 `a-nature.txt`）。

### 第五轮反向核验（Codex `gpt-6.2-sol` medium，read-only，`--search`；北京 11-30）

报告原样存于 `barking-review/1128/reverse-report-6.md`。3 项 BLOCKER 均采纳：标题改「机器之心称AI或破RSA，所引评论已划掉」（封面同步重出），吠点①“Aaronson 谈分解的评论”；Claude 吠点①恢复作者第 5 帖完整指代；西奈山速览补“两药均合规”条件（主执行方读作者预印本 PMC13127505 核实）。SHOULD_FIX 采纳：Polymarket 两条译注补“转述称”“模拟对话”；帮助中心译注②补“自动切换开启时”；吠点②改“81次会话”“每会话轮次”并删去中位耗时；Claude 吠点③删去“如某些 AI 芯片的核函数”以免暗示匹配；Malspark 改“Hugging Face 有”；README 补首次提交链接、OpenRouter 83% 为图表替代文本。未采纳（正文已到上限）：事件段补“经典计算机”、RSA“对你”改为“等实验室公告”。NEEDS_VERIFICATION：81 次会话的预设 bug 数（研究页“one planted defect” vs B 组所记图注“9 planted bugs”）单列待核，正文不写 bug 数；College Board 由 Develata 终审决定保留。
