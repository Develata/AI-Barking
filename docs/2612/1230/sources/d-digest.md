# d 组取证索引（barking digest，2026-12-29T22:04:34+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| gh-readme | ok | `d-gh-readme.txt`（5 KB） | https://raw.githubusercontent.com/Trinkle23897/beating-neural-nets/main/README.md |
| gh-api-tree | ok | — | https://api.github.com/repos/Trinkle23897/beating-neural-nets/git/trees/main?recursive=1 |
| skhynix-hbm4e-en | ok | `d-skhynix-hbm4e-en.txt`（14 KB） | https://news.skhynix.com/en/mass-production-hbm4e/ |
| gh-api-repo | ok | — | https://api.github.com/repos/Trinkle23897/beating-neural-nets |
| gh-repo | ok | `d-gh-repo.txt`（16 KB） | https://github.com/Trinkle23897/beating-neural-nets |
| gh-api-commits | ok | — | https://api.github.com/repos/Trinkle23897/beating-neural-nets/commits?per_page=30 |
| blog-beating | ok | `d-blog-beating.txt`（124 KB） | https://trinkle23897.github.io/beating-neural-nets/ |
| numerama-ios-preview | ok | `d-numerama-ios-preview.txt`（34 KB） | https://www.numerama.com/tech/2409231-chatgpt-peut-desormais-fabriquer-des-apps-iphone-sans-installer-xcode-sur-un-ordinateur.html |
| openai-help-codex-cloud | ok | `d-openai-help-codex-cloud.txt`（32 KB） | https://help.openai.com/en/articles/11369540-using-codex-cloud |
| gptclub-ios-preview | ok | `d-gptclub-ios-preview.txt`（16 KB） | https://www.gptclub.ai/codex-cloud-iphone-preview-no-xcode/ |
| openai-docs-cloud | ok | `d-openai-docs-cloud.txt`（43 KB） | https://developers.openai.com/codex/cloud |
| sina-sharma-affidavit | ok | `d-sina-sharma-affidavit.txt`（9 KB） | https://finance.sina.cn/hkstock/gsxw/2026-12-29/detail-inkftyrq9870586.d.html |
| reuters-affidavits | blocked：HTTP/1.1 401 Unauthorized | — | https://www.reuters.com/legal/litigation/former-openai-anthropic-researchers-detail-effort-lower-safety-standards-court-2026-12-28/ |
| riag-ai-wb | ok | `d-riag-ai-wb.txt`（6 KB） | https://web.archive.org/web/20261220004851id_/https://riag.ri.gov/ai |
| qq-affidavit | ok | `d-qq-affidavit.txt`（9 KB） | https://news.qq.com/rain/a/20261229A03YRU00 |
| eastmoney-affidavit | ok | `d-eastmoney-affidavit.txt`（13 KB） | https://finance.eastmoney.com/a/202612293966361381.html |
| zhitong-affidavit | ok | `d-zhitong-affidavit.txt`（12 KB） | https://www.zhitongcaijing.com/content/detail/1543728.html |
| riag-complaint-wb | ok：响应为 PDF，按 180 秒限时重新请求 | `d-riag-complaint-wb.txt`（279 KB） | https://web.archive.org/web/20261216132813id_/https://riag.ri.gov/media/9586/download |
| riag-motion-wb | ok：首次失败（HTTP/1.1 503 Service Unavailable），已重试；响应为 PDF，按 180 秒限时重新请求 | `d-riag-motion-wb.txt`（199 KB） | https://web.archive.org/web/20261217182431id_/https://riag.ri.gov/media/9591/download |
| fx-openai-ios | ok | — | https://api.fxtwitter.com/OpenAIDevs/status/2137619257206976604 |
| fx-openai-ios-plans | ok | — | https://api.fxtwitter.com/OpenAIDevs/status/2137619269257191865 |
| openai-native-ios-md | ok | — | https://learn.chatgpt.com/use-cases/native-ios-apps.md |
| fx-gdb-ios | ok | — | https://api.fxtwitter.com/gdb/status/2137635018843603293 |
| openai-native-ios | ok | `d-openai-native-ios.txt`（48 KB） | https://learn.chatgpt.com/use-cases/native-ios-apps |
| openai-changelog | ok | `d-openai-changelog.txt`（983 KB） | https://learn.chatgpt.com/docs/changelog |
| skhynix-hbm4e-cn | ok | `d-skhynix-hbm4e-cn.txt`（12 KB） | https://news.skhynix.com/cn/mass-production-hbm4e/ |
| nineto5mac-ios-preview | ok | `d-nineto5mac-ios-preview.txt`（11 KB） | https://9to5mac.com/2026/12/28/codex-cloud-iphone-ipad-app-previews/ |
| skhynix-hbm4e-kr | ok | `d-skhynix-hbm4e-kr.txt`（14 KB） | https://news.skhynix.co.kr/mass-production-hbm4e/ |
| riag-press-wb | failed：首次失败（HTTP/1.1 503 Service Unavailable），已重试；HTTP/1.1 503 Service Unavailable | — | https://web.archive.org/web/20261220101837id_/https://riag.ri.gov/press-releases/attorney-general-neronha-bipartisan-coalition-sue-ai-companies-seeking-independent |
| openai-help-codex-cloud2 | ok | `d-openai-help-codex-cloud2.txt`（7 KB） | https://help.openai.com/en/articles/20001545-using-codex-cloud |
| gh-model63-py | ok | `d-gh-model63-py.txt`（9 KB） | https://raw.githubusercontent.com/Trinkle23897/beating-neural-nets/main/imagenet/6.3/model/model.py |
| masslawyers-reuters-affidavits | blocked：HTTP/1.1 403 Forbidden | — | https://masslawyersweekly.com/2026/12/28/former-openai-anthropic-researchers-detail-effort-to-lower-safety-standards-court-documents-show/ |
| molawyers-reuters-affidavits | blocked：HTTP/1.1 403 Forbidden | — | https://molawyersmedia.com/2026/12/28/ex-openai-anthropic-researchers-declarations-filed-in-state-ags-ai-suit/ |
| cna-reuters-affidavits | ok | `d-cna-reuters-affidavits.txt`（31 KB） | https://www.channelnewsasia.com/business/former-openai-anthropic-researchers-detail-effort-lower-safety-standards-court-documents-show-6740106 |
| 21jingji-suit-defendants | ok | `d-21jingji-suit-defendants.txt`（11 KB） | https://www.21jingji.com/article/20261217/herald/1fdbb07aea63197ce2c754d3846909a9.html |
| skhynix-hbm4e-product | failed：首次失败（HTTP/1.1 500 Internal Server Error），已重试；HTTP/1.1 500 Internal Server Error | — | https://product.skhynix.com/products/dram/hbm/hbm4e.go |
| riag-press-wb2 | ok：首次失败（HTTP/1.1 503 Service Unavailable），已重试 | `d-riag-press-wb2.txt`（11 KB） | https://web.archive.org/web/20261216132604id_/https://riag.ri.gov/press-releases/attorney-general-neronha-bipartisan-coalition-sue-ai-companies-seeking-independent |

热度：`docs/2612/1230/sources/d-heat.json`

## 命中

### 「翁家翌」（别名：Jiayi Weng、Beating Neural Nets with Code、beating-neural-nets）

- `d-blog-beating.txt`（37 处，列前 3）
  - 1：Beating Neural Nets with Code
  - 11：Beating Neural Nets with Code
  - 510：… ridge regression, 1.62 MB [https://github.com/Trinkle23897/beating-neural-nets/tree/main/cifar100/no-imports#results-without-reference-pho…
- `d-gh-readme.txt`（12 处，列前 3）
  - 1：# Beating Neural Nets with Code
  - 3：[English](https://trinkle23897.github.io/beating-neural-nets/#en) · [中文](https://trinkle23897.github.io/beating-neural-n…
  - 5：… are the programs, trained policies and measurements behind Jiayi Weng’s follow-up to [Learning Beyond Gradients](https://trinkle2…
- `d-gh-repo.txt`（95 处，列前 3）
  - 1：GitHub - Trinkle23897/beating-neural-nets: Heuristic Learning Blog Post · GitHub
  - 9：…[/login?return_to=https%3A%2F%2Fgithub.com%2FTrinkle23897%2Fbeating-neural-nets]
  - 149：…[/login?return_to=https%3A%2F%2Fgithub.com%2FTrinkle23897%2Fbeating-neural-nets]

### 「237」（别名：66.0、1,281,167、62.18）

- `d-21jingji-suit-defendants.txt`（1 处）
  - 241：中国互联网举报中心 [https://www.12377.cn/] 违法和不良信息举报电话：020-87399755 law21@21jingji.com
- `d-blog-beating.txt`（14 处，列前 3）
  - 82：It got 66.0% top-1 accuracy on ImageNet, ahead of AlexNet at 56.5% and …
  - 269：…the winner of round two on the full training set. It scored 66.0% top-1 on the official validation set. I didn’t spend much …
  - 273：The inference code 6.3 wrote comes to 237 lines of Python. How does it recognize a Persian cat?
- `d-eastmoney-affidavit.txt`（1 处）
  - 314：[http://www.12377.cn]
- `d-openai-changelog.txt`（22 处，列前 3）
  - 2394：#68237 [https://github.com/openai/codex/pull/68237] Use contains t…
  - 3437：#65237 [https://github.com/openai/codex/pull/65237] Resolve approv…
  - 3906：#63237 [https://github.com/openai/codex/pull/63237] Preserve menti…
- `d-riag-complaint-wb.txt`（3 处）
  - 4239：…d magnified by, new and increasingly powerful AI-created AI.237
  - 4270：237
  - 5886：237. Each Defendant is liable for public nuisance because it…
- `d-riag-motion-wb.txt`（2 处）
  - 2842：…es are themselves engaging in potentially unsafe practices.”237 A senior Anthropic leader
  - 2875：237
- `d-zhitong-affidavit.txt`（1 处）
  - 206：信息安全举报 [https://www.12377.cn/]

### 「HBM4E」（别名：SK hynix、SK海力士、16Gbps、32GB、qualification、验证）

- `d-21jingji-suit-defendants.txt`（1 处）
  - 46：…针对OpenAI、Anthropic、谷歌、SpaceX和Meta申请紧急初步禁令，在新的高风险AI模型的安全性得到独立验证前，暂停相关模型的训练与发布。
- `d-blog-beating.txt`（10 处，列前 3）
  - 1254：最后用完整训练集把第二轮胜出的那版重新训了一遍，在官方验证集上跑出了开头的 66.0%。我没有仔细调各种东西，相信 HL 的实力应该远不止于此。
  - 1461：这个宇宙里的人可以投入任意多的智能，直接在程序构成的离散空间里搜索、验证、修改、组合各种解决问题的方法。
  - 1557：存训练图片那版，跑验证集用 71,921,900 字节，跑测试集用 79,925,292 字节。
- `d-gptclub-ios-preview.txt`（6 处，列前 3）
  - 43：…atGPT Plus、Pro、Business 三档可用，不用装 Xcode，也不必连自己的 Mac；但它只是原型与交互验证工具：预览跑在浏览器里、不进真机，不支持 Android 与 Apple Watch，想真正构建、签名、安装原生应用，依…
  - 71：…仍要 Mac 与 Xcode。这些是社区对一手文档的解读与补充，个别能力是否随版本放开要看后续更新，但在当下，它确实只能验证交互与界面想法，不能替代真机测试和发布流程。
  - 81：…enAI，12-28）OpenAI 托管的云环境；浏览器内交互预览，改 SwiftUI 代码即时试玩原型、界面与交互方案验证，外出时快速迭代预览不进真机；构建、签名、安装仍需 Mac 与 Xcode；不支持 Android / Apple Wa…
- `d-skhynix-hbm4e-cn.txt`（38 处，列前 3）
  - 1：SK海力士完成“HBM4E”开发，启动量产 – SK海力士全球新闻中心
  - 3：SK海力士全球新闻中心 | SK海力士完成“HBM4E”开发，启动量产
  - 47：SK海力士完成“HBM4E”开发，启动量产
- `d-skhynix-hbm4e-en.txt`（30 处，列前 3）
  - 1：… hynix Completes Development and Begins Mass Production of ‘HBM4E’ – SK hynix Newsroom
  - 3：… hynix Completes Development and Begins Mass Production of ‘HBM4E’
  - 55：… hynix Completes Development and Begins Mass Production of ‘HBM4E’
- `d-skhynix-hbm4e-kr.txt`（19 处，列前 3）
  - 1：SK하이닉스, ‘HBM4E’ 개발 완료하고 양산 개시 – SK hynix Newsroom
  - 3：SK hynix Newsroom | SK하이닉스, ‘HBM4E’ 개발 완료하고 양산 개시
  - 65：SK하이닉스, ‘HBM4E’ 개발 완료하고 양산 개시

### 「Codex Cloud」（别名：iPhone、iPad、SwiftUI、Xcode、private link）

- `d-gptclub-ios-preview.txt`（30 处，列前 3）
  - 1：Codex Cloud 上线 iPhone 预览：不用 Xcode 先在手机试玩 ｜ ChatGPT Pro 俱乐部
  - 35：Codex Cloud 上线 iPhone 预览：不用 Xcode 先在手机试玩
  - 39：2026 年 12 月 28 日 18:38 UTC，OpenAI Developers 的官方 X 账号宣布：Codex Cloud 现在可以直接在桌面或手机上构建并预览 iPhone 应用——用户描述想要的 iOS 应用，Codex 在聊天窗口旁边给…
- `d-nineto5mac-ios-preview.txt`（32 处，列前 3）
  - 1：Codex Cloud lets you preview iPhone apps without a Mac
  - 78：iPhone
  - 80：iPhone [https://9to5mac.com/guides/iphone/]
- `d-numerama-ios-preview.txt`（29 处，列前 3）
  - 1：ChatGPT peut désormais fabriquer des apps iPhone sans installer Xcode sur un ordinateur - Numerama
  - 498：ChatGPT peut désormais fabriquer des apps iPhone sans installer Xcode sur un ordinateur
  - 538：Codex Cloud permet aux abonnés ChatGPT Plus, Pro et Business de créer e…
- `d-openai-changelog.txt`（30 处，列前 3）
  - 660：Private Link [/api/docs/guides/private-link]
  - 974：Codex Cloud [/codex/cloud]
  - 1162：Codex Cloud
- `d-openai-docs-cloud.txt`（9 处，列前 3）
  - 1：Codex Cloud | ChatGPT Learn
  - 660：Private Link [/api/docs/guides/private-link]
  - 974：Codex Cloud [/codex/cloud]
- `d-openai-help-codex-cloud.txt`（6 处，列前 3）
  - 38：…ex is included across ChatGPT plans, including Free and Go. Codex Cloud is available to eligible Plus, all Pro tiers, Business, Ent…
  - 108：Use Codex Cloud
  - 110：Codex Cloud runs coding tasks on OpenAI-managed computers using reusabl…
- `d-openai-help-codex-cloud2.txt`（16 处，列前 3）
  - 1：Using Codex Cloud | OpenAI Help Center
  - 14：Using Codex Cloud
  - 16：Using Codex Cloud
- `d-openai-native-ios.txt`（53 处，列前 3）
  - 658：Private Link [/api/docs/guides/private-link]
  - 972：Codex Cloud [/codex/cloud]
  - 1160：Codex Cloud

### 「1:26-cv-00944」（别名：Rhode Island、Kentucky、New Mexico、New Hampshire）

- `d-cna-reuters-affidavits.txt`（2 处）
  - 2013：…engaging in “ultrahazardous” activity, the lawsuit filed by Rhode Island, Kentucky, New Hampshire and New Mexico seeks an injunction…
  - 2065：…led in support of the larger effort by attorneys general of Rhode Island, Kentucky, New Hampshire and New Mexico to obtain an injunc…
- `d-riag-ai-wb.txt`（10 处，列前 3）
  - 1：Artificial Intelligence | Rhode Island Attorney General's Office
  - 6：Official State of Rhode Island website
  - 41：State of Rhode Island
- `d-riag-complaint-wb.txt`（140 处，列前 3）
  - 1：Case 1:26-cv-00944 Document 1 Filed 12/16/26 Page 1 of 111 PageID #: …
  - 7：FOR THE DISTRICT OF RHODE ISLAND
  - 11：STATE OF RHODE ISLAND;
- `d-riag-motion-wb.txt`（100 处，列前 3）
  - 1：Case 1:26-cv-00944 Document 2 Filed 12/16/26 Page 1 of 77 PageID #:…
  - 7：FOR THE DISTRICT OF RHODE ISLAND
  - 10：STATE OF RHODE ISLAND;
- `d-riag-press-wb2.txt`（12 处，列前 3）
  - 1：…dependent safety oversight and halt to unsafe development | Rhode Island Attorney General's Office
  - 6：Official State of Rhode Island website
  - 41：State of Rhode Island

### 「seven AI researchers」（别名：bobby pins、agent-swarms-are-safe、Mia Glaese、Balesni、Baliesnyi、Mrinank Sharma、Jasmine Wang、October 1、10 per cent、10%、public nuisance、ultrahazardous、COPPA、preliminary injunction、Alibaba、DeepSeek、Moonshot、Z.ai）

- `d-21jingji-suit-defendants.txt`（6 处，列前 3）
  - 1：美国四州联合起诉中美AI巨头，DeepSeek、阿里、月之暗面、智谱被列为被告 - 21经济网
  - 38：美国四州联合起诉中美AI巨头，DeepSeek、阿里、月之暗面、智谱被列为被告
  - 44：…21jingji.com/search/meta/]（META.US）、SpaceX（SPCX.US），以及中国AI企业DeepSeek、阿里巴巴 [https://www.21jingji.com/search/albb/]（BABA.US）、月之暗面和…
- `d-blog-beating.txt`（4 处，列前 3）
  - 255：…ppendix-unitree]. It even generalized a bit. I made the pen 10% thicker and the same code still worked 85% of the time. I f…
  - 257：…inning. Red characters show which joint angles change for a 10% thicker pen. [figures/pen-spin.mp4?v=11]
  - 1240：…笔，再转上一分钟，成功率 89.2% [#zh-appendix-unitree]。甚至还具有一定的泛化能力，当笔粗了 10% 之后成功率还有 85%。拿之前的转笔轨迹，只花了 1.3 秒就算出了新的握法 [unitree/365b-thick.…
- `d-cna-reuters-affidavits.txt`（12 处，列前 3）
  - 2013：…nd other AI companies. Alleging the companies are violating public nuisance laws and engaging in “ultrahazardous” activity, the lawsuit…
  - 2015：Together, the statements from seven AI researchers, who work at or have left one of the big AI companies this …
  - 2057：… the production of advanced weapons was “held together with bobby pins and duct tape,” one former Anthropic employee said in a dec…
- `d-eastmoney-affidavit.txt`（1 处）
  - 128：…OpenAI 暂停了相关开发，但部分员工对此感到沮丧，并建立内部频道讨论如何绕过故障审查。米基塔巴莱斯尼（Mikita Balesni）表示，公司内部调查仅覆盖约10% 的活动记录。OpenAI 否认相关指控。
- `d-openai-changelog.txt`（4 处，列前 3）
  - 9879：Effective October 14, 2026, at noon PDT (19:00 UTC), GPT-5.5 retires from
  - 9965：Includes updates through October 13, 2026.
  - 13916：GPT-5.5 retires from ChatGPT, ChatGPT Work, and Codex on October 14
- `d-qq-affidavit.txt`（10 处，列前 3）
  - 45：但据OpenAI前研究员Jasmine Wang提交的宣誓证词，公司内部部分员工对研发暂停感到不满。
  - 47：Wang称，一批员工在公司内部创建了一个名为“agent-swarms-are-safe”（智能体集群是安全的）的讨论频道，讨论如何绕过对事故原因的漫长审查。
  - 57：另一名前OpenAI研究员Mikita Balesni则对公司内部调查的覆盖范围提出质疑。他此前负责监控AI系统，确保其行为与OpenAI设定的目标保持一致。
- `d-riag-ai-wb.txt`（1 处）
  - 217：December 16, 2026: Motion for Preliminary Injunction Filed [/media/9591/download]
- `d-riag-complaint-wb.txt`（145 处，列前 3）
  - 30：HANGZHOU DEEPSEEK ARTIFICIAL
  - 32：RESEARCH CO., LTD.; ALIBABA GROUP
  - 33：HOLDING LIMITED; ALIBABA CLOUD
- `d-riag-motion-wb.txt`（82 处，列前 3）
  - 22：ANTHROPIC PBC; GOOGLE LLC; PRELIMINARY INJUNCTION
  - 27：HANGZHOU DEEPSEEK ARTIFICIAL
  - 29：RESEARCH CO., LTD.; ALIBABA GROUP
- `d-riag-press-wb2.txt`（3 处）
  - 217：…le, OpenAI, Meta, and SpaceX, as well as Chinese companies, Alibaba, DeepSeek, Moonshot AI, and Z.ai.
  - 237：…andate meaningful investments in safety, including at least 10% of computing power for safety research;
  - 245：…s have engaged in abnormally dangerous activities, caused a public nuisance, acted negligently, and violated the federal Children’s Onl…
- `d-sina-sharma-affidavit.txt`（5 处，列前 3）
  - 51：据前 OpenAI 研究员Jasmine Wang提交的宣誓声明，公司部分同事对这次暂停感到不满。
  - 53：Wang称，OpenAI 内部一个团队创建了一个名为“agent-swarms-are-safe”(智能体集群是安全的)的内部讨论频道，员工在里面讨论如何绕过对事故成因的漫长审查。所谓智能体集群，指多个自主 AI 智…
  - 59：曾负责监控 AI 系统、确保其符合 OpenAI 目标的米基塔·巴莱斯尼(Mikita Balesni)说，OpenAI 在 Hugging Face 网络攻击事件后的内部调查，只聚焦于与该事件相关的 AI 智能体活动记录…
- `d-zhitong-affidavit.txt`（6 处，列前 3）
  - 109：据前 OpenAI 研究员Jasmine Wang提交的宣誓声明，公司部分同事对这次暂停感到不满。
  - 112：内部一个团队创建了一个名为“agent-swarms-are-safe”(智能体集群是安全的)的内部讨论频道，员工在里面讨论如何绕过对事故成因的漫长审查。所谓智能体集群，指多个自主
  - 119：曾负责监控 AI 系统、确保其符合 OpenAI 目标的米基塔·巴莱斯尼(Mikita Balesni)说，OpenAI 在 Hugging Face
