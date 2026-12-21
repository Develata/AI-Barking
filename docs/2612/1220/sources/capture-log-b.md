# 1220 期取证抓取与截图记录（B 组）

时间均为北京时间（UTC+8，本机时区）。原始抓取日志：`b-fetch-log.jsonl`；热度快照：`b-heat.json`；关键词索引：`b-digest.md`。

## 一、文本与 API 抓取（`barking fetch`）

- 入口命令：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch docs/2612/1220 b /tmp/b-urls-<n>.tsv`（共 4 批，全部临时清单置于 `/tmp/`，未写入仓库）。
  - 注：第 1 批清单名称误含 `b-` 前缀，工具自动加组前缀后生成 `b-b-*` 文件；按规则未做删除，后续第 2–4 批已改用无前缀名称。
- 抓取时段：2026-12-21 21:51:00–21:53:40 北京时间，共 23 条 URL（成功 `ok` 19 条、被拦截 `blocked` 3 条、失败 `failed` 1 条）。
- 索引刷新：`cargo run --release --manifest-path tools/barking/Cargo.toml -- digest docs/2612/1220 b "Punctual;watch;IDOR;is_public;Koeck" "31,337;September 7;November 19;November 28;December 3;December 19" "retest;offline;owner;confirmed;successful" --brief`（18 份文本，3 组关键词，累计命中 218 行，`b-digest.md` 16,675 B / 16.3 KB）。

| 存档前缀 | URL | HTTP 状态 | 结果 | 原始体大小 | 文本行数 | 抓取时刻（北京） | 用途与说明 |
|---|---|---|---|---|---|---|---|
| `b-b-koeck-writeup` | `https://paul.koeck.dev/writeups/gemini-chat-titles` | 200 | ok | 93,097 B (91 KB) | 439 | 21:51:01 | L1 核心一手原文：技术机理、字段 JSON、11-28 复测验证局限、时间线与 `$31,337` 赏金 |
| `b-koeck-writeups-index` | `https://paul.koeck.dev/writeups` | 200 | ok | 40,531 B (40 KB) | 106 | 21:52:21 | L1 作者报告索引页，核实 `critical`、`Reward $31,337` 与 `Dec 19, 2026` 署日 |
| `b-koeck-about` | `https://paul.koeck.dev/about` | 200 | ok | 45,828 B (45 KB) | 113 | 21:52:21 | L1 作者身份页，核实维也纳背景、GitHub/X/Bugcrowd/Google Bug Hunters 关联账号 |
| `b-b-hn-50980867-web` | `https://news.ycombinator.com/item?id=50980867` | 200 | ok | 319,677 B (312 KB) | 1,695 | 21:51:02 | L6/L2 HN 热帖网页存档（815 分、217 评，含作者 `pauxel` 回复） |
| `b-b-hn-50970851-web` | `https://news.ycombinator.com/item?id=50970851` | 200 | ok | 4,284 B (4.2 KB) | 15 | 21:51:02 | L6 作者自发 HN 帖网页存档（`pauxel`，12-20 06:20 北京，3 分 0 评） |
| `b-b-hn-50970851` | `https://hn.algolia.com/api/v1/items/50970851` | 200 | ok | 322 B | —（JSON） | 21:51:01 | L6 HN 50970851 元数据 JSON |
| `b-google-bughunters-profile` | `https://bughunters.google.com/profile/f9f0566d-7a1a-4d9e-b230-4b96fb02737d` | 200 | blocked | 3,448 B (3.4 KB) | — | 21:52:21 | Angular SPA 需 JS 渲染（正文仅 26 非空白字符），无 `.txt` |
| `b-google-vrp-rules` | `https://bughunters.google.com/about/rules/google-friends/google-and-alphabet-vulnerability-reward-program-vrp-rules` | 200 | blocked | 3,831 B (3.7 KB) | — | 21:52:21 | Angular SPA 需 JS 渲染（正文仅 70 非空白字符），无 `.txt` |
| `b-google-vrp-wayback` | `https://web.archive.org/web/20260101000000/https://bughunters.google.com/about/rules/google-friends/google-and-alphabet-vulnerability-reward-program-vrp-rules` | 200 | ok | 13,690 B (13 KB) | 40 | 21:53:30 | Wayback 存档仍为 SPA 壳页（仅 865 B 文本，未含 VRP 奖金表正文） |
| `b-google-ai-vrp-wayback` | `https://web.archive.org/web/20260101000000/https://bughunters.google.com/about/rules/google-friends/ai-vulnerability-reward-program-rules` | 200 | ok | 13,391 B (13 KB) | 40 | 21:53:31 | Wayback 存档仍为 SPA 壳页（仅 778 B 文本，未含 AI VRP 规则正文） |
| `b-en-mlq` | `https://mlq.ai/news/gemini-bug-let-signed-out-users-stream-other-peoples-chat-titles-researcher-says/` | 403 | blocked | 5,655 B (5.5 KB) | — | 21:52:21 | 直连返回 HTTP 403 Forbidden（防爬拦截），无 `.txt` |
| `b-en-mlq-wayback` | `https://web.archive.org/web/20261221000000/https://mlq.ai/news/gemini-bug-let-signed-out-users-stream-other-peoples-chat-titles-researcher-says/` | 404 | failed | 5,630 B (5.5 KB) | — | 21:53:40 | Wayback 未收录该 12-21 新文章（HTTP 404），无 `.txt` |
| `b-en-cybersecuritynews` | `https://cybersecuritynews.com/google-gemini-chat-titles-vulnerability/` | 200 | ok | 362,767 B (354 KB) | 326 | 21:52:21 | L4/L5 权威安全媒体对照：准确说明 `is_public`、未泄正文及 11-28 验证局限 |
| `b-en-i10x` | `https://i10x.ai/news/gemini-chat-titles-leak-punctual-feed-signed-out-google-fix` | 200 | ok | 336,012 B (328 KB) | 628 | 21:52:23 | L5 英文科技报道对照（12-21 08:45 CET）：核对 70 天周期、`$31,337` 与回归测试局限 |
| `b-en-opentools` | `https://opentools.ai/news/gemini-chat-title-leak-punctual-feed-fixed-november-19-explained` | 200 | ok | 121,970 B (119 KB) | 139 | 21:52:23 | L5 英文报道对照（12-21）：引用 HN 50980867 与 DEV Community |
| `b-en-cryptonomist` | `https://en.cryptonomist.ch/2026/12/21/google-gemini-bug-bounty/` | 200 | ok | 114,540 B (112 KB) | 329 | 21:52:22 | L5 英文媒体对照（12-21 11:34）：覆盖完整时间线与双边回归测试建议 |
| `b-en-aigovernance` | `https://aigovernance.com/news/gemini-chat-titles-were-publicly-streamed-without-authentication` | 200 | ok | 76,070 B (74 KB) | 166 | 21:52:55 | L5 失真样本：错标日期为 `2026-12-20` 且无依据断言不影响 Google Workspace 企业版 |
| `b-en-devto` | `https://dev.to/frankchu/0-logins-4-requests-gemini-titles-streamed-live-45l0` | 200 | ok | 84,172 B (82 KB) | 229 | 21:52:55 | L6 技术复现分析（12-21）：用最小模型演示前缀过滤与 `in_progress`/`completed` 2x 计数问题 |
| `b-ru-habr` | `https://habr.com/ru/articles/1123064/` | 200 | ok | 156,619 B (153 KB) | 433 | 21:52:23 | L5/L6 俄语安全长文复盘（12-21）：详析 `is_public` 与三方回归测试清单 |
| `b-cn-163` | `https://www.163.com/dy/article/LEM3B90E05318EB9.html` | 200 | ok | 193,823 B (189 KB) | 1,231 | 21:52:23 | L5 中文简报对照（网易号「Python猫」12-21 12:50 北京）：未夸大内容，略去 11-28 验证局限 |
| `b-cn-abmedia` | `https://abmedia.io/gemini-chat-titles-leak-signed-out-feed` | 200 | ok | 141,573 B (138 KB) | 372 | 21:52:55 | L5 中文媒体误差样本（鏈新聞 12-21）：称「報告也沒有公布獎金金額」，与目前可核的原文 `$31,337` 冲突 |
| `b-cn-dun` | `https://s.dun.im/space/latest/post/gemini-ceng-xie-lu-yong-hu-de-liao-tian-biao-ti-an-quan-yan-jiu-yuan-paul-koeck-yuan-ben-xiang-nong` | 200 | ok | 362,947 B (354 KB) | 108 | 21:52:56 | L6 中文社区准确译述（12-21）：完整覆盖 `$31,337`、watch 仍开启与所有者侧测试建议 |
| `b-cn-n1n` | `https://explore.n1n.ai/zh/blog/guge-gemini-yin-si-lou-dong-shen-du-fen-xi-2026-12-21` | 200 | ok | 101,835 B (99 KB) | 170 | 21:52:55 | L5 中文技术软文误差样本（12-21）：臆测 REST `summary` 路径并借事件推销聚合网关 |
| `b-google-gemini-privacy-help` | `https://support.google.com/gemini/answer/13594961?hl=en` | 200 | ok | ~86 KB (`.txt` 86,484 B) | 1,308 | 22:03（主执行方补抓） | L1 Google Gemini Apps 隐私声明（Last updated: November 16, 2026），核实面向登录用户的机密信息输入提醒（L207、L281、L503） |

## 二、热度检索（`barking heat`）

- 命令：`cargo run --release --manifest-path tools/barking/Cargo.toml -- heat docs/2612/1220 b --hn "Gemini chat titles" --hn "paul.koeck.dev" --item 50980867`（2026-12-21 21:50:36 北京，写入 `b-heat.json` 与 `b-hn-50980867.json`）。
- HN 检出 2 条（0 个请求失败）：
  - `50980867`（`I got a live feed of everyone's Gemini chat titles`，提交者 `sdko`）：**815 分、217 评**（Algolia API 返回含嵌套评论 198 条），提交于 **2026-12-21 03:52:05 北京时间**（`2026-12-20T19:52:05Z`）；线程中含作者本人账号 `pauxel` 于 2026-12-21 21:12–21:48 北京发表的 12 条补充回复。
  - `50970851`（`I Got a Live Feed of Everyone's Gemini Chat Titles`，提交者 `pauxel`）：**3 分、0 评**，提交于 **2026-12-20 06:20:23 北京时间**（`2026-12-19T22:20:23Z`）。

## 三、失败与拦截项汇总

1. `b-google-bughunters-profile`、`b-google-vrp-rules`：静态 HTTP 200 但属 Angular SPA（正文仅 26/70 非空白字符）；补抓 Wayback 镜像（`b-google-vrp-wayback`、`b-google-ai-vrp-wayback`）亦仅抓得 SPA 壳页（40 行）。按纪律未运行读取本机浏览器 Cookie 的工具，已记为缺口。
2. `b-en-mlq`（HTTP 403 Forbidden）及 `b-en-mlq-wayback`（HTTP 404 Not Found）：未获取正文；已由同题材其余 11 份成功抓取的中英文媒体/社区报道充分覆盖。

## 四、截图与批注底图

- 本轮不执行 `barking shot` 截图；B 组候选批注图（B-13 至 B-18，位于 B 组 13–24 号段）均已在 `evidence-b.md` 第六节逐字记录原语言摘句并全部注明「后补」。

## 五、文件体积与合规核对

- **> 1 MB 文件排查**：经 `find docs/2612/1220/sources/ -maxdepth 1 -name 'b-*' -size +1048576c` 检查，**无任何 `b-*` 文件超过 1 MB**（最大单文件为 `b-cn-dun.html` 362,947 B / 354 KB、`b-en-cybersecuritynews.html` 362,767 B / 354 KB、`b-en-i10x.html` 336,012 B / 328 KB、`b-b-hn-50980867-web.html` 319,677 B / 312 KB）。
- **纪律合规**：仅处理 B 组取证与交付物（`docs/2612/1220/sources/b-*`、`evidence-b.md`、`capture-log-b.md`），未触碰 A/C 组文件、未写正式正文、未修改 `docs/INDEX.md` 或 `daily-scan.md`、未执行 `git commit` / `git push` / 删除操作；全部材料采自公开访问，未登录、未绕过反爬、未读取本机浏览器 Cookie。
