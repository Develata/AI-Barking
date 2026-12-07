# 1206 B 组抓取日志

执行方：Antigravity（Gemini 家族）。时间一律北京时间（UTC+8），原始时区写在括号里。
工具缩写：barking fetch = `tools/barking/target/release/barking fetch`；barking heat = `tools/barking/target/release/barking heat`；barking shot = `tools/barking/target/release/barking shot`；curl = 本机 curl；opencli = `opencli browser`。
机器可读的 `barking fetch` 记录在 `b-fetch-log.jsonl`（16 条），截图与裁切记录在 `b-shots-log.jsonl`（14 条），清单 `b-urls.tsv`、`b-urls2.tsv`、`b-urls3.tsv`、`b-urls4.tsv`、`b-urls5.tsv`、`b-urls6.tsv`。

## 1. 抓取记录

### 1.1 barking fetch（时间取自 `b-fetch-log.jsonl`）

| 时间 (+08) | 名称 | URL | 状态 | 结果 |
|---|---|---|---|---|
| 12-07 22:59:13 | `openrouter-blog` | https://openrouter.ai/blog/insights/deepseek-vs-claude/ | 200 | ok，82,995 B，331 行（`b-openrouter-blog.html/.txt/.headers`） |
| 22:59:13 | `claude-llm-gateway` | https://code.claude.com/docs/en/llm-gateway | 200 | ok，232,103 B，294 行 |
| 22:59:13 | `claude-third-party` | https://code.claude.com/docs/en/third-party-integrations | 200 | ok，247,789 B，334 行 |
| 22:59:14 | `claude-model-config` | https://code.claude.com/docs/en/model-config | 200 | ok，787,790 B，1,598 行（`.txt` 463 KB） |
| 22:59:55 | `openrouter-cc-guide` | https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration | 200 | ok，470,966 B，706 行 |
| 22:59:55 | `openrouter-cc-tutorial` | https://openrouter.ai/blog/tutorials/claude-code-openrouter/ | 200 | ok，74,829 B，256 行 |
| 22:59:55 | `openrouter-cc-cost` | https://openrouter.ai/blog/insights/claude-code-cost/ | 200 | ok，80,421 B，311 行 |
| 22:59:55 | `claude-gateway-protocol` | https://code.claude.com/docs/en/llm-gateway-protocol | 200 | ok，406,704 B，736 行 |
| 22:59:56 | `claude-gateway-connect` | https://code.claude.com/docs/en/llm-gateway-connect | 200 | ok，588,763 B，784 行 |
| 22:59:56 | `claude-feature-avail` | https://code.claude.com/docs/en/feature-availability | 200 | ok，307,763 B，503 行 |
| 23:01:16 | `openrouter-ds-adoption` | https://openrouter.ai/blog/insights/deepseek-v4-adoption/ | 200 | ok，64,061 B，205 行 |
| 23:01:16 | `openrouter-session-dataset` | https://openrouter.ai/docs/api/api-reference/datasets/cost-per-session-by-harness-and-model | 200 | ok，371,201 B，680 行 |
| 23:01:16 | `openrouter-ds-model` | https://openrouter.ai/deepseek/deepseek-v4.1-flash-1017 | 200 | ok，2,620,458 B，3,280 行（`.html` 2.5 MB 不入库，`.txt` 52 KB） |
| 23:01:17 | `openrouter-session-chart` | https://openrouter.ai/blog/images/deepseek-vs-claude-code-session-cost.png | 200 | ok，64,610 B（PNG 原图，不入库） |
| 23:03:04 | `openrouter-why-ds` | https://openrouter.ai/blog/insights/why-openrouter-for-deepseek/ | 200 | ok，96,000 B，368 行 |
| 23:03:04 | `openrouter-ai-agents` | https://openrouter.ai/blog/insights/ai-coding-agents/ | 200 | ok，83,529 B，333 行 |
| 23:03:04 | `deepseek-pricing` | https://api-docs.deepseek.com/quick_start/pricing | 200 | ok，29,510 B，194 行 |
| 23:03:05 | `superpowerdaily-home` | https://www.superpowerdaily.com/ | 200 | ok，1,196,179 B，1,178 行（`.html` 1.14 MB 不入库） |
| 23:03:23 | `superpowerdaily-post` | https://www.superpowerdaily.com/posts/deepseek-undercuts-sonnet-on-coding-session-costs-in-openrouter-comparison | 200 | ok，409,230 B，316 行 |
| 23:09:42 | `deepseek-cc-guide` | https://api-docs.deepseek.com/quick_start/agent_integrations/claude_code/ | 200 | ok，41,422 B，204 行 |

### 1.2 barking heat 与 HN / Reddit 检索

| 时间 (+08) | 工具/来源 | 查询/URL | 结果 |
|---|---|---|---|
| 22:59:15 | `barking heat` | `--hn "deepseek-vs-claude" --hn "openrouter deepseek claude" --reddit "deepseek-vs-claude" --reddit "openrouter deepseek claude"` | HN 两词均 0 命中；Reddit 因重定向 `old.reddit.com/login/` 返回 HTML 报错，记入 `b-heat.json` |
| 22:59:50 | curl（HN Algolia） | `search?query=deepseek-vs-claude` / `DeepSeek+vs+Claude+OpenRouter` | `b-hn-search-url.json`（0 命中）、`b-hn-search-title.json`（仅早期不相关旧帖） |
| 23:01:46 | curl（HN Algolia） | `search_by_date?query=openrouter` / `deepseek`、`search?query=claude-code-cost` | `b-hn-openrouter-recent.json`、`b-hn-deepseek-recent.json`、`b-hn-cc-cost.json`：无本博文提交帖 |
| 23:02:23 | `opencli browser` | `https://www.reddit.com/search/?q=deepseek-vs-claude+OR+%22DeepSeek+vs+Claude%22+OpenRouter&t=week` | `b-reddit-search.json`（未登录浏览器可见搜索结果，过去一周无针对本博文帖） |
| 23:02:50 | `opencli browser` | `https://www.reddit.com/r/openrouter/new/` | `b-reddit-openrouter.json`（最新帖为路由与代理求助，无本博文讨论） |

### 1.3 curl 补抓与失败记录

| 时间 (+08) | 文件 | URL | 结果 |
|---|---|---|---|
| 23:00:24 | `b-develata-1206.html`、`b-develata-1207.html` | `https://develata.me/news/AI_ML/2026/20261206` / `20261207` | 404 Not Found 页面（1,535 B），已留作记录 |
| 23:00:25 | `b-aihot-raw.json` | `https://aihot.news`（`opencli browser`） | **失败**：`ERR_SSL_PROTOCOL_ERROR`（curl `-I` 亦报 `tlsv1 alert protocol version`），未能打开原页 |
| 23:02:30 | `b-openrouter-feed.xml` | `https://openrouter.ai/blog/feed.xml` | ok，核对 `<pubDate>Mon, 07 Dec 2026 00:00:00 GMT</pubDate>` |

---

## 2. 截图（`docs/2612/1206/images/`，编号 13–23）

全部使用 2 倍像素比（700 CSS px 版式，输出宽度 1400 px），已逐张打开目视确认清晰完整、无翻译插件浮层（已隐藏 `#immersive-translate-popup`）、无账号头像/昵称等个人信息。
注：OpenRouter 博客原页默认为深色主题，为保证文内透明底黑字柱状图与表格清晰，截图前点击官方 `Toggle theme` 切为 Light mode；`20-openrouter-cc-guide-compat.png`（OpenRouter 文档站）保持原站深色主题。

| 文件 | 来源页 | 时间 (+08) | 尺寸 | 说明 |
|---|---|---|---|---|
| `13-openrouter-session-cost.png` | OpenRouter 博文 | 23:06:28 | 1400×2510 | “What does a Claude Code session cost on each?” 标题、柱状图、完整 6 模型 × 4 轮次表、样本口径表注（≥200 会话/≥50 用户）、“about a twentieth / about a fiftieth”段落 |
| `14-openrouter-methodology-bias.png` | OpenRouter 博文 | 23:06:29 | 1400×3005 | “Which scores higher on benchmarks?”（AA Intelligence Index 全表与“未测模糊多步任务”限定）+ “Which do developers use for coding?”（781.6T token 份额表与“仅含 OpenRouter 流量、未含原因”限定） |
| `15-openrouter-ledger-task.png` | OpenRouter 博文 | 23:06:30 | 1400×3760 | “How did they do on the same coding task?” 完整实验节：Claude Code v2.1.294 环境变量配置、任务规格与 prompt、5 模型全表（10/10 全过）、厂商峰值价表注、V4 Pro `$0.88` 与 Haiku 缓存解释、计费显示差异与单任务局限 |
| `16-openrouter-claude-code-compat.png` | Anthropic 官方文档（`llm-gateway`） | 23:08:09 | 1400×1270 | `barking shot render`（`--width 700 --scale 2`）浅色渲染并裁切，“Anthropic doesn’t endorse... and doesn’t support routing Claude Code to non-Claude models through any gateway.” |
| `17-openrouter-blog-header-tldr.png` | OpenRouter 博文 | 23:06:31 | 1400×2340 | 博文标题、发布日期 `OpenRouter ·12/7/2026`、题图、首段摘要与完整 `TL;DR` |
| `18-openrouter-list-price.png` | OpenRouter 博文 | 23:06:31 | 1400×1540 | 11/4 厂商端点标价表（5 模型）及 11/16 高峰/非高峰半价、11/24 35 个端点价格区间说明 |
| `19-openrouter-session-methodology.png` | OpenRouter 12/4 博文（`ai-coding-agents`） | 23:07:52 | 1400×1455 | “How we ranked them” 全段：session-cost 数据集每周抽样、去 BYOK/封号用户、每人最多 5 次会话、≥200 会话/≥50 用户、仅含推理费、未同题并排测试质量 |
| `20-openrouter-cc-guide-compat.png` | OpenRouter Claude Code 指南 | 23:08:10 | 1400×870 | `barking shot render`（`--width 700 --scale 2`），原站深色主题，顶部警告框“Claude Code with OpenRouter is only guaranteed to work with the Anthropic first-party provider.” |
| `21-openrouter-faq-compat.png` | OpenRouter 博文 FAQ | 23:09:02 | 1400×1630 | “Frequently asked questions” 前三问（含“Can I use DeepSeek in Claude Code?” 仅支持 Anthropic 模型提醒与接入变量） |
| `22-deepseek-pricing-peak.png` | DeepSeek 官方定价页 | 23:09:11 | 1400×1712 | **废弃待删**：`stack` 时 `--bg auto` 采样成 `#3b82f6` 蓝色分隔条 |
| `23-deepseek-pricing-peak.png` | DeepSeek 官方定价页 | 23:09:26 | 1400×1712 | `stack` 拼合模型版本表头与 `PRICING(2)` 峰谷定价表及脚注（`01:00-04:00` 与 `06:00-10:00 UTC` 高峰期定义），`--bg #ffffff` |

---

## 3. 文件体积与隐私泄露检查

- `docs/2612/1206/sources/b-*` 中入库文本文件（`.txt` / `.md` / `.json`）**均未超过 1 MB**（最大入库文本为 `b-claude-model-config.txt` 463 KB）。超过 1 MB 的 `b-openrouter-ds-model.html`（2.5 MB）、`b-superpowerdaily-home.html`（1.14 MB）与图片 `17-openrouter-blog-header-tldr.png`（1.1 MB）按规范均不入 Git 库，由主执行方传 OpenList。
- 已对 `docs/2612/1206/sources/b-*`、`evidence-b.md`、`capture-log-b.md` 检查登录账号、handle 与头像字段：无任何抓取者个人账号信息泄露；`opencli` 浏览器未登录目标站点或只读取公开搜索结果，所有截图中均无翻译插件浮层或个人账号栏。

---

## 4. 待删除文件清单（未调用 `rm`，留待主执行方收尾清理）

- `docs/2612/1206/images/22-deepseek-pricing-peak.png`（`stack` 自动背景色误采 `#3b82f6` 蓝条，已由白底的 `23-deepseek-pricing-peak.png` 替代）
- `docs/2612/1206/sources/b-aihot-raw.json`（134 B，`ERR_SSL_PROTOCOL_ERROR` 报错页，无正文）
- `docs/2612/1206/sources/b-develata-1206.html`、`docs/2612/1206/sources/b-develata-1207.html`（1.5 KB 404 空壳页，无正文）

## 5. 用时

- 起：2026-12-07 22:59；抓取、截图与文档撰写完成：约 23:12，总计约 13 分钟。
