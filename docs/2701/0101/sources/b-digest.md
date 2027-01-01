# b 组取证索引（barking digest，2027-01-01T21:05:27+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| gdpx-board | ok | `b-gdpx-board.txt`（6 KB） | https://gdpx.semianalysis.com |
| grok-docs-grok5-beta | ok | `b-grok-docs-grok5-beta.txt`（4 KB） | https://docs.grok.com/developers/models/grok-5-beta |
| aa-grok5-article | ok | `b-aa-grok5-article.txt`（5 KB） | https://artificialanalysis.ai/articles/grok-5 |
| grok-docs-pricing | ok | `b-grok-docs-pricing.txt`（17 KB） | https://docs.grok.com/developers/pricing |
| spacexsi-grok5 | ok | `b-spacexsi-grok5.txt`（22 KB） | https://spacexsi.com/news/grok-5 |
| aa-leaderboard-models | ok | `b-aa-leaderboard-models.txt`（32 KB） | https://artificialanalysis.ai/leaderboards/models |
| grok-docs-models | ok | `b-grok-docs-models.txt`（6 KB） | https://docs.grok.com/developers/models |
| aa-leaderboard-intelligence | failed：HTTP/1.1 404 Not Found | — | https://artificialanalysis.ai/leaderboards/intelligence |
| grok-docs-agents-grok5 | ok | `b-grok-docs-agents-grok5.txt`（5 KB） | https://docs.grok.com/build/agents-window/models/grok-5-beta |
| aa-methodology-index | failed：HTTP/1.1 404 Not Found | — | https://artificialanalysis.ai/methodology/intelligence-index |
| n163-grok5 | ok | `b-n163-grok5.txt`（40 KB） | https://www.163.com/tech/article/LFI4JLBR00097U7T.html |
| benchleader-gdpx | ok | `b-benchleader-gdpx.txt`（22 KB） | https://www.benchleader.com/benchmarks/gdpx |
| sina-grok5 | ok | `b-sina-grok5.txt`（12 KB） | https://finance.sina.cn/2027-01-01/detail-inkhcakq0555604.d.html |
| frontier-rsi | ok | `b-frontier-rsi.txt`（1 KB） | https://frontier-rsi.org |
| qq-grok5-cost | ok | `b-qq-grok5-cost.txt`（8 KB） | https://news.qq.com/rain/a/20270101A0C39500 |
| benchleader-gdpx-zh | ok | `b-benchleader-gdpx-zh.txt`（23 KB） | https://www.benchleader.com/zh/benchmarks/gdpx |
| sina-7x24-grok5 | ok | `b-sina-7x24-grok5.txt`（2 KB） | https://finance.sina.com.cn/7x24/2027-01-01/doc-inkhcthc9760173.shtml |
| qq-grok5-gdpx | ok | `b-qq-grok5-gdpx.txt`（13 KB） | https://news.qq.com/rain/a/20270101A06POC00 |
| aihot-home | ok | `b-aihot-home.txt`（15 KB） | https://aihot.news/ |
| stackfutures-grok5 | ok | `b-stackfutures-grok5.txt`（8 KB） | https://stackfutures.com/blog/grok-5-aa-60-up-25-points-2-98-per-task-high-effort-beta-request-access-only-jan-2027 |
| llmsranked-opus56-vs-grok5 | ok | `b-llmsranked-opus56-vs-grok5.txt`（19 KB） | https://llmsranked.com/compare/claude-opus-5-6-vs-grok-5 |
| byte-grok5 | ok | `b-byte-grok5.txt`（12 KB） | https://byte.eco/post/spacexsi-grok-5-beta-tesla-test-record |
| aihot-hot | ok | `b-aihot-hot.txt`（10 KB） | https://aihot.news/hot |
| gdpx-changelog | ok | `b-gdpx-changelog.txt`（3 KB） | https://gdpx.semianalysis.com/changelog |
| gdpx-domains | ok | `b-gdpx-domains.txt`（3 KB） | https://gdpx.semianalysis.com/domains |
| spacexsi-news | ok | `b-spacexsi-news.txt`（6 KB） | https://spacexsi.com/news |
| aa-model-grok47 | ok | `b-aa-model-grok47.txt`（24 KB） | https://artificialanalysis.ai/models/grok-4-7 |
| aa-model-grok5 | ok | `b-aa-model-grok5.txt`（22 KB） | https://artificialanalysis.ai/models/grok-5 |
| aa-faq | ok | `b-aa-faq.txt`（2 KB） | https://artificialanalysis.ai/faq |
| gdpx-blog | ok | `b-gdpx-blog.txt`（106 KB） | https://newsletter.semianalysis.com/p/gdpx-measuring-frontier-model-capabilities |
| aa-methodology | ok | `b-aa-methodology.txt`（11 KB） | https://artificialanalysis.ai/methodology |
| aa-evaluations | ok | `b-aa-evaluations.txt`（17 KB） | https://artificialanalysis.ai/evaluations |
| gdpx-d-cybersecurity | ok | `b-gdpx-d-cybersecurity.txt`（1 KB） | https://gdpx.semianalysis.com/domains/cybersecurity |
| gdpx-d-biology | ok | `b-gdpx-d-biology.txt`（1 KB） | https://gdpx.semianalysis.com/domains/biology |
| gdpx-d-alignment | ok | `b-gdpx-d-alignment.txt`（1 KB） | https://gdpx.semianalysis.com/domains/alignment |
| gdpx-d-rsi | ok | `b-gdpx-d-rsi.txt`（1 KB） | https://gdpx.semianalysis.com/domains/rsi |
| gdpx-d-chip-design | ok | `b-gdpx-d-chip-design.txt`（1 KB） | https://gdpx.semianalysis.com/domains/chip-design |
| gdpx-d-finance | ok | `b-gdpx-d-finance.txt`（1 KB） | https://gdpx.semianalysis.com/domains/finance |
| gdpx-d-legal | ok | `b-gdpx-d-legal.txt`（1 KB） | https://gdpx.semianalysis.com/domains/legal |
| gdpx-d-quant-trading | ok | `b-gdpx-d-quant-trading.txt`（1 KB） | https://gdpx.semianalysis.com/domains/quant-trading |
| gdpx-d-hardware-design | ok | `b-gdpx-d-hardware-design.txt`（1 KB） | https://gdpx.semianalysis.com/domains/hardware-design |
| gdpx-d-software-engineering | ok | `b-gdpx-d-software-engineering.txt`（1 KB） | https://gdpx.semianalysis.com/domains/software-engineering |
| gdpx-d-materials-science | ok | `b-gdpx-d-materials-science.txt`（1 KB） | https://gdpx.semianalysis.com/domains/materials-science |
| bl-gdpx-software-engineering | ok | `b-bl-gdpx-software-engineering.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_software_engineering |
| bl-gdpx-cybersecurity | ok | `b-bl-gdpx-cybersecurity.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_cybersecurity |
| bl-gdpx-quant-trading | ok | `b-bl-gdpx-quant-trading.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_quant_trading |
| bl-gdpx-biology | ok | `b-bl-gdpx-biology.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_biology |
| bl-gdpx-chip-design | ok | `b-bl-gdpx-chip-design.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_chip_design |
| bl-gdpx-hardware-design | ok | `b-bl-gdpx-hardware-design.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_hardware_design |
| bl-gdpx-materials-science | ok | `b-bl-gdpx-materials-science.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_materials_science |
| bl-gdpx-alignment | ok | `b-bl-gdpx-alignment.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_alignment |
| bl-gdpx-rsi | ok | `b-bl-gdpx-rsi.txt`（21 KB） | https://www.benchleader.com/benchmarks/gdpx_rsi |
| fx-musk-2138751939575746665 | ok | — | https://api.fxtwitter.com/elonmusk/status/2138751939575746665 |
| hn-item-51138528 | ok | — | https://hacker-news.firebaseio.com/v0/item/51138528.json |
| hn-item-51138701 | ok | — | https://hacker-news.firebaseio.com/v0/item/51138701.json |
| hn-item-51140313 | ok | — | https://hacker-news.firebaseio.com/v0/item/51140313.json |
| hn-item-51139338 | ok | — | https://hacker-news.firebaseio.com/v0/item/51139338.json |
| aa-model-opus56 | ok | `b-aa-model-opus56.txt`（25 KB） | https://artificialanalysis.ai/models/claude-opus-5-6 |
| aihot-story-grok5 | ok | `b-aihot-story-grok5.txt`（10 KB） | https://aihot.news/story/d2ca495f-dd7a-4744-86ac-44dc8a7c7e51 |
| aa-eval-omniscience | ok | `b-aa-eval-omniscience.txt`（33 KB） | https://artificialanalysis.ai/evaluations/omniscience |
| aa-eval-briefcase | ok | `b-aa-eval-briefcase.txt`（45 KB） | https://artificialanalysis.ai/evaluations/aa-briefcase |
| aa-eval-tb41 | ok | `b-aa-eval-tb41.txt`（29 KB） | https://artificialanalysis.ai/evaluations/terminalbench-4-1 |
| aa-methodology-intelligence | ok | `b-aa-methodology-intelligence.txt`（195 KB） | https://artificialanalysis.ai/methodology/intelligence-benchmarking |

热度：`docs/2701/0101/sources/b-heat.json`

## 命中

### 「Grok 5」（别名：Grok-5）

- `b-aa-eval-briefcase.txt`（4 处，列前 3）
  - 318：Grok 5 (Max)1822-13 / +13Dec 2026
  - 326：Grok 5 (High)1790-12 / +12Dec 2026
  - 378：Grok 5 (Medium)1726-11 / +11Dec 2026
- `b-aa-eval-omniscience.txt`（1 处）
  - 75：…%, followed by Gemini 4 Argon (High) with a score of 4% and Grok 5 (Max) with a score of 6%
- `b-aa-grok5-article.txt`（15 处，列前 3）
  - 1：Grok 5 scores 60 on the Artificial Analysis Intelligence Index, be…
  - 28：Grok 5 scores 60 on the Artificial Analysis Intelligence Index, in…
  - 29：See model page [/models/grok-5]
- `b-aa-leaderboard-models.txt`（4 处，列前 3）
  - 39：…e lowest time per task, followed by Gemini Helium (low) and Grok 5 (low).
  - 110：Grok 5 High
  - 122：Model [/models/grok-5]
- `b-aa-model-grok47.txt`（4 处，列前 3）
  - 26：SpaceX has launched a newer release, Grok 5 [/models/grok-5]. We suggest considering it instead.
  - 379：…Claude Opus 5.6 (max)GPT-6.1 Terra (max)K2 Horizon 375B A23BGrok 5 (max)Solar Mini 4.5Amazon ErgoQwen4 35B A3B (xhigh)Nemotron…
  - 586：Grok 5
- `b-aa-model-grok5.txt`（55 处，列前 3）
  - 1：Grok 5 Models - Intelligence, Performance & Price Comparison | Art…
  - 32：Grok 5: Intelligence, Performance & Price Analysis
  - 39：SpaceX [/models/grok-5/providers]
- `b-aa-model-opus56.txt`（1 处）
  - 363：…igh)GPT-6.2 Sol (max)GPT-6.1 Terra (max)K2 Horizon 375B A23BGrok 5 (max)Solar Mini 4.5Amazon ErgoQwen4 35B A3B (xhigh)Nemotron…
- `b-aihot-home.txt`（6 处，列前 3）
  - 38：1xAI 发布 Grok 5 beta，向部分用户开放申请+40295 热度 [/story/d2ca495f-dd7a-4744-86ac-44d…
  - 73：Artificial Analysis 公布 Grok 5 评测结果，在 Artificial Analysis Intelligence Index 得 60 分，比 Grok…
  - 77：推荐理由：评测方给出 Grok 5 的 Index 得分、各基准成绩与定价细节，读者可据此与同级模型做成本和能力比较。
- `b-aihot-hot.txt`（4 处，列前 3）
  - 39：xAI 发布 Grok 5 beta，向部分用户开放申请 [/story/d2ca495f-dd7a-4744-86ac-44dc8a7c7e51…
  - 41：xAI 以 beta 形式发布 Grok 5，定位为面向编程、工程和知识工作的前沿模型，已向部分用户开放使用，以收集反馈、找出仍需改进之处。xAI 称该模型为 1.…
  - 43：…上以 60 分成为最强模型之一，并称这让 SpaceX 跻身前三的超级智能公司。这些说法均未附具体对比数据。另有报道称，Grok 5 在衡量 AI 智能体自主构建更好 AI 能力的 FrontierRSI 上以 83.44/150 居首，GPT-6.3…
- `b-aihot-story-grok5.txt`（53 处，列前 3）
  - 1：xAI 发布 Grok 5 beta，向部分用户开放申请 · AIHOT
  - 25：xAI 发布 Grok 5 beta，向部分用户开放申请
  - 31：xAI 发布 Grok 5 beta，向部分用户开放申请
- `b-benchleader-gdpx-zh.txt`（5 处，列前 3）
  - 166：…为 33.7%，由 Claude Opus 5.6（Anthropic）取得，其后依次为 GPT-Ada（33.6%）、Grok 5（29.9%）、GPT-6.3 Astra（29.3%）和 Claude Sonnet 5.6（22.1%）。共有 34…
  - 230：3Grok 5（max） [/zh/models/grok-5#max]29.9%
  - 264：3新Grok 5 [/zh/models/grok-5#max]max [/zh/models/grok-5#max]SpaceXSI2…
- `b-benchleader-gdpx.txt`（5 处，列前 3）
  - 166：…y Claude Opus 5.6 (Anthropic), followed by GPT-Ada (33.6%), Grok 5 (29.9%), GPT-6.3 Astra (29.3%) and Claude Sonnet 5.6 (22.1%…
  - 230：3Grok 5 (max) [/models/grok-5#max]29.9%
  - 264：3NewGrok 5 [/models/grok-5#max]max [/models/grok-5#max]SpaceXSI29.9%78…
- `b-bl-gdpx-alignment.txt`（4 处，列前 3）
  - 166：…PT-6.2 Astra (OpenAI), followed by Claude Opus 5.6 (32.1%), Grok 5 (29.2%), GPT-Ada (24.2%) and Claude Sonnet 5.6 (21.8%), acr…
  - 232：3Grok 5 (max) [/models/grok-5#max]29.2%
  - 266：3NewGrok 5 [/models/grok-5#max]max [/models/grok-5#max]SpaceXSI29.2%78…
- `b-bl-gdpx-biology.txt`（2 处）
  - 246：10Grok 5 (max) [/models/grok-5#max]18.0%
  - 280：10NewGrok 5 [/models/grok-5#max]max [/models/grok-5#max]SpaceXSI18.0%78…
- `b-bl-gdpx-chip-design.txt`（3 处）
  - 166：…ropic), followed by GPT-Ada (37.1%), GPT-6.3 Astra (29.4%), Grok 5 (20.9%) and Claude Sonnet 5.6 (20.6%), across 34 model conf…
  - 234：4Grok 5 (max) [/models/grok-5#max]20.9%
  - 268：4NewGrok 5 [/models/grok-5#max]max [/models/grok-5#max]SpaceXSI20.9%78…
- `b-bl-gdpx-cybersecurity.txt`（7 处，列前 3）
  - 166：…bersecurity is 64.8% by GPT-6.2 Cyber (OpenAI), followed by Grok 5 (59.3%), GPT-6 Cyber (57.4%), GPT-5.6 Cyber (46.3%) and Mus…
  - 174：Grok 5 is second on GDPx Cybersecurity at 59.3% (GDPx by SemiAnaly…
  - 230：2Grok 5 (max) [/models/grok-5#max]59.3%
- `b-bl-gdpx-hardware-design.txt`（3 处）
  - 166：…followed by Claude Opus 5.6 (44.4%), GPT-6.3 Astra (44.1%), Grok 5 (30.3%) and Claude Sonnet 5.6 (28.5%), across 34 model conf…
  - 234：4Grok 5 (max) [/models/grok-5#max]30.3%
  - 268：4NewGrok 5 [/models/grok-5#max]max [/models/grok-5#max]SpaceXSI30.3%78…
- `b-bl-gdpx-materials-science.txt`（3 处）
  - 166：…followed by GPT-6.3 Astra (60.6%), Claude Opus 5.6 (49.6%), Grok 5 (41.4%) and GPT-6.2 Astra (41.3%), across 34 model configur…
  - 234：4Grok 5 (max) [/models/grok-5#max]41.4%
  - 268：4NewGrok 5 [/models/grok-5#max]max [/models/grok-5#max]SpaceXSI41.4%78…
- `b-bl-gdpx-quant-trading.txt`（4 处，列前 3）
  - 166：….1% by GPT-Ada (OpenAI), followed by GPT-6.3 Astra (71.3%), Grok 5 (48.9%), Claude Opus 5.6 (45.6%) and Claude Fable 5.1 (28.6…
  - 232：3Grok 5 (max) [/models/grok-5#max]48.9%
  - 266：3NewGrok 5 [/models/grok-5#max]max [/models/grok-5#max]SpaceXSI48.9%78…
- `b-bl-gdpx-rsi.txt`（8 处，列前 3）
  - 166：…he top score on GDPx Recursive Self-Improvement is 39.0% by Grok 5 (SpaceXSI), followed by GPT-6.3 Astra (38.7%), GPT-Ada (38.…
  - 168：Next:Leader: Grok 5 [/models/grok-5]Claude Opus 5.6 vs Claude Fable 5.2 [/compa…
  - 172：Grok 5 holds the top GDPx Recursive Self-Improvement score at 39.0…
- `b-bl-gdpx-software-engineering.txt`（4 处，列前 3）
  - 166：…onnet 5.6 (Anthropic), followed by Claude Opus 5.6 (60.0%), Grok 5 (31.1%), GPT-6.3 Astra (28.9%) and GPT-Ada (28.9%), across …
  - 232：3Grok 5 (max) [/models/grok-5#max]31.1%
  - 266：3NewGrok 5 [/models/grok-5#max]max [/models/grok-5#max]SpaceXSI31.1%78…
- `b-byte-grok5.txt`（10 处，列前 3）
  - 1：SpaceXSI launches Grok 5 beta, claims Tesla test record · Byte
  - 175：SpaceXSI launches Grok 5 beta, claims Tesla test record
  - 177：SpaceXSI says its new Grok 5 model sets a record on a Tesla engineering test. Its own ta…
- `b-gdpx-board.txt`（2 处）
  - 110：Grok 529.9
  - 220：3Grok 5SpaceX29.9%$51.28/task29.9%$51.28341K
- `b-gdpx-changelog.txt`（1 处）
  - 12：Added Grok 5 (Grok Build, Max).
- `b-grok-docs-agents-grok5.txt`（14 处，列前 3）
  - 1：Grok 5 Beta | SpaceXSI Docs
  - 79：Grok 5 Beta [/build/agents-window/models/grok-5-beta]
  - 119：Grok 5 Beta [#grok-5-beta]
- `b-grok-docs-grok5-beta.txt`（10 处，列前 3）
  - 1：Grok 5 Beta | SpaceXSI Docs
  - 13：…rce=docs&utm_medium=referral&utm_campaign=developers-models-grok-5-beta&utm_content=header-api-console]
  - 24：Grok 5Beta [/developers/grok-5-beta]
- `b-grok-docs-models.txt`（7 处，列前 3）
  - 24：Grok 5Beta [/developers/grok-5-beta]
  - 61：…campaign=developers-models&utm_content=article-api-key]Meet Grok 5 [https://spacexsi.com/news/grok-5]
  - 63：Grok 5
- `b-grok-docs-pricing.txt`（6 处，列前 3）
  - 24：Grok 5Beta [/developers/grok-5-beta]
  - 61：…ampaign=developers-pricing&utm_content=article-api-key]Meet Grok 5 [https://spacexsi.com/news/grok-5]
  - 69：grok-5-beta [/developers/models/grok-5-beta]Beta50% off576k
- `b-llmsranked-opus56-vs-grok5.txt`（54 处，列前 3）
  - 1：Claude Opus 5.6 vs Grok 5: which to use | LLMs Ranked
  - 40：Claude Opus 5.6 vs Grok 5
  - 42：Claude Opus 5.6 vs Grok 5
- `b-n163-grok5.txt`（28 处，列前 3）
  - 1：马斯克跨年发Grok 5测试版，22万块GPU练11天！办公拿第一|gpu|特斯拉|谷歌|grok_网易科技
  - 253：马斯克跨年发Grok 5测试版，22万块GPU练11天！办公拿第一
  - 284：在独立评测机构Artificial Analysis的综合智能指数中，Grok 5拿到60分，比上代Grok 4.7高出25分，与谷歌 [https://tech.163.com/keywords/8/…
- `b-qq-grok5-cost.txt`（13 处，列前 3）
  - 1：Grok 5赶在2026年最后一天上线，竞争开始按单任务成本算账_腾讯新闻
  - 3：Grok 5赶在2026年最后一天上线，竞争开始按单任务成本算账
  - 9：SpaceXSI给Grok 5安排的一道测试题，来自自家工程师设计可复用火箭制导系统时实际解决的问题。2026年12月31日，这个新模型以beta形式…
- `b-qq-grok5-gdpx.txt`（44 处，列前 3）
  - 11：问AI · SpaceX与特斯拉的工程如何赋能Grok 5？
  - 19：2026年收官之际，马斯克旗下SpaceX AI于12月31日（北京时间1月1日凌晨）正式推出Grok 5 Beta，并向部分用户开放测试。
  - 21：马斯克对这款新模型寄予厚望。他亲自发帖称，Grok 5在特斯拉和SpaceX的部分真实工程基准测试中，已经超过所有公开发布的前沿模型，后续还将以几乎每天都有明显进步的速度持续…
- `b-sina-7x24-grok5.txt`（2 处）
  - 1：Grok 5综合智能评分出炉：全球第四_7x24小时财经新闻_新浪网
  - 9：权威AI评测机构Artificial Analysis于美东时间2026年12月31日公布Grok 5的评测结果。结果显示，该模型在综合智能指数中获得60分，较上一代Grok 4.7的35分大幅提升，位居全球第四，仅次于A…
- `b-sina-grok5.txt`（59 处，列前 3）
  - 1：马斯克新年第一炸，Grok 5震撼发布|SpaceX|埃隆·马斯克|c++|Token|GPU_手机新浪网
  - 11：马斯克新年第一炸，Grok 5震撼发布
  - 20：原标题：马斯克新年第一炸，Grok 5震撼发布
- `b-spacexsi-grok5.txt`（58 处，列前 3）
  - 1：Introducing Grok 5 | SpaceX Super Intelligence
  - 47：Introducing Grok 5
  - 50：Request beta [https://grok.com/grok-5-beta?utm_source=website&utm_medium=referral&utm_campaign=gr…
- `b-spacexsi-news.txt`（3 处）
  - 51：Introducing Grok 5
  - 53：Read post: Introducing Grok 5 [/news/grok-5]
  - 91：Grok 5Dec 2026 [/news/grok-5]
- `b-stackfutures-grok5.txt`（11 处，列前 3）
  - 1：Grok 5 Scores 60 on Artificial Analysis, Up 25 Points on Grok 4.7,…
  - 413：Grok 5 Scores 60 on Artificial Analysis, Up 25 Points on Grok 4.7,…
  - 415：Grok 5 scores 60 on Artificial Analysis Intelligence Index v5.1.1,…

### 「60」（别名：2.98、6.97）

- `b-aa-eval-briefcase.txt`（27 处，列前 3）
  - 79：32 of 360 models
  - 91：32 of 360 models
  - 115：32 of 360 models
- `b-aa-eval-omniscience.txt`（1 处）
  - 148：−20−1001020304050607080
- `b-aa-eval-tb41.txt`（3 处）
  - 47：View on arXiv [https://arxiv.org/abs/2601.11868]
  - 61：2601.11868
  - 62：[https://arxiv.org/abs/2601.11868]
- `b-aa-grok5-article.txt`（4 处，列前 3）
  - 1：Grok 5 scores 60 on the Artificial Analysis Intelligence Index, behind only …
  - 28：Grok 5 scores 60 on the Artificial Analysis Intelligence Index, in line with…
  - 37：… per Task than Grok 4.7. Grok 5 (high) and (max) both score 60, with high costing 57% less per task ($2.98 vs $6.97)
- `b-aa-leaderboard-models.txt`（7 处，列前 3）
  - 112：60
  - 114：$2.98
  - 1406：HyperNova 60B 2605 High, Based on gpt-oss-120b
- `b-aa-methodology-intelligence.txt`（25 处，列前 3）
  - 259：…) by judge panel, anchored to DeepSeek V4.1 Flash (max) at 1600, frozen & scaled✓✗
  - 285：ScienceMLCR-AA60 questions (expert + compound tiers)3Open AnswerLLM judge pa…
  - 496：Paper: https://arxiv.org/abs/2604.18934 [https://arxiv.org/abs/2604.18934]
- `b-aa-model-grok47.txt`（2 处）
  - 590：60
  - 700：AA-PersonalityBench: Transparency Score (60)
- `b-aa-model-grok5.txt`（9 处，列前 3）
  - 46：60
  - 68：$6.97
  - 87：Grok 5 (Max) scores 60 on the Artificial Analysis Intelligence Index, placing it w…
- `b-aa-model-opus56.txt`（1 处）
  - 720：AA-PersonalityBench: Conviction Score (60)
- `b-aihot-home.txt`（2 处）
  - 21：…an.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 73：…s 公布 Grok 5 评测结果，在 Artificial Analysis Intelligence Index 得 60 分，比 Grok 4.7 提升 25 分，与 Gemini 4 Neon (xhigh) 相当，仅落后 Anthrop…
- `b-aihot-hot.txt`（5 处，列前 3）
  - 21：…an.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 43：…仍在持续变好；SpaceX Super Intelligence 称其在 Artificial Analysis 上以 60 分成为最强模型之一，并称这让 SpaceX 跻身前三的超级智能公司。这些说法均未附具体对比数据。另有报道称，Grok …
  - 69：….66T、激活参数 528 亿，稀疏度 50.4 倍，由 4 人团队在 2,304 块英伟达 GB300 GPU 上约 60 天完成训练。
- `b-aihot-story-grok5.txt`（8 处，列前 3）
  - 21：…an.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 41：…仍在持续变好；SpaceX Super Intelligence 称其在 Artificial Analysis 上以 60 分成为最强模型之一，并称这让 SpaceX 跻身前三的超级智能公司。这些说法均未附具体对比数据。另有报道称，Grok …
  - 96：…looped transformer，用 100 万亿 token 训练，Artificial Analysis 评分 60，与 Gemini 4 Neon 持平，目前处于封闭测试。
- `b-benchleader-gdpx-zh.txt`（2 处）
  - 316：…grok-4-7#xhigh]xhigh [/zh/models/grok-4-7#xhigh]SpaceXSI3.9%60.6Grok Build$16.34145k
  - 324：…//huggingface.co/thinkingmachines/Inkling]2.3%–OpenCode$6.7060k
- `b-benchleader-gdpx.txt`（2 处）
  - 316：…ls/grok-4-7#xhigh]xhigh [/models/grok-4-7#xhigh]SpaceXSI3.9%60.5Grok Build$16.34145k
  - 324：…//huggingface.co/thinkingmachines/Inkling]2.3%–OpenCode$6.7060k
- `b-bl-gdpx-alignment.txt`（1 处）
  - 310：…ls/grok-4-7#xhigh]xhigh [/models/grok-4-7#xhigh]SpaceXSI0.9%60.5Grok Build$33.89140k
- `b-bl-gdpx-biology.txt`（1 处）
  - 306：…ls/grok-4-7#xhigh]xhigh [/models/grok-4-7#xhigh]SpaceXSI7.7%60.5Grok Build$1.8740k
- `b-bl-gdpx-chip-design.txt`（1 处）
  - 326：…ls/grok-4-7#xhigh]xhigh [/models/grok-4-7#xhigh]SpaceXSI0.0%60.5Grok Build$24.28195k
- `b-bl-gdpx-cybersecurity.txt`（1 处）
  - 286：…s/grok-4-7#xhigh]xhigh [/models/grok-4-7#xhigh]SpaceXSI14.8%60.5Grok Build$10.81198k
- `b-bl-gdpx-hardware-design.txt`（2 处）
  - 280：…max]max [/models/gpt-6-2-sol#max]OpenAI15.6%74.0Codex$27.55560k
  - 324：…ls/grok-4-7#xhigh]xhigh [/models/grok-4-7#xhigh]SpaceXSI0.5%60.5Grok Build$29.85227k
- `b-bl-gdpx-materials-science.txt`（7 处，列前 3）
  - 166：…ce is 64.0% by GPT-Ada (OpenAI), followed by GPT-6.3 Astra (60.6%), Claude Opus 5.6 (49.6%), Grok 5 (41.4%) and GPT-6.2 As…
  - 174：GPT-6.3 Astra is second on GDPx Materials Science at 60.6% (GDPx by SemiAnalysis, board last updated 31 Dec 2026).
  - 230：…3 Astra (persistent mode) [/models/gpt-6-3-astra#persistent]60.6%
- `b-bl-gdpx-quant-trading.txt`（3 处）
  - 268：…models/claude-opus-5-6#max]Anthropic45.6%85.4Claude Code$29.60428k
  - 314：…max [/models/minimax-m4#max]MiniMax9.6%66.1Claude Code$5.81560k
  - 316：…ls/grok-4-7#xhigh]xhigh [/models/grok-4-7#xhigh]SpaceXSI9.1%60.5Grok Build$20.4689k
- `b-bl-gdpx-rsi.txt`（2 处）
  - 274：…max]max [/models/gpt-6-astra#max]OpenAI24.9%72.0Codex$129.28602k
  - 324：…ls/grok-4-7#xhigh]xhigh [/models/grok-4-7#xhigh]SpaceXSI5.2%60.5Grok Build$10.64126k
- `b-bl-gdpx-software-engineering.txt`（8 处，列前 3）
  - 166：…Claude Sonnet 5.6 (Anthropic), followed by Claude Opus 5.6 (60.0%), Grok 5 (31.1%), GPT-6.3 Astra (28.9%) and GPT-Ada (28.…
  - 174：Claude Opus 5.6 is second on GDPx Software Engineering at 60.0% (GDPx by SemiAnalysis, board last updated 31 Dec 2026).
  - 230：2Claude Opus 5.6 (max) [/models/claude-opus-5-6#max]60.0%
- `b-byte-grok5.txt`（6 处，列前 3）
  - 90：DATA SAAS+0.60%
  - 154：DATA SAAS+0.60%
  - 203：AA Intelligence Index60656159
- `b-gdpx-blog.txt`（12 处，列前 3）
  - 66：…%2Fsubstack-post-media.s3.amazonaws.com%2Fpublic%2Fimages%2F6055d6d4-60f1-4bcc-88ea-596719f3cf9d_2048x1919.png]
  - 73：…t-media.s3.amazonaws.com%2Fpublic%2Fimages%2F69efc6d9-782a-4606-9199-0b4cabac786a_1991x2048.png]
  - 165：…dpval/viewer/default/train?q=0ec25916-1b5c-4bfe-93d3-4e103d860f3a&row=180], etc [https://huggingface.co/datasets/openai/gd…
- `b-grok-docs-pricing.txt`（3 处）
  - 175：$0.60
  - 219：…ok-4.5]Long context ≥ 200k tokens500k$2.00$0.30$6.00$4.00$0.60$12.00
  - 576：For grok-4.7 this is $2.20 / $0.55 / $6.60 per 1M tokens (input / cached input / output) below 200k pr…
- `b-llmsranked-opus56-vs-grok5.txt`（8 处，列前 3）
  - 66：…ial Analysis Intelligence Index v5.1.1: Opus 5.6 65, Grok 5 60.
  - 70：…ask at Max: Opus 5.6 $11.54, Grok 5 $6.97. Grok 5 at High: $2.98.
  - 88：…is index, so this comparison is direct: 65 for Opus 5.6 and 60 for Grok 5 at Max effort. Opus leads on HLE-Diamond (75.9% …
- `b-n163-grok5.txt`（47 处，列前 3）
  - 284：在独立评测机构Artificial Analysis的综合智能指数中，Grok 5拿到60分，比上代Grok 4.7高出25分，与谷歌 [https://tech.163.com/keywords/8/3/8c…
  - 348：…的推理强度从高档（High）调到最高档（Max），平均每项任务的花费从2.98美元升至6.97美元，两档的综合得分却都是60分。
  - 791：[https://www.163.com/dy/article/LFDONPU60519AT9B.html?f=post2020_dy_recommends]
- `b-qq-grok5-cost.txt`（5 处，列前 3）
  - 15：Grok 5在Artificial Analysis智能指数上得到60分，该机构称其较Grok 4.7提高25分。这个成绩与Gemini 4 Neon（xhigh）基本处于同一档，排在Ant…
  - 29：不同推理档位的成本差异已经量化。high和max两档在智能指数上同为60分，high档单任务成本为2.98美元，max档为6.97美元，前者低57%。AA还测算，在低、高以及各自最高努力档位下…
  - 31：响应速度也被放进了产品指标。官方早期测试中，Grok Bot首个回复约快60%，完整一轮交互快25%至40%。开发侧则可接入Grok Build，该工具前身为Cursor，已能在虚拟Mac上运行X…
- `b-qq-grok5-gdpx.txt`（3 处）
  - 25：第三方评测中，Grok 5的智能指数得分由上一代Grok 4.7的34分提升至60分，并在智能体知识工作能力评测（AA-Briefcase）中位列第一。
  - 109：…ficial Analysis的智能指数（AA Intelligence Index v5.1.1）中，Grok 5获得60分，较Grok 4.7的34分提升26分。
  - 147：…k 5在智能指数上较上一代提高20至26分，每项任务成本则下降52%至89%。在高推理强度下，它与最高推理强度的成绩同为60分，但单项任务成本分别为2.98美元和6.97美元。
- `b-sina-7x24-grok5.txt`（1 处）
  - 9：…ial Analysis于美东时间2026年12月31日公布Grok 5的评测结果。结果显示，该模型在综合智能指数中获得60分，较上一代Grok 4.7的35分大幅提升，位居全球第四，仅次于Anthropic的Claude Opus 5.6、C…
- `b-sina-grok5.txt`（6 处，列前 3）
  - 67：在第三方权威评测AA智力指数上，Grok 5狂飙25分，直冲60分，反超Gemini 4 Neon，距离GPT-6.3 Astra仅差1分。
  - 171：第三方评测机构rtificial Analysis第 一时间放出了Grok 5的成绩，一口气狂涨25分，直冲60分！
  - 176：有趣的是，Grok 5在最高推理档（Max）和高推理档（High）下，四舍五入后的成绩竟然都是60分。
- `b-spacexsi-grok5.txt`（7 处，列前 3）
  - 74：60
  - 302：60.5%
  - 326：60.2%
- `b-stackfutures-grok5.txt`（9 处，列前 3）
  - 1：Grok 5 Scores 60 on Artificial Analysis, Up 25 Points on Grok 4.7, and Its H…
  - 5：CL-SN56 609 —
  - 205：CL-SN56 609 —

### 「256K」（别名：Briefcase）

- `b-aa-eval-briefcase.txt`（59 处，列前 3）
  - 1：AA-Briefcase v1.1: Agentic Knowledge Work Benchmark | Artificial Analysi…
  - 26：AA-Briefcase v1.1: Agentic Knowledge Work Benchmark
  - 34：AA-Briefcase Launch Article
- `b-aa-eval-omniscience.txt`（3 处）
  - 129：Artificial Analysis Intelligence Index v5.1.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 434：AA-Briefcase v1.1: Agentic Knowledge Work Benchmark
  - 437：[/evaluations/aa-briefcase]
- `b-aa-eval-tb41.txt`（2 处）
  - 273：AA-Briefcase v1.1: Agentic Knowledge Work Benchmark
  - 276：[/evaluations/aa-briefcase]
- `b-aa-evaluations.txt`（2 处）
  - 49：AA-Briefcase v1.1
  - 55：[/evaluations/aa-briefcase]
- `b-aa-grok5-article.txt`（3 处）
  - 35：➤ Grok 5 ranks #1 on AA-Briefcase: Grok 5 (max) scores 1822 Elo on AA-Briefcase, our benchmar…
  - 47：…ut, $0.20 cached, $6 output / 1M tokens) and long context (>256K tokens; $4 input, $0.40 cached, $12 output / 1M tokens)
  - 57：Grok 5 (max) ranks first on AA-Briefcase with 1822 Elo, up from 1628 for Grok 4.7 (xhigh) with parti…
- `b-aa-leaderboard-models.txt`（22 处，列前 3）
  - 760：256k
  - 776：256k
  - 792：256k
- `b-aa-methodology-intelligence.txt`（16 处，列前 3）
  - 42：AA-Briefcase v1.1 [#aa-briefcase]
  - 188：…is Intelligence Index v5.1.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, GDP.pdf v1.1, FrontierCode-A…
  - 200：Knowledge Work (25%)AA-Briefcase v1.191 tasks across 4 scenarios1Agentic task completion wit…
- `b-aa-model-grok47.txt`（14 处，列前 3）
  - 168：…is Intelligence Index v5.1.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 176：Artificial Analysis Intelligence Index v5.1.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 182：…is Intelligence Index v5.1.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
- `b-aa-model-grok5.txt`（14 处，列前 3）
  - 164：…is Intelligence Index v5.1.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 172：Artificial Analysis Intelligence Index v5.1.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 178：…is Intelligence Index v5.1.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
- `b-aa-model-opus56.txt`（14 处，列前 3）
  - 164：…is Intelligence Index v5.1.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 172：Artificial Analysis Intelligence Index v5.1.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 178：…is Intelligence Index v5.1.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
- `b-benchleader-gdpx-zh.txt`（1 处）
  - 424：AA-Briefcase v1.1 [/zh/benchmarks/aa_briefcase]
- `b-benchleader-gdpx.txt`（1 处）
  - 424：AA-Briefcase v1.1 [/benchmarks/aa_briefcase]
- `b-bl-gdpx-alignment.txt`（1 处）
  - 402：AA-Briefcase v1.1 [/benchmarks/aa_briefcase]
- `b-bl-gdpx-chip-design.txt`（1 处）
  - 402：AA-Briefcase v1.1 [/benchmarks/aa_briefcase]
- `b-bl-gdpx-hardware-design.txt`（1 处）
  - 402：AA-Briefcase v1.1 [/benchmarks/aa_briefcase]
- `b-bl-gdpx-materials-science.txt`（1 处）
  - 402：AA-Briefcase v1.1 [/benchmarks/aa_briefcase]
- `b-bl-gdpx-rsi.txt`（1 处）
  - 402：AA-Briefcase v1.1 [/benchmarks/aa_briefcase]
- `b-bl-gdpx-software-engineering.txt`（1 处）
  - 402：AA-Briefcase v1.1 [/benchmarks/aa_briefcase]
- `b-byte-grok5.txt`（2 处）
  - 209：…els.” It ranked the model first on another of its tests, AA-Briefcase.
  - 211：…on CodeBench 4.1, against $15.62 for Claude Opus 5.6. On AA-Briefcase, it puts the cost at $7.93 per task, against $17.58 for GPT…
- `b-grok-docs-agents-grok5.txt`（3 处）
  - 129：256k
  - 191：…pool is charged at the rates below. Requests with more than 256k input tokens bill at 2x the standard rates. Long-context bi…
  - 237：Long context (>256k input tokens) is billed at 2x standard rates, up to 576k
- `b-grok-docs-grok5-beta.txt`（5 处，列前 3）
  - 102：< 256k prompt tokens
  - 116：≥ 256k prompt tokens
  - 132：< 256kList price $2.00, beta price $1.00 / 1M tokens$2.00$1.00 / 1…
- `b-grok-docs-pricing.txt`（2 处）
  - 83：Long context ≥ 256k tokens
  - 213：…a [/developers/models/grok-5-beta]Beta50% offLong context ≥ 256k tokens576kList price $2.00, beta price $1.00$2.00$1.00List …
- `b-llmsranked-opus56-vs-grok5.txt`（2 处）
  - 90：…ts 46.0% on GDP.pdf against 42.0%, and it ranks first on AA-Briefcase, a test of reports, analysis and presentations. Terminal-Be…
  - 257：…0 on Artificial Analysis's v5.1.1 index. Grok 5 leads on AA-Briefcase, cost and time per task.
- `b-n163-grok5.txt`（1 处）
  - 286：在该机构的办公测试AA-Briefcase中，Grok 5以1822分排名第一，略高于同样开到最高推理档（Max）的Claude Sonnet 5.5。
- `b-qq-grok5-cost.txt`（2 处）
  - 17：拉开差距的是具体任务。Grok 5（max）在考察智能体知识工作的AA-Briefcase上取得1822 Elo，排名第一，略高于Claude Sonnet 5.5（max）。终端操作的增幅更大，Termina…
  - 27：AA记录的Grok 5标准牌价为每百万tokens输入2美元、缓存输入0.20美元、输出6美元；上下文超过256K tokens后，三项价格分别升至4美元、0.40美元和12美元。缓存折扣由Grok 4.7的75%提高到90%。官方所…
- `b-qq-grok5-gdpx.txt`（3 处）
  - 25：第三方评测中，Grok 5的智能指数得分由上一代Grok 4.7的34分提升至60分，并在智能体知识工作能力评测（AA-Briefcase）中位列第一。
  - 119：在Artificial Analysis Briefcase测试中，它取得1822 Elo，超过其他参测模型。该测试主要考察智能体完成专业知识工作的能力，包括分析和报告等任务。
  - 143：在Artificial Analysis Briefcase知识工作测试中，Grok 5每项任务的成本为7.93美元，GPT-6.3 Astra为17.58美元，Claude Op…
- `b-sina-grok5.txt`（1 处）
  - 203：在AA独立评测的AA-Briefcase中，Grok 5以1822的Elo积分，拿下第 一，成本却低了55%！
- `b-spacexsi-grok5.txt`（3 处）
  - 218：AA-Briefcase v1.1 (Elo)
  - 537：…osts less than half as much as other frontier models. On AA Briefcase, which measures professional knowledge work such as analysi…
  - 549：Knowledge workArtificial Analysis Briefcase
- `b-stackfutures-grok5.txt`（2 处）
  - 421：Grok 5 (max) scores 1,822 Elo on AA-Briefcase, the index’s agentic knowledge-work test, first place and s…
  - 445：…, $0.20 cached input and $6 output per million tokens up to 256K tokens of context, doubling to $4, $0.40 and $12 beyond tha…
