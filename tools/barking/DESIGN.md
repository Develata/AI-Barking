# barking 新子命令设计（2026-10-10）

仓库：`E:\gitclone\AI-Barking`（2026-11-01 起主力主机为 Linux：`/home/develata/gitclone/AI-Barking`，差异见 `docs/workflow/hosts.md`；主工作树，只读参考；你的工作树路径见派工消息）。crate：`tools/barking`（Rust 2024，`cargo build --release`）。
背景：每期制作流程见 `AGENTS.md`、`EDITORIAL.md`、`docs/workflow/publish.md`、`templates/`。这些命令把其中**纯机械**的步骤收进 `barking`；编辑判断（已发过摘要、封面挑选、取证内容）不自动化。

固定网页的自动化验收入口见[网页取证验收](tests/README.md)。用合成期次检查抓取、摘要、截图、文字层和联系表。

## 共享约定（所有模块必须遵守）

- 每个子命令一个模块 `src/<name>.rs`，入口 `pub fn run(args: &[String]) -> ExitCode`；用法错误退出码 2 并打印用法；失败 1；成功 0。内部函数返回 `Result<T, String>`，错误信息中文、可直接读；代码注释英文，风格对齐现有 `card.rs` / `offsite.rs` / `lint.rs`（doc comment 写 why，不写 what）。
- 在 `src/main.rs` 的 `match` 里加一条分支，在 `USAGE` 里加一行（中文，与现有行对齐）。整合时主会话会重新合并 main.rs，所以 main.rs 的改动只允许这两处。
- 共享辅助（已存在，直接用，不要重复实现）：
  - `crate::repo::Issue::resolve(&Path)` → `Issue { root, dir, yymm, mmdd }`，方法 `rel()`（`docs/2610/1008`）、`key()`、`date()`（`Date`）、`images()`、`sources()`、`publish_txt()`、`title()`、`Issue::all(root)`。
  - `crate::repo::Date`（`new`、`from_mmdd(year, "1008")`、`days()`、`from_days()`、`plus_days(n)`、`mmdd()`、`yymm()`、`iso()`）；`crate::repo::beijing_now()`（`2026-10-10T12:34:56+08:00`）、`beijing_today()`；`crate::repo::git(root, &[..]) -> Result<String>`；`crate::repo::git_status(root) -> Vec<(XY, path)>`；`crate::repo::human_size(bytes)`。
  - `crate::card::{repo_root(dir), find_chrome(), chrome_cmd(chrome, work, (w,h)), file_url(path), png_size(path), run_ocr(raw, width, lang, work) -> Vec<Word>, Word{text,left,top,right,bottom,conf,line}, load_spec(images) -> Option<Spec>, Spec{kind, date, tldr, roundup, event, bark, annot}, Spec::outputs(), Spec::items(), Spec::event_outputs(), Spec::bark_outputs(), Spec::main_entries(), Spec::other_entries(), Kind}`。1029 期起（`card::PUBLISH_FROM`）`Spec.publish` 为真：输出名带 `publish/` 前缀与按上传顺序编的序号（`Spec::items()` 给全集：两张封面在最前，`Job::Picked` 表示生图后复制进来、不由 card 渲染；`outputs()` 只含 card 渲染的那部分），批注图的 `out` 是不带序号的短名、`post` 指所属主帖，底图 `images/<out>-raw.png`（`Spec::raw_file`）；1028 及更早期次保持平铺旧名，`load_spec` 按期次目录的日期定版（`card::publish_era`）。
  - `crate::offsite::{process(root, dir, upload, jobs, &mut client) -> Result<usize>, ignored_files(root, yymm, mmdd) -> Vec<Entry{rel,abs,size,sha256}>, git_ls_files(root, flags, pathspec), write_if_changed(path, text, what), parse_manifest(text) -> Vec<(path, size, sha)>, MANIFEST}`。
  - `crate::config`：`get(key)` 取机器键（命令行参数由调用方先处理，其后依次是环境变量、`.env`、`barking.toml` 的 `[machine]`），`for_dir(dir)` / `current()` 取整份配置（`lookup(key)` 同时给出来源层、`template(rel)` 读模板、`name()` 程序名），`scratch(what)` 给 `$TMPDIR/<程序名>-<what>`，`find_root(dir)` 找仓库根（含 `barking.toml` 或 `EDITORIAL.md` 的最近上级）。不要再直接读 `std::env::var("BARKING_…")`、自己解析 `.env` 或 `include_str!` 模板。
  - `crate::lint::{lint_issue(dir) -> Vec<Finding{level,path,line,msg}>, Level, normalize(raw), char_count, blocked_platforms(line)}`。
- 依赖：不新增 crate（`png`、`serde`、`serde_json`、`sha2`、`toml`、`ureq` 已在 Cargo.toml）。外部程序通过 `std::process::Command` 调用：`git`、`oxipng`、`tesseract`、`ffmpeg`、Chrome（`find_chrome`）、poppler（`pdftoppm`/`pdftotext`，优先环境变量 `BARKING_POPPLER` 指定的目录，其次 `~/scoop/apps/poppler/current/bin`，最后 PATH；Git Bash 的 PATH 上有 xpdf 旧版 `pdftotext`，没有 `-bbox-layout`，所以必须按这个顺序找）、`wsl`。
- 文件写入：仓库里的 markdown 都是 LF 结尾；写回时保持 LF，不要引入 CRLF。写文件前比较内容，未变就不写（可用 `offsite::write_if_changed`）。
- 时间戳一律 `repo::beijing_now()`。
- 不 commit、不 push、不改 `docs/` 下已有期次文件（除非该子命令的职责就是改它，且在 `--dry-run` 下不写）。你的工作树里没有图片文件（`.gitignore` 排除）；测试需要图片时，从主工作树 `E:\gitclone\AI-Barking\docs\2610\1009\images\`、`E:\gitclone\AI-Barking\docs\2610\1007\images\` 只读取用，输出写到自己的临时目录（`std::env::temp_dir()/barking-<name>/…`）。
- 质量门槛：`cargo fmt`、`cargo build --release` 无 warning、`cargo clippy --release --all-targets -- -D warnings` 通过、`cargo test --release` 通过；纯逻辑（解析、分区、日期、表格改写）写单元测试；对真实期次目录跑一遍并把实际命令与输出记在回报里。
- 退出前：`git status --short` 只应有你的新模块、main.rs 的两处改动、以及你新增的模板文件。

## 0. 配置分层（`config.rs`，2026-12-09 起）

为账号矩阵准备：同一个引擎服务多个内容仓库，各仓库的差异写成数据，不写成代码分支或命令行开关。

- **两类设置分开**。机器键（程序路径、凭据、执行方家族、OpenList 根目录等）按“命令行参数 > 进程环境变量 > 仓库根 `.env` > `barking.toml` 的 `[machine]` > 内置默认”取值，空值视为未设（命令行的 `--executor=` 等空值也一样）。仓库根是最近的、带 `.git` 且有 `barking.toml` 或 `EDITORIAL.md` 的上级目录，子目录里的 `barking.toml` 不算；整条路径上都没有 `.git` 时（测试、临时副本）取最近的有这两个文件之一的目录。带期次目录的 `review`、`status`、`ship`、`offsite` 用期次所在仓库的配置。编辑规则只写在入库的 `barking.toml`（`[lint]`、`[cards]` 等节随规则从代码里抽出来逐步加入），环境变量与 `.env` 不能覆盖规则：定时任务换一台机器跑，套用的仍是仓库里审过的那套。
- **没有 `barking.toml` 就是 AI-Barking 自己的默认行为**；文件里有拼错的节名或键名（含 `[machine]` 里的未知键）直接报错，不会悄悄退回默认规则。`.env` 或 `barking.toml` 不存在与读不了分开处理：读不了是错误。仓库外读机器键只看进程环境变量。`.git` 若是文件，须指向有效的工作树；仓库根的 `barking.toml` 是悬空链接时报错，不算仓库外。
- **已提交的 `barking.toml` 不能悄悄消失**：HEAD 里有它而工作区缺失或改过时，除只读命令（`lint`、`status`、`doctor`、`card --check`、`timing show`、`timing --limits`、帮助）外一律拒绝，只读命令打印警告。从未提交过它的仓库不受此限：未提交的文件照样生效（`publish-check`、`ship` 除外，见 `[publish]`）。
- **键名与环境变量同名**（`BARKING_CHROME`、`OPENLIST_ROOT`）。`[app] env_prefix = "RADAR"` 时，`BARKING_X` 在每一层都先找 `RADAR_X`、再找 `BARKING_X`。
- **模板运行时读取**：`[templates] dir`（默认 `templates/`）下的 `cards/*.html`、`reverse-review.md`、`style-review.md`、`cards/visual-review.md`、`handoff-evidence.md`。缺哪个，用到它的命令就报错并给出路径，不会退回 AI-Barking 的模板。`[app] name` 须是单个路径段；模板目录与模板文件不得越出仓库根（含符号链接）。卡片模板按原始字节使用，提示词与派工模板仍把 CRLF 归一。
- **`.env` 语法**：`KEY=VALUE`，可带 `export ` 前缀与一对引号，`#` 注释；不展开 `$VAR`，不执行任何内容。值从不打印，`barking doctor` 只报每个必填键来自哪一层。
- `barking.toml` 例：

```toml
[app]
name = "ai4edu-radar"      # 帮助文本与临时目录前缀
env_prefix = "RADAR"       # RADAR_CHROME 优先于 BARKING_CHROME

[templates]
dir = "templates"

[machine]                  # 本仓库的机器键默认值（最低一层），凭据不要写在这里
OPENLIST_ROOT = "/ai4edu-radar"
```

- **`[lint]`**（`barking lint` 的正文规则；只写与 AI-Barking 不同的键，其余沿用 EDITORIAL.md 的值）：

| 键 | 默认 | 说明 |
|---|---|---|
| `title_max` | 20 | 标题字数上限（逐字符计，空格标点都算） |
| `total_max` | 1000 | 全文字数上限；0 为不限 |
| `opening` | AI-Barking 固定开场 | 标题后第一行；空字符串为不要求 |
| `slogan` | AI-Barking Slogan | 1217 及更早期次为最后一行，1218 期起其后须跟一行 5 个以单空格隔开的 `#` 标签（该行免查行首 `#` 与中英文空格，照常计入字数并查平台名）；改用别的 Slogan 或 `annot_post = "roundup"` 的仓库仍要求 Slogan 为最后一行；空字符串为不要求 |
| `tldr_prefix` | `省流：` | 1217 及更早的主帖必有以此开头的一段，1218 期起可有可无，改为要求固定开场后有开头一句，写了省流则须在第一个主帖之前；改用别的前缀或 `annot_post = "roundup"` 的仓库始终按必填；空字符串为不要求 |
| `banned` | 5 句套话 | 出现即错误 |
| `placeholders` | `TODO` 等 6 个 | 编辑占位符，出现即错误 |
| `style` | true | 标题与文风警告（品牌大小写、通稿词、告诫式套话） |
| `bark_points` / `bark_max` | true / 3 | 每段“吠点：”至多几条 |
| `cover_ledger` | true | `images/README.md` 须有 `封面抽签：` 行 |
| `blocked_platforms` | true | 正文不点名境内无法访问的平台 |
| `numbers_in_fact_check` | true | 正文数字应在 `sources/fact-check.md` 出现（警告） |
| `visual_review_record` | true | 事实清单须记“视觉复核”（警告） |

  AI-Barking 按期次日期分段的历史规则（2026-10-02 新格式、1029 起 `images/publish/` 等）仍在代码里，按期号生效；新仓库的期号都晚于这些日期，自然套用现行规则。配图与卡片的要求（哪类帖子要哪些卡）由下面的 `[cards]` 决定。

- **`[cards]`**（卡种与版式；`barking card`、`lint`、`status`、`review --visual` 都按它推出应有的图；默认值就是 AI-Barking 的版式，只写不同的键）：

| 键 | 默认 | 说明 |
|---|---|---|
| `cover` | `"picked"` | `picked`：主帖封面生图后放进来，速览专帖由模板渲染；`none`：没有封面，`publish/` 里的 `00-cover*` 按未知文件处理 |
| `tldr` | 按期号（1217 及以前 true，1218 起 false） | 省流卡；写了这个键就对所有期次生效 |
| `roundup` | true | 速览聚合图 |
| `roundup_min` / `roundup_max` | 按期号（5，1116 起 7）/ 10 | 速览条数；写了 `roundup_min`（大于 0）后空速览也报错 |
| `post_cards` | 按期号（1217 及以前 `["event", "bark"]`，1218 起 `["bark", "event"]`） | 每个主帖的卡片及其上传顺序；`[]` 为都不做；写了这个键就对所有期次生效 |
| `annot_post` | `"main"` | `[[annot]] post` 数的是主帖（`main`）还是速览条目（`roundup`，一条新闻一页，页内须有 `title`、`source`，`date` 不可为空） |
| `entry_pages` | 不限 | 每条速览要几张截图页 `[最少, 最多]`，只用于 `annot_post = "roundup"` |
| `gloss_only` | false | 允许 note 只有 `gloss`（不写 `quote`、`rects`，不画高亮与编号）；打开后 `gloss` 不可为空 |
| `theme` | 无 | 模板目录下的 CSS 文件，填进各卡片模板的 `{{THEME}}` |
| `roundup_item` | 内置行 | 模板目录下一条速览行的 HTML，占位符 `{{TONE}}`（1–4 循环）、`{{NN}}`、`{{TAG}}`、`{{TEXT}}` |

  1218 期起（`card::BARK_FIRST_FROM`，由 `CardRules::dated` 统一套用，`card` 与 `lint` 共用）主帖期停用省流卡、吠点卡在前；速览聚合图 1218–1220 期排在上传顺序最后，1221 期起（`card::ROUNDUP_FIRST_FROM`）紧跟封面，主帖条目标“详见后页”（此前为“详见前页”）。1218 期起 `lint` 另查主帖 tag 不重复、速览短标题没有取自别的主帖小节、“正式配图”没有 cards.toml 之外的图，`review --visual` 默认不附文字卡。`annot_post = "roundup"` 的仓库没有主帖，不受影响；速览专帖的速览图仍紧跟封面。

  速览模板另有 `{{COUNT}}`；`annot_post = "roundup"` 时批注图模板另有 `{{TONE}}`、`{{CATEGORY}}`（该条的 tag）、`{{INDEX}}`（`NEWS 02`，两页时 `NEWS 02 · 1/2`）。互相矛盾的组合（如 `annot_post = "roundup"` 同时有 `post_cards`）加载时报错。版式里没有的卡种，cards.toml 里写了条目也报错。输出尺寸（1080×1440）与起始序号（01）两个现有仓库一致，没有做成键。

  AI4Edu Radar 的版式：

```toml
[cards]
cover = "none"
tldr = false
post_cards = []
annot_post = "roundup"
roundup_min = 1
roundup_max = 7
entry_pages = [1, 2]
gloss_only = true
theme = "cards/radar.css"
roundup_item = "cards/roundup-item.html"
```

- **`[offsite]`**（归档去向与“已备份”的含义；默认全关，即 AI-Barking 的行为。这些是规则，环境变量与 `.env` 改不动）：

| 键 | 默认 | 说明 |
|---|---|---|
| `pinned_root` | 空 | 唯一允许写入的归档目录。设了以后：`OPENLIST_ROOT` 须与它一致；`OPENLIST_URL` 须为 HTTPS；不跟随重定向；登录后用 `/api/me` 核对账号基本路径——须是 `/`、该目录，或本机键 `OPENLIST_ACCOUNT_BASE_PATH` 指明的路径 |
| `foreign_dirs` | `[]` | 账号基本路径里不许出现的目录名（不分大小写）：别的项目的归档 |
| `verified_manifest` | false | `sources/offsite.tsv` 只在全部上传并核对后写，首行 `# openlist: size-verified`；只列清单时写 `sources/offsite-local.tsv`（应在 `.gitignore`）；远端大小一致、但本地指纹与上次核对不同的文件重传；上传前文件变了则报错。不能与 `[publish] steps` 的 `offsite` 同用 |
| `materials_only` | false | 只归档 `images/` 下的图片与 `sources/` 下的图片、文档、网页、音视频；隐藏文件与控制字符文件名跳过，符号链接拒绝；也不附传发布正文 |

  任何仓库的 `offsite --upload`（含 `ship`）在写清单和发请求之前拒绝：凭据或会话状态类文件名、含反斜杠的文件名、旧 `offsite.tsv` 有而本地没有的条目。一次传多期时，先查完全部期次、列完全部远端目录，任何一处不过就什么都不写、不传。只列清单（不带 `--upload`）只检查旧清单能读、文件名记得下。规则与账号取期次所在仓库的配置，与启动目录无关。
  `offsite --upload`（含 `ship`）另把 `doc_<MMDD>_publish.txt` 传到期次目录下：它的存档是 Git，所以不进 `offsite.tsv`；每次都重传，因为汉字换汉字大小不变，按大小判重会漏。`--text-only` 只传正文，不枚举原件、不读写清单，原件不在本机的旧期次也能用。
  清单严格解析：`#` 行与空行之外每行须是“路径、字节数、64 位 SHA-256”三栏，坏行报错，不会在重写时丢掉；含制表符或换行的文件名拒绝；以 `#` 开头的文件名也拒绝（会被读成注释），旧清单里形如数据行的 `#` 行报错；清单先写同目录新建的独占临时文件再改名替换，不复用已存在的同名文件。不加锁：同一仓库上并发运行 `offsite`、`ship`、`publish-check` 不受支持。
  远端错误只报归类文字（HTTP 状态、接口 code、超时等），不回显服务器返回的内容与请求库的错误文本；目录按归档根下的相对路径打印。列目录要求 HTTP 成功、条目带名称、类型与大小；只有接口 code 为 500 且明确回 `object not found` 才当作新目录（OpenList `fs/list` 的写法），同样字样配其它 code 或缺 code 都中止上传。上传前还在期次目录（或 `sources/`）试建临时文件，写不进就不传；同一期次在一次命令里给两遍只传一遍；一次传多期时先离线读完全部仓库的账号设置，再登录第一个。
  固定归档根按账号基本路径换算：基本路径是固定根的前几段时去掉这几段（`/team` + `/team/radar` → `/radar`）；本机用 `OPENLIST_ACCOUNT_BASE_PATH` 指明的其它基本路径视为固定根的上级目录；位于固定根之内的基本路径拒绝。
  `barking offsite --check-remote`（任何仓库可用）：登录并列一次归档目录，不上传、不写文件。

- **`[publish]`**：`steps` 是 `publish-check` 依次执行、遇错即停的步骤，默认 `["lint", "markers", "oxipng", "offsite", "size", "identity", "secrets"]`；另有 `"outputs"`（卡片配置检查、标题不超过 `[lint] title_max`、`sources/fact-check.md` 非空、底图可读、成图 1080×1440、`images/publish/` 没有多余 PNG）。步骤里缺 `lint`、`markers`、`offsite`、`size`、`identity`、`secrets` 任一项时 `ship` 拒绝运行（它靠这些门禁提交、上传与推送）；`verified_manifest` 与 `offsite` 步骤互斥，所以那样的仓库用不了 `ship`。`publish-check` 与 `ship` 要求 `barking.toml`（若有）已提交且无改动。`outputs` 按交付清单逐张完整解码：渲染卡 1080×1440，人工竖版封面 3:4，旧期次的横版封面只解码。身份命中只报模式序号与 handle 序号，文件名里的命中部分显示为 `***`（检测与打码用同一套逐字符小写匹配）。`ship` 预演不写任何文件（仓库外的身份 handle 缓存也只读不存，过期的 handle 仍会联网查询）、不 `git fetch`，并把 `--go` 会写出的 `offsite.tsv` 在内存里交给身份检查；先离线读归档账号设置。`ship --go` 在 fetch 与任何写入、提交之前登录 OpenList 并列出本期的远端目录（只读）。`barking.toml` 必须是普通文件（链接拒绝、不读取）；是否改动按与 HEAD 里内容的比较判断（不受 `assume-unchanged` 影响，换行折叠后比较）。`stage` 也先过这道检查。`scan_rows = "tables"`（默认，写 README 与 daily-scan 的行）或 `"print"`（只打印速览条目作去重索引）。
- **`[review]`**：`visual_sections` 是视觉复核提示词里引用的 EDITORIAL.md 小节，默认 `["省流卡与批注截图", "速览"]`。

  AI4Edu Radar 的写法：

```toml
[offsite]
pinned_root = "/ai4edu-radar"
foreign_dirs = ["ai-barking", "aibarking"]
verified_manifest = true
materials_only = true

[publish]
steps = ["outputs"]
scan_rows = "print"

[review]
visual_sections = ["新闻页", "速览"]
```

- **`[timing]`**：各阶段活跃时间上限（分钟）：`total` 30、`plan` 3、`evidence` 8（`evidence_warn` 15 催交、`evidence_cap` 20 硬截断）、`draft` 6、`review_draft` 6、`visual_build` 4、`review_visual` 4、`ship` 3。阶段会重叠，所以各项相加大于 `total`。只用来标记，不阻断任何命令。用法见第 8 节。

- **已知限制**（2026-12-09 复审后接受）：
  - 程序路径（Chrome、Poppler 等）与执行方、模型名不算机密，可以打印；`doctor` 仍报每个键来自哪一层。`review` 拒绝某个执行方或模型值时只报键名与来源层。
  - 跨检出的换行：在 LF 检出上编译的引擎去处理 CRLF 检出的内容仓库，输出可能只差 CR 字节；逐字节一致只在同一检出内保证。`offsite` 的诊断改打相对路径是有意的。
  - `html2txt`、`fetch` 这类不读编辑规则的写命令不受规则漂移检查约束：它们的输出与规则无关。
  - `ship` 预演用 `git ls-remote` 核对远端 main，经宿主 SSH 配置；新主机若开了 `StrictHostKeyChecking=accept-new`，会写入 `known_hosts`。
  - 威胁模型是自己人的失误，不是蓄意绕过：能改仓库文件的人本来就能改规则。
  - 暂缓：把归档目的地绑定进清单；无参数或帮助时的退出码。

## 1. `publish-check`（模块 `publish.rs`，与 `stage` 同一文件）

```
barking publish-check <期次目录>
```
对应 `docs/workflow/publish.md` 第 2 步，固定顺序执行，**任一步失败即停**（退出 1），每步打印 `[n/7] 名称 … ok/失败` 与要点：

1. lint：`lint::lint_issue(dir)`，打印全部 finding；有 error 即失败。
2. 发布后标记（规则见 `publish.md` 第 1 步）：
   - `docs/INDEX.md` 内容目录表有 `| 2026 / <MMDD> |` 行且链接到本期 `doc_<MMDD>_publish.txt`；
   - `daily-scan.md`“## 已发过”表有 `| <MMDD> |` 行（`cards.toml` 的 `kind = "roundup"` 速览专帖不要求），且该行不含 `待填`；
   - `daily-scan.md`“## 近 3 天速览已收”表含本期 `cards.toml` 全部非主帖 `[[roundup]]` 条目（`| <MMDD> | tag | text |`，逐字）。
   缺任何一项即失败，提示 `barking scan-rows <期次目录>`。
   实现上只做**按节定位的逐行检查**：找到 `## 近 3 天速览已收` / `## 已发过` / `## 内容目录` 标题后，在到下一个 `## ` 之前的行里找是否有一行（trim 后）等于期望的 `| MMDD | tag | text |`。不要在 publish.rs 里实现表格解析与改写——表格的真正操作只属于 `scan.rs`（整合时主会话可能把这里改成调用 scan.rs 的辅助函数）。
3. oxipng：对 `images/*.png` 与 `images/publish/*.png`（1029 期起；不再深入其他子目录）：若 `sources/offsite.tsv` 已存在且记录了该文件、SHA-256 与当前一致，则跳过（已登记、可能已上传，压了会让清单失效）；否则运行 `oxipng -o 4 --strip safe <文件…>`（一次传多个文件）。找不到 oxipng → 失败并提示 `scoop install oxipng`。打印压缩前后总字节数。
4. offsite 清单：先读旧 `sources/offsite.tsv`，凡旧清单有而本次找到的不入库原件里没有的路径（本地未取回或不再匹配规则），列出并失败，不重写清单（先从 OpenList 取回，确属删除的手动改清单）；否则 `offsite::process(&root, dir, false, &mut None)`，打印文件数。
5. 大文件：候选入库集合 = 本期目录与 `.handoff/` 下未跟踪（`git ls-files --others --exclude-standard`）与已修改（`git diff --name-only HEAD --`）的文件，加上往期目录、`daily-scan.md`；任一文件 > 1 MiB（1_048_576 字节）即失败并列出（规则：先问 Develata）。
6. 身份：模式由 `identity.rs` 提供——`.env` 的 `BARKING_IDENTITY_HANDLES`（X handle，经 `https://api.fxtwitter.com/<handle>` 解析出 screen_name、显示名、`profile_images/<id>`、数字用户 ID，缓存 `~/.config/barking/identity.json`，一天后刷新，缓存保留历史值以覆盖改名前的存档）加 `BARKING_IDENTITY_PATTERNS`（手填，`;` 分隔）；短于 4 字符的忽略；环境变量优先于 `.env`；对第 5 步的候选集合逐个文件搜索内容（按 UTF-8 lossy 读取，按行报 `文件:行号`）与文件名；命中即失败。未配置 → 打印 warn“身份检查跳过：.env 未设置 BARKING_IDENTITY_PATTERNS”，不失败。
7. 凭据与会话状态：`git check-ignore -q` 确认 `.env`、`cookies.txt`、`cookies.json`、`storage-state.json`、`.playwright-cli/` 仍被忽略；候选集合中不得出现文件名匹配 `.env*`（`.env.example` 除外）、`cookies.*`、`storage-state*.json`；否则失败。

成功时打印摘要并提示下一步（`barking stage`）。

## 2. `stage`（模块 `publish.rs`）

```
barking stage <期次目录> [--batch 1|2|3] [--add]
```
按 `docs/workflow/publish.md`“提交约定”把本期待提交文件分三批（仓库相对路径，`/` 分隔），只看 `git status` 中未跟踪与已修改的文件（忽略被 .gitignore 排除的）：

- ①仓库层：往期目录、`daily-scan.md`、`.handoff/*-<MMDD>-*.md`。
- ③本期成品：`docs/<YYMM>/<MMDD>/doc_<MMDD>_publish.txt`、`images/README.md`、`images/cards.toml`、`sources/README.md`、`sources/fact-check.md`、`sources/evidence.md`、`sources/capture-log.md`（存在且有改动的）。
- ②取证存档：本期目录下其余全部待提交文件（含 `sources/evidence-<组>.md`、旧期次的 `capture-log-<组>.md`、`offsite.tsv`、脚本、文本存档）。`CORRECTION.md` 不属于三批（发布后修订单独提交），若出现，单独列出并提示。

默认打印三批的文件清单（计数、> 1 MiB 的标出）和建议提交信息：
- ① `<MMDD>：仓库层——往期目录、daily-scan 已发过与近 3 天速览已收、取证派工单`（按实际存在的部分裁剪）；
- ② `<MMDD>：取证存档——<待填：按组描述存档内容>、截图脚本与 offsite.tsv`，并附各组前缀统计（如 `a- 37 个，b- 21 个`）供填写；
- ③ `<MMDD>：本期成品——发布正文、配图说明与 cards.toml、来源入口、事实核验、取证清单与抓取日志`。

`--batch N --add`：先确认暂存区干净（`git diff --cached --name-only` 为空，否则失败并列出）；`--batch 1` 时若 `daily-scan.md` 含 `待填` 则拒绝（占位行推送后会污染定时检索；这一步独立于 publish-check，防止跳过检查直接暂存）；再 `git add -- <精确路径…>`（AGENTS.md：只暂存精确路径）；然后打印建议的提交信息。顺序提醒：`--batch 3` 时若 ② 仍有未提交文件，打印 warn“取证存档先于成品提交”。② 为空时打印“当期没有新增取证存档，第②批省略”。**不执行 `git commit`、不 push**（提交信息需要编辑内容，由 Claude 执行）。

单元测试：给定一组 `(XY, path)` 与期次信息，分区结果正确（含 .handoff 匹配、CORRECTION.md 排除、忽略其他期次的文件）。

## 3. `scan-rows`（模块 `scan.rs`）

```
barking scan-rows <期次目录> [--dry-run]
```
生成 `docs/INDEX.md` 与 `daily-scan.md` 里纯机械的行（`publish.md` 第 1 步；交付终审时运行，提交后即推送（2026-11-04 起不等“已发布”），命令说明里写明）。幂等：已存在的行不重复加。

- 输入：`Issue::title()`（正文首行）、`card::load_spec(images)`（`kind`、`roundup`）。
- `docs/INDEX.md`“## 内容目录”表：行格式与现有行完全一致：
  `| 2026 / <MMDD> | [<标题>](<YYMM>/<MMDD>/doc_<MMDD>_publish.txt) | [配图说明](<YYMM>/<MMDD>/images/README.md) | [来源入口](<YYMM>/<MMDD>/sources/README.md) |`
  年份 = `20` + YYMM 前两位。按期次升序插入（放在最后一个期次小于本期的行之后）；已有本期行则跳过并打印。
- 旧布局和其他使用根目录表的账号由仓库根 `README.md` 提供目录，链接保留 `docs/` 前缀。两张账本都须是普通文件。分批暂存和交付除本期行外，只能删除过期速览；表外文字与其他期次由单独提交处理。
- `daily-scan.md`：
  - “## 近 3 天速览已收”表：为每条非主帖 `[[roundup]]` 追加 `| <MMDD> | <tag> | <text> |`（同期次同 text 已存在则跳过）；按期次升序放置；然后删除期次日期 ≤ 本期日期 − 3 天的行（现有行只有 MMDD，年份按本期年份；跨年用 `Date` 算，不要用字符串比较；实际做法见 git 历史：发 1008 时删 1005 行、留 1006/1007）。
  - “## 已发过”表：`kind` 为主帖时，若无 `| <MMDD> |` 行，追加 `| <MMDD> | <标题>：待填（选题与口径摘要，由 Claude 按最终发布版填写） |`；速览专帖不加。这一行是编辑内容，工具只放占位；`publish-check` 会因 `待填` 失败，所以不会带着占位推送。
- 只改这两张表内的行，文件其余内容逐字节不动；LF 结尾。`--dry-run` 打印将要加/删的行，不写文件。
- 单元测试：用内嵌的表格文本测插入位置、去重、三天修剪（含跨月）、速览专帖不加已发过行。
- 验收：在你的工作树对 `docs/2610/1009` 跑 `--dry-run`，应报告“已存在、无改动”（1009 的行已在文件里）；对一个临时构造的期次（复制 1009 到 `docs/2610/1010` 并改名，测试后删除）跑一次，检查生成的行与 1009 现有行格式逐字一致。

## 4. `handoff`（模块 `handoff.rs` + 模板 `templates/handoff-evidence.md`）

```
barking handoff <期次目录> --groups "A=OpenAI 数学撤稿,B=Anthropic 使用政策,C=速览" [--force]
barking handoff --index
```
- 2027-01-02 起的变化（下一条是最初的设计，占位符以模板与 `handoff.rs` 为准）：去掉 `{PREV_ISSUES}`，新增 `{EVIDENCE_LIMITS}`（取自 `[timing]`）；各组骨架改为“待核主张／已知一手 URL／关键问号”。
- 先从 `.handoff/2026-10-09-1009-evidence.md` 与 `2026-10-08-1008-evidence.md` 提炼模板 `templates/handoff-evidence.md`：两份派工单的“目标／先读／通用规则／授权与范围／验收／回报”六节措辞几乎逐字相同，只差期次、基线 commit、未跟踪清单、组号、截图编号区间。模板保留**最新（1009）**的措辞（含“不要运行会读取本机浏览器 Cookie 的工具”等踩坑经验），把可变处改成占位符：`{MMDD}`、`{YYMM}`、`{TITLE_GROUPS}`（`A OpenAI 数学撤稿｜B Anthropic 使用政策｜C 速览`）、`{GROUP_COUNT_ZH}`（三/四）、`{GROUP_LETTERS}`（`A/B/C`）、`{BASELINE}`（`git rev-parse --short HEAD`）、`{UNTRACKED}`（`git status --short` 中除本期目录与本派工单外的条目，写成“工作区已知的未提交改动，一律不要碰：…”；没有就写“工作区干净”）、`{PREV_ISSUES}`（最近两期目录，用于“参考上期脚本”一句——改为指向 `barking shot / html2txt / heat` 命令，并仍可参考上期 `capture-log-*.md`）、`{UNPUBLISHED}`（已有目录但 `daily-scan.md`“已发过”里还没有的期次：列“另加尚未写进 daily-scan 的 X 期：主帖 = <标题>；速览 = <非主帖条目 text 用“、”连接>”，从各期 `publish_txt` 与 `cards.toml` 读；没有就留空）、`{IMAGE_RANGES}`（按组在派工单中的位置分配，每组 12 张：第 1 组 01–12，第 2 组 13–24，第 3 组 25–36，第 4 组 37–48（2026-10-13 起按 1011/1012 实际用法）；主题为“速览”的组写“不需要截图”，但仍占所在位置的区间，所以截图组最多 4 个且须在前 4 位；全部为速览组时（没有主帖的速览专帖）图片一行改写为“本期没有截图组，只存档与摘句”，编号区间句与“截图在本组区间内”的验收项省略）、`{ISSUE_NOTES}`（通用规则一节里每期不同的隐私/风控要点，如 1009 的受害人姓名脱敏、“政府/议员”字样提示；命令行参数 `--note "<一条>"` 可重复，每条成一个 `- ` 项；没有则留一行 `- 本期无额外隐私/风控要点。`）、`{GROUP_SECTIONS}`（每组一节骨架：`# X 组：<主题>`、`主帖第 n 条。`/`速览`、`## 已知情况（Claude {日期} 已读，须独立复核）`、`## 取证清单` 表头 `| # | 说法 | 要求 |`、`候选配图（X 组 NN–NN）：`；速览组按 1009 的 D 组格式给四列表头 `| # | 条目 | 已知线索（须核） | 要求 |`）。
- 生成 `.handoff/20<YY>-<MM>-<DD>-<MMDD>-evidence.md`（已存在则失败，`--force` 覆盖）；若本期 `images/`、`sources/` 目录不存在则创建空目录（派工单写“已新建空目录”）。
- 当前布局用 `handoff --index` 按需重建 `.handoff/README.md`，旧布局生成派工单时仍自动刷新：保留现有开头两段与结尾一段说明文字，中间列表改为全部 `.handoff/*.md`（README 除外）按文件名倒序，链接文字取各文件第一行标题（去掉 `# `）。生成 `--slices` 时只附本组内容和事实分级，只有速览组另附速览规范及近三天已收。
- 单元测试：占位符全部被替换（生成文本里不残留 `{`+大写字母）；编号区间分配；全部为速览组时的改写；UNPUBLISHED 判断。
- 验收：在你的工作树用 `docs/2610/1009` 和 `--groups "A=Anthropic 越界报告,B=Google 拟购 Spirit 数据,C=紫外线全天图,D=速览"` 生成到临时文件名（用 `--force` 前先把生成结果写到 temp 对比），与真实的 `2026-10-09-1009-evidence.md` 前六节 diff，差异应只在占位符处与本期特有的隐私/风控条目（`{ISSUE_NOTES}`）处；回报里贴 diff 摘要。

## 5. `shot`（模块 `shot.rs`）

把各期 `sources/<组>-shot.py`、`a-pdf-shots.py`、`m-raw-crops.py`（见主工作树 `docs/2610/1007/sources/a-shot.py`、`docs/2610/1008/sources/a-pdf-shots.py`、`docs/2610/1009/sources/m-raw-crops.py`）的功能收进一个子命令。原则：**只裁切、拼接，不改像素**；输出已存在就拒绝覆盖；每次动作追加一行 JSON 到 `sources/<组>-shots-log.jsonl`（字段仿 a-shot.py：`time_bj`、`action`、`url`、`name`、`file`、`box`、`full_size`、`tool`、`anchors`…）。

```
barking shot <期次目录> <组前缀> render  <url> <name> [--width 700] [--height 1600] [--scale 2] [--chrome-arg <arg>]...
barking shot <期次目录> <组前缀> pdf     <pdf> <页码> <name> [--dpi 144]
barking shot <期次目录> <组前缀> lines   (<name> | --from <png>) [--lang eng]
barking shot <期次目录> <组前缀> crop    (<name> | --from <png>) <out.png> --start "<锚点>" --end "<锚点>" [--pad-top 24] [--pad-bottom 24] [--url <url>]
barking shot <期次目录> <组前缀> cropbox (<name> | --from <png>) <out.png> <x0> <y0> <x1> <y1> [--url <url>]
barking shot <期次目录> <组前缀> stack   <out.png> --part <png>:<x0>,<y0>,<x1>,<y1> [--part ...]... [--gap 24] [--bg auto|#rrggbb] [--url <url>]
```
- 中间渲染放 `std::env::temp_dir()/barking-shot/<YYMM><MMDD>-<组>/<name>.png`；`<name>` 只允许 `[a-z0-9-]`。
- `render` 的 `--chrome-arg --no-sandbox` 只接受 `file://` 本地页面；http(s) 页面一律拒绝（2026-12-09）。`file://` 只接受本机文件（主机名为空或 `localhost`），`--chrome-arg` 首尾与参数名里不许有空白：检查的参数表就是启动用的参数表。报错里的网址与参数一律先脱敏。
- 已知限制：无沙箱渲染的本地页面仍能加载远程资源。允许它的只有 `file://` 本地页面，Radar 只用于渲染自己的卡片模板。
- 已知限制：本地页面仍可加载远程内容（`<iframe>`、`<script src>`、重定向），沙箱关闭时这些内容也在沙箱外；不做网络隔离。拦不住经 `BARKING_CHROME` 包装脚本加参数，那一层靠仓库约定。
- `render`：无头 Chrome（`card::find_chrome` 找可执行文件；**不要复用 `card::chrome_cmd`**，它写死了 scale 1 与 `--allow-file-access-from-files`，自己构造 `Command`），参数：`--headless=new`、临时 `--user-data-dir`、`--disable-gpu`、`--hide-scrollbars`、`--force-device-scale-factor=<scale>`、`--window-size=<width>,<height>`、`--timeout=30000`、`--lang=en-US`、`--screenshot=<绝对路径>`；不用 `--virtual-time-budget`。打印输出路径与像素尺寸（`card::png_size`）。同名重渲会替换中间图（成功后才替换；中间图是草稿不是证据，日志已逐次记录渲染），正式输出 `images/` 仍拒绝覆盖。日志里的 URL 与 `--chrome-arg` 先净化：`file://` 只记仓库内相对路径或文件名，http(s) 去掉 `user:pass@`，键名含 token/key/secret/auth/sig/session/password/cookie/access 的查询参数值记 `[REDACTED]`。
- `pdf`：用 poppler `pdftoppm -r <dpi> -f p -l p -png <pdf> <base>` 渲到中间目录（找到生成的文件改名为 `<name>.png`），同时用 `pdftotext -enc UTF-8 -bbox-layout -f p -l p <pdf> -` 解析 `<line xMin yMin xMax yMax>…<word>…</line>`，把各行文本与 y 范围（pt × dpi/72 → 像素）写到 sidecar `<name>.lines.tsv`（`y0\ty1\ttext`，HTML 实体解码）。
- `lines`：若 sidecar 存在则打印它；否则对图跑 Tesseract（`card::run_ocr` 按 `line` 字段聚合成行）打印 `y0 y1 文本`，用于找锚点。
- `crop`：锚点在行文本里做大小写不敏感子串匹配（起始取第一个命中；结束锚点从起始行起（含起始行）找第一个命中），裁切框 `(0, start.top - pad_top, 全宽, end.bottom + pad_bottom)`，sidecar 存在用 sidecar 行，否则用 OCR 行；找不到锚点即报错。
- `cropbox` / `stack`：像素框裁切；`stack` 纵向拼接各段，段间留 `gap` 像素、填 `bg`（`auto` = 第一段来源图 (5,5) 像素色；默认 auto），宽取各段最大，不足处填 bg。
- PNG 读写用 `png` crate：解码时 `Transformations::EXPAND`（调色板→RGB），16 位图报错“不支持 16 位 PNG”；EXPAND 后灰度图仍是 Gray/GrayAlpha：裁切时按原 color type 原样写出；`stack` 遇到灰度段且 `bg` 为彩色时把灰度提升为 RGB（每通道取同一灰度值，像素值不变）或各段 color type 不一致时统一提升到 RGBA，不能悄悄丢通道；带 ICC 的灰度段不提升为彩色（灰度 ICC 用在 RGB 图上不合规），报错让各段分别出图。含 cICP / mDCV / cLLI 块的 PNG（`png` crate 无法带到输出）解码前即拒绝。写出时 bit depth 8、color type 与上面的规则一致。像素值不变（单元测试：构造小图，裁切后逐像素比对）。
- 工具字符串：`headless Chrome <width> CSS px, DPR <scale>; Tesseract anchor crop` / `pdftoppm -r <dpi> + pdftotext -bbox-layout crop` / `pixel-box crop` / `vertical stack`。
- 网页截图与联系表使用[固定 HTML 和 Rust 验收入口](tests/README.md)。单独验证 PDF 或历史图时，在临时期次的副本上运行对应的 `pdf`、`lines` 或 `cropbox`。

### 5.1 `page` / `blocks` / `block` 与文字层（模块 `cdp.rs`、`page.rs`、`textlayer.rs`，2026-12-09 起）

起因：Radar 与 AI-Barking 的取证代理按锚点裁切时，Tesseract 中文结果字间带空格、锚点对不上，代理退回猜像素框，一张成图平均十几次试裁。改为从网页本身取文字与版面，不再读图猜字。

```
barking shot <期次目录> <组前缀> page   <url> <name> [--width 700] [--height 1600] [--scale 2] [--skip 0] [--chrome-arg <参数>]...
barking shot <期次目录> <组前缀> batch <清单.toml> <联系表.png>
barking shot <期次目录> <组前缀> blocks <name> [--find <文字>]
barking shot <期次目录> <组前缀> block  <name> <out.png> <块号> [--pad 24] [--gap 24] [--bg auto|#rrggbb] [--url <url>]
```
- `page`：无头 Chrome 经 DevTools 协议（CDP）截视口：`--remote-debugging-port=0` 起浏览器、读临时 profile 里的 `DevToolsActivePort`，自写的最小 websocket 客户端（`cdp.rs`，不加依赖，Radar 仍可 `--frozen` 构建）连本机端口。设视口与 DPR、强制 `prefers-color-scheme: light`、导航、等 `load`（≤30 秒）后再等 1.5 秒与 `document.fonts.ready`，按 `--skip` 向下滚动；之后“探测 → 截图 → 再探测”，两次探测不一致（页面还在动）就重来，最多 3 次。探测脚本只读 DOM：每个可见文字节点按词（CJK 一字一词）取 `Range.getClientRects`；视觉隐藏的文字不算：自身或任一祖先（直到 `html`）`opacity: 0`（透明度不继承，逐级查），被裁掉（sr-only：1 px 裁切框、`clip`、`clip-path: inset(50%)`），或不在祖先 `overflow` 裁切区内（裁切区取各级裁切祖先的内边距框之交，按轴；横向要整个词框在内，纵向只看中心，免得行高紧的标题被误删；被横向截断或折行的词逐字拆开，只留看得见的字；`fixed` 与绝对定位内容一律仍受祖先裁切，可能误删少数看得见的字，但不会收进看不见的）；词的归属是最近的非 inline 祖先，`TABLE`/`FIGURE`/`PRE` 整体算一块，另收面积 ≥1024 px² 的图片、视频、canvas、svg；文字块的框是它自己的词框之并（不用元素框，免得把留白与浮层算进来）；直接属于 `body` 的文字也成一块；`position: fixed/sticky` 的元素记为浮层。块的文字是它自己拥有、且在图内的全部词，按文档顺序拼接，原文有空白处、跨元素或跨行处加空格，同一个词折行的各段不加（`display: none` 之类不产生词的文字不吞掉它前面的空白）（表格等整块取其内全部词；没有词的图片取完整 alt），`blocks --find` 查的就是这段全文，终端只显示前 60 字。中间图旁写 `<name>.lines.tsv`、`.words.tsv`（首行 `# pixels <像素哈希>`，与图绑定）、`.blocks.tsv`（`id x0 y0 x1 y1 tag clipped text`，浮层 id 记 0、tag 记 `fixed:<tag>`）。`--chrome-arg` 不许改 page 自己设定的参数（调试端口、profile、headless、窗口、截图、缩放；参数名按 Chromium 的解析不分大小写）。CDP 收发每次系统调用前都按剩余时间重设超时（握手与消息首字节同样逐次重设，消息之间的 ping/pong 之后仍按等待期限），慢速涓流也越不过总时限；拒收带未协商扩展位、分片顺序错乱或过长控制帧的帧；启动等端口至多 60 秒；profile 一建好就由守卫接管，任何失败路径都会删除。
- `blocks`：列块目录（浮层不列）；`--find` 按折叠后的文字找块号。`block`：块号写 `2,7-9`，每段取所选块的并框加 `--pad`，再把落在留白里、属于相邻文字的那一侧边收回到该文字外；多段则纵向拼接（`auto` 底色取第一段留白角的像素）。裁切边缘仍切到文字、所选块被视口截断或与浮层重叠时打印提示，不拒绝（网页本来就这样显示）。日志记 `action: block` 与块号、各段框。
- `batch` 的每个 `[[shot]]` 指定 `url`、`find` 和新的 `out`，可指定视口高度与滚动量。自动匹配区分大小写，只接受一处完整、可见且未被浮层遮住的摘句。成功项沿用单张裁图的文字层和日志，按清单顺序拼成联系表。部分失败时保留成功项并以非零退出。含签名参数或本机路径的清单放在库外。
- 文字层：`page` 的词与 `pdf` 的 `-bbox-layout` 词随 `crop`/`cropbox`/`block`/`stack` 换算到输出像素，写 `sources/text-layer/<输出名去 .png>.tsv`：首行 `# barking text layer 1`，次行 `pixels W H sha256`（解码后统一成 8 位 RGBA 的像素哈希，oxipng 无损重压不失效），第三行 `source <工具>`，其后每词 `left top right bottom block par line text`（拼接时段号放在 `block` 的高 8 位）。来源的词：中间图只用像素哈希相符的 `.words.tsv`（中间图被重渲或换过就不写层并提示）；`--from` 一张其他图时只用它像素相符的文字层，旁边的 sidecar 一概不信。任一来源没有词（opencli 截图、OCR 底图）时不写，并删掉同名旧层。拼接时各段块号先重新连续编号，再标段号（至多 256 段）。文字层在写图之前算好；图已写出后，写层、删旧层或记日志任一步失败都撤回这张图及其层，同一条命令可直接重跑（撤回本身失败时报出要手动删的文件）；`sources/text-layer` 不是文件夹时删旧层报错（`card` 读层同样报错），撤回时不计。`--from` 指向中间图目录里的图时，仍按像素哈希相符的 `.words.tsv` 取词，与按名字取等价。层文件先写临时文件再改名。`blocks` 与 `lines` 查询也记一行日志（`blocks` 记是否带 `--find` 与命中数，不记查询原文；`lines` 记行数与来源是词表还是 OCR）。文字层是文本，随批次 ② 入库。
- `card`：批注定位 quote 时，底图有像素哈希相符的文字层就先在层里找；层里完全找不到的 quote（裁图里有位图部分，如图表、表格图片）才交给 OCR；层里出现多次、落在词中间（包括从词中间开始，如 `2010` 里的 `10`）或不连续都直接报错，不让 OCR 漏读一处把歧义变成唯一。同一条 note 的 quote 与 underline 用同一来源；OCR 也找不到时报文字层的原因。缓存指纹记 `text-layer <层文件哈希>` 加 Tesseract 身份，认不出 Tesseract 时不记缓存；规划时算指纹所用的层哈希随任务带到渲染，生成页面时实际用来定位的层不是这一版（中途换过、哪怕又换回）就报错、不记缓存；只有译注、不定位引文的卡不读层也不复查。层已过期（像素变了）打印提示并退回 OCR；层文件损坏（哈希字段不是 64 位十六进制，大小写均可；没有词行）即报错。
- `fold`（锚点与 `--find` 的比较）去掉紧邻宽字符（CJK）的空白：Tesseract 中文结果的字间空格不再妨碍锚点。
- 已知限制：中间图的像素哈希与裁切各读一次文件，两次之间被同名重渲替换的竞态不防（单人本机操作）；WebSocket 的握手随机数与掩码取自标准库的随机哈希键，不是密码学随机源（只连本机 127.0.0.1、无中间代理，掩码在这里不承担安全作用）；调试端口只听 127.0.0.1，但在浏览器存活期间本机其他进程可连（profile 是临时目录，页面匿名、无登录态）；websocket 握手只校验 101 状态，不校验 `Sec-WebSocket-Accept`；只截视口，长页用 `--skip` 分屏或改 `--height`；探测依赖页面布局在 1.5 秒后稳定，懒加载、轮播会让两次探测不一致而重试到报错；不展开折叠区域、不处理登录墙。
- 验收（2026-12-09）：1207 期贵州、中新网、两篇腾讯新闻与 arXiv 页，每张成图约 3 步（`page` → `blocks --find` → `block`），此前平均 18 次试裁；文字层驱动的批注高亮与下划线位置与 DOM 一致。无 `barking.toml` 时 75 期 `lint` 与 `card --check` 输出与改动前逐字节相同。

### 5.2 `digest`（模块 `digest.rs`，2026-12-09 起）

```
barking digest <期次目录> <组前缀> ["词;别名"]... [--width 60] [--brief]
```
- 把本组 `sources/<g>-fetch-log.jsonl`（同名取最后一行）与 `sources/<g>-*.txt` 汇成索引：来源表（名称、结果与原因、文本文件与大小、网址），日志以外的文本单列，`<g>-heat.json` 存在就指出；每个词（`;` 分隔的别名任一命中）在各文本里命中的行，每个文件至多 3 处，按字符逐个小写后做子串匹配，窗口取原文、空白串并成一个空格。`name<TAB>url` 清单文件不算存档、不检索。
- `fetch <期次目录> <组前缀> <清单> --digest "词;别名"` 在抓取日志落盘后建索引，`--digest` 可重复，回显统计、日志位置及至多三个失败摘要。单独 `digest --brief` 也只回显路径与统计。
- 默认结果打印并写 `sources/<g>-digest.md`（派生文件，每次重写，随批次 ② 入库）。清单文件按 `fetch` 自己的清单语法识别（网址里可有空格），`fetch` 会拒收的清单（重名、坏网址）只要每行都是“名字<TAB>http(s) 网址”也算清单，都不检索（抓取日志记为某页正文的文件不按形状判断，免得把名字加链接的数据表当成清单），免得把清单里的原始网址参数抄进摘要；来源表的网址取自已脱敏的抓取日志。读不了的文本、列不出的目录项、查不了元数据的 `<g>-*.txt`（如悬空链接）都直接报错，不当作“无命中”；不给检索词时只读文件识别清单，不常驻全文。本组既没有抓取日志也没有 `<g>-*.txt` 时（如全部“未找到一手来源”）不报错，只写一份说明这一点的索引并警告，免得合法交卷卡在建不出的文件上。查询与原文用同一套逐字符小写。只是索引：没命中不等于原文没有（图里的字、脚本渲染的页、换了说法），下结论前对全文 `rg` 并打开原件。

## 6. `html2txt` 与 `heat`（模块 `fetch.rs`）

```
barking html2txt <in.html> <out.txt> [--force]
barking heat <期次目录> <组前缀> [--hn "<查询>"]... [--reddit "<查询>"]... [--item <HN id>]... [--since <unix 秒>]
```
- `html2txt`：复现 `docs/2610/1007/sources/a-html2txt.py` 的行为（纯 Rust，无依赖）：去掉 `<script|style|noscript|svg>…</…>` 与注释（找这些元素时整段跳过注释与其他标签，所以注释里或属性值里的 `<script>` 不算元素；找注释时同样整段跳过其他标签，所以属性值里的 `<!--`（如 `<p title="<!--">`）不算注释起点、不吞正文；未闭合的元素与注释不吞后文）；`<a href="…">文字</a>` → `文字 [href]`；块级标签（p、div、br、li、h1–h6、tr、section、article、ul、ol、table、header、footer、main、blockquote、figure、figcaption，以及 pre、hr、nav、aside、dt、dd、title）换行；去其余标签；解码 HTML 实体（命名实体：amp/lt/gt/quot/apos、Latin-1 全块 U+00A0–U+00FF 共 96 个（nbsp…yuml，含 eacute/euml/ntilde 等）、mdash/ndash/hellip/ldquo/rdquo/lsquo/rsquo/trade/bull/euro/dagger/Dagger/larr/rarr/uarr/darr/minus/equiv，区分大小写，其余原样保留；数字实体 `&#NNN;`/`&#xHH;`，C1 段按 Windows-1252）；输入与解码结果中的 `\r\n`、`\r` 一律变 `\n`；空白折叠（空格、`\t`、U+00A0），多个空行折成一个；末尾加换行。输入开头的 BOM 去掉，非法 UTF-8 变 U+FFFD。每一遍只向前扫描，对“从某处起找不到”的 `>`、`-->`、闭合标签做记忆，缺终止符的输入也是线性时间。输出已存在且无 `--force` 则拒绝；`--force` 用 `offsite::write_if_changed`（内容未变不写）。单元测试覆盖每条规则。
- `heat`：HN Algolia `https://hn.algolia.com/api/v1/search?query=…&tags=story&numericFilters=created_at_i>SINCE&hitsPerPage=20`（`--since` 缺省为 7 天前）、条目 `https://hn.algolia.com/api/v1/items/<id>`（原样存为 `sources/<组>-hn-<id>.json`）、Reddit `https://old.reddit.com/search.json?q=…&sort=relevance&t=week&limit=25`（UA 用桌面 Chrome 字符串，仿 a-heat.py）。用 `ureq`（已在依赖；用法参考 `offsite.rs` 的 Agent 构造）。汇总写 `sources/<组>-heat.json`：`{"fetched_bj", "hn": {查询: [{id, points, comments, time_bj, title, url}]}, "reddit": {查询: [{sub, score, comments, time_bj, title, permalink, url}]}, "items": [id…], "errors": [...]}`；API 缺的计数与时间（`points`、`comments`、`score`、`time_bj`）写 `null`，不补 0；单个请求失败记入 `errors` 不中断，错误信息带 HTTP 状态与最终 URL，响应不是 JSON 时再带 Content-Type（Reddit 被拦时常重定向到 HTML 页）；终端打印摘要（每条一行）。条目响应正文以 `{` 开头（忽略前导空白）即原样保存，解析只用于摘要行，解析失败仍保留文件并打印 warn。全部请求失败时仍写出汇总文件（hn/reddit 为空、errors 保留），退出码 1；重跑须改组前缀或先删除该文件。文件已存在则拒绝（提示改组前缀或删除）。
- `fetch --no-html`（2027-01-02 起，速览组默认用）：HTML 页成功转出 `.txt` 后不留 `.html`，日志照记响应字节与 sha256，原因栏注明；`.txt` 写不进时改留 `.html`。blocked、failed 的页面和非 HTML 原件不受影响。
- `fetch`、`html2txt` 与 `digest` 的同源对照见[网页取证验收](tests/README.md)。`heat` 的热度接口另需联网验证。

## 7. `review`（模块 `review.rs` + 模板 `templates/reverse-review.md`）

```
barking review <期次目录> (--visual [--all-images] | --reverse [--full]) [--effort medium|high|xhigh|max] [--run]
```
拼出跨模型复核的 WSL Codex 命令（规则：`templates/cards/README.md` 第 5 步、`EDITORIAL.md`“核验流程”第 5 步、`~/.claude/agents/codex-reviewer.md`——后者在主工作树外：`C:\Users\QQ\.claude\agents\codex-reviewer.md`，只读）。

- 提示词文件写到 `std::env::temp_dir()/barking-review/<MMDD>/<visual|reverse>-prompt.md`，报告路径 `…/<visual|reverse>-report.md`（运行前若已存在则改名加序号）。
- `--visual`：附图清单 = 1028 及以前：`Spec::outputs()` 中实际存在的文件 + 每张批注图的 `<stem>-raw.png` + 存在的 `00-cover.png`、`00-cover-wide.png`；1029 期起：`Spec::items()`（`images/publish/` 的完整上传顺序，封面在最前；1205 期起只有 3:4 封面，`card::WIDE_COVER_UNTIL`）中实际存在的文件，每张批注图后跟 `images/<out>-raw.png`；1218 期起不附省流卡、速览图、事件卡、吠点卡（`card` 已查溢出，`lint` 已逐字比对），`--all-images` 恢复全附；用 `templates/cards/visual-review.md`（`---` 之后的正文）填占位符：`{期次目录}` → `docs/<YYMM>/<MMDD>`；`{附图清单…}` → `images/00-tldr.png（省流卡）；images/00-roundup.png（速览聚合图）；images/00-cover.png（封面）；images/41-x.png（批注图）；images/41-x-raw.png（该批注图的原始底图）…`；末尾附上 `EDITORIAL.md` 的“## 省流卡与批注截图”与“## 速览”两节原文。命令形如（`-C` 为期次目录，`--image=` 每图一个，相对期次目录）：
  `MSYS_NO_PATHCONV=1 wsl -d Debian -e bash -lc 'cd "$1" && exec timeout "$5" "$0" exec -m gpt-6-astra -c "model_reasoning_effort=\"$4\"" -s read-only --skip-git-repo-check --ephemeral -C "$1" -o "$2" --image=… - < "$3"' /home/deve/.bun/bin/codex "<期次 WSL 路径>" "<报告 WSL 路径>" "<提示词 WSL 路径>" "<effort>" "<秒数>"`
- `--reverse`：新建模板 `templates/reverse-review.md`：先写 codex-reviewer.md 里的 charter 段（“You are an independent adversarial reviewer…”原文照抄），再写本仓库的审查范围（按 EDITORIAL.md 第 5 条：正文 `doc_<MMDD>_publish.txt`、`images/cards.toml` 的省流卡/速览/译注文字、`sources/fact-check.md`、`sources/evidence*.md`、`images/README.md`、`sources/README.md` 与 `sources/` 存档；核对每个数字与判断能否在事实清单与存档中找到、限定词有无丢失、有无夸大、卡片文字是否逐字出自正文、平台名风控；输出格式 `BLOCKER | SHOULD_FIX | NICE_TO_HAVE | NEEDS_VERIFICATION`）；占位符 `{期次目录}`、`{MMDD}`、`{文件清单}`（期次目录下入库文本文件的相对路径清单）。命令同上但 `-C` 为仓库根、加 `--search`、不带 `--image`。
- `--reverse` 的审查范围（2026-10-19 起）：默认只在文件清单里列正文、`images/cards.toml`、`images/README.md`、`sources/README.md`、`sources/fact-check.md`，以及 fact-check.md 里按文件名（整词）点名的 `sources/` 文件，模板占位符 `{范围说明}` 写明其余存档只按需 grep、来不及的写进“未覆盖”；`--full` 恢复列出全部入库文本文件。原因：1018 期第二轮通读约 190 个存档，超过 medium 档 1200 秒限时，没出报告。
- 2026-11-01 起按主机分支：Windows 照下文经 WSL；其他主机（Linux）直接用本机 Codex 跑同一段脚本，命令为 `bash -c '<同上脚本>' <codex> <期次或仓库根的绝对路径> <报告> <提示词> <effort> <秒数>`，不做路径转换，Codex 路径取环境变量 `BARKING_CODEX`（默认 PATH 上的 `codex`）。
- 路径转换（Windows）：`wsl -d <distro> -e wslpath -a <Windows 绝对路径>`（传 Windows 形式如 `E:\…`，不要传 `/e/…` 或 `/mnt/…`）。环境变量：`BARKING_WSL_DISTRO`（默认 `Debian`）、`BARKING_WSL_CODEX`（默认 `/home/deve/.bun/bin/codex`）。超时：effort `medium` 为 1200 秒，其余 0（不限）。
- 默认只打印：提示词路径、报告路径、附图数、完整命令（可直接粘到 Git Bash 运行）、以及提醒“结论记入 sources/fact-check.md 的“视觉复核”/“反向核验”节”。`--run` 则同步执行该命令（stdout/stderr 直通），结束后打印退出码（124 = 超时）、用时、报告路径与报告首 40 行。
- 主执行方家族只由 `review::Family::parse` 校验，`doctor` 也用它。已知家族之外，至多 32 个 ASCII 字母、数字、`-`、`_` 的名字记为其他家族并放行；名字里含 claude、opus、gpt、codex 等两个复核后端家族的词时报错，免得把 `claude-opus` 当成异家族。
- 单元测试：占位符替换、附图清单生成（给定 Spec 与存在文件集合）、命令字符串拼装（不实际调用 wsl）。
- 验收：对 `docs/2610/1009` 分别跑 `--visual` 与 `--reverse`（不加 `--run`），回报打印的命令；再用 `wsl -d Debian -e wslpath -a E:\gitclone\AI-Barking` 验证路径转换可用。

## 8. `timing`（模块 `timing.rs`，2027-01-02 起）

```
barking timing <期次目录> start|end|pause|resume <阶段> [--note 文本]
barking timing <期次目录> show
barking timing --limits
```
- 记录写到 `$TMPDIR/<程序名>-timing/<MMDD>.tsv`，只追加，每行 `时间<TAB>阶段<TAB>事件<TAB>备注`，时间是带时区偏移的本地时间。放在仓库外，`ship --go` 才不会把它提交进去；`TMPDIR` 不能确认在仓库外时拒绝记录。文件名没有年份，所以备注开头带标记 `[<YYMM>/<MMDD>]`，读取时只认本期的行，没有标记的行不计。记录时锁住文件，先核对再追加；只接受普通文件。
- 阶段各有一只手动表，每次自动运行另有自己的表（标记写成 `[<YYMM>/<MMDD> run-<进程号>-<序号>]`），互不收尾。阶段之间、同阶段的表之间都可以重叠。活跃时间扣除 `pause`，同一阶段重开后累加。阶段与整期的活跃时间都取区间的并集，墙钟时间从第一个事件算到最后一个事件，有阶段开着就算到现在。
- 命令行拒绝前后不接的事件（没 `start` 就 `end` 等），日志里若有这种行，计算时跳过并报条数。时钟回拨按没有经过时间算。
- 自动打点：`handoff` 写出派工单时开始 `plan`（`--out` 预览不算），`--slices` 结束它；`review --run` 包住 `review_draft` 或 `review_visual`；`ship --go` 从登录预检通过后开始包住 `ship`。手动 `pause`、`resume` 对该阶段所有的表生效。手动 `end`、`--slices` 与成功的 `ship --go` 会收掉该阶段所有开着的表，包括被强行终止的命令留下的；收掉之前表里显示“进行中”。打点失败只打 warn。
- `lint`、`status`、`timing show`、`--limits` 与 `ship` 预演只读，连目录也不建。`status` 与 `ship` 末尾输出计时表和 `sources/` 体量（`.md` 总 KB、文件总数）。

## 回报格式（每个代理）

JSON（schema 见派工）：新增/修改的文件列表；实际运行的验证命令与关键输出（`cargo test` 结果、对真实期次目录的运行输出摘录）；偏离本设计的地方与原因；未解决的问题。
