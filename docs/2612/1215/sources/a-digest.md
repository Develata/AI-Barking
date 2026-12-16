# a 组取证索引（barking digest，2026-12-17T00:40:01+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| aa-article | ok | `a-aa-article.txt`（4 KB） | https://artificialanalysis.ai/articles/nvidia-nemotron-3-5-decision |
| aa-article-es | ok | `a-aa-article-es.txt`（4 KB） | https://artificialanalysis.ai/es/articles/nvidia-nemotron-3-5-decision |
| hf-bf16 | ok | `a-hf-bf16.txt`（39 KB） | https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16 |
| aa-model | ok | `a-aa-model.txt`（8 KB） | https://artificialanalysis.ai/decision-models/nemotron-3-5-decision |
| nvblog | ok | `a-nvblog.txt`（17 KB） | https://developer.nvidia.com/blog/nvidia-nemotron-3-5-decision-brings-fast-accurate-decisions-to-ai-agents/ |
| hf-nvfp4 | ok | `a-hf-nvfp4.txt`（32 KB） | https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-NVFP4 |
| aa-index | ok | `a-aa-index.txt`（12 KB） | https://artificialanalysis.ai/evaluations/artificial-analysis-decision-index |
| build | ok | `a-build.txt`（3 KB） | https://build.nvidia.com/nvidia/nemotron-3.5-decision-8b |
| openrouter-oct | ok | `a-openrouter-oct.txt`（12 KB） | https://openrouter.ai/data/october-2026 |

热度：`docs/2612/1215/sources/a-heat.json`

## 命中

### 「Nemotron 3.5 Decision」（别名：nemotron-3-5-decision）

- `a-aa-article-es.txt`（10 处，列前 3）
  - 1：NVIDIA's Nemotron 3.5 Decision lands on the open weights Decision Index frontier | Artific…
  - 28：NVIDIA's Nemotron 3.5 Decision scores 66 on the Artificial Analysis Decision Index, tying …
  - 29：See model page [/es/decision-models/nemotron-3-5-decision]
- `a-aa-article.txt`（10 处，列前 3）
  - 1：NVIDIA's Nemotron 3.5 Decision lands on the open weights Decision Index frontier | Artific…
  - 28：NVIDIA's Nemotron 3.5 Decision scores 66 on the Artificial Analysis Decision Index, tying …
  - 29：See model page [/decision-models/nemotron-3-5-decision]
- `a-aa-index.txt`（1 处）
  - 199：…ion-1.1Bison 31BElephant 9BCeleris-1.1 DecisionClefClef-OmniNemotron 3.5 DecisionGLiDE v1.3Gemini Decision 1Gemini Decision 2Mercury Decided1…
- `a-aa-model.txt`（7 处，列前 3）
  - 1：Nemotron 3.5 Decision: Release, Decision Index Score, Performance & Price | Artif…
  - 30：Nemotron 3.5 Decision: Release, Decision Index Score, Performance & Price
  - 63：Compared with other decision models, Nemotron 3.5 Decision is below average on the Decision Index, but well priced. It…
- `a-build.txt`（2 处）
  - 1：NVIDIA Nemotron 3.5 Decision 8B Model by NVIDIA | NVIDIA NIM
  - 11：nvidia [/nvidia]/NVIDIA Nemotron 3.5 Decision 8B
- `a-hf-bf16.txt`（5 处，列前 3）
  - 303：NVIDIA Nemotron 3.5 Decision is a compact, open, post-trainable 8B decision model that m…
  - 310：…https://docs.nvidia.com/nemo/automodel/recipes-e2e-examples/nemotron-3-5-decision],
  - 695：Developers use it in a system of models: Nemotron 3.5 Decision makes the frequent, bounded decisions in an agent workflow …
- `a-hf-nvfp4.txt`（5 处，列前 3）
  - 252：NVIDIA Nemotron 3.5 Decision is a compact, open, post-trainable 8B decision model that m…
  - 264：…https://docs.nvidia.com/nemo/automodel/recipes-e2e-examples/nemotron-3-5-decision])
  - 650：Developers use it in a system of models: Nemotron 3.5 Decision makes the frequent, bounded decisions in an agent workflow …
- `a-nvblog.txt`（31 处，列前 3）
  - 1：NVIDIA Nemotron 3.5 Decision Brings Fast, Accurate Decisions to AI Agents | NVIDIA Techn…
  - 34：NVIDIA Nemotron 3.5 Decision Brings Fast, Accurate Decisions to AI Agents
  - 45：…ite/?url=https%3A%2F%2Fdeveloper.nvidia.com%2Fblog%2Fnvidia-nemotron-3-5-decision-brings-fast-accurate-decisions-to-ai-agents%2F]

### 「18 ms」（别名：18ms、median latency）

- `a-aa-index.txt`（1 处）
  - 223：Median latency per task, in milliseconds; for the index, each evaluation's…
- `a-aa-model.txt`（1 处）
  - 203：Median latency per task, in milliseconds; for the index, each evaluation's…
- `a-nvblog.txt`（1 处）
  - 87：…ion-index], Nemotron 3.5 Decision’s median latency is about 18 ms per decision on one NVIDIA RTX PRO 6000, the lowest of any …

### 「98ms」（别名：98 ms、Time per Task、timePerTaskMs）

- `a-aa-article-es.txt`（2 处）
  - 35：…model on the Decision Index: Nemotron 3.5 Decision averages 98ms per task, less than half the median of 206ms across all dec…
  - 47：…point serving NVFP4 weights, Nemotron 3.5 Decision averages 98ms Time per Task
- `a-aa-article.txt`（2 处）
  - 35：…model on the Decision Index: Nemotron 3.5 Decision averages 98ms per task, less than half the median of 206ms across all dec…
  - 47：…point serving NVFP4 weights, Nemotron 3.5 Decision averages 98ms Time per Task
- `a-aa-index.txt`（4 处，列前 3）
  - 127：Decision Index vs. Cost per 1M TasksDecision Index vs. Time per Task
  - 215：Artificial Analysis Decision Index: Time per Task
  - 217：Each evaluation's median time per task, averaged with the index's weights · Lower is better
- `a-aa-model.txt`（7 处，列前 3）
  - 55：98 ms
  - 57：Time per task
  - 67：At 98 ms per task, Nemotron 3.5 Decision is notably fast (median: 19…

### 「66」（别名：Decision Index）

- `a-aa-article-es.txt`（6 处，列前 3）
  - 1：NVIDIA's Nemotron 3.5 Decision lands on the open weights Decision Index frontier | Artificial Analysis
  - 28：NVIDIA's Nemotron 3.5 Decision scores 66 on the Artificial Analysis Decision Index, tying for #1 amo…
  - 33：…ts model under 10B parameters: Nemotron 3.5 Decision scores 66, level with Base Labs' Elephant 9B (66) and ahead of Perple…
- `a-aa-article.txt`（6 处，列前 3）
  - 1：NVIDIA's Nemotron 3.5 Decision lands on the open weights Decision Index frontier | Artificial Analysis
  - 28：NVIDIA's Nemotron 3.5 Decision scores 66 on the Artificial Analysis Decision Index, tying for #1 amo…
  - 33：…ts model under 10B parameters: Nemotron 3.5 Decision scores 66, level with Base Labs' Elephant 9B (66) and ahead of Perple…
- `a-aa-index.txt`（19 处，列前 3）
  - 1：Artificial Analysis Decision Index v2.1 | Artificial Analysis
  - 26：Artificial Analysis Decision Index v2.1
  - 32：The Artificial Analysis Decision Index measures the capabilities and performance of decision model…
- `a-aa-model.txt`（23 处，列前 3）
  - 1：Nemotron 3.5 Decision: Release, Decision Index Score, Performance & Price | Artificial Analysis
  - 24：Artificial Analysis Decision Index [/evaluations/artificial-analysis-decision-index]
  - 30：Nemotron 3.5 Decision: Release, Decision Index Score, Performance & Price
- `a-hf-bf16.txt`（21 处，列前 3）
  - 189：Artificial Analysis Decision Index v2.1 [#artificial-analysis-decision-index-v21]
  - 191：Decision Index 0.4.1 [#decision-index-041]
  - 355：Artificial Analysis Decision Index v2.1 [https://artificialanalysis.ai/evaluations/artificial-…
- `a-hf-nvfp4.txt`（20 处，列前 3）
  - 142：Artificial Analysis Decision Index v2.1 [#artificial-analysis-decision-index-v21]
  - 144：Decision Index 0.4.1 [#decision-index-041]
  - 310：Artificial Analysis Decision Index v2.1 [https://artificialanalysis.ai/evaluations/artificial-…
- `a-nvblog.txt`（6 处，列前 3）
  - 61：…peed-accuracy frontier on two independent leaderboards: the Decision Index [https://huggingface.co/spaces/multimodalart/jev-decision-i…
  - 87：On the Decision Index [https://huggingface.co/spaces/multimodalart/jev-decision-i…
  - 91：Figure 2. local.ai Decision Index versus single-shot latency on NVIDIA DGX Spark, from EXO La…

### 「206ms」（别名：199 ms、median）

- `a-aa-article-es.txt`（1 处）
  - 35：…cision averages 98ms per task, less than half the median of 206ms across all decision models we've tested
- `a-aa-article.txt`（1 处）
  - 35：…cision averages 98ms per task, less than half the median of 206ms across all decision models we've tested
- `a-aa-index.txt`（2 处）
  - 217：Each evaluation's median time per task, averaged with the index's weights · Lower is…
  - 223：Median latency per task, in milliseconds; for the index, each eval…
- `a-aa-model.txt`（5 处，列前 3）
  - 65：…sion Index, placing it below average among decision models (median: 68).
  - 67：…ms per task, Nemotron 3.5 Decision is notably fast (median: 199 ms).
  - 69：…n 3.5 Decision on the Decision Index (competitively priced, median: $137).
- `a-nvblog.txt`（1 处）
  - 87：…/multimodalart/jev-decision-index], Nemotron 3.5 Decision’s median latency is about 18 ms per decision on one NVIDIA RTX PRO 6…
- `a-openrouter-oct.txt`（1 处）
  - 66：…ixes for 85 to 97% of agentic prompt tokens in October. The median cache hit rate has risen steeply, from 76.1% in June to ove…

### 「Elephant 9B」（别名：Decider Flash、Jev 1.14、Gemini Decision 1、GPT-6 Luna）

- `a-aa-article-es.txt`（4 处，列前 3）
  - 33：…ers: Nemotron 3.5 Decision scores 66, level with Base Labs' Elephant 9B (66) and ahead of Perplexity's Decider Flash v1.3 (64)
  - 37：…n models: Nemotron 3.5 Decision scores alongside TypeSafe's Jev 1.14 (66) and Google's Gemini Decision 1 (66), and ahead of Open…
  - 45：…ier of Decision Index vs. total parameters, sitting between Elephant 9B and Decider Flash v1.3
- `a-aa-article.txt`（4 处，列前 3）
  - 33：…ers: Nemotron 3.5 Decision scores 66, level with Base Labs' Elephant 9B (66) and ahead of Perplexity's Decider Flash v1.3 (64)
  - 37：…n models: Nemotron 3.5 Decision scores alongside TypeSafe's Jev 1.14 (66) and Google's Gemini Decision 1 (66), and ahead of Open…
  - 45：…ier of Decision Index vs. total parameters, sitting between Elephant 9B and Decider Flash v1.3
- `a-aa-index.txt`（1 处）
  - 199：Microsoft-Decision-1.1Bison 31BElephant 9BCeleris-1.1 DecisionClefClef-OmniNemotron 3.5 DecisionGLiDE …
- `a-aa-model.txt`（1 处）
  - 179：Microsoft-Decision-1.1Bison 31BElephant 9BCeleris-1.1 DecisionClefClef-OmniNemotron 3.5 DecisionGLiDE …

### 「OpenMDW」（别名：openmdw-1.1）

- `a-aa-article-es.txt`（1 处）
  - 43：Weights: Open, OpenMDW 1.1 Licence
- `a-aa-article.txt`（1 处）
  - 43：Weights: Open, OpenMDW 1.1 Licence
- `a-hf-bf16.txt`（4 处，列前 3）
  - 114：License: openmdw-1.1
  - 251：[https://openmdw.ai/license/1-1/]
  - 285：OpenMDW License Agreement, version 1.1 [https://github.com/OpenMDW/…
- `a-hf-nvfp4.txt`（4 处，列前 3）
  - 116：License: openmdw-1.1
  - 200：[https://openmdw.ai/license/1-1/]
  - 234：OpenMDW License Agreement, version 1.1 [https://github.com/OpenMDW/…

### 「DeepInfra」（别名：NVFP4）

- `a-aa-article-es.txt`（1 处）
  - 47：Measured on a pre-release DeepInfra endpoint serving NVFP4 weights, Nemotron 3.5 Decision avera…
- `a-aa-article.txt`（1 处）
  - 47：Measured on a pre-release DeepInfra endpoint serving NVFP4 weights, Nemotron 3.5 Decision avera…
- `a-aa-model.txt`（1 处）
  - 75：ProviderDeepInfra [https://deepinfra.com]
- `a-hf-bf16.txt`（12 处，列前 3）
  - 243：…tps://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-NVFP4]
  - 356：NVFP4, throughput mode, DeepInfra-hosted endpoint
  - 360：NVFP4, throughput mode, 1 × NVIDIA RTX PRO 6000
- `a-hf-nvfp4.txt`（34 处，列前 3）
  - 1：nvidia/NVIDIA-Nemotron-3.5-Decision-8B-NVFP4 · Hugging Face
  - 76：NVIDIA-Nemotron-3.5-Decision-8B-NVFP4 [/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-NVFP4]
  - 105：nvfp4
- `a-nvblog.txt`（2 处）
  - 133：Get Nemotron 3.5 Decision on Hugging Face (NVFP4 [https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision…
  - 137：…], Crusoe, [https://crusoe.ai/models/nemotron-3-5-decision] DeepInfra [https://deepinfra.com/blog/nvidia-nemotron-3-5-decision-re…

### 「21%」（别名：20% of all requests、OpenRouter）

- `a-nvblog.txt`（2 处）
  - 57：…AI traffic, despite being new: Decision models reached over 20% of all requests on OpenRouter from mid-September to late October 2026 [http…
  - 135：Try it hosted on OpenRouter [https://openrouter.ai/] or BLACKBOX.AI [https://www.blackb…
- `a-openrouter-oct.txt`（37 处，列前 3）
  - 1：Tokens rose 37% in October | OpenRouter
  - 26：… and agentic traffic now makes up most of what runs through OpenRouter.
  - 34：Decision models now see 21% of all requests: though the category is only weeks old, dec…

### 「CrowdStrike」（别名：Thoughtworks、SAP、Docusign、Plurai、WRITER）

- `a-nvblog.txt`（7 处，列前 3）
  - 95：…e’s a decision Nemotron 3.5 Decision can make. Leaders like CrowdStrike, Docusign, Factory, Harvey, Plurai, SAP, ServiceNow, Though…
  - 99：CrowdStrike fine-tuned the model to triage cybersecurity detections, ac…
  - 103：In a banking-assistant benchmark from Thoughtworks, a global technology consultancy, it caught more hidden pro…
