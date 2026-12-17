# 1216 期选题与取证说明

## 选题拍板（2026-12-18 00:50–01:10，北京时间）

- **期号**：`1216`（`barking dedup` 在开期前报「最新一期 1215；新期号 1216，目录 docs/2612/1216」；落盘后现报最新一期 1216）。上期 1215 发布于 12-16；本期窗口为 12-16 美区至北京 12-17/18 凌晨。
- **主执行方**：WorkBuddy（DeepSeek 家族）。阶段 ③ 独立复核用 `codex`（GPT 家族，`gpt-6.2-sol`），`--executor deepseek`。
- **拍板方案**：2 条主帖 + 5 条速览（共 7 条，符合 7–10 条）。
  - **A 组（主帖一）**：Replit 收购 Cline；Cline 公告写「加入 Replit」，12 月 16 日起关闭新注册，订阅次月不自动续费，积分与 ClinePass 可用至 2027-01-15，代码仍按 Apache 2.0 在 GitHub 提供。理由：同一天「被收购 / 停止新注册 / 开源继续」三重反差，全部有一手公告；实际影响清楚（新用户、ClinePass 用户、企业、自部署者），可逐句回原文。
  - **B 组（主帖二）**：Perplexity 开放 Hydra 1 Flash 权重（321B 总参数 MoE、每 MoE 层 288 个路由专家中每 token 选 8 个、MIT 许可）。理由：厂商模型卡自报「WANDR 固定 99 题子集上单代理高逾 35 个百分点、高/最高档约等 Claude Opus 5.5 高档、同策略高档 1→4 代理均分 65.5%→80.6%」，同时 Vals 独立榜单列法律研究第 10/47（55.77%）、金融代理第 23/54（63.52%）；厂商口径与第三方数据均有，标题与正文保留「厂商称」并限定「部分题」。
  - **速览（5 条）**：Opensky（开源桌面代理，GitHub 4.5k 星快照、HN 581 分）；Gemini Live Duplex 1（Google 称 AA 语音指数第 1）；Muse Video 2（单段最长 30 秒、音画同步）；Cognition 收购 Zellic 与 V12（公告未列交易金额）；Gemini Titanium 网络安全模型（仅向获批伙伴开放）。
- **去重核验**（`barking dedup`，范围：已发过、近 3 天速览已收与各期标题，共 186 行）：
  - `Cline;Replit;Replit 收购 Cline`：2 处（旧扫描 12-05 提 Replit 后量子一条，无关；当期 1216 标题自身）。
  - `Hydra;Perplexity;Hydra 1 Flash`：0；`Opensky`：0；`Gemini Live Duplex;Live Duplex 1`：0；`Muse Video 2`：0；`Gemini Titanium`：0；`Zellic;Cognition`：1（旧扫描讲 Cognition 跑分的 Code-2.0 评测，与本次收购无关）。
  - `Hy Image 3.5;混元`：4 处（旧期混元 Hy4、Hy Realtime、Hy ASR 3.0 等，均不同产品/旧事）；`Omnigent;Databricks`：0；`Quick;Listen Labs`：1（旧扫描 Quick start 配置说明，无关）。
- **排除与降级**：
  - 腾讯混元 Hy Image 3.5：官网抓取为 JS 壳（无正文），AIHOT 条目抓取协议错误；仅检索摘要，无一手存档，按 L5 线索不入速览。
  - Databricks Omnigent 700 家 AI 工厂：仅见聚合标题，无一手公告，未用。
  - AWS Quick × Listen Labs：厂商博客，热度弱且查重命中旧扫描 1 处（旧扫描的 Quick start 字样，非同一事），未用。
  - Hydra「#1 open-weight model」：仅 HF 模型卡援引 Vals；Vals 榜单页只列第 10/47，正文与速览不采用，仅留批注译注与证据记录。
  - Replit 新闻稿 Terminal-Bench 2.1 77.5%→88.8%、Cline 1,500 万下载与 10 万日活：Replit 自述内部评测/数据，与主题弱相关，未入正文。
  - Google 博客其他数据（Hume 居首、Full-Duplex-Bench 88.4%、Tau-Bench 3.0 Voice 88.0%、缓存 95% 折扣、LiveAV-Bench）：Google 自述，40/1000 字上限未入。
  - Meta Muse Image 2、Gemini Live 1：同文发布，按一条一事未入速览。

## 取证收卷记录（阶段 ① 出口）

- **A 组**（`a-*`，2026-12-18 01:02–01:06 北京抓取；01:11–01:15 截图与裁切）：存档 13 份可读文本（Replit 新闻稿、Cline 公告、HF 模型卡、Hydra GitHub 仓库、Vals 模型页/法律榜/金融榜、Google Gemini Live 博客、Meta about.fb.com、Cognition 博客、Opensky GitHub、HN 帖子、Google DeepMind Titanium 博客）。关键句逐字与行号见 `evidence-a.md`；抓取、失败项与截图见 `capture-log-a.md`。
- **另附 5 份摘录**（两轮复核返修时补抓，原件不存档）：
  - `a-hydra-report-excerpt.txt`（Perplexity Hydra 技术报告 PDF `https://r2cdn.perplexity.ai/research/perplexity-hydra-1.pdf`，351,965 字节，经 `pdftotext -layout` 取相关行并标原行号）；
  - `a-hydra-guide-excerpt.txt`（官方指南 `https://raw.githubusercontent.com/perplexityai/hydra/main/docs/GUIDE.md`，取端点与鉴权相关行）；
  - `a-pplx-pricing-excerpt.txt`（官方定价页 `https://docs.perplexity.ai/docs/agent-api/models`，取每百万 token 输入/输出/缓存读单价表，`perplexity/hydra-1-flash`：0.15 / 0.50 / 0.03 美元）；
  - `a-glm-config-excerpt.txt`（底模 `zai-org/GLM-5.3-Flash` 的 `config.json`，`n_routed_experts=288`、`n_shared_experts=1`、`num_experts_per_tok=8`、`num_hidden_layers=45`）；
  - `a-wandr-index-excerpt.txt`（HF 数据集 `perplexity-ai/wandr` 的 `wandr_index.json` 全文，`count=99` 的 1-based 题号列表）。
  五份摘录只作核对用，已入 `evidence-a.md` 与 `fact-check.md`；不计入 13 份文本存档。
- **取证执行者**：主执行方 WorkBuddy（DeepSeek 家族）；抓取与截图由本机 `barking fetch`/`barking shot` 执行，时间戳见 `a-fetch-log.jsonl`、`a-shots-log.jsonl`。
- **失败/不可用**：`ai.google.dev` Gemini API changelog 抓到 AI Studio 壳页；`hunyuan.tencent.com` 为 JS 壳；`aihot.news` 条目协议错误；`replit.com` 的无头 Chrome 截图为 Cloudflare 拦截页（文字存档正常，仅不能作批注底图）。
- **口径要点**：Replit 新闻稿署旧金山 12-16、meta 16:00Z＝北京 12-17 00:00；Cline 公告 `As of Dec 16, 2026`；Hydra 在 Vals 标发布日 12-16，HF 仓库 createdAt 12-15 21:06Z＝北京 12-16 05:06；正文日期沿用来源页面日期，换算和时区记在 `fact-check.md` 备注。
- **热度**：Opensky 的 HN 帖子 581 分、151 评论（抓取快照 `a-opensky-hn.txt` L7）；GitHub 星数 4.5k 为 2026-12-18 00:58 北京抓取的动态快照，正文仅记定性；其余选题未单独保存热度文件，按扫描材料与一手页面选题。

## 阶段 ② 起草（2026-12-18 01:00–01:12，返修至 01:46）

- 初稿（01:00–01:12）：标题「Cline被收购，新注册当天关闭」（16/20 字），全文 999/1000 字；结构：固定开场 → 省流两条 → 主帖一（代码开源，账户关停；事件段两段含「对你」；吠点三条）→ 主帖二（厂商称追平 Opus；事件段两段含「对你」；吠点三条）→ Slogan。
- 一轮返修稿（01:25–01:30）：标题改「Cline被收购，新注册已关闭」（15/20 字），全文 990/1000 字；小节改「一、Cline 停新注册，代码仍开源」「二、厂商称 WANDR 追平 Opus」。
- 二轮返修稿（01:40–01:46）：按第二轮反向核验再压缩改写，全文 999/1000 字，标题 15/20 字；小节标题定稿「一、Cline 停新注册，代码仍开源」「二、厂商称 Hydra 部分题追平 Opus」；`cards.toml`、`fact-check.md`、`evidence-a.md`、`titles.md` 同步。
- 视觉复核返修定稿（01:49–02:05）：按两轮视觉复核意见改写正文与卡片，最终全文 **1000/1000 字（余量 0）**，标题 15/20 字；正文时间按北京时区写「北京时间12月17日 Replit 公告收购 Cline」，Cline 公告保留「自12月16日起」；补「321B 总参数」「第10/47」「第23/54」「Vals 榜12月18日」「双方公告未列交易金额」「现有积分可用至」「删用户数据」「每 MoE 层」「厂商自报」；为守 1000 字删「称迄今最大」「另联企业迁出」；省流与省流卡改「Vals 法律研究 v2 第10/47」；`10-vals-hydra` 底图 01:58 窄视口重拍。最终 `barking lint` 0 错误、5 警告（均为「疑似型号名用空格分隔」：Hydra 1×2、Apache 2.0、WANDR 99、Opus 5.5）。
- 标题候选与取舍见 `sources/titles.md`；事实清单 `sources/fact-check.md`；证据 `sources/evidence-a.md`；配图说明 `images/README.md`。
- 字数取舍：Replit 下载量/日活/Terminal-Bench、Hydra 训练规模、Vals 综合分/延迟、Google 其余基准、「开放权重第1」等移入 `fact-check.md`「未采用但已评估」；「第四笔」数字、优惠券全称、榜名全称（正文简称「法律 v2」「金融 v2.1」）因 1000 字上限压缩，完整写法在清单备注。
- 两轮复核后的口径修正（详见 `fact-check.md`「复核处置」）：
  - 一轮 BLOCKER 4：①「代码开源，账户关停」→「Cline 停新注册，代码仍开源」；② 数据删除加「公告后 60 天内」「法律、安全等正当业务除外」；③「追平 Opus」限定为「厂商称 WANDR 部分题追平 Opus」，补「99 题子集」「同档/高档」；④ API key 与本地引擎改可选口径，补技术报告与指南摘录。
  - 二轮 BLOCKER 2：① 补 WANDR 固定 99 题子集出处（`a-wandr-index-excerpt.txt`），正文事件与批注注明子集；② 补写 `images/README.md`（封面抽签、候选、正式配图与批注底图清单）。
  - 二轮 SHOULD_FIX 8：补 4 代理口径「同策略高档 1→4 代理均分」；删「第四笔」，写「Cline provider、ClinePass 用户次月不自动续费」与「Cline 另联企业迁出」；「只激活」改「每层 288 个路由专家中每 token 选 8 个」（底模另有 1 个共享专家）；Vals 指标写「全对率/准确率」并标两榜抓取快照日期；补官方 token 单价「每百万非缓存输入 $0.15、输出 $0.50」；「内置检索需 key」；Cognition 改「公告未列交易金额」。
  - 二轮 NEEDS_VERIFICATION 1：四条批注的截图、块号、文字层原句与译注逐条对照记入 `fact-check.md`「批注成图对照」。

## 阶段 ③ 复核与成图

- 读者稿检查＋反向核验首轮：`barking review docs/2612/1216 --draft --reviewer codex --executor deepseek --run`（2026-12-18 01:17–01:25 北京），复核后端起 `codex`（GPT 家族，`gpt-6.2-sol`），实际家族见回显；读者稿报告存 `sources/style-review.md`（已补「采纳」节），反向核验报告回显并逐条并入 `fact-check.md`「复核处置」。首轮反向结论 BLOCKER 4、SHOULD_FIX 8、NEEDS_VERIFICATION 1。
- 反向核验第二轮（返修改变事实后，只审受影响处）：`barking review docs/2612/1216 --reverse --reviewer codex --executor deepseek --run`（约 01:36–01:43 北京），结论 BLOCKER 2、SHOULD_FIX 8、NEEDS_VERIFICATION 1，全部并入 `fact-check.md`「复核处置」与「批注成图对照」，摘要见上节。
- 封面抽签与 A/B 提示词、成图：2026-12-18 01:33–01:37 北京生成（B 成图 01:35、A 成图 01:36，各自独立 `codex exec` 会话），选 B；抽签、两组提示词、候选与落选理由记录于 `images/README.md`。最终封面 `publish/00-cover.png` 直接复制 B 成图，未受卡片返修影响。
- 视觉复核：两轮 `barking review docs/2612/1216 --visual --reviewer codex --executor deepseek --run --brief`（01:49–01:53、01:55–02:02 北京），复核方 `codex`／`gpt-6.2-sol`，主执行方 DeepSeek；首轮报告原稿留 `/tmp/visual-report-1.md`，终稿存 `sources/visual-report.md`。首轮成图视觉 PASS/no blocker、事实核对 BLOCKER 1＋SHOULD_FIX 5＋NICE_TO_HAVE 3；第二轮成图 PASS/no blocker、事实核对 BLOCKER 1（09 标题未限定 99 题子集）＋SHOULD_FIX 3＋交付 BLOCKER 1（`offsite.tsv` 字节数为返修前旧值）。处置见 `fact-check.md`「视觉复核结论」与「复核处置」；全部重渲后用 `barking offsite` 重生成 30 条清单（0 失败）。
- 工具环境：`barking doctor` 检查；`BARKING_CHROME=/tmp/chrome-nosandbox.sh` 供 `card`/`shot`/`cover-compare` 使用；`--executor deepseek` 显式指定主执行方家族。
