# c 组取证索引（barking digest，2026-12-29T22:03:14+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| npc-ailaw-draft | ok | `c-npc-ailaw-draft.txt`（3 KB） | http://www.npc.gov.cn/npc/c2/c30834/202612/t20261228_459499.html |
| npc-press-1224 | ok | `c-npc-press-1224.txt`（8 KB） | http://www.npc.gov.cn/c2/c30834/202612/t20261225_459430.html |
| npc-flcaw | ok | `c-npc-flcaw.txt`（1 KB） | http://www.npc.gov.cn/flcaw/ |
| dexmal-readme | ok | `c-dexmal-readme.txt`（26 KB） | https://raw.githubusercontent.com/dexmal/opendm/main/README.md |
| dexmal-github-api | ok | — | https://api.github.com/repos/dexmal/opendm |
| dexmal-blog | blocked：正文过短（4 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://www.dexmal.com/blog/dm1-flash |
| dexmal-github | ok | `c-dexmal-github.txt`（32 KB） | https://github.com/dexmal/opendm |
| hf-model | ok | `c-hf-model.txt`（19 KB） | https://huggingface.co/Dexmal/DM1-Flash |
| hf-api | ok | — | https://huggingface.co/api/models/Dexmal/DM1-Flash |
| hf-readme | ok | `c-hf-readme.txt`（17 KB） | https://huggingface.co/Dexmal/DM1-Flash/raw/main/README.md |
| kimi-blog | ok | `c-kimi-blog.txt`（14 KB） | https://www.kimi.ai/blog/kimi-k3-2-flash |
| arena-webdev-kimi | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://arena.ai/leaderboard/code/webdev/models/kimi-k3.2-flash-max-fgpl |
| xinzhiyuan-kimi | ok | `c-xinzhiyuan-kimi.txt`（45 KB） | https://www.163.com/dy/article/LFAUUA3C0511ABV6.html |
| kimi-pricing | ok | `c-kimi-pricing.txt`（155 KB） | https://platform.kimi.ai/docs/pricing/chat |
| kimi-pricing-md | ok | — | https://platform.kimi.ai/docs/pricing/chat.md |
| aa-compare | ok | `c-aa-compare.txt`（13 KB） | https://artificialanalysis.ai/models/comparisons/kimi-k3-2-flash-vs-kimi-k3-1-pro |
| aa-kimi | ok | `c-aa-kimi.txt`（23 KB） | https://artificialanalysis.ai/models/kimi-k3-2-flash |
| kimi-quickstart | ok | `c-kimi-quickstart.txt`（266 KB） | https://platform.kimi.ai/docs/guide/kimi-k3-2-flash-quickstart |
| kimi-models | ok | `c-kimi-models.txt`（152 KB） | https://platform.kimi.ai/docs/models |
| deepmind-blog | ok | `c-deepmind-blog.txt`（16 KB） | https://deepmind.google/blog/dedicated-cryptanalysis-safeguards-for-gemini/ |
| weibo-cryptoscan | blocked：正文过短（17 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://m.weibo.cn/detail/5381130070000109 |
| tnw-gemini | ok | `c-tnw-gemini.txt`（16 KB） | https://thenextweb.com/news/google-gemini-encryption-safeguards-carbon-neon |
| google-policy | ok | `c-google-policy.txt`（6 KB） | https://policies.google.com/terms/generative-ai/use-policy |
| dexmal-paper | ok | `c-dexmal-paper.txt`（129 KB） | https://www.dexmal.com/downloads/DM1_Flash__Towards_Dexterous_Intelligence.pdf |
| officechai-crypto | ok | `c-officechai-crypto.txt`（11 KB） | https://officechai.com/ai/google-adds-cryptanalysis-safeguards-to-gemini-4-carbon-and-neon-joins-anthropic-and-openai-in-restricting-ai-use-for-breaking-cryptography/ |
| toutiao-cryptoscan | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://m.toutiao.com/article/7724171739772518938/ |
| kimi-cn-pricing | ok | `c-kimi-cn-pricing.txt`（155 KB） | https://platform.kimi.com/docs/pricing/chat |
| kimi-cn-quickstart | ok | `c-kimi-cn-quickstart.txt`（266 KB） | https://platform.kimi.com/docs/guide/kimi-k3-2-flash-quickstart |
| cryptoscan | ok | `c-cryptoscan.txt`（11 KB） | https://bitsofwork.org/cryptoscan.html |
| x-green-127 | ok | — | https://api.fxtwitter.com/matthew_d_green/status/2137297199033672068 |
| google-policy-update | ok | `c-google-policy-update.txt`（6 KB） | https://policies.google.com/terms/generative-ai/use-policy/update |
| kimi-cn-models | ok | `c-kimi-cn-models.txt`（151 KB） | https://platform.kimi.com/docs/models |
| aihot-webdev-1 | failed：首次失败（请求失败：连接失败），已重试；未取得响应：请求失败：连接失败（已重试 1 次） | — | https://aihot.virxact.com/items/rxef7jgu0y1f988j4245c59vw |
| kimi-cn-changelog | ok | `c-kimi-cn-changelog.txt`（181 KB） | https://platform.kimi.com/docs/platform-changelog |
| ithome-kimi | ok | `c-ithome-kimi.txt`（6 KB） | https://www.ithome.com/1/046/186.htm |
| aa-kimi-k3-1-pro | ok | `c-aa-kimi-k3-1-pro.txt`（27 KB） | https://artificialanalysis.ai/models/kimi-k3-1-pro |
| aihot-webdev-2 | failed：首次失败（请求失败：连接失败），已重试；未取得响应：请求失败：连接失败（已重试 1 次） | — | https://aihot.virxact.com/items/k5vyqv5h4781g7erglx8hql5y |
| aihot-webdev-3 | failed：首次失败（请求失败：连接失败），已重试；未取得响应：请求失败：连接失败（已重试 1 次） | — | https://aihot.virxact.com/items/kz8wkx0i5a3u362soeqdvp9gv |
| sina-bbt-kimi | ok | `c-sina-bbt-kimi.txt`（2 KB） | https://finance.sina.cn/2026-12-29/detail-inkfumfk9794058.d.html |
| kimi-cn-changelog2 | ok | `c-kimi-cn-changelog2.txt`（174 KB） | https://platform.kimi.com/docs/changelog |
| cryptoscan-methodology | ok | `c-cryptoscan-methodology.txt`（66 KB） | https://bitsofwork.org/methodology.html |
| ithome-kimi-arena | ok | `c-ithome-kimi-arena.txt`（5 KB） | https://www.ithome.com/0/046/186.htm |
| cryptoscan-updates | ok | `c-cryptoscan-updates.txt`（11 KB） | https://bitsofwork.org/updates.html |
| cryptoscan-people | ok | `c-cryptoscan-people.txt`（6 KB） | https://bitsofwork.org/people.html |
| cryptoscan-data | ok | — | https://bitsofwork.org/assets/cryptoscan-data.json |
| 21jingji-kimi | ok | `c-21jingji-kimi.txt`（10 KB） | https://www.21jingji.com/article/20261224/herald/240d61233b43df59502f2122a7c7556f.html |
| roboto-zero-home | blocked：正文过短（13 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://robochallenge.cn/ |

热度：`docs/2612/1230/sources/c-heat.json`

## 命中

### 「人工智能法」（别名：草案）

- `c-npc-ailaw-draft.txt`（5 处，列前 3）
  - 1：人工智能法草案提请全国人大常委会会议初次审议_中国人大网
  - 5：人工智能法草案提请全国人大常委会会议初次审议
  - 9：新华社北京12月28日电 《中华人民共和国人工智能法（草案）》12月28日提请十四届全国人大常委会第二十六次会议初次审议。
- `c-npc-flcaw.txt`（4 处，列前 3）
  - 1：法律草案
  - 5：首页 [http://www.npc.gov.cn/] > 法律草案征求列表
  - 9：法律草案名称
- `c-npc-press-1224.txt`（9 处，列前 3）
  - 11：…产业工人队伍建设法草案的议案；审议国务院关于提请审议价格法修正草案的议案、关于提请审议教师法修订草案的议案、关于提请审议人工智能法草案的议案、关于提请审议公路法修正草案的议案等。
  - 15：关于国有资产法草案三次审议稿。2026年11月，常委会第二十五次会议对国有资产法草案进行了二次审议。根据各方面意见，草案拟作以下主要修改：…
  - 17：关于刑事诉讼法修正草案二次审议稿。2026年11月，常委会第二十五次会议对刑事诉讼法修正草案进行了初次审议。根据各方面意见，草案拟作以下主要修…

### 「DM1-Flash」（别名：原力灵机）

- `c-dexmal-github.txt`（31 处，列前 3）
  - 320：[/dexmal/opendm/blob/main/docs/image/dm1-flash-header.jpg]
  - 322：[https://dexmal.github.io/opendm/paper/DM1-Flash-Towards-Dexterous-Intelligence.pdf]
  - 323：[https://www.dexmal.com/blog/dm1-flash]
- `c-dexmal-paper.txt`（138 处，列前 3）
  - 6：DM1-Flash: Towards Dexterous Intelligence
  - 11：precise motor control. We introduce DM1-Flash, a lightweight 5B-parameter robot foundation
  - 12：…odel that unifies both capabilities within a single policy. DM1-Flash combines text recognition,
- `c-dexmal-readme.txt`（27 处，列前 3）
  - 3：![DM1-Flash: Towards Dexterous Intelligence](docs/image/dm1-flash-heade…
  - 6：<a href="https://dexmal.github.io/opendm/paper/DM1-Flash-Towards-Dexterous-Intelligence.pdf"><img src="https://img.s…
  - 7：<a href="https://www.dexmal.com/blog/dm1-flash"><img src="https://img.shields.io/badge/📖-Tech_Blog-blue" a…
- `c-hf-model.txt`（42 处，列前 3）
  - 1：Dexmal/DM1-Flash · Hugging Face
  - 76：DM1-Flash [/Dexmal/DM1-Flash]
  - 99：dm1-flash
- `c-hf-readme.txt`（31 处，列前 3）
  - 13：- dm1-flash
  - 16：# DM1-Flash
  - 18：![DM1-Flash: Towards Dexterous Intelligence](assets/dm1-flash-header.jp…

### 「Kimi K3.2 Flash」（别名：K3.2 Flash）

- `c-21jingji-kimi.txt`（7 处，列前 3）
  - 44：12月22日，月之暗面发布首款Flash模型Kimi K3.2 Flash，主打速度、成本与性能平衡。新模型支持100万tokens上下文，原生支持图片和视频输入，当天起陆续上线Kimi Wor…
  - 54：有媒体在内测中测得，K3.2 Flash多个任务的平均生成速度约250 tokens/s，上下文接近满载时纯解码输出平均约240 tokens/s，但首toke…
  - 58：第三方机构Neurohive指出，在Max档下，K3.2 Flash因推理链更长，单任务中位耗时反而高于K3.1 Pro和DeepSeek同类模型；官方因此建议日常使用Low或High档，…
- `c-aa-compare.txt`（9 处，列前 3）
  - 1：Kimi K3.2 Flash vs Kimi K3.1 Pro - Release Intelligence, Performance & Pric…
  - 26：Kimi K3.2 Flash vs Kimi K3.1 Pro: Release Comparison
  - 28：Comparison of the Kimi K3.2 Flash and Kimi K3.1 Pro releases: 5 and 2 models respectively, ea…
- `c-aa-kimi-k3-1-pro.txt`（1 处）
  - 604：Kimi K3.2 Flash
- `c-aa-kimi.txt`（54 处，列前 3）
  - 1：Kimi K3.2 Flash Models - Intelligence, Performance & Price Comparison | Art…
  - 32：Kimi K3.2 Flash: Intelligence, Performance & Price Analysis
  - 85：Kimi K3.2 Flash (Max) is amongst the leading models in intelligence and rea…
- `c-ithome-kimi.txt`（8 处，列前 3）
  - 1：Kimi K3.2 Flash AI 智能水平追平 Kimi K3.1 Pro，智能体知识媲美 GPT-6.3 Astra - IT之家
  - 68：Kimi K3.2 Flash AI 智能水平追平 Kimi K3.1 Pro，智能体知识媲美 GPT-6.3 Astra
  - 80：…月 23 日消息，根据 Artificial Analysis 机构公布的最新评测数据，在智能指数基准中，月之暗面旗下 Kimi K3.2 Flash 模型（max） [https://www.ithome.com/1/045/486.htm]达到 43 分，与旗舰 K…
- `c-kimi-blog.txt`（28 处，列前 3）
  - 1：Kimi K3.2 Flash Tech Blog: Cost-Efficient and Fast AI
  - 21：Kimi K3.2 FlashNew [/ai-models/kimi-k3-2-flash]Kimi K3.1 Pro [/ai-models/ki…
  - 53：Kimi K3.2 Flash [/blog/kimi-k3-2-flash]Kimi K3.1 Pro [/blog/kimi-k3-1-pro]K…
- `c-kimi-cn-changelog.txt`（5 处，列前 3）
  - 11：🎉 Kimi K3.2 Flash 已正式发布，快来体验吧！ [https://platform.kimi.com/docs/guide/kimi-k3-…
  - 55：Kimi K3.2 Flash
  - 235：…选择旗舰 Kimi K3.1 Pro；文档处理、信息抽取等日常高频任务，以及实时助手、浏览器操作等低延迟场景，建议选择 Kimi K3.2 Flash。
- `c-kimi-cn-changelog2.txt`（5 处，列前 3）
  - 11：🎉 Kimi K3.2 Flash 已正式发布，快来体验吧！ [https://platform.kimi.com/docs/guide/kimi-k3-…
  - 65：[#-kimi-k3-2-flash-模型上线]🚀 Kimi K3.2 Flash 模型上线
  - 66：….2-flash 发布，支持 100 万 tokens 上下文窗口与原生图片、视频输入，主打速度、成本和性能平衡。详见 Kimi K3.2 Flash 模型介绍 [/docs/guide/kimi-k3-2-flash-quickstart] 与 模型推理价格说明 [/…
- `c-kimi-cn-models.txt`（4 处，列前 3）
  - 11：🎉 Kimi K3.2 Flash 已正式发布，快来体验吧！ [https://platform.kimi.com/docs/guide/kimi-k3-…
  - 55：Kimi K3.2 Flash
  - 292：…ool Calling。专业代码生成、智能对话、视觉推理，助力开发者构建下一代 AI 应用。","keywords":"Kimi K3.2 Flash,kimi-k3.2-flash,Kimi K3.1 Pro,kimi-k3.1-pro,Kimi K3,Moonsho…
- `c-kimi-cn-pricing.txt`（5 处，列前 3）
  - 11：🎉 Kimi K3.2 Flash 已正式发布，快来体验吧！ [https://platform.kimi.com/docs/guide/kimi-k3-…
  - 73：Kimi K3.2 Flash
  - 140：Kimi K3.2 Flash 模型介绍 [/docs/guide/kimi-k3-2-flash-quickstart]
- `c-kimi-cn-quickstart.txt`（26 处，列前 3）
  - 1：Kimi K3.2 Flash - Kimi API 开放平台
  - 11：🎉 Kimi K3.2 Flash 已正式发布，快来体验吧！ [https://platform.kimi.com/docs/guide/kimi-k3-…
  - 43：Kimi K3.2 Flash
- `c-kimi-models.txt`（4 处，列前 3）
  - 11：🎉 Kimi K3.2 Flash has launched! Start exploring now! [https://platform.kimi.a…
  - 54：Kimi K3.2 Flash
  - 291：…t, multimodal understanding, and Tool Calling.","keywords":"Kimi K3.2 Flash,kimi-k3.2-flash,Kimi K3.1 Pro,kimi-k3.1-pro,Kimi K3,Moonsho…
- `c-kimi-pricing.txt`（5 处，列前 3）
  - 11：🎉 Kimi K3.2 Flash has launched! Start exploring now! [https://platform.kimi.a…
  - 72：Kimi K3.2 Flash
  - 140：Kimi K3.2 Flash [/docs/guide/kimi-k3-2-flash-quickstart]
- `c-kimi-quickstart.txt`（28 处，列前 3）
  - 1：Kimi K3.2 Flash - Kimi API Platform
  - 11：🎉 Kimi K3.2 Flash has launched! Start exploring now! [https://platform.kimi.a…
  - 42：Kimi K3.2 Flash
- `c-sina-bbt-kimi.txt`（3 处）
  - 1：Kimi K3.2 Flash模型API正式上线_手机新浪网
  - 11：Kimi K3.2 Flash模型API正式上线
  - 18：北京商报讯（记者 魏蔚 鲁芹）12月28日晚，Kimi开放平台宣布，Kimi K3.2 Flash模型API（应用程序编程接口）正式上线Kimi开放平台，既方便开发者接入自己的应用，也支持企业内部开发与生产环境使用。
- `c-xinzhiyuan-kimi.txt`（15 处，列前 3）
  - 279：还有一款名字里还带着「小杯」标签的模型，让AI圈意识到Kimi K3.2 Flash这个小模型可能不简单。就在昨晚，它的 API 也正式登陆开放平台，让企业和开发者都能直接调用。
  - 313：…de Opus 5.5、Gemini 4 Neon等），而杀进全球第5（1,776分）、整个前十中唯一的中国模型，竟然是Kimi K3.2 Flash。
  - 317：12月22日首发榜：K3.2 Flash 位列第5。来源：Arena

### 「cryptanalysis」（别名：密码分析、CryptoScan）

- `c-cryptoscan-methodology.txt`（9 处，列前 3）
  - 9：CryptoScan [cryptoscan.html]
  - 126：Category rules in the main cryptanalysis rubric.
  - 308：surname/initial match within the cryptanalysis population, with first-name compatibility checks. Unresolve…
- `c-cryptoscan-people.txt`（2 处）
  - 9：CryptoScan [cryptoscan.html]
  - 20：Counted cryptanalysis by author, field and period: the few who wrote the most, an…
- `c-cryptoscan-updates.txt`（3 处）
  - 1：AI and cryptanalysis — Updates for defenders · Cryptanalytic Effort
  - 9：CryptoScan [cryptoscan.html]
  - 16：AI and cryptanalysis
- `c-cryptoscan.txt`（6 处，列前 3）
  - 1：CryptoScan — Bits of Work
  - 9：CryptoScan [cryptoscan.html]
  - 18：Will AI do the cryptanalysis?
- `c-deepmind-blog.txt`（6 处，列前 3）
  - 1：Dedicated cryptanalysis safeguards for Gemini — Google DeepMind
  - 487：Dedicated cryptanalysis safeguards for Gemini
  - 491：…com/intent/tweet?url=https://deepmind.google/blog/dedicated-cryptanalysis-safeguards-for-gemini/&text=Dedicated%20cryptanalysis%20saf…
- `c-officechai-crypto.txt`（6 处，列前 3）
  - 1：Google Adds Cryptanalysis Safeguards To Gemini 4 Carbon And Neon, Joins Anthropic And…
  - 34：Google Adds Cryptanalysis Safeguards To Gemini 4 Carbon And Neon, Joins Anthropic And…
  - 36：…026December 27, 2026 [https://officechai.com/ai/google-adds-cryptanalysis-safeguards-to-gemini-4-carbon-and-neon-joins-anthropic-and-…
- `c-tnw-gemini.txt`（2 处）
  - 102：…on, Google DeepMind [https://deepmind.google/blog/dedicated-cryptanalysis-safeguards-for-gemini/] said on Sunday. Anthropic banned su…
  - 122：…yptographer at Johns Hopkins University, runs a test called CryptoScan [https://bitsofwork.org/cryptoscan.html]. It asks AI models…
