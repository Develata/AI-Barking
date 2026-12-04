# 1203 期 C 组抓取日志（速览）

所有时刻均为北京时间（UTC+8）。C 组不截图。模型：claude-haiku-5-5。

## 1. 网页批量存档（`barking fetch docs/2612/1203 c <清单>`）

清单放在 scratchpad（不入仓库）。三批：00:48:23–00:48:26（第一批，8 个 URL 共 10 条）、00:50:02（第二批，2 条）、00:55:07–00:55:09（第三批，7 条，补查定义页、官方索引与 GitHub API）。详见 `c-fetch-log.jsonl`。

| 条目 | URL | 结果 | 输出文件 | 备注 |
|---|---|---|---|---|
| c1-axel | `https://axel-labs.com/research/deepseek-v4-1-flash-on-one-rtx-4090` | 200 ok（51,572 B / 124 行 txt） | `c-c1-axel.html/.txt/.headers` | 正文完整 |
| c2-tailscale | `https://tailscale.com/blog/pqc-key-exchange` | 200 ok（116,946 B / 378 行） | `c-c2-tailscale.*` | 正文完整 |
| c2-tailscale-changelog | `https://tailscale.com/changelog` | 200 ok（1,838,515 B html / 379,822 B txt / 8,539 行） | `c-c2-tailscale-changelog.*` | 版本与日期核对用；txt 未超过 1 MB；html 仅本地 |
| c3-openeurollm | `https://openeurollm.eu/blog/prelude-announcement` | 200 ok（50,605 B / 76 行） | `c-c3-openeurollm.*` | 正文完整；模型卡未存 |
| c3-openeurollm-blog | `https://openeurollm.eu/blog` | 200 ok（33,680 B / 122 行） | `c-c3-openeurollm-blog.*` | 索引标 "Dec. 2, 2026" |
| c4-raschka | `https://sebastianraschka.com/blog/2026/how-far-behind-are-open-weight-models.html` | 200 ok（30,524 B / 97 行） | `c-c4-raschka.*` | 正文完整 |
| c4-raschka-about | `https://sebastianraschka.com/about/` | 200 ok（29,547 B / 89 行） | `c-c4-raschka-about.*` | 作者身份（LLM Research Engineer） |
| c4-aa-progress-index | `https://artificialanalysis.ai/evaluations/artificial-analysis-progress-index` | 200 ok（651,066 B / 155 行） | `c-c4-aa-progress-index.*` | AA 指标定义页（L3） |
| c5-cnbc | `https://www.cnbc.com/2026/12/04/openai-revenue-target-wsj.html` | 200 ok（800,059 B / 370 行） | `c-c5-cnbc.*` | 转述 WSJ |
| c5-guardian | `https://www.theguardian.com/technology/2026/dec/04/openai-missing-revenue-targets-tech-sell-off` | 200 ok（381,590 B / 462 行） | `c-c5-guardian.*` | 转述，含 OpenAI 发言人原话 |
| c5-wsj-openai | `https://www.wsj.com/tech/ai/anthropic-ipo-openai-funding-a98add56` | 401 blocked | `c-c5-wsj-openai.headers`、`c-c5-wsj-openai.html` | 人机验证页（captcha），未绕过，无 .txt |
| c5-wsj（误抓） | `https://www.wsj.com/tech/ai/mistral-targets-automotive-sector-with-new-ai-crash-prediction-model-aebf3d84` | 401 blocked | `c-c5-wsj.headers`、`c-c5-wsj.html` | **误抓**：这是 B 组（Mistral Crashtral）的 WSJ 链接，不属于 C 组，却用了 c5 前缀。同样是人机验证页，未绕过，无 .txt。待删除（见第 4 节） |
| c6-meta-aegis | `https://engineering.fb.com/2026/12/02/security/using-ai-to-expand-the-cryptanalytic-frontiers-of-aegis-128l/` | 200 ok（112,149 B / 428 行） | `c-c6-meta-aegis.*` | 正文完整 |
| c7-anthropic-priorities | `https://transformer-circuits.pub/2026/priorities-update/index.html` | 200 ok（28,400 B / 44 行） | `c-c7-anthropic-priorities.*` | 正文完整 |
| c8-minimax-blog | `https://www.minimax.io/blog/m4` | 200 ok（157,329 B / 274 行） | `c-c8-minimax-blog.*` | 正文完整；结构化数据见 evidence-c.md |
| c8-minimax-github | `https://github.com/MiniMax-AI/MiniMax-M4` | 200 ok（205,304 B / 367 行） | `c-c8-minimax-github.*` | README 的 Release Status 段（抓取时版本） |
| c8-minimax-pricing | `https://platform.minimax.io/docs/pricing/overview` | 200 ok（312,062 B / 647 行） | `c-c8-minimax-pricing.*` | 官方价格页，M4 行 |
| c8-github-api-repo | `https://api.github.com/repos/MiniMax-AI/MiniMax-M4` | 200 ok（6,765 B） | `c-c8-github-api-repo.json` | 仓库 created_at，用于发布时刻下界 |
| c8-github-api-commits | `https://api.github.com/repos/MiniMax-AI/MiniMax-M4/commits?per_page=3` | 200 ok（11,944 B） | `c-c8-github-api-commits.json` | 最近三次提交时刻 |

WSJ 原文（OpenAI 营收）未取得：两次尝试（误抓的 B 组 URL 与 C5 的 WSJ 链接）都返回 401 人机验证页。未尝试其他渠道，不绕过付费墙或验证。

## 2. 热度采样

### 2.1 `barking heat docs/2612/1203 c --hn … --reddit …`（00:48:27）

输出 `c-heat.json`。HN 8 组关键词，Reddit 2 组。

| 关键词 | 结果 |
|---|---|
| Axel Labs DeepSeek V4.1 Flash RTX 4090 | 命中 50751970，379 分 / 95 评，12-04 04:30 |
| Tailscale post-quantum key exchange | 命中 50750276，486 分 / 94 评，12-04 02:29 |
| OpenEuroLLM Prelude | 命中 50749376，945 分 / 259 评，12-04 01:32；模型卡 50758965，1 分 |
| how far behind are open-weight models | 命中 50748168，764 分 / 597 评，12-04 00:22 |
| OpenAI revenue target WSJ | 命中 WSJ 链接帖 50755479（3 分，10:15）、50759372（2 分，19:26）；Guardian 页未命中 |
| Meta AEGIS-128L AI cryptanalysis | 无命中 |
| Anthropic interpretability priorities | 无命中 |
| MiniMax M4 | 命中 6 条，主帖 50747624（549 分 / 189 评，12-03 23:52，指向 GitHub 页） |
| Reddit：DeepSeek V4.1 Flash RTX 4090 | 失败：`old.reddit.com/search.json` 跳转到登录页（`reason=lor2`），返回 HTML，非 JSON |
| Reddit：OpenEuroLLM Prelude | 失败：同上 |

### 2.2 `barking heat` 第二次运行

命令为 `--item 50760716 --item 50748918`，被拒绝："`docs/2612/1203/sources/ 下已有 c-heat.json，拒绝覆盖`"。未写入。改用下面的 HN Algolia 一次性查询。

### 2.3 HN Algolia 一次性查询（curl，结果存为 `c-hn-items.json`）

| 时刻（北京） | 查询 | 结果 |
|---|---|---|
| 00:55:12 | `https://hn.algolia.com/api/v1/items/50760716` | Guardian 页，117 分 / 15 评，12-04 21:52（较 00:48 的 113 分增长） |
| 00:55:12 | `https://hn.algolia.com/api/v1/items/50756467` | 命中 "Interpretability Team Priorities Update"，1 分 / 0 评，12-04 12:31 |
| 00:5x | search `AEGIS-128L`（tags=story） | 仅一条 2018 年论文，无本帖命中 |
| 00:5x | search `Prelude 9B` | 与 heat 结果一致（945 分 / 259 评；模型卡 1 分） |
| 00:5x | search `MiniMax M4` | 与 heat 结果一致；另有 50752142 价格页帖 1 分（12-04 04:42） |

“00:5x”为未逐条记录时刻的补查（全部在 00:48–00:56 之间），以 `c-hn-items.json` 的 `_query_bj` 为准。

## 3. 失败与偏差

- WSJ（C5 原文）：401 人机验证，未绕过。
- Reddit：两次关键词检索都跳转登录页（与 1202 期 C 组同一现象）。C 组没有依赖 Reddit 的结论。
- 误抓 B 组 URL（`c-c5-wsj.*`）：是我的操作错误，已在本节记录。
- heat 不能覆盖已有 `c-heat.json`：第二次运行被拒绝，改用上面的一次性查询。

## 4. 待删除文件（主执行方收尾时一次删除）

- `docs/2612/1203/sources/c-c5-wsj.headers`（B 组 URL 的误抓结果，人机验证页头）
- `docs/2612/1203/sources/c-c5-wsj.html`（同上，人机验证页）
- `docs/2612/1203/sources/c-c5-wsj-openai.html`（C5 WSJ 的人机验证页，无正文；保留 `.headers` 作为失败记录）

`c-fetch-log.jsonl` 中 `c5-wsj` 一行是误抓的记录，未删（日志只追加，且它真实记录了那次请求）。合并时可由主执行方决定是否保留。

## 5. 扫描说法勘误

每条对照 `.handoff/2026-12-03-1203-evidence.md` 中 C 组的“已知线索”，以原文为准。

1. **C1，“单张 RTX 4090 跑 748B”**：原文是 "a single active 24 GB RTX 4090"，并注明同机另有三张已安装的 GPU 显示 1 MiB、利用率为零。“单张”要带“活跃”限定。
2. **C1，74.91 tok/s**：这是一次 6,862 token 的 SVG 生成的端到端数字（解码 78.76 tok/s）。原文另有同机短提示基准 42.81 tok/s（解码，聚合）。22.7 GiB、468.1 GiB、EPYC 9534、196.9 秒首 token 与原文一致；128K 测试开启了思考模式（"With thinking enabled"）。
3. **C2，“覆盖身份认证”**：原文没有提到身份认证。原文的目标是保护已录制流量不被未来攻击（"The goal is to protect past traffic from future attacks against WireGuard’s cryptography."）。
4. **C2，版本与日期**：changelog 中这一功能首次出现在 "Dec 2, 2026" 条目，标注为 v1.106.3；1.106.0–1.106.2 为候选版，"intended for testing only"；12-03 条目为 v1.106.4。博客中的 "v1.106" 指的是这一系列。
5. **C4，“64/93/177 天”**：三个数字的时点不同。64（Kimi K3.1 Pro，发布时）与 93（Kimi，截至 12-03）是 Kimi 的数；177 是 Ergo 的分数截至 12-03 的落后；Ergo 发布时是 175 天（"The gap was 175 days when Ergo’s weights came out on December 1."）。指标是 AA Progress Index v1，不是 Intelligence Index。热度线索“761”现查为 764。
6. **C4，级别**：作者是个人站作者（LLM Research Engineer），本帖为其自算分析。不属于 L1–L3，本表按 L4 处理，最终级别交主执行方定。
7. **C5，“年化约 500 亿美元”**：CNBC 转述 WSJ 写 "$50 billion in its measure of annualized revenue"，并给出口径（订阅收入加上按近期使用速率推算的一年支出）。Guardian 同样写 "annualised revenue of $50bn"。
8. **C5，“与 9 月底持平”与背景数字**：11 月底 500 亿与 9 月底 500 亿（公司对投资人的说法）大致持平。CNBC 同时写到 "lower than the $68 billion previously widely reported"，指的是此前广泛报道的 680 亿与公司自述的 9 月底 500 亿之间的口径差。这是背景数字，不是 11 月底的冲突，两个数字都照原文列出。
9. **C5，“低于内部目标近 20%”**：原文为 "nearly 20% below its internal fourth-quarter target"（WSJ 经 CNBC）与 "almost 20% lower than OpenAI's internal target"（CNBC 正文）。OpenAI 回应：CNBC 更新时未回应（"did not immediately respond"）；Guardian 引述发言人的一般性表态，未直接回应营收数字。
10. **C6，“AI 反向审查发现错误主张”**：原文写第三组对抗式模型 "found four genuine defects"；第四组的第一轮独立复核把一条真实定理错误地判为被驳回，后两轮纠正（"That overarching conclusion was wrong."）。4 轮结果是测量，证明待发表（"a separate proof by Shay Gueron is forthcoming"）。
11. **C7，“6–18 个月”**：原文是对“中期”的定义（"in the medium term (6 to 18 months)"），不是计划完成时限。
12. **C8，“权重‘数周内’公开”**：原文是 "We hope to complete this within the next few weeks."（博客，且以内外部安全评估完成为前提），GitHub README 为 "We will release the weights soon."。是“希望”，不是承诺。HN 上 50747624 的标题写 "an open-weight ... model"，而原页写明权重尚未发布。
13. **C8，发布时刻**：博客正文无可见日期，结构化数据 datePublished 为 2026-12-04T12:00:00Z（北京 20:00），与 HN 上 12-04 00:08 的博客帖不符，不能作为发布时刻。仓库 API 显示 12-03 15:05 北京创建，可作下界；README 最近一次提交 12-04 15:22。
14. **C3，热度线索“944 分”**：现查为 945 分 / 259 评。发布时间：博客索引标 "Dec. 2, 2026"，早于 HN 首帖。数据段限定：开放训练数据只到预退火阶段，退火阶段数据 "coming soon"；指令版未发布（"prelude-instruct (WIP, coming soon)"）。

## 6. 核对（本组）

- 用脚本对照存档文本核对 evidence-c.md 中引号内的英文原句（统一撇号与引号、去掉存档里的链接标记）。不能直接对上的，已在 evidence-c.md 中改为非引号叙述、或注明来源为 HN 记录、或注明已去除链接标记（见该文件）。
- 本组只新增 `docs/2612/1203/sources/` 下的 `c-*` 存档、`c-hn-items.json`、`evidence-c.md` 与 `capture-log-c.md`；未改动其他文件。
