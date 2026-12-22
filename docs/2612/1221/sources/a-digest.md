# a 组取证索引（barking digest，2026-12-23T00:58:14+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| pluto-rce | ok | `a-pluto-rce.txt`（12 KB） | https://pluto.security/blog/ai-ides-zero-click-rce/ |
| msrc-70094 | blocked：正文过短（51 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://msrc.microsoft.com/update-guide/vulnerability/CVE-2026-70094 |
| vscode-1-145 | ok | `a-vscode-1-145.txt`（32 KB） | https://code.visualstudio.com/updates/v1_145 |
| vscode-v1-145-3-tag | ok | `a-vscode-v1-145-3-tag.txt`（7 KB） | https://github.com/microsoft/vscode/releases/tag/1.145.3 |
| gh-vscode-issue-347423 | ok | `a-gh-vscode-issue-347423.txt`（10 KB） | https://github.com/microsoft/vscode/issues/347423 |
| cn-sina-kuaikeji | ok | `a-cn-sina-kuaikeji.txt`（11 KB） | https://finance.sina.com.cn/tech/roll/2026-12-22/doc-inkeypiy2613831.shtml |
| cn-163-itleak | ok | `a-cn-163-itleak.txt`（6 KB） | https://m.163.com/dy/article/LEOGJJPS05527PMU.html |
| hn-item-50997945 | ok | `a-hn-item-50997945.txt`（5 KB） | https://news.ycombinator.com/item?id=50997945 |
| nvd-70094 | blocked：正文过短（8 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://nvd.nist.gov/vuln/detail/CVE-2026-70094 |
| vscode-workspace-trust | ok | `a-vscode-workspace-trust.txt`（42 KB） | https://code.visualstudio.com/docs/editor/workspace-trust |
| ghsa-global-70094 | failed：HTTP/1.1 404 Not Found | — | https://github.com/advisories/GHSA-3grj-pfwj-fffm |
| ghsa-vscode-70094 | ok | `a-ghsa-vscode-70094.txt`（9 KB） | https://github.com/microsoft/vscode/security/advisories/GHSA-3grj-pfwj-fffm |
| cn-163-kuaikeji | ok | `a-cn-163-kuaikeji.txt`（8 KB） | https://m.163.com/dy/article/LEOFOO9S0511CPVM.html |
| toutiao-pluto-cn | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://m.toutiao.com/article/7721932059786150409/ |
| antigravity-releases | ok | `a-antigravity-releases.txt`（8 KB） | https://antigravity.google/releases |
| antigravity-changelog | ok | `a-antigravity-changelog.txt`（161 KB） | https://antigravity.google/docs/changelog |
| positron-releases-page | ok | `a-positron-releases-page.txt`（35 KB） | https://positron.posit.co/release-notes.html |
| grok-cursor-rename | ok | `a-grok-cursor-rename.txt`（10 KB） | https://grok.com/news/cursor-is-now-grok-build |
| cursor-changelog | ok | `a-cursor-changelog.txt`（14 KB） | https://cursor.com/changelog |
| kiro-changelog | ok | `a-kiro-changelog.txt`（19 KB） | https://kiro.dev/changelog/ |
| grok-build-changelog | ok | `a-grok-build-changelog.txt`（61 KB） | https://grok.com/product/build/changelog |
| devin-changelog | ok | `a-devin-changelog.txt`（661 KB） | https://docs.devin.ai/desktop/changelog |
| kiro-ide-1-7-54 | ok | `a-kiro-ide-1-7-54.txt`（3 KB） | https://kiro.dev/changelog/ide/1-7-54/ |
| kiro-ide-1-7-25 | ok | `a-kiro-ide-1-7-25.txt`（3 KB） | https://kiro.dev/changelog/ide/1-7-25/ |
| antigravity-ide-2-10-0 | ok | `a-antigravity-ide-2-10-0.txt`（8 KB） | https://antigravity.google/releases?tab=ide&version=2.10.0 |
| huawei-cve-blog | ok | `a-huawei-cve-blog.txt`（15 KB） | https://bbs.huaweicloud.com/blogs/527508 |

热度：`docs/2612/1221/sources/a-heat.json`

## 命中

### 「CVE-2026-70094」（别名：GHSA-3grj-pfwj-fffm）

- `a-cn-163-itleak.txt`（1 处）
  - 27：…基于VS Code的多款AI编程编辑器未及时合入微软2026年11月10日修复的Restricted Mode漏洞（编号CVE-2026-70094），用户打开不受信任的文件夹即可触发攻击，属于零点击远程代码执行风险。
- `a-cn-163-kuaikeji.txt`（2 处）
  - 27：…告，Cursor、谷歌Antigravity IDE、Positron等多款主流AI编程工具存在零点击远程代码执行漏洞（CVE-2026-70094），开发者只需打开一个不可信的代码 [https://news.163.com/news/search?keyword=…
  - 31：但CVE-2026-70094打破了这道防线，恶意代码仓库可直接指定程序在打开文件夹时执行，完全跳过信任校验。而且微软早在2026年11月10日就已在…
- `a-cn-sina-kuaikeji.txt`（2 处）
  - 84：…告，Cursor、谷歌Antigravity IDE、Positron等多款主流AI编程工具存在零点击远程代码执行漏洞（CVE-2026-70094），开发者只需打开一个不可信的代码文件夹，攻击者代码就可能在弹窗询问信任前自动运行。
  - 88：但CVE-2026-70094打破了这道防线，恶意代码仓库可直接指定程序在打开文件夹时执行，完全跳过信任校验。而且微软早在2026年11月10日就已在…
- `a-gh-vscode-issue-347423.txt`（2 处）
  - 242：The security advisory can be found at GHSA-3grj-pfwj-fffm [https://github.com/microsoft/vscode/security/advisories/GH…
  - 244：…nd at https://msrc.microsoft.com/update-guide/vulnerability/CVE-2026-70094 [https://msrc.microsoft.com/update-guide/vulnerability/CVE-…
- `a-ghsa-vscode-70094.txt`（6 处，列前 3）
  - 9：…2Fgithub.com%2Fmicrosoft%2Fvscode%2Fsecurity%2Fadvisories%2FGHSA-3grj-pfwj-fffm]
  - 149：…2Fgithub.com%2Fmicrosoft%2Fvscode%2Fsecurity%2Fadvisories%2FGHSA-3grj-pfwj-fffm]
  - 191：GHSA-3grj-pfwj-fffm [/microsoft/vscode/security/advisories/GHSA-3grj-pfwj-fffm]
- `a-hn-item-50997945.txt`（1 处）
  - 18：….. [https://github.com/microsoft/vscode/security/advisories/GHSA-3grj-pfwj-fffm]
- `a-huawei-cve-blog.txt`（12 处，列前 3）
  - 1：CVE-2026-70094：Visual Studio Code 工作区信任机制绕过，打开恶意项目可能触发远程代码执行-云社区-华为云
  - 9：CVE-2026-70094：Visual Studio Code 工作区信任机制绕过，打开恶意项目可能触发远程代码执行
  - 17：[https://service.weibo.com/share/share.php?title=CVE-2026-70094：Visual Studio Code 工作区信任机制绕过，打开恶意项目可能触发远程代码执行 微软披露 VS Code …
- `a-pluto-rce.txt`（3 处）
  - 73：Watch the CVE-2026-70094 demo [https://pluto.security/wp-content/uploads/2026/12/cve…
  - 100：…ing whether the folder was trusted. Microsoft tracked it as CVE-2026-70094 [https://www.strix.ai/cve/CVE-2026-70094] (vscode#347423 [h…
  - 124：…a weaponized proof-of-concept [https://github.com/googlesky/CVE-2026-70094] exploit for CVE-2026-70094, which raises the likelihood th…
- `a-positron-releases-page.txt`（1 处）
  - 392：… debugger and the workspace trust rules for settings to fix CVE-2026-70094.

### 「1.145.3」（别名：Restricted Mode、Workspace Trust）

- `a-antigravity-changelog.txt`（3 处）
  - 181：Workspace trust [/docs/workspace-trust/]
  - 4251：… agentic chat, side-by-side diff review, artifact previews, workspace trust, and theme synchronization.
  - 4253：…active artifact previews, smart project import suggestions, workspace trust controls, and automatic Eclipse theme synchronization.
- `a-cn-163-itleak.txt`（1 处）
  - 27：…司Pluto Security发文指出，基于VS Code的多款AI编程编辑器未及时合入微软2026年11月10日修复的Restricted Mode漏洞（编号CVE-2026-70094），用户打开不受信任的文件夹即可触发攻击，属于零点击远程代码执行风险。
- `a-cn-163-kuaikeji.txt`（1 处）
  - 31：…恶意代码仓库可直接指定程序在打开文件夹时执行，完全跳过信任校验。而且微软早在2026年11月10日就已在VS Code 1.145.3版本中修复了该问题，至今已过去一个多月。
- `a-cn-sina-kuaikeji.txt`（1 处）
  - 88：…恶意代码仓库可直接指定程序在打开文件夹时执行，完全跳过信任校验。而且微软早在2026年11月10日就已在VS Code 1.145.3版本中修复了该问题，至今已过去一个多月。
- `a-devin-changelog.txt`（6 处，列前 3）
  - 615：Improved Workspace Trust handling across Remote-SSH hosts and untrusted folders.
  - 663：Improved Workspace Trust handling when starting or resuming Devin Local sessions.
  - 1181：Restricted Mode blocks restricted workspace settings written in nested obje…
- `a-gh-vscode-issue-347423.txt`（6 处，列前 3）
  - 209：1.145.3
  - 224：…malicious repository to run attacker-controlled code before Workspace Trust protected the workspace.
  - 232：The fix is available starting with VS Code 1.145.3. The fix (f25c662 [https://github.com/microsoft/vscode/comm…
- `a-ghsa-vscode-70094.txt`（5 处，列前 3）
  - 208：< 1.145.3
  - 212：1.145.3
  - 218：…malicious repository to run attacker-controlled code before Workspace Trust protected the workspace.
- `a-grok-build-changelog.txt`（1 处）
  - 606：…d of disappearing, including blocked repositories, required Workspace Trust, API Keys, custom MCP servers and personal machines.Teams
- `a-huawei-cve-blog.txt`（13 处，列前 3）
  - 32：…机制。攻击者可能通过特制项目文件，在开发者打开项目后诱导 VS Code 执行未经授权的代码。漏洞影响 VS Code 1.145.3 之前的版本，官方已发布修复。本文介绍漏洞原理、攻击条件、风险及开发者的自查和升级方法。
  - 34：…机制。攻击者可能通过特制项目文件，在开发者打开项目后诱导 VS Code 执行未经授权的代码。漏洞影响 VS Code 1.145.3 之前的版本，官方已发布修复。本文介绍漏洞原理、攻击条件、风险及开发者的自查和升级方法。
  - 42：为了降低恶意项目带来的风险，VS Code 引入了 Workspace Trust（工作区信任）机制。当用户打开来源未知的项目时，编辑器可以进入受限模式，限制部分可能执行代码的功能。
- `a-pluto-rce.txt`（4 处，列前 3）
  - 96：…hors of these files?” Until you say yes the window stays in Restricted Mode and nothing in the folder is allowed to run.
  - 98：How VS Code describes Restricted Mode: tasks are not allowed to run and debugging is disabled.
  - 100：Microsoft shipped a fix for a hole in Restricted Mode on November 10, 2026. The built-in JavaScript Debugger let …
- `a-positron-releases-page.txt`（1 处）
  - 392：…] Security: updated the bundled JavaScript debugger and the workspace trust rules for settings to fix CVE-2026-70094.
- `a-vscode-1-145.txt`（5 处，列前 3）
  - 213：Update 1.145.3: The update addresses these security issues [https://github…
  - 215：Downloads for 1.145.3
  - 219：x64 [https://update.code.visualstudio.com/1.145.3/win32-x64-user/stable]Arm64 [https://update.code.visualstud…
- `a-vscode-v1-145-3-tag.txt`（8 处，列前 3）
  - 1：Release 1.145.3 · microsoft/vscode · GitHub
  - 9：…%3A%2F%2Fgithub.com%2Fmicrosoft%2Fvscode%2Freleases%2Ftag%2F1.145.3]
  - 149：…%3A%2F%2Fgithub.com%2Fmicrosoft%2Fvscode%2Freleases%2Ftag%2F1.145.3]
- `a-vscode-workspace-trust.txt`（75 处，列前 3）
  - 1：Workspace Trust
  - 403：Workspace Trust [/docs/editing/workspaces/workspace-trust]
  - 819：Workspace Trust

### 「Cursor」（别名：Grok Build、Anysphere）

- `a-antigravity-changelog.txt`（9 处，列前 3）
  - 89：Cursor [/docs/migration/cursor/]
  - 2252：Antigravity CLI 1.5.17 adds mouse cursor placement and text selection in the full-screen prompt box,…
  - 2378：…checks alongside fixes for plugin installation, prompt undo cursor placement, and gateway tool calling.
- `a-cn-163-itleak.txt`（1 处）
  - 29：…4%BB%A3%E7%A0%81]，攻击者只需诱导用户打开一个恶意目录，就能在受害者机器上运行任意代码。受影响的产品包括Cursor等多款主流AI编程 [https://news.163.com/news/search?keyword=%E7%BC%9…
- `a-cn-163-kuaikeji.txt`（5 处，列前 3）
  - 1：打开文件夹即触发零点击攻击！Cursor与谷歌Antigravity等AI编程工具曝漏洞|cursor|代码|知名企业|编程工具|调试器|谷歌_手机网易网
  - 14：打开文件夹即触发零点击攻击！Cursor与谷歌Antigravity等AI编程工具曝漏洞
  - 27：快科技12月22日消息，据安全机构Pluto Security日前发布的研究报告，Cursor、谷歌Antigravity IDE、Positron等多款主流AI编程工具存在零点击远程代码执行漏洞（CVE-2026…
- `a-cn-sina-kuaikeji.txt`（5 处，列前 3）
  - 1：打开文件夹即触发零点击攻击！Cursor与谷歌Antigravity等AI编程工具曝漏洞_新浪科技_新浪网
  - 65：打开文件夹即触发零点击攻击！Cursor与谷歌Antigravity等AI编程工具曝漏洞
  - 67：打开文件夹即触发零点击攻击！Cursor与谷歌Antigravity等AI编程工具曝漏洞
- `a-cursor-changelog.txt`（44 处，列前 3）
  - 1：What's New in Cursor — Latest Updates & Release Notes
  - 3：Cursor is now Grok Build →
  - 7：Cursor [/home]
- `a-devin-changelog.txt`（2 处）
  - 3308：…nd:transparent;color:#64748b;font-size:12px;font-weight:500;cursor:pointer;transition:all 0.15s;white-space:nowrap;user-select…
  - 3309：…TYPE"},{"href":"/sdk/reference/CognitionAcp/types/BrowserTabCursorParams","title":"CognitionAcp.BrowserTabCursorParams","tag":…
- `a-grok-build-changelog.txt`（47 处，列前 3）
  - 1：Grok Build changelog | Grok
  - 22：Updated Dec 20, 2026. Release notes for Grok, Grok Bot, Grok Build and the Grok API, newest first.
  - 30：Grok Build [/product/build/changelog]
- `a-grok-cursor-rename.txt`（36 处，列前 3）
  - 1：Cursor is now Grok Build | Grok
  - 17：Grok BuildNews [/news]30 Nov 2026 · 3 min
  - 19：Cursor is now Grok Build
- `a-hn-item-50997945.txt`（3 处）
  - 1：Cursor, Antigravity and Positron vulnerable to zero-click RCE on f…
  - 5：[vote?id=50997945&how=up&goto=item%3Fid%3D50997945]Cursor, Antigravity and Positron vulnerable to zero-click RCE on f…
  - 7：…go [item?id=50997945] | past [https://hn.algolia.com/?query=Cursor%2C%20Antigravity%20and%20Positron%20vulnerable%20to%20zero-…
- `a-kiro-changelog.txt`（1 处）
  - 46：…ssions keep up while Kiro streams replies. Inside tmux, the cursor also no longer jumps across the screen while Kiro redraws. …
- `a-pluto-rce.txt`（10 处，列前 3）
  - 1：Exploited&Behind: Cursor and Major AI IDEs Are Vulnerable to Zero-Click RCE
  - 29：Exploited&Behind: Cursor and All Major AI IDEs Are Vulnerable to Zero-Click RCE
  - 33：Exploited&Behind: Cursor and All Major AI IDEs Are Vulnerable to Zero-Click RCE
- `a-positron-releases-page.txt`（2 处）
  - 88：…l} cells. In SQL files, Alt+Enter runs the statement at the cursor. To turn off Positron’s SQL support, use the sql.enabled [p…
  - 212：…04]] SQL: in SQL files, Alt+Enter runs the statement at the cursor and does not move the cursor. The shortcuts to run to or fr…
- `a-vscode-1-145.txt`（1 处）
  - 438：…g to. Enable this setting to insert attachment pills at the cursor in your prompt, rather than in a separate row above the inp…

### 「Kiro」

- `a-cn-163-kuaikeji.txt`（1 处）
  - 37：…的各家修复进展。其中Cognition旗下的Devin Desktop已于12月8日在3.17.16版本完成修复，亚马逊Kiro 1.7.25已包含修复组件，但尚待进一步验证。
- `a-cn-sina-kuaikeji.txt`（1 处）
  - 92：…的各家修复进展。其中Cognition旗下的Devin Desktop已于12月8日在3.17.16版本完成修复，亚马逊Kiro 1.7.25已包含修复组件，但尚待进一步验证。
- `a-kiro-changelog.txt`（48 处，列前 3）
  - 1：Changelog - Kiro
  - 7：Stay up to date with the latest updates and improvements to Kiro. Also, follow us on X [https://x.com/kirodotdev], Bluesky […
  - 21：This release retires Tab Autocomplete in Kiro for VS Code. It also fixes recipe tabs that couldn't load w…
- `a-kiro-ide-1-7-25.txt`（15 处，列前 3）
  - 1：Give Feedback from Kiro and Review Memories Before Importing - Kiro
  - 9：Give Feedback from Kiro and Review Memories Before Importing
  - 12：…explains why Approve for me hands an action back, and makes Kiro check recursive deletes before they run.
- `a-kiro-ide-1-7-54.txt`（15 处，列前 3）
  - 1：…Autocomplete Retired and Remote SSH Fixes for Linux Hosts - Kiro
  - 12：This release retires Tab Autocomplete in the Kiro IDE. It also fixes Remote SSH on RHEL 8 and Debian 10 hosts…
  - 17：Tab Autocomplete is retired in the Kiro IDE, and inline code suggestions no longer appear as you ty…
- `a-pluto-rce.txt`（3 处）
  - 128：…hen to Cognition (Devin Desktop) on November 23 and Amazon (Kiro) on November 30. Our first email to Anysphere (Grok Build) …
  - 165：Kiro
  - 188：…rsion on each machine, including Grok Build, Devin Desktop, Kiro, Antigravity IDE and the next fork your developers install.…
