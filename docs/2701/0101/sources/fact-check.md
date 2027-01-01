# 0101 期事实清单

分级按 `EDITORIAL.md`：L1 官方文档、公告、官方账号；L2 署名员工发言；L3 第三方评测或复现的原始页；L4 权威媒体（须写「据某媒体报道」并标 ⚠️）；L5–L7 不进正文与速览。四组取证交卷见 `evidence-a.md`、`evidence-b.md`、`evidence-c.md`、`evidence-d.md`，抓取与截图日志见各组 `*-fetch-log.jsonl`、`*-shots-log.jsonl`、`capture-log-*.md`。正文事实截点为北京时间 2027-01-01 20:38–21:15。

## 主帖一：Claude 聊天标题外传两年半，近一周披露

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 标题与开头句：Anthropic 文档写明聊天标题外传两年半，近一周披露并致歉 | L1＋L2 | ✅ | `a-a-sift-support.txt`；致歉帖公开镜像 `a-fx-anthropic-2138823724597948788.json` | 文档 JSON-LD `dateModified` 2027-01-01T02:04:16Z（北京 10:04:16），页面显示 Updated today；致歉帖 `created_at` 2027-01-01 02:24:48 UTC（北京 10:24:48）；「近一周」指披露时间，见吠点① |
| 1月1日，Anthropic 更新支持文档 | L1 | ✅ | `support.claude.com/en/articles/19350237` → `a-a-sift-support.txt` | 抓取 2027-01-01 20:38:55 北京 |
| 聊天、项目和 artifact 的标题发给了帮它识别假账号的供应商 Sift，部分页面地址也在内，少数情况下还有移动端位置数据 | L1 | ✅ | 同上 | 原句 `We recently discovered that we unintentionally sent chat, project, and artifact titles to Sift, a vendor we use to detect fake accounts and fraud.`、`In some limited cases we also shared mobile location data.` 与 `Page addresses. If you opened Claude from a link with a pre-filled prompt, the address may have included that prompt.`；页面地址条目另写 Claude Console 的搜索词、使用筛选条件与共享 Playground 链接的提示词开头；位置数据条目写 `If a user had given the Claude mobile app location access, Sift may have collected your device's location on apps released between September 2025 and July 2026.`（视觉复核 F3 采纳：位置数据已写进正文事实段） |
| 网页版和桌面版全套餐的标题外传时间是2024年6月至2026年12月 | L1 | ✅ | 同上 | 原句 `Claude on the web and Claude Desktop, all plans: June 2024 to December 2026`；这组区间列在 `Chat titles` 条目下，页面地址条目没有写任何时间区间（反向核验 B2）；另三条区间更短（Claude Code on the web 2026 年 1–5 月、Claude Code on Claude Desktop 2026 年 1–12 月、Claude Duet 2026 年 9–12 月），正文不把「两年半」套到这三项；文档未逐项列套餐名，未给受影响人数 |
| 文档写明完整对话和 API 请求响应没有外发，但标题可能逐字引用提示词 | L1 | ✅ | 同上 | 原句 `Full conversations were not shared.`、`API requests and responses were not shared.` 与 `they can also quote prompts word-for-word, and be edited by users directly`；同页另写位置数据在少数情况下被收集（2025 年 9 月至 2026 年 7 月发布的移动应用版本且须已授权），正文事实段已写「少数情况下还有移动端位置数据」，这组时间区间因字数上限未进正文 |
| 对你：官方没给受影响人数和自查入口，称正在修复并让 Sift 删除相关数据 | L1 | ✅ | 同上 | 全文检索无数量、百分比或用户数；原句 `We're fixing the issue for all users, and Sift is working with us to promptly delete the relevant data from their systems.`（视觉复核 F3 采纳：原文写明 Sift 正配合删除相关数据，正文不再只写「正在修复」）；研究者仓库 `a-bellamy-readme.txt` 给的是 macOS 缓存 grep 自查法，非官方，正文不写 |
| 对你：让移动端升到1.260709以上、网页和桌面端刷新重启 | L1 | ✅ | 同上 `What happens next` | 原句 `If you use Claude on iOS or Android, make sure your app is version 1.260709 or later. If you use Claude or Claude Duet on the web or in Claude Desktop, refresh any open tabs and restart Claude Desktop.` |
| 吠点①：致歉帖称过去一周披露两起隐私事件，说的是披露时间，不是持续时间 | L2 | ✅ | `a-fx-anthropic-2138823724597948788.json`；全文另见 `a-aihot-item-apology.txt` | 原句 `we disclosed two privacy incidents in the past week`，`in the past week` 修饰 `disclosed`；官方文档不写「过去一周」，只写月份区间 |
| 吠点①：致歉帖没写两起各自发生在何时，文档写明其中一起从2024年6月起 | L1＋L2 | ✅ | 同上与 `a-a-sift-support.txt` | 致歉帖全文无任何发生时间或时长；文档区间见上 |
| 吠点②：另一份官方文档讲桌面版的反欺诈设备检查：12月15日至27日，涉及不到10%使用桌面版的个人账户 | L1 | ✅ | `support.claude.com/en/articles/19289096` → `a-umber-finch.txt` | 原句 `The test ran in Claude Desktop from December 15 to 27 and reached fewer than 10% of Free, Pro, Max and Ultra accounts using the app.`；同页另一处写 `between December 15 and 27`，首尾是否都算文档未说明，正文写日期区间而不写天数；分母是使用 Claude Desktop 的个人账户占比，不是用户占比；不含 Team、Enterprise、API 账户与终端 Claude Code；致歉帖全文未点名是哪两起，「另一起」是本号对照两份文档得出的推断，故正文改写为「另一份官方文档讲」（视觉复核第 2 轮 SHOULD_FIX 采纳） |
| 吠点②：这些数字不适用于标题外传给 Sift 这起 | L1 | ✅ | 同上与 `a-a-sift-support.txt` | 设备检查文档只讲这一起测试；Sift 文档全文未出现 Free、Pro、Max、Ultra、Team、Enterprise 字样，Team 与 Enterprise 不在排除名单内 |

## 主帖二：Grok-5 两档同分，Max 每题贵一倍多

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 开头句：Grok-5 两档同分，贵的每题多花一倍多钱 | L3 | ✅ | `b-aa-grok5-article.txt` | 「同分」指智能指数，见下两行 |
| 第三方评测机构 Artificial Analysis 12月31日发布 | L3 | ✅ | `artificialanalysis.ai/articles/grok-5` → `b-aa-grok5-article.txt` | 页面只给日期 December 31, 2026，无时刻与时区；旁证为 HN 提交 2027-01-01 05:02:39 北京；扫描所记「04:55 北京」无一手来源 |
| Grok-5 智能指数60分 | L3 | ✅ | 同上与 `b-aa-model-grok5.txt` | Intelligence Index v5.1.1，含 9 项评测；模型页 `Grok 5 scores 60 (max), 60 (high), 57 (medium), and 48 (low)` |
| 与 Gemini-4 的 Neon 版（59分）接近 | L3 | ✅ | `b-aa-grok5-article.txt`、`b-aa-leaderboard-models.txt` | 文章原句 `in line with Gemini 4 Neon (xhigh)`；公开榜同口径下 Gemini 4 Neon 59 分、Carbon 55 分、Hydrogen 51 分；正文写「接近」而不写「持平」 |
| 仅次于 Anthropic 和 OpenAI 的模型 | L3 | ✅ | `b-aa-grok5-article.txt` | 原句 `behind only Anthropic and OpenAI models`，`only` 不可漏（漏了会被读成排在这两家所有模型之后），正文由「排在……之后」改为「仅次于」（视觉复核第 2 轮 NICE 采纳）；公开榜前四位为 Opus 5.6（65、62）、Fable 5.2（62）、GPT-6.3 Astra（61）。复核方另称「同表 Opus 5.5 为 55 分低于 Grok-5」，本地存档的公开榜与 AA 文章均无 Opus 5.5 这一条目，未能核实，故不写进备注与正文 |
| High 和 Max 两个推理档都是60分 | L3 | ✅ | `b-aa-model-grok5.txt` | 档位是 effort level（max、high、medium、low），不是套餐；两档每任务输出 token 不同（max 73.6k、high 43.1k） |
| 但每题成本分别是2.98美元和6.97美元 | L3 | ✅ | `b-aa-grok5-article.txt`、`b-aa-leaderboard-models.txt` | 单位是美元／每 Intelligence Index 任务；9 项评测按权重加权的每任务平均成本；公开榜以 High 档入榜 |
| 对你：Grok-5 还在 beta，可在官网申请；API 只开放给选定的企业团队 | L1 | ✅ | `docs.grok.com/developers/models/grok-5-beta` → `b-grok-docs-grok5-beta.txt`；`spacexsi.com/news/grok-5` → `b-spacexsi-grok5.txt` | 文档原句 `API access is limited to selected enterprise teams during the beta. Teams without access won't see the model.`；官方发布页另有 `Request beta` 按钮与 `apply to join the beta`（链接 grok.com/grok-5-beta），因此正文不再写「现在还用不上」（视觉复核 F2 采纳）；AA 模型页多处标 `No publicly available API` |
| 对你：定价页写明，一次请求的提示词达到 256K token 后，整次请求都按翻倍价计 | L1 | ✅ | 同上与 `b-grok-docs-pricing.txt` | 原句 `Long-context rates apply to all tokens in a request once its prompt reaches 256k tokens.`；阈值是 prompt tokens；牌价低于阈值输入 2 美元、输出 6 美元，达到阈值后输入 4 美元、输出 12 美元（每百万 token）；beta 期五折未给截止日期 |
| 吠点①：「超过所有公开可用的模型」有前提：Grok 官方原话是在 SpaceX 和 Tesla 的真实工程基准上 | L1 自报 | ✅ | `spacexsi.com/news/grok-5` → `b-spacexsi-grok5.txt` | 原句 `On real world SpaceX and Tesla engineering benchmarks, Grok 5 exceeds all publicly available models.`；原句没有「前沿」一词（反向核验 S5）；TeslaBench 与 SpaceX GNC 的出题、运行与评分方式未公开，模型卡尚未发布，外部无法复测 |
| 吠点①：自家19项对比表里，Grok-5 有9项落后至少一个对手 | L1 自报 | ✅ | 同上 | 表内共 19 行基准（Overall 2、Coding 5、RSI 1、Knowledge work 3、Finance 2、Legal 1、Science 3、Reasoning 1、Cybersecurity 1）；领先或并列第一 10 行，落后至少一个对手 9 行；反向核验逐行重数无误 |
| 吠点②：评测机构 Artificial Analysis 原文说 High 推理档省57%，分母是 Max 推理档的6.97美元 | L3 | ✅ | `b-aa-grok5-article.txt` | 原句 `Grok 5 (high) and (max) both score 60, with high costing 57% less per task ($2.98 vs $6.97)`；6.97−2.98＝3.99；3.99÷6.97＝57.2% |
| 吠点②：按 High 的2.98美元算，Max 贵约134% | L3 | ✅ | 由 2.98 与 6.97 计算 | 3.99÷2.98＝133.9%；两个口径都写，不用单一百分比 |
| 吠点②：成本按牌价算、含推理 token | L3 | ✅ | `b-aa-model-grok5.txt`、`b-aa-grok5-article.txt` | 成本口径原句 `Weighted average cost per Intelligence Index task. Each evaluation's cost is calculated from input, cache hit, cache write, reasoning, and answer token prices, divided by task count, and weighted by its Intelligence Index weight.`；AA 文章的 Pricing 一行列的是牌价（输入 2 美元、缓存 0.20 美元、输出 6 美元），因此「按牌价算」有据；「没算 beta 五折」是据此得出的推断，AA 未明说，已从正文删去 |

## 速览

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| Codex桌面端关分析后仍上传代码变更，OpenAI员工Tibo称6月引入已停用 | L2＋L3 | ✅ | `github.com/openai/codex/issues/71902` → `c-codex-71902-issue.txt`；Tibo Sottiaux 原帖公开镜像 `c-tibo-x-fxtwitter.json`；`learn.chatgpt.com/docs/config-file/config-reference` → `c-openai-config-reference.txt` | 4 次 POST 均 HTTP 200，7 条合成凭据；HTTP 200 只证明请求被接收，不证明留存、访问或训练用途，因速览 40 字上限未写进条目；Tibo 原帖说的是 `the Codex app`，故写「Codex 桌面端」；「关闭所有分析」出自仓库 `config.schema.json`，现行配置参考页只写关闭内置 Statsig 指标导出器；与 Mooth 报告是同一事件的两份独立复现；全部测试值为合成值；速览写「OpenAI员工Tibo」而不写职务：The Decoder 写 `OpenAI product manager`、IT之家写「平台部门负责人」、本人账号简介为 `Codex & ChatGPT @OpenAI`，三种写法都只是媒体或自述口径，未见 OpenAI 官方职务页（视觉复核 NICE 采纳）。 |
| Plaud公告：部分客户录音、转录与AI摘要被未授权访问，客户数官方未给 | L1 | ✅ | `security.plaud.ai/notice` → `c-plaud-notice.txt` | 12 月 15 日发现、12 月 31 日确认范围，间隔 16 天；受影响客户数、暴露窗口、文件数量公告与全部 FAQ 均未给；页面只给日期未标时区；官方措辞是 a subset of our customer workspaces |
| 最高法终审：AI系统不能作专利发明人，官方稿称不意味AI发明不能获专利权 | L1 | ✅ | `enipc.court.gov.cn/zh-cn/news/view-6386.html`（判决书）→ `d-ipc-view-6386.txt`；`ipc.court.gov.cn/zh-cn/news/view-6410.html`（审判动态）→ `d-ipc-view-6410.txt` | (2025)最高法知行终1112号，判决 2026-12-08，判决书页发布 2026-12-28 18:18:03 北京，审判动态稿 2026-12-30 16:38:23 北京；后半句原句 `并不意味着人工智能完成的发明不能被授予专利权` 只见于审判动态稿，判决书对应段没有这句（反向核验 S12）；速览改用官方稿原句口径 `并不意味着人工智能完成的发明不能被授予专利权`（视觉复核 NICE 采纳）。 |
| River发布2.66T参数开放权重基座模型River-1-Base，成绩自测 | L1 自报 | ✅ | `river.ai/river-1-base` → `d-river-blog.txt`；`huggingface.co/riverai-org/River-1-Base` 模型卡 `d-hf-readme.txt` 与许可证 `d-hf-license.txt` | 2.66T 总参、每 token 激活 52.8B、原生 1M 上下文、15.42T token、2304 张 GB300、57.3% MFU；原文 `a 2.66-trillion-parameter open-weight foundation model`，速览补「参数」以免读成文件大小（视觉复核第 2 轮 NICE 采纳）；约 750 万美元是按示例费率 5.45 美元每小时估算而非账单；权重 254 个分片 4,957.64 GiB 即 5.32 TB；许可证要求对外发布的衍生模型名含 River；发布前无第三方独立评测 |
| 加州AB 853平台条款今起生效：下载平台不得明知提供无音画披露标记的生成式AI | L1 | ✅ | AB 853 章节化正本 `d-rtn-ab853-pdf.txt`（§22757.3.2）；SB 1000 正本 `d-rtn-sb1000-pdf.txt` | 内部标风控；§22757.3.2(a) `A GenAI system hosting platform shall not knowingly make available a GenAI system that does not place disclosures pursuant to Section 22757.3.`，(b) `This section shall become operative on January 1, 2027.`；原文对象是 `a GenAI system`，速览原写「系统」单独读不出是生成式 AI，改为「生成式AI」（视觉复核第 2 轮 SHOULD_FIX 采纳）；§22757.3(a) 的隐含披露针对图像、视频、音频内容；义务主体是向本州居民提供源码或模型权重下载的网站或应用，不论是否收费；SB 1000 取消 100 万月活门槛是 2026-09-30 紧急法立即生效，不是今日，且已把托管平台定义移到 §22757.1(h)；leginfo 编纂本被 Cloudflare 质询拦截，未取一手，只作旁证；今日生效的是 §22757.3.1 与 §22757.3.2；§22757.3.3（capture device manufacturer）写明 `(c) This section shall become operative on January 1, 2028.`，故速览写「平台条款今起生效」（视觉复核 F6 采纳）。 |
| FCC批准Starcloud最多8.8万颗卫星备份通信许可，须2033年底前首发 | L1 | ✅ | `docs.fcc.gov/public/attachments/DA-26-1400A1.pdf` 与 `.txt` → `d-fcc-da-26-1400-txt.txt`；新闻稿 `d-fcc-doc-428724-release.txt` | 内部标风控；授权范围只是 backup and emergency TT&C 的射频通信，服务性质 Space Operation Service；8.8 万颗是授权上限而非已部署数；条件 8a 原文 `Starcloud must deploy one authorized space station, place it into its assigned orbit, and operate it in accordance with the station authorization no later than December 30, 2033.`，是强制义务，速览补「须」以免读成发射计划（视觉复核第 2 轮 SHOULD_FIX 采纳）；命令全文检索 processor、thermal、cooling、capacity、gigawatt、power 零命中；由太空局局长依 Section 0.261 签署，未经委员表决 |
| Tambora开发者自测：单场景动画推算比Cycles提速约57倍，画质不对等 | L1 自报 | ✅ | `github.com/ZDisket/Tambora` 发布页、README、`docs/BENCHMARKS.md` → `c-tambora-readme.txt`、`c-tambora-benchmarks.txt` | 动画口径 12.4 小时对 13 分钟（约 57 倍）出自 README 图表的 alt 文本（`c-tambora-readme.html`），`.txt` 里只有每帧时间 31.01 秒对 0.54 秒；alt 原文 `Render time for one minute of film, Cycles as each file is set against Fast Animation. Barbershop 12.4 hours against 13 minutes`，对照方是 Cycles，速览补「比Cycles」（视觉复核第 2 轮 SHOULD_FIX 采纳）；`c-tambora-benchmarks.txt` 写明 `This table does not compare equal quality: Cycles uses the samples stored in each file, Fast Animation uses 8 to 32 and trades some fine detail for speed.`；「58 倍」是 Wccftech 图注与中文转述的口径；静态图 7 个场景中 Cycles 反超 2 个（BMW 1.1 倍、Pavilion 1.3 倍）只在场景常驻内存的质量档成立，默认设置下 Tambora 全胜，故不写进速览；目前只在 NVIDIA 显卡测过；README 图表 alt 文本写明五个场景的一分钟影片耗时：Barbershop 12.4 小时对 13 分钟（约 57 倍）、Pavilion 3.8 小时对 9 分钟（约 25 倍）、Flat 3.3 小时对 12 分钟（约 17 倍）、Classroom 72 分钟对 7 分钟（约 10 倍）、Junk Shop 53 分钟对 7 分钟（约 8 倍），并自标 `Not equal quality`；57 倍只属 Barbershop 单场景，且由每帧耗时乘 1,440 帧推算，速览据此写「单场景动画推算提速约57倍」（视觉复核 F1 采纳）。 |

## 取证纠正的口径（与扫描、派工单不同）

- **A 组**：「两份支持文档同日更新」不成立，Umber Finch 文档的 `dateModified` 仍是 2026-12-29T00:52:55Z；「致歉原文仅见转述」已纠正，官方帖原文已取得；Sift 受影响规模官方未给，正文一律写「官方未给」；子处理商名单原页（`trust.anthropic.com/subprocessors`）未取得一手，只有多源转述，正文不写 Sift 是否在名单内。
- **B 组**：「AA 测得 68%、官方自报 67.7%」的两分法不成立，两数同源，68% 是文章取整；官方对比表是 19 行不是 18 项（落后 9 行成立）；「较 Grok 4.7 +25」与模型页 34→60（+26）差 1 分，AA 原文另写 20–26 分；上下文窗口 AA 写 500K、官方文档写 576,000（输入加输出合计）；扫描称「AA 公开榜未列 Grok 5」是旧状态，本次抓取已列出 High 档。
- **C 组**：「58 倍」不是开发者原话，开发者页面只给 12.4 小时对 13 分钟并自标 Not equal quality；「关闭所有分析」出自仓库 schema，现行配置参考页措辞更窄。
- **D 组**：SB 1000 不是今日生效，而是 2026-09-30 紧急法立即生效，今日新生效的是 AB 853 的 §22757.3.1 与 §22757.3.2；「个人发布均被纳入」不准，义务主体是制作或生产 GenAI 系统并使其在加州公开可访问的人；「首颗要等到 2033 年」是误读，2033-12-30 是最终期限；「把可行性与热管理排除在审查范围」出自 SpaceX 的 DA 26-1384，不是 Starcloud 命令；「英伟达支持」不在 FCC 命令中，出自 Starcloud 自家页面。

## 本期不写与排除

- **A 组**：不写「偷传数据」「每 2 秒回传」「木马」「间谍软件」「全盘扫描」等媒体与社区定性词；不推断 Sift 规模；位置数据已写进正文事实段，其时间区间（2025 年 9 月至 2026 年 7 月）因字数上限未进正文，事实见本表与 `evidence-a.md` A2；设备检查文档的更新时间（12 月 29 日）属实但暗示「该更新而没更新」没有依据，按反向核验建议删去。
- **B 组**：不写「世界第一」的通用能力结论；不写 SemiAnalysis 剔除三域后的 27.8% 与 34.9%（只见于 L5 媒体，本组用 BenchLeader 分域分数复算得 27.80% 与 34.84%，未找到 SemiAnalysis 官方发布）；不写 AA-Omniscience 幻觉率 6% 为「最低」（是第三低，且分母是非正确回答数）；AA-Briefcase 1822 Elo 只属 Max 档（High 为 1790），读者稿检查指出这一项是全文最难懂的一处，正文已删去，卡片与事实表同步。
- **C 组**：PathGuided 预印本《Workhorses》（低价模型加自研引导层 28 项编码任务超过 Opus 5.5）**不收进速览**。理由：作者自营预印本、未经同行评审、28 个任务与评分器私有不公开、引导运行成本为基线 1.3–2.7 倍且无等算力对照、前四条路线与 Opus 的置信区间重叠，40 字速览写不下这些限定，只写结论会变成替它传播。取证保留在 `evidence-c.md` C4 与 `c-workhorses-report.txt`。
- **D 组**：AB-1609「转人工权」（与 D1 是不同法案）、Telegram TinyASR 的 AA 实测、卫报揭谷歌把家长同意当「减速带」（涉外国司法指控且与 1217 期重叠）均不列。

## 批注截图与译注核对

- `a-sift-surfaces`（底图 `a-sift-surfaces-raw.png`，1400×774，由 `a-10-sift-surfaces.png` 复制；底图由页首与正文两段拼接而成，中间有省略，卡片出处已写明「两段拼接」）：两条 note 按在底图上的位置自上而下排序——注①为「标题未外发的范围」（`rects`），注②为时间区间引文 `Claude on the web and Claude Desktop, all plans: June 2024 to December 2026`（底图可见整句，下划线 `June 2024 to December 2026` 在引文范围内；`gloss` 写明标题外发区间并注明同页页面地址条目没有时间区间，即反向核验 B2；`emph`「2024年6月至2026年12月」为 `gloss` 子串）。视觉复核 V1 指出首版把编号②排到了未高亮的 `Claude Code on the web` 一行旁、意思读反，故对调两条 note 顺序后重渲。注①原句 `Titles were not shared from the Claude API, Amazon Bedrock, Google Vertex AI, Microsoft Foundry, Claude Code in the terminal (CLI), Claude Desktop in third-party (3P) mode, or Claude for Government.` 为底图可见整句；Tesseract OCR 把其中的 `Vertex AI` 误读成 `Vertex Al`，按词定位在第 13 个词处中断，故这条 note 改用 `rects`（三行像素框 `[190,394,1122,34]`、`[81,439,1244,37]`、`[80,487,467,32]`，坐标由同一底图的 OCR 词框换算），高亮范围与原句三行一致；`gloss` 逐项列出标题未外发的范围（反向核验 S2 补主语），`emph`「标题未外发的范围」为 `gloss` 子串。视觉复核第 2 轮指出首版拼接后正文以上一句的残词 `shared.` 开头，故把第二段裁切框由 [0,1118,1400,1500] 上移到 [0,1070,1400,1500]，带上完整的 `Full conversations were not shared.`；底图由 1400×726 变为 1400×774，三行 `rects` 的 y 坐标相应下移 48px。
- `a-apology`（底图 `a-apology-raw.png`，1520×770，由 `sources/a-apology-reflow.html` 经 `barking shot render`（file://，`--no-sandbox`）渲染后按框 [40,50,1560,820] 裁切）：引文 `we disclosed two privacy incidents in the past week` 在第二段内，下划线 `two privacy incidents in the past week` 在引文范围内；`gloss` 写明发帖时间（北京 2027-01-01 10:24）、发帖主体与「帖文未写两起各自的发生时间」，`emph`「过去一周披露了两起隐私事件」为 `gloss` 子串。卡片标题 `Anthropic 致歉帖（文字重排）· 称过去一周披露两起`，出处 `公开镜像本地重排，仅摘前两段（2027-01-01）`（视觉复核 V3 采纳：底图只保留作者行与正文前两段，出处须写明仅摘前两段）；底图略去平台标识、互动数与其余段落，不是原平台界面截图。卡片角标「原文截图」与页脚「原图未改」都是模板固定文字，无法改字，视觉复核第 2 轮指出两者与「本地重排」自相矛盾，故在标题里补「（文字重排）」说明。
- `b-aa-takeaways`（底图 `b-aa-takeaways-raw.png`，复制自 `b-13-aa-key-takeaways.png`，1800×1010）：引文 `Grok 5 (high) and (max) both score 60, with high costing 57% less per task ($2.98 vs $6.97)` 为底图可见整句，下划线为其后半；`gloss` 写明两档智能指数同为 60 分、两个成本数字与两个分母口径，并给 57% 补上主语「High 比 Max 省57%（以6.97美元为分母），以2.98美元为分母则 Max 贵约134%」（视觉复核 F7 采纳），`emph`「每任务成本2.98美元对6.97美元」为 `gloss` 子串。
- `b-grok5-pricing`（底图 `b-grok5-pricing-raw.png`，复制自 `b-19-grok5-pricing-256k.png`，2000×1930，深色底）：两条 note 按在底图上的位置自上而下排序——注① `API access is limited to selected enterprise teams during the beta.` 为页面顶部提示框首句，`gloss` 以「官方文档写明」开头并补足同框第二句「没有权限的团队看不到这个模型」（视觉复核 NICE 采纳），`emph`「只开放给选定的企业团队」为 `gloss` 子串；注②原为整句 `Long-context rates apply to all tokens in a request once its prompt reaches 256k tokens.`，视觉复核第 2 轮指出整句高亮在近黑底上把灰字压成暗褐色、缩略图里基本看不见。批注模板的 `.hl` 用 `mix-blend-mode: multiply`、颜色固定，Note 结构只有 `quote`/`rects`/`gloss`/`emph`/`underline` 五个字段，没有「只下划线不高亮」的开关；存档 HTML 的样式表是 `/_next/static/` 相对路径，离线渲染会丢样式，改截浅色主题也不可行。故改用缩短 `quote` 的办法把高亮范围缩到 `once its prompt reaches 256k tokens`、下划线缩到 `256k tokens`，句首 `Long-context rates apply to all tokens in a request` 保持原色可读；`gloss` 仍写明整次请求按长上下文档计价、牌价从输入 2 美元与输出 6 美元涨到输入 4 美元与输出 12 美元、beta 期另按五折（反向核验 S6），`emph`「整次请求的全部 token」为 `gloss` 子串。两条 note 顺序按底图位置排列，是因为批注模板按 note 顺序自上而下排编号，顺序与位置相反会把编号排到底图之外。

## 读者稿检查（第 1 轮）

复核方：Claude（Anthropic 家族，本机 `claude` CLI，模型 opus，全新只读会话，无工具、无仓库）。提示词与报告在 `$TMPDIR/barking-review/0101/`，报告存 `sources/style-review.md`。逐条处置：

- **标题会被读成「官方把两年半谎报成一周」**（最重要）：采纳。标题由 `Claude标题外传两年半，致歉称近一周` 改为 `Claude标题外传两年半，近一周披露`，把「一周」明确为披露时间；小标题与速览主条同步为 `聊天标题外传两年半，近一周披露`。
- **「标题」指什么没说、artifact 不认识、「全套餐的时间」不通**：部分采纳。`全套餐的时间` 改为「网页版和桌面版全套餐的标题外传时间是……」；`artifact` 保留官方用词（删掉会漏掉一类受影响内容），在事实表注明；`它用来识别假账号` 改为「帮它识别假账号」。
- **不知道升级能解决什么**：采纳。「只让移动端升到……」改为「只说正在修复，让移动端升到……」。
- **「设备检查」第一次出现、12天与不到10%前面没提过**：采纳。吠点②改写为「另一起是桌面版的反欺诈设备检查：12月15日至27日，涉及不到10%使用桌面版的个人账户。这些数字不适用于 Sift 这起。」，同时删去无依据的「12天」（见反向核验 S7）。
- **「AA-Briefcase 以1822 Elo 居首」完全不懂，是划走的地方**：采纳，正文删去这一项（同时消掉反向核验 S3 的档位歧义）。
- **「Artificial Analysis」不知道是谁**：采纳，改为「第三方评测机构 Artificial Analysis」。
- **「与 Gemini-4 持平」型号不明**：采纳，改为「与 Gemini-4 的 Neon 版（59分）接近」（同时消掉 S4）。
- **「两档」没解释是套餐还是模式**：采纳，改为「High 和 Max 两个推理档」。
- **「前缀」看不懂**：采纳，改为「有前提」。
- **「自家19行对比表」要读两遍**：采纳，行改为项。
- **吠点②「像数学题」「分母怎么算与我无关」**：部分采纳。改写为「AA 原文说 High 省57%，分母是 Max 的6.97美元；按 High 的2.98美元算，Max 贵约134%。」——把分母归给 AA 原话，保留这一条是因为它正是本帖的吠点；但删去「没算 beta 五折」（推断，见反向核验 NEEDS_VERIFICATION）。
- **第二处「对你」与我无关**：采纳，改为「现在还用不上，Grok-5 还在 beta，API 只开放给选定的企业团队」。
- **「AI 沸点，今日谁吠？」没有信息**：不采纳。这是 `EDITORIAL.md` 规定的固定开场，lint 强制。
- **两个小标题像同一个模板**：不采纳。两条主帖的事实结构确实都是「事实＋反差」，改写会牺牲准确性。
- **建议标题写 `Claude聊天标题外传两年半，近一周才披露`**：不采纳。22 字，超过 20 字硬上限；且「才」暗示官方早已知情，官方文档写的是 `We recently discovered`。

## 反向核验（第 1 轮）

复核方：Claude（Anthropic 家族，本机 `claude` CLI，模型 opus，全新只读会话，工具限 Read、Grep、Glob、WebSearch、WebFetch）。提示词与报告在 `$TMPDIR/barking-review/0101/`，结论存本节。主执行方为 MiniMax-M4，与复核方不同家族；`barking review --run` 的 `--executor` 只接受 claude、gpt、gemini、deepseek 四个取值，无法如实声明主执行方家族，故按 `docs/workflow/harness.md` 用 `--reviewer print-only` 导出提示词后手动调用本机 `claude` CLI。结论：**2 个 BLOCKER，全部采纳**；12 条 SHOULD_FIX 全部核实后采纳；4 条 NICE_TO_HAVE 采纳 3 条；1 条 NEEDS_VERIFICATION 采纳。

- **B1（BLOCKER）标题把「披露时间」写成了「外传时长」**：采纳。已回原文核对，致歉原句 `we disclosed two privacy incidents in the past week` 中 `in the past week` 修饰 `disclosed`，与文档的 `June 2024 to December 2026` 不矛盾。标题、小标题、速览主条与吠点①全部改写（见「读者稿检查」第 1 条）。
- **B2（BLOCKER）「页面地址」被套上了官方没给的时间区间**：采纳。已回 `a-a-sift-support.txt` 核对：区间列表列在 `Chat titles` 条目下，`Page addresses` 条目没有任何日期。正文改为「……的标题发给了……Sift，部分页面地址也在内。网页版和桌面版全套餐的标题外传时间是……」，批注译注删去「与页面地址」并注明页面地址条目没有时间区间。
- **S1 缺「标题可能逐字含提示词」**：采纳，正文补「但标题可能逐字引用提示词」。位置数据因字数上限未补，事实表保留。
- **S2 译注②丢了主语「标题」**：采纳，`gloss` 与 `emph` 改为「标题未外发的范围」。
- **S3「两档跑分相同」过宽、1822 没标档位**：采纳。已核 `b-aa-eval-briefcase.txt`：Max 1822、High 1790。正文删去 1822 一项，「同分」只指智能指数。
- **S4「与 Gemini-4 持平」型号不明**：采纳。已核公开榜 Neon 59、Carbon 55、Hydrogen 51，改为「与 Gemini-4 的 Neon 版（59分）接近」。
- **S5 引号里的话不是原话**：采纳。原文是 `exceeds all publicly available models`，正文改为「超过所有公开可用的模型」。
- **S6 定价译注没写是牌价**：采纳。已核 `b-grok-docs-grok5-beta.txt`：牌价 2→4、6→12 美元，beta 价 1→2、3→6 美元，译注补「牌价」与「beta 期另按五折」。
- **S7「12天、不到10%个人账户」读不懂、分母不全、天数存疑**：采纳。已核 `a-umber-finch.txt` 两处分别写 `from December 15 to 27` 与 `between December 15 and 27`，首尾是否都算未说明，正文改写日期区间并补足分母。
- **S8 加州条目缺「明知」、对象写偏**：采纳。已核 `d-rtn-ab853-pdf.txt` §22757.3.2(a) 与 §22757.3(a)，速览改为「下载平台不得明知提供不给音画加披露标记的系统」。
- **S9「2033年前须首发」期限错**：采纳。已核条件 8a 为 `no later than December 30, 2033`，速览改为「2033年底前首发」。
- **S10 Tambora 把两项测试拼成一项**：采纳。已核 `c-tambora-benchmarks.txt` 的 `This table does not compare equal quality`，速览改为「动画约57倍提速，但画质不对等」。
- **S11 Codex 条目读不懂、范围过宽**：采纳。Tibo 原帖说的是 `the Codex app`，速览改为「Codex桌面端关分析后仍上传代码变更，OpenAI产品经理称6月引入、已停用」，删去普通读者读不懂的「200仅证接收」（事实表保留该限定）。
- **S12 最高法后半句的出处不是判决书**：采纳。已核 `d-ipc-view-6386.txt` 无该句，`d-ipc-view-6410.txt` 第 109 行有；速览改为「官方稿称AI发明仍可申请专利」。
- **NICE「受邀企业团队」应为「选定的企业团队」**：采纳，原文是 `selected`。
- **NICE 删去「更新时间还停在12月29日」**：采纳，理由见「本期不写与排除」。
- **NICE Plaud FAQ 条数**：采纳，改为「公告与全部 FAQ」，不再写具体条数。
- **NICE 加州条号**：采纳，事实表补注 SB 1000 已把托管平台定义移到 §22757.1(h)。
- **NICE Tambora 的 12.4 小时与 Not equal quality 只在 HTML 里**：采纳，事实表注明该数字出自 README 图表的 alt 文本，`.txt` 只有每帧时间。
- **NEEDS_VERIFICATION「没算 beta 五折」**：采纳。AA 文章的 Pricing 一行列的是牌价，据此可推出成本按牌价计算，但 AA 未明说「未计 beta 五折」，正文改为「成本按牌价算、含推理 token」并删去后半句。
- **已核对成立**：官方对比表 19 行、落后 9 行（复核方逐行重数无误）；134% 与 57% 的计算与分母；两份支持文档的 `dateModified`、致歉帖时间、256K 计价规则；Plaud 与 River 两条速览。
- **未覆盖**：两份 README 当时尚未写（配图说明与上传顺序未审）；图片不在只读清单内；外部只重新抓取了 Sift 支持文档与 AA 文章，其余依据本地存档；A、C 两组取证由 Claude 执行，仍需异家族复核——本轮反向核验已回存档逐行核对了进入正文与速览的事实，但未逐行核对各组取证记录的其余行。

## 视觉复核（第 1 轮）

复核方：Claude（Anthropic 家族，本机 `claude` CLI，模型 opus，全新只读会话，工具限 Read、Grep、Glob）。2027-01-02 02:49–02:51，用时 119 秒，退出码 0；提示词与报告在 `$TMPDIR/barking-review/0101/`（`visual-prompt.md`、`visual-report-run.md`）。按 `docs/workflow/harness.md` 用 `barking review docs/2701/0101 --visual --reviewer print-only` 导出提示词后手动调用本机 `claude` CLI——`--run` 的 `--executor` 只接受 claude、gpt、gemini、deepseek，无法如实声明主执行方 MiniMax-M4。附图 9 张（封面与 4 张批注图及其底图），5 张文字卡未附，只核 `images/cards.toml` 里的文字。

结论：**2 个 BLOCKER（V1、F1）全部采纳**；8 条 SHOULD_FIX 采纳 7 条、部分采纳 1 条；5 条 NICE_TO_HAVE 采纳 4 条、不采纳 1 条。

- **V1（BLOCKER）04 批注图编号②标错行**：采纳。首版把编号②排在未高亮的 `Claude Code on the web: January to May 2026` 旁，而它对应的橙色高亮在上方三行，译注②讲「标题未外发」却指着一个受影响的产品，意思读反。原因是批注模板按 note 顺序自上而下排编号，而首版两条 note 的顺序与底图位置相反；已对调两条 note 顺序（未外发范围为①、时间区间为②）并重渲，编号与高亮现在一一对应。
- **F1（BLOCKER）速览 Tambora「约57倍」把单场景写成了整体**：采纳。已回 `c-tambora-readme.html` 的图表 alt 文本核对，README 给出五个场景的一分钟影片耗时，只有 Barbershop 是 12.4 小时对 13 分钟（约 57 倍），其余四个场景约 25、17、10、8 倍，且 `c-tambora-benchmarks.txt` 写明该图由几帧的每帧耗时乘 1,440 帧推算。速览改为「单场景动画推算提速约57倍」，事实表补五个场景的倍数与推算口径。
- **F2「现在还用不上」不准确**：采纳。已核 `b-spacexsi-grok5.txt`：官方发布页有 `Request beta` 按钮与 `apply to join the beta`（链接 grok.com/grok-5-beta）。正文「对你」改为「Grok-5 还在 beta，可在官网申请；API 只开放给选定的企业团队」。
- **F3 漏了位置数据、「只说正在修复」也不准**：采纳。已核 `a-a-sift-support.txt`：官方标题即 `Chat titles and location data…`，正文写 `In some limited cases we also shared mobile location data.`，并写明 `Sift is working with us to promptly delete the relevant data from their systems.`。事实段补「少数情况下还有移动端位置数据」，「对你」改为「称正在修复并让 Sift 删除相关数据」。
- **F4 02 吠点卡单独读不通**：部分采纳。吠点①补主语「致歉帖称过去一周披露两起隐私事件」，吠点②末句改为「这些数字不适用于标题外传给 Sift 这起」。受 1000 字硬上限约束未在吠点里重复写「Anthropic」（卡片标签已标 Anthropic）。
- **F5 06 吠点卡单独读不通**：部分采纳。吠点①补「Grok 官方原话」，吠点②补「评测机构 Artificial Analysis」「High 推理档」「Max 推理档」；受字数上限未写全称里的「第三方」（事实段已写「第三方评测机构」）。
- **F6 加州条「今起生效」过宽**：采纳。已核 `d-rtn-ab853-pdf.txt`：§22757.3.3 的 `(c) This section shall become operative on January 1, 2028.`，今日生效的只有 §22757.3.1 与 §22757.3.2，速览改为「加州AB 853平台条款今起生效」。
- **F7 08 译注「57%」没有主语**：采纳，`gloss` 改为「High 比 Max 省57%（以6.97美元为分母），以2.98美元为分母则 Max 贵约134%」。
- **V2 封面看板娘超出占比上限**：采纳。候选 1 的看板娘约占画面三成，超出「小人」签的「占画面一成以内」，按规则淘汰；重出候选 2（人物高约 28%、宽约 22%，面积约 6%），并替换 `publish/00-cover.png`。
- **V3 05 页脚与实际不符**：采纳。出处改为「公开镜像本地重排，仅摘前两段（2027-01-01）」。卡片角标「原文截图」是模板固定文字，无法改为「原文摘录」。
- **V4 04 拼接未说明**：采纳，出处补「两段拼接」。
- **V5 09 关键句看不清**：采纳。用 `barking shot stack` 把 `b-19-grok5-pricing-256k.png` 二次裁切为两段（顶部说明 + Pricing 表，裁掉 Capabilities 区块与右侧留白），底图由 2000×1930 变为 1780×1204，缩放比由约 0.44 提到约 0.53，末行关键句字号明显变大；出处补「两段拼接」。深色底上的高亮颜色由模板固定，无法调亮。
- **V6 08 原文字号偏小、下划线压字**：部分采纳。底图同样二次裁切（裁掉 AA-Briefcase 一条与留白，1800×1010 → 1770×884），字号放大；下划线仍贴在字母下缘，这是模板固定的 `.ul` 位置，无法下移。
- **NICE 最高法措辞**：采纳，速览改为「官方稿称不意味AI发明不能获专利权」，与官方稿原句一致。
- **NICE Codex「产品经理」出处**：采纳，速览改为「OpenAI员工Tibo」，事实表注明三种职务写法都只是媒体或自述口径。
- **NICE 09 译注①开头「同一页写明」无所指**：采纳，改为「官方文档写明」。
- **NICE 02 吠点②补 iOS/Android 类似测试已关闭**：事实表与取证记录已有该限定，受字数上限未补进正文。
- **NICE FCC「2033年底前首发」像发射计划**：不采纳。速览条目已满 40 字上限，改写会超限；事实表保留「2033-12-30 是首发最终期限而非计划时间」的限定。
- **核对通过**：Anthropic 的标题外传区间、未外发范围、版本号、致歉帖时间与原句、12月15日至27日及不到10%的分母；Grok 的 60 分与 59 分、2.98 与 6.97 美元、57% 与 134%、256K 规则与牌价；19 项对比表逐行重数确为 9 项落后；Plaud、River 的参数量与 Codex 的 6 月引入和已停用；封面标题逐字正确、缩略图清楚、小人落脚点与接触阴影成立；四张批注图的高亮都落在对应原句上，跨行没有漏画，译注无截断或缺字。
- **未覆盖**：01、02、03、06、07 五张文字卡不在附图清单，只核了 `cards.toml` 文字，没有看实际渲染的标题和页脚；事实只对照本地存档，没有重新抓取原页；最高法判决书原文与 River 的「成绩自测」未逐行核；高亮位置与人物占比均为目视判断，没有逐像素比对。

## 视觉复核（第 2 轮）

复核方：Claude（Anthropic 家族，本机 `claude` CLI，模型 opus，全新只读会话，工具限 Read、Grep、Glob）。2027-01-02 02:55–02:57，用时 135 秒，退出码 0；提示词与报告在 `$TMPDIR/barking-review/0101/`（`visual-prompt-2.md`、`visual-report-2-run.md`）。同样按 `docs/workflow/harness.md` 用 `--reviewer print-only` 导出提示词后手动调用本机 `claude` CLI——`--run` 的 `--executor` 只接受 claude、gpt、gemini、deepseek，无法如实声明主执行方 MiniMax-M4。14 张图由复核方自行从磁盘读取。

结论：**事实核对 PASS / no blocker；视觉检查 PASS / no blocker。** 事实 4 条 SHOULD_FIX 全部采纳；事实 3 条 NICE_TO_HAVE 采纳 2 条、不采纳 1 条；视觉 3 条 SHOULD_FIX 采纳 2 条、不采纳 1 条；视觉 3 条 NICE_TO_HAVE 采纳 2 条、不采纳 1 条。

### 事实 SHOULD_FIX（全部采纳）

- **F8 速览 Tambora「提速约57倍」没写跟谁比**：采纳。已回 `c-tambora-readme.html` 的图表 alt 文本核对，原文 `Render time for one minute of film, Cycles as each file is set against Fast Animation. Barbershop 12.4 hours against 13 minutes`，对照方是 Cycles。速览改为 `Tambora开发者自测：单场景动画推算比Cycles提速约57倍，画质不对等`（39 字）。
- **F9 速览加州只写「系统」读不出是生成式 AI**：采纳。已核 `d-rtn-ab853-pdf.txt` §22757.3.2(a)，原文对象是 `a GenAI system that does not place disclosures pursuant to Section 22757.3`。速览改为 `加州AB 853平台条款今起生效：下载平台不得明知提供无音画披露标记的生成式AI`（40 字）；复核方建议的写法丢了 F6 采纳的「平台条款」限定（§22757.3.3 到 2028-01-01 才生效），故保留「平台条款」而把「不给音画加披露标记的系统」压成「无音画披露标记的生成式AI」。
- **F10 速览 FCC「2033年底前首发」像发射计划**：采纳（第 1 轮曾因字数不采纳，本轮复核方给出可行写法）。已核 `d-fcc-da-26-1400-txt.txt` 条件 8a 原文 `Starcloud must deploy one authorized space station, place it into its assigned orbit, and operate it in accordance with the station authorization no later than December 30, 2033.`，是强制义务。速览改为 `FCC批准Starcloud最多8.8万颗卫星备份通信许可，须2033年底前首发`（40 字，删一个「的」换「须」）。
- **F11 吠点②没有署名，且「另一起」是本号推断**：采纳。致歉帖全文未点名是哪两起，事实表也没有标明这是推断。正文与 02 吠点卡同步改为 `另一份官方文档讲桌面版的反欺诈设备检查：……`（全文 994 → 997 字）。

### 事实 NICE_TO_HAVE

- **N8 速览 River「2.66T」没写是参数量**：采纳。已核 `d-river-blog.txt` 原文 `a 2.66-trillion-parameter open-weight foundation model`。速览改为 `River发布2.66T参数开放权重基座模型River-1-Base，成绩自测`（39 字）；原文署名是 `The River AI Team`、站点标题为 `River`，tag 已写 River，故省去「AI」腾出字数。
- **N9 事件卡「排在」漏了原文的 `only`**：采纳。已核 `b-aa-grok5-article.txt` 原句 `behind only Anthropic and OpenAI models`，正文与 07 事件卡由「排在 Anthropic 和 OpenAI 的模型之后」改为「仅次于 Anthropic 和 OpenAI 的模型」。复核方另称「同表 Opus 5.5 为 55 分低于 Grok-5」，本地存档的公开榜与 AA 文章均无 Opus 5.5 这一条目（榜上是 Opus 5.6 的 65 与 62、Fable 5.2 的 62、GPT-6.3 Astra 的 61），未能核实，故不写进正文与备注。
- **N10 速览 Codex「6月引入已停用」缺主语**：不采纳。复核方自己给出的写法 `Codex桌面端关分析后曾上传代码变更，OpenAI员工Tibo称系6月漏洞，已停用` 为 42 字，超过 40 字硬上限；Tibo 原帖说的是 `We've disabled the feature`（停用的是功能而非漏洞），改写「漏洞已停用」反而不准，事实表补记原话。

### 视觉 SHOULD_FIX

- **V7 09 批注注②整句高亮在近黑底上压成暗褐色**：采纳，但改法受限。批注模板的 `.hl` 用 `mix-blend-mode: multiply` 且颜色固定，Note 结构（`card.rs`，`deny_unknown_fields`）只有 `quote`/`rects`/`gloss`/`emph`/`underline` 五个字段，没有「只下划线不高亮」的开关；存档 HTML 的样式表是 `/_next/static/` 相对路径，离线渲染会丢样式，改截浅色主题不可行。故采用替代方案：把 `quote` 由整句缩短为 `once its prompt reaches 256k tokens`、下划线缩短为 `256k tokens`，高亮范围缩到约六个词，句首 `Long-context rates apply to all tokens in a request` 恢复原色可读；`gloss` 仍写明整次请求按长上下文档计价与牌价翻倍。
- **V8 05 角标「原文截图」与页脚「原图未改」自相矛盾**：采纳。角标与页脚都是模板固定文字，无法改字，故在 `cards.toml` 的标题里补「（文字重排）」，改为 `Anthropic 致歉帖（文字重排）· 称过去一周披露两起`。
- **V9 封面看板娘外缘有米白描边、缺网点**：不采纳（保留此图），如实记录。已在 1080×1440 成图上放大目视确认：头发、耳朵与尾巴外确有一圈连续米白描边，人物上色平滑、几乎无网点，与满幅车间的丝网印刷质感不同；邮袋也有类似浅边，脚下有接触阴影，不算悬浮贴片。提示词已写「不加任何贴纸描边或光晕」，成图未完全遵守。两轮视觉复核均判 PASS / no blocker；是否重出一张属封面观感取舍，留给 Develata 决定。

### 视觉 NICE_TO_HAVE

- **V10 封面占比 README 写的 22%/6% 偏小**：采纳，并改为实测。复核方目测「高约 31%、宽约 32%、合画面约 10%」。主执行方在成图上叠加像素网格逐边读坐标并用 `drawbox` 回验：看板娘外接框为 x 59–433、y 553–1006，即 374×453 px，宽占 34.6%、高占 31.5%，外接框面积占画面 10.9%；外接框四角多为背景，按人物轮廓估算的实际覆盖面积低于一成。README 已更正，并记下与提示词的偏差：提示词要求高度不超过画面六分之一（16.7%）、宽度不超过八分之一（12.5%），成图约为其两倍。
- **V11 04 拼接后正文以残词 `shared.` 开头**：采纳。已用 `barking shot stack` 把第二段裁切框由 [0,1118,1400,1500] 上移到 [0,1070,1400,1500]，带上完整的 `Full conversations were not shared.`；底图由 1400×726 变为 1400×774，三行 `rects` 的 y 坐标相应下移 48px（`[190,394,1122,34]`、`[81,439,1244,37]`、`[80,487,467,32]`），全量重渲后目视确认编号与高亮仍一一对应。
- **V12 08 原文字号偏小**：不采纳。底图已二次裁切到 1770×884（原 1800×1010），再窄会截掉引文原句；下划线贴住字母下缘是模板固定的 `.ul` 位置，无法下移。

### 核对通过

Anthropic 的标题外传区间、未外发范围、位置数据、Sift 删除数据、版本号、致歉原句，以及设备检查的日期与不到 10% 的分母；Grok 的 60 分与 59 分、2.98 与 6.97 美元、57% 与 134%、256K 规则、牌价与五折、beta 权限；19 项对比表复核方逐行重数确为 9 项落后；Plaud 与最高法两条速览与存档一致；4 张批注图的译注在主张者、分母与条件上都与原句相符；封面标题逐字正确、缩略图清楚、「小人」站在木台上双手握闸、落脚点与光向成立；01、02、03、06、07 五张文字卡渲染文字与 `cards.toml` 一致，无截断、漏行、覆盖或缺字形；各卡标题、页脚和译注里没有出现需回避的境外社交平台名。

### 未覆盖

没有重新抓取任何网页，只对照本地存档；致歉帖与支持文档的元数据时间戳、SB 1000 正本、River 许可证全文未核；最高法判决书只做了关键词检索，没有通读；封面描边与人物轮廓面积为目视判断，外接框为网格读数，没有逐像素分割；未与前三期封面并排比较。
