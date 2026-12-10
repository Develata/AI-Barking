# B 组取证清单：Google Quantum AI 量子破比特币私钥论文（arXiv:2612.13694）

> 期次：`docs/2612/1209/`｜取证日期：2026-12-11（北京时间，UTC+8）｜所有时间均已换算为北京时间并保留原时区。

## 事实核验表

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| B1：arXiv 元数据、作者单位、提交时刻与版本状态（v1、未同行评审、作者全部单位） | L1 | https://arxiv.org/abs/2612.13694 | `[v1] Tue, 8 Dec 2026 18:59:23 UTC (54 KB)`；`Comments: 21 pages, 4 figures, 2 tables`；PDF 扉页：`Tanuj Khattar,1,∗ Adam Zalcman,1 Martin Ekerå,2,3 Ryan Babbush,1 and Craig Gidney1,†` / `1 Google Quantum AI, Santa Barbara, CA 93111, United States` / `2 KTH Royal Institute of Technology, SE-100 44 Stockholm, Sweden` / `3 Swedish NCSA, Swedish Armed Forces, SE-107 85 Stockholm, Sweden` / `(Dated: December 9, 2026)` | 后补 | 提交时刻：北京时间 2026-12-09 02:59:23（原时区 `Tue, 8 Dec 2026 18:59:23 UTC`）；目前仅 `v1` 预印本，无期刊发表/同行评审记录；存档：`b-arxiv-abs.txt`、`b-arxiv-pdf.pdf`、`b-arxiv-pdf.txt` | 已找到 |
| B2a：核心数字——13 台量子联网 / 37 台经典联网可将 secp256k1 私钥恢复时间压到 ~21 秒 | L1 | https://arxiv.org/pdf/2612.13694 | `We estimate that at most 13 quantumly networked machines or at most 37 classically networked machines are sufficient to cut the private-key recovery time down to ∼ 21 seconds on a fast-clock superconducting architecture for the secp256k1 elliptic curve group used by major cryptocurrencies.`；Table II：`Machines: Single machine 1 / Independent priming 37 / Cloned priming 13`；`Post-key WPAs / machine: 13 / 1 / 1`；`WPAs (fleet total): 29 / 629 / ≤ 41` | `13-pdf-fig1-timeline.png`（官方图表）、`15-pdf-table2-strategies.png`（官方图表） | 仅指 primed 完成后的 post-key 阶段（单次 WPA，$m=256, w=16$，采用 Häner et al. [14] 电路约 $1.40 \times 10^6$ Toffoli 门 × 15 µs/Toffoli ≈ 21 s），恢复成功率 $\ge 99\%$；另正文 II.C 提到 AI 辅助初步估算若用正弦类顶层分布经典联网或可降至 19 台，但作者因未手工验证且无完全可信估算框架而保守报告 37 台 | 已找到 |
| B2b：各币种 on-spend 攻击成功率（BTC ~61%→~96%，ETH 首次纳入射程及具体数值、基线前作） | L1 | https://arxiv.org/pdf/2612.13694 | `Bitcoin (BTC) | 600 | 61.4% | 96.6%`；`Bitcoin Cash (BCH) | 600 | 61.4% | 96.6%`；`Litecoin (LTC) | 150 | 14.2% | 87.0%`；`Zcash (ZEC, transparent) | 75 | 2.0% | 75.7%`；`Dogecoin (DOGE) | 60 | 0.8% | 70.6%`；`Ethereum (ETH) | 12 | 0.0% | 9.8%`；Table I 脚注：`Prior Work : a single primed machine performs 14 WPAs post-key (t = 292 s) [4]. This Work : 1 WPA post-key (t = 21 s), achieved by either cloned priming (with n = 13 machines) or independent priming (with n = 37 machines).` | `14-pdf-table1-probs.png`（官方图表） | 基线“Prior Work”为同团队前作 Babbush et al. [4]（`PRX Quantum 7, 031001 (2026)`, `arXiv:2603.28846`）单机 14 WPAs（292 s）；PoW 币按泊松过程 $P=e^{-t/T}$ 估算；ETH（12 s slot）按 Mempool Dumpster [69] 2025-11-01 至 2026-10-31（缺 2025-12-02）最终上链且延迟 $\ge 21\text{ s}$ 的交易占比近似为 9.8% | 已找到 |
| B3a：单机逻辑量子比特、时钟参数与隐藏的 pre-key / 量子联网成本 | L1 | https://arxiv.org/pdf/2612.13694 | `We assume a fast-clock superconducting architecture (1 µs surface code cycle time, 10 µs reaction time, 15 µs per Toffoli) and the windowed point-addition circuit of Häner et al. [14] (CPA ≈ 1.20 × 10^6 Toffolis, CWPA ≈ 1.40 × 10^6 Toffolis at 1457 logical qubits, or ∼ 21 s per WPA).`；Section V：`Quantum networking remains an unresolved technological challenge [85], especially for superconducting qubit architectures.` | `13-pdf-fig1-timeline.png`（官方图表）、`14-pdf-table1-probs.png`（官方图表）、`15-pdf-table2-strategies.png`（官方图表） | 本论文全文**未给出单机物理量子比特数和物理门错误率**；单机需 1,457 逻辑量子比特；37 台经典联网每台先做 16 次 pre-key WPA（约 334 s，全机群 592 次 pre-key + 37 次 post-key = 629 WPAs）+ 38 维格 LLL 约化；13 台量子联网需先跨机做 3 轮树状克隆（11 次裸点加，每步 5 次 256 比特 transversal CNOT）+ 17 次 pre-key WPA（每台 1–2 次）；复用 primed 状态须长期维持量子相干性 | 已找到 |
| B3b：单机物理量子比特数、物理门错误率基线及与当前真实超导芯片（Google Willow）的数量级差距 | L1 | https://arxiv.org/abs/2603.28846 ；https://blog.google/technology/research/google-willow-quantum-chip/ | Babbush et al. [4] 摘要：`On superconducting architectures with 1e-3 physical error rates and planar connectivity, those circuits can execute in minutes using fewer than half a million physical qubits.`；Google Willow 官方博客（2024-12-09）：`With 105 qubits, Willow now has best-in-class performance across the two system benchmarks discussed above: quantum error correction and random circuit sampling.` / `scaling up from a grid of 3x3 encoded qubits, to a grid of 5x5, to a grid of 7x7 — and each time, using our latest advances in quantum error correction, we were able to cut the error rate in half.` | 后补 | 前作 Babbush et al. [4]（2026-03-30 v1 / 2026-04-15 v2）估算：在 $10^{-3}$ 物理错误率与平面连接下，单台快时钟超导机需**少于 50 万个物理量子比特**（配 <1200 或 <1450 逻辑比特）；13–37 台机群合计需数百万至近两千万物理量子比特。对比当前真实超导芯片 Google Willow（2024-12-09 发布，官方未给时刻）共 **105 个物理量子比特**（刚演示出低于阈值的单个 7×7 表面码逻辑比特），单机差约 3–4 个数量级，机群差约 4–5 个数量级；存档：`b-babbush-2026-abs.txt`、`b-willow-blog.txt` | 已找到 |
| B4：on-spend 攻击前提、未暴露公钥地址是否安全及对以太坊/TLS/IoT 的含义 | L1 | https://arxiv.org/pdf/2612.13694 | `This further increases the urgency of the migration to post-quantum cryptography, because Bitcoin users cannot thwart on-spend attacks by avoiding at-rest exposure of their public keys.`；`In Ethereum, the public key associated with an account is recorded onchain in the first outgoing transaction, so at-rest exposure is essentially unavoidable [4].`；`The two parallelization strategies above could be used to directly attack low-fee Ethereum transactions that skip two or more slots, transactions submitted during mempool congestion and transactions censored under regulatory sanctions [42].`；`In particular, fast transaction processing, single-use accounts and hashing public keys at rest cannot substitute for post-quantum digital signatures.` | 后补 | 仅在目标发起交易、公钥暴露进 mempool 到被打包确认的窗口内（on-spend）触发；未发起过转出、仅静态持币且地址隐藏公钥哈希的比特币地址不会在静态时触发 on-spend，但一旦花出就会暴露公钥；对以太坊，首笔转出后公钥永久上链（静态暴露），12 秒 slot 内直接 on-spend 只针对跳过 $\ge 2$ slot 的低费/拥堵/受审查交易，高费交易须叠加 DoS 或恶意验证者/MEV 延迟；论文还指出同样思路适用于 TLS 1.3 ECDHE（Curve25519）与无人机远程识别协议 DRIP（Ed25519） | 已找到 |
| B5a：行业组织与社区热度（HN 50821821、Bitcoin Security Consortium 公开声明） | L3 / L6 | https://news.ycombinator.com/item?id=50821821 ；https://x.com/BTCconsortium/status/2130620752671949267 | Bitcoin Security Consortium（L3 行业组织，2026-12-09 19:09:07 北京时间 / `Wed Dec 09 11:09:07 +0000 2026`）：`The paper is a theoretical resource estimate that includes no new machine or experiment, and nothing changes for Bitcoin today.` / `Not even one such machine is known to exist today, and most expert estimates do not expect one before the 2030s.` | 后补 | HN 50821821（2026-12-09 20:34 北京时间发帖）：截至 2026-12-11 01:59 北京时间 **174 分 / 192 评**；Bitcoin Security Consortium X 帖截至 2026-12-11 02:02 北京时间：148,626 浏览 / 924 赞 / 158 转 / 55 评；Reddit 搜索因登录墙失败（见抓捕日志）；存档：`b-hn-50821821.txt`、`b-heat.json`、`b-x-btcconsortium.json` | 已找到 |
| B5b：中英文媒体夸大说法实例 | L4 / L5 | https://www.163.com/dy/article/LDR4AUPS0511ABV6.html ；https://www.163.com/dy/article/LDQEN7RV0511BLFD.html ；https://decrypt.co/384889/google-13-quantum-computers-crack-bitcoin-21-seconds | 网易号“新智元”（2026-12-11 01:27:52 北京时间）标题：`谷歌团队发布硬核论文：只要21秒，即可破解比特币和以太坊！`；正文：`在这篇论文中，他们破解了比特币和以太坊共同依赖的私钥，只需要短短21秒！` / `这项突破仅靠少量计算机互联就能跑通，根本不需要庞大的「量子网络」。`；网易号“cnBeta.COM”（2026-12-10 19:10:06 北京时间）编译 Decrypt 时砍掉标题后半句，写成：`Google称13台量子计算机可在21秒内破解一个比特币密钥` | `16-exaggerated-163-xzy.png`（易删改） | 新智元将纯理论资源估算直接写成已完成的过去式破解，且把论文“量子联网仍是未解决难题”写反成“根本不需要庞大的量子网络”；cnBeta 编译 Decrypt（原标题 `...—But There's a Big If`）时删去限定语；详见下文“夸大说法实例” | 已找到 |

---

## 可能的吠点

1. **纯理论估算写成“已破解”，实际硬件连 1 台都不存在**
   - **说法**：新智元等自媒体称“只要21秒，即可破解比特币和以太坊”“在这篇论文中，他们破解了比特币和以太坊共同依赖的私钥，只需要短短21秒！”（`b-163-ldr4aups.txt`）。
   - **证据**：论文为纯理论算法与资源估算预印本（`arXiv:2612.13694v1`，2026-12-09 北京时间，未同行评审），无任何实验、无硬件原型；单台机器就需要 **1,457 个容错逻辑量子比特**（`b-arxiv-pdf.txt` Table I 脚注），按同团队前作 Babbush et al. [4]（`arXiv:2603.28846`）估算，在 $10^{-3}$ 物理错误率与平面连接下，单台快时钟超导机需 **接近 50 万个物理量子比特**，13–37 台合计需数百万至近两千万物理量子比特；而 Google 当前最先进的超导芯片 Willow（2024-12-09 发布）仅有 **105 个物理量子比特**（单机差 3–4 个数量级，机群差 4–5 个数量级）。

2. **“13 台”靠尚未存在的超导量子网络，“不要量子网络”则要 37 台且全机群算力暴涨 15 倍以上**
   - **说法**：部分报道只提“13 台机器 21 秒”，新智元甚至写反称“仅靠少量计算机互联就能跑通，根本不需要庞大的「量子网络」”（`b-163-ldr4aups.txt`）。
   - **证据**：论文 Section V 明确承认 `Quantum networking remains an unresolved technological challenge [85], especially for superconducting qubit architectures.`（量子联网仍是未解决的技术难题，尤其对超导架构）；若不用量子网络，改用经典网络（Independent priming），机器数从 **13 台暴增至 37 台**（2.8 倍），全机群总窗口点加数从 **$\le 41$ WPA 等效暴增至 629 WPAs**（超过 15 倍，`b-arxiv-pdf.txt` Table II）。

3. **“21 秒”只算 post-key 在线阶段，隐藏了数百秒的 pre-key 离线预计算与长期相干维持前提**
   - **说法**：标题党只写“21 秒破解比特币私钥”。
   - **证据**：21 秒仅是公钥进入 mempool 后的 post-key 阶段（1 次 WPA，~21 s）；在此之前，经典联网方案（37 台）每台必须先完成 **16 次 pre-key WPA**（单机约 **334 秒**，全机群 592 次 pre-key WPA + 38 维格 LLL 约化），量子联网方案（13 台）也须先完成 3 轮跨机树状克隆（11 次裸点加）与 17 次 pre-key WPA（每台 1–2 次）；且论文关于“预计算可复用以摊销成本”的前提是 **primed 量子态能一直维持相干性**（`for as long as coherence can be maintained`，`b-arxiv-pdf.txt` 第 5、8 页）。

4. **把以太坊 9.8% 渲染成“全面崩溃 / 同样 21 秒破解”**
   - **说法**：新智元称“只要21秒，即可破解比特币和以太坊！”“21秒极速破译，主流加密防线全面崩溃”（`b-163-ldr4aups.txt`）。
   - **证据**：论文 Table I 明确显示，以太坊平均 slot 为 **12 秒**（短于 21 秒），其 on-spend 成功率不是比特币的 96.6%，而是 **9.8%**（按 2025-11-01 至 2026-10-31 Mempool Dumpster 数据中上链延迟 $\ge 21\text{ s}$ 的交易占比近似），直接攻击只适用于跳过 $\ge 2$ 个 slot 的低费/拥堵/受审查交易；高费交易须叠加 DoS 或恶意验证者/MEV 延迟打包；论文同时指出以太坊真正的量子大头其实是“首笔转出即公钥永久上链”的静态暴露（at-rest exposure），而非 on-spend（`b-arxiv-pdf.txt` 第 5、7 页）。

5. **社区高赞专业质疑（L6，仅作线索）**
   - **HN 顶楼高赞评论**（`tristanj`，https://news.ycombinator.com/item?id=50829067 ，HN 不公开单条评论得分，位列首条）：指出该攻击需要 13 台各含 1,450 逻辑量子比特的尚不存在的机器，而目前公开报道的最大逻辑量子比特数仅数十个级别；回复 `ion_trapper`（https://news.ycombinator.com/item?id=50829608 ）进一步提醒，量子行业常把未充分纠错的“逻辑量子比特”当宣传口径，与论文所需的容错逻辑量子比特不可混为一谈。
   - **HN 硬件物理瓶颈质疑**（`AlanYx`，https://news.ycombinator.com/item?id=50829186 及 https://news.ycombinator.com/item?id=50829460 ）：指出论文依赖快时钟超导架构（低温制冷、平面连接与规模化后串扰/错误率控制极难），未来即便造出容错量子计算机，也可能先是慢时钟架构（论文亦测算慢 100 倍即 2,100 秒时对 BTC 成功率仅 >3%）。
   - **HN 密码学视角**（`tptacek`，著名安全研究员 Thomas Ptacek，https://news.ycombinator.com/item?id=50826603 ，位列第二条顶楼评论）：认为从加密货币现实安全角度，一台具备密码学威胁的量子机（CRQC）本身就是二元生死线，而本论文并未提供 CRQC 迫近（如 5 年内出现）的任何证据。

---

## 夸大说法实例

1. **网易号“新智元”**（最典型中文夸大）
   - URL：`https://www.163.com/dy/article/LDR4AUPS0511ABV6.html`（存档：`b-163-ldr4aups.txt`，截图：`16-exaggerated-163-xzy.png`）
   - 发布方：新智元（官方网易号）
   - 发布时间：2026-12-11 01:27:52（北京时间）
   - 原句逐字：
     - 标题：`谷歌团队发布硬核论文：只要21秒，即可破解比特币和以太坊！`
     - 正文：`在这篇论文中，他们破解了比特币和以太坊共同依赖的私钥，只需要短短21秒！`
     - 正文：`这项突破仅靠少量计算机互联就能跑通，根本不需要庞大的「量子网络」。`
     - 小标题：`21秒极速破译，主流加密防线全面崩溃`
     - 正文：`只要出块时间超过1分钟，基本等于裸奔。`
   - 偏差点：把纯理论资源估算写成已完成的破解实验；将论文明言“量子网络未解决、不用量子网络需 37 台机器”写反为“根本不需要庞大的量子网络”；隐去 1,457 逻辑比特/单机近 50 万物理比特前提与以太坊 9.8% 口径。

2. **网易号“cnBeta.COM”**（编译砍掉限定语）
   - URL：`https://www.163.com/dy/article/LDQEN7RV0511BLFD.html`（存档：`b-163-ldqen7rv.txt`）
   - 发布方：cnBeta.COM（网易号）
   - 发布时间：2026-12-10 19:10:06（北京时间）
   - 原句逐字：
     - 标题：`Google称13台量子计算机可在21秒内破解一个比特币密钥`
   - 偏差点：对照其编译来源 Decrypt（`https://decrypt.co/384889/google-13-quantum-computers-crack-bitcoin-21-seconds`，2026-12-09 发布，原标题 `Google Says 13 Quantum Computers Could Crack a Bitcoin Key in 21 Seconds—But There's a Big If`），中文标题直接砍掉了 `—But There's a Big If`，制造“现在就能 21 秒破解”的第一眼错觉（正文后段才补上硬件不存在）。

3. **关于“硬扯 Anthropic 密码学禁令”的核查**
   - 经中英文检索，未找到直接将本论文写成“触发 Anthropic 密码学禁令”或把两者强行因果绑定的代表性报道；但部分英文币圈媒体在报道本论文时将上周（2026-12-02）美政府/NSA 与 AI 实验室（含 Anthropic）的密码学风险披露作为背景段并列提及，例如 **Cointelegraph**（`https://cointelegraph.com/news/google-researchers-bitcoin-attack-needs-up-to-37-hypothetical-machines`，2026-12-09 发布，存档 `b-cointelegraph.txt`）在文末写：`Several blockchain development teams outlined plans to accelerate their post-quantum transitions last week after the US National Security Agency and other federal agencies disclosed that artificial intelligence companies reported findings affecting some cryptography currently in use.`——该段表述本身较克制并补充了 `no "immediate and widespread threat"`，未构成失实夸大。

---

## 扫描说法勘误

对照派工单“已知情况（来自 12-10 18:02 扫描件）”逐条核对，发现以下偏差或需补全之处：

1. **作者单位不限于 Google Quantum AI**：扫描件写“Google Quantum AI 等”。核对 PDF 扉页，5 位作者中 4 位（Khattar、Zalcman、Babbush、Gidney）属 Google Quantum AI（Santa Barbara, CA），第 3 作者 **Martin Ekerå** 属 **KTH Royal Institute of Technology（瑞典皇家理工学院）** 与 **Swedish NCSA, Swedish Armed Forces（瑞典武装部队国家通信安全局）**。
2. **精确提交时刻与日期**：arXiv 提交记录为 `Tue, 8 Dec 2026 18:59:23 UTC`，折合北京时间 **2026-12-09 02:59:23**（PDF 扉页标 `Dated: December 9, 2026`）。
3. **“单机物理量子比特数摘要未给，须查 21 页正文”——实测 21 页正文也未给**：全文只给了单机逻辑量子比特数（**1,457 个逻辑量子比特**，引自 Häner et al. [14]）与时钟参数（1 µs 表面码周期、10 µs 反应时间、15 µs/Toffoli），**通篇未给出物理量子比特数与物理门错误率**；须回溯其引用的同团队前作 Babbush et al. [4]（`arXiv:2603.28846`）才可查到“在 $10^{-3}$ 物理错误率与平面连接下，单台快时钟超导机需少于 50 万物理量子比特”。
4. **比特币与以太坊精确口径补全**：Table I 精确数字为比特币 **61.4% → 96.6%**（非仅约数）；基线为 Babbush et al. [4] 的单机 292 秒（14 WPAs）。以太坊 12 秒 slot 下的精确估算为 **0.0% → 9.8%**，且并非泊松公式，而是基于 Mempool Dumpster 2025-11-01 至 2026-10-31 历史延迟 $\ge 21\text{ s}$ 交易占比；论文特别强调以太坊的 on-spend 威胁其实被静态公钥暴露所掩盖。
5. **HN 热度更新**：截至 2026-12-11 01:59 北京时间，HN 50821821 为 **174 分 / 192 评**（较主执行方 01:49 的 191 评新增 1 评）。

---

## 对读者

- **今天不需要恐慌或急着卖币/换钱包**：论文是纯理论估算，不含任何新硬件或实验；连 1 台所需规格的容错超导量子计算机（约 1,457 逻辑量子比特 / 接近 50 万物理量子比特）目前都不存在，业界普遍预计在 2030 年代之前难以出现（Bitcoin Security Consortium 2026-12-09 声明，`b-x-btcconsortium.json`；论文原文 `b-arxiv-pdf.txt`）。
- **哪些人当下不受 on-spend 攻击直接影响**：on-spend 攻击只针对“正在广播转账、公钥已暴露进 mempool 但尚未上链确认”的交易窗口；即使未来出现此类机器，**静态持有、从未转出过且地址仅暴露公钥哈希**的比特币地址不会在静态时被 on-spend 攻击（但一旦发起转出，公钥即暴露，因此论文明确指出：靠“不复用地址 / 静态隐藏公钥哈希 / 更快出块”最终都无法替代后量子签名，`b-arxiv-pdf.txt` 第 5 页）。
- **长期真正需要关注什么**：比特币开发者（2026-12-03 联合表态）已将**基于哈希的后量子签名（hash-based post-quantum signatures）**列为最高优先级，初步设计已公开，目标在 **2027 年 1 月底前**发布草案 BIP（Bitcoin Security Consortium 声明 `b-x-btcconsortium.json`；Bitcoin Magazine / Decrypt 报道 `b-bitcoinmag.txt`、`b-decrypt-384889.txt`）。普通持币者现阶段只需保持常规安全习惯（如不复用比特币地址、关注官方钱包与协议后续后量子升级公告），无需采取任何应急操作。
