# d 组取证索引（barking digest，2026-12-12T01:37:56+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| d5-minimax-company | blocked：正文过短（14 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://platform.minimax.cn/activity/MIM_Companies_Institutions |
| d5-minimax-individual | blocked：正文过短（14 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://platform.minimax.cn/activity/MIM_Individual |
| d4-kimi | ok | `d-d4-kimi.txt`（15 KB） | https://www.kimi.com/academy/kimi-work-office-plugin-update |
| d3-arxiv-abs | ok | `d-d3-arxiv-abs.txt`（8 KB） | https://arxiv.org/abs/2612.11280 |
| d1-zyphra | ok | `d-d1-zyphra.txt`（21 KB） | https://www.zyphra.com/our-work/zaya1.5-8b-diffusion |
| d2-verge | ok | `d-d2-verge.txt`（18 KB） | https://www.theverge.com/ai-artificial-intelligence/1054318/chamberlain-myq-tos-jan-6-dec-10-revisions-opt-in-ai-training-intellectual-property |
| d6-hindustan | ok | `d-d6-hindustan.txt`（41 KB） | https://www.hindustantimes.com/world-news/us-news/jensen-huang-hearing-read-nvidia-ceo-s-prepared-statement-before-us-house-intelligence-committee-101796936356720.html |
| d6-house-chair | ok | `d-d6-house-chair.txt`（6 KB） | https://intelligence.house.gov/2026/12/10/chairman-crawford-statement-on-jensen-huang-testimony-before-house-intel-committee |
| d7-time | ok | `d-d7-time.txt`（67 KB） | https://time.com/article/2026/12/10/person-of-the-year-2026-dario-amodei/ |
| d8-ir-retail | blocked：正文过短（31 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://jobs.ashbyhq.com/openai/da6cbe58-b388-4ea4-98e7-649b757fb5cd |
| d8-ir-institutional | blocked：正文过短（24 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://jobs.ashbyhq.com/openai/090d599d-20cc-4bf8-a3a7-aa3841f6d2e4 |
| d3-arxiv-pdf | ok：响应为 PDF，按 180 秒限时重新请求 | `d-d3-arxiv-pdf.txt`（247 KB） | https://arxiv.org/pdf/2612.11280 |
| d6-tx-first | ok | `d-d6-tx-first.txt`（4 KB） | https://news.qq.com/rain/a/20261211A07VPE00 |
| d6-verge-huang | ok | `d-d6-verge-huang.txt`（20 KB） | https://www.theverge.com/tech/1054033/jensen-huang-nvidia-house-intelligence-hearing |
| d6-ithome | ok | `d-d6-ithome.txt`（6 KB） | https://www.ithome.com/1/040/421.htm |
| d3-github | ok | `d-d3-github.txt`（21 KB） | https://github.com/SakanaAI/AutoSim |
| d5-minimax-io | ok | `d-d5-minimax-io.txt`（3 KB） | https://www.minimax.io/news |
| d2-myq-tos | ok | `d-d2-myq-tos.txt`（85 KB） | https://www.myq.com/terms-of-use-2027 |
| d6-huxiu | ok | `d-d6-huxiu.txt`（12 KB） | https://www.huxiu.com/article/4912775.html |
| d6-anyscale | ok | `d-d6-anyscale.txt`（8 KB） | https://www.anyscale.com/blog/building-a-multi-cloud-full-stack-ai-platform |
| d6-nscale-news | failed：HTTP/1.1 404 Not Found | — | https://nscale.com/news |

抓取日志以外的文本：`d-d8-ir-institutional.txt`、`d-d8-ir-retail.txt`

热度：`docs/2612/1210/sources/d-heat.json`

## 命中

### 「ZAYA1.5」（别名：Zyphra）

- `d-d1-zyphra.txt`（40 处，列前 3）
  - 1：ZAYA1.5-8B-Diffusion | Zyphra
  - 15：…tact sales [/contact-sales]Inference Sign in [https://cloud.zyphra.com]
  - 18：Zyphra Cloud [https://cloud.zyphra.com]MAIA Beta & Download [/maia…

### 「2.1 times faster」

- `d-d1-zyphra.txt`（2 处）
  - 116：…oregressively in the same forward pass, so it decodes up to 2.1 times faster than running autoregressively, with the same output distrib…
  - 124：…m 1 to 64 concurrent requests, diffusion decoding is 1.7 to 2.1 times faster than the same weights decoding autoregressively. We worked …

### 「49.5%」

- `d-d1-zyphra.txt`（2 处）
  - 116：…d across 16 coding, agentic and reasoning evals it averages 49.5%, level with Nemotron 3.5 Lightning at under a third of the …
  - 166：Averaged across all 16 evals, ZAYA1.5-8B-Diffusion scores 49.5%, level with Nemotron 3.5 Lightning at under a third of the …

### 「Chamberlain」（别名：myQ、opt-in）

- `d-d2-myq-tos.txt`（132 处，列前 3）
  - 1：Terms of Use for MyQ Services and Products | myQ
  - 23：myQ App
  - 32：Device Compatibility [/how-to-connect-to-myq]
- `d-d2-verge.txt`（16 处，列前 3）
  - 1：After outcry, Chamberlain decides it doesn’t own your data | The Verge
  - 208：After outcry, Chamberlain decides it doesn’t own your data
  - 242：After outcry, Chamberlain decides it doesn’t own your data
- `d-d6-verge-huang.txt`（2 处）
  - 430：After outcry, Chamberlain decides it doesn’t own your data [/ai-artificial-intelligen…
  - 448：After outcry, Chamberlain decides it doesn’t own your data [/ai-artificial-intelligen…

### 「AutoSim」

- `d-d3-arxiv-abs.txt`（1 处）
  - 36：…, the search for complete programs that reproduce data, and AutoSim, a system in which coding agents write, execute, and iterat…
- `d-d3-arxiv-pdf.txt`（157 处，列前 3）
  - 1：… https://github.com/SakanaAI/AutoSim
  - 17：… for complete programs that reproduce data, and AutoSim, a system in which coding agents write, execute,
  - 18：…s against measurements. Among the compared learned methods, AutoSim
- `d-d3-github.txt`（110 处，列前 3）
  - 1：GitHub - SakanaAI/AutoSim: Agents that write simulators from data · GitHub
  - 9：… in [/login?return_to=https%3A%2F%2Fgithub.com%2FSakanaAI%2FAutoSim]
  - 149：… in [/login?return_to=https%3A%2F%2Fgithub.com%2FSakanaAI%2FAutoSim]

### 「t+max」

- `d-d3-arxiv-pdf.txt`（1 处）
  - 57：…+4 t+16 t+32 t+max

### 「90 million」

- `d-d3-arxiv-pdf.txt`（1 处）
  - 1630：a median of 10 hours on 8 CPU cores and used a median of 90 million provider-counted tokens,

### 「Kimi Work」（别名：30+ 款办公插件）

- `d-d4-kimi.txt`（17 处，列前 3）
  - 1：Kimi Work 30+ 办公插件上新，连接你常用的办公软件
  - 9：Kimi [/]Kimi Work [/products/kimi-work]Kimi Code [/code]Kimi 移动端 [/products/k…
  - 65：Kimi Work 入门指南 [/academy/kimi-work-getting-started]Kimi Code 入门指南 [/a…

### 「MIM」（别名：Internal Model）：各文本均无命中

### 「Fleet Intelligence」（别名：retain ownership）

- `d-d2-verge.txt`（2 处）
  - 403：Jensen Huang says Nvidia will ‘retain ownership’ of AI cloud systems to combat chip smuggling [/tech/105403…
  - 423：Jensen Huang says Nvidia will ‘retain ownership’ of AI cloud systems to combat chip smuggling [/tech/105403…
- `d-d6-hindustan.txt`（4 处，列前 3）
  - 525：…nal cloud providers. Under the new arrangement, Nvidia will retain ownership of the systems it supplies and track their location and use…
  - 551：…VIDIA will supply complete, integrated computer systems and retain ownership of them for their entire useful life, giving us visibility …
  - 553：…rforming periodic physical inspections and deploying NVIDIA Fleet Intelligence designed to verify GPU identity and location. Cloud provide…
- `d-d6-huxiu.txt`（3 处）
  - 41：英伟达要求定期检查、用Fleet Intelligence核验GPU身份位置，并披露最终用户；需美许可者须先获批。
  - 89：除了归属权之外，黄仁勋提出，英伟达会定期派人到现场检查，同时部署自己的Fleet Intelligence软件，核验GPU的身份和位置。
  - 93：这套软件在此次质询前就已投入使用。英伟达11月30日披露，Fleet Intelligence于2025年推出，当时已覆盖超过10万块在用的数据中心GPU。公司还提出，将要求美国以外的Neocloud使用这套工具，…
- `d-d6-tx-first.txt`（2 处）
  - 25：英伟达也收紧对下游一些海外数据中心的监控。该公司上周宣布将采用安全工具Fleet Intelligence来验证产品身份和位置，适用于非美国新云服务提供商，随后又改变了与小型云服务商的合作模式。
  - 27：…CEO黄仁勋出席美国众议院情报委员会闭门听证会前准备的证词，英伟达计划针对小型云服务厂商采用“端到端合规商业模式”，通过Fleet Intelligence追踪，将在整个使用寿命期间保留所有权，以掌控每套系统的位置和使用者信息。市场分析认为英伟达这一做法或能缓解新云厂商的采购…
- `d-d6-verge-huang.txt`（7 处，列前 3）
  - 1：Jensen Huang says Nvidia will ‘retain ownership’ of AI cloud systems to combat chip smuggling | The Verge
  - 208：Jensen Huang says Nvidia will ‘retain ownership’ of AI cloud systems to combat chip smuggling
  - 242：Jensen Huang says Nvidia will ‘retain ownership’ of AI cloud systems to combat chip smuggling

### 「Vera Rubin」

- `d-d6-hindustan.txt`（1 处）
  - 557：Blackwell is our previous generation. Vera Rubin, our newest generation, is already in volume production. St…
- `d-d6-huxiu.txt`（8 处，列前 3）
  - 31：**英伟达拟对区域云厂商供Vera Rubin改为“只租不卖”，产权归己并核验最终用户；Neocloud融资减压却失去GPU抵押资产，股价承压。**
  - 37：从Vera Rubin起，区域云厂商可运营出租，但设备至退役产权归英伟达；大型科技公司不适用，Nebius等可能适用。
  - 63：黄仁勋在提交给众议院情报委员会的书面证词中表示，英伟达计划改变向区域云厂商供应新一代Vera Rubin的方式。云厂商仍可运营整套设备、向客户出租算力，但直到机器退役，产权都归英伟达。英伟达还会定期上门检查，并要求云厂商披露…
- `d-d6-verge-huang.txt`（4 处，列前 3）
  - 244：Nvidia will also limit access to its new Vera Rubin chips.
  - 246：Nvidia will also limit access to its new Vera Rubin chips.
  - 289：… only offer “regional cloud providers” access to its newest Vera Rubin chip under its new framework.

### 「Nscale」（别名：Anyscale）

- `d-d6-anyscale.txt`（24 处，列前 3）
  - 1：We’re staying independent to build a full-stack AI cloud | Anyscale
  - 5：Anyscale [/]
  - 17：Log in [https://console.anyscale.com]$500 in Credits for KubeRay [https://authkit.anyscale.c…
- `d-d6-huxiu.txt`（1 处）
  - 71：这项变化来得挺不是时候。听证会前一天，英伟达投资的Nscale表示，由于项目融资尚未全部落实，西弗吉尼亚州一处数据中心的施工将分阶段暂停。融资担忧波及其他云厂商。
- `d-d6-ithome.txt`（5 处，列前 3）
  - 82：…型的背后，是新云厂商（Neocloud，指专门出租 GPU 算力的云服务商）正面临融资压力。由英伟达支持的英国新云公司 Nscale 已宣布暂停建设位于西弗吉尼亚州的 Monarch 计算园区。
  - 84：该园区原本用于为 Anthropic 提供算力，Nscale 表示公司没有出售该地块，只是在敲定整体项目融资期间暂时停工。
  - 86：Monarch 园区计划投资超过 690 亿美元（IT之家注：现汇率约合 4,614.86 亿元人民币），是 Nscale 与 Anthropic 达成的 450 亿美元（现汇率约合 3,009.69 亿元人民币）算力协议的核心。此前《金融时…
- `d-d6-tx-first.txt`（4 处，列前 3）
  - 1：450亿美元项目卡壳！Nscale建设延期拉响英伟达产业链警报_腾讯新闻
  - 3：450亿美元项目卡壳！Nscale建设延期拉响英伟达产业链警报
  - 15：基于对数据中心建设融资前景的担忧，资本市场对数据中心建设进度延缓消息较为敏感。英国AI云服务商Nscale在当地时间周三晚间称，与美国西弗吉尼亚州Monarch计算园区相关的融资尚未落实，导致建设所需时间延长。如果融资完成，M…

### 「CoreWeave」（别名：Nebius）

- `d-d6-huxiu.txt`（6 处，列前 3）
  - 37：从Vera Rubin起，区域云厂商可运营出租，但设备至退役产权归英伟达；大型科技公司不适用，Nebius等可能适用。
  - 45：租赁降低启动资金和信贷压力，但GPU不再是自有抵押物，融资更依赖客户合同；Nebius式7.75亿美元GPU贷款难复制，CoreWeave跌6.4%、Nebius跌9.9%。
  - 65：…区域云厂商。如果它的主业是向客户出租GPU，供客户训练或运行AI模型，那它同时也是一家Neocloud。有知情人士表示，Nebius这样的Neocloud很可能在适用范围内。
- `d-d6-ithome.txt`（1 处）
  - 90：消息传出后，CoreWeave、Nebius 和 Iren 周四股价下跌 3% 至 4%，Nscale 的支持方 Aker 下跌 5%。
- `d-d6-tx-first.txt`（1 处）
  - 13：新云厂商Nebius（NBIS.O）跌9.87%，CoreWeave（CRWV.O）跌6.41%，数据中心运营商Iren（IREN.O）跌3.85%。AI芯片厂商英伟达（NVDA.O）和A…

### 「Dario Amodei」（别名：Person of the Year）

- `d-d6-hindustan.txt`（1 处）
  - 566：Anthropic's Dario Amodei denies he was behind leaks that led to Jensen Huang scandal…
- `d-d7-time.txt`（7 处，列前 3）
  - 1：Dario Amodei: Person of the Year 2026
  - 31：Person of the Year [/tag/person-of-the-year/]
  - 36：Person of the Year

### 「Investor Relations」（别名：325）

- `d-d3-arxiv-pdf.txt`（1 处）
  - 1267：267 of Proceedings of Machine Learning Research, pages 55325–55359, 2025b.
- `d-d5-minimax-io.txt`（3 处）
  - 21：About [/about]News [/news]Investor Relations [https://ir.minimax.io/]
  - 59：About [/about]News [/news]Investor Relations [https://ir.minimax.io/]
  - 103：Investor Relations [https://ir.minimax.io/]
- `d-d6-hindustan.txt`（1 处）
  - 853：…-by-trump-s-white-house-ballroom-architect-report-101796970932550.html]
- `d-d8-ir-institutional.txt`（6 处，列前 3）
  - 1：Investor Relations @ OpenAI
  - 2：Investor Relations
  - 20：$234K – $325K • Offers Equity
- `d-d8-ir-retail.txt`（6 处，列前 3）
  - 1：Investor Relations, Retail @ OpenAI
  - 2：Investor Relations, Retail
  - 16：$293K – $325K • Offers Equity
