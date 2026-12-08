# 1207 期来源索引

期号：1206 + 1 = 1207（北京时间 2026-12-08 制作）。派工单 `.handoff/2026-12-07-1207-evidence.md`（`barking handoff` 生成时按期号对应日期命名）。

主执行方：WorkBuddy（MiniMax-M4，不在 `EDITORIAL.md` 四家模型家族表内，按"其他"处理）。取证子代理：A 组 `claude-fable-5-2`（Claude 家族）、B 组 `claude-opus-5-5`（Claude 家族）、C 组 `general-purpose-3`（自述 Claude 家族，未读到精确版本号）、D 组 `general-purpose-4`（WorkBuddy 子代理，家族未自述）。跨家族复核方：GPT 家族 `codex`（`gpt-6.2-sol`）；取证子代理与复核方分属不同家族，故反向核验同时承担取证环节的逐行核对。

选题依据两份扫描：`AI吠点选题扫描-1208-12.html`（ChatGPT 侧，7 候选）与 `AI-Barking_stateful_rescan_20261208T110000Z.md`（WorkBuddy 侧，状态重扫）。两份整份不一致，且 HTML 侧首推的两条（NSA 安全许可、Nvidia 183 页证词）在 1206 期已判风控未收；经 Develata 拍板，本期主帖定为 Meta Mini-Frontier-Lab、Anthropic 社科 RCT、Vidu S3 三条。

取证细节见 `evidence-A.md`、`evidence-B.md`、`evidence-C.md`、`evidence-D.md` 与 `capture-log-A.md`～`capture-log-D.md`；抓取记录 `a-fetch-log.jsonl`、`b-fetch-log.jsonl`、`c-fetch-log.jsonl`、`d-fetch-log.jsonl`，截图记录 `a-shots-log.jsonl`、`b-shots-log.jsonl`、`c-shots-log.jsonl`。

## 主帖一：Meta Mini-Frontier-Lab（A 组）

- 论文 PDF：`https://mini-frontier-lab.ai/paper/mini-frontier-lab.pdf`（`a-a-paper-pdf.pdf` 2.1 MB + `a-a-paper-pdf.txt`；图 `01`、`04`、`08`、`09`、`10`）
- 项目官网：`https://mini-frontier-lab.ai/`（`a-a-site-home.*`、`a-site-home-opencli.*`）
- 代码仓库：`https://github.com/facebookresearch/Mini-Frontier-Lab`（`a-a-github-repo.*`；图 `11`、`12`）；仓库元数据 `a-github-api-repo.json`
- 结果表与图：Table 2（`02-table2-leaderboard.png`）、Figure 23（`03-figure23-frontier-score-full.png`）、Figure 10（`05-figure10-tblite-2055.png`）、Table 11（`06-table11-fullloop.png`）、全流程段（`07-fullloop-seven-agents.png`）
- 同期对照 Scale AI4Sci-Bench：`https://labs.scale.com/blog/ai4sci`、`https://labs.scale.com/ai4science`、`https://labs.scale.com/papers/ai4sci`（`a-a-scale-blog.*`、`a-a-scale-leaderboard.*`、`a-a-scale-papers.*`；A9 只存档未截图）
- 二手与夸大实例：`a-a-tasp.*`、`a-a-toolai.*`、`a-a-emergent.*`、`a-a-explainx.*`、`a-a-aifrontierpost.*`、`a-a-aidose.*`（付费墙）、`a-a-weixin-ai01.*`（正文被拦，未核实）
- 热度与社区：`a-heat.json`、`a-hn-item-50788424.json`（HN 2 分 1 评）、`a-reddit-search.json`（403）

## 主帖二：Anthropic 社科 RCT（B 组）

- 官方研究页：`https://www.anthropic.com/research/social-science-rct`（`b-research-page.*`；图 `13`、`14`、`15`、`16`、`17`）
- 工作论文入口：`https://www.anthropic.com/research/working-papers/2026-03`（`b-working-papers.*`）
- 工作论文 PDF（69 页，1.8 MB）：`https://www.anthropic.com/research/working-papers/2026-03/coding-agents-in-the-social-sciences.pdf`（`b-wp-pdf.pdf` + `b-wp-pdf.txt`；图 `18`–`24`）
- 官方 Markdown 版：`b-wp-md.md`（127 KB，行号引用以它为准）
- 5 月基线调查页：`b-baseline-post.*`
- 夸大实例：网易号"AI 救不起科研？文科无用论又有了新弹药"（正文未进事实清单，仅留档）
- 热度：`b-heat.json`（HN 未见本条帖子；Reddit 被登录墙拦截）

## 主帖三：Vidu S3（C 组）

- arXiv：`https://arxiv.org/abs/2612.05429`、`https://arxiv.org/html/2612.05429v2`、`https://arxiv.org/pdf/2612.05429`（`c-arxiv-abs.*`、`c-arxiv-html-v2.*`、`c-arxiv-pdf-v2.pdf` 28 MB + `.txt`；图 `26`、`27`、`31`）
- 论文图表：Figure 7 推理基础设施（`28-paper-fig7-inference.png`）、多卡并行段（`29-paper-multi-gpu.png`）
- 官方仓库：`https://github.com/shengshu-ai/Vidu-S3`（`c-github-repo.*`、`c-github-readme-raw.txt`；图 `30`、`32`、`33`、`34`）
- 许可证原文：`https://raw.githubusercontent.com/shengshu-ai/Vidu-S3/main/LICENSE`（`c-github-license.*`）
- Hugging Face：`https://huggingface.co/GensPI/Vidu-S3`（`c-hf-model.*`、`c-hf-model-raw.*`、`c-hf-model-tree.*`；图 `25`、`35`）、论文页 `https://huggingface.co/papers/2612.05429`（`c-hf-papers.*`；图 `36`）
- 官方产品与 API 文档：`c-vidu-stream-avatar.*`、`c-vidu-api-avatar-intro.*`、`c-vidu-api-avatar-params.*`、`c-vidu-api-avatar-quickstart.*`（前端渲染，未取得实时档分辨率）
- 二手与夸大实例：`c-emergent-news.*`、`c-qq-news-onecard.*`、`c-neuralbrew-article.*`、`c-knowflowhub-news.*`、`c-iresearch-news.*`
- 热度：`c-heat.json`（HN 0 条；Reddit 被登录墙拦截）

## 速览（D 组）

- Cohere Transcribe 2：`https://cohere.com/blog/transcribe-2`（`d-cohere-transcribe2.*`）；`d-cohere-t2-hf.*`（401，未重试）
- Meta Muse 进入欧盟：`https://about.fb.com/news/2026/12/meet-muse-your-personal-ai-agent-now-in-the-eu/`（`d-meta-muse-eu.*`）；Reuters `d-reuters-muse-eu.txt`
- Interoperable Context：`https://interoperable-context.org/`（`d-icontext-site.*`）；The Verge `d-verge-icontext.*`；Reuters `d-reuters-icontext.txt`
- Scale AI4Sci-Bench：`d-scale-ai4sci-blog.*`、`d-scale-ai4sci-board.*`、`d-scale-ai4sci-lb.*`、`d-scale-ai4sci-papers.*`、`d-scale-ai4sci-pdf.pdf` + `.txt`、`d-scale-ai4sci-repo.*`
- 备选未收：NVIDIA nanolize（`d-nanolize-*`）、Cursor（`d-cursor-*`）、OpenAI Composer（`d-openai-release-notes.*`、`d-openai-composer-help.*`）、微软 Copilot Code（`d-ms-copilot-code.*`）、Pipedream（`d-pipedream-status.*`）
- 热度：`d-heat.json`、`d2-heat.json`、`d3-heat.json`

## 收尾删除

取证各组列出的作废/替代文件已于收尾前清理（2026-12-08）：

- A 组：`images/03-figure23-frontier-score.png`（被 `-full` 替代）、`images/10-limitations-one-node.png`、`images/11-github-repo-stars.png`、`images/11-github-repo-stars-full.png`、`images/11-github-repo.png`、`sources/a-reddit-search.json`（403 页面）
- B 组：`images/13-research-hero.png`、`images/13-research-date-authors.png`（被 `-authors2` 替代）、`images/14-sample-400-250.png`、`images/14-findings-400-250.png`、`images/16-findings-projects.png`（被 `16-projects-14pct` 替代）、`images/btest-top.png`、`images/btest-full2.png`、`sources/b-raw-*.png`（10 个中间图）
- C 组：`images/25-arxiv-abstract.png`（含翻译插件入口）、`images/30-paper-abstract.png`（底部切进表头）、`sources/c-tmp-*.png`（9 个中间图）

不入库、只存本地并传 OpenList 的原件：`sources/c-arxiv-pdf-v2.pdf`（28 MB）、`sources/a-a-paper-pdf.pdf`（2.1 MB）、`sources/b-wp-pdf.pdf`（1.8 MB）、`sources/d-scale-ai4sci-pdf.pdf`，以及 `images/` 下全部图片。文本存档最大为 `b-wp-pdf.txt`（196 KB）与 `b-wp-md.md`（127 KB），均未超 1 MB。
