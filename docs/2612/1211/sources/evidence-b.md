# B 组取证：论文图表数据疑似由随机数生成器产生（1211 期）

> 执行：2026-12-11 23:46–12-12 01:20 北京时间（UTC+8，本机时区）。来源原件在 `docs/2612/1211/sources/`，抓取与截图过程见 `capture-log-b.md`。
> 状态说明：已找到＝一手来源逐字对上；部分支持＝一手只支持一部分或需附条件；与说法不符＝与原文冲突；未找到一手来源。

## 一、逐条事实清单

| # | 文中事实 | 级 | 一手来源 | 原语言逐字摘句 | 截图 | 分母 / 单位 / 条件 / 时区 | 状态 |
|---|---|---|---|---|---|---|---|
| B1.1 | Blacklight 是研究诚信公司，创始人为 Derik Kauffman；本轮发布形态是官网博文＋可下载 CSV 清单＋官方账号帖，未见预印本 | L1 | `b-blacklight-report.html`（https://blacklight.science/posts/papers-report-rng-data）；`b-elton-blog.html`（https://moreisdifferent.blog/p/detecting-random-number-generator） | Blacklight 页脚："© 2026 Blacklight"；Elton："Derik Kauffman, the founder of Blacklight, first tipped me off to this method about 6–7 weeks ago"；"Today Blacklight, a new research integrity company, has announced an initial tranche of 500 papers" | 13 | 公司自称"research integrity company"（Elton 转述）；官网未单列 about 页（`/about` 404） | 已找到 |
| B1.2 | Blacklight 博文自标日期 Dec 10, 2026；按北京时间为 12 月 11 日早间 | L1 | `b-blacklight-report.html` | `<p class="dateline"><time datetime="2026-12-10">Dec 10, 2026</time></p>` | 13 | 页面只有日期无时刻；另有中文公众号文章称"今天早上 7 点多（北京时间）"（L5，仅作线索，未能核实该号身份） | 已找到（时刻未公开） |
| B1.3 | Metascience Observatory 的 Dan Elton 同日在 Substack 发布 419 篇结果并开源代码 | L1（作者原文） | `b-elton-blog.html`；`b-rngdetect-repo.html`（https://github.com/The-Metascience-Observatory/metascience-observatory-rng-detector） | 页面元数据：`"datePublished":"2026-12-10T23:58:25+00:00"`；正文："Now I am following by releasing about 400 papers with my own observations of unreported RNG usage, and open sourcing my detection code" | 17、22 | 2026-12-10 23:58:25 UTC ＝ 北京 2026-12-11 07:58；代码仓库 Apache-2.0 | 已找到 |
| B2.1 | Blacklight 公布 500 篇，扫描"超过一百万篇"的源数据 | L1 | `b-blacklight-report.html`；`b-blacklight-csv.csv` | "In 500 published scientific papers, numbers presented as measured data match the outputs of random number generators. We scanned the source data of over a million papers for sequences that common generators produce from common seeds." | 13 | 分子 500＝CSV 行数 500（实测）；分母"over a million"，未给精确数；命中定义＝图表/表格中作为数据呈现的数值与常见生成器＋常见种子的输出逐位一致，且论文与补充材料均未声明为模拟 | 已找到（分母只给下限） |
| B2.2 | 500 篇的期刊构成：Nature Communications 168、PLOS One 47、Nature 20 等；"124 other journals"实为 171 篇 | L1 | `b-blacklight-csv.csv`（逐行统计）；`b-blacklight-report.html` 图表 | 页面图："Nature Communications 168 / PLOS One 47 / Nature 20 … 124 other journals 171"；CSV 字段 `journal,year,title,citation_count,paper_link,source_data_link,summary` | 13 | 168+47+20+19+14+12+10+10+9+7+7+6+171＝500（自算，闭合）；年份 2014–2026，其中 2026 年 220 篇、2025 年 140 篇；被引最高 322 次，≥100 次 21 篇 | 已找到（图注"124 other journals"与右侧数字 171 不一致，按 171 计） |
| B2.3 | Elton 的 419 篇由数据表 77＋补充材料 237＋PDF 矢量图 105 构成 | L1 | `b-elton-blog.html` | "I ended up with 419 papers with 'top-level' findings (77 from data tables, 237 from supplementary files, and 105 from PDF vector graphics)." | 17 | 77+237+105＝419（自算，闭合） | 已找到 |
| B2.4 | 419 的分母与命中率：扫 7,965,839 篇，约 0.0052% | L1 | `b-mso-findings.html`（https://metascienceobservatory.org/scaling-forensic-metascience/findings）；`b-elton-blog.html` | 项目卡："Papers screened 7,965,839"；正文："That corresponds to a 'hit rate' of about 5 findings per 100,000 papers (0.0052%)." | 16、17 | 419 ÷ 7,965,839 ＝ 0.005260%（自算，与"约 5 / 10 万"一致）；语料＝Europe PMC 开放获取，表格＋矢量图＋可取得的补充文件；单机 RTX 5090 跑 8–9 天 | 已找到 |
| B2.5 | "900 篇"是 500 与约 400 相加，两家各扫各的，不能合并 | — | 反证：`b-elton-blog.html`、`b-blacklight-report.html` | Elton："The overlap between our findings is not that high"；Venn：MSO 273 / 重叠 150 / Blacklight 350 | 19 | 按 Venn，并集＝500＋423−150＝773 篇（自算）；两家语料不同（Elton 7,965,839 篇 Europe PMC；Blacklight"over a million"，且"Derik also did some more from Nature that are not in Europe PMC"） | 与"900 篇"说法不符（相加无来源） |
| B3.1 | Nature Communications 命中率：Blacklight 0.45%、Elton 0.073% | L3（单一转述） | `b-elton-blog.html` | "Derik told me his hit rate for Nature Communications papers in the Europe PMC corpus is 0.45%. That is much higher my hit rate for Nature Communications, which was 0.073%." | 18 | 0.45% 只见于 Elton 转述 Derik 的口头数字，Blacklight 博文与 CSV 均未发布该比率，无分子/分母；0.073% 见 Elton 自述 | 部分支持（0.073% 已找到；0.45% 未找到一手发布） |
| B3.2 | "差 6 倍"是否同语料同口径 | — | 反算：`b-blacklight-csv.csv`＋Europe PMC 检索（`b-epmc-nc-count.json`）＋Elton 帖中图（经二手转录，见下） | Elton 帖所附期刊归一化图文字（微博/微信转录）："Nature Communications 65/89,376"；Europe PMC API：`JOURNAL:"Nature Communications" AND PUB_YEAR:[2000 TO 2026]` 命中 94,041 篇 | — | 65/89,376＝0.0727%（与 0.073% 吻合）；Blacklight 清单中 NC 为 168 篇，168/89,376＝0.188%，168/94,041＝0.179%，均不到 0.45% 的一半。0.45/0.073＝6.16（算术成立） | 与"同语料差 6 倍"不符：两个百分数分母不同（0.45% 的分母未公开，反算约 3.7 万篇），不能当同口径对比；差异作者自己归因于扫描深度 |
| B3.3 | 两家扫的是同一批论文？作者原句 | L1 | `b-elton-blog.html` | "Recall how I said we were both scanning the same papers and supplementary files from Europe PMC. That is largely true, but Derik also did some more from Nature that are not in Europe PMC from what I understand."；"Derik hasn't scanned as many papers as I have so far (his article references 'over one million'), but he's scanning them much deeper — testing for many more seeds, more types of generators, and likely more ways the random numbers might be used." | 18 | "largely true"而非完全相同；深度不同 | 已找到 |
| B3.4 | "重叠度并不高"的作者原句与量化 | L1 | `b-elton-blog.html` | "The overlap between our findings is not that high:"（其后为 Venn 图：273 / 150 / 350） | 19 | 重叠 150：占 Blacklight 500 的 30%，占 MSO 423（273+150）的 35%；注意 273+150＝423≠419，差 4 篇，作者未解释 | 已找到 |
| B4.1 | 419 篇里人工只复核 34 例，33 例成立，其余由模型判定 | L1 | `b-elton-blog.html` 脚注 3 | "So far I have reviewed 34 of these cases myself. In 33/34 of these cases (97%) Sonnet has been correct that there was an issue, although the importance of the findings varies enormously from case to case." | 20 | 34 例为作者自选复核，非随机抽样（原文只说"So far I have reviewed"）；33/34＝97% | 已找到 |
| B4.2 | "top-level"的定义＝AI 判定未披露且无合理解释 | L1 | `b-elton-blog.html` 脚注 3 | "Here 'top-level' findings are findings where an AI agent (Sonnet 5.5) has determined that the random number generator usage was undisclosed and doesn't have an innocent explanation, like adding jitter to a violin plot, or a dummy dataset that was accidentally included alongside the paper's actual data." | 20 | 判定主体是模型，不是人 | 已找到 |
| B4.3 | 模型版本为 Sonnet 5.5，项目页注明"通常"用它 | L1 | `b-mso-rng-project.html`（https://metascienceobservatory.org/scaling-forensic-metascience/findings/projects/europepmc-rng） | "Papers in this project are listed after an AI model (usually Claude Sonnet 5.5) read the paper and found no statement that the matching values were generated." | 21 | "usually"＝并非全部；该项目页当前列 405 篇（与 419 并存，口径待作者说明） | 已找到 |
| B4.4 | 人工复核覆盖率 | L1 | `b-mso-findings.html` 流程图 | 图中标注："Not yet reviewed by a human 377"；另有 "Disclosed use 330"、"Plot jitter 338"、"Chance fit 22" | 16 | 377 为未经人工复核的条数（页面口径，未说明分母） | 已找到 |
| B5.1 | Blacklight 明确说合法使用已被剔除（模拟、抖动、插补） | L1 | `b-blacklight-report.html` | "Most matches were legitimate: simulations described in the paper, jitter added by plotting software, imputation in proteomics. After setting those aside, we found thousands of examples of randomly generated numbers presented as real data." | 14 | 剔除后仍称"thousands"；剩余 500 篇为公布子集 | 已找到 |
| B5.2 | Blacklight 不对动机下结论 | L1 | `b-blacklight-report.html` | "We don't know how these numbers came to be in each paper, and we make no claims about intent. Some may be placeholders that were never replaced, or simulations whose description was left out. But when a paper's analysis was performed on data that was never measured, its conclusions need re-examination." | 15 | — | 已找到 |
| B5.3 | 检测方明说"命中≠造假"，判断交给人 | L1 | `b-rngdetect-repo.html` README | "A hit shows where the values came from. It does not show intent: simulated data is often disclosed, and a plot's jitter is usually seeded. Whether a paper presents generated values as measured ones is for a person to judge." | 22 | 代码覆盖 18 种生成器、1,105 个种子；MATLAB/Stata/SPSS 导出未随仓库发布，缺导出则跳过 | 已找到 |
| B5.4 | 作者对个案的保留：不能据此认定论文为假 | L1 | `b-elton-blog.html`（案例 3，Nature Communications 2022 胶囊论文） | "I want to emphasize that we should not treat this paper as fake based on this! It's possible the authors will present the true underlying data or clarify what has happened."；"It's quite possible the data in the paper's figures is real, but the supplementary file instead gives data from a random number generator 'simulation' meant to recreate the data in the images." | — | 该案补充文件与图不完全重合 | 已找到 |
| B6.1 | 起点是 PubPeer 匿名评论，指 Nature Biomedical Engineering 论文图 5 的点可由 NumPy seed 42 复现 | L1（原帖） | `b-pubpeer-thread`（opencli 阅读 https://pubpeer.com/publications/EFB5C468100FD85BE8CC935CC960F7）；评论 #1 元数据 `"createdAt":"2026-10-02"` | 评论 #1："The published legend states 'Dots: individual participant' and n = 216. As shown in Fig. A, direct extraction of the vector objects from the published PDF gives 400 filled dots for each model in each metric."；"compared these values, in their original PDF drawing order and without sorting, with a fixed NumPy pseudorandom sequence generated after a single call to `np.random.seed(42)`." | 23 | 发帖人显示名"Karanasa maureri"，角色 Peer，头像类型 anonymous；页面显示"14 Comments"，"Comments by 3 anonymous commenters"；相对时间"2 months ago"，精确发布时间 2026-10-02（页面 JSON，未带时区） | 已找到（日期为 10 月 2 日，非月底；具体时刻页面未给） |
| B6.2 | 复现精度：6400 个点，最大偏差 0.001468 个百分点，最低相关系数 0.999999996 | L1 | 同上评论 #1 | "Across all 6,400 filled points, the maximum absolute discrepancy is 0.001468 percentage points, the median absolute discrepancy is 0.000090 percentage points, and the lowest group-wise Pearson correlation across the 16 model/metric groups is 0.999999996."；"This comparison concerns the horizontal performance coordinate, not vertical jitter used to reduce overplotting." | 24 | 8 模型×2 指标×400 点＝6,400；只涉横坐标；复现代码与比对表公开在 github.com/GENG-2027/Pubpeer | 已找到 |
| B6.3 | 涉事论文已有编辑声明 | L1 | `b-nature-bme.html`（https://www.nature.com/articles/s41551-026-01666-y） | "20 November 2026 Editor's Note: Readers are alerted that the reliability of data presented in this manuscript is currently in question. Further editorial action will be taken, if appropriate, once the investigation into the concerns is complete." | — | 北京 2026-11-20 当日（原文只给日期） | 已找到 |
| B6.4 | Matteo Lisi 的角色 | L1（Elton 文） | `b-elton-blog.html` | "On October 23, Matteo Lisi posted on Bluesky about how he determined the parameters used to generate data in a scatterplot. … Matteo dutifully posted his finding on PubPeer" | — | 指向另一条 PubPeer 帖（`3698F41F3E971C4BE9DD228D161E63#2`，该帖 #1 时间为 2026-10-14），与本条 B6.1 的 10-02 评论不是同一帖 | 部分支持（"起点"作者本人归功于 10 月匿名评论，Matteo 为并行/后续案例） |
| B7.1 | HN 热度 | L6（社区） | `b-hn-50859662.json`；`b-heat.json` | Algolia：`"created_at":"2026-12-11T21:40:53.000Z"`，`points 405`；抓取时页面 "405 points … 113 comments"；`barking heat` 23:57 记 408 分 / 113 评 | — | 提交时间＝北京 2026-12-12 05:40；扫描单称 321 分 / 65 评，为更早快照 | 已找到（与扫描数字不同，取较晚值并注明时点） |
| B7.2 | Reddit 热度 | — | — | — | — | 重定向到 old.reddit.com 登录页，未取到数据 | 未找到一手来源（不绕过登录） |
| B7.3 | 中文侧传播与时间 | L5 | 腾讯新闻（机器之心）https://news.qq.com/rain/a/20261212A0GPY500 | 标题："AI扫描百万论文，揪出500篇数据是「随机数」，Nature也中招"；页面署"机器之心 2026-12-12 23:28 发布于天津" | — | 北京 2026-12-12 23:28；正文转述了 500/419/77/237/105 与"并不意味着已经证实有 500 篇论文造假" | 已找到（仅作传播线索，数字不据此定稿） |

## 二、可能的吠点（写法 vs 证据）

1. **"900 篇论文"是把两次独立扫描相加。** 500 与 419 各有分母、各有命中定义，重叠只有 150 篇（作者 Venn 图），并集约 773 篇。写成"两家合力近千篇"既不合数，也不合两家"各扫各的"的原话。
2. **"Nature Communications 上两家差 6 倍"算术对、口径不对。** 0.45% 只出现在 Elton 转述"Derik told me"的一句里，Blacklight 从未发布这个比率，也没有分母；Elton 自己的 0.073% 对应 65/89,376。用 Blacklight 公开清单里 168 篇 NC 去除同一分母，只有 0.18% 左右。作者把差别归因于"他扫得更深"，不是同一把尺子量出来的 6 倍。
3. **"AI 判定"其实大部分没经过人。** 419（项目页现列 405）篇里，作者只亲手看了 34 例，33 例成立；流程图写着 377 条"Not yet reviewed by a human"。这 34 例还是作者"到目前为止"看的，不是随机抽样。
4. **检测方自己先否掉了"造假"这个结论。** Blacklight 写"no claims about intent"，并把模拟、抖动、蛋白质组学插补列为已被剔除的合法命中；代码 README 写"does not show intent"。把它读成"AI 揪出造假"是读者加戏，不是发布方的说法。

## 三、夸大说法实例

| 原句 | 发布方 | URL | 时间（北京） | 问题 |
|---|---|---|---|---|
| "Blacklight and an author have identified 900 scientific papers using undisclosed random number generators, a potential indicator of data fabrication." | RealFeedApp（聚合站，标题却写 "400 papers…"） | https://realfeedapp.com/en/a/69934 | 未标（抓取于 2026-12-12） | 把 500＋400 相加成 900；正文自己又说 400 |
| "AI扫描百万论文，揪出500篇数据是「随机数」，Nature也中招" | 机器之心（腾讯新闻转载） | https://news.qq.com/rain/a/20261212A0GPY500 | 2026-12-12 23:28 | 标题"揪出"易读成定性；正文有"并不意味着已经证实有 500 篇论文造假"作限定 |
| "The Ghost in the Machine: How RNG Detectors Are Exposing Fake Science" | Machuca Valley Tech（博客） | https://www.machucavalley.tech/blog/detecting-unreported-rng-scientific-papers | 未标 | 标题直接写 "Fake Science"，两家原文均不作此判断 |
| "Scientists are finding fake data hidden in published papers by spotting the number 42" | Zeli（HN 聚合页） | https://zeli.app/story/50859662 | 未标 | 同上是"fake data"定性，且把 500 与 419 并成一次扫描 |

## 四、扫描说法勘误

| 扫描里的说法 | 核对结果 |
|---|---|
| Blacklight 于 12 月 11 日公布首批 500 篇 Europe PMC 论文 | 博文自标 **Dec 10, 2026**（美国时间），按北京时间为 12 月 11 日早间；"500 篇"准确，但"首批"是发布方口径（"initial tranche"由 Elton 表述），Blacklight 原文只说"we plan to share more"。 |
| Dan Elton 扫出 419 篇（数据表 77、补充 237、PDF 矢量 105） | 准确，且三项相加正好 419；分母 7,965,839 篇，"约 0.0052%"可复算。 |
| 两家扫的是同一个 Europe PMC 语料 | 部分成立。作者原话是"largely true"，但 Derik 另扫了不在 Europe PMC 的 Nature 论文，且扫描深度不同。 |
| Nature Communications 命中率 0.45% 与 0.073%，差 6 倍 | 0.073% 有据；0.45% 仅有"Derik told me"一句，无分母、无一手发布。"差 6 倍"不能作为同口径结论。 |
| 作者自己写"重叠度并不高" | 原句成立："The overlap between our findings is not that high"；量化为 150 篇重叠（占 500 的 30%）。 |
| 419 篇里人工复核 34 例（33 成立），其余由 Sonnet 5.5 判定 | 准确；补充："top-level"的定义就是模型判定未披露且无合理解释，34 例为作者自选、非随机抽样。 |
| HN 321 分 / 65 评 | 为较早快照；2026-12-12 05:40 提交，23:57 时为 405–408 分、113 评。 |
| 起点为 10 月匿名 PubPeer 评论，称散点用 NumPy 固定种子 42 生成后可复现到小数点后三位 | 评论时间为 **2026-10-02**，发帖人匿名（显示名 Karanasa maureri）；原文说匹配"to within 3 decimal places"（Elton 转述），评论本身给的是最大偏差 0.001468 个百分点。 |

## 五、对读者

- 若读者手里有"数据可向作者索取"的论文，这套方法查不到；能查到的前提是源数据或矢量图公开。已公开数据的人反而先被扫到，Elton 与 Blacklight 都提到这一点（"the journals that appear most often … are the ones that require authors to publish the source data"）。
- 被点名的论文不等于被认定造假：Nature Biomedical Engineering 那篇目前只有 2026-11-20 的编辑声明（"reliability of data … currently in question"），Crossref 上 500 篇均无撤稿或编辑声明（Blacklight 自述，2026-12-10 查）。
- 想自己复核，可用公开清单与复现仓库：Blacklight CSV（500 行，含 source_data_link 与复现配方）、`metascience-observatory-rng-detector`（Apache-2.0）、PubPeer 评论附带的 `GENG-2027/Pubpeer`。

## 六、待补 / 未完成

- Derik Kauffman 的 0.45% 没有一手出处，已向 Blacklight 页面与 X 帖查找未果（X 帖正文未能读取）；如需写这个数字，只能写成"Elton 转述 Blacklight 创始人称"。
- 419 与项目页 405、Venn 的 423 三个数字并存，作者未解释差异；正文引用 419 时须注明"发布时"。
- Reddit 热度未取到（登录墙）。
