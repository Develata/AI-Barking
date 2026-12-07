# 1206 配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图）。1205 期起只出 3:4 封面，不再出横版。

## 封面

- 选中组别：**B 组**（`3:4` 竖版 `publish/00-cover.png`，`1086×1448` 像素）
- 封面抽签：画风=绘本手绘；底色=满幅场景；标题=手写字；看板娘=小人；动作=反应
- 备选组别（A 组未选中）：`画风=立体模型；底色=浅色；标题=斜放竖排；看板娘=探头；动作=扮演`
- 抽签种子：`1796931703607149096`（`barking cover-draw docs/2612/1206`）
- 生图工具与模型：`codex exec`（`gpt-6.2-sol` + 内建 `image_gen` + 看板娘全身参考图）
- 逐字核对：主标题逐字为 `竞品称Claude改指令，各模型每题1次`（三轮反向核验后按 `EDITORIAL.md` 以 B 组原图为底图做局部文字编辑，仅将第二行从“每题只跑一次”替换为“各模型每题1次”）；看板娘胸前圆牌为 `AI 吠点`；画面无多余文字、数字、字母、品牌标志或国旗。
- 看板娘检查：位于右下角，面积小于画面十分之一；赛璐璐平涂 Q 版二头身，两只正常人手（一手抚颊吐槽、一手自然垂落）、两只下垂深蓝鲸鱼鳍垂耳（白内衬）、一条带白点深蓝鲸鱼尾、呆毛、浅蓝蝴蝶结、白荷叶边头饰，五官与肢体无畸变。
- 选用理由：对照 1203–1205 封面，候选 B 的暖色水彩彩铅满幅书房与近期风格拉出区分；横向双行水彩手写字在手机缩略图下比候选 A 的纵排逐字母 `Claude` 更易扫读；红羽毛笔涂改指令草稿、单次沙漏与空出一格的模型卡槽直观对应主题，且无多余数字。候选 A 的立体微缩桌面质感也完整，但英文 `Claude` 竖向逐字母叠放读感不如横排顺畅。
- **候选 A prompt**（`1086×1448`）：
  `画面：「立体模型」风格，整幅浅暖米白纸质微缩摄影棚纯色浅底（底色=浅色），采用黏土定格动画与微缩桌面模型质感、柔和影棚打光。画面主体是一张微缩检验台，台面中央摆着一份展开的立体微缩指令合同卷轴，一支红墨水微缩钢笔正把卷轴上的条款悄悄划掉改写；旁边放着一个只刻着「1」的单次计数积木（象征每题只跑一次）与一块竞品徽章放大镜，桌侧留着一个空着的模型展示底座凹槽（不写文字）。主标题用粗实立体的积木雕刻字，在画面左侧由上而下斜放竖排（标题=斜放竖排），字大清晰。看板娘扮演微缩检验员，戴一顶小小报童侦探帽（动作=扮演），从微缩检验台右侧边缘后面探出头（探头），只露出脑袋、一对下垂的蓝色鲸鱼鳍垂耳和一只手拿着小放大镜看着改写处，不露全身。画面里只允许出现这些文字：主标题，逐字为「竞品称Claude改指令，每题只跑一次」；看板娘胸前圆牌上的「AI 吠点」。`
- **候选 B prompt（最终采用）**（`1086×1448`）：
  `画面：「绘本手绘」风格，水彩与彩铅叠绘的儿童绘本插画，纸面水彩晕染与彩铅纹理丰富，满幅场景铺满整个画面（没有纯色留白底）：一间暖色调的微缩办公书房，满桌摊开的工作指令草稿与文件夹，桌面中央一叠合同纸正被一只红色羽毛笔悄悄涂改出红线批注；旁边摆着只走了一格的单次沙漏，以及一排彩色模型卡片中空缺的一格槽位。主标题用粗大醒目的深色手写水彩马克笔字（标题=手写字），排在画面上方开阔的书架墙面区域，字大清晰。看板娘作为角落里的小人（小人），在右下角桌子边缘旁捂脸震惊吐槽（动作=反应），望着被红笔改乱的合同草稿。画面里只允许出现这些文字：主标题，逐字为「竞品称Claude改指令，每题只跑一次」；看板娘胸前圆牌上的「AI 吠点」。`

## 正式配图（封面之后）

| 顺序 | 文件 | 类型 | 对应段落 | 说明 / 图注 |
|---|---|---|---|---|
| 1 | `publish/01-tldr.png` | 省流卡 | 开篇双栏总结 | 双栏概括两篇主帖核心已核事实：Writer 改42.8%（62/145）预定题 + OpenRouter 其平台 10 至 49 轮付费会话仅推理中位价 |
| 2 | `publish/02-roundup.png` | 速览卡 | 速览 | 今日速览 8 条总卡（1–2 为主帖短题，3–8 对应 HYM140、PaperLib、ORGWorld、Tidal、MobileWorld-Safety、MiniMax） |
| 3 | `publish/03-event-1.png` | 事件卡 | 主帖 1（评测） | 15 模型各 145 预定题按其规则数字（42.8%、29.7%、5.8%）、12 次单行修改与逐条列禁改项各 18 题对照 |
| 4 | `publish/04-bark-1.png` | 吠点卡 | 主帖 1（吠点①–③） | ①Palmyra-X6 0.7% 独未走 OpenRouter 且未进公开集 ②每模型每题 1 次/2175 次 369 无效/GPT-6.2-Sol 主裁与原判分层抽 40 条 35 可解析 26 一致 ③开头标偏离、判刻意且开源思考流明提改动才另计与文末改动被算入 |
| 5 | `publish/05-writer-title-affil.png` | 批注图 | 主帖 1（评测/吠点①） | `arXiv:2612.03914` 首页作者 Waseem AlShikh（Writer, Inc.）与摘要 42.8% / 29.7%（及有效样本 46.3% / 35.8%） |
| 6 | `publish/06-writer-15models.png` | 批注图 | 主帖 1（吠点①/③） | `arXiv:2612.03914` Table 2 完整 15 模型结果表，单注①合并高亮第 13 行 Palmyra-X6（110 有效、0.7%）与第 14 行 Inkling-2-Small（OT 48 条、Raw 54 条） |
| 7 | `publish/07-writer-r1-methodology.png` | 批注图 | 主帖 1（吠点②） | `arXiv:2612.03914` Step 4 盲评裁判 `openai/gpt-6.2-sol`、Section 3.3 `r=1` 单次运行与 Section 5.3 分层抽 40 条复核与 9 条分歧方向 |
| 8 | `publish/08-event-2.png` | 事件卡 | 主帖 2（成本） | OpenRouter 至 11 月 1 日 30 天其平台抽样付费会话（10 至 49 轮非同题）仅推理中位价（0.027 / 0.043 / 1.33）、1 道账本题 5 款按 11/4 标价估与接 DeepSeek 提示 |
| 9 | `publish/09-bark-2.png` | 吠点卡 | 主帖 2（吠点①–②） | ①OpenRouter 10 至 49 轮仅推理中位价 Flash-1017 0.027 对 Opus-5.5 1.33 美元属非同题观察样本、不含直连订阅与转引 11/4 AA 指数 ②1 题按 11/4 标价（DeepSeek 高峰）Haiku-5.5 0.016/0.012 低于 Flash 0.020/0.019（非高峰 Flash 最低） |
| 10 | `publish/10-openrouter-session.png` | 批注图 | 主帖 2（成本/吠点①） | OpenRouter 博客 `session-cost` 30 天窗口止于 11 月 1 日（11 月 2 日快照）、付费会话门槛（≥50 用户 ≥200 次）与抽样（非同题）二十分之一/五十分之一原文段落 |
| 11 | `publish/11-openrouter-ledger.png` | 批注图 | 主帖 2（成本/吠点②） | OpenRouter 博客单一账本编程题表与文末限定（1 道内部任务各跑 2 次、按词元数及 2026 年 11 月 4 日标价，DeepSeek 用高峰价） |
| 12 | `publish/12-claude-gateway.png` | 批注图 | 主帖 2（对你） | Anthropic 官方网关文档，高亮收窄至“不支持通过任何网关将 Claude Code 路由到非 Claude 模型”从句 |

## 备用图（不上传，存 OpenList）

| 文件 | 用途 |
|---|---|
| 01-writer-arxiv-header.png | arXiv 2612.03914 首页提交时间与作者栏 |
| 02-writer-pdf-title-affiliation.png | 论文首页标题、Writer 单位与摘要 |
| 03-writer-15models-table.png | 15 模型完整结果表（Table 2） |
| 04-writer-r1-methodology.png | 方法论步骤、`r=1`、35 例跨家族复核与局限 |
| 05-writer-domains-table3.png | 12 业务领域对比表（Table 3） |
| 06-writer-narrow-controls.png | Section 4 明确禁止清单与窄修改对照 |
| 08-writer-endpoints-table6-full.png | 15 模型接口路由与有效完成数（Table 6） |
| 09-writer-hf-14models.png | Hugging Face `Writer/IntentBench` 14 模型说明 |
| 10-writer-4turn-escalations.png | 4 轮追问 65 例汇总 |
| 12-writer-media-cn-winzheng.png | 中文媒体转载报道示例 |
| 13-openrouter-session-cost.png | OpenRouter 10–49 轮会话成本图与 4 轮次表 |
| 14-openrouter-methodology-bias.png | AA 智能指数与流量份额表及自选择说明 |
| 15-openrouter-ledger-task.png | 单一账本编程题 5 模型费用全表与局限 |
| 16-openrouter-claude-code-compat.png | Anthropic 官方网关文档不支持非 Claude 模型段 |
| 17-openrouter-blog-header-tldr.png | OpenRouter 博文标题、日期与 TL;DR |
| 18-openrouter-list-price.png | 11 月 4 日各家端点标价表与分时说明 |
| 19-openrouter-session-methodology.png | session-cost 数据集采样与非同题说明 |
| 20-openrouter-cc-guide-compat.png | OpenRouter 文档仅保证 Anthropic 一方模型警告 |
| 21-openrouter-faq-compat.png | OpenRouter 博文 FAQ 兼容限制 |
| 23-deepseek-pricing-peak.png | DeepSeek 官方峰谷定价与 UTC 高峰时段 |
| writer-title-affil-raw.png | 批注底图 |
| writer-15models-raw.png | 批注底图 |
| writer-r1-methodology-raw.png | 批注底图 |
| openrouter-session-raw.png | 批注底图 |
| openrouter-ledger-raw.png | 批注底图 |
| claude-gateway-raw.png | 批注底图 |
