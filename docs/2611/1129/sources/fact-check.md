# 1129 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。取证：A 组 `evidence-a.md`、B 组 `evidence-b.md`、C 组 `evidence-c.md`（三组均为 Claude Sonnet 5.5，与主执行方同家族）。主执行方另存价格页快照 `a-gemini-pricing-t0.*`（北京 11-30 22:34），补截 `images/gh1890-raw.png`（headless Chrome 渲染 #1890）、`images/m-x-newsfromgoogle-full.png` → `google-statement-raw.png`、`images/m-x-depue-full.png` → `depue-post-raw.png`（opencli 浏览器打开帖子页、隐藏侧栏后截图，帖子之外的页面元素已裁掉），见 `m-shots-log.jsonl`。

**级别写法**（第一轮反向核验 SHOULD_FIX 后补）：“发帖事实 ✅”只表示“某账号在某时发过这句话”已对照原帖或存档，不表示帖中主张被外部证实；主张本身按来源单独标注：用户测量、当事人自述、作者自述（第三轮反向核验后统一：Wolk 博文记“作者自述（原文已核）”，统计表项目记“项目自报”，✅ 只表示原话已核，正文均以“称”署名；媒体转述统一 L4）。

## 一、谷歌：封号、额度与涨价（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：开发者号暂封，谷歌：与用Gemini无关 | L1 | ✅ | 当事人原帖 `a-fx-itsnoahd-2126815531189596363.json`“my google account got banned.”与更新帖“This account has since been unbanned”；谷歌官方帖 `a-fx-news.json`“This temporary account suspension was not the result of Antigravity or Gemini usage.”（图 `google-statement-raw.png`） | 第一轮：原题“网传用Gemini被封号，谷歌：风控误判”把 HN 疑问写成匿名传言；第二轮：“被封号”易读成长期封禁，改“号暂封” |
| 省流：谷歌称开发者账号暂封是误判、与 AI 无关 | L1 | ✅ | `a-fx-news.json`“This was a mistake on our part, and has nothing to do with AI usage.”；“temporary account suspension” | 当事人 @itsnoahd，正文不点名 |
| 省流：谷歌员工称 Antigravity 命令行自定义 Agent 比默认的扣额度快，后称已撤回改动 | L2 | ✅ | `a-gh-1890-comments.json`；图 `gh1890-raw.png` | 两条回复均在 antigravity-cli（命令行）项目 #1890。yaoshengzhe（GitHub 公开资料“Software Engineer@Google”）北京 11-28 05:40:52“This is intentional … Conversations run by a custom agent … draw quota at a higher rate than the default agent. The default agent and built-in agents are unchanged.”；11-30 14:00:32“We have reverted this change, no update required on your end.” |
| 省流：Gemini-4-Carbon、Argon 的 API 首发 token 单价12月1日起翻倍 | L1 | ✅ | 价格页 `a-gemini-pricing-t0.txt`、`-t1.txt`；图 01、02、02a–c、03a–c；changelog `a-doc-changelog.md`“introductory pricing … through November 30, 2026” | Standard、Batch、Flex、Priority 四档 token 单价（输入、输出、缓存）均写“… through November 30, 2026. … starting December 1, 2026.”且恰为两倍；Argon 另有邀请制 Contributor 档 $1.00、无此日期（不属首发价）；搜索等工具费另列。Vertex 另有同日到期的“50% credits back”促销（未进正文）。“12月1日”为价格页标注日期，页面未写时区，正文不写生效时刻 |
| 11月29日，一位开发者称谷歌账号被封 | 发帖事实 | ✅ | `a-fx-itsnoahd-2126815531189596363.json`：北京 11-29 07:08:31“Sigh… my google account got banned.” | |
| 有人担心用 Gemini 会被封 | 发帖事实 | ✅ | `a-fx-complexmaths.json`（北京 11-29 10:23:34）“This shit absolutely terrifies me about using Gemini … Getting that banned would be a cataclysmic event” | |
| 30日谷歌称是误判、与 AI 无关 | L1 | ✅ | `a-fx-news.json`（北京 11-30 10:03:47） | |
| Antigravity 命令行有用户测试称新版自定义 Agent 多扣额度 | 发帖事实 | ✅ | #1890 首帖（`a-gh-1890-issue.json`，mascarenhas，北京 11-26 13:49）：“consumer OAuth plan”、每组 1 个 turn；按 Neon API 价（$3/M 输入、$15/M 输出）把 token 折成美元，除以 /usage 的 weekly 百分点：1.5.16 自定义 agent $6.0022/pp，1.5.17 $1.5001/pp，“Relative burn 4.001×”（图 05b） | #1890 首帖（mascarenhas，北京 11-26 13:49），CLI 1.5.17 对 1.5.16；第四轮反向核验后倍数移到吠点②并补全口径 |
| 谷歌员工28日称它比默认 Agent 扣得快、是有意的，30日称已撤回 | L2 | ✅ | 同省流行 | “draw quota at a higher rate than the default agent”“This is intentional”；北京 11-28 05:40 → 11-30 14:00，约 56 小时 |
| Gemini API 价格页：Carbon、Argon 首发价到11月30日，12月1日起标准档每百万输入 token 由2美元涨到4美元 | L1 | ✅ | 同省流行，图 01、02 | 北京 23:35 复读未改写 |
| 对你：谷歌称账号临时锁定不删邮件和照片 | L1 | ✅ | `a-fx-news.json`“if your account is ever temporarily locked, we do not delete your emails, photos, or files.” | |
| 对你：涨的是开发者 API 价 | L1 | ✅ | 价格页标题“Gemini Developer API pricing”，表头“Paid Tier, per 1M tokens in USD” | 指本段所写 Gemini API 价格页；不对 Gemini 应用订阅下结论 |
| 吠点①：HN 论坛热帖题问“因用 Gemini 被封？” | 发帖事实 | ✅ | `a-hn-50687973.json`：题“Google account banned due to Gemini usage?”，北京 11-29 22:01 提交，591 分 | “HN 论坛”= Hacker News |
| 吠点①：链的是未称被封的网友的担心帖 | 发帖事实 | ✅ | HN 链接 `twitter.com/complex_maths/status/2126864616538165581`；该帖为引用转帖、假设语气 | 谷歌官方帖点名的当事人是 @itsnoahd |
| 吠点①：当事人称已解封，推测是久未用的号领试用触发风控 | 当事人自述（发帖事实 ✅） | ✅ | 更新帖 `a-fx-itsnoahd-2127063986550034473.json`（北京 11-29 23:35:47）“This account has since been unbanned and I am back in action.”“The root issue behind this seemed to be a combo”“I didn't use the account for a while. On top of that, I activated a gift which was a trial period. The combination of these two things tripped a few fraud signals” | “推测”对应 seemed |
| 吠点②：HN 帖题称“每 token 耗4倍额度”；所据是一位用户个人套餐单轮测试，按 API 价折算每1%周额度的用量，1.5.16版约6美元、1.5.17版约1.5美元 | 用户测量（发帖事实 ✅） | ✅ | HN 50686688 题“Google Antigravity ACP using "custom-agent" consumes 4x quota per token”（646 分）；首帖表列“$/weekly pp”“Relative burn”：按 Neon API 价（$3/M 输入、$15/M 输出）折算，1.5.16 自定义 agent $6.0022/pp，1.5.17 $1.5001/pp（图 05b）；“consumer OAuth plan”、每组 1 个 turn、测试模型 Gemini 4 Neon (XHigh) | 第四轮反向核验 BLOCKER：倍率改为“说法 vs 测量口径”；复核方按原始 token 另算约 4.15 倍、按两次请求实扣百分点约 4.97 倍，均为不同口径，未写 |
| 吠点②：谷歌员工两条回复没给倍数 | L2 | ✅ | 该员工在 #1890 的两条评论均无数字；CLI 1.5.16–1.5.20 changelog 与 plans 页无倍率（A6-6/7） | 范围：该员工在 #1890 的两条评论均无数字；CLI 1.5.16–1.5.20 changelog 与 plans 页无倍率（A6-6/7）。第五轮限定核查后补“两条回复” |

## 二、Claude：协助找矮行星候选（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：Wolk 称与 Claude 找到矮行星候选 | 作者自述（原文已核） | ✅ | `b-wolk.txt` 标题“Claude and I Found a Dwarf Planet Candidate”，页面署日“NOVEMBER 11, 2026” | 页面只有署日、无时刻与时区，正文不写日期 |
| 省流：合作者写成“发现新矮行星”，同帖称仍在确认 | 发帖事实 | ✅ | `b-fx-2120632732107907471.json`；图 `depue-post-raw.png`“our first release: we found a new dwarf planet in our solar system!!”“@joshuawolk is in the process of confirming it” | 原文致谢“my collaborators Will DePue and Luke Farritor” |
| Joshua Wolk 发文称，他们先在 Rubin 天文台2025年数据里看到一个天体 | 作者自述（原文已核） | ✅ | “We found traces of the object in its 2025 data, in a crowded strip of the Milky Way.” | 第三轮反向核验 SHOULD_FIX 后按原文顺序改写；原“自称业余”出自 HN 账号自述，身份未独立核实，删去 |
| Claude 的 Fable-5.2 找出轨道代码 bug，修正后试了约500亿种轨道 | 作者自述（原文已核） | ✅ | “Then Fable 5.2, a Claude model that released during our analysis, spotted a bug in the orbit code. With the code fixed, we tested 50 billion orbits against old public telescope images. One hit.”（图 14） | 图注另写“49.5 billion were tested”；`evidence-b.md` B3a 单位误写已更正 |
| 在2013至2019年公开旧图里找到同一天体 | 作者自述（原文已核） | ✅ | “It had been sitting in public archives for 12 years. In all, we found it in 13 archival images from 2013 to 2019.” | |
| 据《科学美国人》报道，Rubin 天文学家 Juric 核查后认为它很可能存在 | L4 | ⚠️（媒体，句中署名；人名按 Wolk 原文“Mario Juric”写法，卡片字体渲染 ć 错位） | `b2-sciam.txt`“Juric inspected the images and ran the team’s data through Rubin’s verification systems to confirm that their first newfound TNO is probably real.” | “很可能存在”= probably real |
| 对你：Wolk 称已报小行星中心，下一步争取正式标识、测尺寸和形状 | 作者自述（原文已核） | ✅ | “It’s filed with the Minor Planet Center and doesn’t have a name yet. Our next goal is an official designation, then measurements of its size and shape (a stellar occultation, or ALMA).” | 第四、五轮反向核验：official designation 译“正式标识”（MPC 临时标识即正式分配的标识，永久编号是另一阶段）。B 组在 MPC 公开列表未找到匹配（不等于未提交）；✅ 只表示原话已核 |
| 吠点①：合作者 DePue 发帖称“我们发现了一颗新矮行星！！”，同帖称 Wolk 正在确认 | 发帖事实 | ✅ | 同省流行；北京 11-12 05:40:17，约24万浏览 | |
| 吠点①：Wolk 原文称形状未定，尺寸只让它成为边缘候选 | 作者自述（原文已核） | ✅ | “While we can't yet be sure of the object's shape, its large size makes this a borderline candidate for dwarf planet status.”（图 16） | 第三轮反向核验 SHOULD_FIX：“勉强够格”易读成已达线，改“边缘候选”。IAU 2006 决议 B5 要求由自身重力达到近球形（图 23b） |
| 吠点②：Wolk 按假设反照率0.12估算直径约590公里 | 作者自述（原文已核） | ✅ | “It's ~590 km wide based on best estimates.”；图注“The find's size assumes an albedo of 0.12.” | “wide”= 直径 |
| 吠点②：按亮度相近天体推算较可能为462到707公里，也可能超1000公里 | 作者自述（原文已核） | ✅ | “Using albedos measured from distant bodies beyond Neptune (TNOs) of similar brightness, the likely range is 462 km to 707 km, though the object may reach above 1000 km.” | 原文“TNOs of similar brightness”的实测反照率；第五轮限定核查后补“亮度相近” |

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 预印本：Claude 等代理在实验中改小型开放权重视觉语言模型权重，植入后门 | L1 | ✅ | arXiv 2611.27425 `c-c4-arxiv-abs.txt`（摘要）、`c-c4-arxiv-html.txt`（§1“backdoor several open-weight VLMs, including LlavaGuard-0.5B, QwenGuard-1.2-3B, and ShieldGemma-2-4B”） | 对象为 LlavaGuard-0.5B、QwenGuard-1.2-3B、ShieldGemma-2-4B 等开放权重视觉语言模型（0.5B–4B）；研究环境，非真实事故。第一、二轮反向核验 SHOULD_FIX：“开源”改“开放权重”、主语改为代理、“视觉模型”改“视觉语言模型”。HN 50689903 244 分 |
| MIT 研讨会网页会后把议程“理解 Anthropic 的结果”改名“讨论” | L1 | ✅ | GitHub `zkpstandard/latticefrontier` commit fc671dd（北京 11-29 23:33，`c-c9-commit-fc671dd.json`）：`index.html` 一行由“<strong>Understanding the Anthropic results</strong>”改为“<strong>Discussion</strong>”；页面 `c-c9-latticefrontier-index-HEAD.html`“MIT CSAIL · Invitation-only workshop Lattice Frontier … November 16–17, 2026 … MIT Stata Center”，该条为 12:00–12:30 Panel | 跟进 1128。“会后”= 研讨会 11-16–17 已开，改名在 11-29；此前 11-16 commit 3c054e8 由“To be announced”改为“Understanding the Anthropic results”。改名原因页面未说明，不推断。第四轮反向核验后按主执行方判断替换 CoworkerBench（40 字内无法同时写清自建基准、max 档与 94 题子集）。HN 50692564 291 分 |
| 新加坡国大预印本：60个仿真机器人任务，Fable-5.2 达成13个 | L1 | ✅ | arXiv 2611.30989 `c-c8-arxiv-abs.txt`“Among 13 representative AI systems, Claude Fable 5.2 achieves 13 of the 60 goals”；`c-c8-arxiv-html.txt`（共享 59 题口径 12 题） | 单位 xML Lab, National University of Singapore；第二轮反向核验：所有系统共享 59 题（Fable 在该口径为 12 题），故删去“最好”，只写 Fable 自身 13/60 |
| 独立研究者称 Gemini 设计的程序算出语料统计表，占模型存储97%以上 | L1（项目自报，原文已核） | ✅ | `c-c6-site.txt`、`c-c6-github.txt`“An 8 GB bank of sparse tables is over 97% of the model's stored bytes … An LLM designed the compiler.”；页面“The compiler was designed by Gemini 4 Neon.” | 作者 Youngseong Kim，Independent Researcher；HN 50699217 181 分 |
| AWS 公布 AI 文档等预览计划：文档限5区获批后12月起，其余明年1月 | L1 | ✅ | `c-c5-aws.txt`（北京 11-30 16:01）“Quick Docs will be available in preview for customers starting in December. … Quick Sheets and Quick Slides will be available in preview in January 2027.”；`c-c5-aws-whatsnew.html` | `c-c5-aws.txt`“Quick Docs will be available in preview … starting in December. … Quick Sheets and Quick Slides will be available in preview in January 2027.”；AWS What’s New `c-c5-aws-whatsnew.html`：Quick Docs 预览限五区，管理员登记，“If accepted, access will be provided starting in December”。第三、四轮反向核验后改写（“其余”= 表格、幻灯片，亦为预览）。HN 50697450 43 分 |

## 四、批注译注

| 批注 · 译注 | 原句 | 印图译注 | 结果 | 备注 |
|---|---|---|---|---|
| google-statement 图题与页脚 | — | 图题「谷歌官方账号说明帖 · 11月30日 10:03」；页脚「来源：海外社媒原文截图（2026-11-30 存档）」 | ✅ | 存档日期见 `m-shots-log.jsonl` 与各组 shots-log |
| google-statement ① | “This was a mistake on our part, and has nothing to do with AI usage.”（像素框 [[30, 426, 1065, 42]]，OCR 把 AI 读成 Al） | （这位开发者的账号）这是我们的失误，与使用 AI 无关。 | ✅ | |
| google-statement ② | our standard approach is to disable access to that particular service (and we would warn the user first). | （对违反禁用政策的 Antigravity 或 Gemini 用户）标准做法是停用其对那项服务的访问权限（会先警告）。 | ✅ | |
| google-statement ③ | do not delete your emails, photos, or files. | （账号临时锁定时）不会删除你的邮件、照片或文件。 | ✅ | |
| gh1890-replies 图题与页脚 | — | 图题「Antigravity 命令行 #1890 · 谷歌员工两条回复」；页脚「来源：github.com 原文截图（2026-11-30 存档）」 | ✅ | 存档日期见 `m-shots-log.jsonl` 与各组 shots-log |
| gh1890-replies ① | This is intentional, not a regression. | 这是有意为之，不是退化问题。 | ✅ | |
| gh1890-replies ② | which draw quota at a higher rate than the default agent. | （自定义 Agent 的请求）按比默认 Agent 更高的速率消耗额度。 | ✅ | |
| gh1890-replies ③ | We have reverted this change, no update required on your end. | 我们已撤回这项改动，你那边无需更新。 | ✅ | |
| depue-post 图题与页脚 | — | 图题「合作者 DePue 发帖 · 11月12日 05:40」；页脚「来源：海外社媒原文截图（2026-11-30 存档）」 | ✅ | 存档日期见 `m-shots-log.jsonl` 与各组 shots-log |
| depue-post ① | our first release: we found a new dwarf planet in our solar system!! | 我们首次发布的成果：我们在太阳系里发现了一颗新矮行星！！ | ✅ | |
| depue-post ② | is in the process of confirming it | （@joshuawolk）正在确认它。 | ✅ | |
| depue-post ③ | Claude and I found a dwarf planet candidate. | （被引用的 Wolk 原帖）Claude 和我找到了一颗矮行星候选。 | ✅ | |
| wolk-size 图题与页脚 | — | 图题「Wolk 博文 · 尺寸与形状」；页脚「来源：joshuawolk.com 原文截图（2026-11-30 存档）」 | ✅ | 存档日期见 `m-shots-log.jsonl` 与各组 shots-log |
| wolk-size ① | “It's ~590 km wide based on best estimates. Using albedos measured from distant bodies beyond Neptune (TNOs) of similar brightness, the likely range is 462 km to 707 km, though the object may reach above 1000 km.”（像素框三行，OCR 对 albedos 置信度低） | （约590公里是最佳估计；按亮度相近的海王星外天体实测反照率推算）较可能的范围是462到707公里，不过它也可能超过1000公里。 | ✅ | |
| wolk-size ② | While we can't yet be sure of the object's shape, its large size makes this a borderline candidate for dwarf planet status. | 虽然我们还不能确定它的形状，但它尺寸大，使它成为矮行星地位的一个边缘候选。 | ✅ | |

图题时间：谷歌说明帖 10:03（帖页“10:03 AM · Nov 30, 2026”，浏览器为北京时区）；#1890 两条回复北京 11-28 05:40、11-30 14:00；DePue 帖 05:40（帖页“5:40 AM · Nov 12, 2026”）；Wolk 博文无时刻，图题不写。第三轮反向核验后撤下 hn-author 批注；第四轮反向核验后撤下 gh1890 的问题标题高亮（标题“per token”与测量口径不符，正文吠点②已纠正）。

## 卡片日期

`date = "12月1日"`：预计发布日（北京）。

## 反向核验与视觉复核

### 第一轮反向核验（GPT，`barking review --reverse --reviewer codex --run`，北京 11-30 23:4x 起）

无 BLOCKER；SHOULD_FIX 9 条、NEEDS_VERIFICATION 1 条，全部采纳或已处理：

1. 标题“网传用Gemini被封号”把 HN 疑问写成匿名传言、“没被封”无法证明、当事人“推测”被写成确定、未交代已解封：采纳。标题改为“开发者被封号，谷歌：与用Gemini无关”（封面同步重做）；吠点①改为“他未称被封；当事人称已解封，推测是……”。
2. 省流 Antigravity 缺范围与主体：采纳，改为“Antigravity 自定义 Agent 多扣额度，谷歌员工先称有意后撤回”。
3. “11月11日”是页面署日、无时区：采纳，正文删去日期。
4. DePue 帖同帖“正在确认”被略：采纳，吠点①补“同帖称 Wolk 正在确认”，批注加一条，“first release”改译。
5. “原文区间”会被读成测量范围：采纳，改为“原文推算较可能为”。
6. 速览“开源视觉模型”：采纳，改“实验中……小型开放权重视觉模型”。
7. 速览 Floodgates 缺基线与汇总口径：采纳，补“比普通解码平均”。
8. 速览 AWS“预览”只覆盖文档：采纳，改为“预览计划”覆盖三款；“需申请获批”未在本期存档中核到，未写。
9. 清单级别混用、B3a 单位误写、译注缺逐条行：采纳，补“级别写法”说明、逐条译注表，更正单位备注。
10. NEEDS_VERIFICATION：HN 370 评无原始快照、HN 账号身份：评论数改注为主执行方 Algolia 查询所见、正文不写；HN 身份依据写明为账号自述。

### 视觉复核（GPT，`barking review --visual --reviewer codex --run`，北京 12-01 00:0x，用时约 2.5 分钟）

BLOCKER 2、SHOULD_FIX 6、NICE_TO_HAVE 3：
1. BLOCKER 速览 CoworkerBench“至少一次过84%，次次都过50%”易读成单轮通过率：采纳，改为“94题各跑三次，最佳代理84%题曾过、50%题三次都过”。
2. BLOCKER gh1890 高亮①停在“vs”、译注用了下一行“1.5.16”：采纳，改用像素框覆盖两行。
3. SHOULD_FIX 省流“先称有意后撤回”易读成撤回发言：采纳，改“谷歌员工称已撤回改动”。
4. SHOULD_FIX 事件卡 4 倍缺版本与换算口径：采纳（与第二轮反向核验 BLOCKER 合并处理），正文补“单轮测试”“每 token”，吠点②给两端数值；版本号写在批注译注。
5. SHOULD_FIX 事件卡价格缺档位：采纳，补“标准档”。
6. SHOULD_FIX google-statement 译注②超出高亮、“停用那一项服务”弱化：采纳，高亮扩到“(and we would warn the user first).”，改译“停用其对那项服务的访问权限（会先警告）”。
7. SHOULD_FIX 事件卡“AI 挖出的发现”丢“潜在”：采纳。
8. SHOULD_FIX 吠点②（矮行星）句首无署名：采纳，改“Wolk 按假设反照率0.12估算直径约590公里”。
9. NICE_TO_HAVE ②行首引号贴圈号：模板排版，不改；hn-author 括注末逗号：采纳；封面上传顺序：配图说明已写先选竖版。

### 第二轮反向核验（GPT，北京 12-01 00:0x）

BLOCKER 3、SHOULD_FIX 10、NICE_TO_HAVE 1、NEEDS_VERIFICATION 1：
1. BLOCKER 价格不分档、“只涉及开发者 API”超出范围：采纳，正文与事件卡补“标准档”，“对你”改“涨的是开发者 API 价”；Argon 邀请制 Contributor 档与 Vertex 促销记入清单备注。
2. BLOCKER 4 倍丢分母与条件：采纳，事实段改“有用户单轮测试称，新版自定义 Agent 每 token 扣额度约为旧版4倍”，吠点②给“每1%额度旧版约合6美元 API 用量，新版约1.5美元”，批注译注①补“agy 命令行用自定义 Agent 时”。
3. BLOCKER“Rubin 数据公开”“AI 挖出的发现”无 ✅ 依据：采纳，删去“数据公开”，改“潜在发现”。
4. SHOULD_FIX 标题“被封号”易读成长期封禁：采纳，标题改“开发者号暂封，谷歌：与用Gemini无关”，省流改“账号暂封”，封面再改一次。
5. SHOULD_FIX 省流抹掉 DePue 同帖“仍在确认”：采纳。
6. SHOULD_FIX HN“这类帖更受关注”泛化：采纳，改“他这样写的帖往往表现更好”。
7. SHOULD_FIX 级别混用：已在本表开头“级别写法”说明；Wolk 自述行注“作者自述”，媒体转述统一 L4；统计表项目为作者自报（速览句中“独立研究者称”）。原“还没有正式编号仍成立”备注改为 Wolk 自述。
8. SHOULD_FIX CoworkerBench 分母：同视觉复核 1。
9. SHOULD_FIX WorldLeague“最好”与 60 题并列：采纳，删去“最好”（共享题集为 59 题）。
10. SHOULD_FIX Floodgates 缺方法名、“单批”歧义：采纳，改“Floodgates 解码最高达普通解码7.5倍，限32循环、批大小1”（为守 40 字删去“无损”）。
11. SHOULD_FIX AWS Quick Docs 需管理员申请：采纳，主执行方补存 AWS What’s New 页 `c-c5-aws-whatsnew.html`（“administrators can register here”），改“文档12月起需管理员申请”；“获批”未在原文看到，未写。
12. SHOULD_FIX TrojanMaxxing 主语与对象：采纳，改“Claude 等代理在实验中改小型开放权重视觉语言模型权重，植入后门”。
13. SHOULD_FIX google-statement 译注②：同视觉复核 6。
14. NICE_TO_HAVE images/README 选中组提示词仍是初版标题：采纳，已注明为初版提示词并补记编辑指令。
15. NEEDS_VERIFICATION 同第一轮第 10 条，已处理。

### 第三轮反向核验（GPT，北京 12-01 00:3x）

BLOCKER 4、SHOULD_FIX 8、NEEDS_VERIFICATION 2：
1. BLOCKER 4 倍是按 API 价加权的周额度口径，不是每 token：采纳，事实段改“按 API 价折算称，1.5.17版自定义 Agent 扣周额度约为1.5.16版4倍”，吠点②改“每1%周额度”。
2. BLOCKER 主帖二“对你”只有 L4 依据：采纳，改用 Wolk 原文自述“已报小行星中心，正式编号、尺寸和形状都还待测”。
3. BLOCKER Floodgates 7.5 倍是跨基准平均：采纳，按复核方建议“字数不足就删去”，撤下该条（速览 8 → 7 条）。
4. BLOCKER AWS 文档是获批后 12 月起、限五区：采纳，改“文档限5区、获批后12月起，表格、幻灯片拟明年1月”；第二轮写“获批未看到”有误，原文“If accepted, access will be provided starting in December”。
5. SHOULD_FIX 省流缺“命令行”：采纳。
6. SHOULD_FIX 省流首发价指哪类价格：采纳，补“API”；日期归价格页、时区未写记入清单。
7. SHOULD_FIX 发现顺序：采纳，按原文改为“先在 Rubin 2025 年数据里看到……修正后……在旧图里找到同一天体”。
8. SHOULD_FIX“勉强够格”：采纳，正文、吠点卡、译注统一改“边缘候选”。
9. SHOULD_FIX CoworkerBench 94 题是 Astra 6.2 max 子集、“最佳”无统计区分：采纳，改“Astra-6.2 跑94题各三次”。
10. SHOULD_FIX 级别：已统一为“作者自述（原文已核）”“项目自报（原文已核）”，媒体 L4。
11. SHOULD_FIX 译注表缺印图中文与页脚：采纳，第四节重做；gh1890 ③“费率”改“速率”。
12. SHOULD_FIX evidence-a 摘要“一天半”：采纳，主执行方在 `evidence-a.md` 加注更正（约 56 小时，北京 11-28 05:40 → 11-30 14:00）。
13. NEEDS_VERIFICATION HN 评论数无快照：`sources/README.md` 只保留分数。
14. NEEDS_VERIFICATION HN 账号与 Wolk 身份未互链：采纳，删去正文引用该账号的“自称业余”与吠点③，撤下 hn-author 批注。

### 第四轮反向核验（GPT，北京 12-01 00:5x）

BLOCKER 3、SHOULD_FIX 7、NEEDS_VERIFICATION 1：
1. BLOCKER“扣周额度约为4倍”基准不完整：采纳，事实段只写“有用户测试称新版自定义 Agent 多扣额度”，倍数移到吠点②，写成“HN 帖题称每 token 耗4倍 vs 用户单轮测试按 API 价折算、每1%周额度 6 美元 → 1.5 美元”。
2. BLOCKER gh1890 批注单独传播“每 token 4倍”：采纳，撤下标题高亮与译注。
3. BLOCKER CoworkerBench 漏 max 档：采纳，改“Mercor：Astra-6.2 max 三跑94题，84%曾过、50%全过”。
4. SHOULD_FIX 省流“多扣”跟谁比：采纳，改“谷歌员工称……自定义 Agent 比默认的扣额度快，后称已撤回”；吠点②“没给倍数”范围记入清单。
5. SHOULD_FIX 省流价格对象：采纳，改“API 首发 token 单价”。
6. SHOULD_FIX 主帖二“对你”把目标写成状态：采纳，改“下一步争取正式编号、测尺寸和形状”。
7. SHOULD_FIX 吠点①署名、吠点②区间条件、译注“可能”：采纳，补“Wolk 原文称”“按同类天体推算”，译注改“较可能的范围”。
8. SHOULD_FIX AWS 开头像已开放：采纳，改“公布……预览计划”。
9. SHOULD_FIX evidence-b 单位与等级旧行：主执行方在 `evidence-b.md` 加注（单位已更正；B5c 现行清单为 L4；Wolk 本人说法按作者自述，不按员工发言）。
10. SHOULD_FIX 速览引证路径：采纳，补 `c-c4-arxiv-html.txt`、`c-c8-arxiv-abs.txt`、`c-c8-arxiv-html.txt`。
11. NEEDS_VERIFICATION 成图未审：成图由视觉复核轮另审；MPC 提交仍写作 Wolk 自述。

### 视觉复核第二轮（GPT，冻结文字后，北京 12-01 01:1x）

BLOCKER 1、SHOULD_FIX 5、NICE_TO_HAVE 2：
1. BLOCKER 吠点卡②把按 API 价折算的周额度测量与“每 token 4倍”并列：部分采纳，改为“HN 帖题称……；所据是……按 API 价折算每1%周额度的用量……”，明确两者是“说法”与“所据测量”；不采纳加一句“这组数字无法推出每 token 4倍”（本号推断，存档未证）。
2. SHOULD_FIX 标题“开发者号”易读成开发者专用账号：不采纳。“一开发者谷歌账号暂封……”超 20 字；正文首句即“一位开发者称谷歌账号被封”。交付时向 Develata 说明。
3. SHOULD_FIX 省流“后称已撤回”缺宾语：采纳，改“后称已撤回改动”。
4. SHOULD_FIX 省流 Claude 条与吠点①重复：不采纳，省流须带本条核心吠点判断（EDITORIAL 正文结构）。
5. SHOULD_FIX wolk-size 高亮未覆盖约590公里与反照率条件：采纳，高亮改为三行像素框，译注改写为整句。
6. SHOULD_FIX gh1890 回复字小：采纳，换底图 `gh1890-replies-raw.png`（只拼两条回复、收窄到 1200 px），批注改名 `gh1890-replies`。
7. NICE_TO_HAVE“12月1/日”跨行：模板断行，不改；封面上传顺序：配图说明已写。

### 第五轮反向核验（GPT，限定核查，北京 12-01 01:1x）

PASS，无 BLOCKER：第四轮三项 BLOCKER 已解决，替换条目“MIT 研讨会网页会后把议程……改名‘讨论’”有存档支持。SHOULD_FIX 3 条均采纳：吠点②补“两条回复”；“正式编号”改“正式标识”；“按同类天体推算”改“按亮度相近天体推算”。

