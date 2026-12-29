# b 组取证索引（barking digest，2026-12-29T22:00:26+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| fx-musk-codebench | ok | — | https://api.fxtwitter.com/status/2137706627075809637 |
| fx-musk-beta | ok | — | https://api.fxtwitter.com/status/2137710054447194571 |
| fx-polymarket | ok | — | https://api.fxtwitter.com/status/2137698108465111404 |
| fx-elonmusk-profile | ok | — | https://api.fxtwitter.com/elonmusk |
| fx-aidesk | ok | — | https://api.fxtwitter.com/status/2137541325549383786 |
| poly-hist-dec29 | ok | — | https://data-api.polymarket.com/v2/prices-history?tokenId=[REDACTED]&interval=1d&bucketSeconds=300 |
| poly-market-dec29 | ok | — | https://gamma-api.polymarket.com/markets/7518571 |
| card-image | ok | — | https://pbs.twimg.com/card_img/2137696368726626304/bi-Ab4Po?format=png&name=800x419 |
| poly-event | ok | — | https://gamma-api.polymarket.com/events?slug=next-grok-model-4pt8-released-onptptpt-20261201 |
| aidesk-chart | ok | — | https://pbs.twimg.com/media/HaoNO_DXgAAPjoR.jpg?name=orig |
| xai-news-direct | blocked：HTTP/1.1 403 Forbidden | — | https://x.ai/news |
| docs-grok-models-md | ok | — | https://docs.grok.com/developers/models.md |
| docs-grok-models | ok | `b-docs-grok-models.txt`（6 KB） | https://docs.grok.com/developers/models |
| spacexsi-news | ok | `b-spacexsi-news.txt`（6 KB） | https://spacexsi.com/news |
| spacexsi-home | ok | `b-spacexsi-home.txt`（5 KB） | https://spacexsi.com/ |
| docs-grok-pricing-md | ok | — | https://docs.grok.com/developers/pricing.md |
| docs-grok-pricing | ok | `b-docs-grok-pricing.txt`（16 KB） | https://docs.grok.com/developers/pricing |
| aa-models | ok | `b-aa-models.txt`（21 KB） | https://artificialanalysis.ai/models |
| spacexsi-grok47 | ok | `b-spacexsi-grok47.txt`（8 KB） | https://spacexsi.com/news/grok-4-7 |
| spacexsi-modelcard-47 | ok | `b-spacexsi-modelcard-47.txt`（43 KB） | https://spacexsi.com/safety/model-cards/grok-4-7 |
| docs-grok-llms | ok | `b-docs-grok-llms.txt`（75 KB） | https://docs.grok.com/llms.txt |
| aa-xai-provider | ok | `b-aa-xai-provider.txt`（20 KB） | https://artificialanalysis.ai/providers/xai |
| spacexsi-modelcard-48 | failed：HTTP/1.1 404 Not Found | — | https://spacexsi.com/safety/model-cards/grok-4-8 |
| spacexsi-modelcard-46 | ok | `b-spacexsi-modelcard-46.txt`（52 KB） | https://spacexsi.com/safety/model-cards/grok-4-6 |
| aa-grok48 | failed：HTTP/1.1 404 Not Found | — | https://artificialanalysis.ai/models/grok-4-8 |
| cursor-grok | ok | `b-cursor-grok.txt`（10 KB） | https://cursor.com/grok |
| cn-sina-finance | ok | `b-cn-sina-finance.txt`（22 KB） | https://finance.sina.com.cn/stock/usstock/c/2026-12-29/doc-inkfumfn5661857.shtml |
| cn-guandian | ok | `b-cn-guandian.txt`（7 KB） | https://www.guandian.cn/article/20261229/649526.html |
| cn-163 | ok | `b-cn-163.txt`（6 KB） | https://m.163.com/dy/article/LFAM0MGF0519D45U.html |
| hf-xai-org-api | ok | — | https://huggingface.co/api/models?author=[REDACTED]&limit=100 |
| cn-xinzhiyuan | ok | `b-cn-xinzhiyuan.txt`（9 KB） | https://cj.sina.cn/articles/view/5703921756/m153faf05c03305adrz |
| gh-search-repos-org-codebench | ok | — | https://api.github.com/search/repositories?q=org%3Axai-org+Codebench |
| hf-search-grok48-api | ok | — | https://huggingface.co/api/models?search=grok-4.8&limit=20 |
| gh-xai-org-repos | ok | — | https://api.github.com/orgs/xai-org/repos?per_page=100 |
| hf-xai-org-page | ok | `b-hf-xai-org-page.txt`（3 KB） | https://huggingface.co/xai-org |
| gh-search-issues-org-codebench | ok | — | https://api.github.com/search/issues?q=Codebench+org:xai-org |
| gh-search-code-org-codebench | blocked：HTTP/1.1 401 Unauthorized | — | https://api.github.com/search/code?q=Codebench+org:xai-org |
| gh-search-repos-codebench | ok | — | https://api.github.com/search/repositories?q=Codebench |

热度：`docs/2612/1230/sources/b-heat.json`

## 命中

### 「Codebench」（别名：Codebench v5、CursorBench、CursorBench 4.1、CursorBench 4.0）

- `b-cn-163.txt`（1 处）
  - 33：马斯克同在回应CursorBench 4.1测试传闻时表示：“由于Grok 4.8觉得Codebench v4太简单了，我们不得不开发了v5版本。”
- `b-cn-guandian.txt`（1 处）
  - 75：马斯克同在回应CursorBench 4.1测试传闻时表示：“由于Grok 4.8觉得Codebench v4太简单了，我们不得不开发了v5版本。”
- `b-cn-sina-finance.txt`（1 处）
  - 97：…码能力上的最新进展。在回应外界关于CursorBench 4.1测试表现的传闻时，马斯克透露：“由于Grok 4.8觉得Codebench v4太简单了，我们不得不开发了v5版本。”
- `b-cn-xinzhiyuan.txt`（1 处）
  - 73：马斯克的新模型还没发布，成绩先漏出来了。X 上有人贴了一张图，说是 Grok 4.8 的编程分数：CursorBench 大约 68.6 分，比 GPT-6.3 Astra 的 67.7 分高一点；平均做完一道题约 8.6 美元，GPT-6…
- `b-cursor-grok.txt`（5 处，列前 3）
  - 124：On CursorBench 4.1 it scores 48.6% at extra high effort. It is served at t…
  - 136：CursorBench 4.0Software engineering46.3%40.4%41.7%51.8%
  - 393：(Above) Grok 4.7 scores 48.6% at extra high effort on CursorBench 4.1.
- `b-spacexsi-grok47.txt`（3 处）
  - 57：On CursorBench 4.0, which stresses longer-running coding tasks, Grok 4.7 i…
  - 91：Software engineeringCursorBench 4.0
  - 163：…k 4.7, Grok 4.6, GPT-5.6 Sol, and Fable 5.1. Benchmarks are CursorBench 4.0, DeepSWE v1.1, EEBench, AA Briefcase v1.1, Terminal-Ben…
- `b-spacexsi-modelcard-46.txt`（8 处，列前 3）
  - 140：CursorBench 3.2 [#section-2-1-cursorbench-3-2]
  - 168：3DCodeBench [#section-4-2-3dcodebench]
  - 296：2.1CursorBench 3.22 [#ref-2]
- `b-spacexsi-modelcard-47.txt`（4 处，列前 3）
  - 120：CursorBench 4.0 [#section-2-1-cursorbench-4-0]
  - 254：2.1CursorBench 4.02 [#ref-2]
  - 256：CursorBench 4.0 evaluates coding agents on long-horizon coding tasks fr…

### 「Grok 4.8」（别名：Grok 4.7、1.8T、56.8、47）

- `b-aa-models.txt`（1 处）
  - 298：… Sonnet 5.6 (max)Mistral 5 Flash (max)Claude Fable 5.2 (max)Grok 4.7 (xhigh)Kimi K3.1 Pro (max)Beam 1.0GPT-6 Luna (max)Muse Embe…
- `b-aa-xai-provider.txt`（15 处，列前 3）
  - 36：Grok 4.7 (xhigh)
  - 40：Grok 4.7 (high)
  - 44：Grok 4.7 (low)
- `b-cn-163.txt`（4 处，列前 3）
  - 1：马斯克称Grok 4.8仍处内部Beta测试 相关合约概率跌破5%|grok|spacex|埃隆_马斯克|特斯拉|知名企业_手机网易网
  - 14：马斯克称Grok 4.8仍处内部Beta测试 相关合约概率跌破5%
  - 29：观点网讯：12月29日，马斯克在社交平台X发文澄清，Grok 4.8目前仅在SpaceX、特斯拉及可信合作伙伴内部进行Beta测试。该表态排除了模型于当日面向公众发布的可能；此前他在回复有…
- `b-cn-guandian.txt`（6 处，列前 3）
  - 1：马斯克称Grok 4.8仍处内部Beta测试 相关合约概率跌破5% - 观点网
  - 59：马斯克称Grok 4.8仍处内部Beta测试 相关合约概率跌破5%
  - 69：马斯克12月29日表示，Grok 4.8目前仅在SpaceX、特斯拉及可信合作伙伴内部Beta测试，排除当日面向公众发布可能；Polymarket相关合约“是”…
- `b-cn-sina-finance.txt`（13 处，列前 3）
  - 1：马斯克泼冷水：Grok 4.8仍处内部封测阶段，预测市场发布概率瞬间暴跌_新浪财经_新浪网
  - 73：马斯克泼冷水：Grok 4.8仍处内部封测阶段，预测市场发布概率瞬间暴跌
  - 75：马斯克泼冷水：Grok 4.8仍处内部封测阶段，预测市场发布概率瞬间暴跌
- `b-cn-xinzhiyuan.txt`（9 处，列前 3）
  - 1：Grok 4.8编程分曝光 略超GPT-6.3 Astra_新浪财经
  - 55：Grok 4.8编程分曝光 略超GPT-6.3 Astra
  - 57：Grok 4.8编程分曝光 略超GPT-6.3 Astra
- `b-cursor-grok.txt`（32 处，列前 3）
  - 1：Grok 4.7 for Agentic Coding and Knowledge Work
  - 67：Grok 4.7
  - 77：Introducing Grok 4.7 [https://x.ai/news/grok-4-7]
- `b-docs-grok-llms.txt`（3 处）
  - 14：- [Get started — Grok 4.7](https://docs.grok.com/developers/grok-4-7.md)
  - 450：- [Models and pricing — Grok 4.7](https://docs.grok.com/build/agents-window/models/grok-4-7.…
  - 451：- [Models and pricing — Grok 4.7 — When to use it](https://docs.grok.com/build/agents-window…
- `b-docs-grok-models.txt`（8 处，列前 3）
  - 24：Grok 4.7Latest [/developers/grok-4-7]
  - 63：Grok 4.7
  - 85：…&utm_campaign=developers-models&utm_content=highlights-grok-47]
- `b-docs-grok-pricing.txt`（4 处，列前 3）
  - 24：Grok 4.7Latest [/developers/grok-4-7]
  - 520：Grok 4.7 Fast pricing (Grok Build only) [#grok-47-fast-pricing-grok-…
  - 522：Grok 4.7 Fast is the same Grok 4.7 model served on faster infrastruc…
- `b-hf-xai-org-page.txt`（1 处）
  - 115：Text Generation • Updated Mar 28, 2024 • 2.55k • 2.47k
- `b-spacexsi-grok47.txt`（13 处，列前 3）
  - 1：Introducing Grok 4.7 | SpaceX Super Intelligence
  - 47：Introducing Grok 4.7
  - 53：Grok 4.7 is our most capable model for coding and knowledge work. It…
- `b-spacexsi-home.txt`（5 处，列前 3）
  - 53：NewMeet Grok 4.7Our new model [/news/grok-4-7]
  - 92：Introducing Grok 4.7
  - 94：Read post: Introducing Grok 4.7 [/news/grok-4-7]
- `b-spacexsi-modelcard-46.txt`（3 处）
  - 677：47.1%
  - 798：47.0%
  - 1166：Accuracy44.1%47.8%
- `b-spacexsi-modelcard-47.txt`（81 处，列前 3）
  - 1：Grok 4.7 model card | SpaceX Super Intelligence
  - 45：Grok 4.7 · Model card ·
  - 76：Grok 4.7
- `b-spacexsi-news.txt`（3 处）
  - 51：Introducing Grok 4.7
  - 53：Read post: Introducing Grok 4.7 [/news/grok-4-7]
  - 89：Grok 4.7Sep 2026 [/news/grok-4-7]

### 「Polymarket」（别名：90% chance、beta testing、trusted partners）

- `b-cn-163.txt`（1 处）
  - 31：此前，预测平台Polymarket上关于“下一代Grok模型是否将于12月29日发布”的合约概率一度升至90%；消息传出后，该合约“是”概率跌破5%。
- `b-cn-guandian.txt`（3 处）
  - 69：…12月29日表示，Grok 4.8目前仅在SpaceX、特斯拉及可信合作伙伴内部Beta测试，排除当日面向公众发布可能；Polymarket相关合约“是”概率一度升至90%，随后跌破5%。
  - 73：此前，预测平台Polymarket上关于“下一代Grok模型是否将于12月29日发布”的合约概率一度升至90%；消息传出后，该合约“是”概率跌破5%。
  - 123：Polymarket [/list_company_tag/Polymarket]
- `b-cn-sina-finance.txt`（1 处）
  - 95：此前，去中心化预测平台Polymarket上关于“下一代Grok模型（4.8或更高版本）是否将于12月29日发布”的合约一度被炒至90%的高概率。对此，马斯克直接…

### 「Codebench v5」：各文本均无命中

### 「Grok 4.8」

- `b-cn-163.txt`（4 处，列前 3）
  - 1：马斯克称Grok 4.8仍处内部Beta测试 相关合约概率跌破5%|grok|spacex|埃隆_马斯克|特斯拉|知名企业_手机网易网
  - 14：马斯克称Grok 4.8仍处内部Beta测试 相关合约概率跌破5%
  - 29：观点网讯：12月29日，马斯克在社交平台X发文澄清，Grok 4.8目前仅在SpaceX、特斯拉及可信合作伙伴内部进行Beta测试。该表态排除了模型于当日面向公众发布的可能；此前他在回复有…
- `b-cn-guandian.txt`（5 处，列前 3）
  - 1：马斯克称Grok 4.8仍处内部Beta测试 相关合约概率跌破5% - 观点网
  - 59：马斯克称Grok 4.8仍处内部Beta测试 相关合约概率跌破5%
  - 69：马斯克12月29日表示，Grok 4.8目前仅在SpaceX、特斯拉及可信合作伙伴内部Beta测试，排除当日面向公众发布可能；Polymarket相关合约“是”…
- `b-cn-sina-finance.txt`（7 处，列前 3）
  - 1：马斯克泼冷水：Grok 4.8仍处内部封测阶段，预测市场发布概率瞬间暴跌_新浪财经_新浪网
  - 73：马斯克泼冷水：Grok 4.8仍处内部封测阶段，预测市场发布概率瞬间暴跌
  - 75：马斯克泼冷水：Grok 4.8仍处内部封测阶段，预测市场发布概率瞬间暴跌
- `b-cn-xinzhiyuan.txt`（4 处，列前 3）
  - 1：Grok 4.8编程分曝光 略超GPT-6.3 Astra_新浪财经
  - 55：Grok 4.8编程分曝光 略超GPT-6.3 Astra
  - 57：Grok 4.8编程分曝光 略超GPT-6.3 Astra

### 「CursorBench 4.1」

- `b-cn-163.txt`（1 处）
  - 33：马斯克同在回应CursorBench 4.1测试传闻时表示：“由于Grok 4.8觉得Codebench v4太简单了，我们不得不开发了v5版本。”
- `b-cn-guandian.txt`（1 处）
  - 75：马斯克同在回应CursorBench 4.1测试传闻时表示：“由于Grok 4.8觉得Codebench v4太简单了，我们不得不开发了v5版本。”
- `b-cn-sina-finance.txt`（1 处）
  - 97：尽管公开发布仍需等待，但马斯克同步释放了该模型在代码能力上的最新进展。在回应外界关于CursorBench 4.1测试表现的传闻时，马斯克透露：“由于Grok 4.8觉得Codebench v4太简单了，我们不得不开发了v5版本。”
- `b-cursor-grok.txt`（3 处）
  - 124：On CursorBench 4.1 it scores 48.6% at extra high effort. It is served at the s…
  - 393：(Above) Grok 4.7 scores 48.6% at extra high effort on CursorBench 4.1.
  - 395：(Left) Grok 4.7 scores 48.6% at extra high effort on CursorBench 4.1.

### 「beta testing」：各文本均无命中

### 「90% chance」：各文本均无命中
