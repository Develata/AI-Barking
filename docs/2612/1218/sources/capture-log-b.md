# 1218 期取证抓取与截图记录（B 组）

时间均为北京时间（UTC+8，本机时区）。原始抓取日志：`b-fetch-log.jsonl`；热度快照：`b-heat.json`；关键词索引：`b-digest.md`。

## 一、文本抓取（`barking fetch`）

- 入口命令：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch docs/2612/1218 b /tmp/b-urls-<n>.tsv`（共 6 批，全部临时清单置于 `/tmp/`，未写入仓库）。
- 抓取时段：2026-12-20 01:35:22–01:38:23 北京时间。
- 索引刷新：`cargo run --release --manifest-path tools/barking/Cargo.toml -- digest docs/2612/1218 b "Etched;Sohu;first-gen" "Kimi;DeepSeek;MLA;KDA" "roofline;97%;28;14.2;116%;21.25%;0.999;0.015;43" --brief`（22 份文本，累计命中 456 行，`b-digest.md` 24 KB）。

| 存档前缀 | URL | HTTP 状态 | 结果 | 原始体字节 | 文本行数 | 抓取时刻（北京） | 用途与说明 |
|---|---|---|---|---|---|---|---|
| `b-openai-etched` | `https://openai.com/index/faster-inference-with-etched` | 200 | ok | 345 KB | 235 | 01:35:22 | L1 核心一手来源；正文 L35–92；`.html` 内含 4 张 Vega-Lite 图表完整原始 JSON |
| `b-openai-rss` | `https://openai.com/news/rss.xml` | 200 | ok | 890 KB（911,842 B） | —（XML） | 01:37:37 | L1 核对 RSS `<pubDate>`（`Fri, 18 Dec 2026 00:00:00 GMT`）与摘要 |
| `b-etched-home` | `https://www.etched.com/` | 200 | ok | 161 KB | 188 | 01:35:22 | L1 核对 Etched 芯片命名（无 Sohu）、TSMC N4P、天使投资人名单 |
| `b-etched-progress` | `https://www.etched.com/progress` | 200 | ok | 75 KB | 64 | 01:35:48 | L1 核查 Etched 官网有无 2026-12 同步公告（最新仅至 2026-08-18） |
| `b-etched-zero-to-one` | `https://www.etched.com/progress/from-zero-to-one` | 200 | ok | 61 KB | 46 | 01:36:34 | L1 核对首批机柜交付 Jane Street 与 `self-improving kernel agents` |
| `b-etched-clusters` | `https://www.etched.com/progress/frontier-inference-clusters` | 200 | ok | 68 KB | 66 | 01:38:00 | L1 核对 Etched 架构命名（LVI/CSM、first rack-scale product） |
| `b-etched-accelerating` | `https://www.etched.com/progress/accelerating-inference` | 200 | ok | 62 KB | 40 | 01:38:00 | L1 核对 Etched 首代硬件部署实验室与 `recursive kernel generation` |
| `b-etched-mediakit` | `https://www.etched.com/media-kit` | 200 | ok | 86 KB | 56 | 01:38:00 | L1 核对 Etched 媒体资料包（无 12 月新稿） |
| `b-etched-blog` | `https://www.etched.com/blog` | 200（页面内容为 404） | ok（空/404 页） | 37 KB | 27 | 01:35:22 | 站内无 `/blog` 栏目，页面正文显示 `404 This page could not be found` |
| `b-etched-blog-post` | `https://www.etched.com/blog-posts/etched-and-openai` | 404 | failed | 36 KB | — | 01:35:22 | 探测性 URL，HTTP 404 Not Found，无 `.txt` |
| `b-ithome` | `https://www.ithome.com/1/044/481.htm` | 200 | ok | 27 KB | 173 | 01:36:34 | L5 中文媒体样本（2026-12-19 13:06:47）；标题省去硬件与并发前提、正文含病句 |
| `b-163-1` | `https://www.163.com/dy/article/LEH0AM9D0511B8LM.html` | 200 | ok | 184 KB | 1180 | 01:36:34 | L5 网易号转载 IT之家全文（13:21:07） |
| `b-ifeng` | `https://tech.ifeng.com/c/8yyuRlLlgC9` | 200 | ok | 209 KB | 101 | 01:36:34 | L5 凤凰网大风号转载 IT之家全文（13:12:14） |
| `b-sohu-1` | `https://m.sohu.com/a/1116996733_114760` | 200 | ok | 20 KB | 53 | 01:38:17 | L5 搜狐号转载 IT之家全文（13:06） |
| `b-sohu-2` | `https://m.sohu.com/a/1117073903_362225` | 200 | ok | 16 KB | 35 | 01:38:17 | L5 搜狐号 ITBEAR 改写（16:49）；**抄错表格致并发与提速数字严重失真** |
| `b-cnbeta` | `https://www.cnbeta.com.tw/articles/tech/1591562.htm` | 200 | ok | 46 KB | 206 | 01:36:34 | L5 中文编译（16:43），相对贴近原文 |
| `b-163-2` | `https://www.163.com/dy/article/LEHE65KK0511BLFD.html` | 200 | ok | 183 KB | 1163 | 01:36:34 | L5 网易号转载 cnBeta（17:23:19） |
| `b-cnbeta-2` | `https://www.cnbeta.com.tw/articles/tech/1591536.htm` | 200 | ok | 46 KB | 222 | 01:37:20 | L5 cnBeta 转载凤凰网科技（16:17）；标题隐去 Etched 硬件 |
| `b-itsdw` | `https://www.itsdw.cn/news/62957.html` | 200 | ok | 40 KB | 196 | 01:37:20 | L5 IT时代网（11:10:31）；标题隐去 Etched 硬件 |
| `b-cnyes` | `https://news.cnyes.com/news/id/6699174` | 200 | ok | 175 KB | 206 | 01:36:34 | L5 鉅亨网转 BlockBeats 律动财经（12:05）；**标题硬拉「撬动英伟达 CUDA 护城河」** |
| `b-tradingview` | `https://www.tradingview.com/news/binance_news:1d2600002094b:0-etched-and-openai-collaborate-to-write-kimi-k3-operator-in-28-hours/` | 200 | ok | 209 KB | 312 | 01:37:20 | L5 Binance News 转译中文快讯，供交叉核对 |
| `b-ie` | `https://interestingengineering.com/ai-robotics/openai-models-etched-chips-97-percent-roofline-28-hours` | 200 | ok | 330 KB | 348 | 01:38:17 | L5 英文科技媒体（12-18 22:13 EST）；**标题把单算子 roofline 夸大为芯片 `97% of peak speed`** |
| `b-uniteai` | `https://www.unite.ai/openai-models-optimize-inference-on-unfamiliar-etched-hardware/` | 200 | ok | 572 KB | 474 | 01:38:17 | L5 英文 AI 生成编译稿，供交叉核对 |
| `b-aihot` | `https://aihot.news/en/story/1ab91f46-1c2f-41f7-b3fc-ffb37421eb4e` | 200 | ok | 60 KB | 122 | 01:38:17 | L5 聚合站线索；记录 2026-12-19 06:30 北京 OpenAI 官方发帖摘要与时间线 |

## 二、热度检索（`barking heat`）

- 命令：`cargo run --release --manifest-path tools/barking/Cargo.toml -- heat docs/2612/1218 b --hn "Etched OpenAI" --reddit "Etched OpenAI"`（2026-12-20 01:35:25 北京，写入 `b-heat.json`）。
- HN：命中 2 条（`50958342`：3 分 0 评，2026-12-19 06:33:48 北京；`50966873`：1 分 0 评，2026-12-20 00:39:08 北京）。
- Reddit：**失败**。`old.reddit.com/search.json` 被重定向至登录页 `https://old.reddit.com/login/?reason=lor2&...` 返回 `text/html`（339,686 字节），非 JSON，已记入 `b-heat.json` 的 `errors`。按纪律未登录、未读取本机浏览器 Cookie。

## 三、失败与未检出项汇总

1. `b-etched-blog-post`（`https://www.etched.com/blog-posts/etched-and-openai`）：HTTP 404 Not Found（探测性路径；Etched 官网实际新闻栏目为 `/progress`，且无 2026-12 新条目）。
2. `b-etched-blog`（`https://www.etched.com/blog`）：HTTP 200 但页面内容为站内 404 提示页。
3. `barking heat` Reddit 通道：未登录访问被 Reddit 重定向至登录页导致 JSON 解析失败。
4. 同花顺（`10jqka.com.cn`）报道：经多组 `search_web`（含 `site:10jqka.com.cn` 及 `"同花顺" "Etched"`）未检出 2026-12-19 可验证公网报道原链，未抓档。
5. 第三方独立复现/代码仓库：经 `search_web` 检索无公开 GitHub 仓库或独立第三方复现报告。

## 四、截图与批注底图

- 按本次派工要求，本轮不执行 `barking shot` 截图；B 组候选批注图（B-13 至 B-20，对应 B 组 13–24 号段）已在 `evidence-b.md` 第七节逐字摘录原语言关键句并全部注明「后补」。

## 五、文件体积与合规核对

- 文件体积：已检查 `docs/2612/1218/sources/b-*` 全部文件，单个最大文件为 `b-openai-rss.xml`（890 KB / 911,842 字节），其次为 `b-uniteai.html`（572 KB）、`b-openai-etched.html`（345 KB）；**未出现任何 > 1 MB 的文本文件**。
- 纪律合规：全部采自公开页面，未登录、未互动、未读取本机浏览器 Cookie；临时清单写于 `/tmp/b-urls-*.tsv`，未留在仓库中；仅写入 B 组文件，未改正文、未 commit、未 push、未删其他文件。
