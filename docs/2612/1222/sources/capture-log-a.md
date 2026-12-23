# 1222 期取证抓取记录（A 组：OpenAI 安全案例更新）

- **时间口径**：未特别说明均为北京时间（UTC+8）。取证由主执行方直接完成（未派子代理）。
- **工具**：`tools/barking/target/release/barking fetch|shot`（本机 Chrome 需 `BARKING_CHROME=/tmp/chrome-nosandbox` 包装脚本加 `--no-sandbox`，因 barking 的 cdp 启动方式在本机会报 sandbox 初始化失败）；公开页直接抓取，未登录、未绕过任何质询。
- **机器日志**：`a-list.tsv`、`a-fetch-log.jsonl`、`a-shots-log.jsonl`；文字层 `text-layer/openai-pauses-raw.tsv`、`openai-agents-raw.tsv`。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 | 结果与备注 |
|---|---|---|---|---|---|---|
| `a-openai-safety-cases` | https://openai.com/index/openai-safety-cases-update/ | 2026-12-24 01:49:12 | 200 | 416,533 | 19,686 B / 304 行 | ok；页面含全部正文（L37 日期、L60、L74、L96、L100、L130、L132 等） |

派生 `a-openai-reflow.html`（3,349 B，非抓取所得）：从 `a-openai-safety-cases.txt` 逐字抽四段（L130 两段、L96、L100）加页脚“openai.com/index/openai-safety-cases-update/ · 原文存档本地重排渲染（2026-12-24）”，仅用于本地截图。

## 二、截图（`barking shot`）

| 动作 | 名称 | 说明 | 结果 |
|---|---|---|---|
| page | `openai-test` | 直接截在线页（900 CSS px，DPR 2，1800×3200） | 在线页脚本壳，文字层 words=0、blocks=1，弃用 |
| page/blocks | `openai-local` | 本地打开 `a-openai-safety-cases.html` | 样式被剥离、排版朴素（59 块），弃用 |
| page/blocks | `openai-reflow` | 本地重排稿 `a-openai-reflow.html`（900 CSS px，DPR 2，1800×4800） | 10 块，命中 |
| block `7-9` | `openai-reflow` → `images/openai-pauses-raw.png` | 盒 [188,1352,1609,2202] | 1421×850 |
| block `3-5` | `openai-reflow` → `images/openai-agents-raw.png` | 盒 [188,248,1610,1169] | 1422×921 |

## 三、缺口

- OpenAI 页内“安全案例审批时长”图表为位图，派生文本未含 7%/21 天等数字，未采用。
- 删节版 IM2 安全案例 PDF（cdn.openai.com）未下载逐页核对，正文未写。
