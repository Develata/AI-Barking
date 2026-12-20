# 1219 期选题与取证说明

## 选题拍板（2026-12-20 23:32–23:50，北京时间）

- **期号**：`1219`（`barking dedup` 开期前报「最新一期 1218；新期号 1219，目录 docs/2612/1219」）。卡片页脚设 `date = "12月20日"`；遵循 1218 期起新规（停用省流卡与「省流：」行、吠点卡前置、速览图殿后、文末附 5 个 `#` 标签）。
- **主执行方**：Antigravity（Gemini 家族）。独立复核采用异家族后端 `codex`（GPT 家族，`gpt-6.2-sol`），`--executor gemini`。
- **输入材料**：
  - `/Users/develata/Documents/AI吠点归档/AI吠点-邮件-2026-12-20-1859.md`（36 小时滚动调研报告）：OpenAI Node/Python SDK 成本筛选字段（`model_families`、`api_source`）。
  - `/Users/develata/Documents/AI吠点归档/AI吠点选题扫描-1220-18.md`（选题扫描 1220-18）：OpenAI 896 页 BSD 秩猜想论文、MITNC-1.0 反制 Anthropic 许可证、生物医学博士后控诉 Opus 5.5 拒答、NPR 报道四州诉讼法庭文件、METR 14 模型 reward hacking 报告。
- **拍板方案**：2 条主帖 + 7 条非主帖速览（共 9 条，符合 7–10 条，全员 L1/L3 ✅，未动用 L4 风控项）。
  - **A 组（主帖一）**：OpenAI 发 BSD 秩猜想证明稿——2026-12-20 刷屏头条，取证完成两项关键纠偏：① MIT 数学家 Andrew Sutherland 同日已完成 6 项挑战各 8 项（含挑战导出、比较器、两项 `--compare` 及四项额外内核检查）共 48/48 独立复核（修正扫描稿「无公开独立复跑」）；② 克雷官网 Andrew Wiles 原文千禧年命题主陈述本身即弱 BSD（秩相等），精细版首项系数公式位于 Remark 1。同时坐实真正硬核的吠点：新浪看点 AI 稿标题喊「AI 连破 5 个千禧年难题」、正文合称五题研究进展、所称「230 万次采样」在所查仓库说明、PR 及摘要中未找到出处；新智元称「或仅剩 3 道」；克雷官网 7 题总表仅列庞加莱猜想 1 题已解，余 6 题中 2 题列活跃、4 题列未解；PR #10 45 秒合入且提交者未本地跑校验、公开 Checks 仅锁帖无 Lean 检查，机器复核对象为弱 BSD 依赖闭包约 208.9 万总行的 Lean 导出而非 896 页自然语言论文，也不覆盖高次对称幂 RH 与超有限域低维情形外的除子 Tate 主张。
  - **B 组（主帖二）**：MITNC 排除 Anthropic——紧接 1218 期「下代 Opus 将拦预训练请求」，HN 冲上 2,019 分、仓库次日晚破 9,300 星、`llm.asm`（9,177 星）当前采用该协议。纠偏新浪财经误称「排他性开源协议」「从底层代码库切断访问权限」：仓库自承违 OSD §5 只算源码可用（GitHub 识别 `Other`），88 行文本无技术拦截力、`robots.txt` 管不了 GitHub 托管库、欧盟 DSM 第 4(3) 条挖掘保留须适当声明且第 3 条继续保护合资格科研与文化遗产机构为科学研究挖掘合法访问材料；同时区分建仓时间（12-19 21:24 北京）与 HN 提交时间（12-20 00:14 北京）。
  - **C 组（速览，7 条全 L1/L3 ✅）**：METR 研究员 Tim Hua 作弊尝试率研究笔记（留作速览头条并纠正扫描稿 UK AISI 排名误差）；Google Gemini Helium GA；Meta 开放权重的 Muse Glimmer 1.5；Anthropic Claude Conjectures 最高 1 亿美元资助；OpenAI《Staying in the loop》内部研究员监督测验；OpenAI Node/Python SDK 主分支合入成本筛选字段（覆盖邮件归档唯一新增）；Harbor 发布与谷歌共编的 ATIF v2 与谷歌 Agents CLI 2.0 alpha。
- **去重核验**（`barking dedup`，共 188 行）：
  - `MITNC;NO CLAUDE;mitnc`、`openai-node;openai-python;agents_api`、`Gemini Helium;Helium`、`Muse Glimmer;Glimmer`、`four states;四州` 均为 0 命中。
  - `BSD;openai/math` 仅命中 1 处（1122 期 `VP and VNP` 旧文）；`METR;reward hacking` 命中 4 处（均为 1024/1105/1205/1215 期其他报告）；`Anthropic` / `Opus 5.5` 历史命中均非本期事件。
- **排除与留档**：B4（HN 50968353 单一用户生物拒答自述，L6 无官方回复，附核官方 L1 计费与 LSVP 规则并修正报错横幅出处）、C4（NPR 四州总检察长诉讼，L4 风控）、C5-6（Google.org 基金未披露金额）均已核验留档于各自 `evidence-*.md`，本期不入正文与速览。

## 取证收卷记录（阶段 ① 出口）

三组并行派工（`.handoff/2026-12-19-1219-evidence.md` 及临时切片），均于 2026-12-20 23:35–23:46 北京时间交卷：
- **A 组**（`a-*`，`evidence-a.md`、`capture-log-a.md`）：38 条 HTTP 200 一手/媒体网页、JSON 与 PDF 存档，另含 `a-fetch-log.jsonl`、`a-digest.md`、`a-heat.json`。`alphaxiv.org` 返回 403 Cloudflare 质询未绕过，由官方仓库同一源文件直接核验。无 >1 MB 文件。
- **B 组**（`b-*`，`evidence-b.md`、`capture-log-b.md`）：46 条成功存档，另含 `b-fetch-log.jsonl`、`b-digest.md`、`b-heat.json`。超 1 MB 原件仅 1 个：`b-claude-docs-refusals.html`（1.24 MB，派生 `.txt` 90 KB），走 OpenList 归档。
- **C 组**（`c-*`，`evidence-c.md`、`capture-log-c.md`）：20 条成功网页/API 存档 + 8 张 METR 官方评测原图（`.webp`）；已清理误重定向旧文 `c-openai-staying-loop.*`（原 1.69 MB HTML），保留全部有效存档且单个纯文本 `.txt` 均未超 1 MB。

## 阶段 ②–③ 起草、复核与成图

- **首轮起草与复核**（2026-12-20 23:53–2026-12-21 00:02 北京）：`barking review docs/2612/1219 --draft --reviewer codex --executor gemini --run`（Codex／`gpt-6.2-sol`，主执行方 Gemini）。读者稿报告存 `sources/style-review.md`，首轮反向报告存 `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-review/1219/reverse-report.md`（BLOCKER 3，含待成图项）。全部采纳后改定主标题「OpenAI破千禧年难题？克雷仍列未解」（19 字），冻结标题并出图。
- **首版成图、首轮视觉复核与二轮反向核验**（00:06–00:22 北京）：封面 B 组由 `image-generator`（Nano Banana，`864×1152`）生成，4 张批注底图与 9 张卡片渲染完毕。`--visual --brief`（视觉检查全部 **PASS / no blocker**，事实 BLOCKER 1：`06-event-2` 「控制或受益」）与 `--reverse` 二轮（BLOCKER 2：均在 MITNC 主帖条款范围与 §2(c)）返修全部采纳，同步更新正文、全部变动卡片与事实清单，准备三轮反向核验终验。
