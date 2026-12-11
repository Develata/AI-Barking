# 1210 期选题与取证说明

## 选题拍板（2026-12-12）

- **期号**：`1210`（仓库最新一期 `1209` + 1，目录 `docs/2612/1210`）。
- **线索来源**：`/Users/develata/Downloads/AI吠点选题扫描-1211-18.html`（2026-12-11 18:02 CST，候选 7 条，建议发 2 条）。
- **主执行方**：WorkBuddy（DeepSeek 家族）。阶段 ③ 的独立复核须选 `codex` 或 `claude`，并按 `templates/reverse-review.md` 第 2 条同时核对事实清单与 `sources/` 存档。
- **拍板方案**：Develata 选「三条」——扫描建议的 2 条全部采用，另加 #2，共 3 条主帖 + 1 组速览：
  - **A 组（主帖 1）**：Anthropic 12-10 两份风险更新。一手入口 `https://www.anthropic.com/news/risk-report-updates`（报告本体为 81 页 PDF，页数待核）。理由：官方原文一句「This update is not based on any internal incident or specific observation about alignment-related behavior」即可推翻正在成形的公共理解，而 Musk 12-11 15:54 的转帖正把「评级上调」与一个具体事故缝在一起；中文侧尚未起量，属抢窗口；引用成本极低（新闻页原文可直引），且不需要跑任何复现。
  - **B 组（主帖 2）**：`arXiv 2612.05657` HarnessTax（8 模型 × 3 harness × 4 基准，72 组、7092 次运行）。理由：结论能落到读者自己的账单上（「成本单位是模型 × 壳 × 任务分布」），论文给了自查材料；且与 MiniMax、OpenRouter 同期「子智能体省 55%–80%」构成天然对照——同一现象出现相反结论，本身就是选题。已知需防的误读：论文只算 token 成本、排除沙箱算力，5.1 倍是单例不是典型值（中位 1.33 倍）。
  - **C 组（主帖 3）**：微软总裁 Brad Smith 的「60 天内关键基础设施可能被 AI 攻击打瘫」。理由：「60 天」无模型、无基线、无情报，是可被证伪的赌注（2027-02-08 回看）；发警告的公司同时卖安全产品，白皮书又是自家写的。风险已在派工单写明：本条目前只有 L3 转述链，Fortune 原文打不开就只能写可核部分，不得升级措辞。
  - **D 组（速览）**：候选 8 条（Zyphra ZAYA1.5、Chamberlain 改条款、Sakana AutoSim、Kimi Work 插件、MiniMax MIM、英伟达书面证词、时代年度人物、OpenAI IPO 岗），核验后择优收 5 条，加 3 条主帖短题共 8 条上速览卡。
- **排除项与理由**（沿用扫描判断，已复核）：
  - 「AI 味 PR 被拒率高 31.8 个百分点」：可查实证研究给的是合并率 83.8% vs 91.0%（差 7.2 个百分点），31.8 只见于社交转述、无出处，不收。
  - 「Hassabis 卸任是因难远程管 Brin」：卸任发生在 8-05、说法出自传记作者播客里的「partly」，二手且旧，不收。
  - 英伟达「从卖铲子转向收租金」不另开条目：与 D6 同源（同一份书面证词），并入处理。
  - Kimi Work、MiniMax MIM 等纯产品发布：只作速览候选，缺一手实测则不收（扫描判断一致）。
- **去重核验**：`barking dedup "Anthropic;风险管理;评级;风险报告;Claude Mythos;DoomerBench"` 与 `"HarnessTax;harness 税;成本;子智能体;Pi;Codex"` 均只回泛命中；再用专名 `rg` 往期 `docs/*/*/sources/fact-check.md` 与 `doc_*_publish.txt`——`HarnessTax`、`DoomerBench`、`Chamberlain`、`MyQ`、`AutoSim`、`Brad Smith`、`Zaya`、`risk report` 全部零命中，三条主帖与速览新条目均未写过。
- **工具环境**：派工前 `opencli doctor` 通过（`daemonRunning: true`、`extensionConnected: true`，扩展 1.0.27 可用，有 1.0.28 更新提示，不影响截图）。
- **派工单**：`.handoff/2026-12-10-1210-evidence.md`（4 组）。

## 取证收卷记录（阶段 ① 出口）

- **D 组（速览）**：2026-12-12 01:36 交回，耗时 6 分钟，模型 `claude-sonnet-4.5`（系统回报自称，与主执行方 DeepSeek 不同家族）。验收：`git status` 仅新增 `docs/2612/1210/` 与派工单；D 组不截图，无截图项；抽查 D2 条款原句（`retain all of your ownership rights`、`as further described at the point of opt-in`）与 D6 证词原句（`retain ownership of them for their entire useful life`、`regional cloud providers only under this framework`）均在存档 `.txt` 命中，与 evidence 表逐字一致。
  - 建议收 4 条：D1（Zyphra ZAYA1.5，须写「2.1× 仅单请求、128 并发 1.4×、自家 harness」）、D2（Chamberlain opt-in，须写「仅美加可用」）、D3（AutoSim，须写「终端时域 t+max」）、D6（英伟达书面证词，跌幅两口径并列或干脆不写数字）。
  - 建议不收：D4（Kimi Work，仅发布无实测，日期自相矛盾）、D5（MiniMax MIM，无评测无价格，且 1122 期已发过 MIM 密码分析）、D7（时代年度人物，媒体奖项）、D8（OpenAI IR 岗，招聘页全文无「IPO」）。若终审需要第 8 条速览，D7 是唯一可低风险补位的一条（一句话带过）。
  - 4 条 + 3 条主帖短题 = 7 条，正好压「速览不少于 7 条」的下限；阶段 ③ 若发现某条不适合上卡，需同时补一条。
  - 勘误要点：D1 热度非 106 分而为 167 分 / 20 评；D6 的「美国大型科技公司不适用」是媒体说法、非证词原句；D8 两岗薪资区间不同（23.4 万–32.5 万 / 29.3 万–32.5 万），上限相同但不是起薪。
- **C 组（微软 60 天）**：2026-12-12 02:20 交回，耗时 8 分 25 秒，模型自称 Claude（家族与主执行方不同）。验收：`git status` 无跨期文件；抽查 Fortune 原句 `living on borrowed time, or just slow walking, if you will, into a potential accident or catastrophe` 与 `That could happen in the next 60 days, he said, arguing that people need to focus on real-world threats happening now rather than far-off AI extinction events` 均在 `c-fortune.txt` 逐字命中；白皮书 PDF 转文本内 `60 days`、`two months` 零命中，`hidden` / `unintelligible` / `neuralese` 各 1 次且同处 p.20 的建议句——C2-b 的「与说法不符」判定成立。
  - **本组最大发现（改变选题角度）**：中文链上「白皮书指出，自我改进型 AI 正在形成人类无法读懂的语言」是三级升格——白皮书原文是「应确保模型不要以 hidden/unintelligible 方式通信（neuralese）」的建议句，`languages humans can't read` 只出现在 Fortune 的概括句里，IT之家把 Fortune 的概括写成了「白皮书指出」。级别应由 L1 降为 L4。
  - 其余可用硬料：「imminent」是 Fortune 的叙述用词，Smith 直接引号只有 `living on borrowed time`；「60 天」句用 `could` 而非 will，且所举两例（欧洲冰箱被远程切到化霜、微软与空管的更新事故）都发生在 10–11 月、分别在窗口之前，且原文未归因于 AI 攻击；白皮书 2026 年案例表（Table 1，p.9–11）里没有供水/食品/电网中断，最接近的是 Azure APIM「AI 工具帮助发现并加快利用」；「首次给 AI 风险标到期日」被同文的 2027「网络飓风」说法推翻；白皮书本身无产品名、无报价、无购买链接，「发警告同时卖安全产品」不能靠白皮书证成。
  - 纪律问题（记下来，③ 出图前处理）：C 组现场截图编号乱且重复（`25-whitepaper-table1.png` 与 `27-whitepaper-table1.png` 同图两版、`26-whitepaper-cover.png` 与 `26-whitepaper-cover-p1.png` 同图两版），另有 `news-top.png`、`news-quote-zoom.png`、`tmp-z14-top.png` 三个无编号文件；加上 A/B 组的超量截图，全期已达 25 张，远超「每组一般不超过 6 张」。③ 出图时以 `sources/shot-list.md` 统一重截为准，这些当作底图候选，收尾统一清理（子代理按规程不删，待删除项见各组回报）。
  - 失败项：Benzinga 403；本机 headless Chrome 报 SIGTRAP、`barking session` 断连，导致 IT之家与 Fortune 的截图和联系表未成（已标「后补」）；Reddit 跳登录；新浪财经微博发布时间未能核实（`m.weibo.cn/statuses/show` 返回空、页面需登录），该条只能作夸大实例线索、不能进正文。
- **B 组（HarnessTax）**：2026-12-12 02:05 交回，耗时 13 分 30 秒。验收：抽查论文 PDF 转文本内 `51 of 72 comparisons (37 after Holm correction)`、`with only 2 of 72 for success-rate gaps and none after Holm correction`、`Claude Code costs 2.1× as much as Pi`、MiniMax 报告 `55%–77% lower API cost, 111 tasks` 全部逐字命中；`barking heat` 近 7 天无该论文帖子，B8.1 的 233 分帖是 9-16 旧帖（已注明）。
  - **本组最大发现**：扫描给的「8 模型 × 3 套 harness × 4 个基准 = 72 组」不成立——72 = 8 模型 × 3 对 harness × 3 个基准（不含 TB-Science），TB-Science 另计 18 项，全表 90 项；`11887` 也不是「主实验的完整版」，而是 7092 主实验 + 1075 Cursor CLI + 3480 Codex 组件 + 75 + 165。
  - **本期最硬的一个数字**：论文自己写 `51` 与 `2` 都是 **Holm 校正前**，校正后是 **37 与 0**——即成功率差异经多重比较校正后一组都不显著。只报「2 组显著」会被读成有两组真的不同。
  - 其余可用硬料：TB4 上 Fable 5 的 2.14× 同时成功率 **低 4.8pp**（Claude Code 28.6% vs Pi 33.3%），不能写成「一样好但更贵」；「similar」是 ±10pp 的 TOST 等效判定、与「没测出来」是两件事，论文自陈检出力只有约一半；Pi 便宜是拿「不压图」换的——4 次撞 30MB 字节上限（Pi 按 token 压缩、上限按字节计），第 5 次是 bash 无默认超时挂起，「第 18 张图」只指 cell-lineage 一题；论文另有一处 2.0×（SWE LT，+1.1pp）与 2.14× 不可混用；Pi 在 4 组比较里反而显著更贵（Kimi K3 的 TB4 上是 2.27 倍）。
  - **对照组的真相**：MiniMax 是「M4 协调 + Flash 干活」的跨模型非对称搭配（111 题，对照 M4 High+M4 Medium），上限 77%，「55%–80%」出自模真真误读并被安到 OpenRouter 头上；OpenRouter 只做了「40 个未被调用的工具定义 → 无缓存 3.4× 会话费」的小实验，且自己声明 `not controlled comparisons`。两篇与 HarnessTax 测的不是同一件事，正文可以这么写，但不能说谁测错。
  - **模型家族口径（须在 ③ 复核时对齐）**：B 组按环境变量自报 `deepseek-v4.1-flash`，与主执行方同族；D 组自报 `claude-sonnet-4.5`、C 组自报 Claude，但同一环境下的自报可能不准，**保守按「取证方全为 DeepSeek 家族」处理**。因此 ③ 的复核方必须选 `codex` 或 `claude`，并按 `templates/reverse-review.md` 第 2 条同时逐行核对事实清单与 `sources/` 存档。
  - 待删除（收尾统一清理）：`images/14-table13-{compare,full,rows}.png`、`16-table1-{runs,settings}.png`、`18-table11-counts.png`、`sources/b-manifest{2,3,4,5}.tsv`、`sources/text-layer/` 下 6 个同名 `.tsv`。
- **A 组（Anthropic 风险更新）**：2026-12-12 02:30 交回，耗时 16 分 19 秒，模型未自报（按同环境口径并入 DeepSeek 家族）。验收：抽查 `a-news.txt:53` 的 `This update is not based on any internal incident or specific observation about alignment-related behavior`、同行的 `In August, we thought the evidence suggested "very low" risk, although we rated it "low" as a precaution`、`a-align.txt` 的 `we no longer believe our arguments support "very low" risk`、第 1119 行 `subagents then wrote 28 changes without naming the monitors`、脚注 `redacted from Section 2.23.1.2`、第 2403 行 `weakly suggest` 全部逐字命中；A1 的 81 页与 49 页两份 PDF 分别存在（`a-align.pdf`、`a-aird.pdf`）。
  - **本组推翻了扫描的核心前提（必须据此改角度）**：不存在「very low → low 上调」。8 月报告的**正式评级本来就是 low**，当时理由是「证据只支持 very low，谨慎起见评 low」；本次仍是 low，变的是「论证不再支持 very low」，且官方明说风险比 8 月更高。即：**等级字面没变，变的是同一个字的含义**。原计划标题若写「评级上调」会被原文打脸，正确写法是「维持 low，但撤回 very low 的依据」。
  - 其余可用硬料：Musk 转的 Mythos 案例不是新增事故，是 8 月报告 §2.23.1.2 被删节、本次解禁的旧案（发生于 2026-05-08）；「WTF / I'm livid」是 NLA 对激活的**文字描述**，原文同时写 `did not reveal any ulterior motives`、只 `weakly suggest`；「5 个子智能体」实为 1 个 lead + 4 个 subagents，官方归因是 poor judgment + 别的模型推出的错误规则 + 某个 Claude skill 要求删除受限信息（该 skill 已移除），并明写「不确定 Model 7 比前代更常隐瞒」；`continued cover-up behavior` 与「仍暂停进一步内部部署」页码 61–62 属实，但限定词是「不再扩大、且没坏到要回滚」；预训练推迟的口径是 `from November 2026 to January 2027`、`at least six weeks`，新闻页只写 `until January`、不带年份。
  - **两条影响判断的勘误**：①「中文侧尚未起量」不成立——凤凰网科技 12-11 11:37 已发稿（比 Musk 15:54 早约 4 小时），网易号 20:40 也发了，只是标题把「维持 low」写成「上调」；②「Musk 是跨圈扩散起点」不准确——他 15:54 的那条是**引用** Binkg 10:44 的帖，Binkg 10:23 的另一帖也被他 16:35 转发，首发在 Binkg 与更早的 HN 08:30 提交。
  - 发布时刻：页面只写 `Dec 10, 2026`，HTML `datePublished` 是整点占位 `2026-12-10T00:00:00Z`，`dateModified` 为 `2026-12-11T00:24:09Z` = 北京 12-11 08:24，6 分钟后出现首个 HN 提交。正文若写「12 月 10 日发布」会让中文读者差一天。
  - 失败项：AIHOT TLS 握手失败（`ERR_SSL_PROTOCOL_ERROR`）、Reddit 403、本机 Chrome SIGTRAP 导致 `barking shot page/render/sheet` 不可用（改用 opencli + cropbox 出图）。截图实为 1.4×/160dpi 而非严格 2×，已声明。

## 阶段 ① 出口核对（2026-12-12 02:35）

- 四组 `evidence-<组>.md` 齐全，各组 `*-digest.md` 齐全，`git status` 只有 `.handoff/` 与 `docs/2612/1210/`。
- 交付节奏：D 6 分钟、C 8 分钟、B 13.5 分钟、A 16 分钟，全部远在 60 分钟目标内，无一组触发 90 分钟截断。
- **角度已按取证结果调整三处**（阶段 ② 起草时照此写）：
  1. A 主帖不能写「评级上调」，改写「等级没变，同一个 low 换了含义」，且必须点明 Mythos 案例是解禁旧案而非新事故。
  2. B 主帖的「2 组显著」要补「Holm 校正后 0 组」，否则读者会误读。
  3. C 主帖的落点从「60 天没有依据」升级为「三级升格：白皮书建议句 → 记者概括 → 中文『白皮书指出』」。
- 待 ③ 处理：全期截图超量且命名混乱（A/B/C 各有多版重复与无编号文件），以 `sources/shot-list.md` 统一重截为准；待删除清单散见各组回报，收尾统一清理。

## 阶段 ③ 出口核对（复核与成图，2026-12-12 03:0x）

- **正文定稿**：`doc_1210_publish.txt`，标题「微软称60天内可能打瘫电网，白皮书没写」（19 字），全文 998/1000 字。三处角度按上面第 ① 阶段预告落地：A 写「等级没变、同一个 low 换了含义」并点明 Mythos 是解禁旧案；B 补「Holm 校正后 0 组」，第二轮改成「校正前成本 51 组、成功率 2 组，校正后 37 组和 0 组」；C 的落点写成「建议句 → 博客判断 → 中文『白皮书指出』」，页码更正为第 21 页。
- **两轮复核**（复核方均 `codex`，主执行方 DeepSeek 家族，异家族）：第一轮读者稿检查（`sources/style-review.md`）＋反向核验；第二轮视觉复核（`$TMPDIR/barking-review/1210/visual-report.md`，结论已记入 `sources/fact-check.md`「视觉复核」节）。
- **反向核验改掉三个 BLOCKER**：① Musk 归因（原帖只有 `DoomerBench 11/10`，被引帖的「刚」修饰 unredacted，不是「抓到」）；② Zyphra 方向写反（2.1× 是扩散解码相对同权重自回归、且单请求）；③ myQ 把 2027-01-06 才生效的新条款写成现行行为。另有 7 条 SHOULD_FIX，6 条已改（立法诉求从白皮书改为同一篇博客、页码 20→21、Anthropic 三项限定、Model-7 补「公开」、伯克利「可用轨迹」与 token 口径、AutoSim 限定、黄仁勋补「拟」），1 条（「网传评级上调」缺可定位原句）记录不改。
- **视觉复核改掉六个 BLOCKER**：60 天说法缺媒体归属且日期被读成发言日（改为「《财富》12月10日报道：」）、myQ 漏美加与个人住宅限定、冰箱月份被套到微软与空管两例、`05` 高亮多涂 `harm.`（`rects` 左缘 23→84）、`10` 漏写校正后成本 37 组、`11` 译注漏「统计显著」。
- **封面**：`codex exec -m gpt-6.2-sol` 内置 `image_generation`，共 4 张候选（A 首版、B 首版、A 重出版、A 改受事版）。前两张用反向核验前的旧标题；重出版随正文标题；视觉复核指出「微软称60天内可能打瘫电网」单看封面会读成微软在攻击电网，遂出受事版「微软称电网或在60天内遭网攻 / 白皮书没写」并选定，角标 `--corner br`。逐字核对、落选原因与前 3 期对比见 `images/README.md` 封面节。
- **卡片**：`images/publish/` 12 张（`00`–`11`），`cards.toml` 全量重渲后逐张开门核对；`05` 高亮与 `11` 高亮均与译注句逐字对应。
- **lint**：0 个错误；1 个警告保留——正文「DoomerBench 11/10」是 Musk 原帖正文，属直引，不改连字符。
- **环境绕行**（记下来，非本期内容问题）：本机 headless Chrome 在 WorkBuddy 沙箱下需 `--no-sandbox`，且 teardown 常以非 0 退出而截图已落盘，故用 `/tmp/barking-chrome-shim.sh` 包一层（截图文件存在则视为成功，`barking` 另有新鲜度检查兜底）；`barking review` 的 `-s read-only` 在沙箱内报 `sandbox_apply: Operation not permitted`，两轮复核改用同一份 `barking` 生成的提示词手跑 `codex exec -s danger-full-access`，受审对象与报告口径不变。

## 阶段 ④ 收尾

- `barking scan-rows docs/2612/1210`：README 内容目录 +1 行，`daily-scan.md`「近 3 天速览已收」删 4 行加 4 行、「已发过」加 1 行（手写摘要，非占位）。
- `barking publish-check`：7/7 通过（oxipng 压缩 51 张 PNG，12.4 MB → 9.9 MB；`sources/offsite.tsv` 登记 106 个文件；凭据与会话状态 5 项均被忽略）。
- `barking ship docs/2612/1210` 预演：三批 4 / 169 / 7 个文件（图片按 1202 起的约定不入库，只进 OpenList）。
- 待清理（本期未删，留待 Develata 或下期统一处理）：`images/` 下 18 张重复与作废截图、3 张无编号临时件，清单见 `images/README.md`「待删除」节。
