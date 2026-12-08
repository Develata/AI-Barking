# 交付与发布：提交、上传与推送

**交付终审时**（lint 0 个错误，两轮反向核验、读者稿检查与视觉复核都回来、BLOCKER 改完）：主执行方不等“已发布”，依次做下面全部步骤——补发布标记、检查、按三批提交、上传 OpenList、推送，并回报。2026-10-31 起提交与上传不等“已发布”；2026-11-04 起推送也不等（Develata 决定：“以后不用我说‘已发布’，你直接推送就行”），当期三批、终审改动与发布后修订的提交是长期推送授权。代价：推送后定时检索会先于实际发布看到本期选题已列入“已发过”。

终审时 Develata 改了标题、文字或配图：照改，各自单独小提交（标题改了，同步改 `daily-scan.md` 的“已发过”行与 `README.md` 索引行）；改了图就重渲、重跑 `publish-check` 与上传。上传按大小判断是否已传，改动后大小恰好不变的图会被跳过，此时逐个核对 `offsite.tsv` 的 SHA-256 变化并单独补传。已上传的图若改了文件名，网盘上的旧文件上传账号删不掉，回报里列出请 Develata 清理。发布后的修订照旧各自单独提交，提交后直接推送。

## 为什么要及时推送

选题检索由 ChatGPT 定时任务完成：每天 0、6、12、18 点各一次，读取 GitHub 上 `main` 分支的 `daily-scan.md` 作为 prompt，检索此前 36 小时的新闻。各次结果彼此可见，但不是增量检索。定时任务只能从远端看到“已发过”，所以本期推送后，定时检索就不会再把它当新题推（2026-11-04 起交付终审时即推送，不等“已发布”）；GitHub 的 raw 文件可能有几分钟缓存。

检索结果由 Develata 汇总回贴给主执行方。主执行方以本地 `daily-scan.md` 的“已发过”为准去重，因为本地可能比远端新。

## 步骤

下面的 `barking` 即 `cargo run --release --manifest-path tools/barking/Cargo.toml --`。

**一条命令**：第 1 步的“已发过”摘要手写完后，第 2–4 步（检查、三批提交、上传、推送）由 `barking ship <期次目录>` 完成：不加 `--go` 只预演并列出三批提交信息；加 `--go` 才提交、上传、推送。它先 `git fetch`，`origin/main..HEAD` 里有不以 `<MMDD>：` 开头的提交、有进行中的合并，或 `README.md`/`daily-scan.md`/`.handoff/README.md` 有表格行以外的改动，就停下（先问 Develata）；每批只按精确路径提交并核对；上传后 `offsite.tsv` 又变了就不推送；推送绑定到已检查的提交、不带标签；任何动作之前先按上传的规则检查本期原件与旧清单（凭据类文件名、清单缺行或坏行即停）；预演也会跑 publish-check，但不改任何文件、不 `git fetch`（只用 `ls-remote` 核对远端 main，不一致时先手动 fetch），PNG 压缩与 `offsite.tsv` 在 `--go` 时才做，清单进第②批；第②批提交信息默认按组前缀统计生成，可用 `--msg1/2/3` 改写。下面各步是它做的事，出错时对照排查。

1. **已发过与索引**：`barking scan-rows <期次目录>` 生成机械部分：`README.md` 的期次索引行；`daily-scan.md`“近 3 天速览已收”的本期条目（`cards.toml` 中没有 `main = true` 的 `[[roundup]]`，每条一行：期次、标签、图上那句事实），并删掉期次日期早于或等于本期减三天的行（如发 1008 时删 1005）；“已发过”的占位行（速览专帖没有主帖，不写）。然后把占位行改成本期摘要：按最终发布版的标题和口径写选题、关键数字与吠点——这是编辑内容，工具只放占位，`待填` 没改掉时 `publish-check` 与 `stage --batch 1` 都会拒绝。交付终审时写、提交并推送（代价见文首：定时检索会先于实际发布看到本期已列入“已发过”）。
2. **检查**：`barking publish-check <期次目录>`，按固定顺序做下面七项，任一不过就停下报告：
   - lint，0 个错误；
   - 发布后标记齐全：README 索引行、已发过行（无占位）、速览已收条目与 `cards.toml` 逐字一致；
   - 配图无损压缩（默认执行，2026-10-02 起）：`oxipng -o 4 --strip safe`，只压 `images/` 与 `images/publish/`（1029 期起的上传集）下的 PNG。像素不变，但文件字节和 SHA-256 会变、文本类元数据会被删，所以必须在 offsite 清单和上传**之前**做；已记入 `offsite.tsv` 且 SHA-256 未变的文件不再压（已上传的期次因此不会被重压）；不加 `-a`（它会改全透明像素的颜色值，不是严格无损）；JPEG、WebP 不动；需要逐字节保留的原件放进 `sources/`；
   - 生成 `sources/offsite.tsv`（全部图片与原件都在清单里）；
   - 大文件：待提交文件中没有单个超过 1 MB 的；有就按下面“提交约定”处理（派生文本与未用采样已有摘录的默认不入库，摘不出来才问）；
   - 身份：按 `templates/codex-evidence.md` 第 7 条，用 `.env` 里 `BARKING_IDENTITY_HANDLES` 列出的抓取账号 X handle，经 fxtwitter 公开接口解析出显示名、头像 ID 与数字用户 ID（缓存在 `~/.config/barking/identity.json`，一天后自动刷新，改名后旧名仍保留在缓存里），加上 `BARKING_IDENTITY_PATTERNS` 手填的片段（`BARKING_IDENTITY_ALLOW` 可列含片段的普通词，只遮这些词本身；与公开署名“Develata”完全相同的模式豁免，见 `tools/barking/src/identity.rs` 的 `PUBLIC_NAMES`；2026-11-03 起，因抓取账号显示名即公开署名，每期都误报），搜索待提交文件与文件名，确认未入库（两者都未配置时只警告）；
   - 凭据与会话状态（`.env`、cookies、storage-state）仍被 `.gitignore` 排除，且没有进入待提交集合。
3. **提交**：`barking stage <期次目录>` 列出三批文件与建议提交信息；按下面“提交约定”依序 `barking stage <期次目录> --batch 1 --add` 后 `git commit`，再 `--batch 2`、`--batch 3`。第②批的提交信息要按组描述存档内容后再提交；工具只暂存精确路径，不提交。
4. **推送**（上传之后，不等“已发布”）：先 `git log --oneline origin/main..HEAD`，除当期三批、终审改动与发布后修订的提交外还列出别的提交，就先问 Develata：长期授权只覆盖当期的提交（1025 期曾把三个此前未推送的规范改动一并推了出去）。确认后 `git push origin main`，再 `git fetch` 核对 `origin/main` 上的 `daily-scan.md` 与本地一致。
5. **上传**：`cargo run --release --manifest-path tools/barking/Cargo.toml -- offsite <期次目录> --upload`：每个远端目录先列一次，已有且大小一致的文件跳过；其余默认 4 路并发上传（单个文件失败自动重试，共 3 次；远端缺目录时，该目录的第一个文件单独先传），传完再列一次远端，逐个核对大小一致。网盘报请求过频时加 `--jobs 1` 串行。
6. **回报**：交付终审时回报各批提交哈希、上传数量与失败项、推送结果。需要 Develata 定、但不影响提交的事项（速览条目去留、风控措辞是否保留、到复核上限仍有争议的标题措辞等），流程中不停下等：先按默认（保留现稿）提交推送，在这份回报里一次列清，每项写明默认做法与改法；Develata 改了再单独小提交。只有会改变选题或主帖方向的问题才停下来问。

## 存储分工

| 存放处 | 内容 |
|---|---|
| GitHub（本仓库） | 只入库文字：发布正文、配图说明 `images/README.md`、`images/cards.toml`、`sources/` 中的文本（md、txt、json、jsonl、py、ps1 等）、`sources/offsite.tsv` |
| OpenList（`openlist.example.com`） | `images/` 下（含 1029 期起的 `images/publish/`）的全部图片（封面、省流卡、速览聚合图、事件卡、吠点卡、批注截图、备用图），以及 `sources/` 中的 PDF、WPS/DOC 文档、HTML、图片与音视频原件；逐个文件直传，不打压缩包 |

- 分界写在根目录 `.gitignore`：`images/` 与 `images/publish/` 下所有 png、jpg、jpeg、webp、gif（`*` 不跨目录，所以 `publish/` 单独列了一组），和 `sources/` 下的 PDF、WPS/DOC 文档（2026-10-16 起）、HTML、图片与音视频。0924–1001 期原先已入库的图片与原件，已于 2026-10-02 全部补传 OpenList（417 个文件逐个核对远端大小一致）、记入各期 `offsite.tsv`，并用 `git filter-repo` 从 Git 历史中移出。
- 没有图片的克隆里，`barking lint` 把 `offsite.tsv` 列出的图片视为存在；重渲卡片前，先从 OpenList 的同一路径取回 `-raw` 底图。
- OpenList 目标路径：`<OPENLIST_ROOT>/<YYMM>/<MMDD>/<相对期次目录的路径>`，与仓库目录一一对应；1029 期起要上传的图在 `<YYMM>/<MMDD>/images/publish/`，文件名即上传顺序（`00-cover.png`、`01-…`；1204 及更早期次另有 `00-cover-wide.png`），从网盘取图上传时全选该文件夹、按名称排序即可；取证截图与批注底图在上一级 `images/`，不混在里面。
- `sources/offsite.tsv` 每行一个存于 OpenList 的文件：相对期次目录的路径、字节数、SHA-256。它入库，用来证明网盘上的原件就是当时取证的那一份。
- 单文件 1 MB 为提交上限，入库的历史无法靠 `.gitignore` 撤回。超过的文本文件怎么处理见下面“提交约定”。

## 凭据

上传读取仓库根目录的 `.env`（已被 `.gitignore` 排除），键名见 `.env.example`：

| 键 | 含义 |
|---|---|
| `OPENLIST_URL` | 站点地址，如 `https://openlist.example.com` |
| `OPENLIST_USERNAME` | 上传专用用户名 |
| `OPENLIST_PASSWORD` | 该用户的密码 |
| `OPENLIST_ROOT` | 归档根目录，相对该用户的基本路径。WebDAV 地址 `https://openlist.example.com/dav/AI-Barking` 对应的 OpenList 路径是 `/AI-Barking`：用户基本路径为 `/` 时填 `/AI-Barking`；基本路径已限定为 `/AI-Barking` 时填 `/` |
| `BARKING_IDENTITY_HANDLES` | `publish-check` 身份检查用：抓取时登录的 X 账号 handle（不带 `@`，多个用 `;` 分隔）。显示名、头像 ID、数字用户 ID 由工具经 fxtwitter 公开接口解析并缓存在仓库外，改名后自动跟上且保留旧名 |
| `BARKING_IDENTITY_PATTERNS` | 可选，身份检查的手填补充片段（如其他平台的用户名），`;` 分隔，大小写不敏感，至少 4 个字符。这些字符串只能写在 `.env` 里，不要出现在仓库任何文件中 |

建议在 OpenList 后台为上传单独建一个用户：基本路径限定到归档所在的网盘目录；权限只勾“创建目录或上传”（源码 `internal/model/user.go` 权限位 3，覆盖同名文件也只需这一项），不勾删除、重命名、移动、WebDAV 等；不开二步验证（脚本无法输入验证码）。凭据由 Develata 直接写进 `.env`，不在对话中发送。

## 提交约定

（2026-12-09 从 `AGENTS.md` 移入此处，原文照录。）

- 提交约定（2026-10-31 起，Develata 决定）：交付 Develata 终审时，主执行方不等“已发布”，直接按 `docs/workflow/publish.md` 补发布标记、检查、提交、上传原件并推送（2026-11-04 起，Develata 决定：不再等“已发布”才推送）。每期新增内容按三批、依序提交，提交信息以期次 `<MMDD>：` 开头；分批清单与建议提交信息由 `barking stage <期次目录>` 生成，`--batch N --add` 只暂存该批的精确路径，提交仍由主执行方执行。①仓库层：根目录 `README.md` 期次索引、`daily-scan.md` 的“已发过”与“近 3 天速览已收”、`.handoff/` 派工单；②取证存档：`sources/` 下除下面第③批所列之外的全部入库文件（文本存档、社交采样、抓取脚本、辅助记录、`offsite.tsv`）；③本期成品：`doc_<MMDD>_publish.txt`、`images/README.md` 与 `images/cards.toml`（图片本身不入库）以及 `sources/` 下的 `README.md`、`fact-check.md`、`evidence.md`、`capture-log.md`、`titles.md`（标题候选）、`style-review.md`（读者稿检查）。取证存档先于成品提交，因为成品引用它。提交前先看有无单个超过 1 MB 的文件（入库的历史无法靠 `.gitignore` 撤回）：由 HTML/PDF 原件转出的文本、正文没用到的原始采样（JSON 等），只要正文引用的句子已摘进 `evidence*.md`，默认不入库，收尾时删掉，原件照常传 OpenList，并在 `sources/README.md` 记一笔（1125 期 Develata 即如此决定）；只有正文依据只在这份文件里、摘不出来时才问。当期没有新增取证存档时，第②批省略。终审改动与发布后的标题、文字或配图修订，各自单独小提交（改了图就重跑上传）。当期三批、终审改动与发布后修订的提交是长期推送授权（2026-11-04 起），提交后直接推送；推送前 `origin/main..HEAD` 里若有当期以外的提交（如规范改动），先问。打标签、改写已推送的历史仍需当次明确授权。
