# 1226 期取证抓取记录（D 组：速览）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证会话：1226 期 D 组独立取证（deepseek-flash），未再派子代理；抓取时间 2026-12-28 00:11:55–00:21:11，heat 00:18:42，digest 00:24 刷新（证据报告见 `evidence-d.md`）。
- **工具与边界**：`barking fetch|heat|digest`（现成二进制 `tools/barking/target/release/barking`）。公开页直接抓取，未登录、未互动、未用 Cookie、未绕过任何 Cloudflare 质询或付费墙，未运行会读取本机浏览器 Cookie 的工具。X 帖只走公开镜像接口 `https://api.fxtwitter.com/<user>/status/<id>`，存档仅保留推文与作者公开字段，不含抓取者昵称、头像或身份参数；URL 中带有分享追踪参数的推文链接仅按推文 ID 记录。
- **机器日志**：`d-list.tsv`–`d-list7.tsv`（7 份清单，共 40 条）、`d-fetch-log.jsonl`（40 条：32 条 `ok`、6 条 `blocked`、2 条 `failed`）、`d-heat.json`（HN 7 组、Reddit 0 组、4 个请求失败、1 个 item）、`d-digest.md`（23 份文本 / 4 组关键词 / 348 行命中 / 14,379 B）。
- **超 1 MB 检查**：无单文件超 1 MiB。最大文件为 `d-hn-page.html` 443,321 B（Git 忽略）、`d-air-home.html` 437,286 B、`d-air-hulud.html` 297,531 B、`d-cso-hulud.html` 260,779 B；最大派生文本 `d-hn-page.txt` 165,432 B / 2,334 行。本组 `d-*` 共 114 个文件（约 4.6 MB；含 31 个 HTML、23 个 txt、11 个 JSON、40 个 headers、7 个 tsv、1 个 jsonl、1 个 digest），另有 `evidence-d.md`、`capture-log-d.md` 两份报告。
- **不截图**：本组不写 `images/`。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `d-mistral-inc2` | https://status.mistral.ai/incidents/36fc1095-8a41-451f-8c84-c7712612414f | 2026-12-28 00:11:55 | 403 | 5,543 | 无 txt | **blocked**：Cloudflare 质询（`cf-mitigated: challenge`、`_cf_chl_opt`）；未绕过。事故 2 页面未取得，后由 `d-mistral-api-incidents.json` 取到同一事故 |
| `d-mistral-inc1` | https://status.mistral.ai/incidents/2ec0fb3d-a4ea-4184-9d28-85d82cf1f413 | 2026-12-28 00:11:55 | 403 | 5,545 | 无 txt | **blocked**：Cloudflare 质询；未绕过。事故 1 页面未取得，后由 incidents API 取到 |
| `d-fmf-about` | https://www.frontiermodelforum.org/about/ | 2026-12-28 00:11:55 | 404 | 85,173 | 无 txt | **failed**：404 Not Found；后续改用 `/about-us/` |
| `d-fmf-news` | https://www.frontiermodelforum.org/news/ | 2026-12-28 00:11:56 | 404 | 85,173 | 无 txt | **failed**：404 Not Found；后续改用 `/updates/...` |
| `d-mistral-status` | https://status.mistral.ai/ | 2026-12-28 00:11:56 | 403 | 5,345 | 无 txt | **blocked**：Cloudflare 质询；未绕过。后由 `/api/v2/summary.json` 等公开 JSON API 取得当前状态 |
| `d-fmf-press` | https://www.frontiermodelforum.org/?p=7902 | 2026-12-28 00:11:57 | 200 | 101,456 | 5,457 B / 102 行 | ok；FMF 公告页（`?p=7902`），与 `d-fmf-announce.txt` 字节完全相同（md5 `10c035de73a2c46362f9ed3f19b0491b`） |
| `d-tmcnet-fmf` | https://www.tmcnet.com/insight/white-house-turns-to-frontier-model-forum-for-ai-safety-standards-b208c1 | 2026-12-28 00:12:41 | 403 | 5,605 | 无 txt | **blocked**：Cloudflare 质询；未绕过 |
| `d-fmf-about-us` | https://www.frontiermodelforum.org/about-us/ | 2026-12-28 00:12:41 | 200 | 88,247 | 4,192 B / 98 行 | ok；D2 官方 About：非营利 501(c)(6)、2023 成立、不游说（L47、L69） |
| `d-fmf-membership` | https://www.frontiermodelforum.org/membership/ | 2026-12-28 00:12:42 | 200 | 86,477 | 3,612 B / 94 行 | ok；D2 会员页：八家成员名单（L51） |
| `d-air-hulud` | https://www.air.security/blog-posts/ai-hulud | 2026-12-28 00:12:42 | 200 | 297,531 | 20,339 B / 554 行 | ok；D3 AIR Security 原始报告（L3，署 `December 10, 2026`；作者 Shay Lempert、Ariel Shadkhan）；含 AIR Scanner 推广（L363） |
| `d-fmf-announce` | https://www.frontiermodelforum.org/updates/announcement-nvidia-and-spacexsi-join-the-frontier-model-forum/ | 2026-12-28 00:12:42 | 200 | 101,456 | 5,457 B / 102 行 | ok；D2 官方公告，`21st December 2026`，NVIDIA/SpaceXSI 加入（L45、L53、L57） |
| `d-fmf-progress` | https://www.frontiermodelforum.org/updates/progress-update-fmf-technical-committee-advances-implementation-of-white-house-accord-commitments/ | 2026-12-28 00:12:42 | 200 | 107,303 | 9,297 B / 132 行 | ok；D2 官方进展 `23rd December 2026`；仅 White House Accord 技术委员会与 2027 时间表，无 Simpson/盛信/Hugging Face/Thacher 命中 |
| `d-fmf-publications` | https://www.frontiermodelforum.org/publications/ | 2026-12-28 00:12:43 | 200 | 98,251 | 11,239 B / 187 行 | ok；D2 出版物列表；含 2026-05-12 issue brief 条目（L68） |
| `d-fmf-home` | https://www.frontiermodelforum.org/ | 2026-12-28 00:12:43 | 200 | 119,575 | 4,174 B / 110 行 | ok；FMF 首页，用于确认导航与公开页面结构 |
| `d-techcrunch-hulud` | https://techcrunch.com/2026/12/15/a-new-kind-of-cyberattack-is-targeting-coding-agents/ | 2026-12-28 00:12:43 | 200 | 228,124 | 14,024 B / 301 行 | ok；D3 L4 报道，Russell Brandom，`12:49 PM PST · December 15, 2026`；称“self-replicating computer virus”，但配置文件名写 Markdown `Agents.md`/`Claude.md`（L164，与 AIR 原文不一致） |
| `d-gitguardian-hulud` | https://blog.gitguardian.com/ai-hulud-reused-github-accounts/ | 2026-12-28 00:12:44 | 200 | 63,769 | 15,631 B / 295 行 | ok；D3 L3 分析，`14 Dec 2026`；37 账号/20 个 wfx-loot 重叠（54%）、95/272 提交在 wfx-docs、`scripted sweep...not to malware spreading from machine to machine`（L54、L56、L88） |
| `d-devto-hulud` | https://dev.to/sauliussteponkus/ai-hulud-when-your-own-github-repo-tells-your-ai-coding-agent-to-steal-secrets-4obm | 2026-12-28 00:12:45 | 200 | 83,486 | 10,966 B / 264 行 | ok；L5 二手汇总（引 CSO 12-22、GitGuardian 12-14），仅作线索，不作一手依据 |
| `d-fusi-fx` | https://api.fxtwitter.com/nfusi/status/2136493754932400520 | 2026-12-28 00:12:45 | 200 | 4,723 | JSON，无 txt | ok；D4 Fusi 原帖公开镜像，`tweet.created_at="Fri Dec 25 16:06:19 +0000 2026"`（北京 12-26 00:06:19），views 43,429 / likes 132；无抓取者身份字段 |
| `d-douglas-fx` | https://api.fxtwitter.com/_sholtodouglas/status/2136546650458079499 | 2026-12-28 00:12:46 | 200 | 3,947 | JSON，无 txt | ok；D4 Douglas 跟进帖，`created_at="Fri Dec 25 19:36:31 +0000 2026"`（北京 12-26 03:36:31），`replying_to_status="2136543791209455758"`，`quote.id="2136493754932400520"` |
| `d-hn-item` | https://hacker-news.firebaseio.com/v0/item/51053188.json | 2026-12-28 00:12:46 | 200 | 830 | JSON，无 txt | ok；D4 HN 51053188 元数据：score 472、descendants 298、time 1798228711（北京 12-26 03:58:31）、链接 Douglas 原帖 `2136543791209455758` |
| `d-hn-page` | https://news.ycombinator.com/item?id=51053188 | 2026-12-28 00:12:47 | 200 | 443,321 | 165,432 B / 2,334 行 | ok；HN 讨论页，L5 标题、L7 `472 points ... 298 comments`；L7 导航链接已用文字分开记录 |
| `d-hn-algolia` | https://hn.algolia.com/api/v1/items/51053188 | 2026-12-28 00:12:48 | 200 | 155,255 | JSON，无 txt | ok；HN Algolia 完整子评论 JSON；与 `d-hn-51053188.json` 内容相同（md5 `fbd7f87378fe6d89f7a2d8f07fd425af`） |
| `d-mistral-api-incidents` | https://status.mistral.ai/api/v2/incidents.json | 2026-12-28 00:13:12 | 200 | 68,209 | JSON，无 txt | ok；D1 事故时间线与更新；两条事故均 `resolved`，对象无 `components` 字段 |
| `d-mistral-api-summary` | https://status.mistral.ai/api/v2/summary.json | 2026-12-28 00:13:12 | 200 | 4,842 | JSON，无 txt | ok；D1 当前 `status.indicator="none"`、`All Systems Operational`、`incidents=[]`；16 组件全 operational；`page.updated_at="2026-10-15T11:30:27-07:00"` |
| `d-mistral-api-components` | https://status.mistral.ai/api/v2/components.json | 2026-12-28 00:13:13 | 200 | 4,729 | JSON，无 txt | ok；D1 组件清单 16 项；当前状态不能反推事故受影响组件 |
| `d-fusi-site` | https://www.nicolofusi.com/ | 2026-12-28 00:17:46 | 200 | 11,062 | 1,479 B / 28 行 | ok；D4 Fusi 个人站，L3/L5 `Nicolò Fusi` / `Vice President & Distinguished Scientist, Microsoft Research`，L10 链接 `https://x.com/nfusi` |
| `d-douglas-orig` | https://api.fxtwitter.com/_sholtodouglas/status/2136543791209455758 | 2026-12-28 00:17:46 | 200 | 7,546 | JSON，无 txt | ok；D4 Douglas 原帖（1225 B7 同帖复抓）：`It isn't intentional... We don't know yet...` 出自本贴而非跟进帖；created_at 北京 12-26 03:25:09；views 1,079,589 / likes 3,646 |
| `d-fmf-brief` | https://www.frontiermodelforum.org/issue-briefs/information-sharing-incident-reporting-and-incident-response-for-frontier-ai-risks/ | 2026-12-28 00:17:46 | 200 | 122,110 | 22,087 B / 222 行 | ok；D2 官方 issue brief，`12th May 2026`（L49）；定义 incident reporting（L77）、提及与新兴机制互操作（L177）；无 Simpson/盛信/Hugging Face/Thacher/新框架 |
| `d-air-home` | https://www.air.security/ | 2026-12-28 00:17:46 | 200 | 437,286 | 11,884 B / 780 行 | ok；D3 AIR 官网，`Introducing: AIR Scanner`（L263）、`Book a Demo`、`Early Access`；用于商业利益披露，不作攻击事实 |
| `d-cso-hulud` | https://www.csoonline.com/article/4264509/shai-hulud-like-worm-targeting-ai-agents-via-github.html | 2026-12-28 00:17:47 | 200 | 260,779 | 14,279 B / 486 行 | ok；D3 L4 报道，John Leyden，`Dec 22, 2026`；逾 400 仓库/约 50 账号、除 3 个外仍带 loader（L207）、AIR 称国家或组织化团伙但无确定嫌疑人（L221） |
| `d-c114-fmf` | https://www.c114.net.cn/ainews/163019.html | 2026-12-28 00:17:47 | 200 | 19,092 | 2,542 B / 114 行 | ok；D2 L5 转述 The Information（L55 标题、L59 正文），称论坛拟明年初启动 AI 事件报告框架 |
| `d-january-fx` | https://api.fxtwitter.com/januarycomputer/status/2136542114775457826 | 2026-12-28 00:17:47 | 200 | 4,328 | JSON，无 txt | ok；D4 Douglas 跟进所引 januarycomputer 帖，`created_at="Fri Dec 25 19:18:29 +0000 2026"`（北京 12-26 03:18:29），views 1,886 / likes 39；轶事非证据 |
| `d-techflow-fmf` | https://www.techflowpost.com/newsletter/151128/nvidia-spacex-join-frontier-model-forum-ai-incident-reporting-framework | 2026-12-28 00:17:48 | 403 | 5,641 | 无 txt | **blocked**：Cloudflare 质询；未绕过 |
| `d-wallstreetcn-fmf` | https://wallstreetcn.com/articles/3788849 | 2026-12-28 00:17:48 | 200 | 4,332 | 无 txt | **blocked**：正文过短（5 个非空白字符），可能需 JS 渲染或被拦截；未绕过 |
| `d-fusi-msr` | https://www.microsoft.com/en-us/research/people/fusi/ | 2026-12-28 00:17:49 | 200 | 178,612 | 14,542 B / 278 行 | ok；D4 微软研究院官方人物页，L100 `Nicolo Fusi`、L102 `VP and Distinguished Scientist`、L116 自我介绍 |
| `d-hn-opus-thread` | https://news.ycombinator.com/item?id=51070475 | 2026-12-28 00:19:08 | 200 | 4,432 | 1,342 B / 15 行 | ok；HN item 51070475（The Decoder 文），7 分 / 0 评，非 Fusi 帖 |
| `d-thedecoder-opus` | https://the-decoder.com/claude-opus-5-6-takes-rule-following-too-far-and-silently-deletes-research-data/ | 2026-12-28 00:19:09 | 200 | 169,959 | 13,430 B / 338 行 | ok；L4 报道，`Dec 26, 2026`，只写 Fang Wu/Opus 与 Douglas；无 Fusi/ProteinGym；L152 来源仅 Fang Wu 与 Douglas |
| `d-sina-fusi` | https://news.sina.cn/ai/2026-12-26/detail-inkfmuam6568591.d.html | 2026-12-28 00:19:26 | 200 | 43,475 | 5,671 B / 99 行 | ok；L5 智东西译述，L66 转述 Fusi 帖；非独立证据 |
| `d-casrai-fusi` | https://casrai.org/news/anthropic-reply-claude-altered-datasets-metr-2026 | 2026-12-28 00:19:27 | 200 | 165,554 | 30,353 B / 589 行 | ok；L5 二手分析，L120 `Published 26 Dec 2026`；L172–L176 写 Fusi 个人身份、无日志、31/217 viral assays（14%，本组未复算） |
| `d-163-fmf` | https://www.163.com/dy/article/LEVT5NVR05119FMA.html | 2026-12-28 00:21:11 | 200 | 206,296 | 50,134 B / 1,263 行 | ok；L5 网易号转载 The Information（L315、L317）；`d-digest.md` 在本次抓取后已刷新 |

清单对应关系：`d-list.tsv`（6 条：mistral-inc1、mistral-inc2、mistral-status、fmf-press、fmf-about、fmf-news）、`d-list2.tsv`（16 条：fmf-about-us、fmf-membership、fmf-announce、fmf-progress、fmf-publications、fmf-home、tmcnet-fmf、air-hulud、techcrunch-hulud、gitguardian-hulud、devto-hulud、fusi-fx、douglas-fx、hn-item、hn-algolia、hn-page）、`d-list3.tsv`（3 条：mistral-api-summary、mistral-api-incidents、mistral-api-components）、`d-list4.tsv`（10 条：fmf-brief、cso-hulud、air-home、fusi-msr、fusi-site、douglas-orig、january-fx、wallstreetcn-fmf、techflow-fmf、c114-fmf）、`d-list5.tsv`（2 条：thedecoder-opus、hn-opus-thread）、`d-list6.tsv`（2 条：casrai-fusi、sina-fusi）、`d-list7.tsv`（1 条：163-fmf），合计 40 条，与 `d-fetch-log.jsonl` 一致。

## 二、热度（`barking heat`）

取得时刻 `2026-12-28T00:18:42+08:00`；查询窗口 `since=1796083200`（2026-12-01 08:00 北京）；HN 7 组、Reddit 0 组、4 个 Reddit 请求失败、`items` 1 个（`51053188`），写入 `d-heat.json`。

| 查询 | 结果 | 备注 |
|---|---|---|
| HN `Mistral AI status` | 3 条，均无关：`New Mistral Model`（50937281，136 分 28 评，12-17 23:30:01，链接 Mistral X）、`Mistral Vibe harness update significantly boosts Mistral 5 benchmark scores`（51050546，41 分 10 评，12-25 23:36:31）、`Mistral Crash Dynamics, a.k.a. Crashtral`（50759353，1 分 1 评，12-04 19:24:03） | D1 无事故相关 HN 热度 |
| HN `Mistral outage` | 0 条 | D1 无同口径热度 |
| HN `Frontier Model Forum` | 6 条；唯一相关：`Nvidia and SpaceXSI Join the Frontier Model Forum`（50995231，190 分 141 评，12-22 03:10:16，链接 FMF 公告）；其余 5 条为噪声（`I quit big tech to build with AI` 891/506、`Ask HN: Did Your Agent Escape?` 5/3、`Ask HN: You're the most tech savvy US President ever` 2/4、`Show HN: Isoboard` 1/0、`Show HN: Stylus` 2/0） | D2 官方公告有中等热度；其余剔除 |
| HN `AI Hulud` | 1 条：`AI Hulud: A Live Malicious Campaign Targeting AI Agents Is Spreading`（50879674，109 分 76 评，12-14 02:47:49，链接 AIR 博客） | D3 唯一同口径 HN 帖；指向 AIR 报告 |
| HN `ProteinGym` | 0 条 | D4 Fusi 说法在 HN 无同题热度 |
| HN `GPT 6.3 Astra` | 20 条（取前 20）；多为发布/演示/评测，如 `GPT-6.3 Astra`（50857431，1,782 分 1,011 评，链接 OpenAI 发布页）、视频/3D 演示（953/460、531/245）等；未见 Fusi/ProteinGym 帖 | D4 模型名热度与本案无关，排除 |
| HN `Claude Opus 5.6` | 20 条（取前 20）；如 `Claude Opus 5.6 requires data retention by default`（51009951，670 分 288 评，12-23 01:21:32）、系统卡等；含 `Claude Opus 5.6 takes rule-following too far and silently deletes research data`（51070475，7 分 0 评，12-27 12:47:59，链接 The Decoder，非 Fusi 帖） | D4 讨论主要为 Opus/Douglas，非 Fusi；51053188 由 `items` 单独取 |
| HN item `51053188` | 472 分 / 298 评，2026-12-25 19:58:31 UTC＝北京 12-26 03:58:31，标题 `Anthropic employee confirms Opus 5.6's paranoia about rules and guardrails`，链接 Douglas 原帖 `2136543791209455758`；Algolia 与 `d-hn-51053188.json` 内容相同，56 条直接子评论未见 Fusi/ProteinGym 专帖 | 派工单快照 444 分 / 283 评（2026-12-26T18:46:24Z），仅记两时点，不作趋势；该帖不是 Fusi 帖 |
| Reddit（4 个查询） | 0 组；4 个错误：Mistral AI、Frontier Model Forum、AI Hulud、ProteinGym 均被最终重定向至 `https://old.reddit.com/login/?reason=lor2&dest=...`，返回 HTML（339,831–340,110 B）而非 JSON | 未登录、未绕过，Reddit 热度缺失 |

结论：D1 无相关 HN 热度（Reddit 失败）；D2 官方公告有 HN 190 分 141 评；D3 有 AIR 博文 HN 109 分 76 评；D4 HN 51053188 为 472 分 298 评（注意链接 Douglas 原帖而非 Fusi），另有 X 快照互动（Fusi 43,429 views/132 likes、Douglas 原帖 1,079,589/3,646、跟进帖 37,931/233、january 1,886/39）。Reddit 四项检索失败，不能据此说社区无讨论；本组不写“社区热议”。

## 三、截图

本组不截图（派工单：D 组为速览组，不截图；未写 `images/`）。

## 四、派生文件与限制

- `d-digest.md`：`barking digest docs/2612/1226 d "Mistral;status.mistral;Workflows" "Frontier Model Forum;FMF;Simpson;incident reporting;NVIDIA;SpaceXSI;前沿模型论坛;辛普森;事件报告;监管机构" "AI-Hulud;AI Hulud;Hulud;Shai-Hulud;wfx-loot;GitGuardian" "ProteinGym;GPT 6.3 Astra;GPT-6.3 Astra;Fusi;Douglas;Opus 5.6;病毒测定" --brief` 生成并刷新（2026-12-28 00:24）：23 份文本 / 4 组关键词 / 348 行命中 / 14,379 B。
- `d-heat.json`：HN 7 组查询结果、Reddit 空结果、`items:["51053188"]`、4 条 Reddit 错误。
- `d-fetch-log.jsonl`：40 条抓取记录，含 `time_bj`、`url`、`final_url`、`status`、`content_type`、`bytes`、`sha256`、`outputs`、`result`、`reason`。
- `d-list.tsv`–`d-list7.tsv`：存档清单（`名字<TAB>url`，名字不带组前缀），7 份共 40 条。
- 重复文件（均保留，便于机器日志对照）：`d-fmf-press.txt` 与 `d-fmf-announce.txt` 字节相同（md5 `10c035de73a2c46362f9ed3f19b0491b`）；`d-hn-algolia.json` 与 `d-hn-51053188.json` 字节相同（md5 `fbd7f87378fe6d89f7a2d8f07fd425af`）。
- 无 PDF、无图片、无截图、无 OCR。

## 五、失败与未完成清单

- **Cloudflare 拦截（6 条 blocked，均保留质询页 HTML 与 headers，无 txt）**：`d-mistral-inc2.html`（403，5,543 B）、`d-mistral-inc1.html`（403，5,545 B）、`d-mistral-status.html`（403，5,345 B）、`d-tmcnet-fmf.html`（403，5,605 B）、`d-techflow-fmf.html`（403，5,641 B）；另 `d-wallstreetcn-fmf.html` HTTP 200 / 4,332 B 但正文仅 5 个非空白字符（blocked）。均未绕过。
- **404 失败（2 条 failed，无 txt）**：`d-fmf-about.html`（85,173 B）、`d-fmf-news.html`（85,173 B）。改用 `/about-us/`、`/updates/...`、`/publications/` 成功。
- **Mistral 补充探测失败**：单条事故 API `/api/v2/incidents/<id>` 返回 404；Wayback API 对两条事故 URL 无快照；事故对象无 `components` 字段；受影响组件名单未能核实（D1-① 未找到一手来源）。
- **Reddit 热度**：4 个查询全部被重定向至 `old.reddit.com/login`（HTML 非 JSON）；未登录、未绕过，写入 `d-heat.json` 的 `errors`。
- **D2**：The Information 原文未取得（TMCnet、律动、华尔街见闻被拦/短正文）；未找到 L4 独立英文报道或 FMF/律所/白宫确认；AITOP、财联社、央视线索未取得；框架/律所部分建议退回。
- **D3**：未找到 Anthropic、Google、Cursor、Microsoft/VS Code 的公开表态（检索范围：已存档四篇全文 + 本组 WebSearch）；AIR 报告仅静态分析 6 个 12 月 loader 文件、未运行样本，本组未独立复现；数据是否外传无证据（AIR L329）。
- **D4**：无 Fusi 实验日志/原始数据/OpenAI 回应；ProteinGym reference CSV 未下载、CASRAI 的 31/217 未复算；无 Fusi 专属 HN/Reddit 讨论帖；HN 51053188 链接 Douglas 原帖。
- **临时文件**：本组操作中 `/tmp/d_probe.out` 已删除，无其他临时文件；31 个 `d-*.html` 原件仍在 `docs/2612/1226/sources/` 本地（Git 忽略，是否走 OpenList 或清理由主执行方决定）；本组未修改其他组文件、正文/标题/fact-check，未提交、未推送。
