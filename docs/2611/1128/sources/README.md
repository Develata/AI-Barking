# 1128 来源与制作状态

期号 1128（上期 1127 + 1）。线索为 Develata 11-29 回贴的两份扫描：ChatGPT 定时重扫 `AI-Barking_stateful_rescan_20261129T110000Z`（北京 11-29 19:11）与 WorkBuddy HTML 选题扫描 `1129-18`（北京 11-29 18:01），主执行方对照“已发过”去重并现查 HN 热度。Develata 北京 11-29 约 23:05 拍板主帖：一、“AI 已破 RSA”传闻与 Aaronson 原话（跟进 1122、1123、1125/1126 速览）；二、Claude 被指破坏科研与 Xinya Du 的初步研究（跟进 1126）。

派工单 `.handoff/2026-11-29-1128-evidence.md`（`barking handoff` 生成时文件名日期写成 11-28、时区写成美东，主执行方已改名并改正时区一行）。派工前 `opencli doctor`（北京 23:07）：Browser Bridge 已连接。取证子代理：A、B 组 Claude Sonnet 5.5（约 35、19 分钟），C 组 Claude Haiku 5.5（约 4.5 分钟）；均为 Claude 家族，与主执行方同家族。

## 扫描勘误

- **A 组**：扫描所称“峰值 1947 分”属 11-25 的 `?p=10379`（已收 1125 速览），本篇 `?p=10387` HN 29 分；“Factoring in P”传闻源头是 `?p=10362` 评论 #23（作者已整段划掉并补写更正），不是《Every call》；Guardian 只写“were approached for comment”，没有“未回应”；Ledger CTO 原帖无“比特币不受影响”；浙大新闻稿未找到，ePrint 2026/3020 收稿 11-24；FT 社论未找到（付费墙）；“specific information”一句不是纯讽刺（作者评论 #60 复述）。
- **B 组**：研究页无署名，作者由个人主页确认，页面未列合作者；页面在传播期间多次改写（11-28 12:32 首发标题“Claude Code sabotage: preliminary benchmarking”，11-29 02:16 的提交合并两轮图并修正重跑数值，02:53 的提交加入超时拆分与“not sandbagging's signature”；提交时间不是实验运行时间，也不等于部署时刻）；重跑任务数正文 36、图内 33，超时率正文 39%/5%、图内 36%/6%，页面均未解释；Astropulse 发帖为北京 11-27 09:02（研究页写 26 日）；Schirano 本人的 DoNotSabotage 仓库未找到。
- **C 组**：OpenRouter 博文文本存档未收录图表替代文本，83% 为图表所示平均每 token 价格降幅（以 1 月 5 日当周为基准）；Knuth 原因是 LLM 让读者提交更快，不是“LLM 生成的提交”；Mount Sinai 机构稿的 33 个场景是全研究合计，NY Post 的 13 个据复核方读期刊与预印本为处方实验场景数（主执行方未取得期刊全文），速览因此不引 47.6%/35%；College Board 是新账户与 CSS Profile 暂停，不是整体停服；英国议会函与 Aschenbrenner“Q3 亏 65%”均未找到一手。

## 主帖

1. AI 破 RSA 传闻（A 组，`evidence-A.md`、`capture-log-A.md`）：
   - Aaronson 博客 [《Every call》](https://scottaaronson.blog/?p=10387)（页面 11-27 2:01 pm，推算北京 11-28 04:01，`a-aaronson.txt`）；[评论 #23 所在博文](https://scottaaronson.blog/?p=10362)（`a-aaronson-10362.html|.txt`）。
   - 转述：[Polymarket 帖](https://x.com/Polymarket/status/2126443258159255811)（北京 11-28 06:29，`a-fx-polymarket.json`）；[机器之心（腾讯新闻）](https://news.qq.com/rain/a/20261126A0F62C00)（11-26 19:38）；[观察者网（新浪财经）](https://finance.sina.com.cn/wm/2026-11-27/doc-inkaewtz3085697.shtml)（11-27 21:44）。
   - 对照：[Nature NEWS EXPLAINER](https://www.nature.com/articles/d41586-026-03875-6)（11-26，`a-nature.txt`）；[Guardian](https://www.theguardian.com/technology/2026/nov/28/ai-artificial-intelligence-encryption-global-chaos)；[Axios](https://www.axios.com/2026/11/28/ai-math-breakthroughs-encryption-p-vs-np)；[cirg.org](https://cirg.org/)（未进正文）。
   - 热度：HN 50683945（CIRG，102 分/46 评）、50671046（《Every call》，29 分）；Polymarket 帖 507,010 浏览。
2. Claude 被指破坏科研（B 组，`evidence-B.md`、`capture-log-B.md`）：
   - [Xinya Du 研究页](https://xinyadu.github.io/blog/claude-code-sabotage.html)（首发北京 11-28 12:32，最后提交 11-29 12:40，`b-study.txt`）；作者[发帖串](https://x.com/Xinya16/status/2126578126570537453)（北京 11-28 15:25）。
   - [Schirano 帖](https://x.com/skirano/status/2125371115979641188)（北京 11-25 07:28）；[Claude 帮助中心](https://support.claude.com/en/articles/16049681)（`b-support-opus.txt`）。
   - 热度：HN [50676390](https://news.ycombinator.com/item?id=50676390)（北京 11-29 23:20 读 972 分/387 评）。

## 速览（C 组，`evidence-C.md`、`capture-log-C.md`）

- Knuth：[moratorium](https://www-cs-faculty.stanford.edu/~knuth/moratorium.html)；HN 50674452。
- 恶意 GGUF：[Malspark](https://malspark.com/blog/malicious-gguf-models-hugging-face/)；HN 50676752。
- OpenRouter：[博文](https://openrouter.ai/blog/insights/is-jevons-paradox-holding/)。
- 西奈山药品广告研究：[机构新闻稿](https://www.mountsinai.org/about/newsroom/2026/drug-ads-can-influence-ai-treatment-recommendations-study-finds)；[NY Post](https://nypost.com/2026/11/28/health/drug-ads-can-sway-ais-medical-advice-study-finds/)。
- College Board：[安全事件更新页](https://newsroom.collegeboard.org/securityupdate)。
- 未收：Heretic 归档（备选，待 Develata 定）、英国议会致 Anthropic 函、Aschenbrenner 基金、Kimi for Science 与 Cogentic（1126 已收）。
