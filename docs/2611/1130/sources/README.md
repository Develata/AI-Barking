# 1130 来源与制作状态

期号 1130（上期 1129 + 1）。线索为 Develata 12-01 回贴的两份扫描：ChatGPT 定时重扫 `AI-Barking_stateful_rescan_20261201T110000Z`（北京 12-01 19:01）与 WorkBuddy HTML 选题扫描 `1201-18`（北京 12-01 18:00），主执行方对照“已发过”去重并现查 HN 热度（北京 21:55，Algolia）。Develata 12-01 先定主帖一为 CIRG 声明（跟进 1128），约 22:00 选 CrowdGPT 为主帖二（另一候选“Claude 被指暗中破坏 ML 任务”Reddit/HN 帖 1077 分，两份扫描均漏，跟进 1126/1128 缺一手新证据，未选）。

派工单 `.handoff/2026-12-01-1130-evidence.md`（`barking handoff` 生成时文件名日期写成 11-30、时区写成美东，主执行方已改名并改正时区一行）。派工前 `opencli doctor`（北京 22:02）：Browser Bridge 已连接。取证子代理：A、B 组 Claude Sonnet 5.5（约 19、13 分钟），C 组 Claude Haiku 5.5（约 9 分钟），与主执行方同家族。

## 扫描勘误

- **A 组**：WorkBuddy 把 CIRG 脚注 2 的 2^1000 当成攻击成本，原文是“远低于”攻击成本的参照；ChatGPT 称 Anthropic 论文仓库“访问受限”，实际公开可读；WorkBuddy“Aaronson 补充说明 12-01 02:22”实为博文发布时刻（02:17）；CIRG 声明页最迟 12-01 06:55 已公开（HN 提交时刻），主执行方 18:04 只是首次看到；Cloudflare“2^x，x>1000”称出自论文估算，论文文本中未找到该数；新智元稿末句引号内“今天的银河级常数，就是明天的实用算法”不是 Aaronson 原话。
- **B 组**：官网英文是“$0”，中文“0 成本”是站点译文；ChatGPT 称统计卡显示占位，渲染后是实数（Epoch 49、15.47B tokens、loss 5.1359）；WorkBuddy“榜首 20.36B 超过全站 15.47B”属实，未进正文；README 有一张“Crowd-v1.5 Benchmarks”自测图，技术报告却称未发布基准，两处同引。
- **C 组**：DoorDash“98%”是搜索服务商费用、10-29 旧文；Mythos GovCloud 的 AWS 公告日期为 11-09；Hetzner“零数据保留”有提示缓存暂存内存的例外；Seed Audio“30 多种语言”仅指视频配音。

## 主帖

1. Anthropic：格密码论文与专家初评（A 组，`evidence-a.md`、`capture-log-a.md`）：
   - [Anthropic 官方帖](https://x.com/AnthropicAI/status/2127538548119339339)（`a-anth-x-fx.json`）；[formal-math/lattices](https://github.com/anthropics/formal-math/tree/main/lattices)（README、`departures.md`、四篇论文 `a-papers/`，PDF 不入库）。
   - [CIRG 声明](https://cirg.org/statements/1/)（`m-cirg-stmt1-20261201-1804.*`）；[CIRG 成员](https://cirg.org/)（`a-cirg-members.txt`）。
   - [Cloudflare 回应](https://blog.cloudflare.com/pq-is-still-safe/)（`a-cloudflare-pq.*`）。
   - [Aaronson 博文](https://scottaaronson.blog/?p=10405)（未进正文）。
   - 中文稿：新智元稿经[网易](https://www.163.com/dy/article/LD2H6ME10511ABV6.html)（`a-c-n163.*`）与[凤凰网](https://tech.ifeng.com/c/8yV3WkptflK)（`a-d-ifeng-pwn.*`）。
   - 热度：HN [50707834](https://news.ycombinator.com/item?id=50707834)（723 分）、[50707904](https://news.ycombinator.com/item?id=50707904)（285 分）、[50701252](https://news.ycombinator.com/item?id=50701252)（553 分），北京 22:07 读。
2. CrowdGPT：网友显卡合练大模型（B 组，`evidence-b.md`、`capture-log-b.md`）：
   - [官网](https://www.crowdgpt.net/)（`b-home-en-text.txt`、`b-view-*-en.txt`）；[技术报告](https://github.com/Vxtzq/CrowdGPT/blob/main/docs/technical_paper.md)（`b-technical_paper.md`）；[README](https://github.com/Vxtzq/CrowdGPT)（`b-repo-README.md`，基准图 `b-readme-benchs.webp` 不入库）。
   - HuggingFace [Crowd-v1.5](https://huggingface.co/Vxtzq/Crowd-v1.5)（`b-hf-v15-*`）。
   - 热度：HN [50705136](https://news.ycombinator.com/item?id=50705136)（527 分，北京 22:11 读）。

## 速览（C 组，`evidence-c.md`、`capture-log-c.md`）

- Clairic：[Cloudflare 博客](https://blog.cloudflare.com/open-clairic/)、[Workers AI 价格页](https://developers.cloudflare.com/workers-ai/platform/pricing/)；HN 50710269。
- Hetzner：[推理 API](https://www.hetzner.com/ai/inference-api/)；HN 50712416。
- Bel-0：[结果页](https://bel.belfortlabs.com/about/results)、[限制页](https://bel.belfortlabs.com/about/limitations)、[博客](https://belfortlabs.com/blog/bel-0)；HN 50707490。
- Claude projects：[Anthropic 文章](https://claude.com/resources/articles/claude-projects-beta-on-team-and-enterprise)。
- Seed Audio 1.5：[字节 Seed 博客](https://seed.bytedance.com/en/blog/introducing-seed-audio-1-5-audio-creation-for-professional-production)。

## 未进本期

DoorDash 搜索成本、micjm“Opus 5.5 最居高临下”、Mythos 进 AWS GovCloud、Copilot 多 Agent 审查（理由见 `fact-check.md` 速览节）；Claude 被指破坏 ML 任务（Reddit r/ClaudeCode 帖 6.8k 赞、HN 50698797 1077 分，个人经历，未找到 Anthropic 回应）。

## 未入库

- `a-papers/a-01-quasi-polynomial-quantum-algorithms.txt`（pdftotext 转出，约 1.08 MB）：超过 1 MB，正文引用的摘要句已摘进 `evidence-a.md` 与 `fact-check.md`，按 `AGENTS.md` 提交约定收尾时删除；四篇 PDF 原件照常传 OpenList。
- 取证中间图（`images/t*.png` 等，其中 `t-paper3-full.png`、`t-p3-probe.png` 页头带抓取账号头像）与 403 质询页存档收尾时删除，不上传。
