# A 组抓取与截图日志（1215 期）

> 执行时间：2026-12-17 00:30–00:50 北京时间（UTC+8）。自动记录另见同目录 `a-fetch-log.jsonl`、`a-shots-log.jsonl`、`a-heat.json`，全文索引 `a-digest.md`。本组只新增 `sources/a-*`、`sources/evidence-a.md`、`sources/capture-log-a.md`、`images/01-*.png`–`12-*.png`，以及截图工具自动写出的 `sources/text-layer/01–12-*.tsv`；未改动正文、他组文件或提交。
> 本机时区 UTC+8，以下均为北京时间。只访问公开页面，未登录、未读浏览器 Cookie、未绕过任何付费墙。

## 一、网页与文本抓取（`barking fetch docs/2612/1215 a a-manifest.tsv`）

命令开始于 2026-12-17 00:31:00 北京；9 条全部 HTTP 200 / `ok`，无 blocked、无 failed。清单 `sources/a-manifest.tsv`；每条自动写入 `a-fetch-log.jsonl`。

| 序号 | 北京时间 | URL（最终 URL 同，无跳转） | 工具 | 输出文件 | 状态 / 字节 / 备注 |
|---|---|---|---|---|---|
| 1 | 12-17 00:31:02 | `https://developer.nvidia.com/blog/nvidia-nemotron-3-5-decision-brings-fast-accurate-decisions-to-ai-agents/` | `barking fetch` | `a-nvblog.html/.txt/.headers` | 200 ok；HTML 237,702 B，`.txt` 232 行；页面日期 Dec 15, 2026；HTML 元 `article:published_time=2026-12-15T16:00:00+00:00`、`dateModified=2026-12-15T22:56:08+00:00`；署名 Udi Karpas、Mehran Maghoumi、Maryam Motamedi |
| 2 | 12-17 00:31:02 | `https://build.nvidia.com/nvidia/nemotron-3.5-decision-8b` | `barking fetch` | `a-build.html/.txt/.headers` | 200 ok；HTML 316,100 B，`.txt` 118 行；服务端渲染的模型入口页（含 curl 示例、Free Endpoint Available、Download Available Not available、Last Modified "21 hours ago"） |
| 3 | 12-17 00:31:02 | `https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-NVFP4` | `barking fetch` | `a-hf-nvfp4.html/.txt/.headers` | 200 ok；HTML 321,936 B，`.txt` 1,074 行；模型卡摘要表、许可证、AA 分项（58/83/95/57/48/75）、Decision Index 0.4.1 Full score 56.53 |
| 4 | 12-17 00:31:02 | `https://huggingface.co/nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16` | `barking fetch` | `a-hf-bf16.html/.txt/.headers` | 200 ok；HTML 347,771 B，`.txt` 1,284 行（本组最大 `.txt`，39,280 B）；仅关键词核对（8.49B / 131,072 tokens / OpenMDW 1.1） |
| 5 | 12-17 00:31:02 | `https://artificialanalysis.ai/articles/nvidia-nemotron-3-5-decision` | `barking fetch` | `a-aa-article.html/.txt/.headers` | 200 ok；HTML 159,315 B，`.txt` 124 行；标题、Key Takeaways、details 与 DeepInfra 条件句；`datePublished=2026-12-15` |
| 6 | 12-17 00:31:02 | `https://artificialanalysis.ai/es/articles/nvidia-nemotron-3-5-decision` | `barking fetch` | `a-aa-article-es.html/.txt/.headers` | 200 ok；HTML 160,624 B，`.txt` 124 行；派工单提到的 `/es/` 路径可访问：导航为西语、**正文为英文**（数值句与英文页一致），正文链接指向 `/es/decision-models/...`。正文引用以英文页为准 |
| 7 | 12-17 00:31:02 | `https://artificialanalysis.ai/decision-models/nemotron-3-5-decision` | `barking fetch` | `a-aa-model.html/.txt/.headers` | 200 ok；HTML 527,678 B，`.txt` 252 行；#22/34、66、#1/34 Cost $0、#4/34 Time 98 ms、median 68 / 199 ms、Time per Task 定义、Provider DeepInfra、Input price $0.00；`.html` 内嵌 Next.js 数据包含 34 个 `decisionModel` 记录（本组排名的复算来源） |
| 8 | 12-17 00:31:02 | `https://artificialanalysis.ai/evaluations/artificial-analysis-decision-index` | `barking fetch` | `a-aa-index.html/.txt/.headers` | 200 ok；HTML 563,573 B，`.txt` 307 行（本组最大 HTML）；Decision Index v2.1 组成（AA-Paperclip 30%、EvalSafe 15%、AA-Omniscience 15%、HLE 15%、AA-Symmetry 15%、When2Call 10%）、各评测定义、Speed 定义 |
| 9 | 12-17 00:31:04 | `https://openrouter.ai/data/october-2026` | `barking fetch` | `a-openrouter-oct.html/.txt/.headers` | 200 ok；HTML 218,416 B，`.txt` 460 行；Highlights "Decision models now see 21% of all requests"、正文 "rose to 21% of all requests by the week of October 26"、token/花费口径警示、方法说明 |

- 体积：**没有任何单个文本超过 1 MB**。最大派生文本为 `a-hf-bf16.txt`（39,280 B）；最大原始 HTML 为 `a-aa-index.html`（563,573 B）。
- 抓取内容均为服务端返回的匿名公开页；`.headers` 只含状态行、URL、Content-Type、Date 与未存档响应头计数。
- 原「已知情况」的 URL 全部直接可用；AA 文章 `/articles/...` 与 `/es/articles/...` 均 200，无需猜测其它路径。AA 模型页与 OpenRouter 数据为动态页，正文数值取自服务端渲染文本；排名/分项以抓取时点（2026-12-17 00:31 北京）为准。

## 二、热度与查重

| 项 | 北京时间 | 工具 | 结果 |
|---|---|---|---|
| HN 热度 | 12-17 00:39:57 | `barking heat docs/2612/1215 a --hn "Nemotron 3.5 Decision" --reddit "Nemotron 3.5 Decision"` | HN 2 条，均 1 分：`50909359`（12-16 03:15，NVIDIA 博客帖，1 评）、`50908354`（12-16 02:03，HF NVFP4 帖，0 评）。写入 `a-heat.json` |
| Reddit 热度 | 12-17 00:39:57 | 同上 | **失败**：搜索被 302 到 `https://old.reddit.com/login/?reason=lor2&dest=...`，返回 `text/html`（339,494 B）非 JSON，`expected value at line 2 column 5`；未重试、未登录，失败原因记入 `a-heat.json.errors`；`reddit:{}` |
| 查重（关键词复查） | 12-17 00:30 | `barking dedup "Nemotron;Decision"`、`"Nemotron 3.5"`、`"Nemotron"` | 比对 182 行。`"Nemotron;Decision"` 2 处：`daily-scan.md:147`（旧速览含 Gemini-Decision-1，与 Nemotron 无关）、`daily-scan.md:172`（旧条目裁判统计里的 Nemotron 复判，无关）；`"Nemotron 3.5"` 0 处；`"Nemotron"` 仅 1 处（`daily-scan.md:172`）。**均为旧模型/评测条目，无本模型** |
| 索引刷新 | 12-17 00:40 | `barking digest docs/2612/1215 a "Nemotron 3.5 Decision;nemotron-3-5-decision" "18 ms;18ms;median latency" "98ms;98 ms;Time per Task;timePerTaskMs" "66;Decision Index" "206ms;199 ms;median" "Elephant 9B;Decider Flash;Jev 1.14;Gemini Decision 1;GPT-6 Luna" "OpenMDW;openmdw-1.1" "DeepInfra;NVFP4" "21%;20% of all requests;OpenRouter" "CrowdStrike;Thoughtworks;SAP;Docusign;Plurai;WRITER" --brief` | `a-digest.md`：9 份文本、10 组关键词、累计命中 318 行、13,317 B、195 行 |

## 三、截图工具故障与替代

1. **无包装 headless Chrome 失败**：00:32 首次 `barking shot docs/2612/1215 a page … nvblog` 报 `error: Chrome 断开了调试连接`（日志 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-shot/26121215-a/nvblog-chrome.log`），未产出页面图；同因，`barking sheet` 首次（00:37 左右）报 `联系表截图失败：Chrome 断开了调试连接`（临时 HTML `/var/folders/.../barking-sheet-10096/sheet-1.html`）。
2. **修复**：按环境说明创建临时包装 `/tmp/chrome-nosandbox.sh`：
   ```sh
   #!/bin/sh
   exec "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --no-sandbox "$@"
   ```
   之后所有 `barking shot …` 与 `barking sheet …` 均加 `BARKING_CHROME=/tmp/chrome-nosandbox.sh` 运行成功；未读取浏览器 Cookie，页面为匿名访问（无登录态）。
3. **NVIDIA 页 Cookie 同意浮层**：`developer.nvidia.com` 页面带固定 Cookie 同意面板（page 截图中为 `fixed:div`，在 `nvblog-full` 中位于裁图坐标约 y=1545–2110），会遮住首屏下方正文一部分。本组不点击面板，改用**避开被遮块的块号裁切/分段拼接**（跳过 hero 图与视频/图 1、图 2、Cookie 面板所在 y 段）；`nvblog-full` 0–5200 CSS px（图片 0–10400 px）覆盖到 WRITER 前半，余下正文用 `nvblog-bottom`（--skip 5000）补拍。
4. **AA 模型页底部中文提示浮层**：`aa-model-bottom` 右下有固定「本页面提供中文版本」提示（裁图坐标 y≈7668–7952），9 号图只取 Speed 定义块（44–46），未带入。
5. **OpenRouter 顶部公告条**：`openrouter-bottom` 截到固定公告条（页顶），11 号图只取块 4–7（页内 8957 CSS px 之后），未带入。

## 四、页面截图（中间图，存 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-shot/26121215-a/`，不占 `images/` 编号）

均为 `BARKING_CHROME=/tmp/chrome-nosandbox.sh barking shot docs/2612/1215 a page <URL> <name> [--height N] [--skip N]`（700 CSS px 宽、DPR 2、headless Chrome，DevTools 截取 + DOM 文字层）。

| 名称 | 时间 | URL | 尺寸（图片 px） | 覆盖/结果 |
|---|---|---|---|---|
| `nvblog` | 00:32:47 | NVIDIA 博客 | 1400×3200（--height 1600） | 成功；仅首屏，Cookie 面板遮在 y465–909 附近；仅作故障后验证，不用于终图 |
| `nvblog-full` | 00:33:39 | NVIDIA 博客 | 1400×10400（--height 5200） | 成功；页面全长 10198 CSS px，本图 0–5200 CSS px；块 1–52（含 cookie 块 50–52）。用于 01–06 |
| `nvblog-bottom` | 00:36:34 | NVIDIA 博客 | 1400×10400（--height 5200 --skip 5000，实际 scroll_y=4998） | 成功；块 1–60；块 3 的 Docusign 句首被截断、块 4 Plurai、块 5 WRITER、块 6 图 3；Cookie 面板在 y1545–2110 |
| `aa-article-shot` | 00:34:29 | AA 文章 | 1400×5200（--height 2600） | 成功；页面全长 4374 CSS px；块 1–24；含标题、Key Takeaways、details、DeepInfra 句、AA-Paperclip 句 |
| `aa-model-shot` | 00:34:45 | AA 模型页 | 1400×6800（--height 3400） | 成功；页面全长 9992 CSS px，本图 0–3400 CSS px；块 1–77（含 #22/34、66、#4/34、98 ms、$0、Comparison Summary、Technical specifications） |
| `aa-model-bottom` | 00:35:12 | AA 模型页 | 1400×8000（--height 4000 --skip 5992） | 成功；块 1–79（相对图坐标）；块 44–50 为 Speed / Time per Task 定义；右下中文提示浮层在 51–53/固定元素 |
| `hf-nvfp4-shot` | 00:35:31 | HF NVFP4 卡 | 1400×4800（--height 2400） | 成功；页面全长 15952 CSS px；块 1–74（含 License 标签、块 40 "Model Summary"、块 41 汇总表） |
| `hf-nvfp4-bench` | 00:38:49 | HF NVFP4 卡 | 1400×3600（--height 1800 --skip 2300） | 成功；块 1–17；块 12–14 Benchmarks 表（66 / 56.53 与说明）；块 17 分项表在底边被截断，故另拍 comp |
| `hf-nvfp4-comp` | 00:39:08 | HF NVFP4 卡 | 1400×3000（--height 1500 --skip 3600） | 成功；块 1–12（相对图坐标）；块 3–5 为 "Artificial Analysis Decision Index v2.1" 标题、说明与六项分项表 |
| `openrouter-shot` | 00:35:52 | OpenRouter 月报 | 1400×18000（--height 9000） | 成功；页面全长 12657 CSS px；块 1–42（0–9000 CSS px），含 Highlights 与 Decision 句仅块 9；未用于终图 |
| `openrouter-bottom` | 00:36:12 | OpenRouter 月报 | 1400×7400（--height 3700 --skip 9000，实际 scroll_y=8957） | 成功；块 1–66（相对图坐标）；块 4–7 为 "Decision models reached 21% of requests" 段（标题、正文、token/花费提示、周度图） |

## 五、终图记录（`images/01–12`，共 12 张，A 组上限）

`barking shot block/stack` 自动向 `a-shots-log.jsonl` 追加记录（含 URL、块号或拼接线框、最终尺寸）；`text-layer/01–12-*.tsv` 为工具写出的文字层。所有终图均未改像素，只裁切/拼接；**均为浅色底页面**（AA 模型页为浅灰 #f1f2f4，其余白底），无深色底页面。未发现任何抓取者账号、头像等身份信息入图。

| 文件 | 落下时间 | 来源页 & 锚点/块号 | 尺寸 | 说明与已知缺陷 |
|---|---|---|---|---|
| `01-nvblog-18ms.png` | 00:36:57 | NVIDIA 博客 `nvblog-full` 块 29–30（h3 "How accurate and fast is it?" + 18 ms 段） | 1255×417 | 完整含 "median latency is about 18 ms per decision on one NVIDIA RTX PRO 6000, the lowest of any model with 5 billion to 10 billion parameters." 与 "only faster models on the board are much smaller and score far lower."；不含下方 EXO 段 |
| `02-nvblog-two-modes.png` | 00:37:19 | 同页 `nvblog-full` 块 27–28（h3 "One model, two modes" + 整段） | 1250×529 | 含 fast mode / accurate mode 两句与末句 "That pays off on long inputs…" |
| `03-nvblog-input-format.png` | 00:37:20 | 同页 `nvblog-full` 块 21–25（"Decision models work differently…" 至 "…without generating any text."） | 1244×502 | 含三条输入（state 可为 plain text or JSON / question / options）与 "returns a probability for every option, without generating any text."；不含 Figure 1 图片与图注（块 26） |
| `04-nvblog-8b-first-fastest.png` | 00:37:27 | 同页 `nvblog-full` 三段拼接：标题(样块 7) y350–505、日期+署名 y1205–1312、正文块 16–17 y2194–2846 | 1224×962 | 含标题、Dec 15, 2026、作者三人、"open, customizable 8B model"、"The first decision model from NVIDIA"、"fastest model with 5 billion to 10 billion parameters"；**拼接跳过 hero 图与 cookie 面板**（段间留白 24 px）；日期行右侧 "Like / Discuss (0)" 的 "+14 Like Discuss (0)" 部分入框（x≤1312，Discuss 块止 1306） |
| `05-nvblog-partners-security.png` | 00:37:20 | 同页 `nvblog-full` 块 33–38（"Where does it fit in an agent?" 至 Thoughtworks） | 1260×1080 | 含合作方引语段、Secure 两项（CrowdStrike 15%、Harvey）与 Thoughtworks 59/66、72/72、0.48 s vs 14.2 s；**不含** Route（块 39–41）与 Triage/SAP（块 42–43） |
| `06-nvblog-partners-triage.png` | 00:37:20 | 同页 `nvblog-full` 块 42–48（Triage/SAP、Post-train 标题、段首、Docusign、Plurai） | 1250×1051 | 含 SAP 98.7%/4,062、Docusign 66→82 与 93→94、Plurai 37.6→52.3；**不含 WRITER 句**（块 49 超出 nvblog-full 的 10400 px 底边，WRITER 在 `nvblog-bottom` 块 5）；底边 padding 较紧但 Plurai 末句完整可读。受 12 张上限限制未再单独裁 WRITER 图，原句见 `a-nvblog.txt` 第 125 行 |
| `07-aa-article-takeaways.png` | 00:37:35 | AA 文章 `aa-article-shot` 四段拼接：y185–1350（日期、标题、Key Takeaways、details）、y1950–2048（"At 8B parameters…"）、y2742–2838（"Measured on a pre-release DeepInfra endpoint…"）、y3406–3502（"On AA-Paperclip…"） | 1353×1527 | 含标题 "tying for #1 among open weights decision models under 10B parameters"、三条 Key Takeaways（66、Elephant 9B、98ms/206ms、Jev 1.14/Gemini Decision 1 66、GPT-6 Luna 60）、details（128k、8B、OpenMDW 1.1）、DeepInfra NVFP4 句、AA-Paperclip 句；**拼掉**三张图表（块 14/16/18），段间留白 24 px |
| `08-aa-model-header.png` | 00:37:36 | AA 模型页 `aa-model-shot` 两段拼接：y252–1020（面包屑、Released December 2026、标题、三张分数卡）、y1152–1915（Comparison Summary + Technical specifications） | 1350×1555 | 含 #22/34、66、#1/34 $0、#4/34 98 ms、median 68 / 199 ms、pricing 段、Provider DeepInfra、Input modality 图标（T 字文本图标）、Context window 128k、Input price $0.00/1M tokens；**已知缺陷**：最底行 "Index (competitively priced, median: $137)." 下缘贴近图边（文字可辨） |
| `09-aa-time-definition.png` | 00:37:36 | AA 模型页 `aa-model-bottom` 块 44–46（"Speed"、"Artificial Analysis Decision Index: Time per Task"、"Each evaluation's median time per task, averaged with the index's weights · Lower is better"） | 686×438 | 只取定义段，未带入下方 Time per Task 图表（块 49）与中文提示浮层；右侧留白较多 |
| `10-hf-model-summary.png` | 00:37:36 | HF NVFP4 卡 `hf-nvfp4-shot` 块 40–41（"Model Summary" 标题 + 汇总表） | 1264×1406 | 含 Total Parameters 8.49B before quantization、Precision、Maximum Input Length 131,072 tokens (128K)、Inputs/Outputs "Text or JSON inputs and structured JSON decisions"、License "OpenMDW License Agreement, version 1.1" |
| `11-openrouter-21pct.png` | 00:37:37 | OpenRouter 月报 `openrouter-bottom` 块 4–7（标题、正文、token/花费提示、Weekly share 图） | 1384×1486 | 含 "Decision models reached 21% of requests"、"rose to 21% of all requests by the week of October 26"、"On tokens or spend … much smaller slice"、图例与周度份额图（含 0–100% 轴与 Sep 21/Oct 19 刻度）；切入起始 y≈320（相对图），顶部公告条未入框 |
| `12-hf-benchmarks.png` | 00:39:14 | HF NVFP4 卡两段拼接：`hf-nvfp4-bench` y2340–3105（Benchmarks 表 + 吞吐模式说明）、`hf-nvfp4-comp` y560–1648（Decision Index v2.1 标题 + 六项分项表） | 1232×1877 | 含 AA Decision Index v2.1 66（NVFP4, throughput mode, DeepInfra-hosted endpoint）、Decision Index 0.4.1 — Full score 56.53（NVFP4, throughput mode, 1 × NVIDIA RTX PRO 6000）与 AA-Paperclip 58 / EvalSafe 83 / When2Call 95 / Omniscience 57 / HLE 48 / Symmetry 75；两段间留白 24 px |

- 终图数量：01–12 共 12 张，未超 A 组上限；无重做/作废终图。
- 图片底全为浅色，无深色底页面；未含任何个人信息；NVIDIA 页面的 cookie 面板、AA 中文提示、OpenRouter 公告条均未入终图。
- 联系表核对：`barking sheet`（加 `BARKING_CHROME=/tmp/chrome-nosandbox.sh`）输出到 `/tmp/a-sheet1.png`（01–04）、`/tmp/a-sheet2.png`（05–08）、`/tmp/a-sheet3.png`（09–12），已逐张目视复核可读性与框选完整性。

## 六、待清理与未入库项

- 临时文件（可清）：`/tmp/chrome-nosandbox.sh`（截图必需，交接后可删）、`/tmp/a-sheet1.png`、`/tmp/a-sheet2.png`、`/tmp/a-sheet3.png`；失败联系表临时目录 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-sheet-10096/` 与中间截图目录 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-shot/26121215-a/`（页面全图与 blocks.tsv 等，均在仓库外）。
- 自动文本层：`docs/2612/1215/sources/text-layer/01–12-*.tsv`（`barking shot` 自动生成，未手工修改）。
- 未抓取/未完成：Reddit 热度（登录跳转，失败）；HF Decision Index Space 与 EXO local.ai 榜单页（仅经 NVIDIA/HF 转述，未存档）；合作方一手评测（仅 NVIDIA 博客转述）；WRITER 句未单独截图；AA 12-15 当天模型页快照未存（故 206 vs 199 差异原因未核）。
