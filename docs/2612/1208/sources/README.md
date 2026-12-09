# 1208 期来源索引

期号：1207 + 1 = 1208（北京时间 2026-12-09 至 12-10 制作）。派工单 `.handoff/2026-12-08-1208-evidence.md`（`barking handoff` 按期号对应日期命名）。

主执行方：Claude Code（`claude-opus-5-5`，Claude 家族）。取证子代理：A/B/C 组 `claude-sonnet-5-5`，D 组与后补截图 `claude-haiku-5-5`。跨家族复核方：GPT（`codex`，`gpt-6.2-sol`）。

选题依据两份扫描：ChatGPT 侧 `AI吠点选题扫描-1209-18.html`、WorkBuddy 侧 `AI-Barking_stateful_rescan_20261209T110000Z.md`（不入库）。Develata 拍板主帖：Knuth 暂停看新勘误、Nano Banana 3、OpenRouter 年度报告。不收：Anthropic 政治献金（涉政府/议员，风控）；密歇根学者批 Anthropic 密码学禁令（涉国安机构，1205 已发相关）；Alpöge 数论声称（无完整证明）；OpenAI 协助发现 .NET 漏洞（材料不足）；MiniMax M4 权重、MiniMax Code（无增量）。

取证细节见 `evidence-A.md`～`evidence-D.md` 与 `capture-log-A.md`～`capture-log-D.md`；抓取记录 `<组>-fetch-log.jsonl`，截图记录 `<组>-shots-log.jsonl`，后补截图清单 `shot-list.md`（`s-` 前缀日志）。

## 主帖一：Knuth 暂停看新勘误（A 组）

- 公告页：https://www-cs-faculty.stanford.edu/~knuth/moratorium.html（`a-moratorium.*`；图 `01`）；Wayback 快照 `a-wayback-*`（只用于判断页面时间）
- Recent News “Help, I'm drowning!”：https://www-cs-faculty.stanford.edu/~knuth/news.html（`a-news.*`；图 `02`）
- 奖励说明：https://www-cs-faculty.stanford.edu/~knuth/taocp.html（`a-errata-home.*`；图 `07`）；`a-boss.*`
- 讲座预告与 Stanford Online：`a-musings.*`、`a-stanford-online-knuth.*`、`a-learn-reg.*`（图 `03`、`04`、`06`）
- 现场听众记述（L6）：LessWrong `a-lesswrong.*`、Oblomovka `a-oblomovka.*`（图 `08`–`10`）
- Claude's Cycles：`a-cycles-pdf.*`
- 夸大实例：36氪转载 InfoQ `a-cn-36kr.*`（图 `05`）、控场 AI `a-cn-kongchang.*`、赢政天下 `a-cn-winzheng.*`、`a-en-winzheng.*`、`a-en-aiweekly.*`
- 热度：`a-heat.json`、`a2-heat.json`、`a-hn-*.json`、`a2-hn-*.json`

## 主帖二：Nano Banana 3（B 组）

- 官方博客：https://blog.google/innovation-and-ai/models-and-research/gemini-models/nano-banana-3/（`b-blog.*`）
- 模型卡：https://deepmind.google/models/model-cards/nano-banana-3/（`b-card.*`、PDF `b-cardpdf.*`；图 `13`–`17`）；官方 Elo 图（图 `20`、`22`）
- 各产品博客：`b-geminiapp.*`、`b-flow.*`、`b-cloud.*`、`b-antigravity.*`
- 价格页：https://ai.google.dev/gemini-api/docs/pricing（`b-pricing-opencli.txt`，登录态取文字，已脱敏，不入配图）
- Arena：单图编辑、文生图、多图编辑（`b-arena-*`；图 `18`、`19`，深色页面）
- 夸大与对照：新浪 `b-x-sina.*`、新智元（搜狐）`b-x-sohu.*`、腾讯科技等 `b-x-*`
- 热度：`b-heat.json`、`b-hn-*`

## 主帖三：OpenRouter 年度报告（C 组）

- 报告：https://openrouter.ai/state-of-ai/2026（`c-report.*`；图表文字 `c-report-figures.txt`、`c-report-tabs.txt`；图 `25`–`35`）
- 官方社媒帖：`c-x-openrouter-report.json`（fxtwitter 公开接口）
- Stripe 收购：`c-or-joining-stripe.*`（8 月）、Stripe Japan 完成稿 `c-prtimes-stripe-jp.*`
- 中文报道：腾讯 `c-qq-*`、凤凰网 `c-ifeng-*`、每经网 `c-nbd-*`、财联社 `c-cls-*`、长桥转载华尔街见闻 `c-longbridge-wscn-opencli.txt`、同花顺 `c-10jqka-*`
- 热度：`c-heat.json`、`c-hn-*`

## 速览（D 组）

- Bloomsbury RNS：`d-d1-bloomsbury-ir.*`、`d-d1-rns-lse.*`；作者公会 `d-d1-guild-*`
- Niantic Vega：https://www.nianticspatial.com/blog/vega（`d-d2-*`）
- Copilot Fusion：GitHub 博客与文档 `d-d3-github-*`；AA 榜 `d-d3-aa-*`（`d-extract-aa-rows.py`）
- Stanford 评测相关条款：HAI 新闻 `d-d4-hai-news.*`、论文 `d-d4-paper-pdf.*`
- Anneal：`d-d5-*`
- 备选未收：Anthropic 矮行星候选 `d-d6-*`（HN 热度低）；Sophon-Realtime v2 `d-d7-*`
- 热度：`d-heat.json`、`d-hn2-heat.json`、`d-hn3-heat.json`

## 收尾删除

收尾时一次删除（重复、有缺陷或不属于本期证据，不存档、不上传）：

- `images/05-stanford-online-lectures-note.png`：裁切在一行文字中间，由 `06-stanford-online-lectures-note.png` 取代。
- `images/12-36kr-infoq-title.png` 与 `sources/text-layer/12-36kr-infoq-title.tsv`：700 CSS px 宽截图右侧被裁，由 `05-36kr-infoq-title.png` 取代。
- `images/21-card-chart-edit-elo.png`：与 `22-card-chart-edit-elo.png` 重复。
- `images/nb3-arena-raw.png`：整页底图在批注卡上被压到 41%，改用由 18 裁出排行表的 `nb3-rank-raw.png`。
- `sources/a-hn-item-50809071.json`：与 `a-hn-50809071.json` 重复（该帖是 LessWrong 讲座博文帖，公告帖热度见 `a2-hn-50674452.json`）。
- `sources/d-d1-rns-search.{html,txt,headers}`、`sources/d-d1-rns-ticker.{html,headers}`：伦交所搜索页与行情页，未含 RNS 正文（正文见 `d-d1-bloomsbury-ir.txt`）。
- `sources/c-iv1-spend-tab.js`、`sources/c-iv1-spend-tab2.js`：早期试验脚本，已被 `c-isolate-fig.js` 取代。
- `sources/c-caixin-lian.{headers,html}`：猜测的财联社搜索网址，返回 404 页（见 `capture-log-C.md`）。
- `sources/c-longbridge-wscn.{headers,html}`：403 页；转载正文见 `c-longbridge-wscn-opencli.txt`。

