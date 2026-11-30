# 1129 期 A 组抓取日志

期次目录 `docs/2611/1129/`；取证时间 2026-11-30 23:05–23:40（北京时间，macOS 系统时区）。模型 claude-sonnet-5-5。工具：`opencli 2.0.3`（会话 `a-shot`，Browser Bridge；匿名/默认 Chrome 配置，未登录、未输入凭据、未点 Cookie 同意）、`barking fetch/html2txt/heat`、`curl`、`gh api`、`WebSearch`（只用于发现 URL，不作证据）、`tesseract`（OCR 核对截图文字）、`sips`（裁切）。本组清单文件在 scratchpad（不入库）：`a-list1.tsv`–`a-list5.tsv`。

## 一、截图（opencli，2 倍像素比）

价格页截图 2026-11-30 23:06–23:07：opencli 打开 `https://ai.google.dev/gemini-api/docs/pricing`（浏览器跳转到 `aistudio.google.com/docs/pricing`），用 JS 设 `documentElement.style.zoom=2`、隐藏左侧导航/顶栏/目录（默认视图会露出浏览器已登录的账号头像与名称，故隐藏；只改显示，不改正文），点标签页后 `--width 1400` 截图；暗色底页面。宽 1400 px，实际 2 倍。

| 图 | 内容 | 方式与备注 |
|---|---|---|
| 01 | Carbon Standard | 2 倍；高 2200，含模型名、说明、Free tier 提示、表头 |
| 02、02a、02b、02c | Argon Standard / Batch / Flex / Priority | 2 倍；高 1500，OCR 核对数值 |
| 03a、03b、03c | Carbon Batch / Flex / Priority | 2 倍；高 1500（派工单的 03 拆成三张） |
| 04a、04b | Neon、Hydrogen Standard | 2 倍；高 1500，表格下半部未截入（缓存价等在下方） |
| 05 | #1890 标题与首帖上半 | GitHub 网页，zoom 1.6，隐藏顶栏；右侧有浏览器翻译扩展小图标（遮住一点标签栏），有 “opened 4d ago” 相对时间 |
| 05b | #1890 首帖测量表 | 隐藏表以外元素后截表（1x，宽 1500）。无标题行，是表格隔离图 |
| 06 | yaoshengzhe “This is intentional” 评论 | 隐藏其余元素只留该评论（zoom 1.5），含 Collaborator 标识、反应数（👎581）；时间只显示 “3d ago”，绝对时刻见 JSON |
| 07 | yaoshengzhe 撤回评论 | 同上，“9h ago”；反应 👍22 |
| 08、09 | NewsFromGoogle、Pichai 帖卡片 | X 官方嵌入 `platform.twitter.com/embed/Tweet.html`（匿名），zoom 2，宽 1100 px，卡片内时间为本机时区（北京）；正文被 “Show more” 截断，关键句不在卡片内 |
| 08b、08c、08d | itsnoahd 更新帖、原帖、complex_maths 帖 | 同上。**08c 的封禁页截图含当事人邮箱，不用于正式配图** |
| 10 | 条款第 6 条 | `https://antigravity.google/terms?hl=en`，隐藏其他条款，列表起点手工设为 6（原页为有序列表第 6 条），裁去空白；是隔离图，非整页 |
| 11 | ofox 中文“价格翻倍”稿标题 | zoom 1.5 |

已逐张打开目视确认：01、03c、04a、05、05b、06、07、08c、09、10、11（文字清楚、范围正确）；02、02a、02b、02c、03a、03b、04b 用 tesseract 核对表格数值，未逐张目视；08、08b、08d 目视确认过卡片边界。05 与部分图有翻译扩展图标，未用于正式配图前请裁切。12（机动）未用。

## 二、`barking fetch`

| 时间 | 前缀 | 内容 | 结果 |
|---|---|---|---|
| 23:12:01 | `a-` | blog.google Carbon、ai.google.dev 模型页 ×3 与 billing（HTML 空壳 blocked，改取 `.md` 版）、Vertex 价格页、antigravity.google/terms、/pricing、fxtwitter ×3、HN 50686688 | ok 8，blocked 4 |
| 23:13:13 | `a2-` | AA 榜单与 Carbon/Neon/Argon 页、Neon 发布博客 | 全部 ok |
| 23:20:31 | `a3-` | ofox、aitoolranked、braindetox、apiyi、ithome.tw、tutkit | 全部 ok |
| 23:2x | `a4-` | Android Authority、Digital Trends | ok |
| 23:3x | `a5-` | antigravity 文档 plans、自定义 agent 博客、CLI README；`/docs/custom-agents` | 前三 ok，最后一个 HTTP 404 failed |
| 23:20:57 | heat | `barking heat docs/2611/1129 a --item 50686688 --item 50687973 --item 50695375 --item 50695970`，另搜 “Gemini 4 Carbon price”（0 条）与 “Antigravity custom agent quota”（1 条） | ok，`a-heat.json`，`a-hn-*.json` |

## 三、`curl` / `gh api` / 其他（均设 `--max-time`）

- `curl https://ai.google.dev/gemini-api/docs/{models/gemini-4-carbon,models/gemini-4-neon,models/gemini-4-argon,billing,pricing,whats-new-gemini-4-neon,whats-new-gemini-4-carbon,choosing-a-model,changelog,rate-limits}.md` → `a-doc-*.md`（`.md` 后缀版返回正文）；`a-gemini-pricing-t0b.md` 是 **重定向空壳**（curl 不跟随），无用。
- 价格页交卷前复取 2026-11-30 23:35：`a-gemini-pricing-t1.html`（实为 .md 内容）、`a-gemini-pricing-t1.md`、`a-gemini-pricing-t1.txt`，与 t0 无差别。
- web.archive.org CDX（`a-wayback-pricing-cdx.json`）与快照：`ai.google.dev/…/pricing` 10-26 至 11-02、`aistudio.google.com/docs/pricing` 11-03 至 11-30；逐快照 grep “Gemini 4 Carbon”。快照 HTML 为 gzip，需 `--compressed`。保存：`a-wayback-aistudio-pricing-20261110031238.html`、`…20261111083048.html`、`a-wayback-aidev-pricing-20261030113335.html`、`a-wayback-pricing-md-20261125210414.txt`（仅查看“某页面以前写了什么”，已注明）。antigravity 条款快照 2026-08-12 → 11-30 共 ~35 份，每份都含 “OpenClaw” 句，仅留 `a-wayback-ag-terms-20260812161044.html`。
- `gh api repos/google-antigravity/antigravity-cli/issues/1890`（+ `/comments --paginate`、`/events`）、`users/yaoshengzhe`、`releases?per_page=30`、`contents/CHANGELOG.md`（raw）、`issues/comments/<id>` 反应数 → `a-gh-*.json`、`a-gh-changelog.md`。23:37 复取评论仍 50 条。
- fxtwitter：`https://api.fxtwitter.com/status/<id>` 共 5 条（NewsFromGoogle、Pichai、complex_maths、itsnoahd 原帖与更新帖）→ `a-fx-*.json`。封禁页配图另下载到 scratchpad 做 OCR（`ban.jpg`，不入库）。
- Cloud Billing 文档两页 `a-cloudbilling-reports.html`、`a-cloudbilling-standard-usage.html`（查“报表日时区”）。
- `WebSearch` 5 次（发现 ofox、aitoolranked、braindetox、apiyi、tutkit、Android Authority、Digital Trends 等 URL；中文大陆媒体搜两轮无本事件稿）。

## 四、失败 / 未做

- `antigravity.google/docs/custom-agents`：404（改用 blog 与 plans）。
- `ai.google.dev/gemini-api/docs/models/*` 与 billing 的 HTML：正文需 JS 渲染（blocked），改取 `.md`。
- X 帖卡片：Show more 折叠，没截 x.com 原帖页面（匿名嵌入不展开）。
- 嵌入卡片第一次调用因误判“article 数量”失败，已重试成功。
- 谷歌帮助中心“SMS 验证解封”页面：未检索（A8-6 未找到）。
- HN 评论的得分：公开接口不提供，只记链接与内容。
- antigravity 条款 8 月前快照未查；条款生效日未找到。
- Carbon 到期日在价格页以外的文档（whats-new 页）已读，未再查其他语言页。

## 五、隐私与遗留

- 没有登录、点赞、发帖、评论；浏览器已登录会话的头像/账号名只出现在价格页默认视图，已用 JS 隐藏后截图；GitHub 截图隐藏了顶栏（含账号菜单）。交付前 grep `pwh78596754`、`noahdmail` 于 `sources/` 无命中；**`images/08c-itsnoahd-original-card.png` 内含当事人邮箱，列待处理**。
- `a-fx-*.json` 含官方账号与当事人的公开头像链接与公开简介（非抓取者信息）。`a-gh-user-yaoshengzhe.json` 只用其公开 `company`/`bio`，未用其他字段（含 location，勿引用）。
- 单个文件超 1 MB（不入库的 HTML，仅本地）：`a-vertex-pricing.html`（1.67 MB）、`a2-aa-board.html`（1.47 MB）、`a2-aa-*.html`、`a-ag-*.html`、`a-wayback-*` 等；入库的 txt/md/json 最大 `a-gh-changelog.md`（279 KB）、`a-gh-releases.json`（531 KB）、`a-hn-50687973.json`（205 KB），均不超 1 MB。

## 六、待删除文件（由主执行方收尾时一次删）

- `docs/2611/1129/images/08b-itsnoahd-update-card 2127063986550034473.png`
- `docs/2611/1129/images/08c-itsnoahd-original-card 2126815531189596363.png`
- `docs/2611/1129/images/08d-complexmaths-card 2126864616538165581.png`
- `docs/2611/1129/images/09-pichai-card 2127253022636130380.png`（上面四个是第一次失败的空白图，带空格文件名）
- `docs/2611/1129/sources/a-gemini-pricing-t0b.md`（重定向空壳）
