# 1214 期 B 组取证（韩国「全民 AI」上线口径）

口径：行号为 `docs/2612/1214/sources/` 下存档文本的行号，逐字摘句。三篇均为 2026-12-15 23:25（北京）存档：`b-chosun-ai.txt`（Chosun Biz 英文，12-14 17:50 KST 输入，308,268 B HTML；第 66 行注明 AI 翻译）、`b-cna-ai.txt`（中央社 12-14 18:16，12-15 10:52 更新，118,240 B HTML）、`b-decoder-korea.txt`（The Decoder 12-14，引 Reuters，148,844 B HTML）。**韩国科技部官方新闻稿与 ai4all.go.kr 官方页本轮未取得**。

## 事件与时间

- `b-cna-ai.txt` 第 510–512 行：「韓國科學技術資訊通信部（MSIT，下稱科技部）攜手電信公司鮮京電信（SK Telecom）、韓國電信（KT Corporation，KT）以及科技公司Kakao，推出名為「全民AI」（AI for All）的首波服務，全部採用韓國自研AI模型。」「這些服務預計當地時間15日上午10時起透過應用程式和網站開放民眾使用，還可利用電話、簡訊、線上即時通訊軟體及電視使用部分服務。」（首尔 10 时＝北京 9 时；CNA 题头 2026/12/14 18:16，12/15 10:52 更新）
- `b-chosun-ai.txt` 第 46 行：「…the government-led service, which launches on the 15th.」；第 50 行：三家运营商的记者会在「Seoul's Gwangjin district on the 14th, a day before the service's launch.」
- `b-decoder-korea.txt` 第 56–60 行：science ministry unveiled "AI for All" alongside SK Telecom, KT, and Kakao；runs exclusively on homegrown models；launches Tuesday；2027 年计划支出约 1.89 亿美元，12 月 15–30 日公开测试。

## 两套 90% 口径

- `b-chosun-ai.txt` 第 46 行：「Deputy Prime Minister and Ministry of Science and ICT Minister Bae Kyung-hoon said its performance was "more than 90% of the paid versions of foreign services," while operators SK Telecom, KT and Kakao all put it at "around 90% of the free version of ChatGPT."」← 批注底图 `chosun-90-raw.png` 第 1 段（块 19）
- 第 50 行：「They said their Everyone's AI models performed at about 90% of GPT-5.6 Luna, the free version of ChatGPT.」← 同一底图第 2 段（块 24）
- 第 52 行 SKT 金智勋：「When we tested it against several internal benchmarks, it performed at 90~100% of GPT-5.6 Luna…」
- 第 54 行 AXZ CEO 李健秀：「On the 13th, we ran our own test with 1,000 questions comparing the quality of answers from the free version of ChatGPT and our service, and ours was at the 90% level. We are still weak in technical areas such as coding…」
- 第 56 行 Kakao 柳容河：「We see it as performing at more than 90% of GPT-5.6 Luna. It performs worse in some areas, such as coding and image generation…」
- 第 58 行（部长 12-1 内阁会议）：「In the early stages (of the Everyone's AI project), the goal was to provide something on par with the free versions of foreign services. We thought there would be no advantage in offering a service that was simply at the same level as the free versions, and now we have reached nearly 90% or more of the performance of the paid versions (of foreign services).」
- 第 60 行科技部 AI 政策规划司长 Gong Jin-ho：「Separate from the test comparing it with GPT-5.6 Luna, there were areas, including some scientific fields, where it achieved 90% of the performance of paid versions of foreign models. That is why (Deputy Prime Minister Bae) said what he did.」
- `b-cna-ai.txt` 第 522 行：「裴慶勳本月稍早在一場內閣會議中說，「全民AI」服務的能力幾乎達到外國付費AI服務表現的90%，但未指名作為比較基準的外國服務名稱或評估標準。」← 佐证「未指名基准」
- 第 524 行：「AI模型基準測試平台Artificial Analysis今天提供的資料顯示，「全民AI」服務營運商使用的底層模型在智慧指數得分介於8至11分。相較下，排名第一的Anthropic模型得分為65分。」← 批注底图 `cna-8-11-raw.png`（块 34）
- 第 528 行：「專家表示，這項服務適用韓國本地且僅採用韓國自研AI模型，這個做法顯得相當獨特。」另第 518 行：Kakao 用自家 Kanana 与 LG AI 研究院 EXAONE。

## 免费与付费边界

- `b-chosun-ai.txt` 第 64 行（科技部 AI 政策企划官 Lee Jin-su）：「Everyone in the country can use the basic chatbot and public service functions free of charge, with no usage limits. Some specialized services will initially be free when they launch, but they may gradually become paid services…」；政府现行结构支持到 2030 年（同段）。
- `b-chosun-ai.txt` 第 62 行：AXZ 李健秀称 Astra 与 Solar 的差距「about the difference between an elementary school student and an adult」，Astra 参数量可能至少是 Solar Pro 4（2500 亿参数）的 4~10 倍；正文未用此比喻，留档。
- `b-decoder-korea.txt` 第 58 行：24.7 million people used the ChatGPT app in September（WiseApp Retail）。

## 缺口、风控与扫描勘误

- 缺口：韩国科技部新闻稿、AI for All 官网与使用条款未取得；Chosun 英文稿为 AI 翻译（第 66 行），CNA 为中央社编译；官方未公布「90%」的评测方法与题目。AA 的 8–11 区间仅按 CNA 归属引用，本机榜页另见 Solar Pro 4 14.16、K-EXAONE 2.0 7.56、A.X-K2 9.04 等，未逐项复核，不入正文。
- 风控：外国政府政策题材，内部标「风控」；标题、封面与卡片只用中性词汇，保留主张者、日期与限定（「部长称」「运营商称」「科技部官员称」「近90%或更高」）。
- 扫描勘误：①扫描稿写部长「约 90% 付费版」，实为 nearly 90% or more，正文写「近90%或更高」；②扫描稿把「12-14 发布会」统称，Chosun 记者会确在 14 日、部长引语出自 12-1 内阁会议，正文分记；③扫描稿标题写「90% 是自测的」未含 AA 对照，正文与吠点②补入；④24.7M、1.89 亿美元等未进正文，留档。
