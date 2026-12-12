# 1211 期选题与取证说明

## 选题拍板（2026-12-12）

- **期号**：`1211`（`barking dedup` 报「最新一期 1210；新期号 1211，目录 docs/2612/1211」）。
- **线索来源**：`/Users/develata/Downloads/AI吠点选题扫描-1212-18.html`（北京时间 2026-12-12 18:02，候选 8 条，建议发 3 条）。
- **主执行方**：WorkBuddy（DeepSeek 家族）。阶段 ③ 的独立复核须选 `codex` 或 `claude`（异家族）。
- **拍板方案**：3 条主帖 + 5 条速览（速览只上聚合图）。
  - **A 组（主帖一）**：ERCOT 12-10 提交得州 PUC 的《Data Center State and Community Impact Report》（项目号 59142）。理由：一手是公开的 146 页 PDF 加 PUC 卷宗，286/429 与 91.1GW 都能逐项复核；「三分之二没客户」与「需求是峰值两倍」同时成立，本身就是普通读者会转发的反常事实；而报告执行摘要首段自己写明「未独立核实」，纠偏那一半是 ✅ 事实而不是推测。不依赖任何模型发布，隔天也不过期。
  - **B 组（主帖二）**：Blacklight 与 Metascience Observatory 同日公布的论文随机数检测。理由：作者原文、findings 页、代码仓库三处一手齐全，可复现；传播里的「900 篇」是把 500 与 419 相加，作者自己贴的 Venn 图显示重叠只有 150 篇——纠偏有硬依据；两家发布方都写明不判动机，「AI 揪出造假」是读者加戏。
  - **D5 条（主帖三）**：Google 随 TensorFlow 2.22 说明后续只修关键 bug 与依赖更新。理由：中文侧几乎只剩「谷歌放弃 TensorFlow」一句，官方博文全文没有「维护模式」这个词，也没有 EOL；2.21 已预告同一政策；对读者有一条能立刻用上的影响（TensorBoard 从默认安装拆出，`tf.summary.*` 会报 ImportError）。**这条来自 D 组取证的第五项，原位是速览，取证后升级为主帖**（一手为 L1 官方页，比原计划的 C 组更硬）。
  - **速览（5 条）**：马里兰紧急状态（风控，中性转述）、Meta 脑信号解码器、Astra 成本两口径、Kimi 昇腾适配、OpenAI 上海供应链公司。
- **C 组降级记录**：原计划把「OpenAI 上海供应链子公司」作主帖三。取证发现工商登记一手**未取得**（gsxt 与上海市局入口依赖极验滑块、信用中国维护、cods 滑块、爱企查强制登录），登记项只能按 L4「媒体引公示系统」使用；中文名「奥链」与「奥联」并存未裁定；「服务政策不变」并非路透原句（原文只陈述 long-standing policy）；路透全文未提注册资本；「今日设立」抽样 10 家未见。主帖要求可标 ✅ 的一手，故降为速览一条并保留 L4 署名，改由 D5（TensorFlow）补位。
- **排除项与理由**（沿用扫描判断并复核）：Mercor 否认出售轨迹（公司公开否认、涉敏、无一手文件）；OpenAI 首款硬件推迟 2027（单一信源，并入速览背景，不进正文数字）；Anthropic 联创夫妇捐股（慈善安排，无产品/技术增量）；IEEE Spectrum 观点文与 TRACE Act 解读（无可核新事实）；可灵 4.5 内测（无评测、无价格、无开放时间）；Deloitte 员工数据泄露（与 AI 无直接因果）；黄仁勋与 Amodei 互相点名（口水与单句引语）。
- **去重核验**：`barking dedup` 用八个候选组的关键词查过，仅回泛命中（ERCOT 3 处均非该报告；论文随机数 28 处均为往年不同事件；TensorFlow 2 处无关）。再用专名 `rg` 扫往期 `sources/fact-check.md` 与 `doc_*_publish.txt`：`59142`、`ERCOT`、`Blacklight`、`Metascience Observatory`、`maintenance mode` 零命中。Meta 脑信号一条与 1209 期速览撞车（那是 12-09 的通用大脑模型本体），速览条目已写明是「把通用大脑模型微调成感知解码器」。
- **工具环境**：`barking doctor` 0 项缺失（Chrome、poppler、Tesseract、oxipng、opencli 2.1.0、codex 0.177.3、claude 2.1.346、timeout、ffmpeg、`.env` 五键齐全）。`BARKING_EXECUTOR` 未设，`review --run` 需显式加 `--executor`。本机 headless Chrome 在沙箱内仍报 SIGTRAP，各组截图改走 opencli（已在各组 capture-log 记录）。
- **派工单**：`.handoff/2026-12-11-1211-evidence.md`（4 组），切片在系统临时目录 `barking-handoff/1211/`。

## 取证收卷记录（阶段 ① 出口）

四组并行，全部在 60 分钟目标内交回（23:46 派出，01:20 前齐）。

- **A 组（得州）**：一手齐（报告 146 页、封面信 2 页、Batch Zero 报告 26 页、PUC Item 100/101）。**推翻扫描两处**：① 报告全文无「108GW」，只有「61% of requested grid demand」，108.2 是折算；② 4 万亿美元对应 423 个设施自报「完全建成时的总资本投资」（非已投），2,140 亿补贴里仅 25% 已获批或签执行协议。**A 组另有一处判断在首轮复核被推翻**：A 组按 §4.1 的四类反复问题判定「开发进度不在审核项内」，但该报告 §4.2 表 2 明列 `Development activities completed and underway (site preparation, …)`（`a-ercot-batchzero.txt` 第 886 行），财联社的「项目开发进度」并不与原文冲突；据此删掉该条吠点，换成通信世界「仅 142 个已确定终端客户」的口径错（报告为 104 全有、39 部分有，429−286＝143）。发布时刻：PDF 12-11 02:58（12-10 12:58 CST），封面信 05:42，PUC 收件 06:32–06:44。中文侧最早是财联社快讯 12-11 22:54、成稿 12-12 01:48。失败项：Bloomberg 付费墙、Techmeme 无结果、HN 近一周 0 帖、Reddit 登录墙。
- **B 组（论文随机数）**：**推翻扫描两处**：① 「Nature Communications 差 6 倍」算术成立但口径不对——0.45% 只见于 Elton 转述「Derik told me」，Blacklight 从未发布该比率、无分母。② 「900 篇」无出处，作者贴的 Venn 图是 273/150/350，并集约 773。另核清：419＝77＋237＋105 闭合；人工只复核 34 例（33 成立），流程图另标 377 条未人工复核；两家都写 `no claims about intent`。HN 405–408 分 / 113 评（12-12 05:40 提交），扫描的 321 分是更早快照。失败项：PubPeer 403（改 opencli 读取）、Reddit 登录墙、截图降为 1×。
- **C 组（OpenAI 上海）**：见上文降级记录。核清时刻链：中文首发 IT之家 12-11 14:52:02，**早于**路透 17:26:57（扫描写「北京 12-11 晚间」不准确）；ChatGPT 官方支持页 211 个国家/地区列表无中国大陆、香港、澳门。
- **D 组（速览五条）**：D1 行政令 01.01.2026.23 与州长新闻稿双一手；D2 仓库/论文/演示页三处一手，官方限定句齐；D3 两个倍数对应不同基准（AA 智能指数任务 vs Terminal-Bench 4.1）；D4 仅「超节点 0Day 适配及 LoRA 微调验证」有通稿，128 卡只见现场稿；**D5 官方博文已打开，`maintenance` 全文 0 次，政策 2.21 已预告**——据此升级为主帖三。

## 阶段 ① 出口核对（2026-12-12 01:25）

- 四组 `evidence-<组>.md`、`capture-log-<组>.md`、`<组>-digest.md` 齐全；`git status --short` 只有 `.handoff/` 与 `docs/2612/1211/`。
- 角度按取证结果调整三处：A 主帖不写「108GW 是报告数字」而写「折算」；B 主帖不写「Nature Communications 差 6 倍」作结论，改为「不是一把尺子」；C 主帖原位由 OpenAI 上海换成 TensorFlow。

## 阶段 ② 起草（2026-12-12 01:40）

正文 `doc_1211_publish.txt`，标题「429个数据中心没客户，报告说没核实」（18 字），全文 986/1000 字（定稿时 991）。标题候选 10 条见 `sources/titles.md`。事实清单见 `sources/fact-check.md`（含速览 8 条逐条结果）。

## 阶段 ③ 首轮复核与返修（2026-12-12 03:0x）

`barking review docs/2612/1211 --draft --reviewer codex --executor deepseek --run`，复核方 Codex（gpt-6.2-sol，effort medium），家族互斥自检通过（主执行方 DeepSeek）。读者稿检查 1 分 08 秒、反向核验 4 分 41 秒，两份报告全文：`sources/style-review.md` 与 `$TMPDIR/barking-review/1211/reverse-report.md`。

- **三条 BLOCKER**：① 标题「429个数据中心没客户」把分母写进前半，原文是 `286 of 429`，单读会得到 100% 的错结论 → 改「286个数据中心没客户，报告说没核实」；② 吠点「Batch Zero 四类问题里没有开发进度」被原文 §4.2 反证 → 整条删除，换通信世界 142 条；③ 缺少 `images/cards.toml`、`images/README.md`、`images/publish/` → 属阶段 ③ 未完成的产物，成图后补齐并作视觉复核。
- **已采纳的 SHOULD_FIX**：429 是 433 份回函中纳入分析的拟并网设施（≥25MW、含挖矿）、177.4GW 是非同时取电上限、91.1GW 是小时峰值 → 正文补口径词；「未评估电价」收窄为「没测算电价或账单影响」；「并集约 773 篇」删除（Venn 一侧 423 与博文 419 差 4，773 只由转录图得出）；「逐位一致」改「可由随机数生成器复现、无模拟声明」；「发 419 篇」改「标出 419 篇候选」；删「这 500 篇无撤稿声明」（那是发布方自查、范围未写清）；0.45% 不再报分母（65/89,376 只能追到二手转录）；TensorFlow 的「维护模式出自」改「The Register 把它概括为」，并补「新的生成式 AI 工作」范围。
- **未采纳（记录理由）**：「0.073%」保留，因其为 Elton 原文自述；「773」与「撤稿声明」不用，但两者对应的原文摘句留在 `evidence-b.md`。读者稿检查提的「电费谁付」标题不采用——报告没有电价测算，问法会替官方补话（见 `titles.md` 第 6 条）。
- 返修改变事实，按规程重开反向核验（只审受影响处）。

## 阶段 ③ 第二轮反向核验

（待记）

## 阶段 ③ 第二轮反向核验

`barking review docs/2612/1211 --reverse --reviewer codex --executor deepseek --run`，7 分 05 秒，0 条 BLOCKER、5 条 SHOULD_FIX，报告全文 `$TMPDIR/barking-review/1211/reverse-report.md`。逐条处理：

- 采纳：61% 是功率份额不是电量 → 正文改「占申请电网需求61%」；「电价」改「零售电价」、「17日」标明当地；「无模拟声明」改「称未找到模拟声明」；「900篇是把500与419相加」改「聚合站按500加400写成『900篇』」（500＋419＝919，相加这个说法本身不成立）；比率句写明 0.45% 是 Elton 转述、未列分母；TensorFlow 的操作建议改为「用 `tf.summary.scalar` 等接口要自己装」（2.22.0 的 `create_noop_writer()` 构成反例，原稿「否则报错」过宽）；省流补「更新依赖」、把「别家框架」改为「Keras 3等」。
- 采纳（卡片与译注）：四条速览各补限定；批注 08 删去 Venn 三块计数，只留判断句（第三轮视觉复核又建议补一句差异说明，已在译注补「423 与 419 差 4 篇、作者未解释」）。
- 未采纳：删掉「美东」括注。理由：两篇原文都署 12 月 10 日，但 Elton 的 `datePublished` 是 UTC、按美东 12-10 18:58 换算，写「美东」不会误导；已在本清单如实标注这是推断。

## 阶段 ③ 视觉复核

0 条视觉 BLOCKER、2 条事实 BLOCKER（省流论文栏主语、速览第 8 条缺 ⚠️），均已改并重渲；明细见 `fact-check.md`「视觉复核」一节与 `images/README.md`「卡片版式记录」。

## 阶段 ③ 出口核对（2026-12-13 00:4x）

- `barking lint` 0 错误；3 条警告保留——正文两处「TensorFlow 2.22」「Keras 3」被判「型号名用空格分隔」，属产品名与版本号的正常写法，与往期一致。
- 交付物：`doc_1211_publish.txt`（标题 18 字，全文 995/1000）、`images/publish/` 12 张（00–11）、`images/cards.toml`、`images/README.md`、`sources/{README,titles,fact-check,style-review}.md` 与四组 `evidence-*`／`capture-log-*`／`*-digest.md`。
- 待清理清单见 `images/README.md`「待删除」节（本期未删，留待收尾统一次处理）。
- 环境绕行：本机 headless Chrome 在沙箱内 SIGTRAP，`barking card` 全部改用 `/tmp/barking-chrome-shim.sh`（`BARKING_CHROME=` 指向它，内含 `--no-sandbox --disable-dev-shm-usage` 与「截图已落盘即返回 0」）；网络页截图改走 `opencli browser screenshot --full-page` 再用 `barking shot e stack/cropbox` 裁切。
