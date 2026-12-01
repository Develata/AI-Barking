# 1130 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。取证：A 组 `evidence-a.md`、B 组 `evidence-b.md`（Claude Sonnet 5.5）、C 组 `evidence-c.md`（Claude Haiku 5.5），均与主执行方同家族。主执行方另存 CIRG 声明快照 `m-cirg-stmt1-20261201-1804.*`（北京 12-01 18:04；纯文本转存把上标展平，脚注 2 的“21000”即原页 2^1000，以原页与图 `05-cirg-footnote2.png` 为准），并于 21:55 重读 Anthropic 仓库 README、Aaronson 博文、CrowdGPT 技术报告 raw；README 自测图 `b-readme-benchs.webp` 由主执行方转 PNG 目视读数。

**级别写法**（第一轮反向核验后校正）：Anthropic 官方帖、Cloudflare 官方博客、CrowdGPT 官网与仓库为 L1；CIRG 为专家组机构声明，按 L3（成员页注明以个人身份参与）；新智元稿题为 L4，只核到“标题原句如此”，标 ⚠️，正文以“新智元稿题称”署名、作为被纠正的说法出现。✅ 只表示原话已核，不表示主张被外部证实；项目自述按“称”署名。

## 一、Anthropic：格密码论文与专家初评（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：Claude找到格密码攻击，论文称不实用 | L1 | ✅ | Anthropic 官方帖 `a-anth-x-fx.json`“found using unreleased Claude models”“a set of theoretical papers on lattice cryptography”；论文 1 摘要 `a-papers/`“the algorithms are not practical for the parameter sets of ML-KEM and ML-DSA”（图 `03-paper1-abstract.png`），README 同句（`02-readme-notpractical.png`） | 演变：候选 1“新智元称加密防线被破，论文：不实用”→ 读者稿检查后“Claude找到加密攻击，论文自称不实用”→ 第一轮反向核验 BLOCKER（“加密攻击”过宽、ML-DSA 是签名标准）后收窄为“格密码攻击”，并压到 20 字 |
| 省流：Anthropic 公开四篇格密码论文，称 Claude 找到攻击后量子密码部分难题的量子算法、对当今安全系统无实际影响 | L1 | ✅ | `a-anth-x-fx.json`“Today, we released a set of theoretical papers on lattice cryptography”；“solves some of the math problems behind two “post-quantum” standards (ML-KEM and ML-DSA)”；“The results do not have practical, real-world consequences for today’s security systems.” | “部分难题”= some of the math problems；四篇论文见 README 与 `a-papers/`（283、114、95、49 页） |
| 省流：新智元稿题写成“加密防线被破解” | L4 | ⚠️ | 网易 `a-c-n163.txt` 标题“官宣！Anthropic论文震动密码学界，人类最强加密防线被破解”，来源署“新智元”（12-01 12:11:43）；凤凰网 `a-d-ifeng-pwn.txt` 同题（13:38:59）；新智元署名原发页（反向核验方引搜狐 m.sohu.com/a/1108738044_473283） | 只核到标题原句；摘短：原题“人类最强加密防线被破解” |
| 12月1日早7点，Anthropic 发帖称，未发布的 Claude 模型找到一种量子算法 | L1 | ✅ | `a-anth-x-fx.json`（created_at 2026-11-30 23:01:32 UTC = 北京 12-01 07:01:32）“which were found using unreleased Claude models” | README 措辞为“an internal research Claude model” |
| 理论上可求解后量子密码（防量子计算机破解）标准 ML-KEM、ML-DSA 背后的部分数学难题 | L1 | ✅ | `a-anth-x-fx.json`“an algorithm that, in theory, solves some of the math problems behind two “post-quantum” standards (ML-KEM and ML-DSA) on quantum computers asymptotically faster than previously-known methods. But it does so only for very large key sizes”；“math problems thought to be unsolvable even by quantum computers” | 第二轮视觉复核 BLOCKER 后删“更快”（单看事件卡读不到提速条件），改“可求解”= solves some of the math problems；原“更快”= asymptotically faster；第一轮反向核验 BLOCKER 后补“部分”；第二轮反向核验 BLOCKER 后删去“规模足够大时”，提速条件改由吠点①写明（CIRG 脚注 3）；“后量子密码”不写“加密”，因 ML-DSA 是签名标准（NIST FIPS 204） |
| 四篇论文与机器可检验的证明放上 GitHub | L1 | ✅ | `github.com/anthropics/formal-math/tree/main/lattices` README“This folder holds four papers … and a Lean 4 formalization”；`lattices/` 提交 44431b0b（12-01 04:54:18），PR #66 合入 06:47:30 | “机器可检验的证明”= Lean 4 形式化（README：lake build 与 Comparator 校验）；README“The formalization was written by AI models” |
| 21人组成的密码学审查组 CIRG 发初评称，目前用在这两个标准上，新攻击所需计算量远超此前最好的已知攻击 | L3 | ✅ | `m-cirg-stmt1-20261201-1804.txt`“At present, when applied to NIST’s structured-lattice standards (currently ML-KEM and ML-DSA), Anthropic’s attack algorithm requires vastly more computation than the best previously known attacks”；成员页 `a-cirg-members.txt` 列 21 人 | 声明页标 November 30, 2026、无时区；HN 50707834 提交于 12-01 06:55:32，故最迟此时已公开（第一轮反向核验后删去“同日”）；“Members serve in a personal capacity” |
| 对你：Anthropic 与 Cloudflare 都称这项研究不影响现役密码系统的安全 | L1 | ✅ | Anthropic `a-anth-x-fx.json`“The results do not have practical, real-world consequences for today’s security systems.”；Cloudflare `a-cloudflare-pq.txt`“This research is purely theoretical, and does not impact the security of deployed cryptosystems.” | 第一轮反向核验 SHOULD_FIX：原“加密数据和网络连接仍然安全”脱离“这项研究”的范围，改用 Cloudflare 限定句；Cloudflare 博客 12-01 09:04:14 发布，18:24 有修改 |
| 吠点①：新智元稿题称“人类最强加密防线被破解” | L4 | ⚠️ | 同省流“新智元”行 | 被纠正的说法，署名出现 |
| 吠点①：Anthropic 称现实密钥长度下比已有方法慢得多 | L1 | ✅ | `a-anth-x-fx.json`“For real-world key sizes, the method is still dramatically slower than the methods that already exist.” | |
| 吠点①：CIRG 称提速要靠某个结构参数增大，这两个标准加强安全时该参数固定 | L3 | ✅ | CIRG 脚注 3（`m-cirg-stmt1-20261201-1804.txt`，图 `06-cirg-fn3.png`）“the asymptotic speedup applies as the degree n of each structured component grows. By contrast, ML-KEM and ML-DSA reach higher security levels by increasing the number of components (the rank k) while keeping n=256 fixed.” | “某个结构参数”= 每个结构分量的次数 n；第二轮反向核验 BLOCKER：原“提速只在比现实大得多的密钥上出现”（Anthropic 原话）会被读成现行标准加长密钥即可进入提速区间，改用 CIRG 口径 |
| 吠点②：CIRG 称即便按对攻击者有利的假设，攻击最小参数所需的量子运算也远超2的1000次方 | L3 | ✅ | CIRG 脚注 2（原页与图 `05-cirg-footnote2.png`）“even (say) 2^1000 quantum operations would be far below its cost for the smallest parameter sets (ML-KEM-512 and ML-DSA-44), even under assumptions favorable to the attacker.” | “远超”= 2^1000 far below its cost；第一轮反向核验后补回“对攻击者有利的假设”；WorkBuddy 扫描把 2^1000 当成攻击成本，说反了 |
| 吠点②：脚注称这一成本估算有 AI 模型协助 | L3 | ✅ | 同脚注 2“We used AI models to help optimize the current attack and estimate its cost.” | |
| 吠点③：Anthropic 称结果降低了它对结构化格的长期信心 | L1 | ✅ | `a-anth-x-fx.json`“These results do, however, lower our long-term confidence in structured lattices, on which both schemes rely” | 同帖称另三篇论文提高了对非结构化格的信心（未进正文） |
| 吠点③：CIRG 称攻击可能很快被改进 | L3 | ✅ | `m-cirg-stmt1-20261201-1804.txt`“It is reasonable to expect that the attack will be improved in the near future.” | CIRG 对“采用现行 NIST 标准者”的建议（最高安全级别、混合方案）因字数删去 |

未进正文：Aaronson 补记（Stephens-Davidowitz 指出 ML-KEM-512 秩为 2，“impractical ‘merely’ because the constant factors are galactic”）与评论 #84 对 Aaronson 的纠正，均为博客与评论区；Cloudflare“2^x，x>1000”称出自论文估算，论文文本中未找到该数；Cloudflare 73% 为其自家人类流量口径；《卫报》标题“Anthropic says it has cracked form of advanced data protection encryption”；Hoskinson 哈希泄露标题与正式标题不同。

## 二、CrowdGPT：网友显卡合练大模型（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：CrowdGPT 官网称做“0美元”社区大模型 | L1（项目官网） | ✅ | `b-home-en-text.txt`“CrowdGPT is building the world's first $0, datacenterless, 100% open AI.”（图 `13-home-hero.png`） | 英文原文“$0”；站点中文版译“0 成本” |
| 省流：自家 v1 技术报告称还没发布训练外数据评测 | L1（项目自述） | ✅ | `b-technical_paper.md`“**Status:** v1”；“no held-out evaluation has been published yet (see §10)”；§10“No held-out evaluation.”（图 `18-paper-no-heldout.png`） | “训练外数据评测”= held-out evaluation；报告首次提交 11-15，HN 后只改免责声明一句；第一轮反向核验 BLOCKER 后标明 v1 |
| 社区项目 CrowdGPT 让网友用自家显卡一起训练语言模型 | L1 | ✅ | 官网“Run the app on your computer, and the model gets better.”；“millions of people have gaming PCs with RTX cards sitting idle. CrowdGPT uses that compute” | |
| 12月1日凌晨发到 HN 论坛，当晚约520分 | HN 条目数据 | ✅ | HN 50705136 提交 12-01 03:48:01（11-30 19:48:01 UTC）；主执行方 21:55 读 524 分，`b-heat.json` 22:11 读 527 分/200 评 | 第一轮反向核验：原“凌晨上热帖”把提交时间当上榜时间，改为“发到”加读取时点 |
| 官网称要做“世界首个0美元、无需数据中心、100%开放的 AI” | L1 | ✅ | `b-home-en-text.txt`“the world's first $0, datacenterless, 100% open AI” | |
| 对你：参与要装客户端，官网强烈建议用独立显卡 | L1 | ✅ | 安装页 `b-view-install-en.txt`“A discrete GPU is strongly recommended.”；“CPU-only mode works, but is extremely slow.” | 第一轮反向核验：删去“电费是自己的”（推断，官网与报告未说明参与者成本） |
| 对你：模型权重可在 HuggingFace 免费下载 | L1 | ✅ | `b-home-en-text.txt`“Model weights are downloadable, 100% free and open on HuggingFace.”；HF `Vxtzq/Crowd-v1`、`Vxtzq/Crowd-v1.5` 公开、MIT（evidence-b B5-1） | 第一轮反向核验：删去“模型说明称不应期待连贯文字”（该句出自 Crowd-v1 预训练初始权重，版本难在一句里说清） |
| 吠点①：v1 技术报告称还没发布训练外数据评测、质量说法应视为没有依据 | L1 | ✅ | `b-technical_paper.md` §10“Until we do, claims about model quality should be treated as unsupported.” | |
| 吠点①：README 另贴一张标为 Crowd-v1.5 的自测图，未注明检查点与测试条件 | L1 | ✅ | `b-repo-README.md`“# 📊 Crowd-v1.5 Benchmarks”，图 `docs/benchmarks/benchs.webp`（存 `b-readme-benchs.webp`；主执行方转 PNG 目视：MMLU 面板 Crowd-v1.5 柱标 22.9、Qwen3-0.6B 柱标 43.5，数值无百分号、纵轴 0–100，图例四组） | 图 11-28 21:48 UTC 上传，图上与 README 均未标检查点步号；图下免责写“does not mean Crowd-v1 is an intelligent model”（v1/v1.5 混写）；与同作者 CrowdEval summary.csv 的 Crowd-v1 检查点数值不一致（未进正文）。第一轮反向核验 BLOCKER：原写法把 v1 报告与 v1.5 图读成同一检查点，改为分别标版本；第二轮反向核验 BLOCKER：图未交代检查点、指标口径与两边测试设置，22.9 与 43.5 不宜并排比较，删去两组分数（读数仍记于此：MMLU 面板 Crowd-v1.5 22.9、Qwen3-0.6B 43.5） |
| 吠点②：官网称每份更新都经其他参与者交叉验证 | L1 | ✅ | `b-home-en-text.txt`“Every update is validated for size, NaN values and norm bounds before it is cross-validated by peers”（图 `14-home-trust.png`） | |
| 吠点②：README 称达到门槛的高算力用户可单独训练 | L1 | ✅ | `b-repo-README.md`“Power-trainers can train by themselves, without any checks. Reach a trust-score of 1, and you're eligible. You must've trained on 1B tokens as well” | “门槛”= trust-score 1 且训练过 1B token |
| 吠点②：技术报告称这类训练不做交叉验证 | L1 | ✅ | `b-technical_paper.md`“Power users … may run in "power-solo" pools of one. These skip the cross-check (§6)”；“Power-solo pools are never cross-checked” | 第一轮反向核验 SHOULD_FIX：原“不经任何检查”放宽了范围（服务端大小、NaN、范数校验仍在），改为“不做交叉验证”；原“三台机器合谋的细微投毒查不出”删去 |
| 吠点③：官网写“1B 参数” | L1 | ✅ | `b-view-about-en.txt`“1B / Parameters / Dense Transformer”（图 `24-about-1b-params.png`） | |
| 吠点③：v1 技术报告称其中3.5亿是查找表，主干网络约6.6亿 | L1 | ✅ | `b-technical_paper.md` §2：Transformer 657,787,392；Engram 227,865 hash buckets × 1536 = 350,000,640；“Because 350 M of those are a lookup table, "1 B parameters" overstates the compute-relevant capacity. The dense transformer is about 0.66 B.”（图 `16-paper-params.png`） | “主干网络”= dense transformer |

未进正文：排行榜榜首 20.36B 大于全站 15.47B（228 人合计 55.95B）、HF `nutrition.json` reported 15.10B / verified 0.31B，口径均未解释；横幅“Crowd-v1.5 has released!”与路线图“IN PROGRESS”并存；客户端 6,337 行；项目作者个人信息不写。

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| Cloudflare：Clairic 促销结束，每百万输入词元回到0.24美元 | L1 | ✅ | `c-c1-cloudflare-clairic.txt`“On December 1, we’ll be ending the promotional discount for Clairic and pricing will resume at $0.24 per M input tokens instead of the discounted $0.10”；价格页 `c-c1-workers-ai-pricing.txt`“From December 1, 2026, it costs $0.240 per M input tokens” | 27B 版；9B Clairic-flash 仍 $0.10；生效时区官方未给；HN 50710269 222 分 |
| Hetzner 欧盟接口：GLM-5.3 每百万非缓存输入词元0.63欧元未税 | L1 | ✅ | `c-c2-hetzner-inference.txt` GLM 5.3 输入“€ 0.6300”、“excl. VAT”；“Your data stays in the EU” | “非缓存”= 列表中另有 cached input € 0.1580；视觉复核 SHOULD_FIX 后补；“欧盟推理接口”因字数改“欧盟接口”；Hetzner 新闻稿标 1st December 2026（反向核验方提供，具体时刻未核；产品页未给日期）；HN 50712416 319 分 |
| Belfort 自测：8卡跑8B模型密文解码每秒1.7词元，预览仅限测试数据 | L1 | ✅ | `c-c3-bel-results.txt`“Llama 3.1 8B running entirely on encrypted data, on eight NVIDIA B200 GPUs, at a security level of 128 bits”；表“Generation speed (decode) … 1.7 tok/s” | 厂商自测（视觉复核 BLOCKER 后补“自测”“8B模型”；“8卡”= eight NVIDIA B200 GPUs，因字数省型号）；首词元另需 4.8 秒；公开预览共享密钥、只适合测试数据（`c-c3-bel-limitations.txt`）。第一轮反向核验 BLOCKER 后补“解码”“8张 B200”，标签由“隐私”改“加密”；第二轮反向核验 SHOULD_FIX 后补回“预览仅限测试数据”（公开预览共用一把密钥），主语改为直述 L1；HN 50707490 216 分 |
| Claude 项目功能测试：部分 Team 12月9日起陆续默认开，所有者可不开 | L1 | ✅ | `c-c8-claude-projects.txt`“Claude projects are now in beta on Team and Enterprise plans”；“For eligible Team organizations, projects start turning on by default December 9 unless an Owner selects Keep disabled.” | “可关”= Owner 可选 Keep disabled；Enterprise 需 Owner 手动开启；第一轮反向核验 SHOULD_FIX 后补管理员例外；第二轮 SHOULD_FIX 后补“陆续”（start turning on）；视觉复核 SHOULD_FIX 后改“所有者可关”（Owner selects Keep disabled），“部分 Team”= eligible Team organizations |
| 字节：Seed Audio 1.5 单次最长生成6分钟，30多种语言视频配音 | L1 | ✅ | `c-c7-seed-audio.txt`“extends the maximum duration of a single generation from two minutes to six.”；“The model also supports video dubbing in 30+ languages.” | 11-30；“30 多种语言”仅指视频配音；无 HN 主帖，扫描称 AIHOT 67 热度 |

不收：DoorDash 98%（10-29 旧文，仅搜索费用口径）；micjm“Opus 5.5 最居高临下”（个人博客，非 L1–L3）；Mythos 进 AWS GovCloud（AWS 11-09 与 Anthropic 11-30 日期不一，涉美国公共部门，风控从严）；Copilot 多 Agent 审查（HN 1 分）。

## 四、批注译注

| 批注 · 译注 | 原句 | 印图译注 | 结果 | 备注 |
|---|---|---|---|---|
| anthropic-post 图题与页脚 | — | 图题「Anthropic 官方账号发帖（节选拼接）· 12月1日 07:01」；页脚「来源：海外社媒原文截图（2026-12-01 存档）」 | ✅ | 底图由 `10-anthropic-x-post.png` 的账号头部与第 2、3 段（粗体句至“unstructured lattices.”）拼成，略去首段与第 4 段（第 4 段提及向外部密码学家与美国政府分享草稿，未入图；主执行方对照成图核实），图题标“节选” |
| anthropic-post ① | The results do not have practical, real-world consequences for today’s security systems. | 这些结果对当今的安全系统没有实际的、现实的影响。 | ✅ | `a-anth-x-fx.json` |
| anthropic-post ② | But it does so only for very large key sizes (much larger than are used in reality; | 但它只在非常大的密钥长度上（比现实中使用的大得多）做到渐近更快。 | ✅ | “做到”指前句 asymptotically faster（第一轮反向核验后明确） |
| anthropic-post ③ | For real-world key sizes, the method is still dramatically slower than the methods that already exist. | 对现实中的密钥长度，这种方法仍比已有方法慢得多。 | ✅ | |
| anthropic-post ④ | These results do, however, lower our long-term confidence in structured lattices, on which both schemes rely; | 不过，这些结果确实降低了我们对结构化格的长期信心，这两种方案都依赖它。 | ✅ | |
| cirg-statement 图题与页脚 | — | 图题「CIRG 初评 · 正文节选与脚注 2 拼接」；页脚「来源：cirg.org 原文截图（2026-12-01 存档）」 | ✅ | 底图由 `04-cirg-conclusion.png`（正文两段）与 `05-cirg-footnote2.png` 上下拼成，中间留 24 px 间隔 |
| cirg-statement ① | At present, when applied to NIST’s structured-lattice standards (currently ML-KEM and ML-DSA), Anthropic’s attack algorithm requires vastly more computation than the best previously known attacks. | 目前，用在 NIST 的结构化格标准（现为 ML-KEM 与 ML-DSA）上，Anthropic 的攻击算法所需计算量远超此前已知最好的攻击。 | ✅ | 第一轮反向核验后引文补全“At present …” |
| cirg-statement ② | It is reasonable to expect that the attack will be improved in the near future. | 有理由预期这一攻击会在不久的将来被改进。 | ✅ | |
| cirg-statement ③ | We used AI models to help optimize the current attack and estimate its cost. | 我们用 AI 模型协助优化这项攻击并估算其成本。 | ✅ | 脚注 2 |
| cirg-statement ④ | even (say) 2^1000 quantum operations would be far below its cost for the smallest parameter sets (ML-KEM-512 and ML-DSA-44), even under assumptions favorable to the attacker. | 即便（比如）2¹⁰⁰⁰ 次量子运算，也远低于它对最小参数集（ML-KEM-512 与 ML-DSA-44）的成本，即使在对攻击者有利的假设下。 | ✅ | 原页 2 的上标 1000 |
| crowd-params 图题与页脚 | — | 图题「CrowdGPT v1 技术报告 · 参数」；页脚「来源：github.com 原文截图（2026-12-01 存档）」 | ✅ | |
| crowd-params ① | Because 350 M of those are a lookup table, "1 B parameters" overstates the compute-relevant capacity. The dense transformer is about 0.66 B. | 其中 3.5 亿是查找表，所以“10 亿参数”高估了与算力相关的容量；稠密 Transformer 约 6.6 亿。 | ✅ | |
| crowd-noeval 图题与页脚 | — | 图题「CrowdGPT v1 技术报告 · 局限」；页脚「来源：github.com 原文截图（2026-12-01 存档）」 | ✅ | |
| crowd-noeval ① | No held-out evaluation. | 没有留出集评测（即用训练外数据做的评测）。 | ✅ | |
| crowd-noeval ② | Until we do, claims about model quality should be treated as unsupported. | 在我们公布基准测试结果前，关于模型质量的说法应视为缺乏依据。 | ✅ | 前句“We have not published benchmark results (MMLU, HellaSwag, perplexity on a standard set).” |

## 卡片日期

`date = "12月2日"`：预计发布日（北京）。

## 反向核验与视觉复核

复核方：GPT（Codex CLI，`gpt-6.2-sol`，`barking review --reverse --reviewer codex --run`，medium），与主执行方（Claude）不同家族；取证三组均为 Claude 家族，复核方逐行核对了事实清单与存档。

### 第一轮反向核验（北京 12-01 约 22:45）

报告存于系统临时目录 `barking-review/1130/reverse-report.md`（3 BLOCKER、9 SHOULD_FIX、1 NICE_TO_HAVE、3 NEEDS_VERIFICATION），逐条处理：

- BLOCKER 1（攻击对象与提速条件被放大，ML-DSA 是签名）：采纳。标题改“格密码攻击”，省流与事实段补“部分难题”“规模足够大时”，“后量子加密”改“后量子密码”。吠点①保留 Anthropic 自己的“密钥长度”说法（署名）。
- BLOCKER 2（v1 报告与 v1.5 自测图混成一个结论）：采纳。省流、吠点③与两张批注图题标 v1；吠点①写“README 另贴一张标为 Crowd-v1.5 的自测图，未注明检查点”。两组分数保留：主执行方已目视原图确认标签与数值（复核方 NEEDS_VERIFICATION 一并处理）。
- BLOCKER 3（Bel-0 速度脱离条件）：采纳，速览改“用8张 B200 在密文上跑模型，解码每秒1.7词元”，标签改“加密”。
- SHOULD_FIX 电费推断：采纳，删。生成质量提醒版本不清：采纳，删。
- SHOULD_FIX 验证范围过宽：采纳，吠点②改为“达到门槛……可单独训练，技术报告称这类训练不做交叉验证”；“细微投毒查不出”删去。
- SHOULD_FIX 参数拆分版本：采纳，标“v1 技术报告”。
- SHOULD_FIX 安全判断范围：采纳，“对你”改用 Cloudflare“does not impact the security of deployed cryptosystems”；CIRG 建议因字数删去（不再有范围问题）。
- SHOULD_FIX 成本假设：采纳，吠点②补“即便按对攻击者有利的假设”；清单注明快照展平上标。
- SHOULD_FIX Claude projects 管理员例外：采纳，补“可关”。
- SHOULD_FIX HN 时间：采纳，改“凌晨发到 HN 论坛，当晚约520分”。
- SHOULD_FIX 来源等级与引文：采纳，CIRG 改 L3、Cloudflare 改 L1、新智元标 ⚠️（核到标题原句）；官网下载句改为存档原句。
- SHOULD_FIX 译注未登记：采纳，补第四节；CIRG ① 引文补“At present”、crowd-noeval ② 补“评测与基准结果”、anthropic-post ② 明确“渐近更快”。
- NICE_TO_HAVE Hetzner 日期：采纳，备注补新闻稿日期。
- NEEDS_VERIFICATION CIRG“同日”：采纳，删“同日”。拼接底图：两张图题已标“节选”；anthropic-post 底图不含提及政府的后段。

### 第二轮反向核验（短审，北京 12-01 约 23:10）

只审第一轮返修句、全部卡片文字与第四节（报告 `barking-review/1130/reverse-report-2.md`；2 BLOCKER、4 SHOULD_FIX、1 NEEDS_VERIFICATION）：

- BLOCKER（提速条件仍会被读成加长密钥即可）：采纳。删事实段“规模足够大时”；吠点①改为 Anthropic“现实密钥长度下比已有方法慢得多”+ CIRG 脚注 3“提速要靠某个结构参数增大，这两个标准加强安全时该参数固定”。Anthropic 批注保留原帖忠实译文。
- BLOCKER（22.9 与 43.5 测试条件不明，不宜并排）：采纳，删两组分数，写“未注明检查点与测试条件”。
- SHOULD_FIX Bel-0 预览限制：采纳，速览改“Bel-0 密文推理：8张 B200 解码每秒1.7词元，预览仅限测试数据”。
- SHOULD_FIX CIRG 比较基线：采纳，改“此前最好的已知攻击”。
- SHOULD_FIX crowd-trust 批注单独成图看不到例外：采纳，撤下该批注图（底图留作备用），正文吠点②已写例外。
- SHOULD_FIX Claude 项目“可关”权限与时序：部分采纳，补“陆续”；“所有者”受 40 字上限所限未写，Team 由谁关闭以原文为准（未改变事实方向）。
- NEEDS_VERIFICATION anthropic-post 是否带出美国政府措辞：主执行方打开 `publish/05-anthropic-post.png` 核对，图内只有粗体句起的第 2、3 段，止于“unstructured lattices.”，不含第 4 段；已校正配图说明与本表记录（原“前三段”“第 2、3、4 段”两处写法有误）。

### 视觉复核第一轮（北京 12-01 约 23:12）

复核方：GPT（`barking review --visual --reviewer codex --run`），报告 `barking-review/1130/visual-report.md`（2 BLOCKER、5 SHOULD_FIX、3 NICE_TO_HAVE）。复核时部分卡片仍是第二轮反向核验返修前的渲染：

- BLOCKER 速览 Bel-0 缺“自测”与 8B 条件：采纳，改“Belfort 自测：8卡跑8B模型密文解码每秒1.7词元，预览仅限测试数据”（40 字内保留第二轮反向核验要的预览限制）。
- BLOCKER crowd-noeval 译注②把“Until we do”扩到评测：采纳，改“在我们公布基准测试结果前，关于模型质量的说法应视为缺乏依据”。
- SHOULD_FIX 省流“现实系统”过宽：采纳，改“当今安全系统”（原帖 today’s security systems）；“只在规模足够大时更快”不采纳：第二轮反向核验 BLOCKER 正是要删去这一写法，条件由吠点①的 CIRG 脚注 3 交代。
- SHOULD_FIX Hetzner 非缓存：采纳。Claude 项目“所有者可关”：采纳。CIRG“此前已知最佳”：第二轮已改。crowd-trust 高亮难读：该图已撤下。
- NICE_TO_HAVE 封面竖版“格／密码”分列：不改（标题冻结后只为 BLOCKER 改封面；从右往左逐列读通顺）。CIRG 译注③“现有攻击”改“这项攻击”：采纳；④“2的1000次方次”保留（与正文一致）。吠点卡 Qwen3-0.6B 断行：该数字已在第二轮删去。

### 第三轮反向核验（短审，北京 12-01 约 23:25）

按收敛规则只为第二轮事实性 BLOCKER 的返修开，只审返修句与对应卡片、只报事实性 BLOCKER（报告 `barking-review/1130/reverse-report-3.md`）：**PASS，无 BLOCKER**。复核方另核对 Hetzner 非缓存价、Belfort 8 卡/8B/解码/预览限制、Claude 项目组织级关闭方法均有原文支持。反向核验累计三轮，未到上限。

### 视觉复核第二轮（北京 12-01 约 23:30，最后一轮）

报告 `barking-review/1130/visual-report-2.md`（1 BLOCKER、3 SHOULD_FIX、2 NICE_TO_HAVE）：

- BLOCKER 事件卡“理论上能更快解开”缺条件：采纳，正文与事件卡改“理论上可求解”，提速条件由吠点①交代。
- SHOULD_FIX 速览 Clairic 补“27B”：不采纳，40 字上限放不下；“Clairic”即 27B 版的产品名，9B 版另名 Clairic-flash，事实清单已注。
- SHOULD_FIX Claude 项目“所有者可关”：采纳，改“所有者可不开”（Keep disabled；“可保持关闭”超 40 字）。
- SHOULD_FIX 两张拼接底图的页脚“原图未改”：部分采纳，页脚由工具统一生成未改；图题改为“节选拼接”。
- NICE_TO_HAVE CIRG 译注④“2的1000次方次”：采纳，译注改“2¹⁰⁰⁰ 次量子运算”（正文仍写“2的1000次方”）。底图两侧边距：不改。

视觉复核已到两轮上限；返修只改措辞与图题，主执行方对照事实清单自查并重渲后逐张目视，不再送审。
