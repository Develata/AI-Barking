# 1205 配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图，其后 `01` 至 `12`）。1205 期起只出 3:4 封面，不再出横版。

## 封面

封面抽签：画风=粉笔涂鸦；底色=亮色；标题=压在下方；看板娘=角标；动作=查验

- **抽签与工具**：`barking cover-draw docs/2612/1205`（种子 1796466099293541456），未重抽。Codex CLI（`gpt-6.2-sol` medium + 内置图像生成，`-s workspace-write`；A 组抽到角标不附参考图，B 组附看板娘全身参考图），标题经读者稿检查与第一轮反向核验后冻结为「两家AI公司称找到加密弱点，没说哪种」再出图；A、B 各 1 张，共 2 张候选（1086×1448）。
- **逐字核对**：A 组主标题两行粗黑马克笔手写体「两家AI公司称找到／加密弱点，没说哪种」压在画面下方，裁出放大核对与正文标题逐字一致，无多字、漏字、错字；便利贴放大 3 倍看为空白，画面无其他文字、数字、字母或 logo；两只涂鸦手只画到袖口，无人脸。选定后按 `templates/codex-cover.md` 第 4 步用 ffmpeg 在右上角叠头像圆章（直径为短边六分之一），未压标题与主体。
- **画面与事实**：明黄底上缠满挂锁锁链的涂鸦地球（保护互联网的密码技术），锁链中段一处被几张空白便利贴盖住、只露出一截裂纹，两侧伸进的手都指向锁链却看不出是哪一把——对应“称找到弱点，没说哪种”。
- **选中与理由**：选 A 组。高饱和明黄底与粗黑手写标题在缩略图里最醒目；与前 3 期（1202 红金年画、1203 暖金深棕油画、1204 浅色霓虹）一眼可分。
- **落选**：B 组（复古丝网印刷深蓝金库墙 + 红丝绒帘遮住一片挂锁 + 看板娘戴猎鹿帽举放大镜探头，标题印在旧报纸上）：标题与胸牌清楚、看板娘一手一耳可见约占一成弱，但金色挂锁配深红帘的暖金暗色调与 1203 接近，看板娘从右缘探头的构图与 1202 相同，系列感过强。

### 提示词（选中组：A 组——`封面抽签：画风=粉笔涂鸦；底色=亮色；标题=压在下方；看板娘=角标；动作=查验`）

- **3:4 竖版**：画面：「粉笔涂鸦」风格，整幅高饱和明黄色墙面为底，上面是粗白色马克笔与黑色粉笔的街头涂鸦，线条手绘、略带蹭痕。主体是一个用涂鸦画成的大地球，外面缠着一条由几十把挂锁串成的锁链（表示保护互联网的加密）。锁链上有一把挂锁裂开了，但好几把锁上都盖着一张空白的便利贴，把锁身挡住，只从其中一张便利贴边缘露出一截裂纹，看不出到底是哪一把。画面两侧各伸进一只粗线条涂鸦的手（不画脸、不画人），都指着锁链，却没有一只指向具体哪把锁。主标题用粗大的黑色马克笔手写体，压在画面下方三分之一处、横跨锁链下沿，字大清晰。画面右上角留出直径约为画面短边六分之一的圆形空位，不放文字或物件。 画面里只允许出现这些文字：主标题，逐字为「两家AI公司称找到加密弱点，没说哪种」。不要其他文字、数字、字母、logo、国旗、品牌标志或真人。画面里不画本号看板娘（蓝发、垂耳、鲸尾的女仆少女）。主标题在手机缩略图下清楚可读。3:4 竖版，1080×1440 或同等比例。

### 提示词（落选组：B 组——`封面抽签：画风=复古印刷；底色=深色；标题=嵌进物件；看板娘=探头；动作=扮演`）

- **3:4 竖版**：画面：「复古印刷」风格，像上世纪中叶的丝网印刷侦探片海报，网点阴影、套色略有错位、纸张颗粒，深夜蓝黑色为底。主体是一面巨大的老式金库墙，墙上整齐挂满一排排黄铜挂锁，像一张锁组成的网，守护着墙后透出微光的地球轮廓（表示保护互联网的加密）。墙前垂下一块厚重的深红色天鹅绒帘子，遮住了其中一片挂锁，只在帘子边缘露出一道发亮的裂纹，让人看不出到底是哪一把锁裂了。画面下方前景是一张摊在桌上的老报纸，报纸头版的大号粗体通栏标题就是主标题（标题嵌进物件：报纸头条），字大清晰，套色印刷感。看板娘扮演侦探，从帘子右侧边缘后面探出头（探头），戴一顶侦探猎鹿帽，只露出脑袋、一只垂耳和一只举着放大镜的手，盯着帘子缝里的那道裂纹。 画面里只允许出现这些文字：主标题，逐字为「两家AI公司称找到加密弱点，没说哪种」；看板娘胸前圆牌上的「AI 吠点」。不要其他文字、数字、字母、logo、国旗、品牌标志或真人。看板娘必须和附带的参考图是同一个角色、同一种画法：Q版二头身到二头半身的萌系二次元少女，大头、大圆眼、脸颊红晕，赛璐璐平涂上色和清晰描边，不要写实或半写实、不要成人身材比例。外形照参考图：深蓝到浅蓝渐变长卷发、头顶一根呆毛、白色荷叶边女仆头饰、浅蓝蝴蝶结发饰；两只向下垂的深蓝色鲸鱼鳍状垂耳（内侧白色绒边），不是竖起的猫耳或狼耳；深蓝白色女仆装、白围裙上有小鲸鱼图案；一条带白色圆点的深蓝鲸鱼尾巴；胸前「AI 吠点」圆牌；两只正常的人手（不戴手套）。抽到的画风只用于场景与标题，看板娘本人保持参考图画风（2026-10-27 起）。她只有两只手、两只耳朵、一条尾巴。主标题在手机缩略图下清楚可读。3:4 竖版，1080×1440 或同等比例。看板娘只占画面很小一部分，不超过画面面积的十分之一；画面主体是挂满黄铜挂锁、被帘子遮住一片的金库墙。

## 正式配图（封面之后）

| 顺序 | 文件 | 对应正文 | 图注与来源 |
|---|---|---|---|
| 1 | publish/01-tldr.png | 省流 | 两条，逐字取自正文 |
| 2 | publish/02-roundup.png | 今日速览 | 两条主帖小标题＋MAI-Transcribe-2.5、Hatchery、Freehand、Pipedream 密钥泄露、巴西法院判谷歌、克雷研究所黎曼猜想，共 8 条 |
| 3 | publish/03-event-1.png | 一、事实与对你 | 逐字取自正文 |
| 4 | publish/04-bark-1.png | 一、吠点①② | 逐字取自正文 |
| 5 | publish/05-joint-statement.png | 一、标题、省流与事实（各自发现部分互联网加密有弱点；对公众无即时威胁） | Anthropic 官网联合声明（底图 `joint-statement-raw.png` 裁自 `01-joint-statement.png` 正文栏；OCR + rects） |
| 6 | publish/06-chrome-p256.png | 一、对你与吠点①（Chrome “打算”不再信任签发机构的 P-256 密钥） | 谷歌安全博客（底图 `chrome-p256-raw.png` = `05-chrome-p256-distrust.png`；OCR） |
| 7 | publish/07-schneier-p256.png | 一、吠点②（Schneier 听来的“已被破解”；密码学家的“破解”定义不同） | Schneier 博客补记（底图 `schneier-p256-raw.png` = `03-schneier-p256-full.png`；OCR） |
| 8 | publish/08-event-2.png | 二、事实与对你 | 逐字取自正文 |
| 9 | publish/09-bark-2.png | 二、吠点①②③ | 逐字取自正文 |
| 10 | publish/10-doomers-price-oct.png | 二、事实（10月10日存档写10万美元起） | web.archive.org 快照 2026-10-10（底图 `doomers-price-oct-raw.png` = `15-doomers-price-oct.png`；OCR） |
| 11 | publish/11-doomers-price-now.png | 二、省流、事实与吠点①（现写起价20万美元） | Doomers 报价页（底图 `doomers-price-now-raw.png` = `14-doomers-price-now.png`；OCR） |
| 12 | publish/12-doomers-seeding.png | 二、吠点②（先铺给80到100个指定账号，此后靠自己传开） | Doomers TypeSafe 案例页（底图 `doomers-seeding-raw.png` = `18-launch-seeding.png`；OCR） |

## 备用图（不上传，存 OpenList）

| 文件 | 用途 |
|---|---|
| joint-statement-raw.png、chrome-p256-raw.png、schneier-p256-raw.png、doomers-price-oct-raw.png、doomers-price-now-raw.png、doomers-seeding-raw.png | 批注底图 |
| 01-joint-statement.png | Anthropic 联合声明正文 |
| 02-joint-not-publishing.png | 联合声明“不公布方法”段 |
| 03-schneier-p256-full.png | Schneier 博文补记全段 |
| 04-nbc-anonymous.png | NBC 匿名来源段 |
| 04-nbc-headline-standfirst.png | NBC 标题与导语（取证组编号重复，保留原名） |
| 05-chrome-p256-distrust.png | Chrome 对 P-256 签发机构的计划 |
| 06-openssh-change.png | OpenSSH 提交 5b63da2（默认算法改动，未发布） |
| 07-letsencrypt.png | Let's Encrypt 算法公告 |
| 08-exaggeration-cn.png | 财联社稿（21财经转载）标题“将淘汰加密算法P-256”与首段 |
| 09-nsa-csa-curves.png | NSA 咨询文件第 1 页（曲线清单，PDF 渲染） |
| 09-schneier-implies-break.png | Schneier 博文推论段（取证组编号重复，保留原名） |
| 10-chrome-server-keys.png | Chrome 对网站自身 P-256 密钥“强烈建议”段 |
| 11-openssh-composite.png | OpenSSH 提交 fc6f265 提交信息 |
| 12-exaggeration-cn-21jingji.png | 21世纪经济报道联合声明稿标题与正文前段（含记者署名，媒体公开署名） |
| 13-tornikeo-blog.png | Tornike 博文开头 |
| 14-doomers-price-now.png | Doomers 现行报价页 |
| 15-doomers-price-oct.png | 报价页 10 月 10 日存档 |
| 16-doomers-clients.png | Doomers 首页客户名单 |
| 17-doomers-label.png | TypeSafe 案例页“every compensated post carries X's paid partnership label” |
| 18-launch-seeding.png | TypeSafe 案例页铺帖段 |
| 19-x-embed-typesafe.png | TypeSafe 发布帖（官方匿名嵌入，未登录） |
| 20-tornikeo-cootsnuck-inference.png | 博文引用论坛网友“至少10万”段 |
| 21-tornikeo-launch-flow.png | 博文所述发布流程 |
| 22-tornikeo-creator-rates.png | 博文所列创作者报价 |
| 23-doomers-faq-label.png | Doomers FAQ 付费标签条 |
| 24-x-embed-tavus-truffle-tacit.png | 另三家发布帖（官方匿名嵌入，三帖拼合） |

取证截图的捕获记录见 `../sources/capture-log-a.md`、`capture-log-b.md`、`a-shots-log.jsonl`、`b-shots-log.jsonl`。
