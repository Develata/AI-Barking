# 1224 期 C 组取证：速览一手核验

> - **取证范围**：速览 7 条非主帖条目。C 组由主执行方（Qoder / MiniMax 家族）用 `barking fetch` 直接完成（未派子代理），存档名 `c-*`；C2 的原帖存档在 B 组清单内（`b-musk-grok48-fxtwitter.json`）。
> - **取证时间**：北京时间 2026-12-26 02:49–02:53（UTC+8，本机时区）。
> - **本地存档根目录**：`docs/2612/1224/sources/`。
> - **抓取日志**：`c-fetch-log.jsonl`（16 条：14 条 ok、2 条 blocked）、`c-list.tsv`–`c-list4.tsv`、`c-digest.md`。
> - **超 1 MB 检查**：`c-openai-eci.html` 2,009,208 B 超 1 MiB，不入 Git、走 OpenList；派生文本 `c-openai-eci.txt` 37,719 B / 559 行未超。其余均未超。
> - **查重**：`daily-scan.md`“近 3 天速览已收”与“已发过”逐条比对，重复项见文末排除项。
> - **本组不截图**，只存档与摘句。

## 说法核对表

| # | 条目 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 单位、分母、条件与时区 | 状态 |
|---|---|---|---|---|---|---|
| C1 | Z.ai 在 Hugging Face 放出 GLM-5.4 权重：754B 总参数、约 32B 激活、1M 上下文，许可标注为 other | L1 + L3 | https://huggingface.co/zai-org/GLM-5.4 ；`c-glm54-hf.txt` L102、L332。https://vllm.ai/blog/2026-12-23-glm54-day0 ；`c-vllm-glm54.txt` L16、L48、L52、L54、L80、L86、L92、L100、L116、L184 | HF：`License: other`；`754B params`。vLLM（页面署期 `December 23, 2026`）：`vLLM supports GLM-5.4, Z.ai's new multimodal MoE: 754B total parameters, about 32B active, and a 1M-token context. GLM-5.4 runs the 28 layers in the middle of its decoder twice, so each token goes through 106 layers of compute while the checkpoint stores 78.`；`754B total, ~32B active, 1M context. A GLM-5-series MoE (256 routed experts plus one shared, 8 active per token), with DSA sparse attention, a vision encoder and an MTP head.`；`Context1M (1,048,576)`；`Ascend doesn't support single-node serving of GLM-5.4 yet.` | 参数为总参/激活参两说；上下文 1,048,576 token；26 prelude + 28 looped（跑两次）+ 24 coda = 78 存层、106 执行槽；吞吐为 vLLM 在 GB300 MXFP8 下的 P90 465 token/s 单会话、AgentX 负载每 GPU 65K token/s，属第三方实测；许可 `other` 非标准开源许可，速览写“放出权重”不写“开源” | 已找到 |
| C2 | 马斯克称 Grok 4.8 改用 1.8T looped，取代 1.7T unlooped，正在强化学习，圣诞后不久至少发一个 beta；3.6T looped 已开训、约 20 天完成 | L2 | `https://api.fxtwitter.com/elonmusk/status/2136222634945790377` ；`b-musk-grok48-fxtwitter.json` | `We decided to go with the 1.8T looped model for Grok 4.8, as it far outperformed the 1.7T unlooped. The 1.8T is now in RL and climbing. Will release at least a beta version of it shortly after Christmas.`；`The 3.6T looped model has started training and has a lot more unique training data. About 20 days to completion.` | `created_at` 为 `Thu Dec 24 22:08:59 +0000 2026`，即北京时间 12-25 06:08；抓取时刻快照 50,395 赞 / 7,281,342 浏览；`far outperformed`（远超）为本人说法，无基准、无模型卡、无定价、无确切日期；`at least a beta version`（至少一个 beta） | 已找到 |
| C3 | OpenAI 更新 OECI 口径：纳入 7 个此前未公开的内部模型；OpenAI 模型最高 OECI 分 2025 年约 +9 分、2026 年再约 +22 分；10-18 至 11-24 按 API 标价折算的日均用量中位数降 44%，混合 token 用量中位数升 3% | L1 | https://openai.com/index/research-acceleration-jagged-frontier/ ；`c-openai-eci.txt` L70、L72、L78、L122、L303 | `Update on December 23, 2026: We are sharing an interim update to our November report.`；`The most significant update is to OpenAI ECI, our aggregate measure of model capabilities, which now includes seven previously unpublished internal models alongside our latest public releases.`；`After including this additional data, we find that the highest OECI score achieved by an OpenAI model increased by approximately 9 points in 2025, and that it increased by a further 22 points in 2026.`；`From Oct 18 to Nov 24, median daily usage valued at API list prices fell 44%, while median blended token usage rose 3%. These figures do not measure OpenAI's internal costs or customer spending.` | OECI 是 OpenAI 自家聚合指标（`our aggregate measure of model capabilities`），标注自报；+9/+22 的主体是“OpenAI 模型取得的最高 OECI 分”，不是全体模型；44% 与 3% 的区间为 10-18 至 11-24（28 天），且按 API 标价折算，官方注明不代表内部成本或客户支出；同页写明用量口径只覆盖交互式使用，不含自动化研究项目的推理量 | 已找到 |
| C4 | OpenAI 称已改进 ChatGPT 与 Codex 的声音生成，可生成并叠加音效、环境声、器乐与人声，立体声高保真 | L1 | `https://api.fxtwitter.com/OpenAIDevs/status/2135893530501685493` ；`c-openai-voice-fxtwitter.json` | `We've improved sound generation in ChatGPT and Codex.`；`Generate and layer realistic audio effects, ambience, instrumental music, and speech in high-fidelity stereo for your games, videos, and worlds.` | `created_at` 为 `Thu Dec 24 00:21:15 +0000 2026`，即北京时间 12-24 08:21；抓取时刻快照 18,363 赞 / 5,030,454 浏览；帖子附一条演示视频（未下载、未存档）；未给可用范围、参数、时长上限或定价 | 已找到 |
| C5 | 蚂蚁（Venus Team, Ant Group）开源 Agent-Venus 两个多模态 MoE 智能体模型 125BA6B 与 35BA3B | L1 | https://github.com/inclusionAI/Agent-Venus ；`c-venus-gh.txt` L208、L309、L313、L316、L344、L346、L359–L366、L392。https://huggingface.co/inclusionAI/Agent-Venus-125BA6B ；`c-venus-hf.txt` L120 | `Agent-Venus is a family of efficient, intrinsically safe multimodal MoE agents supporting tool use, skill following, terminal coding, file operations, browser use, agentic search, and computer use.`；`Venus Team, Ant Group`；`Apache-2.0 license`；`Agent-Venus-125BA6B ranks first outright on 17 of 20 capability benchmarks and shares first place with Agent-Venus-35BA3B on Skill-Use (76.3%). The 35B model outperforms Qwen4-35B-A3B on 19 benchmarks and ties it on WebArena-Verified.`；`Across 10 behavioral safety benchmarks, 125BA6B scored 85.6 and 35BA3B scored 81.6. Both exceeded the highest baseline score of 80.5.`；`These examples are based on configuration checks. End-to-end GPU inference has not been verified.` | 仓库许可 Apache-2.0，HF 上 125BA6B 的许可为 `qwen-community-1.0`（两者不同，速览写“仓库 Apache-2.0”）；基座为 Qwen3.8-Flash-Next（125BA6B）与 Qwen4-35B-A3B（35BA3B）；跑分为官方自报（`ranks first outright on 17 of 20`），未注明评测方；官方注明示例仅做过配置检查、端到端 GPU 推理未验证；技术报告 arXiv 2612.39625 | 已找到 |
| C6 | 公开信指控 Alpöge 把约 1458 万行混淆过的 Lean 代码送审，宣称证明 ABC、Vojta、ERH 等 | L1 | https://mathandcobb.org/cosign/ ；`c-leanslop-cosign.txt` L35、L51、L61、L63 | `The latest and last drop in the bucket is that he has released the 14.5M lines of Leanslop files for the proofs Claude found of ABC, Vojta, ERH, etc., in a highly obfuscated way that makes even the Lean unreadable to a human, unless a model is used to crack the codenames that have been given to the theorems therein.`；`And then on Dec 12 Alpöge sent the Lean proofs to Drew Sutherland to be verified. No human readable proof in sight, just 14.5M lines of Leanslop.`；`not just Lean, but obfuscated Lean, deliberately stripping names of folders, files, and theorems in Lean, replaced by random strings in order to make the code harder to understand.` | 14.5M 行为公开信自述规模；指控方为公开信作者（康涅狄格大学数学家 Álvaro Lozano-Robledo），被指控方为 Levent Alpöge 与 Anthropic，均为主张者；送审日期 12-12、接收人 Drew Sutherland（MIT）；签名列表由脚本加载（存档文本 L25 为 `Loading signatures…`、L27 说明人工审核后显示），**签名数未核实，不写入正文与速览**；内部标“风控” | 已找到 |
| C7 | 据 CyberScoop 报道，SOCRadar 研究称 AI 智能体攻击或探测了 51 个美国政府机构，并在 3 家国防供应商系统上执行代码 | L4 | https://cyberscoop.com/exposed-servers-artex-ai-agents-target-us-government-defense-suppliers/ ；`c-cyberscoop-artex.txt` L99、L118、L120、L122、L124、L128、L132、L140 | `Autonomous AI agents running an open-source hacking framework attacked or probed 51 U.S. government organizations and broke into defense suppliers, according to research published Wednesday by SOCRadar.`；`agents executed code on systems belonging to three defense suppliers`；`On a Defense Department software-development platform, agents registered under false identities, one posing as an Air Force colonel, enrolled in multi-factor authentication and obtained access tokens, though the accounts remained low-privileged`；`The company did not attribute the campaigns to one particular group` | ⚠️ 一手报告页 `socradar.io/blog/artex-ai-pentest-consoles-us` 与 `socradar.io/research/artex-agents-us-government-networks/` 均 Cloudflare 403，未绕过；只能按 L4 写“据 CyberScoop 报道”，并注明研究发布于周三（12-23）；51 家是“攻击或探测”口径（`attacked or probed`），不是“被攻破”；1,852 台暴露控制台为 11-04 检索、23,755 台主机/103 国（美国 5,840）为 12-21 计数；SOCRadar 未归因；内部标“风控” | 部分支持 |

## 速览一句事实（供 `cards.toml` 与正文使用）

1. **GLM-5.4**：Z.ai 放出 GLM-5.4 权重，754B 总参数、约 32B 激活、1M 上下文，许可标注为 other。
2. **Grok 4.8**：马斯克称 Grok 4.8 改用 1.8T looped、正在强化学习，圣诞后不久至少发一个 beta，未给基准。
3. **OpenAI OECI**：OpenAI 更新 OECI 口径，纳入 7 个此前未公开的内部模型，自家最高分 2025 年约 +9 分、2026 年再约 +22 分。
4. **OpenAI 声音生成**：OpenAI 称已改进 ChatGPT 与 Codex 的声音生成，可叠加音效、环境声、器乐与人声。
5. **Agent-Venus**：蚂蚁开源 Agent-Venus 两个多模态 MoE 智能体模型 125BA6B 与 35BA3B，仓库许可 Apache-2.0。
6. **Leanslop**：公开信指控 Alpöge 把约 1458 万行混淆过的 Lean 代码送审，宣称证明 ABC、Vojta 等。
7. **ARTEX**：据 CyberScoop 报道，SOCRadar 称 AI 智能体攻击或探测了 51 个美国政府机构，并在 3 家国防供应商系统上执行代码。

## 关键发现与夸大点

1. **C7 只能停在 L4**：扫描里“1 家确认被攻破、2 家未授权访问、2 家确认暴露、167 家只在目标名单”出自 SOCRadar 报告的 Key Takeaways，两个 URL 都被 Cloudflare 质询挡住，未绕过，因此这组数字不写入正文与速览。可用的只有 CyberScoop 逐字复述的几句，且 51 家是“攻击或探测”。
2. **C6 的签名数不可核**：签名列表由脚本加载，存档文本里只有 `Loading signatures…`，扫描写的 547 人未核实，速览不写人数。
3. **C1 的许可不是标准开源**：HF 页 `License: other`，速览写“放出权重”，不写“开源”。
4. **C5 有两套许可**：GitHub 仓库 Apache-2.0，HF 上 125BA6B 为 `qwen-community-1.0`；跑分为官方自报，且官方自己注明端到端 GPU 推理未验证。
5. **C3 的 44% 与 3% 有官方免责**：`These figures do not measure OpenAI's internal costs or customer spending`，且按 API 标价折算、只覆盖交互式用量。速览只取“纳入 7 个内部模型 + 最高分 +9/+22”，不引 44%。
6. **C2 没有任何外部验证**：`far outperformed` 是本人说法，无基准、无模型卡。速览写“马斯克称”，不写“性能远超”。
7. **扫描说法勘误**：扫描写 GLM-5.4 “开源权重”，本次核对 HF 许可为 `other`，改为“放出权重”；扫描写 Grok 4.8 “1.8T looped 取代 6 天前敲定的 1.7T unlooped”，原帖只说 `far outperformed the 1.7T unlooped`，未提“6 天前敲定”，该时间线出自二手报道，不写入速览。

## 排除项及理由

- 阿姆斯特丹法院 Meta 智能眼镜停售 —— 1223 期主帖第二条已发。
- Neutrino-2、CMU FlashCUA、Inkling 2、混元 Hy4.1 flash、Ling-Harness、David Jordan/Anthropic golden library、Pydantic registry、SmartThings —— 1223 期速览已收。
- Kimi K3.2 Flash 调价 —— 1221 期速览已收。
- 英伟达 2026 年投资至少 700 亿美元、参与 148 轮融资 —— 只有 IT之家转述 CNBC（`c-ithome-nvidia.txt`），未取得 CNBC 原文与英伟达 10-Q，属 L5，不进速览。
- 黄仁勋“英伟达将成为前沿 AI 模型公司”、SK 海力士约 100 亿美元外部基金 —— 一手分别是播客视频与监管文件，本期未取到可逐字核对的原文，不进速览。
- 吴永辉离职传闻、Harvard/Science 医疗建议研究、WebsiteBench、Anthropic 自我改进限速 —— 无一手材料或无平台级热度，不硬凑。

## 抓取失败 / 未完成

- `c-socradar-artex`（`socradar.io/blog/artex-ai-pentest-consoles-us`）：HTTP 403，Cloudflare 质询（含 `_cf_chl_opt`），未绕过。
- `c-socradar-research`（`socradar.io/research/artex-agents-us-government-networks/`）：HTTP 403，Cloudflare 质询，未绕过。
- `c-aihot-*` 五条为聚合站，仅作线索，不作依据。
- 未做的核查：C4 演示视频未下载；C5 的 arXiv 2612.39625 技术报告未抓取（速览不引跑分细项）；C6 联署人数未核实。
