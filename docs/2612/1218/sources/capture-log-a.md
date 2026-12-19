# 1218 期取证抓取记录（A 组）

时间均为北京时间（UTC+8，本机时区）。原始抓取日志：`a-fetch-log.jsonl`；关键词索引：`a-digest.md`；热度记录：`a-heat.json`（及直抓 HN 页面 `a-hn-50960304.*`）。

## 一、文本与原件抓取（`barking fetch`）

共分 6 批调用 `barking fetch docs/2612/1218 a <临时清单.tsv>`（临时清单均写于 `/tmp/`，未入仓），时间 2026-12-20 01:34:48–01:39:14 北京，合计请求 25 条，成功 23 条、blocked 1 条、failed 1 条。

### 成功条目（23 条，HTTP 200，正文可读）

| 存档前缀（`a-*`） | URL | 北京时刻 | 类型 / 体积 | 行数 | 用途 |
|---|---|---|---|---|---|
| `a-anthropic-expanding-safeguards` | `https://www.anthropic.com/news/expanding-safeguards-ai-research` | 01:34:49 | HTML 170 KB | 149 | 主源 L1（Sam McCandlish 12/18 长文） |
| `a-anthropic-aird-risk-update` | `https://www.anthropic.com/dec-2026-aird-risk-update`（302→PDF） | 01:36:07 | **PDF 2.62 MB**（`.txt` 111 KB） | 2039 | 自链 L1（2026-12-10 AI R&D 风险更新，Model 7） |
| `a-anthropic-rsi` | `https://www.anthropic.com/institute/recursive-self-improvement` | 01:36:01 | HTML 230 KB | 253 | 自链 L1（递归自我改进背景） |
| `a-anthropic-independent-evaluators` | `https://www.anthropic.com/news/an-update-on-independent-evaluators` | 01:36:02 | HTML 164 KB | 149 | 自链 L1（METR 外部评估权限边界） |
| `a-anthropic-distillation-defenses` | `https://www.anthropic.com/news/distillation-defenses` | 01:36:02 | HTML 182 KB | 192 | 自链 L1（10/12 反蒸馏报告） |
| `a-dario-pace-part-2` | `https://darioamodei.com/post/we-must-pace-the-frontier-part-2` | 01:36:01 | HTML 106 KB | 121 | 自链 L1/L2（推迟 6 周与 14 天等待期细则） |
| `a-platform-refusals-fallback` | `https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback` | 01:36:01 | **HTML 1.24 MB**（`.txt` 67 KB） | 1942 | L1 API 回退与计费文档（对照 1126 发现 `frontier_llm` 释义改写） |
| `a-support-switched-models` | `https://support.claude.com/en/articles/15363606-why-claude-switched-models-in-your-conversation-with-fable-models` | 01:36:01 | HTML 242 KB | 216 | L1 帮助中心（Fable 回退规则） |
| `a-support-opus-switched` | `https://support.claude.com/en/articles/16049681-why-claude-switched-models-in-your-conversation-with-opus-5-or-opus-5-5` | 01:36:59 | HTML 241 KB | 231 | L1 帮助中心（Opus 5 / 5.5 回退规则） |
| `a-hn-50960304` | `https://news.ycombinator.com/item?id=50960304` | 01:36:49 | HTML 0.98 MB（`.txt` 388 KB） | 5433 | L6 HN 讨论帖（642 分 / 678 评） |
| `a-en-euronext-reuters` | `https://live.euronext.com/en/financial-news/anthropic-expands-claude-safeguards-ai-research` | 01:36:50 | HTML 217 KB | 1253 | L4 路透社电稿全文（Euronext 转载） |
| `a-en-interconnects` | `https://www.interconnects.ai/p/anthropics-guardrails-against-open` | 01:36:50 | HTML 210 KB | 181 | L4/评论（Nathan Lambert 12/19 批评长文） |
| `a-cn-cls-2566735` | `https://m.cls.cn/detail/2566735` | 01:36:49 | HTML 37 KB | 27 | L4 财联社快讯（12-19 09:47） |
| `a-cn-cls-2566746` | `https://m.cls.cn/detail/2566746` | 01:36:49 | HTML 36 KB | 27 | L4 财联社快讯（12-19 10:33） |
| `a-cn-zaobao-10177753` | `https://www.zaobao.com/news/world/story20261219-10177753` | 01:36:50 | HTML 175 KB | 443 | L4 联合早报（含 Opus 5.5 对象错写） |
| `a-cn-bjnews-orig` | `https://www.bjnews.com.cn/detail/1797648032129853.html` | 01:39:12 | HTML 51 KB | 202 | L4 新京报贝壳财经原页（12-19 11:02） |
| `a-cn-sina-bjnews1` | `https://finance.sina.com.cn/tech/roll/2026-12-19/doc-inkerrvq5547384.shtml` | 01:38:08 | HTML 108 KB | 240 | L5 新浪科技转新京报贝壳财经（对照一致） |
| `a-cn-sohu-1` | `https://www.sohu.com/a/1116955101_616824` | 01:37:49 | HTML 20 KB | 48 | L5 搜狐转贝壳财经（对照一致） |
| `a-cn-sina-bjnews5` | `https://finance.sina.com.cn/tech/digi/2026-12-19/doc-inkerrvq5555808.shtml` | 01:38:08 | HTML 110 KB | 250 | L5 新浪科技转 IT之家（12-19 11:20） |
| `a-cn-ifeng` | `https://finance.ifeng.com/c/8yyiNGQ61te` | 01:37:49 | HTML 217 KB | 100 | L5 凤凰网转华尔街见闻（12-19 10:19） |
| `a-cn-sina-usstock` | `https://finance.sina.com.cn/stock/usstock/c/2026-12-19/doc-inkerrvq5498430.shtml` | 01:37:49 | HTML 98 KB | 427 | L5 新浪美股/环球市场播报（严重误译案例） |
| `a-cn-sina-bjnews3` | `https://cj.sina.cn/articles/view/5953189932/162d6782c067056izt` | 01:38:09 | HTML 39 KB | 214 | L5 新浪看点资讯（转马斯克评 Sweeney 案） |
| `a-cn-winzheng` | `https://www.winzheng.com/article/anthropic-limits-claude-ai-research-capabilities` | 01:39:14 | HTML 60 KB | 274 | L5 中文科技聚合对照 |

### 失败 / 受阻条目（2 条）

- `a-cn-36kr`（`https://36kr.com/newsflashes/4118531321155588`）：01:37:55 HTTP 200，但 `result: blocked`（正文仅 54 非空白字符，需 JS 渲染/反爬拦截，无 `.txt`）。因已有财联社、新京报、联合早报、凤凰/华尔街见闻、新浪美股、IT之家等多家全文对照，未再启浏览器补抓。
- `a-cn-eet`（`https://www.eet-china.com/mp/a547808.html`）：01:38:46 `result: failed`（全局超时 60s 未响应，仅空 `.headers`）。同上，仅作次级转述线索，不影响取证完整性。

## 二、热度与补充一手原件（`barking heat` / `curl`）

1. **`barking heat`**（01:34:50 北京，写入 `a-heat.json`）：
   - HN 查询 `"Expanding safeguards for AI research"` 命中 0 条（因原文实际标题为 `"Expanding our safeguards on AI research"`）；后改查 HN Algolia API 定位到帖号 `50960304`，并由 `barking fetch` 完整抓取归档为 `a-hn-50960304.*`（642 分 / 678 评）。
   - Reddit 搜索被重定向至 `old.reddit.com/login`（返回 HTML 登录页而非 JSON），未绕过登录，记入 `a-heat.json` errors。
2. **官方评测原图直存**（`curl -sL`，01:35 北京）：
   - `a-anthropic-fig1-honesty.png`（64 KB，1920×830，来源 `https://assets.claude.com/58c4f529037701c4a6c51983dc9474d506e9df69.png`）
   - `a-anthropic-fig2-coding-ml.png`（116 KB，1920×1559，来源 `https://assets.claude.com/c7e5de93cc95a781d34ff51c027c46618527426e.png`）
   - 两图均已通过多模态识图逐项核对坐标、图例、数值、误差线与脚注，记入 `evidence-a.md` A5。
3. **关联署名公开帖**（`curl -sL` 经公开只读接口 `api.fxtwitter.com`，无登录/无 Cookie）：
   - `a-sam-mccandlish-cm-post.json`（Sam McCandlish 2026-12-04 16:15:28 UTC，原文 L69 自链，谈 Anthropic 多数模型训练算力 `< 1e26 FLOPs`）
   - `a-alpoge-safeguards.json`（Anthropic 员工 Levent Alpöge 2026-12-18 21:13:02 UTC，HN 讨论引述，谈密码学/数论内部护栏）

## 三、大文件与截图说明

- **>1 MB 文件检查**：
  - **纯文本（`.txt` / `.md` / `.json`）**：无任何单个文本文件超过 1 MB（最大 `.txt` 为 `a-hn-50960304.txt` 388 KB）。
  - **原件（HTML / PDF，待主执行方走 OpenList 归档）**：`a-anthropic-aird-risk-update.pdf`（2.62 MB）与 `a-platform-refusals-fallback.html`（1.24 MB）超过 1 MB，特此指出。
- **截图**：本次取证对象（Anthropic 官方长文、帮助中心、API 文档、主流新闻）均为稳定公开页，候选批注图（01–03）已在 `evidence-a.md` 给出逐字摘句并注明“后补”，待正文定稿后统一裁切；官方两张评测图 PNG 原件已提前存档。
- **索引刷新**：01:39 运行 `barking digest docs/2612/1218 a ... --brief` 更新 `a-digest.md`（23 份文本，1248 行命中）。
