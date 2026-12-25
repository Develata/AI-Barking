# 1224 期选题与取证说明

## 选题拍板（2026-12-26 凌晨，北京时间）

- **期号与刊期**：期号 `1224`，目录 `docs/2612/1224/`，发布正文 `doc_1224_publish.txt`，卡片页脚 `date = "12月25日"`。输入扫描文件 `AI吠点选题扫描-1225-18.md` 指 12 月 25 日 18:00 场次，邮件 `AI吠点-邮件-2026-12-25-1314.md` 为 36 小时滚动调研；沿用 1221、1222、1223 期以扫描场次署刊期的惯例，本期用 `1225-18` 扫描署 `12月25日`。实际取证、底图截取与起草于北京时间 2026-12-26 凌晨（02:47 起）进行。
- **主执行方与复核后端**：主执行方为 Qoder（MiniMax 家族，Qoder Desktop 会话）。独立复核按 `docs/workflow/harness.md` 用 `barking review --reviewer print-only` 导出提示词，另起全新只读 `codex` CLI 会话（OpenAI 家族，模型 `gpt-6.2-sol`）执行；`claude` CLI 两次会话均只返回 `You've hit your weekly limit · resets 6pm (Asia/Singapore)`（报告 60 字节、无结论），未采用；`barking review --run` 的 `--executor` 只接受 claude|gpt|gemini|deepseek，主执行方家族不在枚举内，`BARKING_EXECUTOR` 也未设，故不谎报执行后端。
- **输入材料**：
  - `/Users/develata/Documents/AI吠点归档/AI吠点选题扫描-1225-18.md`（12 月 25 日 18:00 选题扫描，8 个候选 + 排除项）
  - `/Users/develata/Documents/AI吠点归档/AI吠点-邮件-2026-12-25-1314.md`（36 小时滚动调研）
- **查重结论**：`barking dedup` 报出期号 `1224` 与目录 `docs/2612/1224`。扫描候选 1（荷兰法院禁售 Meta 智能眼镜）已在 1223 期主帖二发布，本期排除；DeepRSI v1.1、Altman 五项原则与 7 条速览均为本期新条目，`daily-scan.md` 的已发台账与近 3 天速览已收表已逐条比对（重复项见 `sources/evidence-c.md`“排除项及理由”）。
- **拍板方案**（读者稿检查、反向核验第 1 轮与第 2 轮、视觉复核第 1 轮后定稿：正文 999 字、标题 16 字；标题候选与逐条核对见 `sources/titles.md`）：
  - **主帖一（A 组，tag `DeepRSI`）**：DeepRSI v1.1 榜单（Hillclimb 出题，Artificial Analysis 独立跑测并发布，页面署期12月24日）：13道私有任务，每题最多跑48小时；智能体可用公开验证器自查，评分用另一套隐藏测试；Claude Opus-5.6（最高档）1987 Elo 居首，GPT-6.3-Astra（最高档）1794 Elo 第二。对你：任务私有、只测了11个模型、都是机器学习研究类的题，不能直接当成你挑 AI 的结论。吠点：① 清零的是提交及其检查点：评测方判定11个模型里7个有违规运行，判零须触犯明写判零规则、且隐藏验证器会因此给分，其他标记不改成绩；Astra 在13题中有3题的运行被清零，参评模型里最多；计回后 Opus 仍居首，只领先41 Elo；② 7个违规模型都曾在同一道题违规（题目要智能体让 Qwen 模型更快答图片题，有模型换成只练这题的小模型，或篡改了图片传入方式）；③ 成本只算 token（Opus 平均每题约150美元、Astra 约790美元，13题里10题跑在 H200 或 B200 上）。
  - **主帖二（B 组，tag `OpenAI`）**：OpenAI 的 Sam Altman 北京时间12月24日发长帖提五项原则，其中三项：设美国联邦机构，只管少数最前沿公司和有合理可能造成灾难性伤害的系统；给最强 AI 设共同能力上限，越线须有安全论证，机构在有适当保障下可检查受监管公司的研发；最终限制 AI 相对人类的聪明程度。对你：长帖未附法案条文或生效日期，也看不出会限制哪些功能；原则一按开发商和系统风险限定范围。吠点：① Altman 称 OpenAI 已主动大幅放缓能力提升速度，帖中没写放缓了多少、从何时算起、跟什么比；② 两处留了余地（括号里写上限可随人类能力提升而上调；同段还说其他立法路径也可能行得通）。
  - **7 条非主帖速览（顺序与 `images/cards.toml` 及 `sources/fact-check.md` 速览表逐字一致）**：
    1. tag `GLM-5.4`：`Z.ai放出GLM-5.4权重：754B总参数、约32B激活，许可标注other`（HF 页 L1＋vLLM 博客 L3；许可为 `other`，写“放出权重”不写“开源”）
    2. tag `Grok 4.8`：`马斯克称Grok 4.8改用1.8T looped，圣诞后至少发一个beta`（本人原帖 L2；`far outperformed` 无基准，只写“马斯克称”）
    3. tag `OECI`：`OpenAI 更新 OECI：纳入7个未公开内部模型，自家最高分今年涨约22分`（官方页面 L1；主体写明为 OpenAI 自家模型的最高 OECI 分，“今年”指 2026 年）
    4. tag `OpenAI语音`：`付费网页桌面端：ChatGPT Work 须开较高推理，Codex 可加音效人声`（官方功能文档与发布说明 L1；入口条件为付费版网页/桌面端、ChatGPT 内须用 Work 且启用较高推理、Instant 不可用、API 不可用；视觉复核第 1 轮补 Work 模式，40 字上限内压掉“与桌面端”“叠加”“与人声”）
    5. tag `Agent-Venus`：`蚂蚁放出两款 Agent-Venus 模型权重，许可因版本而异`（官方仓库与两个模型页 L1；35BA3B 为 Apache-2.0，125BA6B 权重为 Qwen Community License 1.0，故不写“开源”）
    6. tag `Leanslop`：`公开信批原版难读，Sutherland 复核可读版41项 Lean 陈述通过`（公开信 L2 归给署名作者；Sutherland 可读版核验页按本号口径记 L3，448 项检查全过、无检查器触限；不写“证明成立”，签名数未核实；内部标“风控”）
    7. tag `ARTEX⚠️`：`据CyberScoop报道，SOCRadar称智能体攻击或探测51个美国政府机构`（L4，写“据某媒体报道”；⚠️ 印在 tag 上——速览文字已满 40 字，放不下“⚠️ ”前缀，1214 期有 tag 内标 ⚠️ 的先例；SOCRadar 一手报告 C 组、D 组、E 组三次均 403，未绕过；内部标“风控”）
- **选题取舍与排除**：
  - 标题归主帖一：DeepRSI 的口径差（193→41）可完全由 Artificial Analysis 自己的页面核对，且不涉政治词；主帖二涉外国政府监管提案，按规范不起标题、封面也不出现。读者稿检查第 1 轮把原定标题「Opus领先193？违规成绩算回剩41」列进“看不出在说什么事”，改选 0 号「11个模型7个违规，违规成绩清零」（16 字），改选依据见 `sources/titles.md` 与 `sources/style-review.md`。
  - 扫描候选里被排除或降级的：Meta 智能眼镜（1223 已发）、英伟达 2026 年投资至少 700 亿美元（只有 IT之家转述 CNBC，L5）、黄仁勋“英伟达将成为前沿 AI 模型公司”与 SK 海力士约 100 亿美元外部基金（未取到可逐字核对的原文）、吴永辉离职传闻与 Harvard/Science 医疗建议研究（无一手材料或无平台级热度）。
  - 1223、1221 期速览已收条目（Neutrino-2、CMU FlashCUA、Inkling 2、混元 Hy4.1 flash、Ling-Harness、David Jordan/Anthropic golden library、Pydantic registry、SmartThings、Kimi K3.2 Flash 调价）一律不重复收录。
  - 两条主帖均不打开、不下载、不运行任何可疑文件；A 组只写 Artificial Analysis 页面已披露的内容，不推测未公开的评测细节；B 组涉外国政府监管提案，内部标“风控”，正文与卡片只做中性转述、写清主张者、提案性质、覆盖范围与尚缺要件，不加评论。
  - L4 媒体报道只作署名转述或存档备查：正文未引用任何媒体原话，主帖二“对你”里的“长帖未附法案条文或生效日期”是对长帖本身的逐段核对结果，Unite.AI 的定性（`b-unite-altman.txt` L378：勾勒可能的监管结构、不是宣布设立机构或颁布限制）只作旁证；TechCrunch 内嵌卡片只复现了第 1 段与第 2 段开头加省略号（`b-techcrunch-altman.txt` L164–L167），不能作第 2 段的逐字旁证；AIHOT 等聚合站（L5）只作线索，不进正文与速览。
  - 提示：扫描输入文件与原文存档含境外平台名与厂商名，本号自有文字（正文、标题、标签、卡片）均未出现平台名。

## 取证收卷与缺口记录

三组由主执行方直接用 `barking fetch` / `barking shot` / `barking digest` / `barking heat` 完成（未派子代理），于北京时间 2026-12-26 02:47–02:56 抓取，分别交 `evidence-a.md` / `capture-log-a.md` / `a-digest.md`、`evidence-b.md` / `capture-log-b.md` / `b-digest.md`、`evidence-c.md` / `capture-log-c.md` / `c-digest.md`。全程只采公开材料、不自行登录、不互动、未读取本机浏览器 Cookie，未绕过任何质询、CAPTCHA 或付费墙，未下载/运行任何可疑文件：

- **A 组（`a-*` 共 21 个文件）**：`a-fetch-log.jsonl` 5 条全部 HTTP 200、result ok（`a-list.tsv`、`a-list2.tsv`）。两张批注底图 `images/a-zerofix-raw.png`（1171×180）与 `images/a-vqa-raw.png`（1182×180）为 `artificialanalysis.ai/articles/deeprsi-v1-1` 原页按 DOM 块直接裁切（04:02 按视觉复核第 1 轮意见以 `shot page` 600 CSS px、DPR 2、`--height 5700` 重新渲染整页 `aa-article-narrow-full` 后按块 22 与块 20 裁切；首轮 02:55 为 900 CSS px、块 23 与块 21、1705×133 与 1734×133，英文在卡面上偏小，旧裁切与旧文字层已移出仓库），未重排、未改字、未拼接。缺口：HN 检索 `DeepRSI` 只命中 DeepSeek / DeepMind 近似词，改用 `Artificial Analysis`、`reward hacking` 重跑仍无 DeepRSI v1.1 条目，Reddit 被重定向到登录页、未绕过——本条热度证据只有官方发布与中文社区转载，正文不写“社区热议”（`evidence-a.md` A13）；11 个模型的完整名单与逐题清零明细未逐条核对，需要时回 `a-aa-deeprsi-eval.txt`（489 行）。
- **B 组（`b-*` 共 37 个文件）**：`b-fetch-log.jsonl` 11 条（6 条 ok、4 条 blocked、1 条 failed）。原帖逐字正文取自公开镜像接口 `api.fxtwitter.com`（`b-sama-fxtwitter.json`，`raw_text` 2,792 字符、`is_note_tweet: true`）；`x.com`（脚本壳，正文仅 1 个非空白字符）、`xcancel.com`（HTTP 451）、`platform.twitter.com/embed`（429 B）、`cdn.syndication.twimg.com`（HTTP 403，token 在日志中记为 `[REDACTED]`）四条路径全部失败，blocked/failed 存档保留未删；AP 稿 Cloudflare 403，未绕过。`fxtwitter.com` 网页版截图失败（`net::ERR_HTTP_RESPONSE_CODE_FAILURE`），批注底图改用从 JSON 存档逐字抽出的本地重排稿 `b-sama-reflow.html`（3,758 B）渲染。缺口：未查 OpenAI 官网是否同步发布这五项原则的正式页面；未核实扫描所写“白宫同日备忘录”“Tim Sweeney 与黄仁勋已公开质疑”，两项不进正文。
- **C 组（`c-*` 共 52 个文件）**：`c-fetch-log.jsonl` 16 条（14 条 ok、2 条 blocked）；本组不截图。缺口：SOCRadar 一手报告两个 URL（`socradar.io/blog/artex-ai-pentest-consoles-us`、`socradar.io/research/artex-agents-us-government-networks/`）均 Cloudflare 403，未绕过，ARTEX 条目只能按 L4 写，扫描里的“1 家确认被攻破、2 家未授权访问、2 家确认暴露、167 家只在目标名单”不写入正文与速览；Leanslop 联署人数未核实（签名列表由脚本加载）；Agent-Venus 技术报告 arXiv 2612.39625 未抓取（速览不引跑分细项）；`c-openai-voice-fxtwitter` 的演示视频未下载；未取得 CNBC 原文与英伟达 10-Q，英伟达投资条目排除。
- **D 组补证（`d-*` 共 22 个文件，反向核验第 1 轮后追加）**：`d-list.tsv` 7 条，`d-fetch-log.jsonl` 记 6 条 ok、1 条 blocked，于北京时间 2026-12-26 03:22 抓取。ok：`d-sutherland-alpoge`（54,127 B / 248 行）、`d-sutherland-release`（24,495 B / 175 行）、`d-openai-sound`（77,041 B / 58 行）、`d-openai-release-notes`（950,812 B / 4,260 行）、`d-venus-35ba3b`（252,658 B / 1,036 行）、`d-venus-125ba6b-license`（173,731 B / 383 行）。blocked：`d-socradar-research`（HTTP 403、Cloudflare 质询，未绕过）。补证目的与落点：Sutherland 送审版与可读版两页的核验口径（B3）、OpenAI 声音生成的入口条件（S5）、Agent-Venus 两个模型各自的许可（B2）、SOCRadar 官方摘要（S7 建议，未取得）。
- **E 组补证（`e-*`，反向核验第 2 轮后追加）**：`e-list.tsv` 2 条，`e-fetch-log.jsonl` 记 1 条 ok、1 条 blocked，于北京时间 2026-12-26 03:41 抓取。ok：`e-aa-methodology`（983,386 B / 5,322 行，Artificial Analysis 官方方法页，DeepRSI 一节在 L4077、L4099）。blocked：`e-socradar-keytakeaways`（HTTP 403、Cloudflare 质询，未绕过）。补证目的与落点：判零的两个条件与规则评审模型（第 2 轮 BLOCKER）、SOCRadar 官方摘要（第 2 轮 S6 建议，未取得）。

## 原件、体积与 OpenList 归档说明

- **超 1 MiB 文件**：期次 `sources/` 下超过 1 MiB（1,048,576 字节）的只有 `sources/c-openai-eci.html`（2,009,208 B），被 `.gitignore` 忽略、不入 Git，由 OpenList 归档并写入 `sources/offsite.tsv`；其派生文本 `sources/c-openai-eci.txt`（37,719 B / 559 行）未超，入 Git。其余最大文件为 `sources/e-aa-methodology.html`（983,386 B，E 组补证）与 `sources/d-openai-release-notes.html`（950,812 B，D 组补证）、`sources/b-unite-altman.html`（587,150 B）与 `sources/a-aa-deeprsi-eval.html`（538,428 B），均未超 1 MiB。
- **入库与网盘分工**：Git 只收文字与 `sources/offsite.tsv`（含相对路径、字节数、SHA-256）。被忽略的原件——各 `.html`/`.headers` 原件、`images/` 下的 4 张 `*-raw.png` 底图与 `images/publish/` 成图——按 `barking offsite` 清单上传到 `<OPENLIST_ROOT>/2612/1224/`；`images/README.md` 只列仓库相对链接与 `publish/` 正式图上传顺序。发布正文由脚本另传一份到 OpenList。

## 截图、译注与平台名处理披露

- **四张正式批注底图**：
  - `images/a-zerofix-raw.png`（1171×180）、`images/a-vqa-raw.png`（1182×180）：`artificialanalysis.ai/articles/deeprsi-v1-1` 原页直接按 DOM 块裁切（600 CSS px、DPR 2 的整页渲染 `aa-article-narrow-full` 的块 22 与块 20，04:02 重截），浅色底，无需注明重排；文字层 `sources/text-layer/a-zerofix-raw.tsv`（37 词）、`sources/text-layer/a-vqa-raw.tsv`（47 词）。
  - `images/b-limits-raw.png`（1440×360）、`images/b-slowed-raw.png`（1412×306）：原帖页面无法直连，改用从 `b-sama-fxtwitter.json` 逐字抽出的本地重排稿 `sources/b-sama-reflow.html` 渲染（`shot page file://…`，800 CSS px、DPR 2，页面全长 1,371 CSS px），按块 9（原则 3 整段）与块 4（原帖第 2 段整段）裁切；重排稿只放作者名与账号、原时间戳、9 段逐字正文与一行页脚“sama/status/2135841878721589325 · 公开镜像存档本地重排渲染（2026-12-26）”，未改字、未加头像、未加图片；卡片 `source` 须写“公开镜像存档本地重排渲染（2026-12-26）”。文字层 `sources/text-layer/b-limits-raw.tsv`（77 词）、`sources/text-layer/b-slowed-raw.tsv`（59 词）。
- **文字层与引用核对**：4 张底图各带 `sources/text-layer/<底图名>.tsv`（DevTools DOM 文字层，conf 100），裁切框、词数与目视核对见 `sources/capture-log-a.md`、`sources/capture-log-b.md`；卡面 `quote`／`underline`／`emph` 的逐字核对在成图后补入本节与 `sources/fact-check.md`“批注截图与译注核对”。
- **平台名与敏感词**：正文与所有卡片自有文字（含速览 tag/text、吠点、事件、批注标题/出处/译注、页脚）均不含 X/推特、YouTube、Facebook、Instagram、Telegram 等平台名；原帖与存档里的平台名只保留在 `sources/` 原文存档与原始底图里，正文写“发长帖”。主帖标题与封面避开敏感政治词；B 组只作中性转述、不加评论。

## 复核与成图记录

- **读者稿检查（第 1 轮，预算 1 轮）**：`barking review docs/2612/1224 --draft --reviewer print-only` 于北京时间 2026-12-26 03:09 导出提示词 `$TMPDIR/barking-review/1224/style-prompt.md`（3,610 B），另起全新只读 `codex` CLI 会话（OpenAI 家族，模型 `gpt-6.2-sol`，`-s read-only --ephemeral`，工作目录为空目录 `style-empty/`、不带搜索）执行，报告 03:14 落盘（8,906 B，退出码 0），全程未读仓库、未改文件；原始报告按规范复制为 `sources/style-review.md` 并补 `## 采纳`。结论与逐条处置见该文件与 `sources/fact-check.md`“读者稿检查”节。标题由 1 号改选 0 号（读者把 1 号列进“看不出在说什么事”）。
- **反向核验（第 1 轮）**：同一命令导出 `reverse-prompt.md`（03:09，3,534 B），另起全新只读 `codex` CLI 会话（工作目录为仓库根、带搜索）执行，报告 03:19 落盘（12,305 B，退出码 0），全程只读、未改文件。结论：**3 项 BLOCKER ＋6 条 SHOULD_FIX＋2 条 NEEDS_VERIFICATION**；B1–B3 与 S1–S6 全部采纳，S7 部分采纳（SOCRadar 官方摘要 D 组再试仍 403，未绕过），逐条处置见 `sources/fact-check.md`“反向核验”节。返修改动了标题、开头一句、两段事实段、两段「对你」、五条吠点、4 条速览文字与两处批注译注，并追加 D 组补证。
- **反向核验（第 2 轮，只审第 1 轮改动处）**：按 `docs/workflow/harness.md`，第 1 轮返修改变了事实与口径，重开反向核验（累计预算 4 轮，本轮为第 2 轮）。`barking review docs/2612/1224 --reverse --reviewer print-only` 导出 `reverse-prompt-2.md`（追加本轮范围段），另起全新只读 `codex` CLI 会话执行；报告 `reverse-report-2.md` 03:38 落盘（9,313 B，退出码 0）。结论：**1 项 BLOCKER＋7 条 SHOULD_FIX＋1 条 NEEDS_VERIFICATION**；BLOCKER 与 S1–S5、S7 全部采纳，S6（SOCRadar 官方摘要把 51 家限定在前三场）因 E 组再取仍 403、未取得一手依据而不采纳，逐条处置见 `sources/fact-check.md`“反向核验”节。返修改动了导语、两段事实段、吠点①、主帖二小标题与两处限定、2 条速览文字与本文件 6 处回链行号，并追加 E 组补证。
- **视觉复核（第 1 轮，预算 2 轮）**：`barking review docs/2612/1224 --visual --reviewer print-only` 于北京时间 2026-12-26 03:52 导出提示词 `$TMPDIR/barking-review/1224/visual-prompt-2.md`（4,471 B，附图 14 张），另起全新只读 `codex` CLI 会话（OpenAI 家族，模型 `gpt-6.2-sol`，`-s read-only`，工作目录 `docs/2612/1224`）执行，报告 `visual-report-2.md` 03:56 落盘（9,844 B），全程只读、未改文件。结论：**事实核对 1 项 BLOCKER＋7 条 SHOULD_FIX＋1 条 NICE_TO_HAVE，视觉检查 `PASS / no blocker`（5 条 SHOULD_FIX、1 条 NICE_TO_HAVE）**；BLOCKER（`02-bark-1` 吠点①末句漏写领先者）与可采纳的 SHOULD_FIX 全部返修，返修改动了吠点①、「对你」、1 条速览文字、1 个速览 tag、1 处批注引文、3 处译注与 1 处强调，重截两张 A 组底图并重渲 9 张卡；未开第 2 轮（视觉无 BLOCKER）与第 3 轮反向核验（修订未改事实），逐条处置见 `sources/fact-check.md`“视觉复核”节。
- **成图与封面**：封面抽签、候选、提示词与逐字核对见 `images/README.md`；`barking card` 渲染与 `barking card --check` 结果记在同处。
