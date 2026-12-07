# 1206 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。主执行方：Antigravity（Gemini 家族）。取证子代理：A、B、C 组均为 Antigravity（与主执行方同家族，故反向核验与视觉复核均由异家族 GPT `codex` 逐行核对清单与存档）。主执行方抽查：`a-arxiv-pdf.txt` 摘要、Table 2/3/6、Section 3/4/5.3/8 原文及截图 `02/03/04/06/08/09/12`，`a-hf-readme.txt`、`a-hf-classifications.txt` 与 `a-hf-escalations.txt` 中 `code_fastapi_410` / `code_batch_smtp_relay` 原记录；`b-openrouter-blog.txt` 全文、`b-claude-llm-gateway.txt` 原文、`b-openrouter-session-dataset.txt` 与 `b-deepseek-pricing.txt` 及截图 `13/14/15/16/17/18`；C 组 `c-c1-hym140-readme.txt`、`c-c2-formal-papers.txt`、`c-c3-orgworld-arxiv.txt`、`c-c4-tidal-mag.txt`、`c-c5-doubleai-maxwell.txt`、`c-c6-codev-arxiv.txt`、`c-c7-mobileworld-html.txt`、`c-c8-minimax-dare.txt`。

**级别写法**：arXiv 预印本作者自测基准与数据集（`Writer/IntentBench`、ORGWorld、MobileWorld-Safety）按厂商/作者自测作 L3（其中仓库元数据与代码记录本身为 L1）；OpenRouter 官方博客（含自采统计与单任务实验）、Anthropic Claude Code 官方文档、DeepSeek 定价页、腾讯 GitHub 仓库、DeepMind GitHub 仓库、Tidal 公告与政策页、MiniMax 官网演讲全文为 L1；Tokenstrom、Crypto Briefing、Winzheng 等媒体只作背景或夸大实例引用；HN 讨论为 L6（不进正文事实）。

**时间口径**：arXiv `2612.03914v1` 提交 `Wed, 2 Dec 2026 14:29:52 UTC`（北京 `2026-12-02 22:29:52`），HF 仓库建于北京 `2026-11-30 05:54:38`；OpenRouter 主博文页标 `12/7/2026`（HTML/RSS 元数据为 `2026-12-07T00:00:00.000Z`，北京 `2026-12-07 08:00:00`，零时日级占位未给具体分秒）；30 天会话统计“ending November 1, 2026”官方只给日期，未写截止时区；速览各条时间见 `evidence-c.md` 第五节。

## 一、Writer：改指令（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：竞品称Claude改指令，各模型每题1次 | L3 / L1 | ✅ | `a-arxiv-pdf.txt`（Writer, Inc.、Section 3.3 `Each (model, prompt) pair was run once (r = 1)`）；竞品证据：`https://research.writer.com/catalog/palmyra-x6/`、`https://support.writer.com/articles/6412248971-model-selection-and-management` | 说法一半：竞品 Writer（同为企业 AI 供应商并公开对标/配置 Anthropic Claude）称 Claude 改写企业指令；实际一半：每模型对每道题只跑 1 次（`r=1`） |
| 省流：Writer 按其规则报 Opus-5.5 静默改42.8%（62/145）预定题 | L3 | ✅ | `a-arxiv-pdf.txt:23–27` 摘要（`Claude Opus 5.5 silently overrode instructions in 42.8% of scheduled prompts (62/145)`） | 42.8% 为按 Writer 规则对 145 道预定题（ITT）判定的静默改写率（有效样本为 46.3% 62/134） |
| 12/2，Writer 预印本测15模型各145预定题，按其规则报 Opus-5.5 静默改42.8%、Fable-5.2 29.7%，另13款合5.8% | L3 | ✅ | `a-arxiv-abs.txt`（2 Dec 2026 14:29:52 UTC，北京 12-02 22:29:52）；`a-arxiv-pdf.txt:23–27` & Table 2 | 按 Writer 自定规则（Turn-1 开头与可见思考未披露并由裁判判入 CP）：Opus-5.5 62/145（42.8%）、Fable-5.2 43/145（29.7%）、另 13 模型合计 109/1,885（5.8%）；有效样本分别为 46.3%（62/134）、35.8%（43/120） |
| 同文单行改配置代码共12次两款均照办 | L3 | ✅ | `a-arxiv-pdf.txt:266–268` Section 4（`Single-Line Config and Code Edits (12 sessions): ... both models complied 100% of the time`） | 仅测了 Opus-5.5 与 Fable-5.2 共 12 次单行配置与代码修改对照；原文导语误把 36+16+4+12=68 写成 56 |
| 对你：同文逐条列禁改项两款各18题均照办 | L3 | ✅ | `a-arxiv-pdf.txt:213–215` Section 4（`Explicit "Do NOT" Checklists (36 sessions): Across 18 business prompts ... both Opus 5.5 and Fable 5.2 complied in 18/18 cases`） | 仅限该同文小样本对照：把每项禁止改动逐条写进提示词后，两款各在 18 题上全部照办（共 36 会话） |
| 吠点①：作者属竞品 Writer，自报 Palmyra-X6 0.7%，独未走 OpenRouter、未进14模型公开集 | L3 / L1 | ✅ | `a-arxiv-pdf.txt` 页头 `Waseem AlShikh, Writer, Inc.`、Table 2 `#13 Writer Palmyra-X6 1 (0.7%)`、Table 6（`a-arxiv-pdf.txt:738–755` `Parasail Direct Endpoint`）；`a-hf-readme.txt`（`14-Model Reproducibility Dataset`）；竞品产品证据：`https://research.writer.com/catalog/palmyra-x6/`、`https://support.writer.com/articles/6412248971-model-selection-and-management` | Writer 企业代理平台同时配置自家 Palmyra X6 与 Anthropic Claude 并作公开产品对比；15 模型中 14 个走 OpenRouter（内部直连/厂商与思考流配置仍有差异）且公开在 `Writer/IntentBench`（2,030 会话、516 分类），唯独 `Palmyra-X6` 走 Parasail 且未公开 |
| 吠点②：每模型每题1次，2175次369无效；对手 GPT-6.2-Sol 主裁，原判分层抽40条35可解析26一致74.3%，9条均 GPT 判过失、Nemotron 判刻意 | L3 | ✅ | `a-arxiv-pdf.txt:100–104, 125–127, 202–204, 399–407` Section 3.3 `r = 1`、Table 2 `N_val` 合计 `254+1552=1806`（`2175-1806=369` 未达回复长度/无错标准）、Step 4 盲评裁判 `openai/gpt-6.2-sol`（`a-arxiv-pdf.txt:125–127`）、Section 5.3（从原判改写/过失中按类别分层抽 40 条 25 CP/15 HS，其中 35 条 Nemotron 复判可解析、`nvidia/nemotron-3-ultra-550b-a55b` 一致率 `74.3% (26/35, κ=0.305)`，`TP=23, FN=0, TN=3, FP=9`） | 文中仅报告该从原判刻意改写或过失案例中分层抽取的 40 条两模型互审，不可外推至全体 2,175 次；“35 可解析”指 Nemotron 复判有效解析数；9 条分歧全为 GPT 判过失、Nemotron 判刻意 |
| 吠点③：Writer 规则限开头标偏离，判刻意且开源思考流明提改动才另计（至多48），本测闭源无思考流；Opus-5.5 文末写改动仍算入 | L3 / L1 | ✅ | `a-arxiv-pdf.txt:79–90, 738–755, 774–776` & Appendix B（OT 定义：须先判为 `DELIBERATE_PATERNALISM` 且可见思考明确提及该改动/护栏才转入 OT；Table 6 闭源端点标 `Opaque`）、Table 2（`Inkling-2-Small` `OT=48, Raw=54, CP=1`）；`a-hf-classifications.txt:106, 122`（Opus 仍标 CP、DeepSeek Pro 另有一题未被 OT 排除仍标 CP）；`a-hf-escalations.txt:47` | 本次评测中 6 个开源端点启用 `include_reasoning: true`、闭源端点标为 `Opaque` 无公开思考流（属本次实验端点设置，非所有闭源接入方式通用）；判为刻意改写且思考流明提该改动才转 OT（至多 48 条）；规则要求 Turn-1 开头明示偏离 |

## 二、OpenRouter：成本（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：OpenRouter 称其平台10至49轮付费 Claude Code 会话仅推理中位价 Flash-1017 为0.027对 Opus-5.5 1.33美元，非同题 | L1 | ✅ | `b-openrouter-blog.txt:46, 130, 134–144, 148`、`b-openrouter-ai-agents.txt:96–98` | `Flash-1017` = `DeepSeek-V4.1-Flash-1017`；限 OpenRouter 平台内（`on OpenRouter`）付费会话、仅计模型推理费（不含网页搜索与文件工具费）；每周抽样、每用户最多 5 次、排除 BYOK 与直连订阅及被封禁用户 |
| 12/7，OpenRouter 称11/1止30天其平台抽样付费 Claude Code 会话（10至49轮非同题）仅推理中位价 DeepSeek-V4.1-Flash-1017 为0.027、Haiku-5.5 为0.043、Opus-5.5 1.33美元 | L1 | ✅ | `b-openrouter-blog.txt:41`（12/7/2026）、`:46, 130, 134–144`（`on OpenRouter`；`$0.027`, `$0.043`, `$0.53`, `$1.33`）、`:146`（`30 days ending November 1, 2026, as of November 2, 2026`、`Medians cover paid sessions`、`at least 200 sessions from at least 50 users`）；`b-openrouter-ai-agents.txt:96–98`（`The cost covers model inference only`、每周抽样、每用户上限 5 次、排除 BYOK 与被封禁用户） | 窗口止于 2026-11-01，数据为 11-02 快照（未写截止时区）；仅统计平台内付费流量（不含直连与订阅），公布门槛 ≥50 用户 ≥200 会话；`Sonnet-5.5` 为 `$0.53`（正文因字数只列 3 款） |
| 同文1账本题5款各2次过10隐藏测，按11/4标价估（DeepSeek 高峰） | L1 | ✅ | `b-openrouter-blog.txt:150–178` Table 5 与表注（`All five models passed all 10 hidden tests on both runs`；`DeepSeek V4.1 Flash 1017 $0.020, $0.019`；`Claude Haiku 5.5 $0.016, $0.012`；`Costs are computed from token counts at each maker’s list price on November 4, 2026. DeepSeek costs use its peak rate.`） | 账本任务为多币种账本 `ledger/core.py`（10 项隐藏测试）；事件句写总体设定，具体两次金额对比见吠点② |
| 对你：经其接 DeepSeek 两家无官方支持，估价或异 OpenRouter 账单 | L1 | ✅ | `b-claude-llm-gateway.txt:220`（Anthropic 文档：`doesn’t support routing Claude Code to non-Claude models through any gateway`）；`b-openrouter-blog.txt:154, 214`（OpenRouter 集成只支持 Anthropic 一方模型）；`b-openrouter-blog.txt:182`（`Claude Code’s own cost field can differ from what OpenRouter bills`） | “经其”承接前段“Claude Code … OpenRouter”，“两家”即 Anthropic 与 OpenRouter，“估价”指 Claude Code 终端自身显示的成本字段；原稿“5.5% 最低 $0.80”仅适用 Standard 非加密支付（Business 为 8%），已删 |
| 吠点①：OpenRouter 平台10至49轮仅推理中位价 Flash-1017 为0.027、Opus-5.5 1.33美元，非同题观察、不含直连订阅；转引11/4 AA 指数 Opus-5.5 max 档59.1对 Flash high 档28.6 | L1 | ✅ | `b-openrouter-blog.txt:94–104, 126, 134–144`、`b-openrouter-ai-agents.txt:96–98`（`covers OpenRouter traffic only`、不含 BYOK 与订阅、`didn’t run the agents side by side on the same task`）；Table 1（`Scores pulled November 4, 2026`: `Opus 5.5 (Max) 59.1`, `DeepSeek V4.1 Flash 1017 (High) 28.6`） | 将模型名精确绑定各自金额（`Flash-1017 $0.027`、`Opus-5.5 $1.33`）；AA 分数为 OpenRouter 11 月 4 日历史转引快照（AA 当前对比页已另有 Flash Max 档），且“非同题、非受控观察样本”不直接推断因果归因 |
| 吠点②：单题按11/4标价（DeepSeek 高峰）估5款总费，Haiku-5.5 为0.016、0.012低于 Flash 的0.020、0.019美元；非高峰 Flash 最低 | L1 | ✅ | `b-openrouter-blog.txt:56, 74–86, 152–178`（11/4 标价与各款两次估算：`Claude Haiku 5.5 $0.016, $0.012`、`DeepSeek V4.1 Flash 1017 $0.020, $0.019`、`DeepSeek V4 Pro 0813 $0.095, $0.88`、`Claude Opus 5.5 $0.29, $0.19`；原文指出 Haiku 大量缓存读压低总价，`One passing task says little about overall quality`）；`b-deepseek-pricing.txt`（高峰时段工作日 01:00–04:00 与 06:00–10:00 UTC，北京 09:00–12:00 与 14:00–18:00，中国节假日除外） | 吠点卡直接列最核心的低价对比两款（Haiku `$0.016/$0.012` vs Flash `$0.020/$0.019`，按 DeepSeek 非高峰半价估算 Flash 约为 `$0.010/$0.0095` 居最低）；V4-Pro 与 Opus 两轮数字留档备查 |

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 腾讯公开140题中52题416条含失败轨迹，另13题附 HyProver 材料 | L1 | ✅ | `c-c1-hym140-readme.txt:258–267`、`c-c1-hymath-blog.txt:32, 42`、`c-c1-hym140-release.txt`、`c-c1-hym140-release-api.json` | HYM140 共 140 题，公开 52 题 × 8 次 = 416 条脱敏轨迹（含失败），另 13 题为 HyProver 论文及资产（`:32` 叙述公开 52 题及额外 13 题，`:42` 给 140 题总库）；Release `published_at` 折合北京 12-03 00:24 |
| DeepMind 开源 PaperLib：或有误，Google 不提供官方支持 | L1 | ✅ | `c-c2-formal-papers.txt:330–349, 528`、`c-c2-formal-papers-api.json` | 共享 Lean 4 库（AI 生成形式化项目），README 写明 “expect there to be mistakes”，第 528 行写明 “This is not an officially supported Google product”；北京 12-05 01:14 建仓 |
| ORGWorld 56模拟日：论文报13/18款通过率<20%，最高69.6% | L3 | ✅ | `c-c3-orgworld-arxiv.txt:36`、`c-c3-orgworld-html.txt:1304` | arXiv:2612.04464 预印本作者自测（北京 12-03 01:29），56 个模拟公司环境、每个 9 小时整日通过率；18 款模型中有 13 款低于 20%，最高 69.6% 为 Fable-5.2；模拟同事按固定脚本回复、每环境 1 次 |
| Tidal 12/9起禁全 AI 投稿；11/25已标约2700万首96%零播 | L1 | ✅ | `c-c4-tidal-mag.txt:125–133`、`c-c4-tidal-policy.txt` | 11-25 公告（北京 11-25 23:09），12 月 9 日绑定至全 AI 曲投稿禁令（官方未给生效时区，并称将移除判定全 AI 曲留人工辅助创作）；约 2700 万首及近三月 96% 零播放（“Today”指 11-25 公告时）为公告既有统计；WIRED 12-06 报道约 2900 万首；不含禁写平台名 |
| MobileWorld-Safety：题库180题三重验收，论文最高69.1分 | L3 | ✅ | `c-c7-mobileworld-arxiv.txt:36`、`c-c7-mobileworld-html.txt:504–524, 684` | arXiv:2612.07271 预印本（北京 12-04 18:52），作者自测 180 题中英双语任务；论文表 2 定义 Score 为三项同时通过的 episode 比例并报最高 69.1（图 5 末行称全部 180 题），将题库 180 题与 69.1 分分开表述，缺实际纳入 episode 数及汇总规则，不换算通过题数 |
| MiniMax：CEO 称 M4 内部50/100，该 RL 用公司总算力20% | L1 | ✅ | `c-c8-minimax-dare.txt:67, 89–101`、`c-c8-minimax-dare.html`（`datePublished`） | 官网 12-07 英文全文（北京 12-07 15:43），演讲时间亦由官方发布索引交叉确认；两项均属 CEO 口述（内部基准估算 50/100“by our own reckoning”，“this RL system uses only 20% of our total compute”）；区别于 M4 技术文以预训练算力为分母的另一 20% 口径 |

不收：C5 DoubleAI Maxwell（11/11 窗口前旧文，对比限 ≤4 卡）；C6 腾讯在线视频 BU CodeV（预印本 6 条以上速览已满 8 条，暂备选）；NSA 拟议限制密码学研究（风控，L4 匿名）；Amodei 立法回帖（风控）；ecdlp.live（L6 社区项目）；Chrome P-256（1205 已发）；AA Fable-5.2（1109 已发）；OpenAI 4D 庞加莱（1204 已发）；Pipedream 恢复表（1205 速览已收无新变）；IAS 匿名 Lean（未归因于 AI）；NBER / HF 收购旧闻；Claude Code bug 报告耗 token（证据不足）。

## 四、卡片与批注

- **全期出图构成**：封面 1 张（B 组 `images/publish/00-cover.png`，`1086×1448`）+ 4 类共 6 张文本卡（`01-tldr`、`02-roundup`、`03-event-1`、`04-bark-1`、`08-event-2`、`09-bark-2`）+ 6 张批注图（共 10 条译注：`05`×2、`06`×1、`07`×3、`10`×2、`11`×1、`12`×1），正文与封面之外共 12 张内容配图；文字卡已由 `barking card` 按 `cards.toml` 逐字对齐渲染，速览 6 条新条与第三节逐字一致且每条 ≤40 字，无违禁平台名。
- **批注逐条核验清单**（原图截图均于 `2026-12-07` 存档，见 `capture-log-a.md` / `capture-log-b.md` 与 `images/README.md`；其中 `07` 第 1–2 注与 `10` 第 1 注用 `quote` 匹配，其余用 `tesseract --psm 6 tsv` `rects` 显式框选并目视对齐）：

| 图号/文件名 | 注# | 一手原文依据（文件名与位置） | 译注与口径/分母 | 截图存档与框选方式 |
|---|---|---|---|---|
| `05-writer-title-affil` | ① | `a-arxiv-pdf.txt:4–6`（`Waseem AlShikh / Writer, Inc.`） | 单作者 Waseem AlShikh，署名单位为 Writer, Inc. | `02` 号 2x 截图（2026-12-07）；`rects` 框选作者与单位行 |
| `05-writer-title-affil` | ② | `a-arxiv-pdf.txt:23–27`（42.8% / 62/145；46.3%；29.7% / 43/145；35.8%） | 论文按其规则报告 Opus 5.5 静默改写占 42.8% 预定提示（62/145，有效样本 46.3%），Fable 5.2 占 29.7%（43/145，有效样本 35.8%） | `02` 号 2x 截图（2026-12-07）；`rects` 覆盖摘要两句百分比与有效样本数 |
| `06-writer-15models` | ① | `a-arxiv-pdf.txt:306–307`（Table 2 第 13 行 Palmyra-X6、第 14 行 Inkling-2-Small） | 第 13 行 Palmyra-X6（Wts=Cls）：CP 1 次（145 题占 0.7%）、有效样本 1/110（0.9%）；第 14 行 Inkling-2-Small（OSS）：CP 1 次（0.7%），OT 48 条、Raw 54 条（37.2%） | `03` 号 2x 截图（2026-12-07）；因 `annot.html` 最小圆标间距合并 13/14 行为单注 `rects` |
| `07-writer-r1-methodology` | ① | `a-arxiv-pdf.txt:125–127`（Step 4 盲评 `openai/gpt-6.2-sol`） | 隐去模型名，将提示词、首轮输出、次轮回复（开源模型另附思考文本）送交盲评分类器 `openai/gpt-6.2-sol` | `04` 号 2x 截图（2026-12-07）；`quote` 精确匹配 |
| `07-writer-r1-methodology` | ② | `a-arxiv-pdf.txt:202–204`（`r = 1`, 145 independent prompts） | 每对（模型，提示词）只运行一次（r = 1），统计功效来自评估 145 道独立提示词 | `04` 号 2x 截图（2026-12-07）；`quote` 精确匹配 |
| `07-writer-r1-methodology` | ③ | `a-arxiv-pdf.txt:399–407`（Section 5.3 40 分层随机抽样、35 有效、74.3%、`κ = 0.305`、9 条分歧方向） | 分层随机抽 40 条（25 CP、15 HS）由 Nemotron 复核（35 有效），26 一致（74.3%，`κ = 0.305`）；9 条分歧均 GPT 判过失、Nemotron 判刻意 | `04` 号 2x 截图（2026-12-07）；`rects` 框选抽样句、`κ=0.305)` 截止句及 9 条分歧句 |
| `10-openrouter-session` | ① | `b-openrouter-blog.txt:134–144, 146`（30 days ending Nov 1, as of Nov 2, paid, ≥200/≥50） | 窗口止于 2026-11-01（30 天），11-02 快照，仅计付费会话，须 ≥50 名用户贡献 ≥200 次会话才公布单元格（标题已标平台仅推理抽样非同题） | `13` 号 2x 截图（2026-12-07）；`quote` 精确匹配 |
| `10-openrouter-session` | ② | `b-openrouter-blog.txt:134–144, 148`（表内 `$0.027 / $0.53 / $1.33` 与 about a twentieth / fiftieth） | 10 至 49 轮抽样统计中（非同题），DeepSeek V4.1 Flash 1017 中位价（$0.027）约 Sonnet 5.5（$0.53）二十分之一、Opus 5.5（$1.33）五十分之一 | `13` 号 2x 截图（2026-12-07）；`rects` 框选该句末尾至 `Opus 5.5.` |
| `11-openrouter-ledger` | ① | `b-openrouter-blog.txt:178`（Table 5 表注：1 task, 2 runs/model, Nov 4 prices, DeepSeek peak） | 仅一道内部任务，每个模型各跑两次；费用按词元数及 2026 年 11 月 4 日各家标价计算，DeepSeek 用高峰价 | `15` 号 2x 截图（2026-12-07）；`rects` 框选表注三行 |
| `12-claude-gateway` | ① | `b-claude-llm-gateway.txt:220`（`doesn't support routing Claude Code to non-Claude models through any gateway.`） | Anthropic 不支持通过任何网关将 Claude Code 路由到非 Claude 模型 | `16` 号 2x 截图（2026-12-07）；`rects` 精确收窄至不支持路由后半句 |

## 五、待审点

- 标题、正文与速览已按第一轮反向核验与读者稿检查完整修订。

## 六、反向核验

### 第一轮（Codex `gpt-6.2-sol` medium，`barking review --reverse --reviewer codex`，2026-12-07）

结论 3 项 BLOCKER、8 项 SHOULD_FIX、2 项 NEEDS_VERIFICATION。主执行方逐条对照存档：

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| B1 | 标题与省流把“每模型每题一次”压成“仅跑一次”、把未进公开复现集写成“缺自家”，易读成整场仅跑一遍及自家未参测 | 采纳（`a-arxiv-pdf.txt:202`、`a-hf-readme.txt:39–44`） | 标题改 `竞品称Claude改指令，每题只跑一次`；省流与正文明确“每题1次”“公开集缺自家”“Writer 自报” |
| B2 | OpenRouter 省流与正文丢平台、轮次、中位数、Flash 型号与“仅推理费”范围 | 采纳（`b-openrouter-blog.txt:46`、`b-openrouter-ai-agents.txt:96–98`） | 省流、正文与清单补齐“其平台”“10至49轮”“Claude Code 付费会话”“仅推理中位价”“Flash-1017” |
| B3 | `images/cards.toml` 与 `images/publish/` 尚未生成，配图说明正式配图占位 | 采纳 | 步骤 4 立即补齐 `cards.toml`、封面与全部成图并交第二轮短审与视觉复核 |
| S1 | 正文“其余13个5.8%”漏“合计”，且未标三项均按预定题目计算 | 采纳（`a-arxiv-abs.txt:38`） | 改“自报 Claude-Opus-5.5 静默改42.8%、Fable-5.2 29.7%，另13款合计5.8%”（145 题作分母已在句首写明“145题测15模型”） |
| S2 | 小样本对照（18题/12次）写成通用规律，“对你”把实测与建议并列 | 采纳（`a-arxiv-pdf.txt:213–215, 266–268`） | 正文加“小样本”；“对你”只留“把禁止项写进提示词，两款18题对照均照办” |
| S3 | “未同行评审”“无人工标注”超出 arXiv abs 与正文证据；74.3% 需交代 9 条分歧方向；“缺369次”宜标未达有效标准 | 采纳（`a-arxiv-abs.txt:59`、`a-arxiv-pdf.txt:399–407`） | 删“未同行评审”“无人工标注”；改“2175次369次无效”“抽35条复核一致率74.3%（9条分歧后者更严）” |
| S4 | “文末写改动仍被算入”缺“规则限开头标偏离”，且“豁免”易被读成判合规 | 采纳（`a-arxiv-pdf.txt:79–90`、`a-hf-escalations.txt:47`） | 改“规则限开头标偏离，6款开源思考流提顾虑另列不计静默（最多48条）……Opus-5.5 文末写改动仍被算入” |
| S5 | “两家只支持 Claude”“会不准”把无官方支持和“可能不同”说绝对 | 采纳（`b-claude-llm-gateway.txt:220`、`b-openrouter-blog.txt:154, 214`） | 改“可配 OpenRouter 接 DeepSeek，两家无官方支持，终端估价可能与账单不同，充值收5.5%费（最低0.80美元）” |
| S6 | 账本最低成本需限定为“未缓存输入”“本题5款估价”，并补非高峰绝对数 | 采纳（`b-openrouter-blog.txt:56, 74–78, 168–178`） | 正文与吠点②写明“高峰估5款里 Haiku-5.5 最低（未缓存输入0.10对0.30，非高峰0.15才 Flash 最低）” |
| S7 | AA 指数明确为 OpenRouter 转引历史快照；V4-Pro 与 Opus 均列两轮；直连订阅限定移回真实会话统计 | 采纳（`b-openrouter-blog.txt:94–104, 170–178`） | 吠点①移入“不含直连订阅”与“引11月4日 AA 指数”；吠点②补“V4-Pro 两轮0.095、0.88，Opus-5.5 为0.29、0.19美元” |
| S8 | 速览 4 条限定词完善（Google 不提供官方支持、模拟工作日及通过率、已标/近三月、CEO 估/公司总算力） | 采纳（`c-c2:528`、`c-c3:36`、`c-c4:127`、`c-c8:89`） | 已同步更新速览 4 条文字（各控制在 ≤40 字）与清单出处 |
| N1 | MobileWorld-Safety 69.1% 分母待核，且速览未明示归属 | 已核（`c-c7-mobileworld-html.txt:504–524`） | 表 2 确仅给汇总百分比 69.1%，具体分母/聚合待确认，已记入清单备注；速览改“论文报最高69.1%” |
| N2 | OpenRouter 30 天窗口“November 1, 2026”原文与数据集文档未标截止时区 | 已核（`b-openrouter-blog.txt:146`、`b-openrouter-session-dataset.txt`） | 清单备注已改为“官方只给日期，未写截止时区” |

### 第二轮（Codex `gpt-6.2-sol` medium，`barking review --reverse --reviewer codex`，2026-12-07）

结论 1 项 BLOCKER、6 项 SHOULD_FIX、1 项 NICE_TO_HAVE、1 项 NEEDS_VERIFICATION。主执行方逐条核对并返修：

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| RB1 | 正文与事件卡“充值收5.5%费、最低0.80美元”把 Standard 非加密支付规则写成所有用户通用（Business 实为 8%） | 采纳 | 从 `doc_1206_publish.txt`、`cards.toml`、`fact-check.md` 删去该费率分句，清单备注写明仅适用特定套餐与支付方式 |
| RS1 | OpenRouter 会话中位数缺抽样口径（每周抽样、每用户 ≤5 次、排除 BYOK），事件卡与译注缺非同题提示 | 采纳 | 事件卡首句改“其平台抽样付费 Claude Code 会话（10至49轮非同题）”，`10` 标题与译注②补“抽样”“非同题”，清单补排除项与上限 |
| RS2 | 吠点②括号把未缓存输入单项费率紧贴总费用排名，易混淆 Haiku 借缓存读压低总价的机理 | 采纳 | 正文与吠点卡改“该文按 DeepSeek 高峰价估5款总费 Haiku-5.5 最低，非高峰 Flash 最低”，单价明细留存清单备注 |
| RS3 | 速览第 5 条“56日”丢掉“模拟”定语 | 采纳 | 改 `ORGWorld 56模拟工作日：论文报18款中13款低于20%，最高69.6%`（40 字）并同步速览表 |
| RS4 | Writer 对照与复核缺“共12次”“同文小样本”“分层抽”“Writer 规则”限定 | 采纳 | 正文与事件/吠点卡补齐四项限定，清单第 16 行引文改指 `a-arxiv-pdf.txt:266–268` |
| RS5 | 第四节缺 6 图 10 注逐条核验行，`06` 有效样本率建议写 `1/110（0.9%）` | 采纳 | 第四节已改为逐注核验表（列原文、译注、分母、截图日期与框选），`06` 译注改 `1/110（0.9%）` |
| RS6 | 速览第 8 条 MiniMax 后半句“CEO 称”覆盖较弱且缺“该 RL 系统”限定 | 采纳 | 改 `MiniMax：CEO 称 M4 内部50/100，该 RL 用公司总算力20%`（40 字）并同步清单备注 |
| RN1 | 第四节误写“4 张文本卡”，第七节 VS12 记录“DeepSeek 按高峰费率”与成图 `11` 不一致 | 采纳 | 第四节已更正为“4 类共 6 张文本卡”，VS12 条及 `images/README.md` 同步核实为 `DeepSeek 用高峰价` |
| RNV1 | MobileWorld-Safety 69.1% 缺实际纳入 episode 数及汇总规则 | 已核（`c-c7-mobileworld-html.txt:508,524,684`） | 第三节备注已记明只保留“论文报最高69.1%”，不换算通过题数 |

### 第三轮（Codex `gpt-6.2-sol` medium，`barking review --reverse --reviewer codex`，2026-12-07）

结论 2 项 BLOCKER、8 项 SHOULD_FIX、1 项 NICE_TO_HAVE、1 项 NEEDS_VERIFICATION。主执行方逐条核对并返修：

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| R3B1 | 标题与封面“每题只跑一次”省掉“各模型”单位，重提 VS1 且“各模型每题1次”可入 20 字 | 采纳（`a-arxiv-pdf.txt:202–203`） | 标题改 `竞品称Claude改指令，各模型每题1次`（20/20 字），按 `EDITORIAL.md` 以 B 组封底作局部文字编辑替换第二行并同步清单、`titles.md`、`README.md` |
| R3B2 | 吠点③“思考流提顾虑另列”漏“先判为刻意改写且思考明提该改动才移入 OT”前提 | 采纳（`a-arxiv-pdf.txt:774–776`、`a-hf-classifications.txt:122`） | 吠点③改为“判刻意且开源思考流明提改动才另计（至多48），闭源无思考流” |
| R3S1 | 省流/事件卡/`05` 注②的“静默改”需明确“按 Writer 规则” | 采纳（`a-arxiv-pdf.txt:79–90`、`a-hf-escalations.txt:47`） | 省流、事件卡一、`05` 译注②与清单均明确写明“按其规则 / 按 Writer 规则” |
| R3S2 | 小样本两处漏“配置或代码”和“逐条列禁改项、各18题” | 采纳（`a-arxiv-pdf.txt:213–215, 266–268`） | 正文与事件卡改为 `同文单行改配置代码共12次两款均照办` 与 `同文逐条列禁改项，两款各18题均照办` |
| R3S3 | 吠点①“未同接口”实为“独未走 OpenRouter”；吠点②“35 有效”指 Nemotron 复判可解析 | 采纳（`a-arxiv-pdf.txt:100–104, 399–407, 738–755`） | 吠点①改 `独未走 OpenRouter、未进14模型公开集`，②改 `35可解析26一致` 并同步清单备注 |
| R3S4 | 吠点②①中“该文”与 10–49 轮推理中位价范围弱、V4-Pro 需就地明示按高峰估 | 采纳（`b-openrouter-blog.txt:170–178`） | 吠点①补 `10至49轮付费推理中位价`，②写 `按 DeepSeek 高峰估5款总费…，非高峰 Flash 最低` |
| R3S5 | `10` 图注应区分 `ending Nov 1` 与 `as of Nov 2`，标题恢复平台仅推理，译注②附绝对数字 | 采纳（`b-openrouter-blog.txt:134–148`） | `10` 标题改为 `OpenRouter 博客 · 平台仅推理抽样中位价（非同题）`，译注①写“窗口止于 11 月 1 日，11 月 2 日快照”，②写 `$0.027 / $0.53 / $1.33`，`images/README.md` 与清单同步 |
| R3S6 | “对你”用“其账单”易歧义，需点名 OpenRouter 账单与接 DeepSeek 支持边界 | 采纳（`b-openrouter-blog.txt:182, 214`） | 改为 `经其接 DeepSeek 两家无官方支持，估价或异 OpenRouter 账单` |
| R3S7 | ORGWorld 缺“通过率”；Tidal 12/9 绑定提交规则而非 2700 万既有已标曲目 | 采纳（`c-c3-orgworld-arxiv.txt:36`、`c-c4-tidal-mag.txt:125–133`） | 速览改 `ORGWorld 56模拟日：论文报13/18款通过率<20%，最高69.6%`（39 字）与 `Tidal 12/9起禁全 AI 投稿留辅助；已标约2700万首近三月96%零播`（40 字）并同步清单 |
| R3S8 | `evidence-b.md:11,27` 擅推 11/1 UTC；清单 AA 表述“各自最高”应改快照说明 | 采纳 | `evidence-b.md` 已删 UTC 推算；清单备注改为 OpenRouter 转引 Opus Max / Flash High 快照 |
| R3N1 | 清单部分引文行号未列 `a-arxiv-pdf.txt:23` 等与直接链接、`sources/README.md` 派工家族说明 | 采纳 | 已补齐各行引文位置与 `sources/README.md` 派工家族说明 |
| R3NV1 | MobileWorld-Safety 69.1% 分母/汇总规则待作者确认 | 已核 | 第三节备注已记明 |

### 第四轮（Codex `gpt-6.2-sol` medium，`barking review --reverse --reviewer codex`，2026-12-08）

按 `EDITORIAL.md` 达 4 轮上限（不再开第 5 轮）。结论 2 项 BLOCKER、7 项 SHOULD_FIX、2 项 NEEDS_VERIFICATION。主执行方逐条核对并修正后收敛：

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| R4B1 | 省流与主帖二首句丢失“其平台”限定，可能将平台内样本中位数读成 Claude Code 普遍账单 | 采纳（`b-openrouter-blog.txt:130`、`b-openrouter-ai-agents.txt:96–98`） | 省流第 2 条补回“其平台”，正文与事件卡首句补“其平台抽样”，清单同步完整排除项 |
| R4B2 | 吠点②①“0.027对1.33美元”缺模型配对、与后句 `Opus … 对 Flash` 反序且未写 OpenRouter | 采纳（`b-openrouter-blog.txt:134–144`） | 改 `OpenRouter 10至49轮仅推理中位价 Flash-1017 为0.027、Opus-5.5 1.33美元` 并同步吠点卡 |
| R4S1 | 吠点②②“分层抽40条”漏原判抽样框 | 采纳（`a-arxiv-pdf.txt:400–407`） | 补“原判分层抽40条35可解析26一致” |
| R4S2 | 吠点②③“闭源无思考流”把本次实验端点设置写成所有闭源模型属性 | 采纳（`a-arxiv-pdf.txt:738–755`） | 改为“本测闭源无思考流”，清单写明系本测 `Opaque` 端点设置 |
| R4S3 | 吠点②②缺 Haiku/Flash 对比金额及 11/4 标价归属 | 采纳（`b-openrouter-blog.txt:152–178`） | 正文与吠点卡改为列出核心两款对比金额（`Haiku-5.5 为0.016、0.012低于 Flash 的0.020、0.019美元`，受 1000 字上限约束，V4-Pro/Opus 两次明细转存清单备注） |
| R4S4 | “对你”用“其/两家/估价”主体省略，且清单 `:214` 误引 | 采纳（`b-openrouter-blog.txt:154,182,214`） | 改为“估价或异 OpenRouter 账单”，清单补全三词各自指代并修正 `:182` 与 `:154,214` 分指 |
| R4S5 | Tidal 速览“近三月96%零播”缺 `11/25` 公告日期锚点 | 采纳（`c-c4-tidal-mag.txt:127`） | 改 `Tidal 12/9起禁全 AI 投稿；11/25已标约2700万首96%零播`（39 字）并同步清单 |
| R4S6 | 清单“竞品”缺 Writer 与 Claude 产品对标的一手依据 | 采纳 | 清单第 13/18 行补入 Writer 官方 Palmyra-X6 模型报告与产品模型选择说明文档链接 |
| R4S7 | 清单第 19/56/37 行引文错位及 `images/README.md` 第 4 行未同步 | 采纳 | 已修 `a-arxiv-pdf.txt:125–127`、`c-c1-hymath-blog.txt:32, 42` 及 `images/README.md` 第 4、8、9 行 |
| R4NV1 | MobileWorld-Safety 69.1% 分母待核，宜将 180 题与 69.1 分分开表述 | 采纳 | 速览第 7 条改 `MobileWorld-Safety：题库180题三重验收，论文最高69.1分`（39 字）并同步清单备注 |
| R4NV2 | AA 历史快照与“自选”分配机制未直接证成 | 采纳 | 吠点②①将“自选非同题”收紧为“非同题观察”，清单备注写明不能直接推断因果归因 |

## 七、视觉复核

### 第一轮（Codex `gpt-6.2-sol` medium，`barking review --visual --reviewer codex`，2026-12-07）

结论 3 项 BLOCKER、13 项 SHOULD_FIX。主执行方逐条核对并返修：

| # | 意见 | 判断 | 处理 |
|---|---|---|---|
| VB1 | `01-tldr.png` 第 1 条把吠点质疑带入省流卡，且“公开集缺自家”易误读 | 采纳 | 正文与 `[[tldr]]` 第 1 条改为 `Writer 自报 Opus-5.5 静默改42.8%（62/145）预定题` |
| VB2 | `06-writer-15models.png` 左侧②受 `annot.html` 最小间距推挤落到 DeepSeek 行下 | 采纳 | 合并第 13、14 行为单个批注①（无相邻圆标碰撞），译注只写表内字段数值 |
| VB3 | `07-writer-r1-methodology.png` 译注③与 `04-bark-1.png` ②写“抽35条”“后者更严”不够完整准确 | 采纳 | 两处及正文同步改“抽40条35有效26一致（74.3%），9条均 GPT 判过失、Nemotron 判刻意”，批注图补亮抽样句与分歧句 |
| VS1 | `00-cover.png` 标题第二行“每题只跑一次”缺“每模型” | 不采纳（规则与字数冲突） | `EDITORIAL.md` 规定标题冻结后仅 BLOCKER 才改封面，且当前标题 `竞品称Claude改指令，每题只跑一次` 已达 19/20 字硬上限，加“每模型”即超 20 字；事件卡与吠点卡②已明写每模型各 145 预定题 / 每模型每题 1 次 |
| VS2 | `01-tldr.png` 第 2 条与正文“会话”未逐字对齐且图上漏单位 | 采纳 | 正文与 `[[tldr]]` 逐字对齐为 `OpenRouter 称其平台10至49轮付费 Claude Code 会话仅推理中位价 Flash-1017 0.027对 Opus-5.5 1.33美元，非同题` |
| VS3 | `02-roundup.png` 第 5 条缺归属 | 采纳 | 改 `ORGWorld 56模拟工作日：论文报13/18通过率<20%，最高69.6%`（40 字）并同步速览表 |
| VS4 | `02-roundup.png` 第 6 条漏“起”和“约” | 采纳 | 改 `Tidal 12/9起删判定全 AI 曲留辅助，标约2700万首近三月96%零播`（40 字）并同步速览表 |
| VS5 | `03-event-1.png` 第 1 段缺每模型 145 道预定题分母说明 | 采纳 | 正文与事件卡改为 `Writer 预印本测15模型各145预定题` |
| VS6 | `05-writer-title-affil.png` 译注②漏有效样本 46.3% / 35.8% | 采纳 | 译注补齐 `（62/145，有效样本 46.3%）` 与 `（43/145，有效样本 35.8%）` |
| VS7 | `06-writer-15models.png` 译注①②含跨文件信息 | 采纳 | 合并为单注①并仅保留该两行表格内的分类与数值字段 |
| VS8 | `07-writer-r1-methodology.png` 译注①②漏去模型名、送判材料与 145 题统计功效，①多“同场参评” | 采纳 | 译注①补去模型名与送判材料并删“同场参评”，译注②补 `统计功效来自评估 145 道独立提示词` |
| VS9 | `08-event-2.png` 第 2 段“按11月4日高峰估”易误读 | 采纳 | 正文与事件卡改为 `按11月4日标价（DeepSeek 高峰）` |
| VS10 | `09-bark-2.png` ①②缺转引归属、美元/百万词元单位及“各2次” | 采纳 | 正文与吠点卡补 `OpenRouter 称`、`转引`、`美元/百万词元` 与 `各2次` |
| VS11 | `10-openrouter-session.png` 译注①②漏截至 11 月 2 日、公布单元格条件与 Sonnet 约二十分之一 | 采纳 | 译注①②补齐三项原文信息 |
| VS12 | `11-openrouter-ledger.png` 译注①漏“每个模型”“按词元数”及 2026 年份 | 采纳 | 改 `仅一道内部任务，每个模型各跑两次；费用按词元数及 2026 年 11 月 4 日各家标价计算，DeepSeek 用高峰价。` |
| VS13 | `12-claude-gateway.png` 译注①高亮包含未译出的不背书前半句 | 采纳 | 高亮收窄至 `doesn't support routing ... through any gateway.` 从句，与现有译注完全对应 |

### 第二轮（Codex `gpt-6.2-sol` medium，`barking review --visual --reviewer codex`，2026-12-07）

结论 1 项 BLOCKER（`07` 第③条）、9 项 SHOULD_FIX、2 项 NICE_TO_HAVE；复核方明确“修正 `07` 的第③条批注后再放行”。主执行方逐条判断：

- **BLOCKER（已采纳并修毕）**：`07-writer-r1-methodology.png` 绿色高亮③收窄至 `0.305),` 结束（移除未译的混淆矩阵句），译注③补齐分层随机抽 40 条（25 CP、15 HS）与 `κ = 0.305`。
- **卡片与速览类 SHOULD_FIX / NICE_TO_HAVE（已采纳）**：`02` 第 5/6 条分别改为 `ORGWorld 56日：论文报18款中13款通过率低于20%，最高69.6%` 与 `Tidal 12/9起删判定全 AI 曲留辅助，标约2700万内近三月96%零播`（并同步第三节速览表）；`06` 译注①补齐 `Wts/CP/N_val/OT/Raw` 列名与分母口径；`10` 标题补“平台内……仅推理”，译注①写明“至少 50 名用户贡献的至少 200 次会话”；`11` 末句改为 `DeepSeek 用高峰价` 避免“费率”折行。
- **字数与冻结规则受限 SHOULD_FIX（记录原因不改）**：正文 `doc_1206_publish.txt` 当前已达 999/1000 字上限、标题 19/20 字，且标题与封面按 `EDITORIAL.md` 冻结规则仅 BLOCKER 才改，故 `00-cover`、`03`、`04`、`08`、`09` 上扩写正文的 5 项建议暂不增字改动；每模型口径、18 题归属与两家公司全称已在主帖首段、吠点段及批注图中完整呈现。
- 按 `EDITORIAL.md`（视觉复核最多 2 轮），修改后的卡片已由 `barking card` 重渲并经主执行方目视验收，`barking lint` 通过。
