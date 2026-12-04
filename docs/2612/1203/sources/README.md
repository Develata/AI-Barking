# 1203 期来源索引

## 主帖一：千问 Qwen4-35B-A3B 参数口径（A 组）

- Hugging Face 模型卡：`https://huggingface.co/Qwen/Qwen4-35B-A3B`（`a-hf-modelcard-raw.txt`、`a-hf-modelcard-page.*`；图 `01-qwen4-modelcard-params.png`）
- 仓库元数据：`https://huggingface.co/api/models/Qwen/Qwen4-35B-A3B`（`a-hf-api.json`）、`model.safetensors.index.json`（`a-hf-index.txt`）、分片头部复算（`a-st-headers.py`、`a-param-math.py` 及输出）
- Hugging Face 官方博客：`https://huggingface.co/blog/qwen4`（`a-hf-blog-qwen4.txt`；图 `02-qwen4-hf-blog.png`）
- Qwen Cloud 模型页：`https://www.qwencloud.com/models/qwen4-35b-a3b`（`a-qwencloud-model.txt`；图 `09-qwencloud-35b-total.png`）
- 阿里云百炼帮助页：`https://help.aliyun.com/zh/model-studio/qwen4-35b-a3b`（`a-media-aliyun-help.txt`）
- Unsloth 文档与 GGUF 仓库：`https://unsloth.ai/docs/models/qwen4`（`a-unsloth-docs.*`；图 `03-qwen4-gguf-sizes.png`、`06-qwen4-unsloth-intro.png`、`11-unsloth-iq3xxs-files.png`、`12-unsloth-iq1s-files.png`）、`https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF`（`a-unsloth-gguf-readme.txt`、`a-unsloth-gguf-tree-rec.json`）
- Artificial Analysis 模型页：`https://artificialanalysis.ai/models/qwen4-35b-a3b`（`a-aa-page.*`；图 `04-qwen4-aa.png`、`07-qwen4-aa-specs.png`）
- 中文媒体：IT之家 `https://www.ithome.com/1/036/777.htm`（`a-media-ithome.*`；图 `05-qwen4-media.png`）、搜狐号 `https://www.sohu.com/a/1110225012_122066679`（`a-media-sohu.*`）
- 社区：HN `https://news.ycombinator.com/item?id=50755448`（`a-hn-50755448-*.json`）

## 主帖二：Mistral Crashtral（B 组）

- Mistral 官方博客：`https://mistral.ai/news/mistral-crash-dynamics/`（`b-blog.*`；图 `13-crashtral-blog.png`、`14-crashtral-44-108.png`、`15-crashtral-holdout.png`、`19-crashtral-validation.png`、`20-crashtral-highlights.png`、`21-crashtral-scope.png`）
- 论文：`https://arxiv.org/abs/2612.04257`（`b-paper-abs.*`、`b-paper-html.*`；PDF 原件 `b-paper-pdf.pdf` 存 OpenList，文本 `b-paper-pdf.txt`；图 `17*-paper-*.png`、`18*-paper-*.png`、`22`–`24`）
- 媒体：路透经 CNA（`b-reuters-cna.*`）、IT之家（`b-ithome.*`）、Beloud 聚合页（`b-beloud.*`；图 `16-crashtral-media.png`）等，见 `evidence-b.md`
- 社区：HN `https://news.ycombinator.com/item?id=50745806`（`b2-hn-50745806.json`、`b2-heat.json`）

## 速览（C 组）

- Axel Labs：`https://axel-labs.com/research/deepseek-v4-1-flash-on-one-rtx-4090`（`c-c1-axel.*`）
- Tailscale：`https://tailscale.com/blog/pqc-key-exchange`（`c-c2-tailscale.*`）、changelog（`c-c2-tailscale-changelog.*`）
- OpenEuroLLM Prelude 9B：`https://openeurollm.eu/blog/prelude-announcement`（`c-c3-openeurollm.*`）
- Meta AEGIS-128L：`https://engineering.fb.com/2026/12/02/security/using-ai-to-expand-the-cryptanalytic-frontiers-of-aegis-128l/`（`c-c6-meta-aegis.*`）
- MiniMax M4：`https://www.minimax.io/blog/m4`（`c-c8-minimax-blog.*`）、`https://github.com/MiniMax-AI/MiniMax-M4`（`c-c8-minimax-github.*`）
- OpenAI 营收（CNBC 转述 WSJ）：`https://www.cnbc.com/2026/12/04/openai-revenue-target-wsj.html`（`c-c5-cnbc.*`）
- 已存档未入选：Raschka `c-c4-*`、Anthropic 可解释性优先级 `c-c7-*`

## 归档说明

- 派工单：`.handoff/2026-12-03-1203-evidence.md`（文件名日期为 `barking handoff` 按期号生成；实际派工于 2026-12-05 00:5x 北京时间；工具默认写的“美东本机时区”已手改为北京时间）。主执行方 Claude Opus 5.5；取证 A/B 组 Claude Sonnet 5.5、C 组 Claude Haiku 5.5；独立复核方 GPT（Codex `gpt-6.2-sol`）。
- PDF、HTML 原件与图片存 OpenList，校验见 `offsite.tsv`。抓取记录见 `capture-log-a.md`、`capture-log-b.md`、`capture-log-c.md`。
