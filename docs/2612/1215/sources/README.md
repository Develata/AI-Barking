# 1215 期选题与取证说明

## 选题拍板（2026-12-16 20:00–23:30，北京时间）

- **期号**：`1215`（`barking dedup` 当时报「最新一期 1214；新期号 1215，目录 docs/2612/1215」）。上期 1214 于 12-16 凌晨发布，本期窗口取 12-15 晚至 12-16（两篇博客页面日期均为 12-15 美区，北京为 12-16 凌晨）。
- **主执行方**：WorkBuddy（DeepSeek 家族）。阶段 ③ 独立复核选 `codex`（GPT 家族，`gpt-6.2-sol`）。
- **拍板方案**：2 条主帖 + 7 条速览（速览只上聚合图，共 9 条）。
  - **A 组（主帖一）**：NVIDIA 12-15 博客发布 Nemotron 3.5 Decision，开放权重 8B 决策模型（读 state/问题/选项、返每选项概率、不写文本）。理由：厂商称单卡 RTX PRO 6000 中位 18 毫秒，AA 独立测量 98 毫秒/任务（第 4/34）；AA 指数 66 分、总榜第 22/34，仅「10B 以下开放权重」分组并列第一；合作方全是厂商转述自测。数字、口径与榜单差异齐全，可逐句核。
  - **B 组（主帖二）**：Google 12-15 博客发布 Gemini Decision 2（AI Studio 可用、Gemini for business 公开预览）。理由：Google 称 AA 指数 79 分并列第一、比上代高 13 分，而 AA 独立模型页列 GLiDE v1.3 #1、Gemini Decision 2 #2；端到端 120–170 毫秒对 AA 123 毫秒/任务（第 7/34）；输入 $0.10/百万 token、输出免费；256K 上下文、每请求 1–1,000 题；AA 六个分项中 HLE 唯一下降。
  - **速览（7 条）**：Google DeepMind Lyria 4（48kHz、45 秒–5 分钟、API 每次 $0.10、仅器乐上传）；Anthropic Claude Science 并入 Claude（独立版 12/16 止、Enterprise 1/8 止）；METR monitorability（隐藏推理实验至 Opus 5，两侧进步速率相近、差异不确定）；OpenAI 企业 AI 2027 报告（前沿/典型每活跃用户输出 4.9→8.1 倍，agent 占企业输出 token 76%）；阿里 HappyOyster 1.5（实时文字控制、连续会话 ≥3 分钟）；KDDI AI-Designs-AI 全国商用网部署（模型设计约一月→约一周）；ElevenLabs Dubbing v2.5（内测较 v2 词错率降 60%、支持歌曲人声）。全部 L1–L3 且对照原页。
- **排除与降级**：
  - NVIDIA 博客「OpenRouter 决策模型 9 月中旬至 10 月下旬占超 20% 请求」：原始页只支持「到 10 月 26 日当周升至 21% 请求份额（token/花费小得多）」，厂商压缩，未入正文。
  - Google 博客「Decisions API 累计超 300 亿次」：L1 但为 API 累计（含外部开发者、非 Decision 2 单独），复核后移出正文与吠点，仅留 `blog-30b` 批注与事实清单。
  - NVIDIA 合作方 Docusign、Plurai、WRITER、Harvey、Factory、ServiceNow 自报：无一手材料，篇幅所限未用。
  - AA 内嵌未取整值、HLE 答对率/Brier 精确值：仅作核查依据，正文与卡片只用可见整数。
  - NVIDIA 博客 EXO Labs local.ai 基准：未抓取存档，未用。
- **去重核验**：`barking dedup` 逐词查询（`Nemotron 3.5 Decision`、`Gemini Decision 2`、`Lyria 4`、`Claude Science`、`METR monitorability`、`HappyOyster`、`AI-Designs-AI;KDDI`、`Dubbing v2.5;Eleven Dubbing`、`Decision Index;decision-models`）各 0 处；`Claude Science` 1 处为旧扫描条目（原文记其紫外线全天图案例，属早前监测，与本期并入 Claude 的迁移公告无关）。近 3 天速览已收与各期标题无以上主题。
- **工具环境**：`barking doctor` 全 ok。`BARKING_EXECUTOR` 未设，复核显式带 `--executor deepseek`。headless Chrome 仍需 `BARKING_CHROME=/tmp/chrome-nosandbox.sh`（内容 `exec "…/Google Chrome" --no-sandbox "$@"`）；`barking card`、`shot`、`cover-compare` 均带该变量。

## 取证收卷记录（阶段 ① 出口）

- **A 组**（`a-*`，2026-12-17 00:30–00:40 北京）：NVIDIA 博客、HF 模型卡（NVFP4、BF16）、build.nvidia.com 构建页、AA 文章、AA 模型页、AA 指数页、OpenRouter 10 月数据页存档；截图 01–12 与 `a-manifest.tsv`；关键句逐字见 `evidence-a.md`。18 ms 为厂商口径（HF Decision Index 0.4.1、单卡 RTX PRO 6000、NVFP4 throughput mode），未独立复现；AA 98 ms 为 Time per Task（各评测每任务中位按权重平均，预发布 DeepInfra 端点、NVFP4）。HF 卡：总参数 8.49B、131,072 tokens、OpenMDW 1.1、可商用。合作方数据全出自博客转述。
- **B 组**（`b-*`，2026-12-17 00:30–00:42 北京）：Google 博客、RSS（`pubDate Tue, 15 Dec 2026 21:00:00 +0000`＝北京 12-16 05:00）、Gemini API 文档与 changelog（`ai.google.dev` 为 JS 壳，`barking fetch` 判 blocked；人工从存档 HTML `<noscript><pre>` 抽全文 `b-decisions-doc-fulltext.txt`、`b-changelog-fulltext.txt`）、AA 模型页（Gemini Decision 2、GLiDE v1.3、Gemini Decision 1）、AA 评测页（Decision Index、AA-Omniscience-Decision、HLE-MultiChoice、AA-Paperclip）、内嵌数据摘要 `b-aa-decisions-data.json`、截图 13–23。AA 可见整数与内嵌未取整值分列。
- **C 组**（`c-*`，2026-12-17 00:30–00:50 北京）：Lyria 4 博客＋Gemini API changelog markdown 源；Claude Science 博客（302 至 resources/articles）；METR monitorability 博客；OpenAI 企业 AI 报告；阿里云社区 HappyOyster 1.5 稿（Alizila 原文 403 未存档，WebFetch 仅核到日期 Dec 15）；KDDI 新闻稿；ElevenLabs Dubbing v2.5 博客。无截图（C 组不要求）。
- **热度**：`a-heat.json`（HN 2 条各 1 分；Reddit 失败）、`b-heat.json`（HN「Gemini Decision 2」549 分 162 评；Reddit 失败）、`c-heat.json`（HN Lyria 4 124 分 121 评；Claude Science 2 分；METR/HappyOyster/ElevenLabs 0；KDDI 仅模糊不相关；Reddit 6 组失败）。Reddit 均跳登录页返回 HTML 非 JSON，已记入各 `errors`，未绕过。

## 阶段 ② 起草（2026-12-17 00:40–00:55）

正文 `doc_1215_publish.txt`，标题「厂商说18毫秒，AA 测98毫秒」（16/20 字；初稿用候选 1「不写字的模型：18毫秒对98毫秒」，复核后改备选 2，见阶段 ③），全篇 **999/1000 字**（余量 1）。标题候选 10 条与取舍见 `sources/titles.md`；事实清单见 `sources/fact-check.md`。字数取舍：删去 300 亿次、OpenRouter 份额、AA 分项精确值等；两条「对你」保留入口与适用条件。初稿曾超 1000 字，按证据删冗后压到 997；读者稿检查与反向核验后 998，视觉复核后按意见微调至 999。

## 阶段 ③ 复核与成图

- 复核（异家族）：`barking review docs/2612/1215 --draft --reviewer codex --executor deepseek --run`（读者稿检查＋反向核验），报告见 `sources/style-review.md`（含反向核验回显）。首轮 BLOCKER 为 `fact-check.md` 与两份 README 尚未落盘（复核时未及写完）；SHOULD_FIX 共 7 条（标题易读成同条件、小标题二丢署名、价格顺序、合作方条件、256K 单位与 300 亿、日期口径、批注译注）与速览 4 条等，逐条处置见 `sources/fact-check.md`「复核处置」。
- 正文按复核修订：标题改「厂商说18毫秒，AA 测98毫秒」；小标题二改「二、Google 称并列第一」；吠点 Google ① 价格按 GLiDE→Gemini 顺序；NVIDIA ③ 补「相对」「每消息」；Google ③ 改为 AA 分项对照（HLE 唯一下降）；`cards.toml` 同步。
- 成图：`barking cover-draw docs/2612/1215` 复现种子 `15978167325855228212`（A：实物摄影/满幅场景/压在下方/无出镜/动手；B：霓虹赛博/浅色/手写字/探头/查验），A/B 各出 1 张（codex `gpt-6.2-sol`），选 A（实物摄影黄铜决策机＋深绿字牌标题），复制为 `images/publish/00-cover.png`；`barking card` 渲 13 张（01–13），首轮 06/07 批注卡溢出，压缩 gloss 后全部通过。说明见 `images/README.md`。
- 视觉复核：`barking review docs/2612/1215 --visual --reviewer codex --executor deepseek --run --brief`（14 张成图＋7 张底图，报告存档 `sources/visual-report.md`）：事实核对 1 项 BLOCKER（`11-blog-30b` 标题与译注未写计数对象「决策评分」），视觉检查 `PASS / no blocker`。已改 `cards.toml`（`blog-30b` 标题与译注、速览 Claude／METR／OpenAI／KDDI、事件 Google 句、吠点 NVIDIA ①②③ 与 Google ①②③、`aa-article`／`aa-model`／`aa-gemini-d2`／`aa-glide` 译注）并同步正文与事实清单，重渲 10 张卡片逐张复核；逐条处置见 `sources/fact-check.md`「视觉复核处置」。未采纳项：`05-nv-18ms` 重截灰底（灰底为原页自带）、圈号间距与 `12/13` 小字放大（版式统一）；受 1000 字正文上限与 40 字速览上限未能加字的单位／限语均写入 `fact-check.md` 备注与批注。
- `barking lint` 终态 0 错误、7 警告（均为型号名空格启发式：Nemotron 3.5、Decision 2、RTX PRO 6000、Elephant 9B，以及「Time per Task 123毫秒」被误判为「Task 123」，均为原文写法，可接受）；索引 `scan-rows` 与交付见 `docs/workflow/harness.md`。
