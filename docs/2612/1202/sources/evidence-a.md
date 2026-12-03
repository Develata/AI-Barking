# A 组取证清单：生数科技 Motubrain 2.0 开源

取证时间：2026-12-03 23:32–23:55（北京时间，UTC+8）。

## 事实表（A1–A5）

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| A1：发布清单与时间（20B 四类权重、8.33B Nano、推理与执行代码、首批 288.02 小时真机数据、60 项质检算子、失败实验记录） | L1 | `https://github.com/shengshu-ai/Motubrain-2.0`、`https://huggingface.co/collections/GensPI/motubrain-20`、`https://github.com/shengshu-ai/RealWorldInference`、`https://github.com/shengshu-ai/Motubrain-2.0-Audition`、`https://huggingface.co/datasets/GensPI/Motubrain-Astribot-S1`、`https://shengshu-ai.github.io/Motubrain-2-data/`、`https://www.motubrain.cn/en/blog/motubrain-2/` | 1) GitHub README News: `- **2026-12-01** · We have released the Motubrain 2.0 inference code and model weights.`<br>2) HF 集合 `GensPI/motubrain-20` 共 11 个模型：10 个 20B（`Base`、`Distill`、`Base-AgileX-Piper`、`SFT-Astribot-S1-4tasks` 及 6 个仿真基准 `RoboTwin2.0`/`RoboCasa365`/`RoboDojo`/`LIBERO-Plus`/`EBench`/`VLABench`）+ 1 个 8.33B（`Nano-Base`）。<br>3) Audition README: `- **2026-11-26** · Released **Motubrain-2.0-Audition v0.1.0** with 60 automated quality operators (69 implementations)...`<br>4) Data Hub `overview.json`: `"episodes": 36688, "hours": 288.01525925925927, "topic_count": 179`；HF 数据集卡: `**Release status:** data files are being prepared for upload. The planned open release covers **1,000 hours**, counted once per robot interaction rather than once per camera.` | — | 实际各组件并非统一在 12-02 上线：官方技术博客标 `2026/11/24`；HF 数据集创建于 `2026-11-25 18:11:47`（UTC 10:11:47）；Audition 建库于 `2026-11-26 11:34:12`（UTC 03:34:12）；RealWorldInference 建库于 `2026-12-01 22:10:00`（UTC 14:10:00）；Motubrain-2.0 建库于 `2026-12-01 22:25:03`（UTC 14:25:03）、首次提交 `2026-12-01 22:42:12`（UTC 14:42:12）；HF 集合 11 个模型多于 `2026-12-01 22:20–22:21`（UTC 14:20–14:21）更新，Base 于 `2026-12-02 10:58:07`（UTC 02:58:07）更新；中文媒体集中称 12 月 2 日正式开源。**未开源项**：`Motubrain-2.0` 仓库 108 个文件中不含 `Motubrain-Harness`（智能体编排框架、15 项技能、21 个 MCP 工具）代码；所谓“失败实验记录”见技术报告正文消融/讨论及此前 25 天直播复盘，无独立开源失败日志库。 | 部分支持 |
| A2：许可证（CC BY-NC-SA 4.0，排除商业使用） | L1 | `https://github.com/shengshu-ai/Motubrain-2.0/blob/main/LICENSE`、`https://github.com/shengshu-ai/Motubrain-2.0`、`https://github.com/shengshu-ai/RealWorldInference/blob/main/LICENSE`、`https://github.com/shengshu-ai/Motubrain-2.0-Audition/blob/main/LICENSE`、`https://huggingface.co/GensPI/Motubrain2.0-Base`、`https://huggingface.co/datasets/GensPI/Motubrain-Astribot-S1` | 1) GitHub README License: `This repository and its associated model weights are licensed under CC BY-NC-SA 4.0.`<br>2) `Motubrain-2.0`、`RealWorldInference`、`Motubrain-2.0-Audition` 三仓库根目录 `LICENSE` 文件首行均为 `Attribution-NonCommercial-ShareAlike 4.0 International`；HF 模型卡与数据集卡 YAML frontmatter 均为 `license: cc-by-nc-sa-4.0`。<br>3) 第三方组件表（README）: `Wan2.2-TI2V-5B`（Apache 2.0）、`t5gemma-9b-9b-prefixlm-it`（Google Gemma Terms of Use，需在 HF 申请授权）、`DA3-LARGE-1.1`（代码 Apache 2.0，权重 `CC BY-NC 4.0`）。 | `01-motubrain-license.png` | 代码、权重、质检算子与真机数据集全套均为 CC BY-NC-SA 4.0（非商用 + 相同方式共享），无商用例外条款；第三方几何编码器 DA3-LARGE-1.1 权重亦为 CC BY-NC 4.0。GitHub API 中 `license.spdx_id` 返回 `NOASSERTION`，因 CC 协议非 OSI 软件许可。 | 已找到 |
| A3：三组成功率数字与口径（4 项 22%→91%、6 项 15%→67%、13 台/18 项 44%→63%） | L1 | `https://github.com/shengshu-ai/Motubrain-2.0#agentic-control-and-rsi-results`、`https://www.motubrain.com/assets/motubrain-2-tech-report.pdf`（pp. 3, 49–52, Tables 29/30/32） | 1) Tech Report p. 50 Table 29（`Agent vs. WAM on real robots`）: `Pretrained Motubrain 2.0 (zero-shot)`: Seen commands (4 tasks) `7/32` (22%), All (6 tasks) `7/48` (15%); `Agent without WAM`: `25/32` (78%), `29/48` (60%); `Agent with WAM`: `29/32` (91%), `32/48` (67%).<br>2) Tech Report p. 49 & GitHub README: `Controlled suite. Side-by-side comparisons use a controlled suite of 10 of the 18 tasks: 6 tabletop tasks, among them the 4 seen-command tasks, and 4 mobile tasks (Table 32). It runs on five robots, three at tabletops and two navigating disjoint areas of the same floor.` / README: `Five robots of the same type ran ten development tasks in one building.`<br>3) Tech Report p. 52 Table 32（`Success per task along the loop`）: V1→V6 `Tabletop total`: `28/48`→`32/48`（58%→67%）；`Mobile total`: `3/23`→`13/23`（13%→57%）；`All`: `31/71`（44%）→`45/71`（63%）。 | `02-motubrain-table.png`、`05-motubrain-rsi-tasks.png` | **与扫描线索局部不符**：4 项（7/32→29/32，22%→91%）与 6 项（7/48→32/48，15%→67%）数字及口径属实；但 **44%→63%（31/71→45/71）并非在“13 台/18 项”上测得，而是在“5 台同型号机器人、同一栋楼、10 项开发任务（6 桌面 + 4 移动）”受控子集上测得**（13 台、18 项、20 天、3,137 次仅是整个车队用于探索和诊断失败日志的总规模）。另：Harness **不调用 WAM** 时已达 25/32（78%）和 29/48（60%），且全部 Harness 实验的上层规划器为闭源商业 VLM `GPT-6.1-sol`。 | 部分支持 |
| A4：V6 中位单次任务时长 144 秒→487 秒及部署硬件门槛 | L1 | `https://www.motubrain.com/assets/motubrain-2-tech-report.pdf`（pp. 50–51, Table 31）、`https://github.com/shengshu-ai/Motubrain-2.0/blob/main/docs/usage.md`、`https://huggingface.co/GensPI/Motubrain2.0-Base`、`https://huggingface.co/GensPI/Motubrain2.0-Nano-Base`、`https://github.com/shengshu-ai/Motubrain-2.0/blob/main/docs/Nano/astribot-s1.md` | 1) Tech Report p. 50–51 Table 31（`Cost per episode, V1 vs. V6`）: `V6 finishes 45 of 71 episodes against 31 for V1, and it spends more steps to do so: the median episode takes 487 s instead of 144 s, 62 tool calls instead of 14, and 5.19 M tokens instead of 0.67 M.`（`All (71 episodes)`: Wall time `144`→`487` s, Tool calls `14`→`62`, Tokens `0.67`→`5.19` M; `Tabletop (48)`: `148`→`487` s, `16`→`63`, `0.72`→`5.34` M; `Mobile (23)`: `144`→`453` s, `13`→`58`, `0.59`→`5.12` M；口径为全部计入 episode 的中位数，含成功与失败，规划器为 `GPT-6.1-sol`）。<br>2) 部署门槛：`Motubrain2.0-Base` BF16 权重 `39.05 GB`，独立 MXFP8 包约 `24.2 GB`（`before runtime buffers`），另有三个外部冻结编码器（Wan2.2-TI2V-5B VAE、T5Gemma-9B、DA3-LARGE-1.1）约占 `18.4 GiB` 主机/显存（`docs/usage.md`: `on a 32 GB GPU, place the frozen encoders on CPU or a second GPU with --encoder-device. Alternatively, add --encoder-offload ... (about 18.4 GiB for the release encoders)`）；`Nano-Base` 权重 BF16 `16.68 GB` / MXFP8 `10.34 GB`，MXFP8 需 Blackwell 架构 GPU（如 RTX 5090）+ FlashInfer 0.7.5 + CUDA 编译工具链；BF16 RTC 官方列 B200 / L20D + Linux + CUDA 13 + PyTorch 2.9+。真机官方仅提供 Astribot S1 与 AgileX PiPER 两款本体的完整配置。 | `03-motubrain-duration.png` | 耗时 144s→487s（+238%，3.38 倍）同时伴随工具调用 14→62 次（4.43 倍）、单次任务中位 Token 消耗 0.67M→5.19M（7.75 倍）。 | 已找到 |
| A5：中文媒体夸大/混写实例（未提非商用、三实验混写、略去耗时代价） | L4 | `https://www.163.com/dy/article/LD7814I70511CSAO.html`（AppSo）、`https://www.163.com/dy/article/LD78KPFB05118O8G.html`（爱范儿）、`https://www.leiphone.com/category/ai/0DEts3fxmZTZ7ojp.html`（雷锋网）、`https://tianqi.csdn.net/6b10d71c40858c2d881fcef8.html`（CSDN/AtomGit）、`https://www.infoq.cn/news/4vFAyqkyFFlgTZossQqF`（InfoQ，仅取到标题） | 见下文“夸大说法实例”逐字摘录。 | `04-motubrain-media.png` | 抓取 4 篇完整正文 + 1 篇标题（InfoQ SPA 正文未渲染出）；4 篇完整正文中 **0 篇** 提及 CC BY-NC-SA 4.0 非商用限制，AppSo/爱范儿 12-03 早报直接将“13 台机器人、18 项家务”与“22% 提高到 91%”混写并略去耗时代价，雷锋网 11-26 报道则把“全部 6 项桌面任务”误写为“另外 6 项”、把中位耗时/Token 误写为“平均”。 | 已找到 |

---

## 可能的吠点（说法 vs 证据）

1. **“全家桶开源” vs 全套非商用（CC BY-NC-SA 4.0）且核心 Agent 框架未开源**
   - 说法：中文媒体普遍冠以“开源全家桶”“正式开源 Motubrain 2.0，权重与执行代码全开放”（如 AppSo 2026-12-03、CSDN 2026-12-03、InfoQ 标题），几乎不提许可限制。
   - 证据：`Motubrain-2.0`、`RealWorldInference`、`Motubrain-2.0-Audition`、HF 全部 11 个模型权重及 `Motubrain-Astribot-S1` 数据集均采用 **CC BY-NC-SA 4.0**（明确禁止商业用途，且衍生作品须以相同协议共享）；第三方几何编码器 `DA3-LARGE-1.1` 权重亦为 **CC BY-NC 4.0**（`Motubrain-2.0` README 与 `LICENSE`）。同时，仓库 108 个文件中**不包含 `Motubrain-Harness`（智能体编排框架、15 项技能、21 个 MCP 工具）代码**，而论文里让任务成功率从 22% 跳到 91% 的正是这套未开源的 Harness + 闭源商业模型 `GPT-6.1-sol`。

2. **“13 台机器人、18 项家务，成功率 22%→91%” vs 三组不同实验口径被混为一谈，且 91% 里 78% 靠的是不带 WAM 的外挂 Agent**
   - 说法：AppSo/爱范儿 2026-12-03 早报称“在团队覆盖 13 台机器人、18 项家务的真机测试中，加入执行框架后，已见指令任务的成功率从 22% 提高到 91%”。
   - 证据（Tech Report pp. 49–52, Tables 29 & 32）：
     - **22%→91%（7/32→29/32）** 仅是 **4 项已见指令桌面任务**（每项 8 次配对试验，共 32 次），且**把 WAM 彻底禁用、只跑 Harness（GPT-6.1-sol + 15 项技能 + 21 个工具）就已经达到 25/32（78.1%）**，加上 20B WAM 只多成功 4 次（+12.5 个百分点）。
     - **全部 6 项桌面任务**（含 2 项未见指令）：WAM 单独 `7/48`（14.6%）→ 无 WAM 的 Harness `29/48`（60.4%）→ 完整系统 `32/48`（66.7%），加上 WAM 仅多成功 3 次（+6.25 个百分点）。
     - **44%→63%（31/71→45/71）** 的 V1→V6 迭代对照并非在 13 台/18 项上评测，而是在 **5 台同型号机器人、同一栋楼、10 项开发任务**（6 项桌面 28/48→32/48；4 项移动 3/23→13/23）受控子集上测得；其中 1 项桌面任务（`stand cups by size`）V6 仍为 `0/8`，1 项移动任务（`swap toy and block`）V6 仅 `1/5`。

3. **只报 V6 成功率 44%→63%，不报单次任务中位耗时暴涨 3.38 倍、中位 Token 暴涨 7.75 倍**
   - 说法：官方中文博客第 8 节与多数快讯只强调 V1→V6 总体成功率从 31/71（44%）升至 45/71（63%）。
   - 证据（Tech Report p. 51 Table 31）：V1→V6 在 71 次受控试验中，中位单次任务耗时从 **144 秒（2.4 分钟）涨到 487 秒（8.1 分钟，3.38 倍）**，中位工具调用从 **14 次涨到 62 次（4.43 倍）**，中位 Token 消耗（输入+输出，模型 `GPT-6.1-sol`）从 **0.67 M 涨到 5.19 M（7.75 倍）**。也就是说，把一次家务从 44% 磨到 63%，是以每次干活中位耗掉 **8 分钟、调 62 次工具、烧 519 万个商用 VLM Token** 换来的。

4. **“开源 1000 小时真机数据” vs 首批 288.02 小时、HF 仓库标注仍在准备上传**
   - 说法：多篇报道提“1000 小时真机数据计划”或“首批开放约 288 小时”。
   - 证据：Data Hub `overview.json` 确为 `36,688` 条 episode、`288.015` 小时、`179` 个主题；但 HF 数据集 `GensPI/Motubrain-Astribot-S1` 卡片正文第 33 行明确写着 `Release status: data files are being prepared for upload. The planned open release covers 1,000 hours...`，且仅覆盖 Astribot S1 单一本体（与雷锋网 11-26 报道所称“覆盖 21 个机器人本体”不符，数据集卡片注明 21 是同型机台编号如 `XC01`–`XC11` 等物理单机，非 21 种异构本体）。

5. **社区热度与讨论（L6，仅作线索）**
   - Hacker News（`barking heat` 2026-12-03 23:33 检索近 7 天关键词 `Motubrain`）：命中 **0 条**。
   - Reddit：`r/reinforcementlearning` 仅找到 1 条由 `u/Imaginary_Data_1070` 于 1 天前发布的介绍帖（`https://www.reddit.com/r/reinforcementlearning/comments/1yauo1c/motubrain_20_from_largescale_world_action_model/`），截至 2026-12-03 23:46 **0 条实质技术评论**。海外开发者社区尚未形成讨论热度。

---

## 夸大说法实例

1. **AppSo（网易订阅转发）**
   - URL：`https://www.163.com/dy/article/LD7814I70511CSAO.html`
   - 发布时间：2026-12-03 08:07:36（北京时间）
   - 标题段落：`生数科技开源 Motubrain 2.0，首批公开约 288 小时机器人真机数据`
   - 原句逐字：`这套系统由世界动作模型和可编辑的执行框架组成。此次开放的 200 亿参数主模型包含预训练、蒸馏、微调和评测权重，另有 80 亿参数的轻量版。在团队覆盖 13 台机器人、18 项家务的真机测试中，加入执行框架后，已见指令任务的成功率从 22% 提高到 91%。`
   - 问题：未提 CC BY-NC-SA 4.0 非商用限制；未提“可编辑的执行框架（Motubrain-Harness）”未随本次开源；把“13 台机器人、18 项家务”直接挂到“22% 提高到 91%”（实际仅 4 项桌面任务 32 次试验）；略去 487 秒 / 5.19M Token 代价。
   - 截图：`04-motubrain-media.png`

2. **爱范儿（网易订阅转发，与 AppSo 同源早报）**
   - URL：`https://www.163.com/dy/article/LD78KPFB05118O8G.html`
   - 发布时间：2026-12-03 08:18:20（北京时间）
   - 原句逐字：与上条完全一致（`在团队覆盖 13 台机器人、18 项家务的真机测试中，加入执行框架后，已见指令任务的成功率从 22% 提高到 91%。`），同样未提非商用许可与耗时代价。

3. **雷锋网（搜狐同步转载 `https://www.sohu.com/a/1106844172_114877`）**
   - URL：`https://www.leiphone.com/category/ai/0DEts3fxmZTZ7ojp.html`
   - 发布时间：2026-11-26 20:50（北京时间）
   - 标题：`直播 25 天训出一个模型，五项登顶，一群 00 后的 Physical AI 实验`
   - 原句逐字 1：`在 4 项指令已见的家庭任务、32 次配对试验中，同一个 WAM 单独执行任务时，成功率为 22%；接入 Agent 系统后，成功率达到 91%。在另外 6 项桌面任务中，成功率由 15% 提升至 67%。`（**口径错误**：6 项包含那 4 项，不是“另外 6 项”。）
   - 原句逐字 2：`随着 Agent 系统不断迭代，单次任务的平均耗时由 144 秒增加到了 487 秒，平均 Token 消耗也由 0.67M 增加到了 5.19M。`（**口径错误**：技术报告 Table 31 明确为中位数 `medians per episode`，非“平均”。）
   - 原句逐字 3：`此外，还有 Agent 框架、60 项数据质检算子及配套数据规范……`（实际 12 月 1–2 日发布的开源仓库中不含 Agent 框架代码，且全文未提非商用协议。）

4. **CSDN / AtomGit AI 社区**
   - URL：`https://tianqi.csdn.net/6b10d71c40858c2d881fcef8.html`
   - 发布时间：2026-12-03 10:41:42（北京时间）
   - 标题：`AI 日报（2026年12月3日）`（条目 3：`生数科技开源 Motubrain 2.0，含 20B 模型权重与真机数据`）
   - 原句逐字：`生数科技开源新一代物理世界通用模型系统 Motubrain 2.0，涵盖 20B 主模型权重、推理与执行代码、首批 288 小时真机操作数据、60 项数据质检算子，并公开训练过程中的经验与失败实验记录。`
   - 问题：未提 CC BY-NC-SA 4.0 非商用限制，未说明 Agent 编排框架未开源。

5. **InfoQ（仅抓取到页面标题，正文为 SPA 未渲染出）**
   - URL：`https://www.infoq.cn/news/4vFAyqkyFFlgTZossQqF`
   - 页面 `<title>`：`Motubrain 2.0 全家桶开源：模型、真机数据外，生数科技连训练经验都公开了_AI&大模型_褚杏娟_InfoQ精选文章`
   - 备注：标题即用“全家桶开源”措辞；因页面正文经 `barking fetch` 与 `opencli` 均未取到完整 DOM 文本，不作正文逐字摘录。

---

## 扫描说法勘误

1. **44%→63%（31/71→45/71）的测试规模不是“13 台/18 项”**：扫描线索写“13 台/18 项车队 RSI 是 44%→63%（31/71→45/71）”。核对 GitHub README 与技术报告 pp. 49, 52 后，13 台机器人、18 项任务、20 天、3,137 次仅是整个车队运行探索与收集日志的总规模；而 V1→V6 对比的 31/71（44%）→45/71（63%）是在 **5 台同型号机器人、同一栋楼、10 项开发任务（6 桌面 + 4 移动）** 的受控子集上测得的。
2. **首次开源时间戳在 2026-12-01 晚间（非全量 12-02）**：GitHub 仓库 `Motubrain-2.0` 建库于北京时间 `2026-12-01 22:25`，README News 写 `2026-12-01`；`Motubrain-2.0-Audition` 发布于 `2026-11-26`；中文媒体集中报道的 `12 月 2 日` 为官方对外宣布开源日期。
3. **“推理与执行代码”不含 Motubrain-Harness**：开源的是 `Motubrain-2.0`（WAM 推理代码）与 `RealWorldInference`（真机底层控制客户端/服务端），并不包含驱动 91% 成功率与 RSI 循环的 `Motubrain-Harness` 智能体框架代码。

---

## 对读者

- **商业团队 / 创业公司不能直接商用**：`Motubrain-2.0` 代码、全部 11 个模型权重、`RealWorldInference`、`Motubrain-2.0-Audition` 质检算子及 `Motubrain-Astribot-S1` 数据集均为 **CC BY-NC-SA 4.0**（非商用、相同方式共享）；其依赖的深度几何编码器 `DA3-LARGE-1.1` 权重也是 **CC BY-NC 4.0**（`Motubrain-2.0` README 与各仓库 `LICENSE`）。
- **个人研究者本地部署门槛**：
  - 20B 主模型 `Base` BF16 权重 `39.05 GB`，独立 MXFP8 权重约 `24.2 GB`（不含运行时显存缓冲）；8.33B `Nano-Base` BF16 权重 `16.68 GB`、MXFP8 `10.34 GB`（HF 模型卡、`docs/usage.md`）。
  - 还须额外下载 3 个冻结外部编码器（`Wan2.2-TI2V-5B` VAE、`google/t5gemma-9b-9b-prefixlm-it`、`DA3-LARGE-1.1`），卸载到主机内存需约 `18.4 GiB` 固定内存；其中 `T5Gemma` 须先在 Hugging Face 申请授权并 `hf auth login` 才能下载（HF Base 模型卡、`docs/usage.md`）。
  - 32 GB 显存单卡跑 20B MXFP8 需开启 `--encoder-offload` 或将编码器放到 CPU/第二张卡，且 MXFP8 需 **Blackwell 架构 GPU（如 RTX 5090）** + FlashInfer 0.7.5 + CUDA 编译工具链；BF16 实时分块（RTC）官方适配清单仅列 **B200 / L20D + Linux + CUDA 13 + PyTorch 2.9+**（`docs/usage.md`、`docs/Nano/astribot-s1.md`）。
  - 真机开箱适配目前仅提供 **Astribot S1** 与 **AgileX PiPER** 两款机器人本体，其他机型需自写 profile、标定外参与控制器映射（`Motubrain-2.0` README、`docs/usage.md`）。
  - `Nano-Base` 目前仅支持原生 Motubrain 后端，尚未接入 SGLang Diffusion 或 vLLM-Omni（`Motubrain-2.0` README News）。
- **普通非机器人开发者**：本次发布面向具身智能研究与机器人本体部署，不涉及面向大众的消费级产品或通用聊天模型，日常工作流不受影响。
