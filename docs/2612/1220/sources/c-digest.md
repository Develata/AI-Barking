# c 组取证索引（barking digest，2026-12-21T21:54:30+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| lexuge-robotic-commits | ok | — | https://api.github.com/repos/LEXUGE/robotic/commits |
| lexuge-robotic-api | ok | — | https://api.github.com/repos/LEXUGE/robotic |
| lexuge-robotic-readme | ok | `c-lexuge-robotic-readme.txt`（1 KB） | https://raw.githubusercontent.com/LEXUGE/robotic/HEAD/README.md |
| wapo-ipsos-pdf | ok | `c-wapo-ipsos-pdf.txt`（37 KB） | https://www.ipsos.com/sites/default/files/ct/news/documents/2026-12/Washington%20Post-Ipsos%20December%202026%20Poll%20Topline%2012.18%20release.pdf |
| lexuge-robotic-gh | ok | `c-lexuge-robotic-gh.txt`（7 KB） | https://github.com/LEXUGE/robotic |
| rdi-cyberbingym | ok | `c-rdi-cyberbingym.txt`（30 KB） | https://rdi.berkeley.edu/blog/cyberbingym-php2shell |
| lukas-schwab-claude-rates | ok | `c-lukas-schwab-claude-rates.txt`（9 KB） | https://lukasschwab.me/blog/gen/dont-pay-claude-api-rates.html |
| intellect4-blog | ok | `c-intellect4-blog.txt`（10 KB） | https://www.primeintellect.ai/blog/intellect-4 |
| anthropic-multi-agent-gov | ok | `c-anthropic-multi-agent-gov.txt`（46 KB） | https://www.anthropic.com/research/multi-agent-governance |
| intellect4-hf-api | ok | — | https://huggingface.co/api/models/PrimeIntellect/INTELLECT-4 |
| wapo-ipsos-ipsos-page | ok | `c-wapo-ipsos-ipsos-page.txt`（15 KB） | https://www.ipsos.com/en-us/washington-post-ipsos-december-2026-poll |
| neel-nanda-guardian-oped | ok | `c-neel-nanda-guardian-oped.txt`（15 KB） | https://www.theguardian.com/commentisfree/2026/dec/18/google-deepmind-ai-development |
| intellect4-hf | ok | `c-intellect4-hf.txt`（13 KB） | https://huggingface.co/PrimeIntellect/INTELLECT-4 |
| similarweb-chatgpt-ads | ok | `c-similarweb-chatgpt-ads.txt`（26 KB） | https://www.similarweb.com/blog/marketing/advertising/chatgpt-ad-stats/ |
| anthropic-arm-mhs | ok | `c-anthropic-arm-mhs.txt`（14 KB） | https://www.anthropic.com/news/model-hardware-standard-research-preview |
| anthropic-expanding-safeguards | ok | `c-anthropic-expanding-safeguards.txt`（13 KB） | https://www.anthropic.com/news/expanding-safeguards-ai-research |
| anthropic-multi-agent-appendix | ok：响应为 PDF，按 180 秒限时重新请求 | `c-anthropic-multi-agent-appendix.txt`（17 KB） | https://www.anthropic.com/document/appendix-multi-agent-governance |
| wapo-ipsos-wapo | failed：未取得响应：请求失败：超时（预算不足，未重试） | — | https://www.washingtonpost.com/technology/2026/12/20/most-americans-fear-ai-will-cause-major-crisis-want-regulation/ |
| lexuge-robotic-commit-api | ok | — | https://api.github.com/repos/LEXUGE/robotic/commits/38dbc3c85c2ce903b9b7e3d9694f84fb81101104 |
| ipsos-news-hub | ok | `c-ipsos-news-hub.txt`（13 KB） | https://www.ipsos.com/en-us/news-hub |
| ipsos-insights-hub | ok | `c-ipsos-insights-hub.txt`（12 KB） | https://www.ipsos.com/en-us/insights-hub |
| deploymentsafety-openai | ok | `c-deploymentsafety-openai.txt`（2 KB） | https://deploymentsafety.openai.com/ |
| anthropic-scaling-agents | ok | `c-anthropic-scaling-agents.txt`（38 KB） | https://www.anthropic.com/institute/scaling-agents |
| intellect4-tech-report | ok | `c-intellect4-tech-report.txt`（211 KB） | https://www.primeintellect.ai/papers/intellect-4.pdf |
| anthropic-news-index | ok | `c-anthropic-news-index.txt`（22 KB） | https://www.anthropic.com/news |
| mistral-news-index | ok | `c-mistral-news-index.txt`（18 KB） | https://mistral.ai/news |
| deepseek-api-docs | ok | `c-deepseek-api-docs.txt`（6 KB） | https://api-docs.deepseek.com/ |
| qwen-blog | ok | `c-qwen-blog.txt`（5 KB） | https://qwenlm.github.io/blog/ |
| claude-dev-faster | ok | `c-claude-dev-faster.txt`（25 KB） | https://claude.dev/blog/how-we-made-claude-ai-faster/ |
| openai-gpt-ada | ok | `c-openai-gpt-ada.txt`（200 KB） | https://deploymentsafety.openai.com/gpt-ada |
| google-blog-ai | ok | `c-google-blog-ai.txt`（10 KB） | https://blog.google/technology/ai/ |
| qwen-ai-research | blocked：正文过短（4 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://qwen.ai/research |
| google-deepmind-blog | ok | `c-google-deepmind-blog.txt`（20 KB） | https://deepmind.google/blog/ |
| aws-blog | ok | `c-aws-blog.txt`（28 KB） | https://aws.amazon.com/blogs/aws/ |
| wapo-ipsos-pdf-1220 | failed：HTTP/1.1 404 Not Found | — | https://www.ipsos.com/sites/default/files/ct/news/documents/2026-12/Washington%20Post-Ipsos%20December%202026%20Poll%20Topline%2012.20%20release.pdf |

热度：`docs/2612/1220/sources/c-heat.json`

## 命中

### 「GPT-Ada」（别名：GPT-6.3 Astra）

- `c-deploymentsafety-openai.txt`（3 处）
  - 15：Addendum to GPT-6.3 Astra System Card: GPT-Ada
  - 17：[/gpt-ada]
  - 27：GPT-6.3 Astra System Card
- `c-lukas-schwab-claude-rates.txt`（1 处）
  - 80：the price of GPT-6.3 Astra.
- `c-openai-gpt-ada.txt`（524 处，列前 3）
  - 1：Addendum to GPT-6.3 Astra System Card: GPT-Ada - OpenAI Deployment Safety Hub
  - 9：Addendum to GPT-6.3 Astra System Card: GPT-Ada
  - 11：Overview [/gpt-ada/overview]

### 「Similarweb」（别名：181,000、ChatGPT）

- `c-anthropic-news-index.txt`（2 处）
  - 421：…ntic AI Foundation. More than 70 agent platforms, including ChatGPT, Cursor, GitHub Copilot, and VS Code, have integrated Agent…
  - 434：…ntic AI Foundation. More than 70 agent platforms, including ChatGPT, Cursor, GitHub Copilot, and VS Code, have integrated Agent…
- `c-deploymentsafety-openai.txt`（4 处，列前 3）
  - 33：Expanding Dots to ChatGPT Plus System Card
  - 35：[/expanding-dots-to-chatgpt-plus]
  - 39：GPT-6.2 in ChatGPT System Card
- `c-neel-nanda-guardian-oped.txt`（1 处）
  - 275：…ved at the same rate, it would be like going from the first ChatGPT to today in two weeks.
- `c-openai-gpt-ada.txt`（14 处，列前 3）
  - 378：A list of the languages that ChatGPT currently supports can be found
  - 379：…/en/articles/8357869-how-to-change-your-language-setting-in-chatgpt]↩︎ [#fnref1]
  - 3071：in ChatGPT conversations where the model has access to our Plugin
- `c-similarweb-chatgpt-ads.txt`（172 处，列前 3）
  - 1：ChatGPT Ad Stats 2026: 181K Advertisers, ~90 Countries | Similarweb
  - 4：Meet Similarweb Cue, the first growth platform with eyes on the marketLearn…
  - 6：[https://www.similarweb.com/]Blog [/blog/]
