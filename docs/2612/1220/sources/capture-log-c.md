# 1220 期取证抓取记录（C 组：本期速览 L1/L3 一手核验）

时间均为北京时间（UTC+8，本机时区）。原始抓取日志：`c-fetch-log.jsonl`；热度快照：`c-heat.json`；关键词索引：`c-digest.md`。全程只采公开材料，未登录、未互动、未绕过拦截或付费墙、未调用任何读取本机浏览器 Cookie 的工具。

---

## 一、文本与 API 抓取（`barking fetch`）

工具：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch docs/2612/1220 c <临时清单.tsv>`（临时清单均写于 `/tmp/`，未入仓）。共 5 批请求 35 条，成功 32 条（HTTP 200）、受阻 1 条（JS 渲染过短）、失败 2 条（1 条请求超时、1 条 HTTP 404）。

### 第 1 批（2026-12-21 21:50:46–21:50:50 北京，`/tmp/c-fetch-1220-b1.tsv`，9 条，全成功）
- `c-rdi-cyberbingym`（`https://rdi.berkeley.edu/blog/cyberbingym-php2shell` → 跳 `/cyberbingym-php2shell/`）：HTTP 200，HTML 83,113 B，`.txt` 30 KB / 334 行（C1 主源 L3）
- `c-lexuge-robotic-gh`（`https://github.com/LEXUGE/robotic`）：HTTP 200，HTML 180,728 B，`.txt` 6.4 KB / 315 行（C2 仓库页 L1）
- `c-lexuge-robotic-api`（`https://api.github.com/repos/LEXUGE/robotic`）：HTTP 200，JSON 5,316 B（C2 仓库元数据 L1：793 stars / 188 forks / `created_at` / `pushed_at`）
- `c-lexuge-robotic-commits`（`https://api.github.com/repos/LEXUGE/robotic/commits`）：HTTP 200，JSON 4,551 B（C2 提交列表 L1：仅 1 个 commit `38dbc3c8...`）
- `c-lexuge-robotic-readme`（`https://raw.githubusercontent.com/LEXUGE/robotic/HEAD/README.md`）：HTTP 200，`.txt` 8 B（`Removed`）
- `c-wapo-ipsos-pdf`（`https://www.ipsos.com/sites/default/files/ct/news/documents/2026-12/Washington%20Post-Ipsos%20December%202026%20Poll%20Topline%2012.18%20release.pdf`）：HTTP 200，PDF 228,785 B，`.txt` 37 KB / 800 行（C3 Ipsos 12.18 原始 PDF；核查发现 `Questions 7-10 held for future release.`）
- `c-intellect4-blog`（`https://www.primeintellect.ai/blog/intellect-4`）：HTTP 200，HTML 200,529 B，`.txt` 9.3 KB / 274 行（C4 官方博客 L1）
- `c-anthropic-multi-agent-gov`（`https://www.anthropic.com/research/multi-agent-governance`）：HTTP 200，HTML 326,164 B，`.txt` 46 KB / 477 行（C5a 官方研究页 L1）
- `c-lukas-schwab-claude-rates`（`https://lukasschwab.me/blog/gen/dont-pay-claude-api-rates.html`）：HTTP 200，HTML 16,750 B，`.txt` 8.4 KB / 178 行（C6 Lukas Schwab 原博 L1）

### 第 2 批（2026-12-21 21:52:07–21:53:07 北京，`/tmp/c-fetch-1220-b2.tsv`，9 条，成功 8 条、失败 1 条）
- 成功（8 条，HTTP 200）：
  - `c-intellect4-hf`（`https://huggingface.co/PrimeIntellect/INTELLECT-4`）：HTML 231,627 B，`.txt` 12 KB / 592 行（C4 HF 模型卡 L1）
  - `c-intellect4-hf-api`（`https://huggingface.co/api/models/PrimeIntellect/INTELLECT-4`）：JSON 4,510 B（C4 HF API L1：`284,334,567,511` 参数、`license: mit`、`createdAt`、`lastModified`）
  - `c-wapo-ipsos-ipsos-page`（`https://www.ipsos.com/en-us/washington-post-ipsos-december-2026-poll`）：HTML 64,857 B，`.txt` 14 KB / 403 行（C3 Ipsos 专题页，仅链出 12.18 PDF）
  - `c-similarweb-chatgpt-ads`（`https://www.similarweb.com/blog/marketing/advertising/chatgpt-ad-stats/`）：HTML 362,239 B，`.txt` 25 KB / 628 行（C6 Similarweb 12-20 公开报告 L3）
  - `c-neel-nanda-guardian-oped`（`https://www.theguardian.com/commentisfree/2026/dec/18/google-deepmind-ai-development`）：HTML 317,839 B，`.txt` 15 KB / 391 行（C6 Neel Nanda 在《卫报》本人署名专栏 L2）
  - `c-anthropic-expanding-safeguards`（`https://www.anthropic.com/news/expanding-safeguards-ai-research`）：HTML 170,106 B，`.txt` 12 KB / 149 行（12-18 公告，查重确认已在 1219 期发过）
  - `c-anthropic-arm-mhs`（`https://www.anthropic.com/news/model-hardware-standard-research-preview`）：HTML 181,501 B，`.txt` 13 KB / 190 行（MHS 预览页，12-16 更新合作方 Arm）
  - `c-anthropic-multi-agent-appendix`（`https://www.anthropic.com/document/appendix-multi-agent-governance` → 跳转 `assets.claude.com/...pdf`）：PDF 472,729 B，`.txt` 17 KB / 404 行（C5a 附录 PDF）
- 失败（1 条，无 `.txt`）：
  - `c-wapo-ipsos-wapo`（`https://www.washingtonpost.com/technology/2026/12/20/most-americans-fear-ai-will-cause-major-crisis-want-regulation/`）：`timeout: global`（60 秒全局超时，未取得响应）

### 第 3 批（2026-12-21 21:53:38–21:53:44 北京，`/tmp/c-fetch-1220-b3.tsv`，8 条，全成功）
- `c-anthropic-scaling-agents`（`https://www.anthropic.com/institute/scaling-agents`）：HTTP 200，HTML 834,479 B，`.txt` 38 KB / 461 行（C5b 12-15 报告 L1）
- `c-intellect4-tech-report`（`https://www.primeintellect.ai/papers/intellect-4.pdf`）：HTTP 200，PDF 723,366 B，`.txt` 210 KB / 3,199 行（C4 技术报告 PDF L1）
- `c-ipsos-news-hub`（`https://www.ipsos.com/en-us/news-hub`）：HTTP 200，HTML 75,210 B，`.txt` 13 KB / 414 行（排查 C3 是否有 12-20 稿）
- `c-ipsos-insights-hub`（`https://www.ipsos.com/en-us/insights-hub`）：HTTP 200，HTML 80,791 B，`.txt` 12 KB / 415 行（排查 C3 是否有 12-20 稿）
- `c-lexuge-robotic-commit-api`（`https://api.github.com/repos/LEXUGE/robotic/commits/38dbc3c85c2ce903b9b7e3d9694f84fb81101104`）：HTTP 200，JSON 5,067 B（C2 单次提交文件变更明细：`README.md` `+Removed`）
- `c-deploymentsafety-openai`（`https://deploymentsafety.openai.com/`）：HTTP 200，HTML 59,893 B，`.txt` 1.6 KB / 86 行（发现 12-21 新发 `GPT-Ada`）
- `c-anthropic-news-index`（`https://www.anthropic.com/news`）：HTTP 200，HTML 348,593 B，`.txt` 22 KB / 641 行（排查 12-20~21 新闻，最新为 12-18）
- `c-mistral-news-index`（`https://mistral.ai/news`）：HTTP 200，**HTML 1,374,194 B（1.31 MiB，超 1 MB）**，`.txt` 18 KB / 1,362 行（排查 12-20~21 新闻，最新为 12-17 Mistral 5）

### 第 4 批（2026-12-21 21:53:57–21:54:01 北京，`/tmp/c-fetch-1220-b4.tsv`，5 条，全成功）
- `c-openai-gpt-ada`（`https://deploymentsafety.openai.com/gpt-ada`）：HTTP 200，**HTML 1,077,849 B（1.03 MiB，超 1 MB）**，`.txt` 199 KB / 5,534 行（C6-1 12-21 新发 L1）
- `c-claude-dev-faster`（`https://claude.dev/blog/how-we-made-claude-ai-faster/`）：HTTP 200，HTML 294,648 B，`.txt` 24 KB / 312 行（C5b 09-23 工程博客 L1）
- `c-google-blog-ai`（`https://blog.google/technology/ai/` → 跳 `/innovation-and-ai/technology/ai/`）：HTTP 200，HTML 475,080 B，`.txt` 9.3 KB / 674 行（排查 12-20~21 新闻）
- `c-deepseek-api-docs`（`https://api-docs.deepseek.com/`）：HTTP 200，HTML 51,288 B，`.txt` 5.4 KB / 190 行（排查 12-20~21 新闻，最新为 12-14 V4.1-Flash-1214）
- `c-qwen-blog`（`https://qwenlm.github.io/blog/`）：HTTP 200，HTML 13,828 B，`.txt` 4.2 KB / 78 行（提示已迁至 `qwen.ai/research`）

### 第 5 批（2026-12-21 21:54:28–21:54:30 北京，`/tmp/c-fetch-1220-b5.tsv`，4 条，成功 2 条、受阻 1 条、失败 1 条）
- 成功（2 条，HTTP 200）：
  - `c-google-deepmind-blog`（`https://deepmind.google/blog/`）：HTML 189,388 B，`.txt` 20 KB / 834 行（最新为 12-18 `Gemini Helium`）
  - `c-aws-blog`（`https://aws.amazon.com/blogs/aws/`）：**HTML 1,616,207 B（1.54 MiB，超 1 MB）**，`.txt` 28 KB / 646 行（无 12-20~21 新发模型公告）
- 受阻（1 条，未生成 `.txt`）：
  - `c-qwen-ai-research`（`https://qwen.ai/research`）：HTTP 200，HTML 88,880 B，正文过短（4 个非空白字符，须 JS 渲染，未进一步绕过）
- 失败（1 条，无 `.txt`）：
  - `c-wapo-ipsos-pdf-1220`（`https://www.ipsos.com/sites/default/files/ct/news/documents/2026-12/Washington%20Post-Ipsos%20December%202026%20Poll%20Topline%2012.20%20release.pdf`）：HTTP 404 Not Found（验证 Ipsos 官网确未上架 12.20 分册 PDF）

---

## 二、热度采集（`barking heat` + HN Algolia）、查重与索引

1. **`barking dedup`**：
   - 第 1 次（C1–C6 主候选）：`CyberBinGym`、`LEXUGE/robotic`、`Washington Post/Ipsos`、`INTELLECT-4`、`multi-agent-governance`、`Lukas Schwab`、`Similarweb/181,000`、`Neel Nanda` 均 **0 处命中**；`Expanding Safeguards` 命中 1219 期（`daily-scan.md:184`），`GPT-Live-1.2` 命中 1217 期，`Mistral 5` 已在 1217 期发过。
   - 第 2 次（补充发现）：`scaling-agents / 43,000` **0 处命中**；`GPT-Ada` 仅 `Ada` 模糊命中 1111 期考古学者 `Estrada-Belli`，实际 **0 重复**。
2. **`barking heat docs/2612/1220 c`**（`2026-12-21T21:52:17+08:00`，写入 `c-heat.json`，HN 搜索自 `2026-12-14T21:52:17+08:00` 起，9 组查询 0 失败）：
   - `LEXUGE/robotic`：`50976255` **1,593 分 643 评**（`12-20 20:37` 北京 `Block Anthropic traffic from your websites`）；`50990598` 1 分 1 评（`12-21 21:51` 北京 `"Block Anthropic" Removed from GitHub`）
   - `dont-pay-claude-api-rates`：`50971112` **981 分 444 评**（`12-20 06:47` 北京 `Don't pay Claude API rates`）
   - `Neel Nanda`：引 X 贴 `50956920` 162 分 251 评（`12-19 04:30` 北京）、《卫报》本人专栏 `50956607` 20 分 0 评（`12-19 04:03` 北京）、AP 6 分、WaPo 12-20 专访 `50982851` 5 分 2 评
   - `INTELLECT-4`：`50961892` 4 分 0 评（`12-19 13:40` 北京）、`50972132` 2 分 0 评
   - `multi-agent-governance`：`50962567` 3 分 1 评（`12-19 15:26` 北京）、`50958287` 1 分 0 评
   - `cyberbingym`、`Washington Post-Ipsos`、`chatgpt-ad-stats`：0 命中
3. **HN Algolia 公开接口补查**（`21:55` 北京，不覆盖 `c-heat.json`）：
   - `scaling-agents`：`50902486` **39 分 9 评**（`2026-12-15T08:52:19Z`＝北京 `12-15 16:52`）
   - `GPT-Ada`：0 命中（当日新发）
4. **`barking digest`**：生成 `docs/2612/1220/sources/c-digest.md`（截至第 4 批索引 26 份文本、累计命中 743 行、6,799 字节；第 5 批纯排查页已单独grep核对日期）。

---

## 三、体积检查（> 1 MB 文件）与抓取缺口

- **超过 1 MB 的文件清单（共 3 份，均为 `.html` 原件，无任何 `.txt`/`.json`/`.pdf` 超 1 MB）**：
  1. `docs/2612/1220/sources/c-aws-blog.html`：**1,616,207 B（~1.54 MiB / 1.62 MB）**
  2. `docs/2612/1220/sources/c-mistral-news-index.html`：**1,374,194 B（~1.31 MiB / 1.37 MB）**
  3. `docs/2612/1220/sources/c-openai-gpt-ada.html`：**1,077,849 B（~1.03 MiB / 1.08 MB）**（注：其核心正文与数字已全部从 `.txt` 逐字摘入 `evidence-c.md`）
  按“不删除”规范全部保留在 `sources/`，供主执行方归档或决策。
- **抓取失败 / 受阻 / 缺口清单**：
  1. `c-wapo-ipsos-wapo`（WaPo 12-20 报道）：60 秒全局超时失败，未能获取。
  2. `c-wapo-ipsos-pdf-1220`（试探性 Ipsos 12-20 PDF URL）：HTTP 404 Not Found；已核验的 `12.18 release.pdf` 明确标注 `Questions 7-10 held for future release.`，故 C3 传言中的 71%/25%/68% 缺少 L1 一手 PDF 原件支持。
  3. `c-qwen-ai-research`（`https://qwen.ai/research`）：HTTP 200 但仅 4 个非空白字符（JS 渲染壳），未作无头浏览器绕过，标为受阻缺口。
