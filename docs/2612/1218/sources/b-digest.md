# b 组取证索引（barking digest，2026-12-20T01:38:50+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| etched-home | ok | `b-etched-home.txt`（5 KB） | https://www.etched.com/ |
| etched-blog | ok | `b-etched-blog.txt`（1 KB） | https://www.etched.com/blog |
| etched-blog-post | failed：HTTP/1.1 404 Not Found | — | https://www.etched.com/blog-posts/etched-and-openai |
| openai-etched | ok | `b-openai-etched.txt`（9 KB） | https://openai.com/index/faster-inference-with-etched |
| etched-progress | ok | `b-etched-progress.txt`（3 KB） | https://www.etched.com/progress |
| 163-2 | ok | `b-163-2.txt`（37 KB） | https://www.163.com/dy/article/LEHE65KK0511BLFD.html |
| 163-1 | ok | `b-163-1.txt`（38 KB） | https://www.163.com/dy/article/LEH0AM9D0511B8LM.html |
| etched-zero-to-one | ok | `b-etched-zero-to-one.txt`（2 KB） | https://www.etched.com/progress/from-zero-to-one |
| ithome | ok | `b-ithome.txt`（8 KB） | https://www.ithome.com/1/044/481.htm |
| cnyes | ok | `b-cnyes.txt`（4 KB） | https://news.cnyes.com/news/id/6699174 |
| cnbeta | ok | `b-cnbeta.txt`（11 KB） | https://www.cnbeta.com.tw/articles/tech/1591562.htm |
| ifeng | ok | `b-ifeng.txt`（5 KB） | https://tech.ifeng.com/c/8yyuRlLlgC9 |
| itsdw | ok | `b-itsdw.txt`（9 KB） | https://www.itsdw.cn/news/62957.html |
| cnbeta-2 | ok | `b-cnbeta-2.txt`（11 KB） | https://www.cnbeta.com.tw/articles/tech/1591536.htm |
| tradingview | ok | `b-tradingview.txt`（8 KB） | https://www.tradingview.com/news/binance_news:1d2600002094b:0-etched-and-openai-collaborate-to-write-kimi-k3-operator-in-28-hours/ |
| openai-rss | ok | — | https://openai.com/news/rss.xml |
| etched-clusters | ok | `b-etched-clusters.txt`（5 KB） | https://www.etched.com/progress/frontier-inference-clusters |
| etched-accelerating | ok | `b-etched-accelerating.txt`（2 KB） | https://www.etched.com/progress/accelerating-inference |
| etched-mediakit | ok | `b-etched-mediakit.txt`（2 KB） | https://www.etched.com/media-kit |
| uniteai | ok | `b-uniteai.txt`（18 KB） | https://www.unite.ai/openai-models-optimize-inference-on-unfamiliar-etched-hardware/ |
| ie | ok | `b-ie.txt`（18 KB） | https://interestingengineering.com/ai-robotics/openai-models-etched-chips-97-percent-roofline-28-hours |
| sohu-1 | ok | `b-sohu-1.txt`（4 KB） | https://m.sohu.com/a/1116996733_114760 |
| sohu-2 | ok | `b-sohu-2.txt`（3 KB） | https://m.sohu.com/a/1117073903_362225 |
| aihot | ok | `b-aihot.txt`（5 KB） | https://aihot.news/en/story/1ab91f46-1c2f-41f7-b3fc-ffb37421eb4e |

热度：`docs/2612/1218/sources/b-heat.json`

## 命中

### 「Etched」（别名：Sohu、first-gen）

- `b-163-1.txt`（7 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%|余弦|大模型|kimi|openai|deepseek_网…
  - 251：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 256：…om/special/0077jt/tipoff.html?title=OpenAI%E6%90%BA%E6%89%8BEtched%EF%BC%8C%E8%AE%A9DeepSeek-V3.1%20AI%E8%A7%A3%E7%A0%81%E9%80…
- `b-163-2.txt`（7 处，列前 3）
  - 1：OpenAI联手Etched AI模型数小时内为陌生芯片写出高效推理软件|编程|大模型|kimi|openai_网易订阅
  - 251：OpenAI联手Etched AI模型数小时内为陌生芯片写出高效推理软件
  - 256：…om/special/0077jt/tipoff.html?title=OpenAI%E8%81%94%E6%89%8BEtched%20AI%E6%A8%A1%E5%9E%8B%E6%95%B0%E5%B0%8F%E6%97%B6%E5%86%85%…
- `b-aihot.txt`（11 处，列前 3）
  - 1：OpenAI partners with Etched to optimize Kimi-K3 MLA kernel · AIHOT
  - 25：OpenAI partners with Etched to optimize Kimi-K3 MLA kernel
  - 31：OpenAI partners with Etched to optimize Kimi-K3 MLA kernel
- `b-cnbeta-2.txt`（6 处，列前 3）
  - 35：12月19日，OpenAI公布了与AI芯片公司Etched合作开展的一项研究。借助自家AI模型，OpenAI成功为两款国产大模型Kimi和DeepSeek优化底层推理程序，其中仅…
  - 37：OpenAI与AI芯片公司Etched合作开展模型推理优化研究（图源：OpenAI）
  - 39：值得注意的是，Etched的芯片架构及编程环境此前并未包含在OpenAI相关模型的训练数据中。
- `b-cnbeta.txt`（7 处，列前 3）
  - 1：OpenAI联手Etched AI模型数小时内为陌生芯片写出高效推理软件 - AI 人工智能 - cnBeta.COM
  - 25：OpenAI联手Etched AI模型数小时内为陌生芯片写出高效推理软件
  - 35：OpenAI 发布消息称，该公司与芯片企业 Etched 展开合作，验证了自家模型能够大幅加速新型硬件上的推理软件开发。在这次合作中，模型针对一种训练数据中从未出现过的芯片架构…
- `b-cnyes.txt`（4 处，列前 3）
  - 125：動察 Beating AI 快訊，OpenAI 宣布與專做 Transformer 推理晶片的初創公司 Etched 合作，用自家模型為陌生晶片自動編寫並優化底層算子。Etched 的架構和編程環境不在模型訓練數據裡，團隊提供技術文檔並…
  - 133：除了從零編寫，OpenAI 模型還在 Etched 已高度優化的代碼裡挖出額外性能。針對 2.8 萬億參數的 Kimi-K3，起點已是專業工程師和 AI Agent 聯手…
  - 135：在逐字生成階段，模型基於 Etched 已有優化版，把 DeepSeek-V3.1 671B 在 1、16 和 256 並發下的生成速度分別提高 27%、49…
- `b-etched-accelerating.txt`（7 处，列前 3）
  - 1：Accelerating Inference | Etched
  - 13：Photo of the latest Etched hardware
  - 21：…utes from our office to enable continuous deployment of our first-gen hardware and rapid prototyping of future generations. Produ…
- `b-etched-blog.txt`（4 处，列前 3）
  - 1：404 | Etched
  - 16：Etched is faster
  - 19：Etched is faster
- `b-etched-clusters.txt`（4 处，列前 3）
  - 1：Frontier Inference Clusters | Etched
  - 55：Etched is faster
  - 58：Etched is faster
- `b-etched-home.txt`（4 处，列前 3）
  - 1：Etched
  - 177：Etched is faster
  - 180：Etched is faster
- `b-etched-mediakit.txt`（4 处，列前 3）
  - 1：Branding & media kit | Etched
  - 45：Etched is faster
  - 48：Etched is faster
- `b-etched-progress.txt`（6 处，列前 3）
  - 1：Progress | Etched
  - 47：AI Chip Startup Etched Lures Jane Street, TSMC-Linked VC as Investors
  - 49：…/www.bloomberg.com/news/articles/2026-06-30/ai-chip-startup-etched-says-jane-street-tsmc-linked-vc-invested]
- `b-etched-zero-to-one.txt`（6 处，列前 3）
  - 1：From Zero to One | Etched
  - 19：“We tested the chip and are pleased with the early results. Etched’s unique approach to inference delivers the precision we wi…
  - 29：… world’s inference excites you, please join us [https://www.etched.com/join].
- `b-ie.txt`（8 处，列前 3）
  - 89：OpenAI models hit 97% of roofline on Etched chips in 28 hours, boosting inference speeds by up to 116%.
  - 112：OpenAI and Etched demonstrated automated kernel development for unfamiliar co…
  - 118：… 28 hours during a collaboration with semiconductor startup Etched.
- `b-ifeng.txt`（6 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%_凤凰网
  - 54：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 65：IT之家 12 月 19 日消息，OpenAI 昨日（12 月 18 日）发布博文，宣布联合芯片公司 Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-ithome.txt`（8 处，列前 3）
  - 1：OpenAI 携手 Etched 芯片，让 DeepSeek-V3.1 AI 解码速度最高提升 116% - IT之家
  - 68：OpenAI 携手 Etched 芯片，让 DeepSeek-V3.1 AI 解码速度最高提升 116%
  - 78：….ithome.com/] 12 月 19 日消息，OpenAI 昨日（12 月 18 日）发布博文，宣布联合芯片公司 Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-itsdw.txt`（3 处）
  - 16：IT时代网12月19日消息，OpenAI公布与AI芯片公司Etched合作开展的一项研究：借助自家AI模型，为Kimi和DeepSeek两款国产大模型优化底层推理程序，其中仅用28小时便将K…
  - 18：传统上为一款全新芯片开发和优化计算内核，需要工程师深入了解目标硬件架构，投入大量时间编写调试底层代码。此次实验中，Etched的芯片架构及编程环境此前并未包含在OpenAI相关模型的训练数据中，研究人员只向AI模型提供了Etched的编程模型及硬…
  - 22：…披露测试使用的自家模型名称。OpenAI表示，初步结果表明AI模型能够将已有的优化能力应用于训练数据之外的硬件架构，随着Etched第一代系统逐步迈向大规模量产，双方将继续合作挖掘硬件性能潜力。
- `b-openai-etched.txt`（9 处，列前 3）
  - 1：From better models to faster inference with Etched | OpenAI
  - 39：From better models to faster inference with Etched
  - 51：OpenAI and Etched collaborated to demonstrate how our models can dramatically…
- `b-sohu-1.txt`（6 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%_搜狐网
  - 3：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 11：IT之家 12 月 19 日消息，OpenAI 昨日（12 月 18 日）发布博文，宣布联合芯片公司 Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-sohu-2.txt`（6 处，列前 3）
  - 1：OpenAI与Etched合作优化多款大模型推理性能_搜狐网
  - 3：OpenAI与Etched合作优化多款大模型推理性能
  - 11：12 月 19 日消息，OpenAI 在 12 月 18 日发布博文称，其与芯片公司 Etched 展开合作，面向 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型优化推理表现，其中解码性能最高提…
- `b-tradingview.txt`（7 处，列前 3）
  - 1：Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hour…
  - 35：/Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hour…
  - 39：Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hour…
- `b-uniteai.txt`（13 处，列前 3）
  - 1：OpenAI Models Optimize Inference on Unfamiliar Etched Hardware – Unite.AI
  - 145：OpenAI Models Optimize Inference on Unfamiliar Etched Hardware
  - 350：OpenAI Models Optimize Inference on Unfamiliar Etched Hardware

### 「Kimi」（别名：DeepSeek、MLA、KDA）

- `b-163-1.txt`（20 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%|余弦|大模型|kimi|openai|deepseek_网易订阅
  - 251：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 256：….html?title=OpenAI%E6%90%BA%E6%89%8BEtched%EF%BC%8C%E8%AE%A9DeepSeek-V3.1%20AI%E8%A7%A3%E7%A0%81%E9%80%9F%E5%BA%A6%E6%9C%80%E9%A…
- `b-163-2.txt`（7 处，列前 3）
  - 1：OpenAI联手Etched AI模型数小时内为陌生芯片写出高效推理软件|编程|大模型|kimi|openai_网易订阅
  - 279：在从零开发方面，模型生成了数值准确的 Kimi-K3 Gated MLA 内核，并在28小时内将其性能优化到“屋顶线”（roofline）的97%。屋顶线是根据硬件的…
  - 281：…Etched 的架构和编程环境同样不在模型的训练数据之中。研究人员以一份已由资深内核工程师和 AI 智能体共同优化过的 Kimi-K3 实现为起点，让模型继续优化。结果，在30小时内，每颗芯片的预填充（prefill）吞吐量又提升了14.2%，输出…
- `b-aihot.txt`（11 处，列前 3）
  - 1：OpenAI partners with Etched to optimize Kimi-K3 MLA kernel · AIHOT
  - 25：OpenAI partners with Etched to optimize Kimi-K3 MLA kernel
  - 31：OpenAI partners with Etched to optimize Kimi-K3 MLA kernel
- `b-cnbeta-2.txt`（13 处，列前 3）
  - 1：OpenAI用AI为Kimi和DeepSeek提速 解码性能最高提升116% - AI 人工智能 - cnBeta.COM
  - 25：OpenAI用AI为Kimi和DeepSeek提速 解码性能最高提升116%
  - 35：…9日，OpenAI公布了与AI芯片公司Etched合作开展的一项研究。借助自家AI模型，OpenAI成功为两款国产大模型Kimi和DeepSeek优化底层推理程序，其中仅用28小时便将Kimi-K3的一项推理内核性能优化至理论上限的97%，Deep…
- `b-cnbeta.txt`（7 处，列前 3）
  - 39：在从零开发方面，模型生成了数值准确的 Kimi-K3 Gated MLA 内核，并在28小时内将其性能优化到“屋顶线”（roofline）的97%。屋顶线是根据硬件的…
  - 41：…Etched 的架构和编程环境同样不在模型的训练数据之中。研究人员以一份已由资深内核工程师和 AI 智能体共同优化过的 Kimi-K3 实现为起点，让模型继续优化。结果，在30小时内，每颗芯片的预填充（prefill）吞吐量又提升了14.2%，输出…
  - 43：预填充之后是解码阶段，即模型生成结果并返回给用户的环节。针对 DeepSeek-V3.1 671B，模型在不同并发度下都提升了解码性能：并发为1时提升27%，并发为16时提升49%，并发为256时提…
- `b-cnyes.txt`（5 处，列前 3）
  - 1：OpenAI模型撬動英偉達CUDA護城河？28小時在陌生晶片寫出近極限性能Kimi-K3算子 | 鉅亨網
  - 119：OpenAI模型撬動英偉達CUDA護城河？28小時在陌生晶片寫出近極限性能Kimi-K3算子
  - 125：…底層算子。Etched 的架構和編程環境不在模型訓練數據裡，團隊提供技術文檔並接入實測反饋，模型 28 小時內從零寫出 Kimi-K3 核心注意力算子，跑到硬體估算上限的 97%。
- `b-ie.txt`（8 处，列前 3）
  - 114：The models achieved 97% of roofline performance for a Kimi-K3 Gated MLA kernel in 28 hours.
  - 116：Prefill throughput for Kimi-K3-2.8T increased by 14.2% in approximately 30 hours.
  - 120：…d, the models created a numerically accurate kernel for the Kimi-K3 model and optimized its performance to 97 percent of the…
- `b-ifeng.txt`（10 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%_凤凰网
  - 54：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 65：…T之家 12 月 19 日消息，OpenAI 昨日（12 月 18 日）发布博文，宣布联合芯片公司 Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-ithome.txt`（16 处，列前 3）
  - 1：OpenAI 携手 Etched 芯片，让 DeepSeek-V3.1 AI 解码速度最高提升 116% - IT之家
  - 68：OpenAI 携手 Etched 芯片，让 DeepSeek-V3.1 AI 解码速度最高提升 116%
  - 78：…m/] 12 月 19 日消息，OpenAI 昨日（12 月 18 日）发布博文，宣布联合芯片公司 Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-itsdw.txt`（10 处，列前 3）
  - 1：OpenAI用AI优化Kimi和DeepSeek推理 解码性能最高提升116% - IT时代网
  - 7：OpenAI用AI优化Kimi和DeepSeek推理 解码性能最高提升116%
  - 16：IT时代网12月19日消息，OpenAI公布与AI芯片公司Etched合作开展的一项研究：借助自家AI模型，为Kimi和DeepSeek两款国产大模型优化底层推理程序，其中仅用28小时便将Kimi-K3的一项推理内核性能优化至理论上限的9…
- `b-openai-etched.txt`（10 处，列前 3）
  - 53：…and architecture, our models created a numerically accurate Kimi-K3 Gated MLA kernel and optimized it to 97% of roofline in …
  - 55：…rove inference performance of already optimized models like Kimi-K3-2.8T and DeepSeek-V3.1 on Etched hardware, across both p…
  - 63：…chitecture, our models created a numerically accurate Gated MLA kernel and optimized it to 97% of roofline in 28 hours. Roo…
- `b-sohu-1.txt`（10 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%_搜狐网
  - 3：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 11：…T之家 12 月 19 日消息，OpenAI 昨日（12 月 18 日）发布博文，宣布联合芯片公司 Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-sohu-2.txt`（5 处，列前 3）
  - 11：12 月 19 日消息，OpenAI 在 12 月 18 日发布博文称，其与芯片公司 Etched 展开合作，面向 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型优化推理表现，其中解码性能最高提升 116%。
  - 17：模型据此自动编写出数值精确的 Kimi-K3 门控 MLA 内核，与参考结果的余弦相似度超过 0.999。门控 MLA 是 Kimi-K3 中的一种注意力计算…
  - 29：…行时仍能提升性能，覆盖预填充和解码两个阶段。预填充对应模型处理输入内容的阶段，随着上下文和提示越来越长，其性能愈发关键。Kimi-K3 2.8T 的单芯片预填充吞吐量在 30 小时内提高 14.21%，优化版本与原版输出余弦相似度高于 0.999。
- `b-tradingview.txt`（6 处，列前 3）
  - 1：Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hours — TradingView News
  - 35：/Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hours [#]
  - 39：Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hours
- `b-uniteai.txt`（4 处，列前 3）
  - 378：…e. OpenAI reports that they produced a numerically accurate Kimi-K3 Gated MLA kernel with cosine similarity above 0.999. The…
  - 384：…els could improve an existing implementation. Starting from Kimi-K3-2.8T software already optimized by expert kernel enginee…
  - 390：…hich a model generates the output returned to the user. For DeepSeek-V3.1 671B, OpenAI reports output-speed improvements of 27% …

### 「roofline」（别名：97%、28、14.2、116%、21.25%、0.999、0.015、43）

- `b-163-1.txt`（31 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%|余弦|大模型|kimi|openai|deepseek_网易订阅
  - 251：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 253：…12-19 13:21:07 来源: IT之家 [https://www.163.com/dy/media/T1475143788671.html]
- `b-163-2.txt`（23 处，列前 3）
  - 253：…:19 来源: cnBeta.COM [https://www.163.com/dy/media/T1477039371434.html]
  - 256：…%E6%89%8BEtched%20AI%E6%A8%A1%E5%9E%8B%E6%95%B0%E5%B0%8F%E6%97%B6%E5%86%85%E4%B8%BA%E9%99%8C%E7%94%9F%E8%8A%AF%E7%89%87%E5%…
  - 279：在从零开发方面，模型生成了数值准确的 Kimi-K3 Gated MLA 内核，并在28小时内将其性能优化到“屋顶线”（roofline）的97%。屋顶线是根据硬件的算力和内存带宽上限，估算出的某项工作负载的性能天花板。该内核与参考结果的余弦相似度高于0.…
- `b-aihot.txt`（8 处，列前 3）
  - 41：…built a Kimi-K3 MLA kernel from scratch and optimized it to 97% of the estimated performance ceiling within 28 hours. OpenA…
  - 43：…neers and AI agents, the model raised prefill throughput by 14.2% within 30 hours; for DeepSeek-V3.1, decode speed improved …
  - 48：…nce kernels, boosting DeepSeek-V3.1 decoding speed by up to 116% [/en/items/ouxnfyokai58fc3mlhm6adstm]
- `b-cnbeta-2.txt`（12 处，列前 3）
  - 1：OpenAI用AI为Kimi和DeepSeek提速 解码性能最高提升116% - AI 人工智能 - cnBeta.COM
  - 21：…/411.htm]网络应用 / Web Apps [https://www.cnbeta.com.tw/topics/128.htm]Google Chrome [https://www.cnbeta.com.tw/topics/443.htm…
  - 25：OpenAI用AI为Kimi和DeepSeek提速 解码性能最高提升116%
- `b-cnbeta.txt`（7 处，列前 3）
  - 21：…/411.htm]网络应用 / Web Apps [https://www.cnbeta.com.tw/topics/128.htm]Google Chrome [https://www.cnbeta.com.tw/topics/443.htm…
  - 27：2026年12月19日 16:43
  - 39：在从零开发方面，模型生成了数值准确的 Kimi-K3 Gated MLA 内核，并在28小时内将其性能优化到“屋顶线”（roofline）的97%。屋顶线是根据硬件的算力和内存带宽上限，估算出的某项工作负载的性能天花板。该内核与参考结果的余弦相似度高于0.…
- `b-cnyes.txt`（5 处，列前 3）
  - 1：OpenAI模型撬動英偉達CUDA護城河？28小時在陌生晶片寫出近極限性能Kimi-K3算子 | 鉅亨網
  - 119：OpenAI模型撬動英偉達CUDA護城河？28小時在陌生晶片寫出近極限性能Kimi-K3算子
  - 125：…數據裡，團隊提供技術文檔並接入實測反饋，模型 28 小時內從零寫出 Kimi-K3 核心注意力算子，跑到硬體估算上限的 97%。
- `b-etched-mediakit.txt`（4 处，列前 3）
  - 17：…es/rwbees58/production/486b74f50a5ed31e8cb0a2e9913691863dfdd432.zip?dl=]
  - 29：[https://cdn.sanity.io/files/rwbees58/production/086b18598430624f1d097d500116fde969057065.svg?dl=]
  - 31：…https://cdn.sanity.io/files/rwbees58/production/ff94110ca75a2816c2bb4f19312e7ad51a96718e.svg?dl=]
- `b-ie.txt`（9 处，列前 3）
  - 1：OpenAI models get unfamiliar chips to 97% of peak speed in 28 hours
  - 87：OpenAI models write software for unfamiliar chips, hit 97% of peak speed in 28 hours
  - 89：OpenAI models hit 97% of roofline on Etched chips in 28 hours, boosting inference speeds by u…
- `b-ifeng.txt`（10 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%_凤凰网
  - 54：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 65：…Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-ithome.txt`（16 处，列前 3）
  - 1：OpenAI 携手 Etched 芯片，让 DeepSeek-V3.1 AI 解码速度最高提升 116% - IT之家
  - 68：OpenAI 携手 Etched 芯片，让 DeepSeek-V3.1 AI 解码速度最高提升 116%
  - 78：…Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-itsdw.txt`（6 处，列前 3）
  - 1：OpenAI用AI优化Kimi和DeepSeek推理 解码性能最高提升116% - IT时代网
  - 7：OpenAI用AI优化Kimi和DeepSeek推理 解码性能最高提升116%
  - 16：…i和DeepSeek两款国产大模型优化底层推理程序，其中仅用28小时便将Kimi-K3的一项推理内核性能优化至理论上限的97%，DeepSeek-V3.1的解码性能最高提升116%。
- `b-openai-etched.txt`（12 处，列前 3）
  - 43：Reaching near-roofline performance from scratch
  - 45：Reaching near-roofline performance from scratch [#reaching-near-roofline-performan…
  - 53：…ccurate Kimi-K3 Gated MLA kernel and optimized it to 97% of roofline in 28 hours.
- `b-sohu-1.txt`（10 处，列前 3）
  - 1：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%_搜狐网
  - 3：OpenAI携手Etched，让DeepSeek-V3.1 AI解码速度最高提升116%
  - 11：…Etched，优化 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型的推理表现，解码性能最高提升 116%。
- `b-sohu-2.txt`（6 处，列前 3）
  - 11：…开合作，面向 Kimi-K3 2.8T、DeepSeek-V3.1 671B 等模型优化推理表现，其中解码性能最高提升 116%。
  - 17：模型据此自动编写出数值精确的 Kimi-K3 门控 MLA 内核，与参考结果的余弦相似度超过 0.999。门控 MLA 是 Kimi-K3 中的一种注意力计算方式，带有门控机制。由于注意力计算是大模型推理中最耗时的环节之一，…
  - 19：随后，模型借助实测反馈持续判断哪些改动有效，并在 28 小时内将性能优化到屋顶线的 97%。屋顶线代表硬件算力与内存带宽限制下的性能上限。与过去团队数周乃至数月的工作相比，现在数小时到数天即可接近该上限。Ope…
- `b-tradingview.txt`（6 处，列前 3）
  - 1：Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hours — TradingView News
  - 35：/Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hours [#]
  - 39：Etched and OpenAI Collaborate to Write Kimi-K3 Operator in 28 Hours
- `b-uniteai.txt`（6 处，列前 3）
  - 368：…dels improved an expert-optimized prefill implementation by 14.2% in throughput per chip.
  - 372：… environment were absent from their training data, reaching 97% of the workload’s estimated performance ceiling on that har…
  - 378：…K3 Gated MLA kernel with cosine similarity above 0.999. The roofline measure behind the headline performance figure estimates th…
