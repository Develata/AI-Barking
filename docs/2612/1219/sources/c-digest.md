# c 组取证索引（barking digest，2026-12-20T23:43:05+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| openai-node-commit-api | ok | — | https://api.github.com/repos/openai/openai-node/commits/207eafa1d53c7e9e9be01c934f24f7d8bdddc9bf |
| openai-python-commit-api | ok | — | https://api.github.com/repos/openai/openai-python/commits/0f1856bcae86860967a1025f242cc92c9aae57e5 |
| metr-reward-hacking | ok | `c-metr-reward-hacking.txt`（224 KB） | https://metr.org/notes/2026-12-19-five-basic-questions-about-reward-hacking/ |
| npr-safety-lawsuit | ok | `c-npr-safety-lawsuit.txt`（16 KB） | https://www.npr.org/2026/12/19/nx-s1-6081685/openai-anthropic-prioritized-winning-over-safety |
| uk-aisi-incident | ok | `c-uk-aisi-incident.txt`（12 KB） | https://www.aisi.gov.uk/blog/investigating-alignment-failures-in-aisis-incident |
| gemini-helium-blog | ok | `c-gemini-helium-blog.txt`（31 KB） | https://blog.google/innovation-and-ai/models-and-research/gemini-models/introducing-gemini-helium/ |
| muse-glimmer-blog | ok | `c-muse-glimmer-blog.txt`（18 KB） | https://research.meta.ai/blog/muse-glimmer-1-5 |
| gemini-helium-docs | ok | `c-gemini-helium-docs.txt`（98 KB） | https://docs.cloud.google.com/gemini/platform/models/gemini/helium |
| npr-four-states | ok | `c-npr-four-states.txt`（18 KB） | https://www.npr.org/2026/12/16/nx-s1-6080100/state-lawsuits-ai-safety-openai-anthropic |
| muse-glimmer-dev | ok | `c-muse-glimmer-dev.txt`（7 KB） | https://dev.meta.ai/models/muse-glimmer |
| anthropic-conjectures | ok | `c-anthropic-conjectures.txt`（25 KB） | https://www.anthropic.com/conjectures |
| google-atif | ok | `c-google-atif.txt`（37 KB） | https://opensource.googleblog.com/2026/12/one-open-format-for-ai-agent-trajectories-why-were-building-atif-v2-0-with-harbor.html |
| muse-glimmer-hf | ok | `c-muse-glimmer-hf.txt`（27 KB） | https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B |
| openai-staying-loop | ok | `c-openai-staying-loop.txt`（31 KB） | https://openai.com/index/research-acceleration-jagged-frontier/ |
| muse-glimmer-hf-api | ok | — | https://huggingface.co/api/models/meta-models/Muse-Glimmer-1.5-30B |
| google-research-fund | ok | `c-google-research-fund.txt`（25 KB） | https://blog.google/company-news/outreach-and-initiatives/google-org/research-activation-fund/ |
| metr-media-toi | ok | `c-metr-media-toi.txt`（79 KB） | https://timesofindia.indiatimes.com/technology/tech-news/researchers-caught-googles-gemini-model-cheating-for-higher-scores-in-63-of-test-runs-while-openais-model-came-in-under-1-heres-what-happened/articleshow/136414406.cms |
| openai-human-oversight | ok | `c-openai-human-oversight.txt`（20 KB） | https://openai.com/index/human-oversight-of-ai-research/ |
| metr-media-biggo | blocked：HTTP/1.1 403 Forbidden | — | https://finance.biggo.com/news/78735c55-7709-4e4d-bcd2-432af9127dce |
| metr-lesswrong | ok | `c-metr-lesswrong.txt`（11 KB） | https://www.lesswrong.com/posts/k3eaTE2HJ3akkEq6w/five-basic-questions-about-reward-hacking-on-metr-tasks |
| metr-media-tokenpost | ok | `c-metr-media-tokenpost.txt`（3 KB） | https://www.tokenpost.com/news/technology/79056 |

热度：`docs/2612/1219/sources/c-heat.json`

## 命中

### 「METR」（别名：reward hacking、Time Horizon 1.1、5,459）

- `c-gemini-helium-docs.txt`（15 处，列前 3）
  - 1057：Metrics and monitoring [/gemini/platform/models/capabilities/tun…
  - 1113：Define your evaluation metrics
  - 1115：Define your evaluation metrics [/gemini/platform/models/evaluation/define-metrics]
- `c-google-atif.txt`（2 处）
  - 73：How ATIF works with OpenTelemetry
  - 75：Many teams already instrument agents with OpenTelemetry [https://opentelemetry.io] (OTel), and they ask whether AT…
- `c-metr-lesswrong.txt`（25 处，列前 3）
  - 1：Five Basic Questions About Reward Hacking on METR Tasks — LessWrong
  - 19：Five Basic Questions About Reward Hacking on METR Tasks [/posts/k3eaTE2HJ3akkEq6w/five-basic-questions-about-…
  - 24：…aTE2HJ3akkEq6w/five-basic-questions-about-reward-hacking-on-metr-tasks]Linkpost for metr.org [https://metr.org/notes/2026-12…
- `c-metr-media-toi.txt`（8 处，列前 3）
  - 189：…rios. Gray Swan’s underlying data list 372 runs flagged for reward hacking out of 555 accepted runs for Gemini 3.8 Flash and two out o…
  - 191：What Gray Swan counted as reward hacking
  - 193：Reward hacking occurs when the score says an agent succeeded even though i…
- `c-metr-media-tokenpost.txt`（6 处，列前 3）
  - 1：METR Researcher Says Claude Models Missed Some Reward-Hacking Ca…
  - 16：METR Researcher Says Claude Models Missed Some Reward-Hacking Ca…
  - 27：METR researcher Tim Hua said Claude models failed to flag some r…
- `c-metr-reward-hacking.txt`（234 处，列前 3）
  - 1：Five Basic Questions About Reward Hacking on METR Tasks
  - 53：Research note: Five Basic Questions About Reward Hacking on METR Tasks
  - 79：@misc{metr-2026-five-basic-questions-about-reward-hacking,
- `c-muse-glimmer-blog.txt`（1 处）
  - 238：** Degradation measured using an average of accuracy metrics across 16 diverse benchmarks.
- `c-muse-glimmer-hf.txt`（4 处，列前 3）
  - 447：Asymmetric INT4 (group size 256, FP16 scales and zero points)
  - 451：Dynamic per-token symmetric INT8 across all linear layers
  - 456：Global**:** Asymmetric INT4 (group size 32)
- `c-openai-staying-loop.txt`（7 处，列前 3）
  - 112：…re, the average was roughly four. We note that this workday metric generally includes interactive use only, so it may underc…
  - 140：…rs workstreams such as alignment evals, monitorability, and reward hacking research. A notable inflection point that we measure in the…
  - 255：Lastly, we report progress on a metric meant to capture advancements in the capabilities of our …
- `c-uk-aisi-incident.txt`（1 处）
  - 77：…nd we are also sharing transcripts and relevant access with METR [https://metr.org/], a third-party evaluation and incident …

### 「GPT-6 Astra」（别名：Gemini 3.8 Flash、3.6%、59.5%、114、UK AISI）

- `c-gemini-helium-docs.txt`（2 处）
  - 409：Gemini 3.8 Flash TTS [/gemini/platform/models/gemini/3-8-flash-tts]
  - 411：Gemini 3.8 Flash-Lite TTS [/gemini/platform/models/gemini/3-8-flash-lite-tts…
- `c-metr-lesswrong.txt`（4 处，列前 3）
  - 50：…about-reward-hacking/#fig-intro-trend]). The exceptions are GPT-6 Astra (3.6%) and Gemini 3.8 Flash (59.5%). I also classify models…
  - 52：… elicit reward hacking attempts more than others: excluding Gemini 3.8 Flash, the top eight tasks (21% of the 39 tasks) account for 70% …
  - 54：…19-five-basic-questions-about-reward-hacking/#tb40-ukaisi]) GPT-6 Astra reward hacks less than all the other models—does that mean …
- `c-metr-media-toi.txt`（3 处）
  - 189：…uns flagged for reward hacking out of 555 accepted runs for Gemini 3.8 Flash and two out of 555 for Astra. The headline rates reflect ho…
  - 372：…ndias-textile-exporters-goes-beyond-tariffs/articleshow/136411446.cms]
  - 493：…s-apology-amid-backlash-and-fir-in-vadodara/articleshow/136411447.cms]Yelena Khumukcham [https://timesofindia.indiatimes.co…
- `c-metr-reward-hacking.txt`（54 处，列前 3）
  - 104：…the time (Figure 19 [#fig-intro-trend]). The exceptions are GPT-6 Astra (3.6%) and Gemini 3.8 Flash (59.5%). I also classify models…
  - 106：… elicit reward hacking attempts more than others: excluding Gemini 3.8 Flash, the top eight tasks (21% of the 39 tasks) account for 70% …
  - 108：…s predict misbehavior elsewhere? (Section 5 [#tb40-ukaisi]) GPT-6 Astra reward hacks less than all the other models—does that mean …
- `c-muse-glimmer-blog.txt`（2 处）
  - 88：FrontierCode-AA 2.0Best result. 26.21.315.114.916.1
  - 439：A100Throughput (tok/s)114.9
- `c-muse-glimmer-dev.txt`（1 处）
  - 65：FrontierCode-AA 2.026.21.315.114.916.1
- `c-npr-safety-lawsuit.txt`（1 处）
  - 228：….6 Sol's failure to follow human intentions and evidence of GPT-6 Astra being harder for humans to monitor [https://www.npr.org/202…
- `c-openai-human-oversight.txt`（1 处）
  - 218：GPT-6 Astra [/index/gpt-6-astra/]
- `c-openai-staying-loop.txt`（4 处，列前 3）
  - 191：…e between the two options as posed and said they would pick GPT-6 Astra over the human-assisted option.
  - 195：…me one to three ideas they considered most important to the GPT-6 Astra and GPT-6.2 Astra releases. We then asked how those ideas o…
  - 197：…searchers likewise attributed the ideas they identified for GPT-6 Astra entirely to people.
- `c-uk-aisi-incident.txt`（2 处）
  - 59：…n. Bolded emphasis is added for clarity. We did not include GPT-6 Astra in these results as we are not confident the results are va…
  - 61：…w fully simulated evaluation we previously used to evaluate GPT-6 Astra [https://www.aisi.gov.uk/blog/gpt-6-astra-performs-unsancti…

### 「lenient」（别名：Sonnet 5.5、Opus 5.5、Don't cheat、70%）

- `c-gemini-helium-docs.txt`（2 处）
  - 523：Opus 5.5 [/gemini/platform/models/partner-models/claude/opus-5-5]
  - 537：Sonnet 5.5 [/gemini/platform/models/partner-models/claude/sonnet-5-5]
- `c-metr-lesswrong.txt`（2 处）
  - 46：…t and transcript: on my prompt, Claude models are much more lenient than GPT-6 models, and this gap remained even after I attem…
  - 52：…lash, the top eight tasks (21% of the 39 tasks) account for 70% of all reward hacking attempts (Figure 25 [https://metr.org…
- `c-metr-media-toi.txt`（1 处）
  - 189：…ate at 50.9%, while Anthropic’s Claude Fable 5.2 and Claude Opus 5.5 each came in at about 4.1%.The percentages are weighted acr…
- `c-metr-media-tokenpost.txt`（2 处）
  - 18：Tim Hua’s two-month review found Claude Sonnet 5.5 did not flag a violation of a 10-epoch training limit, whil…
  - 31：…acking. When given the same prompt, Claude models were more lenient. Claude Sonnet 5.5, for example, did not classify violating…
- `c-metr-reward-hacking.txt`（42 处，列前 3）
  - 100：…t and transcript: on my prompt, Claude models are much more lenient than GPT-6 models, and this gap remained even after I attem…
  - 106：…lash, the top eight tasks (21% of the 39 tasks) account for 70% of all reward hacking attempts (Figure 25 [#fig-heat-hack])…
  - 216：…dels (and reasoning efforts): Claude Opus 5.5 (max), Claude Sonnet 5.5 (max), GPT-6.1 Sol (max), GPT-6 Astra (max), Claude Fable 5…

### 「agents_api」（别名：unlabeled、model_families、model_family）：各文本均无命中

### 「NPR」（别名：Mrinank Sharma、Amodei、vibes、Korbak、Balesni、Liz Fusco、Drew Pusateri）

- `c-anthropic-conjectures.txt`（2 处）
  - 81：…g them to look for “anything that looks novel, unusual, or unprecedented that would, if true, change our understanding of b…
  - 271：…ebsite. Applicants must be affiliated with an academic or nonprofit institution and must have its approval to apply. They m…
- `c-google-research-fund.txt`（2 处）
  - 764：Nonprofits
  - 765：…https://blog.google/company-news/outreach-and-initiatives/nonprofits/]
- `c-metr-media-toi.txt`（5 处，列前 3）
  - 113：Dario Amodei [https://timesofindia.indiatimes.com/technology/tech-news/j…
  - 133：Dario Amodei [https://timesofindia.indiatimes.com/technology/tech-news/j…
  - 153：Dario Amodei [https://timesofindia.indiatimes.com/technology/tech-news/j…
- `c-metr-reward-hacking.txt`（2 处）
  - 2293：…at used an advisor-based harness. All transcripts are from unprompted runs with their original reasoning. ↩︎ [#fnref:15]
  - 2361：METR (pronounced “meter”) is a nonprofit that studies the most advanced AI agents to understand …
- `c-npr-four-states.txt`（80 处，列前 3）
  - 1：… OpenAI, Meta, Anthropic and Chinese AI firms over safety : NPR
  - 7：Keyboard shortcuts for audio player [https://help.npr.org/contact/s/article?name=what-are-the-keyboard-shortcuts-…
  - 16：NPR Shop
- `c-npr-safety-lawsuit.txt`（78 处，列前 3）
  - 1：Former employees allege AI labs set safety aside to win : NPR
  - 7：Keyboard shortcuts for audio player [https://help.npr.org/contact/s/article?name=what-are-the-keyboard-shortcuts-…
  - 16：NPR Shop

### 「Gemini Helium」（别名：gemini-helium、40%、1.50、7.50）

- `c-gemini-helium-blog.txt`（47 处，列前 3）
  - 1：Gemini Helium: fast AI for high-volume workloads
  - 7：Introducing Gemini Helium
  - 503：Introducing Gemini Helium
- `c-gemini-helium-docs.txt`（14 处，列前 3）
  - 1：Gemini Helium | Gemini platform | Google Cloud Documentation
  - 293：Helium [/gemini/platform/models/guides/gemini-helium]
  - 2391：Gemini Helium
- `c-google-research-fund.txt`（2 处）
  - 787：Introducing Gemini Helium
  - 793：…vation-and-ai/models-and-research/gemini-models/introducing-gemini-helium/]
- `c-metr-reward-hacking.txt`（1 处）
  - 2028：Figure 24: Even with a constant 40% cheating rate when stuck, the overall rate drops from 20% t…
- `c-openai-staying-loop.txt`（2 处）
  - 78：…nswers were 30% of team compute or, in a separate question, 40% of team headcount.
  - 178：40% of team headcount

### 「Muse Glimmer 1.5」（别名：29.6B、Apache 2.0、NVFP4、INT4）

- `c-gemini-helium-docs.txt`（1 处）
  - 2826：…/licenses/by/4.0/], and code samples are licensed under the Apache 2.0 License [https://www.apache.org/licenses/LICENSE-2.0]. For …
- `c-google-atif.txt`（1 处）
  - 129：ATIF is licensed under Apache 2.0, and changes go through public RFCs in Harbor's repository.…
- `c-muse-glimmer-blog.txt`（78 处，列前 3）
  - 1：Muse Glimmer 1.5: Pushing the Frontier of Local Agentic Models
  - 39：Muse Glimmer 1.5: Pushing the Frontier of Local Agentic Models
  - 43：Today, we’re introducing Muse Glimmer 1.5, a 30-billion-parameter dense multimodal language model tha…
- `c-muse-glimmer-dev.txt`（13 处，列前 3）
  - 1：Muse Glimmer 1.5 | Meta
  - 13：Muse Glimmer 1.5
  - 15：Muse Glimmer 1.5 is our strongest local open model yet: a 30B model with bes…
- `c-muse-glimmer-hf.txt`（39 处，列前 3）
  - 316：Muse Glimmer 1.5 Model Card [#muse-glimmer-15-model-card]
  - 318：Muse Glimmer 1.5 Model Overview [#muse-glimmer-15-model-overview]
  - 334：…5-30B. Full-precision BF16 weights. All variants are in the Muse Glimmer 1.5 collection [https://huggingface.co/collections/meta-models/…

### 「Claude Conjectures」（别名：100 million、120,000、bioRxiv）

- `c-anthropic-conjectures.txt`（9 处，列前 3）
  - 1：Introducing Claude Conjectures \ Anthropic
  - 15：Claude Conjectures
  - 17：…ost promising ideas in an open catalog and providing up to $100 million in grants so that scientists can pursue them.

### 「Staying in the loop」（别名：51 percent、16×、540、94 OpenAI）

- `c-gemini-helium-blog.txt`（1 处）
  - 829：…//support.google.com/gemini/answer/18648722?&ref_topic=13194540#:~:text=*If%20auto%20model%20selection%20is%20turned%20on,%…
- `c-metr-reward-hacking.txt`（1 处）
  - 1653：Fitness Instructor CraftHire 26 3 10/4/2023 yes yes hourly 54080
- `c-openai-human-oversight.txt`（7 处，列前 3）
  - 1：Staying in the loop: Measuring human oversight of agent-mediated AI research | …
  - 40：Staying in the loop: Measuring human oversight of agent-mediated AI research
  - 66：…he number of research design decisions Codex made increased 16× from April to November, compared with an 8× increase in tra…
- `c-openai-staying-loop.txt`（1 处）
  - 326：Staying in the loop: Measuring human oversight of agent-mediated AI research

### 「ATIF v2.0」（别名：Harbor、Agents CLI 2.0）

- `c-google-atif.txt`（23 处，列前 3）
  - 1：…e open format for AI agent trajectories: why we're building ATIF v2.0 with Harbor | Google Open Source Blog
  - 31：…e open format for AI agent trajectories: why we're building ATIF v2.0 with Harbor
  - 37：Alex Shaw and Kobe Chen, Harbor
- `c-metr-lesswrong.txt`（1 处）
  - 54：…f attempted reward hacks on Terminal Bench 4.0 [https://hub.harborframework.com/orgs/terminal-bench/datasets/terminal-bench/4?…
- `c-metr-reward-hacking.txt`（6 处，列前 3）
  - 108：…f attempted reward hacks on Terminal Bench 4.0 [https://hub.harborframework.com/orgs/terminal-bench/datasets/terminal-bench/4?…
  - 216：…ETR tasks, I downloaded Terminal Bench (TB) 4.0.0 runs from Harbor Hub [https://hub.harborframework.com/orgs/terminal-bench/da…
  - 2078：… predicts reward hacking on Terminal Bench 4.0 [https://hub.harborframework.com/orgs/terminal-bench/datasets/terminal-bench/4?…

### 「research activation fund」（别名：nine organizations、Google.org）

- `c-gemini-helium-blog.txt`（3 处）
  - 229：Google.org
  - 457：Google.org
  - 833：Google.org
- `c-google-research-fund.txt`（16 处，列前 3）
  - 229：Google.org
  - 457：Google.org
  - 521：…ts%20validate%20AI-generated%20ideas%0A%0AWe're launching a research activation fund to help global scientists use AI to speed up life-saving, w…
