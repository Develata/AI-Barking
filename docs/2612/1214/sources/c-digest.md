# c 组取证索引（barking digest，2026-12-15T23:27:23+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| openai-skydive | ok：首次失败（请求失败：连接失败），已重试 | `c-openai-skydive.txt`（13 KB） | https://openai.com/index/meet-skydive/ |
| google-gemini-au | ok：首次失败（请求失败：连接失败），已重试 | `c-google-gemini-au.txt`（12 KB） | https://blog.google/intl/en-au/products/explore-get-answers/the-new-gemini-agent-australia/ |
| google-gemini-agent | ok：首次失败（请求失败：连接失败），已重试 | `c-google-gemini-agent.txt`（27 KB） | https://blog.google/innovation-and-ai/products/gemini-app/new-gemini-agent/ |
| aa-finance | ok | `c-aa-finance.txt`（18 KB） | https://artificialanalysis.ai/articles/atlas-finance-aa |
| hn-gemini | ok | `c-hn-gemini.txt`（150 KB） | https://news.ycombinator.com/item?id=50893169 |
| github-atlas-finance | ok | `c-github-atlas-finance.txt`（18 KB） | https://github.com/Handshake-AI-Research/ATLAS-Finance |
| anthropic-econ-report | ok | `c-anthropic-econ-report.txt`（85 KB） | https://www.anthropic.com/research/economic-index-december-2026-report |
| hn-skydive | ok | `c-hn-skydive.txt`（738 KB） | https://news.ycombinator.com/item?id=50895017 |
| anthropic-econ-data | ok | `c-anthropic-econ-data.txt`（8 KB） | https://www.anthropic.com/research/economic-index-data-release-december-2026 |
| sutherland-verify | ok | `c-sutherland-verify.txt`（12 KB） | https://math.mit.edu/~drew/alpoge-anon-claude/index.html |
| openai-human-understanding | ok | `c-openai-human-understanding.txt`（16 KB） | https://openai.com/index/preserving-human-understanding/ |
| transluce-barriers | ok | `c-transluce-barriers.txt`（85 KB） | https://transluce.org/barriers |
| apple-siri-273 | ok：首次失败（请求失败：连接失败），已重试 | `c-apple-siri-273.txt`（32 KB） | https://www.apple.com/newsroom/2026/12/apple-expands-siri-ai-to-be-even-more-helpful-with-27-3-software-updates/ |
| anthropic-auto-router | ok | `c-anthropic-auto-router.txt`（19 KB） | https://claude.com/resources/articles/auto-model-router |

## 命中

### 「cost neutral\|cost-neutral\|neutral」：各文本均无命中

### 「smaller\|Haiku\|Sonnet\|Opus\|Fable」：各文本均无命中

### 「28\|retain\|days\|privacy」：各文本均无命中

### 「override\|admin\|zero data\|HIPAA\|Claude Code」：各文本均无命中
