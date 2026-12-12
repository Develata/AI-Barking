# A 组取证清单：ERCOT 12-10 提交 PUC 的《Data Center State and Community Impact Report》（项目号 59142）

> 核验时间：2026-12-12 23:46–00:40 北京时间（UTC+8）。一手存档见本目录 `a-*`，当场截图见 `docs/2612/1211/images/01-*.png`–`12*.png`（12 张，逐张目视确认文字清晰、表头/单位/图例在框内、无抓取者账号信息）。
> 一手原件：ERCOT 报告 PDF（146 页）`https://www.ercot.com/files/docs/2026/12/10/ERCOT-Data-Center-State-and-Community-Impact-Report-2026-.pdf`；封面信（2 页）`https://www.ercot.com/files/docs/2026/12/10/Cover-Letter-for-PUC-Filing-of-Data-Center-State-and-Community-Impact-Report.pdf`；同批 Batch Zero 核验报告（26 页）`https://www.ercot.com/files/docs/2026/12/10/Batch_Zero_Verification_and_Audit_Report_2026-12-10-.pdf`。PUC 卷宗同件：Item 101（影响报告，拆两份 149 页）、Item 100（Batch Zero 报告，69 页）。

## 事实清单

> 引号说明：PDF 原文用弯引号 “ ”，下表摘句逐字照录（含标点与大小写）；页码均为 PDF 页码（影响报告 PDF 页码＝印刷页码；Batch Zero 报告 PDF 页码＝印刷页码＋3）。

| 说法 | 级 | 一手来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 分母/单位/条件/时区 | 状态 |
|---|---|---|---|---|---|---|
| A1 报告标题、提交方、提交日期与 PUC 项目号 59142 | L1 | `https://www.ercot.com/files/docs/2026/12/10/ERCOT-Data-Center-State-and-Community-Impact-Report-2026-.pdf`（`a-ercot-report.pdf`）；封面信 `a-ercot-cover.pdf`；PUC 卷宗 `https://interchange.puc.texas.gov/search/documents/?controlNumber=59142&itemNumber=101`（`a-puc-item-101.html`） | 封面："Data Center State and Community Impact Report" / "2026" / "DECEMBER 10, 2026" / "ERCOT in consultation with the Public Utility Commission of Texas and the Texas Water Development Board"；封面信抬头："Re: PUC Project No. 59142, Review of ERCOT's Interconnection Processes for Large Loads – ERCOT Data Center State and Community Impact Report"，落款 "December 10, 2026"，签署 "Chad V. Seely, SVP, Regulatory Policy, General Counsel, and Chief Compliance Officer"；PUC 条目页："Case 59142-101" / "File Stamp 12/10/2026" / "Filing Party ERCOT" / "Filing Description ERCOT'S DATA CENTER STATE AND COMMUNITY IMPACT REPORT" | `01-ercot-report-cover.png`；`08-cover-letter-puc-59142.png`；`11-puc-item-101.png` | 提交方 ERCOT（得州电网运营商，非 PUC 自己）；报告 **146 页**；PUC 卷宗同件拆成 2 个 PDF 共 **149 页**（1–100、101–149），另有 1 个 ZIP。PDF 元数据 CreationDate：报告 2026-12-11 02:58:24 +08（＝12-10 12:58 CST）、封面信 05:42:26 +08（＝12-10 15:42 CST）、PUC 副本 06:32–06:44 +08（＝12-10 16:32–16:44 CST）。PUC File Stamp 只给日期 12/10/2026，**未给时刻** | 已找到 |
| A2a 429 个项目、286 个（67%）无终端客户 | L1 | `a-ercot-report.pdf` 第 4、121 页（`a-ercot-report.txt` 第 128–129、4291–4295 行） | "Consequently, 429 of the 433 total responses received are analyzed here, representing 177.4 GW of requested grid demand."；"Most facilities are seeking interconnection before they have a customer. 286 of 429 facilities (67%), holding 61% of requested grid demand, report no end-use customer for their computing capacity. 39 facilities (9%) have customers for part of their capacity, and 104 (24%) have customers for all of it (Figure F.1.1)." | `04-report-f1-no-customer.png` | 分母是 **429 个已分析的项目**（433 份回函收到、4 份晚到未纳入；RFI 发给 465 家，回函率 93%）。"客户"指 "end-use customer for their computing capacity"（算力终端客户），不是电力合同、也不是并网协议。统计口径是开发商在 **2026 年 10 月**的申报时点 | 已找到 |
| A2b 这 286 个合计约 108GW | L1（数字为派生） | `a-ercot-report.pdf` 第 121 页；派生口径核对见 `a-ercot-report.txt` 第 4293 行 | 报告原句只给份额："holding 61% of requested grid demand"。**全文无 "108 GW" 或 "107.9 GW" 字样**（`grep -n "108"` 仅命中页码）。61% × 177.4 GW = 108.2 GW | —（无对应原文图；沿用 `04-report-f1-no-customer.png`） | 177.4 GW 是 "requested grid demand"（各项目自报的最大非同时性取电需求之和），不是并网容量、不是用电量。108 GW 系按 61% 折算，属**派生值**；英文稿写作 "roughly 108 gigawatts"（Yahoo）、图表标 107.9（Daily Cortex 转载 ERCOT Figure F.1.1） | 部分支持 |
| A2c 177.4GW、2032 年 184.3GW、历史峰值 91.1GW | L1 | `a-ercot-report.pdf` 第 4、5、31 页 | "The requested grid demand of survey respondents (177.4 GW) is significantly larger than the total system demand ERCOT serves today."；"By 2032, respondents expect a combined gross peak demand (grid demand plus on-site supply) of 184.3 GW, roughly twice the highest demand the ERCOT grid has recorded (91.1 GW, July 22, 2026)…Serving this load would result in a total 2032 system demand level that is three times ERCOT's historical peak demand."；第 31 页："about five times ERCOT's record hourly peak of 91.1 GW, set on July 22, 2026" | `02-report-power-177gw-full.png` | 三个数不同口径：177.4 GW＝申请取电上限之和（非同时）；184.3 GW＝2032 年毛峰值（含自备电源，且是各项目峰值简单相加、**不保证同一小时**）；91.1 GW＝2026-07-22 出现的**小时峰值纪录**。184.3 GW 只在 425 个项目上有 2032 峰值估计 | 已找到 |
| A2d 计划投资约 4 万亿美元 | L1（自报） | `a-ercot-report.pdf` 第 9、91 页 | "Respondents plan about $4.0 trillion of capital investment at full buildout…"；"Respondents expect about $4.0 trillion of gross capital investment at full buildout (423 facilities reporting a value). Large Loads account for 96% of it ($3.8 trillion) (Figure A.1.1)." | `05-report-a3-25pct.png`（同页 A.3 段，投资额在正文）→ 实为第 91 页，**未单截**（后补，文字见 `a-ercot-report.txt` 第 3211、3393 行） | 分母 **423 个填报了金额的项目**（不是 429）；"at full buildout"＝满产时的计划值，非已投、非合同额；约 1.5 万亿（37%）被开发商归到得州企业或居民 | 已找到 |
| A3a 「结论完全基于开发商自报、ERCOT 未独立核实」 | L1 | `a-ercot-report.pdf` 第 4 页（Executive Summary 首段） | "Importantly, the conclusions in this report are based entirely on responses provided by developers and have not been independently verified by ERCOT (see Key Caveats below)." | `02-report-power-177gw-full.png`（说明：该图同时含 A2c 的三个数与 131GW） | 位于正文 PDF 第 4 页 Executive Summary 首段（"POWER" 标题之前），非附录；第 12 页另有同义表述 | 已找到 |
| A3b 「申请总量高估最终接入量」 | L1 | `a-ercot-report.pdf` 第 12 页 KEY CAVEATS；封面信第 2 页 | "All data in this report were provided by the responding data center developers and have not been independently verified by ERCOT."；"The total amount of requested grid demand overstates what will connect, since it is highly unlikely every project will be built, and those that do energize may not reach planned demand on schedule. Totals are sums of individual submissions (not an ERCOT load forecast)…"；封面信："Totals are likely overstated, as it's highly unlikely every data center project will be built, and those that energize may not reach planned demand on schedule." | `03-report-key-caveats-full.png`；`09-cover-letter-caveats.png` | "overstates what will connect" 的对象是 **requested grid demand 合计**；报告另注明 17% 的答案是 "N/A or unable to answer"，部分题只能当下限读（如冷却题回收率 59%） | 已找到 |
| A4a 18 个项目、11,237MW 未通过 Batch Zero 核验 | L1 | `a-ercot-batchzero.pdf` PDF 第 7 页（印刷 4）Table 1、PDF 第 14 页（印刷 11）4.1 节（PUC Item 100 同件 `a-puc-100-bz.pdf`） | "ERCOT's Batch Zero Verification concluded that 234 Large Loads conditionally classified in the Batch Zero Process are qualified for inclusion and 18 are disqualified."；表 1："Total 344 180,072 18 11,237"（Qualified 344 个 / 180,072 MW；Disqualified 18 个 / 11,237 MW）；分路径："Base load – 9.2.1.1(1)(e) 57 31,215 12 7,589"、"Studied load – 9.2.1.2(1) 136 107,296 6 3,648" | `06-batchzero-table1-full.png` | 18 个＝12 个 "advancing" 基载路径（7,589 MW）＋6 个待研究负荷（3,648 MW），合计 11,237 MW。ERCOT 新闻稿另给 "234 (155,555 MW) of the 252 (166,798 MW)" —— **252＝344−110**（110 个在州长 8-3 信前已通电、不在核验范围），两套数不矛盾 | 已找到 |
| A4b 被剔除原因是土地控制权、长周期设备订单、财务担保 | L1 | `a-ercot-batchzero.pdf` PDF 第 8 页（印刷 5）、PDF 第 18 页（印刷 15） | 第 5 页（印刷）："The most common eligibility deficiencies identified in the Batch Zero Verification were the ILLE's inability to demonstrate according to the Planning Guide requirements and deadlines: site control, that long-lead-time equipment had been ordered and would be delivered before the ILLE's requested Initial Energization date, that it had entered into a binding agreement with an end-use customer, if applicable, and that it had posted the required financial security for system upgrades in a form compliant with Section 9."；第 15 页（印刷）："Across eligibility paths, ERCOT observed four recurring issues: (1) inability to establish an ILLE's relationship with an Eligibility Affiliate or non-affiliated third-party relied upon to satisfy an eligibility criterion; (2) inability to demonstrate site control over parcels sufficient for the planned Load Facilities; (3) inability to establish necessary long-lead-time equipment had been ordered and would be delivered before Initial Energization; and (4) inability to confirm the amount of financial security posted." | `07-batchzero-deficiencies.png` | "反复出现的四类问题"里**没有「开发进度」**，第一类是**关联方/第三方关系**；而「与终端客户的约束性协议（如适用）」被明列为常见缺项之一。剔除判据（PDF 第 15 页，印刷 12）：证据仍不满足某一项；未按时完整回函；发现见证材料实质失实。长周期设备定义：交期 ≥18 个月且须在申请初始通电日前到货安装 | 已找到 |
| A4c 「Batch Zero」是什么、名单是否公开 | L1 | `a-ercot-batchzero.pdf` PDF 第 1–2、5、18 页；ERCOT 新闻稿 `a-ercot-release.html` | "Batch Zero Process is a one-time, transitional study of the reliability impacts of Large Loads (projects of 75 megawatts (MW) or more)…through approval of ERCOT's Planning Guide Revision Request (PGRR) 145"；"A total of 362 Large Loads were conditionally classified in the Batch Zero Process"；"The following discussions regarding the results for each eligibility path are limited to factors relevant to ERCOT's ultimate determinations and do not disclose Protected Information." | `06-batchzero-table1-full.png` | Batch Zero＝大型负荷（≥75MW）分批并网研究的第一批，PGRR 145 于 2026-06-18 获 PUC 批准、7-11 生效；362 个有条件分类（ERCOT 影响报告第 31 页另给 66.4GW 基载 / 127.9GW 待研究）。**报告不点名任何项目**，只给按路径汇总的数量与 MW；个体数据属保护信息 | 已找到 |
| A5a 4 万亿美元对应 2,140 亿美元公共补贴 | L1（自报） | `a-ercot-report.pdf` 第 9、91、97 页 | "Respondents plan about $4.0 trillion of capital investment at full buildout and expect about $214 billion of state, local, and federal assistance over the life of their projects, equal to about 5% of that total investment."；"Of the 429 facilities, 150 (35%) expect at least one form of assistance…Together they expect about $214 billion over the life of their projects: $168 billion (79%) from the state, $44 billion from local entities and $2 billion from federal or other sources." | `05-report-a3-25pct.png` | 补贴口径＝**项目全生命周期内预期的州+地方+联邦援助**，仅 **150/429（35%）** 家报告有补贴；主要是州销售税豁免（约 1,670 亿，78%）与 Chapter 312 房产税减免（420 亿）。报告自身不一致：第 91 页写州级 "$167 billion (78%)"，第 97 页写 "$168 billion (79%)"，引用时须择一并注明页码 | 已找到 |
| A5b 其中只有 25% 已获批或签了执行协议 | L1（自报） | `a-ercot-report.pdf` 第 91、98 页 | "Only a quarter of expected financial assistance is confirmed…About $54 billion (25%) is approved or under an executed agreement, $18 billion (8%) has been requested, and $47 billion (22%) is planned; the remaining $95 billion (45%) is only identified, with no formal action taken (Figure A.3.1)." | `05-report-a3-25pct.png`（含 Figure A.3.1 图例：Confirmed / Requested / Planned / Identified） | 分母是 **2,140 亿美元预期补贴**；"approved or under an executed agreement" 指已获批或已签执行协议（不是已拨付现金）；其中 530 亿来自销售税豁免与房产税减免。兑现窗口："$113 billion (53%) of the $214 billion falls between 2030 and 2039"（第 98 页后段） | 已找到 |
| A6 热度与传播链 | L4/L5 | Bloomberg `https://www.bloomberg.com/news/articles/2026-12-11/most-data-centers-planned-for-texas-don-t-yet-have-customers`（`a-bloomberg-ercot.html`，正文被付费墙挡住，仅存标题与导航）；财联社 `https://www.cls.cn/detail/2560305`（`a-cls-ercot.html`）；腾讯快讯 `https://news.qq.com/rain/a/20261211A0GAPR00`；通信世界（腾讯）`https://news.qq.com/rain/a/20261212A090UT00` | Bloomberg 标题："Most Data Centers Planned for Texas Don't Yet Have Customers"；正文首句（检索摘要，未直读全文）："Of the 429 facilities seeking a connection, 286, or 67%, don't yet have a customer lined up, the Electric Reliability Council of Texas said in a report published late on Thursday."；财联社："当地时间周四，得州电力可靠性委员会(ERCOT)公布的两份报告显示，在申请接入该州电网的429个数据中心项目中，有286个尚未找到客户，占比约67%。" | `12b-cls-claim.png` | 见下方"传播链时刻"。**HN 无帖**（Algolia 全文检索 "ERCOT" 近一周 0 条相关）；**Reddit 被登录墙拦住**（`a-heat.json` 记 1 个失败请求）；Techmeme 检索页无结果可读，**收录时刻未核实**。彭博原件付费墙未绕过，仅作 L4 线索 | 部分支持 |

### 传播链时刻（北京时间，括号内为原时区）

| 事件 | 北京时间 | 原始时间/出处 | 依据 |
|---|---|---|---|
| 报告 PDF 生成 | 12-11 02:58 | 2026-12-10 12:58 CST（UTC−6） | `pdfinfo a-ercot-report.pdf` CreationDate |
| 封面信 PDF 生成 | 12-11 05:42 | 2026-12-10 15:42 CST | `pdfinfo a-ercot-cover.pdf` |
| PUC 收件（Item 100/101） | 12-11 06:32–06:44 | File Stamp 12/10/2026（只有日期） | `a-puc-item-100.txt`、`a-puc-item-101.txt`、PUC 副本 PDF CreationDate |
| Bloomberg 发稿 | 12-11（仅日期；原文写 "published late on Thursday"） | 2026-12-11 | 文章 URL 与检索摘要（付费墙） |
| 财联社快讯（腾讯转载） | 12-11 22:54 | 页面标注 "2026-12-11 22:54 发布于上海" | `a-qq-ercot-1.txt` |
| 财联社成稿 | 12-12 01:48 | 页面标注 "2026-12-12 01:48 星期六" | `a-cls-ercot.txt`、`12b-cls-claim.png` |
| 通信世界（腾讯） | 12-12 12:18 | 页面标注 "2026-12-12 12:18 发布于北京" | `a-qq-ercot-2.txt` |

---

## 可能的吠点

1. **"67% 的数据中心没有客户" —— 是开发商自报的一家之言，ERCOT 明说没有核实**
   - 说法（英文标题与中文稿）：429 个项目中 286 个、67% 没有终端客户。
   - 证据（报告第 4、12、121 页）：数量对，但同一份报告写 "based entirely on responses provided by developers and have not been independently verified by ERCOT"，并写 "The total amount of requested grid demand overstates what will connect"。记者若把 67% 当既成事实，就把"申报"读成了"审计结论"。

2. **"18 个项目被剔除，因为没客户" —— 四类反复问题里没有"客户"，但有"开发进度"这一项也不在**
   - 说法（财联社/通信世界）："审核涉及土地控制权、长期交付设备采购、财务担保以及项目开发进度等多个方面，并非单纯依据项目是否拥有客户合同"。
   - 证据（Batch Zero 报告第 5、15 页）：列举的四类反复问题是**关联方/第三方关系、土地控制、长周期设备、财务担保金额**；同时"与终端客户的约束性协议（如适用）"被列为常见缺项之一。也就是说，"开发进度"是错的（不在清单），"客户合同完全不看"也是错的（看，但只在"如适用"时）。12 个被剔除者走的是 "advancing" 基载路径，6 个是待研究负荷。

3. **"344 个通过" 与 "234 个通过" 是同一件事的两种分母**
   - 说法（中文稿与部分英文稿混用）：财联社等写 234 个通过、18 个被取消；彭博中文版与 Batch Zero 报告表 1 写 344 个通过、180,072MW。
   - 证据（新闻稿 vs 报告表 1）：252 个被核验（362 个有条件分类 − 110 个已通电），234 通过 / 155,555 MW；加上 110 个已通电，全批 344 / 180,072 MW。写 344 时若说成"新获批"，会把已通电的 110 个算成新增。

4. **"4 万亿美元投资" 是开发商自报的满产值，配套补贴只有四分之一落地**
   - 说法：4 万亿投资、2,140 亿美元补贴。
   - 证据（第 91、98 页）：4.0 万亿是 423 家自报的 "capital investment at full buildout"；2,140 亿中仅 540 亿（25%）"approved or under an executed agreement"，950 亿（45%）只是"identified, with no formal action taken"，且 53% 的补贴落在 2030–2039 年。

5. **"108GW 超过全州峰值" 是折算值，报告没印过这个数**
   - 说法：这 286 个项目合计约 108GW，超过 91.1GW 的历史峰值。
   - 证据（第 121 页）：原文只给 "61% of requested grid demand"；61%×177.4＝108.2。报告全文无 108/107.9 字样。可以写"约 108GW（按 61% 折算）"，不能写成报告原话。

6. **"AI 算力需求是电网峰值两倍" 把三种口径叠在一起**
   - 说法：需求是峰值两倍。
   - 证据：177.4GW 是**申请取电上限之和（非同时）**，对比 91.1GW 小时峰值＝1.95 倍；184.3GW 是 2032 年毛峰值（含自备电、非同时）；"总量变三倍"才是报告对 2032 年系统需求的推演。三句都用"两倍"会串口径，且都不是"AI 算力"单独的量（含加密货币挖矿等）。

7. **发布时刻：PUC 卷宗只有日期，报告 PDF 是 12-10 中午生成、下午送达**
   - 证据：报告 CreationDate 12-10 12:58 CST、封面信 15:42 CST、PUC 副本 16:32–16:44 CST；File Stamp 只有 12/10/2026。彭博写 "late on Thursday"。中文读者看到的"12 月 12 日"是财联社成稿时间，不是提交时间。

## 夸大说法实例

1. **把"四类反复问题"改写成包含"项目开发进度"，并断言"不依据是否拥有客户"**
   - 发布方：财联社（记者 牛占林）
   - URL：https://www.cls.cn/detail/2560305
   - 时间：北京时间 2026-12-12 01:48（页面标注）
   - 原句："此次审核涉及土地控制权、长期交付设备采购、财务担保以及项目开发进度等多个方面，并非单纯依据项目是否拥有客户合同作出决定。"
   - 与原文差距：报告第 15 页的四类反复问题为关联方关系、土地控制、长周期设备、财务担保；第 5 页把"与终端客户的约束性协议（如适用）"列为常见缺项。见 `07-batchzero-deficiencies.png`。

2. **"仅 142 个项目已确定终端客户" —— 与报告的 104+39 对不上**
   - 发布方：通信世界（腾讯新闻账号，原文标注"通信世界官方账号"）
   - URL：https://news.qq.com/rain/a/20261212A090UT00 （网易同稿 https://www.163.com/dy/article/LDURTT0N051288FS.html）
   - 时间：北京时间 2026-12-12 12:18
   - 原句："根据开发商自行申报的数据，仅142个项目已确定终端客户，其余286个项目尚未签订任何用户合同。"
   - 与原文差距：报告为 286 无客户、39 部分有、104 全部有；429−286＝143，文中 142 差 1，"已确定"又把"部分有"与"全部有"混为一类。

3. **"这 286 个项目合计约 108GW" 当作报告数字引用（英文侧同样存在）**
   - 发布方：Yahoo News（转述 Austin Business Journal 图表）
   - URL：https://www.yahoo.com/news/us/articles/two-thirds-texas-proposed-data-180146777.html
   - 时间：2026-12-11（页面日期，未给时刻）
   - 原句："Those customerless projects together requested roughly 108 gigawatts of grid capacity, more than Texas's entire recorded historical peak demand of 91.1 GW."
   - 与原文差距：报告只给 61% 份额，108GW 系折算；同段"more than ... peak"是折算值比较，不是报告结论。

## 扫描说法勘误

- 扫描称"中文侧 12-12 上午起集中出现，标题多写「AI 算力需求是电网峰值两倍」"：**未找到该标题**。检索到的 12-11/12-12 中文稿标题均为"近七成/三分之二…尚未找到客户"一类（财联社、腾讯、通信世界、经济观察网转载）。"两倍"出现在正文，不在标题。
- 扫描称"18 个项目的审核看的是土地控制权、长周期设备订单、财务担保与开发进度，不是「有没有客户」"：**部分不符**。四类反复问题不含"开发进度"，且"与终端客户的约束性协议（如适用）"是明列的常见缺项。
- 扫描称"这 286 个合计申请约 108GW"：**口径需注明**，报告未直接给，为 61%×177.4 的折算值。
- 扫描称"429 个项目合计申请 177.4GW"：✅ 原文一致；注意是"requested grid demand"（非同时性取电上限），且分析样本是 429/433（收到 433 份，4 份晚到未纳入）。
- 扫描称"4 万亿美元投资对应 2140 亿美元政府补贴、其中只有 25% 已获批或签了执行协议"：✅ 与第 91、98 页一致；须补"开发商自报、全生命周期预期、150/429 家报告"三个限定。
- 扫描称"外媒首发布隆伯格，Techmeme 顶部"：Bloomberg 确有一篇 12-11 稿件并写 "published late on Thursday"，但正文付费墙未直读；**Techmeme 收录未能核实**（检索页无结果内容）；HN 近一周无相关帖。

## 对读者

- **谁受影响**：得州用电户与在 Batch Zero 排队的开发商。ERCOT 明说这批申请合计"高估了最终接入量"（报告第 12 页 ✅），但报告本身**没有**评估对电网可靠性、资源充裕度的影响，也没有给出建议（Utility Dive 转述，L5）；居民电费是否上涨、涨多少，报告未给数字。休斯敦大学 Ed Hirs 的涨价警告属受访者观点（L5，见财联社稿），不作 ✅。
- **何时轮到**：PUC 在 **2026-12-17 公开会议**上讨论这两份报告（ERCOT 新闻稿 ✅；新闻稿未给会议时刻，故不换算北京时间）；Batch Zero 研究 **2027 年 1 月**恢复（同上）；获授权披露的项目级信息计划 **2027 年 1 月**在 ERCOT 报告网页发布（封面信 ✅）。
- **怎么查**：PUC 卷宗 Project No. 59142 的 Interchange 检索页（Item 100/101 即这两份报告）；ERCOT 报告页与三份 PDF 均在 ercot.com（本目录 `a-ercot-*` 有存档）。项目名单不公开，只能看按路径汇总的表 1。
- **多少钱**：查证本身免费；对读者的钱袋影响是间接的——开发商自报 4.0 万亿美元满产投资、预期 2,140 亿美元公共补贴（仅 25% 已获批或签执行协议），以及待定的输电扩建成本分摊，报告未给出居民电费的具体增量。
