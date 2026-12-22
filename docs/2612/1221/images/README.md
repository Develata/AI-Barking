# 1221 期配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图；1221 期起依次为封面、`publish/01-roundup.png` 速览图（主帖条目带“详见后页”）、各主帖吠点卡、事件卡与批注图）。1218 期起停用省流卡，1205 期起只出 3:4 封面、无横版。`cards.toml` 的 `date = "12月22日"` 是刊期（文字卡页脚日期），本期派工与取证于 2026-12-22 深夜至 12-23 凌晨（北京时间）进行，批注底图截取于 2026-12-23 凌晨（北京时间），起草定稿、成图与复核在标题正文冻结后于 2026-12-23（北京时间）进行，第 2 轮反向 BLOCKER 涉及的标题末分句与封面第 3 行修订（候选 2）、第 3 轮反向 BLOCKER 涉及的标题与封面修复对象修订（候选 3）及对应补核亦在 2026-12-23（北京时间）完成。封面为 AI 生成，发布时按平台要求声明 AI 生成。

## 封面

封面抽签：画风=拟物版面；底色=浅色；标题=嵌进物件；看板娘=探头；动作=旁观

- **抽签**：`barking cover-draw docs/2612/1221` 首抽，种子 `15975189848366600499`（在首轮两项复核等待期间抽好，正文与标题冻结后才出图）。
- **排除核对**：画风排除前 3 期像素游戏（1220）、复古印刷（1219）、绘本手绘（1218）；底色排除亮色（1220）；标题位置排除压在下方（1220）；看板娘排除无出镜（1220）；动作排除反应（1220）、查验（1219）。
- **A、B 两组取值**：A（未选）画风=立体模型；底色=满幅场景；标题=手写字；看板娘=小人；动作=扮演。B（选中）画风=拟物版面；底色=浅色；标题=嵌进物件；看板娘=探头；动作=旁观。
- **选 B 理由**：拟物版面（现代系统窗口与安全公告票据拼版，不仿真实品牌界面）最贴合本期“编辑器安全公告表与删帖存档对照”的新闻物件；浅米白纸底与 A 组满幅深色场景、1220 高饱和像素底色拉开；标题嵌进公告牌/窗口标题横幅，且 A 组“手写字”缩略图风险高于印刷体嵌字；看板娘从公告板边沿探头旁观，身体被物件遮挡，只露蓝色卷发、女仆头饰、鳍状耳尖、搭边的人手与一角鲸尾，占画面一成以内。
- **生成工具与参考图**：在标题正文冻结后（首轮反向 BLOCKER 改题完成、`lint` 文字层通过后）用内置 `ImageGen` 工具生成首版候选 1（参考图 `common_images/mascot-reference.png`，尺寸 `768×1024`，3:4 竖版；提示词原稿存 `/tmp/barking-cover-1221/prompt.md`）；第 2 轮反向复核提出封面补丁对象 BLOCKER 后，仅改第 3 行标题文字与对应补丁包释义、其余构图道具光向与角色要求全部保持不变，用同一参考图与尺寸重出候选 2（提示词原稿存 `/tmp/barking-cover-1221/prompt-v2.md`，曾选用并通过第 2 轮视觉复核）；第 3 轮反向复核进一步指出只写“微软已修复”时修复对象仍承接泛称“AI编辑器”，故标题定为 `VS Code开文件夹可执行代码？已修复`，仅同步改封面三行文字与补丁包释义（其余构图、道具、光向与角色要求不变），用同一参考图与尺寸重出候选 3（提示词原稿存 `/tmp/barking-cover-1221/prompt-v3.md`）。最终选用候选 3，其提示词全文如下：

  ```text
  主体是一张摆在暖调浅米色纸桌面上的现代安全公告立牌（拟物版面风格：哑光白色亚克力与厚卡纸拼版、细金属边框、实体道具组合陈设，画风细腻写实、色块干净，像精心摆拍的杂志静物版面，不要做成复古报纸，也不要像素风、绘本手绘或卡通贴纸风）。立牌上半部是一整块宽大、不透明的浅色哑光标题铭牌（直接嵌在立牌结构里），标题以粗黑体深墨色大字分三行整齐排印在这块不透明铭牌上，字后底衬完全不透明、与深字强对比：
  第一行「VS Code开文件夹」（最大、最醒目，VS Code为英文VS加一个半角空格加Code、后紧跟开文件夹三个汉字，整行共十一个字符，拉丁字母与汉字同样粗重清晰）；
  第二行「可执行代码？」（字号略小但仍粗重清晰，句末是中文全角问号？，整行共六个字符）；
  第三行「已修复」（字号与第二行相近或略大、粗重醒目，三个汉字连写，手机缩略图也能一眼读清，表达VS Code该漏洞已修复）。

  立牌下半部用立体实物道具讲反差、不写字：左侧是一张厚卡纸剪出的陌生文件夹立牌图标，旁边配一个琥珀色圆角三角形警示符号（纯图形，无文字）和一枚尚未合拢的半透明盾牌小摆件（暗示攻击代码在信任护盾生效前运行）；右侧平放一只已封口的哑光浅灰“补丁包”信封包裹卡（不印任何字、不贴邮票标签文字），上面压着一枚圆形绿色对勾印章图形（对勾为纯图形）和一条醒目的翠绿织带（象征 VS Code 补丁已送达并封好）。所有道具之间有清晰留白，构图疏朗，视觉重心在上方三行标题与下方“未防护文件夹 vs 已送达补丁包”的对照。

  底色为浅色（暖调浅米白纸面），光源为左上方柔和摄影棚光，物件落影与接触阴影真实自然。画面文字严格限于且只准出现以下三行，逐字排印，一字不多一字不少：
  「VS Code开文件夹」
  「可执行代码？」
  「已修复」
  三行连起来恰好是「VS Code开文件夹可执行代码？已修复」（其中只允许第一行出现 V、S、C、o、d、e 六个字母和一个空格，连起来是 VS Code）。除此之外画面中严禁出现任何其他文字、字母、数字、标点、符号标签、英文单词、版本号、编号、品牌标志、软件界面 logo、国旗、水印或真人照片（信封上也不要有收件人栏、条码或字样）。

  看板娘从这块立牌的右侧边缘后方探出头来安静旁观（探头、旁观）：她的身体大部分被立牌板身挡住，只露出小半张侧脸、蓝色渐变长卷发的几缕发梢、头顶深蓝色弯曲呆毛、白色女仆头饰、深蓝色向下垂的鳍状双耳（内侧浅绒，带一只很小的浅蓝蝴蝶结），以及一只正常人类的手轻轻搭在立牌右侧边缘上；立牌下沿外侧可露出一小角带白点的深蓝色鲸鱼尾巴尖。她的表情平静好奇，正侧目看着立牌左下方的文件夹警示道具，不惊呼、不张嘴大叫、不用手指出声音或做夸张动作。角色总可见面积占整幅画布不超过十分之一（≤10%），胸前圆牌完全被立牌遮挡、不要画出任何胸牌文字。附图只用于识别角色的五官、发型、衣着与比例，按现场遮挡关系和左上光源重新绘制，保持二头身到二头半身萌系比例、大圆眼、脸颊淡红晕、清晰描边与赛璐璐色块，禁止把参考图裁成悬浮头像、四角贴纸或画中画徽章；手与板边、发丝与板身接触处有自然贴合阴影与环境反光。

  3:4 竖版构图，主标题与主体道具都居中偏满、四边留适度纸边，干净高级、强对比、缩略图可读。
  ```

- **候选数与选用理由**：累计生成封面 **3 张**（封面预算累计最多 5 张，未超；首抽签 B 组始终不变）。候选 1（`/tmp/barking-cover-1221/candidate-1.png`，另存 `/tmp/barking-cover-1221/imageng-saved.png`）首版三行 `AI编辑器开文件夹`／`可执行代码？`／`补丁早发了` 在第 2 轮反向 BLOCKER 后撤回；候选 2（`/tmp/barking-cover-1221/candidate-2.png`）改为 `微软已修复` 作第 3 行，通过第 2 轮异家族视觉复核（事实与视觉均 PASS），但第 3 轮反向复核提出 BLOCKER：单看标题/封面，泛称“AI编辑器”仍可能让 Antigravity、Grok Build 等衍生编辑器用户误以为其新版也已有补丁（GHSA 只确认微软 VS Code `1.145.3` Patched，Pluto 实测旧版不证明衍生新版已修）。主执行方核实 GHSA L208/L212/L218 后采纳：标题改为 `VS Code开文件夹可执行代码？已修复`（20 字），封面三行改为 `VS Code开文件夹`／`可执行代码？`／`已修复` 重出候选 3（`/tmp/barking-cover-1221/candidate-3.png`）并选用。候选 3 保持立牌嵌字与道具对照：左侧文件夹＋琥珀色警示三角＋裂纹半透明盾牌、右侧封口信封＋绿色对勾印章＋翠绿织带，第 1 行直接写 `VS Code` 把修复对象与主语同时锁死；看板娘从立牌右侧后方探头旁观、手搭板边、胸前圆牌完全被遮挡、仅露右侧小半张侧脸与发梢头饰呆毛及下方一小角深色尾尖，可见面积约 8%（≤10%），左上受光与道具向右下落影一致。非文字小偏差：盾牌画成带裂纹的闭合盾牌而非半开，警示三角内带常规感叹号图形（纯图形符号，无文字数字）。候选原图均已移至 `/tmp/barking-cover-1221/`，库内临时 `vibe_images/` 已清空删除；选用件复制为 `publish/00-cover.png`。
- **视觉复核覆盖边界（重要）**：候选 2 曾通过第 2 轮异家族视觉复核；候选 3 是因第 3 轮反向 BLOCKER 在视觉累计预算 **2/2 轮用完后**重出的封面，按 `harness.md` 6.3“累计视觉最多两轮”不再跑第 3 轮视觉模型，改由主执行方完成原尺寸、3 倍放大、240px 宽缩略图与四宫格对比自查（已通过），并提交第 4 轮（最后一轮）反向复核核对文字一致性。封面最终像素与缩略图效果请 Develata 终审重点过目；封面为 AI 生成，发布时需声明 AI 生成。
- **2x–4x 放大逐字核对**：对候选 3 用 `sips` 裁出标题区并放大 3 倍（存 `/tmp/barking-cover-1221/crop-title-v3-3x.png`，未放大裁片 `/tmp/barking-cover-1221/crop-title-v3.png`）逐字核对：第一行 `VS Code开文件夹`（`V`、`S`、一个空格、`C`、`o`、`d`、`e` 后紧接开、文、件、夹四字，共 11 个字符，3 倍放大下 `V/S/C` 大写、`o/d/e` 小写清晰无误），第二行 `可执行代码？`（5 汉字＋中文全角问号 `？`），第三行 `已修复`（已、修、复三字笔画完整，`已` 与 `己/巳` 区分清楚）；三行拼接逐字等于正文标题 `VS Code开文件夹可执行代码？已修复`（20 字，封面排版中 `Code` 与“开”之间仅有字体字侧距留白、无多余字符）。全图未见任何其他文字、字母、数字、条码、品牌标志、logo、国旗、水印或真人脸（信封上亦无收件人栏、邮票或条码）。候选 2 的旧核对件 `/tmp/barking-cover-1221/crop-title-v2-3x.png` 仅作历史留档。
- **`cover-compare` 与缩略图对比结果**：最终候选 3 执行 `barking cover-compare docs/2612/1221 /tmp/barking-cover-1221/candidate-3.png --out /tmp/barking-cover-1221/compare-3.png` 生成 1218／1219／1220 与候选 3 对比图 `/tmp/barking-cover-1221/compare-3.png`：与 1218 工业机台暖色场景、1219 复古纸书放大镜与印章、1220 像素婚礼舞台在画风、构图和色块上都明显不同；240px 宽缩略图 `/tmp/barking-cover-1221/thumb-240-v3.png` 下 `VS Code开文件夹`／`可执行代码？`／`已修复` 三行粗黑标题均一眼可读。历史候选 2 四宫格对比件为 `/tmp/barking-cover-1221/compare-2.png`。


## 正式配图（按 `publish/` 文件名升序）

| 序号 | 文件 | 内容 | 对应正文 |
|---|---|---|---|
| 00 | `publish/00-cover.png` | 封面（B 组，拟物版面＋浅色底＋标题嵌进立牌不透明板面＋看板娘探头旁观，候选 3） | 标题「VS Code开文件夹可执行代码？已修复」 |
| 01 | `publish/01-roundup.png` | 速览聚合图，共 9 条（2 条主帖在前并标“详见后页”＋7 条速览：6 条 L1、1 条 L3） | 主帖小标题＋速览 7 条（级别见事实清单“速览”节，卡面不印级别） |
| 02 | `publish/02-bark-1.png` | 吠点卡：AI IDE（2 条） | 一、吠点段 |
| 03 | `publish/03-event-1.png` | 事件卡：Pluto 盘点 AI 编辑器补丁状态（2 段含「对你」） | 一、事实段与「对你」 |
| 04 | `publish/04-pluto-kiro.png` | 批注截图：Pluto 盘点表 Grok Build 与 Kiro 两行状态与回复 | 一、Kiro 状态栏称含修复组件但尚未经测试确认、同行回复栏按重复问题关闭；Grok Build（原 Cursor 桌面版）3.34.14 实测行与 12月14日 HackerOne 报告行 |
| 05 | `publish/05-vscode-ghsa-fix.png` | 批注截图：GHSA-3grj-pfwj-fffm 摘要与触发条件 | 一、受影响的 VS Code（1.145.2 及更早）信任保护前可运行攻击代码、打开恶意文件夹前提与无需启动调试或运行任务 |
| 06 | `publish/06-bark-2.png` | 吠点卡：Google（2 条） | 二、吠点段 |
| 07 | `publish/07-event-2.png` | 事件卡：正文小标题「谷歌云博客称 AI 答案分流点击后被删」，卡面小标题「博客称 AI 答案分流点击后被删」（配 tag `Google`，2 段含「对你」） | 二、事实段与「对你」 |
| 08 | `publish/08-google-wayback-click.png` | 批注截图：谷歌云被删博客“网站与爬虫”契约与点击减少原句 | 二、契约是网站与爬虫的约定、原句泛指 AI 答案引擎（未点名谷歌搜索，Wayback 存档本地重排渲染） |
| 09 | `publish/09-liz-reid-stable.png` | 批注截图：Liz Reid 博客“自然点击总量同比相对稳定”与限定 | 二、搜索负责人旧话口径及同页承认部分网站下降（补核边界说明） |

## 原始底图与截取记录（不上传，留在 `images/` 上一级）

| 底图文件 | 来源与截取方式 | 尺寸 | 文字层与用途 |
|---|---|---|---|
| `pluto-kiro-raw.png` | `https://pluto.security/blog/ai-ides-zero-click-rce/`（A 组 headless Chrome 在线截取完整表 `pluto-full` 后按块 69-70 裁切，2026-12-23 00:53 北京时间） | 1444×1183 | `sources/text-layer/pluto-kiro-raw.tsv`；含表头 Vendor/IDE/Status/Reported/Response、全部 6 行与 `Status as of December 21, 2026.`；本图未改像素，作 `publish/04-pluto-kiro.png` 底图 |
| `vscode-ghsa-fix-raw.png` | `https://github.com/microsoft/vscode/security/advisories/GHSA-3grj-pfwj-fffm`（A 组在线截取 `ghsa-main` 块 33-40，2026-12-23 00:53 北京时间） | 1469×955 | `sources/text-layer/vscode-ghsa-fix-raw.tsv`；含 Summary、Details、Patches、Workarounds 四节完整文字；作 `publish/05-vscode-ghsa-fix.png` 底图 |
| `google-wayback-click-raw.png` | Wayback 快照 `https://web.archive.org/web/20261221010113/https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn`（B 组；原快照带 Wayback 工具栏且 `id_` 原样回放页样式表加载失败，故从已存原件 `sources/b-wayback-cdn.html` 逐字抽出 H1、可见日期 December 15, 2026、两位作者及头衔与前四段正文，去工具栏后内联本地 CSS 重排为 `wayback-clean-local` 再截块 2-9，2026-12-23 00:58 北京时间） | 1914×961 | `sources/text-layer/google-wayback-click-raw.tsv`；文字逐字来自存档 DOM（未改字、未改顺序，仅排版重排）；作 `publish/08-google-wayback-click.png` 底图，页脚 `source` 已明示“Wayback 存档本地重排渲染” |
| `liz-reid-stable-raw.png` | `https://blog.google/products-and-platforms/products/search/ai-search-driving-more-queries-higher-quality-clicks/`（主执行方用 `barking shot` 在线 `lizwide` 宽视口截取连续块 20-21，2026-12-23 01:09 北京时间） | 979×682 | `sources/text-layer/liz-reid-stable-raw.tsv`；连续未跳块，含小标题 `Traffic trends from Google Search` 与 L675 全段；作 `publish/09-liz-reid-stable.png` 底图 |
| `pluto-rce-trigger-raw.png` | Pluto 报告同上 URL（A 组截取块，正文 L96/L100/L102 机制说明与 `Twelve days later` 自述） | 1440×703 | `sources/text-layer/pluto-rce-trigger-raw.tsv`；备用底图未选用（主帖一批注额度 2 张已满，相关内容已在事实段覆盖） |
| `pluto-versions-raw.png` | Pluto 报告同上 URL（A 组截取 L90 `roughly 40 versions ago`、版本对比图与 L92 图注） | 1448×1078 | `sources/text-layer/pluto-versions-raw.tsv`；备用底图未选用（图内文字为 `<img>` 位图文字、不在 DOM 文字层中，且主帖一以 Kiro/报告时间线批注优先） |
| `pluto-mitigation-raw.png` | Pluto 报告同上 URL（A 组截取 L174/L176 `product.json` 自查与浏览器/一次性虚拟机建议） | 1422×644 | `sources/text-layer/pluto-mitigation-raw.tsv`；备用底图未选用（`对你` 段已采用微软 GHSA 官方 Workarounds 为主依据） |
| `liz-reid-clicks-raw.png` | Liz Reid 博客同上 URL（B 组 `block` 多块拼接 `7-13,16-17,19`，跨段省略块 14-15 与 18） | 1253×1850 | `sources/text-layer/liz-reid-clicks-raw.tsv`；备用底图未选用（窄高拼接图在批注模板会触发底图压缩过低告警，且跨段省略不如连续块适合“原图未改”批注；改用连续的 `liz-reid-stable-raw.png`） |
| `google-editorial-lapse-raw.png` | TechCrunch 报道原页（B 组连续块 11-13，含谷歌发言人声明与 TechCrunch 点评段，属 L4 媒体刊载声明） | 1166×1034 | `sources/text-layer/google-editorial-lapse-raw.tsv`；备用底图未选用（本期 4 张批注全部优先选 L1/L3 一手原页，L4 声明句已在事实段明确写“据 TechCrunch 报道”并在事实清单标 ⚠️） |
