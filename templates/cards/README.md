# 省流卡、速览聚合图、事件卡、吠点卡与批注截图

规则见 `EDITORIAL.md`“省流卡与批注截图”与“速览”，命名见 `docs/workflow/images.md`。1029 期起（2026-10-29）要上传的图都在 `images/publish/`，按上传顺序编号，序号由 `barking card` 按 `cards.toml` 定；批注截图的 `out` 写不带序号的短英文名并用 `post` 指明所属主帖，批注底图是 `images/<out>-raw.png`；1028 及更早期次沿用 `images/` 下的平铺名（`00-tldr.png`、`41-x.png`、`41-x-raw.png` 等），其 cards.toml 不改。下文的文件名按新版写，旧版见括号。2026-10-04 起每期加速览聚合图（`roundup.html`，与省流卡同一套纸白配色，主帖条目一行、标“详见前页”）；没有主帖的速览专帖另由 `cover.html` 渲染模板封面（1205 期起只渲 3:4 一张，公众号已注销）。版式 2026-10-02 经 Develata 认可；2026-10-03 起省流卡只列事实，批注图只有原文批注与译注；2026-10-28 起每个主帖加一张吠点卡（`bark.html`，`images/00-bark-N.png`），吠点在图上只出现这一次（1204 及更早期次公众号不插）；2026-10-29 起每个主帖另加一张事件卡（`event.html`，`images/00-event-N.png`，1029 期起 `images/publish/NN-event-K.png`，排在吠点卡之前，版式同吠点卡但无编号，页脚“本号整理”）；版式同日经 Develata 认可：条目从顶部排起，只有一两条时下半部留白，不改居中。批注图的“原文截图”标签与译注框用低饱和墨蓝（`annot.html` 顶部的 `--accent: #3a5f8f`，底 `#e8eef5`）；荧光笔四色只用于高亮与编号，编号圆点已调柔，与蓝框明度相近。省流卡不用墨蓝（整张蓝框太闷）：纸白卡片，左侧彩条与标签取荧光笔四色（金、赭橙、鼠尾草绿、紫），按条目顺序循环，与批注图的编号同一套颜色。2026-10-03 配色：原先的亮宝蓝 #1f4fd1 与橙、黄、绿高亮近乎互补，同框时刺眼，故降饱和度。

| 文件 | 作用 |
|---|---|
| `tldr.html`、`roundup.html`、`event.html`、`bark.html`、`annot.html` | 省流卡、速览聚合图、事件卡、吠点卡、批注图的版式模板，`barking card` 填充；改版式只改这里 |
| `cover.html` | 速览专帖（`kind = "roundup"`）的模板封面，3:4 与 2.35:1 共用（2.35:1 只用于 1204 及更早期次），看板娘取 `common_images/profile_picture.png` |
| `example.toml` | `images/cards.toml` 样例（0926 期），字段说明在注释里 |
| `visual-review.md` | 视觉复核提示词 |

工具：Chrome 无头模式渲染（荧光笔依赖 CSS 正片叠底；Typst 0.15 尚无混合模式，见 typst/typst#8815），Tesseract 定位关键句，ffmpeg 放大底图。安装命令按主机不同（Windows 用 Scoop，Linux 用 apt），见 `docs/workflow/hosts.md`。找不到 Chrome 时用环境变量 `BARKING_CHROME` 指定。

## 版式配置

本文写的是 AI-Barking 的版式，即 `barking.toml` 没有 `[cards]` 节时的默认值。别的内容仓库用 `[cards]` 改卡种与版式（有无封面、省流卡、速览图，每个主帖做哪些卡，`[[annot]] post` 数主帖还是速览条目，能否只写译注，主题 CSS 与速览行模板），模板取自期次所在仓库的 `[templates] dir`。只写与默认不同的键；占位符细节与 AI4Edu Radar 的整段配置见 `tools/barking/DESIGN.md` §0。

| 键 | 默认 | 说明 |
|---|---|---|
| `cover` | `"picked"` | `picked`（主帖生图、速览专帖模板渲染）或 `none` |
| `tldr` / `roundup` | true / true | 省流卡 / 速览聚合图 |
| `roundup_min` / `roundup_max` | 按期号（5，1116 起 7）/ 10 | 速览条数 |
| `post_cards` | `["event", "bark"]` | 每个主帖的卡片及顺序 |
| `annot_post` | `"main"` | `[[annot]] post` 数主帖（`main`）还是速览条目（`roundup`） |
| `entry_pages` | 不限 | 每条速览的截图页数 `[最少, 最多]`（仅 `roundup`） |
| `gloss_only` | false | note 可以只写 `gloss` |
| `theme` | 无 | 填进 `{{THEME}}` 的 CSS 文件 |
| `roundup_item` | 内置行 | 一条速览行的 HTML 模板 |

## 步骤

1. 每张要批注的截图另存一份底图 `images/<名>-raw.png`（不带序号；1028 及以前是 `images/NN-name-raw.png`；原始裁切，像素不改；网页底图优先用 `barking shot <期次目录> <组前缀> page` + `block` 直接出，带 `sources/text-layer/` 文字层，`barking card` 定位引文时先用它，层里没有的引文（位图部分）才 OCR；从取证截图裁切或上下拼接用 `cropbox|stack`（`--from` 一张带文字层的图时，文字层随之换算），动作自动记入 `sources/<组前缀>-shots-log.jsonl`）。底图宽度尽量窄（页面 CSS 宽约 700 px 以内），否则缩进 1080 宽的卡片后英文太小；高度则放宽：2026-10-03 起图上不再占地方放吠点，底图在两三条译注时可截到约 600 CSS px 高（版面自动按高度缩放，被压得过小会报错）。除关键段落外，把标题、前后文、图表的标题与图例、卡片边框、页面配色等背景留全，让读者看出这是哪一页、哪一块，不要只掐一两行。取证按 2 倍像素比截图，读者放大后仍清晰。
2. 复制 `example.toml` 为 `images/cards.toml`，填写省流卡、速览、事件卡、吠点卡与各批注图。批注图 `[[annot]]` 写 `out`（不带序号、不带扩展名的短英文名，如 `carbon-rollout`）和 `post`（它属于第几个主帖，1 起，顺序同 `[[tldr]]`）；工具按主帖顺序编号：每个主帖依次是事件卡、吠点卡、它的批注图，同一主帖的几张批注图按它们在 cards.toml 里出现的先后排。事件卡 `[[event]]` 每个主帖一张，`tag` 与省流卡一一对应、同序；小标题自动取速览里同 tag 的主帖条目；`paras` 照抄正文该主帖小节里小节标题行之后到“吠点：”行之前的全部非空行（逐字、完整、同序，一行一段）。吠点卡 `[[bark]]` 每个主帖一张，`tag` 与省流卡一一对应、同序；小标题自动取速览里同 tag 的主帖条目；`points` 照抄正文该主帖吠点段的全部条目（逐字、完整、同序，不写①②）。速览的主帖条目从正文逐字摘短标题；其余条目的句子先写进 `sources/fact-check.md` 的“速览”一节，再原样抄到 `text`。省流卡的 `fact` 从正文逐字摘取（可加句末标点；不相邻的几段用“；”拼接，每段各自核对；不要断章丢掉同句里改变含义的限定）；`quote` 写英文原句，`gloss` 照 `fact-check.md` 的译法。
3. 渲染：

   ```bash
   cargo run --release --manifest-path tools/barking/Cargo.toml -- card docs/<YYMM>/<MMDD>
   ```

   只渲染改过的卡片：工具对每张图的全部输入（它在 cards.toml 里的条目、`date` 等共用字段、批注底图或看板娘的字节、模板、批注图所用的 Tesseract 版本与语言模型（`tesseract --list-langs` 报告的目录里那份 `.traineddata` 的内容哈希；OCR 时用 `--tessdata-dir` 显式指定同一目录，认不出版本或模型时这些批注图不记缓存、每次重渲），以及 barking 程序本身，重新编译即算改动）算哈希，与上次成功渲染时的比对，相同且成图还在就跳过，并列出跳过了哪几张；被跳过的成图只更新修改时间，`barking lint` 的“早于 cards.toml”提醒仍然有效。成图本身不参与比对（发布时 oxipng 会重压缩它）；Chrome 版本与系统字体也不参与比对。手工替换过成图、升级了 Chrome、装卸或更新了系统字体后，用 `--all` 全部重渲，或在期次目录后跟文件名（如 `00-tldr.png`）强制重渲这几张（两者不能同时用）。缓存文件不存在就全部重渲；存在却读不了或已损坏，则报错停下，不渲染（按提示删掉即可）。哈希缓存在系统临时目录 `barking-card/cache/`，按 images 目录的绝对路径分文件（主检出与各 worktree 互不影响），条目按小写输出名记（Windows 文件名不分大小写），不放在 `images/`：那里被 Git 忽略的文件都会被 `barking offsite` 登记上传；缓存丢了只是下次全部重渲。每张卡片先截图到临时目录，成功后才替换成图；替换前先从缓存删去这张的记录，渲染中途被打断只会导致下次重渲，不会把旧图或半截图当成最新。同一期同时只能跑一个 `barking card`：缓存目录里有同名 `.lock` 锁文件（内容是进程号），第二个进程会报错退出；上次运行被强行中断（如 Ctrl+C）留下的锁，按报错提示删掉即可。

   只想看输出清单而不渲染，用 `barking card <期次目录> --check`：跑下面这批不需要 Chrome 与 OCR 的检查，列出每张输出的路径与是否已存在，以及整期渲染时会删的残留；不写任何文件，也不碰缓存。

   1029 期起输出在 `images/publish/`，文件名带按上传顺序编的序号。调换 `post` 或 `[[annot]]` 的先后，序号随之重排，名字变了的图按新名字重渲（缓存按输出名记）；整期渲染（不点名文件、不加 `--all` 也一样）成功后，`publish/` 里本工具按命名规则产生、却已不在当前输出清单里的旧编号文件（`NN-tldr`、`NN-roundup`、`NN-event-K`、`NN-bark-K`、`NN-<cards.toml 里某个 out>`，扩展名 `.png`）会被删掉并列出；`00-cover*` 与其他认不得的文件不动，只给 warn。点名渲染某几张（文件名可省略 `publish/`）时不清理。有任何一张渲染失败，也不清理。

   渲染前先把不需要 Chrome 与 OCR 的检查对整个 cards.toml 跑完、一次列出全部问题（`out` 带序号或扩展名、与工具自用名冲突或重复，`post` 缺失或越界，停用的吠点字段、速览条数与字数、tag 对应（含事件卡、吠点卡）、事件卡的空段、吠点卡的空条目与自写编号、输出名重复、缺 `date`、note 条数、`quote` 与 `rects` 二选一、`rects` 越界、`underline` 配 `rects`、`emph` 不在 `gloss` 中、底图缺失；点名渲染时只查点名卡片的底图，因为底图不入库、新检出里可能没有），有问题就一张都不渲染。之后各张卡片独立渲染：某张失败（找不到原句、版面溢出）不影响其余各张，最后汇总列出失败的卡片与原因；同一张批注图里每条 note 的定位问题也一次列全。失败的卡片不记缓存，下次照常重试。

   工具用 OCR 找到每条 `quote` 并逐行加高亮。比对只看字母和数字：空格、标点、直引号与弯引号（' ‘ ’ “ ” 等）、撇号、连字符与破折号（- – —）都不参与比对，OCR 在引文内部把词拆开或连上也不影响（`Google’s` 能对上 OCR 的 `Google's`、`Googles`，`“hard-won lessons”` 能对上 `“hard-won lessons",`），连字（ﬁ、ﬂ）按普通字母算。唯一的字形容错：引文里单独成词的字母 `I`，OCR 常读成 `|`、`l` 或 `1`（或与下一个词粘成 `|do`），视为相同；其他字母和数字一律严格比对（引文的 `l` 不会对上 OCR 的 `1`，引文的 `1` 也不会对上 `I`）。引文范围内 OCR 读出的 `|` 不会被跳过（它可能是引文漏写的 `I`），对不上就报错。匹配到的词在图上必须连成一片，否则报错并提示改用 `rects`，因为可能把不相连的文字拼成一句（Tesseract 按单一文本块读图时，会把并排的两栏读进同一行）。规则：OCR 一行里相邻两个词（`|` 也算词，只有 `.,;:'"` 这类纯标点不算）之间的空白超过 2.5h 就是“栏缝”，h 为该行最高的词框；唯一的例外是行首的列表编号（`a.`、`a)`、`(iv)`、`[3]`、`12.`，括号须成对）后面，允许到 4h。单行引文：从引文前一个词到引文后一个词之间不能有栏缝。**跨行引文：涉及的每一行都不能有栏缝，所以分栏或表格版式里的跨行引文一律拒绝，请改用 `rects`**；此外除最后一行外每行都要读到行尾，续行都从行首开始，各行在 OCR 中相邻、逐行向下，上下间距不超过两行中较矮者的 1.5 倍。不能跨 Tesseract 文本块。OCR 把编号读走样（如把 `l.` 读成 `I,`）时不算编号，按 2.5h 判。以下情况直接报错，不会猜位置：找不到原句、出现不止一次、起止落在一个词中间（如 state-of-the-art 只引半截）、识别置信度低于 60（单个字母也不例外：低置信度说明框的位置可疑，而行首行尾的框决定高亮边界）、`underline` 不在本条原句内。OCR 认不准的图（拼接图、低清图）删去 `quote`，改写 `rects`（底图像素 `[x, y, w, h]`，每行一个；此时不能用 `underline`）。版面放不下（省流卡或速览条目超出、吠点卡字号缩到 36px 仍超出、速览的主帖条目折成两行、模板封面的标签放不下、批注图底图被压到铺满宽度的 75% 以下、标题或页脚过长）也报错，按提示删减。中间 HTML 在系统临时目录 `barking-card/<进程号>/`，报错信息里会给出路径。
4. 自查：逐张打开成图；高亮处再裁出来放大看（例：`ffmpeg -i out.png -vf "crop=1080:420:0:600" zoom.png`）。确认高亮没有扫进邻句、下划线落在目标限定词下方、引号与换行正常、页脚不压内容。
5. 视觉复核（必做，跨模型）：

   ```bash
   cargo run --release --manifest-path tools/barking/Cargo.toml -- review docs/<YYMM>/<MMDD> --visual --reviewer <codex|claude|print-only>
   ```

   按 `docs/workflow/harness.md` 第 1 节的模型家族互斥表选择与主执行方不同家族的 `--reviewer`（默认 `codex`）。工具按 `visual-review.md` 填好提示词（附图清单 = 省流卡、速览图、每个主帖的事件卡与吠点卡、封面、每张批注图及其 `-raw` 底图，末尾附 `EDITORIAL.md` 的“省流卡与批注截图”“速览”两节），写进临时目录，并打印对应后端的完整命令；`codex` / `claude` 后端加 `--run` 可直接执行（复核耗时数分钟，放后台运行，等完成通知后读报告）；`print-only` 只生成提示词文件并列出图片路径，供 Gemini / DeepSeek 等其他独立只读会话使用。

   等价的手工命令（1029 期起图在 `images/publish/`，各系统差异见 `docs/workflow/hosts.md` 与 `docs/workflow/harness.md`）：
   - **Codex（GPT 家族）**，Linux / macOS（macOS 无 `timeout` 时换 `gtimeout`）：
     ```bash
     cd "<期次目录>" && timeout 1200 codex exec -m gpt-6.2-sol -c 'model_reasoning_effort="medium"' -s read-only --skip-git-repo-check --ephemeral -C . -o "<报告路径>" --image=images/00-tldr.png --image=images/01-x.png --image=images/01-x-raw.png - < "<提示词路径>"
     ```
     Windows（经 WSL，路径用 `wsl -d Debian -e wslpath -a` 转换）：
     ```bash
     MSYS_NO_PATHCONV=1 wsl -d Debian -e bash -lc 'cd "$1" && exec timeout 1200 "$0" exec -m gpt-6.2-sol -c "model_reasoning_effort=\"medium\"" -s read-only --skip-git-repo-check --ephemeral -C "$1" -o "$2" --image=images/00-tldr.png --image=images/01-x.png --image=images/01-x-raw.png - < "$3"' /home/deve/.bun/bin/codex "<期次目录的 WSL 路径>" "<报告的 WSL 路径>" "<提示词的 WSL 路径>"
     ```
   - **Claude（Claude 家族）**，在期次目录运行，由复核方用 `Read` 逐张看提示词列出的图（工具限为只读）：
     ```bash
     claude -p --model opus --effort high --tools "Read,Grep,Glob" --allowedTools "Read,Grep,Glob" --strict-mcp-config --no-session-persistence < "<提示词路径>" > "<报告路径>"
     ```

   首选跨家族复核方不可用或超时时，按 `docs/workflow/harness.md` 第 1 节先切另一跨家族复核方，确实不可用才走降级并在记录中注明复核方。主执行方逐条核实意见再改，结论记入 `sources/fact-check.md`。
6. `barking lint`：省流卡与速览主帖条目的文字须在正文同一行中逐字出现，速览其余条目须逐字列在事实清单“速览”一节且级别与措辞相符，第 N 张事件卡须与正文第 N 个主帖小节的事实段逐段逐字一致、一段不缺（1028 期起缺事件卡也报错），第 N 张吠点卡须与正文第 N 段“吠点：”逐条逐字一致、一条不缺（1027 期起缺吠点卡也报错；均为 error）；事件卡或吠点卡没列进正式配图、没按主帖顺序、事件卡没排在同主帖吠点卡之前、所在行没注明公众号不插（1204 及更早期次），cards.toml 改过而图未重渲、省流卡不在正式配图第一行、`fact-check.md` 没有“视觉复核”记录，均给 warn。1029 期起另查 `images/publish/`：封面在（1204 及更早期次为两张）、文件序号从 01 连续、“正式配图”表逐行列 `publish/NN-….png` 且顺序与文件名排序一致、`publish/` 里没有表外文件或旧编号残留（均为 error），事件卡与吠点卡一行没注明公众号不插给 warn（1204 及更早期次）；某个主帖没有批注图给 warn。
7. `images/README.md` 的正式配图表（1029 期起）逐行列 `publish/NN-….png`，与 `images/publish/` 里按名称排序的文件完全一致，封面不进表，在封面节说明；省流卡、速览聚合图在最前（速览专帖只有速览图），其后按主帖顺序，每个主帖先列事件卡、再列吠点卡（1204 及更早期次两行都注明“公众号不插”），再列它的批注图；批注图替代原截图；`<名>-raw.png` 底图列入备用图（用途写“批注底图”）。1028 及更早期次是平铺名：省流卡列第 1 行、速览聚合图第 2 行，不带 `publish/`。1002 期起，包括卡片在内的全部图片都不入 Git，发布后由 `barking offsite --upload` 存 OpenList（路径与 SHA-256 见 `sources/offsite.tsv`）；日后重渲，先从 OpenList 同一路径取回底图。
