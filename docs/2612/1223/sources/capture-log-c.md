# 1223 期取证抓取记录（C 组：速览一手核验）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证由主执行方（Qoder / MiniMax 家族）直接完成，未派子代理；C 组不截图。
- **工具**：`barking fetch`、`barking digest`、`barking heat`；公开页直接抓取，未登录、未绕过任何质询。
- **机器日志**：`c-list.tsv`（8 条）、`c-list2.tsv`（SamMobile 原文 1 条）、`c-fetch-log.jsonl`（9 条，全部 HTTP 200、result ok）、`c-heat.json`（HN 8 组查询）、`c-digest.md`（9 份文本 / 9 组关键词 / 累计命中 361 行）。
- **超 1 MB**：C 组 9 份 HTML 均未超 1 MiB（最大 `c-tml-reward-seeking.html` 569,897 B），全部可入 Git。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 / 行 | 备注 |
|---|---|---|---|---|---|---|
| `c-cmu-flashcua` | https://cmu-l3.github.io/blog/2026/flashcua/ | 2026-12-25 01:51:04 | 200 | 82,242 | 28,985 B / 349 行 | 页面署期 `December 22, 2026`（L6） |
| `c-fermion-neutrino2` | https://www.fermionresearch.com/research/neutrino-2/ | 2026-12-25 01:51:05 | 200 | 453,337 | 26,732 B / 428 行 | HTML `"datePublished":"2026-12-23"`（仅日期） |
| `c-tml-reward-seeking` | https://thinkingmachines.ai/blog/taming-reward-seeking/ | 2026-12-25 01:51:05 | 200 | 569,897 | 53,850 B / 827 行 | `datePublished 2026-12-23T00:00:00+00:00`、`dateModified 2026-12-23T15:32:45-08:00` |
| `c-anthropic-golden-library` | https://www.anthropic.com/research/tools-for-a-golden-library | 2026-12-25 01:51:05 | 200 | 319,468 | 52,159 B / 564 行 | `article:published_time 2026-12-23T00:00:00.000Z` |
| `c-hy41-flash` | https://github.com/Tencent-Hunyuan/Hy4.1-flash | 2026-12-25 01:51:05 | 200 | 328,342 | 22,334 B / 1024 行 | 仓库 README，无元数据日期 |
| `c-ling-harness` | https://github.com/inclusionAI/Ling-Harness | 2026-12-25 01:51:05 | 200 | 328,813 | 21,652 B / 660 行 | 仓库 README，无元数据日期 |
| `c-smartthings-chatgpt` | https://finance.sina.cn/stock/jdts/2026-12-24/detail-inkffsms1277000.d.html | 2026-12-25 01:51:05 | 200 | 34,441 | 2,925 B / 60 行 | 快科技 via 新浪（L5 转述），页面时间 12-24 18:59 |
| `c-pydantic-methodology` | https://pydantic.dev/models/methodology/ | 2026-12-25 01:51:06 | 200 | 21,509 | 11,764 B / 191 行 | 页面署期 `2026-12-22`（L53），HTML `"dateModified":"2026-12-22"` |
| `c-sammobile-smartthings-chatgpt` | https://www.sammobile.com/news/control-smartthings-devices-chatgpt/ | 2026-12-25 01:52:17 | 200 | 233,234 | 23,941 B / 678 行 | SamMobile 原文（L4），`article:published_time 2026-12-24T09:31:18+00:00` |

`c-list2.tsv` 只含 SamMobile 一条：首轮清单只写了中文转述页，核对时发现需要 L4 原文，补抓后另存清单（工具拒绝覆盖已有存档）。

## 二、索引（`barking digest`）

`barking digest docs/2612/1223 c "Hy4.1 flash;Hy4.1-flash" "OSWorld 2.1;74.9" "Ling-Harness;permission system" "TML-Honeypot;evaluation awareness;59%" "cobordism hypothesis;geometric Langlands" "Neutrino-2;98.8%;4.8 GB" "FlashCUA;Skydive;75.8%" "264 models;107 of the 264" "SmartThings;1.0.4" --brief` → 9 份文本、9 组关键词、累计命中 361 行，索引 5,199 字节，落盘 `c-digest.md`。

## 三、热度（`barking heat`）

`barking heat docs/2612/1223 c --hn …`（8 组查询，北京时间 2026-12-25 02:04:43），结果落盘 `c-heat.json`：

| 查询 | 结果 |
|---|---|
| `Hy4.1 flash` | id 51033239，26 分 / 5 评论，12-24 12:32（huggingface 镜像页）；id 51036912，4 分 / 0 评论，12-24 20:47（GitHub 仓库页） |
| `Ling-Harness` | 0 条 |
| `taming reward seeking Thinking Machines` | id 51029934，4 分 / 0 评论，12-24 06:29 |
| `quantum topology Lean Anthropic` | 0 条 |
| `Neutrino-2 Fermion` | id 51033885，630 分 / 295 评论，12-24 14:01；id 51027945，8 分 / 0 评论，12-24 03:45 |
| `FlashCUA` | 两条无关 Show HN（typingg.app、iseebc.vercel.app），视为无命中 |
| `Pydantic model registry` | 0 条 |
| `SmartThings ChatGPT` | 0 条 |

## 四、失败与缺口

- **Reddit 热度不可得**：`barking heat docs/2612/1223 c2 --reddit …` 四组查询全部被重定向到 `old.reddit.com/login/?reason=lor2`（响应不是 JSON）。按采集纪律不自行登录、不绕过质询，未重试；该次运行写出的 `c2-heat.json` 只含错误，已删除。
- `barking heat` 拒绝覆盖已有 `c-heat.json`，故 Reddit 尝试改用 `c2` 前缀；`c2-heat.json` 删除后未留残余文件。
- 未取得：Hy4.1 flash 与 Ling-Harness 的发布日期（README 与 HTML 均无元数据日期）；Fermion 官方页的发布时刻（仅日期，与 HN 提交 12-24 14:01 口径不同）；Pydantic 方法页 12-22 更新的具体时刻；SamMobile 原文中的插件版本号与授权数据范围（原文未写，仅见于中文转述）。
- 本组排除项及理由见 `evidence-c.md` 头部与 `.handoff/2026-12-23-1223-evidence.md` C 组节。
