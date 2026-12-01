# AI 吠点仓库约定

选题、正文结构、事实分级、核验流程与纠错见 `EDITORIAL.md`；多 agent 编排、四家模型家族互斥与复核运行时见 `docs/workflow/harness.md`；主机差异见 `docs/workflow/hosts.md`；终审提交、上传与推送见 `docs/workflow/publish.md`。本文件管仓库级交付格式与开工入口，适用于任何接手的主执行方 agent（Claude Code、Codex、Antigravity、Qoder、WorkBuddy 等）。

## 快速开工入口（任意 Agent 跑通全流程）

1. **先读规范**：`EDITORIAL.md`（必读：定位、正文结构、标题、对比、文风、封面、卡片、速览、事实分级、核验流程）与 `docs/workflow/harness.md`（角色划分、GPT/Claude/Gemini/DeepSeek 跨家族复核表、派工与生图运行时）。
2. **确认环境**：本仓库机械工具统一通过 `barking` 运行（`cargo run --release --manifest-path tools/barking/Cargo.toml -- <子命令>`）；Windows / Linux / macOS 的依赖与路径差异见 `docs/workflow/hosts.md`。不带参数运行 `barking` 可看全部子命令。
3. **标准制作闭环**：定新期号（最新期号 `+1`）与选题去重（对照 `daily-scan.md`）→ `opencli doctor` 与 `barking handoff` 分组取证（`fetch`/`shot`/`html2txt`/`heat`/`opencli`）→ 抽查一手来源并起草 `doc_<MMDD>_publish.txt`、`sources/titles.md`、`sources/fact-check.md` → 异家族读者稿检查（`templates/style-review.md`）+ 第一轮反向核验（`barking review --reverse --reviewer <异家族>`）→ 封面抽签生图（`barking cover-draw` + `templates/codex-cover.md`）与卡片渲染（`barking card`）→ 异家族视觉复核（`barking review --visual --reviewer <异家族>`）+ 补审 → `barking lint`（0 错误）→ `barking scan-rows`（补写摘要）→ `barking publish-check` → `barking stage` 分三批提交 → `barking offsite --upload` → `git push`。详细步骤与降级规则见 `docs/workflow/harness.md` 第 6 节与 `docs/workflow/publish.md`。

## 交付与归档约定

- 仓库结构：每期一个目录 `docs/<YYMM>/<MMDD>/`（正文、`images/`、`sources/`），按月份归档，如 `docs/2609/0928/`；流程文档放 `docs/workflow/`。根目录只放 `README.md`、规范、`daily-scan.md`、`.env.example`、`.agents/`（跨 agent 技能入口 `.agents/skills/ai-barking-workflow/SKILL.md`）、`brand/`、`common_images/`（跨期通用图片，如头像 PNG 原图）、`templates/`、`tools/` 与 `.handoff/`（历史派工及交接），保持整洁。`daily-scan.md` 是定时检索任务读取的 prompt，不要移动或改名。新一期期号 = 仓库里最新一期 + 1（1012→1013；跨月 1031→1101，目录随之进 `docs/2611/`；2026-10-13 起 Develata 决定），开工时直接定，不问 Develata，也不按系统时钟或北京时间推算。改过期号时，历史日志与派工单里的旧路径不动，在 `sources/README.md` 注明；OpenList 按期号存路径且上传账号不能移动或删除，先传到新路径，旧路径请 Develata 清理。
- 内容面向小红书、抖音、微信公众号（2026-09-28 起不再运营微博），默认维护一份统一正文。
- 正文与图片分开交付：发布正文应能直接复制，图片作为独立素材保存在对应期次的 images/ 中（自 1002 期起图片只存本地与网盘，不入库）。
- 可复制正文默认保存为 `<稿件名>_publish.txt`，不包含 Markdown 标题、加粗、链接语法等排版标记；标题与正文用纯文本表达。不要再生成 `with_images` 插图副本作为发布稿。
- 发布正文不使用 Markdown 图片引用、本地图片路径或编辑占位符，也不依赖图片出现在某一段落中才能理解。
- 配图顺序、对应正文段落、图注、来源及核验备注单独记录在配图说明中，不混入可复制正文。
- 配图说明默认放在对应期次的 `images/README.md`，区分正式配图与备用图，并给出明确上传顺序。图片文件名保持稳定（发布前可随上传顺序重新编号，发布后冻结），不因平台不同复制同一套素材。1029 期起（2026-10-29，Develata 决定）正式配图单独放在 `images/publish/`，按上传顺序编号，上传时全选该文件夹、按名称排序即上传顺序：`00-cover.png`、`00-cover-wide.png`（封面，生图后由主执行方复制进来；速览专帖的模板封面由 `barking card` 直接写到这里）、`01-tldr.png`、`02-roundup.png`，之后按主帖顺序，每个主帖依次 `NN-event-K.png`、`NN-bark-K.png`、该主帖的批注图 `NN-简短英文名.png`（NN 两位，从 03 连续往下；K 为主帖序号；序号由 `barking card` 按 `cards.toml` 里 `[[annot]]` 的 `post` 与先后定，`out` 只写不带序号的名字）；速览专帖只有 `00-cover.png`、`00-cover-wide.png`、`01-roundup.png`。取证截图（各组编号区间照旧）、批注底图（`images/简短英文名-raw.png`，不带序号，列入备用图）、备用图、`cards.toml` 与 `README.md` 留在 `images/`；配图说明“正式配图”表逐行列 `publish/NN-….png`。1028 及更早期次沿用下面 `images/` 下的平铺命名，不回改。2026-10-02 起：省流卡命名 `00-tldr.png`，列在正式配图第 1 行（封面之后）；2026-10-04 起速览聚合图命名 `00-roundup.png`，列第 2 行（速览专帖没有省流卡，列第 1 行，其模板封面同样命名 `00-cover.png`、`00-cover-wide.png`）；2026-10-28 起吠点卡命名 `00-bark-N.png`（N 为主帖序号），2026-10-29 起每个主帖另有事件卡 `00-event-N.png`，其后按主帖顺序，每个主帖先列事件卡、再列吠点卡、再列它的批注截图，事件卡与吠点卡两行都注明“公众号不插”；批注截图用 `NN-简短英文名.png` 作正式配图，其原始裁切图命名 `NN-简短英文名-raw.png`，列入备用图（用途写“批注底图”），随备用图存 OpenList。
- 正文不写文末来源行，只按事实分级在句中署名；完整来源链接、截图日期、测试条件及待核验问题放在内部说明或 `sources/` 中。未核实的内容不得标为已核实。
- 图文分离平台按配图说明上传图片；支持正文插图的平台可按段落对应关系手动排版。不要默认平台能渲染 Markdown。
- 不生成 ZIP 等打包副本，除非用户明确要求。
- 默认交付正文文件、图片目录和配图说明的本地链接；不为方便下载另做压缩包或重复目录。
- 保留用户原稿；内部稿和核验记录可以使用 Markdown。调整交付格式不等于授权重写正文事实或结论。
- 公开归档范围见 `README.md`。本仓库同时保存完整工作材料与 Git 历史；草稿、核验笔记、派工与原始采集可以公开，但须与发布正文及已核验事实区分。自 1002 期起，`images/` 下（含 1029 期起的 `images/publish/`）的全部图片（封面、省流卡、批注截图、备用图）与 `sources/` 中的 PDF、WPS/DOC 文档、HTML、图片和音视频原件都不入库，只入库文字，存 OpenList（0924–1001 期原先已入库的这类文件，已于 2026-10-02 补传网盘并改写历史移出），`sources/offsite.tsv` 记其大小与 SHA-256，分工见 `docs/workflow/publish.md`。凭据、浏览器会话状态、缓存和构建产物不上传；`.gitignore` 不能排除已有提交中的文件。各平台运营数据（播放、完播、点赞、收藏、转发、涨粉等）也不入本仓库，另存私有账本（2026-10-02 起，位置问 Develata）；Develata 贴来数据时，按本号自己的趋势判断，不按平台给的同类中位数。
- 提交约定（2026-10-31 起，Develata 决定）：交付 Develata 终审时，主执行方不等“已发布”，直接按 `docs/workflow/publish.md` 补发布标记、检查、提交、上传原件并推送（2026-11-04 起，Develata 决定：不再等“已发布”才推送）。每期新增内容按三批、依序提交，提交信息以期次 `<MMDD>：` 开头；分批清单与建议提交信息由 `barking stage <期次目录>` 生成，`--batch N --add` 只暂存该批的精确路径，提交仍由主执行方执行。①仓库层：根目录 `README.md` 期次索引、`daily-scan.md` 的“已发过”与“近 3 天速览已收”、`.handoff/` 派工单；②取证存档：`sources/` 下除下面第③批所列之外的全部入库文件（文本存档、社交采样、抓取脚本、辅助记录、`offsite.tsv`）；③本期成品：`doc_<MMDD>_publish.txt`、`images/README.md` 与 `images/cards.toml`（图片本身不入库）以及 `sources/` 下的 `README.md`、`fact-check.md`、`evidence.md`、`capture-log.md`、`titles.md`（标题候选）、`style-review.md`（读者稿检查）。取证存档先于成品提交，因为成品引用它。提交前先看有无单个超过 1 MB 的文件（入库的历史无法靠 `.gitignore` 撤回）：由 HTML/PDF 原件转出的文本、正文没用到的原始采样（JSON 等），只要正文引用的句子已摘进 `evidence*.md`，默认不入库，收尾时删掉，原件照常传 OpenList，并在 `sources/README.md` 记一笔（1125 期 Develata 即如此决定）；只有正文依据只在这份文件里、摘不出来时才问。当期没有新增取证存档时，第②批省略。终审改动与发布后的标题、文字或配图修订，各自单独小提交（改了图就重跑上传）。当期三批、终审改动与发布后修订的提交是长期推送授权（2026-11-04 起），提交后直接推送；推送前 `origin/main..HEAD` 里若有当期以外的提交（如规范改动），先问。打标签、改写已推送的历史仍需当次明确授权。
