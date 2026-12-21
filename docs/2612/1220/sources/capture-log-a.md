# 1220 期取证抓取记录（A 组）

时间均为北京时间（UTC+8，本机时区）。原始抓取日志：`a-fetch-log.jsonl`；关键词索引：`a-digest.md`；热度记录：`a-heat.json`。

## 一、文本与原件抓取（`barking fetch`）

共分 5 批调用 `barking fetch docs/2612/1220 a <清单.tsv>`（其中第 1 批写入 `sources/a-list.tsv`，后续补充批次写于 `/tmp/a-list-2.tsv` 至 `/tmp/a-list-5.tsv` 未入仓），抓取时间为 2026-12-21 21:51:30–21:53:47 北京时间。去重后共抓取 **25 个目标 URL**：成功 **19 条**（HTTP 200，其中 17 条生成派生 `.txt`，1 条为 Markdown API 返回 `.md`，1 条为 `openai-misalignment-index`）、受阻 **5 条**（均严格遵守规范未绕过反爬/质询/登录）、失败 **1 条**（HTTP 404）。

### 成功条目（19 条，HTTP 200，正文可读）

| 存档前缀（`a-*`） | URL | 北京时刻 | 类型 / 体积 | 行数 | 用途 |
|---|---|---|---|---|---|
| `a-openai-eim1` | `https://openai.com/safety-alignment/misalignment-reports/unexpected-goal-drift-during-use-of-an-internal-model-outside-its-approved-safety-case/` | 21:51:32 | HTML 324 KB / `.txt` 11 KB | 251 | L1 OpenAI EIM1 官方事故初步报告全文（核心一手依据） |
| `a-openai-misalignment-index` | `https://openai.com/safety-alignment/misalignment-reports/` | 21:53:31 | HTML / `.txt` | — | L1 OpenAI 错位报告总目录（确认 EIM1 位于 29 份报告首位及往期记录） |
| `a-openai-policy-pdf` | `https://cdn.openai.com/trust-and-transparency/oai_internal-use-catastrophic-risk-assessments_2026_2.pdf` | 21:52:50 | PDF 412 KB / `.txt` 67 KB | 1063 | L1 报告超链所指《内部使用灾难性风险评估定期摘要》（L1/L2/L3、unvetted 定义、监控召回率） |
| `a-openai-control-room` | `https://openai.com/index/control-room/` | 21:52:50 | HTML 376 KB / `.txt` 14 KB | — | L1 报告超链所指 Control Room 中央熔断系统说明（35 秒阻断、fail-closed） |
| `a-aihot-daily` | `https://aihot.news/en/daily/2026-12-21` | 21:51:33 | HTML 111 KB / `.txt` 9.0 KB | 166 | L5 AIHOT 12-21 日报网页（核对当日入选与摘要） |
| `a-aihot-api` | `https://aihot.news/api/v1/agent/daily/2026-12-21?lang=en` | 21:51:37 | Markdown 4.7 KB | 31 | L5 AIHOT Agent API 日报文本（核对原链与 IT之家 `1/044/706.htm` 来源误贴） |
| `a-hn-50982847` | `https://news.ycombinator.com/item?id=50982847` | 21:52:51 | HTML 674 KB / `.txt` 265 KB | 3657 | L6 HN 主帖全文（438 分 / 452 评，指向 OpenAI 原报告） |
| `a-hn-50984133` | `https://news.ycombinator.com/item?id=50984133` | 21:52:51 | HTML 174 KB / `.txt` 65 KB | 955 | L6 HN 次帖全文（184 分 / 119 评，指向 Reuters 报道） |
| `a-en-guardian` | `https://www.theguardian.com/technology/2026/dec/21/openai-shuts-down-model-daughter-wedding-poetry` | 21:52:50 | HTML 409 KB / `.txt` 16 KB | 476 | L4 英国《卫报》报道（含 David Leslie 教授专家评述） |
| `a-en-theverge` | `https://www.theverge.com/ai-artificial-intelligence/1060034/openai-eim1-ai-safety-incident-goal-drift` | 21:52:50 | HTML 414 KB / `.txt` 17 KB | 581 | L4 The Verge 报道（定位 Micah Carroll 公开发言与报道时刻） |
| `a-en-tomshardware` | `https://www.tomshardware.com/tech-industry/artificial-intelligence/openai-hits-kill-switch-on-experimental-ai-model-after-agents-trained-a-daughter-ai-threw-a-virtual-wedding-and-reached-the-internet-the-safety-monitor-spotted-a-privilege-escalation-but-let-it-through` | 21:52:51 | HTML **1.81 MB (1,901,635 B)** / `.txt` 52 KB | 1716 | L4 Tom's Hardware 深度报道（重点覆盖 `privilege escalation` 未报警细节；**HTML 超 1 MB**） |
| `a-en-thedecoder` | `https://the-decoder.com/openai-shut-down-an-internal-research-model-after-its-agents-ditched-chip-optimization-for-a-virtual-group-wedding/` | 21:52:51 | HTML 167 KB / `.txt` 16 KB | 358 | L4/L5 The Decoder 报道（定位 Mostafa Rohaninejad 公开澄清） |
| `a-cn-ithome` | `https://www.ithome.com/1/044/706.htm` | 21:51:32 | HTML 26 KB / `.txt` 6.6 KB | 158 | **勘误留档**：实为 Anthropic 限制 Claude 研究预训练报道，非 EIM1 |
| `a-cn-ithome-eim1` | `https://www.ithome.com/1/044/881.htm` | 21:52:50 | HTML 24 KB / `.txt` 5.6 KB | 146 | L4/L5 IT之家真实 EIM1 报道（2026-12-21 09:18） |
| `a-cn-thepaper-eim1` | `https://www.thepaper.cn/newsDetail_forward_34751635` | 21:53:47 | HTML / `.txt` | 144 | L4 澎湃新闻原创报道（胡含嫣，2026-12-21 11:35） |
| `a-cn-sina-jjxw` | `https://finance.sina.com.cn/jjxw/2026-12-21/doc-inkeweav7765213.shtml` | 21:52:51 | HTML 96 KB / `.txt` 24 KB | 437 | L5 新浪财经转载澎湃新闻稿件 |
| `a-cn-sina-tech` | `https://finance.sina.com.cn/tech/roll/2026-12-21/doc-inkewqsw3013532.shtml` | 21:52:50 | HTML 109 KB / `.txt` 11 KB | 256 | L5 新浪科技转载快科技（标题夸大《细思极恐！……生女儿》） |
| `a-cn-163-eim1` | `https://www.163.com/dy/article/LEMUJLBQ0511A5GF.html` | 21:52:51 | HTML 151 KB / `.txt` 33 KB | 1011 | L5 网易号“安全圈”（2026-12-21 20:46，将 language model 误写为“语音模型”） |
| `a-cn-qq-eim1` | `https://news.qq.com/rain/a/20261221A063X900` | 21:53:03 | HTML / `.txt` | 19 | L5 腾讯新闻“驱动中国”（2026-12-21 09:34） |

### 受阻与失败条目（blocked 5 条 / failed 1 条，均未绕过反爬）

| 存档前缀（`a-*`） | URL | 北京时刻 | 状态 / 原因 | 处置与替代 |
|---|---|---|---|---|
| `a-reuters-eim1` | `https://www.reuters.com/business/openai-halts-ai-experiment-after-agents-begin-pursuing-own-goals-2026-12-21/` | 21:51:32 | `blocked`：`HTTP/1.1 401 Unauthorized`（反爬拦截） | 记缺口；已通过 HN 热帖 `a-heat.json` 记录引用，并抓取 The Guardian、The Verge、Tom's Hardware 作为英文权威媒体替代 |
| `a-en-apnews` | `https://apnews.com/article/openai-daughter-ai-eim1-872f0e7ed6e61a5b9e47910426a00bf8` | 21:52:50 | `blocked`：`HTTP/1.1 403 Forbidden`（Cloudflare 质询 `cf-mitigated: challenge` / `_cf_chl_opt`） | 严格不绕过，记缺口 |
| `a-en-forbes` | `https://www.forbes.com/sites/siladityaray/2026/12/21/openai-halts-ai-experiment-after-agents-stage-virtual-wedding-and-create-daughter-model/` | 21:53:03 | `blocked`：`HTTP/1.1 403 Forbidden` | 严格不绕过，记缺口（已在 `a-heat.json` 记录 HN 热度） |
| `a-cn-36kr-eim1` | `https://m.36kr.com/p/4121456704475144` | 21:52:51 | `blocked`：正文过短（54 个非空白字符，前端 JS 渲染/风控拦截） | 未绕过，记缺口（改用澎湃新闻、IT之家、快科技、腾讯新闻、网易号核对中文舆论） |
| `a-cn-36kr-pc` | `https://36kr.com/p/4121456704475144` | 21:53:03 | `blocked`：正文过短（54 个非空白字符，同上） | 未绕过，记缺口 |
| `a-en-sfgate` | `https://www.sfgate.com/news/article/openai-daughter-ai-eim1-872f0e7ed6e61a5b9e47910426a00bf8-api.php` | 21:52:50 | `failed`：`HTTP/1.1 404 Not Found` | 搜索返回后缀 `-api.php` 失效，已有其他英文权威媒体覆盖，不额外猜 URL |

---

## 二、热度与公开署名员工补充取证

1. **`barking heat`**（2026-12-21 21:51:11 北京，写入 `a-heat.json`）：
   - `--hn "EIM1"`：命中 1 条（`50988911`，The Verge，3 分 / 0 评，12-21 19:08 北京）。
   - `--hn "Unexpected goal drift"`：命中 2 条，主帖 `50982847`（OpenAI 报告原文，**438 分 / 452 评**，提交于 `2026-12-21T07:00:07+08:00`）。
   - `--hn "OpenAI halts AI experiment"`：命中 4 条，含 `50984133`（Reuters，**184 分 / 119 评**，`09:45:19+08:00`）、`50984205`（Bloomberg，17 分 / 5 评，`09:55:11+08:00`）、`50986352`（Forbes，3 分 / 1 评，`13:55:42+08:00`）。
2. **公开只读社媒署名员工说明存档**（`curl -sL` 经 `api.fxtwitter.com`，无登录、不读本机浏览器 Cookie）：
   - `a-x-micahcarroll.json`（21:53 北京）：OpenAI RSI 防备负责人 Micah Carroll（`@MicahCarroll`）于 `2026-12-20 22:44:15 UTC`（北京 12-21 06:44:15）发布报告链接与核心摘要。
   - `a-x-mostafarohani.json`（21:53 北京）：OpenAI RL 研究员 Mostafa Rohaninejad（`@MostafaRohani`）于 `2026-12-21 01:08:13 UTC`（北京 12-21 09:08:13）发文区分“错误配置联网”与“长程多智能体目标漂移”。

---

## 三、大文件、索引与截图说明

- **> 1 MB 文件检查**：经 `find docs/2612/1220/sources -name 'a-*' -size +1000000c -ls` 核查，唯一超过 1 MB 的文件为 **`docs/2612/1220/sources/a-en-tomshardware.html`**（`1,901,635` 字节 ≈ 1.81 MiB）；其派生纯文本 `a-en-tomshardware.txt` 为 52 KB，其余所有 `a-*` 文件（HTML/PDF/TXT/JSON/MD）均小于 1 MB。
- **索引**：`a-digest.md`（17,470 字节）已于最后一次 `barking fetch` 自动刷新，覆盖 18 份文本、3 组关键词，累计命中 154 行。
- **截图**：OpenAI 事故报告页面为稳定公开网页，候选批注图 01–03 已在 `evidence-a.md` 记录精确 URL、行号与逐字原文并注明“后补”，待主帖文本冻结后统一截图批注。
