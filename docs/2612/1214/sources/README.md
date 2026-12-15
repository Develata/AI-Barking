# 1214 期选题与取证说明

## 选题拍板（2026-12-15 23:20–23:35）

- **期号**：`1214`（`barking dedup` 报「最新一期 1213；新期号 1214，目录 docs/2612/1214」）。上期 1213 于 12-15 凌晨发布，故本期窗口取 12-14 晚至 12-15（主帖一为 12-15 报告，主帖二为 12-14 发布、12-15 上线）。
- **主执行方**：WorkBuddy（DeepSeek 家族）。阶段 ③ 独立复核选 `codex`（异家族）。
- **拍板方案**：2 条主帖 + 7 条速览（速览只上聚合图，共 9 条）。
  - **A 组（主帖一）**：Anthropic Institute 12-15 报告《Evidence from scaling agents at Anthropic》。理由：4.3 万 agent 对 5300 员工、200 倍工作量是天然的数字题；同一篇里自带三处可立论的口径落差（at any one time／most-used platform、72% 是 agent 占比、200 倍为 Sonnet 5.5 估时且原文自陈高估、未证明归因）。一手为官方议程页与完整报告 PDF 第 3、11 页，可逐句核。
  - **B 组（主帖二）**：韩国科技部与 SKT、KT、Kakao 的「全民 AI」（AI for All）12-14 发布、12-15 开放。理由：部长 12-1 说付费版「近 90% 或更高」，运营商 12-14 却说免费版 GPT-5.6 Luna 的约 90%；科技部官员承认两测分开；中央社同日引 AA 指数 8–11 对 65，对照齐全。外国政府政策题材，内部标「风控」，只用中性措辞。
  - **速览（7 条）**：OpenAI Skydive（官方自测点击快 17 倍、整任务约 2 分钟对 11 分钟）；Google Gemini Agent（美加澳韩四国免费开放、跨应用后台办事）；AA ATLAS-Finance-AA 投行建模评测（最高通过 29.3%、按权重得分 73.6%）；Transluce 12 款聊天应用的独立评测壁垒；Anthropic 12 月经济指数（0.3–1 个百分点谨慎估计）；Claude 企业版 Auto 路由 Beta（成本大致中性、默认小模型组织略多付）；Apple Siri AI 27.3（日历、邮件、照片与 4 种新语言，Beta）。全部 L1–L3 且对照原页，无需 L4 措辞。
- **排除与降级**：
  - Sutherland 41/41 Lean 验证：旧题跟进，未取得新独立事件与热度。
  - OpenAI「人类理解」政策文：无数字、无热度。
  - 美国两项议员提案：政治风控且无一手文本。
  - DeepSeek V4.1-Flash-1214 跟进：1213 已收同一更新页。
  - Auto 路由「请求保留 28 天」：仅第三方博客，官方页未见，未用。
- **去重核验**：`barking dedup` 跑了九组关键词（Anthropic·scaling agents·4.3万·43,000；韩国·全民AI·全民 AI·AI for All；Transluce；ATLAS-Finance·投行建模·Handshake；Siri·27.3；Auto 路由·model router·Haiku 5.5；Skydive；Gemini Agent·Gemini 代理；Sutherland）。结果：Skydive、Gemini Agent、Transluce、ATLAS-Finance 均 0 处；韩国/全民 AI 1 处为 Vidu 许可的地域条款，与本期无关；Auto 路由 1 处为旧期 Haiku 价格，不相干；Anthropic 43 处多为旧期产品/风险题材，无 Institute 本篇；Siri 4 处为旧期 Siri AI 语言/截屏/限量条目，另有 daily-scan 第 133 行 11-30 苹果中国 27.3 新闻稿（明确不含 Siri AI），本期 27.3 的 Siri AI 更新按新事件收速览，卡片与事实清单保留「beta、需支持语言、新增繁体中文而非简体」条件；Sutherland 3 处均为 11 月旧题，排除。
- **工具环境**：`barking doctor` 0 项缺失。`BARKING_EXECUTOR` 未设，复核显式带 `--executor deepseek`。headless Chrome 仍需 `BARKING_CHROME=/tmp/chrome-nosandbox.sh`（内容 `exec "…/Google Chrome" --no-sandbox "$@"`）；`barking card`、`shot`、`sheet` 均带该变量。

## 取证收卷记录（阶段 ① 出口）

- **A 组**：一手齐。网页 `a-anthropic-scaling.html`（802 KB）与派生 txt 存档；页面为滚动叙事，headless 只截到首屏 34 词，故补抓页面链接的完整报告 PDF（`a-anthropic-scaling-full.pdf`，23 页）并归档，批注底图用 PDF 第 3、11 页。正文 43,000/5,300、200 倍、almost certainly overstates、hard to prove、14 tests 0.38–0.91、抗体 100/10、显微镜 8→32 均逐字核到。
- **B 组**：三篇二手/编译存档（Chosun Biz 英文、中央社、The Decoder），**韩国科技部官方新闻稿与 AI for All 官网未取得**；Chosun 英文稿文末注明 AI 翻译。部长与运营商两套 90% 逐字取自 Chosun 第 46–60 行；AA 8–11/65 取 CNA 第 524 行并保留归属，本机 AA 榜页仅作参照未入正文。
- **C 组**：7 条全部取官方/第三方原始页（OpenAI、Google、AA、Transluce、Anthropic 经济指数与 Router、Apple）；另抓 HN、GitHub ATLAS-Finance 公开集、Gemini 澳洲版、Econ 数据页作佐证。`anthropic-auto-router` 首抓失败（连接中断），23:27 重抓成功；其余首抓即 200。

## 阶段 ② 起草（2026-12-15 23:30–23:55）

正文 `doc_1214_publish.txt`，标题「4.3万智能体，5300员工，8倍≠提效」（20/20 字），全篇 **999/1000 字**（复核后改写并压回 995/1000 字，见阶段 ③）。标题候选 10 条与取舍见 `sources/titles.md`；事实清单见 `sources/fact-check.md`。字数取舍：两处「对你」占 71 字，压缩时保留「非 Claude 新功能」「仅限韩国」与付费边界，删去 2027 年 1.89 亿美元、24.7M、作者名单、28 天保留等次要信息，全部留在证据文件。

## 阶段 ③ 复核与成图

- 复核（异家族）：`barking review docs/2612/1214 --draft --reviewer codex --executor deepseek --run`（读者稿检查＋反向核验）。反向核验 2 BLOCKER（72% 是 agent 占比非团队占比；GPT-5.6 Luna 是否当期免费版存疑）＋7 SHOULD_FIX；已按复核改正文，原 1000 字压回 995 字，逐条采纳/未采纳见 `sources/style-review.md` 与 `sources/fact-check.md`。
- 成图：`barking cover-draw docs/2612/1214` 首抽种子 `15978168425366856423`，A/B 各出 1 张（codex gpt-6.2-sol），选 B（粉笔涂鸦、深底、工牌嵌字、小人、反应）；`barking card` 10 张（01–10）＋封面 = 11 张发布图，底图 4 张留在 `images/`，说明见 `images/README.md`。
- 视觉复核：`barking review docs/2612/1214 --visual --reviewer codex --executor deepseek --run --brief`（15 张图），1 项 BLOCKER（韩国 L4 署名与 ⚠️、上线应写预计）＋若干 SHOULD_FIX；已补「据中央社报道／预计」「据 Chosun Biz 报道」、卡片 ⚠️ 标签与速览限定，逐条处置与证据缺口见 `sources/fact-check.md`「视觉复核与复核结论」。
- `barking lint` 终态 0 错误（5 条型号名空格启发式警告为官方写法误报）；索引 `scan-rows` 与交付见 `docs/workflow/harness.md`。
