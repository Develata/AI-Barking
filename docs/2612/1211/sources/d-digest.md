# d 组取证索引（barking digest，2026-12-12T23:52:36+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| d4-ithome | ok | `d-d4-ithome.txt`（6 KB） | https://www.ithome.com/1/040/929.htm |
| d2-meta-blog | failed：HTTP/1.1 400 Bad Request | — | https://ai.meta.com/blog/brain-perception-decoder/ |
| d1-governor | ok | `d-d1-governor.txt`（14 KB） | https://governor.maryland.gov/news/press-releases/governor-moore-declares-state-emergency-protect-marylanders-against-recent-ai-driven-cyber-inc |
| d3-aa | ok | `d-d3-aa.txt`（7 KB） | https://artificialanalysis.ai/articles/gpt-6-3-astra-new-number-two-intelligence |
| d3-aa-zh | ok | `d-d3-aa-zh.txt`（7 KB） | https://artificialanalysis.ai/zh/articles/gpt-6-3-astra-new-number-two-intelligence |
| d3-openai | ok | `d-d3-openai.txt`（20 KB） | https://openai.com/index/introducing-gpt-6-3-astra/ |
| d5-tf-blog | ok | `d-d5-tf-blog.txt`（5 KB） | https://developers.googleblog.com/whats-new-in-tensorflow-222/ |
| d5-tf-org | failed：HTTP/1.1 404 Not Found | — | https://blog.tensorflow.org/2026/12/introducing-tensorflow-222.html |
| d4-timeweekly | failed：HTTP/1.1 404 Not Found | — | https://time-weekly.com/post/335352 |
| d1-eo | ok：响应为 PDF，按 180 秒限时重新请求 | `d-d1-eo.txt`（5 KB） | https://governor.maryland.gov/media/1165 |
| d5-tf-index | ok | `d-d5-tf-index.txt`（8 KB） | https://blog.tensorflow.org/ |
| d5-devblog-home | ok | `d-d5-devblog-home.txt`（14 KB） | https://developers.googleblog.com/ |
| d2-meta-home | failed：HTTP/1.1 400 Bad Request | — | https://ai.meta.com/blog/ |
| d5-tf-gh-release | ok | `d-d5-tf-gh-release.txt`（14 KB） | https://github.com/tensorflow/tensorflow/releases/tag/v2.22.0 |
| d5-tf-221 | ok | `d-d5-tf-221.txt`（7 KB） | https://developers.googleblog.com/whats-new-in-tensorflow-221/ |
| d2-demo | blocked：正文过短（22 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://aidemos.atmeta.com/brain-perception-decoder/ |
| d2-gh-repo | ok | `d-d2-gh-repo.txt`（12 KB） | https://github.com/facebookresearch/brain-perception-decoder |
| d2-paper | ok | `d-d2-paper.txt`（7 KB） | https://github.com/facebookresearch/brain-perception-decoder/blob/main/paper/brain_perception_decoder.pdf |
| d2-pdf | ok | `d-d2-pdf.txt`（355 KB） | https://raw.githubusercontent.com/facebookresearch/brain-perception-decoder/main/paper/brain_perception_decoder.pdf |
| d1-reuters | blocked：HTTP/1.1 401 Unauthorized | — | https://www.reuters.com/legal/litigation/maryland-governor-declares-state-emergency-amid-cyberattacks-unemployment-2026-12-11 |
| d1-thehill | ok | `d-d1-thehill.txt`（32 KB） | https://thehill.com/homenews/state-watch/6276641-maryland-declares-state-of-emergency-over-cyberattacks-on-government-websites |
| d1-xinhua | ok | `d-d1-xinhua.txt`（3 KB） | http://www.chinaview.cn/20261210/bea916a0392e45bab35f021f441781d9/c.html |
| d1-abc7 | ok | `d-d1-abc7.txt`（8 KB） | https://abc7ny.com/post/ai-attacks-hit-least-17-states-unemployment-systems-7-take-portals-offline-ap-source-says/20140234 |
| d4-c114 | ok：按 GBK 解码 | `d-d4-c114.txt`（17 KB） | https://www.c114.com.cn/news/126/a1322638.html |
| d1-cnbctv18 | ok | `d-d1-cnbctv18.txt`（16 KB） | https://www.cnbctv18.com/world/maryland-first-us-state-declare-cyberattack-emergency-unemployment-portal-offline-governor-wes-moore-20053265.htm |

抓取日志以外的文本：`d-d2-demo.txt`

热度：`docs/2612/1211/sources/d-heat.json`

## 命中

### 「Wes Moore」（别名：BEACON）

- `d-d1-cnbctv18.txt`（2 处）
  - 223：Governor Wes Moore declared the emergency on December 11, saying the move woul…
  - 225：The state's unemployment insurance system, known as BEACON, was taken offline to protect claimant data and the platfor…
- `d-d1-eo.txt`（2 处）
  - 42：NOW, THEREFORE I, WES MOORE, GOVERNOR OF THE STATE OF MARYLAND, BY
  - 84：Wes Moore
- `d-d1-governor.txt`（9 处，列前 3）
  - 1：…t Recent AI-Driven Cyber Incidents | The Office of Governor Wes Moore
  - 28：The Office of Governor Wes Moore
  - 31：Search The Office of Governor Wes Moore
- `d-d1-thehill.txt`（2 处）
  - 294：Maryland Gov. Wes Moore (D) declared a state of emergency on Friday in response to …
  - 325：Wes Moore [

### 「Brain Perception Decoder」（别名：fMRI、263 h）

- `d-d2-demo.txt`（10 处，列前 3）
  - 13：Brain Perception Decoder
  - 19：From brain activity alone, Brain Perception Decoder reconstructs aspects of the visual, auditory, and language …
  - 33：Here, we introduce Brain Perception Decoder:
- `d-d2-gh-repo.txt`（8 处，列前 3）
  - 1：GitHub - facebookresearch/brain-perception-decoder: Brain Perception Decoder Reconstructing Long-Form Videos, Sounds and Language from f…
  - 196：Brain Perception Decoder Reconstructing Long-Form Videos, Sounds and Language from f…
  - 299：Brain Perception Decoder: Reconstructing Long-Form Videos, Sounds and Language from …
- `d-d2-pdf.txt`（138 处，列前 3）
  - 1：Brain Perception Decoder: Reconstructing Long-Form
  - 2：Videos, Sounds and Language from fMRI
  - 14：… activity remains largely undeciphered. Here, we introduce Brain Perception Decoder, a multimodal

### 「GPT-6.3 Astra」（别名：Cost per Task）

- `d-d3-aa-zh.txt`（19 处，列前 3）
  - 1：OpenAI's GPT-6.3 Astra is 1 point behind Claude Fable 5.2 at ~4x lower Cost per Ta…
  - 28：OpenAI's GPT-6.3 Astra is 1 point behind Claude Fable 5.2 at ~4x lower Cost per Ta…
  - 31：OpenAI's GPT-6.3 Astra is the #2 model in the Artificial Analysis Intelligence Ind…
- `d-d3-aa.txt`（19 处，列前 3）
  - 1：OpenAI's GPT-6.3 Astra is 1 point behind Claude Fable 5.2 at ~4x lower Cost per Ta…
  - 28：OpenAI's GPT-6.3 Astra is 1 point behind Claude Fable 5.2 at ~4x lower Cost per Ta…
  - 31：OpenAI's GPT-6.3 Astra is the #2 model in the Artificial Analysis Intelligence Ind…
- `d-d3-openai.txt`（20 处，列前 3）
  - 71：…Gemini 4 Neon and Claude Fable 5.2, at one-tenth of Fable’s cost per task.
  - 73：BenchmarkGPT-6.3 AstraClaude Opus 5.5Claude Fable 5.2Gemini 4 Neon
  - 252：…k, GPT‑6.3 Astra achieves the highest scores and the lowest cost per task across key benchmarks.

### 「Kimi K3.1 Pro」（别名：昇腾、Atlas 950）

- `d-d4-c114.txt`（22 处，列前 3）
  - 1：AI新时代 共建新生态丨2026昇腾开源软件大会在京成功举办 - 华为 — C114通信网
  - 54：AI新时代 共建新生态丨2026昇腾开源软件大会在京成功举办
  - 62：…ww.c114.com.cn/keyword/default.asp?key=AI]新时代 共建新生态”为主题的2026昇腾开源软件大会，在北京中关村国际创新中心成功举办。大会现场，汇聚头部模型厂商、行业客户与业界主流三方社区分享基于昇腾开源软…
- `d-d4-ithome.txt`（9 处，列前 3）
  - 1：月之暗面 Kimi 与华为昇腾完成 K3.1 Pro 超节点训推适配 - IT之家
  - 68：月之暗面 Kimi 与华为昇腾完成 K3.1 Pro 超节点训推适配
  - 82：IT之家 [https://www.ithome.com/] 12 月 12 日现场消息，在今日举行的 2026 昇腾开源软件大会上，据月之暗面 Kimi 企业业务负责人黄震昕介绍，目前 Kimi 已经与华为昇腾合作，完成 K3.1 Pr…

### 「TensorFlow 2.22」（别名：TensorBoard、LiteRT）

- `d-d5-devblog-home.txt`（6 处，列前 3）
  - 75：…RAM). Developers can quickly prototype using pre-converted .litertlm checkpoints via LiteRT-LM or fine-tune and convert custom…
  - 209：What's new in TensorFlow 2.22
  - 211：TensorFlow 2.22 has been released! Highlights include Python 3.14 support, …
- `d-d5-tf-221.txt`（7 处，列前 3）
  - 69：What’s new in the LiteRT stack?
  - 71：…view of the evolution [https://developers.googleblog.com/en/litert-maximum-performance-simplified/] to LiteRT: a high-performa…
  - 73：This milestone solidifies LiteRT as the universal on-device inference framework for the AI e…
- `d-d5-tf-blog.txt`（5 处，列前 3）
  - 1：What's new in TensorFlow 2.22
  - 39：What's new in TensorFlow 2.22
  - 63：TensorFlow 2.22 has been released [https://github.com/tensorflow/tensorflow…
- `d-d5-tf-gh-release.txt`（3 处）
  - 1：Release TensorFlow 2.22.0 · tensorflow/tensorflow · GitHub
  - 187：TensorFlow 2.22.0
  - 246：The TensorBoard dependency is no longer included by default. If you use tf.…
- `d-d5-tf-index.txt`（1 处）
  - 83：LiteRT
