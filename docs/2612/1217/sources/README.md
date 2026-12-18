# 1217 期选题与取证说明

## 选题拍板（2026-12-19 01:45–02:10，北京时间）

- **期号**：`1217`（`barking dedup` 开期前报「最新一期 1216；新期号 1217，目录 docs/2612/1217」；落盘后报最新一期 1217）。上期 1216 已发布（commit `573eb19b`）。刊期卡片页脚 `date = "12月18日"`；取证、起草、成图与复核在 2026-12-19 凌晨北京完成。
- **主执行方**：WorkBuddy（DeepSeek 家族）。独立复核用 `codex`（GPT 家族，`gpt-6.2-sol`，推理档 `medium`），`--executor deepseek`。
- **输入材料**：
  - `~/Documents/AI吠点归档/AI吠点-邮件-2026-12-18-1905.md`（36 小时滚动调研报告）：候选 Google FTC 儿童隐私和解、Claude Desktop Quick write、Suno Spin、Perplexity for Engineering、加州前沿 AI 临时禁令申请。
  - `~/Downloads/AI-Barking_stateful_rescan_20261218T170000Z.md`：**文件不存在**（两次读取均报 File does not exist），未采用；不影响本期成稿。
- **拍板方案**：2 条主帖 + 5 条速览（共 7 条，符合 7–10 条）。
  - **A 组（主帖一）**：Google 与 FTC 儿童隐私和解——FTC 公告称 Google 将付创纪录 10 亿美元和解，拟议命令待法官批准签署生效，要求向适用儿童账户提供无 AI 聊天模式搜索版本；Google 博客称未来数月 K-12 学校管理员可选不含 AI Overviews、AI Mode、Lens 的搜索版本，家长经 Family Link 同样可选，Gemini 对学校默认关闭。理由：金额创纪录、直接影响学校与家长选择，FTC 新闻稿、Google 博客（L1）与彭博报道（L4，付费墙）均有存档；拟议命令与未来选项的时态需逐句分清。
  - **B 组（主帖二）**：Anthropic 在 Claude 桌面端推出 Quick write 测试版——跨应用按住快捷键口述、可让 Claude 起草或改写选中文字；官方称仅按住时收音、不截屏，音频不保存但请求与整理后的听写以文字保存，未标记安全审查不用于训练；套餐、终端/密码框与设备策略限制明确。理由：桌面端交互变化与隐私边界具体，博客、changelog、帮助页三处一手存档互证。
  - **速览（5 条）**：Suno 手机端 Spin（边听边调下一首，月配额与歌曲积分分开）；Perplexity for Engineering（Mac 应用/CLI 发起，可选本机、连接设备或云端执行，手机与网页跟进）；加州四组织申请启动禁令程序（拟限制五家被告开发更强 AI，受 2026-11-12 起诉基线限制）；OpenAI GPT-Live-1.2（原生全双工视频，移动端实时视频与屏幕共享限付费档）；Mistral 预览 5 Nano、Flash 开放权重模型。
- **去重核验**（`barking dedup`，范围：已发过、近 3 天速览已收与各期标题，共 188 行）：
  - `Suno;Spin`：0；`Perplexity;Engineering`：1（1216 相关行，为 Perplexity Hydra 权重，不同产品）；`Mistral;5 Nano`：1（旧期 Mistral Crashtral，不同模型）；`加州;禁令;SpaceXSI`：4（旧期 SpaceXSI 应用安全报告、1112「AI 自编禁令」等，非本次申请）。
  - `Google;FTC;Gemini`：30 处、`Claude;Quick write;Anthropic`：79 处、`OpenAI;GPT-Live`：43 处，均为旧期 Gemini/Claude/OpenAI 历史条目的宽词命中；经标题核对，无本期同一事件，本期按新公告收录。
- **排除与降级**：FTC 新闻稿本机 fetch/curl 受阻，改用 WebFetch 摘录（`a-google-ftc-excerpt.txt`），投诉与拟议命令 PDF 由复核方读取；彭博为付费墙，仅用可见前两段并标 L4；加州禁令申请原始 PDF 本机未打开，按四组织公开声明与复核方核对结果记 L1（当事方声明）；各厂商自报评测数字不写入正文与速览。

## 取证收卷记录（阶段 ① 出口）

- **A 组**（`a-*`，2026-12-19 01:49:40–01:50:45 北京抓取；01:57–01:58 截图）：成功抓取 15 份网页文本存档（`google-controls` Google 教育博客、`bloomberg-google` 彭博、`hn-google` HN 帖子、`claude-blog` Claude 博客、`claude-changelog` Claude 更新日志、`claude-support` Claude 帮助页、`suno-blog`、`suno-help`、`techcrunch-suno`、`pplx-blog`、`pplx-help`、`secureainow`、`openai-gpt-live`、`techcrunch-openai-live`、`mistral-5`），另存 WebFetch 摘录 `a-google-ftc-excerpt.txt`（FTC 新闻稿全文摘录，02:00 北京），共 16 份 `.txt`；每份配 `.headers`/`.html`。关键句逐字与行号见 `evidence-a.md`；抓取、失败项与截图见 `capture-log-a.md` 与 `a-fetch-log.jsonl`、`a-shots-log.jsonl`。
- **失败/不可用**：`google-ftc`（FTC 新闻稿）`barking fetch` 两次 404、curl 403，仅 WebFetch 摘录；`ftc-complaint`、`ftc-order` PDF 404；`axios-court` 403 Cloudflare；`reuters-google` 401。TechCrunch 两篇仅作交叉线索，未入正文。
- **截图与批注底图**：`images/google-schools-raw.png`（Google 博客，块 14，1256×232，53 词）、`bloomberg-docs-raw.png`（彭博，块 10，1088×237，40 词）、`claude-quickwrite-raw.png`（Claude 博客，块 29，1253×383，75 词）、`claude-availability-raw.png`（同页块 30，1257×210，41 词）；文字层在 `sources/text-layer/`。`cpage2` 拍高 5200 CSS px 才同时命中块 29/30。未保存备用截图。
- **口径要点**：FTC 新闻稿署 December 16, 2026，未给具体时点；拟议命令须法官批准签署才具法律效力，案件仍 Pending；Google 博客的学校/家长选项为「未来数月」；Claude 博客署 December 17, 2026；Suno 博客署 Dec 17, 2026（L11）；正文日期沿用来源页面日期（美区），换算与时区见 `fact-check.md`。
- **热度**：`a-hn-google.txt` 抓取时 HN 帖子 624 points、264 comments（2026-12-19 01:49 北京，动态值，仅记录不采用）。

## 阶段 ② 起草（2026-12-19 01:49–02:06，返修至定稿）

- 初稿：2 条主帖（事件两段含「对你」+ 吠点三条）＋ 5 条速览，标题初稿「谷歌被罚10亿美元，学校可关AI搜索」（18 字），正文逼近 1000 字上限。
- 读者稿检查＋反向核验首轮：`barking review docs/2612/1217 --draft --reviewer codex --executor deepseek --run`（2026-12-19 02:01–02:05 北京），读者稿报告存 `sources/style-review.md`，反向报告 `…/barking-review/1217/reverse-report.md`，结论 **BLOCKER 2、SHOULD_FIX 7、NEEDS_VERIFICATION 2**。
- 返修定稿（02:05–02:06）：逐条处置记入 `fact-check.md`「复核处置」——标题改「谷歌拟付10亿美元，学校将可选搜索版本」（19 字），省流/小节/卡片改「拟付」「将可选」「无 AI 聊天搜索」；FTC 程序动作改「以2比0授权提交投诉与拟议命令，须法官批准签署才生效」；删「儿童版/产品总监」等读者易误读转述；Claude 吠点补「始终允许」例外、删「不等于」套话；「受管电脑」改「有 Claude 设备策略的电脑」；Suno/Perplexity/OpenAI/加州速览按原文限定改写；正文最终 **1000/1000 字（余量 0）**、标题 **19/20 字**。`cards.toml`、`evidence-a.md`、`fact-check.md`、`titles.md`、`style-review.md` 同步。
- 卡片按新文案重渲受影响项（`barking card`；起草返修轮后重渲 `01/03/04/06/07/08/09`，视觉复核首轮返修后 02:19 再渲 `01–08`（`09/10` 跳过），二轮返修后 02:24 再渲 `02/03/04/08`，三轮 02:29 再渲 `01/02/03/09`，四轮 02:34 再渲 `03/04`（其余跳过）），封面按新标题重出（见 `images/README.md`）。
- 标题候选与取舍见 `sources/titles.md`；事实清单 `sources/fact-check.md`；证据 `sources/evidence-a.md`；配图说明 `images/README.md`。

## 阶段 ③ 复核与成图

- 读者稿检查与反向核验（首轮）：02:01–02:05 北京，复核方 `codex`／`gpt-6.2-sol`，主执行方 DeepSeek；读者稿报告 `sources/style-review.md`，反向核验见 `fact-check.md`「复核处置」。
- 封面抽签与 A/B 提示词、成图：`barking cover-draw docs/2612/1217` 首抽，种子 `15978169524878484634`（A 东方传统/深色/斜放竖排/探头/反应，B 名画戏仿/亮色/手写字/无出镜/扮演），选 **B**。首版 B 于 01:54 成图（1086×1448），标题为初稿「谷歌被罚10亿美元，学校可关AI搜索」；返修定标题后，02:08 以终选标题「谷歌拟付10亿美元，学校将可选搜索版本」重出 B（1086×1448）并替换 `publish/00-cover.png`，A 同步重出留草稿目录。详见 `images/README.md`。
- 批注截图四张按 `cards.toml` 定位引文并渲染，逐张打开核对；视觉复核首轮后 `05` 标题改「学校将可选精简搜索」、`05/06` 译注按意见补全并重渲。
- 视觉复核：共五轮（2026-12-19 02:13–02:40 北京，每轮 `barking review docs/2612/1217 --visual --reviewer codex --executor deepseek --run --brief`，复核方 `codex`／`gpt-6.2-sol`，主执行方 DeepSeek），报告终稿 `sources/visual-report.md`（各轮原稿在 `/tmp/visual-report-1217-1…5.md` 与临时目录）。一轮事实 BLOCKER 1（05 页眉「学校可选无 AI 搜索」过宽，改「学校将可选精简搜索」）＋SHOULD_FIX 8、二轮至五轮事实与视觉均 PASS / no blocker，逐条处置见 `fact-check.md`「视觉复核」；返修后按轮重渲卡片（`01–08`、`02/03/04/08`、`01/02/03/09`、`03/04`），`offsite.tsv` 全部重渲后重生成（35 个文件，0 失败）。
- 工具环境：`barking doctor` 检查；`BARKING_CHROME=/tmp/chrome-nosandbox.sh`（包装 headless Chrome 加 `--no-sandbox`）供 `shot`/`card`/`cover-compare` 使用；封面生图 `codex exec -m gpt-6.2-sol -c 'model_reasoning_effort="medium"' -s workspace-write --skip-git-repo-check --ephemeral`，因沙箱不能直接写 `/tmp`，由主执行方从 `~/.codex/generated_images/` 复制成图。
