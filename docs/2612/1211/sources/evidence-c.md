# C 组证据清单：OpenAI 上海供应链子公司（1211 期）

> 执行：C 组；全部时刻为北京时间（UTC+8），括号内保留原时区/原显示。注册日 **2026-10-12** 与曝光日 **2026-12-11** 分开写，不合并。
> 一手优先：工商登记以「国家企业信用信息公示系统」/上海市市场监管局入口为准；本组**未取得登记页**（见 C1 与文末「失败抓取」），凡涉及登记项一律按「媒体引述公示系统」处理，不标 ✅。
> 状态用词：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。

## 时间线（先分清两个日子）

| 时刻 | 事件 | 依据 |
|---|---|---|
| 2026-10-12 | 企业登记成立（登记日） | IT之家 12-11 14:52:02 引公示系统；路透「Registered in Shanghai's free trade zone on October 12」 |
| 2026-12-11 14:52:02 | IT之家（沁沧）据公示系统发出首条中文报道 | `c-ithome-1211.txt:70` |
| 2026-12-11 17:09 | 澎湃号稿「OpenAI在中国开公司了」 | 截图 34b 页面时刻 |
| 2026-12-11 17:26:57 | 路透原稿发布（`datePublished` 2026-12-11T09:26:57.527Z；页内显示 December 11, 2026 5:26 PM） | `c-reuters.txt` + 页面 JSON-LD |
| 2026-12-11 19:10 | 自由财经（台） | `c-ltn.html` 内 `2026-12-11T19:10` |
| 2026-12-11 19:19（12-12 19:34 更新） | 联合早报（新） | `c-zaobao.txt:147-149` |
| 2026-12-11 21:14:48 | 《财经》稿（新浪财经转载） | `finance.sina.com.cn/roll/2026-12-11/doc-inkcunfe5908236.shtml` 头部 datetime |
| 2026-12-11 22:18（12-12 07:16 更新） | 中央社（台） | 截图 36 |
| 2026-12-12 08:17:29 | Fortune 硬件稿（`datePublished` 2026-12-12T00:17:29Z，即美东 12-11 19:17） | 页面 JSON-LD |
| 2026-12-12 10:23:28 | 路透转述 Fortune 稿（`2026-12-12T02:23:28.856Z`） | 路透页「13 hours ago」条目 |
| 2026-12-12 11:13:23 | 路透原稿最后更新（`dateModified` 03:13:23.467Z） | 同上 |
| 2026-12-12 13:30 | 工商时报（台） | `c-ctee.html` 内 `2026-12-12T13:30` |
| 2026-12-12 15:49:43 | IT之家（962）转路透回应 | `c-ithome.txt:70` |

## C1 工商登记一手信息（最高优先级）

**结论：未找到一手来源。** 登记页（成立日期、注册资本与币种、经营范围全文、注册地）没有从官方系统取得；下表按级标注媒体引述。

试过的入口（均未取得登记页，详见 capture-log-c）：

| 入口 | 动作 | 结果 |
|---|---|---|
| https://www.gsxt.gov.cn/index.html | 浏览器填名称 → 点「查 询」 | 首页可开；点查询无响应，`window.initGeetest` 为 `undefined`（极验滑块脚本未初始化），无法提交；`barking fetch` 直取返回 HTTP 521 |
| https://sh.gsxt.gov.cn/index.html（页面标注「主办单位：上海市市场监督管理局」） | 同上 | 先显示 `Environment Checking`，通过后同样无验证码脚本，查询无法提交 |
| https://www.creditchina.gov.cn/xinyongfuwu/?navPage=4 | 打开 | 「目前页面正在维护中，请稍后重试！」 |
| https://www.cods.org.cn/cods/dmcx/（全国组织机构统一社会信用代码数据服务中心，市场监管总局下属） | 提交名称查询 | 跳 `ss.cods.org.cn/isearch`，要求「拖动滑块完成拼图」，未解（不作绕过） |
| https://aiqicha.baidu.com/s?q=… | 打开 | 强制登录页，未登录（按规则不登录） |

| # | 文中事实 | 级 | 一手来源 | 原语言逐字摘句 | 截图 | 单位/条件/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| C1-1 | 企业中文名「奥链（上海）供应链管理有限公司」 | L4（引公示系统） | 未取得一手。IT之家 https://www.ithome.com/1/040/454.htm（12-11 14:52:02） | 「国家企业信用信息公示系统显示，"奥链（上海）供应链管理有限公司"（下称"奥链"）于 2026 年 10 月 12 日成立」 | `30-ithome-1211-registry.png` | — | 部分支持（中文名另有「奥联」写法，见勘误 5） |
| C1-2 | 英文名 Aolian (Shanghai) Supply Chain Management Co Ltd | L4 | 路透原稿 | 「An OpenAI spokesperson said the unit, Aolian (Shanghai) Supply Chain Management Co Ltd, was established to support supply chain operations.」 | `25-reuters-supply-chain-quote.png` | 路透拼写 | 已找到（指同一主体） |
| C1-3 | 成立日期 2026-10-12 | L4（引公示系统） | 同上；路透亦写 October 12 | IT之家：「于 2026 年 10 月 12 日成立」；路透：「Registered in Shanghai's free trade zone on October 12」 | `30`、`26-reuters-registration-oct12.png` | 登记日 ≠ 曝光日（12-11） | 部分支持 |
| C1-4 | 注册资本 50 万元人民币，**认缴** | L4（引公示系统） | IT之家 12-11；《财经》（新浪转载 12-11 21:14:48） | 「认缴资本为 50 万元」；财经：「认缴出资期限至 2031 年 9 月 22 日」 | `30`、`32b-caijing-registry-details.png` | 人民币；认缴非实缴（天眼查表「实缴额」栏为空） | 部分支持 |
| C1-5 | 折美元约 7.49 万 | L4（二手换算） | Quartz 引 SCMP：`registered capital of 500,000 yuan ($74,864)`；Yahoo/Proactive：`about $74,900` | 同左 | 无（文字存档 `c-quartz` 403，引搜索结果） | 汇率与取数日未公布 | 部分支持（换算依媒体口径） |
| C1-6 | 类型「有限责任公司（外国法人独资）」，股东 OAI International, Inc. 持股 100% | L4/L5 | 澎湃 https://www.thepaper.cn/newsDetail_forward_34677657（引天眼查）；《财经》引企查查 | 澎湃：「企业类型为有限责任公司（外国法人独资）」；「奥链由美国公司 OAI International, Inc. 全资持有」 | 无 | — | 部分支持（股权数据来自第三方聚合页，L5） |
| C1-7 | 法定代表人/董事/财务负责人 Stephen Anthony Bonovich（OpenAI 税务与贸易事务副总裁） | L4 | IT之家 12-11 | 「其法定代表人、财务负责人兼董事为 Stephen Anthony Bonovich，即 OpenAI 税务与贸易事务副总裁」 | `30` | 仅记公开登记项，未采个人其他信息 | 部分支持 |
| C1-8 | 注册地：中国（上海）自由贸易试验区奥纳路 55 号 1 幢 607 室（集中登记地） | L4 | 《财经》 | 「注册地位于上海自贸试验区奥纳路55号1幢607室（集中登记地）」 | `32b-caijing-registry-details.png` | 「集中登记地」＝托管地址，非厂房 | 部分支持 |
| C1-9 | 经营范围全文 | L4（引公示系统） | IT之家 12-11 | 「一般项目：供应链管理服务；软件开发；货物进出口。」「自主展示（特色）项目：采购代理服务；企业管理咨询；信息技术咨询服务；技术服务、技术开发、技术咨询、技术交流、技术转让、技术推广；工程管理服务；工业设计服务；计算机软硬件及辅助设备批发；电子产品销售；机械设备销售；销售代理。」 | `31-ithome-business-scope.png` | 分「一般项目」与「自主展示（特色）项目」两段 | 部分支持（文中「人工智能」「大模型」字样确实没有） |
| C1-10 | 统一社会信用代码 | — | 未取得 | — | — | — | 未找到一手来源 |

## C2 路透原句与发布时刻

| # | 文中事实 | 级 | 一手来源 | 原语言逐字摘句 | 截图 | 单位/条件/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| C2-1 | 「为支持供应链运营而设」 | L4（路透本条即一手报道） | https://www.reuters.com/world/china/openai-sets-up-first-mainland-china-subsidiary-2026-12-11/（存档 `c-reuters.txt`，正文由 `opencli browser` 全文提取；`barking fetch` 直取 401） | 「An OpenAI spokesperson said the unit, Aolian (Shanghai) Supply Chain Management Co Ltd, was established to support supply chain operations.」 | `25` | 发言人称，非公告 | 已找到 |
| C2-2 | 「ChatGPT 与中国大陆、香港的服务政策不变」 | L4 | 同上 | 原文无「不变/unchanged/maintaining」字样，只有：「It has a long-standing policy of making its AI models and ChatGPT unavailable to users in mainland China and Hong Kong.」 | `27-reuters-china-hongkong-policy.png` | 陈述长期政策，未说是「回应」 | 与说法不符（措辞）：路透陈述既有政策，未用「不变」表述；「维持该政策」的说法见 12-12 路透转述与韩媒（c-sedaily 引 Reuters） |
| C2-3 | 注册与经营范围三句 | L4 | 同上 | 「Registered in Shanghai's free trade zone on October 12, its listed business activities include software development, industrial design and the sale of electronic products and machinery.」 | `26` | 路透只列 3 项，未列「供应链管理」「工程管理」 | 已找到 |
| C2-4 | 路透未提注册资本 | L4 | 同上（全文核对） | 全文无 500,000 / registered capital 字样 | — | — | 已找到（即扫描的「注册资本 50 万」并非路透所写） |
| C2-5 | 发布时刻 | L4 | 同上页面 JSON-LD | `"datePublished":"2026-12-11T09:26:57.527Z"`；`"dateModified":"2026-12-12T03:13:23.467Z"`；页内显示「December 11, 2026 5:26 PM」 | `28-reuters-headline-timestamp.png` | UTC → 北京 2026-12-11 17:26:57；更新 12-12 11:13 | 已找到 |
| C2-6 | 扫描称「12-11 北京晚间」 | — | 同上 | — | — | 17:26 属傍晚，可算晚间前段 | 部分支持（精确写法应为 12-11 17:26） |
| C2-7 | 署名 | L4 | 同上 | 「Reporting by Eduardo Baptista; Editing by Edwina Gibbs」 | `28` | 北京发稿（BEIJING dateline） | 已找到 |

## C3 中文稿是否把注册写成「今日设立」

**结论：抽样 10 家未见「今日设立」，与扫描说法不符。** 但存在「近日成立」这类模糊写法，读者容易读成刚发生。

| # | 文中事实 | 级 | 一手来源 | 原语言逐字摘句 | 截图 | 单位/条件/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| C3-1 | IT之家 12-11 | L4 | https://www.ithome.com/1/040/454.htm | 「于 2026 年 10 月 12 日成立」 | `30` | 报 12-11 14:52:02 | 与「今日设立」不符（写对了日期） |
| C3-2 | 澎湃（12-11 17:09） | L4 | https://www.thepaper.cn/newsDetail_forward_34677100 | 标题「最新 \| OpenAI在中国开公司了，瞄准这些产业→」；正文「近日，奥链（上海）供应链管理有限公司成立」 | `34b-paper-headline-china.png` | 写「近日」，未写日期 | 部分支持（「近日」含糊） |
| C3-3 | 《财经》（12-11 21:14:48） | L4 | 新浪转载 `doc-inkcunfe5908236` | 「成立于 2026 年 10 月 12 日」 | `32b` | 同时给出认缴期限与注册地 | 与「今日设立」不符 |
| C3-4 | 科创板日报（12-11） | L4 | https://news.qq.com/rain/a/20261211A0GB6600 | 「奥链（上海）成立于 2026 年 10 月 12 日，认缴注册资本 50 万元人民币」 | 无 | 并写「不做大模型」 | 与「今日设立」不符 |
| C3-5 | 证券时报·人民财讯 | L4 | https://zhangxiaomin@stcn.com/article/detail/4376828.html（原文 URL 含 @，按站内检索取得） | 「近日，奥链（上海）供应链管理有限公司成立，注册资本 50 万元」 | 无 | 引企查查 | 部分支持（「近日」） |
| C3-6 | 联合早报 / 中央社 / 自由财经 / 工商时报 | L4 | 存档 `c-zaobao.txt`、`c-cna.txt`、`c-ltn.txt`、`c-ctee.txt` | 联合早报「于 10 月 12 日在上海自贸区注册」；中央社「10 月 12 日在上海自由貿易區註冊」；自由财经「已於今年 10 月 12 日在上海自由貿易試驗區完成註冊」；工商时报「於今年 10 月 12 日在上海自貿區註冊成立」 | `36`（中央社） | 均写对日期 | 与「今日设立」不符 |
| C3-7 | 注册资本与经营范围是否写进中文稿 | — | 上述各稿（逐篇 grep 核对：`grep "50万\|50 万\|50萬元\|资本"`） | 写了「50 万元」的：IT之家（「认缴资本为 50 万元」）、《财经》（「认缴资本为 50 万元」，并给出出资期限）、科创板日报（「认缴注册资本 50 万元人民币」）、澎湃（「注册资本为 50 万元人民币」）、新浪财经头条（「注册资本 50 万元」）、联合早报（「注册资本 50 万元」）。**未写**的：中央社、自由财经、工商时报（只写注册日与经营范围）；路透全文亦无 registered capital / 500,000 字样。经营范围：IT之家给全文（一般项目 3 项 + 自主展示 11 项），《财经》《科创板日报》《新浪财经头条》各列 6–8 项，澎湃列 6 项，三家台媒各列 3 项 | — | — | 部分支持（有一半稿件未写资本，无一家点明这是「认缴」） |

## C4 立讯精密 / 歌尔 / 硬件推迟 2027

| # | 文中事实 | 级 | 一手来源 | 原语言逐字摘句 | 截图 | 单位/条件/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| C4-1 | 立讯精密组装口袋型 AI 设备、接洽歌尔供零部件 | L4 + 单一信源（The Information，未见原文） | 路透原稿转述 | 「It has also enlisted Chinese electronics manufacturer Luxshare (002475.SZ) to assemble a pocket AI device and approached Goertek (002241.SZ), another Chinese supplier to Apple, for components, according to tech-focused publication The Information, which cited people familiar with the matter.」 | `25`（相邻段落，截图未含此句） | Openai 未确认；The Information 原文付费墙，未取 | 部分支持（仅作背景，不进正文事实） |
| C4-2 | 歌尔「扬声器模组」细节 | L4（媒体 9 月报道，转述） | 《财经》稿 | 「歌尔股份也与OpenAI接洽过扬声器模组等零部件的供应」 | `32b`（同页下方，未入图） | 与 C4-1 属同一信源链 | 部分支持 |
| C4-3 | 首款硬件「推迟到 2027」 | L4 | Fortune https://fortune.com/2026/12/11/openai-will-not-reveal-hardware-device-in-2026-as-planned-ceo-sam-altman-says-leaks-could-start-to-happen/ | 「OpenAI will not reveal what its mysterious consumer hardware device is until 2027, rather than provide a first look in 2026 as initially planned—a slight but unexplained delay in the ChatGPT maker's highly anticipated hardware debut.」 | `35b-fortune-2027-sentence.png` | 原定 2026 亮相、2027 开卖；推迟的是「亮相」 | 部分支持（措辞需区分：2026 不亮相，不是「上市推迟到 2027」） |
| C4-4 | Fortune 同句的下半段 | L4 | 同上 | 「While sales of the device were not expected until sometime in 2027, OpenAI confirmed to Fortune that the company no longer plans to take the wraps off the device this year.」 | 无（文字存档 `c-fortune.txt:74`） | 销售本就在 2027 | 已找到 |
| C4-5 | 路透对 Fortune 的转述 | L4 | https://www.reuters.com/business/retail-consumer/openai-will-not-reveal-hardware-device-2026-planned-fortune-reports-2026-12-12/（401，改由 investing.com 摘句） | 「OpenAI will not reveal what its consumer hardware device is until 2027, rather than provide a first look in 2026 as initially planned, Fortune reported on Friday.」 | 无 | 2026-12-12 10:23（北京） | 部分支持（仅摘要可见） |

## C5 ChatGPT 在中国大陆与香港的当前可用状态

| # | 文中事实 | 级 | 一手来源 | 原语言逐字摘句 | 截图 | 单位/条件/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| C5-1 | 官方支持地区列表不含中国大陆、香港、澳门 | L1 | https://help.openai.com/en/articles/7947663-chatgpt-and-openai-api-supported-countries-and-territories（存档 `c-openai-countries.txt/.html`） | 「We provide below a list of the countries and territories in which we currently support access to ChatGPT on web and mobile, and to the OpenAI API.」；「OpenAI does not publish a separate list of countries and territories that are not supported. If a location is not included in the list below, our API is not available there.」 | `33-openai-countries-intro.png` | 列表 211 条（`sed -n '39,252p'` 计数）；`grep -w -i "china\|hong kong\|macao\|macau"` 0 命中；含 `Taiwan`（第 224 行，中国台湾） | 已找到 |
| C5-2 | 该页更新时间 | L1 | 同上，页面内嵌 `updatedAt` 1796151291.072 | 页面显示「Updated: 11 days ago」 | `33` | epoch → 2026-12-01 18:54 UTC = 北京 12-02 02:54 | 已找到 |
| C5-3 | 路透对同一事实的表述 | L4 | 路透原稿 | 「It has a long-standing policy of making its AI models and ChatGPT unavailable to users in mainland China and Hong Kong.」 | `27` | 与 C5-1 一致 | 已找到 |
| C5-4 | 服务是否因设子公司而变 | — | 无官方声明 | 无 | — | 本组只写现状，不推测 | 未找到一手来源（「不变」无官方原句） |

## C6 覆盖与传播链

| # | 文中事实 | 级 | 一手来源 | 原语言逐字摘句 | 截图 | 单位/条件/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| C6-1 | 台媒：中央社 12-11 22:18（12-12 07:16 更新） | L4 | https://www.cna.com.tw/news/acn/202612110286.aspx | 标题「曾控中國AI公司搭便車　路透：OpenAI上海設子公司」 | `36-cna-headline.png` | 台北时间＝北京时间 | 已找到 |
| C6-2 | 台媒：自由财经 12-11 19:10；工商时报 12-12 13:30 | L4 | `c-ltn.html`、`c-ctee.html` | 自由财经「一邊防堵、一邊投資?OpenAI首度插旗中國設立子公司」；工商时报「ChatGPT不開放中國用戶 OpenAI卻首度赴陸設子公司!」 | 无 | — | 已找到 |
| C6-3 | 新/港读者面：联合早报 12-11 19:19 | L4 | https://www.zaobao.com.sg/news/china/story20261211-10141840 | 「OpenAI发言人：新公司将为供应链运营提供支持」 | 无 | 新加坡时间＝北京时间 | 已找到（港媒当日稿未单独取证） |
| C6-4 | 陆媒当日：IT之家 14:52、澎湃 17:09、《财经》21:14 | L4 | 见上 | 见 C3 | `30`、`34b`、`32b` | — | 已找到 |
| C6-5 | 热度 | — | `barking heat`（2026-12-13 00:03:03） | HN 搜索「OpenAI Shanghai subsidiary」自 12-06 起 0 命中；Reddit 返回登录页，非 JSON | `c-heat.json` | — | 未找到一手来源（无热度数据） |

## 可能的吠点（写法 vs 证据）

1. **「50 万元」是认缴，不是拿出来的钱。** 证据：IT之家引公示系统「认缴资本为 50 万元」；《财经》「认缴出资期限至 2031 年 9 月 22 日」；新浪页内天眼查表「实缴额（万元）」为空。可写「登记 50 万元、约定 2031 年前缴足」，不可写成「投入 50 万元」。折美元只能引媒体换算（7.49 万，Quartz 引 SCMP）。
2. **它不是研发或运营实体。** 名称与经营范围里没有「人工智能」「大模型」；一般项目只有供应链管理服务、软件开发、货物进出口三项；工业设计、工程管理、电子产品与机械设备销售都在「自主展示（特色）项目」段。OpenAI 发言人的原话也只说到「support supply chain operations」。
3. **注册 10-12，曝光 12-11，差 29 天。** 中文稿多写「近日成立」或直接写 10 月 12 日；本组抽样未见「今日设立」，见「扫描说法勘误」。
4. **和「2026 年不亮相、2027 才公开」并读：供应链先行 ≠ 产品临近。** Fortune 原句只说亮相推迟、销售本来就在 2027；路透同日稿把两件事分开写。工商注册在 10 月，产品对外仍无实物。
5. **「进中国」与「能用」是两件事。** 官方支持列表（更新于 2026-12-01 UTC）不含中国大陆与香港；同一页写着「If a location is not included in the list below, our API is not available there.」

## 夸大说法实例

| 原句 | 发布方 | 时间（北京） | URL | 与证据的差 |
|---|---|---|---|---|
| 「最新 \| OpenAI在中国开公司了，瞄准这些产业→」；正文首句「OpenAI 真来中国开公司了。」 | 澎湃号（媒体号，截图可见账号与 2026-12-11 17:09） | 2026-12-11 17:09 | https://www.thepaper.cn/newsDetail_forward_34677100 | 开了公司≠进入市场；同一页来源是天眼查（二手），且未提 ChatGPT 仍不可用 |
| 「ChatGPT不開放中國用戶 OpenAI卻首度赴陸設子公司!背後硬體布局曝光」 | 工商时报（台） | 2026-12-12 13:30 | https://www.ctee.com.tw/news/20261212700472-430704 | 「赴陸」暗示业务落地；实际是自贸区一个供应链管理主体，登记地址为集中登记地 |
| 「曾控中國AI公司搭便車　路透：OpenAI上海設子公司」 | 中央社（台） | 2026-12-11 22:18 | https://www.cna.com.tw/news/acn/202612110286.aspx | 标题把 DeepSeek 指控与设子公司并置，易读成「一边指控一边进场」；路透原文两段分开陈述 |
| 微博话题「#OpenAI首家中国内地子公司落户上海#」「#OpenAI上海子公司注册资本50万元#」 | 科创板日报 | 2026-12-11 | https://k.sina.com.cn/article_1646051850_621cc20a04001ollw.html | 「落户」不提「供应链管理」与「认缴」 |
| 「OpenAI注册资本50万落子上海」 | 新浪财经（话题稿） | 2026-12-12 | https://finance.sina.cn/2026-12-12/detail-inkcwkwc2824290.d.html | 把「注册资本」当投入额；原文自己也补了「只是登记起点」 |

## 扫描说法勘误

1. **「多家稿写成『今日设立』」→ 抽样未见。** 10 家（IT之家、澎湃、财经、科创板日报、证券时报、中央社、自由财经、工商时报、联合早报、广州日报）都写 10 月 12 日或「近日」，无一家写「今日」。可改成「多家写『近日成立』，把 29 天前的登记读成新发生」。
2. **「注册资本 50 万元（约 7 万美元）」→ 是认缴，且换算按媒体口径。** 认缴 50 万元人民币，出资期限 2031-09-22，实缴栏为空；Quartz 引 SCMP 记 74,864 美元，Proactive 记约 74,900 美元。
3. **「经营范围含供应链管理/工程管理/软件开发/工业设计/电子产品与机械销售」→ 属实但要分层。** 一般项目仅「供应链管理服务；软件开发；货物进出口」；工程管理服务、工业设计服务、电子产品销售、机械设备销售在「自主展示（特色）项目」。
4. **「扫描标 L2」→ 定为 L4 更准确。** 工商登记本身是官方登记信息（取得原件可算 L1），但本组未取得登记页，只能以媒体引述公示系统为准，按 L4 用、标 ⚠️。
5. **公司中文名两写并存。** 陆媒统一「奥链」（IT之家、财经、澎湃、科创板日报、新浪）；台媒（中央社）写「奥联」。英文 Aolian 两者都对应，中文正名以营业执照为准——**未取得一手，故本组不裁定**，写稿时宜用「奥链（上海）供应链管理有限公司（路透英文名 Aolian…）」并注明台媒另译。
6. **「为支持供应链运营而设」+「服务政策不变」→ 后半句路透没这么说。** 原文是陈述「长期政策：不向中国大陆与香港用户提供模型与 ChatGPT」，没有「不变/unchanged」。12-12 韩媒（引路透）才写成「maintaining its existing policy」。

## 对读者

- **ChatGPT 现在在中国大陆、香港能不能用：不能。** 官方支持地区列表（OpenAI Help Center，页面自述「Updated: 11 days ago」，即 2026-12-01 UTC 前后更新）列 211 个国家和地区，`grep` 全文无 China、Hong Kong、Macao；同页原句：「OpenAI does not publish a separate list of countries and territories that are not supported. If a location is not included in the list below, our API is not available there.」列表内有 Taiwan（中国台湾）。
- 该页同时说明越区使用的后果：「Accessing or offering access to our services outside of the countries and territories listed below may result in your account being blocked or suspended.」
- 价格、套餐、额度：本条不涉及，无。
- 换句话说：这次登记的是一个采购与进出口接口（登记地址为自贸区集中登记地、50 万元认缴），不等于服务开放，也不等于在中国建厂。
