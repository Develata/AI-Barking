# 1129 期 C 组取证日志

时区：北京时间（UTC+8）。`barking fetch` 的时刻取自 `c-fetch-log.jsonl`；其余按所在批次标注，“约”表示估算。清单文件 `c-fetch-list*.tsv`（含 name、url）在本目录。

| 北京时间 | 工具 | URL 或查询 | 结果 | 备注 |
|---|---|---|---|---|
| 23:05:54 | barking fetch（清单 c-fetch-list.tsv，12 条） | C1 GitHub 仓库与 HF 模型页；C2、C3、C4、C7、C8 arXiv 摘要页；C3 HF 论文页；C5 aboutamazon；C6 weights-as-code；C9 cirg.org 声明页与主页 | ok 11，blocked 1 | c1-hf-model HTTP 401（匿名访问被拒），无 txt |
| 23:06 起 | gh api | `repos/zkpstandard/latticefrontier/commits/fc671dd`、`/commits/3c054e8`、`/commits?per_page=15`、`/contents/index.html`、`/contents/CNAME` | ok | 提交者邮箱已替换为 REDACTED 后写盘（`c-c9-commit-*.json`）；HEAD 页面存 `c-c9-latticefrontier-index-HEAD.html` |
| 23:06 起 | gh api | `repos/QwenAudio/Qwen-Audio-Jev`、`/readme`、`/license`、`/commits`、`/contents/docs/huggingface.md`、`orgs/QwenAudio`、`THIRD_PARTY_NOTICES.md`、`README.zh-CN.md` | ok | 组织页 email 字段已删；THIRD_PARTY_NOTICES 与中文 README 只在会话中核对，未另存 |
| 约 23:06 | curl（--max-time 60） | `https://huggingface.co/goodwin71/Qwen-Audio-Jev-Base`、`-Tiny`、`/api/models/...`、`/api/models?author=goodwin71`、`/api/models?author=FunAudioLLM`、`/api/models?search=jev`、`/api/users/goodwin71/overview`、`/api/organizations/FunAudioLLM/overview`、`https://huggingface.co/goodwin71` | 模型页与模型 API 401；用户页 200，公开模型 0；FunAudioLLM 组织 21 个模型 | 保存 `c-c1-hf-user-goodwin71.*`、`c-c1-hf-funaudiollm-models.json` |
| 约 23:07 | opencli browser（session c1-hf，background） | open + extract `https://huggingface.co/goodwin71/Qwen-Audio-Jev-Base` | 页面标题 “404 – Hugging Face”，正文 106 字符 | 已关闭会话；未登录、未输入任何凭据 |
| 约 23:07 | curl | `https://qwenaudio.github.io/qwen-audio-jev/`（演示页） | 200 | `c-c1-demo-page.html/.txt`；页内只见 “Alibaba · Qwen Audio”，无 20 倍、无许可文字 |
| 约 23:07 | curl + barking html2txt | `https://arxiv.org/abs/2610.21614` | 200 | `c-c1-arxiv-2610.21614.*`（v2 当前版） |
| 23:07:58 | barking heat 第 1 次（组前缀 c） | HN 条目 50689903、50697450、50699217；HN 查询 Qwen-Audio-Jev、CoworkerBench、BaseRSI、Floodgates looped、WorldLeague、TrojanMaxxing、AWS Quick、weights-as-code、Cryptography Incident Review Group；Reddit 查询 6 个 | HN 全部取到（Qwen-Audio-Jev、CoworkerBench、Floodgates looped、WorldLeague 0 命中）；Reddit 6 个全部失败 | 写 `c-heat.json`、`c-hn-50689903.json`、`c-hn-50697450.json`、`c-hn-50699217.json`；Reddit 返回登录页（old.reddit.com/login），不绕过 |
| 约 23:08 | barking heat 第 2 次（组前缀 c2） | HN 查询 Looped Models are Fast Multi-Token Predictors、Floodgates、Benchmarking Physical Agency、Qwen Audio Jev、Qwen-Audio、Evaluating AI Agents as Coworkers、Recursive Self-Improvement Base、Harness Internalization、statements/1、Anthropic results lattice、latticefrontier | 命中 C7（50694426、50657370）、C9（50687504、50692564 等） | 误用了前缀 c2，输出 `c2-heat.json`（第 1 次的 `c-heat.json` 未被覆盖）；两文件均保留 |
| 23:08:49 | barking heat 第 3 次（组前缀 c3） | HN 查询 2611.36650、2611.24578、2611.30989、2610.21614、Qwen-Audio-Jev、QwenAudio、Mercor…、physical agency…、self-improvement… | 全部 0 条 | 写 `c3-heat.json` |
| 23:08:54 | barking fetch（清单 c-fetch-list2.tsv，8 条） | C2、C3、C4、C7、C8 arXiv 全文 HTML；C3 GitHub；C5 CNBC；C9 CyberScoop | ok 8 | 全文 HTML 约 0.5–1.3 MB，txt 均小于 1 MB（最大 `c-c2-arxiv-html.txt` 约 231 KB） |
| 约 23:09 | curl（--max-time 180）+ pdftotext + pdftoppm | `https://arxiv.org/pdf/2611.36650v1` | 200 | `c-c2-arxiv.pdf`、`c-c2-arxiv-p1.txt` 存档；第 1 页渲染图在会话暂存目录，未入库（用于确认 Mercor 标志） |
| 约 23:09 | barking fetch（清单 c-fetch-list3.tsv，2 条） | C6 preprints.org 论文页；C6 GitHub 仓库 | preprints blocked（正文仅 60 字符，疑似前端渲染或拦截，不绕过）；GitHub ok | `c-c6-preprints.html` 只是壳 |
| 约 23:10 | WebSearch（standard） | “Qwen-Audio-Jev open source audio decision model 20x faster”；“Qwen-Audio-Jev CC BY-NC-SA weights Hugging Face goodwin71”；“Qwen-Audio-Jev 20x OR 20 times OR 20倍…”；“千问语音 Qwen-Audio-Jev 开源 通义千问 官方 发布” | 找到 Pandaily、AI Affairs、IAMAG、AlphaXiv 等二手页；官方渠道宣布未命中 | 搜索摘要是模型摘录，不当证据，仅用来定位 URL；其中“模型卡写 CC BY-NC-SA 4.0”无法回溯，见 evidence-c.md |
| 23:10–23:11 | barking fetch（清单 c-fetch-list4/5/6.tsv） | Pandaily、AI Affairs、archive.org wayback 查询 API；arXiv 2610.21614 当前版 HTML；arXiv v1 摘要页与 v1 HTML；IAMAG | ok（wayback 查询 API 返回 81 字节 JSON，无快照，无 txt；Pandaily 正文为前端渲染，txt 仅 1 行，改从 HTML 元描述取摘要） | `c-c1-pandaily.*`、`c-c1-aiaffairs.*`、`c-c1-arxiv-html.*`、`c-c1-arxiv-v1-abs.*`、`c-c1-arxiv-v1-html.*`、`c-c1-iamag.*`、`c-c1-hf-model-wayback-check.json` |
| 23:11:44 | curl（--max-time 60）+ barking html2txt | `https://cirg.org/statements/1/` 第二次读取 | 200，3086 B，内容与 23:05:57 相同，仍 “This statement has not been published yet.” | `c-c9-cirg-stmt1-t1.html/.txt` |

## 失败与未取到

- C1 HF 模型页 `goodwin71/Qwen-Audio-Jev-Base`：fetch 401，opencli 404；`goodwin71` 公开模型 0，模型卡与权重许可无法一手核实。
- Reddit 搜索 JSON（6 个查询）：全部返回登录页，未绕过，Reddit 热度全部未取到。
- C6 preprints.org 论文页：抓取被拦（正文过短）。
- Pandaily 正文：页面前端渲染，仅取到标题与元描述。
- 未抓取：C8 项目页、C7/C8 作者单位页。
- HN 对 C1、C2、C3、C8 无命中（不是漏查：用了标题、arXiv 编号、关键词多种查询）。

## 假设与说明

- 热度时刻：`barking heat` 打印的发帖时刻为北京时间，取页时刻见各行；分数会随时间变化，与扫描值的差异已在 evidence-c.md 勘误一节列出。
- arXiv 页 “Submitted on” 为 UTC 日期；evidence-c.md 的发布时刻已按 UTC 提交时刻换算成北京时间。
- 全程只读：未登录、未输入凭据、未接受 Cookie、未发帖。本组不截图。
- 隐私检查：见最终回报末尾的 grep 结果。
