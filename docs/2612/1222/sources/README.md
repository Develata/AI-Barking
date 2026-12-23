# 1222 期选题与取证说明

## 选题拍板（2026-12-24 凌晨，北京时间）

- **期号与刊期**：期号 `1222`，目录 `docs/2612/1222/`，发布正文 `doc_1222_publish.txt`，卡片页脚 `date = "12月23日"`。输入扫描文件 `AI吠点选题扫描-1223-18.md` 指 12 月 23 日 18:00 场次，邮件 `AI吠点-邮件-2026-12-23-1906.md` 扫描窗为 12-21 19:05 至 12-23 19:05；按 1221 期用 `1222-18` 扫描署 `12月22日` 的惯例，本期用 `1223-18` 扫描署 `12月23日`。实际取证、起草、成图与复核于北京时间 2026-12-24 凌晨（00:49 起）进行。
- **主执行方与复核后端**：主执行方为 Claude（Anthropic 家族，Claude Code 会话）。独立复核使用异家族后端 `codex`（GPT 家族，模型 `gpt-6.2-sol`，reasoning effort `medium`）；`barking review --executor claude` 如实标明主执行方家族。
- **输入材料**：
  - `/Users/develata/Documents/AI吠点归档/AI吠点选题扫描-1223-18.md`（12 月 23 日 18:07 选题扫描，7 个候选 + “不建议发”四条）
  - `/Users/develata/Documents/AI吠点归档/AI吠点-邮件-2026-12-23-1906.md`（36 小时滚动调研，5 个候选）
- **查重结论**：`Pluto CVE-2026-70094` 已在 1221 期主帖一发布（`daily-scan.md` L190），排除。`JFrog / skills.sh` 在 1221 期速览收过一条（`daily-scan.md` L93：`JFrog 在349个 GitHub 仓库确认4628个技能带恶意加载器`），本期主帖二为**同报告后续更新与不同层面的跟进**：JFrog 报告 12 月 22 日 17:10 UTC 与 23 日 07:30 UTC 两次更新（GitHub“-kit”仓库继续扩到 488 个/6,247 个、OrbitWalrusWeb8 先干净后加加载器、GitHub 仍有技能可装）、Vercel 安全公告（下架不删本机副本、已获审计的恶意技能常未被标恶意、自查与处置）、三家扫描器 Safe 评级表与标题 8,000+ 与正文约 1 万的差异；1221 期只写了 349/4,628 确认子集这一句，本期吠点①把 349/4,628 作为“下限”的一环重新交代，并新增扫描器与处置角度。其余候选（OpenAI 安全案例 41 次暂停、Cloudflare 责任 AI 删句、Grok 2 人 6,806 PR、Mistral Max 档、Claude API 续写、Waymo 年度回顾、暗物质实验、Cloudflare 事件响应 3,000%）均无历史撞题。
- **拍板方案**（经第 1–3 轮异家族复核与视觉复核后的口径，正文 v5；第 3 轮改动见下文）：
  - **主帖一（A 组，tag `OpenAI`）**：OpenAI 12 月 22 日更新安全案例：9 至 11 月至少 41 次暂停模型输出，33 次源于监控或其他控制失效，8 次为 7 项模型行为调查。对你：可参考 IM2（最高级告警未解决须 30 分钟内自动暂停模型输出，除非授权复核者在时限内确认可安全继续；监控无法确认自身正常也须停输出），仅限内部研究。吠点：① 41 次不都因模型“变坏”（33 次源于监控或其他控制失效）；② 约 1 万个智能体协作触发安全评审，使用该模型的智能体集群实验暂停近 6 周；恢复先限 64 并发，10 月 28 日在更严监控下增至 2,048。
  - **主帖二（B 组，tag `JFrog`）**：JFrog 12 月 21 日发布、23 日更新：在 skills.sh 轮换榜单累计发现约 1 万个疑似涉事技能（3,778 个在 33 个 surge.sh 站，6,247 个在 488 个 GitHub“-kit”仓库）；Vercel 已从该榜单和搜索下架 surge.sh 来源；JFrog 23 日 15:30 更新称，检查时仍有涉事仓库在线。对你：装过的，从安装命令或历史找源 URL，用完整主机名或 GitHub 所有者/仓库比对 JFrog 名单，命中即停用删除；Windows 或挂 Windows 盘（含 WSL）按可能失陷处理（断网，换干净设备改受影响浏览器所存账号密码、撤销会话，轮换该机可访问的 API 密钥与令牌）；其余 macOS/Linux 也删掉，跑过北京时间 21 日约 19:57 起的新版，主机名、用户名等可能已外传。吠点：① 数字是下限：更新稿约 1 万，6,247 个系榜单及审计表口径（349 仓库、4,628 技能读到加载器，另 139 仓库按每仓 12 个算，与 6,247 差 49）；② 页面审计栏不可尽信（6,247 个 GitHub“-kit”技能里 Gen Agent Trust Hub 仅 5 个恶意、6,066 个 Safe；Socket 628 个、Snyk 2,117 个恶意；另确认带毒的 azure-upgrade 当时页面三栏均显示 Safe）。
  - **7 条非主帖速览（顺序与 `images/cards.toml` 及 `fact-check.md` 速览表逐字一致）**：
    1. tag `Cloudflare`：`据存档，Cloudflare责任AI页删“不自训LLM”句，仍称不提供训练GPU`（现页与 Wayback 12-08、12-15 快照比对；12-08 快照 FAQ 已有同类 GPU 句）
    2. tag `Grok`：`Grok称2名工程师带7个智能体项目，一个月为其安卓伴侣应用合并6,806个PR`（grok.com 官方博客；第 3 轮改“为Android”→“为其安卓伴侣应用”）
    3. tag `Mistral`：`Mistral定价页：Max档税前$74.99/月，Vibe用量为Pro的5倍`（官方定价页）
    4. tag `Claude API`：`Claude API测试版：部分模型及停止条件下获令牌后可续写，前次输出计入输入`（官方文档）
    5. tag `Waymo`：`Waymo称11/15城至9月同里程较人驾，致伤事故少84%，重伤及以上少95%`（公司自报，事故起数）
    6. tag `暗物质`：`Safdi称Claude助轴子探测器设计估算成本约为文献领先方案一半，全尺寸未建`（Anthropic 研究栏目署名文章，L2；第 3 轮改“装置未建成”→“全尺寸未建”）
    7. tag `Cloudflare`：`REACT团队称12月1日以来事件响应请求增3,000%，未给绝对数与基期`（官方博客，缺分母；卡面读作“Cloudflare REACT团队称……”）
- **首轮异家族复核后的修订**：`barking review --draft --run`（读者稿检查＋反向核验并行）给出反向结论 `BLOCKER｜1222 期暂缓发布`（2 BLOCKER、6 SHOULD_FIX、2 NEEDS_VERIFICATION）。据其改定标题为「OpenAI自报至少41次暂停模型输出」（19 字，不再把 33 次合并写成监控失效）；正文改写两处“对你”与两条吠点②；JFrog 口径改为“轮换榜单累计发现约 1 万个疑似涉事技能”“页面审计栏不可尽信”等；修正 Grok 执行主体、Waymo 单位与基线及五条速览的限定词；成图后首轮重渲。
- **第 2 轮反向核验后的修订（正文 v4）**：结论 `BLOCKER｜1222 期暂缓发布`（2 BLOCKER、8 SHOULD_FIX、1 NICE_TO_HAVE、2 NEEDS_VERIFICATION）。两处 BLOCKER：GitHub 比对补“所有者/仓库”与“从安装命令或历史找源 URL”；macOS/Linux 新版外传分界改为北京时间 21 日约 19:57（原“21日后”写晚）。SHOULD_FIX：处置指引写明受影响浏览器所存账号密码与设备可访问的 API 密钥、令牌；两处 IM2/监控规则写全“未解决、自动、模型输出、授权复核者时限内例外”；15:30 改为第 3 次更新署时而非检查时间，Vercel 下架补“从该榜单和搜索”；吠点①改按榜单及审计表口径并写明原报告 139 仓×12 与 6,247 差 49；批注卡 `08` 题改“JFrog：榜单审计栏当时怎么标”、吠点②写回“当时页面三栏均显示 Safe”；Waymo 补“事故”单位、Mistral 补“税前”、Claude API 补“获令牌后”；批注 `05` 引文前扩含 9 月 8 日句、吠点②改“使用该模型的智能体集群实验”。标题按 `EDITORIAL.md`「冻结后只为 BLOCKER 改标题」与 20 字上限保留原题，研究范围改放小标题、开头、速览主帖文字与事实段。为守 1000 字上限删去首轮加入的审批要求句与“官方承认拖慢研究”。正文定稿 998 字、标题 19 字；`images/cards.toml` 同步后重渲 5 张文字卡（01/02/03/06/07）与 4 张批注卡（04/05/08/09）。逐条见 `fact-check.md`。
- **第 3 轮反向核验与视觉复核后的修订（正文 v5，999 字）**：第 3 轮反向结论 `BLOCKER｜1222 期暂缓交终审`（1 BLOCKER、6 SHOULD_FIX、1 NICE_TO_HAVE、2 NEEDS_VERIFICATION）。BLOCKER：处置漏钱包扩展与设备恢复，正文与事件卡补“钱包扩展按失陷处理：干净设备新助记词建钱包转资产，设备恢复见 JFrog 补救”。SHOULD_FIX：跑过分界改“跨平台变体”；批注 `08` 译注②改“当时均未显示三家中任何一家的审计结果”；吠点①改“JFrog 称约1万是观测下限”、吠点②补“JFrog 查榜时…仅5个标恶意”；事实段（事件卡首段）补回“主线前沿强化学习与后训练”，开头句缩为“OpenAI 称9至11月至少41次暂停模型输出。”，仍按冻结规则不改标题并撤回字数不可行理由；Grok 改“为其安卓伴侣应用”；暗物质改“全尺寸未建”。为守 1000 字上限压缩若干字，并同步事实清单、`titles.md`、`evidence-*.md` 与卡片重渲。

- **选题取舍与排除**：
  - 扫描候选 2（Pluto CVE-2026-70094）因 1221 期已发排除；候选 6（Claude Sonnet 5.6 登 Agent Arena）因 `arena.ai` 返回 403 质询未取得一手榜单，不采；邮件候选蚂蚁 Agent-Venus（自评为主、邮件 hold）未抓取不采。
  - 扫描“不建议发”四条（Ask HN 非 AI 首页、DeepMind VP 访谈、LangChain 报告 404、马斯克转评 METR、Senior SWE-bench 重提）与邮件“暂不推荐”两条（Agent-Venus、Cloudflare 事件响应以增长率作主标题）均按规范处理：Cloudflare 3,000% 只进速览并写明缺绝对数与基期，不作主标题。
  - L4 媒体报道只进主帖并署名（本期正文未使用 L4 报道）；BleepingComputer 引 9,100 个未独立核对，未采入。
  - 提示：扫描输入文件正文提到 `x.com` 等境外平台名，本号自有文字均未出现。

## 取证收卷与缺口记录

三组由主执行方直接用 `barking fetch` / `barking shot` 完成（未派子代理），于北京时间 2026-12-24 01:49–01:56 抓取并截取底图，分别交 `evidence-a.md` / `capture-log-a.md` / `a-digest.md`、`evidence-b.md` / `capture-log-b.md` / `b-digest.md`、`evidence-c.md` / `capture-log-c.md` / `c-digest.md`。全程只采公开材料、不自行登录、不互动、未读取本机浏览器 Cookie，未绕过任何质询、CAPTCHA 或付费墙，未下载/运行任何恶意技能或变异样本：

- **A 组（`a-*` 共 8 个文件）**：`a-fetch-log.jsonl` 1 条 ok（HTTP 200，416,533 B）。无 blocked/failed。另有本地重排稿 `a-openai-reflow.html`（3,349 B，从存档文本逐字抽四段，加页脚“openai.com/index/openai-safety-cases-update/ · 原文存档本地重排渲染（2026-12-24）”）与 `a-list.tsv`、`a-shots-log.jsonl`。缺口：安全案例审批时长图表为位图，7%/21 天等具体数字无逐字文本，未采用；IM2 删节版案例 PDF 未下载核对，正文未写。
- **B 组（`b-*` 共 10 个文件）**：`b-fetch-log.jsonl` 2 条均 ok 200（JFrog 120,843 B、Vercel 331,335 B）。无 blocked/failed。截图：JFrog 经 `jfrog-mid`（skip 30000，无命中）→ `jfrog-scan`（skip 12000）→ `jfrog-scan2`（skip 10900）定位后裁块 `3,5-6`；Vercel 先 `vercel-page`（900 CSS px）390 行宽排布过密，改 `vercel-narrow`（720 CSS px）裁块 `16-19`。未抓 BleepingComputer，未下载 JFrog 逐仓 CSV 清单。
- **C 组（`c-*` 共 30 个文件）**：`c-fetch-log.jsonl` 12 条全部 ok 200。Wayback 使用 `id_` 原始快照 URL；`c-cloudflare-responsible-ai-1215.txt` 与现页派生文本 MD5 相同（28e21bc08ca10137afa50e79806985aa）。`arena.ai` 返回 403 质询未绕过，相关候选排除；`platform.claude.com` 的 WebFetch 受地区限制，改用 `barking fetch` 取完整 HTML 与文本。

## 原件、体积与 OpenList 归档说明

- **超 1 MiB 文件**：期次 `sources/` 下超过 1 MiB（1,048,576 字节）的只有 `sources/c-claude-resumption.html`（1,343,119 B），被 `.gitignore` 忽略、不入 Git，由 OpenList 归档并写入 `sources/offsite.tsv`。所有拟入 Git 的派生文本均小于 1 MiB（最大 `.txt` 为 `sources/b-jfrog-leaderboardcoup.txt` 76,198 B；最大 HTML 为 `sources/c-mistral-pricing.html` 637,920 B）。
- **入库与网盘分工**：Git 只收文字与 `sources/offsite.tsv`（含相对路径、字节数、SHA-256）。被忽略的原件——各 `.html`/`.headers` 原件、`images/` 下的 4 张 `*-raw.png` 底图与 `images/publish/` 成图——按 `barking offsite` 清单上传到 `<OPENLIST_ROOT>/2612/1222/`；`images/README.md` 只列仓库相对链接与 `publish/` 正式图上传顺序。

## 截图、译注与平台名处理披露

- **四张正式批注底图**：
  - `images/openai-pauses-raw.png`（1421×850）、`images/openai-agents-raw.png`（1422×921）：因 `openai.com` 在线页在 headless Chrome 中为脚本壳（`openai-test` words=0、blocks=1），且本地存档 HTML 样式被剥离（`openai-local` 朴素排版），改用从 `a-openai-safety-cases.txt` 逐字抽出 L130、L132、L96、L100 四段的本地重排稿 `a-openai-reflow.html`（内联自写 CSS，仅原文字段，未改字）截图，900 CSS px / DPR 2，分别裁块 `7-9` 与 `3-5`；卡片 `source` 已写明“OpenAI 原文存档本地重排渲染（2026-12-24）”。
  - `images/jfrog-scanners-raw.png`（1244×1100）：`research.jfrog.com` 原页 headless 截图（900 CSS px，DPR 2，`jfrog-scan2` skip 10900）按块 `3,5-6` 裁出小标题、审计统计表与 L305 段，原样未拼接、未省略行；文字层 `sources/text-layer/jfrog-scanners-raw.tsv`。
  - `images/vercel-bulletin-raw.png`（1354×649）：`vercel.com` 安全公告页 720 CSS px 窄视口截图（`vercel-narrow`，1440×8800）按块 `16-19` 裁出“Vercel’s response”三小段，连续未跳块；文字层 `sources/text-layer/vercel-bulletin-raw.tsv`。
- **文字层与引用核对**：4 张底图各有 `sources/text-layer/<底图名>-raw.tsv`；8 处 `quote`/`underline` 经脚本核对在文字层合并词间空格后唯一命中且 `underline` 落在 `quote` 内，`emph` 均为 `gloss` 子串；`barking card --check` 通过。
- **平台名与敏感词**：正文与所有卡片自有文字（含速览 tag/text、吠点、事件、批注标题/出处/译注、页脚）均不含 X/推特、YouTube、Facebook、Instagram、Telegram 等平台名；`barking lint` 最终实测 0 错误 0 警告。境外平台名与原始英文只保留在 `sources/` 原文存档、`fact-check.md` 与 `images/README.md` 的来源说明里。主帖标题与封面避开敏感政治词；安全条目只作防御性核实。

## 复核与成图记录

（待复核与封面完成后补记真实回执。）
