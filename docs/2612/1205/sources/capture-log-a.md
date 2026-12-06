# A 组抓取日志（capture-log-a）

执行方：claude-sonnet-5-5。本机 macOS，时区北京时间（UTC+8）。取证时段约 2026-12-06 23:42–00:00（本机时钟）。

## 一、批量存档（`barking fetch`，清单在草稿区，日志原始记录见 `a-fetch-log.jsonl`）

HTTP 200 的条目均打开 `.txt` 看过是正文（NBC、Yahoo、The Decoder 为正文；Schneier 博客首页 `a-schneier-search` 是博客首页，没用上）。blocked/failed 条目：`a-theinformation`（403，付费墙，未绕过）、`a-nsa-adv`（403，NSA 页，1202 已存档）、`a-nsa-csa-pdf`（403，改用 opencli 取）、`a-ifanr`、`a-cn-ifanr-joint`（500，页面 500 错误）、`a-openssh-release107`（404，该版本不存在）、`a-openssh-mldsa-commit`（404，我写错的 API 路径，非必要）。

| 北京时间 | 名称 | URL | 工具 | HTTP | 结果 | 字节 | 备注 |
|---|---|---|---|---|---|---|---|
| 2026-12-06T23:42:21 | anthropic-joint | https://www.anthropic.com/news/joint-statement-cryptography | barking fetch | 200 | ok | 138852 |  |
| 2026-12-06T23:42:21 | int08h-post | https://www.int08h.com/post/how-cooked-are-your-keys/ | barking fetch | 200 | ok | 21707 |  |
| 2026-12-06T23:42:21 | openai-joint | https://openai.com/index/joint-statement-recent-advances-cryptography/ | barking fetch | 200 | ok | 340111 |  |
| 2026-12-06T23:42:22 | schneier-search | https://www.schneier.com/blog/ | barking fetch | 200 | ok | 107795 |  |
| 2026-12-06T23:42:22 | openssh-commit | https://github.com/openssh/openssh-portable/commit/fc6f265302adcbf88c5b4273e9cc9f4e5f81ab94 | barking fetch | 200 | ok | 727157 |  |
| 2026-12-06T23:42:53 | valsorda | https://words.filippo.io/nsa-advisory/ | barking fetch | 200 | ok | 19622 |  |
| 2026-12-06T23:42:53 | letsencrypt | https://letsencrypt.org/2026/12/03/crypto-algorithms | barking fetch | 200 | ok | 29460 |  |
| 2026-12-06T23:42:53 | rogers | https://deadneurons.substack.com/p/interpreting-the-nsa-advisory | barking fetch | 200 | ok | 181077 |  |
| 2026-12-06T23:42:53 | yahoo-nbc | https://tech.yahoo.com/cybersecurity/articles/not-ignore-tech-giants-issue-083451900.html | barking fetch | 200 | ok | 588071 |  |
| 2026-12-06T23:42:53 | schneier-nsa | https://www.schneier.com/blog/archives/2026/12/nsa-urging-transition-to-post-quantum-cryptography.html | barking fetch | 200 | ok | 131473 |  |
| 2026-12-06T23:42:54 | chrome-blog | https://blog.google/security/keeping-https-connections-safe-in-chrome/ | barking fetch | 200 | ok | 334394 |  |
| 2026-12-06T23:42:54 | theinformation | https://www.theinformation.com/articles/openai-tells-researchers-steer-clear-cryptography-breaking-math | barking fetch | 403 | blocked | 6028 |  |
| 2026-12-06T23:42:55 | therecord-ncsc | https://therecord.media/uk-cryptography-cyber-encryption | barking fetch | 200 | ok | 81212 |  |
| 2026-12-06T23:42:55 | openssh-api-fc6f | https://api.github.com/repos/openssh/openssh-portable/commits/fc6f265302adcbf88c5b4273e9cc9f4e5f81ab94 | barking fetch | 200 | ok | 36027 |  |
| 2026-12-06T23:42:55 | openssh-api-5b63 | https://api.github.com/repos/openssh/openssh-portable/commits/5b63da24d393ec5f08ec4371e09b692fc86587a8 | barking fetch | 200 | ok | 6061 |  |
| 2026-12-06T23:42:55 | openssh-5b63 | https://github.com/openssh/openssh-portable/commit/5b63da24d393ec5f08ec4371e09b692fc86587a8 | barking fetch | 200 | ok | 225746 |  |
| 2026-12-06T23:42:55 | fortune-goldwasser | https://fortune.com/2026/12/04/ai-quantum-computing-cryptography-goldwasser-anthropic-lattice/ | barking fetch | 200 | ok | 462211 |  |
| 2026-12-06T23:42:56 | nsa-adv | https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662430/nsa-advises-immediate-transition-to-post-quantum-cryptography-to-protect-nation/ | barking fetch | 403 | blocked | 601 |  |
| 2026-12-06T23:42:57 | cisa-joint | https://www.cisa.gov/news-events/news/joint-statement-recent-advances-cryptographic-and-cybersecurity-capabilities | barking fetch | 200 | ok | 57960 |  |
| 2026-12-06T23:42:57 | signal-engine | https://signal-engine.ghost.io/openai-mark-chen-denies-p-bqp-shkreli-claim-dan-roberts-post-quantum-guidance-what-it-means/ | barking fetch | 200 | ok | 252819 |  |
| 2026-12-06T23:43:13 | nbc-anthropic-attack | https://www.nbcnews.com/tech/security/anthropic-discovers-theoretical-attack-post-quantum-encryption-sources-rcna612068 | barking fetch | 200 | ok | 375485 |  |
| 2026-12-06T23:43:13 | nbc-original | https://www.nbcnews.com/tech/tech-news/tech-giants-statement-upgrade-encryption-ai-advances-anthropic-nsa-rcna612556 | barking fetch | 200 | ok | 545015 |  |
| 2026-12-06T23:43:47 | openssh-mldsa-commit | https://api.github.com/repos/openssh/openssh-portable/releases/latest | barking fetch | 404 | failed | 144 |  |
| 2026-12-06T23:43:48 | openssh-tags | https://api.github.com/repos/openssh/openssh-portable/tags | barking fetch | 200 | ok | 15036 |  |
| 2026-12-06T23:43:49 | openssh-release106 | https://www.openssh.com/txt/release-10.6 | barking fetch | 200 | ok | 16004 |  |
| 2026-12-06T23:43:51 | openssh-release107 | https://www.openssh.com/txt/release-10.7 | barking fetch | 404 | failed | 494 |  |
| 2026-12-06T23:43:57 | openssh-relnotes | https://www.openssh.com/releasenotes.html | barking fetch | 200 | ok | 785160 |  |
| 2026-12-06T23:44:20 | nsa-csa-pdf | https://media.defense.gov/2026/Dec/01/2004039413/-1/-1/0/CSA_Immediate_Actions_Push_Toward_PQC.PDF | barking fetch | 403 | blocked | 503 |  |
| 2026-12-06T23:44:21 | ncsc-site | https://www.ncsc.gov.uk/news/ncsc-advises-urgent-action-on-migration-to-post-quantum-cryptography | barking fetch | 200 | ok | 224898 |  |
| 2026-12-06T23:45:50 | sina-cj | https://cj.sina.com.cn/articles/view/1750070171/684ff39b01901j5ac | barking fetch | 200 | ok | 50943 |  |
| 2026-12-06T23:45:50 | johndcook | https://www.johndcook.com/blog/2026/12/05/dlp-attack/ | barking fetch | 200 | ok | 57846 |  |
| 2026-12-06T23:45:50 | anthropic-pqc | https://www.anthropic.com/news/joint-statement-post-quantum-cryptography | barking fetch | 200 | ok | 132411 |  |
| 2026-12-06T23:45:51 | thedecoder | https://the-decoder.com/openai-denies-martin-shkrelis-unsupported-claim-of-a-pbqp-proof-that-could-threaten-rsa-and-bitcoin-encryption/ | barking fetch | 200 | ok | 160831 |  |
| 2026-12-06T23:45:52 | officechai | https://officechai.com/ai/openais-mark-chen-denies-martin-shkrelis-claims-that-openai-has-proved-pbqp/ | barking fetch | 200 | ok | 275033 |  |
| 2026-12-06T23:45:54 | ifanr | https://www.ifanr.com/1698121 | barking fetch | 500 | failed | 2988 |  |
| 2026-12-06T23:46:16 | cn-thepaper-joint | https://www.thepaper.cn/newsDetail_forward_34638206 | barking fetch | 200 | ok | 34359 |  |
| 2026-12-06T23:46:16 | cn-163-p256 | https://www.163.com/dy/article/LDCVF8NL05198NMR.html | barking fetch | 200 | ok | 154742 |  |
| 2026-12-06T23:46:18 | cn-abmedia | https://abmedia.io/schneier-p256-elliptic-curve-broken-nsa | barking fetch | 200 | ok | 132041 |  |
| 2026-12-06T23:46:18 | cn-21jingji-joint | https://m.21jingji.com/article/20261206/herald/66b6dffba12897361c6570134a5efe93.html | barking fetch | 200 | ok | 19851 |  |
| 2026-12-06T23:46:18 | cn-sina-joint | https://finance.sina.com.cn/stock/t/2026-12-06/doc-inkcfhwc7432399.shtml | barking fetch | 200 | ok | 104995 |  |
| 2026-12-06T23:46:18 | cn-sohu-joint | https://www.sohu.com/a/1111143223_122014422 | barking fetch | 200 | ok | 26453 |  |
| 2026-12-06T23:46:18 | cn-appinn | https://www.appinn.com/ai-post-quantum-cryptography/ | barking fetch | 200 | ok | 175330 |  |
| 2026-12-06T23:46:20 | cn-ifanr-joint | https://www.ifanr.com/1698991 | barking fetch | 500 | failed | 2988 |  |
| 2026-12-06T23:46:22 | cn-21jingji-p256 | https://m.21jingji.com/article/20261206/herald/0ce08c7099f5d56f49db4910999083f5.html | barking fetch | 200 | ok | 13130 |  |
| 2026-12-06T23:54:10 | openai-pqc | https://openai.com/index/joint-statement-post-quantum-cryptography/ | barking fetch | 200 | ok | 332749 |  |

## 二、其他一次性请求

| 北京时间 | 目标 | 工具 | 结果 |
|---|---|---|---|
| 23:45 | HN 50775641、50775795、50781297（`ah-hn-*.json`）、HN 50772977（`ai-hn-50772977.json`） | `barking heat --item`（Algolia） | 成功。首次用 `--hn` 按标题搜索 0 命中（`a-heat.json` 为空文件，可删）。 |
| 23:55 | Reddit 搜索两个关键词（`ar-heat.json`） | `barking heat --reddit` | 失败：被 old.reddit 登录页拦截，响应不是 JSON；记入 errors，不重试。 |
| 23:4x | X 帖 JSON：Shkreli 2128941103760220336、2129000967035376095、2129115526316380312；DePue 2128985750041670117；Roberts 2128996152158904401；Chen 2129032404861907422；Kobeissi 2129118253079257193；Prince 2128329678633287903（`a-x-*.json`） | curl `https://api.fxtwitter.com/status/<id>`，`--max-time 60` | 7 个成功；Shkreli 第二帖 2128963232647741544 两次 HTTP 500，记失败（`a-x-shkreli2.json` 是 500 错误页，可删）。JSON 只含发帖人公开资料，无抓取者信息。 |
| 23:4x | OpenAI 新闻 RSS `https://openai.com/news/rss.xml`（`a-openai-rss.xml`，881 KB，不入库） | curl | 成功；找到联合声明 pubDate “Sat, 05 Dec 2026 09:00:00 GMT”。 |
| 23:4x | Anthropic 新闻 RSS `https://www.anthropic.com/news/rss.xml` | curl | 404（`a-anthropic-rss.xml` 是 404 页，可删）。 |
| 23:4x | The Information 页 og:description、页标题 | opencli browser（匿名页，付费墙，只读公开元数据） | 成功读到 description 与标题；正文需订阅，不取。 |
| 23:5x | NSA 咨询 PDF（PP-26-4956）`https://media.defense.gov/2026/Dec/01/2004039413/-1/-1/0/CSA_Immediate_Actions_Push_Toward_PQC.PDF` | opencli browser 在已打开的 PDF 页内 `fetch(location.href)` 取字节（公开文件，193 KB），Python 解 base64 写 `a-nsa-csa.pdf`；`pdftotext -enc UTF-8 -layout` 出 `a-nsa-csa.txt` | 成功；全文 grep 无 `P-256`、`25519`。 |
| 23:4x | WebSearch（标准/扩展）：P-256 否认、联合声明中文报道、夸大标题 | 内置 WebSearch | 搜索只作线索；中文稿 URL 再用 barking fetch 取原页。未命中量子位、机器之心、新智元、IT 之家、36 氪。 |

## 三、截图（opencli browser，`--session a-shot`；页面 `zoom=2`（08、12 因 21 财经移动页版式溢出，改用 `zoom=1.5`），`--width 1400`；再用 `barking shot cropbox|stack` 裁切，记录在 `a-shots-log.jsonl`）

原始整页截图放在草稿区（`/private/tmp/…/scratchpad/raw-*.png`），不入仓库。

| 文件 | 页面 | 说明 |
|---|---|---|
| 01-joint-statement.png | Anthropic 声明页，标题、首段、右侧 Published/Category | 浅色页。 |
| 02-joint-not-publishing.png | 同页，第 4、5 段（迁移提前、不公布方法） | 右上角有侧栏“View more”按钮片段；原始整页在草稿区，主执行方可重裁。 |
| 03-schneier-p256-full.png | Schneier 博文末段（“panicked statements”到“Posted on December 3, 2026 at 7:25 AM”） | 浅色页。`03-schneier-p256.png` 是第一次裁切，右侧翻译插件图标入镜，**建议删除**。 |
| 04-nbc-anonymous.png | NBC 原文该段，上方拼 NBC 页头 | 两段拼接，右侧深蓝为拼接留白；NBC 页浅色。 |
| 04-nbc-headline-standfirst.png | NBC 原文标题与副标题（standfirst） | 深蓝底页面；右上角留有一小块深灰填充。 |
| 05-chrome-p256-distrust.png | Google 博客 Chrome 段，上方拼页头 | **深色底页**（本机 opencli 浏览器跟随系统深色），右缘有搜索按钮片段。 |
| 06-openssh-change.png | GitHub 提交 5b63da2：提交信息 + 两处 diff | **深色底页**（GitHub 暗色）；已裁掉含登录头像与用户名的页头；diff 区右侧黑底为拼接留白。 |
| 07-letsencrypt.png | Let’s Encrypt 博文：标题块 + ECDSA/RSA 两节 | 浅色页，标题块与 ECDSA/RSA 两节用 gap 0 拼接，中间略去页内“Post-Quantum Plans”等节与“In light of…”引言段（翻译插件图标重叠该行），所以两块之间不连续；引言原文在 evidence 表 A3c。 |
| 08-exaggeration-cn.png | 21 财经（财联社稿）标题与首段、Chrome 配图 | 浅色页。 |
| 09-schneier-implies-break.png | Schneier 博文“This implies a break to elliptic curve systems…”段 | 浅色页。 |
| 09-nsa-csa-curves.png | NSA 咨询文件 PP-26-4956 第 1 页（`barking shot pdf` 渲染 + `stack` 拼页头与“1) Inventory”节） | 由本地 PDF 渲染，非网页截图；含 “elliptic curves other than P-384 or P-521” 句。 |
| 10-chrome-server-keys.png | Chrome 博客“We’ve communicated with all CAs…”段 | 深色底页。 |
| 11-openssh-composite.png | GitHub 提交 fc6f265 提交信息 | 深色底页；已裁掉页头。 |
| 12-exaggeration-cn-21jingji.png | 21 财经（21 世纪经济报道，作者章驰）标题与正文前段 | 浅色页；含署名记者与公号头像（媒体公开署名）。 |

目视检查：以上图均已逐张打开确认文字清楚、范围正确（01–12，03 两版）。X 帖未截图（派工单卡片清单未要求；帖子内容已存 fxtwitter JSON）。

自查：对 `docs/2612/1205/` 下 `a-*`、`ah-*`、`ai-*`、`ar-*` 与 `evidence-a.md` 查登录名、邮箱、本机路径：无命中（GitHub HTML 里的 `csrf_tokens` 是匿名页令牌，HTML 不入库）。A 组所有截图的页头均已裁去 GitHub 登录头像、翻译插件图标（02、05、12 有按钮或头像小片段，见上表）。

## 四、整词 grep（A1g）

命令（在 `docs/2612/1205/sources/`）：
`grep -n -w -i -E "P-256|ECC|elliptic|RSA|Curve25519|ECDSA|curve|curves|AES|SHA-?256|TLS" a-anthropic-joint.txt a-openai-joint.txt` → 退出码 1（0 命中）。
未加 `-w` 时 “adversaries” 含子串 rsa，是误报。

## 五、两份声明的 diff（A1a）

Python 按段落对齐、去掉“⁠(opens in a new window)”标注后用 difflib 比较：差异仅为 “Anthropic and” / “and Anthropic” 的位置（两处）与 OpenAI 页 “2027 with” 少一个逗号。

## 六、待删除文件（建议，精确路径）

- `docs/2612/1205/images/03-schneier-p256.png`（裁切稍差，被 `03-schneier-p256-full.png` 取代）
- `docs/2612/1205/sources/a-heat.json`（空结果）
- `docs/2612/1205/sources/a-x-shkreli2.json`（500 错误页）
- `docs/2612/1205/sources/a-anthropic-rss.xml`（404 页）
- `docs/2612/1205/sources/a-schneier-search.headers`、`a-schneier-search.html`、`a-schneier-search.txt`（博客首页，没用上）
- 失败或被拦的抓取产物（无正文价值）：`docs/2612/1205/sources/a-ifanr.headers`、`a-ifanr.html`、`a-cn-ifanr-joint.headers`、`a-cn-ifanr-joint.html`、`a-openssh-release107.headers`、`a-openssh-release107.html`、`a-openssh-mldsa-commit.headers`、`a-openssh-mldsa-commit.json`、`a-theinformation.headers`、`a-theinformation.html`、`a-nsa-adv.headers`、`a-nsa-adv.html`、`a-nsa-csa-pdf.headers`、`a-nsa-csa-pdf.html`（均在 `docs/2612/1205/sources/` 下）
- `docs/2612/1205/sources/ar-heat.json`（Reddit 被拦截，只有 errors；也可保留作失败记录）

## 七、体积

单个文本文件均未超 1 MB；HTML/PDF 原件（含 `a-openai-rss.xml` 881 KB、`a-nsa-csa.pdf`、各 `.html`）只存本地，不入库。`a-signal-engine.txt`（二手稿，3711 行）不必入库，可在收尾时与其他二手 HTML 一并清掉。
