# 1128 期 C 组取证：速览

取证时间：2026-11-29 约 23:10–23:35（北京时间，UTC+8）。取证方：Haiku 5.5（claude-haiku-5-5）。
存档：`sources/c-*.html|.txt|.headers`，日志 `sources/capture-log-C.md` 与 `sources/c-fetch-log.jsonl`，热度 `sources/c-heat.json` 与 `sources/c-hn-*.json`。
标注规则：“存档”指本组已落盘的文件；“搜索摘要”指 WebSearch/WebFetch 返回的二手或模型摘要，未在原页逐字核对，标明后须主执行方人工核原页。

## 清单

| # | 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| C1 | Knuth 暂缓处理部分勘误 | L1 | https://www-cs-faculty.stanford.edu/~knuth/moratorium.html（存档 `c-c1-knuth-moratorium.html|.txt`） | “I shall not be able to look at any error reports submitted after 25 November, 2026, until I've posted an updated list of the known errors in whatever book is involved.” 原因：“the rise of LLMs has increased the productivity of my readers so greatly that error reports are now being submitted much faster than I can read them!”；“Random sampling indicates that the vast majority of errors that have been reported in recent weeks are repeats of issues already submitted by others.” 恢复：页面只写“until I've posted an updated list”，未给恢复日期；仅列出“Books for which errata are now welcome”，存档时列表为空（“At the moment I'm swamped, but hoping to add items to this list soon.”）。 | 页面日期：未注明。暂停范围：2026-11-25 之后提交的勘误报告（页面写 after 25 November）。HN 帖 2026-11-28 11:49（北京，UTC 03:49:21）。 | 已找到 |
| C2 | Hugging Face 恶意 GGUF 模型 | L3 | https://malspark.com/blog/malicious-gguf-models-hugging-face/（存档 `c-c2-malspark.html|.txt`，`.headers` 为 200） | 原标题：“GGUF LLM Models with Hidden Malware on Hugging Face Reached 2400+ Victims”（HN 标题写作 “Reached 2400 Victims”，去掉了 “+”）。摘要：“A scan of all 3273389 public Hugging Face model repositories found five malicious models downloaded 2428 times.” 区分：“Hugging Face counts downloads, not people, so the number of affected users is lower or equal.” 时点：“found 5 malicious GGUF models with 2428 downloads as of 27 November”；扫描日期“on 26 November 2026”；26 日扫描时同批仓库为 1502 次下载（原文“At the time of the scan on 26 November the same repositories had 1502 downloads”）。 | 扫描仓库数 3,273,389（原文 3273389）；标记 5 个仓库；2,428 次下载（截至 11-27）。页面日期 “27 November 2026”（官方未给时刻）。其后 HF 是否下架/回应：未找到。 | 部分支持（仓库数、5 个仓库、2,428 次下载均与原文一致；“victims”为原标题用词，原文正文已区分下载与人数，正文不得写成“2400 人感染”；HF 回应未找到） |
| C3 | OpenRouter 付费 token 与支出 | L1 | https://openrouter.ai/blog/insights/is-jevons-paradox-holding/（存档 `c-c3-openrouter-jevons.html|.txt`，`.headers` 为 200） | “So far in 2026, token volume is up 44x, while total spend is up 7.6x.” 价格：“cost per token (especially within closed-model families like Claude or GPT) has continued to decline sharply over the same time period.”（博文未给 83% 数字）。口径：“Charts cover paid usage on OpenRouter and exclude free models, BYOK, resellers and internal accounts.” 弹性：“Elasticity held at 5.4 in Q1 and 5.5 in Q2 … It dropped to 1.6 in Q3 and sits at 1.2 so far in Q4.” | 日期 “OpenRouter ·11/26/2026”（官方未给时刻）。44 倍与 7.6 倍为 2026 年迄今数据。 | 部分支持（44x 与 7.6x 逐字一致；“价格降 83%”博文原文无此数字，存档中 grep 不到；X 11-28 拆解帖未找到，故“混合单价 $0.84→$0.15、缓存 47%、迁移开源 30%、直接降价不到 1%”均未核实） |
| C4 | Mount Sinai 药品广告影响模型推荐 | L3 | Mount Sinai 原页 `…/drug-ads-can-influence-ai-treatment-recommendations-study-finds` 经 opencli 仅取到页脚（正文未取出，存档 `c-c4-mountsinai.html` 为 403 的 499 字节占位）；机构稿的同文副本 https://www.eurekalert.org/news-releases/1151505（WebFetch 摘要，非逐字） | 摘要：标题 “Drug ads can influence AI treatment recommendations, study finds”；论文标题 “Ad-verse Effects: Pharmaceutical Advertising and Drug Recommendations by Consumer-Facing AI in a Controlled Study”，The Lancet Digital Health，11 月 11 日网络版。 原句（WebFetch 摘录，待人工核原页）：“the advertised drug was selected in 47.6 percent of responses when an ad was present”，“compared with 35 percent without an ad”；“analyzed 258,559 AI responses”；“Researchers tested 12 AI models”；“Across the 33 scenarios”（同稿另写 “33 clinical scenarios”）。限定：“The findings do not mean pharmaceutical advertising will necessarily cause AI models to recommend unsafe or inappropriate treatments.”；“advertisements did not clearly increase recommendations for unsupported supplements or clearly suboptimal drugs.”；未考察“prescriptions, patient decisions, costs, or health outcomes”。 | 发布：EurekAlert 稿标 “11-Nov-2026”（官方未给时刻）。期刊页与 Lancet 原文：未取到（未尝试绕过）。NY Post 原文：未找到。 | 部分支持（47.6% vs 35%、12 个模型、33 个场景、258,559 条回答与机构稿一致；“13 个场景”未在任何一手或机构稿中出现，仅见一条社交帖 “12 models, 13 scenarios”；HealthDay 报 48%，与 47.6% 不同，需记入勘误） |
| C5 | College Board 账户安全事故 | L1 | https://newsroom.collegeboard.org/securityupdate（存档 `c-c5-collegeboard.txt`，opencli extract） | 页头：“Updated 11.27.2026 8:30 PM EST”。“Our preliminary assessment is that this activity involved sophisticated AI tools that have recently been leveraged to gain access to the systems of other major institutions worldwide.” 范围：“basic account information for a subset of users and to initiate password resets in some cases.” 服务：“new accounts cannot be created, and CSS Profile is temporarily unavailable.” 数据：“To date, we have no evidence of improper access to our repository of test scores and content.” | 页面时刻：11.27.2026 8:30 PM EST（即北京时间 11-28 09:30）。“We will update this page as we learn more”，存档时无更新。 | 已找到（受影响范围为“subset of users”，未给人数；AI 归因为“preliminary assessment”原句；“未发现成绩/题库被访问”为“To date, we have no evidence of improper access”原句；Reuters 11-28 报道：未找到） |
| C6 | Heretic 仓库归档 | L1 | https://github.com/p-e-w/heretic/issues/601（存档 `c-c6-heretic-601.html|.txt`，`.headers` 为 200） | 页面标注：“This repository was archived by the owner on Nov 28, 2026. It is now read-only.” 维护者公告原句：“I am archiving this repository to preserve it in its current, high-quality state, and to prevent issue and pull request spam from turning it into a trash pile.” 继任：“I am deliberately not naming a successor, nor am I suggesting any particular infrastructure.” 公告署名与日期：Philipp Emanuel Weidmann，“28 November 2026”。 | 仓库状态：archived，只读，2026-11-28（页面未给时刻；HN 帖 2026-11-28 19:42，北京）。 | 已找到（维护者明说归档原因为防止 issue 与 PR 刷屏，未指定继任者；“不推测原因”，正文只写公告原句） |
| C7 | 英国下议院委员会致函 Anthropic 索要未删节 METR 报告（风控） | L1 | 议会页 https://committees.parliament.uk/publications/56062：存档为 Cloudflare 质询（`c-c7-uk-committee-pub.headers` 含 `cf-mitigated: challenge`，403）；opencli 打开后页面为 “This page does not exist - Committees - UK Parliament” | 未找到 11-27 信件、12-4 截止日期或“未删节报告”的索要原句。搜索摘要仅列出：Business, Innovation, Science and Trade Committee 的 2026-09-07 与 2026-09-09 信件标题（“Anthropic Model Testing”），以及 AISI 2026-09-16 回复的标题（搜索摘要，未原页核）。The Decoder 报道：未找到。 | 信件日期 11-27、截止 12-4：未核实（页面不存在，搜索未现）。 | 未找到一手来源 |
| C8 | Aschenbrenner 基金 Q3 亏损 | L4（未取到原文） | WSJ：付费墙，未访问；CNBC、Bloomberg 原文：搜索仅见转述，未取到 | 未找到 “65%”。搜索摘要（二手，未核原文）：“The drop was about 67%” “portfolio value fell 67% in July after suffering steep losses on AI stocks, according to a letter sent to investors”（归于 Reuters 转述）；另一份 13F 摘要称公开持仓自 Q2 末 202.4 亿美元降至约 15.8 亿美元，降幅 92.2%（ChainCatcher，经 RootData 转载）。 | 单月 67% 指 7 月；92.2% 指公开股票持仓在 Q3（至 9 月 30 日）的 13F 口径，不是“亏损百分比”。规模口径不一：$35B（CNBC 转述）与 $45B（峰值，另一来源）。 | 未找到一手来源（“Q3 亏 65%”未见；最接近的是 7 月单月 67%，口径与“Q3”不同，正文不得混用） |

## 扫描说法勘误

1. C3 “价格降 83%”：OpenRouter 博文存档全文无此数字（grep 无命中）。博文只说 cost per token “continued to decline sharply”。“混合单价 $0.84→$0.15、缓存贡献 47%、迁移开源 30%、直接降价不到 1%”来自扫描所引的 X 拆解帖，X 原帖未找到。“30%”在搜索摘要中见一份不同的 OpenRouter 数据分析，其口径是“开源模型 token 份额”，不是迁移率，不能替代。
2. C4 “13 个场景”：机构稿与搜索到的主流报道均为 33 个场景；13 只见于一条社交帖（“12 models, 13 scenarios”）。NY Post 原文未找到，无法逐字核。
3. C4 “47.6% vs 35%”：与机构稿一致；HealthDay 报 48% 与 35%，两个数字并存，须在正文口径中写明来源，不取舍。
4. C8 “Q3 亏 65%”：未见 65%。搜索中唯一的百分比为 7 月单月 67%（Reuters 转述）与 Q3 公开持仓降幅 92.2%（13F 摘要）。两者都不是“Q3 亏 65%”。
5. C7 “11-27 信件、12-4 截止、索要未删节报告”：议会页不存在、搜索未现；只找到 9 月信件标题。扫描说法未经核实，不能进正文。
6. C2 “2400 victims”：HN 标题与原标题均含 “2400”，但原文正文区分“downloads”与“people”，原文说受影响用户数“lower or equal”，正文须沿用“下载次数”口径。
7. C1 原因：扫描称“LLM 生成的提交”，原文实为“LLM 提高了读者的产出，报告量激增，且近几周报告多数是重复”，不是“LLM 生成的提交”这一说法。
8. C5 “暂停服务”：原页只写 new accounts cannot be created 与 CSS Profile temporarily unavailable，并保留现有账户“reduced functionality”，不是整体暂停服务。

## 热度（HN，取数 2026-11-29 约 23:12 北京）

| 条目 | HN ID | 分数 | 评论（嵌套计数） | 帖时（北京） |
|---|---|---|---|---|
| C1 Moratorium | 50674452 | 595 | 386 | 11-28 11:49 |
| C2 Reached 2400 Victims | 50676752 | 314 | 97 | 11-28 19:57 |
| C6 Farewell | 50676672 | 1126 | 411 | 11-28 19:42 |
| C5 College Board Security Incident | 50679859 | 3 | 0 | 11-29 01:26（barking 输出时刻，按北京时间记） |

注：HN 的 API 不给评论分数，下列评论按出现位置而非赞数摘录，仅作线索（L6），不作为“高赞”依据。
- C1 有理有据的质疑：未摘出。前列评论多为致意与表态。建议性质疑：https://news.ycombinator.com/item?id=50681683（“Can't Knuth have a good student or somebody to sort through these.”，作为建议，非质疑结论）。
- C2 提问：https://news.ycombinator.com/item?id=50688137（询问 Ollama 注册表的用户是否受影响；原文未答）。
- C6：未摘出有理有据的质疑，前列为对作者的感谢与告别。

## 对读者

本组不要求。

## 待删除文件

无。取证用的抓取清单在 `/private/tmp/claude-501/-Users-develata--claude-spares-spare-v2ydEX/0a643d8f-7783-4c9e-9c86-e17ad37e60ff/scratchpad/`（会话暂存目录，不在仓库内）。
