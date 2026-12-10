# d 组取证索引（barking digest，2026-12-11T02:04:18+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| d2-qwen-svg-readme | ok | `d-d2-qwen-svg-readme.txt`（16 KB） | https://raw.githubusercontent.com/QwenLM/Qwen-SVG/main/README.md |
| d1-waymo | ok | `d-d1-waymo.txt`（13 KB） | https://waymo.com/blog/2026/12/swissre220milestudy/ |
| d1-swissre | ok | `d-d1-swissre.txt`（17 KB） | https://www.swissre.com/reinsurance/insights/waymo-safety.html |
| d4-ultra-agents | ok | `d-d4-ultra-agents.txt`（22 KB） | https://blog.google/innovation-and-ai/technology/developers-tools/google-ai-ultra-eligible-coding-agents/ |
| d3-gemini-transcribe | ok | `d-d3-gemini-transcribe.txt`（25 KB） | https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-transcribe-1/ |
| d5-universal-brain-readme | ok | `d-d5-universal-brain-readme.txt`（13 KB） | https://raw.githubusercontent.com/facebookresearch/universal-brain/main/README.md |
| d2-qwen-svg | ok | `d-d2-qwen-svg.txt`（19 KB） | https://github.com/QwenLM/Qwen-SVG |
| d8-google-eyewear | ok | `d-d8-google-eyewear.txt`（25 KB） | https://blog.google/innovation-and-ai/technology/xr-ar/google-intelligent-eyewear-on-shelf/ |
| d5-universal-brain-gh | ok | `d-d5-universal-brain-gh.txt`（20 KB） | https://github.com/facebookresearch/universal-brain |
| d6-bfl-mimic | ok | `d-d6-bfl-mimic.txt`（5 KB） | https://bfl.ai/blog/black-forest-labs-acquires-mimic-robotics |
| d5-universal-brain-hf | ok | `d-d5-universal-brain-hf.txt`（12 KB） | https://huggingface.co/facebook/universal-brain-base |
| d7-pipedream | ok | `d-d7-pipedream.txt`（13 KB） | https://status.pipedream.com/incidents/b0z0nrj3gdk9 |
| d9-ai2-olmo | ok | `d-d9-ai2-olmo.txt`（11 KB） | https://allenai.org/blog/google-cloud-neurips |
| d11-openrouter-index | ok | `d-d11-openrouter-index.txt`（9 KB） | https://openrouter.ai/announcements |
| d11-openrouter-skills | ok | `d-d11-openrouter-skills.txt`（23 KB） | https://openrouter.ai/blog/insights/what-are-claude-skills/ |
| d2-qwen-svg-api | ok | — | https://api.github.com/repos/QwenLM/Qwen-SVG |
| d5-universal-brain-api | ok | — | https://api.github.com/repos/facebookresearch/universal-brain |
| d10-claude-sheets | ok | `d-d10-claude-sheets.txt`（13 KB） | https://support.claude.com/en/articles/18324300-get-started-with-claude-sheets |
| d6-bfl-robotics | ok | `d-d6-bfl-robotics.txt`（5 KB） | https://bfl.ai/robotics |
| d8-google-eyewear-preorder | ok | `d-d8-google-eyewear-preorder.txt`（26 KB） | https://blog.google/innovation-and-ai/technology/xr-ar/google-intelligent-eyewear-collections-pre-order/ |
| d2-qwen-blog | blocked：正文过短（27 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://qwen.ai/blog?id=qwen-svg |
| d6-bfl-globenewswire | blocked：HTTP/1.1 403 Forbidden | — | https://www.globenewswire.com/news-release/2026/12/10/3418852/0/en/black-forest-labs-acquires-mimic-robotics-to-unite-frontier-ai-research-and-real-world-robot-deployment.html |
| d6-mimic-robolab-fx | ok | — | https://api.fxtwitter.com/status/2122343940653224018 |
| d2-qwen-svg-releases | ok | — | https://api.github.com/repos/QwenLM/Qwen-SVG/releases |
| d2-qwen-svg-commits | ok | — | https://api.github.com/repos/QwenLM/Qwen-SVG/commits?per_page=5 |

热度：`docs/2612/1209/sources/d-heat.json`

## 命中

### 「Waymo」（别名：Swiss Re、220.7、93.7%、95.2%、liability）

- `d-d1-swissre.txt`（19 处，列前 3）
  - 1：What insurance claims data shows about Waymo's safety | Swiss Re
  - 22：Swiss Re Group [/]
  - 24：Swiss Re Institute [/institute/]
- `d-d1-waymo.txt`（56 处，列前 3）
  - 1：Over 220 Million Miles Later: New Swiss Re Study Shows Waymo’s Safety Advantage Sharpened at Commercial Scale
  - 9：Technology [/waymo-driver/]
  - 17：Careers [https://careers.withwaymo.com]

### 「Qwen-SVG」（别名：cosine、JavaScript、MDCT）

- `d-d11-openrouter-index.txt`（1 处）
  - 60：…he questions you have cached, and reuse the answer when the cosine similarity score is above a fixed number, such as 0.8 or 0.…
- `d-d2-qwen-svg-readme.txt`（29 处，列前 3）
  - 2：…="https://ofasys-vgen-shanghai.oss-cn-shanghai.aliyuncs.com/qwen-svg/master/2b21ec2-20261209T183415Z/assets/Qwen-SVG-Banner-Loop…
  - 12：🏠 <a href="https://qwen.ai/blog?id=qwen-svg&show-html=home">Homepage</a> &nbsp;|&nbsp;
  - 13：📝 <a href="https://qwen.ai/blog?id=qwen-svg">Blog</a> &nbsp;|&nbsp;
- `d-d2-qwen-svg.txt`（66 处，列前 3）
  - 1：GitHub - QwenLM/Qwen-SVG · GitHub
  - 9：…gn in [/login?return_to=https%3A%2F%2Fgithub.com%2FQwenLM%2FQwen-SVG]
  - 149：…gn in [/login?return_to=https%3A%2F%2Fgithub.com%2FQwenLM%2FQwen-SVG]

### 「Gemini Transcribe」（别名：Live 1、8 hours、15 minutes、88 languages、93 languages）

- `d-d3-gemini-transcribe.txt`（28 处，列前 3）
  - 1：Gemini Transcribe 1: Higher-accuracy AI speech-to-text
  - 521：…2C%20robust%20transcription%20for%20real-world%20audio%0A%0AGemini Transcribe 1 and Live 1 bring higher-accuracy voice-agent streaming, 8…
  - 607：…2C%20robust%20transcription%20for%20real-world%20audio%0A%0AGemini Transcribe 1 and Live 1 bring higher-accuracy voice-agent streaming, 8…

### 「Google AI Ultra」（别名：January 9, 2027、Flash-Lite、separate monthly allowance、OpenCode）

- `d-d3-gemini-transcribe.txt`（1 处）
  - 788：Try your Google AI Ultra plan in eligible coding agents
- `d-d4-ultra-agents.txt`（23 处，列前 3）
  - 1：Use your Google AI Ultra plan in eligible coding agents
  - 7：Try your Google AI Ultra plan in eligible coding agents
  - 503：Try your Google AI Ultra plan in eligible coding agents

### 「Universal Brain」（别名：113k、subset、coming soon、fNIRS）

- `d-d5-universal-brain-gh.txt`（20 处，列前 3）
  - 1：GitHub - facebookresearch/universal-brain: Universal Brain Model: a single foundation model for EEG, MEG, iEEG, fMRI a…
  - 196：Universal Brain Model: a single foundation model for EEG, MEG, iEEG, fMRI a…
  - 323：Universal Brain Model
- `d-d5-universal-brain-hf.txt`（13 处，列前 3）
  - 91：fnirs
  - 92：[/models?other=fnirs]
  - 128：Universal Brain Model (Base)
- `d-d5-universal-brain-readme.txt`（15 处，列前 3）
  - 3：# Universal Brain Model
  - 5：### One foundation model for EEG, MEG, iEEG, fMRI and fNIRS
  - 19：…kresearch/universal-brain/main/assets/hero_paper.webp" alt="Universal Brain Model: one model for EEG, MEG, iEEG, fMRI and fNIRS, ranked…
- `d-d7-pipedream.txt`（1 处）
  - 139：…e have determined that API keys belonging to end users of a subset of our customers were compromised. We’ve reached out to the…
- `d-d8-google-eyewear.txt`（1 处）
  - 768：… more on your glasses, with additional partner integrations coming soon. Other devices work together with your glasses too. Pair yo…
- `d-d9-ai2-olmo.txt`（1 处）
  - 133：Early results suggest that substantially smaller subsets of the model’s experts can retain much of its capability o…

### 「mimic robotics」（别名：Black Forest Labs、Zurich、RoboLab、BMW）

- `d-d6-bfl-mimic.txt`（10 处，列前 3）
  - 1：A note from the team: Black Forest Labs acquires mimic robotics | Black Forest Labs
  - 23：A note from the team: Black Forest Labs acquires mimic robotics
  - 27：…n exciting next step for us. Black Forest Labs has acquired mimic robotics, the Zurich-based full-stack robot learning company, and we…
- `d-d6-bfl-robotics.txt`（5 处，列前 3）
  - 1：Robotics | Black Forest Labs
  - 19：Black Forest Labs Robotics
  - 31：Patrick Lanners, Innovation and AI Lead, BMW Group

### 「Pipedream」（别名：revoked、no evidence、December 11th）

- `d-d7-pipedream.txt`（34 处，列前 3）
  - 1：Pipedream Status - Outage
  - 7：Report for Pipedream [/]
  - 13：Our teams continue working to bring Pipedream back online as quickly and securely as possible. We remain …

### 「Gentle Monster」（别名：Warby Parker、449、395、Korea）

- `d-d1-swissre.txt`（4 处，列前 3）
  - 98：Republic of Korea
  - 100：[https://www.swissre.com/korea/]
  - 369：Republic of Korea
- `d-d5-universal-brain-gh.txt`（1 处）
  - 420：NOD [https://openneuro.org/datasets/ds004496], one participant's 6 runs (560 MB)
- `d-d5-universal-brain-readme.txt`（1 处）
  - 56：…from 4 s of fMRI | [NOD](https://openneuro.org/datasets/ds004496), one participant's 6 runs (560 MB) |
- `d-d8-google-eyewear-preorder.txt`（13 处，列前 3）
  - 521：…20pre-order%20your%20pair%0A%0ADesigned by Warby Parker and Gentle Monster and engineered by Samsung, Google's intelligent eyewear is …
  - 607：…20pre-order%20your%20pair%0A%0ADesigned by Warby Parker and Gentle Monster and engineered by Samsung, Google's intelligent eyewear is …
  - 643：…20pre-order%20your%20pair%0A%0ADesigned by Warby Parker and Gentle Monster and engineered by Samsung, Google's intelligent eyewear is …
- `d-d8-google-eyewear.txt`（11 处，列前 3）
  - 521：…%20of%20your%20frames%0A%0AOur new intelligent eyewear from Gentle Monster and Warby Parker is available today. Try these 10 hands-fre…
  - 607：…%20of%20your%20frames%0A%0AOur new intelligent eyewear from Gentle Monster and Warby Parker is available today. Try these 10 hands-fre…
  - 643：…%20of%20your%20frames%0A%0AOur new intelligent eyewear from Gentle Monster and Warby Parker is available today. Try these 10 hands-fre…

### 「Olmo」（别名：72.6、4.1、TPU v4、70%、early 2027）

- `d-d11-openrouter-index.txt`（1 处）
  - 74：…epSeek vs Claude for a coding agent, we recommend DeepSeek V4.1 Flash 1017 for routine, well-specified agent work and Claud…
- `d-d11-openrouter-skills.txt`（11 处，列前 3）
  - 48：…una [https://openrouter.ai/openai/gpt-6-luna] and DeepSeek V4.1 Flash [https://openrouter.ai/deepseek/deepseek-v4.1-flash],…
  - 58：…invoice skill’s description to “Billing helper.”, DeepSeek V4.1 Flash loaded the wrong skill in 5 of 5 runs and got 0 of 5 …
  - 99：…om 43 to 624 on GPT-6 Luna, and from 64 to 659 on DeepSeek V4.1 Flash. That’s about 29 to 48 tokens per skill.
- `d-d9-ai2-olmo.txt`（21 处，列前 3）
  - 1：Training the next Olmo with Google Cloud TPUs | Ai2
  - 15：Olmo [/olmo]
  - 19：Molmo [/molmo]

### 「Claude Sheets」（别名：250、VBA、live data、HIPAA）

- `d-d10-claude-sheets.txt`（21 处，列前 3）
  - 1：Get started with Claude Sheets | Claude Help Center
  - 44：…ections/18031719-features-and-capabilities]Get started with Claude Sheets
  - 46：Get started with Claude Sheets
- `d-d11-openrouter-skills.txt`（2 处）
  - 180：…EN) is buying 3 seats at $40 and one onboarding session at $250. What do we bill them?” Neither uses the skill’s keywords. …
  - 196：…required output. Before one invoice, it wrote “Subtotal 120+250=370. Tax 370×0.0915=33.855 → 33.86. Total 403.86.” The invo…

### 「OpenRouter」（别名：91%、180 runs、42 of 45、cache_control）

- `d-d11-openrouter-index.txt`（45 处，列前 3）
  - 1：Blog — OpenRouter Blog
  - 3：[https://openrouter.ai]
  - 4：Models [https://openrouter.ai/models]Benchmarks [https://openrouter.ai/benchmarks]Chat…
- `d-d11-openrouter-skills.txt`（52 处，列前 3）
  - 3：[https://openrouter.ai]
  - 4：Models [https://openrouter.ai/models]Benchmarks [https://openrouter.ai/benchmarks]Chat…
  - 6：Models [https://openrouter.ai/models]Benchmarks [https://openrouter.ai/benchmarks]Chat…
