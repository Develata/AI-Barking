# B 组抓取与截图日志（1210 期）

> 执行时间：2026-12-12 01:32–02:05 北京时间（UTC+8）。工具：`barking fetch`、`barking shot`、`barking heat`、`barking sheet`、`curl`、`opencli twitter search`。逐条机器日志另见 `b-fetch-log.jsonl`、`b-shots-log.jsonl`、`b-heat.json`。

## 一、网页与 PDF 抓取

| 时间（北京） | URL | 工具 | 输出文件 | 结果 / 备注 |
|---|---|---|---|---|
| 01:32:09 | `https://arxiv.org/abs/2612.05657` | `barking fetch` | `b-arxiv-abs.html` / `.headers` / `.txt` | 成功（HTTP 200，42,993 B，234 行）；v1 提交 2026-12-03 13:15:15 UTC |
| 01:32:28 | `https://arxiv.org/pdf/2612.05657` | `barking fetch` | `b-arxiv-pdf.pdf` / `.headers` / `.txt` | 成功（HTTP 200，1,352,949 B，60 页，`pdftotext -enc UTF-8 -layout` 转 3,965 行） |
| 01:38:12 | `https://openrouter.ai/blog/insights/what-is-an-agent-harness` | `barking fetch` | `b-openrouter-harness.html` / `.txt` | 成功（HTTP 200，91,391 B，408 行） |
| 01:38:13 | `https://github.com/MiniMax-AI/minimax-code` | `barking fetch` | `b-minimax-repo.html` / `.txt` | 成功（HTTP 200，457,728 B，958 行）；据 README 找到报告 arXiv 号 2612.13801 与 MIT 许可 |
| 01:38:22 | `https://arxiv.org/abs/2612.13801` | `barking fetch` | `b-minimax-abs.html` / `.txt` | 成功（HTTP 200，46,806 B，235 行）；2026-12-08 提交，53 页 26 图 |
| 01:38:24 | `https://arxiv.org/pdf/2612.13801` | `barking fetch` | `b-minimax-pdf.pdf` / `.txt` | 成功（HTTP 200，1,297,577 B，53 页，3,300 行）；`pdfinfo` 报两处字典语法警告，不影响页数与转文本 |
| 01:39:10 | `https://harnesstax.github.io/` | `barking fetch` | `b-harnesstax-site.html` / `.txt` | 成功（HTTP 200，110,982 B，19 行，前端壳页，链接以纯文本旁路读出） |
| 01:39:10 | `https://news.ycombinator.com/item?id=49733726` | `barking fetch` | `b-hn-49733726.html` / `.txt` | 成功（HTTP 200，140,306 B，616 行；233 分 / 99 评） |
| 01:39:11 | `https://arena.ai/blog/coding-agents-harness-tax` | `barking fetch` | `b-arena-blog.html` / `.txt` | 成功（HTTP 200，1,962,466 B，461 行）；页面标 Published 16 Sept 2026 / Last updated 18 Sept 2026 |
| 01:41:27 | `https://agihunt.info/papers/2612.05657` | `barking fetch` | `b-cn-agihunt.html` / `.txt` | 成功（HTTP 200，16,103 B，99 行） |
| 01:41:27 | `https://www.163.com/dy/article/LDNRRM110511AQHO.html` | `barking fetch` | `b-cn-163-harness.html` / `.txt` | 成功（HTTP 200，208,611 B，1,337 行；机器之心，2026-12-09 19:05:04） |
| 01:41:27 | `https://m.mozhenzhen.com/en/news/coding-agent-harness-tax-cost-20261211` | `barking fetch` | `b-cn-mozhenzhen.html` / `.txt` | 成功（HTTP 200，191,534 B，253 行） |
| 01:41:27 | `https://cloud.tencent.com.cn/developer/article/2807025` | `barking fetch` | `b-cn-tencentcloud.html` / `.txt` | 成功（HTTP 200，144,418 B，633 行；只作中文侧误读线索，未据此断言） |

## 二、热度

| 时间（北京） | 查询 | 工具 | 结果 |
|---|---|---|---|
| 01:38:42 | HN `HarnessTax`、HN `2612.05657`、Reddit `HarnessTax` | `barking heat` | HN 近 7 天 0 命中（两条 2612.0565x 是无关论文）；Reddit **失败**：重定向至 `old.reddit.com/login/?reason=lor2...`，返回 HTML 非 JSON，按规则不绕过 |
| 01:39:01 | HN Algolia `HarnessTax`（全时段） | `curl` | 成功，落盘 `b-hn-harnesstax.json`：主帖 49733726（233 分 / 99 评 / 2026-09-16T22:10:13Z，指向项目页）；另两条 10 月旧帖指向 Arena 博客（2 分、1 分） |

## 三、当场截图（B 组编号 13–18，共 6 张，全部「官方图表/官方表格」）

PDF 渲页用 `barking shot pdf`（poppler，144 dpi，页面 1224 px 宽），再按文字层锚点/像素框裁到 `images/`；文字层在 `sources/text-layer/<输出名>.tsv`。均为浅色底、宽度 ≤1400 px。

| 文件 | 类别 | 来源 | 尺寸 | 说明 |
|---|---|---|---|---|
| `images/13-fig2-pareto.png` | 官方图表 | `b-arxiv-pdf.pdf` p.2（Figure 2） | 1224×722 | 四基准成本-成功率散点 + 帕累托前沿，含图例（8 模型、3 harness）、`Fable 5: 2.0× cost` 与 `GPT-5.6 Luna: 5.1× cost` 两个箭头标注、以及图注全文 |
| `images/14-table13-all.png` | 官方图表（表） | p.25（Table 13） | 1150×702 | 全部 8 模型 × 3 对 harness × 4 基准的成本比与成功率差；粗体=统计可检测；含表注（比值定义、样本 61–63/63 与 63–70/70） |
| `images/15-table4-budget.png` | 官方图表（表） | p.17（Table 4） | 1224×452 | 各基准 runs、录制成本、逐调用记录；`Section 3 ... 7,092` 与 `All runs 11,887` 两行同框 |
| `images/16-table1-runs-tbl.png` | 官方图表（表） | p.4（Table 1） | 562×225 | 运行设置：`30 × 3`/`63 × 1`/`70 × 1`、模型数、effort、任务范围；表注含 `7,092 runs in all` |
| `images/17-table41-prices.png` | 官方图表（表） | p.60（Table 41） | 1080×267 | 固定单价表（USD / 百万 token，含 requested model ID）与表注「Luna 输入价是 Fable 5 的五十分之一」 |
| `images/18-table10-counts.png` | 官方图表（表） | p.24（Table 10） | 1135×290 | 分基准计数：24/24/24/18 项比较、成功率 differ 1/0/1/1（Holm 后全 0）、equivalent 15/11/10/6、成本 differ 16/16、16/9、19/12、12/10、中位比 1.44/1.33/1.52/1.41 |

未当场截、在 evidence 表标「后补」的行（B6.1–B6.4）：Pi 撞 30 MB 上限的正文段（p.8）与 Appendix E.3 / Table 36；摘句已逐字记在 evidence 表，配图时按摘句定位。

## 四、失败的抓取与工具问题

| 时间（北京） | 目标 | 工具 | 失败原因 | 处理 |
|---|---|---|---|---|
| 01:38:42 | Reddit `HarnessTax` 搜索 | `barking heat` | 被重定向到 `old.reddit.com/login/?reason=lor2`（需登录），返回 HTML 而非 JSON | 如实记失败，不绕过登录；B8.2 记「未找到一手来源」 |
| 01:41 前后 | 五张裁图拼联系表 | `barking sheet` | `渲染联系表失败`（HTML 留在临时目录，headless 渲染未产出 PNG） | 改为逐张 `Read` 目视核对（13/14/15/16/17/18 均已看过，文字清楚、范围完整、无浮层遮挡） |
| 01:42 前后 | X 搜索 `HarnessTax` | `opencli twitter search` | `HTTP 429: SearchTimeline fetch failed — rate-limited by Twitter (session quota)` | 记失败，不重试；英文侧只用已存档的 HN 与官方博客 |

## 五、未采用 / 需注意

- `https://github.com/MiniMax-AI/minimax-code` 的 README 摘要只作线索；55%–77% 等数字一律取自 arXiv 2612.13801 原文。
- 腾讯云开发者社区一篇（`b-cn-tencentcloud.txt`）为二手解读，其中「省 74 万」等推算未采用。
- 论文 PDF 的 `pdftotext` 文本在双栏处有跨栏拼接（如 Figure 1 与正文混排），所有摘句均按语义完整句核对过原文页图。
