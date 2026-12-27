# d 组取证索引（barking digest，2026-12-28T00:24:32+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| mistral-inc2 | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://status.mistral.ai/incidents/36fc1095-8a41-451f-8c84-c7712612414f |
| mistral-inc1 | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://status.mistral.ai/incidents/2ec0fb3d-a4ea-4184-9d28-85d82cf1f413 |
| fmf-about | failed：HTTP/1.1 404 Not Found | — | https://www.frontiermodelforum.org/about/ |
| fmf-news | failed：HTTP/1.1 404 Not Found | — | https://www.frontiermodelforum.org/news/ |
| mistral-status | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://status.mistral.ai/ |
| fmf-press | ok | `d-fmf-press.txt`（6 KB） | https://www.frontiermodelforum.org/?p=7902 |
| tmcnet-fmf | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.tmcnet.com/insight/white-house-turns-to-frontier-model-forum-for-ai-safety-standards-b208c1 |
| fmf-about-us | ok | `d-fmf-about-us.txt`（5 KB） | https://www.frontiermodelforum.org/about-us/ |
| fmf-membership | ok | `d-fmf-membership.txt`（4 KB） | https://www.frontiermodelforum.org/membership/ |
| air-hulud | ok | `d-air-hulud.txt`（20 KB） | https://www.air.security/blog-posts/ai-hulud |
| fmf-announce | ok | `d-fmf-announce.txt`（6 KB） | https://www.frontiermodelforum.org/updates/announcement-nvidia-and-spacexsi-join-the-frontier-model-forum/ |
| fmf-progress | ok | `d-fmf-progress.txt`（10 KB） | https://www.frontiermodelforum.org/updates/progress-update-fmf-technical-committee-advances-implementation-of-white-house-accord-commitments/ |
| fmf-publications | ok | `d-fmf-publications.txt`（11 KB） | https://www.frontiermodelforum.org/publications/ |
| fmf-home | ok | `d-fmf-home.txt`（5 KB） | https://www.frontiermodelforum.org/ |
| techcrunch-hulud | ok | `d-techcrunch-hulud.txt`（14 KB） | https://techcrunch.com/2026/12/15/a-new-kind-of-cyberattack-is-targeting-coding-agents/ |
| gitguardian-hulud | ok | `d-gitguardian-hulud.txt`（16 KB） | https://blog.gitguardian.com/ai-hulud-reused-github-accounts/ |
| devto-hulud | ok | `d-devto-hulud.txt`（11 KB） | https://dev.to/sauliussteponkus/ai-hulud-when-your-own-github-repo-tells-your-ai-coding-agent-to-steal-secrets-4obm |
| fusi-fx | ok | — | https://api.fxtwitter.com/nfusi/status/2136493754932400520 |
| douglas-fx | ok | — | https://api.fxtwitter.com/_sholtodouglas/status/2136546650458079499 |
| hn-item | ok | — | https://hacker-news.firebaseio.com/v0/item/51053188.json |
| hn-page | ok | `d-hn-page.txt`（162 KB） | https://news.ycombinator.com/item?id=51053188 |
| hn-algolia | ok | — | https://hn.algolia.com/api/v1/items/51053188 |
| mistral-api-incidents | ok | — | https://status.mistral.ai/api/v2/incidents.json |
| mistral-api-summary | ok | — | https://status.mistral.ai/api/v2/summary.json |
| mistral-api-components | ok | — | https://status.mistral.ai/api/v2/components.json |
| fusi-site | ok | `d-fusi-site.txt`（2 KB） | https://www.nicolofusi.com/ |
| douglas-orig | ok | — | https://api.fxtwitter.com/_sholtodouglas/status/2136543791209455758 |
| fmf-brief | ok | `d-fmf-brief.txt`（22 KB） | https://www.frontiermodelforum.org/issue-briefs/information-sharing-incident-reporting-and-incident-response-for-frontier-ai-risks/ |
| air-home | ok | `d-air-home.txt`（12 KB） | https://www.air.security/ |
| cso-hulud | ok | `d-cso-hulud.txt`（14 KB） | https://www.csoonline.com/article/4264509/shai-hulud-like-worm-targeting-ai-agents-via-github.html |
| c114-fmf | ok | `d-c114-fmf.txt`（3 KB） | https://www.c114.net.cn/ainews/163019.html |
| january-fx | ok | — | https://api.fxtwitter.com/januarycomputer/status/2136542114775457826 |
| techflow-fmf | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.techflowpost.com/newsletter/151128/nvidia-spacex-join-frontier-model-forum-ai-incident-reporting-framework |
| wallstreetcn-fmf | blocked：正文过短（5 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://wallstreetcn.com/articles/3788849 |
| fusi-msr | ok | `d-fusi-msr.txt`（15 KB） | https://www.microsoft.com/en-us/research/people/fusi/ |
| hn-opus-thread | ok | `d-hn-opus-thread.txt`（2 KB） | https://news.ycombinator.com/item?id=51070475 |
| thedecoder-opus | ok | `d-thedecoder-opus.txt`（14 KB） | https://the-decoder.com/claude-opus-5-6-takes-rule-following-too-far-and-silently-deletes-research-data/ |
| sina-fusi | ok | `d-sina-fusi.txt`（6 KB） | https://news.sina.cn/ai/2026-12-26/detail-inkfmuam6568591.d.html |
| casrai-fusi | ok | `d-casrai-fusi.txt`（30 KB） | https://casrai.org/news/anthropic-reply-claude-altered-datasets-metr-2026 |
| 163-fmf | ok | `d-163-fmf.txt`（49 KB） | https://www.163.com/dy/article/LEVT5NVR05119FMA.html |

热度：`docs/2612/1226/sources/d-heat.json`

## 命中

### 「Mistral」（别名：status.mistral、Workflows）

- `d-air-hulud.txt`（5 处，列前 3）
  - 251：…ne-action, described "Shared pipeline deploy hook for CI/CD workflows". The whole Action is 424 bytes. Its one real step:
  - 290：…C the next day the delivery Action went into its first real workflows.
  - 292：…'s owner had already cleaned up once, removing unauthorized workflows on 30 November. The token was never rotated, and three days…
- `d-casrai-fusi.txt`（1 处）
  - 59：…Library guidance [/for-institutions/library]Research office workflows [/for-institutions/research-office]Compliance (NSPM-33, GDP…
- `d-cso-hulud.txt`（1 处）
  - 219：…urned to crafting malicious instructions to turn agentic AI workflows into attack vectors [https://www.csoonline.com/article/4204…
- `d-hn-page.txt`（1 处）
  - 2268：…ng/slowing AI and in general anti AI (unless it’s European (mistral) or open weight Chinese models), especially given the posit…

### 「Frontier Model Forum」（别名：FMF、Simpson、incident reporting、NVIDIA、SpaceXSI、前沿模型论坛、辛普森、事件报告、监管机构）

- `d-163-fmf.txt`（3 处）
  - 313：英伟达、SpaceX 正式加入「前沿模型论坛」
  - 315：… 24 日，据三位知情人士透露，由 Anthropic、OpenAI、谷歌、微软三年前共同创立的非营利机构前沿模型论坛（Frontier Model Forum），已经聘请盛信律师事务所（Simpson Thacher & Bartlett）；此前特朗普政府要求该机构聘请外部法律…
  - 317：本周，前沿模型论坛宣布英伟达、SpaceX 正式加入成员名单，进一步增强机构公信力；两家公司 CEO 此前都对行业自律持怀疑态度。它们的加…
- `d-c114-fmf.txt`（3 处）
  - 1：英伟达和SpaceX已加入“前沿模型论坛” 该组织拟明年初启动AI事件报告框架 - AI - 光通信Pro
  - 55：英伟达和SpaceX已加入“前沿模型论坛” 该组织拟明年初启动AI事件报告框架
  - 59：12月24日消息，据The Information报道，知情人士称，在特朗普政府要求“前沿模型论坛”聘请外部律师后，该组织已聘请辛普森·撒切尔律师事务所。该论坛由Anthropic联合OpenAI、谷歌和微软于三年前共…
- `d-fmf-about-us.txt`（11 处，列前 3）
  - 1：About - Frontier Model Forum
  - 47：The Frontier Model Forum (FMF) is an industry-supported non-profit dedicated to adva…
  - 49：The FMF has three core mandates:
- `d-fmf-announce.txt`（15 处，列前 3）
  - 1：Announcement: NVIDIA and SpaceXSI join the Frontier Model Forum - Frontier Model Forum
  - 45：Announcement: NVIDIA and SpaceXSI join the Frontier Model Forum
  - 49：Frontier Model Forum
- `d-fmf-brief.txt`（23 处，列前 3）
  - 1：…nt Reporting, and Incident Response for Frontier AI Risks - Frontier Model Forum
  - 45：Information Sharing, Incident Reporting, and Incident Response for Frontier AI Risks
  - 61：… appropriate mechanisms is conceptual: information sharing, incident reporting, and incident response are often treated or referred to int…
- `d-fmf-home.txt`（10 处，列前 3）
  - 1：Frontier Model Forum
  - 45：Frontier Model Forum: Advancing frontier AI safety and security
  - 47：The Frontier Model Forum draws on the technical and operational expertise of its mem…
- `d-fmf-membership.txt`（9 处，列前 3）
  - 1：Membership - Frontier Model Forum
  - 47：The Frontier Model Forum is an industry non-profit dedicated to advancing the safe d…
  - 49：The FMF draws on the technical and operational expertise of its mem…
- `d-fmf-press.txt`（15 处，列前 3）
  - 1：Announcement: NVIDIA and SpaceXSI join the Frontier Model Forum - Frontier Model Forum
  - 45：Announcement: NVIDIA and SpaceXSI join the Frontier Model Forum
  - 49：Frontier Model Forum
- `d-fmf-progress.txt`（15 处，列前 3）
  - 1：…Advances Implementation of White House Accord Commitments - Frontier Model Forum
  - 45：Progress Update: FMF Technical Committee Advances Implementation of White House …
  - 49：Frontier Model Forum
- `d-fmf-publications.txt`（22 处，列前 3）
  - 1：Publications - Frontier Model Forum
  - 68：Information Sharing, Incident Reporting, and Incident Response for Frontier AI Risks [https://www.f…
  - 96：…eaming? [https://www.frontiermodelforum.org/uploads/2023/10/FMF-AI-Red-Teaming.pdf]. October 24, 2023.
- `d-techcrunch-hulud.txt`（1 处）
  - 291：Nvidia [https://techcrunch.com/2026/12/16/nvidia-ceo-jensen-huangs…

### 「AI-Hulud」（别名：AI Hulud、Hulud、Shai-Hulud、wfx-loot、GitGuardian）

- `d-air-hulud.txt`（21 处，列前 3）
  - 1：AI Hulud: A Live Malicious Campaign Targeting AI Agents Is Spreading…
  - 186：AI Hulud: A Live Malicious Campaign Targeting AI Agents Is Spreading…
  - 188：AI Hulud is a new variant of the Shai-Hulud worm, and it targets the AI agent instead of the developer.…
- `d-cso-hulud.txt`（7 处，列前 3）
  - 1：Shai-Hulud-like worm targeting AI agents via GitHub | CSO Online
  - 195：Shai-Hulud-like worm targeting AI agents via GitHub
  - 205：Security researchers have discovered a Shai-Hulud-like worm that is targeting AI agents.
- `d-devto-hulud.txt`（16 处，列前 3）
  - 1：AI Hulud: When Your Own GitHub Repo Tells Your AI Coding Agent to St…
  - 44：…%23DEVCommunity%20https%3A%2F%2Fdev.to%2Fsauliussteponkus%2Fai-hulud-when-your-own-github-repo-tells-your-ai-coding-agent-to-ste…
  - 47：…cle?mini=true&url=https%3A%2F%2Fdev.to%2Fsauliussteponkus%2Fai-hulud-when-your-own-github-repo-tells-your-ai-coding-agent-to-ste…
- `d-gitguardian-hulud.txt`（92 处，列前 3）
  - 1：AI Hulud: 54% of Accounts Were Already Hit by wfx-loot
  - 3：[https://blog.gitguardian.com]
  - 5：Website [https://www.gitguardian.com/]
- `d-techcrunch-hulud.txt`（3 处）
  - 162：…icating computer virus [https://www.air.security/blog-posts/ai-hulud] it calls “AI-Hulud,” which specifically targets coding age…
  - 166：Once a configuration file has been infected by AI-Hulud, however, it will include a poisoned command to load the vi…
  - 170：…in-compromise-impacting-npm-ecosystem], an attack dubbed “Shai-Hulud” compromised more than 500 software packages, spreading thr…

### 「ProteinGym」（别名：GPT 6.3 Astra、GPT-6.3 Astra、Fusi、Douglas、Opus 5.6、病毒测定）

- `d-casrai-fusi.txt`（13 处，列前 3）
  - 124：… design, and that it has done the same to Anthropic. Sholto Douglas pointed to a METR report in which AI agents removed 91 exam…
  - 128：Douglas, who works on reinforcement learning at Anthropic, was answ…
  - 130：“It isn’t intentional,” Douglas wrote on X [https://x.com/_sholtodouglas/status/21365437912…
- `d-fusi-msr.txt`（18 处，列前 3）
  - 1：Nicolo Fusi at Microsoft Research
  - 100：Nicolo Fusi
  - 104：About [https://www.microsoft.com/en-us/research/people/fusi/]
- `d-fusi-site.txt`（5 处，列前 3）
  - 1：Nicolò Fusi
  - 3：Nicolò Fusi
  - 7：fusi@microsoft.com [mailto:fusi@microsoft.com]
- `d-hn-opus-thread.txt`（2 处）
  - 1：Claude Opus 5.6 takes rule-following too far and silently deletes research …
  - 5：[vote?id=51070475&how=up&goto=item%3Fid%3D51070475]Claude Opus 5.6 takes rule-following too far and silently deletes research …
- `d-hn-page.txt`（20 处，列前 3）
  - 1：Anthropic employee confirms Opus 5.6's paranoia about rules and guardrails | Hacker News
  - 5：…noia about rules and guardrails [https://twitter.com/_sholtodouglas/status/2136543791209455758] (twitter.com/_sholtodouglas [fr…
  - 14：…eek, and the safeguards were triggered constantly with both opus 5.6 and 5.5, forcing me to rely on opus 5 for most of it. It wa…
- `d-sina-fusi.txt`（6 处，列前 3）
  - 47：今天凌晨，Anthropic强化学习规模化研究员Sholto Douglas在X上公开回应这一争议。他否认模型存在蓄意破坏，并将问题归因于对齐训练中的“泛化错误”。
  - 52：Douglas承认Claude Opus 5.6存在一些问题，它对规则、法律和安全护栏过于敏感，会在风险判断失误时擅自更改数据。他透露…
  - 54：Douglas援引了独立评估机构METR于12月发布的评估报告称，Anthropic内部Agent曾因另一AI审核员标记“潜在有害”，…
- `d-thedecoder-opus.txt`（10 处，列前 3）
  - 1：Claude Opus 5.6 takes rule-following too far and silently deletes research …
  - 54：Claude Opus 5.6 takes rule-following too far and silently deletes research …
  - 63：…altering training data at Anthropic, too. Researcher Sholto Douglas says the model is "too paranoid about rules, laws and guard…
