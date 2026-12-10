# 1209 期选题与取证说明

## 选题拍板（2026-12-11）

- **期号**：`1209`（仓库最新一期 `1208` + 1，目录 `docs/2612/1209`）。
- **主执行方**：Gemini（Antigravity）。
- **拍板方案**：Develata 拍板采用「稳健爆款组合」（3 条主帖 + 1 组速览）：
  - **A 组（主帖 1）**：Anthropic 49 万份 AI 访谈（《Your Thoughts on AI》）。一手入口：`https://www.anthropic.com/research/your-thoughts-on-ai`、`https://institute.anthropic.com/your-thoughts-on-ai/analysis/`、`https://institute.anthropic.com/your-thoughts-on-ai/about/`、`https://institute.anthropic.com/your-thoughts-on-ai/download/`。理由：受众面广、关乎普通人工作与经济体验，表面结论反常识（谈自己 76% 正面 vs 谈身边人 82% 负面），且分母错读（22,285 / 9,062 则叙述而非 49 万份、叙述数 ≠ 受访者数）与自愿样本/Claude 自动分类局限明确；HN 实时已升至首页 #28（62 分 / 61 评），零风控。
  - **B 组（主帖 2）**：Google Quantum AI 论文《Quantum attacks on elliptic curve cryptography within the block times of most cryptocurrencies》（arXiv 2612.13694）。一手入口：`https://arxiv.org/abs/2612.13694`、`https://arxiv.org/pdf/2612.13694v1`、`https://www.163.com/dy/article/LDR4AUPS0511ABV6.html`。理由：HN 174 分 / 191 评争议高，天然强标题（13 台联网量子机、约 21 秒恢复比特币私钥、并估算以太坊交易进行时的延迟代理概率），同时存在纯理论资源估算、v1 未同行评审、21 秒不含离线 pre-key 预计算、单机物理量子比特门槛未在摘要写明等极硬吠点。
  - **C 组（主帖 3）**：DeepMind × EMBL-EBI 发布 AlphaFold Kinome（1.5 亿项细胞信号/激酶预测）。一手入口：`https://deepmind.google/blog/alphafold-kinome-mapping-the-internal-wiring-of-the-cell/`、`https://alphafold.ebi.ac.uk/`、`https://www.embl.org/news/science-technology/alphafold-database-to-integrate-kinase-data/`。理由：HN 实时首页 #5（165 分 / 20 评）+ AIHOT 73，双端热度强于 Waymo，且“1.5 亿项预测 ≠ 1.5 亿项实验发现”“排名中位数 ≠ 准确率”“活酵母仅验证 Ark1 子集”是典型科研数字误读。
  - **D 组（速览）**：收入 Waymo × Swiss Re 2.2 亿英里责任险研究（与 AlphaFold Kinome 二选一后转速览）、Qwen-SVG（HN #4 402 分）、Google Gemini Transcribe 1（HN #2 65 分）、Google AI Ultra 开放 7 款第三方编码 Agent（HN 93 分/101 评）、Meta Universal Brain（HN #24 312 分）、Black Forest Labs 收购 mimic robotics、Pipedream 预防性撤销 Connect 客户端密钥与用户 API Key（1205 期事故实质跟进）、Google × Samsung 智能眼镜零售、Ai2 下一代 Olmo、Claude 直接编辑电子表格 Beta、OpenRouter Claude Skills 按需加载实测（阶段 ③ 选 5 条与 3 条主帖短题共 8 条上速览卡）。
    - 入选 5 条一手链接：D1 `https://waymo.com/blog/2026/12/swissre220milestudy/`；D2 `https://github.com/QwenLM/Qwen-SVG`；D5 `https://github.com/facebookresearch/universal-brain`；D4 `https://blog.google/innovation-and-ai/technology/developers-tools/google-ai-ultra-eligible-coding-agents/`；D7 `https://status.pipedream.com/incidents/b0z0nrj3gdk9`。
- **排除项与理由**：
  - OpenAI 暴力干预机制（加拿大校园枪击案诉状次日发布）：涉校园枪击与暴力诱导且诉状为原告单方指控，小红书/抖音风控高，本期不收。
  - 黄仁勋年薪降为 1 美元（英伟达 SEC 8-K / 10-Q）：偏公司治理与财经八卦，不符合本号核心科技调性，本期不收。
  - Theta（12-08 窗口前、仅热度续涨无新实验）、MiniMax M4（1203 期已收、权重仍未交付）、OpenAI Dots（无新热度/进展）、MAI Code 2.1（缺一手来源与原榜确认）：均跳过。
- **去重核验**：`barking dedup` 及往期 `docs/*/*/sources/fact-check.md` 专项 `rg` 均确认 3 条主帖与速览新条目未发过；Pipedream 1205 期速览已收初发，本次按实质新进展跟进标注。
- **工具环境**：派工前 `opencli doctor` 检查通过（`daemonRunning: true`、`extensionConnected: true`、`issues: []`）。

## 取证收卷记录（阶段 ① 出口，2026-12-11 02:06）

- **取证子代理模型家族**：A / B / C / D 四组均由 Antigravity `self` 子代理（**Gemini 家族**）并行完成。后续阶段 ③ 独立复核须选用异家族（`codex` 或 `claude`），并按 `templates/reverse-review.md` 第 2 条同时核对事实清单与存档。
- **交卷核对（`barking status docs/2612/1209`）**：
  - 派工单：✓ `.handoff/2026-12-09-1209-evidence.md`
  - 取证：✓ `evidence-a.md`、`evidence-b.md`、`evidence-c.md`、`evidence-d.md` 齐全
  - 存档索引：✓ `a-digest.md`、`b-digest.md`、`c-digest.md`、`d-digest.md` 齐全
  - 当场截图：A 组 6 张（`01`–`06`）、B 组 4 张（`13`–`16`）、C 组 5 张（`25`–`29`），共 15 张，均在规定上限内；D 组不截图。
- **待起草阶段重点核对的扫描勘误与亮点**：
  - **A 组**：软件开发在全集“上次用 AI / 最难忘时刻”占比达 31.3% / 33.4%；官方未披露自动打标所用 Claude 具体版本及人工抽检一致性/误差率；数据集仅托管在官网 `/download/`（CC BY 4.0），未上架 HF；日期窗口官方三处自相矛盾（Sep 29–Oct 6 vs Oct 7 vs October）。
  - **B 组**：21 页正文同样未写单机物理量子比特数，仅给 1,457 逻辑比特，须引用前作 `arXiv:2603.28846`（单机 `<50 万` 物理比特 @ $10^{-3}$ 物理错误率，对比 Willow 105 物理比特）；ETH 12s 出块 on-spend 概率是 **0.0% → 9.8%**（非 96%）；第 3 作者 Martin Ekerå 属 KTH / 瑞典军方 NCSA，非 Google；已存档新智元 12-11 01:27 夸大标题。
  - **C 组**：DeepMind 博客写“top 12 on average”，但预印本 Table 1 实为**中位 MTKR = 12.0、平均 ATKR = 56.40、Accuracy@10 = 47.00%**；154,683,151 项**仅限 Ser/Thr 激酶（不含 Tyr）**；酵母中位第 4 主因候选池更小（109 vs 372，人类降采样到 109 预期中位 4.3）；AlphaFold Kinome 数据为特例 **CC BY-NC 4.0（禁商用）**，完整代码与权重尚未开源。
  - **D 组**：D6 BFL 博客未提“九位数/欧洲最大/BMW 99%”（GlobeNewswire 403 失败，若入速览不得引这三项）；D11 OpenRouter 原文实际给了准确率对比（42/45 vs 45/45）且 91–94% 仅限 `release-notes` 单项任务。
- **收尾待删除的废弃文件（子代理按规程未删，阶段 ④ 统一清理）**：
  - `docs/2612/1209/sources/c-reddit-singularity.json`
  - `docs/2612/1209/sources/c-reddit-accelerate.json`
  - `docs/2612/1209/sources/c-media-thedefiant.html`
  - `docs/2612/1209/sources/c-media-thedefiant.headers`
  - `docs/2612/1209/sources/d-d6-globenewswire-ua.html`

## 阶段 ② 验收与起草记录（2026-12-11）

- **取证验收（按 `harness.md` 4.5）**：
  - `git status` 已查：仅 `.handoff/README.md`、`.handoff/2026-12-09-1209-evidence.md` 与 `docs/2612/1209/`，无跨期污染。
  - 当场截图 15 张已拼 `barking sheet` 联系表目视验收，全部清晰完整、无抓取者账号信息，且每组张数均 ≤ 6 张。
  - 高风险事实均已对照 `sources/` 一手原文 `rg` 逐字核实（含 A 组 490,074 / 187,098 / 22,285 / 9,062 / Software development 31.3% & 33.4% / 未披露 Claude 版本与误差率；B 组 13/37 台、21s、61.4%→96.6%、ETH 0%→9.8%、334s/629 WPAs、1,457 逻辑比特、前作 `<50万` 物理比特、Willow 105 比特、新智元标题；C 组 Table 1 MTKR 12.0 / ATKR 56.40 / Acc@10 47.00%、Table 2 154,683,151、Ark1 16 位点、CC BY-NC 4.0、代码权重未开源、不含酪氨酸激酶；D 组 D1–D11 一手文本与 JSON）。
- **起草产出**：
  - `doc_1209_publish.txt`：标题 20/20 字，全文 943/1000 字（余量 57 字），已做“核验流程”第 4 步四类易错点自查，正文部分 `barking lint` 零错误零警告。
  - `sources/titles.md`：7 个候选（覆盖动作画面、反常数字、当事人反差、切身相关与陈述/对峙/问句+纠正；含 4 个“说法 + 实际”），初选 #1「49万人谈AI，全从Claude弹窗找来」，另两个最佳候选为 #2「网传76%说AI改善经济，仅2.2万例」、#3「49万人AI访谈，三成聊天都在说写代码」。
  - `sources/fact-check.md`：全部主帖与 D 组速览候选均已逐条建表核验。
  - `images/README.md`：已列正式配图规划、15 张当场截图验收表与阶段 ③ 后补截图候选清单。
- **留给阶段 ③（复核与成图）的待办**：
  1. 并行跑读者稿检查（`--style`）与第一轮反向核验（`--reverse`，必须选异家族 `codex` 或 `claude`，并同时核对 `fact-check.md` 与 `sources/` 存档），同步起草 `images/cards.toml`（速览卡建议主帖 3 条短题 + D1 / D2 / D5 / D4 / D7 共 8 条）与抽封面签。
  2. 标题与正文冻结后：生成 3:4 封面候选并验收、`sources/shot-list.md` 后补截图（至少 `a-limitations-raw.png`、`c-license-raw.png`）、`barking card docs/2612/1209` 渲染卡片。
  3. 出图后跑第二轮视觉复核（`--visual`）+ 卡片事实短审，并确保 `barking lint docs/2612/1209` 0 错误。
  4. 收尾（阶段 ④）统一清理上方 5 个废弃抓取文件。
