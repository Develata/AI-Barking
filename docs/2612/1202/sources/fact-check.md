# 1202 期事实清单

结果只用 ✅ 已对照一手来源 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。时间一律北京时间（UTC+8）。取证：A 组 `evidence-a.md`、C 组 `evidence-c.md`（Antigravity subagent / Gemini），B 组原由子代理完成全部核心网页存档与渲染后因服务端 503 中断，由主执行方（Gemini）接手完成截图裁切与 `evidence-b.md` 整理。主执行方于 2026-12-03 23:37–2026-12-04 00:05 对全部高风险数字与引文回 `sources/` 一手文本存档及截图逐字核对。

**级别写法**：生数科技 GitHub 仓库/LICENSE/技术报告/HF 模型卡、OpenAI/Anthropic/Cloudflare 官方声明页与官方社媒帖、ONCD/NSA/CISA 联合声明、C 组各公司官方博客与研究页均为 L1；WireGuard 创始人 Jason Donenfeld 邮件列表原文与 Cloudflare CEO 个人社媒帖为 L2；AppSo、爱范儿、InfoQ（含网易转载）等中文媒体稿件标 L4/⚠️（仅支持“该媒体标题/原句如此”的归属，研究与技术事实均由 L1/L2 一手来源支持）。

## 一、生数：公开机器人模型代码权重（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 标题：生数自测加模型91%，纯代理也78% | L1 | ✅ | 技术报告 `a-tech-report.pdf` p.50 Table 29（`a-tech-report.txt:2834–2853`、图 `02-motubrain-table.png`）：4 项已见指令桌面任务 `Pretrained Motubrain 2.0 (zero-shot)` 7/32（22%）、`Agent without WAM` 25/32（78.1%→78%，规划器 `GPT-6.1-sol`）、`Agent with WAM` 29/32（90.6%→91%） | 第二轮反向核验 BLOCKER 1 后改定稿，明确同属生数自测、比较代理加不加模型 |
| 省流：生数公开机器人模型代码权重；报告自测4项已见指令桌面任务，代理加模型91%、不加模型78%，主仓库与已核权重禁商用 | L1 | ✅ | `a-github-readme-raw.txt:351–353`、`a-github-license-raw.txt`（图 `01-motubrain-license.png`）、Table 29（图 `02-motubrain-table.png`） | Data Hub 站点代码与其所列算子适用 Apache 2.0（`a-data-hub-readme.txt:41–42`），独立 Audition 仓库及配套规范为 CC BY-NC-SA 4.0（`a-audition-readme.txt:255`），故限定为“主仓库与已核权重禁商用” |
| 12月1日起，生数公开200亿主模型、83.3亿 Nano 及推理代码；此前公开60项质检算子，另公布288小时语料统计 | L1 | ✅ | `a-github-readme-raw.txt:31,154` 记 `2026-12-01` 发布推理代码与权重、列 Nano 为 8.33B；`a-hf-base-card.txt`（20B）；`RealWorldInference` 仓库；`a-audition-readme.txt` 记 11-26 发布 60 项质检算子；`a-data-hub-overview.txt:904` 记 288.015 小时（36,688 episodes）语料统计 | 第二轮 NEEDS_VERIFICATION 1 后保留至官方支持的日期粒度“12月1日起”并改引主 README 第 154 行 |
| 报告自测4项已见指令桌面任务：模型单跑22%，纯代理78%，加模型91%；10项受控任务 V1 至 V6 为44%升至63% | L1 | ✅ | Table 29（`a-tech-report.txt:2834–2853`、图 `02-motubrain-table.png`）：4 项已见指令桌面任务 `7/32`（22%）、`25/32`（78%）、`29/32`（91%）；Table 32（图 `02-motubrain-table.png`）：10 项受控任务六个快照 V1 `31/71`（44%）→V6 `45/71`（63%） | 第二轮 BLOCKER 1 与视觉复核后写清“4项已见指令桌面任务”与三组设置 |
| 对你：主仓库、已核权重与数据集卡禁商用；Base 的 BF16 权重39.05 GB，官方提供两款真机部署指南 | L1 | ✅ | `a-github-readme-raw.txt:37–44,351–353`、`a-github-license-raw.txt`、`a-hf-base-card.txt`（BF16 39.05 GB）、`a-hf-dataset-card.txt` 均标 `CC BY-NC-SA 4.0`；官方 README 提供 Astribot S1 与 AgileX PiPER 两款真机部署指南 | 第二轮 SHOULD_FIX 2 与视觉复核后删“普通人用不上”、改“两款真机部署指南”、限定 Base 的 BF16 权重 |
| 吠点①：AppSo、爱范儿把“13台、18项家务”与已见指令91%并列 | L4 | ⚠️ | `a-media-163-1.txt:487`（AppSo 网易号，北京 12-03 08:07，图 `04-motubrain-media.png`）、`a-media-163-2.txt:487`（爱范儿网易号，12-03 08:18）原句：“在团队覆盖 13 台机器人、18 项家务的真机测试中，加入执行框架后，已见指令任务的成功率从 22% 提高到 91%。” | 仅支持媒体原句归属 |
| 吠点①：报告里4项桌面任务模型单跑22%（7/32）、纯代理（用 GPT-6.1-sol）已78%（25/32）、加模型91%（29/32），44%至63%测于5台10项（31/71至45/71） | L1 | ✅ | Tech Report pp.49–52 Tables 29/31/32（`a-tech-report.txt:2834–2931`，图 `02-motubrain-table.png`、`03-motubrain-duration.png`） | 13 台/18 项/20 天/3,137 次仅是整个车队探索与收集失败日志的总规模 |
| 吠点②：InfoQ 标题称“全家桶开源” | L4 | ⚠️ | `a-media-infoq.html:7` `<title>` 逐字含“Motubrain 2.0 全家桶开源” | 仅支持标题归属 |
| 吠点②：主仓库与已核模型卡禁商用，所核主仓库快照无代理框架，数据集页标文件待上传 | L1 | ✅ | `a-github-license-raw.txt`、`a-hf-base-card.txt` 为 CC BY-NC-SA 4.0；`a-github-tree.json` 未截断快照共 108 个条目（91 个文件），路径中不含 `Motubrain-Harness`；`a-hf-dataset-card.txt:33` 写 `Release status: data files are being prepared for upload.` | 第二轮 SHOULD_FIX 2 后限定至所核主仓库快照并更正条目数 |
| 吠点③：报告主推 V6 升至63%；成本表71次试验（含成败）单回合中位数：耗时144至487秒（约8分），工具14至62次，词元（含输入输出）67万至519万 | L1 | ✅ | Tech Report p.51 Table 31（`a-tech-report.txt:2880–2889`、图 `03-motubrain-duration.png`）：`All (71 episodes)` 中位数（`successful and failed (GPT-6.1-sol)`）Wall time `144`→`487 s`，Tool calls `14`→`62`，Tokens（输入+输出）`0.67`→`5.19 M` | 第二轮 SHOULD_FIX 3 与视觉复核后改“成本表”并用“单回合中位数”统领三项 |

## 二、八巨头联署与 WireGuard 研新版（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 省流：八巨头联署促升级后量子加密；美三机构当前评估近期进展对所涉密码尚无广泛即时威胁，WireGuard 新版仅开始研究 | L1 / L2 | ✅ | `b-openai-pqc.txt`、`b-nsa-joint.txt:44`、`b-wireguard-mail.txt` | 见下各行 |
| 官网标12月2日，OpenAI、Anthropic 等八家联署，支持加速迁向 NIST 后量子标准（Cloudflare 官号多列 SpaceX） | L1 | ✅ | `b-openai-pqc.txt`（标 `December 2, 2026`，八家：Amazon、Anthropic、Apple、Cloudflare、Google、Microsoft、OpenAI、Oracle；图 `13-pqc-joint-statement.png`）；`b-x-cloudflare-ceo-main.json` 内嵌 Cloudflare 官号帖（北京 12-03 11:23:39）列 9 家含 SpaceX | 官网仅标日期未给时刻；Anthropic 官号发帖北京 12-03 11:18:54 |
| 北京时间12月3日凌晨，加密软件 WireGuard 创始人发邮件称开始研究 v2 | L2 | ✅ | `b-wireguard-mail.txt`（图 `15-wireguard-v2-mail.png`）：`Wed Dec 2 21:05:49 UTC 2026`（北京 12-03 05:05:49）“Moving forward, I've already begun investigating updating the protocol for a WireGuard v2.” | 视觉复核 SHOULD_FIX 后补“北京时间12月3日凌晨” |
| 对你：联署称将协助组织与政府迁移；创始人称，能安全离线交换时可启用256位预共享密钥 | L1 / L2 | ✅ | `b-openai-pqc.txt:46`、`b-wireguard-mail.txt:29–34` | |
| 吠点①：网易转 InfoQ 称 HTTPS、SSH 加密恐被破解 | L4 | ⚠️ | `b-media-163.txt`（北京 12-03 20:53）标题：“突发！Anthropic、OpenAI等八大科技巨头罕见联合声明，HTTPS、SSH背后加密方法恐被破解” | 仅支持标题归属 |
| 吠点①：联署仅两句，美三安全机构官网标12月2日声明，当前评估近期前沿模型进展对所涉现役密码尚无广泛即时威胁 | L1 | ✅ | `b-openai-pqc.txt` 全文两句；`b-nsa-joint.txt:44`（图 `14-pqc-agency-risk.png`，标 `Dec. 2, 2026`）“Our current assessment, in consultation with these technology companies, is that recent SI advances do not present an immediate and widespread threat to that cryptography.” | 视觉复核 SHOULD_FIX 后补回“近期” |
| 吠点②：Cloudflare CEO 称听过简报且是大事，但暂难公开全部细节；联署与三机构未给受影响算法、成本、期限及与 Anthropic 论文关联 | L1 / L2 | ✅ | `b-x-cloudflare-ceo-main.json`（北京 12-03 11:25:12，1,118 万浏览）；`b-openai-pqc.txt` 与 `b-nsa-joint.txt` | |
| 吠点③：创始人只称已开始研究新版，坦言兼顾原特性难，该邮件未给 v2 规范或软件，未称现役已破 | L2 | ✅ | `b-wireguard-mail.txt:43–55`（图 `15-wireguard-v2-mail.png`） | |

## 三、速览（C 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| OpenAI 签 SpaceX，Grok Build 续供模型，未给商业条款 | L1 | ✅ | `c-1-openai-spacex.txt:44–46`（12/2 更新）“We’ve reached a new agreement with SpaceX that keeps OpenAI models available in Grok Build (formerly Cursor)” | 官方未给时刻；11/12 已临时延长 |
| 谷歌发 Gemini-4-Live 预览，音色复刻限 API 第3档项目 | L1 | ✅ | `c-2-google-gemini4-live.txt:735,791`（北京 12-03 01:00）“In preview in Antigravity, Google AI Studio, and the Gemini Live API”；“custom voice replication is also available to Tier 3 projects in the Gemini API” | 第二轮反向核验与视觉复核 BLOCKER 后改为“音色复刻限 API 第3档项目”并删去缺评估条件的 0.39 秒；HN 50732125 129 分/23 评 |
| OpenAI 开放 Dots，企业免至1/13，Work/Codex 计额 | L1 | ✅ | `c-3-openai-dots.txt:270,286`（Dec 2, 2026）“available globally on Plus, Pro, Business Standard, and Business Premium plans… Enterprise teams can try dots at no additional charge through January 13, 2027… ChatGPT Work and Codex threads started by a dot still count toward your existing usage allowances” | 第二轮 SHOULD_FIX 4 与视觉复核后补截止日（2027-01-13）并收紧为 Work/Codex 计额 |
| GitHub 内部数据称1-10月检出超2亿漏洞，同比增100%，未归因 AI | L1 | ✅ | `c-4-github-200m-vulns.txt`（北京 12-03 02:30）“From January to October 2026, GitHub detected over 200 million vulnerabilities, based on internal data. This represents a 100% increase year over year” | 未拆可利用比例与重复告警，未归因 AI 写代码 |
| AWS 在客户机房建运专用设施，经 Bedrock 供获批地区跑 Claude | L1 | ✅ | `c-5-aws-anthropic-claude.txt:269,293`、`c-5-aws-anthropic-amazon.txt`（北京 12-02 22:00）“dedicated deployment that AWS builds and operates… served through Amazon Bedrock… available in approved geographies” | 第二轮 SHOULD_FIX 5 后修正主客分工；非公开权重自托管；Amazon 为 Anthropic 投资方 |
| SGLang 分页：自测单卡+NVMe 热身后单请求解 DeepSeek-V4 | L1 | ✅ | `c-6-sglang-paged-experts.txt:102,124,136,227`（Dec 2, 2026）“with an NVMe drive behind host RAM, DeepSeek-V4-Flash (167 GB) runs at 13.0 tok/s on the same card with 62 GB of RAM”；“Decode is one request at a time after warm-up” | 第二轮 SHOULD_FIX 6 后保留模型、NVMe、热身与单请求并删速度数字（详配：RTX 5070 Ti 16GB + 62GB 内存 + PCIe 5.0 NVMe，13.0 tok/s，首 token ~8.9s） |

不收：C7 Anthropic 用户能力感 6 个月随访（已完整存档，6 条 L1 速览加 2 条主帖已达 8 条，优先留给更直接的产品与工程发布）。

## 四、批注译注

五张批注底图的原始截图均捕获于北京时间 `2026-12-03 23:44–23:59`（见 `capture-log-a.md`、`capture-log-b.md`），页脚存档日期均记 `2026-12-03 存档`。

| 批注 · 译注 | 原句 | 印图译注 | 结果 | 备注 |
|---|---|---|---|---|
| motubrain-license 图题与页脚 | — | 图题「Motubrain-2.0 仓库 · LICENSE 文件」；页脚「来源：github.com 原文截图（2026-12-03 存档）」 | ✅ | 底图 `motubrain-license-raw.png` = `01-motubrain-license.png` |
| motubrain-license ① | Attribution-NonCommercial-ShareAlike 4.0 International | 署名-非商业性使用-相同方式共享 4.0 国际许可协议。 | ✅ | 视觉复核 SHOULD_FIX 后删括号解释 |
| motubrain-table 图题与页脚 | — | 图题「Motubrain-2.0 技术报告 · Table 29 与 Table 32」；页脚「来源：motubrain.com 原文截图（2026-12-03 存档）」 | ✅ | 底图 `motubrain-table-raw.png` = `02-motubrain-table.png` |
| motubrain-table ① | Agent without WAM 25/32 29/48 | 不带世界动作模型的纯代理：4 项已见指令任务 25/32（78%），全部 6 项桌面任务 29/48（60%）。 | ✅ | Table 29 原表 |
| motubrain-table ② | Agent with WAM 29/32 32/48 | 带世界动作模型的完整代理：4 项已见指令任务 29/32（91%），全部 6 项桌面任务 32/48（67%）。 | ✅ | Table 29 原表 |
| motubrain-table ③ | All / 31/71 / 45/71 | 10 项受控开发任务合计：V1 为 31/71（44%），V6 为 45/71（63%）。 | ✅ | 视觉复核 SHOULD_FIX 后收窄高亮至 All、31/71、45/71 三处 |
| motubrain-cost 图题与页脚 | — | 图题「Motubrain-2.0 技术报告 · Table 31 耗时与词元消耗」；页脚「来源：motubrain.com 原文截图（2026-12-03 存档）」 | ✅ | 底图 `motubrain-cost-raw.png` = `03-motubrain-duration.png` |
| motubrain-cost ① | Successes is a count; the other rows are medians per episode over all counted episodes of the controlled suite, successful and failed (GPT-6.1-sol). | 成功数为计数；其余各行均为受控测试集全部计入回合（含成功与失败）的单回合中位数，规划器为 GPT-6.1-sol。 | ✅ | 视觉复核 SHOULD_FIX 后前移起点含 Successes is a count |
| motubrain-cost ② | Wall time (s) 144 487 | 71 次受控试验单回合中位耗时从 V1 的 144 秒涨至 V6 的 487 秒。 | ✅ | Table 31 原表 |
| motubrain-cost ③ | Tokens (M) 0.67 5.19 | 同表 71 次受控试验单回合中位词元（表注写明含输入与输出）从 V1 的 0.67 M 涨至 V6 的 5.19 M。 | ✅ | 视觉复核 SHOULD_FIX 后注明“表注写明含输入与输出” |
| pqc-agency-risk 图题与页脚 | — | 图题「美方三安全机构 · 联合声明风险评估段」；页脚「来源：cisa.gov 原文截图（2026-12-03 存档）」 | ✅ | 底图 `pqc-agency-risk-raw.png`（裁自 `14-pqc-agency-risk.png`） |
| pqc-agency-risk ① | Our current assessment, in consultation with these technology companies, is that recent SI advances do not present an immediate and widespread threat to that cryptography. | 经与这些科技公司磋商，我们当前的评估是：近期前沿模型（原文称 SI）进展不构成对所涉现役密码技术的广泛且即时威胁。 | ✅ | `b-nsa-joint.txt:44` |
| wireguard-v2 图题与页脚 | — | 图题「WireGuard 邮件列表 · 创始人公开说明」；页脚「来源：lists.zx2c4.com 原文截图（2026-12-03 存档）」 | ✅ | 底图 `wireguard-v2-raw.png` = `15-wireguard-v2-mail.png` |
| wireguard-v2 ① | WireGuard has a 256-bit pre-shared key option. | 现有 WireGuard 已提供 256 位预共享密钥（PSK）选项。 | ✅ | `b-wireguard-mail.txt` |
| wireguard-v2 ② | Moving forward, I've already begun investigating updating the protocol for a WireGuard v2. | 展望后续，我已开始研究如何为 WireGuard v2 更新协议。 | ✅ | 第二轮 SHOULD_FIX 7 后改为“如何为 WireGuard v2 更新协议” |

## 卡片日期

`date = "12月4日"`：预计发布日（北京）。

## 反向核验与视觉复核

复核方：GPT（Codex CLI，`gpt-6.2-sol`，`barking review --reverse/--visual --reviewer codex --run`，medium），与主执行方（Gemini）及取证子代理（Gemini）分属不同模型家族，复核方已按跨家族要求逐行核对事实清单与存档。

### 第一轮反向核验（北京 12-04 00:15）

报告存于系统临时目录 `barking-review/1202/reverse-report.md`（4 BLOCKER、11 SHOULD_FIX、3 NEEDS_VERIFICATION），全部采纳修复（详见上文各行备注）。

### 视觉复核（北京 12-04 00:46）

报告存于 `barking-review/1202/visual-report.md`（1 BLOCKER、11 SHOULD_FIX、1 NICE_TO_HAVE）：

- **BLOCKER**（`02-roundup.png` 第 4 条「API 定制限三档」误写开放对象与功能）：采纳，改为「谷歌发 Gemini-4-Live 预览，音色复刻限 API 第3档项目」并同步事实清单。
- **SHOULD_FIX 1–11**：采纳 10 项（省流补自测与已核权重、统一改“4项已见指令桌面任务”、Dots 补截止日、删事件卡“普通人用不上”、吠点③“单回合中位数”统领三项、license 译注删括号、Table 32 高亮收窄至 All/31/71/45/71、Table 31 译注①前移含 Successes is a count、主帖二补“北京时间12月3日凌晨”、吠点①补回“近期”）；`06-motubrain-table.png` 页边编号②微偏移属 `barking card` 自动排布，不改动模板。
- **NICE_TO_HAVE**（`11-wireguard-v2.png` 缩小上下文范围）：保留完整邮件上下文以确保原文证据完整，不裁。

### 第二轮反向核验（北京 12-04 00:48）

报告存于 `barking-review/1202/reverse-report-2.md`（2 BLOCKER、7 SHOULD_FIX、3 NEEDS_VERIFICATION）：

- **BLOCKER 1**（标题与省流/事件卡需明确同属生数自测、比较代理加不加模型及三组设置）：采纳。标题改为「生数自测加模型91%，纯代理也78%」（同步以选中 A 组封底用 Codex 图像编辑只替换标题文字），省流、事件卡与吠点①全部同步补齐“4项已见指令桌面任务”与三组分子分母。
- **BLOCKER 2**（Gemini 速览“API 定制限三档”及 0.39 秒缺测试条件）：采纳，同视觉复核 BLOCKER 改为「谷歌发 Gemini-4-Live 预览，音色复刻限 API 第3档项目」。
- **SHOULD_FIX 1–7**：全部采纳（区分 Data Hub Apache 2.0 与 Audition CC BY-NC-SA 4.0、删“普通人用不上”与“开箱”改为官方两款真机部署指南并限定 Base BF16 与所核主仓库快照、吠点③改“成本表”与单回合中位数统领、Dots 补截止日与 Work/Codex 计原额、AWS 改为在客户机房建运专用设施、SGLang 补模型/NVMe/热身/单请求并删速度数、WireGuard 译注②改为“如何为 WireGuard v2 更新协议”）。
- **NEEDS_VERIFICATION 1–3**：发布时间收紧至官方支持的日期粒度“12月1日起”并改引主 README 第 154 行；来源索引补两条 Cloudflare 原帖直链并注明使用 JSON 存档；主帖二涉美方三安全机构风险评估（涉外国政府风控点）按规范在交付终审回报中明确列出交 Develata 决定。

本轮返修仅收紧措辞、补限定词及同步换封面标题文字，未新增未经核验的事实，按 `EDITORIAL.md` 收敛规则由主执行方对照事实清单逐项自查、重渲卡片并验收封面后收尾。
