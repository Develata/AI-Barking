# A 组独立取证记录：Anthropic 确认 Umber Finch 设备检查代码超所需

## 0. 范围与口径

- 期次：AI 吠点 1230 期 A 组（主帖第一条：Umber Finch 官方支持文档跟进）。
- 执行边界：只做 A 组；不写正文、不提交、不推送、不删除；未碰 `docs/.lint-ignore` 及 `docs/2612/1227/`、`1228/`、`1229/`。
- 取证时间：2026-12-29 21:47–21:58（北京时间，UTC+8）。本机时区即 UTC+8，北京时间未做换算；来源原时区在记录内保留。
- 本地存档目录：`docs/2612/1230/sources/`（均以 `a-` 开头）；截图在 `docs/2612/1230/images/`（A 组 01–12）。
- 抓取与日志：`barking fetch`（日志 `a-fetch-log.jsonl`，50 条）、`barking heat`（`a-heat.json`）、`barking shot`（`a-shots-log.jsonl`，文本层 `text-layer/`）、`barking digest`（`a-digest.md`）。完整抓取结果、失败与清理项见 `capture-log-a.md`。
- 口径标记：**L1** 官方文档/页面；**L2** 有署名员工发言；**L3** 第三方技术报告/安全机构原始页；**L4** 权威媒体；**L5** 二手媒体/聚合站；**L6** 社交转述/平台热度。官方口径与第三方口径分开呈现，不互相替代。

### 关键时间线（除非另注，均为北京时间 UTC+8）

| 时间（北京） | 原时区/原始记录 | 事件 | 本地证据 |
|---|---|---|---|
| 2026-12-25 21:59:53–21:59:55 | 报告注明 Asia/Shanghai | LiteLoaderCC 在 Windows 20.3155.1 上抓包：`device_check_token` 200 响应，约 2 秒后 `a:2` 提交返回 204 | `a-liteloadercc-conclusions.txt` L102–L115 |
| 2026-12-25 | 整理日期 2026-12-25 | LiteLoaderCC《Claude 桌面端设备检查 `umber-finch` 全流程分析报告》整理完成；范围 Windows 19.39161.4 静态 + 20.3155.1 实抓/解密/离线运行，部分 macOS 旧结论 | `a-liteloadercc-conclusions.txt` L1–L6 |
| 2026-12-26 21:27:21 | GitHub API `created_at` 2026-12-26T13:27:21Z | `LiteLoaderCC/claude-risk-control-report` 仓库创建 | `a-risk-report-repo-api.json` |
| 2026-12-27 11:32:50 | 原帖 `Sun Dec 27 03:32:50 +0000 2026` | WildVariable（@WildVariable01）发帖披露 Umber Finch、153 次查询/136 字段 | `a-fx-wildvariable-2137028909870858703.json` |
| 2026-12-28 03:55:57 | 原帖 `Sun Dec 27 19:55:57 +0000 2026` | Addy Osmani（@addyosmani）回复：针对部分 Claude Desktop 账号的反滥用测试，未读聊天，已关闭 | `a-fx-addy-2137276318526148657.json` |
| 2026-12-28 10:32:15 | HN item `time` 1798425135 = 12-28T02:32:15Z | HN 帖子 “Anthropic engineer confirms putting a trojan in Claude Desktop” 提交 | `a-hn-item-51080837.json` |
| 2026-12-28 14:39:58 | IT之家页面时间 2026/12/28 14:39:58 | IT之家报道 Osmani 回复；AIHOT 记为 12-28 14:39 首报 | `a-ithome-1228-1048431.txt` L70、L80；`a-aihot-story-66cbd83d.txt` L58、L144 |
| 2026-12-28 | 报告 verification `verifiedOn`: 2026-12-28；README 更新标注 Update (2026-12-28) | LiteLoaderCC 确认稳定版 20.3155.2（macOS arm64、Windows x64）已移除 umber-finch | `a-risk-report-readme-en.txt` L18–L22；`a-risk-report-verification.txt` |
| 2026-12-29 03:16:56 | 原帖 `Mon Dec 28 19:16:56 +0000 2026` | Osmani 跟进：未参与该改动上线，得知后推动移除，认为采集“overzealous” | `a-fx-addy-2137628884996886744.json` |
| 2026-12-29 04:36:56 | HN item `time` 1798490216 = 12-28T20:36:56Z | HN 帖子 “Check if Claude Desktop's hidden device check ran on your computer” 提交 | `a-hn-item-51093851.json` |
| 2026-12-29 08:52:55 | 页面 meta `dateModified`/`lastUpdatedDate`: 2026-12-29T00:52:55Z | 官方支持文档页面元数据最后更新；页面显示 “Updated today”，无单独发布日期 | `a-claude-support-fraud-test.html`；`a-claude-support-fraud-test.txt` L46–L48 |
| 2026-12-29 09:10:40 | 原帖 `Tue Dec 29 01:10:40 +0000 2026` | Osmani 发帖链接官方支持文档；AIHOT 记为 12-29 09:10（1 篇报道） | `a-fx-addy-2137717905844519226.json`；`a-aihot-story-66cbd83d.txt` L54 |
| 2026-12-29 09:18:53 | HN item `time` 1798507133 = 12-29T01:18:53Z | HN 帖子 “Removing a fraud prevention test from Claude” 提交（链接官方支持文档） | `a-hn-item-51097445.json` |
| 2026-12-29 13:27:12 | 原帖 `Tue Dec 29 05:27:12 +0000 2026` | Osmani 道歉帖：承认透明度不足、代码超出所需，测试对所有人关闭 | `a-fx-addy-2137782466043654191.json` |
| 2026-12-29 19:11 | The Verge `Dec 29, 2026, 11:11 AM UTC`；AIHOT 最新更新 19:11 | The Verge 报道移除；AIHOT 记录该事件最新进展 19:11（AIHOT 时间无时区标注，按页面北京时间显示理解） | `a-verge-umber.txt` L258、L274–L280；`a-aihot-story-66cbd83d.txt` L45–L46 |

### 总览状态

| 项 | 状态 | 说明 |
|---|---|---|
| A1 官方确认移除/删数据、日期、覆盖、排除 | 已找到 | L1 官方支持文档逐字核对 |
| A2 代码 broader than the test required 与未读聊天/文档/输入 | 已找到 | 同一文档两层表述，均逐字摘录 |
| A3 收集类别、哈希例外、Umber Finch 文件意义 | 已找到 | 官方清单为 “included”，第三方另有更细能力清单 |
| A4 关闭/移除版本号、自动更新、Linux/组织管理、iOS/Android | 已找到 | 官方 FAQ 版本号；移动端为 “similar test” 措辞 |
| A5 滥用背景与透明度承诺 | 已找到 | 仅作官方自述，非独立事实 |
| A6 LiteLoaderCC 153/136 与 Osmani 回复、定性分歧 | 已找到 / 部分支持 | 数字为第三方离线口径；“木马”是社区/媒体定性而非报告或官方用语 |
| A7 HN 637/436、AIHOT 196（峰值 208） | 部分支持 | 峰值 208 与榜单状态已核；637/436、196 为旧快照，当前值已另存 |
| A8 说法与证据、夸大原句、扫描勘误、读者建议 | 已找到（含勘误） | 见 A8；含“每2秒回传”未找到出处并给出反证 |

---

## A1 官方确认移除反欺诈测试、删除数据：日期、覆盖范围与排除范围

### A1-1 官方确认移除测试并删除所收集信息

- **说法**：Anthropic 官方支持文档称已更新 Claude Desktop，移除一项近期反欺诈测试，向所有用户关闭测试，并删除测试期间收集的信息。
- **级**：L1（官方支持文档）。
- **来源 URL 与本地存档**：<https://support.claude.com/en/articles/19289096-removing-a-fraud-prevention-test-from-claude>；`a-claude-support-fraud-test.html`（223,853 B）、`a-claude-support-fraud-test.txt` L52–L56、`a-claude-support-fraud-test.headers`。
- **原语言逐字摘句**：

  > We've updated Claude Desktop to remove a recent fraud prevention test we ran across fewer than 10% of Free, Pro, Max, and Ultra accounts. We did not run this test on Team or Enterprise accounts. The test did not read your chats, documents, or anything you typed. Additionally, we are deleting the information collected as part of this test.

  > This test has been turned off for all users. Additionally, to remove the inactive code, update Claude Desktop to the latest version.

- **截图文件**：`docs/2612/1230/images/a-01-support-top.png`（标题、Updated today、首段与自动更新段）；`a-02-support-broader.png`（About this update、透明度承诺）。
- **单位、分母、条件与时区**：页面未标注独立发布日期；HTML meta 为 `"dateModified":"2026-12-29T00:52:55Z"`、`"lastUpdatedDate":"2026-12-29T00:52:55Z"`（北京时间 2026-12-29 08:52:55），页面显示 `Updated today`。抓取时间 2026-12-29 21:47:41（响应头 `Date: Tue, 29 Dec 2026 13:47:41 GMT`），HTTP 200。分母为 “fewer than 10% of Free, Pro, Max, and Ultra accounts”；测试日期为 “December 15 to 27”，官方未注明日期时区。
- **状态**：已找到。

### A1-2 测试日期、覆盖范围与排除范围（FAQ 与正文互证）

- **说法**：测试在 Claude Desktop 上于 12 月 15–27 日运行，覆盖使用该应用的不到 10% 的 Free/Pro/Max/Ultra 账号；未在 Team/Enterprise、API 账号或终端 Claude Code 运行；个人计划即使在工作设备上也可能被纳入。
- **级**：L1。
- **来源 URL 与本地存档**：同上；`a-claude-support-fraud-test.txt` L68（What this means for you）、L94–L108（FAQ）。
- **原语言逐字摘句**：

  > The test ran in Claude Desktop from December 15 to 27 and reached fewer than 10% of Free, Pro, Max and Ultra accounts using the app. It never ran on Team or Enterprise plans, API accounts, or Claude Code in the terminal. You may have been included if you used a personal plan, even on a work device.

  > **Was my account included?**
  >
  > The test ran on fewer than 10% of Free, Pro, Max and Ultra accounts using Claude Desktop between December 15 and 27. We are deleting the data collected as part of this test.

  > **Were Team or Enterprise accounts included?**
  >
  > No. The test didn't run on Team, Enterprise, or API accounts. If you used a personal account on a work device, that personal account may have been included. The data collected as part of this test is being deleted.

  > **Does this affect third-party installs or Claude for Government?**
  >
  > No. This test never ran on third-party Claude nor Claude for Government.

- **截图文件**：`a-03-support-scope.png`（What this means for you）；`a-05-support-faq-versions.png`（FAQ：Was my account included / 版本号 / Team or Enterprise）；`a-06-support-faq-chats-delete.png`（未读聊天/文档、无法控制电脑、数据删除）。
- **单位、分母、条件与时区**：分母口径在顶部为 “Free, Pro, Max, and Ultra accounts”，正文与 FAQ 补充为 “using Claude Desktop / using the app”；排除 Team、Enterprise、API 账号、终端 Claude Code、第三方安装、Claude for Government。日期 “December 15 to 27 / between December 15 and 27”，年份在 About this update 中为 “December 2026”，**官方未给日期时区**。官方 FAQ 没有提供逐账号查询“我是否被纳入”的入口，答案只重复 <10% 口径。
- **状态**：已找到。

---

## A2 官方自认代码 “broader than the test required” 与“未读聊天/文档/输入”

### A2-1 官方承认代码范围超出测试所需、本可能访问未收集的数据

- **说法**：官方承认测试加入的代码“broader than the test required, and could have allowed for access to data that we did not collect”，并承诺未来进行类似测试时更透明。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L64。
- **原语言逐字摘句**：

  > Preventing fraud is important, but with this test we added code to our app that led to confusion about what data we were collecting, and why. While our intention was only to gather limited data that would help us prevent abuse, this code was broader than the test required, and could have allowed for access to data that we did not collect. We will find ways to be more transparent with users when conducting similar tests in the future.

- **截图文件**：`a-02-support-broader.png`。
- **单位、分母、条件与时区**：这是官方对代码能力/风险的承认（“could have allowed for access”），**不是**承认实际已访问、收集或外传未列明的数据；同一文档同时称 “The test did not read your chats, documents, or anything you typed”。不能把“本可能访问”写成“已访问/已回传”。文档最后更新北京时间 08:52:55（meta），抓取 21:47:41。
- **状态**：已找到。

### A2-2 官方称未读取聊天、文档或用户输入

- **说法**：官方称测试没有读取聊天、文档或任何用户输入的内容。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L52、L88、L110–L112。
- **原语言逐字摘句**：

  > The test did not read your chats, documents, or anything you typed.

  > **What we did not collect:** As part of this test, we did not read your chats, your documents, or anything you typed.

  > **Did you read my chats or documents?**
  >
  > No. The check didn't read your chats or the contents of your documents.

- **截图文件**：`a-01-support-top.png`（首段）；`a-04b-support-collected-full.png`（What we did not collect）；`a-06-support-faq-chats-delete.png`（FAQ）。
- **单位、分母、条件与时区**：官方两层表述并存：①否认读取聊天/文档/输入；②承认代码比测试所需更宽泛、本可能访问并未收集的数据。二者是**同一文档的不同层面**，不能互相取消，也不能据此推断实际访问或外传。官方另称 “The check only collected the information described above. It couldn't control your device.”（`a-claude-support-fraud-test.txt` L114–L116；截图 `a-06-support-faq-chats-delete.png`）。
- **状态**：已找到。

---

## A3 收集类别、哈希方式与 Umber Finch 文件的意义

### A3-1 官方收集项清单（7 类，“included”非穷尽）

- **说法**：官方列出测试收集的 7 类信息：Device identifiers、Hardware、System and security settings、Network settings、Region settings、Device setup、Specific tools。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L70–L86。
- **原语言逐字摘句**：

  > What we collected as part of this test
  >
  > The details varied by device, but included:
  >
  > - **Device identifiers:** Machine IDs, hardware serial numbers, and public keys from the computer's security chip (TPM). These were hashed (converted to a scrambled code) on your computer before the report was sent. The one exception is a public key that our app created, which we hashed before storing it.
  > - **Hardware:** Processor, memory, graphics card, and disk model.
  > - **System and security settings:** Operating system version, disk encryption status, and antivirus status.
  > - **Network settings:** Connection type, including whether a VPN or proxy was in use.
  > - **Region settings:** Time zone, language, and country.
  > - **Device setup:** Whether the computer was accessed remotely or managed by an employer or school.
  > - **Specific tools:** Whether certain tools were present, such as ones used to disguise a device.

- **截图文件**：`a-04b-support-collected-full.png`（完整清单 + What we did not collect + 更新移除代码段）。`a-04-support-collected.png` 为早期截取，末段有裁切，建议改用 `a-04b`。
- **单位、分母、条件与时区**：官方措辞为 “The details varied by device, but included”，表示按设备不同、所列类别为包含项而非保证每台设备逐项全有；文档没有给出各字段的采集频率或上传字节数。文档最后更新北京时间 08:52:55（meta）。
- **状态**：已找到。

### A3-2 哈希方式与“唯一例外”的准确范围

- **说法**：设备标识在电脑本机先哈希（转成混淆代码）后再随报告发送；唯一例外是应用自己生成的 public key，官方称在存储前哈希。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L74。
- **原语言逐字摘句**：

  > These were hashed (converted to a scrambled code) on your computer before the report was sent. The one exception is a public key that our app created, which we hashed before storing it.

- **截图文件**：`a-04b-support-collected-full.png`。
- **单位、分母、条件与时区**：官方原文对“例外”的表述是 “which we hashed before storing it”（存储前哈希），**没有**明确说该应用自建 public key 是在“发送前”还是“发送后、存储前”哈希；转述时不要扩大成“所有标识都在发送前哈希”。哈希算法官方未披露。
- **状态**：已找到。

### A3-3 名为 Umber Finch 的文件：存在不等于检查运行或数据被收集

- **说法**：电脑上出现名为 Umber Finch 的文件，不代表设备检查运行过或收集了数据；Claude Desktop 是在向服务器请求允许运行检查时创建该文件，时点在收集任何数据之前。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L126–L128。
- **原语言逐字摘句**：

  > **If I see a file named Umber Finch, is that a sign that my data has been collected?**
  >
  > No. Having this file on your computer does not mean that the device check ran or that any data was collected. Claude Desktop created it when it asked our servers for permission to run the check, before collecting anything. For Team and Enterprise plans the check did not run. This test ran across fewer than 10% of Free, Pro, Max, and Ultra accounts.

- **截图文件**：`a-07-support-faq-mobile-umber.png`（同图含手机 FAQ 与 Umber Finch FAQ）。
- **单位、分母、条件与时区**：官方此 FAQ 只称 “a file named Umber Finch”，未给出文件路径；第三方报告识别出的路径为 `resources/umber-finch.bin`（`a-liteloadercc-conclusions.txt` L12、L20–L22）。官方限定：Team/Enterprise 未运行；测试覆盖 <10% 的 Free/Pro/Max/Ultra 账号；文件创建于请求服务器许可、收集之前。
- **状态**：已找到。

### A3-4 第三方报告所列更细字段与官方清单的关系

- **说法**：LiteLoaderCC 报告称外层约 38 个字段、内层离线测试生成 136 个字段的报告，覆盖已加载模块（Frida、MinHook、Sandboxie 等）、代理、hosts 改写、TPM、安全启动、监听端口、会话与用户名等；5 秒键鼠计数只计次数，不读字符或坐标。
- **级**：L3（第三方技术报告原始仓库；非官方口径）。
- **来源 URL 与本地存档**：<https://github.com/LiteLoaderCC/claude-risk-control-report>、<https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/README.en.md>、<https://raw.githubusercontent.com/LiteLoaderCC/LiteloaderCC/main/docs/device-check-umber-finch-conclusions.md>；本地 `a-risk-report-readme-en.txt` L28–L31、L107–L111、L130–L134、L136；`a-liteloadercc-conclusions.txt` L15、L178–L184、L208–L231。
- **原语言逐字摘句**：

  > The outer wrapper collects a few dozen basics; the inner wasm made **153 native system queries** on Windows and built a **136-field** report. Beyond hardware, it looks at loaded modules (Frida, MinHook, Sandboxie, Proxifier, etc.), proxy hints, hosts changes, TPM, Secure Boot, listening ports, sessions, and user names.

  > **The five-second input counter really only counts.** It does not read characters or mouse coordinates; it counts key/mouse events in the main window over five seconds. Still a behavioral signal.

- **截图文件**：`a-11-liteloader-conclusions.png`（结论页标题、日期、范围、一页结论 1–5）。
- **单位、分母、条件与时区**：报告范围：Windows 19.39161.4 静态分析；Windows 20.3155.1 本机实抓/解密/离线运行；部分 macOS 19.39161.7 旧结论（整理日期 2026-12-25）。离线报告是在测试进程 `node.exe`、部分占位输入下运行得到，**不等于真实 Claude 当时上报内容**。官方清单未提到用户名、环境变量、进程命令行、路径、监听端口等细项，但官方使用 “included” 且承认代码比测试所需宽泛；两边是口径/范围不同，不应当成互相证伪，也不能把第三方能力清单写成官方“已收集/已上传”清单。
- **状态**：已找到（第三方口径）。

---

## A4 关闭与移除：版本号、自动更新、Linux/组织管理、数据删除与 iOS/Android

### A4-1 三套发布通道的反转版本号

- **说法**：恢复（反转测试代码）的 Claude Desktop 版本为：stable 通道 20.3155.2（默认通道）；latest 通道 20.9373.0 或更高；staggered 通道 19.39161.8 或更高。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L98–L100；发布通道说明见 <https://claude.com/docs/third-party/claude-desktop/updates>，本地 `a-claude-desktop-updates-doc.txt` L304–L326。
- **原语言逐字摘句**：

  > **What version of Claude Desktop includes the reversal of the test code?**
  >
  > Version 20.3155.2 on the “stable” release channel (the default channel). For the “latest” release channel, use version 20.9373.0 or higher. For the “staggered” release channel, use 19.39161.8 or higher.

  发布通道文档补充：

  > releaseChannel has no effect on Linux or on installs from the Microsoft Store.

  > staggered: devices typically trail stable by 7-14 days.

- **截图文件**：`a-05-support-faq-versions.png`（三通道版本号、Team/Enterprise）。
- **单位、分母、条件与时区**：仅适用于 Claude Desktop；stable 为默认通道；latest 20.9373.0+、staggered 19.39161.8+ 为官方原文；官方未给三个版本各自发布日期。发布通道文档指出 `releaseChannel` 对 Linux 或 Microsoft Store 安装无效、staggered 通常落后 stable 7–14 天。
- **状态**：已找到。

### A4-2 自动更新与 Linux / 组织管理例外

- **说法**：Claude Desktop 会自动更新，除非使用 Linux 或由组织管理更新；Linux（若用 apt 安装）运行 `sudo apt update && sudo apt upgrade`；组织管理更新需联系 IT；也可从 claude.ai/download 下载。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L54–L56。
- **原语言逐字摘句**：

  > Claude Desktop will automatically update, unless you use Linux or your organization manages your updates. If you use Linux and installed Claude with apt, run “sudo apt update && sudo apt upgrade” to get the latest version. If your organization manages your updates, ask your IT team to install it. You can also download updates at claude.ai/download.

- **截图文件**：`a-01-support-top.png`。
- **单位、分母、条件与时区**：更新代码前需先更新 Claude Desktop；测试本身“has been turned off for all users”，但移除 inactive code 依赖应用更新。Linux 自动更新经 apt；组织管理安装由 IT 安装；下载地址官方给出 claude.ai/download。`a-claude-support-install-desktop` 另存了安装文档（含 Linux apt 说明），未逐段摘录。
- **状态**：已找到。

### A4-3 iOS / Android：措辞为“similar test”，已关闭、不再收集、正删除数据、更新移除代码

- **说法**：官方称 iOS 和 Android 应用也包含与类似测试相关的代码；同样已关闭、不再收集数据，相关数据也正在删除；后续 iOS/Android 应用更新将移除相关代码，现在无需操作，更新可用时从 App Store/Google Play 安装或由手机自动更新。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L122–L124。
- **原语言逐字摘句**：

  > **Does this affect the Claude app on my phone?**
  >
  > Our iOS and Android apps also included code related to a similar test. Those are also turned off and no longer collecting data. We’re also deleting the associated data collected. Upcoming iOS and Android app updates will remove the related code from our mobile apps. You don't need to do anything right now. When the update is available, install it from the App Store or Google Play, or your phone will install it for you if automatic updates are on.

- **截图文件**：`a-07-support-faq-mobile-umber.png`。
- **单位、分母、条件与时区**：与桌面端措辞差异：手机端称 “code related to a similar test”，未说明是否完全同一测试、未给移动端覆盖比例/日期、未给移动端版本号；明确“已关闭”“不再收集”“删除相关数据”；“You don't need to do anything right now” 指手机端当前无需操作，待更新可用时安装；桌面端则明确需更新到最新版本以移除 inactive code。官方未给 iOS/Android 更新上线日期。
- **状态**：已找到。

### A4-4 数据删除是否需要用户操作：无需操作，法律保留例外

- **说法**：用户不需要做任何事来确保数据被删除；官方正在删除测试收集的数据，但有限情形下依法必须保留的除外。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L118–L120。
- **原语言逐字摘句**：

  > **How do I make sure my data is deleted?**
  >
  > You don't need to do anything. We're deleting the data collected during this test, except in limited circumstances where we're legally required to keep it, in accordance with our Privacy Policy.

- **截图文件**：`a-06-support-faq-chats-delete.png`。
- **单位、分母、条件与时区**：例外为 “limited circumstances where we're legally required to keep it, in accordance with our Privacy Policy”；官方未给出删除完成时间或保留期限。隐私政策链接 <https://www.anthropic.com/legal/privacy>（页面原文链接）。
- **状态**：已找到。

### A4-5 第三方逐字节核对 20.3155.2 已移除 umber-finch（附数据包大小）

- **说法**：LiteLoaderCC 在 2026-12-28 对官方 20.3155.2 安装包逐字节复核：macOS arm64 DMG 279,048,383 字节、Windows x64 Squirrel 安装包 283,837,600 字节（内含 `AnthropicClaude-20.3155.2-full.nupkg`）；两平台 `resources/` 下不再有 `umber-finch.bin`，`app.asar` 中 `umber-finch`、`umberFinch`、`sendUmberFinch`、`umberFinchAsk`、`device_check_token`、远程开关 `4002574122` 命中 0 次，`heavy-work-worker` 不再包含 `umberFinchAsk` 调用；此前 20.3155.1 中这些均存在。其他上报通道（遥测、崩溃上报等）未重新审计。
- **级**：L3（第三方原始报告/验证记录）。
- **来源 URL 与本地存档**：<https://github.com/LiteLoaderCC/claude-risk-control-report>、<https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/README.en.md>、`a-risk-report-readme-en.txt` L18–L22、`a-risk-report-verification.txt`、`a-risk-report-evidence-readme.txt` L62–L65；`a-risk-report-sha256.txt`。
- **原语言逐字摘句**：

  > **Update (2026-12-28): the latest stable release, `20.3155.2`, has removed `umber-finch`.**
  >
  > We checked both official packages of `20.3155.2` byte by byte: macOS arm64 (DMG 279,048,383 bytes) and Windows x64 (Squirrel installer 283,837,600 bytes, wrapping `AnthropicClaude-20.3155.2-full.nupkg`). Neither package contains `umber-finch.bin`; in `app.asar`, the strings `umber-finch`, `umberFinch`, `sendUmberFinch`, `umberFinchAsk`, `device_check_token`, and remote gate `4002574122` all occur **0** times, and `heavy-work-worker` no longer contains an `umberFinchAsk` call. The previous stable, `20.3155.1`, had all of them.

  > Other reporting channels (telemetry, crash reports, etc.) were not re-audited. The investigation below is kept as the record for `19.39161.4` / `20.3155.1`.

- **截图文件**：`a-12-liteloader-removal.png`（仓库首页标题、介绍与“重要更新 2026-12-28”段）。
- **单位、分母、条件与时区**：报告 `verifiedOn: 2026-12-28`（无时区字段）；数据包为官方 macOS arm64 DMG 与 Windows x64 Squirrel installer，未包含 Linux；只核对 umber-finch 相关文件/字符串与 worker 调用，其他遥测/崩溃通道未复核。与官方 FAQ 的 20.3155.2 稳定版版本号一致，属独立第三方验证。
- **状态**：已找到（第三方口径）。

### A4-6 官方更新日志截至抓取时未提及 Umber Finch

- **观察**：`support.claude.com/en/articles/12138966-release-notes` 重定向到 <https://claude.com/changelog>（响应头 `URL: https://claude.com/changelog`，`Date: Tue, 29 Dec 2026 13:51:04 GMT`）；页面可见最新条目为 `Dec 22, 2026`，全文未检出 `Umber`、`20.3155.2` 或 `umber-finch`。本地 `a-claude-support-release-notes.headers`、`a-claude-support-release-notes.html/.txt`。
- **级**：L1（官方页面观察）。
- **截图文件**：无（文本存档）。
- **单位、分母、条件与时区**：抓取时间北京时间 2026-12-29 21:51；只能说明该页在抓取时未显示相关内容，不等同于官方没有其他发布渠道。
- **状态**：已找到。

---

## A5 官方自述的滥用背景与透明度承诺

### A5-1 滥用背景（官方自述，非独立事实）

- **说法**：官方称近月观察到账号滥用激增，包括批量创建假账号并转售给被封禁者或官方不支持地区的人；2026 年 12 月开展了识别这些账号的测试。
- **级**：L1（仅作为官方自述，不当作独立核实的事实）。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L60–L62。
- **原语言逐字摘句**：

  > In recent months we observed a spike in account abuse, including concerted efforts to create fake accounts in bulk and resell them to people who've been banned or live in regions we don't support. In December 2026, we ran a test designed to help us better identify the accounts behind this activity and help keep your account secure.
  >
  > We've ended the test for everyone, are deleting the data we collected as part of it, and are removing the code from the app.

- **截图文件**：`a-02-support-broader.png`。
- **单位、分母、条件与时区**：这是 Anthropic 对测试动机的自述；本组未独立核实“账号滥用激增”或“批量假账号转售”的规模数据，正文应写“官方称/官方解释”而非当作独立事实。时间为 “December 2026”。
- **状态**：已找到（作为官方自述）。

### A5-2 更透明的承诺

- **说法**：官方承诺未来进行类似测试时“find ways to be more transparent with users”。
- **级**：L1。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L64。
- **原语言逐字摘句**：

  > We will find ways to be more transparent with users when conducting similar tests in the future.

- **截图文件**：`a-02-support-broader.png`。
- **单位、分母、条件与时区**：承诺针对 “similar tests in the future”，未附具体机制、时间表或外部审计安排。官方同期未使用 “malware/trojan/spyware” 定性自己的测试。
- **状态**：已找到。

### A5-3 Osmani 的道歉与整改说法（署名员工，L2）

- **说法**：Osmani 称公司应更透明、代码比需要的更宽泛，并称将加强发布前审查、未来反欺诈测试会更透明。
- **级**：L2（署名员工发言，归给个人）。
- **来源 URL 与本地存档**：<https://api.fxtwitter.com/addyosmani/status/2137782466043654191>（公开镜像；原帖 `https://x.com/addyosmani/status/2137782466043654191`）；`a-fx-addy-2137782466043654191.json`；`a-osmani-apology-reflow.html`。
- **原语言逐字摘句**：

  > I want to say that we're sorry.
  >
  > This system fingerprinting check in the Claude apps is something we should have been way more transparent about and the code was broader than it needed to be. That wasn't okay at all, whatever our reasons were.
  >
  > People have every right to be upset based on the code they found, and the lack of communication from us. You shouldn't have to rely on extra tools or scripts to understand how Claude is using your data. I don't think that's right and you deserve a better developer experience.
  >
  > Many of you have asked how this happened. Humans here decide what we ship and this change shouldn't have gone out the way it did. We're strengthening how we review changes before they ship. We'll still need to test ways to prevent fraud and we'll find ways to be more transparent when we do.
  >
  > The tests are off for everyone.
  >
  > I know some of you trust us less now. I get it and an apology won't fix that alone. We'll work really hard to earn that back and it's going to be my top priority going into the new year.

- **截图文件**：`a-10-osmani-apology.png`。
- **单位、分母、条件与时区**：原帖时间 `Tue Dec 29 05:27:12 +0000 2026` = 北京时间 2026-12-29 13:27:12；镜像抓取时点赞 3,916、转发 427、浏览量 1,865,889（平台计数随时间变）。归属个人署名员工，不是官方文档；正文可写“Anthropic 员工 Addy Osmani 称/道歉”，不要写成公司正式公告。
- **状态**：已找到。

---

## A6 LiteLoaderCC 153 次查询/136 字段、社区“木马”定性与 Osmani 回复

### A6-1 LiteLoaderCC 报告：153 次原生查询、136 字段离线报告、一次实抓 26 项检查

- **说法**：社区逆向报告称 Windows 20.3155.1 离线运行内层 wasm 执行 153 次原生系统查询，生成含 136 个字段的报告（8,291 字节）；另一次真实登录抓包中服务端请求了 26 个检查项，约 2 秒后客户端提交 20 个 facts 字段与 8,291 字节 worker 输出。
- **级**：L3（第三方技术报告原始页）。
- **来源 URL 与本地存档**：<https://raw.githubusercontent.com/LiteLoaderCC/LiteloaderCC/main/docs/device-check-umber-finch-conclusions.md>；<https://raw.githubusercontent.com/LiteLoaderCC/claude-risk-control-report/main/README.en.md>；本地 `a-liteloadercc-conclusions.txt` L13–L17、L30、L102–L115、L176–L184；`a-risk-report-readme-en.txt` L105–L111；`a-risk-report-asks.txt`（153 行）；`a-risk-report-evidence-readme.txt` L20–L38、L62–L65。
- **原语言逐字摘句**：

  > 5. 用这个 `grant` 解开了 `20.3155.1` 的 4 个候选块中的第 1 块，得到 descriptor + wasm，并在离线 harness 中加载新版原生 addon 运行成功：内层实际执行了 **153 次原生查询**，最终生成 136 个字段的报告 JSON。这份报告描述的是离线测试进程（`node.exe`，部分输入为占位值），**不等于真实 Claude 当时上报的内容**。

  > 2026-12-25 21:59:53（Asia/Shanghai）：
  >
  > - `source: net`，`POST /api/organizations/{org}/device_check_token`；
  > - HTTP `200`，`application/json`，响应 1,136 字节；
  > - JSON 包含：
  >   - `c`：64 字符 challenge；
  >   - `v`：26 个检查项；
  >   - `u`：`[1]`；
  >   - `g`：894 个 base64url 字符（解码 670 字节）。
  > - 21:59:55 的最终 `a:2` 提交返回 HTTP 204，其中：
  >   - `r`：20 个 facts 字段；
  >   - `n`：worker 输出（base64url 11,055 字符 → 8,291 字节）；
  >   - `k`：含 `d39` 硬件密钥证明；
  >   - `e`：空错误数组。

  > - `ask`：153 次，均未抛出异常（记录里没有保存每次查询的返回内容）；
  > - 结果长度：8,291 字节，与真实抓包中的 `n` 相同。但这个长度是固定的：另一次所有查询都返回假数据的对照运行，输出也是 8,291 字节。所以长度相同只说明**输出格式一致**，不能证明内容一致；
  > - VM 内存中提取到明文报告 JSON：3,755 字符，136 个 `v` 字段，`e: []`；类型为 32 个 bool、30 个 int、47 个字符串、27 个列表（`trace-real/report.json`，本地私有）。

- **截图文件**：`a-11-liteloader-conclusions.png`（一页结论 1–5，含 153 次/136 字段/离线不等于真实上报的原文）。
- **单位、分母、条件与时区**：抓包时间 2026-12-25 21:59:53–21:59:55（Asia/Shanghai，即北京时间）；响应 1,136 字节、26 个检查项、`grant` 解码 670 字节；离线 153 次 `ask`、136 个字段（32 bool/30 int/47 字符串/27 列表）、8,291 字节固定长度、3,755 字符 JSON。样本是 Windows 20.3155.1 单次抓包 + 离线 harness；**136 字段不能当作所有用户/所有请求实际回传清单**；8,291 字节长度相同也不能证明内容相同。普通 `launch` 每账号约 24 小时最多一次、`sign_in`/`grant` 路径不受该节流限制（`a-liteloadercc-conclusions.txt` L70）。
- **状态**：已找到（第三方离线口径；非官方确认的实际上传清单）。

### A6-2 “木马”定性：社区/媒体用语，不是 LiteLoaderCC 报告、WildVariable 原帖或官方文档用语

- **说法**：社区此前实测并定性为“木马”。
- **级**：L6（HN 标题）/ L5（量子位文章）/ L1（官方文档反证：未使用该词）。
- **来源 URL 与本地存档**：
  - HN item 51080837：<https://hacker-news.firebaseio.com/v0/item/51080837.json>，`a-hn-item-51080837.json`（21:51）/`a-hn-item-51080837-2158.json`（21:57）；页面 `a-hn-page-51080837.html`。
  - 量子位文章（新浪转载页）：<https://k.sina.cn/article_6105753431_16bee675701901fbij.html>；`a-qbit-trojan.html/.txt`。
  - 官方文档：`a-claude-support-fraud-test.txt`（全文未检出 `trojan`/`木马`/`spyware`/`malware`）。
  - LiteLoaderCC 报告与 WildVariable 原帖：`a-liteloadercc-conclusions.txt`、`a-risk-report-readme-en.txt`、`a-fx-wildvariable-2137028909870858703.json`（均未检出 `木马`/`trojan`/`spyware`）。
- **原语言逐字摘句**：

  HN 标题（提交者 stefan_，2026-12-28 10:32:15 北京时间提交）：

  > Anthropic engineer confirms putting a trojan in Claude Desktop

  量子位（页面时间 `12.29 08:03`，即北京时间 2026-12-29 08:03；页面 meta `article:published_time` 为 `2026-12-29 08:03:59`）：

  > 全网炸锅！Claude客户端内置木马被发现，A社远程激活，全盘扫描

  > 这不就是官方自己往客户端里装木马吗……

  > 给大家划个重点啊，虽然Addy Osmani说他们把权限关了，但你要不删Claude Desktop，那这玩意儿就还在你电脑里。

- **截图文件**：无（网页与 JSON 存档；如正文需引用夸大原句，可用文本标注出处，不建议把“木马”当事实入图）。
- **单位、分母、条件与时区**：HN 标题是提交者自拟标题，不是 Anthropic 或 Osmani 的发言；量子位是 L5 二手媒体（转载页），其“不删就还在”忽略官方“测试已对所有人关闭、代码为 inactive、更新后移除”的区别。官方 L1 与 LiteLoaderCC L3 报告不使用“木马/trojan”；LiteLoaderCC 标题与 README 使用 “risk-control”“device check”“umber-finch” 等表述。
- **状态**：部分支持（“木马”作为社区/媒体定性存在；不是技术报告或官方定性）。

### A6-3 Osmani 首次回复（署名员工，L2）

- **说法**：Anthropic Claude Code 团队 Addy Osmani 回复称，这是对部分 Claude Desktop 账号的反滥用测试，目的是抓账号农场和转售访问者，未读聊天，测试已关闭；若未来正式纳入滥用防范会说明工作原理。
- **级**：L2（署名员工发言，归给个人）。
- **来源 URL 与本地存档**：<https://api.fxtwitter.com/addyosmani/status/2137276318526148657>（公开镜像；原帖 `https://x.com/addyosmani/status/2137276318526148657`）；`a-fx-addy-2137276318526148657.json`；重排页 `a-osmani-reply-reflow.html`。
- **原语言逐字摘句**：

  > This was a test on some Claude Desktop accounts to help us catch account farms and people who resell access to Claude, which is against our policy. 
  >
  > It didn’t read your chats and we’ve turned off the test. We’ll share more about how it works if we decide to make this part of our abuse prevention.

- **截图文件**：`a-08-osmani-reply.png`（公开镜像本地重排；页面注明未改字、未加头像与附图）。
- **单位、分母、条件与时区**：原帖时间 `Sun Dec 27 19:55:57 +0000 2026` = 北京时间 2026-12-28 03:55:57；作者名 Addy Osmani，@addyosmani，简介 `Claude Code @anthropicai`，镜像标注 verified，抓取时关注者 589,721；点赞 4,887、转发 700、回复 3,264、浏览 6,931,562（平台计数随时间变）。该帖所附社区备注（community_note）由平台添加，不是 Osmani 的文字；其中 “matches a common spyware definition” 不应署给 Osmani。截图页脚说明来源为公开镜像重排（api.fxtwitter.com，2026-12-29），原始抓取未带抓取者身份参数。
- **状态**：已找到。

### A6-4 Osmani 后续补充：未参与上线、称采集“overzealous”、道歉

- **说法**：Osmani 次日补充称自己完全没有参与此次改动上线，得知后立即推动移除，认为采集过于激进；随后发帖道歉，承认透明度不足、代码超出所需。
- **级**：L2。
- **来源 URL 与本地存档**：<https://api.fxtwitter.com/addyosmani/status/2137628884996886744>、<https://api.fxtwitter.com/addyosmani/status/2137782466043654191>；`a-fx-addy-2137628884996886744.json`、`a-fx-addy-2137782466043654191.json`；`a-osmani-followup-reflow.html`、`a-osmani-apology-reflow.html`。
- **原语言逐字摘句**：

  跟进帖（`Mon Dec 28 19:16:56 +0000 2026` = 北京时间 2026-12-29 03:16:56）：

  > I had zero involvement in this change being shipped and pushed for it to be removed as soon as I learned what happened. I feel it was overzealous in what was being collected. For folks who have followed me, I deeply care about developer experience and have asked that we hold a way higher bar here.

  道歉帖（`Tue Dec 29 05:27:12 +0000 2026` = 北京时间 2026-12-29 13:27:12）：全文见 A5-3。

- **截图文件**：`a-09-osmani-followup.png`、`a-10-osmani-apology.png`。
- **单位、分母、条件与时区**：均为个人署名发言，L2；镜像抓取时跟进帖点赞 2,090、浏览 516,906；道歉帖点赞 3,916、浏览 1,865,889。官方文档与 Osmani 个人道歉在“代码比所需宽泛/不够透明”上一致，但“未参与上线”“过度采集”的表述归属 Osmani 个人。
- **状态**：已找到。

### A6-5 第三方不同数字口径：Symbolic Software 185 项能力图

- **说法**：安全机构 Symbolic Software 发布 “An Interactive Capability Map of Umber Finch, Claude's Spyware”，称反汇编 680 个字节码函数、追踪 Windows/macOS/Linux 路径共 185 个字段，并指出 LiteLoaderCC 的 Windows 离线测试产出了其中 136 个字段；只有 Anthropic 能告知是否在用户电脑上运行、请求了哪些字段及保留了什么。
- **级**：L3（安全机构原始博客页）。
- **来源 URL 与本地存档**：<https://symbolic.software/blog/2026-12-29-umber-finch/>；`a-symbolic-spyware.html/.txt` L32–L34、L50、L73、L3989–L3991。
- **原语言逐字摘句**：

  > We found 185 distinct spying capabilities in the Umber Finch program. Each mark below represents one field.

  > Claude Desktop 20.3155.1 shipped with four encrypted blocks. LiteLoaderCC recovered a WebAssembly module from one of them. We disassembled the 680 bytecode functions it runs and traced 185 fields across the Windows, macOS and Linux code paths.

  > LiteLoaderCC’s offline Windows test produced 136 of those fields. Only Anthropic can tell you whether it ran Umber Finch on your computer, which fields it requested and what it kept.

- **截图文件**：无（文本存档；网页交互图未截图）。
- **单位、分母、条件与时区**：Symbolic 的 185 是跨 Windows/macOS/Linux 代码路径的能力字段总数；LiteLoaderCC 的 136 是 Windows 20.3155.1 离线运行生成的报告字段数；两者统计范围不同，不应混写成同一数字。博客发布日期 `December 29, 2026`（页面未给时区/具体时刻）；标题使用 “Spyware” 是该机构自身的定性，不代表官方立场。
- **状态**：已找到（第三方不同口径）。

---

## A7 热度：HN 与 AIHOT（旧快照与当前值分列）

### A7-1 HN 官方文档帖 51097445（当前值）

- **说法**：HN 上官方文档帖 “Removing a fraud prevention test from Claude” 获得大量分数与评论；扫描给的是 637 分/436 评。
- **级**：L6（HN 平台数据；链接目标为 L1 官方文档）。
- **来源 URL 与本地存档**：<https://news.ycombinator.com/item?id=51097445>；<https://hacker-news.firebaseio.com/v0/item/51097445.json>；本地 `a-hn-item-51097445.json`（21:48 快照）、`a-hn-item-51097445-2158.json`（21:57 快照）、`a-hn-page-51097445.html/.txt`；`a-heat.json`（21:56:49）。
- **原语言逐字摘句**（JSON 字段值）：

  > title: `Removing a fraud prevention test from Claude`
  > score: `866`（21:57 快照；21:48 为 856）
  > descendants: `621`（21:57 快照；21:48 为 619）
  > by: `matthieu_bl`
  > time: `1798507133`（2026-12-29T01:18:53Z = 北京时间 2026-12-29 09:18:53）
  > url: `https://support.claude.com/en/articles/19289096-removing-a-fraud-prevention-test-from-claude`

- **截图文件**：无（JSON/HTML 存档）。
- **单位、分母、条件与时区**：单位：HN points 与 comments；当前快照 2026-12-29 21:48 为 856 分/619 评，21:57 为 866 分/621 评（分数与评论随时间变化）。扫描中的 637 分/436 评是更早时点值，本组未能取得当时的 JSON 快照复现，故旧值保留为“扫描快照”，当前值另列；不应把 637/436 写成当前。
- **状态**：部分支持（当前热度已核实并存档；637/436 旧快照未能复现）。

### A7-2 HN 相关帖：早期“trojan”标题帖与“自查工具”帖

- **说法**：12-28 至 12-29 HN 上多条 Umber Finch 相关帖高热度；其中一条标题使用 “trojan”，一条是检查工具。
- **级**：L6（HN 平台数据）。
- **来源 URL 与本地存档**：<https://news.ycombinator.com/item?id=51080837>、<https://news.ycombinator.com/item?id=51093851>、<https://news.ycombinator.com/item?id=51081082>；本地 `a-hn-item-51080837.json` / `-2158.json`、`a-hn-item-51093851.json` / `-2158.json`、`a-hn-page-51080837.html/.txt`、`a-heat.json`。
- **原语言逐字摘句**（JSON 字段值）：

  - 51080837：> title: `Anthropic engineer confirms putting a trojan in Claude Desktop`；by `stefan_`；score `3030`、descendants `796`（21:51）/`798`（21:57）；time `1798425135` = 2026-12-28 10:32:15 北京时间；url `https://twitter.com/addyosmani/status/2137276318526148657`。
  - 51093851：> title: `Check if Claude Desktop's hidden device check ran on your computer`；by `prototo3`；score `1030`（21:51）/`1033`（21:57）、descendants `346`；time `1798490216` = 2026-12-29 04:36:56 北京时间；url `https://github.com/LayoutXML/Umber-Finch-check`。
  - 51081082：> title: `Claude Desktop for Windows device checks: An analysis of Umber Finch`；40 分、10 评；2026-12-28 11:00:08 北京时间；链接 LiteLoaderCC 结论文档。
  - 51101985：> title: `Anthropic removes Claude feature that silently scanned your devices`；204 分、77 评；2026-12-29 19:12:53 北京时间；链接 The Verge。
  - 51102892：> title: `Claude Is Spyware`；2 分、0 评；2026-12-29 20:49:58 北京时间；链接 Symbolic Software 博客。

- **截图文件**：无（JSON/HTML 存档）。
- **单位、分母、条件与时区**：均为 HN 平台 points/comments，时间已按北京时间列出；`a-heat.json` 查询时间 2026-12-29 21:56:49，搜索窗口自 2026-12-22 21:56:49 起。51080837 的标题是提交者自拟，不是 Osmani 发言；其高热度说明“trojan”是社区传播用语，不是官方措辞。
- **状态**：已找到。

### A7-3 AIHOT 事件页与热点榜（聚合站热度指数）

- **说法**：AIHOT 上该事件热度 196、峰值 208；当前榜单情况需核对。
- **级**：L5（聚合站热度数据，非新闻事实的一手来源）。
- **来源 URL 与本地存档**：<https://aihot.news/story/66cbd83d-3929-4340-a0e4-9c3e5091a1f2>、<https://aihot.news/hot>、<https://aihot.news/>；本地 `a-aihot-story-66cbd83d.html/.txt` L33、L45–L60、L108–L148；`a-aihot-hot.html/.txt` L31–L51、L96–L104；`a-aihot-news-home.html/.txt` L38–L46；相关条目 `a-aihot-item-fwwd3r7iy5.*`、`a-aihot-item-k8hn8oclherk.*`、`a-aihot-story-31782d44.*`。
- **原语言逐字摘句**（页面文本）：

  > 6 篇报道6 个报道来源12月28日首报3 小时前更新

  > 最新进展12月29日 19:11
  > Anthropic 移除 Claude Desktop 中静默扫描设备的 Umber Finch 模块

  > 12月29日 09:10 · 1 篇报道
  > Anthropic 移除 Claude 桌面端反欺诈测试

  > 12月28日 14:39 · 4 篇报道
  > Anthropic 工程师回应 Claude Desktop 隐藏检测模块

  > 榜单热度
  > 18812月29日 21:45
  > 区间峰值
  > 20812月29日 10:20
  > 近 24 小时变化
  > +110%较 12月28日 21:45 · 回算

  > 过去 48 小时，有 31 个账号或机构报道、讨论了这件事，最近 6 小时新增 2 个。
  > 4 篇近期报道·热点榜第 1 名

  热点榜页面（`12月29日 21:50 更新`）：

  > NO.01↓ 2.3% Anthropic 回应 Claude Desktop 隐藏检测模块并已移除 …… 188 热度指数
  > NO.05 Anthropic 就 Claude 应用指纹检测致歉并停用 …… 48↑ 4.3%

- **截图文件**：无（HTML/文本存档；页面可重截，但非本次候选图 01–12）。
- **单位、分母、条件与时区**：AIHOT 热度指数是聚合站自有指标，不是浏览量/点赞数；其说明称“同一家重复发只算一次，越近的讨论分量越重，每过 24 小时减半”，不代表报道质量（`a-aihot-hot.txt` L178–L180）。事件页 21:45 快照：当前 188、区间峰值 208（10:20）、近 24 小时 +110%；首报 12-28 14:39，最近更新 12-29 19:11；热点榜 21:50 时为第 1 名，致歉事件单独条目 48 热度第 5。扫描的 196 未能在 21:45 页面复现（页面为 188，峰值 208 与扫描一致）；AIHOT 页面未标时区，按页面显示时间记录（本机/北京时间为 21:45 抓取）。
- **状态**：部分支持（峰值 208、榜单与时间线已核；196 为旧时点快照，当前页面为 188）。

### A7-4 工具查询与 Reddit 失败记录

- **说法/工具动作**：运行 `barking heat docs/2612/1230 a --hn "Umber Finch" --hn "Claude Desktop fraud test" --hn "Anthropic Claude Desktop" --reddit "Umber Finch"`。
- **级**：工具日志（辅助）。
- **来源 URL 与本地存档**：`a-heat.json`（`fetched_bj: 2026-12-29T21:56:49+08:00`）；`a-fetch-log.jsonl`；`a-heat.json` 中 `errors` 字段。
- **原语言逐字摘句**（输出摘要）：

  > == HN「Umber Finch」：命中 5 条，取前 5
  > 51093851 1032 分 346 评 12-29 04:36 Check if Claude Desktop's hidden device check ran on your computer
  > 51101985 204 分 77 评 12-29 19:12 Anthropic removes Claude feature that silently scanned your devices
  > == HN「Claude Desktop fraud test」：命中 0 条
  > == HN「Anthropic Claude Desktop」：命中 3 条
  > 51080837 3030 分 798 评 12-28 10:32 Anthropic engineer confirms putting a trojan in Claude Desktop
  > warn: Reddit 搜索「Umber Finch」：响应不是 JSON（最终 URL https://old.reddit.com/login/?reason=lor2&dest=https%3A%2F%2Fold.reddit.com%2Fsearch.json%3Fq%3DUmber%2520Finch%26sort%3Drelevance%26t%3Dweek%26limit%3D25，Content-Type text/html; charset=utf-8，339851 字节）

- **截图文件**：无。
- **单位、分母、条件与时区**：HN 搜索窗口自 2026-12-22 21:56:49 起（近一周）；Reddit 查询被重定向到登录页，未绕过登录，无 Reddit 数据；`a-heat.json` 标记 1 个请求失败。HN 查询结果在 21:56 显示 51093851 为 1032 分、346 评，与 21:57 item JSON 的 1033 分略有差异，均为动态快照。
- **状态**：HN 已找到；Reddit 未找到（登录重定向，未获取）。

---

## A8 说法与证据、夸大原句、扫描勘误、读者影响与建议

### A8-1 说法与证据对照

- **说法**：官方已确认移除反欺诈测试、删除数据；测试运行 12 月 15–27 日，覆盖 <10% 的 Free/Pro/Max/Ultra 账号，排除 Team/Enterprise/API/终端 Claude Code；官方承认代码比测试所需更宽泛、本可能访问未收集的数据，同时否认读取聊天/文档/输入。
- **级**：L1（官方文档）。
- **来源 URL 与本地存档**：同 A1；`a-claude-support-fraud-test.txt` L52–L68、L88、L104、L108、L112–L128。
- **原语言逐字摘句**：见 A1-1、A1-2、A2-1、A2-2。
- **截图文件**：`a-01-support-top.png`、`a-02-support-broader.png`、`a-03-support-scope.png`、`a-04b-support-collected-full.png`、`a-05-support-faq-versions.png`、`a-06-support-faq-chats-delete.png`、`a-07-support-faq-mobile-umber.png`。
- **单位、分母、条件与时区**：<10% 的分母为使用 Claude Desktop 的 Free/Pro/Max/Ultra 账号；日期未注时区；代码“本可能访问未收集数据”不等于实际访问或外传；官方未在文档中使用“木马”“间谍软件”等词。官方页面 meta 更新时间 2026-12-29 08:52:55 北京时间。
- **状态**：已找到。

### A8-2 “153 次查询/136 字段/26 项检查”的证据边界

- **说法**：社区实测称模块执行 153 次系统查询、生成 136 字段报告，服务端请求 26 项检查；部分报道将其写成实际回传清单。
- **级**：L3（离线测试报告）/ L5（媒体报道转述）。
- **来源 URL 与本地存档**：同 A6-1；`a-liteloadercc-conclusions.txt` L14、L102–L115、L172–L184；`a-risk-report-readme-en.txt` L107–L111；`a-ithome-1228-1048431.txt` L86（明确提示仅离线）；`a-qq-136.txt` L55（明确提示）；`a-twn-device-check.txt` L128；`a-verge-umber.txt` L274；`a-xnhy-153.txt` L315–L319。
- **原语言逐字摘句**：

  > That report does not represent any real Claude run. The process was `node.exe`, some `given` inputs were placeholders, and the PID, versions, command line, and loaded modules belonged to the test process. It tells us what the component **can ask**, not what Claude actually **reported**.（`a-risk-report-readme-en.txt` L109）

  > 需要说明的是，153 次系统查询和 136 个字段来自 @WildVariable01 的离线测试，并不意味着已经确认所有这些信息都在实际生产环境中被上传，也不能据此推断所有 Claude Desktop 用户都受到影响。（`a-qq-136.txt` L55）

- **截图文件**：`a-11-liteloader-conclusions.png`。
- **单位、分母、条件与时区**：153 次原生查询与 136 字段是 Windows 20.3155.1 离线 harness 结果；真实抓包的一次服务端请求为 26 个检查项（12-25 21:59:53），约 2 秒后提交 20 个 facts 字段 + 8,291 字节 worker 输出；8,291 字节是固定输出长度，用假数据对照也相同，不能据此证明内容一致。结论：可写“第三方离线测试中模块具备 153 次查询能力、生成 136 字段报告；一次实抓中服务端请求 26 项检查”，不可写“所有用户/所有字段都被实际回传”。
- **状态**：已找到（第三方口径；实际回传范围官方未确认，只能写能力/单次抓包）。

### A8-3 夸大原句与出处（逐字）

- **说法**：媒体/社区标题把事件称为“木马”“间谍软件”“偷传数据”“每2秒回传”等；需要逐条看原文依据。
- **级**：L5 / L6（媒体与社交转述）；L3（安全机构博客定性）。
- **来源 URL 与本地存档**：

  - “木马”：
    - HN item 51080837 标题（L6，2026-12-28 10:32:15 北京时间提交）：`a-hn-item-51080837.json`；> `Anthropic engineer confirms putting a trojan in Claude Desktop`
    - 量子位（L5，新浪转载页，页面时间 12.29 08:03，meta 08:03:59，北京时间 2026-12-29 08:03:59）：`a-qbit-trojan.txt` L12、L40、L50；> `全网炸锅！Claude客户端内置木马被发现，A社远程激活，全盘扫描`；> `这不就是官方自己往客户端里装木马吗……`
    - 51CTO 标题（搜索线索为“Anthropic 工程师承认在 Claude Desktop 中植入木马”；抓取到 25,021 B HTML 但正文 0 非空白字符，判为 blocked，未存档正文）：`a-cto-trojan.headers`、`a-cto-trojan.html`；仅作线索，不引用正文。
    - 网易号侧栏推荐标题（L5 转载页，2026-12-29 17:35 页面，非正文）：`a-n163-metadata.txt` L74、L170；> `全网炸锅！Claude客户端内置木马被发现，A社远程激活，全盘扫描`；> `Anthropic真是太坏了！ Claude被曝偷偷检测用户电脑，连键鼠操作次数都能统计`。
  - “间谍软件”/“恶意软件”：
    - The Verge（L4，2026-12-29 11:11 UTC = 北京时间 19:11，Jess Weatherbed）：`a-verge-umber.txt` L258、L274；> `Anthropic has removed an intrusive module from the Claude Desktop app that was used to silently gather information about some users’ devices, following backlash that described the inspection feature as “spyware.”`
    - 华尔街见闻（经网易号转载，L5，页面时间 2026-12-29 08:43:03）：`a-n163-spyware.txt` L251、L253、L275、L303；> `“真间谍软件”？Anthropic被曝在Claude隐藏扫描软件，详细收集用户电脑信息`；> `安全研究者Nadim Kobeissi称该扫描器是“真正的间谍软件”，并在周日晚间写道：“Claude就是恶意软件。现在就卸载，换用其他产品。”`（注意：这是 L5 转引，Kobeissi 原帖未直接存档为证据；The Verge/TNW 另以报道方式称有人批评其为 spyware，TNW `a-twn-device-check.txt` L140：`He called the check spyware.`）
    - Symbolic Software 博客（L3，发布 `December 29, 2026`）：`a-symbolic-spyware.txt` L1、L50；标题 `An Interactive Capability Map of Umber Finch, Claude's Spyware`；> `We found 185 distinct spying capabilities in the Umber Finch program.`
  - “偷传数据”：
    - 未在已归档 A 组来源中检到该四字原句；最接近的是腾讯新闻标题（L5，2026-12-29 18:20 发布于北京）`a-qq-136.txt` L3：> `136项设备信息被扒，Claude被曝偷偷扫描用户电脑，Anthropic员工回应：已紧急关闭！`，以及华尔街见闻标题“隐藏扫描软件”（`a-n163-spyware.txt` L251）。虎嗅标题搜索线索含“偷塞‘间谍软件’”，但 `m.huxiu.com/article/4917985.html` 抓取超时失败（`a-huxiu-spyware.headers`），未取得正文存档。
  - “每2秒回传”：
    - 未找到该短语的一手或原文出处。最接近的已存档文字是新智元（L5，网易号，2026-12-28 17:39:32）`a-xnhy-153.txt` L315、L317：> `仅隔约 2秒，客户端就交回了 20个 直接上报的字段和一份密文，这次上传的数据直接绑着你的账号与组织标识。`；> `图2：登录实测回传链路，服务器点名 26 项，约 2 秒交回 20 个字段加一份密文`。其对应 LiteLoaderCC 抓包记录为 21:59:53 请求 → 21:59:55 提交（`a-liteloadercc-conclusions.txt` L102–L115），是**一次**登录交互中的请求到提交间隔约 2 秒。
- **截图文件**：无（均提供文本/JSON 存档；The Verge 等页面另存 HTML/TXT）。
- **单位、分母、条件与时区**：上述用语均为媒体标题/正文或社区标题，不是 Anthropic 官方文档或 LiteLoaderCC 技术报告的定性；L3 安全机构 Symbolic Software 也在自家博客标题使用 `Spyware`，但其字段统计口径为跨三平台 185 项，与 LiteLoaderCC 的 136 尚未同一口径。引用时应写明“某媒体/某机构称/标题称”，不要当作官方承认。
- **状态**：已找到（原文出处）；“偷传数据”“每2秒回传”作为概括/周期行为未找到一手来源，见 A8-4 与 A8-5。

### A8-4 扫描勘误与说法核查

- **勘误 1（官方文档时间）**：扫描线索称“12-29 上午发布（AIHOT 时间线约 09:10–09:18）”。核对：官方页面未显示发布日期，仅显示 `Updated today`；HTML meta `dateModified`/`lastUpdatedDate` 均为 `2026-12-29T00:52:55Z`，即北京时间 2026-12-29 08:52:55。09:10:40 是 Osmani 发帖链接该文档（`a-fx-addy-2137717905844519226.json`），09:18:53 是 HN 提交（`a-hn-item-51097445.json`），AIHOT 时间线记 09:10 有一篇报道（`a-aihot-story-66cbd83d.txt` L54）。**建议表述**：页面元数据最后更新为 08:52:55（北京），09:10 起有公开引用与 09:18 HN 讨论；“发布时间”无官方单独标注，不能把 09:10 写成文档发布时间。
- **勘误 2（HN 旧快照）**：扫描称 HN 637 分/436 评。核对：本组 21:48 快照为 856 分/619 评，21:57 为 866 分/621 评；637/436 为更早快照，未取得对应时点存档，保留为旧值而非当前值。**状态**：部分支持（旧快照未复现）。
- **勘误 3（AIHOT 热度）**：扫描称 AIHOT 热度 196（峰值 208）。核对：21:45 页面为当前 188、区间峰值 208（12-29 10:20）、近 24 小时 +110%；热点榜 21:50 为第 1 名；196 在本次 21:45 页面未复现（可能为更早时点）。**状态**：部分支持（峰值 208 已核；196 未复现）。
- **勘误 4（“每2秒回传”）**：LiteLoaderCC 报告没有“每 2 秒回传”表述；其记录为一次 21:59:53 请求、21:59:55 提交（约 2 秒）。频率相关原文：`a-liteloadercc-conclusions.txt` L70：> `普通 launch 每账号约 24 小时最多一次；sign_in / grant 路径不受该节流限制。` 以及 README L164 提到的 “Code drafts sync about once a second” 是捆绑网页代码的草稿同步说明（并明确为 bundled-code evidence，不是真实页面抓包），与 Umber Finch 回传无关。**状态**：与说法不符（作为“每 2 秒周期性回传”无依据；若仅指一次抓包中约 2 秒完成提交，则有 L3/媒体记录）。
- **勘误 5（“不删客户端木马就还在/还在传”）**：量子位原文称“你要不删Claude Desktop，那这玩意儿就还在你电脑里”（`a-qbit-trojan.txt` L50）。官方原文是 `This test has been turned off for all users. Additionally, to remove the inactive code, update Claude Desktop to the latest version.`（`a-claude-support-fraud-test.txt` L54），即测试已对所有用户关闭，未更新的客户端可能仍留有 inactive code，更新后移除；**不等于仍在运行或收集**。**状态**：与说法不符（若理解为仍在运行/收集）；若只说“更新前代码文件可能仍在设备上”，官方亦承认需更新以移除 inactive code。
- **勘误 6（“偷传数据”）**：官方 L1 称测试未读聊天/文档/输入，且 `These were hashed ... before the report was sent.`（L74）；LiteLoaderCC L3 记录一次真实抓包确实存在 21:59:53 `device_check_token` 200 响应与 21:59:55 `a:2` 提交 HTTP 204（`a-liteloadercc-conclusions.txt` L102–L115），并明确离线报告不等于真实上传内容（L14、L174）。因此“完全没有回传”与“所有 136 字段都被偷传”都不准确：可核实的是官方承认测试收集/发送了所列类别的报告、并称正删除数据；具体每台设备实际发送哪些字段官方未披露。**状态**：部分支持（有收集/提交记录；但“偷传全部 136 字段/所有用户”无一手支持，且与官方“只发送所列类别、已哈希、删除数据”表述不一致）。
- **勘误 7（“木马”作为官方/报告定性）**：官方 L1 文档、LiteLoaderCC L3 结论/README、WildVariable 原帖均未使用“木马/trojan”；“木马”见于 HN 帖子标题（L6 提交者自拟）、量子位文章（L5）及搜索线索中的 51CTO 标题。**状态**：与说法不符（若写成官方承认“木马”）；作为社区/媒体定性则已找到出处，见 A8-3。
- **勘误 8（“153 次查询/136 字段”当成实际回传清单）**：官方 FAQ 仅列 7 类并称 `details varied by device, but included`，未提 153/136/26；LiteLoaderCC 明确离线报告不等于真实上报；一次实抓服务端请求 26 项。**状态**：部分支持（能力与离线报告数字有 L3 依据；“实际回传全部 136 字段”缺乏证据）。

### A8-5 “对你”可落地的建议（依据官方文档，不喊口号）

1. **确认是否受影响的范围**：桌面端测试覆盖 Free/Pro/Max/Ultra 个人计划（含工作设备上的个人账号可能被纳入），覆盖 <10% 使用 Claude Desktop 的该类账号；**Team/Enterprise、API 账号、终端 Claude Code、第三方安装、Claude for Government 未运行该测试**（官方 FAQ）。官方 FAQ 不提供逐账号查询“我是否被纳入”的入口，只重复 <10% 数据；不要依据“是否看到 Umber Finch 文件”判断是否被纳入——官方明确文件存在不等于检查运行或数据被收集（A3-3）。
2. **查版本**：官方 FAQ 只给各发布通道应达到的版本号，未写应用内查看入口；可在 Claude Desktop 的版本/关于信息中核对（具体界面以客户端为准）：
   - stable（默认通道）：20.3155.2；
   - latest：20.9373.0 或更高；
   - staggered：19.39161.8 或更高。
3. **更新桌面端**：正常会自动更新；**Linux 或组织管理更新例外**。Linux 若用 apt 安装：`sudo apt update && sudo apt upgrade`；组织管理设备请联系 IT；也可从 claude.ai/download 下载更新。更新到对应版本后，官方称会移除 inactive code。
4. **手机端**：iOS/Android 也含“similar test”相关代码，官方称已关闭、不再收集、正在删除相关数据；后续应用更新会移除代码，当前无需操作；更新可用时从 App Store/Google Play 安装，或开启自动更新。
5. **数据删除**：官方称无需操作，正在删除测试数据；有限情形下依法必须保留的除外（按隐私政策）。官方未给完成时间表。
6. **对第三方报告的态度**：153 次查询/136 字段/26 项检查是特定版本、特定离线/单次抓包口径，不等于你的设备实际回传全部 136 字段；LiteLoaderCC 已确认 20.3155.2 移除模块，但其他遥测/崩溃通道未重新审计；如想进一步核对，可阅读其验证记录（`a-risk-report-verification.txt`）与 Symbolic Software 的能力图（185 项跨平台能力字段），不要把离线能力清单等同于实际采集清单。

### A8-6 已核实的读者影响

- **已核实的读者影响**：无。未发现可核实的个人读者受影响案例；官方未提供逐账号查询是否被纳入测试的入口，也未公布删除完成时间表；官方与员工口径为：测试已对所有人关闭、数据正在删除、桌面端需更新以移除 inactive code、移动端待更新移除相关代码。读者能做的核实动作见 A8-5。

### A8-7 标题候选（仅供主执行方参考，最终标题由主执行方决定）

1. `Anthropic 承认 Claude Desktop 反欺诈测试代码“超出所需”，称已关闭并正删除数据`
2. `Anthropic 称 Claude Desktop 测试未读聊天，但代码本可访问未收集数据`
3. `“比测试所需更宽泛”：Anthropic 说明 Umber Finch 设备检查并给出移除版本`

说明：以上标题不使用境外平台名；不把“木马/间谍软件”当本方定性；不使用“偷传数据/每2秒回传”等未经一手来源支持的说法。

---

## 附：本组主要证据文件索引

| 用途 | 本地存档 | 备注 |
|---|---|---|
| 官方支持文档原页/文本 | `a-claude-support-fraud-test.html` / `.txt` / `.headers` | 抓取 2026-12-29 21:47:41；meta 08:52:55 |
| 官方发布通道文档 | `a-claude-desktop-updates-doc.html` / `.txt` | releaseChannel、Linux/Store、staggered 7–14 天 |
| 官方安装/更新日志 | `a-claude-support-install-desktop.*`、`a-claude-support-release-notes.*` | release-notes 重定向 changelog，最新 Dec 22, 2026，未提 Umber Finch |
| LiteLoaderCC 结论/README/证据 | `a-liteloadercc-conclusions.txt`、`a-risk-report-readme.txt`、`a-risk-report-readme-en.txt`、`a-risk-report-evidence-readme.txt`、`a-risk-report-asks.txt`、`a-risk-report-verification.txt`、`a-risk-report-repo-api.json`、`a-risk-report-tree.json` | 报告整理 12-25；README 更新 12-28；153 行 asks |
| Osmani 原回复/跟进/道歉 | `a-fx-addy-*.json`、`a-osmani-*-reflow.html` | 公开镜像 api.fxtwitter.com；重排截图 08/09/10 |
| WildVariable 原帖 | `a-fx-wildvariable-2137028909870858703.json` | 12-27 11:32:50 北京时间；153/136 清单 |
| HN | `a-hn-item-51097445*.json`、`a-hn-item-51080837*.json`、`a-hn-item-51093851*.json`、`a-hn-page-*.html/.txt`、`a-heat.json` | 当前 866/621；旧 637/436 未复现；trojan 帖 3030/798 |
| AIHOT | `a-aihot-story-66cbd83d.*`、`a-aihot-story-31782d44.*`、`a-aihot-hot.*`、`a-aihot-item-*.*` | 21:45 热度 188、峰值 208、+110%、榜 1 |
| 媒体/机构 | `a-ithome-1228-1048431.*`、`a-ithome-1229-1049283.*`、`a-verge-umber.*`、`a-twn-device-check.*`、`a-register-metadata.*`、`a-n163-spyware.*`、`a-qq-136.*`、`a-n163-metadata.*`、`a-xnhy-153.*`、`a-qbit-trojan.*`、`a-symbolic-spyware.*` | L4/L5/L3；51CTO/虎嗅/Neowin 失败或 blocked，见 capture-log-a |
| 截图 | `docs/2612/1230/images/a-01…a-12`（+`a-04b`、`a-04` 备选） | 浅色底；`a-sheet.png` 联系表；`a-04` 末段裁切，建议用 `a-04b` |
| 日志/索引 | `a-fetch-log.jsonl`、`a-shots-log.jsonl`、`a-heat.json`、`a-digest.md`、`text-layer/` | 详见 `capture-log-a.md` |
