# 1218 期取证抓取记录（C 组：速览）

时间均为北京时间（UTC+8，本机时区）。原始记录：`c-fetch-log.jsonl`、`c-heat.json`、`c-digest.md`。C 组不截图。

## 一、文本抓取（`barking fetch`）

工具：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch docs/2612/1218 c <临时清单.tsv>`（临时清单均写于 `/tmp/`，未留仓）。

### 第 1 批（2026-12-20 01:35:07–01:35:13 北京，`/tmp/c-fetch-1218.tsv`，9 条）
- 成功（8 条，HTTP 200，生成 `.headers`/`.html`/`.txt`）：
  - `c-rattle-repo`（`https://github.com/anthropics/rattle`，262,175 B，516 行）
  - `c-rattle-bugs`（`https://modulovalue.com/blog/bugs-in-a-verified-parser/`，19,994 B，121 行）
  - `c-litert-gemma4`（`https://developers.googleblog.com/run-gemma-4-faster-on-desktop-with-new-litert-accelerators/`，53,705 B，323 行）
  - `c-qwen4-adapters`（`https://huggingface.co/blog/qwen4-harness-adapters`，407,317 B，829 行）
  - `c-relic-y2k`（`https://www.gr.inc/releases/relic`，271,428 B，422 行）
  - `c-eff-just-the-links`（`https://www.eff.org/deeplinks/2026/12/just-links-giving-you-control-over-ai-overviews`，60,828 B，478 行）
  - `c-arxiv-2612-28930`（`https://arxiv.org/abs/2612.28930`，41,439 B，236 行）
  - `c-ars-gemini-lawsuit`（`https://arstechnica.com/tech-policy/2026/12/mom-sues-google-says-gemini-urged-teen-daughter-to-run-away`，154,738 B，335 行）
- 拦截（1 条，未生成 `.txt`）：
  - `c-reuters-schumer`（`https://www.reuters.com/world/schumer-says-putting-guardrails-ai-will-top-democrats-agenda-new-congress-2026-12-18/`）：`HTTP/1.1 401 Unauthorized`（774 B，路透反爬拦截）。

### 第 2 批（2026-12-20 01:36:21–01:36:24 北京，`/tmp/c-fetch-1218-supp.tsv`，9 条补证）
- 成功（8 条，HTTP 200）：
  - `c-rattle-api`（`https://api.github.com/repos/anthropics/rattle`，7,279 B JSON，核实建库/推送时间、星数与许可）
  - `c-rattle-commits`（首次抓 `/commits/main` 返回 1,210,801 B 含完整文件改动列表，随后第 3 批以 `--force` 替换为 `?per_page=1` 精简版）
  - `c-rattle-threat-model`（`https://raw.githubusercontent.com/anthropics/rattle/main/rattle/docs/THREAT_MODEL.md`，7,683 B，67 行）
  - `c-eff-just-links-page`（`https://www.eff.org/pages/just-links`，40,130 B，407 行，核实不收集/不分享数据声明与浏览器清单）
  - `c-eff-dec17-schools`（`https://www.eff.org/deeplinks/2026/12/google-dont-stop-schools-give-everyone-choice-over-ai-search`，62,416 B，469 行）
  - `c-relic-hf-org`（`https://huggingface.co/GeneralReasoning`，122,133 B，151 行，核实是否公开发布 Base 权重）
  - `c-relic-hf-chat`（`https://huggingface.co/GeneralReasoning/Relic-Y2K-20B-Chat`，323,880 B，836 行，核实 MMLU/GSM8K 与许可）
  - `c-arxiv-2612-28930-html`（`https://arxiv.org/html/2612.28930v1`，160,880 B，1,378 行，核实数据集、CPU 型号与 BLiMP/CBT/GLUE 细节）
- 拦截（1 条，未生成 `.txt`）：
  - `c-ars-dean-doccloud`（`https://www.documentcloud.org/documents/29002654-stamped-kim-dean-complaint/`）：`HTTP/1.1 403 Forbidden`（2,931 B），诉状原件 PDF 未打开。

### 第 3–5 批（2026-12-20 01:37:01–01:38:19 北京，补齐关键一手与电讯转载，共 8 条）
- 01:37:01–01:37:02（`/tmp/c-fetch-1218-rattle.tsv`，`--force`）：
  - `c-rattle-commits` 替换为 `https://api.github.com/repos/anthropics/rattle/commits?per_page=1`（3,622 B JSON，消除原 1.21 MB 冗余提交文件）
  - `c-rattle-sub-readme`（`https://raw.githubusercontent.com/anthropics/rattle/main/rattle/README.md`，6,690 B，90 行）
- 01:37:32–01:37:34（`/tmp/c-fetch-1218-check2.tsv`）：
  - `c-qwen4-hf-card`（`https://huggingface.co/harness-hub/Qwen4-35B-A3B-pi-adapted`，164,096 B，457 行，核实完整评测表）
  - `c-gr-news`（`https://www.gr.inc/news`，40,202 B，76 行，核实官网新闻发布日期 `13 December 2026`）
- 01:38:17–01:38:19（`/tmp/c-fetch-1218-check3.tsv`）：
  - `c-rattle-syntax-readme`（`https://raw.githubusercontent.com/anthropics/rattle/main/rattle/compiler/syntax/README.md`，2,680 B，30 行，核实解析器对照 `specs/Grammar.antt` 形式化证明）
  - `c-schumer-reuters-kfgo`（`https://kfgo.com/2026/12/18/schumer-says-putting-guardrails-on-ai-will-top-democrats-agenda-in-new-congress/`，89,727 B，215 行，路透社电讯完整转载）
  - `c-schumer-reuters-st`（`https://www.straitstimes.com/world/united-states/putting-guardrails-on-ai-will-top-democrats-agenda-in-new-congress-says-schumer`，132,026 B，171 行，新加坡《海峡时报》转载同篇路透社电讯）
  - `c-dean-techjusticelaw`（`https://techjusticelaw.org/press-releases/google-gemini-ai-chatbot-mental-health-sycophancy-irreparable-harm-urged-dean-teenager/`，124,915 B，137 行，原告代理组织官方新闻稿）

## 二、热度采集（`barking heat`）与索引刷新（`barking digest`）

- `barking heat docs/2612/1218 c`（2026-12-20 01:35:13 北京，输出 `c-heat.json`，26 KB）：
  - HN 9 组查询全部成功（近 7 天自 `2026-12-13T01:35:13+08:00` 起）：
    - `rattle`：`50953345` 757 分 423 评（`github.com/anthropics/rattle`）；`50958822` 540 分 141 评（`modulovalue.com/blog/bugs-in-a-verified-parser/`）
    - `LiteRT`：`50952346` 223 分 47 评（另重复帖 `50944031` 24 分 1 评）
    - `Qwen4`：无 `qwen4-harness-adapters` 独立热帖（最高相关为 JetBrains Junie 27 分）；热度改由 HF 博客与模型卡实时计数补足
    - `Relic-Y2K`：`50946994` 146 分 62 评
    - `Just the Links`：`50893404` 7 分 1 评、`50908802` 5 分、`50965561` 3 分
    - `2612.28930`：`50958326` 102 分 10 评
    - `Schumer AI`：0 命中相关路透报道
    - `mom sues Google Gemini`：`50965413` 9 分 2 评
  - Reddit 4 组查询全部失败（匿名请求被重定向至 `old.reddit.com/login/?reason=lor2`，返回 HTML 非 JSON，未登录、未绕过，错误已记入 `c-heat.json`）。
- `barking digest docs/2612/1218 c ... --brief`（2026-12-20 01:38 北京）：刷新 `c-digest.md`（21 份文本，8 组关键词，累计命中 1,495 行，26,507 B）。

## 三、体积与缺口说明

- **>1 MB 文件检查**：当前 `docs/2612/1218/sources/c-*` 中**无任何 >1 MB 文件**（此前 `c-rattle-commits.json` 一度为 1.21 MB，已用 `?per_page=1` 覆写为 3.5 KB）。当前最大文本 `.txt` 为 `c-arxiv-2612-28930-html.txt`（51 KB），最大原始 `.html` 为 `c-qwen4-adapters.html`（398 KB），均交主执行方按规范决定是否归档 OpenList。
- **未取得直连原件项**：
  1. C7 `reuters.com` 原页返回 HTTP 401，改由 KFGO 与《海峡时报》两处完整路透电讯转载交叉核实全文；
  2. C8 DocumentCloud 诉状 PDF 返回 HTTP 403，未直接核对诉状首页案号（`3:26-cv-16088` 仅见于搜索摘要，故标注未一手核实）；
  3. Reddit 热度因匿名接口要求登录未取得。
- **未做截图**：依派工单“C 组不需要截图，只存档与摘句”，本组未运行 `barking shot`。
