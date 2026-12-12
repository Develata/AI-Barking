# a 组取证索引（barking digest，2026-12-13T00:01:40+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| a-ercot-release | ok | `a-a-ercot-release.txt`（17 KB） | https://www.ercot.com/news/release/12102026-ercot-publishes-data |
| a-ercot-rfi | ok | `a-a-ercot-rfi.txt`（15 KB） | https://www.ercot.com/about/legal/data-center-impact-rfi |
| ercot-cover | ok | `a-ercot-cover.txt`（6 KB） | https://www.ercot.com/files/docs/2026/12/10/Cover-Letter-for-PUC-Filing-of-Data-Center-State-and-Community-Impact-Report.pdf |
| ercot-report | ok | `a-ercot-report.txt`（331 KB） | https://www.ercot.com/files/docs/2026/12/10/ERCOT-Data-Center-State-and-Community-Impact-Report-2026-.pdf |
| ercot-impact-page | ok | `a-ercot-impact-page.txt`（15 KB） | https://www.ercot.com/about/legal/data-center-impact-report |
| puc-search | ok | `a-puc-search.txt`（2 KB） | https://interchange.puc.texas.gov/search/filings/?UtilityType=Electric&ProjectNumber=59142 |
| puc-project-a | failed：HTTP/1.1 404 Not Found | — | https://interchange.puc.texas.gov/Project/59142 |
| ercot-batchzero | ok | `a-ercot-batchzero.txt`（82 KB） | https://www.ercot.com/files/docs/2026/12/10/Batch_Zero_Verification_and_Audit_Report_2026-12-10-.pdf |
| puc-project-b | failed：HTTP/1.1 404 Not Found | — | https://www.puc.texas.gov/industry/projects/electric/59142/59142.aspx |
| puc-59142-filings | ok | `a-puc-59142-filings.txt`（3 KB） | https://interchange.puc.texas.gov/search/filings/?ProjectNumber=59142 |
| puc-59142-items | ok | `a-puc-59142-items.txt`（21 KB） | https://interchange.puc.texas.gov/search/filings/?ControlNumber=59142&ItemMatch=0&SortOrder=Ascending |
| puc-item-100 | ok | `a-puc-item-100.txt`（3 KB） | https://interchange.puc.texas.gov/search/documents/?controlNumber=59142&itemNumber=100 |
| puc-item-101 | ok | `a-puc-item-101.txt`（3 KB） | https://interchange.puc.texas.gov/search/documents/?controlNumber=59142&itemNumber=101 |
| puc-101-p2 | ok | `a-puc-101-p2.txt`（163 KB） | https://interchange.puc.texas.gov/Documents/59142_101_1708813.PDF |
| puc-100-bz | ok | `a-puc-100-bz.txt`（161 KB） | https://interchange.puc.texas.gov/Documents/59142_100_1708798.PDF |
| puc-101-p1 | failed：PDF 转换失败（无可提取文本，可能是扫描件），PDF 已保存 | — | https://interchange.puc.texas.gov/Documents/59142_101_1708812.PDF |
| techmeme-search | ok：按 windows-1252 解码 | `a-techmeme-search.txt`（1 KB） | https://www.techmeme.com/search?q=ERCOT |
| cls-ercot | ok | `a-cls-ercot.txt`（6 KB） | https://www.cls.cn/detail/2560305 |
| qq-ercot-1 | ok | `a-qq-ercot-1.txt`（2 KB） | https://news.qq.com/rain/a/20261211A0GAPR00 |
| qq-ercot-2 | ok | `a-qq-ercot-2.txt`（8 KB） | https://news.qq.com/rain/a/20261212A090UT00 |
| bloomberg-ercot | ok | `a-bloomberg-ercot.txt`（13 KB） | https://www.bloomberg.com/news/articles/2026-12-11/most-data-centers-planned-for-texas-don-t-yet-have-customers |

热度：`docs/2612/1211/sources/a-heat.json`

## 命中

### 「ERCOT」（别名：得州电力可靠性委员会、德州电网）

- `a-a-ercot-release.txt`（43 处，列前 3）
  - 1：ERCOT Publishes Data Center State and Community Impact Report and…
  - 5：[https://www.ercot.com]
  - 7：About ERCOT [/about]
- `a-a-ercot-rfi.txt`（41 处，列前 3）
  - 5：[https://www.ercot.com]
  - 7：About ERCOT [/about]
  - 9：About ERCOT [/about]
- `a-bloomberg-ercot.txt`（1 处）
  - 1：Texas Data Center Projects Lack Customers, ERCOT Report Shows Uncertainty - Bloomberg
- `a-cls-ercot.txt`（6 处，列前 3）
  - 36：①得州电力可靠性委员会报告显示，申请接入电网的429个数据中心项目中约67%尚未找到客户；
  - 41：当地时间周四，得州电力可靠性委员会(ERCOT)公布的两份报告显示，在申请接入该州电网的429个数据中心项目中，有286个尚未找到客户，占比约67%。
  - 53：ERCOT表示，在首批大型负荷接入资格审核中，共有18个数据中心项目未能满足相关要求，被取消纳入Batch Zero流程的资格，涉…
- `a-ercot-batchzero.txt`（195 处，列前 3）
  - 13：© 2026 ERCOT. All rights reserved.
  - 69：© 2026 ERCOT. All rights reserved. …
  - 83：© 2026 ERCOT. All rights reserved. …
- `a-ercot-cover.txt`（25 处，列前 3）
  - 7：… ercot.com
  - 23：Re: PUC Project No. 59142, Review of ERCOT’s Interconnection Processes for Large Loads
  - 24：– ERCOT Data Center State and Community Impact Report
- `a-ercot-impact-page.txt`（41 处，列前 3）
  - 5：[https://www.ercot.com]
  - 7：About ERCOT [/about]
  - 9：About ERCOT [/about]
- `a-ercot-report.txt`（190 处，列前 3）
  - 8：Electric Reliability Council of Texas, Inc. (ERCOT), in consultation with the
  - 17：Electric Reliability Council of Texas (ERCOT)
  - 18：…d in 1970, the Electric Reliability Council of Texas, Inc. (ERCOT) is an independent, not-for-
- `a-puc-100-bz.txt`（289 处，列前 3）
  - 26：… ercot.com
  - 41：Re : PUC Project No . 59142 , Review of ERCOT ' s Interconnection Processes for Large Loads
  - 42：ERCOT Batch Zero Eligibility Verification and Audit Report
- `a-puc-101-p2.txt`（128 处，列前 3）
  - 1：ercot9 …
  - 48：Source: ERCOT State and Community Impact RFI, Sep-Oct 2026: Left: loads l…
  - 66：ercot9 …
- `a-puc-59142-items.txt`（47 处，列前 3）
  - 37：Case Style REVIEW OF ERCOT'S INTERCONNECTION PROCESSES FOR LARGE LOADS
  - 89：…nt Comments of Google LLC and Lancium LLC as it pertains to ERCOT's Large Load Process Reforms
  - 99：PROJECT NO. 59142_REVIEW OF ERCOT'S INTERCONNECTION PROCESSES FOR LARGE LOADS_SCHAPER ENERGY …
- `a-puc-item-100.txt`（3 处）
  - 39：Filing Party ERCOT
  - 41：Case Style REVIEW OF ERCOT'S INTERCONNECTION PROCESSES FOR LARGE LOADS
  - 43：Filing Description ERCOT BATCH ZERO ELIGIBILITY VERIFICATION AND AUDIT REPORT
- `a-puc-item-101.txt`（3 处）
  - 39：Filing Party ERCOT
  - 41：Case Style REVIEW OF ERCOT'S INTERCONNECTION PROCESSES FOR LARGE LOADS
  - 43：Filing Description ERCOT’S DATA CENTER STATE AND COMMUNITY IMPACT REPORT
- `a-qq-ercot-1.txt`（1 处）
  - 11：…据中心项目中，有三分之二尚未落实客户，这一情况凸显出人工智能(AI)基础设施建设速度面临不确定性。德州电力可靠性委员会(Ercot)周四晚间发布的报告显示，在429个申请接入电网的设施中，有286个尚未落实客户，占比67%。Ercot公布的数据来自应…
- `a-qq-ercot-2.txt`（4 处，列前 3）
  - 11：12月10日，美国得州电力可靠性委员会（ERCOT）发布两份审计报告，揭开了AI数据中心投资热潮与商业现实之间的巨大落差。在申请接入该州电网的429个数据中心项目中，28…
  - 17：ERCOT的审计结果显示，429个申请接入电网的数据中心项目合计申请了177.4吉瓦的电网容量，约为得州电网目前91.1吉瓦历史峰…
  - 23：…公共资源负担的担忧日益加剧。休斯敦大学能源研究员Ed Hirs警告，如果按照现有规则将这些项目全部纳入电力市场，可能推高ERCOT市场所有消费者的电力成本。

### 「59142」（别名：PUC Project No. 59142、项目号）

- `a-bloomberg-ercot.txt`（1 处）
  - 285：…s://interchange.puc.texas.gov/search/filings/?ControlNumber=59142] published late on Thursday.
- `a-ercot-batchzero.txt`（9 处，列前 3）
  - 112：Commission Staff (through memorandums filed in Project No. 59142, Review of ERCOT’s
  - 141：… April 12, and May 6, 2026 memorandums filed in Project No. 59142, Review of ERCOT’s Interconnection
  - 239：…OT’s Interconnection Processes for Large Loads, Project No. 59142, Electric Reliability Council of Texas, Inc.’s
- `a-ercot-cover.txt`（1 处）
  - 23：Re: PUC Project No. 59142, Review of ERCOT’s Interconnection Processes for Large Load…
- `a-puc-100-bz.txt`（17 处，列前 3）
  - 9：Control Number - 59142
  - 41：Re : PUC Project No . 59142 , Review of ERCOT ' s Interconnection Processes for Large L…
  - 273：…ommission Staff ( through memorandums filed in Project No . 59142 , Review of ERCOT 's
- `a-puc-59142-items.txt`（127 处，列前 3）
  - 13：Filings for 59142
  - 52：[/search/exportfilings/?ControlNumber=59142&ItemMatch=0&SortBy=ItemNumber&SortOrder=Ascending]
  - 57：[/search/filings/?ControlNumber=59142&ItemMatch=0&SortBy=ItemNumber&SortOrder=Descending]
- `a-puc-item-100.txt`（3 处）
  - 13：Case 59142-100
  - 51：59142_100_1708797 [https://interchange.puc.texas.gov/Documents/59…
  - 57：59142_100_1708798 [https://interchange.puc.texas.gov/Documents/59…
- `a-puc-item-101.txt`（4 处，列前 3）
  - 13：Case 59142-101
  - 51：59142_101_1708811 [https://interchange.puc.texas.gov/Documents/59…
  - 57：59142_101_1708812 [https://interchange.puc.texas.gov/Documents/59…

### 「Batch Zero」（别名：批次零、首批）

- `a-a-ercot-release.txt`（8 处，列前 3）
  - 1：…Publishes Data Center State and Community Impact Report and Batch Zero Eligibility Verification Report
  - 439：…Publishes Data Center State and Community Impact Report and Batch Zero Eligibility Verification Report
  - 441：…: the Data Center State and Community Impact Report and the Batch Zero Eligibility Verification Report.
- `a-a-ercot-rfi.txt`（1 处）
  - 455：…luding responses from 245 Large Loads (75 MW and up) in the Batch Zero interconnection process. On December 10, 2026, ERCOT issued…
- `a-cls-ercot.txt`（1 处）
  - 53：ERCOT表示，在首批大型负荷接入资格审核中，共有18个数据中心项目未能满足相关要求，被取消纳入Batch Zero流程的资格，涉及约11.2吉瓦的用电需求。另外，234个大型项目通过了资格审核。
- `a-ercot-batchzero.txt`（141 处，列前 3）
  - 6：Batch Zero Eligibility
  - 14：Batch Zero Eligibility Verification and Audit Report …
  - 24：1.2. Scope of the Batch Zero Verification and Audit Process ............................…
- `a-ercot-cover.txt`（1 处）
  - 43：…ers classified as Large Loads (75 MW or greater) in ERCOT’s Batch Zero interconnection
- `a-ercot-impact-page.txt`（1 处）
  - 455：…luding responses from 245 Large Loads (75 MW and up) in the Batch Zero interconnection process. On December 10, 2026, ERCOT issued…
- `a-ercot-report.txt`（25 处，列前 3）
  - 123：more) eligible to continue in the Batch Zero process responding, and only 32 Medium Loads
  - 126：…er of the facilities were deemed eligible to proceed in the Batch Zero interconnection
  - 447：unable to answer”). Information gathered through the Batch Zero interconnection process, including
- `a-puc-100-bz.txt`（161 处，列前 3）
  - 42：ERCOT Batch Zero Eligibility Verification and Audit Report
  - 46：issued the attached Batch Zero Eligibility Verification and Audit Report. ERCOT prepared t…
  - 61：As part of the Batch Zero process, Large Loads are classified into two load categorie…
- `a-puc-101-p2.txt`（5 处，列前 3）
  - 1367：studied load in the Batch Zero process and not yet energized at 60 kV or above; and Medium…
  - 1483：Batch Zero: ERCOT's initial interconnection process for Large Loads of…
  - 1960：…Electric Reliability Council of Texas (Billo, J.). Item 14: Batch Zero Update, Board of Directors
- `a-puc-59142-items.txt`（20 处，列前 3）
  - 279：PGRR145 & ERCOT BATCH ZERO CRITERIA CONSIDERATION
  - 409：DCC Comments on Net Metering Arrangements in Batch Zero
  - 459：…nia LLC's Comments on Commission Consideration of PGRR 145, Batch Zero Process for Large Load Interconnections
- `a-puc-item-100.txt`（1 处）
  - 43：Filing Description ERCOT BATCH ZERO ELIGIBILITY VERIFICATION AND AUDIT REPORT
- `a-qq-ercot-2.txt`（1 处）
  - 21：在首批大型负荷接入资格审核中，18个数据中心项目未能满足相关要求，被取消纳入Batch Zero流程的资格，涉及约11.2吉瓦的用电需求。234个大型项目通过了资格审核。审核标准涵盖土地控制权、长期设备采购、财务担保…

### 「无终端客户」（别名：end-use customer、客户）

- `a-cls-ercot.txt`（14 处，列前 3）
  - 1：AI基建热潮遭遇现实考验 得州近七成待接入电网的数据中心尚未找到客户
  - 24：AI基建热潮遭遇现实考验 得州近七成待接入电网的数据中心尚未找到客户
  - 36：①得州电力可靠性委员会报告显示，申请接入电网的429个数据中心项目中约67%尚未找到客户；
- `a-ercot-batchzero.txt`（4 处，列前 3）
  - 324：binding agreement with an end-use customer, if applicable, and that it had posted the
  - 716：… conclusions; evaluated site control evidence, end-use customer contracts,
  - 945：End-use customer End-use customer status, or binding …
- `a-ercot-report.txt`（8 处，列前 3）
  - 410：and two-thirds have no end-use customer under contract.
  - 431：• Two-thirds of facilities have no end-use customer under contract. Large Loads are three
  - 4261：Two-thirds of facilities (67%) do not have an end-use customer for their computing capacity,
- `a-puc-100-bz.txt`（4 处，列前 3）
  - 480：binding agreement with an end-use customer, if applicable, and that it had posted the
  - 858：… ~ conclusions; evaluated site control evidence, end-use customercontracts,
  - 1093：End-use customer End-use customer status, or binding …
- `a-puc-101-p2.txt`（9 处，列前 3）
  - 1247：Two-thirds of facilities (67%) do not have an end-use customer for their computing capacity,
  - 1269：…the past 24 months or expected in future, and whether their end-use customers are
  - 1277：Rl. Two-thirds of facilities do not currently have an end-use customer
- `a-qq-ercot-1.txt`（3 处）
  - 1：德州三分之二申请接入电网的数据中心项目尚无客户_腾讯新闻
  - 3：德州三分之二申请接入电网的数据中心项目尚无客户
  - 11：【德州三分之二申请接入电网的数据中心项目尚无客户】财联社12月11日电，据德克萨斯州电网运营商称，申请接入该州电网的数据中心项目中，有三分之二尚未落实客户，这一情况凸显…
- `a-qq-ercot-2.txt`（9 处，列前 3）
  - 1：AI算力基建的现实检验：得州近七成项目未签约客户，Nscale融资承压_腾讯新闻
  - 3：AI算力基建的现实检验：得州近七成项目未签约客户，Nscale融资承压
  - 11：…告，揭开了AI数据中心投资热潮与商业现实之间的巨大落差。在申请接入该州电网的429个数据中心项目中，286个尚未找到终端客户，占比约67%。与此同时，英伟达投资的英国AI云服务商Nscale因融资进度不及预期，已从12月9日起分阶段放缓其位于西…

### 「91.1」（别名：177.4、184.3、108）

- `a-cls-ercot.txt`（1 处）
  - 63：…请了177.4吉瓦的电网容量。开发商预计，到2032年，这些设施的总峰值用电需求可能达到184.3吉瓦，约为得州电网目前91.1吉瓦历史峰值的两倍。该预测还包括部分项目的自备电力。
- `a-ercot-report.txt`（17 处，列前 3）
  - 129：…33 total responses received are analyzed here, representing 177.4 GW of requested grid
  - 143：The requested grid demand of survey respondents (177.4 GW) is significantly larger than the
  - 146：Respondents' combined 2032 gross peak demand (184.3 GW) is about twice the grid's all-
- `a-puc-101-p2.txt`（31 处，列前 3）
  - 49：…ost advanced status bubbles Total 429 177.4
  - 90：…= no item reported (279): 0% = Responded 429 177.4
  - 156：…g to apply and all items Total 429 177.4
- `a-qq-ercot-2.txt`（1 处）
  - 17：ERCOT的审计结果显示，429个申请接入电网的数据中心项目合计申请了177.4吉瓦的电网容量，约为得州电网目前91.1吉瓦历史峰值的两倍。开发商预计，到2032年，这些设施的总峰值用电需求可能达到184.3吉瓦。

### 「4万亿」（别名：trillion、214 billion、2140亿、25%）

- `a-cls-ercot.txt`（1 处）
  - 65：开发商报告的相关项目计划投资规模约为4万亿美元，其中约1.5万亿美元与得州企业或居民有关。不过，这些数字反映的是项目申报和计划规模，并非已经落实的投资。
- `a-ercot-report.txt`（34 处，列前 3）
  - 178：South (49 GW, 28%), North (45 GW, 25%), and Houston (10 GW, 6%) (Figure B.1.2).
  - 331：Respondents plan about $4.0 trillion of capital investment, about 37% of it linked to Texas
  - 336：• Respondents plan about $4.0 trillion of capital investment, about $1.5 trillion of it linked to
- `a-puc-101-p2.txt`（11 处，列前 3）
  - 4：…ter of expected assistance is confirmed. About $54 billion (25%) is approved or under an
  - 13：… of capital would be restated to about $6.25 million, the 6.25% state sales
  - 41：… I13.9 A (25%)
- `a-qq-ercot-2.txt`（3 处）
  - 19：然而，在申报的4万亿美元投资规模中——这一数字反映的是项目满产计划，并非已落实投资——多数项目仍停留在"土地+电力"的锁定阶段，而非"客户+…
  - 37：…：企业必须在项目产生收入之前，投入巨额资金采购图形处理器（GPU）和建设基础设施。在美联储本周将基准利率上调至4%至4.25%区间、且2027年可能进一步加息的背景下，高融资成本使这一模式更加脆弱。
  - 55：第四，公共成本是否可控。 得州项目申报的4万亿美元投资中，约5%预计来自公共援助，总额可能超过2000亿美元。随着监管趋严和居民反对声音上升，税收减免政策的可持续性面…

### 「11,237」（别名：18个、286、429）

- `a-bloomberg-ercot.txt`（1 处）
  - 285：Of the 429 facilities seeking a connection, 286, or 67%, don’t yet have a customer lined up, the Electric R…
- `a-cls-ercot.txt`（6 处，列前 3）
  - 36：①得州电力可靠性委员会报告显示，申请接入电网的429个数据中心项目中约67%尚未找到客户；
  - 41：当地时间周四，得州电力可靠性委员会(ERCOT)公布的两份报告显示，在申请接入该州电网的429个数据中心项目中，有286个尚未找到客户，占比约67%。
  - 49：18个数据中心项目未通过审核
- `a-ercot-batchzero.txt`（2 处）
  - 280：… 344 180,072 18 11,237
  - 849：… 344 180,072 18 11,237
- `a-ercot-report.txt`（35 处，列前 3）
  - 128：… that extended past the data extraction date. Consequently, 429 of
  - 193：normal operations. Of the 429 sites, only 51 plan enough on-site primary generation to
  - 306：• About one in three facilities (148 of 429) report a public water commitment, covering roughly
- `a-puc-100-bz.txt`（3 处）
  - 127：… 344 180,072 18 11,237 _
  - 434：… 344 180,072 18 11,237
  - 991：… 344 180,072 18 11,237
- `a-puc-101-p2.txt`（52 处，列前 3）
  - 49：…t its most advanced status bubbles Total 429 177.4
  - 50：show the share of a11429 loads. Right: estimated value over project life (SB. undisc…
  - 86：…ce: ERCOT State and Community Impact RFI. Sep-Oct 2026, n = 429 loads (177,4 GW): loads with no
- `a-qq-ercot-1.txt`（1 处）
  - 11：…尚未落实客户，占比67%。Ercot公布的数据来自应州长Greg Abbott要求开展的一项审查。Ercot表示，将推迟18个开发项目，这些项目的预计电力需求为11吉瓦，相当于近12座传统核反应堆的发电能力。接受审查的大多数项目符合相关标准，共计…
- `a-qq-ercot-2.txt`（4 处，列前 3）
  - 11：…OT）发布两份审计报告，揭开了AI数据中心投资热潮与商业现实之间的巨大落差。在申请接入该州电网的429个数据中心项目中，286个尚未找到终端客户，占比约67%。与此同时，英伟达投资的英国AI云服务商Nscale因融资进度不及预期，已从12月9日起…
  - 17：ERCOT的审计结果显示，429个申请接入电网的数据中心项目合计申请了177.4吉瓦的电网容量，约为得州电网目前91.1吉瓦历史峰值的两倍。开发商预计，…
  - 19：…留在"土地+电力"的锁定阶段，而非"客户+订单"的落地阶段。根据开发商自行申报的数据，仅142个项目已确定终端客户，其余286个项目尚未签订任何用户合同。需注意的是，该客户数据由开发商自行提交，尚未经过独立核实。
