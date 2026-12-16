# 1215 期配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图）。只出 3:4 封面，无横版。`cards.toml` 的 `date = "12月16日"` 是刊期（卡片页脚日期），本期取证、复核与成图在 2026-12-17 凌晨（北京时间）。

## 封面

- 封面抽签：画风=实物摄影；底色=满幅场景；标题=压在下方；看板娘=无出镜；动作=动手
- 另一组抽签（落选 B）：画风=霓虹赛博；底色=浅色；标题=手写字；看板娘=探头；动作=查验
- 抽签种子：首抽，种子 `15978167325855228212`（`barking cover-draw docs/2612/1215` 抽出）；本期排除项：画风（粉笔涂鸦 1214、纸艺手工 1212、绘本手绘 1213）、底色（深色 1214）、标题（嵌进物件 1214）、看板娘（小人 1214）、动作（反应 1214、旁观 1213）
- 生成方式：A、B 两组各用独立新会话 `codex exec -m gpt-6.2-sol -c 'model_reasoning_effort="medium"' -s workspace-write --skip-git-repo-check --ephemeral -C <out> [-i common_images/mascot-reference.png] -o report.md - < prompt.md` 出图（3:4，实出 1086×1448）；子代理沙箱未能直接写草稿目录，成图从 `~/.codex/generated_images/01a27fc8-…/exec-*.png` 取出，复制为 `/tmp/barking-cover/1215/A/00-cover.png` 与 `/tmp/barking-cover/1215/B/00-cover.png`
- 候选数：2 张（A、B 各 1 张），有效候选 2 张；落选图只留在库外草稿目录 `/tmp/barking-cover/1215/{A,B}/`，不入库
- 实际提示词：`/tmp/barking-cover/1215/A/prompt.md`（选中）、`/tmp/barking-cover/1215/B/prompt.md`（落选），全文见下
- 选中理由（**选 A**）：① 实物摄影的黄铜决策机＋玻璃接珠槽把「不写字、只把选项分概率」变成看得见的机械分拣，木工作台与工具墙满幅铺到四边，与 1211–1214 的技术图版／纸艺／手绘／黑板粉笔四种画法都拉开；② 标题压在下方深绿字牌上，米白粗体在浅色缩略图里最醒目，标题两行带「厂商说／AA 测」，一眼读清归属；③ 无出镜避免连续多期看板娘同框，与 1214 的探头／小人姿势不雷同；④ 底色为满幅暖木与黄铜场景，不同于 1213／1212 的浅底和 1214 的深色板面
- 落选原因（B）：① 浅色未来展厅＋蓝发看板娘探头，与 1212 的浅底＋看板娘探头同框相近，缩略图并排时辨识度被吃掉；② 霓虹灯条与奶油白终端虽新，但画面较「萌系」、与同题「毫秒对照」的测量感弱于 A 的黄铜计时分拣机；图本身文字、人物均合格，留作备选
- 与正文标题的关系：封面主标题与正文标题逐字一致「厂商说18毫秒，AA 测98毫秒」，按逗号断成两行（第一行「厂商说18毫秒，」、第二行「AA 测98毫秒」），不改字、不加字，无副标题
- 逐字核对结果（选中 A，1086×1448）：放大核对两行——第一行「厂商说18毫秒，」、第二行「AA 测98毫秒」，字字正确，无错字、漏字、多字；画面文字只有这两行，记账本上只有铅笔柱状图、无文字，黄铜机、玻璃槽、工具墙均无字母、数字、logo、水印；无国旗、无品牌标识、无真人照片；无出镜（符合无出镜签）
- 前 3 期对比：`BARKING_CHROME=/tmp/chrome-nosandbox.sh barking cover-compare docs/2612/1215 /tmp/barking-cover/1215/A/00-cover.png /tmp/barking-cover/1215/B/00-cover.png` 联系表（1500×1414）并排 1212（纸艺浅米白）、1213（手绘浅色）、1214（黑板粉笔）与两个候选

### 实际发送的提示词（A，选中）

```text
你是图像生成执行者。用你的图像生成能力生成一张封面图。

- 保存竖版 3:4 封面到 `/tmp/barking-cover/1215/A/00-cover.png`。
- 生成工具若存到别处，复制到上述路径。只写入 `/tmp/barking-cover/1215/A/`，不改动其他文件，不 commit。
- 回报图的实际像素尺寸与保存路径。

=== 3:4 竖版 ===

主体是一张满幅铺开的旧木工作台，从桌面到后墙都是真实场景：台面中央并排立着两台自制黄铜决策机，每台有一个进料铜漏斗、一排五个大小不同的玻璃接珠槽和一根黄铜摇臂。左边那台的摇臂刚落到底，五颗钢珠已经落进五个玻璃槽里（槽口宽窄不同，钢珠在槽中堆成不同高度，像把一件事分给几种可能的概率），机身干净利落；右边那台同样结构，摇臂还抬在半空，两颗钢珠卡在漏斗口正往下落，槽里空着。两台机器中间摊着一本翻开的空白账本，纸页上没有字，只画着几道铅笔概率竖条；桌面上散着几把游标卡尺、铜屑、小玻璃瓶和一块擦机布，后墙挂着虚焦的扳手与木盒，环境一直铺到画面四边。

画法是实物摄影：黄铜有真实拉丝、氧化斑和指印，玻璃槽有暖灯反光，钢珠在槽底落下实而小的接触阴影；木台面有划痕、油渍和木纹；浅景深让两台机器的摇臂与玻璃槽清晰、后墙工具虚化。底色是满幅场景（暖色木台、黄铜、灰绿工具墙），光源是左上方一盏工业台灯斜射下来的暖光，右侧略暗，金属边缘有细窄高光。

画面下方横压着一条从台面前沿搭下来的深墨绿色哑光纸条，压在木台与机器底座前面，纸条上用米白色粗体无衬线字横排两行标题：第一行「厂商说18毫秒，」，第二行「AA 测98毫秒」。两行字端正清晰，字距从容，在手机缩略图上也能读清。

画面文字只限于主标题两行「厂商说18毫秒，」与「AA 测98毫秒」，逐字排印，字形清楚。除这两行标题外，画面任何位置不得出现其他汉字、字母、数字、标点、logo、二维码或水印。

避免国旗、品牌标志和真人照片。3:4 竖版，1080×1440 或同等比例。
```

（实际附件：无，无出镜签不附参考图。）

### 实际发送的提示词（B，落选）

```text
你是图像生成执行者。用你的图像生成能力生成一张封面图。

- 保存竖版 3:4 封面到 `/tmp/barking-cover/1215/B/00-cover.png`。
- 生成工具若存到别处，复制到上述路径。只写入 `/tmp/barking-cover/1215/B/`，不改动其他文件，不 commit。
- 回报图的实际像素尺寸与保存路径。

=== 3:4 竖版 ===

主体是一间浅色未来感展厅里的两台并排的奶油白概率终端机（像一台带玻璃罩的自动售货机与投票箱的结合体）：机壳是米白色亚克力与磨砂金属，正面各有一排五个发光的长条概率条，长短不一。左边一台的五根灯条几乎同时亮起，发出青蓝色冷光，机身底下滚出一颗小钢珠停在凹槽里；右边一台的灯条一根亮、一根暗，还在缓慢跳动，玻璃罩里卡着几颗钢珠。两台机器之间拉着一根细霓虹灯管，做成分叉的"概率分布曲线"造型，粉紫与青蓝渐变。背景是铺满画面的高明度浅色空间：米白墙面、浅灰网格地砖、几盏霓虹灯牌的柔光映在墙上，带轻微故障艺术扫描线与蒸汽波风格的淡彩网格。

画法是霓虹赛博：高饱和粉紫／青蓝霓虹灯管在米白与纸白底色上发光，墙面有霓虹柔光与淡彩反光，玻璃与亚克力有清晰高光与倒影，整体明亮干净、不暗沉；加入克制的故障条纹与扫描线纹理。

标题以手写涂鸦字压在画面中上部、两台机器之间的浅色墙面上：粗马克笔手写体，深墨蓝字配霓虹粉描边，横排两行：第一行「厂商说18毫秒，」，第二行「AA 测98毫秒」。笔画带手写的轻重与毛边，但字形端正，在手机缩略图上清楚可读。

看板娘从右边那台奶油白终端机的后方探出来：下半身被机身遮住，只露出头顶、一截蓝色长发、向下垂的深蓝鳍状双耳与内侧白绒、搭在机壳顶沿的一只手，以及举着放大镜的另一只手——她正透过放大镜查验左边那台机器亮起的灯条，表情专注。她占画面面积至多十分之一。

画面文字只限于主标题两行「厂商说18毫秒，」与「AA 测98毫秒」，逐字排印，字形清楚。除这两行标题外，画面任何位置不得出现其他汉字、字母、数字、标点、logo、二维码或水印。避免国旗、品牌标志和真人照片。3:4 竖版，1080×1440 或同等比例。

附图只用于识别角色的五官、发型、衣着与比例。按刚才的现场关系和动作重新画她，占画面面积至多十分之一。保留二头身到二头半身的萌系二次元造型、大圆眼、脸颊红晕、清晰描边与赛璐璐色块。蓝色渐变长卷发、呆毛、白色女仆头饰、浅蓝蝴蝶结、向下垂的深蓝鳍状双耳及内侧白绒、深蓝白女仆装和鲸鱼图案白围裙依参考图。胸前有「AI 吠点」圆牌，两只正常人手，一条带白点的深蓝鲸尾，只画视角和遮挡关系下可见的部分。受光面、环境反光和落影跟随现场，手脚接触物件处有贴合的阴影。禁止把参考图裁成悬浮头像、四角贴纸、头像徽章或画中画。
```

（实际附件：`common_images/mascot-reference.png`；成图中看板娘下半身被右侧机身挡住，圆牌未见牌面文字。）

## 正式配图（封面之后，按 `publish/` 文件名升序）

| 序号 | 文件 | 内容 | 对应正文 |
|---|---|---|---|
| 00 | `publish/00-cover.png` | 封面（A 组，1086×1448） | 标题「厂商说18毫秒，AA 测98毫秒」 |
| 01 | `publish/01-tldr.png` | 省流卡（两条主帖各一句事实） | 省流段 |
| 02 | `publish/02-roundup.png` | 速览聚合图，9 条（2 条主帖在前 + 7 条速览） | 主帖小标题 + 速览 7 条 |
| 03 | `publish/03-event-1.png` | 事件卡：NVIDIA Nemotron 3.5 Decision（2 段） | 一、事实段与「对你」 |
| 04 | `publish/04-bark-1.png` | 吠点卡：NVIDIA（3 条） | 一、吠点段 |
| 05 | `publish/05-nv-18ms.png` | 批注截图：NVIDIA 博客「单卡 RTX PRO 6000 中位约 18 毫秒、5–10B 最低」 | 一、事件段与吠点① |
| 06 | `publish/06-aa-article.png` | 批注截图：AA 文章「10B 以下开放权重并列第一 / 98 ms 第 4 快 / 预发布 DeepInfra 端点」 | 一、事件段与吠点①② |
| 07 | `publish/07-aa-model.png` | 批注截图：AA 模型页「#22/34、66 分、低于中位 68 / $0」 | 一、事件段与吠点② |
| 08 | `publish/08-event-2.png` | 事件卡：Google Gemini Decision 2（2 段） | 二、事实段与「对你」 |
| 09 | `publish/09-bark-2.png` | 吠点卡：Google（3 条） | 二、吠点段 |
| 10 | `publish/10-blog-ties.png` | 批注截图：Google 博客「称 79 分并列第一、端到端 120–170 毫秒」 | 二、事件段与吠点② |
| 11 | `publish/11-blog-30b.png` | 批注截图：Google 博客「Decisions API 累计超 300 亿次」 | 批注资料（正文未单列，见事实清单） |
| 12 | `publish/12-aa-gemini-d2.png` | 批注截图：AA 模型页「Gemini Decision 2 列 #2、79 分 / $341 每百万任务」 | 二、吠点① |
| 13 | `publish/13-aa-glide.png` | 批注截图：AA 模型页「GLiDE v1.3 列 #1、79 分 / $142 每百万任务」 | 二、吠点① |

## 批注底图（留在 `images/`，不入上传集）

| 底图 | 来源页 | 出图方式 |
|---|---|---|
| `nv-18ms-raw.png`（1255×417） | `developer.nvidia.com/blog/nvidia-nemotron-3-5-decision-brings-fast-accurate-decisions-to-ai-agents/` | `barking shot` 整页 `nvblog-full`（700 CSS px、DPR 2、DOM 文字层，1400×10400）→ `shot block` 块 29–30，box `[70,5970,1325,6387]`（原截图已移库外草稿） |
| `aa-article-raw.png`（1353×1527） | `artificialanalysis.ai/articles/nvidia-nemotron-3-5-decision` | 整页 `aa-article-shot`（1400×5200）→ `shot stack` 4 块，boxes `[25,185,1378,1350]`、`[25,1950,1378,2048]`、`[25,2742,1378,2838]`、`[25,3406,1378,3502]`，gap 24（原截图已移库外草稿） |
| `aa-model-raw.png`（1350×1555） | `artificialanalysis.ai/decision-models/nemotron-3-5-decision` | 整页 `aa-model-shot`（1400×6800）→ `shot stack` 2 块，boxes `[28,252,1378,1020]`、`[28,1152,1378,1915]`，gap 24（原截图已移库外草稿） |
| `blog-ties-raw.png`（1239×347） | `blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-decision-2/` | 整页 `b-blogfull`（1400×13800）→ `shot block` 块 20–21，box `[72,3013,1311,3360]`（原截图已移库外草稿） |
| `blog-30b-raw.png`（1253×377） | 同上 | 整页 `b-blogfull` → `shot block` 块 19，box `[72,2631,1325,3008]`（原截图已移库外草稿） |
| `aa-gemini-d2-raw.png`（2528×1376） | `artificialanalysis.ai/decision-models/gemini-decision-2` | 整页 `b-aa-d2x`（1280 CSS px、DPR 2，2560×3200）→ `shot block` 块 13–33，box `[16,236,2544,1612]`（原截图已移库外草稿） |
| `aa-glide-raw.png`（2528×1376） | `artificialanalysis.ai/decision-models/glide-v1-3` | 整页 `b-aa-glidex`（1280 CSS px、DPR 2，2560×3200）→ `shot block` 块 11–32，box `[16,236,2544,1612]`（原截图已移库外草稿） |

- 七张底图均写入 DOM 文字层 `sources/text-layer/{nv-18ms,aa-article,aa-model,blog-ties,blog-30b,aa-gemini-d2,aa-glide}-raw.tsv`；`barking card` 定位 `quote` 时优先查文字层。逐张核对：`05` 下划线落在「about 18 ms per decision on one NVIDIA RTX PRO 6000」；`06` 三处落在「Leading open weights model under 10B parameters」「98ms per task, less than half the median of 206ms…」「pre-release DeepInfra endpoint serving NVFP4 weights」；`07` 两处落在「below average among decision models (median: 68)」与「$0.00 per 1M input tokens」；`10` 落在「ties for the top spot on the Artificial Analysis Decision Index with a score of 79」；`11` 落在「more than 30 billion decisions through the API」；`12` 落在「79 on the Artificial Analysis Decision Index」与「$341 per 1M tasks」；`13` 落在「79 on the Artificial Analysis Decision Index」与「$0.04 per 1M input tokens」
- 过程整页（`nvblog`、`nvblog-full`、`aa-article-shot`、`aa-model-shot`、`b-blogfull`、`b-aa-d2x`、`b-aa-glidex` 等）留在 `/var/folders/.../barking-shot/`；截图与裁切全部如实取自原页，像素未改（仅裁切与留边）
- 未入卡的备用截图（作废的 16/16b/17/17b、20–23 等）与 16 张废弃截图文本层已移至库外 `/tmp/barking-1215-unused/`，不入库

## 卡片版式记录

- 正文与 `cards.toml` 已按复核意见同步：标题改「厂商说18毫秒，AA 测98毫秒」；小标题二改「二、Google 称并列第一」；吠点 NVIDIA ③补「相对」「每消息」；吠点 Google ①改按 GLiDE→Gemini 顺序的「每百万任务142对341美元，输入价0.04对0.10美元」；吠点 Google ③由 300 亿次改为 AA 分项对照（知识题 79 对 66、文档题 80 对 57、HLE 47 对 49 唯一下降、答对率 18% 对 13%）；`03/04/08/09` 整段逐字同步
- 速览 7 条最终文本（两轮复核后）：Lyria 4「约45秒–5分钟；API 付费层限器乐，每请求$0.10」；Claude Science「并入 Claude：独立版12/16、企业版1/8」；METR「隐藏推理实验至 Opus 5，监控检测与隐藏副任务进步相近、差异不确定」；OpenAI「前沿/典型企业每活跃用户输出token4.9→8.1倍」；阿里「加实时文字控制，称连续会话至少3分钟」；KDDI「称日本商用网已部署模型设计 Agent，模型设计由约一月减至一周」；ElevenLabs「配音 v2.5：内测较 v2 词错率降60%，支持歌曲人声」
- 批注译注按反向核验与视觉复核修订：`aa-article` 补「按显示整数分」、恢复「不到文章全榜中位 206 毫秒一半；快照中位 199」；`aa-model` 保留两项 $0 单位与「Provider 列为 DeepInfra 评测端点，托管价目以提供方为准」；`blog-30b` 标题改「Google 博客 · 经 Decisions API 完成超 300 亿项决策评分」、译注保留 API 累计与「完成评分」对象；`aa-gemini-d2` 补「同榜中位 68」「共享输入与全部题目合计」「每百万任务成本中位 $137」；`aa-glide` 补「同榜中位 68」「每百万输入 token」「中位 $137」
- 渲染记录：首轮 13 张中 `06-aa-article`、`07-aa-model` 两张批注卡版面溢出（说明区 gloss 过长），压缩后通过；视觉复核后按意见改 `cards.toml`，重渲 10 张（`01-tldr`/`05-nv-18ms`/`10-blog-ties` 输入未变自动跳过），10 张均一次渲染成功、无溢出截断，逐张打开核对致 `publish/` 与 `cards.toml` 一致；正文 999/1000 字
- 所有 `publish/` 成图均已逐张打开核对（封面 A 放大核对标题两行；01–13 与 `cards.toml` 文本一致，无溢出截断）

## 工具环境（本期）

`barking card`、`shot`、`cover-compare` 沿用包装脚本 `BARKING_CHROME=/tmp/chrome-nosandbox.sh`（内容 `exec "…/Google Chrome" --no-sandbox "$@"`）——headless Chrome 自带沙箱在本机初始化失败，不带该变量时 `card`、`cover-compare` 会卡到 Chrome 超时。未改仓库代码。
