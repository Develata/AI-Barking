# c 组取证索引（barking digest，2026-12-23T01:09:35+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| kimi-code-models | ok | `c-kimi-code-models.txt`（14 KB） | https://www.kimi.com/code/docs/en/kimi-code/models.html |
| anthropic-speed-limit | ok | `c-anthropic-speed-limit.txt`（18 KB） | https://www.anthropic.com/news/piloting-a-speed-limit |
| jfrog-leaderboardcoup | ok | `c-jfrog-leaderboardcoup.txt`（49 KB） | https://research.jfrog.com/post/leaderboardcoup-skills-sh-campaign-windows-infostealer/ |
| openrouter-tee | ok | `c-openrouter-tee.txt`（16 KB） | https://openrouter.ai/blog/announcements/securing-the-inference-supply-chain |
| anthropic-opus-5-6 | ok | `c-anthropic-opus-5-6.txt`（47 KB） | https://www.anthropic.com/claude-opus-5-6-and-sonnet-5-6 |
| kimi-k3-2-flash-blog | ok | `c-kimi-k3-2-flash-blog.txt`（13 KB） | https://www.kimi.ai/blog/kimi-k3-2-flash |
| anthropic-aligning-claude | ok | `c-anthropic-aligning-claude.txt`（5 KB） | https://www.anthropic.com/research/aligning-claude |
| anthropic-ai-research | ok | `c-anthropic-ai-research.txt`（53 KB） | https://www.anthropic.com/research/ai-changing-ai-research |
| pi-roam | ok | `c-pi-roam.txt`（4 KB） | https://pi.dev/roam |
| aa-opus-5-6 | ok | `c-aa-opus-5-6.txt`（24 KB） | https://artificialanalysis.ai/models/claude-opus-5-6 |
| openai-gpt-6-2-cyber | ok | `c-openai-gpt-6-2-cyber.txt`（22 KB） | https://openai.com/index/introducing-gpt-6-2-cyber/ |
| pi-github-roam-license | failed：HTTP/1.1 404 Not Found | — | https://raw.githubusercontent.com/earendil-works/pi/main/apps/roam/LICENSE |
| pi-github-license | ok | `c-pi-github-license.txt`（2 KB） | https://raw.githubusercontent.com/earendil-works/pi/main/LICENSE |
| openrouter-tee-dedicated | ok | `c-openrouter-tee-dedicated.txt`（10 KB） | https://openrouter.ai/blog/announcements/tee-encrypted-inference/ |
| pi-github-repo-api | ok | — | https://api.github.com/repos/earendil-works/pi |
| pi-github-roam-api | ok | — | https://api.github.com/repos/earendil-works/pi/contents/apps/roam |
| earendil-pi-roam-post | ok | `c-earendil-pi-roam-post.txt`（6 KB） | https://earendil.com/posts/pi-roam/ |
| schneier-meta-muse | ok | `c-schneier-meta-muse.txt`（31 KB） | https://www.schneier.com/blog/archives/2026/12/meta-spies-on-muse-conversations.html |
| muse-interests-official | ok | `c-muse-interests-official.txt`（3 KB） | https://muse.ai/blog/muse-interests-connector |
| engadget-meta-interests | ok | `c-engadget-meta-interests.txt`（9 KB） | https://www.engadget.com/2351296/meta-interests-personalize-ads-facebook-and-instagram/ |
| techcrunch-pi-roam | ok | `c-techcrunch-pi-roam.txt`（18 KB） | https://techcrunch.com/2026/12/21/earendil-releases-pi-roam-an-open-source-agentic-operating-system/ |
| vercel-skills-bulletin | ok | `c-vercel-skills-bulletin.txt`（8 KB） | https://vercel.com/kb/bulletin/security-bulletin-malicious-agent-skills-listed-on-skills-sh |
| aws-opus-5-6 | ok | `c-aws-opus-5-6.txt`（23 KB） | https://aws.amazon.com/blogs/machine-learning/introducing-claude-opus-5-6-and-claude-sonnet-5-6-on-aws/ |
| usv-earendil | ok | `c-usv-earendil.txt`（4 KB） | https://www.usv.com/writing/earendil |
| aa-opus-5-5 | ok | `c-aa-opus-5-5.txt`（25 KB） | https://artificialanalysis.ai/models/claude-opus-5-5 |
| aa-sonnet-5-6 | ok | `c-aa-sonnet-5-6.txt`（24 KB） | https://artificialanalysis.ai/models/claude-sonnet-5-6 |
| aa-sonnet-5-5 | ok | `c-aa-sonnet-5-5.txt`（25 KB） | https://artificialanalysis.ai/models/claude-sonnet-5-5 |
| aa-fable-5-2 | ok | `c-aa-fable-5-2.txt`（25 KB） | https://artificialanalysis.ai/models/claude-fable-5-2 |
| aa-briefcase-eval | ok | `c-aa-briefcase-eval.txt`（45 KB） | https://artificialanalysis.ai/evaluations/aa-briefcase |
| kimi-api-pricing-page | blocked：正文过短（50 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://www.kimi.ai/membership/pricing?tab=api |
| kimi-platform-pricing | ok | `c-kimi-platform-pricing.txt`（155 KB） | https://platform.kimi.ai/docs/pricing/chat |
| anthropic-thinking-docs | ok | `c-anthropic-thinking-docs.txt`（58 KB） | https://platform.claude.com/docs/en/build-with-claude/thinking |
| kimi-platform-models | ok | `c-kimi-platform-models.txt`（151 KB） | https://platform.kimi.ai/docs/models |
| anthropic-align-interventions | ok | `c-anthropic-align-interventions.txt`（39 KB） | https://alignment.anthropic.com/training/interventions/ |
| anthropic-align-evaluations | ok | `c-anthropic-align-evaluations.txt`（35 KB） | https://alignment.anthropic.com/training/evaluations/ |
| kimi-context-caching | ok | `c-kimi-context-caching.txt`（190 KB） | https://platform.kimi.ai/docs/guide/context-caching |
| kimi-k3-2-flash-quickstart | ok | `c-kimi-k3-2-flash-quickstart.txt`（267 KB） | https://platform.kimi.ai/docs/guide/kimi-k3-2-flash-quickstart |
| anthropic-removing-inoculation | ok | `c-anthropic-removing-inoculation.txt`（25 KB） | https://alignment.anthropic.com/training/removing-inoculation-prompting/ |
| claude-thinking-adaptive | ok | `c-claude-thinking-adaptive.txt`（44 KB） | https://platform.claude.com/docs/en/build-with-claude/thinking/adaptive |
| kimi-pricing-md | ok | — | https://platform.kimi.ai/docs/pricing/chat.md |
| pi-roam-package-json | ok | `c-pi-roam-package-json.txt`（8 KB） | https://raw.githubusercontent.com/earendil-works/pi/main/apps/roam/package.json |
| aisi-zero-energy | ok | `c-aisi-zero-energy.txt`（12 KB） | https://www.aisi.gov.uk/blog/gpt-6-astra-and-gpt-6-2-astra-solve-zero-energy-our-hardest-cyber-range-to-date |
| earendil-pi-durable-post | ok | `c-earendil-pi-durable-post.txt`（30 KB） | https://earendil.com/posts/pi-durable/ |
| openai-daybreak | ok | `c-openai-daybreak.txt`（12 KB） | https://openai.com/daybreak/ |
| openai-daybreak-access | ok | `c-openai-daybreak-access.txt`（11 KB） | https://openai.com/daybreak/access/ |
| gpt-6-2-cyber-system-card | ok | `c-gpt-6-2-cyber-system-card.txt`（37 KB） | https://deploymentsafety.openai.com/gpt-6-2-cyber |
| earendil-posts-index | ok | `c-earendil-posts-index.txt`（2 KB） | https://earendil.com/posts/ |
| earendil-seed-announcement | ok | `c-earendil-seed-announcement.txt`（4 KB） | https://earendil.com/posts/announcing-roam-and-seed/ |
| aisi-zero-energy-report | ok | `c-aisi-zero-energy-report.txt`（39 KB） | https://cdn.prod.website-files.com/663bd486c5e4c81588db7a1d/6b0f0232e65ca0fe164a66ee_Zero_Energy_Cyber_Report.pdf |
| openai-daybreak-help | ok | `c-openai-daybreak-help.txt`（21 KB） | https://help.openai.com/en/articles/20001258-openai-daybreak-trusted-access-for-cyber-overview |
| npm-pi-durable-week | ok | — | https://api.npmjs.org/downloads/point/last-week/@earendil-works/pi-durable |
| npm-pi-agent-week | ok | — | https://api.npmjs.org/downloads/point/last-week/@earendil-works/pi-coding-agent |
| openai-daybreak-req-help | ok | `c-openai-daybreak-req-help.txt`（11 KB） | https://help.openai.com/en/articles/20001734-openai-daybreak-trusted-access-requirements |
| openai-api-pricing | ok | `c-openai-api-pricing.txt`（24 KB） | https://openai.com/api/pricing/ |
| kimi-pricing-search-cache | ok | — | https://platform.kimi.ai/docs/.well-known/search?q=kimi-k3.2-flash%20cache%20write%20price%205m%201h |
| openai-dev-api-pricing | ok | `c-openai-dev-api-pricing.txt`（49 KB） | https://developers.openai.com/api/docs/pricing |
| exploitbench-plus | ok | `c-exploitbench-plus.txt`（30 KB） | https://exploitbench.ai/plus/ |
| exploitbench-plus-results | ok | `c-exploitbench-plus-results.txt`（107 KB） | https://exploitbench.ai/plus/results/ |

抓取日志以外的文本：`c-aa-verified-extract.txt`

热度：`docs/2612/1221/sources/c-heat.json`

## 命中

### 「Opus 5.6」（别名：Sonnet 5.6）

- `c-aa-briefcase-eval.txt`（10 处，列前 3）
  - 326：Claude Opus 5.6 (Max, Default Fallback)1757-11 / +12Dec 2026
  - 350：Claude Sonnet 5.6 (Max, Default Fallback)1731-11 / +12Dec 2026
  - 366：Claude Opus 5.6 (Xhigh, Default Fallback)1700-11 / +11Dec 2026
- `c-aa-fable-5-2.txt`（3 处）
  - 363：…ash 1214 (max)Gemini 4 Carbon (high)GPT-6.2 Sol (max)Claude Opus 5.6 (max)GPT-6.1 Terra (max)K2 Horizon 375B A23BSolar Mini 4.5A…
  - 592：Claude Opus 5.6
  - 602：Claude Sonnet 5.6
- `c-aa-opus-5-5.txt`（4 处，列前 3）
  - 26：Anthropic has launched a newer release, Claude Opus 5.6 [/models/claude-opus-5-6]. We suggest considering it instea…
  - 373：…ash 1214 (max)Gemini 4 Carbon (high)GPT-6.2 Sol (max)Claude Opus 5.6 (max)GPT-6.1 Terra (max)K2 Horizon 375B A23BSolar Mini 4.5A…
  - 602：Claude Opus 5.6
- `c-aa-opus-5-6.txt`（55 处，列前 3）
  - 1：Claude Opus 5.6 Models - Intelligence, Performance & Price Comparison | Art…
  - 32：Claude Opus 5.6: Intelligence, Performance & Price Analysis
  - 85：Claude Opus 5.6 (Max, Default Fallback) is amongst the leading models in in…
- `c-aa-sonnet-5-5.txt`（4 处，列前 3）
  - 26：Anthropic has launched a newer release, Claude Sonnet 5.6 [/models/claude-sonnet-5-6]. We suggest considering it inst…
  - 365：…ash 1214 (max)Gemini 4 Carbon (high)GPT-6.2 Sol (max)Claude Opus 5.6 (max)GPT-6.1 Terra (max)K2 Horizon 375B A23BSolar Mini 4.5A…
  - 594：Claude Opus 5.6
- `c-aa-sonnet-5-6.txt`（55 处，列前 3）
  - 1：Claude Sonnet 5.6 Models - Intelligence, Performance & Price Comparison | Art…
  - 32：Claude Sonnet 5.6: Intelligence, Performance & Price Analysis
  - 85：Claude Sonnet 5.6 (Max, Default Fallback) is amongst the leading models in in…
- `c-aa-verified-extract.txt`（2 处）
  - 7：slug=claude-opus-5-6 name='Claude Opus 5.6 (Max, Default Fallback)' releaseDate=2026-12-21 score(Elo)=…
  - 9：slug=claude-sonnet-5-6 name='Claude Sonnet 5.6 (Max, Default Fallback)' releaseDate=2026-12-21 score(Elo)=…
- `c-anthropic-opus-5-6.txt`（101 处，列前 3）
  - 1：Introducing Claude Opus 5.6 and Claude Sonnet 5.6 \ Anthropic
  - 15：Claude Opus 5.6 and Claude Sonnet 5.6
  - 42：We’re launching Opus 5.6 and Sonnet 5.6: two much more intelligent models for coding…
- `c-anthropic-thinking-docs.txt`（3 处）
  - 25：…zon agentic work [/docs/en/models/fable-5-2/overview]Claude Opus 5.6 For long-running agentic coding and knowledge work [/docs/e…
  - 150：…ion guide [/docs/en/models/fable-5-2/migration-guide]Claude Opus 5.6 [/docs/en/models/opus-5-6/overview]What's new in Claude Opu…
  - 684：…/thinking/examples/streaming-thinking-summaries]. On Claude Opus 5.6 and Claude Sonnet 5.6, it arrives after the reasoning ends …
- `c-aws-opus-5-6.txt`（21 处，列前 3）
  - 1：Introducing Claude Opus 5.6 and Claude Sonnet 5.6 on AWS | Artificial Intelligence
  - 416：Introducing Claude Opus 5.6 and Claude Sonnet 5.6 on AWS
  - 428：Today, we’re announcing Claude Opus 5.6 and Claude Sonnet 5.6 on Amazon Bedrock [/bedrock/] and Cla…
- `c-claude-thinking-adaptive.txt`（17 处，列前 3）
  - 25：…zon agentic work [/docs/en/models/fable-5-2/overview]Claude Opus 5.6 For long-running agentic coding and knowledge work [/docs/e…
  - 150：…ion guide [/docs/en/models/fable-5-2/migration-guide]Claude Opus 5.6 [/docs/en/models/opus-5-6/overview]What's new in Claude Opu…
  - 463：…n you ask for only a number at low or medium effort, Claude Opus 5.6 occasionally skips steps and miscalculates. To prevent that…

### 「AA-Briefcase」（别名：Briefcase）

- `c-aa-briefcase-eval.txt`（59 处，列前 3）
  - 1：AA-Briefcase v1.1: Agentic Knowledge Work Benchmark | Artificial Analysi…
  - 26：AA-Briefcase v1.1: Agentic Knowledge Work Benchmark
  - 34：AA-Briefcase Launch Article
- `c-aa-fable-5-2.txt`（14 处，列前 3）
  - 164：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 172：Artificial Analysis Intelligence Index v5.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 178：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
- `c-aa-opus-5-5.txt`（14 处，列前 3）
  - 162：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 170：Artificial Analysis Intelligence Index v5.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 176：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
- `c-aa-opus-5-6.txt`（14 处，列前 3）
  - 164：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 172：Artificial Analysis Intelligence Index v5.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 178：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
- `c-aa-sonnet-5-5.txt`（14 处，列前 3）
  - 162：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 170：Artificial Analysis Intelligence Index v5.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 176：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
- `c-aa-sonnet-5-6.txt`（14 处，列前 3）
  - 158：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 166：Artificial Analysis Intelligence Index v5.1 includes: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
  - 172：…nalysis Intelligence Index v5.1 incorporates 9 evaluations: AA-Briefcase v1.1, AutomationBench-AA v1.5, Terminal-Bench 4.1, Frontier…
- `c-aa-verified-extract.txt`（11 处，列前 3）
  - 2：Why this file exists: AA model/evaluation chart numbers (Briefcase Elo, cost per task, output tokens) are rendered client-side…
  - 3：Rounding note: AA displays Intelligence Index and Briefcase Elo as integers, cost per task in USD to 2 decimals, token …
  - 5：=== Section 1: AA-Briefcase evaluation page initialModels (source c-aa-briefcase-eval.h…

### 「K3.2」

- `c-aa-briefcase-eval.txt`（1 处）
  - 342：Kimi K3.2 Flash1747-13 / +14Dec 2026
- `c-kimi-code-models.txt`（11 处，列前 3）
  - 226：Kimi Code currently offers seven model IDs across K3.2 Flash, K3.1 Pro (including K3.1 Pro Highspeed), K3 (includi…
  - 228：🚀 New model: K3.2 Flash
  - 230：K3.2 Flash is now available in Kimi Code. With 1M context window…
- `c-kimi-context-caching.txt`（2 处）
  - 54：Kimi K3.2 Flash
  - 441：…to the relevant guides.","href":"/features"},{"title":"Kimi K3.2 Flash","sidebarTitle":"Kimi K3.2 Flash","description":"Get …
- `c-kimi-k3-2-flash-blog.txt`（26 处，列前 3）
  - 1：Kimi K3.2 Flash Tech Blog: Cost-Efficient and Fast AI
  - 47：Kimi K3.2 Flash [/blog/kimi-k3-2-flash]Kimi K3.1 Pro [/blog/kimi-k3-1…
  - 83：Meet Kimi K3.2 Flash, Our First Flash Model for Everyday Work
- `c-kimi-k3-2-flash-quickstart.txt`（41 处，列前 3）
  - 1：Kimi K3.2 Flash - Kimi API Platform
  - 42：Kimi K3.2 Flash
  - 54：Kimi K3.2 Flash
- `c-kimi-platform-models.txt`（2 处）
  - 54：Kimi K3.2 Flash
  - 290：…to the relevant guides.","href":"/features"},{"title":"Kimi K3.2 Flash","sidebarTitle":"Kimi K3.2 Flash","description":"Get …
- `c-kimi-platform-pricing.txt`（4 处，列前 3）
  - 72：Kimi K3.2 Flash
  - 102：…eries models support a 1,048,576-token context window. kimi-k3.2-flash isn’t available on the Kimi API Platform yet. Please …
  - 140：Kimi K3.2 Flash [/docs/guide/kimi-k3-2-flash-quickstart]

### 「:tee」

- `c-openrouter-tee-dedicated.txt`（23 处，列前 3）
  - 1：Encrypted Inference on OpenRouter with :tee
  - 17：Encrypted inference on OpenRouter: add :tee and your provider can't read your prompts
  - 33：Encrypted inference on OpenRouter: add :tee and your provider can't read your prompts
- `c-openrouter-tee.txt`（5 处，列前 3）
  - 48：…://openrouter.ai/settings/privacy] for your account, or add :tee to a model slug for a TEE endpoint.
  - 106：…r.ai/provider/confidential-ai] coming soon. To use one, add :tee to a model slug, or set provider.tee to true:
  - 112："model": "deepseek/deepseek-v4.1-flash-1017:tee",

### 「Model 8」（别名：等待期）

- `c-anthropic-speed-limit.txt`（11 处，列前 3）
  - 79：…ember 3, we finished training a new model, which we’ll call Model 8. We had committed to a waiting period for any model that “a…
  - 81：…s the right call. Later testing provided more evidence that Model 8 advances the frontier in some areas of AI research. However…
  - 87：After a safety and alignment review, Model 8 became broadly available to staff for safety work. For capa…

### 「LeaderboardCoup」（别名：skills.sh）

- `c-jfrog-leaderboardcoup.txt`（17 处，列前 3）
  - 1：LeaderboardCoup - Massive skills.sh campaign uses 8,000+ “top rated” malici…
  - 27：LeaderboardCoup - Massive skills.sh campaign uses 8,000+ “top rated” malici…
  - 31：…mpaign that targets the place where people find skills: the skills.sh directory. The operator published the skills from free surg…
- `c-vercel-skills-bulletin.txt`（9 处，列前 3）
  - 1：Security bulletin: Malicious agent skills listed on skills.sh | Vercel Knowledge Base
  - 159：Security bulletin: Malicious agent skills listed on skills.sh
  - 161：…eck whether you installed a malicious agent skill listed on skills.sh and what to do if you find a match.

### 「Pi Roam」

- `c-earendil-pi-roam-post.txt`（5 处，列前 3）
  - 30：Today we're releasing Pi Roam as a public alpha. It's built on the same foundations as th…
  - 32：Think of Pi Roam as a small operating system for agents. You run it on a mac…
  - 50：Pi Roam: our new agent platform, built on Durable and Chord.
- `c-earendil-posts-index.txt`（1 处）
  - 34：Announcing Pi Roam & Our Seed Round
- `c-earendil-seed-announcement.txt`（5 处，列前 3）
  - 1：Announcing Pi Roam & Our Seed Round | Earendil
  - 20：Announcing Pi Roam & Our Seed Round
  - 28：Subject:Announcing Pi Roam & Our Seed Round
- `c-pi-roam-package-json.txt`（1 处）
  - 4："description": "Pi Roam: one Pi per person (the server, its command `pi-roam`, and …
- `c-pi-roam.txt`（15 处，列前 3）
  - 1：Pi Roam: craft anything, with anyone, anywhere
  - 3：We've shipped Pi Roam. Create anything, with anyone, anywhere.Read more [https://…
  - 33：Pi Roam is a shared space to craft software around the way you work…
- `c-techcrunch-pi-roam.txt`（6 处，列前 3）
  - 1：Earendil releases Pi Roam, an open source agentic operating system | TechCrunch
  - 144：Earendil releases Pi Roam, an open source agentic operating system
  - 162：…nd Pi, a popular open source AI model harness, is releasing Pi Roam [https://pi.dev/roam], a novel platform that allows multipl…
- `c-usv-earendil.txt`（1 处）
  - 26：…ble [https://earendil.com/posts/pi-durable/] in October and Pi Roam [https://earendil.com/posts/pi-roam/] this month. They also…

### 「GPT-6.2 Cyber」

- `c-exploitbench-plus-results.txt`（6 处，列前 3）
  - 30：GPT-6.2 Cyber15.6/17Codex CLI / maxCodex CLI / max15.6/1717 [/plus/result…
  - 87：CapabilityGPT-6.2 CyberCodex CLI / maxEvaluated Dec 18, 2026(agent version 0.171.0)…
  - 141：ModelGPT-6.2 CyberGPT-6.3 AstraGemini TitaniumGPT-6.2 AstraClaude Mythos 5.2GP…
- `c-exploitbench-plus.txt`（2 处）
  - 27：GPT-6.2 Cyber [/plus/results/?model=gpt-6.2-cyber#capability-bitmap]
  - 107：GPT-6.2 CyberCodex CLI / max524848474643
- `c-gpt-6-2-cyber-system-card.txt`（65 处，列前 3）
  - 1：GPT-6.2 Cyber System Card - OpenAI Deployment Safety Hub
  - 9：GPT-6.2 Cyber System Card
  - 75：GPT-6.2 Cyber System Card
- `c-openai-daybreak-help.txt`（8 处，列前 3）
  - 85：GPT-6.2 CyberNo accessNo accessReduced refusals require additional approv…
  - 89：In Codex, GPT-6 Cyber and GPT-6.2 Cyber each require separate model approval. In the Responses API,…
  - 145：…ble for GPT-5.6 Cyber and GPT-6 Cyber in the Responses API. GPT-6.2 Cyber requires additional approval. To use GPT-6 Cyber or GPT-6.2…
- `c-openai-daybreak.txt`（2 处）
  - 108：Introducing GPT-6.2 Cyber
  - 112：Explore GPT-6.2 Cyber [/index/introducing-gpt-6-2-cyber/]

### 「AL4」

- `c-anthropic-ai-research.txt`（20 处，列前 3）
  - 77：…s out most of the work, or what we call Automation Level 4 (AL4). The extent of this shift varies widely by type of task: i…
  - 81：…ed. In October, 78% of the most clearly defined work was at AL4 or above, but only 14% of the fuzziest.
  - 103：… AL3, AI collaborates with humans under close direction. At AL4, humans act as managers while AIs drive the task to complet…

### 「Interests」

- `c-anthropic-ai-research.txt`（1 处）
  - 522：…isagree, because they value different things, such as whose interests count, what risk is acceptable, or what counts as a good re…
- `c-engadget-meta-interests.txt`（6 处，列前 3）
  - 244：It's rolling out an optional 'Interests' connector that shares your conversation summaries with its…
  - 259：Meta has announced [https://muse.ai/blog/muse-interests-connector] that it's rolling out Interests, which it descri…
  - 261：To be specific, Interests are summaries of your conversations with Muse. Meta will st…
- `c-muse-interests-official.txt`（11 处，列前 3）
  - 1：Introducing the Muse Interests Connector — Muse
  - 6：Introducing the Muse Interests Connector
  - 12：We are introducing Interests, an optional new connector that enables Muse to share your …
- `c-schneier-meta-muse.txt`（8 处，列前 3）
  - 42：…esist? Now they’ve made it official, with something called “interests [https://muse.ai/blog/muse-interests-connector]“:
  - 44：We are introducing Interests, an optional new connector that enables Muse to share your …
  - 50：More [https://www.engadget.com/2351296/meta-interests-personalize-ads-facebook-and-instagram/]:
