# 1211 期 D 组抓取与操作日志

工具：`barking fetch`（批量存档网页与 PDF）、`opencli browser`（取 JS 渲染页正文）、`barking heat`（HN / Reddit 热度）、WebSearch（只用于找 URL 与线索，所有引用回到原件）。D 组不截图，未调用 `barking shot`。

全部时间为北京时间（UTC+8）；原件页所标日期为原时区。

## 一、barking fetch

共 26 条请求，ok 19、blocked 2、failed 5。明细见 `sources/d-fetch-log.jsonl`。

| 时间 | 条目 | URL | 结果 |
|---|---|---|---|
| 2026-12-12 23:46 | d1-governor | governor.maryland.gov/news/press-releases/governor-moore-declares-state-emergency-protect-marylanders-against-recent-ai-driven-cyber-inc | ok，63,262 B / 301 行 |
| 2026-12-12 23:46 | d1-eo | governor.maryland.gov/media/1165 | ok（PDF），215,682 B / 102 行（行政令 01.01.2026.23 全文） |
| 2026-12-12 23:46 | d2-meta-blog | ai.meta.com/blog/brain-perception-decoder/ | **failed 400**（同站 ai.meta.com/blog/ 亦 400，疑整站拦爬虫，改走 GitHub 与演示页） |
| 2026-12-12 23:46 | d3-aa | artificialanalysis.ai/articles/gpt-6-3-astra-new-number-two-intelligence | ok，380,656 B / 146 行 |
| 2026-12-12 23:46 | d3-aa-zh | artificialanalysis.ai/zh/articles/…（同上中文版） | ok，380,349 B / 146 行 |
| 2026-12-12 23:46 | d3-openai | openai.com/index/introducing-gpt-6-3-astra/ | ok，582,345 B / 604 行（含基准表与成本列） |
| 2026-12-12 23:46 | d4-ithome | ithome.com/1/040/929.htm | ok，25,584 B / 146 行（页头标 2026/12/12 14:40:32） |
| 2026-12-12 23:46 | d4-timeweekly | time-weekly.com/post/335352 | **failed 404**（检索结果给的路径已失效，改 C114 通稿） |
| 2026-12-12 23:46 | d5-tf-blog | developers.googleblog.com/en/introducing-tensorflow-2-22/ | **failed 404**（猜的 slug） |
| 2026-12-12 23:46 | d5-tf-org | blog.tensorflow.org/2026/12/introducing-tensorflow-222.html | **failed 404**（猜的路径） |
| 2026-12-12 23:47 | d5-tf-index | blog.tensorflow.org/ | ok，97,988 B / 368 行（首页最新仍是 2025 年的 2.20，TF 博客已停更，2.22 只在 Google Developers Blog） |
| 2026-12-12 23:47 | d5-devblog-home | developers.googleblog.com/ | ok，72,142 B / 508 行 |
| 2026-12-12 23:47 | d2-meta-home | ai.meta.com/blog/ | **failed 400**（同上，整站不可抓） |
| 2026-12-12 23:47 | d5-tf-blog（重抓，--force） | developers.googleblog.com/whats-new-in-tensorflow-222/ | ok，31,526 B / 218 行（署 "DEC. 9, 2026"，正文无 "maintenance" 一词） |
| 2026-12-12 23:47 | d5-tf-221 | developers.googleblog.com/whats-new-in-tensorflow-221/ | ok，36,484 B / 255 行（署 "MARCH 6, 2026"，已含同一政策） |
| 2026-12-12 23:47 | d5-tf-gh-release | github.com/tensorflow/tensorflow/releases/tag/v2.22.0 | ok，162,968 B / 356 行（TensorBoard 拆出写在 Breaking Changes） |
| 2026-12-12 23:48 | d2-gh-repo | github.com/facebookresearch/brain-perception-decoder | ok，235,911 B / 413 行（README 摘要全文；MIT；代码待接收后放出） |
| 2026-12-12 23:48 | d2-paper | github.com/facebookresearch/brain-perception-decoder/blob/main/paper/brain_perception_decoder.pdf | ok 但取到的是 GitHub 文件页 HTML（167,091 B / 264 行），非 PDF；已改抓 raw 见下行 |
| 2026-12-12 23:48 | d2-pdf | raw.githubusercontent.com/facebookresearch/brain-perception-decoder/main/paper/brain_perception_decoder.pdf | ok（PDF），**10,281,112 B** / 3,126 行；单个文件超 1 MB，需主执行方归档 |
| 2026-12-12 23:48 | d2-demo | aidemos.atmeta.com/brain-perception-decoder/ | **blocked**（正文 22 个非空白字符，JS 渲染），改 opencli |
| 2026-12-12 23:49 | d1-reuters | reuters.com/legal/litigation/maryland-governor-declares-state-emergency-amid-cyberattacks-unemployment-2026-12-11 | **blocked 401**（未绕过付费墙，只用检索摘要记其"at least a dozen"口径，文中不单独引用路透原句） |
| 2026-12-12 23:49 | d1-thehill | thehill.com/homenews/state-watch/6276641-… | ok，393,709 B / 915 行 |
| 2026-12-12 23:49 | d1-abc7 | abc7ny.com/post/ai-attacks-hit-least-17-states-unemployment-systems-7-take-portals-offline-ap-source-says/20140234 | ok，225,587 B / 153 行（AP 稿全文，17 州／7 州／9 州三个数字） |
| 2026-12-12 23:49 | d1-xinhua | chinaview.cn/20261210/bea916a0392e45bab35f021f441781d9/c.html | ok，7,728 B / 35 行（转《华盛顿邮报》17 州／7 州下线） |
| 2026-12-12 23:50 | d1-cnbctv18 | cnbctv18.com/world/maryland-first-us-state-declare-cyberattack-emergency-…-20053265.htm | ok，420,779 B / 392 行（"more than a dozen states"） |
| 2026-12-12 23:50 | d4-c114 | c114.com.cn/news/126/a1322638.html | ok，32,465 B / 262 行（按 GBK 解码，大会通稿） |

## 二、opencli（JS 渲染页）

| 时间 | 目标 | 命令要点 | 结果 |
|---|---|---|---|
| 2026-12-12 23:49 | Meta 演示页 aidemos.atmeta.com/brain-perception-decoder/ | `opencli browser --session dmeta open <url> --window background` → `eval "document.body.innerText"` | 成功；正文 5,093 字符存 `sources/d-d2-demo.txt`。取到三句关键限定："Against 8 existing brain decoders … best on 16 of 17 measures"、*"They are not live decoding"*、*"requires substantial scanning time from each individual"* |

## 三、热度

- 2026-12-12 23:50 运行 `barking heat docs/2612/1211 d --since 1764800000 --hn … --reddit "TensorFlow"`，写入 `sources/d-heat.json`。
- HN 命中：TensorFlow 2.22（160 分 / 41 评，12-12 07:26，id 50860741；重复帖 2 分 / 0 评）、GPT-6.3 Astra（1599 分 / 887 评，12-12 02:57）、AA 那篇（466 分 / 212 评，12-12 05:12）、Brain Perception Decoder（3 分 / 1 评，12-11 06:13；演示页帖 3 分 / 0 评）。
- HN 0 命中：「Maryland BEACON」「Kimi Ascend」。
- **失败**：Reddit 查询被重定向到 `old.reddit.com/login`，返回 HTML，未取到分数；本期未再试其他入口。

## 四、其他失败与放弃

- `ai.meta.com` 两次 400（博客文章页与博客首页），疑整站拦非浏览器 UA；未改用其它抓取通道，D2 改以 facebookresearch 仓库 + 论文 PDF + 官方演示页为一手，三者均为 Meta 自有资产。官方博客原文因此**未存档**。
- 路透社 401，未绕过；其"at least a dozen states"只作口径旁证，正文不引用路透原句。
- `time-weekly.com/post/335352` 与两个 TensorFlow 博客猜测路径均 404；`blog.tensorflow.org` 首页确认已停更（最新为 2025 年 2.20），2.22 通稿只在 `developers.googleblog.com`。
- 未使用 WebFetch 打开 reuters / thehill / cnbctv18 正文做二次核对（已由 barking fetch 存档原件，直接读存档文本）。

## 五、假设与判断

1. **D5 不降 L4**：官方博文与 GitHub release notes 均已打开，政策原句、无终止日期、TensorBoard 拆出三项都可逐字核；"maintenance mode"只是标题词，出自 The Register，正文不得当作官方措辞。
2. **D5 日期不做换算**：官方只给 "DEC. 9, 2026"，不给时刻，无法换算出北京时间；中文媒体写 12-10 是二手转述口径，两者并列记录。
3. **D4 定级**：把大会通稿按 L1（厂商口径）记、"128 卡／2.8 万亿"按 L4（IT之家现场稿，引黄震昕署名发言）记；两者在同一行并列，措辞统一为"黄震昕称"。
4. **D1 州数**：17 州 / 7 州下线均出自 AP 引一名不具名州官，按 L4 处理，并在正文写"据美联社引一名州政府官员"；不写"官方确认"。
5. 未做第三方复现检索以外的验证（时间所限）；"无第三方复现"仅表示本次未找到。
