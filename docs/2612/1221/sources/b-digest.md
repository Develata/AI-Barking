# b 组取证索引（barking digest，2026-12-23T01:00:02+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| tc-editorial-lapse | ok | `b-tc-editorial-lapse.txt`（18 KB） | https://techcrunch.com/2026/12/21/google-blames-editorial-lapse-for-deleted-blog-post-on-ai-search-and-traffic-declines/ |
| justia-penske-order | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://law.justia.com/cases/federal/district-courts/district-of-columbia/dcdce/1:2025cv03192/284823/32/ |
| ser-roundtable | ok | `b-ser-roundtable.txt`（14 KB） | https://www.seroundtable.com/google-far-fewer-people-click-through-to-see-the-source-42804.html |
| liz-reid-202508 | ok | `b-liz-reid-202508.txt`（21 KB） | https://blog.google/products-and-platforms/products/search/ai-search-driving-more-queries-higher-quality-clicks/ |
| google-9to5-pew | ok | `b-google-9to5-pew.txt`（12 KB） | https://9to5google.com/2025/07/23/google-ai-overview-link-click-study/ |
| wayback-cdn | ok | `b-wayback-cdn.txt`（24 KB） | https://web.archive.org/web/20261221010113/https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn |
| reuters-penske | blocked：HTTP/1.1 401 Unauthorized | — | https://www.reuters.com/legal/litigation/google-wins-dismissal-chegg-penske-media-lawsuits-over-ai-overviews-2026-10-01/ |
| tc-oct-earnings | ok | `b-tc-oct-earnings.txt`（15 KB） | https://techcrunch.com/2026/10/28/google-expands-ai-search-ads-globally-as-core-ad-growth-slows/ |
| gcloud-cdn-live | ok | `b-gcloud-cdn-live.txt`（5 KB） | https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn |
| wayback-cdx | ok | — | https://web.archive.org/cdx/search/cdx?url=cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn&output=json |
| ser-google-clicks-stable | ok | `b-ser-google-clicks-stable.txt`（20 KB） | https://www.seroundtable.com/google-clicks-stable-with-ai-overviews-39900.html |
| ser-pew-flawed | ok | `b-ser-pew-flawed.txt`（15 KB） | https://www.seroundtable.com/pew-google-ai-overviews-39808.html |
| pew-study | ok | `b-pew-study.txt`（18 KB） | https://www.pewresearch.org/short-reads/2025/07/22/google-users-are-less-likely-to-click-on-links-when-an-ai-summary-appears-in-the-results/ |
| wayback-cdn-first | ok | `b-wayback-cdn-first.txt`（24 KB） | https://web.archive.org/web/20261215173508/https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn |
| theregister-pew | ok | `b-theregister-pew.txt`（23 KB） | https://www.theregister.com/2025/07/22/google_ai_overviews_suppress_search/ |
| wayback-cdn-404snap | ok | `b-wayback-cdn-404snap.txt`（8 KB） | https://web.archive.org/web/20261221024109/https://cloud.google.com/blog/products/networking/make-your-website-ai-crawler-ready-with-cloud-cdn |
| sina-ser-repost | ok | `b-sina-ser-repost.txt`（4 KB） | https://k.sina.cn/article_1084407072_40a2bd2000101k0p4.html |
| avclub-penske | ok | `b-avclub-penske.txt`（8 KB） | https://www.avclub.com/google-ai-antitrust-lawsuit-dismissed-penske-chegg |
| ithome-deleted-blog | ok | `b-ithome-deleted-blog.txt`（9 KB） | https://www.ithome.com/html/it/1045431.htm |
| aihot-verge-penske | ok | `b-aihot-verge-penske.txt`（6 KB） | https://aihot.virxact.com/items/ixuti69kocq9f3wkvh2lgyry9 |
| cl-search-penske | failed：未取得响应：请求失败：超时（预算不足，未重试） | — | https://www.courtlistener.com/?q=Penske+Media+Google&type=o&filed_after=2026-09-25&filed_before=2026-10-05 |
| documentcloud-penske | blocked：HTTP/1.1 403 Forbidden | — | https://www.documentcloud.org/documents/28712400-penske-and-chegg-v-google-dismissal/ |
| mlex-penske | ok | `b-mlex-penske.txt`（10 KB） | https://www.mlex.com/mlex/articles/2532386/google-defeats-chegg-penske-media-us-antitrust-claims |
| verge-penske | ok | `b-verge-penske.txt`（16 KB） | https://www.theverge.com/tech/1003589/google-ai-overviews-chegg-penske-lawsuits-dismissed |
| courtlistener-opinion-pdf | ok | `b-courtlistener-opinion-pdf.txt`（90 KB） | https://storage.courtlistener.com/recap/gov.uscourts.dcd.284823/gov.uscourts.dcd.284823.32.0.pdf |
| sina-ithome-repost | ok | `b-sina-ithome-repost.txt`（6 KB） | https://finance.sina.cn/tech/2026-12-22/detail-inkeyaua8377345.d.html |
| hn-50998921-api | ok | — | https://hn.algolia.com/api/v1/items/50998921 |
| cryptobriefing-penske | blocked：HTTP/1.1 403 Forbidden | — | https://cryptobriefing.com/court-dismisses-google-ai-overviews-antitrust-suits/ |
| aihot-item | ok | `b-aihot-item.txt`（8 KB） | https://aihot.virxact.com/items/rr0j3jfeyqdcvctrgrg1ihnmr |
| hn-51007698-web | ok | `b-hn-51007698-web.txt`（2 KB） | https://news.ycombinator.com/item?id=51007698 |
| hn-51007665-web | ok | `b-hn-51007665-web.txt`（2 KB） | https://news.ycombinator.com/item?id=51007665 |
| verge-deleted-blog | ok | `b-verge-deleted-blog.txt`（16 KB） | https://www.theverge.com/tech/1060907/google-admits-ai-reducing-search-traffic-websites |
| hn-50983766-web | ok | `b-hn-50983766-web.txt`（2 KB） | https://news.ycombinator.com/item?id=50983766 |
| hn-50998921-web | ok | `b-hn-50998921-web.txt`（2 KB） | https://news.ycombinator.com/item?id=50998921 |

热度：`docs/2612/1221/sources/b-heat.json`

## 命中

### 「far fewer people」（别名：contract、Cloud CDN、editorial lapse）

- `b-aihot-item.txt`（2 处）
  - 45：Google blames ‘editorial lapse’ for deleted blog post on AI search and traffic declines
  - 67：…只是铺垫，目的是向网站所有者推销 Google 云服务，作为处理 AI 机器人抓取网站的一种更便宜的方式。文章称，借助 Cloud CDN 及相关工具，网站可以向这些机器人提供每个页面的精简文本版本，这样传输成本更低，AI 系统也更容易读取并在回答中引用。
- `b-courtlistener-opinion-pdf.txt`（10 处，列前 3）
  - 975：Section 1 of the Sherman Act prohibits any “contract, combination . . . or conspiracy, in
  - 993：an essential ingredient of ‘contract, combination, or conspiracy.’”). Plaintiffs thus must plead…
  - 1009：contractual arrangements” because the Sherman Act forbids agreements…
- `b-hn-50983766-web.txt`（2 处）
  - 1：Make your website AI-crawler ready with Cloud CDN | Hacker News
  - 5：…tem%3Fid%3D50983766]Make your website AI-crawler ready with Cloud CDN [https://cloud.google.com/blog/products/networking/make-you…
- `b-hn-50998921-web.txt`（2 处）
  - 1：Google blames 'editorial lapse' for deleted blog post on AI search and traffic | Hacker Ne…
  - 5：…id=50998921&how=up&goto=item%3Fid%3D50998921]Google blames 'editorial lapse' for deleted blog post on AI search and traffic [https://te…
- `b-hn-51007665-web.txt`（2 处）
  - 1：Google Confirms: Far Fewer People Click Through to See the Source | Hacker News
  - 5：…=51007665&how=up&goto=item%3Fid%3D51007665]Google Confirms: Far Fewer People Click Through to See the Source [https://www.seroundtable.c…
- `b-hn-51007698-web.txt`（2 处）
  - 1：Google admits AI search is making 'far fewer people' visit websites | Hacker News
  - 5：…oto=item%3Fid%3D51007698]Google admits AI search is making 'far fewer people' visit websites [https://www.theverge.com/tech/1060907/goog…
- `b-ithome-deleted-blog.txt`（1 处）
  - 90：根据文章介绍，网站可以借助谷歌的云内容分发网络（Cloud CDN）及相关工具，向 AI 爬虫提供经过精简的纯文本版网页。这样既能降低数据传输成本，也有助于 AI 系统读取网页内容，并在…
- `b-ser-roundtable.txt`（9 处，列前 3）
  - 1：Google Writes: Far Fewer People Click Through To See The Source
  - 89：…://www.seroundtable.com/category/google] / Google Confirms: Far Fewer People Click Through To See The Source [https://www.seroundtable.c…
  - 91：Google Confirms: Far Fewer People Click Through To See The Source
- `b-sina-ithome-repost.txt`（1 处）
  - 33：根据文章介绍，网站可以借助谷歌的云内容分发网络（Cloud CDN）及相关工具，向 AI 爬虫提供经过精简的纯文本版网页。这样既能降低数据传输成本，也有助于 AI 系统读取网页内容，并在…
- `b-tc-editorial-lapse.txt`（8 处，列前 3）
  - 1：Google blames 'editorial lapse' for deleted blog post on AI search and traffic declines | …
  - 144：Google blames ‘editorial lapse’ for deleted blog post on AI search and traffic declines
  - 162：… Google Cloud blog that acknowledged that, with AI search, “far fewer people” were clicking through to the original source. The post, wh…
- `b-verge-deleted-blog.txt`（9 处，列前 3）
  - 1：Google admits AI search is making ‘far fewer people’ visit websites | The Verge
  - 208：Google admits AI search is making ‘far fewer people’ visit websites
  - 242：Google admits AI search is making ‘far fewer people’ visit websites
- `b-verge-penske.txt`（2 处）
  - 389：Google admits AI search is making ‘far fewer people’ visit websites [/tech/1060907/google-admits-ai-reducing-se…
  - 403：Google admits AI search is making ‘far fewer people’ visit websites [/tech/1060907/google-admits-ai-reducing-se…
- `b-wayback-cdn-first.txt`（8 处，列前 3）
  - 1：Make your website AI-crawler ready with Cloud CDN | Google Cloud Blog
  - 158：Group Product Manager, Cloud CDN
  - 169：For twenty-five years, the contract between websites and crawlers was simple: a bot indexes you…
- `b-wayback-cdn.txt`（8 处，列前 3）
  - 1：Make your website AI-crawler ready with Cloud CDN | Google Cloud Blog
  - 158：Group Product Manager, Cloud CDN
  - 169：For twenty-five years, the contract between websites and crawlers was simple: a bot indexes you…

### 「relatively stable」（别名：year-over-year、Pew、flawed methodology）

- `b-aihot-item.txt`（1 处）
  - 69：…正在损害网络流量的研究，同时指出来自 AI 功能的点击具有更高价值。例如，Google 在 2025 年 7 月质疑了 Pew Research Center 的研究方法 [https://9to5google.com/2025/07/23/go…
- `b-google-9to5-pew.txt`（4 处，列前 3）
  - 217：Data from Pew Research Center [https://www.pewresearch.org/short-reads/20…
  - 230：…are gravitating” towards AI features in Search and disputes Pew’s methodology.
  - 232：…ties for people to connect with websites. This study uses a flawed methodology and skewed queryset that is not representative of Search tr…
- `b-ithome-deleted-blog.txt`（1 处）
  - 94：例如，2025 年 7 月，皮尤研究中心（Pew Research Center）发布的一项研究发现，当谷歌搜索结果中出现 AI 摘要时，用户点击网页链接的可能性会降低…
- `b-liz-reid-202508.txt`（2 处）
  - 675：…rganic click volume from Google Search to websites has been relatively stable year-over-year. Additionally, average click quality has inc…
  - 679：While overall traffic to sites is relatively stable, the web is vast, and user trends are shifting traffic to d…
- `b-pew-study.txt`（118 处，列前 3）
  - 1：Do people click on links in Google AI summaries? | Pew Research Center
  - 5：Newsletters [https://www.pewresearch.org/follow-us/]
  - 7：Press [https://www.pewresearch.org/press/]
- `b-ser-google-clicks-stable.txt`（8 处，列前 3）
  - 1：Google Says Clicks To Websites Relatively Stable With AI Overviews
  - 89：…oundtable.com/category/google] / Google: Clicks To Websites Relatively Stable With AI Overviews (Is It Flawed?) [https://www.seroundtable…
  - 91：Google: Clicks To Websites Relatively Stable With AI Overviews (Is It Flawed?)
- `b-ser-pew-flawed.txt`（15 处，列前 3）
  - 1：Pew: Searchers Much Less Likely To Click On Links In Google Sea…
  - 89：…oogle News [https://www.seroundtable.com/category/google] / Pew: Searchers Less Likely To Click On Links In Google Search W…
  - 91：Pew: Searchers Less Likely To Click On Links In Google Search W…
- `b-ser-roundtable.txt`（1 处）
  - 139：…gle-on-ai-ctr-studies-39628.html], including those from the Pew Research Center [https://www.seroundtable.com/pew-google-ai…
- `b-sina-ithome-repost.txt`（1 处）
  - 37：例如，2025 年 7 月，皮尤研究中心（Pew Research Center）发布的一项研究发现，当谷歌搜索结果中出现 AI 摘要时，用户点击网页链接的可能性会降低…
- `b-tc-editorial-lapse.txt`（1 处）
  - 172：…ganic click volume from Google Search to websites has been “relatively stable year-over-year.”
- `b-tc-oct-earnings.txt`（1 处）
  - 174：… Pichai also said that Search queries grew at their fastest year-over-year rate in five years, though he did not disclose the exact gr…
- `b-theregister-pew.txt`（22 处，列前 3）
  - 1：Google AI Overviews are killing the web: Pew study
  - 183：Google AI Overviews are killing the web, Pew study shows (again)
  - 196：…%2F2025%2F07%2F22%2Fgoogle-ai-overviews-are-killing-the-web-pew-study%2F857001]
- `b-verge-deleted-blog.txt`（1 处）
  - 282：… Reid also claimed that search engine traffic has remained “relatively stable [/news/720069/google-ai-overviews-search-web-traffic-stable…

### 「expectation is not an agreement」（别名：fundamental bargain、Mehta）

- `b-aihot-item.txt`（1 处）
  - 75：…views 中。Penske 的诉讼建立在这样一种观点之上：以访问权换取流量是开放网络的“根本约定”。但法官 Amit Mehta 于 2026 年 9 月 30 日驳回了此案 [https://law.justia.com/cases/federa…
- `b-aihot-verge-penske.txt`（4 处，列前 3）
  - 49：美国联邦法官 Amit Mehta 驳回了 Chegg 和 Rolling Stone 母公司 Penske Media 对 Google [/topic…
  - 75：…m_medium=social&utm_source=twitter]. US District Judge Amit Mehta takes Google’s side in a ruling on Wednesday [https://www.d…
  - 79：…ke their content available for free,” Mehta writes. “But an expectation is not an agreement. It is simply how a general search engine works.”
- `b-avclub-penske.txt`（2 处）
  - 131：…were tossed out on Wednesday by U.S. District Judge Amit P. Mehta of the District Court for the District Of Columbia (per For…
  - 133：…lates that agreement, an assertion that Mehta rejected. “An expectation is not an agreement,” he wrote, while also dismissing the idea that a “historic…
- `b-courtlistener-opinion-pdf.txt`（4 处，列前 3）
  - 326：“fundamental bargain” that undergirds the commercial internet. Chegg Am. Compl. …
  - 334：“fundamental bargain.” See Chegg Am. Compl. ¶ 5; PMC Am. Compl. ¶ 6. Google prev…
  - 1054：expectation is not an agreement. It is simply how a general search engine works. See Google
- `b-ithome-deleted-blog.txt`（1 处）
  - 112：不过，2026 年 9 月 30 日，美国联邦法官阿米特 · 梅塔（Amit Mehta）驳回了这起诉讼，认为原告未能证明双方之间存在以内容抓取权换取访问流量的协议。潘斯克传媒目前已提起上诉。l [https…
- `b-liz-reid-202508.txt`（1 处）
  - 722：Tejas Mehta
- `b-mlex-penske.txt`（1 处）
  - 98：…Official Statement) -- MLex Summary: US District Judge Amit Mehta dismissed Chegg and Penske Media Corp.'s lawsuits alleging …
- `b-sina-ithome-repost.txt`（1 处）
  - 55：不过，2026 年 9 月 30 日，美国联邦法官阿米特 · 梅塔（Amit Mehta）驳回了这起诉讼，认为原告未能证明双方之间存在以内容抓取权换取访问流量的协议。潘斯克传媒目前已提起上诉。l
- `b-tc-editorial-lapse.txt`（3 处）
  - 178：…ilt on the idea that exchanging access for traffic was the “fundamental bargain” of the open web. But Judge Amit Mehta dismissed the case […
  - 247：Ivan Mehta [https://techcrunch.com/author/ivan-mehta/]
  - 255：Ivan Mehta [https://techcrunch.com/author/ivan-mehta/]
- `b-tc-oct-earnings.txt`（2 处）
  - 244：Ivan Mehta [https://techcrunch.com/author/ivan-mehta/]
  - 252：Ivan Mehta [https://techcrunch.com/author/ivan-mehta/]
- `b-verge-penske.txt`（3 处）
  - 274：…m_medium=social&utm_source=twitter]. US District Judge Amit Mehta takes Google’s side in a ruling on Wednesday [https://www.d…
  - 278：…ke their content available for free,” Mehta writes. “But an expectation is not an agreement. It is simply how a general search engine works.”
  - 284：Mehta adds that the court is not “unsympathetic to the situation …

### 「appeal」（别名：Penske）

- `b-aihot-item.txt`（1 处）
  - 75：值得注意的是，出版商 Penske Media Corporation 于 2025 年 9 月起诉 Google，指控 Google 利用其垄断地位迫使…
- `b-aihot-verge-penske.txt`（12 处，列前 3）
  - 1：法官驳回 Chegg 与 Penske Media 针对 Google AI Overviews 的反垄断诉讼 · AIHOT
  - 25：法官驳回 Chegg 与 Penske Media 针对 Google AI Overviews 的反垄断诉讼
  - 39：…s://www.theverge.com/tech/1003589/google-ai-overviews-chegg-penske-lawsuits-dismissed]
- `b-avclub-penske.txt`（8 处，列前 3）
  - 101：A federal judge dismissed antitrust suits brought by Penske Media and the education tech company Chegg in a Wednesday f…
  - 116：…ttps://www.avclub.com/google-ai-antitrust-lawsuit-dismissed-penske-chegg]
  - 119：…ttps://www.avclub.com/google-ai-antitrust-lawsuit-dismissed-penske-chegg]
- `b-courtlistener-opinion-pdf.txt`（6 处，列前 3）
  - 22：PENSKE MEDIA CORPORATION, et al., )
  - 44：online resources to improve their learning. Plaintiff Penske Media Corporation is a media,
  - 70：…ter Chegg Docket]; Defs.’ Mot. to Dismiss Pls.’ Am. Compl., Penske Media
- `b-ithome-deleted-blog.txt`（1 处）
  - 108：值得注意的是，2025 年 9 月，美国出版商潘斯克传媒公司（Penske Media Corporation）曾起诉谷歌，指控后者利用市场垄断地位，迫使出版商接受 AI 系统使用其内容。该公司…
- `b-mlex-penske.txt`（7 处，列前 3）
  - 1：Google defeats Chegg, Penske Media US antitrust claims | MLex | Specialist news and anal…
  - 7：…urn_url=%2Fmlex%2Farticles%2F2532386%2Fgoogle-defeats-chegg-penske-media-us-antitrust-claims]
  - 16：…urn_url=%2Fmlex%2Farticles%2F2532386%2Fgoogle-defeats-chegg-penske-media-us-antitrust-claims]
- `b-ser-roundtable.txt`（1 处）
  - 141：Of course, the contract breaking is something the Penske lawsuit [https://www.seroundtable.com/penske-sues-google-ov…
- `b-sina-ithome-repost.txt`（1 处）
  - 51：值得注意的是，2025 年 9 月，美国出版商潘斯克传媒公司（Penske Media Corporation）曾起诉谷歌，指控后者利用市场垄断地位，迫使出版商接受 AI 系统使用其内容。该公司…
- `b-tc-editorial-lapse.txt`（1 处）
  - 178：…-01/] that no crawl-for-traffic contract exists. (Penske is appealing the decision. )
- `b-verge-deleted-blog.txt`（2 处）
  - 481：Penske Media Corporation [https://pmc.com/]
  - 483：The Verge is a part of PMX Global, LLC, a subsidiary of Penske Media Corporation.
- `b-verge-penske.txt`（5 处，列前 3）
  - 274：…st lawsuits filed by Chegg and Rolling Stone parent company Penske Media Corporation, which accused Google of driving away web…
  - 276：…ed Google [/ai-artificial-intelligence/777788/rolling-stone-penske-media-sue-google-ai-overviews] of abusing its monopoly powe…
  - 288：Disclosure: The Verge is part of Penske Media.
