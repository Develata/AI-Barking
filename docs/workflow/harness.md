# 制作流程与多 Agent 编排

本文件是制作流程、角色分工与跨家族复核的唯一出处，适用于任何能跑本地 shell、读写文件的 agent（Claude Code、Codex、Antigravity、Qoder、WorkBuddy 等）。内容规则见 `EDITORIAL.md`，交付格式见 `AGENTS.md`，三批提交与上传见 `docs/workflow/publish.md`，主机差异见 `docs/workflow/hosts.md`。

下文 `barking` 即 `cargo run --release --manifest-path tools/barking/Cargo.toml --`，`<期次>` 即 `docs/<YYMM>/<MMDD>`。各子命令的参数以不带参数运行 `barking` 或 `tools/barking/DESIGN.md` 为准，本文件不抄参数表。

## 1. 角色与模型家族

流程只按角色划分，不绑定某一款 agent；历史记录里的“Claude”指当时的主执行方。Develata 只与主执行方交流，负责拍板选题、终审与手动发布。

| 角色 | 职责 | 要求 |
|---|---|---|
| 主执行方 | 定期号与选题、派工与验收、抽查一手材料、起草、封面与卡片、判读复核意见、lint、发布标记、提交、上传与推送 | 能读写本机文件、跑 shell、看图；记住自己的模型家族 |
| 取证子代理 | 按派工切片回溯一手来源、存档、截图、采样热度，交 `evidence-<组>.md`、`capture-log-<组>.md`；不写正文、不下结论 | 子代理、后台会话或独立 CLI 均可，家族不限 |
| 独立复核方 | 读者稿检查（只给正文与标题候选；Claude 后端无工具，Codex 后端空目录只读）、反向核验（只读 + 联网）、视觉复核（只读 + 看图） | **与主执行方不同模型家族，且不带本期上下文（全新只读会话）** |

核心约束：**主执行方家族 ≠ 复核方家族**。

| 主执行方 | 首选复核方（`barking review --reviewer`） | 备选 | 读者稿检查 |
|---|---|---|---|
| Claude | GPT：`codex`（默认最新 Sol，当前 `gpt-6.2-sol`） | Gemini / DeepSeek：`print-only` | `--style --reviewer codex` |
| GPT | Claude：`claude`（默认最新 Opus：`opus`） | Gemini / DeepSeek：`print-only` | `--style --reviewer claude` |
| Gemini | `codex` 或 `claude` | 另一方或 DeepSeek：`print-only` | `codex` 或 `claude` |
| DeepSeek | `codex` 或 `claude` | 另一方或 Gemini：`print-only` | `codex` 或 `claude` |

- 取证子代理与复核方不同家族（或派工记录没写清家族）时，反向核验同时逐行核对事实清单与 `sources/` 存档，补上取证环节的跨模型核对（`templates/reverse-review.md` 第 2 条）。
- 自动选模型的 agent（Qoder、WorkBuddy 等）：开工前确认主执行方实际家族；确认不了就不得假定跨家族成立，改用固定模型或按降级处理并告知 Develata。
- 降级：首选不可用或超限时先换表内另一跨家族复核方；全部跨家族渠道不可用且等不及时，才用同一份提示词另开**不带本期上下文的同家族独立会话**，在 `sources/fact-check.md` 写“复核方：<家族>（同家族，降级）”，交付时告诉 Develata 本期没有跨模型复核，由 Develata 决定是否发布。不得跳过复核，也不得记成跨模型复核。

## 2. 复核纪律

1. **中性输入**：提示词只给规则、文件路径或图片与审查清单，不写作者自评、预期结论或怀疑的错点。反向核验的固定 charter 在 `templates/reverse-review.md` 开头。
2. **只读、不删旧件**：复核方只读不改；提示词与报告由 `barking review` 按序号新建在本机临时目录 `barking-review/<MMDD>/`，不覆盖已有报告，也不 `rm` 旧件。
3. **原样保留、逐条核实**：报告原样保留，不软化、不替复核方筛意见；主执行方逐条对照原文与工作区文件判断采纳与否，结论和理由记入 `sources/fact-check.md`。
4. **失败判定**：复核 CLI 不存在、WSL 不可用（Windows）、非零退出、超时（退出码 `124`）或报告为空，都记为“未完成独立复核”，不得静默放行，不得拿自查充当复核。超时或格式异常时，最多用更精简的中性提示词重试一次。

## 3. 复核运行时

`barking review <期次> --style|--reverse|--visual --reviewer codex|claude|print-only --executor <本家族> [--run]` 拼提示词并（加 `--run` 时）执行；`--run` 必须声明主执行方家族（`--executor` 或 `BARKING_EXECUTOR`），与复核方同家族时工具拒绝运行。

- `codex`（GPT）：Linux、macOS 本机原生调用（只读沙箱已验证）；Windows 经 WSL（Debian）调用 WSL 内的 `codex`，Windows 原生 Codex 沙箱不可靠，复核一律不用。反向核验带联网搜索，视觉复核逐张附图，读者稿检查在空目录里只读运行。
- `claude`（Claude）：三个系统都本机调用 `claude -p`，只开只读工具与 `--strict-mcp-config`，读者稿检查关闭全部工具；默认 `--effort high`（`barking` 接受 `medium` / `high` / `max`，不接受 `xhigh`）。
- 限时：两个后端在 `--effort medium` 时限时 1200 秒：在本机运行的（Linux、macOS 两个后端，Windows 的 `claude` 后端）找得到 `timeout` 或 `gtimeout` 才限时，找不到则不限时；Windows 的 `codex` 后端经 WSL 固定用 WSL 里的 `timeout`。`high` 及以上不限时。
- `print-only`（Gemini、DeepSeek 或其他独立只读会话）：只写出提示词、建议报告路径与附图清单，不能与 `--run` 同用；主执行方把提示词（`--visual` 时连同列出的图片路径）交给异家族、无本期上下文的全新只读会话，输出原样存到报告路径再逐条核实。读者稿检查走这条路时，报告不会自动复制，主执行方手工存为 `sources/style-review.md`。
- 环境变量（也可写进仓库根 `.env`，shell 里 export 的优先；见 `tools/barking/DESIGN.md` 第 0 节）：`BARKING_CODEX`、`BARKING_CODEX_MODEL`、`BARKING_WSL_DISTRO`、`BARKING_WSL_CODEX`、`BARKING_CLAUDE`、`BARKING_CLAUDE_MODEL`。

## 4. 取证派工

1. **派工单**：派工前先跑 `opencli doctor`；浏览器扩展没连上，就在派工单写明截图只走 `barking shot`，免得各组各等一次超时。`barking handoff <期次> --groups "A=主题1,B=主题2,C=速览"` 生成 `.handoff/<日期>-<MMDD>-evidence.md`；填好各组“已知情况”后 `barking handoff <期次> --slices` 按组切片（附事实分级、速览与取证要求原文）。生成后直接派出，不问 Develata。
2. **派发**：每个子代理只给本组切片路径，只写 `<期次>/` 下带本组前缀的文件，不改其他组文件，不 commit、不 push。支持子代理的 agent 按组并行；由 Codex CLI 取证时按 `templates/codex-evidence.md`，机械采集用 `gpt-6-luna`（`max`），要判断与回溯一手来源用 `gpt-6-astra`（`medium` 或 `max`），需要联网和跑 `cargo` / `opencli`，按需开 `-s danger-full-access`，由派工单限定范围；不支持并行的环境按组串行。
3. **截图分两拨**：取证阶段只当场截社交平台帖子与可能删改的页面、只有登录态或 opencli 能打开的页面、官方 benchmark 表格与评测图；其余只存档，截图组在 evidence 表逐字记下要配图的摘句、截图列写“后补”，正文与标题冻结后在 6.3 统一出图（速览组不截图；未找到一手来源的行截图列写“—”）。当场截的图在 evidence 表“截图文件”列注明属于哪一类（帖子 / 易删改 / 登录态 / 官方图表），每组一般不超过 6 张，超过的在回报里逐张说明理由；主执行方验收时查这一列（2026-12-10 起：1208 期三个截图组当场截了 9–11 张，其中一组 evidence 表一条“后补”都没有）。
4. **纪律**：子代理不调用 `rm`，废弃文件在回报里列“待删除文件”，主执行方收尾统一清理。目标 60 分钟交回，90 分钟硬截断：超过 60 分钟未交的组，主执行方经子代理通信或后台任务机制催交已完成部分并列出未完成项（子代理不会自己按时交卷）。交卷前各组跑 `barking digest <期次> <组前缀> "关键词;别名" …` 生成本组索引。
5. **验收**：自述回报不算验收。每组交回后，主执行方查 `git status`、打开关键存档与截图，对高风险事实（价格、跑分、对比结论、标题所涉说法）回一手原文逐字核对。

## 5. 封面生图

默认按 `templates/codex-cover.md`：`barking cover-draw <期次>` 抽 A、B 两组画风，调用 Codex CLI 内置 `image_generation` 出 3:4 竖版候选；看板娘出镜时附 `-i common_images/mascot-reference.png`，抽到“角标”时不附，选定后用 `barking cover-badge` 叠 `common_images/profile_picture.png`。主执行方自带支持参考图的生图工具（如 Antigravity 的 `image-generator`）或本机没有 Codex 生图权限时，可用同一份提示词与硬性要求出图，照样逐字核对、查比例、与前 3 期对比（`barking cover-compare`），并在 `images/README.md` 封面节写明实际工具与模型。

## 6. 四个阶段，一阶段一个会话

一期的 token 成本约等于“调用次数 × 每次调用带的上下文”，后者随会话变长而涨（1208 期一个会话从选题跑到推送，2026-12-10 复盘）。所以一期分四个阶段，**每个阶段开一个新会话**：

- 新会话第一条命令：① 是 `barking dedup`（期次目录还不存在），其余阶段是 `barking status <期次>`。`status` 按文件、lint 结果与 git 状态列出各步完成情况、当前阶段与下一步命令；还在等别人交的步骤（取证未交齐的组）单列“等待中”，不当下一步；上一阶段的步骤做完时提示开新会话；还没人工确认的复核（`?` 项）一直列出，确认后才算上一阶段做完。
- 只读本阶段那一张卡片和它点名的文件，不回看上一个会话，不通读 `EDITORIAL.md`。
- 下个阶段要用的判断（选题拍板理由、待核实点、复核意见采纳与否）写进 `sources/README.md` 或 `sources/fact-check.md`，不只留在对话里。
- 谁开下一个会话：由编排会话开工的（例如 Develata 在另一个会话里说“跑今天的 AI 吠点”），编排方每个阶段开一个新会话，用下面的开场指令，等它回报、自己跑一遍 `barking status` 核对后再开下一个；不让一个会话从选题跑到推送。唯一的重叠是 ① 与 ②：① 派完工后留在原会话收卷与催交，第一组交回时编排方就开 ②，不等 ① 结束。没有编排方时，主执行方做完本阶段就停（① 派完工后照样留着收卷），回报里写“下一阶段：<阶段名>，新会话里说‘接着做 <MMDD> 期’”。
- 开场指令（编排方原样发，只换期号与阶段）：

  > 做 AI 吠点 <MMDD> 期的 <阶段名>。先跑 `barking status docs/<YYMM>/<MMDD>`（① 改跑 `barking dedup`），只读 `docs/workflow/harness.md` <卡片号> 与它点名的文件；做到本阶段出口就停。回报：出口条件逐条核对结果、写进 `sources/` 的待办、需要 Develata 定的事、下一阶段名。不做下一阶段的事。

- `barking status` 只看文件在不在，不判断复核意见是否已采纳（`?` 项要人工确认）；复核报告在本机 `$TMPDIR/barking-review/<MMDD>/`，换机器接手时以 `sources/README.md` 与 `fact-check.md` 的复核记录为准。

### 6.1 ① 选题与派工

- 读：`EDITORIAL.md`“选题”与“核验流程”第 1–2 步，本文件第 4 节。
- 做：`barking dedup "候选关键词;别名" …` 打印新期号（最新一期 + 1，不问 Develata、不按系统时钟），只列“已发过”“近 3 天速览已收”与往期标题里的命中行，不通读 `daily-scan.md`；这只是初筛，每个候选再用几个专名或数字 `rg` 往期 `sources/fact-check.md`，看是不是已经写过（“核验流程”第 1 步）。去重后列候选及各自吠点，Develata 拍板，拍板理由写进 `sources/README.md`；`opencli doctor` → `barking handoff` → 填“已知情况” → `--slices` → 按第 4 节派工。
- 出口：每组都有 `evidence-<组>.md`。派完工后本会话只负责收卷与催交（第 4 节第 4 条），不起草，也不等 ② 开始。到 90 分钟硬截断：交了部分的组照常交已完成部分；一点没交的组，由本会话写一份 `evidence-<组>.md` 说明未交付及本期打算（并入别组、移出本期或改成速览），记入 `sources/README.md`。全部组都没有可用证据时，停下来报告 Develata 重新选题，不开 ②。

### 6.2 ② 起草

- 开始时机：第一组交回就开（先到先写），不等最慢的组；其余组照常交到 ① 的会话，`status` 的“取证”这时仍是 ✗，照常起草已交回的组。
- 读：本期 `sources/evidence-*.md` 与 `sources/*-digest.md`；`EDITORIAL.md` 的“正文结构”“标题”“对比”“文风”“事实分级”与“核验流程”第 3–4 步。
- 做：每组交回，先按第 4 节第 5 条验收（这一步在本会话做）；组里没有 `*-digest.md` 的由本会话补跑 `barking digest`（组前缀小写）。只打开索引命中的存档核对原文，不通读全部存档；evidence 表里依据没被索引覆盖的行（索引无命中、索引只是一句说明、依据只有截图或 opencli JSON），打开该行所指原件核对；索引没命中不等于原文没有，写“原文没有”或“与说法不符”前对全文 `rg` 并打开原件。核对一批截图用 `barking sheet <输出.png> <图…>` 拼联系表一次读。产出 `sources/titles.md`、`doc_<MMDD>_publish.txt`、`sources/fact-check.md`、`sources/README.md`、`images/README.md`；送审前按“核验流程”第 4 步自查四类易错点。
- 出口：各组都已交回并验收（含 ① 在截断时写的未交付说明），`barking status` 的“取证”“存档索引”“起草”都为 ✓（草稿齐了而还有组没交时，`status` 会停在“取证”，不进 ③；验收是否做完工具判断不了，由本会话自己核对）。

### 6.3 ③ 复核与成图

- 读：本文件第 1–3 节；`EDITORIAL.md` 的“封面”“省流卡与批注截图”“速览”与“核验流程”第 4 步（读者稿检查）、第 5–6 步；`templates/cards/README.md`，`templates/codex-cover.md`。
- 做：
  1. **第一轮（正文定稿即开，并行）**：读者稿检查（`--style`；`--run` 成功时结果自动存 `sources/style-review.md`，补“采纳”节）与第一轮反向核验（`--reverse`，重点审正文与事实清单；默认范围里已起草的 `cards.toml` 一并在内）。同时可做：抽封面签、写 A/B 提示词、起草 `images/cards.toml`。
  2. **冻结**：两份都回来、BLOCKER 改完，标题与正文冻结。之后标题只为 BLOCKER 改（“封面”一节）；正文冻结是出图的基线，此后的修订按“核验流程”第 5 步处理。
  3. **冻结后出图**：生成封面候选，验收后复制到 `images/publish/00-cover.png`（速览专帖跳过生图，由 `barking card` 渲模板封面）。后补截图：把要配的图写成 `sources/shot-list.md`（每行：输出名、URL、`--find` 用的摘句、备注），派一个廉价子代理（Haiku）逐行 `barking shot page` → `blocks --find` → `block`，交回一张 `barking sheet` 联系表，主执行方读联系表验收。按摘句找不到块时先换 `--skip` / `--height` 重截（`blocks` 只查当前这一屏）；仍找不到再对照存档：存档有而现页没有，说明页面已改，当作核验信号记入 `fact-check.md`，不拿邻近段落凑图；`fetch` 存档仍是证据本身，截图只是配图。批注底图也用 `block` 直接出成 `images/<名>-raw.png`，带文字层；`barking card` 先查文字层，层里没有的引文（位图部分）才 OCR，所以 Tesseract 与语言包仍要装。
  4. `barking card <期次>` → 打开成图逐张自查。
  5. **第二轮（卡片渲染后）**：视觉复核（`--visual`）与一轮 `--reverse` 短审同时跑，短审重点是省流卡、速览与译注里的事实逐条对事实清单；也可以合并成一轮，此时复核提示词末尾须要求逐条对照事实清单核对这些卡片文字，报告分“事实核对”“视觉检查”两部分。只看版式的视觉复核不算这一轮事实核对。再往后的轮次按“核验流程”第 5 步的收敛规则。
  6. `barking lint <期次>`，0 个错误。
- 出口：lint 0 个错误；各轮复核的采纳结论都记进 `fact-check.md`，BLOCKER 改完（`status` 里的复核 `?` 项由主执行方确认）。

### 6.4 ④ 收尾

- 读：`docs/workflow/publish.md`。
- 做：先核对上一阶段的复核结论都已记入 `fact-check.md`（`status` 会列出未确认项）。`barking scan-rows <期次>` → 有主帖时手写 `daily-scan.md`“已发过”摘要替换 `待填`（速览专帖没有这一行）→ `barking ship <期次>` 预演 → `barking ship <期次> --go`（publish-check、三批提交、上传、推送并核对）→ 按 publish.md 第 6 步回报。
- 出口：`ship --go` 回执显示提交、上传与推送都成功；`barking status` 显示“没有未做的步骤”（复核仍显示 `?` 属正常，结论以 `fact-check.md` 为准）。
