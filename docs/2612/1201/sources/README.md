# 1201 来源与制作状态

期号 1201（上期 1130 跨月 +1，进入 `docs/2612/`）。线索来自 ChatGPT 定时重扫（2026-12-02T11:00Z）与 WorkBuddy 选题扫描 `1202-18`，Develata 定主帖 A = Amazon Ergo、B = Google CellGemma，速览从 C 组材料中选取。

派工单 `.handoff/2026-12-02-1201-evidence.md`。派工前 `opencli doctor`（北京 12-02 23:40）：Browser Bridge 已连接。取证子代理：A、B 组 Claude Sonnet 5.5，C 组 Claude Haiku 5.5。主执行方由 Gemini 接手起草、复核编排、封面与卡片渲染及交付；独立复核方选用不同模型家族（GPT / Codex CLI）。

## 扫描勘误

- **A 组**：WorkBuddy 称 Artificial Analysis 排“第 10”，读取页面显示同类开放权重 #2/35、精选表第 16 行，未找到“第 10”出处；WorkBuddy“1.71 亿 token 冗余”对应 AA 评测总输出 171M token（中位数 107M，“very verbose”）；官方稿 $1/$3 为 Global 跨区价，Bedrock 模型卡另列 US 跨区价 $1.10/$3.30；ChatGPT 扫描漏了许可证第 3 条（MaaS 且总营收超 2000 万美元须另签协议）与第 4 条（禁止重建训练数据）。
- **B 组**：博客“近 50%”未给分母，预印本落实为 Pearson Δ 的 Normalized Recovery 48.9% vs 群体均值基线 32.7%（绝对差 16.2 个百分点）；博客“Several of the prioritized drugs”在预印本中为测 5 种化合物、3 种提高表面 GPNMB、2 种无可辨效果，且 CAR T 杀伤增益在 TPC-1 细胞系有限；IT 之家正文把去年 27B 模型误写成“2700 亿参数”。
- **C 组**：OpenAI × AWS 额度原文为总额“up to $25 million”、每家“can receive $50,000”，扫描把“最高”误加到 5 万美元；GSC 公告全文未见扫描所称“50% 的站点 AI 点击率高于整体”，CMA 官方页只写“nine months”未见“12 月 3 日期限”。

## 主帖

1. 亚马逊：开放权重模型 Ergo（A 组，`evidence-a.md`、`capture-log-a.md`）：
   - [Amazon 官方稿](https://www.aboutamazon.com/amazon-ergo)（`a-official.*`）；[AWS 产品页](https://aws.amazon.com/products/ergo/)（`a-awsproduct.*`）；[Bedrock 模型卡](https://docs.aws.amazon.com/bedrock/latest/userguide/model-card-amazon-ergo-1-0.html)（`a-bedrockcard.*`）；[AWS What's New](https://aws.amazon.com/about-aws/whats-new/2026/11/amazon-ergo-open-weight-foundation-model-amazon-bedrock/)（`a-awswhatsnew.*`）。
   - [Hugging Face 模型卡与许可证](https://huggingface.co/Amazon-FMR/Ergo)（`a-hfreadme.txt`、`a-licenseraw.txt`、`a-hfcommits.json`）；[SGLang 文档](https://docs.sglang.io/cookbook/autoregressive/Amazon/Ergo)（`a-sglang.*`）。
   - [Artificial Analysis 模型页](https://artificialanalysis.ai/models/amazon-ergo)（`a-aa.*`、`a-aalb.*`、`a-aaopen.*`）。
   - 报道：[TechCrunch](https://techcrunch.com/2026/12/01/amazon-releases-its-first-open-weight-model-ergo-to-protect-enterprise-exhaust/)、[WIRED](https://www.wired.com/story/amazon-says-its-open-weight-ergo-ai-model-is-the-most-capable-to-date/)、[CNBC](https://www.cnbc.com/2026/12/01/aws-ergo-open-weight-ai-model.html)、[量子位](https://www.qbitai.com/2026/12/514404.html)（`a-qbitai.*`）。
   - 热度：HN [50718402](https://news.ycombinator.com/item?id=50718402)（1668 分/653 评，北京 12-02 23:46 读）。
2. 谷歌：细胞响应模型 CellGemma（B 组，`evidence-b.md`、`capture-log-b.md`）：
   - [Google DeepMind 博客](https://blog.google/innovation-and-ai/models-and-research/google-deepmind/cellgemma/)（`b-blog.*`）；[模型页](https://deepmind.google/models/gemma/cellgemma/)（`b-modelpage.*`）；[技术报告 PDF](https://storage.googleapis.com/deepmind-media/gemma/cellgemma-report.pdf)（`b-report.pdf` 不入库，`b-report.txt`）。
   - [Hugging Face 模型卡](https://huggingface.co/google/cellgemma-e4b)（`b-hfreadme.txt`）；[推理文档](https://gemma.ai/models/cellgemma/inference/)（`b-inference.*`）。
   - 报道：[IT 之家](https://www.ithome.com/1/035/443.htm)（`b-cn-ithome.*`）、[TechTimes UK](https://www.techtimes.co.uk/deepmind-ai-thyroid-cancer-car-t-therapy-1810622)、[The AI Insider](https://theaiinsider.tech/2026/12/02/google-deepminds-cellgemma-finds-drugs-that-help-immune-cells-kill-resistant-cancer-cells-in-lab/)。
   - 热度：HN [50726701](https://news.ycombinator.com/item?id=50726701)（406 分/87 评）、[50717614](https://news.ycombinator.com/item?id=50717614)（288 分/75 评），北京 12-02 23:47 读，两帖不相加。

## 速览（C 组，`evidence-c.md`、`capture-log-c.md`）

- Requesty：[博客](https://www.requesty.ai/blog/claude-5-minute-prompt-cache)（`c-c1-requesty.*`）；HN 50717029（436 分）。
- Claude Apple Watch：[支持页](https://support.claude.com/en/articles/18637277-use-claude-for-apple-watch)、[更新日志](https://support.claude.com/en/articles/12138966-release-notes)（`c-c4-*`）。
- Freehand：[arXiv 2612.02442](https://arxiv.org/abs/2612.02442)（`c-c5-arxiv-abs.*`、`c-c5-arxiv-pdf.txt`，PDF 不入库）；HF 论文页 133 票。
- FrontierCS 2：[BAIR 博客](https://bair.berkeley.edu/blog/2026/12/02/fcs2/)（`c-c6-bair-fcs2.*`）。
- 英伟达 × Cerebras：[联合新闻稿](https://nvidianews.nvidia.com/news/cerebras-and-nvidia-collaborate-to-accelerate-agentic-inference)（`c-c7-nvidia.*`）。
- Google Search Console：[搜索中心博客](https://developers.google.com/search/blog/2026/12/search-generative-ai-insights)（`c-c9-gsc-genai-insights.*`）。

## 未进本期

shubs 漏洞恐慌博客（个人观点 L2）、OpenAI × AWS Daybreak（8 月旧线且 6.2 仅 coming soon、HN 1 分）、OpenAI 张量论文（11/25 旧提交，1123 已报同仓库），理由见 `fact-check.md` 速览节。

## 未入库

- HTML 原件、PDF 原件（`b-report.pdf`、`c-c5-arxiv-pdf.pdf`、`c-c8-tensor-paper.pdf`）与全部图片不入库，存 OpenList 并记入 `offsite.tsv`。
- 各组回报的待删除中间件（`images/t*.png`、`sources/a-bedrockpricing2.*`、`sources/a-techcrunch.*`、`sources/b-news-android.*`、`sources/c-reddit-*.json`）收尾时删除，不入库、不上传。
