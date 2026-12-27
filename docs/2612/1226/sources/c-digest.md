# c 组取证索引（barking digest，2026-12-28T00:23:52+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| fbi-facestealer | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.fbi.gov/investigate/cyber/facestealer-cryptocurrency-theft-scheme |
| haas-fakecites | ok | `c-haas-fakecites.txt`（15 KB） | https://newsroom.haas.berkeley.edu/fake-citations-are-spreading-through-academic-research-and-peer-review-misses-nearly-half-of-them/ |
| cornell-fakecites | ok | `c-cornell-fakecites.txt`（10 KB） | https://news.cornell.edu/stories/2026/12/ai-sometimes-gives-credit-where-its-not-due-research-citations |
| jpost-wsj-facestealer | ok | `c-jpost-wsj-facestealer.txt`（10 KB） | https://www.jpost.com/international/article-919428 |
| tovima-wsj-facestealer | ok | `c-tovima-wsj-facestealer.txt`（28 KB） | https://www.tovima.com/wsj/north-koreas-hackers-used-american-ai-to-steal-faces-files-and-crypto/ |
| decoder-fakecites | ok | `c-decoder-fakecites.txt`（14 KB） | https://the-decoder.com/ai-generated-more-than-100000-fake-citations-in-scientific-papers-last-year-and-peer-review-missed-nearly-half/ |
| xinzhiyuan-anthropic | ok | `c-xinzhiyuan-anthropic.txt`（42 KB） | https://www.163.com/dy/article/LF5PKE7N0511ABV6.html |
| ithome-grok48 | ok | `c-ithome-grok48.txt`（9 KB） | https://www.ithome.com/1/048/139.htm |
| aa-grok48 | failed：HTTP/1.1 404 Not Found | — | https://artificialanalysis.ai/models/grok-4-8 |
| aa-models | ok | `c-aa-models.txt`（21 KB） | https://artificialanalysis.ai/models |
| crossref-fakecites | failed：HTTP/1.1 404 Not Found | — | https://api.crossref.org/works/10.1038/s41586-026-11457-9 |
| epmc-fakecites | ok | — | https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:10.1038/s41586-026-11457-9&format=json&resultType=core |
| fbi-facestealer-archive | ok | `c-fbi-facestealer-archive.txt`（9 KB） | https://web.archive.org/web/2026id_/https://www.fbi.gov/investigate/cyber/facestealer-cryptocurrency-theft-scheme |
| nature-fakecites | failed：首次失败（HTTP/1.1 503 Service Unavailable），已重试；HTTP/1.1 503 Service Unavailable | — | https://www.nature.com/articles/s41586-026-11457-9 |
| c114-grok48 | ok | `c-c114-grok48.txt`（8 KB） | https://www.c114.net.cn/industry/163617.html |
| ithome-cost-grok | ok | `c-ithome-cost-grok.txt`（8 KB） | https://www.ithome.com/1/047/920.htm |
| sohu-grok48-two6th | ok | `c-sohu-grok48-two6th.txt`（4 KB） | https://m.sohu.com/a/1120570643_123060214 |
| sohu-barclays-anthropic | ok | `c-sohu-barclays-anthropic.txt`（3 KB） | https://www.sohu.com/a/1117417011_121885030 |
| em-barclays-anthropic | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://emcreative.eastmoney.com/app_fortune/article/index.html?artCode=20261220171128930530210 |
| aihot-grok48 | failed：首次失败（请求失败：连接失败），已重试；未取得响应：请求失败：连接失败（已重试 1 次） | — | https://aihot.virxact.com/items/fi92x83f9cm19m8708uzcvx7e |
| ainvest-anthropic | ok：首次失败（请求失败：连接失败），已重试 | `c-ainvest-anthropic.txt`（23 KB） | https://www.ainvest.com/news/the-510-000-claude-story-is-a-receipt-the-2-trillion-number-is-an-invoice-2612/ |
| x-musk-grok48-reply | ok | — | https://api.fxtwitter.com/elonmusk/status/2137043760143814680 |
| x-musk-grok48-chart | ok | — | https://api.fxtwitter.com/elonmusk/status/2137052839180681674 |
| x-tim-sweeney-neon | ok | — | https://api.fxtwitter.com/TimSweeneyEpic/status/2137031870064054607 |
| x-musk-grok48-dec25 | ok | — | https://api.fxtwitter.com/elonmusk/status/2136222634945790377 |
| x-vikas-neon2-leak | ok | — | https://api.fxtwitter.com/vikasjkn/status/2136701995386064907 |
| wsj-facestealer | blocked：HTTP/1.1 401 Unauthorized | — | https://www.wsj.com/tech/cybersecurity/north-koreas-hackers-used-american-ai-to-steal-faces-files-and-crypto-64824c5b |
| hn-facestealer | ok | `c-hn-facestealer.txt`（2 KB） | https://news.ycombinator.com/item?id=51057648 |
| hn-fakecites | ok | `c-hn-fakecites.txt`（3 KB） | https://news.ycombinator.com/item?id=51048102 |

热度：`docs/2612/1226/sources/c-heat.json`
