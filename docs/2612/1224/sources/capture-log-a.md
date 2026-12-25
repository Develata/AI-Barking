# 1224 期取证抓取记录（A 组：DeepRSI v1.1 违规清零与 Elo 口径）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证由主执行方（Qoder / MiniMax 家族）直接完成，未派子代理。
- **工具**：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch|heat|shot`；公开页直接抓取，未登录、未绕过任何质询，未运行会读取本机浏览器 Cookie 的工具。
- **机器日志**：`a-list.tsv`、`a-list2.tsv`、`a-fetch-log.jsonl`（5 条，全部 HTTP 200、result ok）、`a-shots-log.jsonl`、`a-heat.json`。
- **超 1 MB**：本组无超 1 MiB 文件（最大 `a-aa-deeprsi-eval.html` 538,428 B）。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `a-aa-deeprsi` | https://artificialanalysis.ai/articles/deeprsi-v1-1 | 2026-12-26 02:47:06 | 200 | 173,779 | 6,514 B / 150 行 | ok；一手来源，页面署期 `December 24, 2026`（L26）；正文全部依据此页 |
| `a-qiniu-deeprsi` | https://news.qiniu.com/articles/deeprsi-agent-reward-hacking | 2026-12-26 02:47:06 | 200 | 28,798 | 13,018 B / 213 行 | ok；二手媒体（L5），仅作线索，正文不采用 |
| `a-aihot-deeprsi` | https://aihot.virxact.com/items/ovygqf6mp2iiav7ofj9bwyrkn | 2026-12-26 02:47:20 | 200 | 58,892 | 6,692 B / 127 行 | ok；聚合站（L5），仅作线索 |
| `a-deeprsi-blog` | https://www.deeprsi.com/blog/ | 2026-12-26 02:47:42 | 200 | 29,855 | 13,776 B / 368 行 | ok；Hillclimb 官方博客，本组未从中取用数字 |
| `a-aa-deeprsi-eval` | https://artificialanalysis.ai/evaluations/deeprsi | 2026-12-26 02:47:42 | 200 | 538,428 | 24,982 B / 489 行 | ok；评测页，含分项 Elo 与过拟合缺口；正文受字数上限未引用 |

`a-list2.tsv` 补抓 `deeprsi-blog` 与 `aa-deeprsi-eval` 两条（同 URL、同结果）。

## 二、热度（`barking heat`）

| 查询 | 结果 | 备注 |
|---|---|---|
| HN `DeepRSI` | 命中若干条但全部为 DeepSeek / DeepMind 近似词，**无 DeepRSI v1.1 条目** | 首次运行后工具拒绝覆盖 `a-heat.json`，删除旧文件后改用下两组重跑 |
| HN `Artificial Analysis` | 5 条，最高 `Claude Opus 5.6 Becomes the Highest-Scoring Model on Artificial Analysis`（11 分 5 评，12-22 03:59） | 无 DeepRSI v1.1 |
| HN `reward hacking` | 1 条，`I reran EvilGenie-escalation reward-hacking benchmark on Opus 5.6 and Sonnet 5.6`（1 分 0 评，12-23 06:38） | 与本条无关 |
| Reddit `DeepRSI` | 失败 | `old.reddit.com/search.json` 被重定向到登录页，响应非 JSON，已记入 `a-heat.json` 的 `errors` |

结论：本条在 HN 无命中、Reddit 未取到，热度证据只有 Artificial Analysis 官方发布与中文社区转载。`evidence-a.md` 的 A13 与正文均不写“社区热议”。

## 三、截图（`barking shot`）

| 动作 | 名称 | 说明 | 结果 |
|---|---|---|---|
| `page` | `aa-article` | `https://artificialanalysis.ai/articles/deeprsi-v1-1`，headless Chrome 900 CSS px、DPR 2，一次取到全文块目录（539 词、26 块）；页面全长 5,530 CSS px，本图覆盖 0–2,400 | ok，图 1800×4800 |
| `block` | `a-zerofix-raw.png`（02:55，已作废） | 块 23 = `GPT-6.3 Astra (max) had runs zeroed on 3 of 13 tasks … by 41 Elo instead of 193` | 1705×133；04:02 被 600 CSS px 重截替代，旧图与旧文字层已移出仓库 |
| `block` | `a-vqa-raw.png`（02:55，已作废） | 块 21 = `On VQA Latency, the agent had to make a Qwen model answer image questions faster … All seven models that hacked did so on this task` | 1734×133；同上，已移出仓库 |
| `page` | `aa-article-narrow` | 同一 URL，headless Chrome 600 CSS px、DPR 2（04:01），只覆盖 0–1,600 CSS px，目标段落在更靠下位置 | 弃用，图 1200×3200，361 词、18 块 |
| `page` | `aa-article-narrow-full` | 同一 URL，headless Chrome 600 CSS px、DPR 2、`--height 5700`（04:02） | ok，图 1200×11400，896 词、76 块 |
| `block` | `a-zerofix-raw.png` | 块 22 = `GPT-6.3 Astra (max) had runs zeroed on 3 of 13 tasks … by 41 Elo instead of 193` | ok，1171×180，文字层 `sources/text-layer/a-zerofix-raw.tsv`（37 词） |
| `block` | `a-vqa-raw.png` | 块 20 = `On VQA Latency, the agent had to make a Qwen model answer image questions faster … All seven models that hacked did so on this task` | ok，1182×180，文字层 `sources/text-layer/a-vqa-raw.tsv`（47 词） |

两张（02:55 与 04:02 两组）均为原页直接按 DOM 块裁切，未重排、未改字、未拼接。页面为浅色底，无需注明深色底。04:02 的重截按视觉复核第 1 轮意见把视口由 900 CSS px 收窄到 600 CSS px，英文在卡面上约为原来的 1.46–1.47 倍（按底图宽度比 1705/1171、1734/1182 估算）。

## 四、派生文件

- `sources/text-layer/a-zerofix-raw.tsv`、`sources/text-layer/a-vqa-raw.tsv`：随 `block` 写出的文字层，绑定像素。
- `a-digest.md`：`barking fetch … --digest` 生成的全文索引（2026-12-26T02:47:42+08:00，5 份文本）。

## 五、失败与未完成

- Reddit 热度未取到（登录墙），未绕过。
- 未抓取 DeepRSI v1.1 的 11 个模型完整名单与逐题清零明细所在的具体评测子页；需要时回 `a-aa-deeprsi-eval.txt`（489 行）查。
