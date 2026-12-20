# 1219 期取证抓取与截图记录（B 组）

时间均为北京时间（UTC+8，本机时区）。原始抓取日志：`b-fetch-log.jsonl`；热度快照：`b-heat.json`；关键词索引：`b-digest.md`。

## 一、文本与 API 抓取（`barking fetch`）

- 入口命令：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch docs/2612/1219 b /tmp/b-urls-<n>.tsv`（共 8 批，全部临时清单置于 `/tmp/`，未写入仓库）。
- 抓取时段：2026-12-20 23:36:58–23:43:02 北京时间，共 52 条 URL（成功 `ok` 46 条、被拦截 `blocked` 5 条、超时失败 `failed` 1 条）。
- 索引刷新：`cargo run --release --manifest-path tools/barking/Cargo.toml -- digest docs/2612/1219 b "MITNC;MIT + NO CLAUDE;the-shop;Anthropic" "OSD;source-available;4(3);2019/790;NOASSERTION;Other" "Details: [bio];Opus 5.5;Opus 5;Fable;LSVP;safeguards;false positive" --brief`（26 份文本，3 组关键词，累计命中 1536 行，`b-digest.md` 28,926 B / 28.2 KB）。

| 存档前缀 | URL | HTTP 状态 | 结果 | 原始体大小 | 文本行数 | 抓取时刻（北京） | 用途与说明 |
|---|---|---|---|---|---|---|---|
| `b-mitnc-readme` | `https://raw.githubusercontent.com/the-shop/mitnc/main/README.md` | 200 | ok | 4.6 KB | 88 | 23:36:59 | L1 B1/B2 核心一手：自述非 OSI 开源（OSD §5）、source-available、robots.txt 局限、非法律建议 |
| `b-mitnc-license` | `https://raw.githubusercontent.com/the-shop/mitnc/main/LICENSE` | 200 | ok | 5.0 KB | 88 | 23:37:00 | L1 B1/B2 核心一手：MITNC-1.0 全文（Section 1–3、EU DSM Art. 4(3)、2(a)–(d)） |
| `b-mitnc-repo` | `https://github.com/the-shop/mitnc` | 200 | ok | 228.7 KB | 421 | 23:37:00 | L1 仓库页面快照 |
| `b-mitnc-api` | `https://api.github.com/repos/the-shop/mitnc` | 200 | ok | 6.5 KB | —（JSON） | 23:37:00 | L1 核实 `created_at`（12-19 13:24:49Z）、9,320 stars、250 forks、`license: Other / NOASSERTION` |
| `b-mitnc-contents` | `https://api.github.com/repos/the-shop/mitnc/contents` | 200 | ok | 1.6 KB | —（JSON） | 23:37:01 | L1 核实仓库仅含 `LICENSE` 与 `README.md` 两文件 |
| `b-mitnc-commits` | `https://api.github.com/repos/the-shop/mitnc/commits?per_page=50` | 200 | ok | 1.4 KB | —（JSON） | 23:37:02 | L1 核实全库唯一提交 `c60939f0`（Mladen Lotar，12-19 13:24:35Z） |
| `b-mitnc-org` | `https://api.github.com/users/the-shop` | 200 | ok | 1.4 KB | —（JSON） | 23:40:39 | L1 核实发布组织 The Shop（Osijek, Croatia Web 开发机构） |
| `b-mitnc-pulls` | `https://api.github.com/repos/the-shop/mitnc/pulls?state=all&per_page=30` | 200 | ok | 402.0 KB | —（JSON） | 23:40:41 | L1 核查社区跟进 PR 生态（含 strict 变体与工具） |
| `b-mitnc-issues` | `https://api.github.com/repos/the-shop/mitnc/issues?per_page=20` | 200 | ok | 141.6 KB | —（JSON） | 23:40:38 | L1 核查社区 issue 讨论 |
| `b-mitnc-pr4` | `https://api.github.com/repos/the-shop/mitnc/pulls/4` | 200 | ok | 20.0 KB | —（JSON） | 23:41:31 | L1 核实 `Priestru` 提议把排除扩大到使用 Claude 的个人/工具（open 未合并） |
| `b-gh-search-mitnc` | `https://api.github.com/search/repositories?q=LicenseRef-MITNC-1.0+in:readme,description&per_page=5` | 200 | ok | 30.6 KB | —（JSON） | 23:41:30 | L1 GitHub API 实测采用量（`total_count: 600`，`the-shop/mitnc` 升至 9,358 stars） |
| `b-gh-search-llmasm` | `https://api.github.com/search/repositories?q=llm.asm+in:name&sort=stars&per_page=5` | 200 | ok | 31.8 KB | —（JSON） | 23:41:31 | L1 核实 `alesha-pro/llm.asm`（9,177 stars，`license: Other`） |
| `b-llmasm-license` | `https://raw.githubusercontent.com/alesha-pro/llm.asm/main/LICENSE` | 200 | ok | 5.1 KB | 88 | 23:42:11 | L1 实测 `alesha-pro/llm.asm` 根目录 `LICENSE` 已切换为 `MITNC-1.0` |
| `b-osi-osd` | `https://opensource.org/osd` | 403 | blocked | 3.2 KB | — | 23:37:00 | 直连返回 HTTP 403 Forbidden（防爬拦截）；已改采 Wayback 存档 |
| `b-osi-osd-wayback` | `https://web.archive.org/web/20260101000000/https://opensource.org/osd` | 200 | ok | 185.4 KB | 262 | 23:39:27 | L1 补抓 OSI Open Source Definition v1.9 全文（L100–106 核实 §5 与 §6 原句） |
| `b-eurlex-dsm-2019-790` | `https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32019L0790` | 202 | blocked | 2.0 KB | — | 23:41:30 | 直连返回 HTTP 202 挑战页（0 字符）；已改采 Wayback 存档 |
| `b-eurlex-dsm-wayback` | `https://web.archive.org/web/20260101000000/https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32019L0790` | 200 | ok | 277.8 KB | 1103 | 23:42:23 | L1 补抓欧盟 Directive (EU) 2019/790 原文（L530–541 核实 Article 4(3)–(4)） |
| `b-hn-50966598` | `https://hn.algolia.com/api/v1/items/50966598` | 200 | ok | 242.2 KB | —（JSON） | 23:37:02 | L6 B3 核心：MITNC HN 帖完整树（2,019 分、480 评，12-20 00:14:51 北京） |
| `b-hn-50966598-web` | `https://news.ycombinator.com/item?id=50966598` | 200 | ok | 685.9 KB | 3752 | 23:37:02 | L6 HN 50966598 网页存档 |
| `b-hn-50968353-web` | `https://news.ycombinator.com/item?id=50968353` | 200 | ok | 746.0 KB | 4012 | 23:37:05 | L6 B4 核心：Opus 5.5 生物拒答 HN 帖网页存档（JSON 由 `barking heat` 同步存为 `b-hn-50968353.json`） |
| `b-anthropic-expanding-safeguards` | `https://www.anthropic.com/news/expanding-safeguards-ai-research` | 200 | ok | 166.1 KB | 149 | 23:40:08 | L1 首次连接断开后自动重试成功；MITNC 导火索原文（2026-12-18） |
| `b-claude-support-opus55` | `https://support.claude.com/en/articles/16049681-why-claude-switched-models-in-your-conversation-with-opus-5-or-opus-5-5` | 200 | ok | 235.3 KB | 231 | 23:37:50 | L1 B4 核心一手：Opus 5.5 生物分类器回退 Opus 5、全上下文扫描、LSVP 与预拒答计费 |
| `b-claude-support-fable` | `https://support.claude.com/en/articles/15363606-why-claude-switched-models-in-your-conversation-with-fable-models` | 200 | ok | 236.0 KB | 216 | 23:37:50 | L1 对照 Fable 系列安全分类器回退规则 |
| `b-claude-support-science` | `https://support.claude.com/en/articles/16563838-get-started-with-claude-science` | 200 | ok | 200.0 KB | 97 | 23:39:14 | L1 核实 Claude Science 覆盖范围 |
| `b-claude-support-8106465` | `https://support.claude.com/en/articles/8106465` | 200 | ok | 201.2 KB | 99 | 23:43:02 | L1 Claude Code 报错链接指向页《Our Approach to User Safety》 |
| `b-anthropic-opus55` | `https://www.anthropic.com/claude-opus-5-5` | 200 | ok | 490.3 KB | 626 | 23:37:49 | L1 Opus 5.5 发布页（L61、L554–562 生物安全护栏与 LSVP 说明） |
| `b-anthropic-fable-bio` | `https://www.anthropic.com/news/improving-fable-5-s-biology-safeguards` | 200 | ok | 157.1 KB | 131 | 23:37:49 | L1 2026-08-07 生物安全分类器迭代博客（承认刻意宽拦及不可避免存在误报） |
| `b-anthropic-lsvp` | `https://www.anthropic.com/news/life-sciences-verification-program` | 200 | ok | 164.7 KB | 176 | 23:40:08 | L1 2026-09-17 LSVP 公告（不支持个人计划、需 30 天留存数据离线监控） |
| `b-claude-docs-refusals` | `https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback` | 200 | ok | **1,267.7 KB（1,298,170 B，>1 MB）** | 1942 | 23:40:08 | L1 API 拒答与回退开发者文档（`bio` 分类、预拒答计费 `Yes`）；**`.html` 超 1 MB，须主执行方归档留意**（`.txt` 仅 90 KB） |
| `b-cc-issue-93533` / `-comments` | `https://api.github.com/repos/anthropics/claude-code/issues/93533`（及 `/comments`） | 200 | ok | 11.5 KB / 5.2 KB | —（JSON） | 23:39:13 | L6 官方仓库生物误报工单实录与 bot 自动关闭核验 |
| `b-cc-issue-96924` / `-comments` | `https://api.github.com/repos/anthropics/claude-code/issues/96924`（及 `/comments`） | 200 | ok | 6.7 KB / 5.2 KB | —（JSON） | 23:42:11 / 23:43:00 | L6 实录 Claude Code 官方报错横幅 `"We're improving these safeguards..."` + `Details: [bio]`；仅 bot 关单 |
| `b-cc-issue-101274` / `-comments` | `https://api.github.com/repos/anthropics/claude-code/issues/101274`（及 `/comments`） | 200 | ok | 6.6 KB / 5.2 KB | —（JSON） | 23:42:11 / 23:43:01 | L6 实录 Opus 5.5 触发 `[bio]` 回退 Opus 5 横幅；仅 bot 标 stale |
| `b-cc-issue-101974` | `https://api.github.com/repos/anthropics/claude-code/issues/101974` | 200 | ok | 7.3 KB | —（JSON） | 23:42:11 | L6 关联安全分类器误报工单对照 |
| `b-cc-issue-103049` / `-comments` | `https://api.github.com/repos/anthropics/claude-code/issues/103049`（及 `/comments`） | 200 | ok | 7.0 KB / 5.2 KB | —（JSON） | 23:39:13 | L6 2026-10-17 Opus 5.5 `[bio]` 误报工单；仅 bot 关单 |
| `b-cc-issue-106995` | `https://api.github.com/repos/anthropics/claude-code/issues/106995` | 200 | ok | 14.4 KB | —（JSON） | 23:43:00 | L6 2026-11-03 Opus 5.5 `[bio]` 误报工单对照 |
| `b-cn-sina-1` | `https://t.cj.sina.cn/articles/view/7879923942/1d5ae18e602002jcqi` | 200 | ok | 45.9 KB | 260 | 23:37:52 | L5 中文媒体失真样本（新浪财经/看点资讯 12-20 11:31）：**误称「排他性开源协议」、夸大「代码级封锁」「切断底层代码库访问权限」** |
| `b-cn-smzdm` | `https://post.m.smzdm.com/p/a95kvd6e/` | 200 | ok | 161.1 KB | 157 | 23:41:38 | L5 中文社区汇总样本（什么值得买 12-20 21:32，转引华尔街见闻/techweb）：称「照常授予 MIT 开源权限」、未提非 OSI 开源 |
| `b-cn-sohu-1` | `https://m.sohu.com/a/1117436201_129720` | 200 | ok | 24.5 KB | 105 | 23:37:50 | L5 中文媒体对照（机器之心Pro 12-20 19:08）：准确指出 source-available、提及 MITNC Pulse 与 PR #4 |
| `b-cn-163-1` | `https://www.163.com/dy/article/LEK6GKKH0511AQHO.html` | 200 | ok | 188.4 KB | 1235 | 23:37:50 | L5 网易订阅转载机器之心Pro 全文 |
| `b-cn-sohu-2` | `https://m.sohu.com/a/1117381911_114760` | 200 | ok | 15.2 KB | 19 | 23:37:51 | L5 中文媒体对照（IT之家经搜狐 12-20 15:09）：准确指出非 OSI 开源、GitHub 标「其他/自定义」 |
| `b-cn-panews` | `https://www.panewslab.com/zh/articles/01a2930d-1cde-708c-8400-8c88b40e8501` | 200 | ok | 188.2 KB | 165 | 23:39:13 | L5 PANews 快讯对照 |
| `b-cn-36kr` | `https://www.36kr.com/newsflashes/4120226075627525` | 200 | blocked | 24.8 KB | — | 23:37:54 | 36氪快讯页 JS 渲染/反爬，正文仅 54 非空白字符，无 `.txt` |
| `b-cn-menews` | `https://www.me.news/contents/338967` | 200 | blocked | 7.0 KB | — | 23:39:14 | SPA 前端渲染，正文仅 23 非空白字符，无 `.txt` |
| `b-en-aiweekly` | `https://aiweekly.co/alerts/the-shop-ships-mitnc-license-barring-anthropic-from-mit-rights` | 200 | ok | 31.1 KB | 142 | 23:37:52 | L5 英文快讯对照（12-19 17:00 UTC），表述准确 |
| `b-en-toolai` | `https://www.toolai.io/info/adding-the-mitnc-1-0-no-claude-license-check-package-metadata-and-oss-rules-first` | 200 | ok | 41.6 KB | 193 | 23:41:31 | L5 英文技术解说对照，详述 SPDX/Cargo/npm 报错与非开源代价 |
| `b-en-winzheng` | `https://www.winzheng.com/en/article/claude-opus-55-bio-safeguard-blocks-bioinformatics-research` | 200 | ok | 60.0 KB | 252 | 23:41:32 | L5 英文编译样本（涉 B4）：**将 Anthropic 自家模型 Fable 5.2 误写为竞争对手（`Competitor Fable 5.2`）** |
| `b-en-mlq` | `https://mlq.ai/news/developers-publish-mit-no-claude-license-after-anthropic-research-block/` | 403 | blocked | 5.5 KB | — | 23:37:51 | HTTP 403 Forbidden（Cloudflare 拦截），无 `.txt` |
| `b-en-explainx` | `https://explainx.ai/blog/mit-no-claude-license-mitnc-anthropic-excluded-github-hacker-news-december-2026` | — | failed | — | — | 23:38:50 | 请求全局超时未取得响应 |

## 二、热度检索（`barking heat`）

- 命令：`cargo run --release --manifest-path tools/barking/Cargo.toml -- heat docs/2612/1219 b --hn "mitnc" --hn "MIT + NO CLAUDE" --hn "Opus 5.5" --reddit "mitnc" --reddit "NO CLAUDE" --item 50968353`（2026-12-20 23:35:36 北京，写入 `b-heat.json` 与 `b-hn-50968353.json`）。
- HN：
  - `50966598`（`MIT + NO CLAUDE License (MITNC-1.0)`）：**2,019 分、480 评**，提交于 `2026-12-20 00:14` 北京（完整评论树另经 `barking fetch` 存入 `b-hn-50966598.json`）。
  - `50968353`（`Tell HN: Opus 5.5 refuses to work on any “biology-adjacent” code`）：**1,658 分（条目接口 1,657 分）、500 评**，提交于 `2026-12-20 02:29` 北京（完整评论树存入 `b-hn-50968353.json`）。
  - 顺带检出 `50933107`（`Tell HN: Opus5.5 safeguards trigger when asking about Huawei GPU, local models`，12-17 17:18 北京，756 分 352 评）。
- Reddit：**失败（2 组）**。`old.reddit.com/search.json` 未登录访问被重定向至 `https://old.reddit.com/login/?reason=lor2&...` 返回 `text/html`，已记入 `b-heat.json` 的 `errors`。按纪律未登录、未读取本机浏览器 Cookie。

## 三、失败与拦截项汇总

1. `b-osi-osd`（`https://opensource.org/osd`）：HTTP 403 Forbidden → **已通过 Wayback Machine（`b-osi-osd-wayback`）补齐完整官方原文**。
2. `b-eurlex-dsm-2019-790`（`https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32019L0790`）：HTTP 202 反爬挑战页 → **已通过 Wayback Machine（`b-eurlex-dsm-wayback`）补齐完整欧盟指令原文**。
3. `b-cn-36kr`、`b-cn-menews`、`b-en-mlq`、`b-en-explainx`：4 条二手媒体页分别因 JS 渲染、403 或超时未成文本；已由其余 7 条成功抓取的中英文媒体样本（新浪财经、什么值得买、机器之心Pro、IT之家、PANews、AI Weekly、ToolAI.io、Winzheng）充分覆盖，不影响核心取证。
4. `barking heat` Reddit 通道（`mitnc`、`NO CLAUDE`）：未登录被重定向至登录页，未绕过。

## 四、截图与批注底图

- 本轮不执行 `barking shot` 截图；B 组候选批注图（B-13 至 B-20，位于 B 组 13–24 号段）均已在 `evidence-b.md` 第六节逐字记录原语言摘句并全部注明「后补」。

## 五、文件体积与合规核对

- **> 1 MB 文件提示**：经 `find docs/2612/1219/sources/ -maxdepth 1 -name 'b-*' -size +1048576c` 排查，仅 **1 个文件超过 1 MB**：
  - `docs/2612/1219/sources/b-claude-docs-refusals.html`（**1,298,170 字节 / 1.24 MB**，其派生文本 `b-claude-docs-refusals.txt` 为 90 KB）。
  - 其余全部 B 组文件均小于 1 MB（次大为 `b-hn-50968353-web.html` 746 KB、`b-hn-50966598-web.html` 686 KB、`b-anthropic-opus55.html` 490 KB）。
- **纪律合规**：全部材料采自公开 URL，未登录、未互动、未绕过付费墙或反爬、未读取本机浏览器 Cookie；临时清单置于 `/tmp/b-urls-*.tsv`，未写入仓库；仅写入 `docs/2612/1219/sources/` 下 B 组文件，未写正文、未修改其他组文件、未 commit/push/删除。
