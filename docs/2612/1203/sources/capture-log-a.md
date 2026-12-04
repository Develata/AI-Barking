# A 组取证日志（Qwen4-35B-A3B 参数口径）

记录时间：北京时间（UTC+8，本机时区），2026-12-05 00:48–01:05。执行方：claude-sonnet-5-5。工具：`barking fetch / shot / html2txt`、`opencli browser`、`curl`、Python 标准库（只读 HTTP Range 取 safetensors 头部）。未使用 firecrawl，未登录任何账号，未发帖，未调用 rm。

## 1. 网页、API 与文本抓取（`barking fetch` 批量，前缀 `a`，逐条记录在 `a-fetch-log.jsonl`）

| 时间 | 存档前缀 | URL | 工具 | 结果 | 备注 |
|---|---|---|---|---|---|
| 00:48:05 | `a-hf-api.json` | `https://huggingface.co/api/models/Qwen/Qwen4-35B-A3B` | curl | 200 ok | `safetensors.total` 56,823,261,843；license apache-2.0；createdAt/lastModified |
| 00:48:10 | `a-hf-modelcard-raw/page`、`a-hf-config`、`a-hf-gencfg`、`a-hf-index`、`a-hf-tree`、`a-hf-api-expand`、`a-hf-quantized`、`a-hf-blog-index`、`a-unsloth-gguf-tree/api/readme`、`a-unsloth-docs`、`a-aa-page` | HF 模型卡与 raw README/config.json/generation_config.json/model.safetensors.index.json；API tree、expand、衍生量化模型清单；HF 博客索引；Unsloth GGUF 仓库与文档；AA 模型页 | `barking fetch` | 14 条全部 200 ok | `a-hf-tree.json`、`a-hf-api-expand.json` 是 JSON（无 .txt）；`a-unsloth-docs.html` 2.09 MB（HTML 原件，只存本地） |
| 00:48:22 | `a-hf-blog-qwen4` | `https://huggingface.co/blog/qwen4` | `barking fetch` | 200 ok | HF 官方博客全文，700 行 |
| 00:48:22 | `a-qwen-blog-qwen4-max`（html 空壳）、`a-qwen-blog-35b` | `https://qwen.ai/blog?id=qwen4-max`、`?id=qwen4-35b-a3b` | `barking fetch` | 200 blocked（JS 渲染，正文 17 与 4 个字符） | 改用 `opencli browser` 渲染取文本 |
| 00:48:22 | `a-qwencloud-model` | `https://www.qwencloud.com/models/qwen4-35b-a3b` | `barking fetch` | 200 ok | Qwen Cloud 官方模型页（价格、上下文、“35 billion parameters”原句） |
| 00:50:47 | `a-unsloth-gguf-tree-rec`、`a-unsloth-gguf-engram-readme`、`a-ggml-gguf-api` | Unsloth GGUF 递归文件树（含字节数）、engram README、ggml-org GGUF 文件树 | `barking fetch` | 3 条 200 ok | 文件树 JSON 用来算各档字节数 |
| 00:51:16 | `a-heat.json` | `barking heat … --hn 50755448 --reddit Qwen4-35B-A3B` | `barking heat` | 部分失败 | HN 按关键词检索，查不到该 ID（命中 0）；Reddit 搜索 JSON 跳转登录页（响应非 JSON）。改取 HN 官方接口，见下 |
| 00:51 | `a-hn-50755448-item.json` | `https://hacker-news.firebaseio.com/v0/item/50755448.json` | curl | 200 ok | score 892，descendants 218，time 1796350332 = 2026-12-04T02:12:12Z |
| 00:51 | `a-hn-50755448-tree.json` | `https://hn.algolia.com/api/v1/items/50755448` | curl | 200 ok | 完整评论树（115 KB），评论文本逐条核了 6 条 |
| 00:51–00:53 | `a-st-headers.json`（脚本 `a-st-headers.py`，输出 `a-st-headers-output.txt`） | `https://huggingface.co/Qwen/Qwen4-35B-A3B/resolve/main/model-000NN-of-00033.safetensors`（33 个分片，各读开头 8 字节+JSON 头，`Range` 请求，请求头 User-Agent 为通用名） | Python urllib | 33 片全部成功 | 只取头部，不下载权重；统计各张量形状并分类，总数与 API 完全一致（56,823,261,843） |
| 00:53 | `a-param-math-output.txt`（脚本 `a-param-math.py`） | 本地文件 | Python | ok | 参数分项与激活参数复算 |
| 00:54 | `a-qwen-blog-qwen4-max.txt` | `https://qwen.ai/blog?id=qwen4-max` | `opencli browser`（后台窗口）+ `eval` 取 `document.body.innerText` | ok | 8,499 字符，含“2.4T 主干参数…另有 328B N-gram Embedding”原句 |
| 00:49–00:55 | （无存档） | `https://qwen.ai/blog?id=qwen4-35b-a3b`、`https://qwen.ai/research` | `opencli browser` | 前者正文 243 字符（只有导航、日期 2026/12/05 与“0 词”），后者列表最新条仍是 2026-11-16 Qwen4-Max | 官方 35B-A3B 发布博客原文未取得；约 5 秒、10 秒各等待一次后重取均为空 |
| 00:55 | 搜索结果 | Bing 搜索“Qwen4-35B-A3B 量子位 / 机器之心 / IT之家 开源”（`opencli browser`，只读取结果列表 JSON，未存档） | `opencli browser` | ok | 取到 IT之家、腾讯新闻、搜狐、知乎专栏、CSDN、DataLearner、apxml、阿里云百炼帮助页等候选；量子位、机器之心无命中 |
| 00:56 | `a-media-ithome`、`a-media-qq`、`a-media-sohu`、`a-media-zhihu-zhuanlan`、`a-media-aliyun-help`、`a-media-datalearner`、`a-media-afeng`、`a-media-aa-providers` | IT之家 `ithome.com/1/036/777.htm`；腾讯新闻 `news.qq.com/rain/a/20261204A06XV800`；搜狐 `sohu.com/a/1110225012_122066679`；知乎专栏；阿里云百炼帮助页；DataLearner；AFeng Blog；AA providers 页 | `barking fetch` | 7 条 200 ok，`media-zhihu-zhuanlan` 403 blocked | 知乎不绕过，记失败；未再尝试 |
| 00:58 | `a-sglang-cookbook`、`a-vllm-recipe`、`a-lmsys-blog`、`a-unite-ai`、`a-reddit-localllama-thread` | SGLang cookbook、vLLM recipe、lmsys 博客索引、unite.ai 中文稿、Reddit JSON（疑为 HN 评论 50757245 里给的线程） | `barking fetch` | 4 条 ok，Reddit blocked | Reddit 正文 47 字符（登录页），不绕过；`a-lmsys-blog.txt` 无关，不引用 |

说明：`a-manifest1.tsv`…`a-manifest5.tsv` 是 `barking fetch` 的清单文件（保留作复现）。未去重的抓取链接都不含 utm 等查询参数（部分 API 链接带 `recursive=1`、`limit=50` 这类必要参数）。

## 2. 截图（均已逐张打开目视确认）

先试了 opencli 截图：HF 模型卡在缩放 2 下版式只剩窄栏，带浏览器翻译插件图标；Unsloth 文档页在 opencli 里出现窄栏、Cookie 条与一次 client-side exception。因此除 `10` 外全部改用 `barking shot render`（headless Chrome，匿名，DPR 2，`BARKING_CHROME` 指向 macOS Chrome 应用二进制），再用 `cropbox` / `stack` 只裁切不改像素；日志在 `a-shots-log.jsonl`（28 行）。`10`（qwen.ai 为 JS 渲染页）用 opencli 后台窗口，页面缩放 2 后截 viewport，再裁掉翻译插件图标与返回顶部按钮。opencli 的浏览器是维护者的已登录 Chrome，本组没有在其中登录或操作任何账号，`10` 的页面里没有账号信息。

| 文件 | 来源页 | 渲染/裁切 | 目视结果 |
|---|---|---|---|
| `01-qwen4-modelcard-params.png` | HF 模型卡 | 1000 CSS px 宽渲染后裁 x 200–1100，宽 900 px，高 3070 px | Model Overview 整块（Type 至 Context Length），文字清楚；深色底 |
| `02-qwen4-hf-blog.png` | HF 博客 | 700 CSS px 渲染（1400 px），裁 y 1440–2500 | 开篇段（“~35B main parameters … (~56B total)”）、TL;DR 的 Architecture 条；深色底，无头像 |
| `03-qwen4-gguf-sizes.png` | Unsloth 文档 Requirements 节 | 700 CSS px 渲染，裁 y 2940–3800 | “18 GB total memory … UD-IQ3_XXS with a short context”与硬件表，表最右列“8-bit 41 GB”贴边但可读；深色底 |
| `04-qwen4-aa.png` | AA 模型页 | 700 CSS px，裁 y 640–2450 | Available providers（Alibaba Cloud）、四张卡（25 / 14.65s·218 tok/s·15.7 / $0.55 / 175M）与 Xhigh 说明段；浅色 |
| `05-qwen4-media.png` | IT之家稿 | 700 CSS px，`stack` 三段：标题与时间栏、前两段、第四段 | 标题、2026/12/4 10:22:49、评论 105，“每次推理仅激活 3B…媲美千亿参数的 Qwen3.8-Flash”“量化版本新模型甚至可直接跑在单张显卡上”；跳过“感谢IT之家网友”线索栏（含其他用户昵称）；右缘有页面侧栏条纹 |
| `06-qwen4-unsloth-intro.png` | Unsloth 文档首屏 | 700 CSS px，裁 y 625–1160 | “3-bit GGUFs run on 18GB RAM, with 20GB engram on SSD”原句及上一段；深色底 |
| `07-qwen4-aa-specs.png` | AA 模型页 Technical specifications | 裁 y 2490–3300 | Total parameters 35B / Active parameters 3B / Context 984k / License；浅色 |
| `08-qwen4-hf-benchmarks.png` | HF 模型卡 Benchmark Results | 700 CSS px，裁 y 8930–10110 | 12 个子图全貌、四列图例与四条脚注全进图；深色页面底，图为白底 |
| `09-qwencloud-35b-total.png` | Qwen Cloud 模型页 Overview | 700 CSS px，裁 y 715–1010 | “a total of 35 billion parameters—of which approximately 3 billion are activated per step”；浅色 |
| `10-qwen4max-backbone-params.png` | Qwen 官方博客 Qwen4-Max | opencli 后台窗口，页面缩放 2，viewport 截图，裁 y 320–668 | “拥有 2.4T 主干参数，每个 token 激活 71B 参数，另有 328B N-gram Embedding 参数”；黑底 |
| `11-unsloth-iq3xxs-files.png` | HF unsloth/Qwen4-35B-A3B-GGUF 的 UD-IQ3_XXS 目录 | 700 CSS px，裁 y 190–1080 | 目录总计 28.7 GB，两片 17.2 GB 与 11.5 GB；含 Unsloth 官方两位贡献者的公开用户名；深色 |
| `12-unsloth-iq1s-files.png` | 同上 UD-IQ1_S 目录 | 同上 | 总计 21.3 GB，两片 9.75 GB 与 11.5 GB |

未能截的图：Unsloth 页内“完整量化表”（Accuracy vs BF16 等列）在折叠区，opencli 的页面在窄栏版式里横向滚动且会出现 Cookie 条，headless 渲染不展开折叠，故只存 `a-unsloth-docs.txt` 文本（第 806–1100 行）；若主执行方需要这张表的截图，需要另想办法展开（例如人工展开后截图）。

## 3. 重复与废弃文件（待主执行方收尾一次性删除）

- `docs/2612/1203/images/11-discard-hfblog-1580w.png`（`02` 的初版，1580 px 宽，超过 1400 px 上限）
- `docs/2612/1203/images/12-discard-unsloth-intro-clipped.png`、`12-discard-unsloth-intro-clipped2.png`（`06` 的两个裁切不合格版本）
- `docs/2612/1203/images/12-discard-media-v1.png`（`05` 的初版，少一段）
- `docs/2612/1203/sources/a-qwen-blog-35b.html`、`a-qwen-blog-35b.headers`（空壳页，已改用 opencli 渲染取证；无 .txt）、`a-lmsys-blog.html/.headers/.txt`、`a-reddit-localllama-thread.html/.headers`（登录页）、`a-media-zhihu-zhuanlan.html/.headers`（403 空页）
- 试验清单文件可保留；`a-manifest*.tsv` 不需删除。

## 4. 假设与未完成项

- 假设：HF 页面里“Model Overview”“Benchmark Results”视为模型卡原文（用 raw README 交叉核对过逐字一致，仅 HTML 渲染的“×”符号与原文相同）。
- 每 token 激活参数的复算按“8 个路由专家 + 1 个共享专家 + 注意力/路由等其余层 + 输出头”处理；共享专家与其余文本层同归“其余”（`a-param-math.py`）。该算法是本组的推断，不是官方口径。
- 未完成：官方 qwen.ai 35B-A3B 发布博客原文；SGLang 512 tok/s 原始帖；量子位、机器之心稿件；Reddit 讨论（登录页）；Unsloth 完整量化表的截图；AA 提供商页（`a-media-aa-providers.txt` 已存，未摘数字）。
- 隐私自查：`grep -i -E "develata|/Users/"` 对 `docs/2612/1203/sources/a-*` 无命中；截图只含匿名页面，无抓取者的账号信息。
