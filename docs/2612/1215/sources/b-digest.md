# b 组取证索引（barking digest，2026-12-17T00:39:32+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| b-aa-gemini-d2 | ok | `b-b-aa-gemini-d2.txt`（8 KB） | https://artificialanalysis.ai/decision-models/gemini-decision-2 |
| b-aa-decision-index | ok | `b-b-aa-decision-index.txt`（12 KB） | https://artificialanalysis.ai/evaluations/artificial-analysis-decision-index |
| b-aistudio-decisions | blocked：正文过短（37 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://aistudio.google.com/docs/decisions-api |
| b-google-blog | ok | `b-b-google-blog.txt`（25 KB） | https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-decision-2/ |
| b-gemini-changelog | blocked：正文过短（37 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://ai.google.dev/gemini-api/docs/changelog |
| b-decisions-doc | blocked：正文过短（37 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://ai.google.dev/gemini-api/docs/decisions |
| b-aa-gemini-d1 | ok | `b-b-aa-gemini-d1.txt`（8 KB） | https://artificialanalysis.ai/decision-models/gemini-decision-1 |
| b-aa-glide | ok | `b-b-aa-glide.txt`（8 KB） | https://artificialanalysis.ai/decision-models/glide-v1-3 |
| b-blog-rss | ok | — | https://blog.google/innovation-and-ai/models-and-research/gemini-models/rss/ |
| b-blog-feed | ok | `b-b-blog-feed.txt`（10 KB） | https://blog.google/feed/ |
| b-devblog-rss | ok | — | https://developers.googleblog.com/feeds/posts/default?alt=rss |
| b-devblog-feed | ok | — | https://developers.googleblog.com/feeds/posts/default |
| b-aa-hle-eval | ok | `b-b-aa-hle-eval.txt`（11 KB） | https://artificialanalysis.ai/evaluations/hle-multichoice |
| b-aa-omni-eval | ok | `b-b-aa-omni-eval.txt`（10 KB） | https://artificialanalysis.ai/evaluations/aa-omniscience-decision |
| b-aa-paperclip-eval | ok | `b-b-aa-paperclip-eval.txt`（13 KB） | https://artificialanalysis.ai/evaluations/aa-paperclip |
| b-aa-gemini-d2-methodology | ok | `b-b-aa-gemini-d2-methodology.txt`（28 KB） | https://artificialanalysis.ai/methodology/decision-index |

抓取日志以外的文本：`b-changelog-fulltext.txt`、`b-changelog.txt`、`b-decisions-doc-fulltext.txt`、`b-decisions-doc.txt`

热度：`docs/2612/1215/sources/b-heat.json`

## 命中

### 「Gemini Decision 2」（别名：GLiDE）

- `b-b-aa-decision-index.txt`（1 处）
  - 199：…lefClef-OmniNemotron 3.5 DecisionGLiDE v1.3Gemini Decision 1Gemini Decision 2Mercury Decided1.2d1.3-ultraDrex Max v2Drex 2.0GPT-6 Luna (D…
- `b-b-aa-gemini-d1.txt`（1 处）
  - 179：…lefClef-OmniNemotron 3.5 DecisionGLiDE v1.3Gemini Decision 1Gemini Decision 2Mercury Decided1.2d1.3-ultraDrex Max v2Drex 2.0GPT-6 Luna (D…
- `b-b-aa-gemini-d2.txt`（7 处，列前 3）
  - 1：Gemini Decision 2: Release, Decision Index Score, Performance & Price | Artif…
  - 30：Gemini Decision 2: Release, Decision Index Score, Performance & Price
  - 63：Compared with other decision models, Gemini Decision 2 is amongst the leading models on the Decision Index, but pa…
- `b-b-aa-glide.txt`（7 处，列前 3）
  - 1：GLiDE v1.3: Release, Decision Index Score, Performance & Price | …
  - 28：GLiDE v1.3: Release, Decision Index Score, Performance & Price
  - 61：Compared with other decision models, GLiDE v1.3 is amongst the leading models on the Decision Index, b…
- `b-b-aa-hle-eval.txt`（1 处）
  - 132：…lefClef-OmniNemotron 3.5 DecisionGLiDE v1.3Gemini Decision 1Gemini Decision 2Mercury Decided1.2d1.3-ultraDrex 2.0GPT-6 Luna (Decisions)De…
- `b-b-aa-omni-eval.txt`（1 处）
  - 131：…lefClef-OmniNemotron 3.5 DecisionGLiDE v1.3Gemini Decision 1Gemini Decision 2Mercury Decided1.2d1.3-ultraDrex Max v2Drex 2.0GPT-6 Luna (D…
- `b-b-aa-paperclip-eval.txt`（1 处）
  - 126：…lefClef-OmniNemotron 3.5 DecisionGLiDE v1.3Gemini Decision 1Gemini Decision 2Mercury Decided1.2d1.3-ultraDrex Max v2Drex 2.0GPT-6 Luna (D…
- `b-b-google-blog.txt`（24 处，列前 3）
  - 1：Gemini Decision 2: A frontier decision model
  - 7：Gemini Decision 2: A frontier decision model
  - 503：Gemini Decision 2: A frontier decision model
- `b-changelog-fulltext.txt`（3 处）
  - 24：* **Gemini Decision 2 (`gemini-decision-2`)**: Released
  - 25：[Gemini Decision 2](/docs/models/gemini-decision-2) alongside
  - 27：[Decisions API](/docs/decisions-api) (`v1beta`). Gemini Decision 2
- `b-decisions-doc-fulltext.txt`（15 处，列前 3）
  - 14：video. It uses Gemini Decision models ([Gemini Decision 2](/docs/models/gemini-decision-2) and
  - 226：> probabilities from 0.01 to 0.99, while Gemini Decision 2 covers the full [0, 1]
  - 452：… how score confidence differs between Gemini Decision 1 and Gemini Decision 2.

### 「AA-Omniscience-Decision」（别名：HLE-MultiChoice、Decision Index）

- `b-b-aa-decision-index.txt`（35 处，列前 3）
  - 1：Artificial Analysis Decision Index v2.1 | Artificial Analysis
  - 26：Artificial Analysis Decision Index v2.1
  - 32：…[/evaluations/when2call], NVIDIA's tool-calling evaluation; AA-Omniscience-Decision v1.1 [/evaluations/aa-omniscience-decision], a private data…
- `b-b-aa-gemini-d1.txt`（27 处，列前 3）
  - 1：Gemini Decision 1: Release, Decision Index Score, Performance & Price | Artificial Analysis
  - 24：Artificial Analysis Decision Index [/evaluations/artificial-analysis-decision-index]
  - 30：Gemini Decision 1: Release, Decision Index Score, Performance & Price
- `b-b-aa-gemini-d2-methodology.txt`（35 处，列前 3）
  - 1：Decision Index Benchmarking | Artificial Analysis
  - 28：Artificial Analysis Decision Index [#artificial-analysis-decision-index]
  - 42：Artificial Analysis Decision Index Evaluations [#decision-index-evaluations]
- `b-b-aa-gemini-d2.txt`（27 处，列前 3）
  - 1：Gemini Decision 2: Release, Decision Index Score, Performance & Price | Artificial Analysis
  - 24：Artificial Analysis Decision Index [/evaluations/artificial-analysis-decision-index]
  - 30：Gemini Decision 2: Release, Decision Index Score, Performance & Price
- `b-b-aa-glide.txt`（27 处，列前 3）
  - 1：GLiDE v1.3: Release, Decision Index Score, Performance & Price | Artificial Analysis
  - 24：Artificial Analysis Decision Index [/evaluations/artificial-analysis-decision-index]
  - 28：GLiDE v1.3: Release, Decision Index Score, Performance & Price
- `b-b-aa-hle-eval.txt`（23 处，列前 3）
  - 1：HLE-MultiChoice v1.1 Benchmark | Artificial Analysis
  - 26：HLE-MultiChoice v1.1 Benchmark
  - 35：HLE-MultiChoice v1.1 is 509 of the text-only multiple-choice questions from…
- `b-b-aa-omni-eval.txt`（23 处，列前 3）
  - 1：AA-Omniscience-Decision v1.1 Benchmark | Artificial Analysis
  - 26：AA-Omniscience-Decision v1.1 Benchmark
  - 34：AA-Omniscience-Decision v1.1 poses 500 private questions from AA-Omniscience [/eval…
- `b-b-aa-paperclip-eval.txt`（7 处，列前 3）
  - 45：Artificial Analysis Decision Index
  - 246：Artificial Analysis Decision Index v2.1
  - 262：AA-Omniscience-Decision v1.1 Benchmark
- `b-b-google-blog.txt`（4 处，列前 3）
  - 647：Gemini Decision 2 is frontier on the Artificial Analysis Decision Index, up 13 points, with native text, image, audio, video, and P…
  - 679：…t decision model. It is frontier on the Artificial Analysis Decision Index, improves native multimodal and long-context accuracy, and …
  - 685：…Decision 2 ties for the top spot on the Artificial Analysis Decision Index with a score of 79. It also lowers end-to-end API latency t…

### 「120-170」（别名：30 billion、1,000 questions、262,144、ties for the top spot、particularly expensive）

- `b-b-aa-gemini-d1.txt`（1 处）
  - 63：…emini Decision 1 is below average on the Decision Index and particularly expensive. It's also slower than average. The model supports text, im…
- `b-b-aa-gemini-d2.txt`（1 处）
  - 63：… 2 is amongst the leading models on the Decision Index, but particularly expensive. It's also notably fast. The model supports text, image, au…
- `b-b-google-blog.txt`（2 处）
  - 681：…across Google and external developers have scored more than 30 billion decisions through the API.
  - 685：…ith a score of 79. It also lowers end-to-end API latency to 120-170 ms. Across our evaluations, it displays the largest gains o…
- `b-decisions-doc-fulltext.txt`（4 处，列前 3）
  - 892：and both count toward the 262,144-token limit and billing. To reduce token
  - 1314：| `questions` | map of string to `Question` | yes | 1 to 1,000 questions. You choose the keys (`[A-Za-z0-9_-]+`, up to 64 characters…
  - 1357：| Questions per request | 1 to 1,000 (bounded by the 262,144-token context window) |
