# 1201 期 C 组抓取日志（速览）

时间为北京时间（UTC+8），取自命令输出、文件修改时刻或 API 时间戳（原时区已换算）。机器可读日志：`c-fetch-log.jsonl`（`barking fetch` 自动写入）、`c-heat.json`（`barking heat` 写入）。执行方：claude-haiku-5-5。本组不截图，故无 `shot` 记录。

## 1. 网页与 PDF 存档（barking fetch）

| 清单 | 条数 | 开始时刻 | 结果 |
|---|---|---|---|
| `c-fetch-manifest.tsv` | 12 | 23:46:21 | 12 ok，0 blocked，0 failed（arXiv PDF 因响应为 PDF，按 180 秒限时重请求） |
| `c-fetch-manifest-2.tsv` | 3 | 23:47:47 | 3 ok（GSC 12 月 AI 报告、12 月 AI 搜索文章、6 月报告） |
| `c-fetch-manifest-3.tsv` | 2 | 23:48:37 | 2 ok（CMA 官方页；AWS 2026-08-11 博文） |

清单一明细（名称 — URL — 结果）：

| 名称 | URL | 结果 |
|---|---|---|
| c1-requesty | https://www.requesty.ai/blog/claude-5-minute-prompt-cache | 200 ok（194,202 字节，291 行） |
| c2-shubs | https://shubs.io/can-we-stop-with-the-vulnerability-fear-uncertainty-and-doubt-please/ | 200 ok（12,604 字节） |
| c3-openai-aws | https://openai.com/index/openai-aws-reinvent-2026/ | 200 ok（350,496 字节） |
| c4-claude-watch | https://support.claude.com/en/articles/18637277-use-claude-for-apple-watch | 200 ok（221,507 字节） |
| c4-release-notes | https://support.claude.com/en/articles/12138966-release-notes | 200 ok（388,816 字节） |
| c5-arxiv-abs | https://arxiv.org/abs/2612.02442 | 200 ok（42,328 字节） |
| c5-arxiv-pdf | https://arxiv.org/pdf/2612.02442 | 200 ok（1,941,227 字节，PDF，本地保存，不入库） |
| c5-hf-paper | https://huggingface.co/papers/2612.02442 | 200 ok（165,156 字节） |
| c6-bair-fcs2 | https://bair.berkeley.edu/blog/2026/12/02/fcs2/ | 200 ok（27,053 字节） |
| c7-nvidia | https://nvidianews.nvidia.com/news/cerebras-and-nvidia-collaborate-to-accelerate-agentic-inference | 200 ok（88,662 字节） |
| c8-openai-math | https://github.com/openai/math | 200 ok（228,438 字节） |
| c9-gsc-blog | https://developers.google.com/search/blog | 200 ok（629,709 字节） |

清单二、三：c9-gsc-genai-insights（`https://developers.google.com/search/blog/2026/12/search-generative-ai-insights`）、c9-gsc-ai-conversation（`…/2026/12/the-ai-search-conversation`）、c9-gsc-genai-reports-june（`…/2026/06/gen-ai-performance-reports`）；c9-cma-gov-uk（`https://www.gov.uk/government/news/cma-secures-fairer-deal-for-publishers-and-improves-google-search-services-in-uk`）；c3-aws-daybreak-blog（`https://aws.amazon.com/blogs/machine-learning/accelerate-cyber-defense-with-openai-and-aws-daybreak-red-daybreak-blue-now-available-to-eligible-customers-on-amazon-bedrock/`）。全部 200 ok。

失败抓取（网页存档）：`barking fetch` 本轮无 blocked、无 failed。

## 2. 其他直接请求（curl 或 API，非 barking fetch）

| 文件（mtime，北京） | 请求 | 结果 |
|---|---|---|
| `c-c8-openai-math-README.md`（23:47:25） | `raw.githubusercontent.com/openai/math/main/README.md` | 4,417 字节，成功 |
| `c-c8-commits.json`（23:47:26） | `api.github.com/repos/openai/math/commits?path=preprints&per_page=5` | 成功，取提交时间 |
| `c-c8-tensor-paper.pdf`（23:47:28） | `raw.githubusercontent.com/openai/math/main/preprints/Euclidean-geometry-in-the-asymptotic-spectrum-of-tensors-November-24-2026/paper.pdf` | 861,799 字节 PDF，`pdfinfo` 86 页（本地，不入库） |
| `c-c8-formalization.yaml`（23:47:42） | `raw.githubusercontent.com/openai/math/main/lean/formalization.yaml` | 1,985 行，成功 |
| `c-c8-CONTENTS.md`（23:54:06） | `raw.githubusercontent.com/openai/math/main/CONTENTS.md` | 成功，用于确认论文收录 |
| `c-c8-lichtman-fx.json`（23:47:16） | `api.fxtwitter.com/status/2127576567090188736`（公开 JSON，不含抓取者信息） | 成功 |
| `c-hn-50720021.json`（23:49:47）、`c-hn-50726604.json`（23:49:48）、`c-hn-50725924.json`（23:49:50）、`c-hn-50730357.json`（23:49:51） | `hn.algolia.com/api/v1/items/<id>` | 成功 |
| `c-hn-50717106.json`（23:54:29）、`c-hn-50719123.json`（23:54:30） | 同上（经 URL 检索定位的 HN 条目） | 成功 |
| `c-reddit-*.json`（23:49:53–23:50:00，4 个文件） | `reddit.com/search.json?q=…&sort=top&t=week&limit=5`（Claude 5-minute cache、FrontierCS 2、Freehand harness、Claude Apple Watch） | 4 次均返回非 JSON（解析报 “Expecting value: line 1 column 1”），失败；未重试 |
| 未存档 | `hn.algolia.com/api/v1/search`（标题与 URL 检索，定位 HN 条目） | 结果已体现在 `evidence-c.md` 第 2 节热度表 |

## 3. 热度（barking heat）

| 时刻（北京） | 调用 | 结果 |
|---|---|---|
| 23:48:16 | `barking heat docs/2612/1201 c --item 50717029 --item 50723511 --item 50670088` | 写入 `c-heat.json`（HN 3 条，Reddit 0 组，0 个请求失败）；附 `c-hn-50717029.json`、`c-hn-50723511.json`、`c-hn-50670088.json` |
| 23:4x（具体时刻未记） | 同一组 + 其余 HN 条目与 Reddit 查询 | 被拒，报错“docs/2612/1201/sources/ 下已有 c-heat.json …，拒绝覆盖”。`barking heat` 无覆盖选项，既有文件未动，也未删除；其余条目改用 curl 存为 `c-hn-<id>.json`（见第 2 节） |

## 4. WebSearch（补查，非一手；工具不输出时间戳）

| 检索词 | 结论 |
|---|---|
| “OpenAI GPT-6.2 Cyber Bedrock 正式推出” | 无官方证据。返回 AWS 2026-08-11 博文与 OpenAI 页（Daybreak 上线，当时为 GPT-5.6 Cyber）、第三方博客 orcarouter.ai（称 6.2 未在发布会出现，L5，不作依据）。 |
| “UK CMA Google Search AI Overviews publishers opt-out December 2026 deadline” | 返回 CMA 官方页（2026-06-03）与媒体报道；未给 12 月 3 日期限。 |
| “OpenAI AWS Daybreak 2500万美元 额度 GPT-6 Cyber 6.2 Bedrock” | 无额度与 6.2 的结果；返回 OpenAI 页 “daybreak-models-are-now-available-on-aws”（未存档，L1 候选）与 AWS 博文，仍只提 GPT-5.6 Cyber。工具为美国区域，未覆盖中文站点。 |

## 5. 时间换算（北京时间，取自 API、页面元数据或文件时间戳）

- Lichtman 帖（fxtwitter `created_at` Tue Dec 01 01:32:36 +0000 2026）→ 2026-12-01 09:32:36。
- arXiv 摘要页提交历史 `Tue, 1 Dec 2026 18:59:11 UTC` → 2026-12-02 02:59:11。
- 仓库提交 `2026-11-25T00:04:41Z` → 2026-11-25 08:04:41。
- Requesty 页面元数据 `2026-12-01T00:00:00Z`（整点，疑为日期占位，不作时刻）。
- shubs 页面元数据 `2026-12-02T00:40:17Z` → 2026-12-02 08:40:17。
- release notes “Updated today” 标记 `2026-12-01T19:19:21Z` → 2026-12-02 03:19:21（页面更新，不是条目发布时刻）；支持页 dateModified `2026-12-01T19:14:28Z` → 2026-12-02 03:14:28（同理）。
- CMA 页面元数据 `2026-06-03T06:03:56+01:00` → 2026-06-03 13:03:56。
- HN 50717029 `2026-12-01T16:27:59Z` → 2026-12-02 00:27:59。
- HN 50723511 `2026-12-02T00:52:21Z` → 2026-12-02 08:52:21。
- HN 50670088 `2026-11-27T18:28:29Z` → 2026-11-28 02:28:29。
- HN 50720021 `2026-12-01T19:45:27Z` → 2026-12-02 03:45:27。
- HN 50726604 `2026-12-02T08:24:26Z` → 2026-12-02 16:24:26。
- HN 50725924 `2026-12-02T06:41:22Z` → 2026-12-02 14:41:22。
- HN 50730357 `2026-12-02T15:30:46Z` → 2026-12-02 23:30:46。
- HN 50717106 `2026-12-01T16:34:33Z` → 2026-12-02 00:34:33。
- HN 50719123 `2026-12-01T18:41:00Z` → 2026-12-02 02:41:00。

官方页只有日期、没有时刻的（OpenAI AWS、NVIDIA、BAIR、GSC、release notes 条目日期）按“官方未给时刻”记录。对 OpenAI AWS、BAIR、NVIDIA、GSC 四页做了 `datePublished` / `article:published_time` / `<time datetime>` 检索：无文章级时间（OpenAI 页命中的 `<time>` 属侧栏其他文章），故只记日期。

## 6. 待删除文件（本组自产，供主执行方收尾一次删除，不由本组删除）

- `docs/2612/1201/sources/c-reddit-Claude-5-minute-cache.json`
- `docs/2612/1201/sources/c-reddit-FrontierCS-2.json`
- `docs/2612/1201/sources/c-reddit-Freehand-harness.json`
- `docs/2612/1201/sources/c-reddit-Claude-Apple-Watch.json`

以上四个是 Reddit 的非 JSON 响应，内容无效。`c-heat.json`、`c-hn-*.json` 与其余存档保留。

## 7. 隐私自查

- `grep -i "develata\|/Users/"` 命中两处：`c-c8-commits.json` 与 `c-c8-openai-math.html` 中的 `api.github.com/users/…` 与 `/users/` URL 片段，均为 GitHub 的通用路径，不含本机用户信息或抓取者身份。
- 本组未使用任何已登录浏览器会话，未调用 Cookie 工具。
- 体积：`c-*` 的 .txt、.json、.md、.yaml 中无超过 1 MB 的文件（`find -size +1M` 无命中）。PDF 与 HTML 原件仅本地存放。
