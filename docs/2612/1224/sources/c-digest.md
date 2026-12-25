# c 组取证索引（barking digest，2026-12-26T03:00:31+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| socradar-artex | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://socradar.io/blog/artex-ai-pentest-consoles-us |
| leanslop-cosign | ok | `c-leanslop-cosign.txt`（12 KB） | https://mathandcobb.org/cosign/ |
| vllm-glm54 | ok | `c-vllm-glm54.txt`（22 KB） | https://vllm.ai/blog/2026-12-23-glm54-day0 |
| glm54-hf | ok | `c-glm54-hf.txt`（13 KB） | https://huggingface.co/zai-org/GLM-5.4 |
| openai-eci | ok | `c-openai-eci.txt`（37 KB） | https://openai.com/index/research-acceleration-jagged-frontier/ |
| aihot-openai-voice | ok | `c-aihot-openai-voice.txt`（3 KB） | https://aihot.virxact.com/items/lqfl06ja8j1nna6e8q788ivg4 |
| aihot-grok48 | ok | `c-aihot-grok48.txt`（4 KB） | https://aihot.virxact.com/story/5c9176b1-a1bf-4c9f-b2fb-2c081d1ff28c |
| aihot-nvidia-70b | ok | `c-aihot-nvidia-70b.txt`（5 KB） | https://aihot.virxact.com/items/akp9bo6ipq1yvb7esr0ovmb8z |
| aihot-venus | ok | `c-aihot-venus.txt`（12 KB） | https://aihot.virxact.com/items/qeo4xzr1jnr7j1drko0skwzzt |
| aihot-glm54 | ok | `c-aihot-glm54.txt`（4 KB） | https://aihot.virxact.com/items/hxbj8e55vff0f2q7icfaqk9yr |
| ithome-nvidia | ok | `c-ithome-nvidia.txt`（7 KB） | https://www.ithome.com/1/046/558.htm |
| venus-hf | ok | `c-venus-hf.txt`（20 KB） | https://huggingface.co/inclusionAI/Agent-Venus-125BA6B |
| cyberscoop-artex | ok | `c-cyberscoop-artex.txt`（17 KB） | https://cyberscoop.com/exposed-servers-artex-ai-agents-target-us-government-defense-suppliers/ |
| venus-gh | ok | `c-venus-gh.txt`（25 KB） | https://github.com/inclusionAI/Agent-Venus |
| socradar-research | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://socradar.io/research/artex-agents-us-government-networks/ |
| openai-voice-fxtwitter | ok | — | https://api.fxtwitter.com/OpenAIDevs/status/2135893530501685493 |

抓取日志以外的文本：`c-openai-voice-fxtwitter.txt`

## 命中

### 「GLM-5.4」（别名：754B）

- `c-aihot-glm54.txt`（7 处，列前 3）
  - 1：智谱 GLM-5.4 开源发布，首个基于 Loop Transformer 架构的旗舰模型 · AIHOT
  - 43：智谱 GLM-5.4 开源发布，首个基于 Loop Transformer 架构的旗舰模型
  - 47：智谱 Z.ai [/topics/zhipu] 宣布 GLM-5.4 [/leaderboard/glm-5-4] 现已开放权重，这是其首个基于 Loop Transformer 架构的旗…
- `c-glm54-hf.txt`（57 处，列前 3）
  - 1：zai-org/GLM-5.4 · Hugging Face
  - 76：GLM-5.4 [/zai-org/GLM-5.4]
  - 104：Model card [/zai-org/GLM-5.4] Files Files and versions
- `c-vllm-glm54.txt`（32 处，列前 3）
  - 1：GLM-5.4 on vLLM: Day-0 Support for Large Looped Model | vLLM Blog
  - 14：GLM-5.4 on vLLM: Day-0 Support for Large Looped Model
  - 48：vLLM supports GLM-5.4, Z.ai's new multimodal MoE: 754B total parameters, about 32…

### 「Grok 4.8」（别名：1.8T）

- `c-aihot-grok48.txt`（13 处，列前 3）
  - 1：xAI 选定 1.8T looped 模型用于 Grok 4.8 · AIHOT
  - 25：xAI 选定 1.8T looped 模型用于 Grok 4.8
  - 31：xAI 选定 1.8T looped 模型用于 Grok 4.8

### 「OECI」（别名：ECI）

- `c-aihot-venus.txt`（1 处）
  - 672：…件情况调整并行度和上下文长度。安装与硬件要求请参阅 Qwen3.8-Flash-Next 部署指南 [https://recipes.vllm.ai/Qwen/Qwen3.8-Flash-Next]。该命令已对照配置检查，但端到端 GPU 推理尚…
- `c-cyberscoop-artex.txt`（1 处）
  - 59：Special Reports [https://cyberscoop.com/specials/]
- `c-glm54-hf.txt`（3 处）
  - 302：vLLM [https://github.com/vllm-project/vllm] — see recipes [https://recipes.vllm.ai/zai-org/GLM-5.4]
  - 304：…g/tokenspeed] — see here [https://lightseek.org/tokenspeed/recipes/models#glm-5-4]
  - 365：Model tree for zai-org/GLM-5.4 [/docs/hub/model-cards#specifying-a-base-model]
- `c-openai-eci.txt`（10 处，列前 3）
  - 66：OpenAI ECI [#openai-eci]
  - 72：The most significant update is to OpenAI ECI, our aggregate measure of model capabilities, which now inc…
  - 116：…his report, we focus on AI tools as an input to research. Specifically, we document how the intensity of coding-agent use v…
- `c-venus-gh.txt`（4 处，列前 3）
  - 392：…r vLLM installation and hardware guidance, see the serving recipes for Qwen4-35B-A3B [https://recipes.vllm.ai/Qwen/Qwen4-35…
  - 469：The safety taxonomy links three dimensions to the agent’s decision. Operational context identifies where instructions and …
  - 482：…es from the moment the user grants it and covers only the specified operation and resource. When the environment blocks an …
- `c-venus-hf.txt`（2 处）
  - 970：…ardware. See the Qwen3.8-Flash-Next serving guide [https://recipes.vllm.ai/Qwen/Qwen3.8-Flash-Next] for installation and ha…
  - 1064：…or inclusionAI/Agent-Venus-125BA6B [/docs/hub/model-cards#specifying-a-base-model]
- `c-vllm-glm54.txt`（13 处，列前 3）
  - 71：--additional-config '{"decode_backend":"latency_specialized"}' \
  - 74：…refill/decode disaggregation presets, see the GLM-5.4 vLLM recipe [https://recipes.vllm.ai/zai-org/GLM-5.4].
  - 120：Specialized TP decode. At low concurrency, a decode step is domin…

### 「Agent-Venus」（别名：125BA6B）

- `c-aihot-venus.txt`（42 处，列前 3）
  - 1：蚂蚁 Venus 团队发布多模态 MoE 智能体模型 Agent-Venus-125BA6B 与 35BA3B · AIHOT
  - 25：蚂蚁 Venus 团队发布多模态 MoE 智能体模型 Agent-Venus-125BA6B 与 35BA3B
  - 40：🌟 认识 Agent-Venus [#sec-1]
- `c-venus-gh.txt`（106 处，列前 3）
  - 1：GitHub - inclusionAI/Agent-Venus: Agent-Venus is a family of efficient, intrinsically safe m…
  - 9：… [/login?return_to=https%3A%2F%2Fgithub.com%2FinclusionAI%2FAgent-Venus]
  - 149：… [/login?return_to=https%3A%2F%2Fgithub.com%2FinclusionAI%2FAgent-Venus]
- `c-venus-hf.txt`（79 处，列前 3）
  - 1：inclusionAI/Agent-Venus-125BA6B · Hugging Face
  - 76：Agent-Venus-125BA6B [/inclusionAI/Agent-Venus-125BA6B]
  - 97：agent-venus

### 「Leanslop」（别名：14.5M）

- `c-leanslop-cosign.txt`（3 处）
  - 35：…op in the bucket is that he has released the 14.5M lines of Leanslop files for the proofs Claude found of ABC, Vojta, ERH, etc.,…
  - 49：…oof by Claude in any way. No, they were comprised of 17M of Leanslop, which was quickly reduced by others to some 70K lines of c…
  - 61：…de/]. No human readable proof in sight, just 14.5M lines of Leanslop. And to make matters a million times worse, not just Lean, …

### 「ARTEX」（别名：SOCRadar）

- `c-cyberscoop-artex.txt`（17 处，列前 3）
  - 118：…nse suppliers, according to research published Wednesday by SOCRadar.
  - 120：…earch Unit based its findings [https://socradar.io/research/artex-agents-us-government-networks/] on five servers used by att…
  - 122：…, which grew over the past two months, was carried out with ARTEX. According to the company, a search on Nov. 4 found 1,852 e…

### 「sound generation」

- `c-openai-voice-fxtwitter.txt`（1 处）
  - 7：We’ve improved sound generation in ChatGPT and Codex.
