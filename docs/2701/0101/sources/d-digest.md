# d 组取证索引（barking digest，2027-01-01T20:48:56+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| ipc-view-6410 | ok | `d-ipc-view-6410.txt`（8 KB） | https://ipc.court.gov.cn/zh-cn/news/view-6410.html |
| sb1000-bill | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://leginfo.legislature.ca.gov/faces/billNavClient.xhtml?bill_id=202520260SB1000 |
| ab853-bill | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://leginfo.legislature.ca.gov/faces/billNavClient.xhtml?bill_id=202520260AB853 |
| river-blog | ok | `d-river-blog.txt`（29 KB） | https://river.ai/river-1-base |
| rtn-ab853 | ok | `d-rtn-ab853.txt`（11 KB） | https://reclaimthenet.org/california-outlaws-ai-tools-without-image-tagging |
| scn-starcloud | ok | `d-scn-starcloud.txt`（10 KB） | https://www.supercomputing.news/emerging/fcc-starcloud-88000-satellite-orbital-data-center-license |
| bpc-22757-3-2 | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=BPC&sectionNum=22757.3.2 |
| bpc-ch25 | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://leginfo.legislature.ca.gov/faces/codes_displayText.xhtml?chapter=25.&division=8.&lawCode=BPC |
| ipc-view-6386 | ok | `d-ipc-view-6386.txt`（37 KB） | https://enipc.court.gov.cn/zh-cn/news/view-6386.html |
| dd-ab853 | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://calmatters.digitaldemocracy.org/bills/ca_202520260ab853 |
| sb1000-bill-www | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.leginfo.legislature.ca.gov/faces/billNavClient.xhtml?bill_id=202520260SB1000 |
| ab853-bill-www | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.leginfo.legislature.ca.gov/faces/billNavClient.xhtml?bill_id=202520260AB853 |
| dd-sb1000 | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://calmatters.digitaldemocracy.org/bills/ca_202520260sb1000 |
| bpc-ch25-www | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.leginfo.legislature.ca.gov/faces/codes_displayText.xhtml?chapter=25.&division=8.&lawCode=BPC |
| ab853-pub-chaptered | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://leginfo.legislature.ca.gov/pub/25-26/bill/asm/ab_0851-0900/ab_853_bill_20251013_chaptered.htm |
| sb1000-pub-chaptered | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://leginfo.legislature.ca.gov/pub/25-26/bill/sen/sb_0951-1000/sb_1000_bill_20260930_chaptered.htm |
| hf-readme | ok | `d-hf-readme.txt`（8 KB） | https://huggingface.co/riverai-org/River-1-Base/raw/main/README.md |
| hf-model | ok | `d-hf-model.txt`（14 KB） | https://huggingface.co/riverai-org/River-1-Base |
| hf-api | ok | — | https://huggingface.co/api/models/riverai-org/River-1-Base |
| hf-license | ok | `d-hf-license.txt`（12 KB） | https://huggingface.co/riverai-org/River-1-Base/raw/main/LICENSE |
| ab853-analysis | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://leginfo.legislature.ca.gov/faces/billAnalysisClient.xhtml?bill_id=202520260AB853 |
| fcc-edocs-starcloud | blocked：HTTP/1.1 403 Forbidden | — | https://www.fcc.gov/edocs/search-results?t=quick&sort=date_disseminated%2Cdesc&q=Starcloud |
| fcc-space | blocked：HTTP/1.1 403 Forbidden | — | https://www.fcc.gov/space |
| rtn-doc-ab853 | ok | `d-rtn-doc-ab853.txt`（5 KB） | https://reclaimthenet.org/documents/california-ab-853-ai-transparency-provenance-law |
| rtn-doc-sb1000 | ok | `d-rtn-doc-sb1000.txt`（5 KB） | https://reclaimthenet.org/documents/california-sb-1000-ai-transparency-act-amendments |
| apcp-sb1000-analysis | ok | `d-apcp-sb1000-analysis.txt`（37 KB） | https://apcp.assembly.ca.gov/system/files/2026-06/sb-1000-becker-apcp-analysis.pdf |
| fcc-headlines | blocked：HTTP/1.1 403 Forbidden | — | https://www.fcc.gov/news-events/headlines |
| rtn-sb1000-pdf | ok | `d-rtn-sb1000-pdf.txt`（19 KB） | https://reclaimthenet.org/documents/pdf/california-sb-1000-ai-transparency-act-amendments.pdf?download=1 |
| rtn-ab853-pdf | ok | `d-rtn-ab853-pdf.txt`（13 KB） | https://reclaimthenet.org/documents/pdf/california-ab-853-ai-transparency-provenance-law.pdf?download=1 |
| fcc-da-26-1400-txt | ok | `d-fcc-da-26-1400-txt.txt`（25 KB） | https://docs.fcc.gov/public/attachments/DA-26-1400A1.txt |
| fcc-doc-428724-release | ok | `d-fcc-doc-428724-release.txt`（4 KB） | https://docs.fcc.gov/public/attachments/DOC-428724A1.txt |
| fcc-da-26-1400-pdf | ok | `d-fcc-da-26-1400-pdf.txt`（28 KB） | https://docs.fcc.gov/public/attachments/DA-26-1400A1.pdf |
| fcc-da-26-1384-txt | ok | `d-fcc-da-26-1384-txt.txt`（49 KB） | https://docs.fcc.gov/public/attachments/DA-26-1384A1.txt |
| hn-algolia-ab853 | ok | — | https://hn.algolia.com/api/v1/search?query=California%20AI%20watermark&tags=story |
| hn-algolia-rtn | ok | — | https://hn.algolia.com/api/v1/search?query=reclaimthenet&tags=story |
| hn-item-starcloud | ok | — | https://hn.algolia.com/api/v1/items/51138182 |
| hn-item-river | ok | — | https://hn.algolia.com/api/v1/items/51136885 |
| hn-algolia-ca-ai-tools | failed：HTTP/1.1 400 Bad Request | — | https://hn.algolia.com/api/v1/search?query=California%20Outlaws%20Free%20AI%20Tools&tags=story&search_by_date=true |
| hn-algolia-ca-outlaws | ok | — | https://hn.algolia.com/api/v1/search?query=california-outlaws-ai-tools-without-image-tagging&tags=story |
| hn-algolia-ai-2027 | ok | — | https://hn.algolia.com/api/v1/search?query=AI%20tools%20secretly%20tag%20pictures&tags=story |
| qq-dabus | ok | `d-qq-dabus.txt`（3 KB） | https://news.qq.com/rain/a/20261231A03W3W00 |
| netease-dabus | ok | `d-netease-dabus.txt`（70 KB） | https://www.163.com/dy/article/LFDD2SUH05149VTA.html |
| starcloud-home | ok | `d-starcloud-home.txt`（5 KB） | https://www.starcloud.com/ |
| swillison-river | failed：HTTP/1.1 404 Not Found | — | https://simonwillison.net/2026/Dec/31/river-1-base/ |
| starcloud-3 | ok | `d-starcloud-3.txt`（4 KB） | https://www.starcloud.com/starcloud-3 |
| hn-item-51129875 | ok | — | https://hn.algolia.com/api/v1/items/51129875 |
| siliconangle-river | failed：HTTP/1.1 404 Not Found | — | https://siliconangle.com/2027/01/01/river-ai-releases-cutting-edge-river-1-base-model-developed-60-days/ |
| starcloud-hq-tour | ok | `d-starcloud-hq-tour.txt`（6 KB） | https://www.starcloud.com/starcloud-hq-tour-sourcery |
| starcloud-1 | ok | `d-starcloud-1.txt`（4 KB） | https://www.starcloud.com/starcloud-1 |
| sina-ithome-starcloud | ok | `d-sina-ithome-starcloud.txt`（11 KB） | https://finance.sina.com.cn/tech/digi/2027-01-01/doc-inkhcakr5632501.shtml |
| swillison-grok5-river | failed：HTTP/1.1 404 Not Found | — | https://simonwillison.net/2026/Dec/31/grok-5-and-river-1-base/ |
| xinhua-starcloud | ok | `d-xinhua-starcloud.txt`（1 KB） | https://my-h5news.app.xinhuanet.com/h5/article.html?articleId=20270101c6ec850df54e4bbebca1c462caf5083b |
| timesofai-river | ok | `d-timesofai-river.txt`（10 KB） | https://timesof.ai/2027/01/river-ai-releases-river-1-base-open-weight-model |
| aitldr-river | ok | `d-aitldr-river.txt`（6 KB） | https://ai-tldr.dev/models/river-1-base |
| swillison-grok5-river-1 | ok | `d-swillison-grok5-river-1.txt`（5 KB） | https://simonwillison.net/2026/Dec/31/grok-5-river-1 |

热度：`docs/2701/0101/sources/d-heat.json`

## 命中

### 「AB 853」（别名：SB 1000）

- `d-apcp-sb1000-analysis.txt`（19 处，列前 3）
  - 1：… SB 1000
  - 8：SB 1000 (Becker) – As Amended June 9, 2026
  - 53：… SB 1000
- `d-rtn-ab853-pdf.txt`（1 处）
  - 20：AB 853, Wicks. California AI Transparency Act.
- `d-rtn-ab853.txt`（4 处，列前 3）
  - 25：A one-liner in AB 853 [/documents/california-ab-853-ai-transparency-provenance-la…
  - 31：Another law, SB 1000 [/documents/california-sb-1000-ai-transparency-act-amendmen…
  - 41：The legislature knew about the problems before SB 1000 was even signed. The analysis of the Assembly privacy commi…
- `d-rtn-doc-ab853.txt`（2 处）
  - 1：California AB 853: AI Transparency Act Amendments on Content Provenance (PDF)
  - 17：California AB 853: AI Transparency Act Amendments on Content Provenance
- `d-rtn-doc-sb1000.txt`（2 处）
  - 1：California SB 1000 (Chapter 861): Amendments to the California AI Transparency…
  - 17：California SB 1000 (Chapter 861): Amendments to the California AI Transparency…
- `d-rtn-sb1000-pdf.txt`（1 处）
  - 21：SB 1000, Becker. California AI Transparency Act.

### 「DABUS」（别名：发明人）

- `d-ipc-view-6386.txt`（34 处，列前 3）
  - 114：2020年6月1日，史蒂芬·L·泰勒提出《国际申请进入中国国家阶段声明（发明）》，将“DABUS（中译名：达布斯）”列为发明人。同时，史蒂芬·L·泰勒出具声明称：“本案技术系由发明人达布斯发明，达布斯是一人工智能（A…
  - 116：…知识产权局先后于2020年7月9日、2020年10月26日、2021年1月7日发出补正通知书，指出“进入声明中未正确指明发明人”。针对上述补正通知，史蒂芬·L·泰勒先后于2020年9月24日、2020年12月17日、2021年3月22日提交了意见…
  - 118：2021年4月14日，国家知识产权局专利审查部门经初步审查，决定驳回本申请。主要理由为：本申请指明的发明人是一种人工智能系统，不符合2010年修正的《中华人民共和国专利法实施细则》（以下简称专利法实施细则）第十三条及《专利审查…
- `d-ipc-view-6410.txt`（11 处，列前 3）
  - 1：人工智能系统不能作为专利法意义上的发明人 - 最高人民法院知识产权法庭
  - 87：人工智能系统不能作为专利法意义上的发明人
  - 93：人工智能系统不能作为专利法意义上的发明人
- `d-netease-dabus.txt`（69 处，列前 3）
  - 1：最高法院：AI不能成为专利发明人|专利法|专利权|著作权|国家知识产权局_网易订阅
  - 251：最高法院：AI不能成为专利发明人
  - 275：史蒂芬·泰勒向包括中国在内的全球18个主要法域提出同族专利申请，同时出具声明：“本案技术系由发明人达布斯发明，达布斯是一人工智能（ArtificialIntelligence，AI）系统，且为本案的唯一发明人。
- `d-qq-dabus.txt`（6 处，列前 3）
  - 1：中国最高人民法院明确人工智能系统不能作为专利法意义上的发明人_腾讯新闻
  - 3：中国最高人民法院明确人工智能系统不能作为专利法意义上的发明人
  - 13：…haler）提起的发明专利申请驳回复审行政纠纷案作出终审判决，明确人工智能系统不属于民事主体，不能被认定为专利法意义上的发明人。该认定与目前全球大部分法域结果相同。

### 「River-1-Base」（别名：River AI）

- `d-aitldr-river.txt`（24 处，列前 3）
  - 1：River-1-Base: 2.66T Open MoE, Benchmarks, License | AI/TLDR
  - 18：…er=river-ai]/River-1 [/models/?maker=river-ai&line=river-1]/River-1-Base
  - 20：River-1-Base
- `d-hf-license.txt`（1 处）
  - 200：Copyright 2026 River AI Inc.
- `d-hf-model.txt`（40 处，列前 3）
  - 1：riverai-org/River-1-Base · Hugging Face
  - 76：River-1-Base [/riverai-org/River-1-Base]
  - 81：River AI 283
- `d-hf-readme.txt`（1 处）
  - 57：repo = "riverai-org/River-1-Base" # or local directory containing weights + these files
- `d-river-blog.txt`（38 处，列前 3）
  - 1：Introducing River-1-Base: Beyond Frontier Efficiency — River
  - 7：Dec 31, 2026 · The River AI Team
  - 9：Introducing River-1-Base Open-Weight Pretraining Beyond Frontier Efficiency
- `d-swillison-grok5-river-1.txt`（7 处，列前 3）
  - 1：Grok 5 and River-1-Base
  - 7：Grok 5 and River-1-Base
  - 33：And River-1-Base from a former-xAI co-founder
- `d-timesofai-river.txt`（13 处，列前 3）
  - 1：River AI Releases Open-Weight River-1-Base | Times of AI
  - 41：Home [/] / United States [/region/us] / River AI Releases 2.66-Trillion-Parameter Open-Weight Base Model
  - 45：River AI Releases 2.66-Trillion-Parameter Open-Weight Base Model

### 「Starcloud」（别名：FCC）

- `d-fcc-da-26-1384-txt.txt`（18 处，列前 3）
  - 38：…ration Technologies Corp., to Marlene H. Dortch, Secretary, FCC at 3 (filed May 29, 2026) (SpaceX May 29, 2026 Letter). Pr…
  - 52：…te Policy Manager, SpaceX, to Marlene H. Dortch, Secretary, FCC at 2 (filed Sep. 16, 2026) (SpaceX September 16, 2026 Lette…
  - 54：…dance for Weird Space Stuff, Notice of Proposed Rulemaking, FCC 26-13, at paras. 31-33 (rel. Mar. 5, 2026) (WSS NPRM).
- `d-fcc-da-26-1400-pdf.txt`（89 处，列前 3）
  - 9：Starcloud, Inc. ICFS File No. SAT…
  - 11：Application for License for Starcloud Orbital Call Sign: S00803
  - 31：Licensee/Grantee: Starcloud, Inc. …
- `d-fcc-da-26-1400-txt.txt`（40 处，列前 3）
  - 6：Starcloud, Inc.
  - 7：Application for License for Starcloud Orbital Data Center System
  - 17：ICFS File No(s): SAT-LOA-20260202-00073 Starcloud, Inc., Application for Launch and Operating Authority for t…
- `d-fcc-doc-428724-release.txt`（12 处，列前 3）
  - 3：FCC Authorizes a Second Set of Data Centers in Space
  - 4：Approves Starcloud to Operate 88,000 Orbital Data Centers — Advancing America’…
  - 6：… space. The FCC’s Space Bureau approved the application of Starcloud for authorization to operate a satellite constellation of u…
- `d-scn-starcloud.txt`（22 处，列前 3）
  - 1：FCC Grants Starcloud Backup Radio License for Satellites
  - 19：FCC Grants Starcloud Backup Radio Authority for a Planned 88,000-Satellite Orbit…
  - 33：…ews · revision 2, edited Dec 31, 2026 · Verify [/verify/fcc-starcloud-88000-satellite-orbital-data-center-license]
- `d-sina-ithome-starcloud.txt`（5 处，列前 3）
  - 84：…家 1 月 1 日消息，美国联邦通信委员会（FCC）昨日（2026 年 12 月 31 日）发布公告，批准英伟达投资的 Starcloud 公司建设太空数据中心，最多运营 8.8 万颗算力卫星。
  - 86：IT之家查询公开资料，Starcloud 是 FCC 批准的第二个太空数据中心网络，首个获批企业为 SpaceX，于 2026 年 11 月获批。SpaceX …
  - 88：Starcloud 总部位于华盛顿州雷德蒙德，是英伟达 Inception 初创企业计划的成员，其打造的 Starcloud-1 卫星于 …
- `d-starcloud-1.txt`（54 处，列前 3）
  - 1：Starcloud-1 by Starcloud
  - 5：Government [https://www.starcloud.com/government]
  - 9：Careers [https://starcloud.octbr.ai/]
- `d-starcloud-3.txt`（56 处，列前 3）
  - 1：Starcloud-3 by Starcloud
  - 5：Government [https://www.starcloud.com/government]
  - 9：Careers [https://starcloud.octbr.ai/]
- `d-starcloud-home.txt`（67 处，列前 3）
  - 5：Government [https://www.starcloud.com/government]
  - 9：Careers [https://starcloud.octbr.ai/]
  - 13：Starcloud-1
- `d-starcloud-hq-tour.txt`（62 处，列前 3）
  - 1：Nvidia GPUs in Orbit: Inside Starcloud’s $2B Factory - Starcloud
  - 5：Government [https://www.starcloud.com/government]
  - 9：Careers [https://starcloud.octbr.ai/]
