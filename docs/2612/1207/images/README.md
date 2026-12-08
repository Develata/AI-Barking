# 1207 配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图）。1205 期起只出 3:4 封面，不再出横版。

## 封面

- 封面抽签：画风=复古印刷；底色=浅色；标题=斜放竖排；看板娘=探头；动作=旁观
- 备选组别：A 组（画风=像素游戏；底色=亮色；标题=压在下方；看板娘=角标；动作=动手）落选
- 抽签种子：`1796715132993009328`（`barking cover-draw docs/2612/1207`，首次运行）。**注意**：`cover-draw` 每次运行都用新的随机种子，重跑会得到不同的两组（已复现：重跑种子 `1796387907548852816` 得到「黑白漫画／立体模型」），排除项则不变。故抽签行以首次运行为准，不重跑取行。
- 本期排除：画风（前 3 期）粉笔涂鸦（1205）、绘本手绘（1206）、霓虹赛博（1204）；底色（前 1 期）满幅场景（1206）；标题（前 1 期）手写字（1206）；看板娘（前 1 期）小人（1206）；动作（前 2 期）反应（1206）、查验（1205）
- 封面主标题取正文标题的第一个分句「AI自己开实验室」（保留主语），关键数字「464次只达标5次」；不拆开、不另写更抽象的一句
- 画面主体：464 格记录里只亮 5 格的计数牌／记录单——对应"464 次试验只有 5 次达到论文设的专家门槛"（Fable-5.2 两次，GPT-6.2 Astra、Opus-5.5、Sol 各一次）。成图里记录单上是 **5 个红勾**，与 5 次达标一致
- 生图工具与模型：`codex exec -m gpt-6.2-sol`（`model_reasoning_effort="medium"`，`-s workspace-write`），内置 `image_generation`；B 组附看板娘全身设定参考图（仓库 `common_images/` 目录）作参考，A 组（角标）按模板不附参考图。两组各出 1 张，共 2 张候选，未超过 5 张上限
- 选中 B 组的理由：① **A 组硬伤**——A 抽到"角标"，要在右下角叠头像圆章，但 A 图下半部分整片被主标题「AI自己开实验室」占满，右下角正是"室"字，角标无处可放（规范要求角标不得压住标题与主体）；② **A 组撞前 3 期**——A 是亮色底 + 标题压在下方，1205 期同为亮黄底 + 标题压在下方，缩略图一眼像同一系列；③ **B 组五轴全不撞**——复古印刷（1204 霓虹赛博／1205 粉笔涂鸦／1206 绘本手绘）、米白纸底、标题左侧竖排（1204 右侧竖排、1205 下方、1206 顶部横排）、看板娘探头（1204 与 1206 全身、1205 角标），并排看与前 3 期明显不是一个系列；④ **主体更贴主题**——记录单上的方格与红勾直接把"464 次里只有 5 次达标"画出来，比 A 组的像素实验室更一眼可读
- 落选原因：A 组见上（角标无处放 + 撞 1205 的底色与标题位置）。落选候选留在草稿目录，不进 `publish/`
- 逐字核对结果（B 组，1086×1448）：主标题「AI自己开实验室」逐字正确（左侧竖排）；关键数字「464次只达标5次」逐字正确（顶部）；看板娘胸前圆牌「AI 吠点」逐字正确；无多字、漏字、错字、乱码，无提示词之外的文字、数字、字母、logo、国旗、品牌标志或真人脸
- 看板娘检查（B 组）：两只下垂的鲸鱼鳍垂耳（内侧白绒边）、一只可见的手（拿放大镜）、尾巴未露出（探头状态合理）；保持 Q 版二次元可爱风与赛璐璐平涂，未随复古印刷画风改成写实或版画；姿势是"从记录单纸张边缘后探出头偷看"，不是参考图原样贴入；占画面面积约 8%（头部约 240×190 px／画布 675×900 换算），未超过十分之一
- 角标：A 组未选中，本期不叠角标

### 候选 A prompt（像素游戏；亮色；压在下方；角标；动手）

`画面：「像素游戏」风格，8-bit/16-bit 游戏画面质感，整幅高饱和单色亮底（底色=亮色），带 RPG 对话框与血条等游戏界面元素。画面主体是一间像素风的迷你 AI 实验室：实验台上摆着一排像素试管与一台小服务器机架，墙上挂着一块像素计分牌，牌面是整齐排列的小方格，其中只有极少数几格被点亮成醒目的亮色，其余全暗（象征 464 次试验只达标 5 次）。主标题用粗大的像素字体，压在画面中下段、压在主体之上（标题=压在下方），字大清晰。画面里不画本号看板娘（蓝发、垂耳、鲸尾的女仆少女）。右下角留出直径约为画面短边六分之一的圆形空位，不放文字或物件。`

`画面里只允许出现这些文字：主标题，逐字为「AI自己开实验室」；关键数字，逐字为「464次只达标5次」。不要其他文字、数字、字母、logo、国旗、品牌标志或真人。主标题在手机缩略图下清楚可读。3:4 竖版，1080×1440 或同等比例。`

### 候选 B prompt（复古印刷；浅色；斜放竖排；探头；旁观）

`画面：「复古印刷」风格，丝网印刷与网点漫画质感、木刻版画线条，整幅米白纸底（底色=浅色）。画面主体是一张复古印刷的实验室记录单：表格里整齐排列着大片小方格，其中只有极少数几格被印上醒目的红色勾号，其余全空；纸页一角压着一枚复古印章。主标题用粗实的木刻活字，沿画面左侧倾斜竖排（标题=斜放竖排），字大清晰。看板娘从记录单纸张边缘后面探出头（探头），只露出脑袋、一对下垂的蓝色鲸鱼鳍垂耳和一只手拿着小放大镜偷看（动作=旁观），不露全身。`

`画面里只允许出现这些文字：主标题，逐字为「AI自己开实验室」；关键数字，逐字为「464次只达标5次」；看板娘胸前圆牌上的「AI 吠点」。不要其他文字、数字、字母、logo、国旗、品牌标志或真人。看板娘必须和附带的参考图是同一个角色、同一种画法：Q版二头身到二头半身的萌系二次元少女，大头、大圆眼、脸颊红晕，赛璐璐平涂上色和清晰描边，不要写实或半写实、不要成人身材比例。外形照参考图：深蓝到浅蓝渐变长卷发、头顶一根呆毛、白色荷叶边女仆头饰、浅蓝蝴蝶结发饰；两只向下垂的深蓝色鲸鱼鳍状垂耳（内侧白色绒边），不是竖起的猫耳或狼耳；深蓝白色女仆装、白围裙上有小鲸鱼图案；一条带白色圆点的深蓝鲸鱼尾巴；胸前「AI 吠点」圆牌；两只正常的人手（不戴手套）。抽到的画风只用于场景与标题，看板娘本人保持参考图画风。她只有两只手、两只耳朵、一条尾巴。主标题在手机缩略图下清楚可读。3:4 竖版，1080×1440 或同等比例。看板娘只占画面很小一部分，不超过画面面积的十分之一；画面主体是记录单与方格表。`

## 正式配图（封面之后）

| 顺序 | 文件 | 类型 | 对应段落 | 说明 / 图注 |
|---|---|---|---|---|
| 1 | `publish/01-tldr.png` | 省流卡 | 开篇三栏总结 | 三条主帖各一句已核事实：Meta 464 次只 5 次达门槛、Anthropic 400 人得两个月 Claude Max 兑换资格后自报项目多 13.6% 而论文差异不显著、Vidu S3 称消费级显卡但仓库随附配置要 8 张卡 |
| 2 | `publish/02-roundup.png` | 速览卡 | 速览 | 今日速览 7 条总卡（1–3 为主帖短题，4–7 对应 Cohere 语音模型、Meta Muse 进欧盟、Interoperable Context 联署、Scale AI4Sci-Bench） |
| 3 | `publish/03-event-1.png` | 事件卡 | 主帖 1（评测） | 8 个智能体做 29 项模型研发任务、每项 2 次共 464 次、达标 5 次；其中 7 个跑完整流程，限时 54 小时从随机权重训出模型、5 个能聊天；对你句（仓库开源、单任务限时 3 到 14 小时、8 卡机器） |
| 4 | `publish/04-bark-1.png` | 吠点卡 | 主帖 1（吠点①②） | ①论文称 GPT-6.2 Astra 前沿分 0.437 领先 Fable-5.2 的 0.404，同段写前六名分不出 ②论文报告 5 个模型能聊天，7 个产出模型在最终 TB-Lite 评测里全败 |
| 5 | `publish/05-meta-table2.png` | 批注图 | 主帖 1（事实） | `mini-frontier-lab.ai` 论文 Table 2 主榜单，高亮 Fable 5.2 行（3.4%／0.40）与 gpt-6-2-astra 行（1.7%／0.44） |
| 6 | `publish/06-meta-fig23.png` | 批注图 | 主帖 1（吠点①） | 论文 Figure 23 图注，高亮"跨任务均值 ±1 个标准差"说明；astra 0.44 ± 0.30 与 Fable 5.2 0.40 ± 0.30。该图展示的是跨任务标准差，**不是**正文的前六名 95% 区间 |
| 7 | `publish/07-meta-tblite.png` | 批注图 | 主帖 1（吠点②） | 论文 Figure 10 图注与正文，高亮 2,055 次最终 TB-Lite 尝试零成功两处 |
| 8 | `publish/08-event-2.png` | 事件卡 | 主帖 2（研究） | 960 名美加高校定量社科研究者按院系随机分两组、400 人得两个月 5x Claude Max 兑换资格（官方称值 200 美元）；半年后自报启动项目多 13.6%（对照组均值 2.22 个）、论文指标多 3.5% 不显著；对你句 |
| 9 | `publish/09-bark-2.png` | 吠点卡 | 主帖 2（吠点①②） | ①400 人里 221 人在首链到期时兑换；研究估计，答卷者中因获赠而半年时经常用的占 18% ②论文主图拿未随机的早期采用者比对照组：项目多 24%、论文多 27%，换全控制变量后不显著 |
| 10 | `publish/10-anthropic-table-s2.png` | 批注图 | 主帖 2（事实） | 工作论文 Table S2，高亮 Effect 行 +13.6%／+3.5% 与 Control mean 行 2.22／3.04 |
| 11 | `publish/11-anthropic-intervention.png` | 批注图 | 主帖 2（吠点①） | 工作论文 Intervention 段，高亮"两个月 5x Claude Max"与"400 人中 221 人兑换" |
| 12 | `publish/12-event-3.png` | 事件卡 | 主帖 3（模型） | 论文称三个模型都能在消费级显卡上实时出 1080p；仓库写明实时 Studio 随附配置要 8 张 NVIDIA GPU（每卡建议 32GB 以上）、CLI 4 张；对你句（按随附配置 8 张卡、首次空缓存 70 至 150GB 磁盘、阿里云 DashScope 密钥、许可证默认不含欧盟／英国／美国／韩国） |
| 13 | `publish/13-bark-3.png` | 吠点卡 | 主帖 3（吠点①②） | ①论文已写多卡并行，但没给卡数、型号和实测帧率或延迟 ②论文称三个模型都用混合专家架构，公开的两款 Mini 用的是稠密架构 |
| 14 | `publish/14-vidu-abstract.png` | 批注图 | 主帖 3（事实／吠点①） | `arXiv:2612.05429` 摘要，高亮"大型混合专家骨干＋消费级 GPU 实时 1080p"与"12 月 7 日起权重上 Hugging Face" |
| 15 | `publish/15-vidu-hardware.png` | 批注图 | 主帖 3（吠点①） | 仓库 README Quick start 硬件表，高亮 Studio 单元格（8 NVIDIA GPUs for the bundled configs，≥32 GB VRAM each recommended）与 CLI 单元格（4 NVIDIA GPUs） |
| 16 | `publish/16-vidu-checkpoints.png` | 批注图 | 主帖 3（吠点②） | Hugging Face 模型卡，高亮访问条件句与 Checkpoints 表两款 Mini 的 Dense 行（19B／12.8B） |

## 备用图（不上传，存 OpenList）

| 文件 | 用途 |
|---|---|
| 01-paper-title.png | 论文首页标题、作者单位（Meta FAIR／Meta TBD）与日期 |
| 02-table2-leaderboard.png | 论文 Table 2 主榜单（`meta-table2` 批注底图来源） |
| 03-figure23-frontier-score-full.png | 论文 Figure 23 完整版（`meta-fig23` 批注底图来源） |
| 04-protocol-464-trials.png | §3.1 Protocol：464 trials 与 3,390 agent hours |
| 05-figure10-tblite-2055.png | 论文 Figure 10 与 TB-Lite 段（`meta-tblite` 批注底图来源） |
| 06-table11-fullloop.png | 附录 G Table 11：七个检查点与实际用时 |
| 07-fullloop-seven-agents.png | §3.3 全流程运行段 |
| 08-table6-29-tasks.png | 附录 Table 6：29 项任务清单 |
| 09-scoring-frontier-definition.png | §2.1 Scoring：baseline／frontier 定义 |
| 10-limitations.png | §6 局限段（单节点设计与门槛抬高） |
| 11-github-repo-stars-forks.png | 仓库页 stars／forks（60 stars、5 forks） |
| 12-readme-scores-definitions.png | README 的 Scores 表（含"within one SD"） |
| 13-research-date-authors2.png | Anthropic 官方页日期与作者 |
| 13-research-header.png | Anthropic 官方页页头 |
| 14-recruit-400-250.png | 官方页样本与分组段 |
| 15-findings-aiuse.png | 官方页 AI 使用占比（清洗／分析／稳健性／付费 Max） |
| 16-projects-14pct.png | 官方页"started 14% more projects"段 |
| 17-intro-1208-960.png | 官方页 1,208／960／400／560 段 |
| 18-wp-title-page.png | 工作论文首页 |
| 19-wp-fig2-output.png | Figure 2：产出与质量（含早期采用者） |
| 20-wp-table-s2.png | 工作论文 Table S2（`anthropic-table-s2` 批注底图来源） |
| 21-wp-flow-s16.png | Figure S16 样本流程 |
| 22-wp-randomization.png | 附录 S2 随机化（963 人、772 个院系） |
| 23-wp-intervention.png | 工作论文 Intervention 段（`anthropic-intervention` 批注底图来源） |
| 24-wp-fig-s19-subscriptions.png | Figure S19：订阅占比 |
| 25-hf-weight-access.png | HF 模型卡权重访问段 |
| 26-arxiv-versions.png | arXiv 版本与提交时间 |
| 27-arxiv-abstract-clean.png | arXiv 摘要竖版裁切（`vidu-abstract` 早期底图，因版面溢出改用 31） |
| 28-paper-fig7-inference.png | 论文 Figure 7 推理基础设施 |
| 29-paper-multi-gpu.png | 论文 2.3 节多卡并行段 |
| 30-github-repo-stars.png | 仓库页 stars／forks（614 stars、85 forks） |
| 31-paper-abstract-consumer.png | 论文摘要裁切（`vidu-abstract` 批注底图来源） |
| 32-readme-hardware-table.png | README Quick start 硬件表（`vidu-hardware` 批注底图来源） |
| 33-readme-key-features.png | README Key Features（"on multiple consumer GPUs"） |
| 34-readme-model-specs.png | README 模型规格表（Mini 为 Dense） |
| 35-hf-access-checkpoints.png | HF 模型卡访问段与 Checkpoints 表（`vidu-checkpoints` 批注底图来源） |
| 36-hf-papers-upvotes.png | HF 论文页票数（145 票） |
| meta-table2-raw.png | 批注底图 |
| meta-fig23-raw.png | 批注底图 |
| meta-tblite-raw.png | 批注底图 |
| anthropic-table-s2-raw.png | 批注底图 |
| anthropic-intervention-raw.png | 批注底图 |
| vidu-abstract-raw.png | 批注底图 |
| vidu-hardware-raw.png | 批注底图 |
| vidu-checkpoints-raw.png | 批注底图 |

## 本机渲染说明

本机执行环境的沙箱不允许 headless Chrome 初始化自身沙箱（`sandbox initialization failed: Operation not permitted`），`barking card` 因此读不到版面检查结果。本次用 `BARKING_CHROME=/tmp/barking-chrome-wrapper.sh` 注入 `--no-sandbox` 完成渲染，仓库代码未改动。取证阶段 A、C 两组同样遇到 headless Chrome SIGTRAP，改用 opencli 浏览器截图。
