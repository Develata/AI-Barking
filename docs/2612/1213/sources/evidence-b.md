# 1213 期 B 组取证（DeepSeek V4.1-Flash-1214）

口径：行号为 `docs/2612/1213/sources/` 下存档文本的行号。抓取时间北京 2026-12-15 00:44（`b-ds-updates-cn`）与 00:55（`b-ds-updates-cn-2`）。

## 一手：官方更新日志（`b-b-ds-updates-cn-2.txt`，695 行）

- 第 41 行：「时间: 2026-12-14」
- 第 43 行：「DeepSeek-V4.1-Flash-1214 更新」
- 第 45 行：「DeepSeek V4.1 Flash 通过英伟达 GPU 和昇腾 950DT 联合训练，现已迭代至最新版本 DeepSeek-V4.1-Flash-1214，官方网页端、APP 与 API 模型已同步变更为新模型。API 调用方式与价格保持不变，仍使用 deepseek-flash 即可访问最新模型。」← 正文与批注图 `ds-joint-raw.png` 的引文
- 第 47–61 行：「性能–耗时帕累托改进／相比 DeepSeek-V4.1-Flash-1017，新模型在各基准测试中取得了显著提升：Terminal Bench 4.1: 61.1／Terminal Bench Science 0.1: 46.5／SWE-sweep: 13.1／OSWorld V2.1: 83.3／THU-ResearchMath: 65.7／说明：v4.1-flash-1214 的 coding agent 分数通过 Claude Code 框架测试得到；THU-ResearchMath 为来自清华大学的 65 道研究级数学问题的私有测试集。」
  - **正文不引前代基线，因为官方文字版没给**：更新日志只列新值，第 47 行「相比……取得了显著提升」后没有前代数字。
- 第 67 行：「DeepSeek-V4.1-Flash-1214 重点强化了自主使用电脑执行长程复杂任务的能力。借助 Agent 框架，用户只需授予相应权限并给出明确指令，模型即可在后台操作电脑、读取屏幕信息并完成一系列操作，达成任务目标。新模型的 CUA 能力可在 DeepSeek Harness、Codex、Claude Code、OpenCode 等框架中调用，并适配 DSH CUA、Trycua、Codex CUA 等 Computer Use 后端组合。」

### 措辞变更（重要）

| 抓取时间 | 存档 | 第 45 行原句 |
|---|---|---|
| 北京 00:44 | `b-b-ds-updates-cn.txt` | 「通过英伟达和昇腾 950DT GPU 联合训练」 |
| 北京 00:55 | `b-b-ds-updates-cn-2.txt` | 「通过英伟达 GPU 和昇腾 950DT 联合训练」 |

两版都存档；语义相同（把「GPU」归到英伟达，昇腾 950DT 自带芯片名）。英文版一直是 `jointly trained on NVIDIA and Ascend 950DT GPUs`。正文、卡片与批注图统一按 00:55 版逐字。

## 一手：Hugging Face 模型卡（`b-b-hf-modelcard.txt`，527 行）

- 第 337 行（Introduction）：「Across our benchmarks, DeepSeek-V4.1-Flash-1214 achieves overall performance on par with open-source models several times its size, though it still trails leading proprietary models.」← 正文吠点②「官方同句承认仍落后领先闭源模型」
- 第 340–381 行（基准表，表头顺序：Benchmark／DS-V4.1-Flash-1214／DS-V4.1-Flash-1017／Minimax M4／Kimi K3.1 Pro／GPT 6.2 Sol／Claude Opus 5.5）：

| 基准 | 1214 | 1017 | Minimax M4 | Kimi K3.1 Pro | GPT 6.2 Sol | Opus 5.5 |
|---|---|---|---|---|---|---|
| Terminal-Bench 4.1（第 344–350 行） | 61.1 | 39.2 | 56.6 | 68.2 | 61.5 | 66.4 |
| Terminal-Bench Science 0.1（第 352–358 行） | 46.5 | 11.3 | 42.9 | 38.1 | 67.1 | 63.3 |
| SWE-sweep（第 362–367 行） | 13.1 | 4.9 | 3.9 | 2.9 | 11.6 | 10.1 |
| OSWorld V2.1（第 372–378 行） | 83.3\* | 74.9\* | 80.0 | 79.6 | 75.5\* | 87.2\* |
| THU-ResearchMath（第 380–386 行） | 65.7 | 42.7 | 44.3 | 53.9 | 86.2 | 81.3 |

- 表注（第 388 行起）：「Coding-agent benchmarks for DeepSeek-V4.1-Flash-1214 are evaluated using the Claude Code harness. On OSWorld V2.1, scores marked with \* are evaluated on the official offline subset (82 tasks without internet access)…; unmarked scores are cited from their respective official reports.」→ 带星与不带星不同口径，正文不混算；正文只引用带星与否一致的数字（SWE-sweep、Terminal-Bench 无星）。
- 第 414–415 行：`context_window` / `1M tokens`
- 第 309、424 行：「License」「This repository and the model weights are licensed under the MIT License」
- 硬件表述：模型卡全文 grep `Ascend`／`trained`／`NVIDIA`／`GPU`，只命中 `--gpus all` 等命令行片段（第 258 行），**未提昇腾或联合训练**。

## 媒体口径（`b-b2-163-389.txt`，TechWeb 经网易，1173 行）

- 第 285 行：「基准测试数据显示，V4.1-Flash-1214相较前代1017版本在多项指标上大幅跃升：Terminal Bench 4.1从38.9提升至61.1，Terminal Bench Science 0.1从11.3提升至46.5，OSWorld V2.1从74.9提升至83.3，SWE-sweep从4.9提升至13.1，THU-ResearchMath从42.7提升至65.7。官方称，新模型的整体性能已可媲美参数规模为其数倍的其他开源模型，但与海外顶尖模型之间仍有差距。」
  - 除 Terminal Bench 4.1 外，其余四项与模型卡 1017 列一致（11.3／74.9／4.9／42.7）；**唯独 39.2 被写成 38.9**，另一家英文聚合写 38.5。正文据此并列 39.2／38.9。
- 另一篇 TechWeb 稿（`https://www.163.com/dy/article/LE5AB2LV0511D6RL.html`，本轮未存档）写明「DeepSeek 未在此次更新公告中披露所使用的英伟达 GPU 具体型号、两类芯片的数量及各自承担的训练任务」，与本轮全文核查结论一致。
- 「昇腾先训、英伟达高精度调整」出自凤凰网科技转述的「知情人士」，官方未确认（本轮未存档，只在正文吠点①作为「无依据」的对照出现，不直述为事实）。

## 截图表（`sources/ann-shots-log.jsonl`）

| 输出 | 来源页 | 做法 |
|---|---|---|
| `images/ds-joint-raw.png`（1349×177） | `https://api-docs.deepseek.com/zh-cn/updates` | `page --height 2200` → `block dslog 15 --pad 14`；渲染文本为 00:55 版措辞 |
