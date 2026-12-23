# 1222 期取证抓取记录（B 组：JFrog LeaderboardCoup 与 Vercel 公告）

- **时间口径**：未特别说明均为北京时间（UTC+8）。取证由主执行方直接完成（未派子代理）。
- **工具**：`barking fetch|shot`（`BARKING_CHROME=/tmp/chrome-nosandbox`）；只抓公开页与页面存档，未访问恶意站点、未下载任何技能包。
- **机器日志**：`b-list.tsv`、`b-fetch-log.jsonl`、`b-shots-log.jsonl`；文字层 `text-layer/jfrog-scanners-raw.tsv`、`vercel-bulletin-raw.tsv`。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 | 结果 |
|---|---|---|---|---|---|---|
| `b-jfrog-leaderboardcoup` | https://research.jfrog.com/post/leaderboardcoup-skills-sh-campaign-windows-infostealer/ | 2026-12-24 01:49:13 | 200 | 120,843 | 76,198 B / 1,034 行 | ok |
| `b-vercel-bulletin` | https://vercel.com/kb/bulletin/security-bulletin-malicious-agent-skills-listed-on-skills-sh | 2026-12-24 01:49:13 | 200 | 331,335 | 7,839 B / 400 行 | ok |

## 二、截图（`barking shot`）

| 动作 | 名称 | 说明 | 结果 |
|---|---|---|---|
| page | `batch-23620-1/2` | 批量截图尝试（700 CSS px） | JFrog 初始视口与 Vercel 页可达，但 JFrog 目标段在 4.8 万 px 长页深处 |
| page/blocks | `jfrog-mid` | skip 30000 CSS px | 目标句无命中，弃用 |
| page/blocks | `jfrog-scan` | skip 12000 CSS px | 63 块，目标段靠近 |
| page/blocks | `jfrog-scan2` | skip 10900 CSS px（1800×6400） | 19 块，命中审计表段 |
| block `3,5-6` | `jfrog-scan2` → `images/jfrog-scanners-raw.png` | 盒 [278,825,1271,930] 小标题与 [278,1295,1522,2266] 表+段 | 1244×1100 |
| page | `vercel-page` | 900 CSS px（1800×7600） | 129 块；块 22–25 文字排布过密 |
| page | `vercel-narrow` | 720 CSS px（1440×8800） | 123 块，重裁更清楚 |
| block `16-19` | `vercel-narrow` → `images/vercel-bulletin-raw.png` | 盒 [24,2621,1378,3270] | 1354×649 |

## 三、失败与缺口

- 无抓取失败。批量 `shot batch` 因本机 Chrome sandbox 报错曾失败一次，改用包装脚本后正常。
- 首版 `vercel-bulletin-raw.png`（1713×601，900 css 宽）删除后以 `vercel-narrow` 重裁。
- 未抓 BleepingComputer 报道；未下载 JFrog 逐仓 CSV 清单。
