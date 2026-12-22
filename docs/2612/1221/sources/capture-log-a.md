# 1221 期取证抓取记录（A 组：AI IDE 零点击 RCE 与厂商修补状态）

- **时间口径**：本日志所有未特别说明的时刻均为**北京时间（UTC+8，本机时区）**。网页原始 `datePublished` / `article:published_time` / API `published_at`（UTC 或原时区）与对应北京时间换算已写入 `evidence-a.md` 各条表格的“单位、分母、条件与时区”列。
- **工具**：统一使用绝对路径已编译二进制 `/Users/develata/gitclone/AI-Barking/tools/barking/target/release/barking`（记作 `$B`），未使用 `cargo run`；公开 API / 静态原图用匿名 `curl -sS`（不携带 Cookie、不登录）；辅助核对用 `WebSearch`。
- **原始机器日志与索引**：
  - `sources/a-list.tsv`：26 行 `name<TAB>url`（逐批追加汇总后的完整目标清单）。
  - `sources/a-fetch-log.jsonl`：26 条 `barking fetch` 结构化结果（含 `time_bj`、`status`、`bytes`、`sha256`、`outputs`、`result`、`reason`）。
  - `sources/a-heat.json`：`barking heat` 原始输出（`fetched_bj` = `2026-12-23T00:49:47+08:00`）。
  - `sources/a-shots-log.jsonl`：`barking shot` 截图与裁切记录（含块号、坐标框、像素尺寸、时间）。
  - `sources/a-digest.md`：已用 `$B digest docs/2612/1221 a "CVE-2026-70094;GHSA-3grj-pfwj-fffm" "1.145.3;Restricted Mode;Workspace Trust" "Cursor;Grok Build;Anysphere" "Kiro" --brief` 刷新至最新（**22 份 `.txt` 文本、4 组关键词、累计命中 409 行、索引 16,986 B**；在补抓 `huawei-cve-blog` 后重新刷新过一次 4 组索引）。
  - `sources/text-layer/<底图名>.tsv`：5 张底图各自的 DOM 文本图层（供后续 `barking card` 免 OCR 定位 `quote` / `underline`）。
- **合规与边界声明**：全程只采集公开网页与匿名公开 API；**未登录、未读取本机浏览器 Cookie、未使用 opencli 个人浏览器会话、未绕过 Cloudflare/CAPTCHA 或任何交互质询、未绕过 JS 付费/渲染墙**。安全规范方面：**只读取了第三方 PoC 仓库的公开元数据 JSON，从未下载、克隆、查看或运行其 PoC 代码、README 或压缩包**，也未下载演示 `.mov` 视频。未执行任何 `git add/commit/push/checkout/clean` 命令，未改动 B/C 组文件、`offsite.tsv`（共享文件留给主执行方统一处理）、正文或 `cards.toml`。

---

## 一、文本与网页抓取（`barking fetch`，共 26 个目标）

调用方式：`$B fetch docs/2612/1221 a docs/2612/1221/sources/a-list.tsv --digest ...`（第 1 批 1 条）以及将增量 TSV 通过标准输入管道传入 `$B fetch docs/2612/1221 a -`（后续各批，并同步追加到 `a-list.tsv`；未使用 `--force`，未覆盖已有同名项）。时间范围为 **2026-12-23 00:49:31 至 00:58:14 北京时间**。

汇总：**22 条 `ok`（HTTP 200，均生成 `.html`、`.headers`、派生 `.txt`）**、**3 条 `blocked`**（均 HTTP 200 但正文过短为 JS 空壳，只生成 `.html` 与 `.headers`、无 `.txt`）、**1 条 `failed`**（HTTP 404，只生成 `.html` 与 `.headers`、无 `.txt`）。严格遵守规范，未对 blocked/failed 项做反爬绕过或强制交互渲染。

### 1.1 成功条目（22 条 `ok`）

| 存档名（前缀 `a-`） | 目标 URL（原清单 URL） | 抓取北京时间 | HTTP | HTML 字节数 | `.txt` 字节数 / 行数 | 完整性与用途备注 |
|---|---|---|---|---|---|---|
| `pluto-rce` | `https://pluto.security/blog/ai-ides-zero-click-rce/` | 2026-12-23 00:49:31 | 200 | 80,367 | 12,286 B / 272 行 | **完整正文**。核心 L3 一手报告（Pluto Security，Timor Halabi / Shaked Becher），`datePublished` 2026-12-21T14:37:22+00:00。 |
| `vscode-1-145` | `https://code.visualstudio.com/updates/v1_145` | 00:50:15 | 200 | 107,739 | 31,843 B / 799 行 | **完整官方更新日志页**。L213 含 1.145.3 安全更新说明。meta 的 `datePublished` 为模板日期，不作发布时间依据。 |
| `vscode-workspace-trust` | `https://code.visualstudio.com/docs/editor/workspace-trust` | 00:50:17 | 200 | 180,098 | 42,535 B / 1,451 行 | **完整官方文档**。最终 URL 重定向为 `https://code.visualstudio.com/docs/editing/workspaces/workspace-trust`。Restricted Mode 说明与适用边界。 |
| `gh-vscode-issue-347423` | `https://github.com/microsoft/vscode/issues/347423` | 00:50:15 | 200 | 206,780 | 9,506 B / 330 行 | **完整公开 Issue 页**。L187 起为正文，`connor4312` 11 月 10 日创建并关闭，milestone `1.145.3`。 |
| `vscode-v1-145-3-tag` | `https://github.com/microsoft/vscode/releases/tag/1.145.3` | 00:50:15 | 200 | 156,784 | 6,673 B / 308 行 | **完整公开 Release 页**（精确发布时间另由 GitHub API JSON 补足）。 |
| `hn-item-50997945` | `https://news.ycombinator.com/item?id=50997945` | 00:50:16 | 200 | 12,813 | 4,523 B / 62 行 | **完整 HN 讨论页**（68 points、6 条评论全文均落 `.txt`）。注：工具日志的 `final_url` 字段省略了 query string（记为 `.../item`），但页面内容确为 `id=50997945`（HTML `title=` 属性含精确 UTC 时间）。 |
| `cn-sina-kuaikeji` | `https://finance.sina.com.cn/tech/roll/2026-12-22/doc-inkeypiy2613831.shtml` | 00:50:16 | 200 | 110,506 | 11,085 B / 248 行 | **完整正文**。快科技稿件新浪科技页（L65–L96 正文），`article:published_time` 10:49:46+08:00、`bytedance:published_time` 10:41:29+08:00。 |
| `cn-163-itleak` | `https://m.163.com/dy/article/LEOGJJPS05527PMU.html` | 00:50:16 | 200 | 64,038 | 5,837 B / 187 行 | **完整正文**。IT时代网（L27–L31 正文），`datePublished` 2026-12-22T11:20:17+08:00。 |
| `ghsa-vscode-70094` | `https://github.com/microsoft/vscode/security/advisories/GHSA-3grj-pfwj-fffm` | 00:50:33 | 200 | 144,126 | 8,625 B / 350 行 | **完整官方安全公告页**（L198–L230 Summary/Details/Patches/Workarounds，L242–244 High 7.7，L314 CVSS 向量，L318 CVE 编号）。注意路径是仓库作用域 `/security/advisories/...`。 |
| `antigravity-changelog` | `https://antigravity.google/docs/changelog` | 00:50:44 | 200 | 763,503 | 164,769 B / 4,952 行 | **完整官方 changelog**（最终 URL `https://antigravity.google:443/docs/changelog/`）。注意同页含多个产品线栏目（App / Hub / Antigravity IDE），Antigravity IDE 专属条目在 L4519–L4555。 |
| `antigravity-releases` | `https://antigravity.google/releases` | 00:50:44 | 200 | 185,646 | 7,321 B / 173 行 | HTTP 200 但为前端动态列表壳（最终 URL `/releases/`），`.txt` 只有导航与下载说明框架，具体版本发布日期以 `antigravity-changelog`（同站官方文档）为准。 |
| `cn-163-kuaikeji` | `https://m.163.com/dy/article/LEOFOO9S0511CPVM.html` | 00:50:42 | 200 | 67,627 | 7,385 B / 199 行 | **完整正文**。网易转载快科技稿，`datePublished` 2026-12-22T11:05:37+08:00（与新浪版内容同源，作交叉核对）。 |
| `grok-cursor-rename` | `https://grok.com/news/cursor-is-now-grok-build` | 00:50:57 | 200 | 277,693 | 9,807 B / 310 行 | **完整官方公告**。`Cursor becomes the Grok Build desktop app` 原句在 L31；JSON-LD `datePublished: 2026-11-30T00:00:00Z`。 |
| `cursor-changelog` | `https://cursor.com/changelog` | 00:50:57 | 200 | 133,318 | 13,882 B / 337 行 | **完整页面**。L3–L4 横幅 `Cursor is now Grok Build → [https://grok.com/product/build]` 为 cursor.com 官方域名再次佐证改名。 |
| `positron-releases-page` | `https://positron.posit.co/release-notes.html` | 00:50:56 | 200 | 71,023 | 35,340 B / 423 行 | **完整官方发布说明页**。L62 `The current release of Positron is 2026.12.0-353.`（旧版本 `2026.11.1-4` 不在当前页正文内，另由 GitHub Releases API 核实其发布日期）。 |
| `grok-build-changelog` | `https://grok.com/product/build/changelog` | 00:51:22 | 200 | 549,265 | 61,818 B / 1,042 行 | **完整官方 changelog**。页头 `Updated Dec 20, 2026`；含多个标签页内容，Desktop 3.35 在 L422–424、Desktop 3.34 在 L540–542。 |
| `devin-changelog` | `https://docs.devin.ai/desktop/changelog` | 00:51:22 | 200 | **1,042,906**（HTML 原件 >1,000,000 B，<1 MiB） | **676,651 B** / 3,309 行（`.txt` 未超 1 MB） | **完整官方 changelog**（Devin Desktop / Windsurf 全版本说明）。`v3.18.2` L440–441，`v3.17.19` L557–558，`v3.17.16` L574–575 及 L615 Workspace Trust 说明，L941/L952 `v3.12.32` 底座 VS Code 1.141.2。L3309 为页面内嵌序列化 JSON 长行（未作摘句行）。 |
| `kiro-changelog` | `https://kiro.dev/changelog/` | 00:51:22 | 200 | 345,972 | 18,661 B / 384 行 | **完整官方 changelog 聚合页**（混合列出 IDE / CLI / Extensions 条目）。L134–135 `1.7.54IDE`（Dec 17），L194–195 `1.7.43IDE`（Dec 15）；1.7.25 详情见单篇页。 |
| `antigravity-ide-2-10-0` | `https://antigravity.google/releases?tab=ide&version=2.10.0` | 00:51:44 | 200 | 185,646 | 7,321 B / 173 行 | **部分不完整（查询参数丢失）**：重定向到 `https://antigravity.google:443/releases/`（`?tab=ide&version=2.10.0` 被丢弃），与 `antigravity-releases` 字节完全相同（sha256 相同）。官方 IDE 版本日期已用 `a-antigravity-changelog.txt` 补齐。 |
| `kiro-ide-1-7-25` | `https://kiro.dev/changelog/ide/1-7-25/` | 00:51:43 | 200 | 145,502 | 2,996 B / 144 行 | **完整单版本官方说明**。L7 `December 11, 2026`、L10 `1.7.25`、L12 更新摘要（无 70094/修复组件字样）。 |
| `kiro-ide-1-7-54` | `https://kiro.dev/changelog/ide/1-7-54/` | 00:51:43 | 200 | 133,790 | 2,346 B / 137 行 | **完整单版本官方说明**。L7 `December 17, 2026`、L10 `1.7.54`、L12 更新摘要。 |
| `huawei-cve-blog` | `https://bbs.huaweicloud.com/blogs/527508` | 00:58:14 | 200 | 61,005 | 14,831 B / 516 行 | **完整公开社区博客正文**（L5 线索级，用户 `yd_54922183`，2026/11/12 10:42:05 发表）。证明上游漏洞在 11-12 已有公开技术解读及当时 PoC/攻击核验情况；作者代码示意段非微软真实漏洞代码。 |

### 1.2 受阻与失败条目（4 条，未绕过，留档原因）

| 存档名（前缀 `a-`） | 目标 URL | 抓取北京时间 | HTTP | 结果（`result`） | 失败/受阻原因与本地遗留文件 | 缺口补足方式 |
|---|---|---|---|---|---|---|
| `msrc-70094` | `https://msrc.microsoft.com/update-guide/vulnerability/CVE-2026-70094` | 2026-12-23 00:50:14 | 200 | `blocked` | 正文过短（51 个非空白字符），React SPA 空壳；`a-msrc-70094.html` 2,717 B，无 `.txt`。HTTP 200 记录在 `a-msrc-70094.headers`。 | WebSearch 返回该官方 URL 的摘要（`最高严重性 重要`、`影响 远程执行代码`、`CWE-426` 等）+ L1 GHSA 页/API 与 CVE.org CNA JSON 完整交叉核实；`evidence-a.md` 中 MSRC 单列行标 `部分支持`。 |
| `nvd-70094` | `https://nvd.nist.gov/vuln/detail/CVE-2026-70094` | 00:50:16 | 200（重定向至 `.../cve-2026-70094`） | `blocked` | 正文过短（8 个非空白字符），JS 渲染空壳；`a-nvd-70094.html` 2,629 B，无 `.txt`。 | 用官方 CNA 一手数据源 MITRE CVE.org 公开 API（`a-cveorg-70094.json`）完整替代（含 CVSS、CWE、日期、CISA ADP）。 |
| `toutiao-pluto-cn` | `https://m.toutiao.com/article/7721932059786150409/` | 00:50:42 | 200（最终 URL `https://www.toutiao.com/article/7721932059786150409/`） | `blocked` | 正文过短（0 个非空白字符），JS 空壳；`a-toutiao-pluto-cn.html` 72,914 B，无 `.txt`。 | 仅保留 WebSearch 摘要中的片段作为线索（在 `evidence-a.md` 中明确注明未落本地 `.txt`、未核全文、不作 ✅ 事实源）。 |
| `ghsa-global-70094` | `https://github.com/advisories/GHSA-3grj-pfwj-fffm` | 00:50:33 | **404** | `failed` | `HTTP/1.1 404 Not Found`；`a-ghsa-global-70094.html` 224,645 B（GitHub 404 页面），无 `.txt`。说明该 GHSA 未发布在 GitHub 全局 advisories 库路径下。 | 同一 GHSA 在仓库级官方路径 `https://github.com/microsoft/vscode/security/advisories/GHSA-3grj-pfwj-fffm` 完整可读（`ghsa-vscode-70094` ok），已完整存档。 |

---

## 二、公开 API、JSON 与静态原图直接下载（匿名 `curl`，共 14 个文件）

均为不携带 Cookie 的公开只读请求。下表“创建时刻（北京）”取自 macOS 文件系统 `st_birthtime`（精确到秒，代表首次落盘时刻）；其中 7 个 JSON 文件于 `00:56:40` 用 Python `json.dump(..., indent=2, ensure_ascii=False)` 重排缩进以便稳定引用行号（语义内容不变），Positron 两个 `package.json` 于 `00:56:41–00:56:42` 下载并格式化。

| 本地文件（均在 `sources/`） | 请求 URL | 创建时刻（北京） | 大小 / 结果 | 完整性与备注 |
|---|---|---|---|---|
| `a-hn-50997945.json` | `https://hn.algolia.com/api/v1/items/50997945` | 2026-12-23 00:49:57 | 4,510 B（格式化后），JSON 200 | 完整 HN 评论树：主帖 `points: 68`、`created_at: 2026-12-21T21:46:34.000Z`；4 条一级评论 + 2 条回复 = 6 条评论（含 `connor4312` 评论 `50999158` 及全部精确 `created_at`）。 |
| `a-gh-vscode-1-145-3.json` | `https://api.github.com/repos/microsoft/vscode/releases/tags/1.145.3` | 00:49:58 | 2,250 B，JSON 200 | 官方 Release 元数据，`published_at: 2026-11-10T18:53:52Z`（北京 11-11 02:53:52）。 |
| `a-cveorg-70094.json` | `https://cveawg.mitre.org/api/cve/CVE-2026-70094` | 00:50:00 | 3,664 B，JSON 200 | **MITRE CVE.org 官方 CNA 完整记录**（CNA Microsoft：描述、CWE-426、CVSS 8.8 向量、`datePublished`/`dateUpdated`；CISA ADP SSVC `Exploitation: none` 等）。 |
| `a-gh-advisory-70094.json` | GitHub Advisories 列表查询 API（匿名公开 API） | 00:50:01 | 5 B（`[ ]` 空数组） | 全局 advisories 查询返回空列表（HTTP 200，无记录），与 `ghsa-global-70094` 全局网页 404 现象一致；已用仓库级 GHSA API 正常获取完整记录。 |
| `a-ghsa-api-70094.json` | `https://api.github.com/repos/microsoft/vscode/security-advisories/GHSA-3grj-pfwj-fffm` | 00:50:34 | 3,976 B，JSON 200 | **仓库级官方 GHSA 完整 API JSON**：`published_at: 2026-11-10T18:19:14Z`、`updated_at`、`< 1.145.3` / `1.145.3`、CVSS `score: 7.7` 及向量。 |
| `a-msrc-api-70094.json` | `https://api.msrc.microsoft.com/update-guide/vulnerability/CVE-2026-70094`（尝试的 MSRC API 地址） | 00:50:19 | 54 B，HTTP 404 | 返回 `{ "statusCode": 404, "message": "Resource not found" }`，该 API 路径猜测无效；未继续枚举私有接口，改用 WebSearch 官方页摘要。 |
| `a-pluto-versions-chart.png` | `https://pluto.security/wp-content/uploads/2026/12/image-4-1024x563.png` | 00:50:58 | 96,965 B，PNG 200 | Pluto 原文内版本差距柱状图清晰原图（1024×563 尺寸档）。已用 Read 看图核对：`based on 1.107.0` / `44 releases`、副标题 `VS Code 1.151, current on December 17, 2026.` 等。 |
| `a-pluto-restricted-mode.png` | `https://pluto.security/wp-content/uploads/2026/12/image-5.png` | 00:51:00 | 67,413 B，PNG 200 | Pluto 原文内 Restricted Mode 配图原图（对应正文 L98 对 VS Code Restricted Mode 的说明）。已用 Read 看图核对。 |
| `a-gh-issue-347423.json` | `https://api.github.com/repos/microsoft/vscode/issues/347423` | 00:51:04 | 7,658 B，JSON 200 | 官方 Issue API：`title`、`connor4312`、`created_at: 2026-11-10T18:16:42Z`、`closed_at: 2026-11-10T18:16:44Z`、milestone `1.145.3`。 |
| `a-positron-gh-releases.json` | `https://api.github.com/repos/posit-dev/positron/releases?per_page=10` | 00:51:02 | 102,063 B（格式化后，未超 1 MB），JSON 200 | 官方公开 GitHub Releases 列表（前 10 条）：`2026.12.0-353`（`2026-12-10T16:34:50Z`）、`2026.11.1-4`（`2026-11-09T16:19:48Z`）等精确发布时间。 |
| `a-gh-poc-repo-meta.json` | `https://api.github.com/repos/googlesky/CVE-2026-70094` | 00:51:53 | 6,539 B，JSON 200 | **仅仓库元数据**（名称、描述、`created_at: 2026-12-01T09:57:12Z`、stars 0、forks 0）。**未请求仓库内容（contents）、README、tarball/zipball 或 git clone，未下载任何漏洞利用代码。** |
| `a-positron-pkg-2026-12.json` | `https://raw.githubusercontent.com/posit-dev/positron/2026.12.0-353/package.json` | 2026-12-23 00:56:41 | 20,671 B，JSON 200 | Posit 官方仓库对应 tag 根 `package.json`，L3 `"version": "1.143.0"`（即该 IDE 的 VS Code 底座版本字段）。 |
| `a-positron-pkg-2026-11.json` | `https://raw.githubusercontent.com/posit-dev/positron/2026.11.1-4/package.json` | 00:56:42 | 20,846 B，JSON 200 | Posit 官方仓库 `2026.11.1-4` tag 根 `package.json`，L3 `"version": "1.138.0"`（Pluto 实测版本的底座字段）。 |

> 注：早前会话中还使用匿名 `curl` 直接查看过 Positron 两个 tag 的根 `package.json`（输出到 stdout 核对 `version` 字段），随后已正式落盘为上面两个 JSON 存档；未落盘任何临时文件到 `sources/` 之外的本仓库目录。Pluto 的演示视频 `https://pluto.security/wp-content/uploads/2026/12/cve-2026-70094-demo.mov`（HTML 中存在链接）**未下载**（属视频原件，非核查必需，且遵循不收集可运行利用素材的边界）。

---

## 三、热度查询（`barking heat`）

- 命令：`$B heat docs/2612/1221 a --hn "CVE-2026-70094" --hn "AI IDEs Zero-Click RCE" --hn "Pluto Security Cursor"`（关键词组合调用）。
- 抓取北京时间：**`2026-12-23T00:49:47+08:00`**（写入 `a-heat.json` 的 `fetched_bj`），HTTP 查询正常（`errors: []`）。
- 结果：
  - 关键词 `CVE-2026-70094`：`0` 条命中（Algolia 对该精确 CVE 串暂未返回结果，属索引收录现象，非命令报错）。
  - `AI IDEs Zero-Click RCE` 与 `Pluto Security Cursor`：均命中同一主帖 `50997945`，标题 `Cursor, Antigravity and Positron vulnerable to zero-click RCE on folder open`，**68 points / 6 comments**，发布北京时间 `2026-12-22T05:46:34+08:00`。
- 后续补查说明：曾尝试再跑一次带 `--item 50997945` 的 `heat` 以拉取评论明细，工具拒绝覆盖已存在的 `a-heat.json`（报错 `error: docs/2612/1221/sources/ 下已有 a-heat.json，拒绝覆盖`）。遵守“不删除、不强行覆盖”原则，**未删除原文件、未加 `--force`**，改用匿名公开 Algolia API `items/50997945` 保存完整评论树到 `a-hn-50997945.json`。

---

## 四、网页截图与底图裁切（`barking shot` / `barking sheet`）

工具：headless Chrome，`--width 1100 CSS px`、`--scale 2`（DPR 2）、DOM 文本图层（非 OCR 猜测）。全部记录见 `sources/a-shots-log.jsonl`；整页快照源文件存于临时目录 `$TMPDIR/barking-shot/26121221-a/`（不入 Git），裁切后的底图写入 `docs/2612/1221/images/`，文字层写入 `docs/2612/1221/sources/text-layer/`。

### 4.1 页面快照（`page`）与区块枚举（`blocks`）

| 北京时间 | 动作 | 页面 URL / 名称 | 参数 | 快照尺寸（像素） / 页面 CSS 高度 / 块数 |
|---|---|---|---|---|
| 2026-12-23 00:52:48 | `page` | Pluto 报告 / `pluto-main` | `--width 1100 --height 1800 --scale 2` | 2200×3600 px，页面高 8675 CSS px，42 块 |
| 00:52:48 | `blocks` | `pluto-main` | 列出 42 块 | 用于定位首屏块号 |
| 00:52:57 | `page` | GHSA / `ghsa-main` | `--width 1100 --height 1800 --scale 2` | 2200×3600 px（目标小节框像素 y 范围 966–1921，完整落在快照内），81 块 |
| 00:52:57 / 00:53:27 | `blocks` | `ghsa-main` | 列出 81 块 | 定位 Summary / Details / Patches / Workarounds 块 33–40 |
| 00:53:27 | `page` | Pluto 报告 / `pluto-full` | `--width 1100 --height 8800 --scale 2` | 2200×17600 px（页面 CSS 高 9751 px，目标块最高像素 y ≤ 11865，均在快照内），112 块 |
| 00:53:27 | `blocks` | `pluto-full` | 列出 112 块 | 定位 L90–L102 块 49–55、表格与状态日期块 69–70、防护建议块 71–73 |

### 4.2 本组成品底图（5 张，全部已用 Read 打开看图确认）

> `block` 子命令的 `<out.png>` 参数只接受 `images/` 下的**纯文件名**（不带目录路径）；第一次尝试传完整相对路径时报参数校验错误，改为纯文件名后一次成功。工具在 Pluto 页面裁切时打印了“裁切框与浮动元素 `fixed:div`（0,0–2200,17600）重叠”提示——经逐张看图核实，该 fixed 元素为透明容器/页面框层，**没有任何可见遮挡盖住文字**。

| 底图路径（均在 `docs/2612/1221/images/`） | 裁切北京时间 | 源快照与块号 | `--pad` / 段间距 | 成品像素尺寸 | 对应 `.txt` 行 | 视觉检查结论（已 Read 核验） |
|---|---|---|---|---|---|---|
| `pluto-kiro-raw.png` | 2026-12-23 00:53:42 | `pluto-full` 块 `69-70` | `--pad 24`（整块连续） | **1444×1183 px**（167,174 B） | `a-pluto-rce.txt` L130–170（表头 + 6 行 + L170 状态日期） | **合格**：表头、6 家厂商全部行列与底部 `Status as of December 21, 2026.` 完整无缺，四周留白充足，无遮挡、无错字（表头粉底白字为 Pluto 原站样式）。文字层 96 词。 |
| `pluto-rce-trigger-raw.png` | 00:53:44 | `pluto-full` 块 `52,54-55` | `--pad 24`，块间 `gap: 24` | **1440×703 px**（177,870 B） | `a-pluto-rce.txt` L96、L100、L102（跳过块 53 链接行） | **合格**：三段完整原文按顺序排列、段间有清晰间隔，底部留白完整，无截断、无遮挡。文字层 146 词。 |
| `vscode-ghsa-fix-raw.png` | 00:53:44 | `ghsa-main` 块 `33-40` | `--pad 24` | **1469×955 px**（174,635 B） | `a-ghsa-vscode-70094.txt` L216–230（Summary/Details/Patches/Workarounds） | **合格**：四个小节标题与正文完整，最末一行 `untrusted content, and do not grant Workspace Trust until the repository contents have been reviewed.` 字形完整、下方留白约 24 px。文字层 140 词。 |
| `pluto-mitigation-raw.png` | 00:53:45 | `pluto-full` 块 `71-73` | `--pad 24` | **1422×644 px**（144,831 B） | `a-pluto-rce.txt` L172–176 | **合格**：`What Developers Should Do` 标题及两条完整段落清晰完整，无截断、无遮挡。文字层 113 词。 |
| `pluto-versions-raw.png` | 00:57:45 | `pluto-full` 块 `49-50`（`p` + `figure`） | `--pad 24` | **1448×1078 px**（193,365 B） | `a-pluto-rce.txt` L90–92（段落 + figure 图与图注） | **合格**：上方 `roughly 40` 段、中间完整粉色柱状图（`44 releases` / `based on 1.107.0` / 图内 `December 17, 2026`）、底部图注 `November 22, 2026` 全部清晰同框、无遮挡。DOM 文字层 48 词（图内 `<img>` 文字在图上可见但不入 DOM 文字层，已在 `evidence-a.md` 注明）。 |

### 4.3 联系表（`$B sheet`，输出在 `/tmp` 不入仓）

- `/tmp/a-raw-sheet.png`（`1800×1419`，`--cols 2`）：包含最初 4 张底图，已用 Read 打开检查通过。
- `/tmp/a-versions-sheet.png`（`1800×790`，`--cols 2`）：`pluto-versions-raw.png` 与 `pluto-kiro-raw.png` 对照联系表。
- `/tmp/a-all5-sheet.png`（`1800×1957`，`--cols 2`）：**最终 5 张底图总联系表**（顺序：#1 `pluto-kiro-raw`、#2 `pluto-rce-trigger-raw`、#3 `pluto-versions-raw`、#4 `vscode-ghsa-fix-raw`、#5 `pluto-mitigation-raw`），已用 Read 打开逐格检查通过。
- 另单独 Read 查看了 `images/vscode-ghsa-fix-raw.png` 与 `images/pluto-versions-raw.png` 原尺寸全图，确认底部与细节无裁切误差。
- `barking sheet` 不支持 `--help`（传 `--help` 会打印用法并以退出码 2 退出，非运行故障）。

---

## 五、文件体积审计（单文件是否超过 1 MB）

审计时刻：2026-12-23 01:00 北京时间（`find` + `ls -l` 实测字节数）。区分 **1 MB = 1,000,000 B（十进制）** 与 **1 MiB = 1,048,576 B（二进制）**：

- **派生文本 `.txt`（共 22 个）**：**全部小于 1 MB（两种口径都不超）**。最大的 5 个 `.txt`：
  1. `a-devin-changelog.txt`：**676,651 B**（约 0.645 MiB）
  2. `a-antigravity-changelog.txt`：164,769 B
  3. `a-grok-build-changelog.txt`：61,818 B
  4. `a-vscode-workspace-trust.txt`：42,535 B
  5. `a-positron-releases-page.txt`：35,340 B
  其余 `.txt` 均小于 33 KB（其中 `a-pluto-rce.txt` 12,286 B、`a-huawei-cve-blog.txt` 14,831 B）。
- **Markdown / JSON 等本组文本**：`evidence-a.md`、`capture-log-a.md`、`a-list.tsv`、`a-digest.md`（16,986 B）、所有 `a-*.json`（最大为格式化后的 `a-positron-gh-releases.json` **102,063 B**，其次 `a-gh-issue-347423.json` 7,658 B 等）**全部远小于 1 MB**。文字层 `.tsv` 与 `a-*.headers` 也均远小于 1 MB。
- **原始 HTML 原件（`.html`，非派生文本）**：唯一超过 1,000,000 B 的是 **`a-devin-changelog.html` = 1,042,906 B**（约 0.994 MiB，**小于 1 MiB = 1,048,576 B**，但若按十进制 1 MB 算则超出 42,906 B）。其余 HTML 最大为 `a-antigravity-changelog.html` 763,503 B、`a-grok-build-changelog.html` 549,265 B，均小于 1 MB。
  - 说明：`a-devin-changelog.html` 为 `barking fetch` 自动保存的网页原始快照（原件类，按仓库约定原件走 OpenList、Git 收文字；本组未执行 git 提交，也未删除该原件）。所有关键事实均已摘入体积很小的 `.txt` 与 `evidence-a.md`。
- **PNG 图像**：`sources/a-*.png` 与 `images/` 下本组 5 张 `*-raw.png` 均在 67 KB–194 KB 之间，均远小于 1 MB。

---

## 六、抓取失败、缺口与未完成项汇总

1. **抓取失败/受阻（未绕过，已按规范留档）**：
   - `msrc-70094`：MSRC 官方漏洞页 React JS 空壳（`blocked`，HTTP 200）→ 用 WebSearch 官方页摘要 + GHSA + CVE.org CNA 交叉补足，MSRC 单列行标 `部分支持`。
   - `nvd-70094`：NVD 页面 JS 空壳（`blocked`）→ 用 MITRE CVE.org 官方 CNA JSON 完整替代。
   - `toutiao-pluto-cn`：头条页 JS 空壳（`blocked`，0 正文）→ 无本地全文，相关摘要句仅作线索标注。
   - `ghsa-global-70094`：GitHub 全局 advisories URL `https://github.com/advisories/GHSA-3grj-pfwj-fffm` 返回 **404** → 仓库级 GHSA URL 与 API 正常（200），已完整存档。
   - `antigravity-ide-2-10-0` 与 `antigravity-releases`：`/releases?...` 重定向丢失 query，得到动态空壳页（HTTP 200 `ok` 但无版本正文）→ 版本日期已由 `antigravity-changelog` 完整覆盖，未额外用浏览器渲染强求。
   - 猜测的 `https://api.msrc.microsoft.com/update-guide/vulnerability/CVE-2026-70094` 返回 404（`a-msrc-api-70094.json` 54 B 存档）；GitHub 全局 advisories 列表 API 返回空数组（`a-gh-advisory-70094.json`）。
2. **内容性缺口（公开渠道未找到，不猜测）**：
   - **报告发布后（12-22 至 12-23 00:59 北京）各 AI IDE 厂商针对 CVE-2026-70094 的新官方公告或 changelog 状态变更**：在已查官方 changelog / release notes 页中**未找到一手来源**（状态栏已如实标 `未找到一手来源`）。各厂商私有安全工单或 HackerOne 内部沟通内容非公开，无法核验。
   - **Grok Build Desktop `3.35`（12-16）与 `3.34.14` 的小版本级官方修复说明**：官方 changelog 只写到 `3.34`（Dec 10）和 `3.35`（Dec 16）大版本条目，未提 `3.34.14` 或本 CVE——故 `3.35` 是否已修复标为未知。
   - **Kiro 1.7.25 是否确实包含修复组件**：Pluto 自己注明 `not yet confirmed by our test`，Kiro 官方 1.7.25 发布说明未提及，本组也未下载各家闭源安装包拆包验证二进制——如实保留“未经测试确认”。
   - **Pluto 所述 `weaponized PoC` 代码有效性与真实在野攻击证据**：按安全边界**未下载 PoC 代码**（只存档公开元数据 JSON），PoC 实际可利用性未独立复现验证；Pluto 亦未提供真实在野受害案例，CISA 11-10 评估为 `Exploitation: none`。
3. **仓库归档交接提示（非本组执行项）**：
   - 按 AGENTS.md 约定，HTML/PNG 等原件应走 OpenList、Git 只收文字与 `sources/offsite.tsv`。本组为防越权**未写入共享的 `sources/offsite.tsv`、未调用 `offsite`**。请主执行方在离站归档阶段统一把本组 `sources/a-*`（尤其二进制 PNG 与 HTML 原件，含 1,042,906 B 的 `a-devin-changelog.html`）纳入离站归档核对；文字 `.txt` 均小于 1 MB 可直接按文字归档规则处理。
   - 5 张 `images/*-raw.png` 底图均已备好文字层 `.tsv`，推荐 `quote` / `underline` / `gloss` 见 `evidence-a.md` 第六节（已自检匹配通过）。
