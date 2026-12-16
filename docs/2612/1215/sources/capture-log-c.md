# C 组抓取日志（1215 期）

> 执行时间：2026-12-17 00:30–00:52 北京时间（UTC+8，本机时区，未换算）。范围：仅 `docs/2612/1215/sources/c-*`。工具：`barking fetch` / `barking digest` / `barking heat`（`./tools/barking/target/release/barking`），另用 WebFetch 只读核对 Alizila 原文。未登录、未读取浏览器 Cookie、未绕过付费墙或质询、未互动。自动明细见 `c-fetch-log.jsonl`、`c-heat.json`。

## 1. 批量存档

### 第一批 `c-list1.tsv`（开始 2026-12-17 00:31:06）

| name | URL | 结果 | 备注 |
|---|---|---|---|
| lyria4-blog | https://blog.google/innovation-and-ai/models-and-research/google-deepmind/lyria-4/ | 200 ok（472,735 B，25,669 B 文本） | `article:published_time` 2026-12-15T18:00:00+00:00（北京 12-16 02:00） |
| gemini-changelog | https://ai.google.dev/gemini-api/docs/changelog | 302→ `https://aistudio.google.com/docs/changelog`；**blocked**（37 个非空白字符，正文由 JS 渲染） | 保留 `c-gemini-changelog.html/.headers`（161,178 B）；后由 markdown 源补齐 |
| claude-science | https://claude.com/blog/claude-science-easier-to-use-and-share | 302→ `https://claude.com/resources/articles/claude-science-easier-to-use-and-share`；200 ok（521,599 B，19,108 B 文本） | `datePublished` 2026-12-15（无时刻）；页面日期 December 15, 2026 |
| metr-monitorability | https://metr.org/blog/2026-12-15-monitorability | 301→ `…/monitorability/`；200 ok（88,447 B，22,963 B 文本） | JSON-LD `datePublished` 2026-12-15T00:00:00-08:00（北京 12-15 16:00） |
| openai-enterprise-2027 | https://openai.com/index/enterprise-ai-in-2027/ | 200 ok（483,234 B，15,928 B 文本） | 正文页头署 December 15, 2026（无时刻/时区）；HTML `publicationDateText` 同 |
| alibaba-happyoyster | https://www.alibabacloud.com/blog/alibaba-unveils-happyoyster-1-5-world-model-and-qwen-audio-3-1-live-voice-model_603892 | 200 ok（29,098 B，8,046 B 文本） | 页面署 December 16, 2026；文末注明转自 Alizila |
| kddi-ai-designs | https://www.kddi-research.jp/english/newsrelease/2026/121601.html | 200 ok（54,761 B，11,209 B 文本） | 「December 16, 2026」「Tokyo, December 16, 2026」，无时刻 |
| eleven-dubbing-v25 | https://elevenlabs.io/blog/eleven-dubbing-v2-5 | 200 ok（439,214 B，10,322 B 文本） | `datePublished` 2026-12-15T12:00:00Z（北京 12-15 20:00），modified 15:20:20Z |

### 第二批 `c-list2.tsv`（开始 2026-12-17 00:32:40，补 Gemini API changelog）

| name | URL | 结果 | 备注 |
|---|---|---|---|
| gemini-changelog-md | https://aistudio.google.com/docs/changelog.md | 200 ok（89,187 B，text/markdown；输出 `c-gemini-changelog-md.md/.headers`） | 官方 markdown 源，含 2026-12-15「Lyria 4 (`lyria-4`) generally available (GA)」全文（$0.10 per request、48 kHz、SynthID+C2PA 等） |
| gemini-changelog-txt | https://ai.google.dev/gemini-api/docs/changelog.md | 302→ `https://aistudio.google.com/docs/changelog`；**blocked**（37 个非空白字符） | 保留 `c-gemini-changelog-txt.html/.headers`（161,200 B） |

- 派生文本：`barking digest` 只读 `.txt`，故将已存档的 `c-gemini-changelog-md.md` 逐字节复制为 `c-gemini-changelog-md.txt`（89,187 B，内容相同），供索引与摘句引用；不是第二次抓取。`c-gemini-changelog.html` 虽在脚本负载中含更新正文，但 `barking` 文本提取为 37 个非空白字符，按工具结果记 blocked，未手改其文本。

### 第三批 `c-list3.tsv`（开始 2026-12-17 00:33:23，Alizila 原文）

| name | URL | 结果 | 备注 |
|---|---|---|---|
| alizila-happyoyster | https://www.alizila.com/news-roundup-alibaba-unveils-happyoyster-1-5-world-model-and-qwen-audio-3-1-live-voice-model/ | **403 blocked**（HTTP 403 Forbidden；Cloudflare 质询 `cf-mitigated: challenge`，含 `_cf_chl_opt`，5,639 B 响应体） | 保留 `c-alizila-happyoyster.html/.headers`；未绕过质询 |

- WebFetch（只读）同 URL 可读到正文与「Published on Dec. 15, 2026」、署名 Claire Mo / Shao Xiaoyi，与阿里云社区转载的正文一致；WebFetch 未产生本地存档，仅作日期与文字核对。Alizila 原文发布日期（12-15）与阿里云社区转载页日期（12-16）不同，已在 evidence-c.md 记录。

## 2. 摘要与索引

- 初次 `barking fetch … --digest "Lyria;Lyria 4" --digest "monitor;SHUSHCAST;364"`，随后补抓后用 `barking digest docs/2612/1215 c "Lyria;lyria-4;0.10;C2PA;SynthID" "Claude Science;96.4;96.33;January 8" "monitor;SHUSHCAST;1.64;Opus 5" "frontier;8.1;4.9;76%;3.5%" "HappyOyster;Harness;50%;three minutes" "AI-Designs-AI;Automated Feature Selection;80%" "Dubbing;60%;64%;96%;51%" --brief` 刷新。
- 结果：`docs/2612/1215/sources/c-digest.md`（2026-12-17T00:33:58+08:00 前后），8 份文本、7 组关键词、累计命中 280 行、索引 5,884 字节。

## 3. 热度（`barking heat`）

- 首次单主题 `barking heat … --hn "Lyria 4" --reddit "Lyria 4"` 得到 Lyria HN 3 条与 1 个 Reddit 失败；因该命令每次覆写 `c-heat.json`，删除该次自动生成的 `c-heat.json` 后，用一条命令重跑全部主题（删除的仅为本组刚生成的本期热度文件，未动其他组）。
- 正式命令（2026-12-17 00:33:58）：`barking heat docs/2612/1215 c --hn "Lyria 4" --hn "Claude Science" --hn "METR monitorability" --hn "OpenAI enterprise AI" --hn "HappyOyster" --hn "KDDI" --hn "ElevenLabs dubbing" --reddit "Lyria 4" --reddit "Claude Science" --reddit "METR monitorability" --reddit "HappyOyster" --reddit "KDDI" --reddit "ElevenLabs dubbing"`。
- 结果（窗口：HN 搜索自 2026-12-10 00:33:58 北京起）：见 `c-heat.json`。HN 7 组：Lyria 4 命中 3（主帖 50908817，124 分、121 评，12-16 02:36 北京）；Claude Science 命中 3（仅 50909485 相关，2 分、1 评）；METR monitorability 0；OpenAI enterprise AI 1（不相关 Ask HN 50869595，6 分）；HappyOyster 0；KDDI 20（均为模糊匹配的不相关结果，如 Kodiak AI，无 KDDI 相关帖）；ElevenLabs dubbing 0。
- Reddit 6 组全部失败：请求被重定向到 `old.reddit.com/login/?reason=lor2&dest=…`，返回 HTML 而非 JSON（约 33.9 万字节），记入 `c-heat.json` 的 `errors`（6 条）；未改用其他入口绕过登录。未查询 Reddit 的 OpenAI enterprise AI 主题（派工单只要求对有意义的主题）。

## 4. 失败与缺口

| 项目 | 原因 | 处理 / 缺口 |
|---|---|---|
| Gemini API changelog（ai.google.dev / aistudio JS 页，两个变体） | 页面由 JS 渲染，提取仅 37 个非空白字符 → blocked | 已用官方 `changelog.md` 补齐全文；HTML 保留。存档索引中以 `c-gemini-changelog-md.txt` 为准 |
| Alizila 原文 | Cloudflare 403 质询 | 未绕过；以阿里云社区转载本地存档 + WebFetch 核对日期/文字；Alizila 本地存档缺口保留 |
| Reddit 热度 | old.reddit 跳登录页，非 JSON | 记为失败；只有 HN 热度，无 Reddit 热度 |
| HN「KDDI」查询 | Algolia 模糊匹配出 20 条无关帖 | 未据此判热度；记录为无相关帖 |

## 5. 体积与其他

- C 组存档单文本均 <1 MB（最大 `c-lyria4-blog.txt` 25,669 B）；无单文本超 1 MB。HTML 最大 `c-claude-science.html` 521,599 B，`c-openai-enterprise-2027.html` 483,234 B，`c-lyria4-blog.html` 472,240 B，`c-eleven-dubbing-v25.html` 439,116 B；均未超 1 MB。
- 未生成截图或图片；未改正文、handoff、其他组文件；未提交、未推送。
- 去重检索 `daily-scan.md`：7 题均未在近 3 天速览已收中出现。
