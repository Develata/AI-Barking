# a 组取证索引（barking digest，2026-12-29T21:58:26+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| claude-support-fraud-test | ok | `a-claude-support-fraud-test.txt`（10 KB） | https://support.claude.com/en/articles/19289096-removing-a-fraud-prevention-test-from-claude |
| fx-addy-2137276318526148657 | ok | — | https://api.fxtwitter.com/addyosmani/status/2137276318526148657 |
| liteloadercc-conclusions | ok | `a-liteloadercc-conclusions.txt`（22 KB） | https://raw.githubusercontent.com/LiteLoaderCC/LiteloaderCC/main/docs/device-check-umber-finch-conclusions.md |
| risk-report-readme-en | ok | `a-risk-report-readme-en.txt`（34 KB） | https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/README.en.md |
| risk-report-tree | ok | — | https://api.github.com/repos/LiteLoaderCC/claude-risk-control-report/git/trees/main?recursive=1 |
| risk-report-repo-api | ok | — | https://api.github.com/repos/LiteLoaderCC/claude-risk-control-report |
| risk-report-readme | ok | `a-risk-report-readme.txt`（44 KB） | https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/README.md |
| fx-wildvariable-2137028909870858703 | ok | — | https://api.fxtwitter.com/WildVariable01/status/2137028909870858703 |
| hn-item-51097445 | ok | — | https://hacker-news.firebaseio.com/v0/item/51097445.json |
| hn-page-51097445 | ok | `a-hn-page-51097445.txt`（321 KB） | https://news.ycombinator.com/item?id=51097445 |
| aihot-news-home | ok | `a-aihot-news-home.txt`（20 KB） | https://aihot.news/ |
| aihot-virxact-home | failed：首次失败（请求失败：连接失败），已重试；未取得响应：请求失败：连接失败（已重试 1 次） | — | https://aihot.virxact.com/ |
| aihot-story-31782d44 | ok | `a-aihot-story-31782d44.txt`（3 KB） | https://aihot.news/story/31782d44-e2cc-46b1-9d47-55369435914c |
| aihot-story-66cbd83d | ok | `a-aihot-story-66cbd83d.txt`（6 KB） | https://aihot.news/story/66cbd83d-3929-4340-a0e4-9c3e5091a1f2 |
| aihot-item-kwz3hh43554 | ok | `a-aihot-item-kwz3hh43554.txt`（6 KB） | https://aihot.news/items/kwz3hh43554ffd6dieom9wro6 |
| aihot-item-fwwd3r7iy5 | ok | `a-aihot-item-fwwd3r7iy5.txt`（2 KB） | https://aihot.news/items/fwwd3r7iy5rssfny87gn9cblp |
| aihot-item-v2mf6hb2b6l | ok | `a-aihot-item-v2mf6hb2b6l.txt`（6 KB） | https://aihot.news/items/v2mf6hb2b6l1463si8x8vmzw5 |
| aihot-hot | ok | `a-aihot-hot.txt`（8 KB） | https://aihot.news/hot |
| fx-addy-2137717905844519226 | ok | — | https://api.fxtwitter.com/addyosmani/status/2137717905844519226 |
| aihot-item-k8hn8oclherk | ok | `a-aihot-item-k8hn8oclherk.txt`（4 KB） | https://aihot.news/items/k8hn8oclherk5nylat44sszat |
| fx-addy-2137782466043654191 | ok | — | https://api.fxtwitter.com/addyosmani/status/2137782466043654191 |
| hn-item-51080837 | ok | — | https://hacker-news.firebaseio.com/v0/item/51080837.json |
| hn-item-51093851 | ok | — | https://hacker-news.firebaseio.com/v0/item/51093851.json |
| fx-addy-2137628884996886744 | ok | — | https://api.fxtwitter.com/addyosmani/status/2137628884996886744 |
| claude-support-install-desktop | ok | `a-claude-support-install-desktop.txt`（14 KB） | https://support.claude.com/en/articles/10065433-install-claude-desktop |
| risk-report-evidence-readme | ok | `a-risk-report-evidence-readme.txt`（9 KB） | https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/README.md |
| hn-page-51080837 | ok | `a-hn-page-51080837.txt`（429 KB） | https://news.ycombinator.com/item?id=51080837 |
| risk-report-asks | ok | `a-risk-report-asks.txt`（8 KB） | https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/20.3155.1/asks.txt |
| claude-desktop-updates-doc | ok | `a-claude-desktop-updates-doc.txt`（75 KB） | https://claude.com/docs/third-party/claude-desktop/updates |
| risk-report-summary | ok | `a-risk-report-summary.txt`（3 KB） | https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/20.3155.1/summary.json |
| claude-support-release-notes | ok | `a-claude-support-release-notes.txt`（21 KB） | https://support.claude.com/en/articles/12138966-release-notes |
| risk-report-verification | ok | `a-risk-report-verification.txt`（8 KB） | https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/20.3155.2/verification.json |
| risk-report-sha256 | ok | `a-risk-report-sha256.txt`（2 KB） | https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/evidence/umber-finch/SHA256SUMS |
| n163-spyware | ok | `a-n163-spyware.txt`（34 KB） | https://www.163.com/dy/article/LFA8CKPI05198NMR.html |
| qq-136 | ok | `a-qq-136.txt`（8 KB） | https://news.qq.com/rain/a/20261229A0CU9800 |
| ithome-1228-1048431 | ok | `a-ithome-1228-1048431.txt`（8 KB） | https://www.ithome.com/1/048/431.htm |
| ithome-1229-1049283 | ok | `a-ithome-1229-1049283.txt`（8 KB） | https://www.ithome.com/html/it/1049283.htm |
| verge-umber | ok | `a-verge-umber.txt`（15 KB） | https://www.theverge.com/ai-artificial-intelligence/1063167/anthropic-claude-umber-finch-module-device-scanner |
| n163-metadata | ok | `a-n163-metadata.txt`（8 KB） | https://m.163.com/dy/article/LFB6QVQV05118UGF.html |
| register-metadata | ok | `a-register-metadata.txt`（21 KB） | https://www.theregister.com/security/2026/12/28/anthropic-under-fire-for-hoovering-up-metadata-on-claude-users/5318502 |
| cto-trojan | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://www.51cto.com/article/865313.html |
| neowin-checks | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.neowin.net/news/claude-desktop-quietly-ran-hidden-system-checks-on-users-pcs/ |
| twn-device-check | ok | `a-twn-device-check.txt`（18 KB） | https://thenextweb.com/news/claude-desktop-hidden-device-check-umber-finch-anthropic |
| huxiu-spyware | failed：未取得响应：读取响应失败：超时（预算不足，未重试） | — | https://m.huxiu.com/article/4917985.html |
| hn-item-51097445-2158 | ok | — | https://hacker-news.firebaseio.com/v0/item/51097445.json |
| xnhy-153 | ok | `a-xnhy-153.txt`（40 KB） | https://www.163.com/dy/article/LF8KMBKI0511ABV6.html |
| hn-item-51093851-2158 | ok | — | https://hacker-news.firebaseio.com/v0/item/51093851.json |
| symbolic-spyware | ok | `a-symbolic-spyware.txt`（56 KB） | https://symbolic.software/blog/2026-12-29-umber-finch/ |
| qbit-trojan | ok | `a-qbit-trojan.txt`（7 KB） | https://k.sina.cn/article_6105753431_16bee675701901fbij.html |
| hn-item-51080837-2158 | ok | — | https://hacker-news.firebaseio.com/v0/item/51080837.json |

热度：`docs/2612/1230/sources/a-heat.json`

## 命中

### 「Umber Finch」（别名：fraud prevention test、broader than the test required、Addy Osmani、LiteLoaderCC）

- `a-aihot-hot.txt`（3 处）
  - 41：Anthropic 工程师 Addy Osmani 证实，Claude Desktop 内置的隐藏设备检测模块“Umber Finch”是针对部分账号的反滥用测试，用于识别账号农场和违规转售访问权限，目前测试已关闭；Anthropic 随后发布支持文档，…
  - 45：最新进展Anthropic 移除 Claude Desktop 中静默扫描设备的 Umber Finch 模块
  - 98：Anthropic 的 Addy Osmani 就 Claude 应用中的系统指纹检测致歉，承认代码范围超出必要且缺乏透明度。该反欺诈设备检测现已对所有人关闭，公司称…
- `a-aihot-item-fwwd3r7iy5.txt`（3 处）
  - 31：Addy Osmani
  - 42：Addy Osmani·2026-12-29 09:10AI 评分27
  - 51：来源：Addy Osmani [https://x.com/addyosmani/status/2137717905844519226] · x.c…
- `a-aihot-item-k8hn8oclherk.txt`（6 处，列前 3）
  - 25：Addy Osmani
  - 31：Addy Osmani
  - 42：Addy Osmani· @addyosmani · X·2026-12-29 13:27AI 评分62
- `a-aihot-item-kwz3hh43554.txt`（5 处，列前 3）
  - 48：…cs/anthropic] 工程师 Addy Osmani 证实，Claude Desktop 内置的隐藏设备检测模块“Umber Finch”是针对部分账号的反滥用测试，用于识别账号农场和违规转售访问权限，未读取聊天记录，目前测试已关闭。研究人员发现该模块会查…
  - 58：…me.com/] 12 月 28 日消息，针对社区曝光的 Claude Desktop 桌面客户端内置隐藏设备检测模块“Umber Finch”一事，Anthropic 旗下 Claude Code 团队工程师 Addy Osmani 于协调世界时（UTC）12…
  - 60：Addy Osmani 在回应中写道：“这是对部分 Claude Desktop 账号进行的一项测试，目的是帮助我们识别账号农场以及违反我们政…
- `a-aihot-item-v2mf6hb2b6l.txt`（9 处，列前 3）
  - 1：Anthropic 移除 Claude Desktop 中静默扫描设备的 Umber Finch 模块 · AIHOT
  - 25：Anthropic 移除 Claude Desktop 中静默扫描设备的 Umber Finch 模块
  - 44：Anthropic 移除 Claude Desktop 中静默扫描设备的 Umber Finch 模块
- `a-aihot-news-home.txt`（4 处，列前 3）
  - 307：Addy Osmani@addyosmani· 14:25精选AI 评分7777
  - 309：Addy Osmani 提出，发现智能体出错时让它 shift left，把检查尽量前移到错误最早可被捕获的环节。例如智能体漏写权限检查时，让…
  - 338：Addy Osmani@addyosmani· 15:19精选AI 评分7171
- `a-aihot-story-31782d44.txt`（4 处，列前 3）
  - 41：Anthropic [/topics/anthropic] 的 Addy Osmani 就 Claude 应用中的系统指纹检测致歉，承认代码范围超出必要且缺乏透明度。该反欺诈设备检测现已对所有人关闭，公司称…
  - 43：摘自 Addy Osmani
  - 56：Addy Osmani
- `a-aihot-story-66cbd83d.txt`（9 处，列前 3）
  - 39：…cs/anthropic] 工程师 Addy Osmani 证实，Claude Desktop 内置的隐藏设备检测模块“Umber Finch”是针对部分账号的反滥用测试，用于识别账号农场和违规转售访问权限，目前测试已关闭；Anthropic 随后发布支持文档，…
  - 46：Anthropic 移除 Claude Desktop 中静默扫描设备的 Umber Finch 模块 [/items/v2mf6hb2b6l1463si8x8vmzw5]
  - 56：Addy Osmani：Claude 桌面端移除反欺诈测试
- `a-claude-support-fraud-test.txt`（6 处，列前 3）
  - 1：Removing a fraud prevention test from Claude | Claude Help Center
  - 44：…ude.com/en/collections/4078534-privacy-and-legal]Removing a fraud prevention test from Claude
  - 46：Removing a fraud prevention test from Claude
- `a-claude-support-install-desktop.txt`（1 处）
  - 294：Removing a fraud prevention test from Claude [https://support.claude.com/en/articles/1928909…
- `a-hn-page-51080837.txt`（10 处，列前 3）
  - 910：Addy Osmani
  - 1328：English write-up: https://github.com/LiteLoaderCC/claude-risk-control-report/b... [https://github.com/LiteLoa…
  - 1329：…ranslated it's arguably easier to read): https://github.com/LiteLoaderCC/LiteloaderCC/blob/main/docs/... [https://github.com/LiteLoa…
- `a-hn-page-51097445.txt`（11 处，列前 3）
  - 1：Removing a fraud prevention test from Claude | Hacker News
  - 5：…ote?id=51097445&how=up&goto=item%3Fid%3D51097445]Removing a fraud prevention test from Claude [https://support.claude.com/en/articles/1928909…
  - 42：> to remove a recent fraud prevention test we ran across fewer than 10% of Free, Pro, Max, and Ultra a…
- `a-ithome-1228-1048431.txt`（4 处，列前 3）
  - 80：…me.com/] 12 月 28 日消息，针对社区曝光的 Claude Desktop 桌面客户端内置隐藏设备检测模块“Umber Finch”一事，Anthropic 旗下 Claude Code 团队工程师 Addy Osmani 于协调世界时（UTC）12…
  - 82：Addy Osmani 在回应中写道：“这是对部分 Claude Desktop 账号进行的一项测试，目的是帮助我们识别账号农场以及违反我们政…
  - 84：此次争议源于开源项目 LiteLoaderCC 在 GitHub 发布的技术拆解报告，以及 X 用户 @WildVariable01 于 12 月 27 日的披露。研…
- `a-liteloadercc-conclusions.txt`（4 处，列前 3）
  - 233：对 LiteLoaderCC：它通过修改 `app.asar` 和 `claude.exe` 加载 JS，不属于上面点名的工具。在这次的内存中也没有…
  - 245：…生 `ask` 的某个单字母命令或未走到的分支另有检查；而且程序确实会检查注入与 Hook 特征（见 7.1）。因此对 LiteLoaderCC 是否会被识别仍应回答“不能确定”。
  - 308：- 原始抓包日志（**不入库**）：`%APPDATA%\LiteLoaderCC\plugins\network-inspector\logs\2026-12-25.jsonl`，约 47 MB，含全…
- `a-n163-metadata.txt`（3 处）
  - 29：…ropic 就其一项数据采集行为引发的争议作出回应。有开发者发现，Claude Desktop 客户端中内置了一个名为“Umber Finch”的模块，用于检查设备信息，此事在社区引发广泛关注。
  - 33：随后，发现该问题的 GitHub 仓库开发者确认，Umber Finch 已从最新版本的 Windows 和 macOS 版 Claude Desktop 中移除。他们在一份译自中文的帖子中写…
  - 43：…之际，美国政府正着手限制中国模型厂商对美国大语言模型的未经授权蒸馏，并限制中国在海外获取先进 AI 算力资源。尚不清楚 Umber Finch 是否与此有关。不过，Anthropic 首席执行官达里奥·阿莫代伊一直公开表示，中国不应通过蒸馏从 Anthropic…
- `a-n163-spyware.txt`（9 处，列前 3）
  - 277：据彭博社报道，该模块代号“Umber Finch”，藏于Claude Desktop的加密文件中，由开发者项目LiteLoaderCC拆解后发现。Anthropic员工…
  - 279：据LiteLoaderCC记录，Anthropic于12月28日11:03上传新版20.3155.2，Windows与macOS版的umber-f…
  - 281：从硬件指纹到代理特征，隐藏扫描器“Umber Finch”收集了什么？
- `a-qbit-trojan.txt`（7 处，列前 3）
  - 44：Claude Code团队成员Addy Osmani紧急出面解释：别慌别慌，我们只是想抓住倒卖Claude账号的人。
  - 50：给大家划个重点啊，虽然Addy Osmani说他们把权限关了，但你要不删Claude Desktop，那这玩意儿就还在你电脑里。
  - 60：直接在Windows版Claude Desktop的安装目录中，发现了一个隐藏的名为Umber Finch的二进制文件。
- `a-qq-136.txt`（9 处，列前 3）
  - 21：日前，有网友在分析 Claude Desktop 时，发现了一个名为 Umber Finch 的隐藏模块。进一步调查发现，这个模块能够检查用户电脑的多项设备信息，并生成一份包含 136 个字段的报告。
  - 23：更引人关注的是，Anthropic Claude Code 团队成员 Addy Osmani 随后亲自回应，承认公司曾针对部分 Claude Desktop 账号进行相关测试，目的是识别批量账号和违规转售行为。他…
  - 31：事情起因于一位 X 用户 @WildVariable01 在分析软件时，发现了一个名为 Umber Finch 的隐藏模块。
- `a-register-metadata.txt`（6 处，列前 3）
  - 245：…3] highlighted reports of a device inspection module called Umber Finch in Claude Desktop and a separate data collection mechanism …
  - 269：The post also linked to a GitHub repo [https://github.com/LiteLoaderCC/LiteloaderCC] detailing the findings.
  - 271：In response to the post, Addy Osmani, a member of Anthropic's technical staff who works on Claud…
- `a-risk-report-evidence-readme.txt`（3 处）
  - 108：- [umber-finch 全流程分析报告](https://github.com/LiteLoaderCC/LiteloaderCC/blob/main/docs/device-check-umber-finch-conclu…
  - 109：- [桌面端风控/检测逻辑静态分析](https://github.com/LiteLoaderCC/LiteloaderCC/blob/main/docs/claude-desktop-risk-control.md)
  - 110：- [LiteLoaderCC](https://github.com/LiteLoaderCC/LiteloaderCC)
- `a-risk-report-readme-en.txt`（11 处，列前 3）
  - 133：…ted path.** But injection/hook detection is real, so "would LiteLoaderCC be recognized?" stays honestly **unknown**. No `liteloader`…
  - 346：…de Desktop risk-control static analysis](https://github.com/LiteLoaderCC/LiteloaderCC/blob/main/docs/claude-desktop-risk-control.md)
  - 347：…ort (Chinese): [umber-finch conclusions](https://github.com/LiteLoaderCC/LiteloaderCC/blob/main/docs/device-check-umber-finch-conclu…
- `a-risk-report-readme.txt`（12 处，列前 3）
  - 147：…在本次测试路径中看到显式的 Authenticode/应用签名校验。** 但程序确实会查注入和 Hook 特征——因此“LiteLoaderCC 会不会被识别”这个问题，诚实的回答只能是：**不知道**。我们没在本次执行路径里搜到 `liteloader` 或 `…
  - 431：这次调查的所有细节、证据偏移和复现记录都整理在 LiteLoaderCC 的公开文档里：
  - 433：… 桌面端全局分析：[Claude Desktop 客户端风控/检测逻辑静态分析](https://github.com/LiteLoaderCC/LiteloaderCC/blob/main/docs/claude-desktop-risk-control.md)
- `a-symbolic-spyware.txt`（7 处，列前 3）
  - 1：An Interactive Capability Map of Umber Finch, Claude's Spyware
  - 30：An Interactive Capability Map of Umber Finch, Claude’s Spyware
  - 48：Umber Finch interactive capability map
- `a-twn-device-check.txt`（5 处，列前 3）
  - 104：…idden check collected and how many accounts it reached, and Addy Osmani has apologised. We have added both, plus the news that Clau…
  - 106：Addy Osmani, who works on Claude Code at Anthropic, has apologised on X…
  - 112：The page says the code “was broader than the test required”, and could have reached data that Anthropic did not collec…
- `a-verge-umber.txt`（5 处，列前 3）
  - 244：The undocumented “Umber Finch” module was collecting information about users’ computers w…
  - 246：The undocumented “Umber Finch” module was collecting information about users’ computers w…
  - 274：…_on_the_intrusive_claude_desktop_scanner/] The undisclosed “Umber Finch” module [https://github.com/LiteLoaderCC/LiteloaderCC/blob/…
- `a-xnhy-153.txt`（5 处，列前 3）
  - 279：帖子称该客户端内置名为 Umber Finch 的设备检查模块，Windows 版离线测试发起 153次 查询，生成 136个 字段的报告。
  - 281：…（Beff）喊话：「赶紧把 Claude 从你们的系统里清出去。」153 和 136 这两个数出自 GitHub 项目 LiteLoaderCC 的逆向报告，并非官方披露，陪你写代码的软件查这么细干什么？
  - 283：…定的 26 个检查项，另一次离线运行发起了 153 次系统查询，生成的报告含 136 个字段（来源：GitHub 项目 LiteLoaderCC 逆向报告，新智元但以理制图）

### 「10 percent」（别名：20.3155.2、20.9373.0、19.39161.8、153、136、26、637、436、196、208）

- `a-aihot-hot.txt`（10 处，列前 3）
  - 21：…ian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 43：…TPM、代理设置及 Frida 等调试工具，并统计 5 秒内按键与鼠标事件次数，但不记录具体内容；有用户测试称其运行了 153 条系统查询，生成含 136 个字段的报告。Osmani 称该模块未读取聊天记录，若未来正式纳入滥用防范机制，会进一步公…
  - 47：+26The Verge：AI、Rohan Paul 等 5 个来源·31 位参与者
- `a-aihot-item-fwwd3r7iy5.txt`（7 处，列前 3）
  - 21：…ian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 36：2026-12-29 09:10
  - 39：打开原文 [https://x.com/addyosmani/status/2137717905844519226]
- `a-aihot-item-k8hn8oclherk.txt`（8 处，列前 3）
  - 21：…ian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 36：2026-12-29 13:27
  - 39：在 X 查看原推 [https://x.com/addyosmani/status/2137782466043654191]
- `a-aihot-item-kwz3hh43554.txt`（7 处，列前 3）
  - 21：…ian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 36：2026-12-28 14:39
  - 42：IT之家·人工智能·2026-12-28 14:39AI 评分75
- `a-aihot-item-v2mf6hb2b6l.txt`（7 处，列前 3）
  - 21：…ian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 36：2026-12-29 19:11
  - 42：The Verge：AI· Jess Weatherbed·2026-12-29 19:11AI 评分75
- `a-aihot-news-home.txt`（10 处，列前 3）
  - 21：…ian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 38：1Anthropic 回应 Claude Desktop 隐藏检测模块并已移除+26188 热度 [/story/66cbd83d-3929-4340-a0e4-9c3e5091a1f2]
  - 40：…dex 预览版支持 iPhone 和 iPad 应用开发+16122 热度 [/story/fb54a736-84a5-436a-a166-2e03ad162f40]
- `a-aihot-story-31782d44.txt`（1 处）
  - 21：…ian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
- `a-aihot-story-66cbd83d.txt`（6 处，列前 3）
  - 21：…ian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 41：…TPM、代理设置及 Frida 等调试工具，并统计 5 秒内按键与鼠标事件次数，但不记录具体内容；有用户测试称其运行了 153 条系统查询，生成含 136 个字段的报告。Osmani 称该模块未读取聊天记录，若未来正式纳入滥用防范机制，会进一步公…
  - 72：…模块在 12 月 15 日至 27 日间对不到 10% 的 Free、Pro、Max 和 Ultra 账户运行，执行了 153 次原生系统查询并生成含 136 个数据字段的报告。
- `a-claude-desktop-updates-doc.txt`（2 处）
  - 424：…dn.com/claude-ai/1fyDNLAICe3KG6rB/logo/light.svg?fit=max\u0026auto=format\u0026n=1fyDNLAICe3KG6rB\u0026q=85\u0026s=e870c19…
  - 425：…o to the `,_jsx(_components.strong,{children:`Telemetry \u0026 updates`}),` page, and set the `,_jsx(_components.strong,{c…
- `a-claude-support-fraud-test.txt`（6 处，列前 3）
  - 22：Claude Cowork [https://support.claude.com/en/collections/19667525-claude-cowork]
  - 32：Connectors [https://support.claude.com/en/collections/15399129-connectors]
  - 36：…e for Education [https://support.claude.com/en/collections/12630177-claude-for-education]
- `a-claude-support-install-desktop.txt`（6 处，列前 3）
  - 22：Claude Cowork [https://support.claude.com/en/collections/19667525-claude-cowork]
  - 32：Connectors [https://support.claude.com/en/collections/15399129-connectors]
  - 36：…e for Education [https://support.claude.com/en/collections/12630177-claude-for-education]
- `a-claude-support-release-notes.txt`（27 处，列前 3）
  - 299：Dec 22, 2026
  - 301：Dec 22, 2026
  - 308：Dec 21, 2026
- `a-hn-page-51080837.txt`（532 处，列前 3）
  - 5：…e Desktop [https://twitter.com/addyosmani/status/2137276318526148657] (twitter.com/addyosmani [from?site=twitter.com/addyo…
  - 11：[vote?id=51081269&how=up&goto=item%3Fid%3D51080837#51081269]
  - 12：… [user?id=tekacs] 1 day ago [item?id=51081269] | next [#51081369] [–] [javascript:void(0)]
- `a-hn-page-51097445.txt`（151 处，列前 3）
  - 138：[vote?id=51102668&how=up&goto=item%3Fid%3D51097445#51102668]
  - 139：timeandcat [user?id=timeandcat] 1 hour ago [item?id=51102668] | root [#51101178] | parent [#51102063] | next [#5110241…
  - 144：reply [reply?id=51102668&goto=item%3Fid%3D51097445%2351102668]
- `a-ithome-1228-1048431.txt`（3 处）
  - 70：2026/12/28 14:39:58
  - 84：…}/device_check_token 接口发送 POST 请求，服务端返回的 JSON 数据中包含 64 位挑战值、26 项待检查字段清单，以及一段 Base64URL 编码的 670 字节授权数据（grant），其前 32 字节被用作 A…
  - 86：…注意到，研究人员在未发送个人账号数据的离线测试环境中运行该解密模块后，Windows 20.3155.1 版本共执行了 153 次本地系统查询，生成一份包含 136 个字段、大小 8,291 字节的报告，检测范围涵盖硬件唯一标识、TPM 与安全启…
- `a-ithome-1229-1049283.txt`（3 处）
  - 70：2026/12/29 17:45:00
  - 82：Anthropic 称此次测试于 2026 年 12 月 15 日至 27 日运行，仅覆盖使用 Claude Desktop 的不到 10% 的 Free、Pro…
  - 96：桌面端方面，Anthropic 已通过 Claude Desktop 稳定版 20.3155.2 移除相关代码；使用最新（latest）更新渠道的用户需要升级至 20.9373.0 或更高版本，而分批（stagger…
- `a-liteloadercc-conclusions.txt`（22 处，列前 3）
  - 3：> 整理日期：2026-12-25
  - 6：> 更正（2026-12-25）：重新核对离线运行的记录后，修正了输出长度的含义、136 个字段的适用范围、代理识别方式、`NtQueryInformationProcess` 的用途和 descriptor…
  - 13：4. 2026-12-25 晚在 Windows `20.3155.1` 上完成了有效的 1p 抓包：`network-inspect…
- `a-n163-metadata.txt`（2 处）
  - 20：2026-12-29 17:35
  - 33：…OS 版 Claude Desktop 中移除。他们在一份译自中文的帖子中写道：“已确认：Claude Desktop 20.3155.2 的 Windows 和 macOS 版本不再包含 Umber Finch 设备检查模块。官方安装包中已不再含有 umb…
- `a-n163-spyware.txt`（51 处，列前 3）
  - 253：2026-12-29 08:43:03 来源: 华尔街见闻官方 [https://www.163.com/dy/media/T1…
  - 279：据LiteLoaderCC记录，Anthropic于12月28日11:03上传新版20.3155.2，Windows与macOS版的umber-finch.bin及相关代码均已消失，Linux版同样未见。官方更新日志停在…
  - 285：据X平台用户披露的离线测试结果，该模块在Windows版上执行了153次系统查询，生成含136个字段的报告。采集项覆盖地理位置与语言、设备唯一标识、硬件信息、网络与代理、用户操作行为、系统安…
- `a-qbit-trojan.txt`（4 处，列前 3）
  - 3：[https://sina.cn?vt=4&pos=11&cid=56264]
  - 38：X用户@WildVariable在Windows版离线测试中发现，这个模块执行了153次系统查询，生成了一份包含136个字段的报告。
  - 138：好一点的消息是，根据最新调查报告，Claude Desktop最新稳定版20.3155.2的Windows和macOS安装包中，相关模块及调用代码已被移除。
- `a-qq-136.txt`（8 处，列前 3）
  - 1：136项设备信息被扒，Claude被曝偷偷扫描用户电脑，Anthropic员工回应：已紧急关闭！_腾讯新闻
  - 3：136项设备信息被扒，Claude被曝偷偷扫描用户电脑，Anthropic员工回应：已紧急关闭！
  - 7：2026-12-29 18:20发布于北京
- `a-register-metadata.txt`（69 处，列前 3）
  - 85：SC 26 [/special_features/sc26]
  - 87：Supercomputing Month 2026 [/special_features/supercomputing_month_2026]
  - 89：Nvidia GTC Berlin 2026 [/special_features/nvidia_gtc_berlin_2026]
- `a-risk-report-asks.txt`（2 处）
  - 87：f|ntdll|NtQuerySystemInformation|196,b0,4,0|4|4
  - 108：t|cfgmgr32|CM_Get_Device_Interface_ListW|x541e6372a478d011bcf700aa00b7b32a|2703424|2703428|0
- `a-risk-report-evidence-readme.txt`（12 处，列前 3）
  - 5：> **后续更新（2026-12-28）：** 最新稳定版 **20.3155.2**（macOS arm64 与 Windows x64）已经移除了 `umber-finch`。我们复核了官方 mac…
  - 17：├─ 20.3155.2/
  - 27：│ └─ asks.txt # 离线执行时记录的 153 条原生查询（不含返回值）
- `a-risk-report-readme-en.txt`（22 处，列前 3）
  - 18：> **Update (2026-12-28): the latest stable release, `20.3155.2`, has removed `umber-finch`.**
  - 20：> We checked both official packages of `20.3155.2` byte by byte: macOS arm64 (DMG 279,048,383 bytes) and Wind…
  - 28：…, and user names. (Update: this module is gone from stable `20.3155.2`; see the note above.)
- `a-risk-report-readme.txt`（22 处，列前 3）
  - 18：> **后续更新（2026-12-28）：最新稳定版 `20.3155.2` 已经移除了 `umber-finch`。**
  - 20：…Windows x64（Squirrel 安装包 283,837,600 字节，内含 `AnthropicClaude-20.3155.2-full.nupkg`）的 `20.3155.2` 逐字节复核：两个平台的 `resources/` 下都不再有 `u…
  - 30：…boxie 等）、代理、hosts 改写、TPM、安全启动、监听端口、会话和用户名。（后续更新：该模块已在最新稳定版 `20.3155.2` 中移除，见文首。）
- `a-risk-report-sha256.txt`（2 处）
  - 4：141b6234bb2e3268fba32ae5892e7c3b7ad53dddcb2d2e624c09720002818429 19.39161.…
  - 13：…16793153ca54e388777b549ccb9fb14320b0cedf76de0cbab1d6cb11b5 20.3155.2/verification.json
- `a-risk-report-verification.txt`（11 处，列前 3）
  - 2："version": "20.3155.2",
  - 3："verifiedOn": "2026-12-28",
  - 8：…dmgUrl": "https://downloads.claude.ai/releases/darwin/arm64/20.3155.2/Claude-1847149e60d3b83cb48e04053a2fc80581d4eea5.dmg",
- `a-symbolic-spyware.txt`（26 处，列前 3）
  - 27：Watch our 2026 year in review
  - 34：December 29, 2026
  - 1074：e1367d21
- `a-twn-device-check.txt`（26 处，列前 3）
  - 84：December 28, 2026 - 9:24 am GMT
  - 86：Updated December 28, 2026 - 3:19 pm GMT
  - 88：…-device-check-umber-finch-anthropic%3Futm_source%3Dfacebook%26utm_medium%3Dshare%26utm_campaign%3Darticle-share-button&p[t…
- `a-verge-umber.txt`（11 处，列前 3）
  - 258：Dec 29, 2026, 11:11 AM UTC
  - 274：…ni/status/2137276318526148657], who found that it performed 153 native system queries about his PC and generated a report c…
  - 276：…t ran between December 15th and December 27th on fewer than 10 percent of Free, Pro, Max, and Ultra accounts. The company said the…
- `a-xnhy-153.txt`（86 处，列前 3）
  - 1：Claude查电脑153次，工程师承认：抓倒卖账号的测试已关|插件|代码|服务器|命令提示符_网易订阅
  - 251：Claude查电脑153次，工程师承认：抓倒卖账号的测试已关
  - 253：2026-12-28 17:39:32 来源: 新智元 [https://www.163.com/dy/media/T14725…
