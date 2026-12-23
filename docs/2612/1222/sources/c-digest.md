# c 组取证索引（barking digest，2026-12-24T02:09:32+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| cloudflare-responsible-ai | ok | `c-cloudflare-responsible-ai.txt`（18 KB） | https://www.cloudflare.com/trust-hub/responsible-ai/ |
| grok-android | ok | `c-grok-android.txt`（19 KB） | https://grok.com/news/how-we-built-grok-android |
| mistral-pricing | ok | `c-mistral-pricing.txt`（13 KB） | https://mistral.ai/pricing/ |
| claude-resumption | ok | `c-claude-resumption.txt`（67 KB） | https://platform.claude.com/docs/en/build-with-claude/resumption |
| cloudflare-responsible-ai-1215 | ok | `c-cloudflare-responsible-ai-1215.txt`（18 KB） | https://web.archive.org/web/20261215221651id_/https://www.cloudflare.com/trust-hub/responsible-ai/ |
| cloudflare-responsible-ai-1208 | ok | `c-cloudflare-responsible-ai-1208.txt`（25 KB） | https://web.archive.org/web/20261208220914id_/https://www.cloudflare.com/trust-hub/responsible-ai/ |
| anthropic-cal | ok | `c-anthropic-cal.txt`（35 KB） | https://www.anthropic.com/research/will-claude-discover-dark-matter |
| waymo-2026-review | ok | `c-waymo-2026-review.txt`（13 KB） | https://waymo.com/blog/2026/12/2026-year-in-review/ |
| cloudflare-ir | ok | `c-cloudflare-ir.txt`（54 KB） | https://blog.cloudflare.com/defending-against-ai-powered-cyber-attacks/ |

## 命中

### 「GPU access」（别名：do not train、Qwen、6,806、302、74.99、resumption token、84%、3,000%、axion）

- `c-anthropic-cal.txt`（39 处，列前 3）
  - 15：01Axions could explain dark matter
  - 19：01Axions could explain dark matter [#axions-could-explain-dark-matt…
  - 21：02How the CAL experiment looks for axion dark matter [#how-the-cal-experiment-looks-for-axion-dark-m…
- `c-claude-resumption.txt`（3 处）
  - 160：Continue a long response from where it stopped, with a resumption token.
  - 202：…ed for long responses, and a short response might not get a resumption token. In that case, follow The response has no token [/docs/en/b…
  - 206：…or with pause_turn, the API can pause the turn and return a resumption token. The client can send the complete blocks back with the toke…
- `c-cloudflare-ir.txt`（3 处）
  - 1689：….com/cloudforce-one/services/incident-response/] has seen a 3,000% increase in incident response calls since December 1. The o…
  - 1754：A direct request to an internal docs page was redirected (302). One second later the same client, with the same IP, user …
  - 1756：…─ GET /docs ─────────────────────────────► internal console 302 Found
- `c-cloudflare-responsible-ai-1208.txt`（4 处，列前 3）
  - 486：…ibuted, serverless infrastructure. What sets us apart is we do not train large language models (LLMs) ourselves, so customers never …
  - 504：…Importantly, Cloudflare does not train AI models or provide GPU access for training.
  - 520：…ed on the latest threat landscape. Importantly, our systems do not train on customer content, focusing instead on the patterns withi…
- `c-cloudflare-responsible-ai-1215.txt`（3 处）
  - 119：…ers.cloudflare.com/ai/models/]. Cloudflare does not provide GPU access for training.
  - 175：…(starting with Clef and Clairic) by fine-tuning third-party Qwen models to perform classification tasks and returning struct…
  - 191：…loudflare developed these models by fine-tuning third-party Qwen models to perform classification tasks and returning struct…
- `c-cloudflare-responsible-ai.txt`（3 处）
  - 119：…ers.cloudflare.com/ai/models/]. Cloudflare does not provide GPU access for training.
  - 175：…(starting with Clef and Clairic) by fine-tuning third-party Qwen models to perform classification tasks and returning struct…
  - 191：…loudflare developed these models by fine-tuning third-party Qwen models to perform classification tasks and returning struct…
- `c-grok-android.txt`（4 处，列前 3）
  - 1：Bringing order to agents: 6,806 PRs in a month for Android | Grok
  - 19：Bringing order to agents: 6,806 PRs in a month for Android
  - 25：Over the course of a month those Projects merged 6,806 PRs, about 220 a day. Because code arrived that fast, most …
- `c-mistral-pricing.txt`（1 处）
  - 269：$74.99
- `c-waymo-2026-review.txt`（1 处）
  - 89：… we are serving the public the Waymo Driver was involved in 84% fewer crashes that caused an injury and 95% fewer crashes t…
