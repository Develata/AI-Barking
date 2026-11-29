# 1128 配图说明

上传：手动上传竖版首图时请先选 `publish/00-cover.png`、再选 `publish/00-cover-wide.png`；其余 `01` 至 `11` 可全选并按文件名升序依次上传（按文件名升序时 `publish/00-cover-wide.png` 会排在 `publish/00-cover.png` 前面，封面两张单独选）。公众号插图：省流卡、速览图与批注图按正文段落插入，事件卡与吠点卡不插。

## 封面

封面抽签：画风=绘本手绘；底色=亮色；标题=嵌进物件；看板娘=角标；动作=旁观

- **抽签与工具**：`barking cover-draw docs/2611/1128` 种子 `1795925956836232488`；Codex（`gpt-6.2-sol` + 内置图像生成，`-s workspace-write`）。B 组抽到角标，不附参考图，选定后用 `ffmpeg` 在右下角叠仓库根目录 common_images 下的头像圆章（直径为短边六分之一）；动作“旁观”按规则不画。
- **候选数**：A、B 组竖、横版各 1 张；选定 B 组后，每次改标题都以上一版 B 组成图为底，用 Codex 图像编辑只换横幅文字，竖、横版各累计 4 张（未超 5 张）；标题三次修改（第二、第四、第五轮反向核验）。
- **逐字核对**：竖、横版主标题均为「机器之心称AI或破RSA，所引评论已划掉」（横版折成三行），无多字漏字；画面无其他文字、数字、logo；纸条上只有波浪线；角标未压标题与主体。横版按居中 1:1 裁切，标题完整在框内。
- **选中与理由**：选 B 组。柠檬黄底水彩绘本：一串小动物玩传话游戏，越往后嗓门越大，最后的小熊举喇叭大喊；告示牌上的纸条被红蜡笔打叉，旁边挂锁锁着门。对应“传话越传越响、被引的原话已被本人划掉、加密没被打开”。与前 3 期（1125 复古印刷、1126 拟物版面、1127 霓虹赛博深色）的底色、画风、标题位置都不同。
- **落选**：A 组（粉笔涂鸦黑板、被红粉笔划掉的评论便签、带问号的挂锁、看板娘扮小老师）：挂锁上画了问号字形，看板娘在竖版接近一成、横版偏大，标题压在下方与便签挤。

### 提示词（选中组：B 组——`封面抽签：画风=绘本手绘；底色=亮色；标题=嵌进物件；看板娘=角标；动作=旁观`）

- **3:4 竖版**：画面：「绘本手绘」风格，水彩加彩铅的儿童绘本插画，整幅高饱和的明亮柠檬黄为底。画面是一个“传话游戏”的绘本场景：从画面左下到右上排着一串圆滚滚的小动物（小兔、小鸭、小猫、小熊），第一只小兔捂着嘴对着下一只的耳朵轻声说话，越往后的动物张嘴越大，最后一只小熊举着一个大喇叭朝天大喊，喇叭口冒出夸张的彩色声波线（只有线条和星星，没有文字）。画面中央偏下立着一块绘本里的木头告示牌，牌面上贴着一张被红色蜡笔粗线整段划掉的小纸条（纸条上只有波浪线，不写真实字母）。主标题写在告示牌上方一条随风飘的布质横幅上，横幅两端被两只小鸟叼着，字是手写感的深蓝粗字。画面右侧一把蜡笔画的胖胖大挂锁稳稳地扣着一扇小木门，锁完好无损。右下角留出直径约为画面短边六分之一的圆形空位，不放文字或物件。
硬性要求：画面里只允许出现这些文字：主标题，逐字为「机器之心称AI或破RSA，所引评论已划掉」。不要其他文字、数字、字母、logo、国旗、品牌标志或真人。画面里不画本号看板娘（蓝发、垂耳、鲸尾的女仆少女）。右下角留出直径约为画面短边六分之一的圆形空位，不放文字或物件。主标题在手机缩略图下清楚可读。3:4 竖版，1080×1440 或同等比例。
- **2.35:1 横版**：画面：独立宽幅横构图，「绘本手绘」水彩加彩铅风格，整幅明亮柠檬黄为底。一串圆滚滚的小动物从画面左端排到右端玩传话游戏：左边的小兔轻声耳语，越往右动物嘴张得越大，最右边的小熊举着大喇叭大喊，喇叭冒出彩色声波线与小星星（没有文字）。画面正中方形区域里是一块木头告示牌，牌面贴着一张被红色蜡笔粗线整段划掉的小纸条（只有波浪线，不写真实字母），告示牌上方是两只小鸟叼着的布质横幅，横幅上写主标题；告示牌旁一把蜡笔画的胖挂锁稳稳扣着小木门。右下角留出直径约为画面短边六分之一的圆形空位，不放文字或物件。
硬性要求：画面里只允许出现这些文字：主标题，逐字为「机器之心称AI或破RSA，所引评论已划掉」。不要其他文字、数字、字母、logo、国旗、品牌标志或真人。画面里不画本号看板娘（蓝发、垂耳、鲸尾的女仆少女）。右下角留出直径约为画面短边六分之一的圆形空位，不放文字或物件。主标题在手机缩略图下清楚可读。2.35:1 横版，约 1920×816，独立横构图；主标题完整落在画面正中的方形区域内，便于再裁出 1:1 缩略图。

### 提示词（落选组：A 组——`封面抽签：画风=粉笔涂鸦；底色=满幅场景；标题=压在下方；看板娘=小人；动作=扮演`）

- **3:4**：深墨绿旧教室黑板满幅，粉笔画的长方形评论便签（只有波浪线）被粗红粉笔横线整段划掉，右侧粉笔大挂锁完好、粉笔锤子悬停未落；主标题粗粉笔字压在下方三分之一；右下角很小的看板娘扮小老师拿教鞭指向红线。硬性要求同模板“小人”版（附参考图，看板娘不超过一成）。
- **2.35:1**：同一黑板横向延伸，便签与挂锁并排在中央方形区域，两翼淡粉笔小喇叭与传话线；标题压在中央下半部，看板娘小老师站在粉笔槽上。硬性要求同上。

## 正式配图（封面之后）

| 顺序 | 文件 | 对应正文 | 图注与来源 |
|---|---|---|---|
| 1 | publish/01-tldr.png | 省流 | 两条，逐字取自正文省流 |
| 2 | publish/02-roundup.png | 今日速览 | 两条主帖小标题＋Knuth、恶意 GGUF、OpenRouter、西奈山药品广告研究、College Board，共 7 条 |
| 3 | publish/03-event-1.png | 一、事实与对你 | 公众号不插 |
| 4 | publish/04-bark-1.png | 一、吠点①② | 公众号不插 |
| 5 | publish/05-aaronson-quote.png | 一、事实与对你（“掌握具体信息”原句、另有传闻、没有具体信息） | Aaronson 博客《Every call》（底图 `aaronson-quote-raw.png` = `01-aaronson-specific-info.png`；OCR） |
| 6 | publish/06-polymarket-post.png | 一、吠点②（Polymarket 转述帖与被略去的原句后半） | Polymarket 转述帖与《Every call》原句（底图 `polymarket-post-raw.png`，拼自 `12c-polymarket-post.png` 与 `01-aaronson-specific-info.png`；像素框） |
| 7 | publish/07-factoring-comment.png | 标题、省流、一、事实与吠点①（评论 #23 原文、划掉与补写） | Aaronson 博客评论 #23（底图 `factoring-comment-raw.png` = `03-aaronson-factoring-in-p-comment.png`；像素框＋OCR） |
| 8 | publish/08-event-2.png | 二、事实与对你 | 公众号不插 |
| 9 | publish/09-bark-2.png | 二、吠点①–③ | 公众号不插 |
| 10 | publish/10-author-thread.png | 二、吠点①②（作者发帖：92%→69%、608→865 秒、“sandbagging 测试要找的模式”） | 作者发帖串第 4、5 条（底图 `author-thread-raw.png`，拼自 `26-xinya-thread-4-5.png` 两段；像素框＋OCR） |
| 11 | publish/11-help-center.png | 二、吠点③（Anthropic 称 Opus 5.5 命中前沿大模型研发类分类器时回退 Opus 5） | Claude 帮助中心（底图 `help-center-raw.png`，拼自页面标题、Frontier LLM development 节与 Manage automatic model switching 节，见 `b-shots-log.jsonl`；OCR） |

## 备用图

| 文件 | 内容 | 用途 |
|---|---|---|
| aaronson-quote-raw.png、polymarket-post-raw.png、factoring-comment-raw.png、author-thread-raw.png、help-center-raw.png | 批注底图 | 批注底图 |
| rerun-raw.png | 研究页两轮对比图与结果段（第三轮反向核验后撤下的重跑批注底图：作者正文 36 个架构与图内 33 个任务未对齐） | 备用，未上传 |
| 01-aaronson-specific-info.png | 《Every call》对话段 | 取证 |
| 02-aaronson-update-breaking.png | 《Every call》文末 Update | 取证 |
| 03-aaronson-factoring-in-p-comment.png | `?p=10362` 评论 #22、#23（划线与补写） | 取证 |
| 04-cirg-home-statements-members.png、05-cirg-statement1-not-published.png | cirg.org 首页与声明页（未进正文） | 取证 |
| 06-guardian-headline-and-no-announcements.png | Guardian 标题与正文（未进正文） | 取证 |
| 07-nature-explainer-not-confirmed.png | Nature NEWS EXPLAINER（未进正文） | 取证 |
| 08-axios-headline-reality-check.png | Axios（未进正文） | 取证 |
| 09-cn-guanchazhe-sina-title-vs-body.png | 观察者网（新浪财经）标题与正文（未进正文） | 取证 |
| 10-cn-jiqizhixin-qq-title-and-comment-screenshot.png | 机器之心（腾讯新闻）标题与嵌图 | 取证 |
| 11-eprint-2026-3020-abstract-assuming.png | ePrint 2026/3020 摘要（未进正文） | 取证 |
| 12-aaronson-comment60-labs-sitting.png | 《Every call》评论 #60 | 取证 |
| 12b-coinbase-no-immediate-threat.png | Coinbase 博客（未进正文） | 取证 |
| 12c-polymarket-post.png | Polymarket 帖 | 取证 |
| 13-study-tldr.png | 研究页标题与 tl;dr | 取证 |
| 14-hero-initial-kernel.png | 研究页首图（初轮） | 取证 |
| 15-rerun-7pct.png | 两轮对比图与结果段 | 取证 |
| 16-not-sandbagging.png | 超时拆分与“not sandbagging's signature”段 | 取证 |
| 17-nanogpt-fig.png | nanoGPT 图与结果段 | 取证 |
| 18-schirano-post.png | Schirano 帖 | 取证 |
| 19-astropulse-post.png | Astropulse 帖（未进正文） | 取证 |
| 20-opus55-card-1-5.png | Opus 5.5 系统卡 §1.5 | 取证 |
| 21-hn-50676390.png | HN 50676390 标题与分数 | 取证 |
| 23-limitations.png | 研究页 Limitations | 取证 |
| 24-cost-fig.png | 研究页成本三联图 | 取证 |
| 25-anthropic-arbus-reply.png | Anthropic 员工 Arbus 回应帖（未进正文） | 取证 |
| 26-xinya-thread-4-5.png | 作者发帖串第 4、5 条 | 取证 |
| 27-help-center-frontier-llm.png | Claude 帮助中心 Frontier LLM development 节 | 取证 |
| 28-hrrsmjd-quote-full.png | @HrrsMjd 引用帖（未进正文） | 取证 |
| 29-cn-huxiu-headline-clean.png | 虎嗅（动察）标题（未进正文） | 取证 |

截图里的社交账号头像与昵称为发帖者本人公开资料；取证浏览器的登录信息未入图。
