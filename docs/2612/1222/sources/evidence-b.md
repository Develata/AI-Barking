# 1222 期 B 组取证：JFrog LeaderboardCoup（skills.sh 热门榜投毒）与 Vercel 公告

> - **取证范围**：主帖二。B 组由主执行方用 `barking fetch` / `barking shot` 直接完成（未派子代理），存档名 `b-*`。
> - **取证时间**：北京时间 2026-12-24 01:49–01:56（UTC+8）。
> - **本地存档根目录**：`docs/2612/1222/sources/`。
> - **抓取日志**：`b-fetch-log.jsonl`（2 条，均 ok 200：`jfrog-leaderboardcoup` 120,843 B、`vercel-bulletin` 331,335 B）、`b-shots-log.jsonl`（20 条）、`b-list.tsv`。
> - **发布/更新时刻**：JFrog 报告署期 `21 Dec, 2026`（L29），更新 #1/#2 为 22 Dec（#2 17:10 UTC，L39、L53），更新 #3 为 `23 Dec 2026, 07:30 UTC`（L37）＝北京 12 月 23 日 15:30；Vercel 公告页面署期 `21 Dec 2026`（L165）。
> - **安全边界**：只读报告与公告文本及页面存档，未打开、未下载、未解包、未运行任何技能包/加载器/样本，未访问任何 surge.sh 或 GitHub 恶意仓库。
> - **超 1 MB 检查**：两站 HTML 与 `.txt` 均小于 1 MiB。

## 说法核对表

| # | 说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B1 | JFrog 在 skills.sh 轮换榜单累计发现约 1 万个疑似涉事技能；报告标题仍写 8,000+，正文约 1 万（标题“8,000+”因 1000 字上限未写进正文） | L3 | https://research.jfrog.com/post/leaderboardcoup-skills-sh-campaign-windows-infostealer/ ；`b-jfrog-leaderboardcoup.txt` L1、L27、L57、L566 | 标题 `8,000+ “top rated” malicious skills`；L57 `About 10,000 malicious skills in total, made up of:`；L566 `Together, about 10,000 skills seen … This is a floor for what exists` | `images/jfrog-scanners-raw.png`（不含标题段） | 约数；L566 明言计数为下限 | 与说法相符 |
| B2 | 3,778 个来自 33 个 surge.sh 站点 | L3 | 同上 L59、L111、L201 | `3,778 fake skills on 33 free surge.sh sites.`；`3,778 is a floor and not a total.` | — | 33 个为研究者找到并读到 catalog 的站点；约 1.01 亿安装为页面显示计数，报告称“看起来是人为的” | 已找到 |
| B3 | 6,247 个来自 488 个 GitHub “-kit” 仓库 | L3 | 同上 L61、L564、L566 | `6,247 skills in 488 GitHub -kit repositories.` | `images/jfrog-scanners-raw.png` 表 | 488 个仓库为查看时 Hot 榜上抓到者，榜在轮换 | 已找到 |
| B4 | 仅 349 个仓库、4,628 个技能读到加载器，另 139 个仓库检查前被删或转私有 | L3 | 同上 L61、L564 | `We read the helper file in 349 of them (4,628 skills), and every one carries the loader. The other 139 repositories were deleted before we could check, but match the same pattern.` | `images/jfrog-scanners-raw.png`（L305） | 349＋139＝488 可复算；4,628 为其中确认子集 | 已找到 |
| B5 | 当时 skills.sh 页面审计栏：Gen Agent Trust Hub 5 恶意/6,066 Safe/172 Suspicious/4 无结果；Socket 628 恶意；Snyk 2,117 恶意（三列各自合计 6,247） | L3 | 同上 L294–L297、L305 | `Gen Agent Trust Hub rated all but 5 of the GitHub -kit skills safe or suspicious. Socket rated 628 of them (10%) malicious, and Snyk 2,117 (34%). A malicious rating changed nothing visible: the skills were still listed and ranked.` | `images/jfrog-scanners-raw.png` | 分母 6,247；Socket 另有 Safe 4,212、Suspicious 461、无结果 946；Snyk 另有 Safe 3,383、Suspicious 118、无结果 629；3,778 个 surge.sh 技能三家均未扫描 | 已找到 |
| B6 | azure-upgrade 确认带毒，当时页面三栏均显示 Safe | L3 | 同上 L307–L309 | `Later on 21 Dec we found another -kit repository, glade2059/godot-gdscript-kit. Its azure-upgrade page shows Safe from all three scanners. We downloaded the skill as data and checked it: it carries the same helper …` | — | 该仓库为 21 日晚些时另找到，未说明是否计入 488/6,247，正文吠点②用“另确认带毒的”与统计分开，并写“当时页面三栏均显示 Safe” | 已找到 |
| B7 | Vercel 已从该榜单和搜索下架 surge.sh 来源 | L1 | https://vercel.com/kb/bulletin/security-bulletin-malicious-agent-skills-listed-on-skills-sh ；`b-vercel-bulletin.txt` L165、L187 | `Vercel has removed surge.sh sources from the skills.sh leaderboards and search results and blocked them from future indexing.` | `images/vercel-bulletin-raw.png` | 公告页署期 21 Dec 2026；“该榜单”指 skills.sh；同时称仍在调查 GitHub 上其他技能 | 已找到 |
| B8 | 下架不删本机副本；已获审计的恶意技能常未被标恶意 | L1 | 同上 L187、L189 | `Removing a listing does not remove a skill from your machine.`；`Malicious skills that received one or more security audits were often not flagged as malicious.` | `images/vercel-bulletin-raw.png` | 两句见批注卡 `09` 两条译注，正文未直写（正文只写 Vercel 已从该榜单和搜索下架 surge.sh 来源） | 已找到 |
| B9 | JFrog 23日15:30更新称，检查时仍有涉事仓库在线 | L3 | `b-jfrog-leaderboardcoup.txt` L37、L51 | `They are now delisted (404), but the GitHub repository was still up when we checked, so it can still be installed straight from GitHub.` | — | 15:30（北京）为 Update #3 署时（23 Dec 07:30 UTC），不是检查时间；原文只写 `still up when we checked`、未给检查分钟；指 OrbitWalrusWeb8/agent-skills-kit | 已找到 |
| B10 | 自查：从安装命令或历史找源 URL，用完整主机名或 GitHub 所有者/仓库比对 JFrog 名单，命中就停用删除 | L1 | `b-vercel-bulletin.txt` L173、L175、L179 | `If you have installed a skill from skills.sh, check the source URL in your install command or shell history. Compare the full hostname or GitHub owner and repository with JFrog’s list of affected sources.`（L173）；`Stop using the skill and remove it from your agent’s skill directories.`（L179） | — | 单看技能名或后缀不足以识别（L175）；第 2 轮反向核验 BLOCKER 后补“所有者/仓库”与“从安装命令或历史找源 URL” | 已找到 |
| B11 | Windows 或挂 Windows 盘（含 WSL）按可能失陷处理：断网，换干净设备改受影响浏览器所存账号密码、撤销会话，轮换该机可访问的 API 密钥与令牌；其余 macOS/Linux 也删掉，跑过北京时间 21 日约 19:57 起的新版，主机名、用户名等可能已外传 | L1/L3 | 同上 L181、L183；`b-jfrog-leaderboardcoup.txt` L37、L47、L724 | `On Windows or Linux with a mounted Windows drive, including WSL, treat the machine as potentially compromised. Isolate it from the network. From a clean device, change passwords saved in the affected browser, revoke active sessions, and rotate API keys and tokens accessible from the machine.`；`On macOS or Linux without a mounted Windows drive, remove the skill.`；JFrog L47 `The payload now also acts on Linux and macOS (since about 11:57 UTC on 21 Dec) … it does send the machine’s hostname, username, OS, CPU architecture, Node.js version, timezone, CPU count and RAM to the operator’s relay`；L724 `In builds before 11:57 UTC on 21 Dec, on macOS or Linux without a mounted Windows drive, the payload exits before doing anything. From then on … it sends the machine’s hostname, username and system details to the operator, so treat any machine that ran it as exposed to that extent. We still recommend removing the skill.` | — | 安装本身不证明脚本已执行（L179）；第 2 轮反向核验 BLOCKER 后分界改为北京时间 21 日约 19:57（11:57 UTC＝北京 19:57），“21日后”写晚已改；正文写“受影响浏览器所存账号密码”“该机可访问的 API 密钥与令牌”对应 L181；L177→L179 为“命中即停用删除”（`Stop using the skill and remove it from your agent’s skill directories`，L179） | 已找到 |

## 关键发现与夸大点

1. 标题与正文口径差异：标题仍 `8,000+`，更新后正文 `About 10,000` 且是下限；3,778＋6,247≈10,000。
2. 当时页面审计栏不能当作安全证明：6,247 个 GitHub “-kit” 技能中 Gen Agent Trust Hub 只判 5 个恶意（6,066 个 Safe、172 个 Suspicious），Socket 628、Snyk 2,117；另确认带毒的 azure-upgrade 三家当时均显示 Safe。被判恶意也不影响当时展示与排名（L305）。证据是 JFrog 当时看到的 skills.sh 审计栏，不是三家后端对同一批技能的完整判定。
3. 攻击演进：surge.sh（3,778）→ GitHub “-kit”（6,247）→ 22 日 Cloudflare 临时隧道（16 个域名 464 个技能，L588）→ 23 日 OrbitWalrusWeb8/agent-skills-kit 先干净后加加载器（L37、L638–L640）；Linux/macOS 自 21 日 11:57 UTC 起也会回传机器信息（L47）。
4. 处置建议抄 Vercel 公告（L173–L183）并合入 JFrog 22 日更新与补救节（L47、L724）：Vercel 仍写“macOS/Linux 无挂载 Windows 盘删技能即可”，JFrog 则说 21 日约 11:57 UTC（北京 19:57）后的构建会在 macOS/Linux 回传主机名、用户名与系统信息并建议仍删除，故正文按更完整口径写“其余 macOS/Linux 也删掉，跑过北京时间21日约19:57起的新版，主机名、用户名等可能已外传”。
5. 截图：JFrog 页面 headless 分段定位（`jfrog-mid` skip 30000 无命中，`jfrog-scan` skip 12000、`jfrog-scan2` skip 10900 命中），按块 `3,5-6` 裁出 `jfrog-scanners-raw.png`（1244×1100）；Vercel `vercel-page` 900 css 宽块 22–25 过密，改 720 css 宽 `vercel-narrow` 块 16–19 得 `vercel-bulletin-raw.png`（1354×649）。

## 抓取失败 / 未完成

- 无抓取失败。未核对：扫描提到 BleepingComputer 引 9,100 个（未抓该媒报道，正文不用）；GFM 逐仓清单 CSV 未下载（只需总量口径）。
