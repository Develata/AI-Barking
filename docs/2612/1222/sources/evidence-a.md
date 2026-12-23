# 1222 期 A 组取证：OpenAI 安全案例更新与三个月 41 次模型输出暂停

> - **取证范围**：主帖一。A 组由主执行方用 `barking fetch` / `barking shot` 直接完成（未派子代理），存档名 `a-*`。
> - **取证时间**：北京时间 2026-12-24 01:49–01:55（UTC+8，本机时区）。
> - **本地存档根目录**：`docs/2612/1222/sources/`。
> - **抓取日志**：`a-fetch-log.jsonl`（1 条，ok 200，416,533 B）、`a-shots-log.jsonl`（6 条）、`a-list.tsv`。
> - **原文日期**：页面 `December 22, 2026`（L37，页面显示日期）；文章标题 `An update on OpenAI’s approach to safety cases`（L39）。
> - **超 1 MB 检查**：`a-openai-safety-cases.html` 416,533 B、`.txt` 19,686 B，均未超 1 MB。

## 说法核对表

| # | 说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态 |
|---|---|---|---|---|---|---|---|
| A1 | OpenAI 12月22日更新安全案例机制 | L1 | https://openai.com/index/openai-safety-cases-update/ ；`a-openai-safety-cases.txt` L37、L39 | `December 22, 2026`；`An update on OpenAI’s approach to safety cases` | — | 页面显示日期，同页原文未标时区 | 已找到 |
| A2 | （未写进正文）涉及推理的研究作业须有获批安全案例，Control Room 强制执行 | L1 | 同上 L60 | `Today, every research job at OpenAI involving inference must be covered by an approved safety case before it can run. Control Room, a central system to track model workloads across our research infrastructure, automatically enforces this requirement.` | — | 范围为 OpenAI 内部研究作业；`every` 每项；审批对象是安全案例（`covered by an approved safety case`），非作业本身；受 1000 字上限未写进正文，留 `fact-check.md` 补充核查 | 已找到 |
| A3 | 9月至11月主线前沿强化学习与后训练至少暂停模型输出 41 次 | L1 | 同上 L132 | `From September through November, we documented at least 41 pauses in model output across our mainline frontier reinforcement learning and post-training runs.` | — | OpenAI 自报已记录次数（`documented at least`），非外部审计；三个日历月 | 已找到 |
| A4 | 33 次源于监控或其他控制失效，8 次来自 7 项模型行为调查 | L1 | 同上 L132 | `Failures of monitoring or other controls accounted for 33 of them. Seven investigations into model behavior accounted for the other eight.` | — | 33＋8＝41；监控或其他控制合并为一类 | 已找到 |
| A5 | （未写进正文）官方承认拖慢研究 | L1 | 同上 L74 | `Rolling out safety cases came at a significant cost to the speed of our research.` | — | 受 1000 字上限未写进正文（第 2 轮改版删去），留 `fact-check.md` 补充核查 | 已找到 |
| A6 | 最高严重级别告警未解决须 30 分钟内自动暂停模型输出（除非授权复核者在时限内确认可安全继续）；监控无法确认自身正常也须停输出；仅限 OpenAI 内部研究 | L1 | 同上 L60、L130 | `Under the IM2 safety case, an unresolved alert of the highest severity had to trigger an automatic pause in model output within 30 minutes, unless an authorized reviewer determined in that time that it was safe to continue.`；`Model output also had to stop if the monitoring system couldn’t confirm that it was working as intended.` | `images/openai-pauses-raw.png` | 30 分钟；IM2 安全案例；授权复核者时限内例外已写进正文「对你」（“未解决、自动、模型输出、授权复核者时限内”写全），并限定为可参考 IM2 案例与“仅限内部研究” | 已找到 |
| A7 | 监控无法确认按预期正常工作也必须停 | L1 | 同上 L130 | `Model output also had to stop if the monitoring system couldn’t confirm that it was working as intended.` | `images/openai-pauses-raw.png` | 正文写为“监控无法确认自身正常也须停输出”；与 A6 同源 | 已找到 |
| A8 | 约 1 万个智能体协作触发安全评审，使用该模型的智能体集群实验暂停近 6 周 | L1 | 同上 L96 | `When we announced our Navier–Stokes result on September 8, we were still rolling out safety cases. We obtained this result by having on the order of 10,000 agents exchange ideas on a shared message board.` … `two days later we paused all further research using agent fleets of that model` | `images/openai-agents-raw.png` | `on the order of 10,000` 为约数；9 月 8 日宣布，两天后（9 月 10 日）暂停；暂停对象为 `all further research using agent fleets of that model`，第 2 轮改版写“使用该模型的智能体集群实验暂停” | 已找到 |
| A9 | 暂停从 9 月 10 日到 10 月 20 日（近 6 周）；恢复先限 64 并发，10 月 28 日在更严监控要求下提高到 2,048 | L1 | 同上 L100 | `The pause for these workloads lasted from September 10 to October 20 (nearly six weeks), spanning our October 6 release of hundreds of mathematical results, while we ran a series of evaluations … resume these experiments on October 20, initially with a limit of 64 concurrent agents, which we raised to 2,048 agents on October 28 under stricter monitoring requirements.` | `images/openai-agents-raw.png` | 并发单位为 agents；10 月 28 日附带更严监控要求 | 已找到 |
| A10 | 内部部署审查 GPT‑6.2 Astra 花数周；安全案例审批图表（未写进正文） | L1 | 同上 L86–L90 | `our internal deployment review for GPT‑6.2 Astra took several weeks and led the team to develop additional safeguards.` | — | 图表 `Safety case approval times / Sep 1 - Dec 10, 2026` 为图片，7%/21 天未见逐字文本，未采用 | 部分支持（正文未用） |
| A11 | 公开 IM2 删节版安全案例（未写进正文） | L1 | 同上 L41–L42、L76、L106 | `We’re also publishing a redacted safety case for one of our recent frontier training runs` | — | 链接 cdn.openai.com PDF，未下载逐页核对 | 已找到（未采入正文） |

## 关键发现与夸大点

1. 全文硬反差是“主动刹车”与“监控先失效”：33/41 由监控或其他控制失效造成，8 次来自 7 项模型行为调查；官方同时承认 `Rolling out safety cases came at a significant cost to the speed of our research`（L74，因 1000 字上限未写进正文）。
2. “三个月”对应 `From September through November`（9、10、11 三个日历月），41 次是 `documented at least` 自报下限。
3. 约 10,000 智能体共用留言板是 9 月 8 日 Navier–Stokes 结果的取得方式，促发专门安全案例，两天后暂停；暂停持续近 6 周是为跑跨团队智能体监控能力评估，10 月 28 日 2,048 并发附带更严监控条件。
4. 截图：`openai.com` 在线页为脚本壳，headless 截图文字层不可靠（`openai-test` words=0），改用存档文本逐字抽段生成 `a-openai-reflow.html` 本地重排后截块 7–9（`openai-pauses-raw.png`、1421×850）与块 3–5（`openai-agents-raw.png`、1422×921），卡片 `source` 已写明“OpenAI 原文存档本地重排渲染（2026-12-24）”。

## 抓取失败 / 未完成

- 无抓取失败。未取得：审批时长图表内 7%/21 天等具体数字（图为位图，派生文本不足）；IM2 删节版 PDF 未下载核对。
