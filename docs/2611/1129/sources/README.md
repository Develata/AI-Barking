# 1129 来源与制作状态

期号 1129（上期 1128 + 1）。线索为 Develata 11-30 回贴的两份扫描：ChatGPT 定时重扫 `AI-Barking_stateful_rescan_20261130T110000Z`（北京 11-30 19:02）与 WorkBuddy HTML 选题扫描 `1130-18`（北京 11-30 18:03），主执行方对照“已发过”去重并现查 HN 热度。Develata 北京 11-30 约 22:40 拍板主帖：一、谷歌开发者两事（Gemini-4-Carbon/Argon 首发价到期，跟进 1001、1028；Antigravity 自定义 Agent 额度改动撤回），主执行方取证前读到谷歌官方封号说明帖，并入主帖一；二、Wolk 与 Claude 找到矮行星候选。

派工单 `.handoff/2026-11-30-1129-evidence.md`（`barking handoff` 生成时文件名日期写成 11-29、时区写成美东，主执行方已改名并改正时区一行）。派工前 `opencli doctor`（北京 22:50）：Browser Bridge 已连接。取证子代理：A、B、C 组均为 Claude Sonnet 5.5（约 33、13、9 分钟），与主执行方同家族。

## 扫描勘误

- **A 组**：WorkBuddy 仍写 #1890 官方称“intentional”，北京 11-30 14:00 同一员工已撤回；Carbon 的到期日 11-10 GA 时就写在价格页上（changelog 与 Wayback），不是后补；“4 倍”是报告人单账号测量，不是官方倍率；HN 50687973 链接的 @complex_maths 不是被封当事人（官方点名 @itsnoahd）；Vertex 把 $2/$10 写成“50% credits back”促销价，“32K 超时仍计费”只见于 Vertex 页。
- **B 组**：“约 495 亿”在正文写 50 billion、图注写 49.5 billion；扫描没提 Fable 5.2 找出代码 bug 这一分工，也没提作者团队同日上线的 Macrogrants/Claudestronomy 资助计划（博文自称“the first of many exciting astronomy announcements we're making at Macrogrants”）。
- **C 组**：Qwen-Audio-Jev 权重许可与官方背书均未核到（HF 页 401/404），“20 倍提速”只在已被替换的 arXiv v1 摘要，不收；CoworkerBench 84.0%/50.0% 的分母是94题；BaseRSI HF 票数 81（扫描写约 70），无 HN 热度，未收。

## 主帖

1. 谷歌：封号、额度与涨价（A 组，`evidence-a.md`、`capture-log-a.md`）：
   - [Gemini API 价格页](https://ai.google.dev/gemini-api/docs/pricing)（`a-gemini-pricing-t0.*`、`-t1.*`）；[changelog](https://ai.google.dev/gemini-api/docs/changelog)（`a-doc-changelog.md`）；[Vertex 价格页](https://cloud.google.com/vertex-ai/generative-ai/pricing)（`a-vertex-pricing.txt`，未进正文）。
   - [antigravity-cli #1890](https://github.com/google-antigravity/antigravity-cli/issues/1890)（`a-gh-1890-*.json`）。
   - [谷歌官方说明帖](https://x.com/NewsFromGoogle/status/2127222026578563134)（`a-fx-news.json`）；[Pichai 帖](https://x.com/sundarpichai/status/2127253022636130380)；当事人[原帖](https://x.com/itsnoahd/status/2126815531189596363)与[更新帖](https://x.com/itsnoahd/status/2127063986550034473)；[@complex_maths 转帖](https://x.com/complex_maths/status/2126864616538165581)。
   - 热度：HN [50686688](https://news.ycombinator.com/item?id=50686688)（646 分）、[50687973](https://news.ycombinator.com/item?id=50687973)（591 分），北京 11-30 23:20 读。
2. Claude：协助找矮行星候选（B 组，`evidence-b.md`、`capture-log-b.md`）：
   - [Wolk 博文](https://www.joshuawolk.com/writing/claude-and-i-found-a-dwarf-planet-candidate)（`b-wolk.txt`）；HN 上自称作者的账号[回复](https://news.ycombinator.com/item?id=50695499)（未进正文）。
   - [DePue 帖](https://x.com/willdepue/status/2120632732107907471)（`b-fx-2120632732107907471.json`）；[《科学美国人》报道](https://www.scientificamerican.com/article/amateur-astronomers-and-ai-spot-a-potential-dwarf-planet/)（`b2-sciam.txt`）。
   - 热度：HN [50693649](https://news.ycombinator.com/item?id=50693649)（442 分，北京 11-30 23:05 读）。

## 速览（C 组，`evidence-c.md`、`capture-log-c.md`）

- TrojanMaxxing：[arXiv 2611.27425](https://arxiv.org/abs/2611.27425)；HN 50689903。
- 研讨会议程改名（跟进 1128）：[commit fc671dd](https://github.com/zkpstandard/latticefrontier/commit/fc671dd0f4bb6ebe8156477cb852e426be9b2fe3)（`c-c9-*`）；[CIRG 声明页](https://cirg.org/statements/1/) 仍写“has not been published yet”（北京 11-30 23:11，未进速览）；HN 50692564。CoworkerBench（arXiv 2611.36650）第四轮反向核验后撤下。
- WorldLeague：[arXiv 2611.30989](https://arxiv.org/abs/2611.30989)。
- 统计表模型：[作者页](https://weights-as-code.pages.dev/)、[GitHub](https://github.com/Kim-Ai-gpu/wtable-lm)；HN 50699217。
- AWS Quick：[官方新闻稿](https://www.aboutamazon.com/news/aws/aws-quick-ai-for-work)、[AWS What’s New：Quick Docs 预览](https://aws.amazon.com/about-aws/whats-new/2026/11/aws-quick-docs-preview/)（`c-c5-aws-whatsnew.html`）；HN 50697450。
