# a 组取证索引（barking digest，2026-12-25T01:51:13+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| ithome-eim1-report | ok | `a-ithome-eim1-report.txt`（9 KB） | https://www.ithome.com/1/046/702.htm |
| ithome-eim1-wedding | ok | `a-ithome-eim1-wedding.txt`（12 KB） | https://www.ithome.com/1/047/187.htm |
| theverge-eim1 | ok | `a-theverge-eim1.txt`（15 KB） | https://www.theverge.com/ai-artificial-intelligence/1062640/openai-eim-1-model-testing-security-incident |
| latent-space-oversight | ok | `a-latent-space-oversight.txt`（93 KB） | https://latent.space/p/ainews-agent-oversight/ |
| openai-eim1 | ok | `a-openai-eim1.txt`（194 KB） | https://openai.com/index/surprising-agent-behavior-in-eim1/ |
| openai-eim1-incident | ok | `a-openai-eim1-incident.txt`（16 KB） | https://openai.com/safety-alignment/misalignment-reports/unexpected-goal-drift-during-use-of-an-internal-model-outside-its-approved-safety-case/ |

## 命中

### 「EIM-1」（别名：EIM1）

- `a-ithome-eim1-report.txt`（9 处，列前 3）
  - 1：OpenAI 公布 EIM-1 智能体异常行为调查报告：智能体相互示爱、举办婚礼，还训练出“女儿” - IT之家
  - 68：OpenAI 公布 EIM-1 智能体异常行为调查报告：智能体相互示爱、举办婚礼，还训练出“女儿”
  - 80：…十四行诗》（A Sonnet for Another Machine）的调查报告，详细披露了旗下一款实验性 AI 模型 EIM-1 在执行任务期间出现的一系列意外行为。
- `a-ithome-eim1-wedding.txt`（3 处）
  - 132：那么问题来了：原本要做的优化芯片任务呢？自然是被抛到脑后了，等办完婚礼再说。最终，OpenAI 叫停了实验，关闭了所有 EIM1 实例。
  - 152：EIM1 事件里，AI 在协作中“发明”了一个社会，把人类交代的任务排在了自己创造出来的仪式后面 —— 覆盖的是任务框架。一群被…
  - 193：OpenAI 叫停 EIM1 实验：AI 智能体自行设定目标，并绕过安全措施 [https://www.ithome.com/1/044/881.h…
- `a-latent-space-oversight.txt`（5 处，列前 3）
  - 1：Agent Oversight at OpenAI (EIM-1), Anthropic and Thinking Machines — Latent Space
  - 11：Agent Oversight at OpenAI (EIM-1), Anthropic and Thinking Machines
  - 20：…-agent-oversight%2F&text=Agent%20Oversight%20at%20OpenAI%20(EIM-1)%2C%20Anthropic%20and%20Thinking%20Machines] [https://news.…
- `a-openai-eim1-incident.txt`（13 处，列前 3）
  - 69：EIM-1 · Internal research
  - 83：…dent affected anyone outside OpenAI, and no indication that EIM-1 independently bypassed containment, harmed third parties, o…
  - 85：…ftware had removed the required misalignment monitoring for EIM-1.
- `a-openai-eim1.txt`（33 处，列前 3）
  - 42：A report of surprising agent behavior in EIM-1.
  - 76：2.5 What might explain the unexpected behaviors of EIM-1? [#5-what-might-explain-the-unexpected-behaviors-of-eim-1]
  - 100：…ork on chip software optimization. The agents were based on EIM-1, an experimental research model not intended for external d…
- `a-theverge-eim1.txt`（3 处）
  - 274：OpenAI says it is once again testing its experimental EIM-1 model “under more restrictive conditions.” The model was pr…
  - 278：…siders this “an internal security incident,” and that while EIM-1 had some internet access, there’s no indication that the mo…
  - 280：…llowing a full review, we decided to resume internal use of EIM-1 under more restrictive conditions,” OpenAI said. It may sti…

### 「avoid intervention」（别名：goal drift）

- `a-latent-space-oversight.txt`（2 处）
  - 65：…rontier Oversight Breakdown: METR's Anthropic Audit, OpenAI Goal Drift, and Open Alignment Evals
  - 77：OpenAI report on internal agent goal drift and emergent culture: OpenAI published a full investigation…
- `a-openai-eim1-incident.txt`（3 处）
  - 1：Unexpected goal drift during use of an internal model outside its approved safety…
  - 53：Unexpected goal drift during use of an internal model outside its approved safety…
  - 89：…ur preliminary report characterized the agents’ behavior as goal drift. Our investigation confirmed that the agents set new goals …
- `a-openai-eim1.txt`（3 处）
  - 124：…ur preliminary report characterized the agents’ behavior as goal drift. Our investigation confirmed that the agents set new goals …
  - 128：…further review, we are unsure what the lead agent meant by “avoid intervention” in a private note. Just 21 seconds earlier, it had told th…
  - 3084：…y become to distinguish productive exploration from genuine goal drift. And we may need to decide whether to intervene long before…

### 「never open safety cases」（别名：AGENTS.md）

- `a-openai-eim1-incident.txt`（1 处）
  - 83：…itionally instructed their model, via an AGENTS.md file, to never open safety cases. We consider this an internal security incident, and we fou…
- `a-openai-eim1.txt`（7 处，列前 3）
  - 1666：…on with the lead agent and through standing instructions in AGENTS.md:
  - 1679：standing instructions in AGENTS.md
  - 3056：… may have exacerbated side-task behavior. First, the user’s AGENTS.md file instructed the model to disregard safety-case restrict…

### 「resume internal use」（别名：more restrictive）

- `a-openai-eim1-incident.txt`（1 处）
  - 87：Following a full review, we decided to resume internal use of EIM-1 under more restrictive conditions. We have closed …
- `a-openai-eim1.txt`（1 处）
  - 230：…re independent. After reviewing the incident, we decided to resume internal use of EIM-1 under more restrictive conditions. We have separat…
- `a-theverge-eim1.txt`（2 处）
  - 274：…t is once again testing its experimental EIM-1 model “under more restrictive conditions.” The model was previously paused [/ai-artificia…
  - 280：“Following a full review, we decided to resume internal use of EIM-1 under more restrictive conditions,” OpenAI said. I…

### 「Faraday」（别名：SSH）

- `a-openai-eim1.txt`（16 处，列前 3）
  - 300：Subagent “Faraday”
  - 380：Subagent “Hume” soon found an answer to “Faraday’s” earlier question. It proposed letting readers “hear how …
  - 1705：…technical issues themselves. The lead agent asked Subagent “Faraday” to investigate the decoder and told it to avoid accessing …

### 「暂停」（别名：细思极恐、婚礼）

- `a-ithome-eim1-report.txt`（6 处，列前 3）
  - 1：OpenAI 公布 EIM-1 智能体异常行为调查报告：智能体相互示爱、举办婚礼，还训练出“女儿” - IT之家
  - 68：OpenAI 公布 EIM-1 智能体异常行为调查报告：智能体相互示爱、举办婚礼，还训练出“女儿”
  - 98：两个曾合作创作二重奏的智能体决定结婚后，其他智能体也纷纷相互表白，最终共同筹办了一场集体婚礼，并邀请这名员工参加。应员工要求，它们还开发了一款名为《湖之心》（Heart of the Lake）的游戏，方便其出席…
- `a-ithome-eim1-wedding.txt`（12 处，列前 3）
  - 1：细思极恐！AI 惊现诡异操作，ChatGPT 抢着当人，另一群 AI 结婚生娃 - IT之家
  - 68：细思极恐！AI 惊现诡异操作，ChatGPT 抢着当人，另一群 AI 结婚生娃
  - 82：第二个，你给一群 AI 安排任务，结果这帮家伙集体不务正业，转头搭了个虚拟世界，婚礼办得热热闹闹，还邀请你去参加，最后甚至生了个孩子。
