# 1130 期 A 组取证：Anthropic 格密码论文公开与 CIRG 初评（跟进 1128）

取证时刻：北京时间（UTC+8）2026-12-01 22:04–22:35。执行方：Claude Sonnet 5.5（claude-sonnet-5-5）。时间一律北京时间，括号保留原时区；“页面时区”处如是推断则注明“推断”。热度数字为 22:07 前后读数，之后会变。

截图一律在 `docs/2611/1130/images/`（A 组区间 01–12），文本存档在 `docs/2611/1130/sources/a-*`。PDF 与 HTML 原件不入库。

## 一、时间轴（北京时间；原时区括号内）

| 北京时间 | 事件 | 出处 |
|---|---|---|
| 11/16（日期，无时刻） | Anthropic 向“我们中的几位”（CIRG）分享格密码结果 | CIRG 声明第 1 段 |
| 11/30 23:41（15:41 UTC） | HN 帖“Cryptanalytic result from Anthropic: paper title leaked”提交 | HN 50701252（Algolia） |
| 12/1 02:17:02（11/30 18:17:02 UTC；页面显示 12:17 pm，推断页面为 UTC-6） | Aaronson《Now It Can Be Told》发布 | 页面 meta `article:published_time` |
| 12/1 04:54:18（11/30 20:54:18 UTC） | `anthropics/formal-math` 中 `lattices/` 唯一一次提交 `44431b0b` “Add lattices: four papers and their Lean formalization” | `gh api` commits?path=lattices |
| 12/1 06:42:22 / 06:47:30（22:42:22 / 22:47:30 UTC） | PR #66 `lattice-papers` 创建 / 合入 main（合并提交 `487d5598` 22:47:28 UTC） | `gh api pulls/66` |
| 12/1 06:55:32（22:55:32 UTC） | HN 上已有 CIRG 声明帖（提交时刻，故声明页最迟此时已公开） | HN 50707834 |
| 12/1 07:00:42（23:00:42 UTC） | HN 上已有论文 PDF 帖 | HN 50707904 |
| 12/1 07:01:32（23:01:32 UTC） | Anthropic 官方 X 帖 | fxtwitter JSON / opencli |
| 12/1 07:19:25（23:19:25 UTC） | Peikert 在 X 发解读串 | fxtwitter |
| 12/1 08:00:21（00:00:21 UTC） | 《卫报》稿首发（页面 meta；其后 13:09 有修改） | 页面 meta |
| 12/1 09:04:14（01:04:14 UTC） | Cloudflare 博客发布（页面 meta；18:24:02 北京时间有修改） | 页面 JSON-LD |

注：主执行方“12/1 18:04 首次见到已发布”只是首次看到的时刻；HN 提交时刻显示 CIRG 声明页最迟 12/1 06:55 已公开。未用 web.archive.org 查声明页首次上线时刻（未核）。

## 二、取证清单逐条

| # | 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|---|
| A1a | 仓库公开可读，含四篇论文与 Lean 4 形式化 | L1 | https://github.com/anthropics/formal-math/tree/main/lattices | “This folder holds four papers on lattice problems and lattice-based cryptography, and a Lean 4 formalization of their results.” | 01-readme-discovered.png | README 存 `sources/a-readme-lattices.md`；ChatGPT 扫描称“访问受限”不对 | 已找到 |
| A1b | 发现者与形式化的作者 | L1 | 同上 README | “The results were discovered by an internal research Claude model. The formalization was written by AI models.” / “Research artifact. Not maintained and not accepting contributions.” | 01-readme-discovered.png | 同一事实在 Anthropic X 帖里写作“found using unreleased Claude models”（见 A3），措辞不同 | 已找到 |
| A1c | 对 ML-KEM/ML-DSA 不实用 | L1 | 同上 README | “The results are asymptotic, and the algorithms are not practical for the parameter sets of ML-KEM and ML-DSA.” | 02-readme-notpractical.png | 示例定理时间界 `time := 2 ^ (c * rank ^ 8 * n.log2 ^ 2)`；常数 c 在示例中不具体 | 已找到 |
| A1d | 构建与可信范围 | L1 | 同上 README | “The build takes a little over an hour on 12 cores, with 12 GB of memory and 21 GB of disk. Only `Challenge/` contains `sorry`.” / “That the statements say what the papers say is for the reader to judge; AI readers have compared them with the text.” | （未截） | 公理只有 propext、Classical.choice、Quot.sound（README 原文）；我未运行构建，不验证 | 已找到（内容）；构建未验证 |
| A1e | 与论文的差异清单 | L1 | https://github.com/anthropics/formal-math/blob/main/lattices/docs/departures.md | “Each statement has its own constants where the text shares one. "Sufficiently large" has explicit values, some very large, in the explicit programs.” / “`P01/Cases.lean` has simplified forms with success probability 2/3 … thresholds (n ≥ 2^29 or 2^30 for the schemes) that the paper leaves unnamed.” | （未截） | 存 `sources/a-departures.md` | 已找到 |
| A1f | 首次提交与最近提交时刻 | L1 | `gh api repos/anthropics/formal-math/commits?path=lattices` | 单次提交 `44431b0b` 2026-11-30T20:54:18Z（北京 12/1 04:54:18）；该路径无后续提交 | — | 仓库 `created_at` 2026-08-06；该提交所在分支在 PR #66 合入 main 前是否公开，未核。main 上公开时刻 = 合入 12/1 06:47:30（北京） | 已找到 |
| A2a | 四篇论文页数 | L1 | https://github.com/anthropics/formal-math/tree/main/lattices/papers | pdfinfo：论文 1 = 283 页；论文 2 = 114 页；论文 3 = 95 页；论文 4 = 49 页（合计 541 页） | 03-paper1-abstract.png（仅论文 1） | 论文 1 PDF 2.78 MB，其 txt 1.08 MB（超 1 MB，见回报） | 已找到 |
| A2b | 作者署名与日期 | L1 | 同上 | 四篇首页均为 “Anthropic” / “November 2026”；PDF 元数据 Author: “Anthropic” | 03-paper1-abstract.png | 无个人署名，无具体日 | 已找到 |
| A2c | 论文 1 标题 | L1 | …/papers/01-quasi-polynomial-quantum-algorithms.pdf | “Galactic quasi-polynomial quantum algorithms for integral and module lattices” | 03-paper1-abstract.png | 与 Hoskinson 哈希所指的泄露标题不同（见 A7） | 已找到 |
| A2d | 论文 1 摘要末段 | L1 | 同上 | “The algorithms are galactic: the bounds on their running times are asymptotic, and the algorithms are not practical for the parameter sets of ML-KEM and ML-DSA.” | 03-paper1-abstract.png | | 已找到 |
| A2e | 论文 1 对参数集的量化（第 48–49 页，“Parameter sets”） | L1 | 同上 | “For ML-KEM-512, with n = 256 and d = m = 2, the canonical filtration of a module lattice of rank d + m + 1 = 5 is computed, and by Remark 23.9 some sampling instances have rank over Z greater than n^(52·5²) = 2^10400.” / “For the rounded samples of the parameter sets of ML-DSA the bound for the probability in Theorem C(c) exceeds 1 for all γ0 and η that satisfy (Small ratio)” | （未截） | 逐字来自 pdftotext，上标被压平为 `n52·5 = 210400`；我据 2^10400 = n^1300 = n^(52·25) 还原为 n^(52·5²)，**该还原是推断**，PDF 页面渲染 `p48/p49` 在临时目录未入库 | 部分支持（数字已找到，排版还原为推断） |
| A2f | 对 ML-DSA 的概率界 | L1 | 同上 | 同上“exceeds 1”句 | — | 表示该界对 ML-DSA 三个参数集在其假设下无意义（>1）；论文用语，我不下解释 | 已找到 |
| A3a | Anthropic 官网 news/research 有无此条 | L1 | https://www.anthropic.com/news ；https://www.anthropic.com/research | news 页最新条目为 Nov 9 “Introducing Claude Fable 5.2 and Claude Mythos 5.2”（页面标注 December 1, 2026）；research 列表无格密码条目；sitemap.xml 中只有 7/28 的 `research/discovering-cryptographic-weaknesses`（HAWK 与减轮 AES，是更早的工作）等 | — | 读取 2026-12-01 22:05；仅官网页面，未查官网以外渠道 | 未找到一手来源（官网无此条） |
| A3b | Anthropic 官方 X 帖 | L1 | https://x.com/AnthropicAI/status/2127538548119339339 | “The results do not have practical, real-world consequences for today’s security systems.” / “For real-world key sizes, the method is still dramatically slower than the methods that already exist. We tested whether it could be extended to pose a practical threat to widely-deployed security schemes—it could not.” / “These results do, however, lower our long-term confidence in structured lattices, on which both schemes rely; we see the results as a limited signal that weaknesses in structured lattices could be found in the future.” / “We shared these results, which were found using unreleased Claude models, in draft form with a group of outside cryptographers and the US government.” | 10-anthropic-x-post.png | 07:01:32 北京（23:01:32 UTC）；读数（fxtwitter 22:07）：浏览 8,376,059、点赞 40,873、转发 6,600、回复 2,547、书签 15,796；帖子无附图；存 `sources/a-anth-x-fx.json`（公开账号，无抓取者信息） | 已找到 |
| A3c | 员工署名公开发言 | — | — | 未找到 | — | 仅查了 Anthropic 官网与官方 X 帖；Peikert 等是 CIRG 成员，不属 Anthropic | 未找到一手来源 |
| A4a | CIRG 声明与主执行方 18:04 快照有无改动 | L2 | https://cirg.org/statements/1/ | 22:05 重读正文，与 `m-cirg-stmt1-20261201-1804.txt` `diff` 无差异 | — | 存 `sources/a-cirg-stmt.html/.txt`；未新增 `a-cirg-stmt1-<时刻>` | 已找到（无改动） |
| A4b | 成员名单人数 | L2 | https://cirg.org/ | 主页 Members 共 21 人（Aggarwal、Boneh、Chiesa、Fenzi、Green、Heninger、Jain、Kalai、Lin、Lyubashevsky、May、Micciancio、Nguyen、Peikert、Rouach、Stephens-Davidowitz、Tessaro、Thaler、Tromer、Vaikuntanathan、Williams）；“Members serve in a personal capacity; affiliations are listed for identification only.” | — | 另有 “If you would like to contribute, we would be glad to hear from you” | 已找到 |
| A4c | 主结论段 | L2 | https://cirg.org/statements/1/ | “At present, when applied to NIST’s structured-lattice standards (currently ML-KEM and ML-DSA), Anthropic’s attack algorithm requires vastly more computation than the best previously known attacks. Those earlier attacks are already far beyond practical reach, and the scale of the new attack is galactic.” / “The significance of the new attack is asymptotic: it says that if these standards were scaled up in a certain way, their quantum security would increase much more slowly than previously believed.” / “It is reasonable to expect that the attack will be improved in the near future.” | 04-cirg-conclusion.png | 页面日期 “November 30, 2026”，无时刻；截图为深色页面，已裁掉浏览器翻译图标 | 已找到 |
| A4d | 脚注 2（2^1000 的含义） | L2 | 同上 | “We used AI models to help optimize the current attack and estimate its cost. To give a sense of scale, even (say) 2^1000 quantum operations would be far below its cost for the smallest parameter sets (ML-KEM-512 and ML-DSA-44), even under assumptions favorable to the attacker.” | 05-cirg-footnote2.png | **2^1000 是“远低于攻击成本”的参照数，不是攻击成本**；“we”指 CIRG | 已找到 |
| A4e | 脚注 3（渐近 vs 固定 n=256） | L2 | 同上 | “More precisely, the asymptotic speedup applies as the degree n of each structured component grows. By contrast, ML-KEM and ML-DSA reach higher security levels by increasing the number of components (the rank k) while keeping n=256 fixed.” | 06-cirg-fn3.png | | 已找到 |
| A4f | 脚注 1（运行时间；与 OpenAI/ETH 无关） | L2 | 同上 | “the asymptotic running time is n^(poly(k) log(n)) for module lattices of rank k over power-of-two cyclotomic rings of degree n; this is n^(O(log n)) for fixed rank k. Anthropic’s result is separate from recent classical, slightly subexponential-time attacks on structured lattices using OpenAI’s refutation of the Exponential Time Hypothesis.” | （未截） | 逐字，上标处原页为上标 | 已找到 |
| A4g | 建议 | L2 | 同上 | “We recommend continuing the transition to post-quantum cryptography. At present, the reported attack falls far short of compromising the current NIST standards, and delaying the transition would prolong reliance on existing systems that can be broken with far fewer quantum resources than this new attack requires.” / “We recommend that those adopting the current NIST standards choose the highest security level each application can support. We also encourage hybrids … and we recommend designing agile systems” | 04-cirg-conclusion.png 未含此段（全页文字见存档） | | 已找到 |
| A5a | Cloudflare 回应：发布与作者 | L2 | https://blog.cloudflare.com/pq-is-still-safe/ | “Post-quantum cryptography is still safe”；页面日期 “December 1, 2026”；作者 JP Aumasson, Mari Galicer, Christopher Patton, and Bas Westerbaan | 07-cloudflare-73.png | 北京 12/1 09:04:14 发布（页面 meta 01:04:14 UTC），18:24:02 北京时间有修改（改了什么未核）；存 `sources/a-cloudflare-pq.*` | 已找到 |
| A5b | 73% 句 | L2 | 同上 | “as of the date of this post, 73% of human traffic to Cloudflare is post-quantum encrypted.” | 07-cloudflare-73.png | 口径：Cloudflare 自己看到的“人类流量”，页面链到 radar.cloudflare.com；不是全网口径 | 已找到 |
| A5c | “2^x，x>1000”句 | L2 | 同上 | “Based on the paper’s estimates, the actual complexity to attack ML-DSA would be of the order of 2^x, for values of x greater than a thousand, whereas the target security level is 2^128 for the smaller ML-DSA instance.” | 12-cloudflare-2x.png | Cloudflare 写“the paper’s estimates”；CIRG 脚注 2 写估算由 AI 模型协助、且只给出 “far below 2^1000” 的参照。**我在论文文本里未找到“2^x（x>1000）”这一总成本数字**（论文给的是秩 >2^10400 等量，见 A2e），此句的直接出处未核 | 部分支持 |
| A5d | 对论文与 Lean 的转述、对结论 | L2 | 同上 | “On November 30, Anthropic published four math papers about lattice-based cryptography, along with their Lean formalization.” / “This research is purely theoretical, and does not impact the security of deployed cryptosystems.” / “It isn’t even really quasi-polynomial, but exponential, when scaling up the security level of ML-KEM and ML-DSA.” / “nothing indicates a practical threat.” | 07-cloudflare-73.png、12-cloudflare-2x.png | | 已找到 |
| A5e | Cloudflare 的量子比特说法 | L2 | 同上 | “The algorithms require a quantum computer of humongous size, with at least billions of logical quantum bits (qubits) for a straightforward implementation.” | （未截） | Cloudflare 自己的说法，文中无出处；论文与 CIRG 声明里我未找到对应数字 | 部分支持（仅 Cloudflare 自述） |
| A6a | Aaronson 博文发布时刻 | L4 | https://scottaaronson.blog/?p=10405 | “This entry was posted on Monday, November 30th, 2026 at 12:17 pm”；meta `datePublished` 2026-11-30T18:17:02+00:00 | 08-aaronson-update.png（标题区） | 北京 12/1 02:17:02；页面时区由 meta 反推为 UTC-6（推断）；页面最后修改 12/1 06:03:04 UTC = 北京 14:03:04 | 已找到 |
| A6b | 方括号补记 | L4 | 同上 | “[On the other hand, Noah Stephens-Davidowitz points out in my comment section that the NIST standard ML-KEM-512 uses only r=2—so in that case, the new attack is considered to be impractical “merely” because the constant factors are galactic. Personally, I’m deeply uncomfortable with any cryptosystem whose security rests only on constant factors, rather than on the hypothesis that any attack takes time that scales exponentially with some parameter, and that parameter being sufficiently large. As I noted before, astronomical constants can be and often are astronomically improved.]” | 08-aaronson-update.png | 补记加入时刻无法确定：页面只有最后修改时刻；Noah 在评论 #106（11/30 10:38 pm，北京 12/1 12:38，推断时区）写了 r=2 的内容，Aaronson 在 #108（11/30 11:08 pm，北京 13:08）称“I made additional edits to the post based on what you wrote”，故补记最早在 #106 之后（推断） | 已找到（加入时刻未确定） |
| A6c | “Important Update”段 | L4 | 同上 | “Important Update (evening of Nov. 30): Anthropic has finally released its paper on this” / “even while the scaling of the attack is n^O(log n) (where n is the “structure degree”) for any fixed lattice rank r, it’s also exponential in poly(r).” | 08-aaronson-update.png | “evening of Nov. 30”未给时区 | 已找到 |
| A6d | 评论 #84（Noah Stephens-Davidowitz） | L4 | 同上 #comment-2045420 | “It’s not accurate to say that the NIST standards “are not really “post-quantum” at all”. There’s a quasipolynomial-time galactic quantum attack. It will require more thought to figure out how this should affect the standards if the algorithm stabilizes at a galactic running time.” | 09-aaronson-comment84.png | “November 30th, 2026 at 6:08 pm”，北京 12/1 08:08（推断时区）；他同时说他不认为 Hoskinson 被直接 briefed（原话已入图），此处只记原话 | 已找到 |
| A6e | 博文第一段原文（泄露标题与 Hoskinson） | L4 | 同上 | “a cryptocurrency executive named Charles Hoskinson tweeted a cryptographic hash of the paper title … Michael DeBono used Gemini and Fable to decrypt the title” | （未截） | 仅记原话，不扩展；Noah #84 称不认为 Hoskinson 被直接 briefed，Noah #106 称 “Anthropic did not assemble CIRG” | 已找到 |
| A7 | 热度 | L6 | HN | 见第四节 | — | `barking heat --item` 输出 `sources/a-hn-hn-<id>.json`、`a-hn-heat.json` | 已找到 |
| A8 | 中文报道 | — | 见第五节 | 见第五节 | 11-zh-title-ifeng.png | | 已找到 |
| A9a | NIST 公开表态 | — | https://csrc.nist.gov/projects/post-quantum-cryptography ；https://csrc.nist.gov/news | 22:05–22:18 抓取，页面文本不含 “Anthropic”“lattice” 相关新闻条目（只在标准名称里有 Module-Lattice-Based） | — | 仅查 csrc 项目页与新闻页；未查 pqc-forum 邮件列表 | 未找到一手来源 |
| A9b | 英国 NCSC | — | https://www.ncsc.gov.uk/ ；/section/keep-up-to-date/ncsc-news | 首页与新闻页无 Anthropic / lattice 条目 | — | 22:05、22:18 读取 | 未找到一手来源 |
| A9c | 德国 BSI | — | https://www.bsi.bund.de/EN/Home/home_node.html | 英文首页无 Anthropic / lattice / Gitter 条目 | — | 22:18 读取 | 未找到一手来源 |
| A9d | Stephens-Davidowitz 另有公开文章 | L5/L6 | https://x.com/NoahSD/status/2127564186905694499（X）；Aaronson 评论区 #106、#111 | 未找到他的博文；有 X 帖（北京 12/1 08:43，回复 @secparam：“The efficiency of the scheme scales like k^2 but is more-or-less linear in n.”）与 Aaronson 评论区长评（见第三节） | — | 评论 #106 北京 12/1 12:38、#111 北京 12/1 14:53（推断时区） | 部分支持（无博文，有 X 与评论） |

## 三、可能的吠点（说法 vs 证据；原文有、线索摘要没提或说反的条件）

1. **“被破解” vs 三份一手材料**：中文稿标题“人类最强加密防线被破解”（新智元，凤凰网 12/1 13:38:59 转，163 12:11:43）。Anthropic X 帖：“The results do not have practical, real-world consequences for today’s security systems.”；CIRG：“the reported attack falls far short of compromising the current NIST standards”；论文摘要：“the algorithms are not practical for the parameter sets of ML-KEM and ML-DSA.”。
2. **渐近 vs 实际参数（n 与 k）**：CIRG 脚注 3：加速随每个结构分量的次数 n 增大才成立；ML-KEM/ML-DSA 靠增大秩 k、固定 n=256 提高安全级。论文脚注 1（CIRG 引）：运行时间 n^(poly(k)·log n)，固定秩 k 时 n^O(log n)。Aaronson 更新：对 poly(r) 也是指数依赖。
3. **“银河级成本”由谁估、怎么估**：CIRG 脚注 2 写“We used AI models to help optimize the current attack and estimate its cost”，只给“2^1000 远低于其成本”这一下界式参照；Cloudflare 写“Based on the paper’s estimates … 2^x, for values of x greater than a thousand”，而我在论文文本里没找到 2^x 总成本数字；论文本身给的是 ML-KEM-512 某些采样实例“rank over Z greater than n^(52·5²) = 2^10400”（见 A2e，排版还原为推断）。三处口径不同（运算次数下界 vs 目标安全级 2^128 vs 格的维数），不要互相换算。
4. **专家对“数字”分歧（L6，评论区；Noah 是 CIRG 成员，在 Aaronson 评论区以个人身份发言，页面声明 “Members serve in a personal capacity”）**：Aaronson 评论 #111（Noah，12/1 12:53 am 页面时间）逐字：“the simplest way of interpreting ML-KEM-512 as a lattice problem yields dimension 1024, which is already time 2^{400}, ignoring lower-order terms.”、“you end up with lattices whose dimension is significantly larger than 2^{10,000}.”、“But, it is almost certainly the case that some of this is unnecessary. … But nothing we or our AI agents could think of brought the numbers anywhere close to practical.”、“we have not understood it adequately yet”，并称“the paper is AI slop”（原话，指论文复杂难懂，他自己的措辞）。#106 逐字：“saying Module-LWE “can no longer be considered quantumly hard” in the low-rank case is both inaccurate and risks suggesting that ML-KEM-512 is broken”。#111 另有：“this algorithm certainly means that we should have notably less confidence in the standards than we did before we learned about this.”
5. **“安全只剩常数撑着”**：Aaronson 补记：“I’m deeply uncomfortable with any cryptosystem whose security rests only on constant factors …”；Anthropic 自己：“lower our long-term confidence in structured lattices … a limited signal that weaknesses in structured lattices could be found in the future”；CIRG：“It is reasonable to expect that the attack will be improved in the near future.”。即三方都未说“已安全无虞”，只说“现在不够用来攻击”。
6. **Anthropic 自述范围**：官方 X 帖称“other three papers … raise our overall confidence in unstructured lattices”；CIRG 称“Anthropic said it found no improvement in classical (non-quantum) attacks on any mainstream lattice cryptosystems of either flavor”。后一句是 CIRG 转述 Anthropic，非 Anthropic 一手。
7. **发现者措辞不一**：README “discovered by an internal research Claude model”；X 帖 “found using unreleased Claude models”；CIRG “AI models”（脚注 2）只指优化与估算成本。
8. **标题已变**：Hoskinson 哈希所指（Aaronson 博文所引）“Quasi-Polynomial Quantum Algorithms for Integral Lattices and Module Lattices of Small Rank Over Power-of-Two Cyclotomic Rings”；正式论文 1 标题“Galactic quasi-polynomial quantum algorithms for integral and module lattices”（去掉 Small Rank / Power-of-Two Cyclotomic Rings，加 Galactic）。HN 50707955 有人评“Huh, doesn’t match the hash anymore”。哈希本身我未验证。
9. **发布前后的节奏**：CIRG 称 11/16 已分享；HN 评论批评“two weeks … speculation ran rampant”（modeless，50708322）与“shameful … for multiple days without … an authoritative announcement”（seydor，50705234）；Aaronson 自己写：“What doesn’t work is to let the breakthrough become an open secret in a whole research community for weeks”。
10. **HNDL 与签名/加密不对称（HN L6）**：BoppreH（50709120）：“ML-DSA signatures can’t be attacked retroactively” 而加密可被 harvest-now-decrypt-later；这是评论者推断，不是一手结论。
11. **反方：“一个对现实无影响的结果为何要召集 21 人”**：irthomasthomas（50708127）、ed25519（50708146，在论文 PDF 帖下）质疑夸大/“ad stunt”（L6，纯评论，无证据）。
12. **Cloudflare 稿的利益相关**：文末“standards are deliberately chosen with security margins”与“73% of human traffic … post-quantum encrypted”均为其自身产品口径；对“billions of logical qubits”无出处（A5e）。

### 社区评论（均为 L6，仅作线索；HN 评论分数不公开，Algolia 不含；Reddit 搜索被登录页拦截，未取到）

- HN 50707834（CIRG 声明，723 分，22:07 读 373 条含嵌套）：BoppreH https://news.ycombinator.com/item?id=50709120（“ML-DSA signatures can't be attacked retroactively”，83 条回复）；modeless https://news.ycombinator.com/item?id=50708322（“No comment on why this release was delayed two weeks, apparently for no good reason, after initial disclosure to dozens of people”）；hn_throwaway_99 https://news.ycombinator.com/item?id=50708495（“genuinely a very interesting result … but also proves just how ridiculously off the rails the hype machine went”）。
- HN 50709585（Cloudflare，161 分）：roywiggins https://news.ycombinator.com/item?id=50710204（“isn't a quasipolynomial solver existing at all, something of a fundamental flaw, even if it's not practical yet”）；ameliaquining https://news.ycombinator.com/item?id=50710889（“This post completely dodges the question of whether ML-KEM is still the right thing to migrate to”）。
- HN 50707904（论文 PDF，285 分）：scythmic_waves https://news.ycombinator.com/item?id=50708104（引摘要“galactic … not practical”）；ed25519 https://news.ycombinator.com/item?id=50708146（“What a gigantic ad stunt on absolutely nothing. They did not break any algorithms”）。
- HN 50701252（“paper title leaked”）：见 A7；seydor https://news.ycombinator.com/item?id=50705234；akersten https://news.ycombinator.com/item?id=50704211（标题竟能从哈希猜出）。

### A7 热度（HN，Algolia 读数 2026-12-01 22:07 北京）

| ID | 标题 | 分/评论（含嵌套） | 提交（北京/UTC） | 链接指向 |
|---|---|---|---|---|
| 50707834 | Initial Assessment of Anthropic's Findings on Lattice Cryptography | 723 / 373 | 12/1 06:55:32 / 11/30 22:55:32 | cirg.org/statements/1/ |
| 50707904 | Galactic quasi-polynomial quantum algorithms for integral and module lattices [pdf] | 285 / 152 | 12/1 07:00:42 / 23:00:42 | 论文 1 PDF（GitHub） |
| 50701252 | Cryptanalytic result from Anthropic: paper title leaked | 553 / 761 | 11/30 23:41:36 / 15:41:36 | x.com/justalexoki/status/2127397764250456277 |
| 50709585 | Post-quantum cryptography is still safe | 161 / 29 | 12/1 09:34:31 / 01:34:31 | Cloudflare 博客 |
| 50704958 | Quantum Quasi-polynomial algorithms for lattice problems | 141 / 2 | 12/1 03:38:04 / 11/30 19:38:04 | scottaaronson.blog/?p=10405 |

“paper title leaked”帖：被泄露的是论文标题，而不是论文内容。按 Aaronson 博文：Hoskinson 在 X 上发出标题的密码学哈希（“as a way of committing to it”），Michael DeBono 用 Gemini 与 Fable 通过枚举还原出标题；HN 帖正文附《卫报》与 Aaronson 链接。时间轴：HN 帖 11/30 23:41（北京）早于 GitHub 合入（12/1 06:47）约 7 小时；哈希推文与还原推文的具体时刻我未取（X 推文 ID 2127217335815778703、2127374724791697629，仅在 Aaronson 博文里出现，未单独存档）。泄露标题与最终标题不同（见吠点 8）。另有评论（dhx，50701805）称 5 月有论文声称对 ML-KEM-1024 的多项式时间量子攻击，该说法我未核，仅留线索。

## 四、夸大说法实例（把事件写歪的标题或文章）

| 站点 / URL | 标题 / 原句（逐字） | 发布时间 | 发布方 | 备注 |
|---|---|---|---|---|
| 凤凰网科技 https://tech.ifeng.com/c/8yV3WkptflK | 标题“官宣！Anthropic论文震动密码学界，人类最强加密防线被破解”；正文：“人类密码学家数年建立的防御体系，被AI在短短几周内找出了致命破绽。” / “建立在「结构化格」之上的加密帝国，地基已经动摇。” | 12/1 13:38:59（页面“来自北京”，更新 16:42:12） | 新智元（凤凰网收录） | 同一稿：163 https://www.163.com/dy/article/LD2H6ME10511ABV6.html 12/1 12:11:43；投资界 https://news.pedaily.cn/202612/572658.shtml 更新于 15:35 |
| 同上 | 同文稍后：“别慌，它们还是安全的。 这些「银河级」算法必须在量子计算机上才能执行，短期内不实用” / “「今天的银河级常数，就是明天的实用算法。」” | 同上 | 同上 | 把“不实用”放在题后第 5 段；末句引号内的话不是 Aaronson 原话，其后另引 Aaronson “常数是可以被改进的” |
| 虎嗅（转载公众号“每日天使”，作者署克克） https://www.huxiu.com/article/4909923.html | 标题“人类最强加密防线被破解？万字分析Anthropic四篇格密码论文事件全记录与冲击” | 12/1 17:06 | 每日天使（虎嗅收录） | 标题带问号，正文称 ML-KEM、ML-DSA 标准本身没有被攻破、“需要数十亿逻辑量子比特”（引 Cloudflare 估算）；正文把“discovered by an internal research Claude model”归为官方 X 声明，实际出自 GitHub README |
| 虎嗅（机器之心） https://www.huxiu.com/article/4909826.html | 标题“Claude找到后量子加密新弱点？Anthropic连发四篇论文，密码学家发出警告”；正文“人类提前筑起的防线，却已经被Claude「理论攻破」了。” | 12/1 11:45 | 机器之心（虎嗅收录） | 同稿后半有“现实中距离破解还很远”并转述 CIRG |
| 《卫报》 https://www.theguardian.com/technology/2026/nov/30/anthropic-to-announce-it-has-cracked-encryption-designed-to-protect-against-quantum-computers | 页面现标题“Anthropic says it has cracked form of advanced data protection encryption”；首句“Anthropic has said it has discovered a way to break a powerful form of encryption designed to be secure against future quantum computers.” | 12/1 08:00:21 北京（11/30 19:00 EST；稍后改过，13:09） | The Guardian（Aisha Down, Dan Milmo） | 英文侧最典型；第 6 段引 Anthropic 帖“do not have practical, real-world consequences”；URL slug 为 “anthropic-to-announce-it-has-cracked-…”，可见原标题与现标题不同；存 `sources/a-guardian-opencli.txt`（opencli 取，curl 403） |
| 较克制对照：IT之家经凤凰网 https://tech.ifeng.com/c/8yUdrFYyFCF | “Anthropic发布格密码理论论文，称尚未对现实安全系统构成威胁” | 12/1 07:35:20 | IT之家 | 对照用，不是夸大 |
| 较克制对照：澎湃新闻 https://www.thepaper.cn/newsDetail_forward_34601027 | “‘AI破解网络加密’传言引发恐慌，Anthropic称发现后量子加密潜在漏洞” | 12/1 16:34 | 澎湃新闻 | 对照用 |
| 未找到 | 界面新闻同日稿、新智元微信公众号原稿、机器之心公众号原稿、微信公众号“每日天使”原稿 | — | — | 只取到凤凰网、网易、投资界、虎嗅等转载页；界面新闻未找到 |

## 五、扫描说法勘误

1. WorkBuddy 称“2^1000 是攻击成本”：与原文不符，CIRG 脚注 2 的 2^1000 是“远低于”攻击成本的参照（A4d）。
2. ChatGPT 称仓库“访问受限”：与存档不符，22:04 起 `gh api` 与浏览器均可读，且 README、论文、departures.md 可下载（A1）。
3. WorkBuddy“论文 PDF 与仓库上线北京 12/1 07:00”：大体吻合但不精确——`lattices/` 的提交 04:54:18，合入 main 06:47:30，HN 论文帖 07:00:42，官方 X 07:01:32。
4. WorkBuddy“论文 283 页”：吻合（论文 1），四篇合计 541 页；中文稿“541页、132条主定理”与 README 表 81+24+19+8=132 一致。
5. WorkBuddy“Anthropic 新闻页截至 18:00 未上这条”：我 22:05 读取仍无，吻合；官方渠道目前只见 X 帖与 GitHub（A3）。
6. Cloudflare“73% of human traffic”口径为 Cloudflare 自家流量（A5b）。
7. 主执行方记“Aaronson 评论 #84”：吻合，另注 r=2 的内容原出 #106（A6b）。
8. Cloudflare 的 “2^x, x>1000” 是否出自论文：未核实，勿写成论文原话（A5c）。
9. “Noah 是否 Anthropic 一方”：评论 #106 逐字“Anthropic did not assemble CIRG. We held a workshop with (roughly) this group; and at that workshop, we both discussed forming a group to handle things like this and learned about this result from Anthropic.”——CIRG 不是 Anthropic 组建（Noah 自述，L6）。

## 六、对读者（已核实事实，每条注出处）

- 日常使用的网银、微信、网页连接：Cloudflare 称“does not impact the security of deployed cryptosystems. Your encrypted data and Internet connections are still safe”（A5d）；Anthropic 称“do not have practical, real-world consequences for today’s security systems”（A3b）。
- 要不要现在改东西：CIRG 建议继续迁移到后量子密码、“choose the highest security level each application can support”、使用混合方案、设计可替换算法的“agile systems”（A4g）；Anthropic 同样建议“hybrid setups and agile systems”（A3b）。这是写给系统开发者/运维的建议，普通用户无需操作（来源同上）。
- 该攻击需要量子计算机：CIRG “the attack requires large-scale quantum computation”（A4c）；目前没有说明已有可运行它的量子计算机，Cloudflare 称现有量子计算机“of the order of thousands of qubits”（A5e，Cloudflare 自述）。
- 受影响的是结构化格方案：ML-KEM（加密/密钥封装）与 ML-DSA（签名）；非结构化格不受此攻击直接影响（CIRG 与 Anthropic X 帖）。
- 迁移了吗：Cloudflare 自家流量 73% 的人类流量已后量子加密（A5b，Cloudflare 口径）。
- 对 RSA/椭圆曲线：CIRG 写“existing systems that can be broken with far fewer quantum resources than this new attack requires”（A4g）；Aaronson 经《卫报》：“So far, a more commonly used form of encryption, RSA, is untouched.”（《卫报》引文，原话为 Guardian 转述）。
- 开关、设置、价格：无（没有消费者侧设置或收费变化）。
