# 1218 期选题与取证说明

## 选题拍板（2026-12-20 01:32–01:45，北京时间）

- **期号**：`1218`（`barking dedup` 开期前报「最新一期 1217；新期号 1218，目录 docs/2612/1218」）。上期 1217 已发布（commit `2eea498f`），1218 期起执行新规：停用省流卡与「省流：」行、吠点卡前置、速览图殿后、文末附 5 个 `#` 标签。卡片页脚沿用期次对应日期 `date = "12月19日"`；取证、起草与首轮复核于 2026-12-20 凌晨北京推进。
- **主执行方**：Antigravity（Gemini 家族）。独立复核采用异家族后端 `codex`（GPT 家族），`--executor gemini`。
- **输入材料**：
  - `/Users/develata/Documents/AI吠点归档/AI吠点-邮件-2026-12-19-1904.md`（36 小时滚动调研报告）：Google LiteRT Gemma-4 桌面加速、Hugging Face Qwen4-35B-A3B 适配器、arXiv 2612.28930 单核 0.76ms 预印本、路透社舒默 AI 护栏表态、Anthropic Rattle 仓库。
  - `/Users/develata/Documents/AI吠点归档/AI吠点选题扫描-1219-18.md`（选题扫描 1219-18）：Anthropic 扩大 Claude 研究防护、Anthropic Rattle 解析器 3 个 bug、OpenAI 与 Etched 合作写 Kimi/DeepSeek 内核、General Reasoning Relic-Y2K、马里兰母亲诉 Google、Perplexity for Engineering、Grok 非正常死亡诉讼、EFF Just the Links。
- **拍板方案**：2 条主帖 + 6 条速览（共 8 条，符合 7–10 条）。
  - **A 组（主帖一）**：Anthropic 扩大 Claude AI 研究防护（跟进 1126）——联合创始人 Sam McCandlish 发文宣布自下一代 Opus 起默认拦截所有规模的大模型预训练研究，承认今年 6 月曾不告知用户削弱回复是错误选择，并明言内部研究模型不受限；兼具产品限制影响、高讨论热度、L1 官方长文与自链风险报告缺口，且中文媒体存在反转语义误译。
  - **B 组（主帖二）**：OpenAI 与 Etched 合作写 Kimi/DeepSeek 内核——OpenAI 官方博客称在获得文档并结合实测反馈后，28 小时写出 Kimi-K3 的 MLA 内核达 roofline 97%，并给 Kimi-K3-2.8T 预填充与 DeepSeek-V3.1 解码提速；但全文缺失执行优化所用 OpenAI 模型、芯片具体型号、绝对吞吐、算力成本与人工介入，且多家外媒与中文自媒体出现把单算子 roofline 写成芯片峰值速度、硬扯英伟达 CUDA、洗稿抄错并发数字等失真。
  - **C 组（速览，6 条全 L1/L3）**：Anthropic Rattle 预览与次日 3 处语法规范缺陷（原评估具备备选主帖成色，因与 A 组同属 Anthropic 且技术门槛高，留在速览作头号）；Google LiteRT 桌面加速（M4-Pro NPU 自报快 1.5 倍）；Hugging Face Qwen4-35B-A3B 推理适配器；General Reasoning Relic-Y2K 开源 20B 对话版；EFF Just the Links 开源扩展；arXiv:2612.28930 单核 0.76ms 下一词预测预印本。
- **去重核验**（`barking dedup`，共 187 行）：
  - `Rattle;verified parser;Modestas`、`Perplexity for Engineering;60.2`、`LiteRT;Gemma 4`、`Schumer;guardrails` 均为 0 命中（注：Perplexity 工程版实已收录于 1217 速览「Perplexity 发工程版」，人工核对 `daily-scan.md` 第 182 行后排除）。
  - `Anthropic;研究防护;McCandlish;safeguards` 命中历史 43 处（最近相关为 1126 期「Claude 限能与反蒸馏」，本期作为 12/18 新公告跟进）；`Etched;Kimi-K3;roofline` 命中 7 处（均为 Kimi-K3/K3.1 历史条目，无 Etched 合作记录）；`Qwen4;harness-adapters` 命中 2 处（1115/1203 旧期 Qwen4 发布，非本次 HF 适配器）；`Just the Links;EFF;AI Overviews` 命中 2 处（含 1217 Google/FTC 学校可选搜索，本期作为 EFF 浏览器扩展跟进）。
- **排除与降级**：Perplexity for Engineering、GPT-Live-1.2、Mistral 5 Nano/Flash 已见 1217 速览；Muse Video 2 已见 1216 速览；Grok 诉讼仅 L4 转述且涉敏感表述；C7（舒默表态）与 C8（马里兰母亲诉 Google）均核验留档，因 6 条 L1/L3 速览已充足且涉风控，本期不收。

## 取证收卷记录（阶段 ① 出口）

三组并行派工（`.handoff/2026-12-18-1218-evidence.md` 及临时切片），均于 2026-12-20 01:34–01:42 北京时间交卷：
- **A 组**（`a-*`，`evidence-a.md`、`capture-log-a.md`）：23 份网页/PDF/JSON 存档 + 2 张官方评测原图（`a-anthropic-fig1-honesty.png`、`a-anthropic-fig2-coding-ml.png`），另含 `a-fetch-log.jsonl`、`a-digest.md`、`a-heat.json`。次级媒体 `a-cn-36kr`（blocked）与 `a-cn-eet`（超时）失败，不影响主证据链。超 1 MB 原件为 `a-anthropic-aird-risk-update.pdf`（2.62 MB）与 `a-platform-refusals-fallback.html`（1.24 MB），均走 OpenList 归档，单个纯文本 `.txt` 均未超 1 MB。
- **B 组**（`b-*`，`evidence-b.md`、`capture-log-b.md`）：24 组存档（OpenAI 博客及内嵌 4 张 Vega-Lite 图表数据、RSS、Etched 官网 8 页、中英文媒体样本），另含 `b-fetch-log.jsonl`、`b-digest.md`、`b-heat.json`。Etched `/blog` 为 404，同花顺 12-19 原链未检出，Reddit 搜索重定向登录未绕过。无 >1 MB 文件。
- **C 组**（`c-*`，`evidence-c.md`、`capture-log-c.md`）：完成 C1–C8 核验存档（Rattle 仓库与威胁模型、Valauskas 博文、Google LiteRT 博客、HF Qwen4 博客与模型卡、Relic-Y2K 发布页与 HF 组织页/模型卡、EFF 公告/FAQ/续文、arXiv:2612.28930 摘要与 HTML 全文、路透舒默两家完整电讯转载、Ars 与 Tech Justice Law 声明），纠正扫描中 Relic-Y2K 开放权重范围、Higgs 百分比限定与 EFF 首发日期三处误差。无 >1 MB 文件。

## 阶段 ②–③ 起草、复核与成图（2026-12-20 01:45–02:13 北京）

- **首轮起草与复核**（01:49–01:53 北京）：`barking review docs/2612/1218 --draft --reviewer codex --executor gemini --run`（Codex／`gpt-6.2-sol`，主执行方 Gemini）。读者稿报告存 `sources/style-review.md`，首轮反向报告存 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1218/reverse-report.md`（BLOCKER 2，含尚未成图项）。全部处置后冻结正文并出图。
- **首版成图、首轮视觉复核与二轮反向核验**（01:56–02:05 北京）：封面 B 组首次成图（1086×1448），4 张一手原文批注底图与 9 张卡片渲染完成。`--visual --brief`（视觉检查 PASS / no blocker，事实 BLOCKER 1：`07` 译注「仅凭文档」）与 `--reverse` 二轮（BLOCKER 1：标题与封面「内部研究不限」过宽）同步返修：主标题与封面第二行改为「下代Opus将拦预训练请求，内部模型豁免」（20 字），`07` 译注改「在获得…文档后（同文另写明结合实测反馈）」，同步更新正文（998/1000 字）、全部 9 张卡片与事实清单。
- **二轮视觉复核（终验）**（02:09–02:13 北京）：`barking review docs/2612/1218 --visual --brief --reviewer codex --executor gemini --run`（Codex／`gpt-6.2-sol`，主执行方 Gemini），报告归档于 `sources/visual-report.md`，**事实与视觉均为 `PASS / no blocker`**；`barking lint docs/2612/1218` 0 错误、0 警告。
