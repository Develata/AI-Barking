# 1226 期配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图；依次为封面、`publish/01-roundup.png` 速览聚合图（主帖条目带“详见后页”）、主帖一吠点卡、事件卡、两张批注图、主帖二吠点卡、事件卡、两张批注图）。1218 期起停用省流卡，1205 期起只出 3:4 封面、无横版。`cards.toml` 的 `date = "12月27日"` 是刊期（文字卡页脚日期，按扫描场次署期）；本期派工、取证与起草于北京时间 2026-12-27 傍晚至 2026-12-28 凌晨进行，封面于 2026-12-28 01:19 复制落盘，成图于 01:17 首轮渲染并经 01:40–01:41、01:55 两轮修订重渲（最终 9 张 mtime 01:55）。封面为 AI 生成，发布时按平台要求声明 AI 生成。

（成图与复核记录：封面 01:19 复制进 `publish/00-cover.png`；9 张卡于 01:55 完成视觉复核后最后一轮渲染（01、02、04、05、06、09 重渲，03、07、08 输入未变；9 张 mtime 01:55:17–01:55:22 晚于 `cards.toml` 01:55:00）；主执行方逐张目视 10 张成图，重渲 6 张逐张核过版面与文字，并用 `barking sheet` 把 5 张文字卡拼成联系表自检过首轮；`barking card docs/2612/1226 --check` 通过，`barking lint` 复跑 0 错误 0 警告（正文 996/1000、标题 19/20），详见 `sources/README.md` 与 `sources/fact-check.md`。读者稿检查、反向核验与视觉复核的逐条处置见 `sources/fact-check.md` 对应各节。）

## 封面

- 抽签：`barking cover-draw docs/2612/1226 --seed 15975195345924741554`，抽到 A、B 两组；A 组（黑白漫画／浅色／手写字／无出镜／反应）采用，B 组未采用，不做两组拼取值。采用的一组照抄为下面这一行。

封面抽签：画风=黑白漫画；底色=浅色；标题=手写字；看板娘=无出镜；动作=反应

- 选 A 的理由：主帖一是“手稿堆被震飞、柱廊建筑冷静不动”的反差，黑白漫画的速度线与粗墨线把手稿爆发画成一眼可读的反应动作；浅色纸白底与粗黑字强对比，符合“浅色／手写字”；“无出镜”签只用通用段，不画看板娘、不出现脸孔与吉祥物。
- 生成方式：内置 ImageGen，纯文字生成（无参考图），输出 768×1024（3:4）；候选 2 张（草稿目录 `/tmp/barking-cover-1226/A/`，已移出仓库），本期封面预算用 2/5 张：
  - 候选 1（提示词见下，选中）：标题两行在顶部白色锯齿对白框内，第一行「OpenAI称证完BSD，」、第二行「克雷未列已解」；对白框下是书桌上一摞高耸手稿，最上面几页被漫画式冲击波震得飞起，纸页上只有抽象公式草写线条（无可读文字）；远处右侧无标识古典柱廊建筑保持静止；画面无看板娘、无真人脸、无品牌 logo。复制为 `publish/00-cover.png`。
  - 候选 2（提示词 v2，落选）：把标题压成单行、字号更小，缩略图上不如候选 1 两行粗字醒目；手稿堆居中、柱廊建筑偏左，反差构图不如候选 1 清楚；另有与候选 1 同样的右下角工具水印。
- 逐字核对（候选 1，按 768×1024 原尺寸加标题两行、右下角两处局部放大图目视，放大图留在草稿目录）：标题两行「OpenAI称证完BSD，」「克雷未列已解」与正文标题 `OpenAI称证完BSD，克雷未列已解` 逐字一致——`OpenAI`、`BSD` 大小写一致，中文全角逗号“，”为手写笔形，无多字、漏字、错字、乱码；`OpenAI` 与“称”之间是手写排版自然字距（`I` 与“称”笔画之间留白略宽，无额外空格字符）；第二行“未列已解”四字完整，未写成“未收”或“未解”。两行字在白色不透明锯齿对白框内、粗黑手写、手机缩略尺寸可读；纸页上的公式均为不可读草写线条，不构成文字。
- 画面文字与差异（如实记录）：提示词要求除主标题外不出现任何其他可读文字、水印、签名、页码，成图右下角有生成工具自带的 `AI生成` 四字浅灰水印（候选 1、2 均有，为工具输出时添加，非提示词要求、非本号排版）；按 1213 期先例接受该工具水印，兼作平台对 AI 生成内容的声明要求，其余画面无文字、字母、数字、标点、logo、二维码；无看板娘、无真人肖像、无国旗、无品牌标志；对白框为白色不透明锯齿形，标题与背景强对比；候选 1 四边由速度线、纸页与桌面自然延续。
- `barking cover-compare`：与 1223（粉笔涂鸦浅色）、1224（纸艺手工亮黄）、1225（像素游戏深色）并排成联系表（留在草稿目录），候选 1 为黑白漫画浅色手写字，与往期画风、底色、标题位置都不同；选中图复制为 `publish/00-cover.png`。

生成提示词（候选 1，即选中图）：

```
主体是新闻事件：书桌上一摞高耸的数学手稿，稿纸上只有抽象的公式草写线条（不构成任何可读文字），最上面几页被漫画式冲击波震得飞起；背景远处一座无标识的古典柱廊建筑保持冷静静止。日式黑白漫画画法，粗黑墨线、手绘排线、浅灰网点纸纹；底色为米白纸白，光源从左上方打下；放射状速度线和飘散纸页营造强烈反应感，画面四边自然延续，不出现任何卡通吉祥物、品牌标志或真人肖像。画面上方偏中有一个不透明的白色锯齿状对白框，框内是粗黑手写标题「OpenAI称证完BSD，克雷未列已解」，手写字清晰有力，与背景强对比，手机缩略图上清楚可读。画面文字仅限这行主标题「OpenAI称证完BSD，克雷未列已解」，逐字排印，不增删字、不加空格、不改标点，不出现任何其他可读文字、水印、签名或页码。3:4 竖版，1080×1440 或同等比例。
```

生成提示词（候选 2，落选）：

```
主体是新闻事件：书桌上一摞高耸的数学手稿，稿纸上只有抽象的公式草写线条（不构成任何可读文字），最上面几页被漫画式冲击波震得飞起；背景远处一座无标识的古典柱廊建筑保持冷静静止。日式黑白漫画画法，粗黑墨线、手绘排线、浅灰网点纸纹；底色为米白纸白，光源从左上方打下；放射状速度线和飘散纸页营造强烈反应感，画面四边自然延续，不出现任何卡通吉祥物、品牌标志或真人肖像。画面上方偏中有一个不透明的白色锯齿状对白框，框内是粗黑手写标题「OpenAI称证完BSD，克雷未列已解」，手写字紧凑排列，OpenAI与“称”之间不留空格，标点为中文全角逗号“，”，与背景强对比，手机缩略图上清楚可读。画面文字仅限这行主标题「OpenAI称证完BSD，克雷未列已解」，逐字排印，不增删字、不加空格、不改标点，不出现任何其他可读文字、水印、签名、角标或页码；画面四角保持干净的纸白或背景排线。3:4 竖版，1080×1440 或同等比例。
```

## 正式配图（按 `publish/` 文件名升序）

| 序号 | 文件 | 内容 | 对应正文 |
|---|---|---|---|
| 00 | `publish/00-cover.png` | 封面：黑白漫画书桌手稿堆被冲击波震飞、纸页飘散，右侧无标识古典柱廊建筑静止；顶部白色锯齿对白框内粗黑手写标题两行（AI 生成，768×1024，右下角工具水印“AI生成”） | 标题「OpenAI称证完BSD，克雷未列已解」 |
| 01 | `publish/01-roundup.png` | 速览聚合图，共 8 条（2 条主帖在前并标“详见后页”＋6 条速览：C1 L1、C2 L4 ⚠️ 风控、C4 L2、D1 L1、D3 L3、D4 L2；主帖二与 C2 涉外国政治/立法/执法，内部标“风控”；C2 的 ⚠️ 印在速览文案行首，其余卡面不印级别；C4 tag 为“马斯克晒图”、文案点明 1.8T frontrunner） | 主帖小标题「OpenAI 称证完 BSD，克雷未列已解」（卡片紧凑 19 字 `OpenAI称证完BSD，克雷未列已解`）「美两议员提案登记特定 AI 模型下载者」＋速览 6 条（级别见 `sources/fact-check.md`“速览”节） |
| 02 | `publish/02-bark-1.png` | 吠点卡：BSD（2 条） | 一、吠点段 |
| 03 | `publish/03-event-1.png` | 事件卡：BSD（2 段含「对你」） | 一、事实段与「对你」 |
| 04 | `publish/04-a-readme.png` | 批注截图：OpenAI math README · 未具名内部模型与原始研究数据（仓库原页截图，2 条译注：手稿由未具名内部 OpenAI 模型生成、仓库自认“原始研究数据”；译注② 明示为仓库自述，非本号对证明质量的判断） | 一、事实段：未具名内部模型与“原始研究数据” |
| 05 | `publish/05-a-clay-bsd.png` | 批注截图：克雷官网 BSD 页 · 状态栏写 Active，未写 Solved（原页截图，深青蓝底白字；译注注明 2026-12-28 截取、北京时间 12-27 01:25 快照已为 Active，早于 OpenAI 12月27日合入更新、不等于认可 OpenAI 此次提交） | 一、「对你」：克雷未列 Solved |
| 06 | `publish/06-bark-2.png` | 吠点卡：法案（2 条） | 二、吠点段 |
| 07 | `publish/07-event-2.png` | 事件卡：法案（2 段含「对你」） | 二、事实段与「对你」 |
| 08 | `publish/08-b-trace-registration.png` | 批注截图：TRACE Act 草案 · 下载者与上传者各交什么（GovInfo H.R.11301 草案第 2 节截图，2 条译注：下载者交姓名、国家、单位、验证邮箱和电话，适用时另交付款信息，原文用 country、非 nationality、不要求政府证件；政府证件只针对个人上传者） | 二、事实段与吠点①：登记字段 |
| 09 | `publish/09-b-trace-derived.png` | 批注截图：TRACE Act 草案 · “源自”含微调、蒸馏、合并、量化（GovInfo H.R.11301 第 2 节(f)(8) 截图，1 条译注：derived from 含微调、蒸馏、合并、量化或改权重；末句提示改受关注外国实体（FEOC）的基础模型也可能落入） | 二、吠点②：“源自”的范围 |

## 原始底图与截取记录（不上传，留在 `images/` 上一级）

| 底图文件 | 来源与截取方式 | 尺寸 | 文字层与用途 |
|---|---|---|---|
| `a-history-387-raw.png` | `github.com/openai/math` 的 `history.md` 原页（`shot page` 800 CSS px、DPR 2、scroll_y 434，块 11–13 裁切；未改字） | 1440×421 | `sources/text-layer/a-history-387-raw.tsv`（59 词项）；主帖一备选，未上卡 |
| `a-history-oct7-raw.png` | 同页下滚（scroll 2500 CSS px，块 56–64 裁切）；10-07 撤回/修订段 | 1446×901 | `sources/text-layer/a-history-oct7-raw.tsv`（105 词项）；未上卡备查 |
| `a-clay-bsd-raw.png` | 克雷官网 BSD 页头图区（块 8–11 裁切）；**蓝/深青蓝底白字（petrol blue，非白底）**，含 `Active` 标签与标题/简介 | 1495×1190 | `sources/text-layer/a-clay-bsd-raw.tsv`（75 词项）；作主帖一批注图底图（`05`） |
| `a-readme-raw.png` | 仓库 `README.md` 原页（块 21–26 裁切）；未具名内部模型与 raw research data 段 | 1420×926 | `sources/text-layer/a-readme-raw.tsv`（142 词项）；作主帖一批注图底图（`04`） |
| `a-dan-reflow-raw.png` | 公开镜像 `a-fx-danintheory.json` 本地重排页 `a-dan-reflow.html`（块 1–4 裁切，无头像/抓取者身份参数，未改字） | 1309×485 | `sources/text-layer/a-dan-reflow-raw.tsv`（57 词项）；备选，未上卡 |
| `a-gdb-reflow-raw.png` | 公开镜像 `a-fx-gdb-status.json` 本地重排页 `a-gdb-reflow.html`（块 1–6 裁切，含引用 Dan 帖与页脚） | 1295×848 | `sources/text-layer/a-gdb-reflow-raw.tsv`（82 词项）；未上卡备查 |
| `b-trace-registration-raw.png` | GovInfo `BILLS-119hr11301ih.html` 本机 Chrome 渲染（1400×3200 分段 s960，块 2–10，(a) 登记义务与字段，框 [82,57,1310,1533]） | 1228×1476 | `sources/text-layer/b-trace-registration-raw.tsv`（159 词）；作主帖二批注图底图（`08`） |
| `b-trace-derived-raw.png` | 同页分段 s6200，(f)(8) DERIVED FROM（框 [157,88,1317,351]） | 1160×263 | `sources/text-layer/b-trace-derived-raw.tsv`（30 词）；作主帖二批注图底图（`09`） |
| `b-trace-penalty-raw.png` | 同页分段 s3300，(d)(1)(2) 罚则（框 [157,433,1308,880]） | 1151×447 | `sources/text-layer/b-trace-penalty-raw.tsv`（43 词）；备选，未上卡 |
| `b-trace-retention-raw.png` | 同页分段 s1500，(b)(6) RETENTION AND DELETION（框 [157,2107,1309,2370]） | 1152×263 | `sources/text-layer/b-trace-retention-raw.tsv`（32 词）；备选，未上卡 |
| `b-trace-feoc-raw.png` | 同页分段 s6200，(f)(11) FOREIGN ENTITY OF CONCERN（框 [157,738,1293,1001]） | 1136×263 | `sources/text-layer/b-trace-feoc-raw.tsv`（33 词）；备选，未上卡 |
| `b-osai-tracker-raw.png` | OSAI Defense 政策追踪页（同页两段纵向拼接：框 [20,405,1380,950] + [20,345,1380,1620]，间隔 24 px、底色 `#fbf8f1`；上深海军蓝页眉、下浅米色正文）；倡导组织页面，只证其立场 | 1360×1844 | `sources/text-layer/b-osai-tracker-raw.tsv`（225 词）；未上卡/备选 |
| `c-grok48-chart-raw.jpg` | C4 马斯克 12-27 13:07:56 北京回复所晒图，公开镜像 media 下载归档（原图 2048×1002、211,179 B；图内无 `Grok 4.8` 字样）；**非批注底图、不渲染为卡**，只作速览 C4 事实核对与留档，随 `images/` 原件上传 OpenList | 2048×1002 | 无文字层；速览 C4 的 1.8T 56.8 分、#6、#7 55.3、中点口径与原图尺寸依据 |
| `a-sheet.png` | A 组 6 张底图 2 列×3 行联系表（`barking sheet`） | 900×1074 | 验收用，不上传 |

## 批注截图与译注核对

- `a-readme`（`publish/04-a-readme.png`，底图 `a-readme-raw.png` + `sources/text-layer/a-readme-raw.tsv`）：引文① `This repository contains mathematical manuscripts and supporting proof artifacts produced by an unnamed internal OpenAI model.` 从 TSV 整词 `This` 起、`model.` 止，高亮 `produced by an unnamed internal OpenAI model`；`emph`「未具名内部模型」为 `gloss` 子串，`gloss` 明示正文据此写“未具名内部模型”、未指认具体型号。引文② `In our view, these manuscripts are best understood as a form of raw research data, rather than polished academic papers.` 高亮 `raw research data, rather than polished academic papers`；`gloss` 写明“仓库自认”，并提示这是仓库自述、非本号对证明质量的判断。卡片标题 `OpenAI math README · 未具名内部模型与原始研究数据`（视觉复核 NICE 采纳，04 重渲）。
- `a-clay-bsd`（`publish/05-a-clay-bsd.png`，底图 `a-clay-bsd-raw.png` + `sources/text-layer/a-clay-bsd-raw.tsv`）：引文与高亮均为状态栏整词 `Active`（无引文截断）；`gloss` 记 2026-12-28 截取、北京时间 12-27 01:25 快照已为 Active、早于 OpenAI 12月27日合入更新（PR 合并 12-27 15:10 北京时间；14:53 是提交时刻，不是合并时刻），说明 Active 不等于已解、也不等于认可 OpenAI 此次提交（视觉复核 SHOULD_FIX 4，05 重渲）。底图为深青蓝底白字，卡片 `title` 与 `gloss` 均写明“Active，未写 Solved”。
- `b-trace-registration`（`publish/08-b-trace-registration.png`，底图 `b-trace-registration-raw.png` + `sources/text-layer/b-trace-registration-raw.tsv`）：引文① `With regard to a downloader of a covered model, the name, country, affiliation, and verified email and phone number, and payment information (if applicable).` 起止均为 TSV 整词，高亮 `the name, country, affiliation, and verified email and phone number`；`gloss` 标明草案(a)(1)、下载者交姓名、国家、单位、验证邮箱和电话、适用时另交付款信息（第 2 轮 SHOULD_FIX 8 补译）、原文用 `country` 非 `nationality`、不要求政府证件。引文② `for an individual, a government ID` 为草案(a)(2)(A) 整词片段，高亮同文；`gloss` 说明政府证件只针对个人上传者、组织按(B)交注册文件等。
- `b-trace-derived`（`publish/09-b-trace-derived.png`，底图 `b-trace-derived-raw.png` + `sources/text-layer/b-trace-derived-raw.tsv`）：因 TSV 将标题与正文粘成 `FROM.—The`，引文改从整词 `means anything created by fine-tuning, distilling, merging, quantizing, or otherwise modifying the weights of a foundation model.` 起，避开粘连前缀；高亮 `fine-tuning, distilling, merging, quantizing, or otherwise modifying the weights`；`gloss` 标明第 2 节(f)(8)、英文 `derived from` 的中文对应及“即对基础模型做这些处理所得的任何成果”，末句写改受关注外国实体（FEOC）的基础模型也可能落入（视觉复核 SHOULD_FIX 3，09 重渲）；`emph`「含微调、蒸馏、合并、量化或改权重」为 `gloss` 子串。
- 其余 8 张 raw 底图（`a-history-387`、`a-history-oct7`、`a-dan-reflow`、`a-gdb-reflow`、`b-trace-penalty`、`b-trace-retention`、`b-trace-feoc`、`b-osai-tracker`）未上卡；`c-grok48-chart-raw.jpg` 为 C4 参考原图，不进卡片渲染。4 张上卡批注图的 `quote`、`underline`、`emph`、`gloss` 均通过 `barking card --check`；成图逐张目视确认高亮对应译文原句、无遮挡、未压图；视觉复核后 04、05、09 重渲并重新目视，03、07、08 输入未变。

## 成图与重渲记录

- 01:17：`images/cards.toml` 定稿：8 条速览（2 主帖＋6 非主帖）、2 张事件卡、2 张吠点卡、4 张批注图共 5 条译注，页脚 `12月27日`；`barking card docs/2612/1226 --check` 通过（此前 `emph` 非 `gloss` 子串 4 处已改）。
- 试渲与修正：速览主条二 `tag` 由 `TRACE Act`／`TRACE` 改 `法案` 以避 01-roundup 行溢出；`04-a-readme` 标题与出处缩写以避溢出；`08-b-trace-registration` 两条译注缩短以避底图被压至 75%；`09-b-trace-derived` 出处缩短、引文避开 TSV 粘连边界。均为纯文字/版式修正，事实口径未变。
- 01:17：最终一轮 `barking card docs/2612/1226` 一次渲染 9 张（`01`–`09`），无跳过；主执行方逐张目视 9 张文字/批注成图，并用 `barking sheet` 把 5 张文字卡（`01-roundup`、`02-bark-1`、`03-event-1`、`06-bark-2`、`07-event-2`）拼成联系表 `/tmp/1226-sheet-texts.png` 核对主帖对应、页脚日期、缺字与错行，无异常；4 张批注图另逐张放大核对译注编号与高亮。
- 01:19：选中封面复制为 `publish/00-cover.png`；10 张正式配图齐备，按 `publish/` 文件名升序即上传顺序。
- 01:40–01:41（第 2 轮反向核验修订后）：`cards.toml` 改主帖一紧凑标题、事件卡“评奖要求”、吠点卡两点、5 条速览文案（C1、C2、C4、D3、D4 全部同步）与两张批注译注（05 补北京时间、08 补付款信息）；`barking card docs/2612/1226` 只重渲有变化的 5 张且最终 9 张均为最新，`barking card --check` 通过。重渲后逐张目视 01、02、03、05、08：无溢出、无遮挡，01 第 3–8 行两行内排完、05 译注时间不拆行、08 译注完整显示付款信息；04、06、07、09 输入未变保留 01:40 前版本。`sources/README.md` 记录跨家族读者稿检查、反向核验与视觉复核的轮次与处置，逐条落在 `sources/fact-check.md`。
- 01:55（视觉复核修订后）：`cards.toml` 改 6 项——`01-roundup` C2 文案加 `⚠️ ` 前缀、C4 改 tag `马斯克晒图` 与文案、主帖一吠点②逗号改分号、`04-a-readme` 标题“原始数据”改“原始研究数据”、`05-a-clay-bsd` 与 `09-b-trace-derived` 译注补“OpenAI”所指并展开 FEOC；`barking card docs/2612/1226` 重渲 6 张（01、02、04、05、06、09），跳过输入未变的 3 张（03、07、08），9 张卡最终 mtime 01:55:17–01:55:22 晚于 `cards.toml` 01:55:00。重渲后主执行方逐张目视 6 张：01 的 ⚠️ 与 tag/文案换行正常、02 分号正常、04 标题一行放完、05 译注 4 行未压底图、06 两点完整无溢出、09 译注 4 行完整且未压底图；封面未重做（`publish/00-cover.png` 01:19:54），封面“已”字经 4×/6×/7× 放大与系统字体标准字形对比判读为“已”。`barking card docs/2612/1226 --check` 通过，`barking lint docs/2612/1226` 复跑 0 错误 0 警告（正文 996/1000、标题 19/20）。
