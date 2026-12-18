# 1217 期取证抓取与截图记录（A 组）

时间均为北京时间（UTC+8，本机时区）。原始记录：`a-fetch-log.jsonl`、`a-shots-log.jsonl`。

## 一、文本抓取（`barking fetch`）

- 命令：`barking fetch docs/2612/1217 a <清单.tsv>`；时间 2026-12-19 01:49:40–01:50:45 北京。
- 成功（200，正文可读）：`google-controls`（`blog.google` 教育博客，826 行）、`bloomberg-google`（469 行，付费墙，仅前两段可读）、`hn-google`（2107 行）、`claude-blog`（781 行）、`claude-changelog`（755 行）、`suno-blog`（136 行）、`suno-help`（120 行）、`techcrunch-suno`（307 行）、`pplx-blog`（295 行）、`pplx-help`（312 行）、`secureainow`（254 行）、`openai-gpt-live`（354 行）、`techcrunch-openai-live`（310 行）、`mistral-5`（565 行）、`claude-support`（227 行）。
- 失败/不可用：
  - `google-ftc`（FTC 新闻稿）：`barking fetch` 两次均返回 HTTP 404（本地仅 `.headers/.html` 404 页）；curl 直连返回 403。改用 WebFetch 读取全文并保存摘录 `a-google-ftc-excerpt.txt`（2026-12-19 02:00 北京），未取得 HTML 存档。
  - `ftc-complaint`、`ftc-order`（FTC PDF）：404，未下载。
  - `axios-court`：403 Cloudflare 质询，未取得正文，仅作线索。
  - `reuters-google`：401，未取得正文；HN 帖子标题链接至 Reuters（`a-hn-google.txt` L5），正文只作热度。
- 另：`techcrunch-openai-live` 抓取成功，仅作交叉线索，未入正文。

## 二、截图与批注底图（`barking shot`）

浏览器：headless Chrome（`BARKING_CHROME=/tmp/chrome-nosandbox.sh`，包装脚本加 `--no-sandbox`）。时间 2026-12-19 01:57–01:58 北京。

1. `page https://blog.google/products-and-platforms/products/education/ai-products-controls/ gpage --height 2400`：1400×4800，20 块；#14 为学校/家长可选无 AI 搜索段（1256×232 裁切，53 词）。
2. `page https://news.bloomberglaw.com/artificial-intelligence/google-went-hardcore-in-bringing-ai-to-kids-documents-show bpage --height 2200`：1400×4400；#10 为首段（1088×237，40 词）。
3. `page https://claude.com/resources/articles/talk-instead-of-type cpage2 --height 5200`：1400×10400；#29 为 Quick write 隐私段（1253×383，75 词），#30 为套餐/限制段（1257×210，41 词）。
4. `page https://claude.com/changelog/dictate-with-quick-write cchangelog --height 2200`：1400×4400，41 块；#9 为「Quick write, now rolling out in beta…」段；仅作核对，未裁切。

| 输出底图 | 来源页 | 块 | 尺寸 | 文字层 | 北京时刻 |
|---|---|---|---|---|---|
| `images/google-schools-raw.png` | `https://blog.google/products-and-platforms/products/education/ai-products-controls/`（gpage） | 14 | 1256×232 | `sources/text-layer/google-schools-raw.tsv`（53 词） | 01:58 |
| `images/bloomberg-docs-raw.png` | `https://news.bloomberglaw.com/artificial-intelligence/google-went-hardcore-in-bringing-ai-to-kids-documents-show`（bpage） | 10 | 1088×237 | `sources/text-layer/bloomberg-docs-raw.tsv`（40 词） | 01:58 |
| `images/claude-quickwrite-raw.png` | `https://claude.com/resources/articles/talk-instead-of-type`（cpage2） | 29 | 1253×383 | `sources/text-layer/claude-quickwrite-raw.tsv`（75 词） | 01:58 |
| `images/claude-availability-raw.png` | 同上（cpage2） | 30 | 1257×210 | `sources/text-layer/claude-availability-raw.tsv`（41 词） | 01:58 |

- `cpage2` 的 block 29/30 裁切与 `fixed:div` 重叠（0,0–1400,10400），为页面自身固定层；成图逐张打开未见遮挡文字。
- 截图为原页快照（2026-12-19 凌晨北京），`cards.toml` 的 `source` 标「2026-12-19 存档」；页面日期见 `evidence-a.md` 与 `fact-check.md`。
- 未保存备用截图；FTC 新闻稿无可截 HTML，改用文字摘录与 Google 博客/彭博截图。
