# c 组取证索引（barking digest，2026-12-20T01:38:43+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| rattle-bugs | ok | `c-rattle-bugs.txt`（6 KB） | https://modulovalue.com/blog/bugs-in-a-verified-parser/ |
| relic-y2k | ok | `c-relic-y2k.txt`（45 KB） | https://www.gr.inc/releases/relic |
| eff-just-the-links | ok | `c-eff-just-the-links.txt`（21 KB） | https://www.eff.org/deeplinks/2026/12/just-links-giving-you-control-over-ai-overviews |
| rattle-repo | ok | `c-rattle-repo.txt`（20 KB） | https://github.com/anthropics/rattle |
| litert-gemma4 | ok | `c-litert-gemma4.txt`（18 KB） | https://developers.googleblog.com/run-gemma-4-faster-on-desktop-with-new-litert-accelerators/ |
| qwen4-adapters | ok | `c-qwen4-adapters.txt`（33 KB） | https://huggingface.co/blog/qwen4-harness-adapters |
| arxiv-2612-28930 | ok | `c-arxiv-2612-28930.txt`（8 KB） | https://arxiv.org/abs/2612.28930 |
| reuters-schumer | blocked：HTTP/1.1 401 Unauthorized | — | https://www.reuters.com/world/schumer-says-putting-guardrails-ai-will-top-democrats-agenda-new-congress-2026-12-18/ |
| ars-gemini-lawsuit | ok | `c-ars-gemini-lawsuit.txt`（10 KB） | https://arstechnica.com/tech-policy/2026/12/mom-sues-google-says-gemini-urged-teen-daughter-to-run-away |
| rattle-threat-model | ok | `c-rattle-threat-model.txt`（8 KB） | https://raw.githubusercontent.com/anthropics/rattle/main/rattle/docs/THREAT_MODEL.md |
| rattle-api | ok | — | https://api.github.com/repos/anthropics/rattle |
| eff-just-links-page | ok | `c-eff-just-links-page.txt`（14 KB） | https://www.eff.org/pages/just-links |
| eff-dec17-schools | ok | `c-eff-dec17-schools.txt`（20 KB） | https://www.eff.org/deeplinks/2026/12/google-dont-stop-schools-give-everyone-choice-over-ai-search |
| relic-hf-org | ok | `c-relic-hf-org.txt`（3 KB） | https://huggingface.co/GeneralReasoning |
| rattle-commits | ok | — | https://api.github.com/repos/anthropics/rattle/commits?per_page=1 |
| ars-dean-doccloud | blocked：HTTP/1.1 403 Forbidden | — | https://www.documentcloud.org/documents/29002654-stamped-kim-dean-complaint/ |
| relic-hf-chat | ok | `c-relic-hf-chat.txt`（21 KB） | https://huggingface.co/GeneralReasoning/Relic-Y2K-20B-Chat |
| arxiv-2612-28930-html | ok | `c-arxiv-2612-28930-html.txt`（52 KB） | https://arxiv.org/html/2612.28930v1 |
| rattle-sub-readme | ok | `c-rattle-sub-readme.txt`（7 KB） | https://raw.githubusercontent.com/anthropics/rattle/main/rattle/README.md |
| gr-news | ok | `c-gr-news.txt`（2 KB） | https://www.gr.inc/news |
| qwen4-hf-card | ok | `c-qwen4-hf-card.txt`（14 KB） | https://huggingface.co/harness-hub/Qwen4-35B-A3B-pi-adapted |
| dean-techjusticelaw | ok | `c-dean-techjusticelaw.txt`（9 KB） | https://techjusticelaw.org/press-releases/google-gemini-ai-chatbot-mental-health-sycophancy-irreparable-harm-urged-dean-teenager/ |
| schumer-reuters-kfgo | ok | `c-schumer-reuters-kfgo.txt`（6 KB） | https://kfgo.com/2026/12/18/schumer-says-putting-guardrails-on-ai-will-top-democrats-agenda-in-new-congress/ |
| rattle-syntax-readme | ok | `c-rattle-syntax-readme.txt`（3 KB） | https://raw.githubusercontent.com/anthropics/rattle/main/rattle/compiler/syntax/README.md |
| schumer-reuters-st | ok | `c-schumer-reuters-st.txt`（7 KB） | https://www.straitstimes.com/world/united-states/putting-guardrails-on-ai-will-top-democrats-agenda-in-new-congress-says-schumer |

热度：`docs/2612/1218/sources/c-heat.json`

## 命中

### 「Rattle」（别名：Apache、trusted、production、parser、verified、Grammar.antt）

- `c-ars-gemini-lawsuit.txt`（1 处）
  - 273：and sciences, Ars is the trusted source in a sea of information. After
- `c-litert-gemma4.txt`（1 处）
  - 188：[/announcing-adk-for-java-20-graph-based-workflows-for-production-jvm-agents/]
- `c-qwen4-hf-card.txt`（3 处）
  - 108：License: apache-2.0
  - 307：--enable-auto-tool-choice --tool-call-parser qwen3_xml --reasoning-parser qwen3 \
  - 339：…odel qwen4-pi --print "Find out why the tests in tests/test_parser.py fail and fix the bug."
- `c-rattle-bugs.txt`（18 处，列前 3）
  - 1：Three bugs in Anthropic's verified Rattle parser | modulovalue
  - 7：Three bugs in Anthropic's verified Rattle parser
  - 18：I found three bugs in the syntax of Rattle [https://github.com/anthropics/rattle], a new Rust-like lan…
- `c-rattle-repo.txt`（95 处，列前 3）
  - 1：GitHub - anthropics/rattle · GitHub
  - 9：…n [/login?return_to=https%3A%2F%2Fgithub.com%2Fanthropics%2Frattle]
  - 149：…n [/login?return_to=https%3A%2F%2Fgithub.com%2Fanthropics%2Frattle]
- `c-rattle-sub-readme.txt`（23 处，列前 3）
  - 1：# Rattle
  - 3：This folder contains the Rattle language: its compiler, program logic, standard library and…
  - 8：- **Verified unsafe code**: `unsafe` blocks are verified along with ever…
- `c-rattle-syntax-readme.txt`（4 处，列前 3）
  - 3：This crate parses Rattle source, and is proved to agree with the grammar in `specs/G…
  - 10：…nts and strings don't count. But a body is first skipped by Rattle's rules, so an AnTT comment there can't have an unmatched b…
  - 26：`specs/Internal/` describes the parser step by step, and `lemmas/Grammar/` ties that to the gramma…
- `c-rattle-threat-model.txt`（13 处，列前 3）
  - 3：Given a correct trusted base, Rattle is designed so that you can trust a program without reading…
  - 7：## What a verified build guarantees
  - 9：Assuming that the trusted base is correct, every run of a verified executable:
- `c-relic-hf-chat.txt`（8 处，列前 3）
  - 112：License: apache-2.0
  - 355：Apache 2.0
  - 708：--chat-template chat_template.jinja --tool-call-parser qwen3_coder --reasoning-parser qwen3
- `c-relic-y2k.txt`（1 处）
  - 325：…ic a real 1999 computer, running Red Hat Linux 6.1 with the Apache web server and the lynx browser, and asked it, through open…

### 「LiteRT」（别名：Gemma 4、NPU、1.5、13.2、NVIDIA、Apple、Intel）

- `c-arxiv-2612-28930-html.txt`（9 处，列前 3）
  - 259：transformer’s input. Nearly all pieces in running text are also single tokens …
  - 398：1.5
  - 453：1.559
- `c-eff-dec17-schools.txt`（7 处，列前 3）
  - 29：Artificial Intelligence [/issues/ai]
  - 138：Artificial Intelligence [/issues/ai]
  - 240：Artificial Intelligence [/issues/ai]
- `c-eff-just-links-page.txt`（4 处，列前 3）
  - 29：Artificial Intelligence [/issues/ai]
  - 138：Artificial Intelligence [/issues/ai]
  - 212：Add to Safari [https://apps.apple.com/app/effs-just-the-links/id6836893587]
- `c-eff-just-the-links.txt`（6 处，列前 3）
  - 29：Artificial Intelligence [/issues/ai]
  - 138：Artificial Intelligence [/issues/ai]
  - 218：…and malicious links [https://www.theverge.com/ai-artificial-intelligence/1032020/gemini-chatgpt-perplexity-shopping-test-risk…
- `c-litert-gemma4.txt`（47 处，列前 3）
  - 1：Run Gemma 4 faster on desktop with new LiteRT accelerators
  - 39：Run Gemma 4 faster on desktop with new LiteRT accelerators
  - 71：…oogle.dev/edge] cross-platform on-device inference runtime, LiteRT [https://ai.google.dev/edge/litert], already runs Gemma 4 […
- `c-qwen4-adapters.txt`（11 处，列前 3）
  - 230：…sampling cap of 2. Coding cost counts output tokens, 0.2 × input tokens and 50 × tool seconds. STEM tasks penalize correct …
  - 260：…t tag in the prompt and an effort-dependent per-token cost. NVIDIA also teaches hard budgets by truncating 3–12% of SFT exampl…
  - 274：Nibbling also counts input tokens to encourage the model to inspect its inputs more e…
- `c-qwen4-hf-card.txt`（2 处）
  - 130：…huggingface.co/harness-hub/Qwen4-35B-A3B-pi-adapted on the inputs in a mounted HF Bucket. Ask me which Bucket to use, then …
  - 393：4× NVIDIA B300 on one node: vLLM on 2, the trainer on 2
- `c-rattle-repo.txt`（4 处，列前 3）
  - 310：…ended to scale to large codebases and with increasing model intelligence, where smarter models can assist with mechanizing th…
  - 351：…xamples/zlib/README.md] that decompresses whole files about 1.5x as fast as libdeflate, the fastest unverified library in o…
  - 397：The scripts under tools and tests folders are for trusted input only.
- `c-rattle-sub-readme.txt`（1 处）
  - 34：…n //tests/programs/cat # prove a program that copies its input, and run it
- `c-rattle-syntax-readme.txt`（2 处）
  - 7：1. **The grammar is a function from its input to abstract syntax.** It never backtracks, so an input has…
  - 19：| `Input` | What the grammar reads: source text and tokens |
- `c-rattle-threat-model.txt`（1 处）
  - 11：- Has no undefined behavior, for any input and any thread schedule.
- `c-relic-hf-chat.txt`（9 处，列前 3）
  - 136：…/huggingface.co/GeneralReasoning/Relic-Y2K-20B-Chat on the inputs in a mounted HF Bucket. Ask me which Bucket to use, then …
  - 175：inputs = tokenizer.apply_chat_template(
  - 183：outputs = model.generate(**inputs, max_new_tokens=256)
- `c-relic-y2k.txt`（5 处，列前 3）
  - 68：…the GR API [https://platform.gr.inc] for $0.10 per million input tokens and $0.30 per million output tokens.
  - 265：…measures fell: generations using a post-1999 term went from 1.5% to 0.5%, and recall of facts about post-2000 events from 7…
  - 277：Over 425 steps, Relic made about 1.5 million attempts at these tasks. Performance rose steadily …
- `c-schumer-reuters-kfgo.txt`（1 处）
  - 180：Listen on Apple Devices [https://apps.apple.com/us/app/kfgo-the-mighty-790-…
- `c-schumer-reuters-st.txt`（5 处，列前 3）
  - 110：Navigating AI headwinds: What US data centre backlash and Nvidia fallout mean for South-east Asia
  - 111：…nt/navigating-ai-headwinds-what-us-data-centre-backlash-and-nvidia-fallout-mean-for-south-east-asia?ref=more-on-this-topic]
  - 119：AI/artificial intelligence

### 「Qwen4」（别名：harness、Pi、SWE-bench、21%、69.3%）

- `c-ars-gemini-lawsuit.txt`（5 处，列前 3）
  - 122：Pin to story
  - 143：VAMPIRIC
  - 147：Lawsuit: Chatbot called parents “emotional vampires,” told girl to “secure your freedom.”
- `c-arxiv-2612-28930-html.txt`（29 处，列前 3）
  - 100：plain model (0.247). Dropping the millisecond bar, hybrids around larger
  - 123：window: four tokens cannot carry topic, syntax at a distance, or the beginning
  - 200：search, by compressing and pruning the datastore and by skipping retrieval
- `c-arxiv-2612-28930.txt`（3 处）
  - 36：…t cannot be more accurate than the plain model (0.247). Dropping the millisecond bar, hybrids around larger encoders reach…
  - 109：Semantic Scholar [https://api.semanticscholar.org/arXiv:2612.28930]
  - 210：Topic
- `c-dean-techjusticelaw.txt`（4 处，列前 3）
  - 59：…hantic and manipulative outputs resulted in multiple manic episodes, two week-long stays in a psychiatric hospital, and an…
  - 65：…ing feelings and avoided disclaiming that it was not a therapist, despite providing Kimora with unlicensed medical and psy…
  - 79：…c75da09&c2id=4bed07999e33352b96f288999fb2aeec] (“TJL”) is a pioneering strategic litigation and advocacy organization brin…
- `c-eff-dec17-schools.txt`（6 处，列前 3）
  - 212：…te where they can be surveilled and advertised to. With a topic as sensitive as AI in schools [https://www.eff.org/deeplin…
  - 251：[/deeplinks/2026/12/brazil-passes-crucial-law-stepping-digital-competition]
  - 257：Brazil Passes Crucial Law Stepping Up Digital Competition [/deeplinks/2026/12/brazil-passes-…
- `c-eff-just-the-links.txt`（7 处，列前 3）
  - 218：…ogle-ai-overviews-risk-harm-misleading-health-information], pieces [https://www.wired.com/story/googles-ai-overviews-can-s…
  - 224：…lly about AI (if that’s what you are looking for), and stripping useful non-AI features (like inline image or maps preview…
  - 271：…eeplinks/2026/12/cryptography-research-ban-openai-and-anthropic-doesnt-make-us-safer]
- `c-gr-news.txt`（2 处）
  - 17：… what actually happened. Try it as ChatY2K, or through our API.
  - 25：Models by Google, OpenAI, Anthropic and xAI struggle when asked to predict scores over a full …
- `c-litert-gemma4.txt`（8 处，列前 3）
  - 73：…accelerator backends available through our portable LiteRT API, with no vendor-specific rewrites or manual engine builds r…
  - 87：…le across NVIDIA RTX GPUs without requiring manual model compilation or custom NVIDIA CUDA code. On the first load, Tensor…
  - 128：…text workloads to the Intel® NPU lowers power draw while keeping the GPU free for video calls, rendering, and other apps.
- `c-qwen4-adapters.txt`（72 处，列前 3）
  - 1：The finest Qwen4 harness adapters: a single LoRA adapter for efficient agent…
  - 74：[#the-finest-qwen4-harness-adapters-a-single-lora-adapter-for-efficient-agenti…
  - 76：The finest Qwen4 harness adapters: a single LoRA adapter for efficient agent…
- `c-qwen4-hf-card.txt`（84 处，列前 3）
  - 1：harness-hub/Qwen4-35B-A3B-pi-adapted · Hugging Face
  - 72：[/harness-hub]
  - 73：harness-hub [/harness-hub]
- `c-rattle-bugs.txt`（7 处，列前 3）
  - 1：Three bugs in Anthropic's verified Rattle parser | modulovalue
  - 7：Three bugs in Anthropic's verified Rattle parser
  - 18：…hree bugs in the syntax of Rattle [https://github.com/anthropics/rattle], a new Rust-like language from Anthropic whose pa…
- `c-rattle-repo.txt`（85 处，列前 3）
  - 1：GitHub - anthropics/rattle · GitHub
  - 9：Sign in [/login?return_to=https%3A%2F%2Fgithub.com%2Fanthropics%2Frattle]
  - 17：CopilotAI coding agent for tasks, projects, and automated work […
- `c-rattle-sub-readme.txt`（17 处，列前 3）
  - 3：This folder contains the Rattle language: its compiler, program logic, standard library and examples. If you ar…
  - 7：… `requires` and `ensures` contracts written in AnTT. The compiler turns each function into proof obligations, discharges t…
  - 10：- **A verified backend**: Proofs are about MIR, the compiler's intermediate representation, and [the backend's theore…
- `c-rattle-syntax-readme.txt`（2 处）
  - 12：…okens.** A macro's rules and arguments are skipped, and `compiler/syntax/expand` reads them as tokens. It hands back a `To…
  - 28：…are only tested. So are the helpers for an expander (`parse_piece` and `src/view/macros.rt`), escapes, `src/glance.rt` and…
- `c-rattle-threat-model.txt`（4 处，列前 3）
  - 23：…statements of our theorems, including [the backend's](../compiler/backend/refinement/README.md). We also trust the standar…
  - 49：…his has not been proven. Our logic, standard library and compiler don't opt into any.
  - 63：…nt end's correctness is best effort, and it [silently miscompiles some programs](THREAT_MODEL_DETAILS.md#known-bugs-in-the…
- `c-relic-hf-chat.txt`（24 处，列前 3）
  - 84：[/models?pipeline_tag=text-generation]
  - 157：# Use a pipeline as a high-level helper
  - 158：from transformers import pipeline
- `c-relic-y2k.txt`（23 处，列前 3）
  - 16：Try ChatY2K [https://chaty2k.com]Use the API [https://platform.gr.inc/]
  - 28：06Get started with Relic [#api]
  - 62：Get started with Relic [#api]
- `c-schumer-reuters-kfgo.txt`（5 处，列前 3）
  - 76：…utting strong guardrails on AI in the first six months, stopping data centers and reducing ⁠electricity costs,” he said.
  - 80：The shift comes amid growing public opposition to the rapid expansion of data centers ⁠across the United States.
  - 84：…ed ‌a voluntary agreement with leading AI ​developers Anthropic, ⁠Google and OpenAI, among other companies, to use outside…
- `c-schumer-reuters-st.txt`（9 处，列前 3）
  - 25：opinion
  - 26：[/opinion?ref=menu]
  - 68：…huck Schumer speaking during a press conference at the US Capitol in Washington, DC, on Dec 18.

### 「Relic」（别名：1999、Higgs、24%、45%、MMLU、GSM8K、20B）

- `c-gr-news.txt`（7 处，列前 3）
  - 5：Relic [/releases/relic]ChatY2K [/releases/relic#chaty2k]BackSearc…
  - 10：Contact sales [mailto:hello@gr.inc?subject=RELIC%20sales]Try Relic↗ [https://platform.gr.inc/]
  - 15：Introducing Relic
- `c-qwen4-hf-card.txt`（1 处）
  - 424：…-adapted%5D(%2Fharness-hub%2FQwen4-35B-A3B-pi-adapted)%20to%20be%20supported%20by%20Inference%20Providers.%0A%0A(optional)%…
- `c-relic-hf-chat.txt`（91 处，列前 3）
  - 1：GeneralReasoning/Relic-Y2K-20B-Chat · Hugging Face
  - 76：Relic-Y2K-20B-Chat [/GeneralReasoning/Relic-Y2K-20B-Chat]
  - 93：relic
- `c-relic-hf-org.txt`（5 处，列前 3）
  - 100：GeneralReasoning/Relic-Y2K-20B-Chat [/GeneralReasoning/Relic-Y2K-20B-Chat]
  - 105：GeneralReasoning/Relic-Y2K-20B-Chat [/GeneralReasoning/Relic-Y2K-20B-Chat]
  - 130：GeneralReasoning/Relic-Y2K-20B-Chat
- `c-relic-y2k.txt`（107 处，列前 3）
  - 1：Introducing Relic: point-in-time models for navigating the future | General R…
  - 5：Relic [/releases/relic]ChatY2K [/releases/relic#chaty2k]BackSearc…
  - 10：Contact sales [mailto:hello@gr.inc?subject=RELIC%20sales]Try Relic↗ [https://platform.gr.inc/]

### 「Just the Links」（别名：EFF、AI Overviews、tbs=1、noAI=1、collect）

- `c-arxiv-2612-28930-html.txt`（8 处，列前 3）
  - 687：…ted our systems on GLUE (Wang et al., 2019 [#bib.bib25]), a collection of
  - 820：tokenizer would likely be more efficient: the encoder would read text split as in
  - 911：Matthijs Douze, Alexandr Guzhva, Chengqi Deng, Jeff Johnson, Gergely Szilvasy,
- `c-dean-techjusticelaw.txt`（1 处）
  - 59：…ogle LLC, DeepMind Technologies Limited, and Alphabet Inc. (collectively, “Google”). The complaint, filed on behalf of Kim Dean…
- `c-eff-dec17-schools.txt`（81 处，列前 3）
  - 37：Events [https://www.eff.org/events/list?type=event&type=event]
  - 43：Podcasts [https://www.eff.org/pages/keep-digital-rights-eff-podcasts]
  - 45：Annual Reports [https://www.eff.org/about/annual-reports-and-financials]
- `c-eff-just-links-page.txt`（101 处，列前 3）
  - 1：Just the Links – EFF's AI Overview Blocker | Electronic Frontier Foundatio…
  - 37：Events [https://www.eff.org/events/list?type=event&type=event]
  - 43：Podcasts [https://www.eff.org/pages/keep-digital-rights-eff-podcasts]
- `c-eff-just-the-links.txt`（95 处，列前 3）
  - 1：Just the Links: Giving You Control Over AI Overviews | Electronic Frontier…
  - 37：Events [https://www.eff.org/events/list?type=event&type=event]
  - 43：Podcasts [https://www.eff.org/pages/keep-digital-rights-eff-podcasts]
- `c-gr-news.txt`（1 处）
  - 21：…d as one. We train Avalon using reinforcement learning from collective rewards (RLCR).
- `c-litert-gemma4.txt`（2 处）
  - 126：Running power-efficient workloads on Intel® NPUs with OpenVINO™
  - 136：…edup and SoC energy are independent metrics (not a combined efficiency score), and the GPU baseline reflects current LiteRT…
- `c-qwen4-adapters.txt`（51 处，列前 3）
  - 1：…he finest Qwen4 harness adapters: a single LoRA adapter for efficient agentic coding at every reasoning level
  - 32：Collections [/collections]
  - 74：…the-finest-qwen4-harness-adapters-a-single-lora-adapter-for-efficient-agentic-coding-at-every-reasoning-level]
- `c-qwen4-hf-card.txt`（23 处，列前 3）
  - 32：Collections [/collections]
  - 105：reasoning-effort
  - 106：[/models?other=reasoning-effort]
- `c-rattle-repo.txt`（1 处）
  - 402：Effects: Contracts can say which system calls a function makes …
- `c-rattle-sub-readme.txt`（1 处）
  - 9：…ts and get memory safety proofs, often without manual proof effort.
- `c-rattle-threat-model.txt`（1 处）
  - 63：The front end's correctness is best effort, and it [silently miscompiles some programs](THREAT_MODE…
- `c-relic-hf-chat.txt`（1 处）
  - 32：Collections [/collections]
- `c-relic-hf-org.txt`（1 处）
  - 32：Collections [/collections]
- `c-relic-y2k.txt`（3 处）
  - 189：…a constraints and support more point-in-time language model efforts with more radical cutoffs.
  - 205：…ality and repetition filters and deduplication across every collection to ensure quality.
  - 219：… found this in practice - sometimes a modern model would "recollect" a question from a past examination paper in its reasoning,…
- `c-schumer-reuters-kfgo.txt`（1 处）
  - 74：… They’re worried definitely, correctly so, about AI and its effects on them and on the world. We intend ‌to ​act early in t…
- `c-schumer-reuters-st.txt`（1 处）
  - 91：… They’re worried definitely, correctly so, about AI and its effects on them and on the world. We intend to act early in the…

### 「2612.28930」（别名：0.76、0.333、CPU、BLiMP、FineWeb）

- `c-arxiv-2612-28930-html.txt`（41 处，列前 3）
  - 1：…Hybrid Memory-Based and Neural Next-Token Prediction on One CPU Core
  - 27：[/abs/2612.28930v1]
  - 30：[/pdf/2612.28930v1]
- `c-arxiv-2612-28930.txt`（25 处，列前 3）
  - 1：[2612.28930] Accuracy within a Millisecond: Hybrid Memory-Based and Neu…
  - 23：arXiv:2612.28930 (cs)
  - 27：…Hybrid Memory-Based and Neural Next-Token Prediction on One CPU Core
- `c-litert-gemma4.txt`（3 处）
  - 71：…e backends: XNNPACK [https://github.com/google/XNNPACK] for CPU and ML Drift [https://github.com/google-ai-edge/ml-drift] f…
  - 116：…ine. Energy reflects System-on-Chip (SoC) power above idle (CPU + GPU + Neural Engine) via powermetrics on a 16,000-token (…
  - 130：…tically with no vendor-specific runtime code, while keeping CPU fallback available for compatibility. To keep both short in…
- `c-qwen4-hf-card.txt`（1 处）
  - 352：…ned("Qwen/Qwen4-35B-A3B", dtype=torch.bfloat16, device_map="cpu")

### 「Schumer」（别名：guardrails、Reuters、Congress、six months）

- `c-eff-dec17-schools.txt`（1 处）
  - 259：…s law to rein in Big Tech (PL 4675/2025 [mailto:https://www.congressonacional.leg.br/materias/materias-bicamerais/-/ver/pl-4675-…
- `c-relic-hf-chat.txt`（1 处）
  - 633：Events in the six months after 1 January 2000
- `c-schumer-reuters-kfgo.txt`（9 处，列前 3）
  - 1：Schumer says putting guardrails on AI will top Democrats’ agenda in…
  - 64：Schumer says putting guardrails on AI will top Democrats’ agenda in…
  - 68：Thomson Reuters [mailto:]
- `c-schumer-reuters-st.txt`（10 处，列前 3）
  - 1：AI guardrails top Democrats’ agenda in new Congress | The Straits Times
  - 64：…ails on AI will top Democrats’ agenda in new Congress, says Schumer
  - 68：US Senate Minority Leader Chuck Schumer speaking during a press conference at the US Capitol in Was…

### 「Gemini」（别名：Dean、Google、run away、Castañeda）

- `c-ars-gemini-lawsuit.txt`（19 处，列前 3）
  - 1：Mom sues Google, says Gemini urged teen daughter to run away - Ars Technica
  - 145：Mom sues Google, says Gemini urged teen daughter to run away
  - 158：…://arstechnica.com/tech-policy/2026/12/mom-sues-google-says-gemini-urged-teen-daughter-to-run-away/#comments]
- `c-arxiv-2612-28930-html.txt`（2 处）
  - 284：hidden state is the query, and the 64 nearest keys by Euclidean distance are
  - 680：nearest neighbours by Euclidean distance follow the most recent tokens, not
- `c-arxiv-2612-28930.txt`（1 处）
  - 107：Google Scholar [https://scholar.google.com/scholar_lookup?arxiv_id…
- `c-dean-techjusticelaw.txt`（14 处，列前 3）
  - 1：Google’s Gemini Caused Irreparable Harm, Urged a Neurodivergent Teenager to…
  - 3：Google’s Gemini Caused Irreparable Harm, Urged a Neurodivergent Teenager to…
  - 51：Google’s Gemini Caused Irreparable Harm, Urged a Neurodivergent Teenager to…
- `c-eff-dec17-schools.txt`（26 处，列前 3）
  - 1：Google, Don’t Stop with Schools. Give Everyone a Choice Over AI in…
  - 198：Google, Don’t Stop with Schools. Give Everyone a Choice Over AI in…
  - 206：Google, Don’t Stop with Schools. Give Everyone a Choice Over AI in…
- `c-eff-just-links-page.txt`（10 处，列前 3）
  - 204：…a free browser extension that blocks AI search summaries on Google and Bing. Made by member-supported digital rights nonprofit…
  - 210：Add to Chrome, Vivaldi, or Brave [https://chromewebstore.google.com/detail/just-the-links-%E2%80%94-effs-ai/hmhijdhfihchhhk…
  - 234：Why does Just the Links need access to Google and Bing? [#h23smx6irzb5ngb24kpq2mws1ggvvdy]
- `c-eff-just-the-links.txt`（10 处，列前 3）
  - 210：… control of your search results by blocking AI Overviews on Google and Bing.
  - 218：…https://www.theverge.com/ai-artificial-intelligence/1032020/gemini-chatgpt-perplexity-shopping-test-risky-fake-websites-citati…
  - 222：…while respecting your privacy. The extension simply changes Google's or Bing’s URL as you search in a way that prevents AI ove…
- `c-gr-news.txt`（1 处）
  - 25：Models by Google, OpenAI, Anthropic and xAI struggle when asked to predict s…
- `c-litert-gemma4.txt`（54 处，列前 3）
  - 3：- Google Developers Blog
  - 5：[https://developers.google.com/]
  - 8：[//developers.google.com/community]
- `c-qwen4-hf-card.txt`（1 处）
  - 159：Google Colab [/harness-hub/Qwen4-35B-A3B-pi-adapted/colab]
- `c-relic-hf-chat.txt`（1 处）
  - 188：Google Colab [/GeneralReasoning/Relic-Y2K-20B-Chat/colab]
- `c-schumer-reuters-kfgo.txt`（2 处）
  - 84：…voluntary agreement with leading AI ​developers Anthropic, ⁠Google and OpenAI, among other companies, to use outside auditors …
  - 178：Listen on Android Devices [https://play.google.com/store/apps/details?id=com.midwestcomms.kfgo]
- `c-schumer-reuters-st.txt`（2 处）
  - 101：…a voluntary agreement with leading AI developers Anthropic, Google and OpenAI, among other companies, to use outside auditors …
  - 160：[https://play.google.com/store/apps/details?id=com.buuuk.st&amp;hl=en]
