# 1202 期 C 组抓取日志

所有时刻均为北京时间（UTC+8）。C 组不截图。

## 1. 网页批量存档（`barking fetch docs/2612/1202 c -`）

执行时刻：`2026-12-03 23:32:56`–`23:32:59`（详见 `c-fetch-log.jsonl`）。

| 条目 | URL | 工具 | 结果 | 输出文件 | 备注 |
|---|---|---|---|---|---|
| C1 | `https://openai.com/index/our-decision-on-cursor-following-its-acquisition-by-spacex/` | `barking fetch` | 200 ok（366,022 B / 208 行 txt） | `c-1-openai-spacex.html/.txt/.headers` | 正文完整，含 8/28 原文、11/12 与 12/2 更新 |
| C2 | `https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-4-live-gemini-4-live-translate/` | `barking fetch` | 200 ok（508,056 B / 959 行 txt） | `c-2-google-gemini4-live.html/.txt/.headers` | 正文完整 |
| C3 | `https://openai.com/index/bringing-dots-to-more-people-in-chatgpt/` | `barking fetch` | 200 ok（638,217 B / 430 行 txt） | `c-3-openai-dots.html/.txt/.headers` | 正文与脚注完整 |
| C4 | `https://github.blog/security/application-security/how-do-you-build-securely-when-ai-is-writing-more-of-the-code` | `barking fetch` | 200 ok（109,010 B / 609 行 txt） | `c-4-github-200m-vulns.html/.txt/.headers` | 重定向至 `blog.github.com/.../`，正文完整 |
| C5（Amazon） | `https://www.aboutamazon.com/news/aws/aws-anthropic-claude-on-premises-managed-agents` | `barking fetch` | 200 ok（225,632 B / 249 行 txt） | `c-5-aws-anthropic-amazon.html/.txt/.headers` | 正文完整 |
| C5（Claude） | `https://claude.com/resources/articles/run-claude-on-premises-via-AWS-AI-factories` | `barking fetch` | 200 ok（596,443 B / 776 行 txt） | `c-5-aws-anthropic-claude.html/.txt/.headers` | 正文完整 |
| C6 | `https://www.lmsys.org/blog/2026-12-02-paged-experts` | `barking fetch` | 200 ok（107,429 B / 340 行 txt） | `c-6-sglang-paged-experts.html/.txt/.headers` | 正文、性能表与测试配置完整 |
| C7 | `https://www.anthropic.com/research/wellbeing-ai-use` | `barking fetch` | 200 ok（277,835 B / 367 行 txt） | `c-7-anthropic-wellbeing.html/.txt/.headers` | 正文与局限性完整 |

## 2. 热度采样（`barking heat` 与 Algolia HN API 补查）

| 时刻（北京） | 工具 | 查询内容 | 结果 | 输出文件 |
|---|---|---|---|---|
| `2026-12-03 23:33:31` | `barking heat docs/2612/1202 c --since 1796083200` | HN 12 组关键词（Grok Build、Cursor SpaceX、Gemini 4 Live、Bringing dots、OpenAI dots、200 million vulnerabilities、build securely when AI、AWS AI Factories、Claude on-premises、Paged Experts、wellbeing-ai-use、Anthropic wellbeing） | 成功：命中 C1（50738710）、C2（50732125、50732911）、C3（50729666）、C5（50730036、50737874）、C7（50741015）；C4 与 C6 无匹配 | `c-heat.json` |
| `2026-12-03 23:33:31` | `barking heat`（同次） | Reddit 7 组关键词（Grok Build、Gemini 4 Live、Paged Experts、OpenAI dots、200 million vulnerabilities、AWS AI Factories、Anthropic wellbeing） | 全部失败（7/7）：`old.reddit.com/search.json` 跳转至登录页（`reason=lor2`），返回 HTML 而非 JSON，未重试 | 已记入 `c-heat.json` 的 `errors` 字段 |
| `2026-12-03 23:34:10` | `curl`（Algolia HN API `restrictSearchableAttributes=url`） | 补查 URL 片段 `2026-12-02-paged-experts`、`how-do-you-build-securely-when-ai`、`our-decision-on-cursor-following`、`aws-anthropic-claude-on-premises` | C1 命中原 8/28 公告帖 `49486172`（852 分 / 544 评）；其余 3 个 URL 片段均 0 匹配 | 仅终端核对，未另存文件 |
