# 1222 期取证抓取记录（C 组：速览一手核验）

- **时间口径**：未特别说明均为北京时间（UTC+8）。取证由主执行方直接完成（未派子代理），无截图。
- **工具**：`barking fetch`。Wayback 使用 `id_` 原始快照 URL；此前发现直接抓非 `id_` 页面会返回 gzip 二进制，改用 `id_` 后 barking 正常转文本。
- **机器日志**：`c-list.tsv`、`c-fetch-log.jsonl`（12 条全部 ok 200）。

## 抓取清单

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 行数 | 备注 |
|---|---|---|---|---|---|---|
| `c-cloudflare-responsible-ai` | https://www.cloudflare.com/trust-hub/responsible-ai/ | 01:49:15 | 200 | 157,602 | — | 现页，与 12-15 快照 txt 同 MD5 |
| `c-cloudflare-responsible-ai-1208` | https://web.archive.org/web/20261208220914id_/https://www.cloudflare.com/trust-hub/responsible-ai/ | 01:49:21 | 200 | 424,857 | — | 旧句三处（L486/L518/L530） |
| `c-cloudflare-responsible-ai-1215` | https://web.archive.org/web/20261215221651id_/https://www.cloudflare.com/trust-hub/responsible-ai/ | 01:49:20 | 200 | 154,752 | — | 与现页一致 |
| `c-grok-android` | https://grok.com/news/how-we-built-grok-android | 01:49:17 | 200 | 399,043 | — | datePublished 2026-12-22T00:00:00Z |
| `c-mistral-pricing` | https://mistral.ai/pricing/ | 01:49:18 | 200 | 637,920 | — | 无日期；无 $1.8k |
| `c-claude-resumption` | https://platform.claude.com/docs/en/build-with-claude/resumption | 01:49:20 | 200 | 1,343,119 | — | 超 1 MiB（1,048,576 B），走 OpenList |
| `c-anthropic-cal` | https://www.anthropic.com/research/will-claude-discover-dark-matter | 01:49:22 | 200 | 241,317 | — | published 2026-12-22T00:00:00Z |
| `c-waymo-2026-review` | https://waymo.com/blog/2026/12/2026-year-in-review/ | 01:49:22 | 200 | 88,722 | — | datePublished 2026-12-22 |
| `c-cloudflare-ir` | https://blog.cloudflare.com/defending-against-ai-powered-cyber-attacks/ | 01:49:22 | 200 | 324,603 | — | published 2026-12-22T17:10:18Z |

## 失败与缺口

- `arena.ai/leaderboard/agent` 抓取返回 403 Cloudflare 质询，未绕过，相关候选（Sonnet 5.6 Agent Arena）未采用。
- `platform.claude.com` 的 WebFetch 此前遇地区限制，改用 `barking fetch`（curl 类抓取）取得完整 HTML 与文本。
- 未抓取 Anthropic Agent-Venus 仓库（邮件 hold，未采用）。
