# 1216 期取证抓取与截图记录（A 组）

时间均为北京时间（UTC+8，本机时区）。完整原始记录：`a-fetch-log.jsonl`、`a-shots-log.jsonl`。

## 一、文本抓取（`barking fetch`）

- 命令形态：`barking fetch docs/2612/1216 a <清单.tsv>`，清单为 `name<TAB>url`；文件落盘 `sources/a-<name>.{html,txt,headers}`。
- 时间：2026-12-18 01:02:55–01:06:33 北京（响应头 Date 为 2026-12-17 16:23–17:06 GMT）。
- 成功（200，正文可读）：

| name | URL | 北京时刻 | 备注 |
|---|---|---|---|
| replit-acquires | `https://replit.com/news/replit-acquires-cline` | 01:02:55 | 新闻稿；meta `2026-12-16T16:00:00.000Z` |
| cline-announcement | `https://cline.bot/announcement` | 01:02:56 | 公告；Q&A 答案在折叠区 DOM 内 |
| hf-hydra | `https://huggingface.co/perplexity-ai/hydra-1-flash` | 01:02:57 | 模型卡；仓库 createdAt `2026-12-15T21:06:56Z` |
| vals-hydra | `https://www.vals.ai/models/perplexity_hydra-1-flash` | 01:02:59 | 模型页；Last-Modified `2026-12-17 15:01:35 GMT` |
| vals-legal | `https://www.vals.ai/benchmarks/legal_research` | 01:03:02 | 法律榜页（as of December 17, 2026） |
| gemini-live | `https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-live-duplex-1/` | 01:03:02 | meta published `2026-12-16T20:00Z` |
| hydra-repo | `https://github.com/perplexityai/hydra` | 01:03:08 | Apache-2.0 代码库；README 含 `PERPLEXITY_API_KEY` 说明 |
| cognition-zellic | `https://www.cognition-labs.com/blog/zellic-joining-cognition` | 01:03:08 | 重定向至 `https://cognition.com/blog/zellic-joining-cognition`；meta `2026-12-16T09:00-08:00` |
| opensky-github | `https://github.com/saadkamal/opensky` | 01:03:08 | MIT；4.5k 星；v0.9.0 |
| opensky-hn | `https://news.ycombinator.com/item?id=50920909` | 01:03:08 | 581 points、151 comments |
| meta-muse | `https://about.fb.com/news/2026/12/introducing-muse-image-2-muse-video-2-new-ai-features/` | 01:03:16 | meta published `2026-12-16T10:00:38Z` |
| hyimage35 | `https://hunyuan.tencent.com/research/100154?langVersion=zh` | 01:03:08 | **JS 壳**：HTML 6318 字节无正文，不产生 `.txt` |
| vals-finance | `https://www.vals.ai/benchmarks/fabv2-1` | 01:05:46 | 金融榜页（as of December 15, 2026） |
| titanium-blog | `https://deepmind.google/blog/advancing-frontier-cyber-defense-with-gemini-titanium/` | 01:06:33 | meta published `2026-12-16T16:00Z` |

- 失败或不可用：
  - `gemini-changelog`（`https://ai.google.dev/gemini-api/docs/changelog`）：抓到 200 但落盘为 AI Studio 壳页（`<base href="https://aistudio.google.com/">`），正文不可读；本目录仅有 `.headers/.html`，无 `.txt`。未用。
  - `hyimage35-aihot`（`https://aihot.news/items/pj7w0v8repoo9z0p9d5oa9jw1`）：请求失败（协议错误，重试 1 次仍失败），仅存 `.headers` 错误记录。未用。
  - Hy Image 3.5 因而无一手存档；仅见检索摘要，按 L5 线索处理，未进正文与速览。

## 二、截图与批注底图（`barking shot`）

浏览器：headless Chrome（`BARKING_CHROME=/tmp/chrome-nosandbox.sh`，包装脚本加 `--no-sandbox`）。`page` 参数：700 CSS px、DPR 2、DevTools 截图并写 DOM 文字层。时间 2026-12-18 01:11:07–01:15 北京。

1. `page https://cline.bot/announcement clinepage --height 2200`（01:11:07）：1400×4400，24 块。可见块：#2 h1 "Cline is joining Replit!"、#3 第一段（含 "Today, we are joining a larger platform at Replit…"）、#5/#7/#9 小标题与链接、#10 Q&As、#11–13 仅问题（答案折叠，`button aria-expanded="false"`，`div role="region" data-state="closed" aria-hidden="true"` 内为 `As of Dec 16, 2026, new account sign ups are closed.` 等原文）。**折叠答案未显示，`block` 无法裁到；批注底图改用可见标题＋第一段。**
2. `page https://replit.com/news/replit-acquires-cline replitpage --height 3600`（01:11:35）：1400×7200、9 块、117 词，为 Cloudflare 拦截页（"You can email the site owner to let them know you were blocked"，`blocks --find` 两次均为 0 命中）；**不能作批注底图**，Replit 新闻稿只作文本取证（`a-replit-acquires.*`）。原计划 `replit-deal` 批注撤销，`cards.toml` 仅保留可截到的 4 张批注底图。
3. `page https://huggingface.co/perplexity-ai/hydra-1-flash hfpage --height 2600`（01:12:13）：1400×5200、71 块。可见 #27 首段（321B/MoE/8 of 288）、#40 WANDR 段。
4. `page https://www.vals.ai/models/perplexity_hydra-1-flash valspage --height 2600`（01:12:31）：1400×5200、94 块。#7 首段（open-weight、released December 16, 2026、#10 of 47）、#33–46 两行基准（63.52% 23/54；55.77% 10/47）。

裁切（`shot block`，输出须为 `images/` 下裸文件名；文字层写入 `sources/text-layer/`）：

| 输出底图 | 来源页（`--url`） | 块 | 尺寸 | 文字层 | 北京时刻 |
|---|---|---|---|---|---|
| `images/cline-join-raw.png` | `https://cline.bot/announcement`（clinepage） | 2-3 | 1338×497 | `sources/text-layer/cline-join-raw.tsv`（66 词） | 01:14 |
| `images/hf-hydra-raw.png` | `https://huggingface.co/perplexity-ai/hydra-1-flash`（hfpage） | 27 | 1239×210 | `sources/text-layer/hf-hydra-raw.tsv`（30 词） | 01:14 |
| `images/vals-hydra-raw.png` | `https://www.vals.ai/models/perplexity_hydra-1-flash`（valspage） | 7 | 1308×124 | `sources/text-layer/vals-hydra-raw.tsv`（27 词） | 01:14 |
| `images/hf-wandr-raw.png` | `https://huggingface.co/perplexity-ai/hydra-1-flash`（hfpage） | 40 | 1264×387 | `sources/text-layer/hf-wandr-raw.tsv`（87 词） | 01:15 |

- 说明：`hfpage` 的 block 裁切提示与 `fixed:div` 重叠（0,96–1400,5200），为页面自身固定层；成图逐张打开核对未见遮挡文字。
- 截图为原页快照（2026-12-18 凌晨北京），`cards.toml` 的 `source` 标「2026-12-18 存档」；页面日期与发布时区见 `evidence-a.md` 与 `fact-check.md`。
- 未做 Reddit 热度抓取（本期未记录热度文件），热度只在选题时以扫描材料与 HN 页核对。
