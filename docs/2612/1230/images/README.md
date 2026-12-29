# 1230 期配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图；依次为封面、`publish/01-roundup.png` 速览聚合图（主帖条目带“详见后页”）、主帖一吠点卡、事件卡、两张批注图、主帖二吠点卡、事件卡、两张批注图）。1218 期起停用省流卡，1205 期起只出 3:4 封面、无横版。`cards.toml` 的 `date = "12月30日"` 是刊期（文字卡页脚日期，按扫描场次署期；本期按用户指定自 1230 起制作，1227–1229 仅各补 95 字节占位正文并登记 `docs/.lint-ignore`；本期派工、取证与起草于北京时间 2026-12-29 傍晚至 12-30 凌晨进行）。封面为 AI 生成，发布时按平台要求声明 AI 生成。

成图与复核记录：10 张正式配图已齐备（封面 00:56 生成；速览聚合图 01:09 重渲；视觉复核后 01:18 重渲吠点/事件/批注 6 张 02、03、04、06、07、09，01、05、08 输入未变），`barking card --check` 通过。视觉复核为事实与视觉双 PASS、无 BLOCKER，3 条 SHOULD_FIX 与 1 条译注 NICE 已采纳并重渲；详见 `sources/fact-check.md`“视觉复核”节与 `sources/README.md`。

## 封面

- 抽签：`barking cover-draw docs/2612/1230`（首抽，种子 15976180508343429385），抽到 A、B 两组；A 组（实物摄影／亮色／嵌进物件／探头／旁观）采用，B 组（复古印刷／满幅场景／压在下方／小人／扮演）未采用，不做两组拼取值。采用的一组照抄为下面这一行。

封面抽签：画风=实物摄影；底色=亮色；标题=嵌进物件；看板娘=探头；动作=旁观

- 选 A 的理由：主帖一的核心画面是“官方承认设备检查代码过宽、同时称没读聊天”：桌面上的笔记本被放大镜查看，屏幕显示标题，空白对话气泡纸片散在一旁表示聊天未被阅读；实物摄影配高饱和亮青蓝底与亮黄屏幕，能把“设备检查/未读聊天”做成一眼可见的实物现场。B 组复古印刷加满幅场景，不如 A 组贴合这一设备检查物件。
- 生成方式：内置 ImageGen，附图 `common_images/mascot-reference.png`（探头出镜只附角色设定图），输出 768×1024（3:4）；候选 1 张（草稿目录已移出仓库并清理），本期封面预算用 1/5 张：
  - 候选 1（提示词见下，选中）：亮青蓝无缝背景与白色桌面，银色笔记本屏幕内为不透明亮黄色横幅、两行粗黑标题；前景黑柄放大镜对着键盘与屏幕下沿，左侧夹板检查清单只有勾选框与不可读横线，右侧散放空白对话气泡轮廓纸片；看板娘从屏幕右上角后探头，只露头部、耳尖、一只搭在屏幕顶边端着迷你茶杯的手与一小截带白点的鲸尾，身体和胸前圆牌被屏幕遮住；画面无生成工具水印、无品牌标志、无真人脸。复制为 `publish/00-cover.png`。
- 逐字核对（候选 1，按 768×1024 原图与标题 3× 局部放大目视）：标题两行「Claude设备检查过宽，」「官方称未读聊天」与正文标题 `Claude设备检查过宽，官方称未读聊天` 逐字一致——`Claude` 大小写一致，`Claude` 与“设”之间无空格；第一行“宽”后为中文全角逗号“，”；无多字、漏字、错字、乱码；两行字粗黑、在不透明黄色底上，手机缩略尺寸清晰可读；画面其余可读文字、字母、数字、标点、水印、签名、logo、二维码均为无；清单横线与空白对话气泡不构成文字。看板娘仅露头部、手、茶杯与尾尖，占据画面面积不超过十分之一，身体被屏幕遮挡，无悬浮贴片；无 Anthropic/Claude 品牌标志。
- 画面文字与差异（如实记录）：提示词要求画面文字仅限主标题且不出现水印等，成图标题逐字一致，未见工具水印或其他可读文字；看板娘耳尖、头饰、蝴蝶结、蓝发与比例依参考图，茶杯改为咖啡色液体（手部与杯身清晰），未画参考图中被遮挡的胸前圆牌与围裙。四边由青蓝背景与桌面自然延续，无账号头像、圆章或空圆框。
- 撞系列检查：`barking cover-compare docs/2612/1230` 因前 3 期中的 `1227`、`1228`、`1229` 为占位期、本机无封面而报缺图（未伪造封面）；改用 ffmpeg 将 1226（黑白漫画／浅色手写字）、1225（像素游戏／深色）、1224（纸艺手工／亮黄）与候选 1 并排于草稿目录人工比对：本期亮青蓝实物摄影、标题嵌在笔记本屏幕、看板娘探头端茶旁观，画风、底色、标题位置与动作均不与前三期雷同；封面主标题与正文标题一致，缩略图可读。

生成提示词（候选 1，即选中图）：

```
主体是新闻事件现场：亮白色桌面中央放着一台打开的银色笔记本电脑，屏幕正对观众，屏幕内是一块不透明亮黄色横幅，横幅上用粗黑无衬线大字分两行排印标题——第一行「Claude设备检查过宽，」，第二行「官方称未读聊天」。电脑前斜放一把黑柄大号放大镜，镜片正对电脑键盘与屏幕下沿；桌面一侧放着带夹板的检查清单，纸上只有打勾方框与不可读的抽象横线，另一侧散放几张印着空白对话气泡轮廓的纸片，表示未被阅读的聊天。实物摄影风格，桌面摆拍与微距质感，真实金属、玻璃、纸张与塑料质感，明亮棚拍硬光，高饱和亮青蓝色无缝背景铺满画面，白色桌面与亮黄色文具做撞色，画面四边自然延续。借鉴附图只用于识别角色的五官、发型、衣着与比例：按现场关系重新画她，占画面面积至多十分之一。保留二头身到二头半身的萌系二次元造型、大圆眼、脸颊红晕、清晰描边与赛璐璐色块。蓝色渐变长卷发、呆毛、白色女仆头饰、浅蓝蝴蝶结、向下垂的深蓝鳍状双耳及内侧白绒依参考图。她躲在笔记本电脑屏幕后方，从屏幕右上角后探出头来，只露出头部、耳尖、一只搭在屏幕顶边端着迷你茶杯的右手与一小截带白点的深蓝鲸尾，身体和胸前圆牌被屏幕完全遮住，好奇旁观。画面文字仅限主标题「Claude设备检查过宽，官方称未读聊天」（分两行：Claude设备检查过宽，／官方称未读聊天；Claude与设备之间不留空格，逗号为中文全角逗号“，”），逐字排印，不增删字、不改标点，主标题与背景强对比，字后有不透明底衬或字带粗描边，在手机缩略图上清楚可读。画面中不得出现其他可读文字、字母、数字、水印、签名、页码、品牌标志、logo 或真人脸；检查清单上的横线仅为不可读抽象线条；不画 Anthropic 或 Claude 的品牌标志。3:4 竖版，1080×1440 或同等比例。
```

## 正式配图（按 `publish/` 文件名升序）

| 序号 | 文件 | 内容 | 对应正文 |
|---|---|---|---|
| 00 | `publish/00-cover.png` | 封面：亮青蓝底实物摄影桌面，银色笔记本屏幕亮黄横幅内两行粗黑标题；前景放大镜、检查清单与空白对话气泡纸片；看板娘从屏幕右上探头端茶（AI 生成，768×1024，无工具水印） | 标题「Claude设备检查过宽，官方称未读聊天」 |
| 01 | `publish/01-roundup.png` | 速览聚合图，共 10 条（2 条主帖在前并标“详见后页”＋8 条速览：人工智能法 L1、AI诉讼 L4 ⚠️、Kimi L1、Gemini L1、Codex L1、HBM4E L1、DM1-Flash L1 自报、翁家翌 L2 自报；⚠️ 印在 AI诉讼文案行首） | 主帖小标题「Claude 设备检查过宽，官方称未读聊天」（速览主条取标题逐字摘句 `设备检查过宽，官方称未读聊天`，14 字，保证主条单行不溢出；标签 `Anthropic`）「Grok-4.8 仅内测，马斯克称自造考题」（卡片紧凑 20 字 `Grok-4.8仅内测，马斯克称自造考题`）＋速览 8 条（级别见 `sources/fact-check.md`“速览”节） |
| 02 | `publish/02-bark-1.png` | 吠点卡：Anthropic（2 条） | 一、吠点段 |
| 03 | `publish/03-event-1.png` | 事件卡：Anthropic（2 段含「对你」） | 一、事实段与「对你」 |
| 04 | `publish/04-a-support-broader.png` | 批注截图：Anthropic 支持文档 · 承认测试代码超出所需（支持文档原页截图，1 条译注：官方承认此次测试代码“超出测试所需”、可能访问到未收集的数据；同文又称未读聊天、文档或输入内容，也不能控制设备） | 一、事实段：承认防欺诈测试代码“超出测试所需”，可能碰到未收集数据 |
| 05 | `publish/05-a-support-faq.png` | 批注截图：Anthropic 支持文档 FAQ · 未读聊天文档，不能控制设备（FAQ 原页截图，3 条译注：未读取聊天内容，也未读取文档内容；不能控制设备；正在删除测试收集的数据，法定留存例外范围有限） | 一、吠点①与「对你」：没读聊天、文档和输入，不能控制设备；数据在删 |
| 06 | `publish/06-bark-2.png` | 吠点卡：Grok（3 条） | 二、吠点段 |
| 07 | `publish/07-event-2.png` | 事件卡：Grok（2 段含「对你」） | 二、事实段与「对你」 |
| 08 | `publish/08-b-codebench-reply.png` | 批注截图：马斯克回复传闻帖 · 称自造 Codebench v5（公开镜像本地重排渲染，底图保留马斯克回复与回复对象 RUMORED 首句、无平台域名；1 条译注：12月29日08:25 北京；被回复帖所附传闻图未收入本图；未见 Codebench v5 公开规格、题库或分数，不能把传闻图数字当作马斯克确认） | 二、事实段与吠点①：回复标 RUMORED 的传闻帖称自造 v5 |
| 09 | `publish/09-b-beta-reply.png` | 批注截图：马斯克回复预测市场帖 · 仅内部测试 Grok-4.8（公开镜像本地重排渲染，底图仅回复正文、略去平台与回复对象标识；1 条译注：12月29日08:39 北京回复一条谈下一代 Grok（合约标 4.8+）发布概率的预测市场帖；合约规则要求向公众开放，封闭或私下访问不算数；截至12月29日21:54 北京官方文档仍只到 Grok-4.7） | 二、事实段、「对你」与吠点②：内部测试与合约要求公开 |

## 原始底图与截取记录（不上传，留在 `images/` 上一级）

| 底图文件 | 来源与截取方式 | 尺寸 | 文字层与用途 |
|---|---|---|---|
| `a-01-support-top.png` | 官方支持文档原页 `support.claude.com`（`support-page` blocks 5–10，框 [8,226,1375,1196]，scroll 0；未改字） | 1367×970 | `sources/text-layer/a-01-support-top.tsv`（152 词项）；候选，未上卡 |
| `a-02-support-broader.png` | 同页 `support-page` blocks 11–14，框 [8,1196,1375,1933]；含 `broader than the test required` 与未收集数据句 | 1367×737 | `sources/text-layer/a-02-support-broader.tsv`（164 词项）；候选，并作卡片 04 底图来源 |
| `a-03-support-scope.png` | 同页 `support-page` blocks 15–16，框 [8,1933,1349,2252]；12/15–27、<10%、排除范围 | 1341×319 | `sources/text-layer/a-03-support-scope.tsv`（63 词项）；候选，未上卡 |
| `a-04-support-collected.png` | 同页 `support-page` blocks 17–26，框 [8,2258,1380,3200]；旧截取末段有裁切，保留备查 | 1372×942 | `sources/text-layer/a-04-support-collected.tsv`（154 词项）；候选，未上卡 |
| `a-04b-support-collected-full.png` | 同页 `support-top2`（整页 1400×4200）blocks 17–27，框 [8,2258,1380,3388]；7 类收集清单、哈希公钥例外、未收集项、更新移除 inactive code | 1372×1130 | `sources/text-layer/a-04b-support-collected-full.tsv`（179 词项）；候选，未上卡 |
| `a-05-support-faq-versions.png` | 同页 FAQ（`support-faq`，scroll 1300 CSS px）blocks 12–18，框 [8,788,1376,1567]；账号是否纳入、三通道版本号、Team/Enterprise 排除 | 1368×779 | `sources/text-layer/a-05-support-faq-versions.tsv`（126 词项）；候选，未上卡 |
| `a-06-support-faq-chats-delete.png` | 同页 FAQ `support-faq` blocks 21–26，框 [8,1722,1362,2273]；未读聊天/文档、不能控制设备、数据删除与法律留存例外 | 1354×551 | `sources/text-layer/a-06-support-faq-chats-delete.tsv`（83 词项）；候选，并作卡片 05 底图来源 |
| `a-07-support-faq-mobile-umber.png` | 同页 FAQ `support-faq` blocks 27–30，框 [8,2275,1383,2904]；iOS/Android 同类代码、Umber Finch 文件 FAQ | 1375×629 | `sources/text-layer/a-07-support-faq-mobile-umber.tsv`（170 词项）；候选，未上卡 |
| `a-08-osmani-reply.png` | 本地重排 `a-osmani-reply-reflow.html`（blocks 1–4，框 [40,38,1446,688]；公开镜像原文，无头像/抓取者身份参数，未改字） | 1406×650 | `sources/text-layer/a-08-osmani-reply.tsv`（107 词项）；候选，未上卡 |
| `a-09-osmani-followup.png` | 本地重排 `a-osmani-followup-reflow.html`（blocks 1–3，框 [40,38,1446,656]） | 1406×618 | `sources/text-layer/a-09-osmani-followup.tsv`（107 词项）；候选，未上卡 |
| `a-10-osmani-apology.png` | 本地重排 `a-osmani-apology-reflow.html`（blocks 1–8，框 [40,38,1480,1500]） | 1440×1462 | `sources/text-layer/a-10-osmani-apology.tsv`（245 词项）；候选，未上卡 |
| `a-11-liteloader-conclusions.png` | GitHub `LiteLoaderCC/LiteloaderCC` 结论文档原页（`github-conclusions` blocks 23–30，框 [74,858,1523,2257]；commit c07c526） | 1449×1399 | `sources/text-layer/a-11-liteloader-conclusions.tsv`（539 词项）；候选，未上卡 |
| `a-12-liteloader-removal.png` | GitHub `LiteLoaderCC/claude-risk-control-report` 首页原页（blocks 4–6,11–14，skip 350，两框拼接间隔 16 px；2026-12-28 20.3155.2 移除 umber-finch 说明） | 920×1274 | `sources/text-layer/a-12-liteloader-removal.tsv`（193 词项）；候选，未上卡 |
| `a-support-broader-raw.png` | 复制自 `a-02-support-broader.png`（字节一致，1367×737） | 1367×737 | `sources/text-layer/a-support-broader-raw.tsv`（164 词项）；作卡片 04 底图 |
| `a-support-faq-raw.png` | 复制自 `a-06-support-faq-chats-delete.png`（字节一致，1354×551） | 1354×551 | `sources/text-layer/a-support-faq-raw.tsv`（83 词项）；作卡片 05 底图 |
| `b-codebench-reply-raw.png` | 公开镜像 `b-fx-musk-codebench.json` 本地重排页 `b-codebench-reflow.html`（已去页脚域名）；01:03 重渲 `codebench-reflow3` blocks 1–5，框 [40,38,1354,833]；只保留马斯克回复、回复对象说明与被回复帖 RUMORED 首句（删去其余传闻文字与附图），页脚注明仅摘录首行 | 1314×795 | `sources/text-layer/b-codebench-reply-raw.tsv`（129 词项）；作卡片 08 底图 |
| `b-beta-reply-raw.png` | 公开镜像 `b-fx-musk-beta.json` 本地重排页 `b-beta-reflow.html`（已删被回复帖引用块，仅留回复正文与页脚说明、无平台域名与回复对象标识）；00:44 重渲 `beta-reflow2` blocks 1–3，框 [40,38,1354,479] | 1314×441 | `sources/text-layer/b-beta-reply-raw.tsv`（103 词项）；作卡片 09 底图 |
| `b-polymarket-post-raw.png` | 本地重排 `b-polymarket-reflow.html`（blocks 1–6，框 [40,38,1359,989]；公开镜像帖与卡片字段，无头像/抓取者参数） | 1319×951 | `sources/text-layer/b-polymarket-post-raw.tsv`（146 词项）；候选，未上卡 |
| `b-polymarket-90-card-raw.png` | 逐字节复制 `sources/b-card-image`；Polymarket 卡片原图（`90% chance`、`Yes 90¢`、`No 10¢`、`$27,227 Vol.`，标题截断） | 798×418 | 无文字层；候选，未上卡 |
| `b-polymarket-event-live-raw.png` | 未登录无头 Chrome 实时事件页（22:01 北京，1100 CSS px/DPR 2）blocks 25–44，框 [40,240,1432,1255]；中文界面动态值，引用须标时点 | 1392×1015 | `sources/text-layer/b-polymarket-event-live-raw.tsv`（75 词项）；候选，未上卡 |
| `b-aa-56pt8-chart-raw.jpg` | 逐字节复制 `sources/b-musk-aa-chart-image`；马斯克 12-27 帖附图原图（2048×1002，211,179 B；与 1226 期图同 SHA-256）；无 `Grok 4.8` 字样 | 2048×1002 | 无文字层；主帖二事实核对与留档，不进卡片 |
| `b-aidesk-rumor-chart-raw.jpg` | 逐字节复制 `sources/b-aidesk-chart`；传闻图原图（2048×1280，112,636 B；深色底，自标 `Not official`，无数据标签） | 2048×1280 | 无文字层；仅留档，不进正文/卡片 |
| `b-sheet.png` | B 组 5 张 PNG 的联系表（`barking sheet`；#1 codebench → beta → polymarket 帖 → 90% 卡片 → 实时页） | 650×890 | 验收用，未上卡 |

## 批注截图与译注核对

- `a-support-broader`（`publish/04-a-support-broader.png`，底图 `a-support-broader-raw.png` + `sources/text-layer/a-support-broader-raw.tsv`）：引文 `this code was broader than the test required, and could have allowed for access to data that we did not collect.` 从 TSV 整词起止，高亮 `broader than the test required, and could have allowed for access to data that we did not collect`；`gloss` 写明支持文档（2026-12-29 更新）官方承认测试代码“超出测试所需”、本可能让其访问到官方并未收集的数据（视觉复核 NICE 采纳），并提醒同文又称未读聊天、文档或输入内容，也不能控制设备；`emph`「超出测试所需」为 `gloss` 子串。
- `a-support-faq`（`publish/05-a-support-faq.png`，底图 `a-support-faq-raw.png` + `sources/text-layer/a-support-faq-raw.tsv`）：引文① `No. The check didn't read your chats or the contents of your documents.` 高亮 `didn't read your chats or the contents of your documents`；`gloss` 改为 `FAQ：检查未读取聊天内容，也未读取文档内容。`（只列所引原句的聊天与文档两项，不写未引用的“输入内容”或核稿用语），`emph`「未读取聊天内容」为 `gloss` 子串。引文② `No. The check only collected the information described above. It couldn't control your device.` 高亮 `couldn't control your device`，`emph`「不能控制设备」；引文③ `You don't need to do anything. We're deleting the data collected during this test, except in limited circumstances where we're legally required to keep it` 高亮 `We're deleting the data collected during this test`，`gloss` 写明正在删除测试收集的数据、法定留存例外范围有限，`emph`「正在删除测试收集的数据」。
- `b-codebench-reply`（`publish/08-b-codebench-reply.png`，底图 `b-codebench-reply-raw.png` + `sources/text-layer/b-codebench-reply-raw.tsv`）：引文 `We had to create Codebench v5, as Grok 4.8 found v4 too easy` 起止为 TSV 整词（跨 `too`/`easy` 两行在 TSV 中同块），高亮 `We had to create Codebench v5`，`emph`「只好自造 Codebench v5」为 `gloss` 子串；`gloss` 写明 12月29日08:25（北京）回复标 RUMORED 的传闻帖、被回复帖所附传闻图未收入本图、未见 Codebench v5 公开规格/题库/分数、不能把传闻图数字当作马斯克确认。卡片标题 `马斯克回复传闻帖 · 称自造 Codebench v5`，出处 `公开镜像本地重排（2026-12-29）`；底图为 01:03 重渲的 Reflow3 版本（保留回复与 RUMORED 首句，删去其余传闻文字与附图）。
- `b-beta-reply`（`publish/09-b-beta-reply.png`，底图 `b-beta-reply-raw.png` + `sources/text-layer/b-beta-reply-raw.tsv`）：引文 `Just beta testing within SpaceX, Tesla and trusted partners` 整词起止，高亮 `beta testing within SpaceX, Tesla and trusted partners`，`emph`「只在 SpaceX、Tesla 和可信合作伙伴内部测试」为 `gloss` 子串；`gloss` 写明 12月29日08:39（北京）回复一条谈下一代 Grok（合约标 4.8+）发布概率的预测市场帖（视觉复核 SHOULD_FIX 3 补所指对象）、合约规则要求向公众开放且封闭或私下访问不算数、截至 12 月 29 日 21:54（北京）官方文档仍只到 Grok-4.7；制作说明不写入译注。卡片标题 `马斯克回复预测市场帖 · 仅内部测试 Grok-4.8`，出处 `公开镜像本地重排（2026-12-29）`；底图为 00:44 重渲版本（仅回复正文与页脚说明，无引用块、平台域名或回复对象标识）。
- 其余 19 张 raw 底图（13 张 A 组候选、3 张 B 组其他重排/实时与卡片图、2 张 B 组图表原图和 1 张联系表）未上卡；`b-codebench-reply-raw.tsv`（01:03 Reflow3，129 词项）与 `b-beta-reply-raw.tsv`（00:44 Reflow2，103 词项）分别由重渲同步生成。4 张上卡批注图的 `quote`、`underline`、`emph`、`gloss` 均通过 `barking card --check`。

## 成图与重渲记录

- **最终成图（按上传顺序，文字卡与批注图 1080×1440、封面 768×1024，均 3:4）**：`publish/00-cover.png`（00:56，1,100,437 B）；`publish/01-roundup.png`（01:09 重渲，270,365 B）；`publish/02-bark-1.png`（01:18，211,899 B）；`publish/03-event-1.png`（01:18，183,605 B）；`publish/04-a-support-broader.png`（01:18，312,787 B）；`publish/05-a-support-faq.png`（01:18，228,939 B）；`publish/06-bark-2.png`（01:18，210,089 B）；`publish/07-event-2.png`（01:18，168,716 B）；`publish/08-b-codebench-reply.png`（01:18，277,050 B）；`publish/09-b-beta-reply.png`（01:18，239,708 B）。
- **重渲记录**：速览聚合图因主帖一主条 20 字加标签/“详见后页”超出一行，按 `roundup.html` 约束改用正文标题逐字摘句 `设备检查过宽，官方称未读聊天`（14 字）后重渲（01:09），事件卡/吠点卡小标题同步；视觉复核后按 3 条 SHOULD_FIX 与 04 译注 NICE 修订正文与 `cards.toml`，`barking card` 于 01:18 重渲 02、03、04、06、07、09，01、05、08 输入未变（跳过）。主执行方逐张目视重渲图，无溢出、截断、错字或遮挡；标题/正文 20/20、1000/1000 字。
- **视觉复核**：`barking review docs/2612/1230 --visual --brief --reviewer claude --executor deepseek --effort high --run`（2026-12-30 凌晨，4 分 51 秒，退出码 0）。复核方 Claude（opus）结论：事实核对与视觉检查均 PASS / no blocker；逐张核对 00 封面与 04/05/08/09 批注图及底图，5 张文字卡按 `cards.toml` 核文字。报告临时存放 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1230/visual-report.md`（不另入仓库）。3 条 SHOULD_FIX（06 吠点②时区与“美东”归属、02 吠点②末句补“官方称”、09 译注补“下一代 Grok（合约标 4.8+）”所指）与 04 译注 NICE 均采纳；其余 NICE 处置见 `sources/fact-check.md`。
