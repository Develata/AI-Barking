# 1208 B 组抓取记录（Nano Banana 3）

时间一律北京时间（UTC+8），2026-12-10。机器可读记录另见 `b-fetch-log.jsonl`、`b-shots-log.jsonl`、`b-heat.json`。

## 批量存档（barking fetch，匿名 curl）

| 时刻 | URL | 结果 |
|---|---|---|
| 00:02 | https://deepmind.google/models/model-cards/nano-banana-3/ | ok，`b-card.*` |
| 00:02 | https://blog.google/innovation-and-ai/models-and-research/gemini-models/nano-banana-3/ | ok，`b-blog.*` |
| 00:02 | https://arena.ai/leaderboard/image/image-edit/single-image | blocked（Cloudflare 质询），改用 opencli |
| 00:02 | https://arena.ai/leaderboard/image/text-to-image | blocked（Cloudflare 质询），改用 opencli |
| 00:02 | https://news.ycombinator.com/item?id=50810966 | ok，`b-hn.*` |
| 00:02 | https://ai.google.dev/gemini-api/docs/pricing | blocked（JS 渲染，正文过短，重试一次仍失败），改用 opencli |
| 00:02 | https://ai.google.dev/gemini-api/docs/models | blocked（JS 渲染），未再取（价格页已够） |
| 00:02 | https://ai.google.dev/gemini-api/docs/image-generation | blocked（JS 渲染），未再取 |
| 00:02 | https://deepmind.google/models/nano-banana/nano-banana-3/ | ok，`b-modelpage.*` |
| 00:02 | https://storage.googleapis.com/deepmind-media/Model-Cards/Nano-Banana-3-Model-Card.pdf | ok，`b-cardpdf.pdf/.txt`（PDF 仅本地，不入库） |
| 00:02 | https://blog.google/innovation-and-ai/products/gemini-app/nano-banana-3-gemini-app/ | ok，`b-geminiapp.*` |
| 00:02 | https://blog.google/innovation-and-ai/models-and-research/google-labs/google-flow-nano-banana-3/ | ok，`b-flow.*` |
| 00:02 | https://cloud.google.com/blog/products/ai-machine-learning/announcing-nano-banana-3 | ok，`b-cloud.*` |
| 00:02 | https://antigravity.google/blog/nano-banana-3/ | ok，`b-antigravity.*` |
| 00:09 | https://m.sohu.com/a/1112186307_473283 | ok，`b-x-sohu.*`（夸大实例） |
| 00:09 | https://k.sina.cn/article_5952915720_162d24908067058p52.html | ok，`b-x-sina.*`（夸大实例） |
| 00:09 | https://news.qq.com/rain/a/20261209A05P2M00 | ok，`b-x-qq.*`（对照） |
| 00:09 | https://post.smzdm.com/p/apqwx0r0/ | ok，`b-x-smzdm.*`（对照；txt 前部为页脚噪声，正文在后部） |
| 00:09 | https://latent.space/p/ainews-nano-banana-3-editability-is-all-you-need/ | ok，`b-x-latent.*`（仅存档，未引用） |
| 00:09 | https://artificialanalysis.ai/image/leaderboard/text-to-image | ok，`b-x-aa.*`（html 约 3 MB，不入库；txt 小于 1 MB） |

## opencli（Chrome 扩展，匿名页面；后台窗口）

| 时刻 | URL | 动作 | 结果 |
|---|---|---|---|
| ≈00:05 | arena.ai 单图编辑榜 | open → 点 “View all” → 读 `document.body.innerText` → 2 倍缩放截图（宽 1400，高 2700） | `b-arena-edit-opencli.txt`；截图中间件在 scratchpad，裁出 `images/18-arena-edit-top.png` |
| ≈00:08 | arena.ai 文生图榜（Overall） | 同上 | `b-arena-t2i-opencli.txt`；裁出 `images/19-arena-t2i-top.png` |
| ≈00:13 | arena.ai 多图编辑榜 | open → “View all” → innerText，未截图 | `b-arena-multiedit-opencli.txt` |
| ≈00:11 | ai.google.dev Gemini API 价格页 | open → innerText | `b-pricing-opencli.txt`。**页面文字里混入了浏览器已登录账号的邮箱，已在落盘文件中替换为 `[REDACTED-ACCOUNT]`**；该页只存文字，不截图 |
| ≈00:19 | deepmind.google 产品页 “Model evaluations” | 试图缩放后滚动到图表标签截图，页面滚动联动错位，放弃；改为读图表 `<img>` 的 URL 与 alt | 见下“渲染官方图表” |

浏览器会话均已 `close`（Arena 3 个会话、价格页 1 个、产品页 1 个）。未点击任何社交按钮，未登录、未输入凭据。

## 热度

| 时刻 | 命令 | 结果 |
|---|---|---|
| 00:02:59 | `barking heat docs/2612/1208 b --item 50810966 --hn "Nano Banana 3" --reddit "Nano Banana 3"` | HN 主帖 1211 分 / 556 评，Algolia 全部评论树存 `b-hn-50810966.json`；Reddit 搜索失败：`old.reddit.com` 重定向到登录页（响应不是 JSON），未取 |

## 截图（barking shot；2 倍像素；日志 `b-shots-log.jsonl`）

| 文件 | 来源 | 方法 | 备注 |
|---|---|---|---|
| `images/13-card-model-deps.png` | 模型卡 | `page` → `block` 12-17 | 白底；Model Information / Description / Model dependencies；块底部有少许留白 |
| `images/14-card-eval-method.png` | 模型卡 | `block` 48-59 | Evaluation / Approach / Eval Methodology 全文 |
| `images/15-card-results-t2i.png` | 模型卡 | `block` 60-63 | Results 标题、“Results as of December, 2026 are listed below:”、Text-to-Image 全表（8 行）。提示：粘性表头与裁切框重叠（网页本来如此） |
| `images/16-card-results-edit.png` | 模型卡 | `block` 64-65 | Editing 全表（6 行）；有同样的粘性表头提示 |
| `images/17-card-limitations.png` | 模型卡 | `block` 73-82 | “Known Limitations” 至 jailbreak 一句；其后的知识截止一句（Gemini 3.6 Flash 的 knowledge cutoff）未入图 |
| `images/18-arena-edit-top.png` | Arena 单图编辑榜 | opencli 截图 → `cropbox` | 深色底页面；含标题、日期/票数/模型数、柱状图（前 10）、榜单前 12 行；浏览器翻译插件图标已裁掉；宽 806 px（小于 1400）；Arena 页不显示更新时刻 |
| `images/19-arena-t2i-top.png` | Arena 文生图榜 | 同上 | Overall 标签；深色底 |
| `images/20-card-chart-t2i-elo.png` | DeepMind 产品页官方 Elo 图（Text-to-Image） | 本地 HTML 引用官方图片 URL（w1440）以 660 CSS px 宽渲染，`barking shot render` 后 `cropbox` | 官方图是位图（深色版）；非整页截图，已重采样到 1320 px 宽；含图例、误差线、数值标签、“Higher is better” |
| `images/22-card-chart-edit-elo.png` | 同上（Image Editing） | 同上 | 含 Stylization 一组 |

渲染官方图表用的辅助页：`sources/b-chart-render.html`（引用 3 张官方图片的外链，其中第 3 张为同一编辑图的浅色版，未入库图）。

## 说明与偏差

- 产品页整页过长（约 36000 CSS px）且图表标签在滚动联动区，`barking shot page` 与 opencli 缩放滚动均未稳定截到图表，因此用图片 URL 渲染，来源仍是官方图片本身（未改像素内容，仅缩放）。
- Gemini API 价格页只能在 opencli 会话里取到正文；不入配图（含登录态账号信息风险），只引文字。
- 没有截博客首屏、Gemini app 博客、Flow 博客、媒体与 HN 评论：按规则“后补”，摘句已逐字记在 `evidence-B.md`。
- 隐私自查：按维护者姓名、常见邮箱后缀对 `b-*` 复查，仅价格页的邮箱（已替换）；HN 评论中的用户名为公开 HN 用户名，未含抓取者信息。
