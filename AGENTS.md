# AI 吠点仓库约定

选题、正文结构、事实分级、核验流程与纠错见 `EDITORIAL.md`；多 agent 编排、四家模型家族互斥与复核运行时见 `docs/workflow/harness.md`；主机差异见 `docs/workflow/hosts.md`；终审提交、上传与推送见 `docs/workflow/publish.md`。本文件管仓库级交付格式与开工入口，适用于任何接手的主执行方 agent（Claude Code、Codex、Antigravity、Qoder、WorkBuddy 等）。

## 快速开工入口（任意 Agent 跑通全流程）

1. **先读规范**：`EDITORIAL.md`（必读：定位、正文结构、标题、对比、文风、封面、卡片、速览、事实分级、核验流程）与 `docs/workflow/harness.md`（角色划分、GPT/Claude/Gemini/DeepSeek 跨家族复核表、派工与生图运行时）。
2. **确认环境**：本仓库机械工具统一通过 `barking` 运行（`cargo run --release --manifest-path tools/barking/Cargo.toml -- <子命令>`）；Windows / Linux / macOS 的依赖与路径差异见 `docs/workflow/hosts.md`。不带参数运行 `barking` 可看全部子命令。
3. **标准制作闭环**（新会话接手某期时先跑 `barking status <期次目录>` 看走到哪一步；按阶段切会话见 `docs/workflow/harness.md` 6.1）：定新期号与选题去重（`barking dedup "关键词;别名" …` 打印新期号并只列命中的往期行，不通读 `daily-scan.md`）→ `opencli doctor` 与 `barking handoff` 分组取证（`fetch`/`shot`/`html2txt`/`heat`/`opencli`）→ 抽查一手来源并起草 `doc_<MMDD>_publish.txt`、`sources/titles.md`、`sources/fact-check.md` → 异家族读者稿检查（`templates/style-review.md`）+ 第一轮反向核验（`barking review --reverse --reviewer <异家族>`）→ 封面抽签生图（`barking cover-draw` + `templates/codex-cover.md`）与卡片渲染（`barking card`）→ 异家族视觉复核（`barking review --visual --reviewer <异家族>`）+ 补审 → `barking lint`（0 错误）→ `barking scan-rows`（补写摘要）→ `barking ship <期次目录>`（先预演，再加 `--go`：当期外提交门禁、publish-check、三批提交、上传、推送并核对）。详细步骤与降级规则见 `docs/workflow/harness.md` 第 6 节与 `docs/workflow/publish.md`。

## 交付与归档约定

- 仓库结构：每期一个目录 `docs/<YYMM>/<MMDD>/`（正文、`images/`、`sources/`），按月份归档，如 `docs/2609/0928/`；流程文档放 `docs/workflow/`。根目录只放 `README.md`、规范、`daily-scan.md`、`.env.example`、`.agents/`（跨 agent 技能入口 `.agents/skills/ai-barking-workflow/SKILL.md`）、`brand/`、`common_images/`（跨期通用图片，如头像 PNG 原图）、`templates/`、`tools/` 与 `.handoff/`（历史派工及交接），保持整洁。`daily-scan.md` 是定时检索任务读取的 prompt，不要移动或改名。新一期期号 = 仓库里最新一期 + 1（1012→1013；跨月 1031→1101，目录随之进 `docs/2611/`；2026-10-13 起 Develata 决定），开工时直接定，不问 Develata，也不按系统时钟或北京时间推算。改过期号时，历史日志与派工单里的旧路径不动，在 `sources/README.md` 注明；OpenList 按期号存路径且上传账号不能移动或删除，先传到新路径，旧路径请 Develata 清理。
- 内容面向小红书、抖音（2026-09-28 起不再运营微博；2026-12-06 起微信公众号已注销，Develata 决定），默认维护一份统一正文。
- 正文与图片分开交付：发布正文应能直接复制，图片作为独立素材保存在对应期次的 images/ 中（自 1002 期起图片只存本地与网盘，不入库）。
- 可复制正文默认保存为 `<稿件名>_publish.txt`，不包含 Markdown 标题、加粗、链接语法等排版标记；标题与正文用纯文本表达。不要再生成 `with_images` 插图副本作为发布稿。
- 发布正文不使用 Markdown 图片引用、本地图片路径或编辑占位符，也不依赖图片出现在某一段落中才能理解。
- 配图顺序、对应正文段落、图注、来源及核验备注单独记录在配图说明中，不混入可复制正文。
- 配图说明默认放在期次的 `images/README.md`，分正式配图与备用图并给出明确上传顺序；文件名发布前可随上传顺序重新编号，发布后冻结，不因平台复制同一套素材。1029 期起正式配图放 `images/publish/`，按上传顺序编号：`00-cover.png`、`01-tldr.png`、`02-roundup.png`，之后每个主帖依次 `NN-event-K.png`、`NN-bark-K.png`、该帖批注图 `NN-简短英文名.png`（NN 从 03 连续，K 为主帖序号，由 `barking card` 按 `cards.toml` 定）；速览专帖只有 `00-cover.png`、`01-roundup.png`。取证截图、批注底图 `images/简短英文名-raw.png`、备用图、`cards.toml` 与 `README.md` 留在 `images/`。完整规则与 1205 期以前的历史命名（横版封面、平铺命名、“公众号不插”）见 `docs/workflow/images.md`，旧期次不回改。
- 正文不写文末来源行，只按事实分级在句中署名；完整来源链接、截图日期、测试条件及待核验问题放在内部说明或 `sources/` 中。未核实的内容不得标为已核实。
- 图文分离平台按配图说明上传图片；支持正文插图的平台可按段落对应关系手动排版。不要默认平台能渲染 Markdown。
- 不生成 ZIP 等打包副本，除非用户明确要求。
- 默认交付正文文件、图片目录和配图说明的本地链接；不为方便下载另做压缩包或重复目录。
- 保留用户原稿；内部稿和核验记录可以使用 Markdown。调整交付格式不等于授权重写正文事实或结论。
- 公开归档范围见 `README.md`：草稿、核验笔记、派工与原始采集可以公开，但须与发布正文及已核验事实区分。自 1002 期起图片与 `sources/` 中的 PDF、HTML、文档、图片和音视频原件不入库，只入库文字，原件存 OpenList，`sources/offsite.tsv` 记大小与 SHA-256（分工见 `docs/workflow/publish.md`）。凭据、浏览器会话、缓存与构建产物不上传。各平台运营数据不入本仓库，另存私有账本（位置问 Develata）；判断时按本号自己的趋势。
- 提交约定：交付终审时不等“已发布”，按 `docs/workflow/publish.md` 补发布标记、检查、三批提交（①仓库层 ②取证存档 ③本期成品，提交信息以 `<MMDD>：` 开头）、上传原件并推送，一条命令是 `barking ship <期次目录>`（先预演，再加 `--go`）。当期三批、终审改动与发布后修订的提交是长期推送授权；`origin/main..HEAD` 里有当期以外的提交先问；打标签、改写已推送历史需当次明确授权。三批的精确内容与超 1 MB 文件的处理见 `docs/workflow/publish.md`“提交约定”。
