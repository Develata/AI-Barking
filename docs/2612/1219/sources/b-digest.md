# b 组取证索引（barking digest，2026-12-20T23:43:10+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| mitnc-readme | ok | `b-mitnc-readme.txt`（5 KB） | https://raw.githubusercontent.com/the-shop/mitnc/main/README.md |
| osi-osd | blocked：HTTP/1.1 403 Forbidden | — | https://opensource.org/osd |
| mitnc-license | ok | `b-mitnc-license.txt`（6 KB） | https://raw.githubusercontent.com/the-shop/mitnc/main/LICENSE |
| mitnc-repo | ok | `b-mitnc-repo.txt`（12 KB） | https://github.com/the-shop/mitnc |
| mitnc-api | ok | — | https://api.github.com/repos/the-shop/mitnc |
| mitnc-contents | ok | — | https://api.github.com/repos/the-shop/mitnc/contents |
| mitnc-commits | ok | — | https://api.github.com/repos/the-shop/mitnc/commits?per_page=50 |
| hn-50966598-web | ok | `b-hn-50966598-web.txt`（253 KB） | https://news.ycombinator.com/item?id=50966598 |
| hn-50966598 | ok | — | https://hn.algolia.com/api/v1/items/50966598 |
| hn-50968353-web | ok | `b-hn-50968353-web.txt`（298 KB） | https://news.ycombinator.com/item?id=50968353 |
| anthropic-fable-bio | ok | `b-anthropic-fable-bio.txt`（11 KB） | https://www.anthropic.com/news/improving-fable-5-s-biology-safeguards |
| anthropic-opus55 | ok | `b-anthropic-opus55.txt`（40 KB） | https://www.anthropic.com/claude-opus-5-5 |
| claude-support-opus55 | ok | `b-claude-support-opus55.txt`（13 KB） | https://support.claude.com/en/articles/16049681-why-claude-switched-models-in-your-conversation-with-opus-5-or-opus-5-5 |
| cn-sohu-1 | ok | `b-cn-sohu-1.txt`（6 KB） | https://m.sohu.com/a/1117436201_129720 |
| cn-163-1 | ok | `b-cn-163-1.txt`（40 KB） | https://www.163.com/dy/article/LEK6GKKH0511AQHO.html |
| claude-support-fable | ok | `b-claude-support-fable.txt`（14 KB） | https://support.claude.com/en/articles/15363606-why-claude-switched-models-in-your-conversation-with-fable-models |
| cn-sohu-2 | ok | `b-cn-sohu-2.txt`（2 KB） | https://m.sohu.com/a/1117381911_114760 |
| en-mlq | blocked：HTTP/1.1 403 Forbidden | — | https://mlq.ai/news/developers-publish-mit-no-claude-license-after-anthropic-research-block/ |
| cn-sina-1 | ok | `b-cn-sina-1.txt`（13 KB） | https://t.cj.sina.cn/articles/view/7879923942/1d5ae18e602002jcqi |
| en-aiweekly | ok | `b-en-aiweekly.txt`（6 KB） | https://aiweekly.co/alerts/the-shop-ships-mitnc-license-barring-anthropic-from-mit-rights |
| cn-36kr | blocked：正文过短（54 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://www.36kr.com/newsflashes/4120226075627525 |
| en-explainx | failed：未取得响应：请求失败：超时（预算不足，未重试） | — | https://explainx.ai/blog/mit-no-claude-license-mitnc-anthropic-excluded-github-hacker-news-december-2026 |
| cc-issue-103049-comments | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/103049/comments |
| cc-issue-103049 | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/103049 |
| cn-panews | ok | `b-cn-panews.txt`（7 KB） | https://www.panewslab.com/zh/articles/01a2930d-1cde-708c-8400-8c88b40e8501 |
| cc-issue-93533-comments | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/93533/comments |
| cc-issue-93533 | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/93533 |
| claude-support-science | ok | `b-claude-support-science.txt`（5 KB） | https://support.claude.com/en/articles/16563838-get-started-with-claude-science |
| cn-menews | blocked：正文过短（23 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://www.me.news/contents/338967 |
| osi-osd-wayback | ok | `b-osi-osd-wayback.txt`（12 KB） | https://web.archive.org/web/20260101000000/https://opensource.org/osd |
| anthropic-lsvp | ok：首次失败（请求失败：连接失败），已重试 | `b-anthropic-lsvp.txt`（11 KB） | https://www.anthropic.com/news/life-sciences-verification-program |
| anthropic-expanding-safeguards | ok：首次失败（请求失败：连接失败），已重试 | `b-anthropic-expanding-safeguards.txt`（13 KB） | https://www.anthropic.com/news/expanding-safeguards-ai-research |
| claude-docs-refusals | ok：首次失败（请求失败：连接失败），已重试 | `b-claude-docs-refusals.txt`（91 KB） | https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback |
| mitnc-issues | ok | — | https://api.github.com/repos/the-shop/mitnc/issues?per_page=20 |
| mitnc-org | ok | — | https://api.github.com/users/the-shop |
| mitnc-pulls | ok | — | https://api.github.com/repos/the-shop/mitnc/pulls?state=all&per_page=30 |
| eurlex-dsm-2019-790 | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32019L0790 |
| gh-search-mitnc | ok | — | https://api.github.com/search/repositories?q=LicenseRef-MITNC-1.0+in:readme,description&per_page=5 |
| mitnc-pr4 | ok | — | https://api.github.com/repos/the-shop/mitnc/pulls/4 |
| gh-search-llmasm | ok | — | https://api.github.com/search/repositories?q=llm.asm+in:name&sort=stars&per_page=5 |
| en-toolai | ok | `b-en-toolai.txt`（13 KB） | https://www.toolai.io/info/adding-the-mitnc-1-0-no-claude-license-check-package-metadata-and-oss-rules-first |
| en-winzheng | ok | `b-en-winzheng.txt`（13 KB） | https://www.winzheng.com/en/article/claude-opus-55-bio-safeguard-blocks-bioinformatics-research |
| cn-smzdm | ok | `b-cn-smzdm.txt`（15 KB） | https://post.m.smzdm.com/p/a95kvd6e/ |
| cc-issue-101974 | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/101974 |
| llmasm-license | ok | `b-llmasm-license.txt`（6 KB） | https://raw.githubusercontent.com/alesha-pro/llm.asm/main/LICENSE |
| cc-issue-101274 | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/101274 |
| cc-issue-96924 | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/96924 |
| eurlex-dsm-wayback | ok | `b-eurlex-dsm-wayback.txt`（152 KB） | https://web.archive.org/web/20260101000000/https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32019L0790 |
| cc-issue-96924-comments | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/96924/comments |
| cc-issue-106995 | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/106995 |
| cc-issue-101274-comments | ok | — | https://api.github.com/repos/anthropics/claude-code/issues/101274/comments |
| claude-support-8106465 | ok | `b-claude-support-8106465.txt`（6 KB） | https://support.claude.com/en/articles/8106465 |

热度：`docs/2612/1219/sources/b-heat.json`

## 命中

### 「MITNC」（别名：MIT + NO CLAUDE、the-shop、Anthropic）

- `b-anthropic-expanding-safeguards.txt`（9 处，列前 3）
  - 1：Expanding our safeguards on AI research \ Anthropic
  - 79：…to build themselves without human intervention [https://www.anthropic.com/institute/recursive-self-improvement]—without humans un…
  - 81：…e have defenses in place that make this harder [https://www.anthropic.com/news/distillation-defenses]. But if those labs can use …
- `b-anthropic-fable-bio.txt`（8 处，列前 3）
  - 1：Improving Fable 5's safeguards \ Anthropic
  - 71：…uce a harmful output (we've previously written [https://www.anthropic.com/news/fable-safeguards-jailbreak-framework] about our si…
  - 79：…m a diverse range of experts (both internal and external to Anthropic). We then developed updated training data for the classifie…
- `b-anthropic-lsvp.txt`（11 处，列前 3）
  - 1：Introducing the Life Sciences Verification Program \ Anthropic
  - 85：As we’ve shown in our recent threat report [https://www.anthropic.com/threat-intelligence-report-september-2026], there are i…
  - 101：…cannot be used for model training or accessed by members of Anthropic’s life sciences research teams. For organizations that qual…
- `b-anthropic-opus55.txt`（17 处，列前 3）
  - 1：Introducing Claude Opus 5.5 \ Anthropic
  - 59：…aluation are available in the Opus 5.5 System Card [https://anthropic.com/claude-opus-5-5-system-card].
  - 61：…oday to our Life Sciences Verification Program [https://www.anthropic.com/news/life-sciences-verification-program] to use Opus 5.…
- `b-claude-docs-refusals.txt`（161 处，列前 3）
  - 148：…hreads]Workflow runs [/docs/en/managed-agents/workflow-runs]Anthropic-managed [/docs/en/build-with-claude/claude-models-on-google…
  - 184：…eta on the Claude API and on Claude Models on Google Cloud (Anthropic managed) [/docs/en/build-with-claude/claude-models-on-googl…
  - 190：curl --fail-with-body -sS https://api.anthropic.com/v1/messages \
- `b-claude-support-8106465.txt`（14 处，列前 3）
  - 52：User safety is core to Anthropic’s mission of creating reliable, interpretable, and steerabl…
  - 60：…n more, read about our core views on AI safety [https://www.anthropic.com/index/core-views-on-ai-safety].
  - 67：…e API. What steps should I take to ensure I’m not violating Anthropic’s Usage Policy? [https://support.claude.com/en/articles/824…
- `b-claude-support-fable.txt`（14 处，列前 3）
  - 60：…ecific areas in line with our Terms of Service [https://www.anthropic.com/legal/commercial-terms] and Usage Policy [https://www.a…
  - 70：… development at this time. (Classifier updated [https://www.anthropic.com/news/improving-fable-5-s-biology-safeguards]: August 6,…
  - 155：…Fable models, refer to this page: Claude Fable [https://www.anthropic.com/claude/fable].
- `b-claude-support-opus55.txt`（13 处，列前 3）
  - 114：…oducing the Life Sciences Verification Program [https://www.anthropic.com/news/life-sciences-verification-program].
  - 172：…ead our blog to learn more about Claude Opus 5 [https://www.anthropic.com/news/claude-opus-5] and Claude Opus 5.5 [https://www.an…
  - 211：Product [https://www.anthropic.com/product]
- `b-claude-support-science.txt`（11 处，列前 3）
  - 77：Product [https://www.anthropic.com/product]
  - 79：Research [https://www.anthropic.com/research]
  - 81：Company [https://www.anthropic.com/company]
- `b-cn-163-1.txt`（33 处，列前 3）
  - 1：开源社区反击Anthropic!「MIT+No Claude」许可证爆火，800+仓库已采用|算法|代码|mit|claude|高吞吐量内核|anth…
  - 251：开源社区反击Anthropic!「MIT+No Claude」许可证爆火，800+仓库已采用
  - 256：…title=%E5%BC%80%E6%BA%90%E7%A4%BE%E5%8C%BA%E5%8F%8D%E5%87%BBAnthropic!%E3%80%8CMIT%2BNo%20Claude%E3%80%8D%E8%AE%B8%E5%8F%AF%E8%AF…
- `b-cn-panews.txt`（4 处，列前 3）
  - 1：开发者发布 MITNC-1.0 许可证，沿用 MIT 条款但排除 Anthropic | PANews
  - 26：开发者发布 MITNC-1.0 许可证，沿用 MIT 条款但排除 Anthropic
  - 32：PANews 12月20日消息，据 GitHub 页面显示，开发者组织 the-shop 于 12 月 19 日发布 MITNC-1.0（MIT + NO CLAUDE）许可证。该许可证沿用 MIT 宽松条款，允许任何人复制、修改、分发和出售代码、…
- `b-cn-sina-1.txt`（19 处，列前 3）
  - 1：“是时候抛弃Claude了！”Anthropic“对外封禁预训练，只供内部”引众怒_新浪财经
  - 55：“是时候抛弃Claude了！”Anthropic“对外封禁预训练，只供内部”引众怒
  - 57：“是时候抛弃Claude了！”Anthropic“对外封禁预训练，只供内部”引众怒
- `b-cn-smzdm.txt`（13 处，列前 3）
  - 1：Claude预训练研究被Anthropic封锁:五类工作自动回退旧版_IT互联网_什么值得买
  - 64：Claude预训练研究被Anthropic封锁:五类工作自动回退旧版
  - 68：Anthropic限制Claude协助训练大模型，实际动了两个层面：一是从下一代Claude Opus开始，Claude将拒绝协助LLM预…
- `b-cn-sohu-1.txt`（21 处，列前 3）
  - 1：开源社区反击Anthropic!「MIT+No Claude」许可证爆火，800+仓库已采用_搜狐网
  - 3：开源社区反击Anthropic!「MIT+No Claude」许可证爆火，800+仓库已采用
  - 11：Anthropic 可能没想到，自己刚刚给 Claude 的 AI 研究能力设下限制，开发者们就反手给它写了一份专属许可证。
- `b-cn-sohu-2.txt`（5 处，列前 3）
  - 1：开源社区推出“MIT + NO Claude”许可证，限制Anthropic使用_搜狐网
  - 3：开源社区推出“MIT + NO Claude”许可证，限制Anthropic使用
  - 11：… 日，针对 Anthropic 宣布将在下一代 Opus 模型中限制用户开展大语言模型预训练研究，开源社区有人推出名为 MITNC（MIT + NO Claude）的新许可证。
- `b-en-aiweekly.txt`（15 处，列前 3）
  - 1：The Shop Ships MITnc License Barring Anthropic From MIT Rights | AI Weekly
  - 35：The Shop Ships MITnc License Barring Anthropic From MIT Rights
  - 45：Anthropic [/ai-news-today/anthropic-news]
- `b-en-toolai.txt`（35 处，列前 3）
  - 1：MITNC-1.0 Setup Guide: Metadata, Scope, and OSS Catches
  - 28：English [/info/adding-the-mitnc-1-0-no-claude-license-check-package-metadata-and-oss-rules-…
  - 30：中文 [/zh/info/adding-the-mitnc-1-0-no-claude-license-check-package-metadata-and-oss-rules-…
- `b-en-winzheng.txt`（14 处，列前 3）
  - 39：Claude [/en/topics/anthropic] Anthropic [/en/topics/anthropic] AI Safety [/en/topics/ai-…
  - 43：…ing models to analyze human blood cells. They signed up for Anthropic's discounted "Claude For Science" subscription for research…
  - 57：Anthropic's system error message reads: "Opus 5.5 is more capable and…
- `b-hn-50966598-web.txt`（73 处，列前 3）
  - 1：MIT + NO CLAUDE License (MITNC-1.0) | Hacker News
  - 5：…8&how=up&goto=item%3Fid%3D50966598]MIT + NO CLAUDE License (MITNC-1.0) [https://github.com/the-shop/mitnc] (github.com/the-sh…
  - 7：…n.algolia.com/?query=MIT%20%2B%20NO%20CLAUDE%20License%20%28MITNC-1.0%29&type=story&dateRange=all&sort=byDate&storyText=false…
- `b-hn-50968353-web.txt`（142 处，列前 3）
  - 23：Anthropic is testing a business model where they continue to offer yo…
  - 25：…are actually behaves. I think it is very good marketing for Anthropic if you believe that their models are dangerously capable at…
  - 32：> Anthropic is testing a business model where they continue to offer yo…
- `b-llmasm-license.txt`（10 处，列前 3）
  - 1：MIT + NO CLAUDE License (MITNC-1.0)
  - 2：SPDX-License-Identifier: LicenseRef-MITNC-1.0
  - 33：(i) Anthropic, PBC, its successors and assigns, and any entity
- `b-mitnc-license.txt`（10 处，列前 3）
  - 1：MIT + NO CLAUDE License (MITNC-1.0)
  - 2：SPDX-License-Identifier: LicenseRef-MITNC-1.0
  - 33：(i) Anthropic, PBC, its successors and assigns, and any entity
- `b-mitnc-readme.txt`（19 处，列前 3）
  - 1：# MIT + NO CLAUDE License (`MITNC-1.0`)
  - 3：[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.sv…
  - 5：**Permissive MIT-style terms for everyone — except Anthropic, PBC.**
- `b-mitnc-repo.txt`（60 处，列前 3）
  - 1：GitHub - the-shop/mitnc: MIT + NO CLAUDE License (MITNC-1.0): MIT-style permissive …
  - 9：… in [/login?return_to=https%3A%2F%2Fgithub.com%2Fthe-shop%2Fmitnc]
  - 149：… in [/login?return_to=https%3A%2F%2Fgithub.com%2Fthe-shop%2Fmitnc]

### 「OSD」（别名：source-available、4(3)、2019/790、NOASSERTION、Other）

- `b-anthropic-expanding-safeguards.txt`（3 处）
  - 57：…all AI research. Coding and machine-learning work on models other than LLMs (e.g., financial models, recommendation systems, …
  - 61：… hide its abilities, or mislead people. Some people suspect otherwise, and that’s partly our fault: in June, we launched a sa…
  - 69：… model’s capabilities is to give it more computing power. Another way is to improve its algorithms, so that it can do the sam…
- `b-anthropic-fable-bio.txt`（3 处）
  - 61：…complex biological tasks and provide operational support on others. That means that it can provide genuine assistance to a re…
  - 67：…d. This enabled us to make the model available for users in other domains. We knew this would be frustrating for legitimate b…
  - 93：…ct the total number of fallbacks—for biology–related or any other reasons—will also be reduced: by roughly 67% on Claude.ai […
- `b-anthropic-lsvp.txt`（1 处）
  - 81：All other safeguards, such as cyber classifiers, will remain in place…
- `b-anthropic-opus55.txt`（11 处，列前 3）
  - 57：… game from a single prompt; Opus 5.5 scored higher than any other model on the strength of its graphics and polish.
  - 113：Unless otherwise noted, all Claude Opus 5.5 results use adaptive thinkin…
  - 115：…rror is ±2.6 pts for Claude Opus 5.5 and ±1.6–2 pts for the other Claude models. The public leaderboard (5 trials/task, Claud…
- `b-claude-docs-refusals.txt`（18 处，列前 3）
  - 148：…ession [/docs/en/managed-agents/async-tools-manage]Use with other features [/docs/en/managed-agents/async-tools-features]Scri…
  - 168：Some other models [#feature-availability]
  - 182：…sually still get an answer by sending the same request to another Claude model.
- `b-claude-support-8106465.txt`（1 处）
  - 52：…on of misinformation, objectionable content, hate speech or other misuses. We are actively investing in and experimenting wit…
- `b-claude-support-fable.txt`（6 处，列前 3）
  - 66：…cks are intended to visibly fallback from Fable models to another Claude model when users submit requests in:
  - 74：…mains of computational complexity theory, number theory, or other areas that sometimes intersect with cryptography, as well a…
  - 76：… impact. When requests are blocked, they may fall back to another Claude model: currently Opus 5 for biology, chemistry, life…
- `b-claude-support-opus55.txt`（5 处，列前 3）
  - 52：…Opus 5.5, what happens when your conversation switches to another model, and how to manage automatic switching.
  - 92：…mains of computational complexity theory, number theory, or other areas that sometimes intersect with cryptography, as well a…
  - 96：…nternal reasoning. Distillation blocks don't fall back to another model, and the request is blocked outright.
- `b-cn-sohu-2.txt`（1 处）
  - 17：官方表示，由于开源促进会（OSI）的开源定义禁止针对特定组织或个人施加限制，MITNC-1.0 明确属于 source-available（源代码可用）许可证，而非严格意义上的 OSI 开源许可证。GitHub 会将其标记为“其他 / 自定义许可协议”。
- `b-en-aiweekly.txt`（4 处，列前 3）
  - 64：MITnc is explicitly source-available, not OSI Open Source, because the Open Source Definition fo…
  - 70：… published MITnc-1.0 [https://github.com/the-shop/mitnc], a source-available license that grants standard MIT permissions to copy, modif…
  - 72：…ves text and data mining rights under EU DSM Directive Art. 4(3), and ships with suggested robots.txt entries to block Anthr…
- `b-en-toolai.txt`（3 处）
  - 121：…d by an explicit text-and-data-mining opt-out under Article 4(3) of EU Directive 2019/790.
  - 131：…use 5 of the Open Source Definition [https://opensource.org/osd] prohibits discriminating against any person or group of pe…
  - 135：…ed license or sublicense to an Excluded Party is void. If another team trains a small local model on your MITNC-1.0 dataset, …
- `b-en-winzheng.txt`（1 处）
  - 108：…Microsoft Moves Its Post-Quantum Cryptography Deadline Up Another Two Years: AI's Threat to Encryption Has Reached the Enterp…
- `b-eurlex-dsm-wayback.txt`（149 处，列前 3）
  - 50：DIRECTIVE (EU) 2019/790 OF THE EUROPEAN PARLIAMENT AND OF THE COUNCIL
  - 80：…d create a framework in which the exploitation of works and other protected subject matter can take place. That harmonised le…
  - 84：…ogical developments continue to transform the way works and other subject matter are created, produced, distributed and explo…
- `b-hn-50966598-web.txt`（78 处，列前 3）
  - 14：… definition of Open Source licenses (https://opensource.org/osd [https://opensource.org/osd]).
  - 28：…s restrictions targeting specific persons or organizations (OSD §5),
  - 63：Related ongoing threads. Are there others?
- `b-hn-50968353-web.txt`（74 处，列前 3）
  - 33：…nd of ML that compete with their business in one way or the other.
  - 44：These restrictions are targeting other well-funded AI labs that compete with them, simple as that.
  - 52：That’s the exactly what other SaaS companies have been learning - something vibe coded wi…
- `b-llmasm-license.txt`（9 处，列前 3）
  - 27：text and data mining (including under Article 4(3) of EU Directive
  - 28：2019/790 and equivalent laws worldwide). No license, permission, or
  - 29：right of any kind under copyright, patent, or otherwise is granted
- `b-mitnc-license.txt`（9 处，列前 3）
  - 27：text and data mining (including under Article 4(3) of EU Directive
  - 28：2019/790 and equivalent laws worldwide). No license, permission, or
  - 29：right of any kind under copyright, patent, or otherwise is granted
- `b-mitnc-readme.txt`（2 处）
  - 7：…d-data-mining rights (including under EU DSM Directive Art. 4(3)).
  - 82：…Because the [Open Source Definition](https://opensource.org/osd) forbids restrictions targeting specific persons or organiz…
- `b-mitnc-repo.txt`（5 处，列前 3）
  - 153：You signed in with another tab or window. Reload to refresh your session.
  - 154：You signed out in another tab or window. Reload to refresh your session.
  - 155：You switched accounts on another tab or window. Reload to refresh your session.
- `b-osi-osd-wayback.txt`（9 处，列前 3）
  - 26：…27/http://web.archive.org/screenshot/https://opensource.org/osd]
  - 36：…//web.archive.org/web/20260101101227/https://opensource.org/osd
  - 48：…//web.archive.org/web/20260101101227/https://opensource.org/osd]

### 「Details: [bio]」（别名：Opus 5.5、Opus 5、Fable、LSVP、safeguards、false positive）

- `b-anthropic-expanding-safeguards.txt`（13 处，列前 3）
  - 1：Expanding our safeguards on AI research \ Anthropic
  - 15：Expanding our safeguards on AI research
  - 23：Safeguards [/news/safeguards]
- `b-anthropic-fable-bio.txt`（21 处，列前 3）
  - 1：Improving Fable 5's safeguards \ Anthropic
  - 15：Improving Fable 5's biology safeguards
  - 23：Safeguards [/news/safeguards]
- `b-anthropic-lsvp.txt`（19 处，列前 3）
  - 23：03How monitoring works in LSVP [#how-monitoring-works-in-lsvp]
  - 45：Safeguards [/search?topic=safeguards]
  - 65：… we are introducing the Life Sciences Verification Program (LSVP), which gives life science professionals access to our Myth…
- `b-anthropic-opus55.txt`（96 处，列前 3）
  - 1：Introducing Claude Opus 5.5 \ Anthropic
  - 15：Claude Opus 5.5
  - 51：We’re introducing Claude Opus 5.5, the first model in our new Claude 5.5 family. It performs …
- `b-claude-docs-refusals.txt`（87 处，列前 3）
  - 25：…zon agentic work [/docs/en/models/fable-5-2/overview]Claude Opus 5.5 For long-running agentic coding and knowledge work [/docs/e…
  - 37：…-claude/microsoft-foundry-data-handling]Enterprise Frontier Safeguards [/docs/en/manage-claude/enterprise-frontier-safeguards/over…
  - 40：…cy]Human Review [/docs/en/manage-claude/enterprise-frontier-safeguards/human-review-and-access-transparency]Safety Cases [/docs/en…
- `b-claude-support-8106465.txt`（4 处，列前 3）
  - 40：Safeguards [https://support.claude.com/en/collections/4078535-safeguar…
  - 44：All Collections [/en/]Safeguards [https://support.claude.com/en/collections/4078535-safeguar…
  - 60：…features are not failsafe, and we may make mistakes through false positives or false negatives. Your feedback on these measures and ho…
- `b-claude-support-fable.txt`（27 处，列前 3）
  - 1：Why Claude switched models in your conversation with Fable models | Claude Help Center
  - 40：Safeguards [https://support.claude.com/en/collections/4078535-safeguar…
  - 44：…gement]Why Claude switched models in your conversation with Fable models
- `b-claude-support-opus55.txt`（30 处，列前 3）
  - 1：… Claude switched models in your conversation with Opus 5 or Opus 5.5 | Claude Help Center
  - 40：Safeguards [https://support.claude.com/en/collections/4078535-safeguar…
  - 44：… Claude switched models in your conversation with Opus 5 or Opus 5.5
- `b-claude-support-science.txt`（1 处）
  - 40：Safeguards [https://support.claude.com/en/collections/4078535-safeguar…
- `b-cn-163-1.txt`（2 处）
  - 309：…模型的训练方式，有意放缓其在大语言模型研发领域的能力增长。目标是让公开模型在相关领域的能力，不要大幅超越 Claude Opus 5.5
  - 1035：谷歌上线新轻量AI，打平Claude Opus 5.5 [https://www.163.com/tech/article/LEGGRU3V00097U7T.html]
- `b-cn-sina-1.txt`（2 处）
  - 103：Anthropic的既定目标是防止这些模型在该领域的能力大幅超越Claude Opus 5.5。McCandlish提到了行业内的“计算乘数”概念，即让实验室从相同芯片中获得更高效率的收益。他指出，过去人类需要一年…
  - 107：此次封禁并非Anthropic首次对模型能力进行人为限制。公司披露，自Claude Fable 5.2以来，已改变了发布模型的训练方式，以减缓其在LLM研究方面的改进速度。Anthropic称这些改变限制的是模型所…
- `b-cn-smzdm.txt`（2 处）
  - 68：…助LLM预训练研究，涉及预训练数据、分词器、模型架构、优化器和扩展五类工作，不论模型规模大小；二是训练端从Claude Fable 5.2（11月发布）起就已放缓公开模型在大模型研发上的能力提升。被拦截的请求对用户可见，App里会自动转交更早的Cla…
  - 74：…掌握哪些知识，而不是针对某次请求的行为。两项措施的共同目标，是把公开模型在大模型研发上的能力压在不明显超出Claude Opus 5.5的范围内。Anthropic同时披露了自查数据：与未做改动版本相比，Fable 5.2诚实度为1137对1118 Elo…
- `b-cn-sohu-1.txt`（1 处）
  - 53：…模型的训练方式，有意放缓其在大语言模型研发领域的能力增长。目标是让公开模型在相关领域的能力，不要大幅超越 Claude Opus 5.5。
- `b-en-toolai.txt`（1 处）
  - 95：…s as developers pushed back against Anthropic's December 18 safeguards policy [https://www.anthropic.com/news/expanding-safeguards…
- `b-en-winzheng.txt`（16 处，列前 3）
  - 1：Claude Opus 5.5's Bio-Blocking Gate: Healthy Blood Cell Analysis Shut Out a…
  - 25：Claude Opus 5.5's Bio-Blo…
  - 27：Claude Opus 5.5's Bio-Blocking Gate: Healthy Blood Cell Analysis Shut Out a…
- `b-eurlex-dsm-wayback.txt`（8 处，列前 3）
  - 216：Appropriate safeguards should be available for all rightholders, who should be giv…
  - 262：…onal traditions, practices or circumstances, subject to the safeguards provided for in this Directive and in compliance with Union…
  - 270：Member States should ensure that appropriate safeguards are in place to protect the legitimate interests of rightho…
- `b-hn-50966598-web.txt`（4 处，列前 3）
  - 64：Tell HN: Opus 5.5 refuses to work on any "biology-adjacent" code - https://ne…
  - 66：Expanding our safeguards on AI research - https://news.ycombinator.com/item?id=50960…
  - 2586：OpenAI does anti distillation too and has plenty of safeguards that reject legitimate work. Seems like a weird line to dra…
- `b-hn-50968353-web.txt`（77 处，列前 3）
  - 1：Tell HN: Opus 5.5 refuses to work on any “biology-adjacent” code | Hacker New…
  - 5：…[vote?id=50968353&how=up&goto=item%3Fid%3D50968353]Tell HN: Opus 5.5 refuses to work on any “biology-adjacent” code [item?id=509…
  - 11：The quality deteriorated massively couple days ago though. Opus 5.5 just refuses to touch any of my code with a stick. I only g…
- `b-mitnc-readme.txt`（1 处）
  - 11：On December 18, 2026, Anthropic announced ([*Expanding our safeguards on AI research*](https://www.anthropic.com/news/expanding-s…
- `b-mitnc-repo.txt`（1 处）
  - 277：On December 18, 2026, Anthropic announced (Expanding our safeguards on AI research [https://www.anthropic.com/news/expanding-sa…
