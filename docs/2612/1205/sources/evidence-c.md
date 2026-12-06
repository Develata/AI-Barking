# 1205 期 C 组（速览）取证结果

取证人：Claude Haiku 5.5（模型 ID `claude-haiku-5-5`），2026-12-06 北京时间 23:42–23:52 执行。
范围：C1–C8 全部取证，C9（备选）已取证。未截图（C 组不需要）。原始存档在本目录 `c-c-<name>.html|.txt|.headers`（文件名因清单 name 自带 `c-` 而为 `c-c-…`），抓取日志 `c-fetch-log.jsonl`，热度 `c-heat.json`、`c-hn-<id>.json`、`c2-heat.json`、`c3-heat.json`、`c4-heat.json`（HN 搜索）。

状态用词：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。
“级”按 `EDITORIAL.md` 事实分级：L1 官方；L2 员工署名；L3 第三方原始页；L4 权威媒体；L5 二手/转载/聚合；L6 社交转述。非员工的个人博客属 L1–L3 之外，参照 1203 期 C4 先例，“视同 L4，交主执行方定”。

## 一、逐条证据表

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| C1 微软 MAI Transcribe 2.5 | L1（厂商页）；性能数字为厂商自测 | `https://microsoft.ai/news/mai-transcribe-2-5/`；`https://microsoft.ai/models/mai-transcribe-2-5/` | 新闻页：“covers 65 languages, all at $0.10 per hour of audio”；“supports up to 10,000 keywords”；“processes an hour of audio in under 6 seconds”；“ranks first on FLEURS across 64 languages1 …, with an average word error rate of 4.5%”。模型页：“Pricing (limited time) $0.10/hr of audio”；“Promo price until end of year.”；“Avg WER on FLEURS (Top 25 Languages) 3.0%”；“WER on Artificial Analysis (#2) 1.95%”；“Latency (model inference) 1hr audio → 6s”。 | 无 | 见下“C1 细节”：FLEURS 两个口径（64 语言 4.5%；前 25 语言 3.0%）；速度为厂商内部测量；0.10 美元为限时促销价，“Promo price until end of year”仅见模型页，新闻页无此限定 | 部分支持 |
| C2 Hatchery 原始日志记忆 | L1（厂商博客；作者 Arjun Kumar 为 Hatchery 产品方，博文末段推广 Hatchery） | `https://hatchery.build/blog/the-bitter-lesson-for-agent-memory`（页面日期 2 Dec 2026） | “On DolphinBench, using the leaderboard's GPT-5.6 Luna model, the raw-log approach scores 85.7% at $4.73, beating Graphon (84.0% at $11.84) …, and outperforming memory stores like Mem0 (70.7% at $96.21)”；“On LongMemEval V2, our system scores 79.8%, close behind AgentRunbook-C at 81.2%”；表注：“DolphinBench (600 tasks, GPT-5.6 Luna high effort, GPT-5.6 Sol judge, $0 ingest). Graphon V1 and Supermemory are self-reported.” | 无 | 厂商自家系统；Graphon V1 与 Supermemory 为其自报（原注）；Mem0 数字取自 DolphinBench 仓库榜单；成本口径为博文所列，“$0 ingest”；未独立复现 | 已找到 |
| C3 微软 Freehand 极简 Agent 框架 | L1（项目页）；论文为 arXiv 预印本（`arXiv:2612.02442`，Submitted on 1 Dec 2026） | `https://microsoft.github.io/FreeHand/`；`https://arxiv.org/abs/2612.02442` | 摘要：“Across five domains and three frontier model families, Freehand is better, cheaper, and faster at the same time. It outscores the first-party harness of every model (Codex, Claude Code, and Gemini CLI) in all 11 settings, by 5.1 points on average at 49% lower cost”；“It also outperforms OpenCode, Pi, DeepSeek Harness, and a bash-only harness …, while with lower-tier models the first-party harnesses win again.”；图注：“On all three lower-tier models the first-party harness still helps, leading Freehand by 5.1 to 6.7 points. On all three frontier models the order reverses: Freehand leads by 2.5 to 7.6.”（该图为 Terminal-Bench 4，均值 5 轮） | 无 | “11 settings”：正文文字无法枚举；逐配置表格未进入文本存档（仅有表题与图注），故 11 的构成未核（待主执行方看论文 HTML 表）；反例（低档模型原厂框架胜）的图只有 Terminal-Bench 4 一个基准；成本为 list price 估算；“All results” 表的 “Gemini 4 Carbon” 只在 TB4 上评测；作者注：部分作者“Work done during an internship at MSRA”（脚注，非机构官方发布声明）；预印本，未经同行评审 | 部分支持 |
| C4 Claude 遥控百元无人机 | 个人博客一手自述（作者 Oleksandr Gorpynich，公开署名；非 L1–L3，视同 L4，交主执行方定） | `https://oleksgorpynich.com/blog/claude-drone`（页面日期 05 Dec 2026） | “Claude never actually sends any commands itself. It has some tool calls, and the harness decides whether things are ‘safe’.”；“About 0.5 s for the picture, 0.1 s for the depth model, and 5.6 s for Claude, so a little over 6 s from frame to decision, then 2 to 3 s for the drone to carry it out. A step takes about 9 s in total.”；“I think this is super cool, and I think it's a first step, showing that frontier models today could probably do something like this.” | 无 | 单次演示：正文未给成功率或重复次数；结果以两段 YouTube 飞行视频与 4 张图呈现（未存档）；所用模型仅写 “Claude”，无版本号（HTML 中无其他模型名）；无人机为 Ryze Tello，正文无价格，“$100” 只见标题；“9 秒”指单步（含无人机执行），不是完成任务时间；避障阈值 0.35 m 为作者测试所定；控制循环代码块在存档中缺失（页面以图/视频呈现，未转为文本） | 部分支持 |
| C5 Pipedream 安全事故波及 Perplexity 连接器 | L1（两家官方状态页） | `https://status.pipedream.com/incidents/b0z0nrj3gdk9`；`https://status.perplexity.com/incidents/01M915PACNW98P5015NZ4NTQHE` | Pipedream：“we have temporarily disabled the Pipedream service”（Posted Dec 04, 2026 - 17:27 UTC）；“API keys belonging to end users of a subset of our customers were compromised.”（Posted Dec 04, 2026 - 21:37 UTC 更新段）；“we proactively took the Pipedream service offline while we implemented broader remediation measures”（Posted Dec 05, 2026 - 20:22 UTC）。Perplexity：“User data and credentials stored on Perplexity are not compromised.”；“There is no current indication that user OAuth tokens were affected.”；“we have disabled Pipedream-powered connectors as a precaution while the incident is investigated.”；“Pipedream connectors remain disabled.” | 无 | Pipedream 时间为 UTC。Pipedream 的两段更新口径：Dec 04 21:37 UTC 段写 “On December 3, we became aware of a cybersecurity incident …”，Dec 05 20:22 UTC 段写 “On December 2, an attacker was able to exploit a vulnerability …”（时间线 Dec 2–4）。Perplexity 页面显示为美东时间（UTC−5，由 ISO 时间 `published_at 2026-12-04T18:40:00Z` 显示为 “01:40 PM” 核出）。“static API keys” 指 Dec 3 外泄的一类凭据；OAuth token 为“no current indication”；页面当前状态 Monitoring | 已找到 |
| C6 METR：困惑度断点与能力指标不同步 | L3（METR 研究笔记，作者自述 “scrappy”） | `https://metr.org/notes/2026-12-05-possible-explanation-for-trend-break-discrepancies/` | 标题：“OpenAI perplexity shows a trend break, but we don’t see this in agentic capability measures like ECI and MCI. We present a possible reconciliation: models differ in their ability to utilize multiple output tokens.”；“We fit the parameters of our model globally to 15 OAI models”（脚注 13）；“For OpenAI, α = 308 (95% CI: 275 to 367), β = 202 (167 to 268), γ = 16.0 (13.4 to 18.4). For Anthropic, α = 324 (251 to 360), β = 685 (434 to 816), γ = 14.2 (7.4 to 25.1).”（脚注 17）；“And where we analyze Anthropic models, we use their provided pretraining loss.”（脚注 4）；“this work was done in a scrappy fashion, and other explanations are possible.” | 无 | 模型：ECI = α − β·log-ppl + γ·log₁₀(tokens/3,000)；**β 的 log-ppl 口径不同**：OpenAI 用 OpenAI 的 base-model log-perplexity；Anthropic 用 Anthropic 自己公布的预训练损失（脚注 4），因此 β = 202 与 β = 685 **不能直接比较**；Anthropic 拟合改用 10,000 作归一化常数（脚注 11），该常数只平移 α，不影响 β、γ；正文未写 Anthropic 拟合的模型数（只称 “drop Claude 2”，脚注 16）；Anthropic γ 置信区间很宽（7.4–25.1），METR 称 Anthropic 方法 “somewhat worse”；脚注 15 链接 `anthropic.com/research/measuring-capabilities-pacing-frontier`，即 1204 期 C7 已存档的 Anthropic 页（`docs/2612/1204/sources/`）；页面日期只给 2026-12-05（元数据 00:00 −08:00，视为“官方未给时刻”）；HN 搜索未命中（`c2`/`c4` 热度文件） | 已找到 |
| C7 克雷数学研究所千禧年奖 Update | L1（CMI 官方新闻页与规则页）；“奖金归属未定”仅 L5（IT之家转载） | `https://www.claymath.org/news/millennium-prize-problems-update/`；规则页 `https://www.claymath.org/millennium-problems/rules/`；播客条目 `https://www.claymath.org/news/podcast-interview-what-next-for-the-millennium-prizes/`；Numberphile 视频页 `https://www.numberphile.com/videos/what-next-for-the-millennium-prizes`；中文稿 `https://news.qq.com/rain/a/20261206A06FU500`（IT之家原文转载，原始英文来源未标） | CMI：“The announcement by Levent Alpöge on 20 November 2026 that a proof of the Riemann Hypothesis had been found and formally verified is a moment of enormous historic significance. The journey from this announcement to the required state of rigorous human understanding will undoubtedly be arduous.”；“The unhurried nature of the evaluation process remains valuable.”。规则页：“Before CMI will consider a proposed solution, all three of the following conditions must be satisfied: (i) the proposed solution must be published in a Qualifying Outlet (see §6), and (ii) at least two years must have passed since publication, and (iii) the proposed solution must have received general acceptance in the global mathematics community”。IT之家：“克雷数学研究所所长马丁·布里德森（Martin Bridson）表示，研究所还在讨论成果荣誉究竟该归属于谁。他在……Numberphile 上说：‘我们目前还没有得出定论。’” | 无 | CMI 更新页日期 04 December 2026（元数据 `2026-12-04T09:23:01Z`）；播客条目日期 02 December 2026；Numberphile 视频列表标 Nov 30, 2026；**CMI 原文没有“奖金归属未定”**，该说法仅见 IT之家转述，Bridson 原话在 Numberphile 视频中，视频页文字与 CMI 页均无该句，视频未转写，故未能逐字核（未找到一手转写）；规则页采用 2018-09-26 董事会通过的版本；“Riemann 证明”在 CMI 原文中是 “announcement”，未写成“已被接受” | 部分支持 |
| C8 巴西法院判 Google 赔偿 AI 假医生频道 | L4（Folha 葡文原文、Folha 英文版、EFE 西语稿）；判决书未取得 | Folha 葡文 `https://www1.folha.uol.com.br/equilibrioesaude/2026/12/justica-condena-google-a-pagar-r-2-mi-por-manter-no-youtube-canais-de-falsos-medicos-criados-por-ia.shtml`；Folha 英文 `https://www1.folha.uol.com.br/internacional/en/scienceandhealth/2026/12/sao-paulo-court-orders-google-to-pay-for-keeping-ai-generated-fake-doctor-channels-on-youtube.shtml`；EFE `https://www.lavozdegalicia.es/noticia/sociedad/2026/12/03/condenan-google-brasil-publicar-videos-falsos-medicos-ia-dirigidos-mayores/00031796323505616159924.htm` | Folha 葡文：“o Google terá que manter fora do ar os vídeos e canais ligados a 108 endereços do YouTube listados pelo governo federal. Isso inclui as 14 URLs que a empresa havia decidido manter no ar, sem monetização e com rótulo de ‘conteúdo gerado por IA’.”；“O relatório do governo listou 118 endereços ligados a esses perfis, dos quais 94 foram retirados e 10 estavam em outras plataformas. Os 14 restantes continuaram no ar …”；“Na decisão desta terça …”；“No processo, a empresa argumenta que suspender canais inteiros e monitorar conteúdos seria censura prévia.”；“Procurado nesta quarta-feira (2), o Google não respondeu …”。Folha 英文：“A São Paulo court ordered Google to pay R$2 million ($356,000) in collective moral damages …”；“Google had not responded by the time of publication.”；“In the proceedings, the company argues that suspending entire channels and monitoring content would constitute prior censorship.”。EFE：“condenó a la tecnológica Google a pagar 2 millones de reales (330.000 euros) de indemnización y a retirar 14 canales de Youtube”；“la jueza ordenó la retirada definitiva de los vídeos, el cierre inmediato de los 14 canales que seguían activos”；“para la que cabe recurso”。 | 无 | **判决与公开时间不一致**：葡文 Folha 标题页 “02/12/2026”，正文 “2.dez.2026 às 19h43”，并称判决在 “esta terça”（周二 = 12-01）；英文 Folha 标 “Dec.3.2026 9:54AM”；EFE 称 “divulgada este jueves”（周四 = 12-03）；三者均未标时区，不换算。**108 = 94（已删）+ 14（仍在线）**，由葡文原文直接给出（政府报告 118 个地址，其中 10 个在其他平台，故 YouTube 为 108）；“永久”一词在原文中不存在；原告称将上诉（Folha 英文 “will appeal”）；“censura prévia” = 谷歌立场；赔偿额换算不同（R$2 million = $356,000 = 330,000 欧元，两家换算） | 已找到 |
| C9（备选）公安部网安局通报 AI 大模型监督检查 | L1（公安部网安局通报，经新浪财经转载） | `https://finance.sina.com.cn/wm/2026-12-06/doc-inkcemsp7635614.shtml`（页内 “转自：公安部网安局”；页头 “2026年12月06日 12:00 公安部网站”）；Bloomberg 英文稿未取得 | “超六成企业在训练数据来源、标注、使用等环节存在问题”；“发现200余款人工智能服务未落实网络安全等级保护制度，无等保测评、定级、备案证明”；“备案是准入程序，不是安全证明。” | 无 | 时刻：页头显示 12:00（源标 “公安部网站”）；新浪文章元数据 `2026-12-06T12:12:23+08:00`，属新浪转载时刻；**原公安部网站发布时刻未取得**。正文未披露受检企业总数，“超六成”无分母；原文是“超六成企业”，无“受检”二字 | 已找到 |

## 二、C1 细节（两个 FLEURS 口径并列，不取舍）

- 新闻页（Dec 3, 2026）：“ranks first on FLEURS across 64 languages … with an average word error rate of 4.5%”；脚注 1：“Serbian is excluded from the FLEURS average because models output different scripts”。
- 模型页：“Avg WER on FLEURS (Top 25 Languages) 3.0%”（MAI Transcribe 2.5）；同页 MAI Transcribe 2 为 3.4%，口径相同。
- 模型页 “WER on Artificial Analysis (#2) 1.95%”；同页 “MAI Transcribe 2 Streaming” 行写 “WER on Artificial Analysis (#1) 2.5%”。同一厂商页上 #1 与 #2 的口径未说明；AA 榜单本身未核。
- 速度：新闻页脚注 2：“Speed comparisons are based on Artificial Analysis speed factors. Throughput and latency figures are based on internal measurements.”；模型页标 “Latency (model inference)”。
- 元数据：新闻页 `datePublished 2026-12-03T17:02:08Z` = 北京 12-04 01:02；模型页 `datePublished 2026-09-03T14:00:00Z`（页面原始创建日期，dateModified 12-03）。
- HN 50780836：322 分，嵌套评论 108 条，提交 12-06 12:03（北京）。

## 三、热度

HN 主帖（`barking heat docs/2612/1205 c --item …`，2026-12-06 23:44:35 北京）：

| 条目 | HN id | 分数 | 嵌套评论数（barking 统计） | HN 提交时刻（北京） |
|---|---|---|---|---|
| C1 MAI | 50780836（MAI Transcribe 2.5: The new frontier of speech recognition） | 322 | 108 | 12-06 12:03 |
| C2 Hatchery | 50779419（The bitter lesson for agent memory） | 429 | 139 | 12-06 08:06 |
| C3 FreeHand | 50770612（FreeHand） | 414 | 196 | 12-05 13:29 |
| C4 drone | 50778976（I gave Claude a $100 drone and some instructions） | 274 | 94 | 12-06 07:13 |
| C5 Pipedream | 50770684（Pipedream Cybersecurity Incident；URL 指向 Perplexity 状态页） | 38 | 6 | 12-05 13:43 |
| C8 巴西 | 50777949（Brazil Sends Google the Bill for YouTube's Fake AI Doctors；URL 为 latinamericanpost.com 转述） | 192（23:50 搜索时为 193 分、78 评） | 77 | 12-06 05:20 |

HN 搜索（`barking heat … c2/c3/c4 --hn …`，检索窗口自 2026-11-29）：

| 条目 | 查询 | 结果 |
|---|---|---|
| C6 METR | “METR perplexity trend break ECI”、“perplexity trend break”、“log-perplexity” | 0 条命中 |
| C7 CMI | “Millennium” | 命中 50769114：Millennium Prize Problems Update（claymath 页），**38 分，15 评，12-05 09:15 北京**；另 50763706（同一 URL，6 分，0 评，12-05 01:13） |
| C9 公安部 | “Chinese public security AI model supervision inspection” | 0 条命中 |

Reddit 未采样。HN 分数为抓取瞬时值；C2、C3、C4 的 HN 分数与扫描值相差 1–2 分属正常漂移。

## 四、扫描说法勘误（C 组）

1. **C1 FLEURS 3.0% 不是全语言口径。** 扫描称“FLEURS 3.0%”，3.0% 是模型页 “Top 25 Languages”；发布页的 64 语言口径为 4.5%。两者都要写，正文不能只取 3.0%。
2. **C1 “1 小时约 6 秒”是厂商内部测量**，模型页标 “model inference”；扫描的“推理延迟”说法基本对，但应补上“厂商内部测量”。
3. **C1 “0.10 美元/小时”的“年底前促销”限定只在模型页**（“Promo price until end of year”），新闻页写的是“all at $0.10 per hour of audio”。扫描的说法正确，正文应注明来自模型页。
4. **C2 Graphon 与 Supermemory 的数字为自报**（表注）；Mem0 数字取自 DolphinBench 榜单。扫描已注“自报”，无误。
5. **C3 “11 种配置”的构成未核。** 扫描称“5 个领域、3 个模型家族的 11 种配置均超原厂框架”，摘要的确这样写；但同段又说“with lower-tier models the first-party harnesses win again”。页面文字里没有 11 个配置的枚举（表格未进入文本），正文不要把它写成“所有模型都赢”，也不要断言 11 个是哪些模型。低档模型的反例只来自 Terminal-Bench 4 一个图。
6. **C4 扫描未提：没有成功率，也没有重复次数**；“9 秒”是单步耗时（含无人机执行），不是完成任务的时间；模型只写 “Claude”，没有版本。
7. **C6 Anthropic 与 OpenAI 的 β 不可直接比较。** 扫描列出 “OpenAI β=202，Anthropic β=685” 并不加说明。正文须说明：OpenAI 用 OpenAI 的 log-perplexity，Anthropic 用 Anthropic 公布的预训练损失（脚注 4）；Anthropic 的 γ 置信区间很宽。归一化常数 3,000 与 10,000 仅影响 α，不影响 β。
8. **C7 “奖金归属未定”不在 CMI 原文。** CMI 原文只写 “arduous” 与 “unhurried nature of the evaluation process remains valuable”。“未定”的来源是 IT之家（L5 转载）对 Bridson 播客话的转述；视频未转写，未能逐字核。
9. **C7 “Anthropic 数学家”**：IT之家写 Levent Alpöge 为 Anthropic 员工；CMI 页只写姓名，未写雇主。雇主信息未经一手核实。
10. **C8 “永久关停 14 个频道”需改写。** 原文无“永久”。葡文 Folha 原句：政府报告 118 个地址，94 已删，10 在其他平台，14 仍在线；判决要求 YouTube 的 108 个地址相关视频和频道保持下线，其中包括这 14 个。EFE 用 “retirada definitiva de los vídeos”（视频最终撤下）与 “cierre inmediato de los 14 canales que seguían activos”（立即关闭仍在线的 14 个频道）。
11. **C8 判决时间需拆开**：葡文 Folha 称判决为 “nesta terça”（12-01），报道 12-02；EFE 称 “este jueves” 公开（12-03）。扫描没有给判决日期，正文如写日期须选一个并注明口径。
12. **C8 赔偿额换算不一致**：Folha 英文 “R$2 million ($356,000)”，EFE “2 millones de reales (330.000 euros)”。正文以“200 万雷亚尔”为准，不写美元或欧元。
13. **C9 “超六成受检企业”** 原文是“超六成企业”，无“受检”字样，且未披露受检企业总数。
14. **C5 无误，补充**：Pipedream 称 “exfiltrate some static API keys”（Dec 3）与 “API keys belonging to end users of a subset of our customers were compromised”；Perplexity 另称 “no current indication that user OAuth tokens were affected”，正文可写。

## 五、各条发布时刻汇总

| 条目 | 官方页面给出的时刻 | 北京时间换算 |
|---|---|---|
| C1 MAI 新闻页 | 元数据 `datePublished 2026-12-03T17:02:08Z`（正文 “Dec 3, 2026”） | 12-04 01:02 |
| C1 MAI 模型页 | 页面原始创建 `2026-09-03T14:00Z`；修改 12-03 | 09-03 22:00（非本次发布） |
| C2 Hatchery | 2 Dec 2026（只有日期，官方未给时刻） | 官方未给时刻 |
| C3 FreeHand | 页面 “December 2026”（无日）；arXiv `Tue, 1 Dec 2026 18:59:11 UTC` | arXiv 12-02 02:59 |
| C4 博客 | 05 Dec 2026（官方未给时刻） | 官方未给时刻 |
| C5 Pipedream | 停服 `Dec 04, 2026 - 17:27 UTC`；更新 `Dec 04, 2026 - 21:37 UTC`、`Dec 05, 2026 - 20:22 UTC` | 12-05 01:27；12-05 05:37；12-06 04:22 |
| C5 Perplexity | ISO `published_at 2026-12-04T18:40:00Z`（页面显示 “Fri, Dec 4, 2026, 01:40 PM”，美东）；最近一次 ISO `end_at 2026-12-05T02:03:50Z`（显示 “09:03 PM”） | 12-05 02:40；12-05 10:03 |
| C6 METR | 2026-12-05（元数据 `00:00-08:00`，视为占位） | 官方未给时刻 |
| C7 CMI 更新 | `Date: 04 December 2026`；元数据 `2026-12-04T09:23:01Z` | 12-04 17:23 |
| C7 CMI 播客条目 | `Date: 02 December 2026` | 官方未给时刻 |
| C7 Numberphile 视频 | 列表标 Nov 30, 2026 | 官方未给时刻 |
| C7 IT之家（腾讯转载） | 2026-12-06 09:40 | 12-06 09:40 |
| C8 Folha 葡文 | 正文 “2.dez.2026 às 19h43”，更新 20h42（未标时区，按 Folha 惯例视为巴西时间） | 时区按推断未换算 |
| C8 Folha 英文 | `2026-12-03 09:54:00`（未标时区） | 未换算 |
| C8 EFE / La Voz | 元数据 `2026-12-03T18:49Z` | 12-04 02:49 |
| C9 公安部通报（新浪转载） | 页头 “2026年12月06日 12:00”，元数据 `2026-12-06T12:12:23+08:00` | 12-06 12:00 / 12:12（均为新浪页面时刻）；原公安部网站发布时刻未取得 |

## 六、交付前自查

- 本组新增文件均为 `docs/2612/1205/sources/` 下的 `c-` / `c2-` / `c3-` / `c4-` 前缀；没有截图，`images/` 下无 c 组文件。
- 文本存档中无抓取者的 X 账号或头像；`c-c-drone.txt` 含博文作者的公开邮箱（已在 `capture-log-c.md` 第四节列出，待主执行方决定是否替换）。
- 无 C 组文件超过 1 MB。
- 未使用 firecrawl、未使用 rm、未登录、未绕过付费墙（Folha 页面有订阅登录链接，只是链接，未访问）。
