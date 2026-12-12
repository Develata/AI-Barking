# c 组取证索引（barking digest，2026-12-13T00:05:00+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| reuters | blocked：HTTP/1.1 401 Unauthorized | — | https://www.reuters.com/business/retail-consumer/openai-sets-up-first-mainland-china-subsidiary-2026-12-11/ |
| reuters-yomiuri | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://japannews.yomiuri.co.jp/news-services/reuters/20261212-363833/ |
| ithome | ok | `c-ithome.txt`（6 KB） | https://www.ithome.com/1/040/962.htm |
| zaobao | ok | `c-zaobao.txt`（10 KB） | https://www.zaobao.com.sg/news/china/story20261211-10141840 |
| cna | ok | `c-cna.txt`（25 KB） | https://www.cna.com.tw/news/acn/202612110286.aspx |
| yahoo-proactive | ok | `c-yahoo-proactive.txt`（22 KB） | https://finance.yahoo.com/technology/articles/openai-sets-first-mainland-china-152200746.html |
| quartz | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://qz.com/openai-first-mainland-china-subsidiary-supply-chain-121126 |
| ltn | ok | `c-ltn.txt`（8 KB） | https://ec.ltn.com.tw/article/breakingnews/5670313 |
| ctee | ok | `c-ctee.txt`（12 KB） | https://www.ctee.com.tw/news/20261212700472-430704 |
| gsxt | failed：首次失败（HTTP/1.1 521 <unknown status code>），已重试；HTTP/1.1 521 <unknown status code> | — | https://www.gsxt.gov.cn/index.html |
| maccus | ok | `c-maccus.txt`（14 KB） | https://maccus.fr/en/openai-china-subsidiary |
| openai-countries | ok | `c-openai-countries.txt`（5 KB） | https://help.openai.com/en/articles/7947663-chatgpt-supported-countries |
| sina-cj | ok | `c-sina-cj.txt`（10 KB） | https://cj.sina.com.cn/articles/view/1905628462/7195952e01901sdmv |
| reuters-fortune | blocked：HTTP/1.1 401 Unauthorized | — | https://www.reuters.com/business/retail-consumer/openai-will-not-reveal-hardware-device-2026-planned-fortune-reports-2026-12-12/ |
| ithome-1211 | ok | `c-ithome-1211.txt`（6 KB） | https://www.ithome.com/1/040/454.htm |
| straitstimes | ok | `c-straitstimes.txt`（6 KB） | https://www.straitstimes.com/business/companies-markets/openai-sets-up-first-mainland-china-subsidiary-as-it-expands-into-consumer-hardware |
| aol | ok | `c-aol.txt`（13 KB） | https://www.aol.com/articles/openai-sets-first-mainland-china-092647000.html |
| ths | ok | `c-ths.txt`（10 KB） | https://m.10jqka.com.cn/20261211/c682800466.shtml |
| thepaper | ok | `c-thepaper.txt`（3 KB） | https://www.thepaper.cn/newsDetail_forward_34677657 |
| investing | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://au.investing.com/news/stock-market-news/openai-will-not-reveal-hardware-device-in-2026-as-planned-fortune-reports-4830554 |
| cna-aopl | ok | `c-cna-aopl.txt`（24 KB） | https://www.cna.com.tw/news/aopl/202612120123.aspx |
| fortune | ok | `c-fortune.txt`（14 KB） | https://fortune.com/2026/12/11/openai-will-not-reveal-hardware-device-in-2026-as-planned-ceo-sam-altman-says-leaks-could-start-to-happen/ |

抓取日志以外的文本：`c-reuters.txt`

热度：`docs/2612/1211/sources/c-heat.json`

## 命中

### 「奥链」（别名：奥联、Aolian、奥链（上海）、供应链管理）

- `c-aol.txt`（1 处）
  - 319：An OpenAI spokesperson said the unit, Aolian (Shanghai) Supply Chain Management Co Ltd, was established …
- `c-cna.txt`（1 处）
  - 505：路透報導，OpenAI發言人表示，旗下的「奧聯（上海）供應鏈管理有限公司」（Aolian (Shanghai) Supply Chain Management Co Ltd）是為支援供應鏈營運而成立。
- `c-ithome-1211.txt`（6 处，列前 3）
  - 1：OpenAI 在华首家子公司“奥链”落地，布局供应链管理、软件开发等业务 - IT之家
  - 68：OpenAI 在华首家子公司“奥链”落地，布局供应链管理、软件开发等业务
  - 80：IT之家 [https://www.ithome.com/] 12 月 11 日消息，国家企业信用信息公示系统显示，“奥链（上海）供应链管理有限公司”（下称“奥链”）于 2026 年 10 月 12 日成立，由美国 OAI Internati…
- `c-ithome.txt`（6 处，列前 3）
  - 1：OpenAI 回应在华首家子公司“奥链”设立：为支持供应链运营 - IT之家
  - 68：OpenAI 回应在华首家子公司“奥链”设立：为支持供应链运营
  - 78：….ithome.com/] 12 月 12 日消息，国家企业信用信息公示系统显示，OpenAI 在华落地的首家实体公司“奥链（上海）供应链管理有限公司”（下称“奥链”）于 2026 年 10 月 12 日成立，由美国 OAI Internati…
- `c-ltn.txt`（1 处）
  - 185：據《路透》報導，OpenAI發言人證實，這家名為「奧鏈」（Aolian （Shanghai） Supply Chain Management Co Ltd）的子公司，主要負責支援供應鏈運作。…
- `c-maccus.txt`（6 处，列前 3）
  - 60：…hina-subsidiary] on Friday, December 11, 2026. The company, Aolian (Shanghai) Supply Chain Management Co Ltd, was registered i…
  - 66：Aolian fits OpenAI’s hardware push, which has included a GPT-6 Ast…
  - 70：…h site IT Home [https://www.ithome.com/1/040/962.htm], puts Aolian’s registered capital at 500,000 yuan, about $75,000, and na…
- `c-reuters.txt`（1 处）
  - 19：An OpenAI spokesperson said the unit, Aolian (Shanghai) Supply ​Chain Management Co Ltd, was established…
- `c-sina-cj.txt`（3 处）
  - 75：日前，记者查询国家企业信用信息公示系统注意到，奥链（上海）供应链管理有限公司于2026年10月12日在上海自贸试验区注册成立，类型为有限责任公司（外国法人独资），认缴注册…
  - 83：工商信息显示，奥链（上海）的业务涵盖供应链管理服务、软件开发、货物进出口、技术进出口以及电子产品销售等硬件相关业务。
  - 97：“跨国科技公司通过设立供应链管理实体，通常旨在优化全球采购、物流及硬件制造环节。”一位市场人士分析称，上海自贸试验区的制度便利与长三角地区完备的供应链资…
- `c-straitstimes.txt`（1 处）
  - 86：An OpenAI spokesman said the unit, Aolian (Shanghai) Supply Chain Management, was established to supp…
- `c-thepaper.txt`（3 处）
  - 29：OpenAI已在上海自贸区设立其在中国内地的首家子公司——奥链（上海）供应链管理有限公司（下称“奥链”）。据外媒12月11日报道，OpenAI一名发言人在接受采访时表示，设立该公司是…
  - 31：天眼查工商信息显示，奥链成立于2026年10月12日，注册资本为50万元人民币，企业类型为有限责任公司（外国法人独资），注册地址位于中国（上海）…
  - 33：据公开披露的股权信息，奥链由美国公司OAI International, Inc.全资持有，后者是OpenAI旗下营利性主体OpenAI Grou…
- `c-ths.txt`（1 处）
  - 280：天眼查App显示，近日，奥链（上海）供应链管理有限公司成立，法定代表人为Stephen Anthony Bonovich，注册资本50万元，经营范围…
- `c-yahoo-proactive.txt`（1 处）
  - 559：The unit, Aolian (Shanghai) Supply Chain Management Co Ltd, was registered i…
- `c-zaobao.txt`（1 处）
  - 178：综合《科创板日报》等媒体报道，这家全资子公司名为奥链（上海）供应链管理有限公司，于10月12日在上海自由贸易试验区注册。公司认缴注册资本50万元人民币（约9万7000新元）…

### 「50万」（别名：500,000、注册资本、认缴）

- `c-ithome-1211.txt`（1 处）
  - 80：…”（下称“奥链”）于 2026 年 10 月 12 日成立，由美国 OAI International, Inc.控股，认缴资本为 50 万元，其法定代表人、财务负责人兼董事为 Stephen Anthony Bonovich，即 OpenAI…
- `c-ithome.txt`（1 处）
  - 78：…”（下称“奥链”）于 2026 年 10 月 12 日成立，由美国 OAI International, Inc.控股，认缴资本为 50 万元，其法定代表人、财务负责人兼董事为 Stephen Anthony Bonovich，即 OpenAI…
- `c-maccus.txt`（1 处）
  - 70：…ome.com/1/040/962.htm], puts Aolian’s registered capital at 500,000 yuan, about $75,000, and names its owner as OAI Internation…
- `c-sina-cj.txt`（1 处）
  - 75：…海）供应链管理有限公司于2026年10月12日在上海自贸试验区注册成立，类型为有限责任公司（外国法人独资），认缴注册资本50万元。
- `c-thepaper.txt`（1 处）
  - 31：天眼查工商信息显示，奥链成立于2026年10月12日，注册资本为50万元人民币，企业类型为有限责任公司（外国法人独资），注册地址位于中国（上海）自由贸易试验区奥纳路55号。公司经营范围包括供…
- `c-ths.txt`（1 处）
  - 280：…p显示，近日，奥链（上海）供应链管理有限公司成立，法定代表人为Stephen Anthony Bonovich，注册资本50万元，经营范围包括供应链管理服务、软件开发、货物进出口等，注册地在中国（上海）自由贸易试验区内。天眼查股权穿透信息显示，该…
- `c-yahoo-proactive.txt`（1 处）
  - 571：Its registered capital is 500,000 yuan, or about $74,900, which it has until 2031 to pay in.
- `c-zaobao.txt`（1 处）
  - 178：…》等媒体报道，这家全资子公司名为奥链（上海）供应链管理有限公司，于10月12日在上海自由贸易试验区注册。公司认缴注册资本50万元人民币（约9万7000新元），法人代表为OpenAI税务与贸易事务副总裁博诺维奇，经营范围包括软件开发、工业设计，以及…

### 「2026-10-12」（别名：10月12日、October 12）

- `c-aol.txt`（1 处）
  - 329：Registered in Shanghai's free trade zone on October 12, its listed business activities include software developmen…
- `c-cna.txt`（1 处）
  - 507：報導指出，奧聯是10月12日在上海自由貿易區註冊，登記營業項目包括軟體開發、工業設計，以及電子產品與機械銷售。
- `c-ctee.txt`（1 处）
  - 376：路透11日報導，OpenAI旗下奧聯（上海）供應鏈管理有限公司於今年10月12日在上海自貿區註冊成立，登記經營範圍包括軟體開發、工業設計，以及電子產品和機械設備銷售等。OpenAI發言人證實，成立該公…
- `c-ltn.txt`（1 处）
  - 185：…hai） Supply Chain Management Co Ltd）的子公司，主要負責支援供應鏈運作。該公司已於今年10月12日在上海自由貿易試驗區完成註冊，營業項目涵蓋軟體開發、工業設計，以及電子產品與機械設備銷售。
- `c-maccus.txt`（2 处）
  - 60：…ent Co Ltd, was registered in the city’s free trade zone on October 12, as the ChatGPT maker works on its first consumer device.
  - 103：…eadline followed, then Aolian’s registration in Shanghai on October 12 and OpenAI’s counterclaims against Apple on November 27. On…
- `c-reuters.txt`（1 处）
  - 32：Registered in Shanghai's free trade zone on October 12, its listed ​business activities include software ​developm…
- `c-sina-cj.txt`（1 处）
  - 75：日前，记者查询国家企业信用信息公示系统注意到，奥链（上海）供应链管理有限公司于2026年10月12日在上海自贸试验区注册成立，类型为有限责任公司（外国法人独资），认缴注册资本50万元。
- `c-thepaper.txt`（1 处）
  - 31：天眼查工商信息显示，奥链成立于2026年10月12日，注册资本为50万元人民币，企业类型为有限责任公司（外国法人独资），注册地址位于中国（上海）自由贸易试验区奥纳路55号。…
- `c-yahoo-proactive.txt`（1 处）
  - 559：…ent Co Ltd, was registered in Shanghai's free trade zone on October 12.
- `c-zaobao.txt`（1 处）
  - 178：综合《科创板日报》等媒体报道，这家全资子公司名为奥链（上海）供应链管理有限公司，于10月12日在上海自由贸易试验区注册。公司认缴注册资本50万元人民币（约9万7000新元），法人代表为OpenAI税务与贸易事务副总…

### 「ChatGPT」（别名：中国大陆、香港、Hong Kong、supported countries）

- `c-aol.txt`（2 处）
  - 313：BEIJING, Dec 11 (Reuters) - ChatGPT maker OpenAI has established its first subsidiary in mainla…
  - 333：It has a long-standing policy of making its AI models and ChatGPT unavailable to users in mainland China and Hong Kong.
- `c-cna-aopl.txt`（2 处）
  - 232：AI代理掀新戰局！Claude Duet開放使用 Meta、ChatGPT等4大平台怎麼選？ [/news/ait/202612115005.aspx]
  - 520：透過與艾夫的設計工作室LoveFrom合作，OpenAI希望將ChatGPT背後的技術，與打造iPhone等暢銷產品的設計專業結合。
- `c-cna.txt`（3 处）
  - 232：AI代理掀新戰局！Claude Duet開放使用 Meta、ChatGPT等4大平台怎麼選？ [/news/ait/202612115005.aspx]
  - 501：（中央社台北11日電）路透社（Reuters）今天報導，美國人工智慧（AI）公司、ChatGPT開發商OpenAI已在中國設立首家子公司，在上海自貿區註冊，進軍消費電子產業。
  - 511：路透指出，OpenAI與中國的關係微妙。OpenAI長期以來的政策是不向中國大陸及香港使用者提供旗下AI模型與ChatGPT服務。
- `c-ctee.txt`（6 处，列前 3）
  - 1：ChatGPT不開放中國用戶 OpenAI卻首度赴陸設子公司！背後硬體布局曝光 - 國際 - 工商時報
  - 334：ChatGPT不開放中國用戶 OpenAI卻首度赴陸設子公司！背後硬體布局曝光
  - 336：ChatGPT不開放中國用戶 OpenAI卻首度赴陸設子公司！背後硬體布局曝光
- `c-fortune.txt`（6 处，列前 3）
  - 70：… as initially planned—a slight but unexplained delay in the ChatGPT maker’s highly anticipated hardware debut.
  - 84：…en more of a fixture in the lives of its 1.2 billion weekly ChatGPT users, but it could also prove to be an expensive distracti…
  - 86：…tps://fortune.com/2025/05/21/openai-io-acquisition-jony-ive-chatgpt-sam-altman/] and said “we look forward to sharing our work …
- `c-ithome-1211.txt`（3 处）
  - 84：…爱尔兰、英国和日本的三家海外子公司，母公司均登记为 OAI International, Inc.，共同为 API 及 ChatGPT 企业、教育和商业版提供技术与运营支持。
  - 115：OpenAI 在 ChatGPT 中上线新的干预机制，可自动发出警告并终止有害对话 [https://www.ithome.com/1/039/581.…
  - 117：OpenAI 公布 ChatGPT 单次查询能耗数据：耗电中位数约 0.33 瓦时 [https://www.ithome.com/1/039/579.h…
- `c-ithome.txt`（2 处）
  - 113：AI 额度已重置：OpenAI 欢庆 GPT-6.3 Astra 发布，ChatGPT Plus 等享 3x 额度 [https://www.ithome.com/1/040/897.htm]
  - 119：在与医疗无关的对话中，ChatGPT 识别用户中风前兆并成功预警 [https://www.ithome.com/1/040/818.htm]
- `c-ltn.txt`（2 处）
  - 181：為大舉進軍消費性電子領域，ChatGPT開發商OpenAI首度在中國設立子公司。（路透社）
  - 191：OpenAI與中國的關係向來微妙。該公司長期執行封鎖政策，不對中國與香港用戶開放ChatGPT及旗下AI模型；此外，OpenAI也曾指控包括DeepSeek在內的中國AI開發商，透過「蒸餾」（distillatio…
- `c-maccus.txt`（4 处，列前 3）
  - 53：The ChatGPT maker registered a supply chain company in Shanghai in Octo…
  - 60：…istered in the city’s free trade zone on October 12, as the ChatGPT maker works on its first consumer device.
  - 62：…s Apple, Google, Meta and Amazon do for their own hardware. ChatGPT itself stays out, under a long-standing policy that keeps t…
- `c-openai-countries.txt`（8 处，列前 3）
  - 1：ChatGPT and OpenAI API supported countries and territories | OpenAI…
  - 7：ChatGPT [/en/collections/3742473-chatgpt]
  - 9：ChatGPT and OpenAI API supported countries and territories
- `c-reuters.txt`（2 处）
  - 8：BEIJING, Dec 11 (Reuters) - ChatGPT ​maker OpenAI has established its first subsidiary in mainl…
  - 34：It has a long-standing policy of ​making its AI models and ChatGPT unavailable to users in ​mainland China ⁠and Hong Kong.
- `c-sina-cj.txt`（2 处）
  - 146：04 年产6亿头猪为何一头也进不了香港？互害社会怪谁？
  - 158：08 香港前特首的七大罪状，看到第六条我笑了
- `c-straitstimes.txt`（6 处，列前 3）
  - 80：BEIJING – ChatGPT maker OpenAI has established its first subsidiary in mainla…
  - 92：It has a long-standing policy of making its AI models and ChatGPT unavailable to users in mainland China and Hong Kong.
  - 103：ChatGPT creator OpenAI loses second trademark opposition in Singapo…
- `c-thepaper.txt`（1 处）
  - 35：…nal, Inc.也是其在爱尔兰、英国和日本三家子公司的母公司。这三家公司为OpenAI的API（应用程序编程接口）以及ChatGPT企业版、教育版和商业版提供技术与运营支持。
- `c-yahoo-proactive.txt`（1 处）
  - 577：The move does not mean ChatGPT is coming to China, since OpenAI keeps access to its assist…
- `c-zaobao.txt`（5 处，列前 3）
  - 1：OpenAI设立首家中国大陆子公司 | 联合早报
  - 172：OpenAI设立首家中国大陆子公司
  - 174：美国人工智能（AI）巨头OpenAI在上海设立了首家中国大陆子公司。 （路透社档案照）

### 「立讯」（别名：歌尔、Luxshare、Goertek、The Information）

- `c-aol.txt`（1 处）
  - 317：It has also enlisted Chinese electronics manufacturer Luxshare to assemble a pocket AI device and approached Goertek, anot…
- `c-cna.txt`（1 处）
  - 509：路透並引述美國科技媒體「資訊報」（The Information）的報導，知情人士表示，OpenAI已找立訊精密（Luxshare）組裝一款口袋型AI設備，並接洽另一家蘋果中國供應商歌爾（Goertek），洽談零組件供應。
- `c-ctee.txt`（1 处）
  - 380：美國科技媒體The Information先前引述知情人士指出，OpenAI已委託中國電子製造商立訊精密組裝一款可隨身攜帶的AI裝置，並與另一家蘋果供應商歌爾股份…
- `c-ithome.txt`（2 处）
  - 88：…he Information 此前援引知情人士报道，OpenAI 还将一款口袋 AI 设备的组装业务交给了中国电子制造商立讯精密，并接洽了另一家苹果中国供应商歌尔股份采购零部件。
  - 92：《供应链确认 OpenAI 首款 AI 硬件年底启动出货：前苹果设计师 Jony Ive 合作打造，立讯精密等中国厂商深度参与 [https://www.ithome.com/1/029/152.htm]》
- `c-ltn.txt`（1 处）
  - 189：…去年斥資65億美元（約新台幣2148億元），收購由前蘋果設計長前蘋果設計長Jony Ive創立的硬體新創公司。科技媒體《The Information》引述知情人士指出，OpenAI已委託中國電子大廠立訊精密組裝一款口袋型AI裝置，並與另一家蘋果中國供應商歌爾股份接洽零…
- `c-maccus.txt`（2 处）
  - 85：…iting people familiar with the matter, that OpenAI enlisted Luxshare, a Chinese Apple supplier, to assemble a pocket AI device. …
  - 115：If The Information’s report on Luxshare and Goertek is right, OpenAI’s device would rely on the sam…
- `c-reuters.txt`（3 处）
  - 13：It has also enlisted Chinese electronics manufacturer Luxshare (002475.SZ)
  - 15：​to assemble a pocket AI device and approached Goertek (002241.SZ)
  - 17：…pple, for components, according to tech-focused publication The Information, which ​cited people familiar with the matter.
- `c-straitstimes.txt`（1 处）
  - 84：It has also enlisted Chinese electronics manufacturer Luxshare to assemble a pocket-sized artificial intelligence device a…
- `c-zaobao.txt`（1 处）
  - 184：美国科技媒体The Information引述知情人士披露，OpenAI已委托中国电子制造商立讯精密组装一款可放入口袋的AI设备，并与苹果的另一家中国供应商歌尔股份洽谈零部件供应。

### 「2027」（别名：Fortune、推迟）

- `c-aol.txt`（1 处）
  - 464：A revenge rematch looms as the USWNT draws Sweden in its 2027 Women's World Cup group
- `c-cna-aopl.txt`（7 处，列前 3）
  - 1：傳OpenAI硬體裝置延至2027年亮相 | 國際 | 中央社 CNA
  - 186：先進半導體需求旺 竹科2027年營業額挑戰2.95兆元 [/news/afe/202612120072.aspx]
  - 394：2027全台跨年攻略 演唱會卡司、煙火時間一次看 [https://newsworld.com.tw/article/20261…
- `c-cna.txt`（2 处）
  - 186：先進半導體需求旺 竹科2027年營業額挑戰2.95兆元 [/news/afe/202612120072.aspx]
  - 394：2027全台跨年攻略 演唱會卡司、煙火時間一次看 [https://newsworld.com.tw/article/20261…
- `c-ctee.txt`（1 处）
  - 407：OpenAI跨足硬體卡關？傳「家中的AI夥伴」將延至2027年亮相 [/news/20261212700614-430704]
- `c-fortune.txt`（55 处，列前 3）
  - 1：…reveal its hardware device in 2026 as previously planned. | Fortune
  - 12：Fortune 500 [/section/fortune-500/]
  - 31：…ew audit exposes a lot more than missing customers [https://fortune.com/2026/12/11/texas-greg-abbott-data-center-audit-ercot-no…
- `c-maccus.txt`（7 处，列前 3）
  - 66：…-start-to-happen/] that the device will not be shown before 2027, when it was already expected to go on sale.
  - 101：…& Fulfillment.” Its schedule puts vendor selection in March 2027, though OpenAI wrote that it expected to start partnerships…
  - 117：…large it will become. OpenAI declined to comment further to Fortune on the delay or its plans for the device.
- `c-sina-cj.txt`（1 处）
  - 119：高盛：全球资金考虑2027年重返亚洲股市 [//cj.sina.com.cn/articles/view/1905628462/7195952e0…

### 「奥纳路」（别名：集中登记地、2031）

- `c-thepaper.txt`（1 处）
  - 31：…年10月12日，注册资本为50万元人民币，企业类型为有限责任公司（外国法人独资），注册地址位于中国（上海）自由贸易试验区奥纳路55号。公司经营范围包括供应链管理服务、货物进出口、采购代理服务、软件开发、工业设计服务和电子产品销售等。奥链的法定代表…
- `c-yahoo-proactive.txt`（2 处）
  - 366：…-finance/student-loans/article/when-do-student-loans-resume-203115948.html]
  - 571：…pital is 500,000 yuan, or about $74,900, which it has until 2031 to pay in.
