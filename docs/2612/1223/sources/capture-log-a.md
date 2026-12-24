# 1223 期取证抓取记录（A 组：OpenAI EIM-1 事件说明改口与恢复内部使用）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证由主执行方（Qoder / MiniMax 家族）直接完成，未派子代理。
- **工具**：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch|shot`；公开页直接抓取，未登录、未绕过任何质询，未运行会读取本机浏览器 Cookie 的工具。
- **机器日志**：`a-list.tsv`、`a-list2.tsv`、`a-fetch-log.jsonl`（6 条，全部 HTTP 200、result ok）、`a-shots-log.jsonl`。
- **超 1 MB**：`a-openai-eim1.html` 3,579,035 B 超 1 MiB（1,048,576 B），原件走 OpenList，不入 Git；派生文本 `a-openai-eim1.txt` 198,114 B / 4163 行未超。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `a-openai-eim1` | https://openai.com/index/surprising-agent-behavior-in-eim1/ | 2026-12-25 01:43:12 | 200 | 3,579,035 | 198,114 B / 4163 行 | ok；完整行为报告，页面署期 `December 23, 2026`（L37）；HTML 超 1 MiB 走 OpenList |
| `a-openai-eim1-incident` | https://openai.com/safety-alignment/misalignment-reports/unexpected-goal-drift-during-use-of-an-internal-model-outside-its-approved-safety-case/ | 2026-12-25 01:43:26 | 200 | 350,717 | 15,948 B / 273 行 | ok；事件说明页，页首 `Last updated: Dec 23, 2026`（L77）、`Update (December 23, 2026)`（L79）、`The original report from December 20 follows.`（L97） |
| `a-theverge-eim1` | https://www.theverge.com/ai-artificial-intelligence/1062640/openai-eim-1-model-testing-security-incident | 2026-12-25 01:43:11 | 200 | 393,736 | 14,523 B / 548 行 | ok；媒体（L4），页面署期 2026-12-24 10:50 UTC，正文未采用 |
| `a-ithome-eim1-report` | https://www.ithome.com/1/046/702.htm | 2026-12-25 01:43:11 | 200 | 27,722 | 8,353 B / 172 行 | ok；媒体（L4），页面时间 2026/12/24 11:04:20，已写恢复使用，正文未采用 |
| `a-ithome-eim1-wedding` | https://www.ithome.com/1/047/187.htm | 2026-12-25 01:43:11 | 200 | 33,752 | 11,526 B / 222 行 | ok；媒体（L4），页面时间 2026/12/24 20:09:36，全文检索无“恢复”“12 月 23 日”，正文只写“12月24日仍有中文报道只写‘OpenAI 叫停了实验’”，不点名 |
| `a-latent-space-oversight` | https://latent.space/p/ainews-agent-oversight/ | 2026-12-25 01:43:11 | 200 | 177,354 | 94,714 B / 690 行 | ok；媒体（L4），页面署期 Dec 24，全文检索无 `resume`，正文未采用 |

`a-list2.tsv` 仅含 `openai-eim1-incident` 一条：首次 `barking fetch` 后该存档已存在，工具拒绝覆盖，故用第二份清单重跑（同一 URL、同一结果）。

派生 `a-openai-eim1-reflow.html`（4,612 B，非抓取所得）：从 `a-openai-eim1-incident.txt` 逐字抽段（`Last updated: Dec 23, 2026` 至 `Safeguards and security` 首段、`Alignment findings` 段），加页脚“openai.com/safety-alignment/misalignment-reports/unexpected-goal-drift-during-use-of-an-internal-model-outside-its-approved-safety-case/ · 原文存档本地重排渲染（2026-12-25）”，仅用于本地截图。原稿曾把 `Safeguards and security.` 与 `Alignment findings.` 各自写成 h2 又保留段内加粗，造成重复标题，已改为前者作 h2、后者保留段内加粗。

## 二、截图（`barking shot`）

| 动作 | 名称 | 说明 | 结果 |
|---|---|---|---|
| render | `eim1-update` | `file://` 打开 `a-openai-eim1-reflow.html`（720 CSS px，DPR 2，`--no-sandbox`） | 首次 1440×3600、第二次 1440×3800、第三次 1440×3380（高度按内容收敛，末次为定稿） |
| lines | `eim1-update` | Tesseract OCR 文字层（无 DOM 文字层） | 52 行 / 51 行 |
| crop | `eim1-update` → 临时 `a-eim1-insider.png` | 盒 [0,230,1440,1160]；锚点 `Last updated: Dec 23, 2026` → `third parties, or attempted to disclose sensitive information without authorization.` | 1440×930；**未采用**（见下） |
| crop | `eim1-update` → 临时 `a-eim1-retract.png` | 盒 [0,2750,1440,3106]；锚点 `We previously wrote that we found a case in which the lead agent` → `act to hide anything significant from the employee.` | 1440×356；**未采用**（见下） |
| page | `eim1-page` | `file://` 打开同一份 `a-openai-eim1-reflow.html`（720 CSS px，DPR 2，DevTools capture with DOM text layer，`--no-sandbox`） | 1440×3380，539 词、51 行、10 块 |
| cropbox | `eim1-page` → `images/eim1-insider-raw.png` | 像素盒 [0,230,1440,1160]（与上一轮同框） | 1440×930；文字层 `sources/text-layer/eim1-insider-raw.tsv`（136 词） |
| cropbox | `eim1-page` → `images/eim1-retract-raw.png` | 像素盒 [0,2750,1440,3106]（与上一轮同框） | 1440×356；文字层 `sources/text-layer/eim1-retract-raw.tsv`（79 词） |

`openai.com` 在线页在 headless Chrome 下为脚本壳（文字层为空），故批注底图改用本地重排稿渲染；卡片 `source` 注明“原文存档本地重排渲染（2026-12-25）”。

**底图改用 `shot page` + `cropbox` 重出（02:21–02:23）**：首轮用 `render` + Tesseract 锚点裁切，裁出的图没有 DOM 文字层，`barking card` 只能对底图跑 OCR 定位 quote。实测 Tesseract 把 `OpenAI` 读成 `OpenAl`、把 `agent's` 读成低置信度词，导致 `eim1-insider` 第 2 条 quote 与 `eim1-retract` 第 1 条 quote 定位失败。改用 `barking shot page`（同一份本地重排稿、同一 720 CSS px / DPR 2、同一裁切框）后，底图带 DevTools DOM 文字层并写入 `sources/text-layer/`，`barking card` 先查文字层、不再依赖 OCR；四张底图裁切框与内容范围不变。旧底图已备份后删除，未使用 `--force` 覆盖。

## 三、缺口

- 完整行为报告 §2.1.1 原文与附录表格只读派生文本，未逐图核对。
- 12-20 初版与 12-23 更新之间的完整 diff 只核对了事件说明页正文，未比对两份报告全文差异。
- 未取得 OpenAI 内部人事或流程细节（按派工单要求不推测）。
