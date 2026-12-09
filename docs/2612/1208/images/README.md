# 1208 配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图）。只出 3:4 封面。

## 封面

- 封面抽签：画风=东方传统；底色=深色；标题=手写字；看板娘=角标；动作=查验
- 备选组别：B 组（画风=霓虹赛博；底色=满幅场景；标题=顶部横排；看板娘=小人；动作=扮演）落选
- 抽签种子：`15977181063924912170`（`barking cover-draw docs/2612/1208`，首次运行）
- 封面主标题即正文标题「读者用AI挑书错，Knuth读不过来」（读者稿检查后定稿，保留主语）；副标题「抽查：多是重复报告」，对应公告原句 “Random sampling indicates that the vast majority of errors that have been reported in recent weeks are repeats of issues already submitted by others.”
- 画面主体：夜里书斋，成堆报错纸条由发光纸鹤（代表 AI）衔着涌进窗、淹没案前老学者，纸条张张相同、盖同样的朱红小圆印（重复报告）。学者为编辑插画风（水墨淡彩，一眼可见是画），无台词
- 生图工具与模型：`codex exec -m gpt-6.2-sol`（`model_reasoning_effort="medium"`，`-s workspace-write`），内置 `image_generation`；A 组（角标）按模板不附参考图，B 组附看板娘全身设定参考图。两组各出 1 张，共 2 张候选，未超过 5 张上限
- 选中 A 组的理由：① 与前 3 期（1205 亮黄、1206 暖色绘本、1207 米白印刷）对比，A 是唯一的深色水墨，缩略图一眼可分；② 主体（被纸条淹没的人）占画面大头，标题在深色顶部，手机缩略图下清楚；③ 右下角留白完整，角标不压标题与主体
- 落选原因：B 组画面同样贴题，但 1204 已用过霓虹赛博，信封洪流与传送带细节多、缩略图下主体不如 A 集中。落选候选留在草稿目录，不进 `publish/`
- 逐字核对结果（A 组，1086×1448，标题区裁出放大 2 倍）：主标题「读者用AI挑书错，Knuth读不过来」逐字正确；副标题「抽查：多是重复报告」逐字正确；纸条上只有格线与墨点，书脊无字；无多字、漏字、错字、乱码，无提示词之外的文字、数字、字母、logo、国旗、品牌标志或真人照片
- 角标：`barking cover-badge … --corner br`，头像圆章放右下角留白处，复核未压住标题与主体

### 候选 A prompt（东方传统；深色；手写字；角标；查验）——选中

`东方传统画风，取明清水墨淡彩书斋图的笔意：深墨色夜晚底色，宣纸肌理，墨色晕染。画面主体是一间夜里的书斋：一位年迈学者（编辑插画风，一眼可见是画；光头、细框眼镜、白发鬓角，穿深色毛衣）坐在案前，案上几册厚厚的大部头书，只画书脊色块、不画任何书名文字。成百上千张写满小格子的纸条正从窗外如雪片般涌进来，由许多发着淡蓝光的小纸鹤衔着飞入（纸鹤代表 AI），纸条在案上、地上堆成小山，几乎把学者淹没；他一手扶额，一手举着放大镜看其中一张。近处那几堆纸条张张相同，每张都盖着同样的朱红小圆印，暗示大多是重复的报告。画面上方以毛笔手写体横排主标题，墨色饱满、白色或米白色字，字大清楚；主标题下方一行较小的朱红毛笔字作副标题。右下角留出直径约为画面短边六分之一的圆形空位，不放文字或物件。 画面里只允许出现这些文字：主标题，逐字为「读者用AI挑书错，Knuth读不过来」；副标题，逐字为「抽查：多是重复报告」。不要其他文字、数字、字母、logo、国旗、品牌标志或真人。纸条上的格子只画线条和墨点，不写可辨认的字。画面里不画本号看板娘（蓝发、垂耳、鲸尾的女仆少女）。主标题在手机缩略图下清楚可读。3:4 竖版，1080×1440 或同等比例。`

### 候选 B prompt（霓虹赛博；满幅场景；顶部横排；小人；扮演）——落选

`霓虹赛博画风，取雨夜赛博朋克邮件分拣中心的气氛：满幅场景，没有纯色留白。画面主体是一座巨大的分拣大厅：几十台发着霓虹青光的 AI 终端吐出无数发光信封，沿着交错的传送带汇成洪流，全部涌向画面下方一张孤零零的老式木书桌；桌上摞着几册厚厚的大部头书（只画书脊色块，不画书名文字），一位年迈学者（编辑插画风，一眼可见是画；光头、细框眼镜、白发鬓角，穿深色毛衣）被信封堆埋到胸口，手里还捏着一支红笔。传送带上的信封大多一模一样，都亮着同一个品红色的重复标记（两个叠在一起的方块图形，不是文字），暗示大多是重复报告。画面顶部横排主标题，粗体、霓虹描边，字大清楚；主标题下方一行较小的副标题。画面左下角一个很小的看板娘小人扮演分拣员：戴着分拣员的小帽，双手抱着一枚大印章，正往一封信封上盖“重复”图形的印（印面只是两个叠方块图形，不是文字），表情忙乱。 画面里只允许出现这些文字：主标题，逐字为「读者用AI挑书错，Knuth读不过来」；副标题，逐字为「抽查：多是重复报告」；看板娘胸前圆牌上的「AI 吠点」。不要其他文字、数字、字母、logo、国旗、品牌标志或真人。看板娘必须和附带的参考图是同一个角色、同一种画法：Q版二头身到二头半身的萌系二次元少女，大头、大圆眼、脸颊红晕，赛璐璐平涂上色和清晰描边，不要写实或半写实、不要成人身材比例。外形照参考图：深蓝到浅蓝渐变长卷发、头顶一根呆毛、白色荷叶边女仆头饰、浅蓝蝴蝶结发饰；两只向下垂的深蓝色鲸鱼鳍状垂耳（内侧白色绒边），不是竖起的猫耳或狼耳；深蓝白色女仆装、白围裙上有小鲸鱼图案；一条带白色圆点的深蓝鲸鱼尾巴；胸前「AI 吠点」圆牌；两只正常的人手（不戴手套）。抽到的画风只用于场景与标题，看板娘本人保持参考图画风（2026-10-27 起）。她只有两只手、两只耳朵、一条尾巴。主标题在手机缩略图下清楚可读。3:4 竖版，1080×1440 或同等比例。看板娘只占画面很小一部分，不超过画面面积的十分之一；画面主体是被发光信封洪流淹没的学者书桌`

## 正式配图（封面之后）

| 顺序 | 文件 | 类型 | 对应段落 | 说明 / 图注 |
|---|---|---|---|---|
| 1 | `publish/01-tldr.png` | 省流卡 | 开篇省流 | 三条主帖各一句已核事实：读者用大模型给 Knuth 挑书错、多到他读不完；谷歌自评 Nano-Banana-3 控制颜色输对手、风格化改图输前代；OpenRouter 11月23日那周开放权重模型占平台 78% token（不含匿名模型），按计费闭源仍占近四分之三 |
| 2 | `publish/02-roundup.png` | 速览卡 | 速览 | 今日速览 8 条（1–3 为主帖短题，4–8 为 GitHub 称 Copilot Fusion Max 居 12 月 4 日 AA 编码榜首、Bloomsbury 收 Anthropic 和解首笔款、Niantic Spatial Vega、谷歌 Anneal、斯坦福条款研究） |
| 3 | `publish/03-event-1.png` | 事件卡 | 主帖 1（勘误） | Knuth 公告：大模型让读者报错快到他读不过来、抽查多是别人报过的；11月25日后的报错等更新已知错误表再看；对你句 |
| 4 | `publish/04-bark-1.png` | 吠点卡 | 主帖 1（吠点①②） | ①36氪所转 InfoQ 稿标题称“闭门谢客”，公告暂不看新报错，已有报错他会尽力处理 ②控场 AI 称赏金暂停，公告没提奖金，奖励页仍写首个发现者得十六进制 1 美元、记入虚构银行 |
| 5 | `publish/05-knuth-moratorium.png` | 批注图 | 主帖 1（事实） | Knuth 个人主页 Moratorium 公告，高亮“大模型让读者效率大增、报错提交得比我读得快”“抽查多是别人报过的”“11 月 25 日后提交的暂不看” |
| 6 | `publish/06-knuth-rewards.png` | 批注图 | 主帖 1（吠点②） | TAOCP 页 Rewards 一节，高亮首个发现者得 0x$1.00（十六进制 1 美元，括注 $2.56）、记入 San Serriffe 银行账户 |
| 7 | `publish/07-event-2.png` | 事件卡 | 主帖 2（模型） | 谷歌称 Nano-Banana-3 “最好、最精确”；模型卡内部人工对比的文生图颜色控制与风格化改图分数；对你句（已能用 Gemini 的成年人可用、额度看订阅、标准档 1K 图像输出每张 0.0336 美元） |
| 8 | `publish/08-bark-2.png` | 吠点卡 | 主帖 2（吠点①） | 新智元称“反杀 GPT”；Arena 12月9日榜单单图编辑第 4、文生图第 7 |
| 9 | `publish/09-nb3-blog-best.png` | 批注图 | 主帖 2（事实） | 谷歌官方博客发布文，高亮 “our best and most precise image model yet” |
| 10 | `publish/10-nb3-t2i.png` | 批注图 | 主帖 2（事实） | 模型卡文生图评测表，高亮 Color Control 行：NB3 1033 ± 20.5、GPT-Image-2.5 Sunburst 1146 ± 17.0 |
| 11 | `publish/11-nb3-edit.png` | 批注图 | 主帖 2（事实） | 模型卡编辑评测表，高亮 Stylization 行：NB3 1040 ± 17.5、Nano Banana 2.1 1098 ± 13.0 |
| 12 | `publish/12-nb3-rank.png` | 批注图 | 主帖 2（吠点①） | Arena 单图编辑榜排行表（页面标 2026-12-09），高亮第 4 名 Gemini Nano Banana 3 1,480 |
| 13 | `publish/13-event-3.png` | 事件卡 | 主帖 3（报告） | OpenRouter 宣布年度报告上线、统计范围（3130 万亿 token）；11月23日那周开放权重 78%（不含匿名模型）、按计费闭源近四分之三；对你句 |
| 14 | `publish/14-bark-3.png` | 吠点卡 | 主帖 3（吠点①②） | ①腾讯新闻总结把周值写成“2026年11月” ②凤凰网科技标题称“包揽开源模型超八成用量”，报告是 7 家中国实验室占开放权重 token 的 83%、统计到 11 月 9 日、不含匿名模型 |
| 15 | `publish/15-or-scope.png` | 批注图 | 主帖 3（事实／对你） | 报告引言，高亮统计范围（3.13 quadrillion tokens、2025-12 至 2026-11）与 “While OpenRouter isn't the whole market, we see a broad, cross-model swath of AI usage.” |
| 16 | `publish/16-or-openweight.png` | 批注图 | 主帖 3（事实） | 报告正文，高亮开放权重 73%（11月9日周）／78%（11月23日周）与闭源仍拿近四分之三支出 |
| 17 | `publish/17-or-china.png` | 批注图 | 主帖 3（吠点②） | 报告正文，高亮前十开放权重实验室中七家位于中国、全期 83%、近八周 87%；编注写明全期窗口与不含匿名模型 |

## 备用图（不上传，存 OpenList）

| 文件 | 用途 |
|---|---|
| 01-knuth-moratorium.png | Moratorium 公告全页（`knuth-moratorium` 批注底图来源） |
| 02-knuth-news-drowning.png | Knuth news 页 “Help, I'm drowning!” 段 |
| 03-knuth-musings-lecture.png | Knuth musings 页 12 月讲座条目 |
| 04-stanford-online-lecture-abstract.png | learn.stanford.edu 讲座报名页摘要（含页面笔误 “December 3, 2065”） |
| 05-36kr-infoq-title.png | 36氪所转 InfoQ 稿标题与导语（“闭门谢客”） |
| 06-stanford-online-lectures-note.png | online.stanford.edu 讲座页录像说明（“uploaded … after editing”） |
| 07-knuth-taocp-rewards.png | TAOCP 页 Rewards 一节（`knuth-rewards` 批注底图来源） |
| 08-lw-error-counts.png | LessWrong 听众博文 17／91／200 段（L6，未进正文） |
| 09-lw-stream-private.png | 同上，直播为私享说明 |
| 10-lw-comment-knuth-quotes.png | 同上评论区，在场者转述 Knuth 原话 |
| 11-hn-moratorium-thread.png | HN 50674452《Moratorium》帖标题行与热评 |
| 13-card-model-deps.png | 模型卡 Model dependencies（adapted from Gemini 3.6 Flash） |
| 14-card-eval-method.png | 模型卡评测方法（internal evals、SxS human eval） |
| 15-card-results-t2i.png | 模型卡文生图结果表（`nb3-t2i` 批注底图来源） |
| 16-card-results-edit.png | 模型卡编辑结果表（`nb3-edit` 批注底图来源） |
| 17-card-limitations.png | 模型卡 Known Limitations（含角色一致性不总完美） |
| 18-arena-edit-top.png | Arena 单图编辑榜整页（`nb3-rank` 批注底图来源） |
| 19-arena-t2i-top.png | Arena 文生图榜（NB3 第 7） |
| 20-card-chart-t2i-elo.png | DeepMind 产品页官方 Elo 图（文生图，纵轴从 700 起） |
| 22-card-chart-edit-elo.png | DeepMind 产品页官方 Elo 图（编辑，含 Stylization） |
| 25-report-scope.png | 报告引言统计范围（`or-scope` 批注底图来源） |
| 26-definitions.png | 报告 Definitions（Tokens、Spend 不含 BYOK、Open-weight） |
| 27-openweight-tokens.png | FIG. IV.1 token 份额（末点 78%） |
| 28-openweight-spend.png | FIG. IV.1 Spend 标签（末点闭源 71%） |
| 29-agentic-share.png | FIG. III.3 智能体占比（11 月，未进正文） |
| 30-agentic-classifier.png | FIG. III.2 按 key 行为分类的直方图与表（10 月数据） |
| 31-price-shapley.png | FIG. V.2 单价降幅 Shapley 分解 |
| 32-price-weekly.png | FIG. V.1 付费 token 周均单价 |
| 33-openweight-labs.png | FIG. IV.2 开放权重实验室份额（Full period = DEC 2025–NOV 9） |
| 34-coding-share.png | FIG. IV.7 编程类 token 份额（十大实验室、4 周滚动，Tokens 标签） |
| 35-price-shapley-note.png | FIG. V.2 方法说明展开 |
| knuth-moratorium-raw.png | 批注底图 |
| knuth-rewards-raw.png | 批注底图 |
| nb3-blog-best-raw.png | 批注底图（后补截图） |
| nb3-t2i-raw.png | 批注底图 |
| nb3-edit-raw.png | 批注底图 |
| nb3-rank-raw.png | 批注底图（由 18 裁出排行表；整页底图在卡上被压到 41%，改用此图） |
| or-scope-raw.png | 批注底图 |
| or-openweight-raw.png | 批注底图（后补截图） |
| or-china-raw.png | 批注底图（后补截图） |

收尾已删除 3 张重复或有缺陷的取证图与 1 张弃用批注底图（不存档、不上传），清单见 `sources/README.md`“收尾删除”。
