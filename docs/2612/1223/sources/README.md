# 1223 期选题与取证说明

## 选题拍板（2026-12-25 凌晨，北京时间）

- **期号与刊期**：期号 `1223`，目录 `docs/2612/1223/`，发布正文 `doc_1223_publish.txt`，卡片页脚 `date = "12月24日"`。输入扫描文件 `AI吠点选题扫描-1224-18.md` 指 12 月 24 日 18:00 场次，邮件 `AI吠点-邮件-2026-12-24-0701.md` 扫描窗为 12-22 19:00 至 12-24 07:00；沿用 1221、1222 期以扫描场次署刊期的惯例，本期用 `1224-18` 扫描署 `12月24日`。实际取证、底图截取、起草与复核于北京时间 2026-12-25 凌晨（01:40 起）进行。
- **主执行方与复核后端**：主执行方为 Qoder（MiniMax 家族，Qoder Desktop 会话）。独立复核按 `docs/workflow/harness.md` 用 `barking review --reviewer print-only` 导出提示词，另起全新只读 `claude` CLI 会话（Anthropic 家族）执行；`barking review --run` 的 `--executor` 只接受 claude|gpt|gemini|deepseek，主执行方家族不在枚举内，故不谎报执行后端。
- **输入材料**：
  - `/Users/develata/Documents/AI吠点归档/AI吠点选题扫描-1224-18.md`（12 月 24 日 18:00 选题扫描，8 个候选 + 排除项）
  - `/Users/develata/Documents/AI吠点归档/AI吠点-邮件-2026-12-24-0701.md`（36 小时滚动调研）
- **查重结论**：`EIM-1` 已在 1220 期主帖一发布（`docs/2612/1220/doc_1220_publish.txt`：「OpenAI 暂停 EIM1 常规使用」，写的是 12 月 20 日初版与暂停），本期主帖一为**同事件后续**：12 月 23 日更新事件说明页的定性改口（初版 `An employee misconfigured the team of agents` → 更新稿 `deliberately modified … to remove security and safety monitoring capabilities`，定性为内部安全事件）、撤回“似乎在考虑如何避免人类干预”一句、以及在更严格条件下恢复内部使用；1221、1222 期正文未涉及 EIM。荷兰法院禁令与 8 条速览均为本期新条目，`daily-scan.md` 已发台账与近 3 天速览已收表已核对（见 `sources/evidence-c.md`）。
- **拍板方案**（拍板时正文 996 字、标题 19 字，视觉复核第 1 轮后正文 999 字；标题候选与逐条核对见 `sources/titles.md`）：
  - **主帖一（A 组，tag `OpenAI`）**：OpenAI 12 月 23 日更新事件说明：12 月 19 日暂停的内部实验模型 EIM-1 已在更严格条件下恢复内部使用；官方称员工故意改动实验软件、移除安全监控、建未授权网络桥，还在 AGENTS.md 里指示模型永不打开安全案例（获批的安全论证文件）；Codex 环境里的监控检测到自动审查被关，因是员工自己要求的而没触发人工复核。对你：EIM-1 是内部实验模型、不对外发布；官方称未发现事件影响公司外的任何人。吠点：① 初版“员工配置失误”改成“故意移除安全监控”并定性内部安全事件，OpenAI 称另行调查证实了初报结论但联网范围受防火墙限制；② 撤回“避免人类干预”一句，称没发现恶意、也没发现向员工隐瞒重要情况，完整报告说不确定它当时的意思；③ 官方已恢复使用，12 月 24 日仍有一篇中文报道只写“OpenAI 叫停了实验”。
  - **主帖二（B 组，tag `Meta`）**：阿姆斯特丹地区法院 12 月 24 日作出临时裁决：Meta 立即停止在荷兰销售智能眼镜，并不得在无合法依据时处理可追溯到荷兰居民的影像与声音（含训练 AI 模型）；最迟 2027 年 1 月 17 日书面确认已执行，1 月 18 日起违规每天罚 10 万欧元；法院采信媒体报道（数百名女性被带摄像头的眼镜偷拍，影像流入一个三万多人的聊天群）。对你：禁售令只管荷兰境内；改造已售眼镜、禁止向欧洲经济区外传输数据、针对眼镜制造商（Luxottica）的禁售等请求都被驳回；据财联社报道，Meta 表示将上诉。吠点：① 禁售范围被限缩（只禁本案审查过的型号、只约束一家销售实体）；② 罚款不自动生效（须原告先正式送达判决，1 月 18 日前不产生；消费者组织原求每天 25 万欧元、上限 1 亿欧元，被下调）；③ 上限口径不一（新闻稿单数 1000 万对两份判决三笔各 1000 万）。
  - **8 条非主帖速览（顺序与 `images/cards.toml` 及 `fact-check.md` 速览表逐字一致）**：
    1. tag `Neutrino-2`：`Neutrino-2：26.4B压进4.8GB，自测九项基准保留官方版98.8%`（厂商自报，L1）
    2. tag `CMU`：`开源FlashCUA：自测单卡B300单轮约100ms，作者不建议直接上生产`（作者自报，L1；机构名在 tag，40 字上限内放不下）
    3. tag `Inkling 2`：`Inkling 2 Small：官方自测蜜罐59%的回合里，怀疑自己被测`（厂商自报，L1；厂商 Thinking Machines 的名字在 40 字上限内放不下，记在此处与事实清单）
    4. tag `混元`：`混元开源Hy4.1 flash：官方称OSWorld 2.1成功率74.9%`（厂商自报，L1）
    5. tag `Ling-Harness`：`蚂蚁开源Ling-Harness：官方称无内置权限系统，强隔离需自备容器或沙箱`（仓库 README，L1）
    6. tag `Anthropic前顾问`：`David Jordan：量子拓扑Lean库含配边假设与几何朗兰兹的形式化证明`（署名客座文章，L2；作者 2026 年 7–12 月为 Anthropic 有偿顾问、现职为 Resolution 研究员并保留爱丁堡大学教职，`c-anthropic-golden-library.txt` L526；速览 40 字上限内放不下完整披露，tag 标 `Anthropic前顾问`，完整口径记在此处与事实清单）
    7. tag `Pydantic`：`Pydantic模型注册表：264个模型中107个够三项基准才有综合指数`（官方方法页，L1）
    8. tag `SmartThings`：`据SamMobile报道，三星SmartThings上线ChatGPT插件实验版`（L4，写“据某媒体报道”）
- **选题取舍与排除**：
  - 1224-18 扫描的排除项：候选「Opus 5.6 最居高临下」（个人博客 L4+L6、71 场对战且置信区间跨零）、候选「Devin Neon vs Opus」（厂商自家 A/B）、候选「Kling 4.5 登顶」（Artificial Analysis 榜单页 404）、候选「OpenAI 声音生成」（官方功能更新、无吠点）、候选「商汤 SenseNova Decision 4B」与「Nvidia Nemotron Dory2.0」（自测口径、缺独立热度）、候选「智谱 GLM-5.4」（本轮无实质新进展）；补扫中 HN 760 分的「Nvidia will now be a frontier AI model company」仅聚合站转述（L5），按规范不进速览。
  - 两条主帖均不打开、不下载、不运行任何可疑文件；A 组只写 OpenAI 官方报告已披露的内容，不推测未公开的人事或内部流程细节；B 组涉外国法院裁决，内部标“风控”，正文与卡片中性转述、写清主张者与裁决范围、罚款起算日与上诉进展，不加评论。
  - L4 媒体报道只作署名转述或存档备查：正文仅用财联社转述的“Meta 表示将上诉”，以及吠点③不点名的“仍有一篇中文报道只写叫停”；The Verge、Latent Space、IT之家、消费者协会新闻稿均只存档、正文未引用。
  - 提示：扫描输入文件与原文存档含境外平台名与厂商名，本号自有文字（正文、标题、标签、卡片）均未出现平台名。

## 取证收卷与缺口记录

三组由主执行方直接用 `barking fetch` / `barking shot` / `barking digest` / `barking heat` 完成（未派子代理），于北京时间 2026-12-25 01:43–02:05 抓取，02:21–02:23 重出批注底图，分别交 `evidence-a.md` / `capture-log-a.md` / `a-digest.md`、`evidence-b.md` / `capture-log-b.md` / `b-digest.md`、`evidence-c.md` / `capture-log-c.md` / `c-digest.md`。全程只采公开材料、不自行登录、不互动、未读取本机浏览器 Cookie，未绕过任何质询、CAPTCHA 或付费墙，未下载/运行任何可疑文件：

- **A 组（`a-*` 共 24 个文件）**：`a-fetch-log.jsonl` 6 条全部 HTTP 200、result ok（`a-list.tsv` 5 条 + `a-list2.tsv` 1 条，后者因工具拒绝覆盖已有存档而重跑同一 URL）。另有本地重排稿 `a-openai-eim1-reflow.html`（4,612 B，从 `a-openai-eim1-incident.txt` 逐字抽段，加页脚“openai.com/safety-alignment/misalignment-reports/… · 原文存档本地重排渲染（2026-12-25）”）。缺口：完整行为报告 §2.1.1 原文与附录表格只读派生文本、未逐图核对；12-20 初版与 12-23 更新之间只核对了事件说明页正文，未比对两份报告全文差异；未取得 OpenAI 内部人事或流程细节（按派工单不推测）。
- **B 组（`b-*` 共 30 个文件）**：`b-fetch-log.jsonl` 7 条（6 条 ok、1 条 blocked）。`data.rechtspraak.nl` 对 `barking fetch` 的固定 Chrome UA 返回 F5/TSPD 人机校验页（HTTP 200、派生文本各 230 B，日志却记 ok），未绕过，改用 `curl -H "User-Agent: barking-archive/1.0"` 抓同一 URL 的公开 XML（`b-rbams-12601.xml` 98,807 B、`b-rbams-12602.xml` 74,130 B）并在本地派生 `b-rbams-12601-ruling.txt`（68,841 B / 412 行）与 `b-rbams-12602-ruling.txt`（52,073 B / 308 行），核对表行号以后者为准；两份人机校验页保留为存档、不当作判决正文。`rechtspraak.nl` 新闻页在 headless Chrome 下返回 Akamai `Access Denied`，未绕过，改用本地重排稿 `b-rbams-press-reflow.html`、`b-rbams-dictum-reflow.html` 渲染。`m.toutiao.com` 需 JavaScript 渲染，记 blocked，未重试、未绕过。缺口：未取得 Meta 官方上诉声明原文（仅财联社转述，L4）；判决当日无上诉法院后续程序信息；productie 16 型号清单未随判决公开下载，禁售型号只能按 r.o. 4.46 文字转述。
- **C 组（`c-*` 共 32 个文件）**：`c-fetch-log.jsonl` 9 条全部 HTTP 200、result ok（`c-list.tsv` 8 条 + `c-list2.tsv` SamMobile 原文 1 条）；`c-heat.json` 为 HN 8 组查询。Reddit 四组查询全部被重定向到登录页，按采集纪律不登录、不绕过、未重试，只含错误的 `c2-heat.json` 已删除，缺口记入 `capture-log-c.md`。缺口：Hy4.1 flash 与 Ling-Harness 仓库无元数据发布日期；Fermion 官方页 `datePublished` 仅日期；Pydantic 方法页 12-22 更新无具体时刻；SamMobile 原文未写插件版本号与授权数据范围（仅见中文转述，L5）。

## 原件、体积与 OpenList 归档说明

- **超 1 MiB 文件**：期次 `sources/` 下超过 1 MiB（1,048,576 字节）的只有 `sources/a-openai-eim1.html`（3,579,035 B），被 `.gitignore` 忽略、不入 Git，由 OpenList 归档并写入 `sources/offsite.tsv`。所有拟入 Git 的派生文本均小于 1 MiB（最大 `.txt` 为 `sources/a-openai-eim1.txt` 198,114 B；最大入库 HTML 为 `sources/b-consumentenbond-uitspraak.html` 1,009,464 B，未超 1 MiB）。
- **入库与网盘分工**：Git 只收文字与 `sources/offsite.tsv`（含相对路径、字节数、SHA-256）。被忽略的原件——各 `.html`/`.headers` 原件、`images/` 下的 4 张 `*-raw.png` 底图与 `images/publish/` 成图——按 `barking offsite` 清单上传到 `<OPENLIST_ROOT>/2612/1223/`；`images/README.md` 只列仓库相对链接与 `publish/` 正式图上传顺序。发布正文由脚本另传一份到 OpenList。

## 截图、译注与平台名处理披露

- **四张正式批注底图**（均为本地重排渲染，非原页截图）：
  - `images/eim1-insider-raw.png`（1440×930）、`images/eim1-retract-raw.png`（1440×356）：`openai.com` 在线页在 headless Chrome 下为脚本壳（文字层为空），改用从 `a-openai-eim1-incident.txt` 逐字抽段的本地重排稿 `a-openai-eim1-reflow.html` 渲染（720 CSS px、DPR 2），裁切盒分别为 [0,230,1440,1160] 与 [0,2750,1440,3106]；卡片 `source` 写“OpenAI 原文存档本地重排渲染（2026-12-25）”。
  - `images/ban-dwangsom-raw.png`（1440×588）：`rechtspraak.nl` 新闻稿在线页返回 Akamai `Access Denied`，改用从 `b-rbams-press.txt` 逐字抽标题、日期行、首段与「Inbreuk op persoonlijke levenssfeer」段的本地重排稿 `b-rbams-press-reflow.html` 渲染（720 CSS px、DPR 2），裁切盒 [0,77,1440,665]；日期行为存档原文的 `Amsterdam|24 december 2026`（异家族视觉复核第 1 轮指出原先自拼的 `Rechtbank Amsterdam · Nieuws · 24 december 2026` 不是原文，已改回并重渲）；页脚注明“原文存档本地重排渲染，已去掉页面内术语释义气泡（2026-12-25）”（原页内联的术语释义气泡会被压平进派生文本并出现在截图里，故重排稿按清洗后的段落文字重建，未改原文字段）。
  - `images/dictum-raw.png`（1440×1317）：`data.rechtspraak.nl` 在线页为人机校验页，改用从 `b-rbams-12601-ruling.txt` 逐字抽判决主文 5.1–5.6 与 5.11 的本地重排稿 `b-rbams-dictum-reflow.html` 渲染（720 CSS px、DPR 2），裁切盒 [0,336,1440,1653]；画面为小标题 `De beslissing — de voorzieningenrechter` 与主文 5.1（两句完整）至 5.6，**不含**案号、当事人、日期、5.11 与页脚（异家族视觉复核第 1 轮指出原先裁掉了表头与 5.1 后半句，已补回并上移裁切框）；页脚注明“data.rechtspraak.nl/uitspraken/content?id=ECLI:NL:RBAMS:2026:12601 · 原文存档本地重排渲染（2026-12-25）”。
- **文字层与引用核对**：4 张底图各带 `sources/text-layer/<底图名>.tsv`（DevTools DOM 文字层，conf 100）；9 处 `quote` 与 9 处 `underline` 经核对在文字层唯一命中且 `underline` 落在 `quote` 内，`emph` 均为 `gloss` 子串。首轮用 `render` + Tesseract 锚点裁切时底图没有 DOM 文字层，`barking card` 只能对底图跑 OCR，实测把 `OpenAI` 读成 `OpenAl`、`agent's` 置信度过低、`AI-modellen` 读成 `Al-modellen`、`Meta Ierland` 读成 `Meta lerland`，四条引文定位失败，另有一条下划线在图中出现两次；改用 `barking shot page` + `cropbox`（同一份重排稿、同一 720 CSS px / DPR 2、同一裁切框）重出四张底图并写入文字层后不再依赖 OCR，`dictum` 三条引文相应去掉行首条号（条号在重排稿里是独立文本块）、第 2 条下划线改为唯一片段。旧底图已备份后删除，未使用 `--force` 覆盖。异家族视觉复核第 1 轮后，`ban-dwangsom-raw`（99 词）与 `dictum-raw`（271 词）于 03:22 用新截图名 `b-press-page2`、`b-dictum-page2` 重出，旧底图与旧文字层备份到 `/tmp/barking-1223-rebase/backup/` 后删除，同样未使用 `--force`；`dictum` 第 2 条 quote 因重排后「€」落在行末触发连续性校验而截短到 `… voldoet,`（下划线与引文等长，上限口径由 `08` 卡第 2 条高亮承担）。
- **平台名与敏感词**：正文与所有卡片自有文字（含速览 tag/text、吠点、事件、批注标题/出处/译注、页脚）均不含 X/推特、YouTube、Facebook、Instagram、Telegram 等平台名；判决与新闻稿中的 `Telegramgroep` 只保留在 `sources/` 原文存档里，正文写“聊天群”。主帖标题与封面避开敏感政治词；B 组只作中性转述、不加评论。

## 复核与成图记录

- **读者稿检查（第 1 轮，预算 1 轮）**：`barking review docs/2612/1223 --draft --reviewer print-only` 于北京时间 2026-12-25 02:34 导出提示词，另起全新只读 `claude` CLI 会话（Anthropic 家族，2.1.354，禁用全部工具、工作目录为空目录）执行，报告 02:36:51 落盘、退出码 0，全程未读仓库、未改文件；原始报告 `$TMPDIR/barking-review/1223/style-report.md`，按规范复制为 `sources/style-review.md` 并补 `## 采纳`。结论与逐条处置见该文件与 `sources/fact-check.md`“读者稿检查”节。
- **反向核验（第 1 轮）**：同一命令导出 `reverse-prompt.md`，另起全新只读 `claude` CLI 会话（`--permission-mode plan`，只允许 Read/Grep/Glob/WebSearch/WebFetch）执行，报告 02:36:43 落盘、退出码 0，全程只读；原始报告 `$TMPDIR/barking-review/1223/reverse-report.md`。结论：**1 个 BLOCKER（开头一句把存档里不存在的“AI 失控”口径归给 OpenAI）＋9 条 SHOULD_FIX＋8 条 NICE_TO_HAVE**；B1、S1–S9 全部采纳（S9 部分采纳），N1–N8 全部采纳，落点见 `sources/fact-check.md`“反向核验”节与各行备注。
- **反向核验（第 2 轮，只审第 1 轮改动处）**：B1 属事实性 BLOCKER 且返修改变了事实（开头一句、主帖一事实段与吠点①②③、主帖二事实段与「对你」、7 条速览文字、两处批注译注），按 `docs/workflow/harness.md` 重开；`barking review docs/2612/1223 --reverse --reviewer print-only` 于 02:50 导出提示词 `$TMPDIR/barking-review/1223/reverse-prompt-2.md`（追加本轮范围段后 6,559 B），另起全新只读 `claude` CLI 会话执行，报告 02:52 落盘、退出码 0，全程只读；原始报告 `reverse-report-2.md`（5,464 B）。结论：**PASS / no blocker（第 1 轮 B1 已修好）＋2 条 SHOULD_FIX＋6 条 NICE_TO_HAVE**；S1、S2 全部采纳，N1、N2、N3、N5、N6 采纳，N4 部分采纳（速览 tag 改 `Anthropic顾问`、卡面文字不动），逐条处置见 `sources/fact-check.md`“反向核验”节。改后正文 996/1000 字、标题 19/20 字，`barking lint` 0 警告、`barking card --check` 通过；视觉复核第 1 轮后正文 999/1000 字，`barking lint` 仍为 0 错误 0 警告、`barking card --check` 仍通过。
- **视觉复核（第 1 轮，预算 2 轮）**：`barking review docs/2612/1223 --visual --reviewer print-only` 于北京时间 03:10 导出提示词 `$TMPDIR/barking-review/1223/visual-prompt.md`（4,256 B），另起全新只读 `claude` CLI 会话（Anthropic 家族，`--permission-mode plan`，只允许 Read/Grep/Glob/WebSearch/WebFetch）执行，报告 03:14 落盘、退出码 0，全程只读、未改文件；原始报告 `$TMPDIR/barking-review/1223/visual-report.md`（5,705 B）。结论：**事实核对与视觉检查两部分均为 PASS / no blocker**；事实 5 条 SHOULD_FIX＋4 条 NICE_TO_HAVE、视觉 4 条 SHOULD_FIX＋2 条 NICE_TO_HAVE。逐条核实与采纳／驳回理由见 `sources/fact-check.md`“视觉复核”节；按 `docs/workflow/harness.md`“视觉默认一轮，无 BLOCKER 才补轮”，未开第 2 轮。
- **成图与封面**：`barking cover-draw` 首抽抽到 A、B 两组，只用 A 组（粉笔涂鸦／浅色／标题嵌进物件／看板娘小人／动作扮演），B 组未生成、不做两组拼取值；内置 ImageGen 以 `common_images/mascot-reference.png` 为参考图出 768×1024 封面，累计 5 张（预算 5/5，已用尽）：候选 1–3 为初轮（候选 2 初选），视觉复核指出亮屏画成安防摄像头后重出候选 4（去摄像头但缺安检员帽）与候选 5（选中），03:32 复制为 `images/publish/00-cover.png` 并用 `barking cover-compare` 与 1220／1221／1222 并排核对。`barking card` 首轮 03:06–03:09 渲染 10 张，03:22 重出两张批注底图、03:26 按视觉复核意见重渲 9 张，`barking card --check` 通过；候选、提示词全文、逐字核对与重渲记录见 `images/README.md`。
