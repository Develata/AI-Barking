# 1209 期事实清单与核验记录

> 期次：`docs/2612/1209`｜主执行方：Gemini（Antigravity）｜取证子代理：Gemini（A/B/C/D 四组）｜起草核验日期：2026-12-11（北京时间，UTC+8）。
> 说明：凡进入 `doc_1209_publish.txt` 与速览卡的事实均须对照 `sources/` 一手存档核实；阶段 ③ 选用异家族复核方 `codex`（GPT 家族）按 `templates/reverse-review.md` 第 2 条同时核对本清单与存档。

## 一、主帖 1：Anthropic 49 万份 AI 访谈（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12 月 11 日（报告署期 10 日）Anthropic 公布 490,074 份（约 49 万份）AI 访谈分析，并公开获授权的 187,098 份（约 18.7 万份）对话原文 | L1 | ✅ | `a-analysis.txt` L14,L18,L240、`a-x-exag-harshit.json` | 报告页标 Dec 10, 2026；官方社媒公告为 UTC `2026-12-10 17:25:23`（北京时间 `2026-12-11 01:25`）；致谢句写 `We thank the 490,074 people`。日期窗口官方存在 1 天内部差异（`/analysis/` 写 Sep 29–Oct 6，`/about/` 与 `/download/` 写 Sep 29–Oct 7） |
| 受访者自述自身经济变化的 22,285 则事例 76% 偏正面（24% 负面），谈身边人经济状况的 9,062 则事例 82% 偏负面（18% 正面） | L1 | ✅ | `a-analysis.txt` L132–140、`01-fig6-economic-effects.png` | Figure 6 题为 “People reported”，分母为 anecdotes（事例），不是独立受访者数；原文未公布去重访谈数，已删去事例除以访谈数的比例推算 |
| 官网可直接在线翻看原文；若要下载数据（CC BY 4.0），须同意不尝试识别或联系受访者 | L1 | ✅ | `a-download.txt` L14–25、L1145–1147（https://institute.anthropic.com/your-thoughts-on-ai/download/） | 原文：“By downloading the data, you agree not to try to identify or contact anyone in it.” 已区分在线浏览与下载约定，并删去未单独核验的“免注册” |
| 网传 49 万人里 76% 说 AI 改善经济（待纠正说法，正文同时给出原表按事例计的纠正） | L6 | ⚠️ | `a-x-exag-harshit.json`、`a-x-exag-alexmichael.json`、`06-x-exag-harshit.png` | 引文已核：`@Harshit_io777`（北京时间 12-11 01:47）紧接“interviewed nearly half a million people”写“76% of people said AI had improved their own economic situation”；其分母把事例混同为 49 万人总体不成立，正文隐去平台名写“网传”并当句纠正 |
| 受访者来自 180 国，全为 Claude 与 Claude Code 平台自愿参加的用户，并非公众代表性样本 | L1 | ✅ | `a-analysis.txt` L16,L48、`a-about.txt` L30,L234（https://institute.anthropic.com/your-thoughts-on-ai/about/） | 第二轮反向核验指出官方招募公告另提供 “Participate here” 直达入口，未披露各入口比例，故已将标题与正文中的“全从弹窗找来”修正为“全来自 Claude/Claude Code 平台自愿用户” |
| 两道核心问题各有超三成访谈被 Claude 标为“软件开发” | L1 | ✅ | `a-about.txt` L97,L99,L240 | 全集 490,074 份中“上次用 AI 做什么”31.3%（公开集 34.0%）、“最难忘时刻”33.4%（公开集 36.2%）被 Claude 打标为 Software development |
| 分类与标签来自 Claude，官方仅抽检其中一小部分并承认并不完美（数字可能有噪声），未公布模型版本与误差率 | L1 | ✅ | `a-about.txt` L30,L240；全文 `rg` 核对 `a-about.txt`、`a-pdf.txt` | 原文：“Our categories and tags come from Claude. Although we spot-checked a small subset of them, they are imperfect. As such, there is likely some noise in the numbers we report.” |

## 二、主帖 2：谷歌量子 AI 21 秒破比特币私钥估算（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12 月 9 日谷歌量子 AI 与瑞典学者发未评审预印本（arXiv:2612.13694v1），估算预先准备好的 13 台量子联网或 37 台常规联网快时钟超导机，在转账公钥露面后做 1 次 WPA（约 21 秒）可算出比特币私钥 | L1 | ✅ | `b-arxiv-abs.txt`、`b-arxiv-pdf.txt` L30–32,L376–387（https://arxiv.org/abs/2612.13694） | 提交时刻 `Tue, 8 Dec 2026 18:59:23 UTC` = 北京时间 2026-12-09 02:59:23，PDF 扉页标 Dec 9, 2026；5 位作者中 4 位属 Google Quantum AI，第 3 作者 Martin Ekerå 属 KTH 与瑞典武装部队 NCSA（公开正文写“瑞典学者”，不写外国军方机构名） |
| 较同团队单机旧案（292 秒），比特币模型估算上链前算出私钥的概率由 61.4% 升至 96.6%；以太坊以 2025-11-01 至 2026-10-31（缺 2025-12-02）最终上链样本交易中延迟 ≥21 秒的占比近似估算，由 0% 升至 9.8% | L1 | ✅ | `b-arxiv-pdf.txt` L274–279,L383–393、`14-pdf-table1-probs.png` | 比特币用 600s 出块泊松模型估算；以太坊 12s slot 场景限定为公钥尚未上链的交易，按样本延迟占比近似为 9.8% |
| 论文仅给理论估算、无实验或硬件；Bitcoin Security Consortium 称目前尚无已知达标机器；论文称长期需抗量子签名升级 | L1 / L3 | ✅ | `b-arxiv-pdf.txt` p.5、`b-x-btcconsortium.json` | Bitcoin Security Consortium（北京时间 2026-12-09 19:09）原句：“no new machine or experiment… Not even one such machine is known to exist today”；已署主体并保留“尚无已知”，长期判断归给论文 |
| 新智元标题摘句称“只要21秒，即可破解比特币和以太坊”，导语写成“他们破解了”（待纠正说法，正文当句纠正） | L5 | ⚠️ | `b-163-ldr4aups.txt` L251,L281、`16-exaggerated-163-xzy.png`（https://www.163.com/dy/article/LDR4AUPS0511ABV6.html） | 引文已核：网易号“新智元”北京时间 2026-12-11 01:27:52 完整标题为 `谷歌团队发布硬核论文：只要21秒，即可破解比特币和以太坊！`，导语写“他们破解了比特币和以太坊共同依赖的私钥，只需要短短21秒！”；把理论估算写成已破解不成立，正文当句纠正 |
| 21 秒仅算公钥露面后的在线 1 次 WPA，不含离线预准备（37 台方案估算每台预计算约 334 秒） | L1 | ✅ | `b-arxiv-pdf.txt` L181,L217–224,L386,L1070、`13-pdf-fig1-timeline.png` | 37 台方案每台需 16 次 pre-key WPA（估算约 334s，全机群 629 WPAs）；13 台方案需 3 轮跨机克隆 + 17 次 pre-key WPA |
| 所用计算电路算到 1,457 个逻辑比特，未换算物理比特；13 台方案依赖论文自认“尚未解决”的超导量子网络难题 | L1 | ✅ | `b-arxiv-pdf.txt` L165–167,L385,L1137 | 已删去跨论文并列前作 50 万物理比特与 Willow 105 比特；原文 L1137：“Quantum networking remains an unresolved technological challenge [85], especially for superconducting qubit architectures.” |

## 三、主帖 3：DeepMind AlphaFold Kinome（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12 月 10 日 DeepMind 与欧洲生物信息研究所（EMBL-EBI）发 AlphaFold Kinome，公开人类等 6 物种 1.547 亿（154,683,151）条丝/苏氨酸激酶—位点配对预测 | L1 | ✅ | `c-deepmind-blog.txt` L487、`c-preprint.txt` L618,L1432,L2024–2026、`28-preprint-table2-six-species.png` | 官方博文与 EMBL 发布页均标 2026-12-10；覆盖人、小鼠、果蝇、线虫、酿酒酵母、裂殖酵母 6 物种、548,045 位点、1,303 激酶 |
| 裂殖酵母实验支持 16 个 Ark1 相关位点（14 个蛋白，11 个新关联、5 个已知） | L1 | ✅ | `c-preprint.txt` L441–444,L1662–1663、`29-preprint-fig3-yeast-ark1.png` | 全部新湿实验仅在单细胞裂殖酵母测 1 个激酶（Ark1），同步化磷酸化组时间序列为 n=1，模型在其中 8 个把 Ark1 排第一 |
| 可免费在线查，其余 AlphaFold 数据采用 CC BY 4.0，但 AlphaFold Kinome 数据单独采用 CC BY-NC 4.0（禁止商用），且科研预测不能作为用药依据 | L1 | ✅ | `c-af-ebi.txt` L98,L112、`c-af-ebi-download.txt` L78,L127（https://alphafold.ebi.ac.uk/） | 已区分其余 AlphaFold 数据（CC BY 4.0）与 Kinome 数据（CC BY-NC 4.0），以及代码权重状态 |
| DeepMind 博客图注写 372 候选平均前 12；预印本表 1 测 617 个人类留出丝/苏氨酸位点（935 对已验证激酶-位点关系），AFK 中位（MTKR）12.0、平均（ATKR）56.40、前 10 命中（Accuracy@10）47.00% | L1 | ✅ | `c-deepmind-blog.txt` L542、`c-preprint.txt` L857–860,L905–918、`25-preprint-table1-benchmark.png` | 博客图注写“top 12 out of 372 candidates on average”；预印本表 1（n=617 留出人类位点、935 对已验证关系、K=372 候选激酶）：MTKR 12.0、ATKR 56.40、Accuracy@10 47.00% |
| 完整代码与模型权重拟待同行评审发表后公开；全库不含酪氨酸激酶预测 | L1 | ✅ | `c-preprint.txt` L831,L2029–2031 | 原文 L2031：“Complete methodological details, along with code and model weights, will be made available upon final peer-reviewed publication.”；L831：“tyrosine kinase predictions were not evaluated or released here” |

## 速览

> 以下 5 条与 3 条主帖短题共同组成 `images/publish/02-roundup.png`（共 8 条），表中“文中事实”列与 `images/cards.toml` 逐字一致。

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 瑞再研Waymo五地2.2亿英里全自动驾驶：责任险索赔率远低于同邮编人类基线 | L3 | ✅ | `d-d1-waymo.txt` L65,L73,L119、`d-d1-swissre.txt` L494,L502（https://waymo.com/blog/2026/12/swissre220milestudy/） | 2019–2026-03 美国 5 都会区 2.207 亿英里全自动驾驶（城市地面道路，人类基线含高速）；第三方责任险财损索赔率 -93.7%、人伤 -95.2%；按瑞再独立研究记 L3 |
| 通义发 Qwen-SVG 技术报告，仓库目前未见实现代码、模型权重或许可证 | L1 | ✅ | `d-d2-qwen-svg-readme.txt`、`d-d2-qwen-svg-api.json` L91、`d-d2-qwen-svg-releases.json`（https://github.com/QwenLM/Qwen-SVG） | 仓库含技术报告与两份 README，API 显示 `license: null`、`releases: []`，无实现代码与权重 |
| Meta 发脑信号模型：代码 MIT、权重非商用，Large 版未发 | L1 | ✅ | `d-d5-universal-brain-readme.txt` L32,L43–45,L170、`d-d5-universal-brain-hf.txt`（https://github.com/facebookresearch/universal-brain） | 代码 MIT、已公开 v0.1 权重 CC BY-NC 4.0（仅用部分数据），NeuralBench 夺冠的 Large 版未发布；不适用于临床诊断 |
| 谷歌30天试点：合资格个人 Ultra 个人项目可接7款编码工具，公告未给配额 | L1 | ✅ | `d-d4-ultra-agents.txt` L699–733（https://blog.google/innovation-and-ai/technology/developers-tools/google-ai-ultra-eligible-coding-agents/） | 截至 2027/1/9；限合资格地区经年龄验证年满 18 岁个人账号及个人项目（含合资格家庭管理员，不含共享家庭成员、企业/教育/Pro，工作或商业代码走付费 API Key）；公告未给具体月配额 |
| Pipedream 撤 Connect 客户端与用户密钥，称未见这两类被攻陷 | L1 | ✅ | `d-d7-pipedream.txt` L13–23,L29,L115（https://status.pipedream.com/incidents/b0z0nrj3gdk9） | 1205 期事故跟进；北京时间 12-11 00:51 更新，Pipedream 预防性撤销 Connect 客户端密钥与 Pipedream 用户 API 密钥并称尚无这两类被攻陷证据（另记此前有工作区静态 API Key 被盗），Connect 预计北京时间 12-12 09:00 恢复 |

## 五、独立复核记录

### 1. 读者稿检查（`sources/style-review.md`）

- 复核方：Codex（GPT 家族，`gpt-6.2-sol`，medium，无工具只读）；报告已存 `sources/style-review.md` 并补“采纳”节。
- 主要采纳：删去事例除以访谈数的 4.5%；补清 Claude 自动分类口径、在线翻看 vs 下载约定、对比基线、617 留出人类位点测试口径与可免费在线查，改写模板化 `对你` 句。

### 2. 第一轮反向核验（正文 + 事实清单 + 存档核对）

- 复核方：Codex（GPT 家族，`gpt-6.2-sol`，medium，只读 + 联网）；报告路径：`$TMPDIR/barking-review/1209/reverse-report.md`。
- **4 项 BLOCKER（全部采纳并返修）**：① 比特币 21 秒预准备条件与以太坊 9.8% 代理口径；② 删去“连1台都没造出来 / 无需应急”绝对化并署 Bitcoin Security Consortium“尚无已知”；③ 删去 22,285 ÷ 490,074 = 4.5% 混用分母；④ 删去跨论文并列前作 50 万物理比特与 Willow 105 比特。
- **全部 SHOULD_FIX（均采纳）**：区分分析 49 万与公开 18.7 万、区分署期与官宣日、区分在线看与下载协议、L6/L5 待纠正说法标 ⚠️、DeepMind 区分 617 人类留出位点测试/裂殖酵母 16 位点/数据非商用与代码权重未公开、速览 5 条重写并入“速览”节。

### 3. 视觉复核与第二轮反向核验（卡片渲染后）

- **视觉复核**：Codex（GPT 家族，`gpt-6.2-sol`，medium，只读 + 21 张附图）；报告路径：`$TMPDIR/barking-review/1209/visual-report.md`。
- **第二轮反向核验**：Codex（GPT 家族，`gpt-6.2-sol`，medium，只读 + 联网）；报告路径：`$TMPDIR/barking-review/1209/reverse-report-2.md`。
- **全部 BLOCKER（视觉 3 项 + 反向 2 项，均已采纳并返修）**：
  1. **Anthropic“全从弹窗找来”事实性 BLOCKER（反向 #1）**：采纳。核对 Anthropic 原招募公告确有 “Participate here” 直达入口且未披露各入口比例，故将主标题与封面主标题改为「49万人谈AI，全来自Claude平台」（以选中 A 组修正版为底仅替换标题文字，不重抽不重写画面），正文省流、事件卡、吠点卡与事实清单同步去掉“全从弹窗找来”。
  2. **量子主帖短标题缺“估算”与预准备条件（视觉 #1 / 反向 #2）**：采纳。三处短标题统一改为「估算预准备后在线约21秒算比特币私钥」；正文与事件卡写明“快时钟超导机”“约21秒”。
  3. **省流卡第 3 条末尾带吠点对照（视觉 #2 / 反向 SHOULD_FIX #4）**：采纳。从正文省流与 `01-tldr.png` 删去“平均排56非前12”，排名对照仅留 `12-bark-3.png`。
  4. **量子表 I 批注②高亮与译注缺 `≥ 21 s` 及样本日期（视觉 #3）**：采纳。高亮延伸至完整句末（含 `≥ 21 s`、2025-11-01 至 2026-10-31、缺 12-02），译注明写以最终上链交易为分母。
- **主要 SHOULD_FIX（均已采纳）**：
  - `05-a-fig6.png` 译注补“身边人经济状况”；`10-b-exag-xzy.png` 标题去掉“夸大”改为“新智元报道 · 标题与导语”，译注改为“标题摘句”；`13-c-table1.png` 拆为两条批注（表注 617 位点/935 对关系 + 上表 AFK 行 `rects`），来源改为 `storage.googleapis.com`；`14-c-license.png` 高亮向前扩至句首并补“其余 AlphaFold 数据采用 CC BY 4.0”。
  - 正文与卡片补“受访者自述”“两题各超三成被 Claude 标为‘软件开发’”“比特币模型估算上链前算私钥率”“论文称长期需抗量子升级”“电路算到 1,457 逻辑比特”“37 台估算每台预计算约 334 秒”“激酶配对预测”“裂殖酵母”“全库不含酪氨酸激酶预测”。
  - 速览 D1 标 L3 并补“五地”“全自动驾驶”；D4 补“个人项目”“公告未给配额”；D7 补“Connect 客户端与用户密钥，称未见这两类被攻陷”。
  - `sources/README.md` 补全 A/B/C 三条主帖一手链接并删去“首次覆盖以太坊”；`sources/fact-check.md` 补全批注事实入口并去掉无法独立复得的 `14:00:00Z` 精确秒级时间。
- **平台风控项（留待 Develata 确认）**：主帖 2 第 3 作者 Martin Ekerå 在论文扉页另署 `Swedish NCSA, Swedish Armed Forces`；公开正文与全部卡片均只写“瑞典学者”，不含外国军方机构名，且批注底图 `b-table1-raw.png` 仅截表 I，不带扉页署名。
