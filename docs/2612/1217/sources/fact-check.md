# 1217 期事实核验清单

口径：时间按原文标注时区（FTC、彭博、Claude、OpenAI、Mistral、Suno 为各自页面日期/UTC），正文时间按编辑规范写来源日期或北京时间。级与结果按 `EDITORIAL.md`「事实分级」与「核验与纠错」：✅ 已对照一手 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。抓取与截图 2026-12-19 01:49–01:59 北京；存档 `docs/2612/1217/sources/`，逐字摘句与行号见 `evidence-a.md`、`capture-log-a.md`。

## 主帖一：谷歌拟付10亿美元，学校将可选搜索版本（FTC 与 Google 儿童隐私和解）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月16日（美区）FTC 公告称，Google 将付创纪录的10亿美元和解，拟议命令待法官批准 | L1 | ✅ | `a-google-ftc-excerpt.txt`（FTC 新闻稿；WebFetch 2026-12-19 02:00 北京；fetch/curl 404/403）；独立复核方另核 FTC 案件页（2423011-google-gemini，状态 Pending）与拟议命令签署栏空白 | 新闻稿署 December 16, 2026，未给具体时点；原文 "Google will pay a record $1 billion to settle…"；FTC 注释 "Stipulated orders have the force of law when approved and signed by the District Court judge."；标题用「拟付」、正文写「将付…拟议命令待法官批准」，不写成已生效裁定 |
| FTC 指推出时未经家长同意、默认向13岁以下开启 Gemini 及搜索 AI 模式 | L1 | ✅（指控） | 同上 | "The FTC’s complaint alleged that Google turned its Gemini chatbot—and the Gemini-powered chatbot feature Google layered into search—on by default for children under the age of 13 without adequately notifying parents and schools and obtaining their consent…"；为 complaint alleged，非法院认定；复核方引 FTC 投诉第 65 段：家长监管账户的独立 Gemini 已于 2025 年 10 月改为由家长主动开启，故正文写「推出时」口径 |
| 拟议命令要求向适用儿童账户提供无 AI 聊天模式搜索版本 | L1 | ✅ | 同上；复核方核拟议命令 §V（第 18 页） | 原文 "the proposed order also requires Google to provide a version of its search service that does not include any SI-powered chatbot modes to users under the age of 13."；正文压缩为「向适用儿童账户提供无 AI 聊天模式搜索版本」；「AI 聊天模式」对应 SI-powered chatbot modes |
| Google 称未来数月中小学管理员可选不含 AI Overviews、AI Mode、Lens 搜索，家长经 Family Link 也可选，Gemini 对学校默认关闭 | L1 | ✅ | `a-google-controls.txt` L669、L677、L679 | L669 "In the coming months, K-12 school administrators globally can choose a version of Search that does not have AI Overviews, AI Mode, or Lens, but that includes the Web, Images, Videos, News, and Books tabs. Parents will also be able to do the same at home for their kids’ accounts through Family Link."；L679 "Gemini will be off by default for schools."；「未来数月」为 Google 自述，未写具体月份 |
| 对你：Google 称未来数月，学校管理员可在管理设置选，家长可在 Family Link 选 | L1 | ✅ | 同上 L669、L677 | 管理员在 admin settings 修改（L677）；家长走 Family Link（L669）；写「Google 称未来数月」引导时间限定 |
| 吠点① FTC 以2比0授权提交投诉与拟议命令，后者须法官批准签署才生效；Google 博客称已与 FTC 达成协议 | L1 | ✅ | FTC 摘录；`a-google-controls.txt` L667 | FTC "The Commission vote authorizing the staff to file the complaint and stipulated final order was 2-0. The FTC filed the complaint and stipulated final order in the U.S. District Court for the Northern District of California."；"Stipulated orders have the force of law when approved and signed by the District Court judge."；Google L667 "following an agreement with the Federal Trade Commission (FTC)"；正文将「授权提交」与「批准签署生效」分开写；不写「Google 认错」 |
| 吠点② FTC 指控：Gemini 与搜索 AI 模式推出时对13岁以下默认开启，后者家长、学校关不掉 | L1 | ✅（指控） | FTC 摘录 | "The FTC alleged that … Google turned its Gemini chatbot—…—on by default for children under the age of 13…"；"unlike its Gemini chatbot, its Gemini-powered Search AI mode cannot be disabled by parents or schools."；开头写明「FTC 指控」，「推出时」对应投诉指其 2025 年 5 月推出给儿童的版本；Gemini 聊天机器人另有拟议命令要求家长开关 |
| 吠点③ 据彭博报道，Google 筹备对13岁以下默认开启 Gemini 时，有员工考虑加休息提醒或家长限时 | L4 | ⚠️ | `a-bloomberg-google.txt` L394、L400、L404、L406；复核方另引 FTC 投诉第 38 段（同一内部文件被引述） | L400 "December 17, 2026, 1:10 AM UTC"；L406 "As the company prepared in 2025 to turn Gemini on by default for users younger than 13, some Google staff members wanted to encourage kids to take breaks after long chat sessions, or let parents set time limits, the documents show."；付费墙，仅见前两段；正文写「据彭博报道」；不写「儿童版」「产品总监担心高层」，避免暗示已有独立儿童产品与把报道细节外推；FTC 投诉第 38 段佐证（复核方核对，本机未取 PDF） |

**口径记录（主帖一）**：① 标题「谷歌拟付10亿美元，学校将可选搜索版本」（19 字），「拟付」对应拟议命令待法官批准，「将可选」对应 Google 的「未来数月」；② 正文写「12月16日（美区）」；③ 首句保留「FTC 公告称」「拟议命令待法官批准」，指控句用「FTC 指」；④ 搜索版本限定「向适用儿童账户提供」，「AI 聊天模式」对应条文；⑤ 彭博条目标 L4，只写可见段落与保留「据彭博报道」；⑥ 不写「已罚」「已判」「Google 认错」。

## 主帖二：Claude 跨应用听写，音频不保存（Quick write）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月17日 Anthropic 博客推出 Quick write 测试版 | L1 | ✅ | `a-claude-blog.txt` L233、L253；`a-claude-changelog.txt` L235、L261 | 博客署 "December 17, 2026"；changelog "Quick write, now rolling out in beta, lets you dictate with Claude in other apps on macOS, Windows, and Linux (X11)" |
| 开启 Claude 桌面端后，可在其他应用点好光标、按住快捷键口述，文字落到光标处；也可让 Claude 起草或改写选中文字 | L1 | ✅ | `a-claude-blog.txt` L259；`a-claude-changelog.txt` L263–265；`a-claude-support.txt` L62、L74 | 快捷键 macOS Right Command、Windows/Linux Right Ctrl（changelog L265、support L74）；「开启」为 Settings > Desktop app > Quick write > Dictate anywhere（changelog L263、support L62）；第二快捷键用于起草/改写（L259）；帮助页写明需 Claude Desktop 19.28495.0+、macOS 14+ 或 Windows、Linux X11（Wayland 不支持）（support L54），因 1000 字未入正文 |
| 官方称仅按住时收音、不截屏；音频不保存，但请求与整理后听写存为文字，未标记安全审查不用于训练 | L1 | ✅ | `a-claude-blog.txt` L263；`a-claude-support.txt` L120、L122、L128 | 原文 "Quick write only listens while you hold the shortcut and it doesn’t take screenshots… Your audio isn’t stored, but your requests and cleaned-up dictations are saved as text. What you dictate or ask isn’t used to train our models unless it’s flagged for safety review."；support L120 "Dictated text isn't [stored] either, unless Claude cleans it up or you then ask Claude to work on it."；「存为文字」对应 saved as text |
| 对你：Free、Pro、Max、Ultra 可用，Team、Enterprise 暂不支持；不支持终端和密码框；需在设置开启，有 Claude 设备策略的电脑需管理员允许 | L1 | ✅ | `a-claude-blog.txt` L265、L281；`a-claude-changelog.txt` L263；`a-claude-support.txt` L62 | 原文 "available in beta on Free, Pro, Max, and Ultra plans, and isn’t on Team or Enterprise yet. It doesn’t work in terminals or password fields. If your IT team manages your computer, they may need to allow it."；changelog L263 "On a computer with a Claude device policy, quick write stays off until an admin turns it on."；「设有 Claude 设备策略的电脑」收窄受管范围 |
| 吠点① 听写不只转写：默认会整理口语，“3点…改4点”可变成“4点”，可在设置关掉 | L1 | ✅ | `a-claude-blog.txt` L259；`a-claude-changelog.txt` L265；`a-claude-support.txt` L92 | 博客例 "Let’s meet at 3, actually, make it 4" → "Let’s meet at 4."；changelog L265 "Quick write cleans up what you say by default… turn off Clean up dictation to get your exact words."；support L92 Settings > Desktop app > Quick write 下可开关 |
| 吠点② 音频不保存，部分文字会留存：请求与整理后听写以文本保存，可在隐私设置删列表记录；删除后仍限期保留，安全标记可延长 | L1 | ✅ | `a-claude-blog.txt` L263；`a-claude-support.txt` L120、L122、L124、L136 | support L122 列表保留请求/整理后听写、来源文本、回应、日期、应用类型与结果类型直到删除；L124 普通记录删除后仍限期保留，安全标记可留更久；L136 Settings > Privacy 查看/删除；正文写「可删列表记录」未许诺彻底删除 |
| 吠点③ 仅在按住快捷键时收音：不截屏；要读未选中的窗口文字会先询问，已对该应用或网站设“始终允许”的除外 | L1 | ✅ | `a-claude-blog.txt` L263；`a-claude-support.txt` L162 | 原文 "If Claude needs to read text in your window that you haven’t selected, it asks first, unless you’ve chosen to always allow it for that app or site."；support L162 "only does so if you say yes"；例外覆盖该应用所有窗口或网站所有页面（support 说明），正文已加「始终允许」除外 |

**口径记录（主帖二）**：① 标题候选「Claude能跨应用听写了，音频不保存」（19 字，第二条主帖备选/可换）；② 小节标题与速览主条「Claude 跨应用听写，音频不保存」；③ 「官方称」修饰整段隐私描述；④ 例子保留官方语义（3 点改 4 点）；⑤ 受管范围写「有 Claude 设备策略的电脑」；⑥ 版本号、X11/Wayland、列表与后台保留细节因 1000 字入清单备注与「未采用」。

## 速览（5 条非主帖条目，逐条结果）

口径：每条「文中事实」与 `images/cards.toml` 的 `[[roundup]]` 文字逐字一致（忽略空白），字数上限 40。

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| Suno 手机端发 Spin：边听边调下一首，月配额与歌曲积分分开 | L1 | ✅ | `a-suno-blog.txt` L11、L15、L23、L25；`a-suno-help.txt` L36、L56、L90、L100、L104 | 博客 L11 署 "Dec 17, 2026"；L15 "Spin takes your ingredients and makes the next song"；帮助 L56 "Changes to your ingredients influence upcoming songs rather than the song currently playing."；L90 "Every plan includes a monthly Spin allowance, separate from your song credits."；L100 Free 按自然月、Pro/Premier 按计费周期重置；L104 仅手机端 1.101+；不写能改当前播放曲目；TechCrunch 12-17 报道作交叉 |
| Perplexity 发工程版：可选机器跑编码，手机可跟进 | L1 | ✅ | `a-pplx-blog.txt` L26、L28、L48、L54、L163；`a-pplx-help.txt` L230、L234、L238–244 | 官方：Mac 应用与 CLI（macOS/Linux）发起，可选本机、连接设备或云端执行；手机（iOS/Android）与网页跟进（博客 L54）；Pro/Max 可用（L163）；帮助页 Enterprise 陆续开放（L244）；自报 AA Coding Agent Index 60.2 等未入卡片 |
| 四组织申请禁令程序，拟限五被告开发强于各自被诉时最强模型的 AI | L1（当事方声明） | ✅ | `a-secureainow.txt` L110、L116；复核方核原告律师公开的申请第 2 页 | 四组织向旧金山县加州高等法院申请 preliminary injunction，对象 Anthropic、Google、Meta、OpenAI、SpaceXSI；拟限制比 2026-11-12 起诉时各公司最强模型更强的模型继续开发或部署，并停止递归式自我改进；复核方据申请第 2 页：本次申请法院安排禁令程序，双方书面陈述排至 2027-03-09，实体听证在其后待法院安排；仅为申请，无裁定；原始申请本机未打开，引用复核方核对结果 |
| GPT-Live-1.2 全双工视频，ChatGPT 手机端实时视频限部分付费档 | L1 | ✅ | `a-openai-gpt-live.txt` L37、L64、L66、L70、L178–180 | 原生全双工视频，ChatGPT 与 OpenAI API（L64、L72）；移动端 iOS/Android 实时视频与屏幕共享限 Plus、Pro、Business、Enterprise（L70、L180）；Free/Go 默认用 Quip 变体（L70、L178）；不写「所有套餐可用」 |
| Mistral 预览 5 Nano、Flash 开放权重模型 | L1 | ✅ | `a-mistral-5.txt` L201、L218、L226、L228、L230、L258、L262 | 12-17 预览；Nano 95B（7B 激活）、Flash 422B（24B 激活）；Flash AA Intelligence Index 40.4；Mistral Ecosystem Open-Weight 5（modified MIT）；与 NVIDIA 合作预训练；均厂商自报 |

**口径记录（速览）**：主帖两条在前（`谷歌拟付10亿美元，学校将可选搜索`、`Claude 跨应用听写，音频不保存`，与正文小标题忽略空格后逐字一致，≤20 字）；非主帖 5 条均为 L1（法院条目为当事方声明）并 ✅；总 7 条（2 主帖＋5 速览），符合 7–10 条。

## 未采用但已评估

- **FTC 投诉与拟议命令其余条款**（删除儿童 Gemini 个人信息、禁止失实陈述、合规计划、搜索 Web 模式不得加价或报复；投诉第 65 段：家长监管账户的独立 Gemini 于 2025 年 10 月改为家长主动开启；投诉第 38 段引内部文件建议休息提醒/家长限时，第 64 段称未做单独 13 岁以下版本）：见 `a-google-ftc-excerpt.txt` 与复核报告；因 1000 字未入正文。
- **Google Guided Learning**：博客 L673–675，自述试点；未入正文。
- **HN 热度**：2026-12-19 01:49 北京 624 points、264 comments（`a-hn-google.txt` L7）；动态值，仅记录不采用。
- **彭博全文**：付费墙，后续内容与 Google 回应未核实。
- **FTC 页面 HTML 与 PDF**：fetch/curl 404/403，未存档 HTML；仅有 WebFetch 摘录；投诉与拟议命令 PDF 由复核方读取核对。
- **Claude 同文其他更新**：live translation、60 种听写语言、50 种语音模式语言、语音模式派任务（L269–277）；未入正文与速览。
- **Claude Quick write 版本与平台限制**：需 Claude Desktop 19.28495.0+、macOS 14+ 或 Windows、Linux X11（Wayland 不支持）（support L54）；未入正文。
- **Suno 配额具体数值**：帮助页未逐一抄录（L90–100）。
- **Perplexity 自报评测**：AA Coding Agent Index 60.2、Terminal-Bench 4.1、绝大多数 PR（L70–108、L151）；未入速览。
- **OpenAI 自报基准与安全**：5 项视频基准中 4 项胜出或持平（L86）、API 新声音、Quip 变体、安全评估（L168–180）；未入速览。
- **Mistral 其余自报数据**：内部代码任务 77%、301 项多轮任务 +45 个百分点、Cyber Index、HF 权重、价格（L256–374）；未入速览。

## 复核处置（读者稿检查＋反向核验）

**首轮**：`barking review docs/2612/1217 --draft --reviewer codex --executor deepseek --run`（2026-12-19 02:01–02:05 北京）。读者稿报告存 `sources/style-review.md`；反向报告 `…/barking-review/1217/reverse-report.md`（12,254 字节），复核方 Codex／`gpt-6.2-sol`，主执行方 DeepSeek。反向结论 **BLOCKER 2、SHOULD_FIX 7、NEEDS_VERIFICATION 2**。逐条处置如下：

| 轮次/意见（摘要） | 级 | 处置 | 理由与落点 |
|---|---|---|---|
| 标题/省流/吠点把拟议罚款与未来才上线的学校选项写成既成状态；FTC 案件页 Pending、命令签署栏空白 | BLOCKER | **采纳** | 标题改「谷歌拟付10亿美元，学校将可选搜索版本」（19 字）；省流、小节标题、速览主条、事件卡、吠点①同步改「拟付」「将可选」「拟议命令待法官批准」；吠点②改以「FTC 指控」开头并加「推出时」；事实表补 FTC 案件页 Pending 与投诉第 65 段；`01/02/03/04/07` 重渲 |
| Claude 吠点③漏掉「始终允许」例外 | BLOCKER | **采纳** | 改「只按住才收音：不截屏；要读未选中的窗口文字会先询问，已对该应用或网站设为“始终允许”的除外」；卡片同步重渲；译注原已保留例外 |
| 「无 AI 搜索」「家长、学校可在管理设置中选」扩大功能与人群、混淆入口 | SHOULD_FIX | **采纳** | 省流、tldr 卡改「无 AI 聊天搜索」；正文补「向适用儿童账户提供无 AI 聊天模式搜索版本」；「对你」写「Google 称未来数月，中小学管理员可在管理设置选，家长可在 Family Link 选」；`01/03` 重渲 |
| 「FTC 以2-0提交」「Google 博客只称」程序动作与范围不精确 | SHOULD_FIX | **采纳** | 吠点①改「FTC 以2比0授权提交投诉与拟议命令，须法官批准签署才生效；Google 博客称已与 FTC 达成协议。」；`04` 重渲 |
| 「给儿童版加休息提醒、家长限时」「新公开的内部文件显示」暗示独立产品或本刊看过原件 | SHOULD_FIX | **采纳** | 吠点③改「据彭博报道，Google 筹备对13岁以下默认开启 Gemini 时，有员工考虑加休息提醒或家长限时。」；译注改「推广」并保留「据彭博报道」；事实表补 FTC 投诉第 38 段佐证与第 64 段说明；`04/06` 重渲 |
| Claude 设置路径、版本/X11 条件、受管电脑范围、「可查删」过强 | SHOULD_FIX | **部分采纳** | 正文「受管电脑」改「有 Claude 设备策略的电脑」；吠点②改「可在隐私设置删列表记录；仍限期保留，安全标记可延长」；版本号、X11/Wayland、设置路径因 1000 字入清单与未采用；`04/08` 重渲 |
| Suno「边听边调歌」易读成改当前曲 | SHOULD_FIX | **采纳** | 速览改「Suno 手机端发 Spin：边听边调下一首，月配额与歌曲积分分开」；卡片同步；`02` 重渲 |
| Perplexity「跨设备跑编码任务」、OpenAI 视频未限套餐 | SHOULD_FIX | **采纳** | 改「Perplexity 发工程版：可选机器跑编码，手机可跟进」「OpenAI 发 GPT-Live-1.2：支持全双工视频，移动端限付费档」；事实表保留具体入口与套餐；`02` 重渲 |
| 加州禁令条目漏受限对象与基线；2027 初听证易被当法院排期 | SHOULD_FIX | **采纳** | 速览改「四组织申请启动禁令程序，拟限制五家被告开发更强 AI」；事实表补 2026-11-12 基线、部署限制与书面陈述排至 2027-03-09、实体听证待排；`02` 重渲 |
| 事实表/取证表行号指针、Suno 日期（博客 L11 已署 Dec 17, 2026）、执行模型家族、卡片日期口径 | SHOULD_FIX＋NEEDS_VERIFICATION | **采纳** | 更新 `evidence-a.md` Suno 日期与行号口径、Claude 博客/更新日志补指引；事实表「口径记录」写明执行方 DeepSeek、复核方 Codex；`images/README.md` 说明 `date = "12月18日"` 为期次日/卡片页脚日期；补齐 `images/README.md` 与 `sources/README.md` |
| 读者稿检查：标题候选偏好、FTC/Anthropic 等术语、Family Link 入口、「不等于」句式、动作提示重复 | 读者反馈 | **部分采纳** | 标题选第 1（次选读者第一的 Claude 题留终审）；正文首段把「FTC 指…」提前，不能展开的术语因 1000 字上限保留；「对你」改为写清入口；吠点①去「不等于」标语，吠点②去「不等于不留痕」；③改「只按住才收音」；省流/固定开场/Slogan 为栏目格式保留 |

**逐字与引文核对**（复核方及主执行方）：四条批注引文按空白分词为 53/40/75/41 词，与截图记录一致；Claude 隐私段在博客存档中被链接标记打断，回退文字层与在线原页核对一致；全文 994/1000 字（余量 6），标题 19/20 字。

**残余风险**：① FTC 新闻稿无本地 HTML（fetch/curl 404/403），仅有 WebFetch 摘录；案件页、投诉与命令 PDF 由复核方读取；② 彭博付费墙只读前两段，Google 回应未核实；③ 各条学院禁令申请本机未打开原件，依当事方声明与复核方核对；④ Perplexity/OpenAI/Mistral/Suno 均为厂商自报或官方页，未实测；⑤ Google 的学校/家长选项为「未来数月」，上线后实际界面与范围未核实。

## 视觉复核

**首轮**：`barking review docs/2612/1217 --visual --reviewer codex --executor deepseek --run --brief`（2026-12-19 02:13–02:17 北京，用时 4 分 05 秒）。复核方 Codex／`gpt-6.2-sol`（effort medium），主执行方 DeepSeek；15 张附图（11 张正式图＋4 张批注底图）。报告原稿 `/tmp/visual-report-1217-1.md`（11,035 字节）。结论：**视觉检查 PASS / no blocker；事实核对 BLOCKER 1、SHOULD_FIX 若干、NICE_TO_HAVE 3**。逐条处置：

| 意见（摘要） | 级 | 处置 | 理由与落点 |
|---|---|---|---|
| `05-google-schools` 页眉「学校可选无 AI 搜索」把未来数月、仅排除三项功能的版本写成已可选全面无 AI | BLOCKER | **采纳** | `cards.toml` 改题「Google 博客 · 学校将可选精简搜索」；译文已保留未来数月、三项功能与五标签；重渲 `05` |
| `01-tldr` Google 把学校选项读成 FTC 所称 | SHOULD_FIX | **采纳** | 省流、`01` 改「FTC 称谷歌拟付10亿美元和解儿童隐私指控，谷歌称学校将可选无 AI 聊天搜索」；正文同步，fact-check 表同步 |
| `01-tldr` Claude「音频不存文字留」有歧义、范围过宽 | SHOULD_FIX | **部分采纳** | 改「Claude 桌面版测跨应用听写，音频不存，请求与整理稿存文字」；具体「请求与整理后听写以文字保存」已在事件段，1000 字上限未在省流展开；`01` 重渲 |
| `02-roundup` 主条①「学校将可选」缺宾语 | SHOULD_FIX | **采纳（折中）** | 正文小标题、速览主条改「谷歌拟付10亿美元，学校将可选搜索」；补出宾语「搜索」，未加「版本」以守 1000 字与卡片行宽；`02/03` 重渲 |
| `02-roundup` ⑤ 加州「更强」缺基线 | SHOULD_FIX | **采纳** | 改「四组织申请禁令程序，拟限五被告开发强于各自被诉时最强模型的 AI」（31 字）；`02` 重渲 |
| `02-roundup` ⑥ OpenAI「移动端限付费档」未说清对象与档位 | SHOULD_FIX | **部分采纳** | 改「GPT-Live-1.2 全双工视频，ChatGPT 手机端实时视频限部分付费档」（39 字）；明确所限为手机端视频；四档全名因卡片 40 字上限留在事实表备注；`02` 重渲 |
| `03-event-1` 指控句漏「推出时」 | SHOULD_FIX | **采纳** | 事件段改「FTC 指其推出时未经家长同意…」；同段「拟议命令要求」缩为「命令要求」腾字数；`03` 重渲 |
| `04-bark-1` ①「须法官批准签署才生效」主语不明 | SHOULD_FIX | **采纳** | 改「…提交投诉与拟议命令，后者须法官批准签署才生效」；`04` 重渲 |
| `08-bark-2` ②「音频不存不等于留痕」方向相反、删除后保留未写清 | SHOULD_FIX | **采纳** | 改「音频不保存，部分文字会留存：…；删除后仍限期保留，安全标记可延长」；`08` 重渲 |
| `08-bark-2` ③「只按住才收音」可读性 | SHOULD_FIX | **采纳** | 改「按快捷键才收音：…设“始终允许”的除外」；删「为」字腾字数；`08` 重渲 |
| `05` 译注补「在家」；`06` 译注「推广」弱化 aggressive/chatbot | NICE_TO_HAVE | **采纳** | `05` 译注补「家长也可在家通过 Family Link…」；`06` 改「面向儿童大力推广 Gemini 聊天机器人的激进计划」；`05/06` 重渲 |
| `images/README.md` 05 对应正文应写「对你」；01 断行优化 | NICE_TO_HAVE | **部分采纳** | README 05 对应正文改「一、事件段与『对你』」；`01` 文案随省流更新后由卡片渲染自动换行，未手工调断行 |

- 返修后正文最终 **1000/1000 字（余量 0）**、标题 19/20 字；`cards.toml` 同步事件/吠点/速览文字，`barking card` 按轮重渲受影响卡片（首轮 `01–08`，后续 `02/03/04/08`、`01/02/03/09`、`03/04`），逐张核对无溢出截断；`sources/README.md` 与 `images/README.md` 已补写。
- **二轮**：`barking review docs/2612/1217 --visual --reviewer codex --executor deepseek --run --brief`（2026-12-19 02:20–02:23 北京，用时 3 分 47 秒），复核方同前。报告原稿 `/tmp/visual-report-1217-2.md`（9,704 字节）。结论：**事实核对 PASS / no blocker，视觉检查 PASS / no blocker**，另提 SHOULD_FIX 6 项（Claude 省流留存范围、加州比较基线、OpenAI 档位、事件/吠点「搜索 AI 功能」过宽、「按快捷键才收音」缺持续按住、09 页眉）与 NICE_TO_HAVE 3 项（01/02 断行、09 页眉）。处置：
  - **采纳**：`02` 加州改「拟限五被告开发强于各自被诉时最强模型的 AI」；`02` OpenAI 改「GPT-Live-1.2 全双工视频，ChatGPT 手机端实时视频限部分付费档」（38 字，明确对象为 ChatGPT 手机端且仅部分付费档；四档全名仍见事实表备注）；正文与 `03/04` 把「搜索 AI 功能」收窄为「搜索 AI 模式」，吠点②改「后者家长、学校关不掉」，事件段恢复「拟议命令要求」；`08` 吠点③改「仅在按住快捷键时收音」；正文 999/1000 字（余量 1）；`02/03/04/08` 02:24 重渲。
  - **部分采纳/未采纳**：`01` Claude 省流仍为「音频不存，听写存文字」，未加「请求与整理后」——1000 字上限已无余量，事件段已逐字写明「请求与整理后听写存为文字」，`fact-check` 备注保留；`09` 页眉「音频不存，文字保存」与 `10` 页眉未改（NICE_TO_HAVE，译文已保留完整范围）；`01/02` 缩略断行属版式自动换行，未手调。
- **三轮**：`barking review docs/2612/1217 --visual --reviewer codex --executor deepseek --run --brief`（2026-12-19 02:25–02:28 北京，用时 3 分 26 秒），报告原稿 `/tmp/visual-report-1217-3.md`（8,149 字节）。结论：**事实核对 PASS / no blocker，视觉检查 PASS / no blocker**；SHOULD_FIX 3 项（01 Claude 留存范围、02 OpenAI 限的是实时视频及屏幕共享、08 页脚缺厂商署名），NICE_TO_HAVE 3 项（09 页眉、01/02 断行、04③ 补 2025）。处置：
  - **采纳**：`01` 省流/tldr 改「音频不存，请求与整理稿存文字」（为腾字数，事件段删「其」「儿童」，同步「可在管理设置选」「家长可在 Family Link 选」；正文 999/1000 字）；`02` OpenAI 改「GPT-Live-1.2 全双工视频，ChatGPT 手机端实时视频限部分付费档」（恰 40 字上限，补出「实时视频」；屏幕共享仍见事实表）；`09` 页眉改「Claude 博客 · 音频不存，部分文字留存」；`01/02/03/09` 02:29 重渲。
  - **未采纳**：`08` 页脚「本号判断，较真看页脚」为栏目卡片统一模板，本期不改模板（ reviewer 建议页脚改「据 Anthropic 博客及 Quick write 帮助页整理」）；`04③` 未补「2025 年」——卡片字数所限，事实表备注已写 2025；断行由卡片自动排版，未手调。
  - 事实表与 `evidence-a.md` 同步上述措辞；`offsite.tsv` 重生成于全部重渲后。
- **四轮**：`barking review docs/2612/1217 --visual --reviewer codex --executor deepseek --run --brief`（2026-12-19 02:30–02:34 北京，用时 4 分 21 秒），报告原稿 `/tmp/visual-report-1217-4.md`（8,260 字节）。结论：**事实核对 PASS / no blocker，视觉检查 PASS / no blocker**；SHOULD_FIX 4 项（01 Google 省流「学校/无 AI 聊天搜索」偏宽、01 Claude「整理稿」歧义且缺「官方称」、02 主条① 补「版本」、04③「开放」弱化「默认开启」、08 页脚来源署名、06 底图只证明报道背景），NICE_TO_HAVE 2 项（01/02 断行）。处置：
  - **采纳**：04③ 改「Google 筹备对13岁以下默认开启 Gemini 时」（更贴彭博原文 by default）；「对你」把「中小学管理员」缩为「学校管理员」守字数（正文 1000/1000 字）；`03/04` 02:34 重渲；`images/README.md` 06 对应正文改「一、吠点③的报道背景（底图为首段）」。
  - **未采纳**：01 Google/Claude 省流措辞未再改（省流 76 字，正文 1000 字已顶格；「官方称」在事件段，Claude 留存范围见事件段）；02 主条① 未补「版本」——补足 19 字会令 02 主条行溢出（首版已遇），事实表与正文标题保留完整「搜索版本」；08 页脚「本号判断」为卡片统一模板，未改仓库模板；断行由自动排版决定。
- **五轮（终轮）**：`barking review docs/2612/1217 --visual --reviewer codex --executor deepseek --run --brief`（2026-12-19 02:36–02:40 北京，用时 3 分 38 秒），报告存 `sources/visual-report.md`（8,682 字节）。结论：**事实核对 PASS / no blocker，视觉检查 PASS / no blocker**；SHOULD_FIX 3 项（01 Google/Claude 省流措辞、01 页脚「原文依据见后续截图」宜改「部分」、08 小标题宜标 Quick write 与出处），NICE_TO_HAVE 3 项（02 主条补「版本」、07「启用 Quick write 后」、09 译注补 Anthropic 称）。
  - **不再改的原因**：01 省流两条若要按建议收窄（「中小学可选精简搜索版」「请求及整理后听写留存」）需再加十余字，正文已 1000/1000 字顶格；「官方称」与「请求与整理后听写」已在 07/03 事件段逐字写明。01 页脚「原文依据见后续截图」与 08 页脚「本号判断」、08 无来源栏均为卡片模板固定文案，本期不改仓库模板。02 主条补「版本」会达 19 字并令速览主条溢出（首版已复现）。07/09 建议的表述属锦上添花，译文与正文未失实。以上作为残余编辑偏好交终审，不再改动成图。
- **视觉复核汇总**：共五轮（02:13–02:40 北京，复核方 Codex／`gpt-6.2-sol`，主执行方 DeepSeek），各轮结论依次为：一轮事实 BLOCKER 1／视觉 PASS → 二轮事实 PASS／视觉 PASS → 三轮 PASS／PASS → 四轮 PASS／PASS → 五轮 PASS／PASS。已修正 05 页眉过宽、加州基线、OpenAI 范围、搜索 AI 模式表述、事件段「推出时」「拟议命令」、Claude 留存措辞、快捷键条件、彭博默认开启措辞等；最终 11 张正式图与 4 张底图经逐张核对无截断、漏行、压盖或缺字，主帖标记与上传顺序正确。
