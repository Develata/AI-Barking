# 1209 期 D 组（速览）取证清单

执行方：Gemini 3 Pro（Antigravity 子代理），取证时段 2026-12-11 01:59–02:05（北京时间）。时间一律北京时间（UTC+8），括号内为原时区。本组为速览组，**不截图**，只存档、摘句与 `barking heat` 热度采样。状态只用：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。抓取日志见 `capture-log-d.md`。

级别口径同 `EDITORIAL.md`“事实分级”：L1 官方发布；L2 员工署名发言；L3 合作机构官方与第三方评测原始页面（仅限其自身数据）；L4 权威媒体；L5 二手。

---

## 一、逐条清单（D1–D11）

### D1 Waymo × Swiss Re 2.2 亿英里责任险研究

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 研究覆盖 220.7M 英里、2019-01-01 至 2026-03-31、美国 5 大都会区 | L1（Waymo） / L3（Swiss Re） | https://waymo.com/blog/2026/12/swissre220milestudy/ ；https://www.swissre.com/reinsurance/insights/waymo-safety.html | Waymo: "analyzing audited third-party auto liability claims across 220.7 million fully autonomous miles driven between January 1, 2019 and March 31, 2026 in Atlanta, Austin, Los Angeles, Phoenix, and the San Francisco Bay Area." Swiss Re: "220.7 million fully autonomous miles driven in five major U.S. metropolitan regions (Atlanta, Austin, Los Angeles, Phoenix, and the San Francisco Bay Area)." | — | Waymo 页内 "December 10, 2026"（HTML meta `2026-12-10T14:19:12Z`，北京 12-10 22:19）；Swiss Re 页内 "10 Dec 2026"（HTML meta `2026-12-10T16:08:16+01:00`，北京 12-10 23:08）。存档：`d-d1-waymo.html/.txt`、`d-d1-swissre.html/.txt`。里程全为城市地面道路（complex urban surface streets） | 已找到 |
| 财产责任索赔 -93.7%（15.9x）、人身伤害责任索赔 -95.2%（20.8x） | L1 / L3 | 同上 | Waymo: "Compared to average human drivers in the same zip codes, the Waymo Driver recorded 95.2% (20.8x) fewer bodily injury liability claims and 93.7% (15.9x) fewer property damage liability claims." Swiss Re: "93.7% fewer property damage claims and 95.2% fewer bodily injury claims: Compared to the overall human driving population in the same zip codes where Waymo operates" | — | 基线为 Swiss Re 自有超 3,000 亿英里承保里程数据库，按同邮编匹配人类总体（含高速里程）；对 2020+ 款含 ADAS 车型仍低 91.9%/94.3% | 已找到 |
| 限定词：“有赔付或储备金的第三方责任险索赔”≠ 全部碰撞/伤亡；结论不泛化至其他 AV | L1 / L3 | 同上 | Waymo: "third-party auto liability claims—cases where an insurer has either paid out, or set aside reserves expecting to pay out, for property damage or bodily injury to another road user—as a consistent proxy for how often a driver bears partial or full responsibility in a collision." Swiss Re: "different AV providers, different jurisdictions and geographies may see different impacts and addtl research is required to make generic conclusions around AV safety." | — | 须区分“第三方责任险索赔频率”与“全口径碰撞/伤亡率”（Waymo 自家 Safety Hub 2.7 亿英里全口径碰撞伤人率降 82%，非 95.2%）；完整白皮书需填表下载，本组存公开摘要页 | 已找到 |

- **一句事实**：瑞再与 Waymo 分析 2019–2026 年 3 月美国 5 城 2.207 亿英里数据：第三方责任险财损索赔率降 93.7%、人伤降 95.2%（仅限有赔付/储备金责任索赔，非全碰撞）。
- **热度**：HN 查询 "Waymo Swiss Re"、"Waymo 220"、"Swiss Re Waymo" 无相关命中；Reddit 匿名接口跳登录页失败（取样北京 12-11 02:00–02:02，`d-heat.json`、`d-extra-heat.json`）。

---

### D2 Qwen-SVG 统一矢量与声音文本表示

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 用纯代码/SVG 统一表示图像、视频、文本与音频 | L1 | https://github.com/QwenLM/Qwen-SVG ；https://raw.githubusercontent.com/QwenLM/Qwen-SVG/main/README.md | "Qwen-SVG generates vision, language, and audio using a shared representation written entirely in code." "The expressive limits of SVG mean that Qwen-SVG cannot yet capture the full complexity of the real world; it is an initial exploration." | — | 仓库创建 `2026-12-08T14:10:15Z`（北京 12-08 22:10），最新 README 提交 `2026-12-10T10:01:01Z`（北京 12-10 18:01）；Citation 写 `year = {2026}, month = dec`（官方未给博客具体时刻；`qwen.ai/blog?id=qwen-svg` 为 SPA 壳未渲染）。存档：`d-d2-qwen-svg.html/.txt`、`d-d2-qwen-svg-readme.txt`、`d-d2-qwen-svg-api.json`、`d-d2-qwen-svg-commits.json`、`d-d2-qwen-svg-releases.json` | 已找到 |
| 音频为自定义频谱标签，非浏览器原生 SVG 音频，需 JS 脚本解码 | L1 | 同上 | "`<cosine>` stores quantized cosine coefficients, and `<band>` represents low-level noise. A JavaScript decoder uses both to reconstruct speech, sound effects, and music." "CodeAudio divides the waveform into short, overlapping windows. It encodes their cosine coefficients using C-DCT, a transform based on the modified discrete cosine transform (MDCT)." | — | 浏览器只渲染视觉场景，声音须由嵌入/配套 JavaScript 解码器按窗口合成波形 | 已找到 |
| 仓库内容、权重与许可协议状态 | L1 | https://api.github.com/repos/QwenLM/Qwen-SVG ；https://api.github.com/repos/QwenLM/Qwen-SVG/releases | 仓库目录仅含 `Qwen-SVG-tech-report.pdf`、`README.md`、`README.zh-CN.md`；API `"license": null`；releases `[]` | — | **未发布模型权重、未发布推理/训练代码、未附开源许可协议** | 已找到 |

- **一句事实**：通义团队公布 Qwen-SVG，用 SVG 与自定义频谱标签表示视听文本，音频需 JS 解码；仓库目前仅有技术报告与示例，无权重、代码及开源协议。
- **热度**：HN item 50837516 "Qwen-SVG"，412 分 / 65 评，发帖北京 12-10 20:50:21（UTC 12-10 12:50:21），取样北京 12-11 02:00（`d-hn-50837516.json`）。

---

### D3 Google Gemini Transcribe 1 / Live 1

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 发布 Gemini Transcribe Live 1（流式）与 Gemini Transcribe 1（批量）及语言数 | L1 | https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-transcribe-1/ | "Today we're announcing Gemini Transcribe Live 1 and Gemini Transcribe 1... Both models deliver higher accuracy and let you add up to 1,000 custom terms to improve recognition"；"Gemini Transcribe Live 1 supports 88 languages and Gemini Transcribe 1 supports 93 languages." | — | 页内 "Dec 10, 2026"，HTML meta `2026-12-10T17:00:00+00:00`（北京 12-11 01:00）。存档：`d-d3-gemini-transcribe.html/.txt`。已通过 Gemini API / AI Studio / Gemini for business 开放 | 已找到 |
| 批量最长 8 小时，但最多 8 位说话人区分仅限不足 15 分钟录音 | L1 | 同上 | "Gemini Transcribe 1: Built for batch transcription on audio up to 8 hours long, offering word-level timestamps and recognition of up to 8 speakers on recordings under 15 minutes."；"For recordings under 15 minutes, Gemini Transcribe 1 can separate up to 8 speakers cleanly in a single request." | — | 8 小时与 8 人说话人分离不可同时满足，后者明确限定 `< 15 min` | 已找到 |
| 外部榜单排名（Voice Arena / Artificial Analysis） | L1（厂商转述第三方榜单） | 同上 | "On Voice Arena, Gemini Transcribe Live 1 ranks #1 for streaming on both word error rate (WER) and entity accuracy... and #3 for pre-recorded audio." "On Artificial Analysis, Gemini Transcribe Live 1 reaches a 2.6% streaming WER (#3 overall) and Gemini Transcribe 1 achieves 2.2% on non-streaming WER, down from 2.6%." | — | 均为谷歌官方博文转述，本组未另核 Voice Arena 与 AA 原榜页，正文须署“谷歌称/转述” | 已找到（厂商转述） |

- **一句事实**：谷歌推出 Gemini Transcribe Live 1（流式，88 语）与 Transcribe 1（批量最长 8 小时、93 语），但最多 8 人说话人区分仅限不足 15 分钟录音。
- **热度**：HN item 50841026 "Gemini Transcribe 1"，84 分 / 14 评，发帖北京 12-11 01:17:34（UTC 12-10 17:17:34），取样北京 12-11 02:00（`d-hn-50841026.json`）。

---

### D4 Google AI Ultra 订阅试点 7 款第三方编码 Agent

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 30 天试点至 2027-01-09，支持 7 款第三方编码工具 | L1 | https://blog.google/innovation-and-ai/technology/developers-tools/google-ai-ultra-eligible-coding-agents/ | "Today, we’re launching a new pilot that lets Google AI Ultra subscribers use their personal plan to access Gemini 4 models directly inside eligible third-party coding tools and agents, beginning with Amp, fx from Vercel, Hermes Agent, omp, OpenClaw, OpenCode, and Pi, through January 9, 2027."；"this initial 30-day pilot running through January 9, 2027." | — | 页内 "Dec 09, 2026"，HTML meta `2026-12-09T22:30:00+00:00`（北京 12-10 06:30）。存档：`d-d4-ultra-agents.html/.txt`。7 款名单完全核实 | 已找到 |
| “独立月度额度”未披露数字；解锁 4 款模型含 Gemini 3.5 Flash-Lite | L1 | 同上 | "Ultra subscribers receive a separate monthly allowance to try our latest Gemini 4 models in eligible apps — with no impact on existing usage limits in Google Antigravity, the Gemini app, or Google AI Studio."；"Connecting your Google AI Ultra plan unlocks four Gemini models... Gemini 4 Neon... Gemini 4 Carbon... Gemini 4 Hydrogen... Gemini 3.5 Flash-Lite" | — | 原文未给出“separate monthly allowance”的具体请求数/token 数；标题与导语称“Gemini 4 models”，实际 4 款中含 1 款 Gemini 3.5 Flash-Lite | 已找到 |
| 排除家庭共享成员、Pro/Plus 及 Workspace/企业/教育账户 | L1 | 同上 | "Available to individual Google AI Ultra subscribers and family plan managers with a personal Google Account (@gmail.com). During the pilot, shared Google Family group members, Google AI Pro and Plus plans, and Google Workspace, Education, or Google AI Ultra for Business accounts are not eligible." | — | 仅限个人 `@gmail.com` 账户；复用 Antigravity 登录或非官方插件仍违反 Antigravity ToS | 已找到 |

- **一句事实**：谷歌启动 30 天试点（至 2027/1/9），允许个人 Ultra 订阅者以未公开额度的独立月度配额接入 Amp、OpenCode 等 7 款编码工具，不含企业/教育/Pro 账户。
- **热度**：HN item 50830140 "Google AI Ultra plan in eligible coding agents"，93 分 / 101 评，发帖北京 12-10 06:38:06（UTC 12-09 22:38:06），取样北京 12-11 02:00（`d-hn-50830140.json`）。

---

### D5 Meta Universal Brain 五类脑信号统一编码器

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 统一编码 5 类脑信号设备、论文预训练 113k 小时 | L1 | https://github.com/facebookresearch/universal-brain ；https://huggingface.co/facebook/universal-brain-base | "One model, five devices: EEG, MEG, intracranial EEG, fMRI and fNIRS, each read through its own input layer." "Pretrained on 113k hours of recordings, by reconstructing masked brain signals and predicting the stimuli (text, speech, images, video)." | — | GitHub 创建 `2026-12-09T09:17:43Z`（北京 12-09 17:17），最新推送 `2026-12-09T14:21:23Z`（北京 12-09 22:21）。存档：`d-d5-universal-brain-gh.html/.txt`、`d-d5-universal-brain-readme.txt`、`d-d5-universal-brain-hf.html/.txt`、`d-d5-universal-brain-api.json` | 已找到 |
| 公开 v0.1 权重仅用数据子集；Large（308M/354M）尚未发布 | L1 | 同上 | "Note: the released checkpoints (v0.1) were trained on a subset of the pretraining studies. Updated checkpoints and the large model are coming soon."；表格 `universal-brain-large (coming soon) | 24 layers, width 1024 | 308M | 354M`；HF 模型卡："In the paper, its large version obtains the highest overall score on each of the five device benchmarks of NeuralBench." | — | 已开放 xtiny/tiny/small/base 四档；论文夺冠的 Large 尚未发布；权重协议 CC BY-NC 4.0（非商用），代码 MIT；模型卡明确不适用于临床诊断或个人决策 | 已找到 |

- **一句事实**：Meta 开源五类脑信号统一编码器 Universal Brain，论文称预训 11.3 万小时，但已公开 v0.1 权重（非商用）仅用部分数据，Large 版未发。
- **热度**：HN item 50832741 "Meta's Universal Brain Model: one encoder for five brain devices, 113k hours"，313 分 / 191 评，发帖北京 12-10 10:39:35（UTC 12-10 02:39:35），取样北京 12-11 02:00（`d-hn-50832741.json`）。

---

### D6 Black Forest Labs 收购 mimic robotics

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 收购 mimic robotics、60+ 人加入成立机器人部门、苏黎世成第三中心 | L1 | https://bfl.ai/blog/black-forest-labs-acquires-mimic-robotics ；https://bfl.ai/robotics | "Black Forest Labs has acquired mimic robotics, the Zurich-based full-stack robot learning company... The 60+ people joining us... will operate as Black Forest Labs Robotics, a dedicated robotics division"；"Zurich becomes our third hub alongside Freiburg and San Francisco, taking our team to more than 175." | — | 页内 "December 10, 2026"，HTML `2026-12-10T08:00:00.000Z`（北京 12-10 16:00）。存档：`d-d6-bfl-mimic.html/.txt`、`d-d6-bfl-robotics.html/.txt` | 已找到 |
| FLUX-mimic-x 在 NVIDIA RoboLab 排名 #1（仅限 real-time 模型子集） | L1 | 同上；https://x.com/mimicrobotics/status/2122343940653224018 | BFL 博客："mimic's FLUX-mimic-x now ranks #1 among real-time models on NVIDIA's RoboLab benchmark"；mimic 官方帖："We achieve the #1 spot on the RoboLab benchmark among real-time \"system 1\" models" | — | 存档：`d-d6-mimic-robolab-fx.json`（发帖 `2026-11-16 15:00:01 UTC`，北京 11-16 23:00）。仅限实时 "system 1" 模型子集，非全榜 | 已找到 |
| “nine-figure”金额、“欧洲最大”、“BMW 任务 99%” | — | 官方博客未载；GlobeNewswire 通稿 403 被拦（https://www.globenewswire.com/news-release/2026/12/10/3418852/0/en/black-forest-labs-acquires-mimic-robotics-to-unite-frontier-ai-research-and-real-world-robot-deployment.html） | BFL 官方博客仅写："mimic has published a joint research project on industrial data with BMW Group." 未提收购金额、“欧洲最大”或“99%” | — | GlobeNewswire 通稿两次抓取均 403 Forbidden（`d-d6-bfl-globenewswire.headers`）；速览只应写官方博客已核实事实，不写未核实的金额/“欧洲最大”/99% | 未找到一手来源 |

- **一句事实**：Black Forest Labs 收购瑞士 mimic robotics，60 余人并入设苏黎世中心；官方博客未披露交易金额，其 RoboLab 第一仅限实时模型子集。
- **热度**：HN 50835289（转 startup.eu，北京 12-10 16:31）1 分 / 0 评（`d-heat.json`）。

---

### D7 Pipedream 安全事故实质跟进：预防性撤销全部密钥（1205 期跟进）

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 预防性撤销全部 Connect API Client Secrets 与用户 API Keys | L1 | https://status.pipedream.com/incidents/b0z0nrj3gdk9 | "As a proactive security measure, we've revoked all Connect API Client Secrets and Pipedream user API Keys." | — | 更新时刻 `Dec 10, 2026 - 16:51 UTC`（北京 12-11 00:51）。存档：`d-d7-pipedream.html/.txt`。注明为 1205 期速览初发事故的后续进展 | 已找到 |
| 限定词：尚无证据表明这些凭据被攻陷；预计恢复时间 | L1 | 同上 | "We have found no evidence that any credentials for Pipedream API Clients or Pipedream User API Keys were compromised. We revoked them as a preventive measure, so that every credential in use going forward is newly issued."；"We remain on track for Pipedream Connect to be available to customers by 5pm PST on Friday, on December 11th."（前条 12-08 20:46 UTC："We will update on Pipedream Workflows separately."） | — | Connect 预计 12-11 17:00 PST（北京 12-12 09:00）恢复，Workflows 另行通知；注意区分 12-05 通报中已确认被窃取的部分工作区静态 API 密钥 | 已找到 |

- **一句事实**：Pipedream 12/10 事故跟进：预防性撤销全部 Connect 客户端密钥与用户 API Key，称尚无这类凭据被攻陷证据，Connect 预计美西 12/11 晚恢复。
- **热度**：HN 12-05 初发帖最高 39 分 / 7 评（50770684），12-10 撤销密钥更新无新增热帖（`d-heat.json`）。

---

### D8 Google × Samsung 智能眼镜开始零售

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 上月发布的产品今日开始在 Gentle Monster 与 Warby Parker 零售 | L1 | https://blog.google/innovation-and-ai/technology/xr-ar/google-intelligent-eyewear-on-shelf/ | "Starting today, you can buy the new intelligent eyewear from Gentle Monster and Warby Parker, built in collaboration with Samsung."；"Last month, we introduced intelligent eyewear. Starting today, you can buy a pair online at Gentle Monster and Warby Parker, or visit one of their retail stores." | — | 页内 "Dec 10, 2026"，HTML `2026-12-10T14:00:00+00:00`（北京 12-10 22:00）。存档：`d-d8-google-eyewear.html/.txt`。明确为上月（11-12）发布产品启动零售 | 已找到 |
| 地区、价格、型号与账户/手机限制 | L1 | 同上；上月预购页 https://blog.google/innovation-and-ai/technology/xr-ar/google-intelligent-eyewear-collections-pre-order/ | 12-10 脚注 1："Setup and compatible 18+ account required. Available in the U.S. and Korea." 11-12 预购页："Gentle Monster’s... includes six designs... Starting at $449, the collection will be available in the United States and in South Korea." "Warby Parker’s... features three refined styles — Alden, Reid, and Wren... starting at $395" | — | 12-10 零售博文未写价格与型号，价格/型号取自 11-12 预购页（HTML `2026-11-12T14:00:00+00:00`，北京 11-12 22:00，存档 `d-d8-google-eyewear-preorder.html/.txt`）。仅限美韩 18+ Google 账户；部分功能（群聊摘要、ETA、Audible/Calm/Uber）仅限配对 Pixel 或 Galaxy 手机 | 已找到 |

- **一句事实**：谷歌与三星合作、上月发布的智能眼镜今日在 Gentle Monster（\$449 起）和 Warby Parker（\$395 起）开售，仅限美韩 18+ 账户。
- **热度**：HN 50811044（glasses.google，北京 12-09 01:09）1 分 / 0 评（`d-heat.json`）。

---

### D9 Ai2 下一代 Olmo（72.6B/4.1B MoE，TPU v4 预训练）

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 72.6B 总参 / 4.1B 激活 MoE，3,072 颗 TPU v4 预训练 14T tokens | L1 | https://allenai.org/blog/google-cloud-neurips | "the next version of Olmo, a mixture-of-experts model with 72.6 billion total parameters and 4.1 billion active per token. Using a single slice of 3,072 Cloud TPU v4 chips, we pretrained the model on 14 trillion tokens in 17.8 days." | — | 页内 "December 10, 2026"，官方未给具体时刻（NeurIPS 现场宣讲为 12-10 10:00am ET / 北京 12-10 23:00）。存档：`d-d9-ai2-olmo.html/.txt` | 已找到 |
| “训练计算量约少 70%”对比基线为 Olmo 3 32B；仍在后训练，计划 2027 年初发布 | L1 | 同上 | "In preliminary evaluations, it performed on par with or better than Olmo 3 32B while using roughly 70% less training compute."；"Reinforcement learning is now underway... We’re targeting an early 2027 release for this next version of Olmo."；"If you’d like to use checkpoints from the next version of Olmo for noncommercial research, request early access" | — | **尚未正式开源权重**（仅开放非商用研究早期访问申请）；对比基于“初步评测”（preliminary evaluations） | 已找到 |

- **一句事实**：Ai2 披露下一代 Olmo（72.6B/4.1B MoE）用 3,072 颗 TPU v4 预训 14T tokens，初测持平或超 Olmo 3 32B 且算力省约 70%，仍在后训练、计划 2027 年初发布。
- **热度**：HN 50840231（北京 12-11 00:18）2 分 / 0 评（`d-heat.json`）。

---

### D10 Claude 直接编辑电子表格 Beta（Claude Sheets）

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 推出 Claude Sheets（Beta），保留公式、250+ 函数、适用付费套餐 | L1 | https://support.claude.com/en/articles/18324300-get-started-with-claude-sheets | "Claude Sheets is available in beta on Pro, Max, Ultra, Team, and Enterprise plans. It’s on by default on Team plans. On Enterprise plans, it’s off by default"；"Formulas stay in the cells, so you can see and check how each number was calculated."；"Claude Sheets includes over 250 functions." | — | HTML meta `2026-12-07T17:45:05Z`（北京 12-08 01:45），页内标 "Updated this week"。存档：`d-d10-claude-sheets.html/.txt`。未找到 Ado Kukic 对应公开帖链接 | 已找到 |
| 限定词：不支持宏、VBA、Power Query、DAX、实时数据连接及 HIPAA/ZDR | L1 | 同上 | "Excel features not supported: Macros, VBA, Power Query, DAX, and print layout."；"Live data: Sheets can’t pull live data from connected apps, and docs, decks, and dashboards can’t use a sheet as a data source."；"It isn’t yet available to organizations with HIPAA-ready configurations... isn't covered by zero data retention. It isn't available in Claude Code." | — | 不含免费套餐，且计入套餐用量限额；单表上限超 50 万填充单元格 | 已找到 |

- **一句事实**：Anthropic 在 Pro/Max/Ultra/Team/Enterprise 公测内置表格 Claude Sheets，保留公式并含 250+ 函数，但不支持宏、VBA 及实时数据连接。
- **热度**：HN 查 "Claude Sheets" 无直接相关命中（`d-heat.json`、`d-extra-heat.json`）。

---

### D11 OpenRouter 实测 Claude Skills 按需加载省 91–94% 输入 token

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 发布时刻、条件/口径 | 状态 |
|---|---|---|---|---|---|---|
| 20 技能库、3 款模型 180 次测试，按需加载在 release-notes 任务省 91%–94% 输入 token | L3（OpenRouter 实测博客） | https://openrouter.ai/blog/insights/what-are-claude-skills/ | "In 180 runs, loading skills on demand from a 20-skill library cut input tokens on our release-notes task by 91% to 94% compared with putting every skill in the system prompt."；"We built a 20-skill library and ran it through OpenRouter on Claude Sonnet 5.5, GPT-6 Luna and DeepSeek V4.1 Flash" | — | 页内 "12/9/2026"，HTML `2026-12-09T00:00:00.000Z`（官方未给具体时刻）。存档：`d-d11-openrouter-skills.html/.txt`、`d-d11-openrouter-index.html/.txt`。注意：文章在 `/blog/insights/` 而非 `/announcements`；20 个技能中 17 个为约 1,200 词填充技能；使用 OpenRouter 自建 Agent SDK 加载器而非 Claude 内置运行时 | 已找到 |
| “未给延迟/准确率对比” | L3 | 同上 | "That got 42 of 45 runs right, against 45 of 45 with every skill in the prompt, at about a tenth of the input tokens."（表格列出 3 款模型各自 `Correct content (of 15)`：Sonnet 15/15 vs 15/15，Luna 15/15 vs 15/15，DeepSeek 12/15 vs 15/15；另报 Sonnet 8/15 次按需运行在 JSON 前多写演算过程） | — | 原文**未给延迟（latency）对比，但给出了完整的准确率与格式合规对比**；另补充 prompt caching 后美元成本差距大幅缩小（Luna \$0.00035 vs \$0.00015；Sonnet 测试未开 `cache_control`） | 与说法不符（有准确率对比，仅缺延迟对比） |

- **一句事实**：OpenRouter 用自建加载器测 3 款模型 20 技能库（180 次）：按需加载在发版说明任务省 91%–94% 输入 token，总正确率 42/45（全塞提示词 45/45），未测延迟。
- **热度**：HN 查 "OpenRouter Claude Skills"、"What Are Claude Skills" 无直接相关命中（`d-heat.json`、`d-extra-heat.json`）。

---

## 二、扫描说法勘误

1. **D6（Black Forest Labs 收购 mimic robotics）**：派工线索中的“nine-figure（九位数金额）”、“欧洲最大”、“BMW 任务 99%”均**不在** BFL 官方博客（`bfl.ai/blog/black-forest-labs-acquires-mimic-robotics`）与产品页（`bfl.ai/robotics`）中；官方博客只写了“60+ 人加入”“苏黎世成第三中心”“与 BMW 合作发表工业数据联合研究”。相关数字可能出自 GlobeNewswire 新闻稿（该链接返回 HTTP 403 被拦，未能存档核验），速览不应采用未核实的金额/“欧洲最大”/99%。
2. **D11（OpenRouter 实测 Claude Skills）**：
   - 线索称“未给延迟/准确率对比”与原文不符：原文确实**未给延迟对比**，但**给出了完整的准确率（Correct content）和格式合规对比**（按需加载 42/45 vs 全量塞入 45/45，以及 Sonnet 8/15 次多输出演算过程）。
   - 文章实际路径为 `https://openrouter.ai/blog/insights/what-are-claude-skills/`，不在 `/announcements` 下。
   - 91%–94% 仅针对 `release-notes` 单项任务，且使用 OpenRouter 自建 Agent SDK 加载器（非 Claude 原生运行时），对照组含 17 个填充技能；且原文明确指出开启 prompt caching 后费用差距大幅缩小。
3. **D8（Google × Samsung 智能眼镜）**：12 月 10 日零售博文未写价格与具体型号，价格（Gentle Monster \$449 起、Warby Parker \$395 起）与型号（6 款 / Alden, Reid, Wren 3 款）需回溯 11 月 12 日官方预购博文。
4. **D2（Qwen-SVG）**：GitHub 仓库目前仅有技术报告 PDF 与中英文 README，**尚未发布任何模型权重、代码或开源协议**（`license: null`、`releases: []`），避免被误读为已开源权重。
