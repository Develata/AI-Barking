# B 组抓取日志（1207 期 · Anthropic 社科 RCT）

时间一律北京时间（UTC+8，本机时区即 UTC+8）。工具：`barking fetch` / `barking shot` / `barking heat`、opencli 浏览器（会话 `b-shot`）、curl（仅 HN Algolia 一次性请求）。

## 1. 网页与 PDF 存档（`barking fetch`，清单见 `b-fetch-list.tsv`、`b-fetch-list2.tsv`）

| 北京时间 | name | URL | 工具 | 结果 |
|---|---|---|---|---|
| 2026-12-08 20:35:10 | research-page | https://www.anthropic.com/research/social-science-rct | barking fetch | ok，200，228,372 字节，txt 237 行 |
| 2026-12-08 20:35:10 | working-papers | https://www.anthropic.com/research/working-papers/2026-03 | barking fetch | ok，200，141,108 字节，txt 103 行 |
| 2026-12-08 20:35:28 | wp-md | https://www.anthropic.com/research/working-papers/2026-03/coding-agents-in-the-social-sciences.md | barking fetch | ok，200，127,118 字节（官方 Markdown，无 .txt，已直接阅读） |
| 2026-12-08 20:35:28 | wp-pdf | https://www.anthropic.com/research/working-papers/2026-03/coding-agents-in-the-social-sciences.pdf | barking fetch | ok，200，1,880,271 字节，pdftotext 3,020 行；pdfinfo：69 页，CreationDate 2026-12-08 02:05:32 +08 |
| 2026-12-08 20:35:28 | baseline-post | https://www.anthropic.com/research/coding-agents-social-sciences | barking fetch | ok，200，208,023 字节，txt 255 行（5 月基线调查页，本轮仅存档未引用） |

明细见 `b-fetch-log.jsonl`。全部 `ok`，无 blocked/failed；逐条打开 `.txt` 确认为正文（非 challenge 页）。

## 2. 截图（opencli 浏览器 + `barking shot`）

| 北京时间 | 动作 | 目标 | 结果 |
|---|---|---|---|
| 20:36 | opencli `b-shot` open + eval zoom=2 + screenshot `--full-page` | 官方研究页整页 | 得到 1400×54538，但内容区空白（zoom=2 下整页捕获失效），**废弃**：`sources/b-raw-research-full.png` |
| 20:37 | 同上，zoom=1 + `--width 700 --full-page` | 官方研究页整页 | 700×16599（1x），仅用于确认版式，**废弃**：`sources/b-raw-research-z1.png` |
| 20:38 | `barking shot cropbox` | 13-research-hero.png、btest-top.png、btest-full2.png | 均为试验裁切（空白或错位），**废弃**，见回报"待删除文件" |
| 20:39 | `barking shot render`（headless Chrome） | 官方研究页 | **失败**：Chrome SIGTRAP（crashpad 报错），改用 opencli 视口截图 |
| 20:40–20:47 | opencli 视口截图（zoom=2，`--width 1400 --height H`） | 首屏、样本量段落、要点区、引言段落 | 成功：`b-raw-hero.png`、`b-raw-p14.png`、`b-raw-p15.png`、`b-raw-p17*.png`（p17/b/c/d 为定位试验，e 为采用版） |
| 20:47–21:05 | `barking shot cropbox` | 13-research-header.png、14-recruit-400-250.png、15-findings-aiuse.png、16-projects-14pct.png、17-intro-1208-960.png、13-research-date-authors2.png | 成功；其中 14-sample-400-250.png、14-findings-400-250.png、16-findings-projects.png、13-research-date-authors.png 为裁切错位或截断，**废弃** |
| 21:05–21:20 | `barking shot pdf`（144 dpi，poppler） | PDF 第 1、5、7、21、22、28、48、51、52、59、60、61 页 | 成功；采用第 1、7、21、22、48、51、59 页 |
| 21:20–21:35 | `barking shot cropbox` | 18-wp-title-page.png、19-wp-fig2-output.png、20-wp-table-s2.png、21-wp-flow-s16.png、22-wp-randomization.png、23-wp-intervention.png、24-wp-fig-s19-subscriptions.png | 成功 |

全部动作已自动记入 `b-shots-log.jsonl`。所有采用图逐张打开目视确认：文字清楚、范围正确、裁切边界落在文字行之间；PDF 表格与图均截全（表标题、全部行列、列头、表下脚注）。

说明：
- opencli 在 zoom=2 下 `--full-page` 捕获为空白，故全部官方页截图改为"滚动到目标元素 + 视口截图"，2 倍像素由 CSS zoom=2 实现（输出宽 1400 px）。
- 官方页右侧有无障碍悬浮按钮（粉色圆形图标），裁切时已尽量排除；`13-research-date-authors2.png` 右下角仍可见该按钮的一部分，不含任何抓取者信息。
- 页面为浅色底，无深色底截图。
- 未截取 X 等平台内容，本组无平台名与抓取者信息泄露风险。

## 3. 热度

| 北京时间 | 工具 | 查询 | 结果 |
|---|---|---|---|
| 20:42:43 | `barking heat` | HN "Anthropic coding agents social science"；Reddit "Anthropic coding agents social science RCT" | HN 返回空数组；Reddit 被重定向到 old.reddit.com 登录页（`errors` 记入 `b-heat.json`），未取得 |
| 22:15 | curl HN Algolia（`--max-time 60`） | "Anthropic coding agents social science"、"coding agents social scientists" | 未检索到 12 月 7 日 RCT 的 HN 帖子；仅 5 月基线帖 id=48308904（4 分 1 评论，2026-05-28 13:45 UTC） |

## 4. 检索（WebSearch，2026-12-08 21:20–22:20）

| 查询 | 结果 |
|---|---|
| Anthropic randomized controlled trial Claude Code social scientists 400 researchers productivity December 2026 | 命中官方页、IT之家/腾讯新闻、网易号"AI科技评论"、同花顺转载、ainewstoday.net |
| "Claude Code" researchers "more productive" Anthropic study social science trial news headline December 7 2026 | 未找到把本事件写成"提高科研产出"的标题 |

## 5. 失败与降级汇总

- `barking shot render`（headless Chrome）：SIGTRAP 崩溃，未重试第二次，直接改用 opencli。
- opencli zoom=2 整页截图：内容空白，改视口截图。
- Reddit 搜索：登录页拦截，记失败，未换代理或镜像。
- HN：本条无帖子，如实记"未取得"。
