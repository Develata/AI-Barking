# 1205 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。主执行方：Claude（Opus 5.5）。取证子代理：A、B 组 Claude Sonnet 5.5，C 组 Claude Haiku 5.5（与主执行方同家族，故反向核验须由异家族复核方逐行核对清单与存档）。主执行方抽查：两家联合声明原文与逐字比对、NSA 咨询文件 PP-26-4956 曲线句、Chrome 安全博客、OpenSSH 两条提交、Doomers 现行报价页与 2026-10-10 存档、TypeSafe 案例页、博文与 HN 评论 50028445 原文、Folha 葡文 118/94/10/14/108 口径、METR 脚注系数、CMI 更新页原文。

**级别写法**：两家联合声明、Chrome 安全博客、Doomers 官网各页、OpenSSH 提交、Pipedream 与 Perplexity 状态页、微软与 Hatchery 官方页、CMI 官方页为 L1；NBC 为 L4（单一匿名来源）；Schneier 博客、Tornike 博文、HN 评论为署名个人原文（正文只转述其说法，按 L6 处理，不当事实）；财联社稿（经 21 世纪经济报道转载）只作夸大实例引用；Folha 为 L4（速览写“据 Folha 报道”）。

**时间口径**：两家声明页只标 “Dec 5, 2026” / “December 5, 2026”（官方未给时刻），正文写“12月5日”不换北京日；博文页 12-05 15:20 北京（原 +04:00）；Doomers 价格页存档 2026-10-10 01:31:35 UTC（北京 09:31:35）。

## 一、两家 AI 公司：加密弱点声明（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：两家AI公司称找到加密弱点，没说哪种 | L1 | ✅ | `a-anthropic-joint.txt`、`a-openai-joint.txt` “researchers at Anthropic and OpenAI separately found weaknesses in some of the cryptography that protects the internet” | “没说哪种”：两份全文整词 grep P-256、ECC、elliptic、RSA、Curve25519、ECDSA、curve、AES、TLS 均 0 命中（`capture-log-a.md`）；声明只提 “NIST’s post-quantum standards”“lattice cryptography”（说明不受影响或无关，不是点名受影响算法） |
| 省流：OpenAI 与 Anthropic 联合声明称，测试未发布的模型时各自发现部分互联网密码技术有数学弱点，没点名算法 | L1 | ✅ | 同上；“while testing unreleased models”“The weaknesses are in the underlying mathematics” | “各自”= separately |
| 省流：说“P-256（常用加密曲线）已被破解”的，只查到一条匿名消息 | L6（署名个人博客转述匿名来源） | ⚠️ | Schneier `a-schneier-nsa.txt` “I just heard from a reliable source that ECC P-256 was broken. … I don’t know the details (and they matter)” | “只查到”= 本期检索范围内说“已破解”的只有这一处，“已破解”本身未证实。NBC 匿名人士（`a-nbc-original.txt:275`）只称研究显著缩短黑客“might be able to break” curve25519 与 P-256 的时间线、不知何时发生，不是“已破解”； 一手文件（两家声明、NSA 咨询文件 `a-nsa-csa.txt`、ONCD/NSA/CISA 联合声明 `a-cisa-joint.txt`）都没有出现 P-256；NSA 文件只写排查 “elliptic curves other than P-384 or P-521”，Valsorda 据此推论（`a-valsorda.txt` “by exclusion”），属推论，不是“已破解”的说法。P-256 为椭圆曲线（NIST 曲线），“常用加密曲线”为通俗说法 |
| 12月5日，OpenAI 与 Anthropic 发布同一份声明 | L1 | ✅ | 两页标 Dec 5, 2026；逐段 diff 只有公司名先后两处与一个逗号（`evidence-a.md` A1a） | 官方未给时刻 |
| 两家研究人员测试未发布的模型时，各自发现保护互联网的部分密码技术有数学弱点 | L1 | ✅ | “In recent months, while testing unreleased models, researchers … separately found weaknesses in some of the cryptography that protects the internet. The weaknesses are in the underlying mathematics and have always existed.” | “部分密码技术”= some of the cryptography；“一直存在”（have always existed）因字数未写；主语原文为 researchers at Anthropic and OpenAI |
| 称不影响 NIST 的后量子密码标准；对你：两家称这对公众不是即时威胁 | L1 | ✅ | “These findings do not affect NIST’s post-quantum standards and they aren’t an immediate threat to the public.” | “即时威胁”= immediate threat |
| 两家不公布方法 | L1 | ✅ | “are not publishing our methods or exact discovery timelines” | 也不公布精确发现时间线 |
| 自家系统换用后量子密码提前到2027年上半年 | L1 | ✅ | “bringing forward the migration of our own systems from several years out to the first half of 2027, with critical systems finishing migration earlier” | 只指两家自己的系统；“换用后量子密码”= 迁移（上文 “speed up the move to post-quantum cryptography”）；关键系统更早（正文因字数未写） |
| 对你：管网站的，可查证书链里有没有 P-256 签发机构密钥 | L1 | ✅ | `a-chrome-blog.txt` “As of March 15, 2027, Chrome intends to stop trusting Certification Authority (CA) keys using ECDSA P-256 (secp256r1).”；“Website operators can check if any certificate in their chain has an ECDSA P-256 CA key. If so, they should work with their CA or hosting provider to acquire and install a replacement certificate before March 15, 2027.” | Chrome 安全团队博文，页标 Dec 03, 2026；“签发机构密钥”= CA key（第一轮反向核验 BLOCKER：原稿“不再信任……的机构”把 CA 密钥写成整个机构，已改）；日期之后访问此类站点显示整页警告（原文） |
| 吠点①：财联社稿题称谷歌和火狐开发商“将淘汰加密算法 P-256” | 夸大实例 | ✅ | `a-cn-21jingji-p256.txt` 标题“谷歌和火狐开发商火速宣布：将淘汰加密算法P-256”（21 世纪经济报道 12-06 10:45 转载，注明来源财联社；图 `08-exaggeration-cn.png`） | 原标题“P-256”前无空格，正文按排版规则加空格；“火狐”= 原题“火狐开发商”（Mozilla），同文写 Mozilla 未提供具体时间表 |
| 吠点①：Chrome 原文是“打算”从2027年3月15日起不再信任签发机构的 P-256 密钥，网站自己的 P-256 密钥只是“强烈鼓励”换掉 | L1 | ✅ | `a-chrome-blog.txt` “As of March 15, 2027, Chrome intends to stop trusting Certification Authority (CA) keys using ECDSA P-256”；“We strongly encourage website operators to migrate their own server’s keys away from ECDSA P-256” | 范围是 CA 密钥；站点服务器密钥原文无日期、无强制 |
| 吠点②：声明没点名算法 | L1 | ✅ | 见标题行 grep | |
| 吠点②：P-256“已被破解”的说法，只查到密码学家 Schneier 转述的匿名消息，他自称不知细节，也说密码学家的“破解”和常人理解不同 | 署名个人博客（L6） | ✅（确认其说法存在，不证实“已破解”） | `a-schneier-nsa.txt:84` “EDITED TO ADD: I just heard from a reliable source that ECC P-256 was broken. (Remember that cryptographers have a different definition of “broken” than normal people do.) I don’t know the details (and they matter)” | 博文页 Posted on December 3, 2026；补记时刻未标（图 `03-schneier-p256-full.png`）。“只查到”：本期检索到的一手与媒体来源中，说“已破解”的仅此一处；NBC 匿名人士只说时间线缩短（见省流行）；Valsorda（`a-valsorda.txt:55` “by exclusion”）、Rogers 据 NSA 文件推论 P-256 受牵连，是推论，不是“已破解”的说法 |

## 二、Doomers：AI 刷屏发布的报价（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：一篇博文称四款 AI 产品刷屏是花钱买的 | 个人博文 | ✅ | `b-blog.txt` “It looks like someone built a great demo and went viral on their own. In reality, they paid Doomers AI $100,000 (actually $200,000 now) to organize it.” | 署名博文，转述其说法 |
| 省流：推广机构官网只写了单次发布起价20万美元 | L1 | ✅ | `b-ds-rates.txt` “Doomers AI launches start at $200,000 and are scoped to the announcement”；首页 `b-ds-home.txt` “Launches start at $200,000.” | “单次发布”= launches … scoped to the announcement；“只写了起价”：Doomers 全站无任何客户实付金额（`evidence-b.md` B2-7） |
| 12月5日，博主 Tornike 发文称 | 个人博文 | ✅ | `b-blog.txt` 页标 December 5, 2026；元数据 +04:00 → 北京 12-05 15:20 | 作者 Tornike Onoprishvili |
| TypeSafe、Tavus、Tacit、Truffle 四款 AI 产品在海外社媒刷屏的发布，是付钱请推广机构 Doomers 办的 | 个人博文 | ✅ | `b-blog.txt` “Four recent AI launches on X: TypeSafe AI (Jev), Tavus (Griffin), Tacit, and Truffle.”；“they paid Doomers AI … to organize it” | “海外社媒”= X（平台名规则）；“刷屏”对应博文 “at the top of your feed” |
| 四家都在 Doomers 客户名单上 | L1 | ✅ | `b-ds-home.txt` “AI companies we have launched” 名单含 TypeSafe AI、Truffle、Tacit、Tavus；各案例页 `b-cs-*.txt` | Tavus 页措辞为 “Doomers AI handled the amplification”（不是 “ran the launch”）；TypeSafe、Tavus 在 10 月存档首页已列出（B3-3） |
| Doomers 报价页现写起价20万美元 | L1 | ✅ | `b-ds-rates.txt`（2026-12-06 23:42 北京取）；图 `14-doomers-price-now.png` | |
| 10月10日的存档写10万美元起 | L1（存档） | ✅ | `b-wb-agency-20261010013135.txt` “Doomers launches start at $100,000 and are scoped to the announcement”；图 `15-doomers-price-oct.png` | web.archive.org 快照 2026-10-10 01:31:35 UTC（北京 09:31:35）；改价日期未知（B2-3） |
| 对你：Doomers 称它安排的每条创作者帖都带平台的“付费合作”标签 | L1 | ✅ | `b-faq.txt` “Every creator post we place carries X's paid partnership label.”；`b-terms.txt` §9 同义 | 限于创作者推广帖（creator post），不含创始人本人发帖 |
| 对你：平台规则也要求标 | L1 | ✅ | `b-x-policy.txt` “Posts that are part of a Paid Partnership published as an organic Post must have the “Paid Partnership” disclosure on.” | X 帮助中心页，浏览器取得（curl 被 403），存档前已删去登录头信息行 |
| 对你：刷到满屏的产品演示，先找这个标签 | 编辑建议 | ✅ | 依据上两行 | 只是看标签；不判断具体帖子是否违规 |
| 吠点①：博文称四家“付了10万美元（现在是20万）” | 个人博文 | ✅ | `b-blog.txt` “$100,000 (actually $200,000 now)” | 意译 “paid … to organize it” |
| 吠点①：官网起价，都没写谁实付多少 | L1 | ✅ | `b-ds-rates.txt`、`b-wb-agency-20261010013135.txt` “start at”；B2-7 全站无实付金额 | |
| 吠点①：文中依据是论坛网友对 TypeSafe 的推测“至少10万”和官网起价 | HN 评论（L6） | ✅（确认评论内容与博文归因，不证实付款） | `b-hn-cootsnuck.json`（HN 50028445，2026-10-10 01:03:04 UTC）“they paid at least $100K [1] for "organic" buzz”，[1] 链接即报价页；博文自述 “a Hacker News commenter (cootsnuck) pointed out … noting that TypeSafe paid at least $100K” | “论坛”= Hacker News；“推测”：评论者以报价页起价为依据，未给付款凭证。评论只说 TypeSafe，起价不证明任何一家实付；博文首段把 “at least” 去掉写成四家实付 |
| 吠点②：Doomers 称把 TypeSafe 的发布公告先铺给80到100个指定账号 | L1 | ✅ | `b-cs-typesafe.txt` “Doomers AI seeded the announcement to between 80 and 100 specific accounts: engineers, founders, builders and creators” | 只此一场有该数字；未写这些账号是否全部有偿 |
| 吠点②：“此后靠自己传开” | L1 | ✅ | 同页 “From there the launch travelled on its own. It was picked up organically around the world” | |
| 吠点②：它自报创始人主帖4020万次浏览，没说多少来自铺帖 | L1 | ✅ | 同页 “40.2M views from a founder account that had 1,500 followers”；全页无铺帖与自然传播的比例 | 4020万 = Doomers 自报创始人主帖口径，不是整场推广；fxtwitter 另一时刻读数 40,258,119（`b-fx-typesafe.json`，约 40.3M），取数时刻不同，不作同一数值的复核 |
| 吠点③：Doomers 称它安排的创作者帖都带标签，但案例页没列出这些帖，没法逐条核对 | L1 | ✅ | 标签承诺见 `b-faq.txt`、`b-about.txt`、`b-terms.txt`；各案例页只链创始人/公司主帖（B3-4、B4） | 不写“没有标签”；HN 上有人称看到“有带有不带”（50775138，无链接，L6，不进正文） |

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 微软发 MAI-Transcribe-2.5 转写模型，称1小时音频推理约6秒 | L1 | ✅ | `c-c-mai-news.txt` “processes an hour of audio in under 6 seconds”；`c-c-mai-model.txt` “Latency (model inference) 1hr audio → 6s” | 厂商内部测量，只算模型推理，不含上传排队；新闻页元数据 12-04 01:02 北京 |
| Hatchery 自测：智能体直查原始日志，记忆基准85.7%、成本4.73美元 | L1 | ✅ | `c-c-hatchery.txt` “On DolphinBench … the raw-log approach scores 85.7% at $4.73”；表注 “DolphinBench (600 tasks, GPT-5.6 Luna high effort, GPT-5.6 Sol judge, $0 ingest)” | Hatchery 自家产品；“记忆基准”= DolphinBench；对比行 Graphon、Supermemory 为自报；LongMemEval V2 79.8% 低于 AgentRunbook-C 81.2%（未进图）；博文 12-02 |
| 微软预印本：Freehand 框架11种前沿设置均胜原厂，单基准上弱模型原厂反胜 | L1 | ✅ | `c-c-freehand.txt` / `c-c-arxiv-freehand.txt` “It outscores the first-party harness of every model (Codex, Claude Code, and Gemini CLI) in all 11 settings, by 5.1 points on average at 49% lower cost”；“while with lower-tier models the first-party harnesses win again”；`c-c-freehand.txt:49` “One benchmark … On all three lower-tier models the first-party harness still helps, leading Freehand by 5.1 to 6.7 points” | arXiv 2612.02442，12-02 02:59 北京提交，未同行评审；“原厂”= 各模型自家框架；11 种设置的构成未枚举核对 |
| Pipedream 称部分密钥泄露，Perplexity 暂停相关连接器 | L1 | ✅ | `c-c-pipedream-status.txt` “API keys belonging to end users of a subset of our customers were compromised.”；`c-c-perplexity-status.txt` “we have disabled Pipedream-powered connectors as a precaution while the incident is investigated.” | Pipedream 12-05 01:27 北京停服；Perplexity 称自身存储的用户数据与凭据未受影响、暂无迹象表明 OAuth 令牌受影响 |
| 据 Folha 报道，巴西一审判谷歌赔200万雷亚尔，涉营利 AI 假医生频道 | L4 | ⚠️ | `c-c-pt-folha-eq.txt`、`c-c-folha-replaced.txt` “A São Paulo court ordered Google to pay R$2 million … for keeping monetized YouTube channels in which avatars created with generative artificial intelligence posed as doctors. The ruling can be appealed.” | 一审、可上诉；判决须让政府所列 108 个网址相关内容下线（含 Google 原本保留的 14 个）；原告索赔 1 亿雷亚尔；判决书未取得 |
| Alpöge 称证明黎曼猜想，克雷研究所称从公告到人类严格理解“必定艰难” | L1 | ✅ | `c-c-clay-update.txt:108` “The announcement by Levent Alpöge on 20 November 2026 that a proof of the Riemann Hypothesis had been found and formally verified …”；“The journey from this announcement to the required state of rigorous human understanding will undoubtedly be arduous.” | CMI 只评“从该公告到人类严格理解”的过程，不是认可证明；12-04 17:23 北京；书面原文无“奖金归属未定”，该说法仅见 IT 之家对播客的转述（未收） |

不收：公安部网安局 AI 大模型监督检查通报（C9，已核原文，Develata 终审决定不收（2026-12-07））；METR 困惑度断点笔记（C6，圈内；两家 β 用的损失指标不同，WorkBuddy 扫描“差 3.4 倍”的横向比较不成立）；Claude 遥控无人机（C4，个人演示，无成功率）；Mistral Vibe、MiniMax M4 与 FLE、IBM 通用智能体评测、矩阵乘法布尔电路解读、Arena“中美差 90 分”、Meta Muse 分责、Qwen Search-ASR、Antigravity 配额（见派工单“不收”）。

## 四、卡片与批注

卡片日期“12月6日”为北京时间取证与制作日。批注底图：`joint-statement-raw.png` 裁自 `01-joint-statement.png`（正文栏，sips 裁 x270–830、y365–1015）；`chrome-p256-raw.png` = `05-chrome-p256-distrust.png`（深色页）；`schneier-p256-raw.png` = `03-schneier-p256-full.png`；`doomers-price-now-raw.png` = `14-doomers-price-now.png`；`doomers-price-oct-raw.png` = `15-doomers-price-oct.png`（Wayback 查看器渲染）；`doomers-seeding-raw.png` = `18-launch-seeding.png`。取证截图均捕获于北京时间 2026-12-06 23:4x 至 12-07 00:3x（`capture-log-a.md`、`capture-log-b.md`）；六张批注底图逐张对过日志，均在 12-06：`01` 23:48:01、`03` 23:49:22、`05` 23:51:09（`a-shots-log.jsonl`），`14` 23:52:17、`15` 23:52:50、`18` 23:54:54（`capture-log-b.md`），页脚“2026-12-06 存档”无误。

| 批注 · 译注 | 原句 | 印图译注 | 结果 | 备注 |
|---|---|---|---|---|
| joint-statement ① | “separately found weaknesses in some of the cryptography that protects the internet.”（`a-anthropic-joint.txt`） | 两家各自发现，保护互联网的部分密码技术存在弱点。 | ✅ | rects 手量（publish-check 后重渲时 OCR 把 internet 读成 intemet） |
| joint-statement ② | “they aren’t an immediate threat to the public.”（同上） | 这些发现对公众不构成即时威胁。 | ✅ | rects 手量（OCR 对 aren’t 置信度 47） |
| chrome-p256 ① | “As of March 15, 2027, Chrome intends to stop trusting Certification Authority (CA) keys using ECDSA P-256 (secp256r1).”（`a-chrome-blog.txt`） | Chrome 打算从 2027 年 3 月 15 日起，不再信任证书签发机构（CA）使用 ECDSA P-256（secp256r1）的密钥。 | ✅ | |
| schneier-p256 ① | “I just heard from a reliable source that ECC P-256 was broken.”（`a-schneier-nsa.txt`） | 我刚从可靠消息来源听说，ECC P-256 被破解了。 | ✅ | |
| schneier-p256 ② | “Remember that cryptographers have a different definition of “broken” than normal people do.”（同上） | 记住，密码学家对“破解”的定义和普通人不一样。 | ✅ | |
| schneier-p256 ③ | “I don’t know the details (and they matter)”（同上） | 我不知道细节（而细节很重要）。 | ✅ | 第二轮视觉复核建议补，对应吠点②“他自称不知细节” |
| doomers-price-oct ① | “Doomers launches start at $100,000 and are scoped to the announcement”（`b-wb-agency-20261010013135.txt`） | Doomers 的发布服务起价 10 万美元，按公告定范围。 | ✅ | |
| doomers-price-now ① | “launches start at $200,000 and are scoped to the announcement”（`b-ds-rates.txt`，原句主语 Doomers AI） | Doomers AI 的发布服务起价 20 万美元，按公告定范围。 | ✅ | quote 从 “launches” 起：OCR 把 “AI” 读成 “Al” |
| doomers-seeding ① | “seeded the announcement to between 80 and 100 specific accounts”（`b-cs-typesafe.txt`，原句主语 Doomers AI） | Doomers AI 把这条公告定向分发给 80 到 100 个指定账号。 | ✅ | 同上 |
| doomers-seeding ② | “From there the launch travelled on its own.”（同上） | 此后，这次发布靠自己传开了。 | ✅ | |

## 五、待审点（交反向核验）

- 吠点②“只有”：Valsorda、Rogers 等据 NSA 文件推论 256 位曲线可能变弱，算不算“点名”。→ 第一轮反向核验认为算（Valsorda 原文 “explicitly calling out the P-256 elliptic curve (by exclusion)”），已把吠点②改为“说‘已被破解’的只有”。
- 标题“两家AI公司称找到加密弱点”：原文主语是两家研究员（researchers at …），标题用公司作主语。→ 复核方未提异议；事件段已写“两家研究人员”。标题保留。
- Doomers 吠点①“论坛网友推测”：评论者以报价页起价为依据写 “at least”，称“推测”是否准确。→ 复核方要求写明只针对 TypeSafe，已改。

## 六、反向核验

### 第一轮（Codex `gpt-6.2-sol` medium，`barking review --reverse --reviewer codex`，2026-12-07）

结论 3 项 BLOCKER、6 项 SHOULD_FIX、1 项 NEEDS_VERIFICATION。主执行方逐条对照存档：

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| B1 | Chrome 不信任的是“使用 ECDSA P-256 的 CA 密钥”，正文“不再信任……的机构”写成了整个签发机构 | 采纳（`a-chrome-blog.txt:141`、`:143` “has an ECDSA P-256 CA key”） | 对你改为“查证书链里有没有用 P-256 的签发机构密钥”；吠点①改为“不再信任这类密钥”，日期移入吠点①；译注改为“不再信任证书签发机构（CA）使用 ECDSA P-256 的密钥” |
| B2 | NBC 匿名人士只说破解时间线缩短（“might be able to”），与 Schneier 转述的“已破解”不同口径；Valsorda 原文 “explicitly calling out … P-256 (by exclusion)”，“点名的只有”不成立 | 采纳（`a-nbc-original.txt:275`、`a-valsorda.txt:55`） | 吠点②改为“说 P-256‘已被破解’的，只有密码学家 Schneier 转述的匿名消息，他自称不知细节……”，删 NBC；省流改为“‘已被破解’只来自匿名消息”，该行改 ⚠️ |
| B3 | 速览“克雷研究所称，黎曼猜想证明走到人类严格理解”读作 CMI 认可证明存在；原文是“从该公告到”严格理解 | 采纳（`c-c-clay-update.txt:108–109`） | 改为“Alpöge 称证明黎曼猜想，克雷研究所称到人类严格理解‘必定艰难’” |
| S1 | “新模型”“不影响后量子加密标准”“换新加密”模糊 | 采纳 | 改“未发布的模型”“NIST 的后量子加密标准”“换用后量子加密”；“关键系统更早”因字数未写（清单注明） |
| S2 | 标签承诺限于 “Every creator post we place”；“官网没列出一条……外人无从核对”扩大范围 | 采纳（`b-faq.txt:134`） | 对你改“它安排的每条创作者帖”；吠点③改“它的案例页没给出具体推广帖，读者没法逐条核对” |
| S3 | “至少10万”只指 TypeSafe | 采纳（`b-hn-cootsnuck.json`、`b-blog.txt:32`） | 吠点①改“对 TypeSafe 的推测” |
| S4 | “首帖”应为“这条公告”；4020万是机构自报的创始人主帖口径；fxtwitter 读数≈40.3M，不能称“一致” | 采纳（`b-cs-typesafe.txt:70`、`:172`） | 吠点②改“把 TypeSafe 的发布公告先铺给……它自报创始人主帖4020万次浏览”；清单删“一致” |
| S5 | Freehand 弱档反转只在单个基准上 | 采纳（`c-c-freehand.txt:49`） | 速览改“11种前沿设置均胜原厂，单基准上弱模型原厂反胜” |
| S6 | Folha：省掉“营利”“可上诉”；L4 不可标 ✅；外国司法风控 | 采纳前两点（`c-c-folha-replaced.txt:159`、`c-c-pt-folha-eq.txt:625`） | 速览改“巴西一审……营利 AI 假医生频道”，该行改 ⚠️；风控：判的是平台内容责任，不涉外国政府与政治，主执行方判断可留；Develata 终审决定保留（2026-12-07） |
| N1 | 批注页脚统一“12月6日存档”，取证跨到 12-07 | 已核，无需改 | 六张底图逐张对过日志，均 12-06（见第四节） |

### 第二轮（与视觉复核合并，Codex `gpt-6.2-sol` medium，`barking review --visual --reviewer codex` 加附“第二轮短审”一节，2026-12-07）

只审第一轮后改动的句子。均为措辞与范围意见，没有新的数字、日期、专名或主张者错误；按 EDITORIAL“收敛”一条，主执行方返修后对照清单自查，不开第三轮。

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| R2-1 | 速览克雷研究所一行仍漏 “from this announcement” | 采纳 | 改“克雷研究所称从公告到人类严格理解‘必定艰难’” |
| R2-2 | 吠点①“这类密钥”独立成图时无先行词；稿题应为“火狐开发商” | 采纳 | 改“不再信任签发机构的 P-256 密钥”；恢复“火狐开发商” |
| R2-3 | “只有”把检索结果写成全称 | 采纳 | 省流与吠点②改“只查到” |
| R2-4 | “加密”“后量子加密标准”缩窄 cryptography 与 NIST 标准；迁移句漏关键系统 | 部分采纳 | 改“密码技术”“后量子密码标准”“换用后量子密码”；“关键系统更早”与“一直存在”因 1000 字上限不写（清单注明） |
| R2-5 | 吠点③“它安排的帖”扩大到所有帖 | 采纳 | 改“它安排的创作者帖”“案例页没列出这些帖” |
| R2-6 | “源自”把一条引用写成已查明的源头 | 采纳 | 改“文中依据是论坛网友对 TypeSafe 的推测‘至少10万’和官网起价”（`b-blog.txt:32`、`:40` 为博文“What it costs”一节仅有的两项依据） |
| R2-7 | 速览 Folha“号”弱化频道口径，可补“可上诉” | 部分采纳 | 改“涉营利 AI 假医生频道”；“一审”已表明未终审，40 字上限放不下“可上诉”，清单注明 |
| R2-8 | Chrome 译注补 secp256r1 | 采纳 | 已补 |

## 七、视觉复核

Codex `gpt-6.2-sol` medium（`barking review --visual --reviewer codex`，附 12 张成图与 6 张批注底图），2026-12-07。

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| V1 | `publish/` 缺 `00-cover.png` | 采纳 | 送审时封面尚未选定；已选 A 组并叠角标后复制进来 |
| V2 | 速览第 8 条漏“从该公告” | 采纳 | 同 R2-1，已重渲 `02-roundup.png` |
| V3 | `04-bark-1.png` ① 没交代 CA 密钥 | 采纳 | 同 R2-2，已重渲 |
| V4 | `06-chrome-p256.png` 标题落在“签发机构”，译注漏 secp256r1 | 采纳 | 标题改“Chrome 对 P-256 CA 密钥的计划”，译注补别名 |
| V5 | `05-joint-statement.png` 译注“部分密码”易读成登录密码 | 采纳 | 改“部分密码技术” |
| V6 | 深色底批注（`10`–`12`）高亮压暗，对比约 3.3:1 | 不采纳 | 主执行方在复核后打开四张拼图与 `12` 的 1080 宽原尺寸裁切：`10`、`11` 价格句清楚；`12` ② 橙字偏暗但可读，且下方有中文译注；改高亮样式要改 `barking card` 模板，非本期范围 |
| V7 | `07-schneier-p256.png` 原文偏小、上方留白 | 不采纳（意见成立，交终审） | 1080 宽原尺寸裁切看，原文字高约 18 像素，两条高亮句可读但偏小，下方有中文译注；要放大须用窄栏重截底图并重做 OCR 定位，本期未做 |
| V8 | 高亮尾部带进标点；速览“1小／时”“雷亚／尔”跨行 | 不采纳 | 不影响事实与可读性 |

### 第二轮视觉复核（Codex `gpt-6.2-sol` medium，附封面与全部 13 张成图、6 张底图，2026-12-07）

结论 PASS，无 BLOCKER；封面逐字、角标、顺序与归属均核过。注：本轮由 `barking review` 重新生成提示词（`visual-prompt-3.md`），主执行方追加的“重点”说明未进入该文件，复核方按标准提示词全量复核。

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| V2-1 | 深色底批注高亮压暗（同 V6） | 不采纳 | 见 V6 |
| V2-2 | `07` 原文偏小；“不知细节”只在小字原文里 | 部分采纳 | 补第三条批注 “I don’t know the details (and they matter)”；重截底图未做（同 V7） |
| V2-3 | `12` “铺帖”“铺给”易读成 80–100 个账号都发了帖 | 采纳 | 批注标题改“TypeSafe 公告的定向分发”，译注改“定向分发给”；正文“先铺给……指定账号”不涉及是否发帖，保留 |
| V2-4 | `08` “平台规则也要求标”范围 | 不采纳 | X 规则管的是以普通帖子发布的付费合作内容（`b-x-policy.txt`），Doomers 安排的创作者帖正属此类，句子范围无误 |
| V2-5 | 高亮带进标点；速览断行；封面地球下缘贴近标题 | 不采纳 | 不影响事实与可读性 |
