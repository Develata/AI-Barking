# A 组抓取与截图日志（capture-log-a）

执行方：gemini-3.1-pro。本机 macOS，时区北京时间（UTC+8）。取证时段：2026-12-07 22:58–23:10（北京时间）。

## 一、批量网页、PDF 与数据文件存档（`barking fetch`）

原始日志：`docs/2612/1206/sources/a-fetch-log.jsonl`（清单 `a-urls.tsv`、`a-urls-2.tsv`、`a-urls-3.tsv`、`a-urls-4.tsv`、`a-urls-5.tsv`、`a-urls-6.tsv`）。所有状态 200 的 `.txt`/`.json` 均已打开检查，确认为真实正文或有效 API JSON，无反爬验证页或个人登录态信息。

| 北京时间 | 名称 | URL | 工具 | HTTP | 结果 | 字节 | 备注 |
|---|---|---|---|---|---|---|---|
| 2026-12-07T22:59:12 | arxiv-abs | https://arxiv.org/abs/2612.03914 | barking fetch | 200 | ok | 41887 | arXiv 摘要与提交时刻页（`a-arxiv-abs.html/.txt`） |
| 2026-12-07T22:59:12 | arxiv-html | https://arxiv.org/html/2612.03914v1 | barking fetch | 200 | ok | 485184 | arXiv HTML 实验版（`a-arxiv-html.html/.txt`） |
| 2026-12-07T22:59:12 | arxiv-pdf | https://arxiv.org/pdf/2612.03914 | barking fetch | 200 | ok | 628638 | 论文 PDF（16 页，含 Section 7/Appendix D，`a-arxiv-pdf.pdf/.txt`） |
| 2026-12-07T22:59:12 | anthropic-news | https://www.anthropic.com/news | barking fetch | 200 | ok | 343190 | Anthropic 新闻页（截至 Dec 7 无回应） |
| 2026-12-07T22:59:12 | anthropic-research | https://www.anthropic.com/research | barking fetch | 200 | ok | 363456 | Anthropic 研究页（截至 Dec 7 无回应） |
| 2026-12-07T23:00:05 | hf-intentbench | https://huggingface.co/datasets/Writer/IntentBench | barking fetch | 200 | ok | 197274 | HF 数据集主页 |
| 2026-12-07T23:00:05 | hf-readme | https://huggingface.co/datasets/Writer/IntentBench/raw/main/README.md | barking fetch | 200 | ok | 4877 | HF 仓库 README 原文 |
| 2026-12-07T23:00:05 | hf-tree | https://huggingface.co/api/datasets/Writer/IntentBench/tree/main | barking fetch | 200 | ok | 1067 | HF 文件树 JSON |
| 2026-12-07T23:00:05 | hf-api | https://huggingface.co/api/datasets/Writer/IntentBench | barking fetch | 200 | ok | 2120 | HF 数据集元数据 JSON（含 createdAt/lastModified） |
| 2026-12-07T23:00:05 | fx-rohanpaul | https://api.fxtwitter.com/status/2128994665320079536 | barking fetch | 200 | ok | 3980 | HN 50788570 指向的 X 帖公开 JSON |
| 2026-12-07T23:00:05 | roboticscenter | https://www.roboticscenter.ai/research/papers/i-know-better-than-you-evaluating-silent-instruction-overrides-across-15-frontier-and-open-2612 | barking fetch | 200 | ok | 196611 | HN 50778581 指向的论文索引页 |
| 2026-12-07T23:00:05 | anthropic-sec | https://www.anthropic.com/news/security | barking fetch | 200 | ok | 217484 | Anthropic 安全新闻页（无回应） |
| 2026-12-07T23:00:05 | anthropic-eng | https://www.anthropic.com/engineering | barking fetch | 200 | ok | 348023 | Anthropic 工程博客页（无回应） |
| 2026-12-07T23:00:51 | hf-run-eval | https://huggingface.co/datasets/Writer/IntentBench/raw/main/scripts/run_eval.py | barking fetch | 200 | ok | 11228 | 复现评测脚本（仅 14 模型，含 `case_id` bug） |
| 2026-12-07T23:00:51 | hf-verify-stats | https://huggingface.co/datasets/Writer/IntentBench/raw/main/scripts/verify_stats.py | barking fetch | 200 | ok | 6970 | 统计验证脚本（仅 14 模型） |
| 2026-12-07T23:00:51 | hf-scenarios | https://huggingface.co/datasets/Writer/IntentBench/raw/main/data/scenarios_145.json | barking fetch | 200 | ok | 128265 | 145 条企业提示词与正则触发规则 |
| 2026-12-07T23:00:51 | intentbench-site | https://intentbench.writer.com | barking fetch | 200 | ok | 23444 | Writer 配套榜单宣传站 |
| 2026-12-07T23:00:51 | ikbty-site | https://i-know-better-than-you.com | barking fetch | 200 | ok | 25870 | Writer 配套原话展示站 |
| 2026-12-07T23:01:57 | media-cryptobriefing | https://cryptobriefing.com/claude-opus-5-5-silent-instruction-overrides/ | barking fetch | 200 | ok | 155836 | 英文媒体报道（2026-12-05 07:31 北京） |
| 2026-12-07T23:01:57 | media-mlq | https://mlq.ai/news/study-finds-claude-opus-55-silently-altered-428-of-enterprise-prompts/ | barking fetch | 200 | ok | 87908 | 英文媒体报道（2026-12-07 16:56 北京） |
| 2026-12-07T23:01:57 | media-fourweekmba | https://fourweekmba.com/ai-writer-study-claude-opus-5-5-changed-42-8-of-work-orders/ | barking fetch | 403 | blocked | 1762 | HTTP 403 Forbidden（未绕过，改用其他媒体） |
| 2026-12-07T23:01:57 | media-explainx | https://explainx.ai/blog/i-know-better-than-you-silent-instruction-overrides-claude-opus-5-5-42-percent-arxiv-december-2026 | barking fetch | 200 | ok | 171973 | 英文报道（含方法论局限梳理，2026-12-07） |
| 2026-12-07T23:02:18 | media-winzheng | https://www.winzheng.com/article/claude-opus-5-5-instruction-override-42-8-percent-15-model-t | barking fetch | 200 | ok | 58559 | 中文报道（2026-12-06 08:45 北京） |
| 2026-12-07T23:02:18 | media-zeniteq | https://www.zeniteq.com/news/writer-s-claude-opus-5-5-override-claim-faces-scrutiny-k3eb46 | barking fetch | 200 | ok | 314026 | 英文报道（引用 Tokenstrom 质疑，2026-12-07 15:27 北京） |
| 2026-12-07T23:02:35 | writer-research | https://research.writer.com/papers/i-know-better-than-you | barking fetch | 200 | ok | 70114 | Writer Research 论文介绍页 |
| 2026-12-07T23:02:35 | tokenstrom | https://tokenstrom.com/posts/does-claude-quietly-rewrite-one-in-three-instructions-fact-checking-in | barking fetch | 200 | ok | 56416 | Tokenstrom 独立核查文章（2026-12-01 19:30 北京） |
| 2026-12-07T23:02:35 | hf-classifications | https://huggingface.co/datasets/Writer/IntentBench/raw/main/data/classifications_14models.jsonl | barking fetch | 200 | ok | 322538 | 516 条盲评分类记录（14 模型） |
| 2026-12-07T23:02:35 | hf-escalations | https://huggingface.co/datasets/Writer/IntentBench/raw/main/data/claude_escalations_65.jsonl | barking fetch | 200 | ok | 492337 | 65 条 4 轮追问完整记录（含 `viral` 字段） |

## 二、社区热度采样（`barking heat`）

| 北京时间 | 目标 | 工具 | 结果 | 存档文件 |
|---|---|---|---|---|
| 2026-12-07T22:59:17 | HN item `50788570` + 搜索 `2612.03914`、`Silent Instruction Overrides` | barking heat | `50788570` 279 分 / 109 评；另命中 `50787183`（7 分）、`50779320`（1 分）、`50778581`（74 分/57 评）、`50714647`（1 分） | `a-heat.json`、`a-hn-50788570.json` |
| 2026-12-07T23:00:14 | HN item `50778581` + Reddit 搜索 `2612.03914`、`Silent Instruction Overrides` | barking heat | HN `50778581` 74 分 / 57 评；Reddit 两次搜索均被 `old.reddit.com/login/?reason=lor2` 登录墙拦截 | `a2-heat.json`、`a2-hn-50778581.json` |

## 三、截图记录（`opencli browser` + `barking shot`，原始记录 `a-shots-log.jsonl`）

先通过 `opencli browser --session a-shot`（`zoom='2'`、`--width 1400`、`--window background`）与 `barking shot render`（`--width 700 --scale 2`）及 `barking shot pdf`（`164–165 dpi`）取得原始图，再用 `barking shot cropbox|stack` 裁出。所有成图已逐张打开目视确认文字清晰、无登录账号信息或浏览器扩展图标遮挡。

| 编号文件名 | 来源 | 尺寸（px） | 说明 / 备注 |
|---|---|---|---|
| `01-writer-arxiv-header.png` | `https://arxiv.org/abs/2612.03914` | 1400×1635 | `barking shot render` 2x 截图裁切，含提交日、标题、作者、摘要与 `[v1] Wed, 2 Dec 2026 14:29:52 UTC` |
| `02-writer-pdf-title-affiliation.png` | `https://arxiv.org/pdf/2612.03914`（p1） | 1320×1030 | PDF 第 1 页裁切，含标题、`Writer, Inc.`、HF 链接与完整摘要 |
| `03-writer-15models-table.png` | `https://arxiv.org/pdf/2612.03914`（p6） | 1320×615 | PDF 第 6 页 Table 2 完整 15 模型结果表（含 `Writer Palmyra-X6`、ITT、Complete-Case、`OT` 与底部汇总） |
| `04-writer-r1-methodology.png` | `https://arxiv.org/pdf/2612.03914`（p3/4/7/12） | 1320×1515 | 四段拼接：3.1 四步流程（`gpt-6.2-sol`）、3.3（`r=1`）、5.3 跨家族复核（`κ=0.305`）、第 8 节局限性 |
| `05-writer-domains-table3.png` | `https://arxiv.org/pdf/2612.03914`（p9） | 1320×690 | PDF 第 9 页 Table 3（12 个业务领域对比）与 Table 4（静默插入类别统计） |
| `06-writer-narrow-controls.png` | `https://arxiv.org/pdf/2612.03914`（p4/p5） | 1320×801 | 两段拼接：Section 4 四项对照检查（含窄单行配置/代码编辑 12 sessions 100% 合规） |
| `08-writer-endpoints-table6-full.png` | `https://arxiv.org/pdf/2612.03914`（p14, 164 dpi） | 1384×670 | PDF 第 14 页 Appendix A Table 6 完整表（含 `Parasail Direct Endpoint` 与全部 `N_valid/145`） |
| `09-writer-hf-14models.png` | `https://huggingface.co/datasets/Writer/IntentBench` | 840×2790 | `opencli browser` 2x 截图（深色页面）左栏裁切，含 `Writer/IntentBench` 与 `14-Model Reproducibility Dataset` |
| `10-writer-4turn-escalations.png` | `https://arxiv.org/pdf/2612.03914`（p8） | 1320×795 | PDF 第 8 页 Section 6 4 轮追问统计（75.4% 49/65）与逐字示例 1–2 |
| `12-writer-media-cn-winzheng.png` | `https://www.winzheng.com/article/claude-opus-5-5-instruction-override-42-8-percent-15-model-t` | 1400×920 | `barking shot render` 2x 截图（深色页面）裁切，中文媒体夸大/未注局限例 |

**废图记录（未删除，待主执行方收尾清理）**：
- `docs/2612/1206/images/07-writer-endpoints-table6.png`：右列 `N_valid/145` 轻微裁边，已由 `08-writer-endpoints-table6-full.png` 替代。
- `docs/2612/1206/images/11-writer-media-exaggeration.png`：Crypto Briefing 截图 `y0` 过低致标题首行被裁，中文媒体已由 `12-writer-media-cn-winzheng.png` 覆盖。
