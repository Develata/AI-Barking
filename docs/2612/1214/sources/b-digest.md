# b 组取证索引（barking digest，2026-12-15T23:25:43+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| decoder-korea | ok | `b-decoder-korea.txt`（9 KB） | https://the-decoder.com/south-korea-launches-free-government-backed-ai-service-to-rival-chatgpt/ |
| cna-ai | ok | `b-cna-ai.txt`（25 KB） | https://www.cna.com.tw/news/ait/202612140224.aspx |
| chosun-ai | ok | `b-chosun-ai.txt`（9 KB） | https://biz.chosun.com/en/en-it/2026/12/14/RS34WM3KAVGDLFDSUBGRLBEIMU |

## 命中

### 「90%」（别名：90、paid、free）

- `b-chosun-ai.txt`（10 处，列前 3）
  - 38：…eryone's AI operators rate models against free ChatGPT, not paid rivals
  - 46：…Minister Bae Kyung-hoon said its performance was "more than 90% of the paid versions of foreign services," while operators …
  - 50：…ch. They said their Everyone's AI models performed at about 90% of GPT-5.6 Luna, the free version of ChatGPT.
- `b-cna-ai.txt`（7 处，列前 3）
  - 217：台股回檔 投信看好高股息與平衡型ETF重獲青睞 [/news/afe/202612150190.aspx]
  - 369：[/video/globalview/4357904]
  - 371：普丁射末日飛彈 英軍參謀長警告威權四國合流 [/video/news/4357903]
- `b-decoder-korea.txt`（12 处，列前 3）
  - 1：South Korea launches free, government-backed AI service to rival ChatGPT
  - 54：South Korea launches free, government-backed AI service to rival ChatGPT
  - 56：South Korea is launching a free, government-backed AI service as an alternative to foreign …

### 「GPT-5.6」（别名：Luna、Astra、Solar、EXAONE、Kanana）

- `b-chosun-ai.txt`（5 处，列前 3）
  - 50：…y said their Everyone's AI models performed at about 90% of GPT-5.6 Luna, the free version of ChatGPT.
  - 52：…nst several internal benchmarks, it performed at 90~100% of GPT-5.6 Luna. It was better in some areas and relatively weaker in …
  - 56：…AI, also said, "We see it as performing at more than 90% of GPT-5.6 Luna. It performs worse in some areas, such as coding and i…
- `b-cna-ai.txt`（1 处）
  - 518：Kakao的服務奠基於自家Kanana模型與LG AI研究院（LG AI Research）的EXAONE模型，這項服務取得用戶授權與身分驗證後，可代為申領政府公共證明文件和預訂火車票。
- `b-decoder-korea.txt`（1 处）
  - 135：OpenAI launches GPT-6.3 Astra with direct audio-video processing and a day-long persisten…

### 「8」（别名：11、65、Artificial Analysis）

- `b-cna-ai.txt`（71 处，列前 3）
  - 64：解釋性新聞 [/topic/newstopic/4478.aspx]
  - 84：花蓮地院公布重新計票結果 游淑貞勝張峻238票 [/news/aipl/202612140212.aspx]
  - 104：主動中信台灣收益1/4除息 維持上月相同擬配發0.138元 [/news/afe/202612150339.aspx]
- `b-decoder-korea.txt`（7 处，列前 3）
  - 14：DESwitch to German [https://the-decoder.de/?p=66559]
  - 24：DESwitch to German [https://the-decoder.de/?p=66559]
  - 40：Discord [https://discord.gg/8VKkHAacn8]
