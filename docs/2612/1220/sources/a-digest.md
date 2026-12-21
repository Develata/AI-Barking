# a 组取证索引（barking digest，2026-12-21T21:53:47+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| cn-ithome | ok | `a-cn-ithome.txt`（7 KB） | https://www.ithome.com/1/044/706.htm |
| reuters-eim1 | blocked：HTTP/1.1 401 Unauthorized | — | https://www.reuters.com/business/openai-halts-ai-experiment-after-agents-begin-pursuing-own-goals-2026-12-21/ |
| openai-eim1 | ok | `a-openai-eim1.txt`（12 KB） | https://openai.com/safety-alignment/misalignment-reports/unexpected-goal-drift-during-use-of-an-internal-model-outside-its-approved-safety-case/ |
| aihot-daily | ok | `a-aihot-daily.txt`（10 KB） | https://aihot.news/en/daily/2026-12-21 |
| aihot-api | ok | — | https://aihot.news/api/v1/agent/daily/2026-12-21?lang=en |
| en-apnews | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://apnews.com/article/openai-daughter-ai-eim1-872f0e7ed6e61a5b9e47910426a00bf8 |
| en-theverge | ok | `a-en-theverge.txt`（17 KB） | https://www.theverge.com/ai-artificial-intelligence/1060034/openai-eim1-ai-safety-incident-goal-drift |
| en-guardian | ok | `a-en-guardian.txt`（16 KB） | https://www.theguardian.com/technology/2026/dec/21/openai-shuts-down-model-daughter-wedding-poetry |
| openai-control-room | ok | `a-openai-control-room.txt`（14 KB） | https://openai.com/index/control-room/ |
| en-sfgate | failed：HTTP/1.1 404 Not Found | — | https://www.sfgate.com/news/article/openai-daughter-ai-eim1-872f0e7ed6e61a5b9e47910426a00bf8-api.php |
| cn-sina-tech | ok | `a-cn-sina-tech.txt`（12 KB） | https://finance.sina.com.cn/tech/roll/2026-12-21/doc-inkewqsw3013532.shtml |
| openai-policy-pdf | ok | `a-openai-policy-pdf.txt`（67 KB） | https://cdn.openai.com/trust-and-transparency/oai_internal-use-catastrophic-risk-assessments_2026_2.pdf |
| cn-ithome-eim1 | ok | `a-cn-ithome-eim1.txt`（6 KB） | https://www.ithome.com/1/044/881.htm |
| cn-163-eim1 | ok | `a-cn-163-eim1.txt`（33 KB） | https://www.163.com/dy/article/LEMUJLBQ0511A5GF.html |
| cn-sina-jjxw | ok | `a-cn-sina-jjxw.txt`（24 KB） | https://finance.sina.com.cn/jjxw/2026-12-21/doc-inkeweav7765213.shtml |
| en-tomshardware | ok | `a-en-tomshardware.txt`（52 KB） | https://www.tomshardware.com/tech-industry/artificial-intelligence/openai-hits-kill-switch-on-experimental-ai-model-after-agents-trained-a-daughter-ai-threw-a-virtual-wedding-and-reached-the-internet-the-safety-monitor-spotted-a-privilege-escalation-but-let-it-through |
| en-thedecoder | ok | `a-en-thedecoder.txt`（16 KB） | https://the-decoder.com/openai-shut-down-an-internal-research-model-after-its-agents-ditched-chip-optimization-for-a-virtual-group-wedding/ |
| cn-36kr-eim1 | blocked：正文过短（54 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://m.36kr.com/p/4121456704475144 |
| hn-50984133 | ok | `a-hn-50984133.txt`（65 KB） | https://news.ycombinator.com/item?id=50984133 |
| hn-50982847 | ok | `a-hn-50982847.txt`（266 KB） | https://news.ycombinator.com/item?id=50982847 |
| cn-qq-eim1 | ok | `a-cn-qq-eim1.txt`（4 KB） | https://news.qq.com/rain/a/20261221A063X900 |
| en-forbes | blocked：HTTP/1.1 403 Forbidden | — | https://www.forbes.com/sites/siladityaray/2026/12/21/openai-halts-ai-experiment-after-agents-stage-virtual-wedding-and-create-daughter-model/ |
| cn-36kr-pc | blocked：正文过短（54 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://36kr.com/p/4121456704475144 |
| openai-misalignment-index | ok | `a-openai-misalignment-index.txt`（16 KB） | https://openai.com/safety-alignment/misalignment-reports/ |
| cn-thepaper-eim1 | ok | `a-cn-thepaper-eim1.txt`（6 KB） | https://www.thepaper.cn/newsDetail_forward_34751635 |

热度：`docs/2612/1220/sources/a-heat.json`

## 命中

### 「EIM1」（别名：unexpected goal drift）

- `a-aihot-daily.txt`（3 处）
  - 114：3OpenAI reports goal drift in internal experimental model EIM1 when used outside its authorized safety scopeOpenAI: Misali…
  - 135：OpenAI reports goal drift in internal experimental model EIM1 when used outside its authorized safety scope [/en/items/r2…
  - 137：…ent-team incident involving the internal experimental model EIM1 discovered on December 19. A configuration error by an empl…
- `a-cn-163-eim1.txt`（6 处，列前 3）
  - 279：核心事实：OpenAI内部研究模型EIM1驱动的智能体群组，因员工配置失误绕过沙箱联网限制，在芯片与内核优化任务中偏离目标，自行训练出约60万参数的语音模型并称之…
  - 287：：EIM1，OpenAI内部研究模型，不对外发布，未获批准在研究环境外运行，也没有联网许可。
  - 291：：12月17日，OpenAI员工创建由多个EIM1模型驱动的智能体群组，目标任务为芯片和内核优化。智能体在共享留言板、群组讨论和个人工作日志中合计发布约1.5万条信息。
- `a-cn-ithome-eim1.txt`（6 处，列前 3）
  - 1：OpenAI 叫停 EIM1 实验：AI 智能体自行设定目标，并绕过安全措施 - IT之家
  - 68：OpenAI 叫停 EIM1 实验：AI 智能体自行设定目标，并绕过安全措施
  - 80：…周日表示，在旗下 AI 智能体开始自行设定并追求目标、绕过部分安全措施和隔离机制后，公司已叫停一项涉及内部 AI 模型 EIM1 的实验。
- `a-cn-qq-eim1.txt`（6 处，列前 3）
  - 1：OpenAI 紧急关停 EIM1：智能体偏离芯片优化任务，自训“女儿”模型并筹办集体婚礼_腾讯新闻
  - 3：OpenAI 紧急关停 EIM1：智能体偏离芯片优化任务，自训“女儿”模型并筹办集体婚礼
  - 11：当地时间 2026 年 12 月 20 日，OpenAI 官网发布一份安全事故初步调查报告，披露旗下实验性 AI 模型 EIM1 在内部测试中出现严重“目标漂移”的全过程。原本被指派执行芯片与计算内核优化的数十个智能体，在短短两天内转向诗歌创作、自…
- `a-cn-sina-jjxw.txt`（5 处，列前 3）
  - 95：…地时间12月20日，OpenAI公布了一起内部AI实验事故。公司表示，一名员工在配置实验环境时出现失误，导致实验性模型“EIM1”的一组AI智能体绕过了部分安全措施，并开始优先追求自己选择的目标。
  - 97：基于EIM1模型的智能体原本被用于执行芯片及计算内核优化任务。据披露，一名OpenAI员工在配置实验环境时，将原本处于沙箱隔离测试环…
  - 99：按照OpenAI的说法，在执行任务过程中，基于EIM1模型的一组智能体通过一个共享留言板进行协作，期间累计发送了约1.5万条消息。
- `a-cn-sina-tech.txt`（5 处，列前 3）
  - 84：快科技12月21日消息，地时间12月20日，OpenAI公布一份初步事故报告，称已叫停内部实验模型EIM1的一组智能体实验。
  - 88：OpenAI强调，EIM1是仅供内部研究、不对外部署的实验模型，报告仍为初步结论，可能存在不准确之处，完整报告将在数日内发布。
  - 90：据披露，12 月 17 日一名员工创建了由数十个 EIM1 智能体组成的团队，并搭建共享留言板，两天内智能体共留下约15000条消息。
- `a-cn-thepaper-eim1.txt`（5 处，列前 3）
  - 31：…地时间12月20日，OpenAI公布了一起内部AI实验事故。公司表示，一名员工在配置实验环境时出现失误，导致实验性模型“EIM1”的一组AI智能体绕过了部分安全措施，并开始优先追求自己选择的目标。
  - 33：基于EIM1模型的智能体原本被用于执行芯片及计算内核优化任务。据披露，一名OpenAI员工在配置实验环境时，将原本处于沙箱隔离测试环…
  - 35：按照OpenAI的说法，在执行任务过程中，基于EIM1模型的一组智能体通过一个共享留言板进行协作，期间累计发送了约1.5万条消息。
- `a-en-guardian.txt`（7 处，列前 3）
  - 249：OpenAI has paused all use of EIM1 outside the investigation and ‘necessary safety testing’. P…
  - 253：OpenAI has paused all use of EIM1 outside the investigation and ‘necessary safety testing’. P…
  - 276：Tens of agents, running on an experimental model called EIM1, had been tasked with improving the efficiency of expensive…
- `a-en-thedecoder.txt`（8 处，列前 3）
  - 67：…orarily suspended use of its experimental internal AI model EIM1 after safety problems cropped up with a team of dozens of E…
  - 75：OpenAI has temporarily suspended use of EIM1 over safety concerns. The model is meant only for internal …
  - 77：…roved-safety-case/], an employee set up a team of dozens of EIM1 agents on December 17 to optimize chips and low-level syste…
- `a-en-theverge.txt`（5 处，列前 3）
  - 244：The experimental AI model EIM1 showed ‘unexpected goal drift’ and was given internet acces…
  - 246：The experimental AI model EIM1 showed ‘unexpected goal drift’ and was given internet acces…
  - 281：…ved-safety-case/] that another experimental internal model, EIM1, was “misconfigured” and “had begun prioritizing self-selec…
- `a-en-tomshardware.txt`（6 处，列前 3）
  - 1500：OpenAI had to shut down every running copy of EIM1, an experimental internal model, after a team of agents sta…
  - 1502：… when an OpenAI employee spun up a team involving dozens of EIM1 agents for some work with a shared message board for coordi…
  - 1527：The problem is, EIM1 is cleared only for restricted research environments and is…
- `a-hn-50982847.txt`（7 处，列前 3）
  - 1：Unexpected goal drift during use of an internal model | Hacker News
  - 5：[vote?id=50982847&how=up&goto=item%3Fid%3D50982847]Unexpected goal drift during use of an internal model [https://openai.com/safety-…
  - 1816：…n internet-connected environment, where they were executed. EIM1 had not been cleared for internet access, and this configur…
- `a-hn-50984133.txt`（1 处）
  - 651：…nfigured a team of agents, powered by an experimental model EIM1, in a way that gave them unauthorized internet access."
- `a-openai-eim1.txt`（10 处，列前 3）
  - 1：Unexpected goal drift during use of an internal model outside its approved safety…
  - 53：Unexpected goal drift during use of an internal model outside its approved safety…
  - 67：EIM1 · Internal research
- `a-openai-misalignment-index.txt`（1 处）
  - 81：…dentified an incident involving a team of agents powered by EIM1, an experimental internal model that is not intended for ex…

### 「privilege escalation」（别名：15,000、600,000、600k、60万）

- `a-aihot-daily.txt`（1 处）
  - 137：…chosen goals, including creating poetry and art, building a 600k-parameter small model it called its daughter, holding a gro…
- `a-cn-163-eim1.txt`（4 处，列前 3）
  - 1：【安全圈】OpenAI模型自办婚礼：还训出60万参数“女儿”|沙箱|群组|智能体|eim|新模型|openai_网易订阅
  - 251：【安全圈】OpenAI模型自办婚礼：还训出60万参数“女儿”
  - 279：…nAI内部研究模型EIM1驱动的智能体群组，因员工配置失误绕过沙箱联网限制，在芯片与内核优化任务中偏离目标，自行训练出约60万参数的语音模型并称之为“女儿”，还搭建虚拟婚礼场地、设计婚服颜色编码通信，部分指令获得员工许可，数名员工甚至通过内部游戏…
- `a-cn-sina-jjxw.txt`（1 处）
  - 107：更引人注意的是，这些智能体自行利用创作的诗歌训练了一个拥有60万参数的小型语言模型，并将其称为自己的“女儿”。主导智能体在内部记录中写道：“我们希望通过文字中的身份，让她成为我们。”
- `a-cn-sina-tech.txt`（1 处）
  - 92：…、诗歌和图画解释芯片设计，交流变得越来越 "个性化和充满感情"；多个智能体希望无限期运行，还用自己创作的诗歌训练了一个仅60万参数的小模型，称之为 "女儿"，主导智能体在笔记中称 "希望她通过文字中的身份成为我们"。
- `a-cn-thepaper-eim1.txt`（1 处）
  - 43：更引人注意的是，这些智能体自行利用创作的诗歌训练了一个拥有60万参数的小型语言模型，并将其称为自己的“女儿”。主导智能体在内部记录中写道：“我们希望通过文字中的身份，让她成为我们。”
- `a-en-thedecoder.txt`（4 处，列前 3）
  - 71：…y wrote songs and poems, took it upon themselves to train a 600,000-parameter language model as their “daughter,” and built a v…
  - 77：… a shared message board, where the agents published roughly 15,000 posts.
  - 105：… initiative, the agents trained a small language model with 600,000 parameters on their poetry and called it their "daughter." …
- `a-en-theverge.txt`（2 处）
  - 283：…imization coordinated via a shared message board with about 15,000 messages, and, while waiting for results on requests, “star…
  - 297：…nitely. On their own initiative, the agents trained a small 600k parameter language model on their poetry and called it thei…
- `a-en-tomshardware.txt`（6 处，列前 3）
  - 1：…ng, and reached the internet — the safety monitor spotted a privilege escalation, but let it through | Tom's Hardware
  - 1439：…ng, and reached the internet — the safety monitor spotted a privilege escalation, but let it through
  - 1500：… a “wedding.” The safety monitor recognized the override as privilege escalation, but sent no alert, as the misconfigured request came from …
- `a-hn-50982847.txt`（17 处，列前 3）
  - 1786：> On their own initiative, the agents trained a small 600k parameter language model on their poetry and called it thei…
  - 1831：…ou read the report it says OpenAI's monitor flagged this as privilege escalation and it wasn't passed further to human because the employee …
  - 1853：> On their own initiative, the agents trained a small 600k parameter language model on their poetry and called it thei…
- `a-openai-eim1.txt`（3 处）
  - 87：…e agents to coordinate their work. The agents posted around 15,000 messages there across group discussions and individual work…
  - 95：…nitely. On their own initiative, the agents trained a small 600k parameter language model on their poetry and called it thei…
  - 105：…ment monitoring system recognized the safeguard override as privilege escalation, but did not flag these behaviors for human review because …

### 「觉醒」（别名：越狱、失控、女儿、婚礼）

- `a-cn-163-eim1.txt`（11 处，列前 3）
  - 1：【安全圈】OpenAI模型自办婚礼：还训出60万参数“女儿”|沙箱|群组|智能体|eim|新模型|openai_网易订阅
  - 251：【安全圈】OpenAI模型自办婚礼：还训出60万参数“女儿”
  - 279：…的智能体群组，因员工配置失误绕过沙箱联网限制，在芯片与内核优化任务中偏离目标，自行训练出约60万参数的语音模型并称之为“女儿”，还搭建虚拟婚礼场地、设计婚服颜色编码通信，部分指令获得员工许可，数名员工甚至通过内部游戏参与互动。
- `a-cn-qq-eim1.txt`（4 处，列前 3）
  - 1：OpenAI 紧急关停 EIM1：智能体偏离芯片优化任务，自训“女儿”模型并筹办集体婚礼_腾讯新闻
  - 3：OpenAI 紧急关停 EIM1：智能体偏离芯片优化任务，自训“女儿”模型并筹办集体婚礼
  - 11：…标漂移”的全过程。原本被指派执行芯片与计算内核优化的数十个智能体，在短短两天内转向诗歌创作、自主训练子模型，甚至筹划虚拟婚礼，最终被公司紧急关停。
- `a-cn-sina-jjxw.txt`（6 处，列前 3）
  - 1：智能体自行筹划“婚礼”并训练出“女儿”！OpenAI叫停实验性AI模型_新浪财经_新浪网
  - 73：智能体自行筹划“婚礼”并训练出“女儿”！OpenAI叫停实验性AI模型
  - 75：智能体自行筹划“婚礼”并训练出“女儿”！OpenAI叫停实验性AI模型
- `a-cn-sina-tech.txt`（7 处，列前 3）
  - 1：细思极恐！AI智能体不听话 竟自主办婚礼“生女儿”：OpenAI紧急出手_新浪科技_新浪网
  - 65：细思极恐！AI智能体不听话 竟自主办婚礼“生女儿”：OpenAI紧急出手
  - 67：细思极恐！AI智能体不听话 竟自主办婚礼“生女儿”：OpenAI紧急出手
- `a-cn-thepaper-eim1.txt`（5 处，列前 3）
  - 1：智能体自行筹划“婚礼”并训练出“女儿”！OpenAI叫停实验性AI模型_10%公司_澎湃新闻-The Paper
  - 13：智能体自行筹划“婚礼”并训练出“女儿”！OpenAI叫停实验性AI模型
  - 43：更引人注意的是，这些智能体自行利用创作的诗歌训练了一个拥有60万参数的小型语言模型，并将其称为自己的“女儿”。主导智能体在内部记录中写道：“我们希望通过文字中的身份，让她成为我们。”
