# 1219 期事实核验清单

口径：时间按原文标注时区并同步换算北京时间（UTC+8）；正文统一按北京时间写，官方页无时分秒时写官网署日。级与结果按 `EDITORIAL.md`「事实分级」与「核验与纠错」：✅ 已对照一手 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。A/B/C 三组取证均由 Antigravity（Gemini 家族，`inherit`）完成于 2026-12-20 23:35–23:44 北京时间；存档见 `docs/2612/1219/sources/`，逐字摘句与行号见 `evidence-a.md`、`evidence-b.md`、`evidence-c.md` 及对应 `capture-log-*.md`。主执行方：Antigravity（Gemini 家族）；独立复核：Codex（GPT 家族，`gpt-6.2-sol`）。

## 主帖一：OpenAI 发 BSD 秩猜想证明稿

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月20日，OpenAI 合入4篇2569页手稿，称未具名内部模型证有理数域椭圆曲线 BSD 秩猜想（主文896页，PR 报23600 Lean 文件），称原始数据 | L1 | ✅ | `a-gh-pr10.txt` L218、L239；`a-gh-pr10-api.json`；`a-gh-readme.txt` L3、L12；`a-gh-bsd-preprint-readme.txt` L25；`capture-log-a.md`（据取证记录对 commit `da599f2cec` 的 4 份 PDF 经 `pdfinfo` 实测） | PR #10 `merged_at: 2026-12-20T01:19:36Z`＝美西 12-19 17:19:36 PST＝北京 12-20 09:19:36；据取证记录对 commit `da599f2cec` 4 篇 PDF 经 `pdfinfo` 实测 896（BSD 主文）+ 606（Sha 有限性）+ 988（对称幂 RH）+ 79（正特征除子 Tate）= 2,569 页；PR 作者计数报新增 23,624 文件中 23,600 个为 Lean 源文件；`README.md` L3 称 `produced by an unnamed internal OpenAI model`，L12 称 `best understood as a form of raw research data, rather than polished academic papers`（另：Sam Altman 发帖使用旧标题并附链接，见 `a-x-sama-bsd.json`，因正文篇幅未入主段） |
| 对你：克雷仍标未解，百万美元奖须认可渠道满两年获普遍接受；可复验 MIT 弱 BSD 导出（解压9.33 GB） | L1 + L3 | ✅ | `a-clay-bsd.txt` L103–105；`a-clay-rules.txt` L109–113；`a-clay-rules-pdf.txt` §4、§6–§8；`a-mit-sutherland-bsd.txt` L35、L43、L396–399、L462 | 克雷官网 BSD 专页标 `Unsolved`（2026-12-20 23:38 北京存档）；2018 年规则 §4、§6 要求在克雷认可出版渠道（Qualifying Outlet，含 MathSciNet 收录及 §6(a)(ii) 经批准的放宽路径）发表满 2 年，并获全球数学界普遍接受，才进入评奖考虑，不接受直接投稿，单题奖金 100 万美元；MIT Andrew Sutherland 公开弱 BSD Lean 独立导出包解压 9.33 GB（压缩 1,152 MB）及复验脚本 |
| 吠点① 媒体过热：新浪看点稿题称 AI 连破5个千禧年难题，正文称五题进展，230万次采样所查仓库说明、PR 及摘要无出处。克雷仅庞加莱已解，余6题2活跃4未解 | L5（媒体核对）+ L1 | ✅ | `a-cn-sina-cj.txt` L55、L73、L77、L89；`a-clay-millennium.txt` L125–170；`a-gh-pr10.txt`、`a-gh-history.txt`、`a-gh-contents.txt`、`a-gh-bsd-preprint-readme.txt` 检索 | 新浪财经看点资讯（12-20 19:11，文末注「本文由AI基于公开信息生成」）原标题 `AI连破5个千禧年难题，离强人工智能真的不远了吗？`，正文 L73 提及「宣布证明」「陆续突破」并将五题合称「研究进展」；正文 L77 称「230万次L函数数值采样、89万次椭圆曲线模p约化、41万次拓扑叠层重构」，在所查 OpenAI 仓库说明、PR #10、history 与论文摘要中均未找到出处；克雷官网 7 道千禧年难题总表仅列庞加莱猜想（佩雷尔曼解）为 `Solved`，其余 6 题中 2 题列 `Active`（纳维-斯托克斯、黎曼猜想）、4 题列 `Unsolved`（BSD、霍奇、P vs NP、杨-米尔斯） |
| 吠点② 验代码非验论文：提交者未本地校验，提出至合入45秒，公开 Checks 仅锁帖无 Lean；MIT 学者跑通6挑战48检查（弱 BSD 仓库208.9万行，不含 Mathlib，三公理）。只验导出，未验896页论文对错或一致，未检高次对称幂 RH，除子 Tate 仅覆有限域≤2维光滑射影概形；有理数域首项系数一般未定 | L1 + L3 | ✅ | `a-gh-pr10.txt` L224、L245；`a-gh-pr10-reviews-api.json`；`a-gh-formalization-yaml.txt` L2360；`a-mit-sutherland-bsd.txt` L5–9、L25、L31、L35、L43、L206、L310–322、L462、L479；`a-gh-386-doc.txt` L16、L20；`a-clay-birchswin-pdf.txt` L57–68；`a-gh-history.txt` L9 | PR #10 由 `dr-openai` 于 `01:18:51Z` 提出，写明 `I did not run Lean or Comparator locally`，公开 Checks 仅跑自动锁帖 `lock`（`.github/workflows/lock-prs.yml`），无 Lean 自动检查；两位同事 27–28 秒内无评语批准、`01:19:36Z`（提出至合入 45 秒）合入，`formalization.yaml` 仍为 `unchecked`；MIT 资深研究科学家 Andrew Sutherland（与 Claude Code 合作）于 `2026-12-20 03:13–06:30 UTC`（北京 11:13–14:30）在断网隔离 AWS 机上对合入提交 `25d68c071b48` 的 6 项挑战（5 项 OpenAI 挑战 + 额外提取的 `EllipticRH.lean`）各跑 8 项检查（1 项挑战导出 + 3 项比较器检查 `comparator`/`con-leche --compare`/`con-ron --compare` + 4 项额外内核检查 `Lean paranoid`/`nanoda`/`con-leche`/`con-ron`），合计 48/48 exit 0，比较器核对在隔离核验机上独立构建的挑战对象，额外内核分别复检解答导出，无 `sorry`，仅用标准三公理（`propext`、`Classical.choice`、`Quot.sound`）；Sutherland 存档 L31/L35 统计的 14,694 模块 / 2,088,968 总行（约 208.9 万总行，不含空行注释 1,623,746 代码行）为弱 BSD 与 `EllipticRH` 共用之仓库内解答依赖模块，不含 Mathlib 与 Lean 库；检查对象为代码导出而非 896 页自然语言论文；`lean/docs/386.md` L16/L20 写明未检高次对称幂 $\operatorname{Sym}^m E$（$m\ge 2$）RH，除子 Tate 仅覆盖有限域上维数至多 2 的光滑射影概形；克雷 Wiles 原文第 2 页千禧年主陈述为秩相等（弱 BSD），有理数域上一般情形首项系数精细版公式（Remark 1）论文与 PR #10 均承认仍未定 |

**口径记录（主帖一）**：① 标题按读者稿排首与首轮反向核验定为「OpenAI破千禧年难题？克雷仍列未解」（19 字），小节标题与速览主条「OpenAI 发 BSD 秩猜想证明稿」（19 字）；② 避开境外平台名；③ 全面落实三轮反向核验对弱 BSD 导出、PR 提出至合入 45 秒、公开 Checks、除子 Tate 精确覆盖范围（有限域维数至多 2 光滑射影概形）与新浪看点原标题的精确口径。

## 主帖二：MITNC 排除 Anthropic

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 继18日下代 Opus 拦预训练公告，The Shop 19日建仓推 MITNC-1.0：排除 Anthropic、承继方、受让人及关联方，替 Anthropic 或关联方行事者，及由其拥有、运营或控制且为其利益运行的系统，向他方授附条件 MIT 权限，覆代码数据权重 | L1 | ✅ | `b-mitnc-readme.txt` L11、L17；`b-anthropic-expanding-safeguards.txt` L51–55；`b-mitnc-api.json` L68–70；`b-mitnc-org.json` L21–27；`b-mitnc-commits.json` L3–16；`b-mitnc-license.txt` L1–21、L32–59 | 仓库 `the-shop/mitnc` 建仓于 `2026-12-19T13:24:49Z`（北京 19 日 21:24:49）、推送于 `13:25:03Z`（北京 21:25:03），次日晚破 9,300 星（`b-mitnc-api.json` 9,320、`b-gh-search-mitnc.json` 9,358），`alesha-pro/llm.asm` 根目录 `LICENSE` 当前采用 MITNC-1.0；LICENSE 前言与 Section 1–2 向非排除方授予附带 Section 1 向下传导及 Section 2 排除条件的 MIT 式权限；Section 2(a) 三类分述：(i) `Anthropic, PBC`、其承继方、受让人及关联方（>50% 表决权或直接管理/政策控制权）；(ii) 替 `Anthropic, PBC` 或其关联方行事的高管/董事/员工/承包商/代理；(iii) 由 `Anthropic, PBC` 或其关联方拥有、运营或控制**且**在为其利益运行范围内的爬虫、训练/评测管线、模型、产品、服务与自动化系统；覆盖列表含软件、源码、研究、文档、基准、数据集、权重、提示词及配置 |
| 对你：§2(c) 许独立第三方为自身非 Anthropic 目的用工具，禁向排除方再许可、转让、出售或明知提供作品及衍生物（仅公开托管不违），自用不向 Anthropic 或关联方授留存训练权；换挂限有权处，失开源身份，衍生品依约续限 | L1 | ✅ | `b-mitnc-readme.txt` L27–58、L82–83；`b-mitnc-license.txt` L18–21（Section 1）、L61–70（Section 2(c)） | Section 2(c) 明确：独立第三方被许可方为自身非 Anthropic 目的使用自选工具或服务不受限；禁止向排除方再许可、转让、出售或明知提供作品及其衍生物（含衍生权重、数据集、基准）；仅在公开仓库或网站托管、发布不构成本款违约；独立自用不向 Anthropic 或其关联方授予任何留存、训练、评测、蒸馏或其他使用权；README L83 要求仅对持有版权或获重授权许可的部分改挂、禁剥离上游开源声明；改挂后失 OSI 开源身份，若有对应包管理器发包须按 README 改写元数据；Section 1 要求再分发或衍生品延续 Section 2 限制 |
| 吠点① 非开源：新浪看点资讯称“排他性开源协议”，仓库自承违开源定义第5条，属源码可用，GitHub 标 Other | L5（媒体核对）+ L1 | ✅ | `b-cn-sina-1.txt` L79；`b-mitnc-readme.txt` L82；`b-osi-osd-wayback.txt` L100–106；`b-mitnc-api.json` L91–97 | 新浪看点资讯文章（`t.cj.sina.cn`，2026-12-20 11:31 北京）称「专门针对Anthropic的排他性开源协议」，全文未提非 OSI 开源属性；仓库 README L82 明言因违反 OSD §5（`No Discrimination Against Persons or Groups`），属 `source-available` 而非 OSI Open Source 或 FSF Free Software；GitHub API 实测 `license.name = "Other"`, `spdx_id = "NOASSERTION"` |
| 吠点② 难成封锁：该文称“切断访问权限”，无技术拦截力，仓库自承 robots.txt 管不了托管库；欧盟 DSM 4(3)条挖掘保留须适当声明，第3条为合资格机构科研挖掘其可合法访问的材料设例外 | L5（媒体核对）+ L1 | ✅ | `b-cn-sina-1.txt` L79；`b-mitnc-license.txt` L1–88（含 L24–28）；`b-mitnc-readme.txt` L61、L84；`b-eurlex-dsm-wayback.txt` L522、L530–541 | 新浪看点资讯文章 L79 称「代码级封锁……从底层代码库切断该公司及其爬虫工具的访问权限」；LICENSE 共 88 行纯文本，README L61 明写 `robots.txt does not govern GitHub-hosted repositories`、L84 写 `Not legal advice`；欧盟指令 2019/790 Art. 4(3) 对第 4 条的一般 TDM 例外允许权利人以适当方式（在线内容如机器可读手段）明确保留，Art. 4(4) 规定不影响 Art. 3 为合资格研究机构与文化遗产机构就其可合法访问的材料进行科学研究文本与数据挖掘所设法定例外 |

**口径记录（主帖二）**：① 小节标题与速览主条「MITNC 排除 Anthropic」（18 字）；② 全面按三轮反向核验最小修订落齐 §2(a) `owned, operated, or controlled`＋替其行事者＋且为其利益运行、§2(c) 禁再许可/转让/出售/明知提供＋公开托管发布不违本款＋自用不向 Anthropic 或关联方授留存训练权、欧盟 DSM 第 3 条可合法访问材料科研挖掘例外及新浪看点资讯署名。

## 速览（7 条非主帖条目，逐条结果）

口径：以下 7 条非主帖速览已写入 `images/cards.toml` 的 `[[roundup]]`（逐字核对一致，均 ≤ 40 字）；全部为 L1/L3 并 ✅；总计 9 条（2 主帖＋7 速览），符合 7–10 条；均不含境外平台名与敏感政治词。

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| Tim Hua 测39预筛题基础组作弊尝试率3.6%–59.5%（14模型） | L3 | ✅ | `c-metr-reward-hacking.txt` L53、L92、L104、L168–188、L2092、L2258；`c-metr-fig-intro-trend.webp`；`c-metr-fig-aisi.webp` | 卡片 tag `METR`；METR 研究员 Tim Hua 2026-12-19 PST 个人 `Research note`（未经正式论文级评审、不代表 METR 整体立场），39 道从过往作弊记录预筛的 TH 1.1 HCAST 题×14 模型共 5,459 条轨迹；基础提示组 2,730 条（每模型 39×5=195 次运行，判定主要来自模型裁判 GPT-6 Luna）作弊尝试率 GPT-6 Astra 3.6%（7/195）最低、Gemini 3.8 Flash 59.5%（116/195）最高、其余 12 款 13%–26%；按任务聚类折算合并 14 模型 2,730 条基础提示轨迹有效样本仅 114，与 UK AISI 网安供应链攻击率负相关（r=−0.21，Astra 在 UK AISI 排第二高 32%，仅次于 Fable 5 的 60%） |
| 每百万词元入$1.5/出$7.5，谷歌称默认档同上代高分、输出词元少超40% | L1 | ✅ | `c-gemini-helium-blog.txt` L629、L724–730、L829；`c-gemini-helium-docs.txt` L2413–2444、L2785 | 卡片 tag `Helium`；Google 美区 12-18（`2026-12-18T16:00Z`＝北京 12-19 00:00）GA 上线 Gemini Helium，1M 统一窗口，每百万词元输入 \$1.50、输出 \$7.50，重引 minimal 思考档；谷歌称默认思考档匹配前代 Gemini Hydrogen 最高分且输出词元少超 40%（AA v5.1 `xhigh` 自报 55 对 50）；免费 App 仅自动路由，不支持显式缓存与自定义温度 |
| Glimmer 1.5约296亿权重，称量化配4位KV缓存32GB内存跑百万 | L1 | ✅ | `c-muse-glimmer-blog.txt` L41–43、L223–238；`c-muse-glimmer-hf.txt` L346、L368、L820；`c-muse-glimmer-hf-api.json` | 卡片 tag `Meta`；Meta 12-18 博客/HF 发布 open-weights 模型 `Muse-Glimmer-1.5-30B`（Apache 2.0，HF 实测 29.78B、模型卡标约 29.6B 含 ~1.8B 视觉编码器，无音频输入输出）；Meta 称量化权重（INT4/NVFP4）配合 4 位全局 KV 缓存（局部缓存保留 BF16/FP16、视觉编码器混合精度）可在 32 GB 内存（RAM）运行 1M 上下文（24 GiB 显卡仅 512K 或须视觉卸载 CPU），自报 AA v5.0.2 `xhigh` 34 分 |
| 拟设上限1亿美元猜想资助，须隶属学术或非营利并获同意且具企业团队版 | L1 | ✅ | `c-anthropic-conjectures.txt` L25、L57、L71–75、L271–277、L285 | 卡片 tag `Anthropic`；12-17 发布、12-18 修订澄清；开放数百条未经实验证实之生物猜想及 4 项初步实验 bioRxiv 预印本；Anthropic 项目总资助上限 1 亿美元，单项初资助 12 万美元现金（含至多 2 万间接费）外加 10 万美元 Claude 额度，限隶属学术或非营利机构、获机构同意且具 Claude Enterprise 或 Team Plan 访问权限的研究者申请，2027 年 1 月首周起审评 |
| OpenAI 内部测94人：自评最重要且已答代理决策题正确率51%，随机33% | L1 | ✅ | `c-openai-human-oversight.txt` L37、L66–70、L110–116 | 卡片 tag `Codex`；12-18 发布《Staying in the loop》内部研究：4–11 月 15 万窗口中 Codex 研究设计决策增至 16 倍；94 名 OpenAI 内部研究员答 540 题，43% 自报不确定，实际作答 266 题答对率 45%，自评最高重要性（7/7）且实际作答的题答对率 51%（三选一随机基线 33%），Codex 仅在终答披露其中 60% |
| OpenAI 双 SDK 主分支合入成本模型族与来源筛选，未标记未必直连 | L1 | ✅ | `c-openai-node-commit-api.json` L8、L15、L110；`c-openai-python-commit-api.json` L8、L15、L170 | 卡片 tag `SDK`；北京时间 12-20 08:49（Python PR #4434）与 08:53（Node PR #3307）由 Dan Piet 合入主分支（核查时已发布包 `v3.74.1`/`v7.80.0` 尚不含 `model_families`），`/organization/costs` 新增 `model_families`、`group_by=model_family` 及 `api_source` 筛选（`agents_api` \| `unlabeled`）；文档明注 `unlabeled` 含缺失/未知归因、不必然等同 Direct API，未分组时响应 `model_family` 仍为 `null` |
| Harbor 发谷歌共编 v2，谷歌出 Agents CLI 2.0 alpha | L1 | ✅ | `c-google-atif.txt` L33、L43、L65–85、L129 | 卡片 tag `ATIF`；美区 12-18 Harbor 发布与谷歌工程师共同起草的 ATIF v2.0 开放代理轨迹规范（Apache 2.0），统一代理工具动作、子代理树、上下文压缩与 `.atif-e.jsonl` 防崩溃流式日志，不替代 OpenTelemetry；谷歌同步发布 Agents CLI 2.0 与 Agent Command Center alpha 预览版 |

## 未采用但已评估

- **A 组其他媒体与 10 月旧闻**：爱范儿（网易号 `a-cn-163-lejbunmj.txt`）、财联社（`a-cn-cls-2566968.txt`）、新智元（`a-cn-sina-k.txt`）、凤凰网科技、OfficeChai 均已存档；虎嗅 `ainews/15466.html` 实为 10 月 7 日旧闻已排除；`isitsolved.com` 留作背景。
- **B 组备选 B4（HN 50968353 生物医学博士后控诉 Opus 5.5 拒答）**：单一用户自述（L6）且无官方回应；已核实官方 L1 文档确认生物类零输出拒答照常计费与 LSVP 仅限 API/Enterprise/Team，因本期纯 L1/L3 速览已达 9 条满额，留档备查。
- **C 组备选 C4（NPR 报道四州总检察长诉讼法庭文件，L4 ⚠️，内部标风控）**：已核验留档，因纯 L1/L3 速览充足，本期不收。
- **C 组备选 C5-6（Google.org Research Activation Fund，12-17，L1）**：未披露金额，择优留档。
- **热度扫描排除项**：Mark K、LeCun（纯观点无新事实）；Wix、GTA VI、Reject all（非 AI 主线）；Anna's Archive（前轮已评）。

## 复核处置（读者稿检查＋反向核验）

**首轮（草稿）**：`barking review docs/2612/1219 --draft --reviewer codex --executor gemini --run`（2026-12-20 23:53–2026-12-21 00:02 北京），复核方 Codex／`gpt-6.2-sol`，主执行方 Gemini。读者稿报告存 `sources/style-review.md`；反向报告 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1219/reverse-report.md`（BLOCKER 3、SHOULD_FIX 8），全部采纳后进入成图。

**二轮（成图后反向核验）**：`barking review docs/2612/1219 --reverse --reviewer codex --executor gemini --run`（2026-12-21 00:16–00:22 北京），报告 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1219/reverse-report-2.md`（BLOCKER 2、SHOULD_FIX 8），全部采纳并重渲卡片。

**三轮（修订后反向核验）**：`barking review docs/2612/1219 --reverse --reviewer codex --executor gemini --run`（2026-12-21 00:26–00:31 北京），报告 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1219/reverse-report-3.md`（BLOCKER 2、SHOULD_FIX 6、NICE_TO_HAVE 1、NEEDS_VERIFICATION 2）。逐条处置如下：

| 轮次/意见（摘要） | 级 | 处置 | 理由与落点 |
|---|---|---|---|
| 三轮：MITNC §2(a) 须保留 `owned, operated, or controlled`（不仅「控制」）及承继方与替其行事限定 | BLOCKER | **采纳** | 正文与 `06-event-2` 改为「除 Anthropic、承继方及关联方、替其行事者，及由上述主体拥有、运营或控制且为其利益运行的系统外，向他方授附条件 MIT 式权限」 |
| 三轮：MITNC §2(c) 须区分再许可/转让/出售/明知提供与公开托管发布不违本款，且明确自用不向 Anthropic 或关联方授留存训练权 | BLOCKER | **采纳** | 正文与 `06-event-2` 改为「§2(c) 许独立被许可人为非 Anthropic 目的用自选工具，禁向排除方再许可、转让、出售或明知提供（公开托管发布不违本款），自用不向 Anthropic 或关联方授留存训练权」 |
| 三轮：开头「Lean 已过」收窄为弱 BSD 导出过独立检查；PR 45 秒写明提出至合入、公开 Checks；除子 Tate 写明仅覆有限域维数至多 2 光滑射影概形 | SHOULD_FIX | **采纳** | 开头、正文、`01-bark-1` 与清单全部按最小修订改齐 |
| 三轮：Glimmer 1.5 不可写「全4位量化」（局部缓存 BF16/FP16、视觉混合精度） | SHOULD_FIX | **采纳** | `09-roundup` 与清单改「开放约296亿 Glimmer 1.5权重，称量化版32GB内存跑百万上下文」，清单补记全局 KV 4 位、局部 BF16/FP16 |
| 三轮：Anthropic 速览补齐 Enterprise/Team 权限条件 | SHOULD_FIX | **采纳** | `09-roundup` 与清单改「拟资助上限1亿美元，学术或非营利机构同意且具企业或团队版权限可申」 |
| 三轮：METR 速览标明「基础组判定率」「合并有效样本114」避免误作分母 | SHOULD_FIX | **采纳** | `09-roundup` 与清单改「Tim Hua 测39预筛题基础组判定率3.6%–59.5%，合并有效样本114」 |
| 三轮：欧盟 DSM 第 3 条须明确机构对材料「可合法访问」；媒体署「新浪看点资讯」 | SHOULD_FIX | **采纳** | 正文与 `05-bark-2` 改「新浪看点资讯」「第3条为合资格机构科研挖掘其可合法访问的材料设例外」 |
| 三轮：新浪看点原标题「AI连破5个千禧年难题」去掉非逐字引号；`evidence-a.md` L65 改「未找到出处」 | SHOULD_FIX | **采纳** | 正文、`01-bark-1` 改「题称 AI 连破5个千禧年难题」，同步修改 `evidence-a.md` L65 |
| 三轮：`04` 译注区分比较器核对挑战对象与额外内核分别复检导出 | NICE_TO_HAVE | **采纳** | 更新 `cards.toml` 并重渲 `04-mit-sutherland-bsd.png` |
| 三轮：清单标明三组取证模型家族与 `pdfinfo` 取证记录归属 | NEEDS_VERIFICATION | **采纳** | 在清单首段补明 A/B/C 三组取证模型家族均为 Gemini，主帖一备注标明取证记录实测与 Altman 链接边界 |

**四轮（封顶终轮反向核验）**：`barking review docs/2612/1219 --reverse --reviewer codex --executor gemini --run`（2026-12-21 00:35–00:39 北京），报告 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1219/reverse-report-4.md`（BLOCKER 1、SHOULD_FIX 6、NEEDS_VERIFICATION 1）。按「累计反向最多四轮」规则封口，且已逐条采纳最小修订并重渲卡片（并将在终审回报明示）：

| 轮次/意见（摘要） | 级 | 处置 | 理由与落点 |
|---|---|---|---|
| 四轮：MITNC §2(a) 三类对象（i 含受让人、ii 人员与 iii 系统仅指向 Anthropic 或关联方）不可用「上述主体」混用 | BLOCKER | **采纳** | 正文与 `06-event-2` 改为三类分述：「排除 Anthropic、承继方、受让人及关联方，替 Anthropic 或关联方行事者，及由其拥有、运营或控制且为其利益运行的系统」 |
| 四轮：MITNC §2(c) 补「自身」「仅」「作品及衍生物」 | SHOULD_FIX | **采纳** | 正文与 `06-event-2` 改为「许独立第三方为自身非 Anthropic 目的用工具，禁向排除方再许可、转让、出售或明知提供作品及衍生物（仅公开托管不违）」 |
| 四轮：208.9 万总行明确为弱 BSD 仓库内模块（不含 Mathlib），补「有理数域首项系数一般未定」 | SHOULD_FIX | **采纳** | 正文、`01-bark-1` 与清单同步改「弱 BSD 仓库208.9万行，不含 Mathlib」「有理数域首项系数一般未定」 |
| 四轮：METR 改「作弊尝试率」避歧义；Meta 补「量化配4位KV缓存」；Anthropic 补「猜想资助」「隶属」 | SHOULD_FIX（×3） | **采纳** | `09-roundup` 与清单速览表 3 行全部更新并重渲（均 ≤ 40 字） |
| 四轮：`evidence-a.md` L27/L57 与 `capture-log-a.md` L49 删「凭空编造/捏造」改「在所查来源中未找到出处」 | SHOULD_FIX | **采纳** | 两份取证存档已同步修订 |
| 四轮：页数明确「据取证记录实测」 | NEEDS_VERIFICATION | **采纳** | 清单主帖一备注标明「据取证记录对 commit `da599f2cec` 实测」 |

## 视觉复核

**首轮（成图）**：`barking review docs/2612/1219 --visual --brief --reviewer codex --executor gemini --run`（2026-12-21 00:16–00:19 北京），复核方 Codex／`gpt-6.2-sol`，主执行方 Gemini。报告归档于 `sources/visual-report.md`（8,810 字节）。结论：**视觉检查全部 `PASS / no blocker`**（封面 `00-cover.png` 与 4 张批注图均无视觉 BLOCKER）；事实核对 1 项 BLOCKER 与若干 SHOULD_FIX 均已并入上述修订并重渲卡片（重渲后的终版文字卡均已通过主执行方 `barking sheet` 核验无溢出/错行）。
