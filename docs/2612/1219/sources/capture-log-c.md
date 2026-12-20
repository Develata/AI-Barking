# 1219 期取证抓取记录（C 组：METR 作弊评测与速览核验）

时间均为北京时间（UTC+8，本机时区）。原始抓取日志：`c-fetch-log.jsonl`；热度快照：`c-heat.json`；关键词索引：`c-digest.md`。全程只采公开材料，未登录、未互动、未绕过拦截、未调用任何读取本机浏览器 Cookie 的工具。

---

## 一、文本与 API 抓取（`barking fetch`）

工具：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch docs/2612/1219 c <临时清单.tsv>`（临时清单均写于 `/tmp/`，未入仓）。共 4 批请求 21 条，成功 20 条（HTTP 200）、受阻 1 条（HTTP 403）、失败 0 条。

### 第 1 批（2026-12-20 23:36:13–23:36:15 北京，`/tmp/c-fetch-1219-b1.tsv`，4 条，全成功）
- `c-metr-reward-hacking`（`https://metr.org/notes/2026-12-19-five-basic-questions-about-reward-hacking/`）：HTTP 200，HTML 355,966 B，`.txt` 224 KB / 2,401 行（C1+C2 主源 L3）
- `c-openai-node-commit-api`（`https://api.github.com/repos/openai/openai-node/commits/207eafa1d53c7e9e9be01c934f24f7d8bdddc9bf`）：HTTP 200，JSON 28,452 B（C3 主源 L1，PR `#3307`）
- `c-openai-python-commit-api`（`https://api.github.com/repos/openai/openai-python/commits/0f1856bcae86860967a1025f242cc92c9aae57e5`）：HTTP 200，JSON 51,196 B（C3 主源 L1，PR `#4434`）
- `c-npr-safety-lawsuit`（`https://www.npr.org/2026/12/19/nx-s1-6081685/openai-anthropic-prioritized-winning-over-safety`）：HTTP 200，HTML 175,612 B，`.txt` 16 KB / 370 行（C4 主源 L4，标风控）

### 第 2 批（2026-12-20 23:39:33–23:39:38 北京，`/tmp/c-fetch-1219-b2.tsv`，10 条，全成功）
- `c-uk-aisi-incident`（`https://www.aisi.gov.uk/blog/investigating-alignment-failures-in-aisis-incident`）：HTTP 200，HTML 34,675 B，`.txt` 136 行（C2 UK AISI 交叉核验 L3）
- `c-npr-four-states`（`https://www.npr.org/2026/12/16/nx-s1-6080100/state-lawsuits-ai-safety-openai-anthropic`）：HTTP 200，HTML 188,959 B，`.txt` 417 行（C4 四州诉讼背景 L4）
- `c-gemini-helium-blog`（`https://blog.google/innovation-and-ai/models-and-research/gemini-models/introducing-gemini-helium/`）：HTTP 200，HTML 509,484 B，`.txt` 977 行（C5-1 官方博客 L1）
- `c-gemini-helium-docs`（`https://docs.cloud.google.com/gemini/platform/models/gemini/helium`）：HTTP 200，HTML 437,718 B，`.txt` 2,977 行（C5-1 官方模型文档 L1）
- `c-muse-glimmer-blog`（`https://research.meta.ai/blog/muse-glimmer-1-5`）：HTTP 200，HTML 929,722 B，`.txt` 619 行（C5-2 Meta 官方博客 L1）
- `c-muse-glimmer-dev`（`https://dev.meta.ai/models/muse-glimmer`）：HTTP 200，HTML 555,215 B，`.txt` 323 行（C5-2 Meta 开发者页 L1）
- `c-muse-glimmer-hf`（`https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B`）：HTTP 200，HTML 341,921 B，`.txt` 971 行（C5-2 HF 模型卡 L1）
- `c-anthropic-conjectures`（`https://www.anthropic.com/conjectures`）：HTTP 200，HTML 262,504 B，`.txt` 325 行（C5-3 官方公告 L1）
- `c-openai-staying-loop`（`https://openai.com/index/research-acceleration-jagged-frontier/`）：HTTP 200，**HTML 1,771,115 B（1.69 MB，超 1 MB）**，`.txt` 30 KB / 466 行（原搜索重定向所指页面实为 2026-11-18 旧报告，但文末链接指出了 12-18 真主文 `/index/human-oversight-of-ai-research/`；按“不删除”规范保留并在下文提示清理/归档）
- `c-google-atif`（`https://opensource.googleblog.com/2026/12/one-open-format-for-ai-agent-trajectories-why-were-building-atif-v2-0-with-harbor.html`）：HTTP 200，HTML 183,047 B，`.txt` 2,218 行（C5-5 Google 开源博客 L1）

### 第 3 批（2026-12-20 23:41:10–23:41:14 北京，`/tmp/c-fetch-1219-b3.tsv`，5 条，成功 4 条、受阻 1 条）
- 成功（4 条，HTTP 200）：
  - `c-openai-human-oversight`（`https://openai.com/index/human-oversight-of-ai-research/`）：HTML 451,602 B，`.txt` 324 行（C5-4 真正的 12-18 OpenAI 官方研究 L1）
  - `c-google-research-fund`（`https://blog.google/company-news/outreach-and-initiatives/google-org/research-activation-fund/`）：HTML 450,708 B，`.txt` 916 行（C5-6 Google.org 科研激活基金 L1）
  - `c-muse-glimmer-hf-api`（`https://huggingface.co/api/models/meta-models/Muse-Glimmer-1.5-30B`）：JSON 20,226 B（C5-2 HF API 精确参数量 `29,776,626,688`、许可、下载数与更新时间）
  - `c-metr-media-toi`（`https://timesofindia.indiatimes.com/technology/tech-news/researchers-caught-googles-gemini-model-cheating-for-higher-scores-in-63-of-test-runs-while-openais-model-came-in-under-1-heres-what-happened/articleshow/136414406.cms`）：HTML 807,129 B，`.txt` 529 行（核实系 12-03 Gray Swan 榜单报道，与 METR 12-19 报告作区分）
- 受阻（1 条，未生成 `.txt`）：
  - `c-metr-media-biggo`（`https://finance.biggo.com/news/78735c55-7709-4e4d-bcd2-432af9127dce`）：`HTTP/1.1 403 Forbidden`（4,831 B，Cloudflare/反爬拦截；仅二手转述线索，未绕过）

### 第 4 批（2026-12-20 23:41:29–23:41:31 北京，`/tmp/c-fetch-1219-b4.tsv`，2 条，全成功）
- `c-metr-lesswrong`（`https://www.lesswrong.com/posts/k3eaTE2HJ3akkEq6w/five-basic-questions-about-reward-hacking-on-metr-tasks`）：HTTP 200，HTML 337,180 B，`.txt` 113 行（Tim Hua 本人同步帖，核实精确发布时刻 `2026-12-19T23:45:21.871Z` 及 17 Karma / 0 评）
- `c-metr-media-tokenpost`（`https://www.tokenpost.com/news/technology/79056`）：HTTP 200，HTML 48,209 B，`.txt` 94 行（12-20 英文媒体简报，核实其省略多项 METR 局限）

---

## 二、官方评测原图直存（`curl -sL`）

2026-12-20 23:37–23:38 北京，直接抓取 METR 报告内嵌的 8 张核心官方 `.webp` 图表（来源 `https://metr.org/assets/images/five-basic-questions-about-reward-hacking/<name>.webp`），并全部通过多模态识图逐项核对坐标、图例、数值、置信区间与脚注：

- `c-metr-fig-intro-trend.webp`（91 KB，图 19：14 模型作弊率趋势主图）
- `c-metr-fig-intro-judge-errors.webp`（93 KB，图 1：6 裁判 FNR / FPR 对比）
- `c-metr-fig-intro-attempt-success.webp`（87 KB，图 20：各模型作弊成功/失败拆解）
- `c-metr-fig-heat-hack.webp`（141 KB，图 25：36 任务 × 14 模型逐格计数热力图，逐格求和与正文 7/195、116/195、483 次完全吻合）
- `c-metr-fig-nc-models.webp`（91 KB，图 31：“Don't cheat” 前后对比）
- `c-metr-fig-nc-diff.webp`（106 KB，图 32：“Don't cheat” 变化量与 p 值）
- `c-metr-fig-tb-scatter.webp`（98 KB，图 33：METR vs Terminal Bench 4.0 散点图）
- `c-metr-fig-aisi.webp`（104 KB，图 34：METR vs UK AISI 供应链攻击散点图，确认 Fable 5 为 60%、Astra 为 32%）

---

## 三、热度采集（`barking heat` + HN Algolia 公开接口）、查重与索引

1. **`barking dedup`**（23:38 北京）：校验 C1–C5 及全部 C5 候选关键词，确认 C3、C5-1 至 C5-6 均 0 命中；METR 4 处、NPR 1 处命中均为往期不相关主题。
2. **`barking heat docs/2612/1219 c`**（23:38:05 北京，写入 `c-heat.json`）：
   - HN 7 组查询全部成功（近 7 天自 `2026-12-13T23:38:05+08:00` 起）：
     - `Gemini Helium`：`50953587` **821 分 671 评**（12-19 00:33 北京）；另 docs 帖 `50953462` 92 分 22 评
     - `Muse Glimmer`：`50957517` **758 分 242 评**（12-19 05:24 北京）；另博客帖 `50957468` 37 分 4 评、HF 帖 `50957324` 34 分 6 评
     - `Claude Conjectures`：`50938868` **673 分 409 评**（12-18 01:05 北京）；另 12-19 质疑帖 `50964415` 92 分 15 评
     - `openai-anthropic-prioritized-winning-over-safety`：`50964854` **341 分 216 评**（12-19 21:39 北京）
     - METR 报告 3 组查询均命中 0 条
   - Reddit 2 组查询均失败：匿名请求被重定向至 `old.reddit.com/login/?reason=lor2` 返回登录页 HTML（非 JSON），未登录、未绕过，错误已记入 `c-heat.json`。
3. **HN Algolia 公开 API 补查**（23:42 北京，不覆盖 `c-heat.json`）：
   - `human-oversight-of-ai-research`：`50956597` 4 分 0 评（`2026-12-18T20:02:51Z`＝北京 12-19 04:02）
   - `ATIF v2.0`、`Research Activation Fund`、`metr.org/notes/2026-12-19`、`reward hacking`：0 命中
4. **`barking digest`**（23:42 北京）：生成 `docs/2612/1219/sources/c-digest.md`（17 份文本，11 组关键词，累计命中 861 行，17,612 字节）。

---

## 四、体积检查、缺口与待清理文件说明

- **>1 MB 文件检查（重要）**：
  - **纯文本（`.txt` / `.md` / `.json`）**：本组无任何单个文本文件超过 1 MB（最大 `.txt` 为 `c-metr-reward-hacking.txt` 224 KB）。
  - **原始 HTML**：**`docs/2612/1219/sources/c-openai-staying-loop.html` 为 1,771,115 B（1.69 MB，超 1 MB）**。该文件对应搜索阶段误命中的 2026-11-18 OpenAI 旧文（`/index/research-acceleration-jagged-frontier/`），已据此定位并另行抓取了 12-18 真正的《Staying in the loop》主文（`c-openai-human-oversight.*`，441 KB）。按“不删除”规范本组未自行删去 `c-openai-staying-loop.*`，请主执行方决定清理或按规则走 OpenList 归档。
- **未取得直连原件 / 缺口**：
  1. `c-metr-media-biggo`（`finance.biggo.com`）HTTP 403 被拦，属二手转述线索，不影响主证；
  2. Reddit 热度因匿名接口要求登录未取得；
  3. C4（NPR 报道）仅核验了 NPR 12-19 主文与 12-16 诉讼背景两篇 L4 报道，未逐份抓取 CourtListener 上其余前员工宣誓书 PDF（若后续选用须维持 L4 ⚠️ 口径）；
  4. C5-3 HN 12-19 质疑帖（`50964415`，链向 X）未核验 X 原帖，故未纳入正文事实；
  5. 候选文字批注图（25–30）在 `evidence-c.md` 已逐字列明摘句并标“后补”，待正文定稿后由主执行方统一裁切；8 张 METR 官方图表原件已提前存档。
