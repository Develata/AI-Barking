# B 组抓取与截图日志（1209 期）

> 时间均为北京时间（UTC+8）。工具：`barking fetch`、`barking heat`、`barking shot`、`barking sheet`、`curl`。

## 一、网页与 PDF 抓取记录

| 时间（北京时间） | URL | 工具 | 输出文件 | 结果 / 备注 |
|---|---|---|---|---|
| 2026-12-11 01:59:25 | `https://arxiv.org/abs/2612.13694` | `barking fetch` | `b-arxiv-abs.html` / `.headers` / `.txt` | 成功（HTTP 200，43,090 B，227 行） |
| 2026-12-11 01:59:25 | `https://arxiv.org/pdf/2612.13694` | `barking fetch` | `b-arxiv-pdf.pdf` / `.headers` / `.txt` | 成功（HTTP 200，653,021 B，21 页，`pdftotext -enc UTF-8 -layout` 转 1,352 行） |
| 2026-12-11 01:59:25 | `https://news.ycombinator.com/item?id=50821821` | `barking fetch` | `b-hn-50821821.html` / `.headers` / `.txt` | 成功（HTTP 200，275,714 B，1,460 行，174 分 / 192 评） |
| 2026-12-11 01:59:29 | HN 搜索 `2612.13694`、`elliptic curve cryptography within the block times` | `barking heat` | `b-heat.json` | 成功（命中 HN 50821821，174 分 / 192 评，发帖时间 12-09 20:34） |
| 2026-12-11 01:59:29 | Reddit 搜索 `2612.13694`、`Google Quantum AI bitcoin 21 seconds` | `barking heat` | `b-heat.json`（记入 `errors`） | **失败**：重定向至 `old.reddit.com/login/?reason=lor2...`（需登录，返回 HTML 而非 JSON），按规则不绕过、如实记录 |
| 2026-12-11 02:00:24 | `https://arxiv.org/abs/2603.28846` | `barking fetch` | `b-babbush-2026-abs.html` / `.headers` / `.txt` | 成功（HTTP 200，44,668 B，236 行，核验前作物理量子比特与 $10^{-3}$ 错误率基线） |
| 2026-12-11 02:00:24 | `https://arxiv.org/abs/2609.05625` | `barking fetch` | `b-haner-2026-abs.html` / `.headers` / `.txt` | 成功（HTTP 200，45,154 B，227 行，核验所引用点加电路出处） |
| 2026-12-11 02:00:54 | `https://blog.google/technology/research/google-willow-quantum-chip/` | `barking fetch` | `b-willow-blog.html` / `.headers` / `.txt` | 成功（HTTP 200，450,822 B，874 行，核验 Google Willow 105 物理量子比特数据） |
| 2026-12-11 02:00:54 | `https://decrypt.co/384889/google-13-quantum-computers-crack-bitcoin-21-seconds` | `barking fetch` | `b-decrypt-384889.html` / `.headers` / `.txt` | 成功（HTTP 200，879,363 B，743 行） |
| 2026-12-11 02:01:32 | `https://bitcoinmagazine.com/news/google-researchers-estimate-13-quantum` | `barking fetch` | `b-bitcoinmag.html` / `.headers` / `.txt` | 成功（HTTP 200，510,732 B，395 行） |
| 2026-12-11 02:01:32 | `https://cointelegraph.com/news/google-researchers-bitcoin-attack-needs-up-to-37-hypothetical-machines` | `barking fetch` | `b-cointelegraph.html` / `.headers` / `.txt` | 成功（HTTP 200，171,843 B，156 行） |
| 2026-12-11 02:01:32 | `https://www.sohu.com/a/1112590925_121423427` | `barking fetch` | `b-sohu-1112590925.html` / `.headers` / `.txt` | 成功（HTTP 200，20,762 B，44 行） |
| 2026-12-11 02:01:32 | `https://www.163.com/dy/article/LDQEN7RV0511BLFD.html` | `barking fetch` | `b-163-ldqen7rv.html` / `.headers` / `.txt` | 成功（HTTP 200，192,022 B，1,181 行，cnBeta.COM 夸大标题实例） |
| 2026-12-11 02:01:32 | `https://www.163.com/dy/article/LDR4AUPS0511ABV6.html` | `barking fetch` | `b-163-ldr4aups.html` / `.headers` / `.txt` | 成功（HTTP 200，200,388 B，1,339 行，新智元夸大标题与正文实例） |
| 2026-12-11 02:02:10 | `https://api.fxtwitter.com/status/2130620752671949267` | `curl` | `b-x-btcconsortium.json` | 成功（HTTP 200，Bitcoin Security Consortium 声明公开 JSON，不含抓取者信息） |

## 二、当场截图记录（B 组区间 13–24，共 4 张）

> 均已通过 `barking sheet` 生成联系表目视确认清晰、裁切完整、无截断、无抓取者账号信息泄露；自动记录于 `sources/b-shots-log.jsonl`，文字层存于 `sources/text-layer/`。

| 截图文件 | 类别 | 来源 | 尺寸 | 裁切方式与内容说明 |
|---|---|---|---|---|
| `images/13-pdf-fig1-timeline.png` | 官方图表 | `b-arxiv-pdf.pdf` 第 4 页（144 dpi） | 1224×820 px | `barking shot cropbox [0,90,1224,910]`；完整 FIG. 1（单机 272–292 s vs 37 台经典联网 629 WPAs 21 s vs 13 台量子联网 ≤41 WPAs 21 s）及全部图注 |
| `images/14-pdf-table1-probs.png` | 官方图表 | `b-arxiv-pdf.pdf` 第 7 页（144 dpi） | 1224×535 px | `barking shot cropbox [0,90,1224,625]`；完整 TABLE I（BTC/BCH/LTC/ZEC/DOGE/ETH 出块间隔与 Prior Work vs This Work 攻击成功率）及全部脚注 |
| `images/15-pdf-table2-strategies.png` | 官方图表 | `b-arxiv-pdf.pdf` 第 17 页（144 dpi） | 1224×538 px | `barking shot cropbox [0,90,1224,628]`；完整 TABLE II（Single machine / Independent priming / Cloned priming 全指标对比）及全部脚注 |
| `images/16-exaggerated-163-xzy.png` | 易删改 | `https://m.163.com/dy/article/LDR4AUPS0511ABV6.html`（700 CSS px，DPR 2） | 1354×821 px | `barking shot block 25-30,35-37`；网易号“新智元”夸大标题、发布时间与开篇夸大段落（PC 版 700 px 宽右侧截断，故改用移动版页面截取完整无截断） |
