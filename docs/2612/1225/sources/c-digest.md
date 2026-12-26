# c 组取证索引（barking digest，2026-12-27T02:54:39+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| tc260-notice | ok | `c-tc260-notice.txt`（4 KB） | https://www.tc260.org.cn/tc260/tzgg/202612/04ae3d2f4f764f3db3b5380b6ddd810f.shtml |
| aliyun-happyshrimp | ok | `c-aliyun-happyshrimp.txt`（7 KB） | https://help.aliyun.com/zh/model-studio/happyshrimp-2-0 |
| aliyun-new-models | ok | `c-aliyun-new-models.txt`（486 KB） | https://help.aliyun.com/en/model-studio/newly-released-models |
| fmprc-1225 | ok | `c-fmprc-1225.txt`（13 KB） | https://www.fmprc.gov.cn/mfa_eng/xw/fyrbt/202612/t20261225_12086533.html |
| startlux-license | ok | `c-startlux-license.txt`（8 KB） | https://raw.githubusercontent.com/StartLuxLabs/StartLux-Prism/main/LICENSE.md |
| ling33-hf | ok | `c-ling33-hf.txt`（12 KB） | https://huggingface.co/inclusionAI/Ling-3.3-flash |
| dspine-hf | ok | `c-dspine-hf.txt`（8 KB） | https://huggingface.co/tencent/Qwen4-35B-A3B-DSpine2-b8 |
| multiverse-arxiv | ok | `c-multiverse-arxiv.txt`（10 KB） | https://arxiv.org/abs/2611.37957 |
| govinfo-s6088 | ok | `c-govinfo-s6088.txt`（7 KB） | https://www.govinfo.gov/app/details/BILLS-119s6088enr |
| nii-llmjp-live | ok | `c-nii-llmjp-live.txt`（21 KB） | https://www.nii.ac.jp/news/upload/nii_newsrelease_20261225-2.pdf |
| zhidx-ling33 | ok | `c-zhidx-ling33.txt`（41 KB） | https://www.163.com/dy/article/LF3MO0BS051180F7.html |
| hf-api-dspine | ok | — | https://huggingface.co/api/models/tencent/Qwen4-35B-A3B-DSpine2-b8 |
| hf-api-ling33 | ok | — | https://huggingface.co/api/models/inclusionAI/Ling-3.3-flash |
| aa-changelog | ok | `c-aa-changelog.txt`（13 KB） | https://artificialanalysis.ai/changelog |
| sglang-cookbook | ok | `c-sglang-cookbook.txt`（432 KB） | https://docs.sglang.io/cookbook/autoregressive/InclusionAI/Ling-3.3-flash |
| aa-ling33 | ok | `c-aa-ling33.txt`（17 KB） | https://artificialanalysis.ai/models/ling-3-3-flash |
| xjb-ling33 | ok | `c-xjb-ling33.txt`（13 KB） | https://finance.eastmoney.com/a/202612263964925123.html |
| ithome-ling33 | ok | `c-ithome-ling33.txt`（4 KB） | https://i.ifeng.com/c/8zAhC0zotZf |
| ling-studio | ok | `c-ling-studio.txt`（2 KB） | https://ling.studio/ |
| aihot-ling33 | ok | `c-aihot-ling33.txt`（5 KB） | https://aihot.virxact.com/items/xb8s60xins2my1se0athzpy13 |
| mitnc-license | ok | `c-mitnc-license.txt`（8 KB） | https://raw.githubusercontent.com/the-shop/mitnc/main/LICENSE |
| multiverse-project | ok | `c-multiverse-project.txt`（1 KB） | https://multiverse-benchmark.com |
| ling33-readme | ok | `c-ling33-readme.txt`（11 KB） | https://huggingface.co/inclusionAI/Ling-3.3-flash/raw/main/README.md |
| llmjp-live-hf | ok | `c-llmjp-live-hf.txt`（13 KB） | https://huggingface.co/llm-jp/llm-jp-live-v1 |
| startlux-repo | ok | `c-startlux-repo.txt`（28 KB） | https://github.com/StartLuxLabs/StartLux-Prism |
| ithome-musk | ok | `c-ithome-musk.txt`（6 KB） | https://www.ithome.com/1/047/767.htm |
| aihot-musk | ok | `c-aihot-musk.txt`（4 KB） | https://aihot.news/items/mievj7sqbvom6vdgs8zd7j4s2 |
| aa-music | ok | `c-aa-music.txt`（4 KB） | https://artificialanalysis.ai/music |
| multiverse-html | ok | `c-multiverse-html.txt`（310 KB） | https://arxiv.org/html/2611.37957v1 |
| mitnc-license-10 | ok | `c-mitnc-license-10.txt`（6 KB） | https://raw.githubusercontent.com/the-shop/mitnc/8dea197056e8/versions/MITNC-1.0/LICENSE |
| mitnc-readme | ok | `c-mitnc-readme.txt`（10 KB） | https://raw.githubusercontent.com/the-shop/mitnc/main/README.md |
| jrj-startlux | ok | `c-jrj-startlux.txt`（8 KB） | https://finance.jrj.com.cn/2026/12/26161259667866.shtml |
| sina-anthropic | ok | `c-sina-anthropic.txt`（7 KB） | https://k.sina.cn/article_1055710674_3eecddd200101qzt4.html |
| sina-migu | ok | `c-sina-migu.txt`（24 KB） | https://finance.sina.com.cn/wm/2026-12-26/doc-inkfnrfz6300356.shtml |
| eastmoney-anthropic | ok | `c-eastmoney-anthropic.txt`（13 KB） | https://finance.eastmoney.com/a/202612263965140185.html |
| d1ev-musk | ok | `c-d1ev-musk.txt`（5 KB） | https://www.d1ev.com/newsflash/320348 |
| migu-163 | ok | `c-migu-163.txt`（8 KB） | https://m.163.com/dy/article/LF3TD1AQ051492T3.html |
| antling-tweet | blocked：正文过短（1 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://twitter.com/AntLingAGI/status/2136548667024883920 |
| gh-startlux-repo | ok | — | https://api.github.com/repos/StartLuxLabs/StartLux-Prism |
| gh-startlux-commits | ok | — | https://api.github.com/repos/StartLuxLabs/StartLux-Prism/commits?per_page=100 |
| gh-mitnc-tree | ok | — | https://api.github.com/repos/the-shop/mitnc/git/trees/8dea197056e8?recursive=1 |
| gh-mitnc-commits | ok | — | https://api.github.com/repos/the-shop/mitnc/commits?per_page=100 |
| gh-mitnc-repo | ok | — | https://api.github.com/repos/the-shop/mitnc |
| cls-grok36t | ok | `c-cls-grok36t.txt`（2 KB） | https://finance.sina.cn/2026-12-26/detail-inkfmcer6132541.d.html |
| toutiao-grok36t | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://m.toutiao.com/article/7723507926387802624/ |
| chaincatcher-grok36t | ok | `c-chaincatcher-grok36t.txt`（4 KB） | https://www.chaincatcher.com/article/2315511 |
| aa-music-vocals | ok | `c-aa-music-vocals.txt`（4 KB） | https://artificialanalysis.ai/music/leaderboard/vocals |

热度：`docs/2612/1225/sources/c-heat.json`

## 命中

### 「Ling-3.3-flash」（别名：Ling 3.3 Flash）

- `c-aa-changelog.txt`（1 处）
  - 39：Ling 3.3 Flash
- `c-aa-ling33.txt`（44 处，列前 3）
  - 1：Ling 3.3 Flash - Intelligence, Performance & Price Analysis | Artificial A…
  - 32：Ling 3.3 Flash: Intelligence, Performance & Price Analysis
  - 77：Ling 3.3 Flash is amongst the leading models in intelligence compared to o…
- `c-aihot-ling33.txt`（10 处，列前 3）
  - 1：蚂蚁百灵开源 Ling-3.3-flash 多模态模型，幻觉率降 40% · AIHOT
  - 25：蚂蚁百灵开源 Ling-3.3-flash 多模态模型，幻觉率降 40%
  - 43：蚂蚁百灵开源 Ling-3.3-flash 多模态模型，幻觉率降 40%
- `c-ithome-ling33.txt`（4 处，列前 3）
  - 1：蚂蚁开源Ling-3.3-flash：幻觉率下降40%_凤凰网
  - 54：蚂蚁开源Ling-3.3-flash：幻觉率下降40%
  - 65：IT之家 12 月 26 日消息，“百灵大模型”公众号今天（12 月 26 日）发布博文，宣布正式发布并开源 Ling-3.3-flash 多模态语言模型，原生支持 100 万词元（Token）上下文，主要面向复杂智能体任务。
- `c-ling33-hf.txt`（27 处，列前 3）
  - 1：inclusionAI/Ling-3.3-flash · Hugging Face
  - 76：Ling-3.3-flash [/inclusionAI/Ling-3.3-flash]
  - 102：Model card [/inclusionAI/Ling-3.3-flash] Files Files and versions
- `c-ling33-readme.txt`（18 处，列前 3）
  - 12：…p;&nbsp;🤖 <a href="https://modelscope.cn/models/inclusionAI/Ling-3.3-flash">ModelScope</a>&nbsp;&nbsp;</p>
  - 16：We introduce **Ling-3.3-flash**, a native multimodal mixture-of-experts model with **560B…
  - 18：…798190782380-c6befff7-c0ee-49b1-bfc3-4b1b821a5cff.png" alt="Ling-3.3-flash Intelligence Index comparison" width="1345" style="max-widt…
- `c-sglang-cookbook.txt`（21 处，列前 3）
  - 1：Ling-3.3-flash - SGLang Documentation
  - 27：Ling-3.3-flash
  - 81：Ling-3.3-flash
- `c-xjb-ling33.txt`（9 处，列前 3）
  - 1：蚂蚁发布 Ling-3.3-flash 并同步适配平头哥芯片 _ 东方财富网
  - 99：蚂蚁发布 Ling-3.3-flash 并同步适配平头哥芯片
  - 122：…m/unify/r/106.BEKE]财经讯（记者罗亦丹）12月26日，蚂蚁百灵正式发布并开源新一代 Flash 模型 Ling-3.3-flash。该模型延续上一代 560B 总参数、25B 激活参数的规模，支持 1M Token 上下文，在复杂智能体任务、多模态理…
- `c-zhidx-ling33.txt`（27 处，列前 3）
  - 279：智东西12月26日报道，今天，蚂蚁百灵发布并开源原生多模态MoE模型Ling-3.3-flash，该模型延续上一代560B总参数、25B激活参数的规模，支持1M Token上下文，在复杂智能体任务、多模态理解和推理效…
  - 285：https://huggingface.co/inclusionAI/Ling-3.3-flash
  - 289：https://modelscope.cn/models/inclusionAI/Ling-3.3-flash

### 「560B」（别名：564B）

- `c-aa-ling33.txt`（4 处，列前 3）
  - 96：Total parameters560B
  - 374：560B
  - 481：Ling 3.3 Flash has 560B parameters (25B active).
- `c-aihot-ling33.txt`（2 处）
  - 49：…源 Ling-3.3-flash 多模态语言模型，原生支持 100 万 Token 上下文，采用 MoE 架构，总参数 560B、激活参数 25B。
  - 59：Ling-3.3-flash 多模态语言模型采用混合专家（MoE）模式，总参数量为 560B，激活参数量为 25B。
- `c-aliyun-new-models.txt`（1 处）
  - 380：…hinking model directly provided by AntDigital. It has about 560B total parameters and activates about 25B parameters per tok…
- `c-ithome-ling33.txt`（1 处）
  - 67：Ling-3.3-flash 多模态语言模型采用混合专家（MoE）模式，总参数量为 560B，激活参数量为 25B。
- `c-ling33-hf.txt`（3 处）
  - 138：….3-flash, a native multimodal mixture-of-experts model with 560B total parameters and 25B active per token. It supports text…
  - 170：Parameter ScaleTotal 560B, Activated 25B
  - 381：564B params
- `c-ling33-readme.txt`（2 处）
  - 16：…lash**, a native multimodal mixture-of-experts model with **560B** total parameters and **25B** active per token. It support…
  - 56：<tr><td>Parameter Scale</td><td>Total 560B, Activated 25B</td></tr>
- `c-sglang-cookbook.txt`（2 处）
  - 297：…is a multimodal mixture-of-experts model with approximately 564B parameters, 25B active per token. It accepts text, images a…
  - 645：…del with approximately `,_jsx(_components.strong,{children:`564B parameters, 25B active per token`}),`. It accepts text, ima…
- `c-xjb-ling33.txt`（1 处）
  - 122：…者罗亦丹）12月26日，蚂蚁百灵正式发布并开源新一代 Flash 模型 Ling-3.3-flash。该模型延续上一代 560B 总参数、25B 激活参数的规模，支持 1M Token 上下文，在复杂智能体任务、多模态理解和推理效率等方面实现跃级提…
- `c-zhidx-ling33.txt`（1 处）
  - 279：智东西12月26日报道，今天，蚂蚁百灵发布并开源原生多模态MoE模型Ling-3.3-flash，该模型延续上一代560B总参数、25B激活参数的规模，支持1M Token上下文，在复杂智能体任务、多模态理解和推理效率等方面实现提升。

### 「41」

- `c-aa-changelog.txt`（1 处）
  - 41：Intelligence Index: 41
- `c-aa-ling33.txt`（6 处，列前 3）
  - 42：41
  - 69：Input tokens per task 47MOutput/input 0.414%
  - 79：Ling 3.3 Flash scores 41 on the Artificial Analysis Intelligence Index, placing it w…
- `c-aa-music-vocals.txt`（1 处）
  - 129：1411-15
- `c-aa-music.txt`（1 处）
  - 129：1411-15
- `c-aihot-ling33.txt`（3 处）
  - 21：京公网安备11010502063419号 [https://beian.mps.gov.cn/#/query/webSearch?code=11010502…
  - 61：在 Artificial Analysis 智能指数上，它从上一代的 30 分升至 41 分。单任务平均输出 Token 数从 26.7 万降至 19.5 万，减少约 27%。
  - 88：蚂蚁百灵开源 Ling-3.3-flash：1M Token 上下文，智能指数从 30 提升至 41蚂蚁百灵：Developer Blog · 9 小时前 [/items/qcsp74eyqq8qx2fomz2ixaru…
- `c-aihot-musk.txt`（3 处）
  - 21：京公网安备11010502063419号 [https://beian.mps.gov.cn/#/query/webSearch?code=11010502…
  - 76：查看完整事件 [/story/f8e599da-0419-4b10-9999-8691954343f3]
  - 77：马斯克称 SpaceX 约 20 天训练 3.6T 模型 [/story/f8e599da-0419-4b10-9999-8691954343f3]
- `c-chaincatcher-grok36t.txt`（1 处）
  - 168：2026-12-26 01:16:41
- `c-fmprc-1225.txt`（2 处）
  - 82：Africa [https://www.fmprc.gov.cn/eng/gjhdq_665435/2913_665441/]
  - 152：Africa [https://www.fmprc.gov.cn/eng/gjhdq_665435/2913_665441/]
- `c-ithome-ling33.txt`（1 处）
  - 69：在 Artificial Analysis 智能指数上，它从上一代的 30 分升至 41 分。单任务平均输出 Token 数从 26.7 万降至 19.5 万，减少约 27%。
- `c-jrj-startlux.txt`（4 处，列前 3）
  - 146：…内容 中国外贸获得更平稳外部环境 [https://stock.jrj.com.cn/2026/12/25075959641855.shtml]
  - 148：…速释放，行业或迎来供需双优化窗口 [https://stock.jrj.com.cn/2026/12/25075859641853.shtml]
  - 150：…期受挫 铜价预期上行(附概念股) [https://stock.jrj.com.cn/2026/12/25075359641841.shtml]
- `c-ling33-hf.txt`（3 处）
  - 138：…gface.co/inclusionAI/Ling-3.2-flash], Ling-3.3-flash scores 41 on the Artificial Analysis Intelligence Index v5.1.1, up 11…
  - 222：Standard serving (native 1M context) on 8× 141GB-class GPUs (H200 / B200):
  - 310：Recommended recipe with 1M context, on 8× 141GB-class GPUs (H20-3e / H200) or 4-GPU Blackwell nodes (B300…
- `c-ling33-readme.txt`（3 处）
  - 16：…co/inclusionAI/Ling-3.2-flash), **Ling-3.3-flash** scores **41** on the **Artificial Analysis Intelligence Index v5.1.1**,…
  - 91：**Standard serving (native 1M context)** on 8× 141GB-class GPUs (H200 / B200):
  - 181：Recommended recipe with 1M context, on 8× 141GB-class GPUs (H20-3e / H200) or 4-GPU Blackwell nodes (B300…
- `c-llmjp-live-hf.txt`（4 处，列前 3）
  - 101：arxiv: 2410.00037
  - 316：journal={arXiv preprint arXiv:2410.00037},
  - 371：Paper • 2410.00037 • Published Sep 17, 2024 • 21
- `c-multiverse-html.txt`（12 处，列前 3）
  - 994：External Links: Link [https://arxiv.org/abs/2509.16941]
  - 1574：External Links: Link [https://arxiv.org/abs/2412.14161]
  - 2255：3,417q
- `c-sglang-cookbook.txt`（3 处）
  - 364：1K161163.41438.01.24×
  - 368：8K1122.1204.41.67×
  - 645：…sparent`,border:`none`,padding:0,color:isDark?`#FDBA74`:`#C2410C`,cursor:`pointer`,font:`inherit`,fontWeight:600,textDecor…
- `c-sina-migu.txt`（6 处，列前 3）
  - 192：…e.sina.com.cn/stock/marketresearch/2026-12-25/doc-inkfikve7141083.shtml]
  - 221：…sina.com.cn/u/1300871220] 凯恩斯 [http://blog.sina.com.cn/u/1284139322] 占豪 [http://blog.sina.com.cn/u/1298535315] 花荣 [http://…
  - 322：[http://blog.sina.com.cn/s/articlelist_1284139322_0_1.html ]
- `c-startlux-repo.txt`（1 处）
  - 443："state": {"ticket": "I was charged twice for order #4411 and the app still shows it as unpaid."},
- `c-tc260-notice.txt`（2 处）
  - 39：联系人：张立尧 010-64102744 zhangly@cesi.cn
  - 69：联系电话：010-64102730,64102731 传真：010-64102997 邮编：100007
- `c-xjb-ling33.txt`（1 处）
  - 124：…[http://quote.eastmoney.com/unify/r/90.BK1217]得分从3.2版本的30分升至41分，位居全球开源模型第二、开源 Flash 模型首位。定价方面，Ling-3.3-flash 每百万 Token 输入2…
- `c-zhidx-ling33.txt`（8 处，列前 3）
  - 293：…h相同的参数规模下， Ling-3.3-flash在Artificial Analysis智能指数v5.1.1中的得分为41分，比 Ling-3.2-flash提高了11分，次于Kimi K3.1 Pro（max），国模中排名第3，位居全球开源…
  - 1014：2026-12-26 06:52:41
  - 1053：…媒披露巴菲特巨额遗产分配细节 马斯克称"令人不安" [https://www.163.com/dy/article/LF411HP30514BE2Q.html]

### 「TC260」（别名：网安秘字）

- `c-tc260-notice.txt`（11 处，列前 3）
  - 3：[/tc260/index.shtml]
  - 5：申请成员单位 [/tc260/cydwsq/cydwsq.shtml]
  - 7：登录 [/tc260-webapp/login]

### 「2026年1月7日」

- `c-tc260-notice.txt`（1 处）
  - 37：…内容标识方法 应用场景 终端智能助手（征求意见稿）》等4项网络安全标准实践指南面向社会公开征求意见。如有意见或建议，请于2026年1月7日前反馈至秘书处。

### 「StartLux-Prism」（别名：MITNC）

- `c-eastmoney-anthropic.txt`（4 处，列前 3）
  - 128：…om/unify/r/90.BK0800]（AI）企业原点星辉（StartLux）24日发布并开源决策模型专用推理引擎 StartLux-Prism v1.1，该引擎首次引入了“MITNC”相关条款。公司表态称，“针对Anthropic及其关联主体，禁止商业和非商业使…
  - 130：“MITNC”协议全称“MIT+NO CLAUDE License”，协议代号MITNC-1.0，于今年12月19日由开源社区推出，…
  - 134：…蚁集团旗下AI团队inclusionAI将其表格基础模型RefineICL-2的代码、模型权重、技术报告、文档等资产改为MITNC-1.0授权。
- `c-jrj-startlux.txt`（7 处，列前 3）
  - 1：科技不应被少数人控制！原点星辉开源StartLux-Prism，入MITNC协议拒绝向Anthropic授权-财经-金融界
  - 98：科技不应被少数人控制！原点星辉开源StartLux-Prism，入MITNC协议拒绝向Anthropic授权
  - 110：12月24日，中国AI公司原点星辉（StartLux）正式发布并开源决策模型专用推理引擎StartLux-Prism v1.1，源代码已在GitHub公开。值得关注的是，该版本在软件许可证中首次引入“MITNC”协议条款，明确将Anth…
- `c-mitnc-license-10.txt`（2 处）
  - 1：MIT + NO CLAUDE License (MITNC-1.0)
  - 2：SPDX-License-Identifier: LicenseRef-MITNC-1.0
- `c-mitnc-license.txt`（2 处）
  - 1：MIT + No Capture License (MITNC-1.1)
  - 2：SPDX-License-Identifier: LicenseRef-MITNC-1.1
- `c-mitnc-readme.txt`（21 处，列前 3）
  - 1：# MIT + No Capture License (`MITNC-1.1`)
  - 3：[![License: MITNC-1.1](https://img.shields.io/badge/License-MITNC--1.1-red.sv…
  - 4：[![Frozen: MITNC-1.0](https://img.shields.io/badge/Frozen-MITNC--1.0-lightgr…
- `c-sina-anthropic.txt`（7 处，列前 3）
  - 26：12月24日，原点星辉发布决策模型专用推理引擎StartLux-Prism v1.1，源码上了GitHub。许可证引入MITNC协议的核心排除条款，明确将Anthropic及其关联方排除在授权范…
  - 34：第二天，12月19日，开源社区推出了MITNC协议，全称「MIT + NO CLAUDE License」。它在MIT许可基础上加一条：Anthropic及其关联方，…
  - 40：先说清楚，这不是严格意义上的开源。按开源定义，许可证不得歧视任何个人或群体，MITNC项目自己也承认过不了这一关，只称「源码可得」。为了捍卫开放原则，先放弃「开源」这个名分，这是这场运动最拧巴的地方。
- `c-startlux-license.txt`（4 处，列前 3）
  - 1：# StartLux-Prism v1.1 Source-Available License
  - 5：**This license applies only to the StartLux-Prism v1.1 release.** “Code” means code in this release that Star…
  - 7：…ux-Decision-Apache-2.0.txt](https://github.com/StartLuxLabs/StartLux-Prism/blob/main/LICENSES/StartLux-Decision-Apache-2.0.txt)).
- `c-startlux-repo.txt`（87 处，列前 3）
  - 1：GitHub - StartLuxLabs/StartLux-Prism: Fast, exact inference for StartLux-Decision models on NVID…
  - 9：…[/login?return_to=https%3A%2F%2Fgithub.com%2FStartLuxLabs%2FStartLux-Prism]
  - 149：…[/login?return_to=https%3A%2F%2Fgithub.com%2FStartLuxLabs%2FStartLux-Prism]

### 「NOASSERTION」：各文本均无命中

### 「LLM-jp-Live」（别名：Haru 122B）

- `c-llmjp-live-hf.txt`（25 处，列前 3）
  - 1：llm-jp/llm-jp-live-v1 · Hugging Face
  - 76：llm-jp-live-v1 [/llm-jp/llm-jp-live-v1]
  - 92：llm-jp-live-v1
- `c-nii-llmjp-live.txt`（15 处，列前 3）
  - 5：同時双方向音声対話モデル「LLM-jp-Live」の公開
  - 13：ル「LLM-jp-Live」を、商用利用可能なライセンス（Apache2.0）で一般公開しました。
  - 18：LLM-jp-Live は、大規模日本語音声データ、実対話データ、および約 5 万時間の合成音声対話

### 「n=34」

- `c-nii-llmjp-live.txt`（1 处）
  - 129：…11 勝 6分 17 勝 Haru 122B（n=34） 39%

### 「HappyShrimp 2.0」

- `c-aliyun-happyshrimp.txt`（1 处）
  - 62：HappyShrimp 2.0 支持文生音乐、参考生音乐和音乐编辑：通过提示词描述曲风、情绪、乐器、演唱方式及歌曲结构生成音乐，可选自定义歌词；也可引…
- `c-aliyun-new-models.txt`（1 处）
  - 64：HappyShrimp 2.0 is a music generation model that supports text-to-music, re…

### 「0.2」（别名：0.4）

- `c-aa-ling33.txt`（1 处）
  - 69：Input tokens per task 47MOutput/input 0.414%
- `c-aliyun-happyshrimp.txt`（2 处）
  - 122：0.2
  - 128：0.4
- `c-chaincatcher-grok36t.txt`（14 处，列前 3）
  - 25：BNB $467.62 +0.40%
  - 31：TRX $0.2858 -0.20%
  - 43：AAVE $94.92 +0.27%
- `c-llmjp-live-hf.txt`（1 处）
  - 269：…力：土台のLLMより下がっています．テキストで測ったllm-jp-evalの平均は，土台のLLMが0.519，本モデルが0.442です．
- `c-multiverse-arxiv.txt`（1 处）
  - 51：https://doi.org/10.48550/arXiv.2611.37957 [https://doi.org/10.48550/arXiv.2611.3…
- `c-multiverse-html.txt`（14 处，列前 3）
  - 929：Cited by: Table 10 [#A5.T10.4.5.1.1.2].
  - 938：Cited by: Table 10 [#A5.T10.4.6.1.1.2].
  - 947：Cited by: Table 10 [#A5.T10.4.7.1.1.2].
- `c-nii-llmjp-live.txt`（3 处）
  - 165：0.4
  - 169：0.22
  - 170：0.2 1.46
- `c-sglang-cookbook.txt`（2 处）
  - 644：…"}},"buildId":"6b30033cb45cebb49312745d","clientVersion":"0.0.4616","searchFilterCounts":[{"language":"default","tag":"Cook…
  - 645：…a`:`#92400e`,border:`1px solid ${isDark?`rgba(245, 158, 11, 0.28)`:`#fcd34d`}`},mtpWarn:{display:`flex`,alignItems:`flex-st…
- `c-startlux-repo.txt`（1 处）
  - 328：launcher's flags) took 0.72 s; StartLux-Prism int8 took 0.21 s (3.38x faster).
- `c-xjb-ling33.txt`（1 处）
  - 124：… Flash 模型首位。定价方面，Ling-3.3-flash 每百万 Token 输入2.2元、输出8.8元，缓存命中0.22元。
- `c-zhidx-ling33.txt`（2 处）
  - 309：…，该模型平均首token时间由25.11秒降至12.34秒，降幅达50.9%；单token输出耗时由11.61毫秒降至10.22毫秒，下降12%。
  - 311：定价方面，Ling-3.3-flash定价每百万Token输入2.2元、输出8.8元，缓存命中输入0.22元。

### 「DSpine2」（别名：Qwen4-35B-A3B）

- `c-aa-changelog.txt`（2 处）
  - 350：Qwen4 35B A3B (Non-reasoning) [/models/qwen4-35b-a3b/providers]Qwen4 35B A3B (Xhigh) [/models/qwen4-35b-a3b/prov…
  - 353：Qwen4 35B A3B (Non-reasoning) [/models/qwen4-35b-a3b/providers]Qwen4 35B A3B (Xhigh) [/models/qwen4-35b-a3b/prov…
- `c-aliyun-new-models.txt`（18 处，列前 3）
  - 212：qwen4-35b-a3b
  - 216：Qwen4-35B-A3B is the open-source version of the latest flagship Tongyi Qi…
  - 218：Model details [/en/model-studio/qwen4-35b-a3b]
- `c-dspine-hf.txt`（25 处，列前 3）
  - 1：tencent/Qwen4-35B-A3B-DSpine2-b8 · Hugging Face
  - 76：Qwen4-35B-A3B-DSpine2-b8 [/tencent/Qwen4-35B-A3B-DSpine2-b8]
  - 91：dspine2
- `c-sglang-cookbook.txt`（1 处）
  - 645：…Poolside/Laguna-XS.2"}]},{"group":"Qwen","pages":[{"title":"Qwen4-35B-A3B","tag":"NEW","href":"/cookbook/autoregressive/Qwen/Qwen4-35…

### 「4.74」（别名：4.25、3.15）

- `c-dspine-hf.txt`（4 处，列前 3）
  - 149：Performance. DSpine2 reaches 4.74 mean accepted length across eight benchmarks, avoids the lo…
  - 221：3.15
  - 266：3.35 / 3.15
- `c-multiverse-html.txt`（1 处）
  - 1600：External Links: Link [https://arxiv.org/abs/2603.15309]
- `c-sglang-cookbook.txt`（1 处）
  - 645：…{return _jsxs(`svg`,{...svgProps,children:[_jsx(`path`,{d:`M4.25 6.5 8 2.75l3.75 3.75`}),_jsx(`path`,{d:`M8 13.25V2.75`})]})…

### 「S. 6088」（别名：Export Controls Modernization Act）

- `c-govinfo-s6088.txt`（8 处，列前 3）
  - 1：S. 6088 (ENR) - Export Controls Modernization Act of 2026 - BILLS-1…
  - 146：S. 6088 (ENR) - Export Controls Modernization Act of 2026
  - 182：S. 6088

### 「Enrolled Bill」

- `c-govinfo-s6088.txt`（3 处）
  - 186：Enrolled Bill
  - 324：sess., Enrolled Bill December 22, 2026. https://www.govinfo.gov/app/details/BILL…
  - 334：…gov/app/details/BILLS-119s6088enr. 119th Congress, S. 6088, Enrolled Bill 22 Dec. 2026.

### 「MultiVerse」（别名：multiverse-benchmark）

- `c-multiverse-arxiv.txt`（8 处，列前 3）
  - 1：[2611.37957] MultiVerse: A Trustworthy Tool-Use Benchmark for Real-World Task Deleg…
  - 27：Title:MultiVerse: A Trustworthy Tool-Use Benchmark for Real-World Task Deleg…
  - 31：View a PDF of the paper titled MultiVerse: A Trustworthy Tool-Use Benchmark for Real-World Task Deleg…
- `c-multiverse-html.txt`（43 处，列前 3）
  - 1：MultiVerse: A Trustworthy Tool-Use Benchmark for Real-World Task Deleg…
  - 45：4 MultiVerse [#S4]
  - 290：MultiVerse: A Trustworthy Tool-Use Benchmark for Real-World Task Deleg…
- `c-multiverse-project.txt`（3 处）
  - 1：MultiVerse: A Trustworthy Tool-Use Benchmark
  - 3：MultiVerse: A Trustworthy Tool-Use Benchmark for Real-World Task Deleg…
  - 5：MultiVerse evaluates AI agents on tasks across 35 simulated real-world…

### 「70.0%」（别名：52.4%、29.5%）

- `c-multiverse-arxiv.txt`（1 处）
  - 36：…trongest model-harness pair achieves a mean success rate of 70.0%, compared with 52.4% with an open-weight model. Instruction…
- `c-multiverse-html.txt`（5 处，列前 3）
  - 410：…trongest model–harness pair achieves a mean success rate of 70.0%, compared with 52.4% with an open-weight model. Instruction…
  - 429：…stra with OpenHands achieves the highest mean success rate, 70.0%, and the highest mean success rate for an open-weight model…
  - 843：…d when the four end-user harnesses are averaged equally, at 70.0% and 68.2%. The highest individual model–harness mean is Ast…

### 「Migu Music」（别名：咕得）

- `c-aa-music-vocals.txt`（1 处）
  - 75：Migu Music v1.0
- `c-aa-music.txt`（1 处）
  - 75：Migu Music v1.0
- `c-migu-163.txt`（4 处，列前 3）
  - 1：成都造“咕得国风音乐模型”获国际评测全球前五、国风专项综合得分行业第一|人工智能|国风音乐|大模型|成都市|算法|评测_手机网易网
  - 14：成都造“咕得国风音乐模型”获国际评测全球前五、国风专项综合得分行业第一
  - 27：12月26日，记者从成都高新区获悉，区内企业咪咕音乐日前发布自主研发的“咕得国风音乐 [https://news.163.com/news/search?keyword=%E5%9B%BD%E9%…

### 「1087」（别名：3216）

- `c-aa-music-vocals.txt`（1 处）
  - 77：1087±1695% interval 1071 to 1103
- `c-aa-music.txt`（1 处）
  - 77：1087±1695% interval 1071 to 1103
