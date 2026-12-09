# 1208 期后补截图清单（正文定稿后）

做法见 `docs/workflow/harness.md` 第 6 节第 5 步：`barking shot docs/2612/1208 s page <URL> <名>` → `blocks <名> --find "<摘句>"` → `block <名> <输出名>.png <块号>`。输出放 `images/`（`-raw.png` 是批注底图）。找不到摘句先换 `--skip`/`--height` 重截；仍找不到再对照存档，记入回报。

| 输出名 | URL | `--find` 摘句 | 备注 |
|---|---|---|---|
| or-openweight-raw | https://openrouter.ai/state-of-ai/2026 | Open-weight models handled 73% of tokens in the week of November 9 | 批注底图：整段（到 “Closed-weight models still take nearly three-quarters of every dollar spent on OpenRouter.”），可带上前后段与小标题 |
| or-china-raw | https://openrouter.ai/state-of-ai/2026 | Seven of the top ten open-weight labs by tokens are based in China | 批注底图：整段（含 “83% of open-weight tokens over the full period and 87% in the last eight weeks”） |
| nb3-blog-best-raw | https://blog.google/innovation-and-ai/models-and-research/gemini-models/nano-banana-3/ | Nano Banana 3 is our best and most precise image model yet | 批注底图：首屏标题、日期与该句所在段 |
