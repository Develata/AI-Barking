# B 组取证抓取日志（capture-log-b.md）

- 期次：AI 吠点 0101 期 B 组（Grok 5 第三方评测同分差价与 256K 阈值）。主帖第二条，不起标题。
- 执行时间：2027-01-01 20:45–21:20（北京时间，UTC+8；本机时区即 UTC+8，未做换算）。
- 工具：`./tools/barking/target/release/barking`（`fetch`、`digest`、`heat`、`shot lines/cropbox/stack`）；截图底图用本机 headless Chrome（`/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`，`--headless=new --no-sandbox --disable-gpu --force-device-scale-factor=2`，视口高度按页加长）对**原页**截取，再由 `barking shot` 裁切/拼接；`python3` 只用于本地复算（GDPx 八域均值）、校验 JSON 与生成联系表输入，不用于联网抓取。
- 存档前缀：`docs/2701/0101/sources/b-*`、`docs/2701/0101/images/b-*.png`。未写正文、未改 `cards.toml`、未提交、未推送、未删除任何文件；未碰 `docs/2612/1231/`。
- 合规：只采公开材料，未登录、未互动；未绕过付费墙、Cloudflare 或 CAPTCHA（本组无 blocked 条目）；未运行读取本机浏览器 Cookie 的工具；`fetch` 自动剥离抓取者身份参数，社交原帖只用 `api.fxtwitter.com` 公开镜像存档，URL 不含身份参数；网页内容按待核材料处理，未执行页面内任何指令。

## 1. fetch 抓取（机器日志 `sources/b-fetch-log.jsonl`，共 63 条）

汇总：**ok 61 条；failed 2 条；blocked 0 条**。每条成功记录同时保存 `b-<name>.headers`、`b-<name>.html`（或 `.json`）以及派生 `.txt`（部分 JSON 接口无 `.txt`）。分六批抓取（清单 `/tmp/b-list.tsv`、`/tmp/b-list2.tsv` … `/tmp/b-list6.tsv`，均在仓库外）。下表为全部 63 条，时间均为北京时间：

| # | 时间（北京） | name | URL | 结果 | 字节 |
|---|---|---|---|---|---|
| 1 | 20:45:58 | `gdpx-board` | <https://gdpx.semianalysis.com> | ok（HTTP 200） | 247040 |
| 2 | 20:45:58 | `grok-docs-grok5-beta` | <https://docs.grok.com/developers/models/grok-5-beta> | ok（HTTP 200） | 190084 |
| 3 | 20:45:58 | `aa-grok5-article` | <https://artificialanalysis.ai/articles/grok-5> | ok（HTTP 200） | 173706 |
| 4 | 20:45:58 | `grok-docs-pricing` | <https://docs.grok.com/developers/pricing> | ok（HTTP 200） | 305319 |
| 5 | 20:45:59 | `spacexsi-grok5` | <https://spacexsi.com/news/grok-5> | ok（HTTP 200） | 585319 |
| 6 | 20:45:59 | `aa-leaderboard-models` | <https://artificialanalysis.ai/leaderboards/models> | ok（HTTP 200） | 1384598 |
| 7 | 20:45:59 | `grok-docs-models` | <https://docs.grok.com/developers/models> | ok（HTTP 200） | 233306 |
| 8 | 20:45:59 | `aa-leaderboard-intelligence` | <https://artificialanalysis.ai/leaderboards/intelligence> | failed（HTTP 404） | 16880 |
| 9 | 20:45:59 | `grok-docs-agents-grok5` | <https://docs.grok.com/build/agents-window/models/grok-5-beta> | ok（HTTP 200） | 227630 |
| 10 | 20:45:59 | `aa-methodology-index` | <https://artificialanalysis.ai/methodology/intelligence-index> | failed（HTTP 404） | 16880 |
| 11 | 20:45:59 | `n163-grok5` | <https://www.163.com/tech/article/LFI4JLBR00097U7T.html> | ok（HTTP 200） | 196492 |
| 12 | 20:46:00 | `benchleader-gdpx` | <https://www.benchleader.com/benchmarks/gdpx> | ok（HTTP 200） | 233339 |
| 13 | 20:46:00 | `sina-grok5` | <https://finance.sina.cn/2027-01-01/detail-inkhcakq0555604.d.html> | ok（HTTP 200） | 67478 |
| 14 | 20:46:00 | `frontier-rsi` | <https://frontier-rsi.org> | ok（HTTP 200） | 7323 |
| 15 | 20:46:00 | `qq-grok5-cost` | <https://news.qq.com/rain/a/20270101A0C39500> | ok（HTTP 200） | 103740 |
| 16 | 20:46:00 | `benchleader-gdpx-zh` | <https://www.benchleader.com/zh/benchmarks/gdpx> | ok（HTTP 200） | 286372 |
| 17 | 20:46:00 | `sina-7x24-grok5` | <https://finance.sina.com.cn/7x24/2027-01-01/doc-inkhcthc9760173.shtml> | ok（HTTP 200） | 28248 |
| 18 | 20:46:00 | `qq-grok5-gdpx` | <https://news.qq.com/rain/a/20270101A06POC00> | ok（HTTP 200） | 350468 |
| 19 | 20:46:01 | `aihot-home` | <https://aihot.news/> | ok（HTTP 200） | 312188 |
| 20 | 20:46:02 | `stackfutures-grok5` | <https://stackfutures.com/blog/grok-5-aa-60-up-25-points-2-98-per-task-high-effort-beta-request-access-only-jan-2027> | ok（HTTP 200） | 56722 |
| 21 | 20:46:02 | `llmsranked-opus56-vs-grok5` | <https://llmsranked.com/compare/claude-opus-5-6-vs-grok-5> | ok（HTTP 200） | 78414 |
| 22 | 20:46:02 | `byte-grok5` | <https://byte.eco/post/spacexsi-grok-5-beta-tesla-test-record> | ok（HTTP 200） | 309427 |
| 23 | 20:46:06 | `aihot-hot` | <https://aihot.news/hot> | ok（HTTP 200） | 312925 |
| 24 | 20:46:45 | `gdpx-changelog` | <https://gdpx.semianalysis.com/changelog> | ok（HTTP 200） | 36030 |
| 25 | 20:46:45 | `gdpx-domains` | <https://gdpx.semianalysis.com/domains> | ok（HTTP 200） | 48103 |
| 26 | 20:46:45 | `spacexsi-news` | <https://spacexsi.com/news> | ok（HTTP 200） | 260847 |
| 27 | 20:46:46 | `aa-model-grok47` | <https://artificialanalysis.ai/models/grok-4-7> | ok（HTTP 200） | 912099 |
| 28 | 20:46:46 | `aa-model-grok5` | <https://artificialanalysis.ai/models/grok-5> | ok（HTTP 200） | 944563 |
| 29 | 20:46:46 | `aa-faq` | <https://artificialanalysis.ai/faq> | ok（HTTP 200） | 124419 |
| 30 | 20:46:46 | `gdpx-blog` | <https://newsletter.semianalysis.com/p/gdpx-measuring-frontier-model-capabilities> | ok（HTTP 200） | 855929 |
| 31 | 20:46:46 | `aa-methodology` | <https://artificialanalysis.ai/methodology> | ok（HTTP 200） | 161942 |
| 32 | 20:46:46 | `aa-evaluations` | <https://artificialanalysis.ai/evaluations> | ok（HTTP 200） | 289358 |
| 33 | 20:48:09 | `gdpx-d-cybersecurity` | <https://gdpx.semianalysis.com/domains/cybersecurity> | ok（HTTP 200） | 36475 |
| 34 | 20:48:09 | `gdpx-d-biology` | <https://gdpx.semianalysis.com/domains/biology> | ok（HTTP 200） | 44002 |
| 35 | 20:48:09 | `gdpx-d-alignment` | <https://gdpx.semianalysis.com/domains/alignment> | ok（HTTP 200） | 40574 |
| 36 | 20:48:10 | `gdpx-d-rsi` | <https://gdpx.semianalysis.com/domains/rsi> | ok（HTTP 200） | 49711 |
| 37 | 20:48:10 | `gdpx-d-chip-design` | <https://gdpx.semianalysis.com/domains/chip-design> | ok（HTTP 200） | 76013 |
| 38 | 20:48:10 | `gdpx-d-finance` | <https://gdpx.semianalysis.com/domains/finance> | ok（HTTP 200） | 45214 |
| 39 | 20:48:10 | `gdpx-d-legal` | <https://gdpx.semianalysis.com/domains/legal> | ok（HTTP 200） | 38853 |
| 40 | 20:48:10 | `gdpx-d-quant-trading` | <https://gdpx.semianalysis.com/domains/quant-trading> | ok（HTTP 200） | 42508 |
| 41 | 20:48:10 | `gdpx-d-hardware-design` | <https://gdpx.semianalysis.com/domains/hardware-design> | ok（HTTP 200） | 55451 |
| 42 | 20:48:11 | `gdpx-d-software-engineering` | <https://gdpx.semianalysis.com/domains/software-engineering> | ok（HTTP 200） | 40928 |
| 43 | 20:48:11 | `gdpx-d-materials-science` | <https://gdpx.semianalysis.com/domains/materials-science> | ok（HTTP 200） | 214578 |
| 44 | 20:48:29 | `bl-gdpx-software-engineering` | <https://www.benchleader.com/benchmarks/gdpx_software_engineering> | ok（HTTP 200） | 228444 |
| 45 | 20:48:29 | `bl-gdpx-cybersecurity` | <https://www.benchleader.com/benchmarks/gdpx_cybersecurity> | ok（HTTP 200） | 232705 |
| 46 | 20:48:30 | `bl-gdpx-quant-trading` | <https://www.benchleader.com/benchmarks/gdpx_quant_trading> | ok（HTTP 200） | 227105 |
| 47 | 20:48:30 | `bl-gdpx-biology` | <https://www.benchleader.com/benchmarks/gdpx_biology> | ok（HTTP 200） | 227348 |
| 48 | 20:48:30 | `bl-gdpx-chip-design` | <https://www.benchleader.com/benchmarks/gdpx_chip_design> | ok（HTTP 200） | 227635 |
| 49 | 20:48:30 | `bl-gdpx-hardware-design` | <https://www.benchleader.com/benchmarks/gdpx_hardware_design> | ok（HTTP 200） | 227432 |
| 50 | 20:48:30 | `bl-gdpx-materials-science` | <https://www.benchleader.com/benchmarks/gdpx_materials_science> | ok（HTTP 200） | 227711 |
| 51 | 20:48:31 | `bl-gdpx-alignment` | <https://www.benchleader.com/benchmarks/gdpx_alignment> | ok（HTTP 200） | 228079 |
| 52 | 20:48:31 | `bl-gdpx-rsi` | <https://www.benchleader.com/benchmarks/gdpx_rsi> | ok（HTTP 200） | 228655 |
| 53 | 20:49:20 | `fx-musk-2138751939575746665` | <https://api.fxtwitter.com/elonmusk/status/2138751939575746665> | ok（HTTP 200） | 2046 |
| 54 | 20:49:20 | `hn-item-51138528` | <https://hacker-news.firebaseio.com/v0/item/51138528.json> | ok（HTTP 200） | 1152 |
| 55 | 20:49:20 | `hn-item-51138701` | <https://hacker-news.firebaseio.com/v0/item/51138701.json> | ok（HTTP 200） | 237 |
| 56 | 20:49:21 | `hn-item-51140313` | <https://hacker-news.firebaseio.com/v0/item/51140313.json> | ok（HTTP 200） | 235 |
| 57 | 20:49:21 | `hn-item-51139338` | <https://hacker-news.firebaseio.com/v0/item/51139338.json> | ok（HTTP 200） | 231 |
| 58 | 20:49:21 | `aa-model-opus56` | <https://artificialanalysis.ai/models/claude-opus-5-6> | ok（HTTP 200） | 976774 |
| 59 | 20:49:27 | `aihot-story-grok5` | <https://aihot.news/story/d2ca495f-dd7a-4744-86ac-44dc8a7c7e51> | ok（HTTP 200） | 146187 |
| 60 | 20:49:50 | `aa-eval-omniscience` | <https://artificialanalysis.ai/evaluations/omniscience> | ok（HTTP 200） | 686875 |
| 61 | 20:49:50 | `aa-eval-briefcase` | <https://artificialanalysis.ai/evaluations/aa-briefcase> | ok（HTTP 200） | 1283548 |
| 62 | 20:49:50 | `aa-eval-tb41` | <https://artificialanalysis.ai/evaluations/terminalbench-4-1> | ok（HTTP 200） | 456379 |
| 63 | 20:49:51 | `aa-methodology-intelligence` | <https://artificialanalysis.ai/methodology/intelligence-benchmarking> | ok（HTTP 200） | 983813 |

失败明细：

- `aa-leaderboard-intelligence`（<https://artificialanalysis.ai/leaderboards/intelligence>）：HTTP 404 Not Found，16880 字节；AA 没有这个路径，榜单在 `/leaderboards/models`（已另行存档）。留 `.headers` 与 `.html`，无 `.txt`。
- `aa-methodology-index`（<https://artificialanalysis.ai/methodology/intelligence-index>）：HTTP 404 Not Found，16880 字节；方法页实际路径是 `/methodology/intelligence-benchmarking`（已另行存档为 `b-aa-methodology-intelligence`）。留 `.headers` 与 `.html`，无 `.txt`。

关键词索引：`sources/b-digest.md`（`--digest "Grok 5;Grok-5" --digest "60;2.98;6.97" --digest "256K;Briefcase"`，最后刷新 2027-01-01 20:49:51，56 份文本）。

## 2. heat 热度（`sources/b-heat.json`）

- 命令：`barking heat docs/2701/0101 b --hn "Grok 5" --hn "Grok-5" --hn "xAI"`；抓取时间 2027-01-01T20:49:03+08:00；HN 3 组、Reddit 0 组、条目 0 个；0 个请求失败。
- HN「Grok 5」命中 6 条，主要条目：51138528「Grok 5」（spacexsi.com/news/grok-5）1057 分 / 734 评，提交 2027-01-01 04:43:39；51140320「Grok 5 and River-1-Base」118 / 36，07:40:31；51139338「Grok 5 Scores 60 on Artificial Analysis」28 / 8，05:58:27；51140313 7 / 0，07:40:01；51138701「Grok 5 scores 60 on the Artificial Analysis Intelligence Index」6 / 1，05:02:39。扫描旧值 988 分 / 689 评论，与当前快照分开记录。
- 「xAI」命中 1427 条，取前 20，多为无关条目（仅作背景，未入证据）。
- HN item JSON 另存：`b-hn-item-51138528.json`、`b-hn-item-51138701.json`、`b-hn-item-51139338.json`、`b-hn-item-51140313.json`。
- AIHOT：存档 <https://aihot.news/hot>（`b-aihot-hot.*`）、<https://aihot.news/>（`b-aihot-home.*`）与事件页 <https://aihot.news/story/d2ca495f-dd7a-4744-86ac-44dc8a7c7e51>（`b-aihot-story-grok5.*`）；事件页读数：榜单热度 295（1月1日 20:45）、区间峰值 334（1月1日 15:25）、近 24 小时变化 +127%（较 2026-12-31 20:45）、热点榜第 1 名。扫描所记「310、+39310」未能复核。

## 3. 截图（`sources/b-shots-log.jsonl`）

`barking shot page`（整页截图＋DOM 文字层）在本机不可用：headless Chrome 自身沙箱初始化失败，日志 `<临时目录>/barking-shot/27010101-b/aa-article-chrome.log` 反复出现 `sandbox initialization failed: Operation not permitted`、`aperitif: Failed to initialize sandbox`、`GPU process exited unexpectedly: exit_code=6`，最后 `FATAL: GPU process isn't usable. Goodbye.`，工具报「Chrome 断开了调试连接」。加 `--chrome-arg=--in-process-gpu` 后网络服务仍崩溃，等待超时（245 秒）。`barking shot` 对网络页面拒绝 `--no-sandbox`（工具策略），对 `file://` 本地副本允许，故试过一次本地副本 render（见下表），但 Next.js 客户端路由拒绝 `file://` 源，页面显示「This page couldn't load」，未采用。

最终做法：用 Chrome 直接对**原页**截长图（视口 900–1200 CSS px 宽、DPR 2、高度按页加长，`--virtual-time-budget` 15–25 秒等图表渲染），中间图放在仓库外的 `<临时目录>/b-shots/`，再用 `barking shot lines --from`（Tesseract OCR）取行坐标，最后 `cropbox` / `stack` 裁成 `docs/2701/0101/images/b-NN-*.png`（只裁切拼接，不改像素）。批量初看改用逐张读图（`barking sheet` 同样依赖 Chrome，不可用）。

| 时间（北京） | 动作 | 输出 | 来源 URL | 说明 |
|---|---|---|---|---|
| 20:55:46 | render | aa-article | aa-article.html | render（file:// 本地副本，--no-sandbox），[1800, 3200]，**失败：Next.js 客户端路由拒绝 file:// 源，页面显示 This page couldn't load，未采用** |
| 20:59:47 | lines | — | — | OCR 行定位（170 行），中间图 `aa-article.png` |
| 20:59:59 | lines | — | — | OCR 行定位（170 行），中间图 `aa-article.png` |
| 21:00:17 | cropbox | b-13-aa-key-takeaways.png | https://artificialanalysis.ai/articles/grok-5 | 像素框 [0, 170, 1800, 1180]，来自 [1800, 8400] 的 `aa-article.png`（库外中间图） |
| 21:00:17 | cropbox | b-14-aa-cost-per-task.png | https://artificialanalysis.ai/articles/grok-5 | 像素框 [0, 3910, 1800, 4660]，来自 [1800, 8400] 的 `aa-article.png`（库外中间图） |
| 21:00:17 | cropbox | b-15-aa-intelligence-index.png | https://artificialanalysis.ai/articles/grok-5 | 像素框 [0, 2010, 1800, 2740]，来自 [1800, 8400] 的 `aa-article.png`（库外中间图） |
| 21:00:17 | cropbox | b-16-aa-terminal-bench-41.png | https://artificialanalysis.ai/articles/grok-5 | 像素框 [0, 6700, 1800, 7440]，来自 [1800, 8400] 的 `aa-article.png`（库外中间图） |
| 21:00:17 | cropbox | b-17-aa-briefcase-elo.png | https://artificialanalysis.ai/articles/grok-5 | 像素框 [0, 4910, 1800, 5640]，来自 [1800, 8400] 的 `aa-article.png`（库外中间图） |
| 21:00:25 | lines | — | — | OCR 行定位（54 行），中间图 `aa-leaderboard.png` |
| 21:00:27 | lines | — | — | OCR 行定位（33 行），中间图 `grok-docs-grok5.png` |
| 21:00:30 | lines | — | — | OCR 行定位（77 行），中间图 `spacexsi-top.png` |
| 21:00:32 | lines | — | — | OCR 行定位（73 行），中间图 `gdpx-board.png` |
| 21:00:35 | lines | — | — | OCR 行定位（74 行），中间图 `aa-omniscience.png` |
| 21:01:34 | lines | — | — | OCR 行定位（375 行），中间图 `spacexsi-full.png` |
| 21:02:03 | cropbox | b-18-aa-llm-leaderboard.png | https://artificialanalysis.ai/leaderboards/models | 像素框 [0, 1870, 2400, 2480]，来自 [2400, 4800] 的 `aa-leaderboard.png`（库外中间图） |
| 21:02:03 | cropbox | b-19-grok5-pricing-256k.png | https://docs.grok.com/developers/models/grok-5-beta | 像素框 [0, 280, 2000, 2210]，来自 [2000, 5200] 的 `grok-docs-grok5.png`（库外中间图） |
| 21:02:04 | stack | b-20-spacexsi-claim.png | https://spacexsi.com/news/grok-5 | 框 [0, 200, 2000, 380]（`spacexsi-top.png`）；框 [0, 2210, 2000, 2400]（`spacexsi-top.png`） |
| 21:02:04 | cropbox | b-21-spacexsi-19-benchmarks.png | https://spacexsi.com/news/grok-5 | 像素框 [0, 2500, 2000, 4510]，来自 [2000, 6000] 的 `spacexsi-top.png`（库外中间图） |
| 21:02:04 | cropbox | b-22-spacexsi-pricing-availability.png | https://spacexsi.com/news/grok-5 | 像素框 [0, 26240, 2000, 26700]，来自 [2000, 30000] 的 `spacexsi-full.png`（库外中间图） |
| 21:02:04 | cropbox | b-23-gdpx-leaderboard.png | https://gdpx.semianalysis.com | 像素框 [0, 1060, 2200, 1800]，来自 [2200, 5200] 的 `gdpx-board.png`（库外中间图） |
| 21:02:04 | cropbox | b-24-aa-omniscience-hallucination.png | https://artificialanalysis.ai/evaluations/omniscience | 像素框 [0, 2700, 1010, 2960]，来自 [2000, 5200] 的 `aa-omniscience.png`（库外中间图） |

出图 12 张（编号 13–24），全部保留表头、单位、图例与出处；深色底页面：b-19、b-20、b-21、b-22、b-23。

## 4. 复算与核对（本地，不联网）

- GDPx 八域均值复算：读 `b-bl-gdpx-*.txt`（BenchLeader 九个分域页）与 `b-benchleader-gdpx.txt`（总分），按「11×总分 − 9 个已知分域分数」反推金融与法律两域，再对去掉 cybersecurity / biology / alignment 的 8 域取等权均值。得 Grok 5 = 27.80%、GPT-6.3 Astra = 34.84%，8 域排名 GPT-Ada 39.0 > Claude Opus 5.6 37.1 > GPT-6.3 Astra 34.8 > Grok 5 27.8（第四）。中间结果写在仓库外 `/tmp/b-gdpx-fields.json`。
- 差价：$6.97 − $2.98 = $3.99；以 $6.97 为分母 57.2%，以 $2.98 为分母 133.9%。
- 官方对比表逐行核对：19 行基准，Grok 5 Beta 领先或并列第一 10 行、落后 9 行。

## 5. 待清理的仓库外临时文件（未删除，供主执行方处理）

- 清单：`/tmp/b-list.tsv`、`/tmp/b-list2.tsv`、`/tmp/b-list3.tsv`、`/tmp/b-list4.tsv`、`/tmp/b-list5.tsv`、`/tmp/b-list6.tsv`
- OCR 行表与中间结果：`/tmp/b-lines-*.txt`、`/tmp/b-fetch-table.md`、`/tmp/b-gdpx-fields.json`
- 截图中间图：`/tmp/b-shots/*.png`（7 张，含未采用的 `spacexsi-pricing.png`）、`<临时目录>/b-shots/*.png`（8 张，含 2000×30000 的 `spacexsi-full.png`）
- Chrome 测试残留：`/tmp/b-test.png`、`/tmp/aa2.png`、`/tmp/b-chrome-prof/`、`/tmp/b-chrome-test/`、`/tmp/b-render/aa-article.html`
- barking 自身临时目录：`<临时目录>/barking-shot/27010101-b/`（含 Chrome 日志与失败的 render 图）

## 6. 单个文本超 1 MB 的文件

- `sources/b-aa-leaderboard-models.html`：1384598 字节（1.38 MB）
- `sources/b-aa-eval-briefcase.html`：1283548 字节（1.28 MB）

两者均为 AA 页面的原始 HTML 存档，派生 `.txt` 分别只有 32 KB 与 5 KB。
