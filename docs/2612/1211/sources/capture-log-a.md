# A 组抓取与截图日志（1211 期）

> 执行时间：2026-12-12 23:46–00:40 北京时间（UTC+8）。自动记录另见 `a-fetch-log.jsonl`、`a-shots-log.jsonl`、`a-heat.json`。本组只新增 `sources/a-*`、`sources/evidence-a.md`、`sources/capture-log-a.md` 与 `images/01-*.png`–`images/12b-*.png`。
> 图片：PDF 用 `barking shot pdf --dpi 144`（≈2 倍像素比，A4 页 1191×1685）；网页因本机 `barking shot page/render` 全线崩溃（见下），改用 `opencli browser` 截图（其中 PUC 条目表以 `zoom=2` 截取、等效 2 倍像素密度；财联社与 PUC 条目详情为 1 倍）。

## 网页、PDF 与 API 抓取记录

| 序号 | 北京时间 | URL | 工具 | 输出文件 | 结果/备注 |
|---|---|---|---|---|---|
| 1 | 12-12 23:46:40 | https://www.ercot.com/news/release/12102026-ercot-publishes-data | `barking fetch` | `a-a-ercot-release.html/.txt/.headers` | HTTP 200 ok（57,122 B，526 行）；含 234/155,555MW 与 252/166,798MW 的对比、474,000MW 队列背景、12-17 PUC 会议与 1 月恢复 Batch Zero |
| 2 | 12-12 23:46:40 | https://www.ercot.com/about/legal/data-center-impact-rfi | `barking fetch` | `a-a-ercot-rfi.html/.txt/.headers` | HTTP 200 ok（58,108 B）；301→`/about/legal/data-center-impact-report`；此页给出报告与封面信的 PDF 直链 |
| 3 | 12-12 23:46:57 | https://www.ercot.com/files/docs/2026/12/10/ERCOT-Data-Center-State-and-Community-Impact-Report-2026-.pdf | `barking fetch` | `a-ercot-report.pdf/.txt` | HTTP 200 ok（8,524,802 B）；**146 页**，5,559 行文本；CreationDate 2026-12-11 02:58:24 +08 |
| 4 | 12-12 23:46:57 | https://www.ercot.com/files/docs/2026/12/10/Cover-Letter-for-PUC-Filing-of-Data-Center-State-and-Community-Impact-Report.pdf | `barking fetch` | `a-ercot-cover.pdf/.txt` | HTTP 200 ok（226,959 B）；2 页，91 行；落款 12-10，签 Chad V. Seely |
| 5 | 12-12 23:47:09 | https://www.ercot.com/files/docs/2026/12/10/Batch_Zero_Verification_and_Audit_Report_2026-12-10-.pdf | `barking fetch` | `a-ercot-batchzero.pdf/.txt` | HTTP 200 ok（470,684 B）；**26 页**，1,264 行；表 1（第 7 页）含 18/11,237MW |
| 6 | 12-12 23:47:09 | https://interchange.puc.texas.gov/Project/59142 | `barking fetch` | — | **404 failed**（11,948 B）；该路由不存在 |
| 7 | 12-12 23:47:09 | https://www.puc.texas.gov/industry/projects/electric/59142/59142.aspx | `barking fetch` | — | **404 failed**（46,827 B）；旧版 PUC 站点已迁移到 Interchange |
| 8 | 12-12 23:47:09 | https://interchange.puc.texas.gov/search/filings/?UtilityType=Electric&ProjectNumber=59142 | `barking fetch` | `a-puc-search.html/.txt` | HTTP 200 但页面报 "Control number not found."：该项目号要用 `ControlNumber=` 参数 |
| 9 | 12-12 23:47:36 | https://interchange.puc.texas.gov/search/filings/?ProjectNumber=59142 | `barking fetch` | `a-puc-59142-filings.*` | HTTP 200，"No search criteria specified"——从 HTML 表单读出真实动作 `/search/search/`，其 302 到 `?ControlNumber=59142&ItemMatch=0&SortOrder=Ascending` |
| 10 | 12-12 23:48:01 | https://interchange.puc.texas.gov/search/filings/?ControlNumber=59142&ItemMatch=0&SortOrder=Ascending | `barking fetch` | `a-puc-59142-items.html/.txt` | HTTP 200 ok（69,914 B）；共 101 个条目；**Item 100 = Batch Zero 报告、Item 101 = 影响报告，均为 12/10/2026 由 ERCOT 提交（Item Type LTRS）** |
| 11 | 12-12 23:48:13 | https://interchange.puc.texas.gov/search/documents/?controlNumber=59142&itemNumber=101 | `barking fetch` | `a-puc-item-101.html/.txt` | HTTP 200 ok（12,582 B）；File Stamp 12/10/2026；3 个文档：ZIP、PDF 1–100 页、PDF 101–149 页 |
| 12 | 12-12 23:48:13 | https://interchange.puc.texas.gov/search/documents/?controlNumber=59142&itemNumber=100 | `barking fetch` | `a-puc-item-100.html/.txt` | HTTP 200 ok（12,207 B）；2 个文档：ZIP、PDF 1–69 页 |
| 13 | 12-12 23:48:21 | https://interchange.puc.texas.gov/Documents/59142_101_1708812.PDF | `barking fetch` | `a-puc-101-p1.pdf`（无 txt） | HTTP 200，87,455,252 B，100 页；**文本转换失败**（"无可提取文本，可能是扫描件"）；PDF 已存，供核对 PUC 版页数 |
| 14 | 12-12 23:48:21 | https://interchange.puc.texas.gov/Documents/59142_101_1708813.PDF | `barking fetch` | `a-puc-101-p2.pdf/.txt` | HTTP 200 ok（3,956,827 B）；49 页，2,487 行 |
| 15 | 12-12 23:48:21 | https://interchange.puc.texas.gov/Documents/59142_100_1708798.PDF | `barking fetch` | `a-puc-100-bz.pdf/.txt` | HTTP 200 ok（3,473,349 B）；**69 页**（ERCOT 站点同件仅 26 页），3,055 行；PUC 版含附件 |
| 16 | 12-12 23:50:10 | HN/Reddit 搜索（"ERCOT data center report" / "ERCOT data centers"） | `barking heat` | `a-heat.json` | HN **0 条**；Reddit **失败**（302 到 old.reddit.com/login，返回 HTML 非 JSON） |
| 17 | 12-12 23:50:2x | https://hn.algolia.com/api/v1/search?query=ERCOT | `curl` | `/tmp/hn-ercot.json`（未入库） | 第一次不带 UA 返回非 JSON；带 UA 后 200。前 20 条最高分帖为 2021/2023/2026-06 旧帖，**无 12-10/12-11 两报告相关帖** |
| 18 | 12-12 23:50:34 | https://www.techmeme.com/search?q=ERCOT | `barking fetch` | `a-techmeme-search.html/.txt` | HTTP 200 但只有检索说明（2,580 B），无结果条目；**Techmeme 收录时刻未能核实** |
| 19 | 12-12 23:50:49 | https://www.bloomberg.com/news/articles/2026-12-11/most-data-centers-planned-for-texas-don-t-yet-have-customers | `barking fetch` | `a-bloomberg-ercot.html/.txt` | HTTP 200（372,601 B）但正文被付费墙挡住，`a-bloomberg-ercot.txt` 只含标题与导航（307 行）。**不绕过付费墙**，仅作 L4 线索 |
| 20 | 12-12 23:50:49 | https://www.cls.cn/detail/2560305 | `barking fetch` | `a-cls-ercot.html/.txt` | HTTP 200 ok（23,806 B）；页面标注 "2026-12-12 01:48 星期六"、财联社 牛占林 |
| 21 | 12-12 23:50:49 | https://news.qq.com/rain/a/20261211A0GAPR00 | `barking fetch` | `a-qq-ercot-1.html/.txt` | HTTP 200 ok（139,217 B）；"2026-12-11 22:54 发布于上海 财联社"（彭博中文摘译版） |
| 22 | 12-12 23:50:49 | https://news.qq.com/rain/a/20261212A090UT00 | `barking fetch` | `a-qq-ercot-2.html/.txt` | HTTP 200 ok（104,438 B）；"2026-12-12 12:18 发布于北京 通信世界" |

## 截图工具故障与替代路径（重要）

- `barking shot page`（两次：PUC 列表 1200×7000 与 1100×3000、example.com 各一次）均报 **"Chrome 断开了调试连接"**；`barking shot render` 报 **`signal: 5 (SIGTRAP)`**（crashpad "small size 0"，Chrome 158.0.8127.109）。日志留在 `/var/folders/.../barking-shot/26121211-a/puc-items-chrome.log`。与 1210 期同一故障。
- 替代：`opencli browser --session a-shot` 打开页面 → `eval` 设 `documentElement.style.zoom` → `screenshot` → **`barking shot cropbox --from <png>`** 按像素框裁切，输出仍写入 `images/` 并记入 `a-shots-log.jsonl`。
  - PUC 条目表：`zoom=2` + 视口 2560 px 截取，文字约为 1 倍截图的 2 倍大小（等效 2 倍像素密度），但表格右侧"Filing Description"列在 2560 px 处被截断（见 10 号图的已知缺陷）。
  - 财联社与 PUC 条目详情：`zoom=1`，视口 1100 px，1 倍像素比（截图本身清晰，未放大）。
- PDF 一律用 `barking shot pdf --dpi 144`（A4 得 1191×1685，Letter 得 1224×1584），再用 `cropbox` 按文字层行框裁切，未猜像素。

## 当场截图记录（12 张，A 组编号 01–12）

| 文件 | 类别 | 来源 | 尺寸 | 说明 |
|---|---|---|---|---|
| `images/01-ercot-report-cover.png` | 官方 PDF 封面（深色底） | `a-ercot-report.pdf` 第 1 页 | 1190×1684 | 报告封面：ERCOT 标志、"Data Center State and Community Impact Report / 2026 / DECEMBER 10, 2026"、"in consultation with PUCT and TWDB"。深色背景，已在日志注明 |
| `images/02-report-power-177gw-full.png` | 官方 PDF | 同上第 4 页 | 1191×579 | "Importantly, the conclusions … have not been independently verified by ERCOT" 原句 + POWER 段（177.4GW vs 184.3GW vs 91.1GW＝2026-07-22）＋ 131GW/2028 年底通电 |
| `images/03-report-key-caveats-full.png` | 官方 PDF | 同上第 12 页 | 1110×548 | KEY CAVEATS 整节：未独立核实、"overstates what will connect"、"not an ERCOT load forecast"、17% N/A、59% 冷却题回收率作下限 |
| `images/04-report-f1-no-customer.png` | 官方 PDF | 同上第 121 页 | 1191×147 | F.1 段：286/429（67%）、61% 容量、39 部分、104 全部、35% vs 11% |
| `images/05-report-a3-25pct.png` | 官方 PDF（图表截全表头/单位/图例） | 同上第 98 页 | 1140×1270 | A.3 段 + FIGURE A.3.1（含 "Confirmed / Requested / Planned / Identified" 图例、$B 单位、合计 213.8 与 25%/8%/22%/45% 分段） |
| `images/06-batchzero-table1-full.png` | 官方 PDF 表格 | `a-ercot-batchzero.pdf` 第 7 页 | 1150×560 | TABLE 1 全表头（Pathway / Qualified / Qualified MW / Disqualified / Disqualified MW）与合计行 344–180,072–18–11,237 |
| `images/07-batchzero-deficiencies.png` | 官方 PDF | 同上第 8 页 | 1150×200 | 常见缺项整段（site control、长周期设备、与终端客户的约束性协议"如适用"、财务担保） |
| `images/08-cover-letter-puc-59142.png` | 官方 PDF | `a-ercot-cover.pdf` 第 1 页 | 1140×1095 | 日期 12-10、收件人（Gleeson 等 5 人）、"Re: PUC Project No. 59142…"、465/433/245/56,000 数据点 |
| `images/09-cover-letter-caveats.png` | 官方 PDF | 同上第 2 页 | 1140×250 | 三条要点：自报未核实、"不应解读为 ERCOT 预测"、"Totals are likely overstated…" |
| `images/10-puc-items-row3.png` | PUC 官方页（易删改） | `https://interchange.puc.texas.gov/search/filings/?ControlNumber=59142&ItemMatch=0&SortOrder=Ascending` | 2180×365 | Item 98–101 四行：Item 100/101 均为 12/10/2026、ERCOT，描述分别为 BATCH ZERO… 与 DATA CENTER STATE AND COMMUNITY IMPACT…。**已知缺陷**：右侧 Filing Description 列在视口边缘被截断，Item Type 列亦未入框；完整字段以 11 号图为准 |
| `images/11-puc-item-101.png` | PUC 官方页（易删改） | `https://interchange.puc.texas.gov/search/documents/?controlNumber=59142&itemNumber=101` | 954×410 | Case 59142-101、File Stamp 12/10/2026、Filing Party ERCOT、Case Style、3 个文档及页范围（1–100 / 101–149 / ZIP） |
| `images/12b-cls-claim.png` | 中文媒体（易删改） | `https://www.cls.cn/detail/2560305` | 1010×1290 | 财联社稿：标题、"2026-12-12 01:48 星期六"、286/67%、"由开发商自行申报，尚未经过独立核实"，以及夸大原句"此次审核涉及土地控制权、长期交付设备采购、财务担保以及项目开发进度…"。右侧含站点推荐栏（新闻标题，无个人信息） |

- 深色底页面：仅 01（报告封面），其余为浅色。
- 12 张为 A 组约定上限（01–12），未超。
- 作废/待删：见文末清单（02 的原版不含 "Importantly" 句、10 号图有 4 个中间版本、03/06 各 1 个裁掉末字的版本、12 号 1 个右侧被裁的版本）。
- 采用清单：`01-ercot-report-cover.png`、`02-report-power-177gw-full.png`、`03-report-key-caveats-full.png`、`04-report-f1-no-customer.png`、`05-report-a3-25pct.png`、`06-batchzero-table1-full.png`、`07-batchzero-deficiencies.png`、`08-cover-letter-puc-59142.png`、`09-cover-letter-caveats.png`、`10-puc-items-row3.png`、`11-puc-item-101.png`、`12b-cls-claim.png`。

## 失败与未完成

1. **Bloomberg 正文**：付费墙，仅存标题与导航；"late on Thursday" 与 286/67% 一句来自检索摘要，未直读全文，故 A6 记 L4 部分支持。
2. **Techmeme**：检索页无结果内容，收录时刻与"顶部"位置均未核实。
3. **HN/Reddit 热度**：HN 无相关帖（Algolia 复核）；Reddit 302 到登录墙，`barking heat` 记 1 个失败请求。
4. **PUC Item 101 前半（1–100 页）**：87MB 扫描件无文本层，`barking fetch` 报转换失败；页数（100）与元数据已核，文字核对改用 ERCOT 站点的同内容 PDF（146 页）。
5. **PUC 页面截图**：`barking shot page/render` 因本机 Chrome SIGTRAP 不可用；改用 opencli，导致 10 号图右侧列被截断、部分图为 1 倍像素比。
6. **个别说法只能在报告内互证**：如"177.4GW 是申请容量而非并网容量"依赖第 12 页定义；"108GW"无原文数字，只能标为折算值。

## 待删除文件（本组自建，供主执行方清理）

- `images/02-report-power-177gw.png`（未含第 4 页 "Importantly…" 原句，由 `02-report-power-177gw-full.png` 取代）
- `sources/a-a-ercot-release.*`、`sources/a-a-ercot-rfi.*`（清单名重复组前缀导致的重复存档，正文与 `a-ercot-release.*`/`a-ercot-rfi.*` 相同）
- `images/03-report-key-caveats.png`（末字 "bound." 被裁）
- `images/06-batchzero-table1.png`（顶部压到上一节标题）
- `images/10-puc-items-list.png`（stack 拼接错位，蓝条重叠）
- `images/10-puc-items-row.png`、`images/10-puc-items-row2.png`、`images/10-puc-items-row3.png`（前两版范围错位；row3 为当前采用版）
- `images/12-cls-claim.png`（右侧被裁，采用 `12b-cls-claim.png`）
