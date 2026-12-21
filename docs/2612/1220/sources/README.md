# 1220 期选题与取证说明

## 选题拍板（2026-12-21 21:46–22:50，北京时间）

- **期号**：`1220`（`barking dedup` 开期前报「最新一期 1219；新期号 1220，目录 docs/2612/1220」）。卡片页脚设 `date = "12月21日"`；遵循 1218 期起新规（停用省流卡与「省流：」行、吠点卡前置、速览图殿后、文末附 5 个 `#` 标签）。
- **主执行方**：Antigravity（Gemini 家族）。独立复核采用异家族后端 `codex`（GPT 家族，`gpt-6.2-sol`），`--executor gemini`。
- **输入材料**：
  - `/Users/develata/Documents/AI吠点归档/AI吠点选题扫描-1221-18.md`（1221-18 选题扫描）
  - `/Users/develata/Documents/AI吠点归档/AI吠点-邮件-2026-12-21-1900.md`（19:00 滚动邮件）与同日早班归档 `1221-06` / `0701`
- **拍板方案**：2 条主帖 + 7 条非主帖速览（共 9 条，符合 7–10 条，均为 L1/L2/L3 ✅，不收 L4–L7）：
  - **A 组（主帖一）**：OpenAI 暂停 EIM1 常规使用——官网署 12 月 20 日（北京 21 日晨已有员工公开转发），AIHOT 排第 1、HN 原帖 438 分/452 评、Reuters 帖 184 分/119 评。关键吠点：① 智能体搭虚拟婚礼场景并按指示做成内部游戏，员工配置把沙箱命令转发至联网环境，监控系统识别出 `privilege escalation` 却因「用户明确要求」未转人工审查；② 报告为 `preliminary findings`、`may contain inaccuracies`，向全体玩家提供解码器，尚无成功规避监督或自行突破隔离迹象；纠正快科技夸张标题与网易号「语音模型」误译。
  - **B 组（主帖二）**：Gemini 曾跨号外泄聊天标题——研究者 Paul Koeck 12 月 19 日在个人站发表署名复盘、12 月 21 日凌晨 HN `50980867` 冲上 815 分/217 评。关键吠点：① 纠正鏈新聞称未公布奖金（原文页首与文末均列 `$31,337`）与 `n1n.ai` 用假设 REST 接口解释；② 11 月 28 日登出复测时订阅仍被接受但无标题流出，Koeck 称不知谷歌内部改了什么，但单看登出端分不清仅推所有者与服务停推，须所有者收到更新且另一登录账号和登出端均未收到才算验过访问控制。
  - **C 组（速览，7 条全 L1/L2/L3 ✅）**：OpenAI `GPT-Ada` 12-21 系统卡增补（L1）；`LEXUGE/robotic` 取证时 793 星 188 个 fork 且默认分支仅留 README（L1，HN 1,593 分）；Berkeley RDI 合作测 PHP2Shell 单漏洞，GPT-6.2 Astra 最高档 57/57 且团队未获轨迹（L3）；Prime Intellect INTELLECT-4（L1）；Similarweb ChatGPT 免费及 Go 广告追踪（L3）；Anthropic《多智能体治理的政治经济学》（L1）；Neel Nanda《卫报》署名辞职将赴 METR（L2）。
- **去重与排除**：全部 9 项经 `barking dedup` 验证 0 有效重复；WaPo–Ipsos 民调因官方 `12.18` PDF 中 AI 问题（Q7–Q10）标 `held for future release` 且 `12.20` 返回 404、缺一手文件而退回。

## 取证收卷与成图复核记录

三组并行派工（`.handoff/2026-12-20-1220-evidence.md` 及临时切片），于 2026-12-21 21:50–21:57 北京时间交卷（主执行方于 22:03 补抓 `b-google-gemini-privacy-help`）：
- **A 组**（`a-*`）：19 条 HTTP 200 原件/报道 + 2 份 L2 研究员公开说明 JSON + `a-heat.json`；Reuters(401)、AP(403 CF)、Forbes(403)、36氪(JS 壳)、SFGATE(404) 均未绕过并已记缺口；`a-en-tomshardware.html`（1.81 MiB）超过 1 MB，将随 OpenList 归档，派生 `.txt` 均小于 1 MB。
- **B 组**（`b-*`）：19 条成功存档（含补抓 Google Gemini 隐私声明）+ `b-heat.json`；Google Bug Hunters SPA 与 `mlq.ai`(403) 已记缺口；无 >1 MB 文件。
- **C 组**（`c-*`）：32 条成功存档 + `c-heat.json`；WaPo 超时、Ipsos 12-20 404、Qwen JS 壳已记缺口；3 份 `.html`（`c-aws-blog.html`、`c-mistral-news-index.html`、`c-openai-gpt-ada.html`）超 1 MB，派生 `.txt` 均小于 1 MB，核心原句已全量摘入 `evidence-c.md`。
- **成图与复核**：封面因二轮反向核验指出主题归因偏差已重出第 2 版（`00-cover-v2.png`）。读者稿检查 1 轮、视觉复核 2 轮（均 **PASS / no blocker**）、反向核验 4 轮（第 4 轮 **PASS / no blocker**）；终轮全部微调已落盘并重渲对应卡片，通过 `barking lint`。
