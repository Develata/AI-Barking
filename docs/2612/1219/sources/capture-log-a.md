# 1219 期取证抓取记录（A 组）

时间均为北京时间（UTC+8，本机时区）。原始抓取日志：`a-fetch-log.jsonl`；关键词索引：`a-digest.md`；热度记录：`a-heat.json`（及直抓 HN 页面 `a-hn-50972208.*`、`a-hn-50972351.*`）。

## 一、文本与原件抓取（`barking fetch`）

共分 5 批调用 `barking fetch docs/2612/1219 a <临时清单.tsv>`（含 1 批针对 4 条瞬时 EOF 失败项的 `--force` 重试；临时清单均写于 `/tmp/`，未入仓），时间 2026-12-20 23:38:48–23:43:09 北京。去重后共抓取 **40 个目标 URL**：最终成功 **38 条**（HTTP 200，其中 36 条带派生 `.txt`，2 条为 GitHub JSON API）、受阻 **2 条**（`alphaxiv.org` 的 `/abs/` 与 `/pdf/` 均返回 HTTP 403 Cloudflare 质询）、最终失败 **0 条**。

### 成功条目（38 条，HTTP 200，正文可读）

| 存档前缀（`a-*`） | URL | 北京时刻 | 类型 / 体积 | 行数 | 用途 |
|---|---|---|---|---|---|
| `a-gh-readme` | `https://raw.githubusercontent.com/openai/math/main/README.md` | 23:38:49 | Text 4.3 KB | 53 | L1 仓库总说明（未具名内部模型、“原始研究数据”） |
| `a-gh-history` | `https://raw.githubusercontent.com/openai/math/main/history.md` | 23:38:49 | Text 14 KB | 151 | L1 12/19 更新记录（family 386 范围与边界） |
| `a-gh-386-doc` | `https://raw.githubusercontent.com/openai/math/main/lean/docs/386.md` | 23:38:50 | Text 3.3 KB | 31 | L1 family 386 Lean 形式化范围与 Comparator 链接 |
| `a-gh-bsd-comparator` | `https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/BSD.lean` | 23:38:50 | Text 1.7 KB | 61 | L1 弱 BSD 挑战陈述（含 `sorry` 占位） |
| `a-gh-bsd-weakbsd` | `https://raw.githubusercontent.com/openai/math/main/lean/OAI/NumberTheory/BSD/WeakBSD.lean` | 23:38:50 | Text 4.1 KB | 108 | L1 弱 BSD 证明入口（调用 `RADCOM.main`，无 `sorry`） |
| `a-gh-bsd-json` | `https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/BSD.json` | 23:42:24 | JSON 287 B | 8 | L1 Comparator 配置（允许标准三公理、`enable_nanoda: false`） |
| `a-gh-bsd-preprint-readme` | `https://raw.githubusercontent.com/openai/math/main/preprints/On-the-Birch-and-Swinnerton-Dyer-Conjecture-for-elliptic-curves-over-Q-December-19-2026/README.md` | 23:38:50 | Text 2.1 KB | 31 | L1 主论文目录说明（改题后 896 页版） |
| `a-gh-bsd-old-readme` | `https://raw.githubusercontent.com/openai/math/82134501e62799757b9ca899d24403885c3dd1bf/preprints/The-rank-conjecture-of-Birch-and-Swinnerton-Dyer-for-elliptic-curves-over-Q-December-19-2026/README.md` | 23:42:24 | Text 2.1 KB | 31 | L1 旧提交 `82134501e6` 主论文说明（改题前 893 页版） |
| `a-gh-sha-preprint-readme` | `https://raw.githubusercontent.com/openai/math/main/preprints/Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-2026/README.md` | 23:38:51 | Text 2.2 KB | 31 | L1 伴随论文 2（Sha 群有限性，606 页） |
| `a-gh-rh-preprint-readme` | `https://raw.githubusercontent.com/openai/math/main/preprints/The-Riemann-hypothesis-for-elliptic-curves-over-Q-and-their-symmetric-powers-December-19-2026/README.md` | 23:38:51 | Text 2.3 KB | 31 | L1 伴随论文 3（椭圆曲线及对称幂 RH，988 页） |
| `a-gh-tate-preprint-readme` | `https://raw.githubusercontent.com/openai/math/main/preprints/The-Tate-conjecture-for-divisors-in-positive-characteristic-December-19-2026/README.md` | 23:38:51 | Text 2.3 KB | 33 | L1 伴随论文 4（正特征 Tate 猜想与函数域完整 BSD，79 页） |
| `a-gh-pr10` | `https://github.com/openai/math/pull/10` | 23:38:50 | HTML 219 KB | 418 | L1 PR #10 网页（含“未本地跑 Lean/Comparator”原句） |
| `a-gh-pr10-api` | `https://api.github.com/repos/openai/math/pulls/10` | 23:42:23 | JSON 22 KB | - | L1 PR #10 精确元数据（时间、+3,761,776 行、23,659 文件） |
| `a-gh-pr10-reviews-api` | `https://api.github.com/repos/openai/math/pulls/10/reviews` | 23:42:23 | JSON 3.7 KB | - | L1 PR #10 审阅记录（27s/28s 两份空评语 APPROVED） |
| `a-gh-formalization-yaml` | `https://raw.githubusercontent.com/openai/math/main/lean/formalization.yaml` | 23:42:23 | Text 105 KB | 2366 | L1 形式化总表（含 `review: status: unchecked`） |
| `a-gh-contents` | `https://raw.githubusercontent.com/openai/math/main/CONTENTS.md` | 23:42:23 | Text 660 KB | 9540 | L1 全库手稿索引（family 386 完整摘要与声称口径） |
| `a-mit-sutherland-bsd` | `https://math.mit.edu/~drew/openai-bsd/` | 23:38:49 | HTML 56 KB | 507 | L3 MIT Andrew Sutherland 独立 Lean 核验页（48/48 全过） |
| `a-isitsolved-home` | `https://isitsolved.com/` | 23:42:25 | HTML 234 KB | 860 | L3/L5 社区问题追踪总页（含 12/10 ETH Zürich NS 差异记录） |
| `a-isitsolved-bsd` | `https://isitsolved.com/birch-swinnerton-dyer` | 23:43:09 | HTML 47 KB | 324 | L3/L5 社区追踪 BSD 专页（截至抓取仍标 `Claimed`） |
| `a-clay-millennium` | `https://www.claymath.org/millennium-problems/` | 23:38:50 | HTML 180 KB | 219 | L1 克雷官网 7 题总表（Active 2 / Unsolved 4 / Solved 1） |
| `a-clay-bsd` | `https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/` | 23:38:51 | HTML 203 KB | 265 | L1 克雷官网 BSD 专页（标 `Unsolved`） |
| `a-clay-ns` | `https://www.claymath.org/millennium/navier-stokes-equation/` | 23:42:26 | HTML 199 KB | 245 | L1 克雷官网 NS 专页（对照：标 `Active`） |
| `a-clay-rh` | `https://www.claymath.org/millennium/riemann-hypothesis/` | 23:42:26 | HTML 198 KB | 239 | L1 克雷官网 RH 专页（对照：标 `Active`） |
| `a-clay-rules` | `https://www.claymath.org/millennium-problems/rules/` | 23:38:51 | HTML 168 KB | 161 | L1 克雷官网获奖规则页（发表 + 2 年 + 共识） |
| `a-clay-rules-pdf` | `https://www.claymath.org/wp-content/uploads/2022/03/millennium_prize_rules_0.pdf` | 23:38:52 | PDF 42 KB（`.txt` 18 KB） | 205 | L1 克雷 2018-09-26 修订规则全文 |
| `a-clay-birchswin-pdf` | `https://www.claymath.org/wp-content/uploads/2022/05/birchswin.pdf` | 23:40:51（重试成功） | PDF 140 KB（`.txt` 16 KB） | 235 | L1 Andrew Wiles 执笔克雷官方 BSD 命题说明（确认原题为秩相等、首项公式为 Remark 1） |
| `a-hn-50972208` | `https://news.ycombinator.com/item?id=50972208` | 23:40:52（重试成功） | HTML 368 KB | 1988 | L6 HN 主讨论帖（323 分 / 254 评，定位 Sam Altman 与 Dan Roberts 原帖及 MIT 核验链接） |
| `a-hn-50972351` | `https://news.ycombinator.com/item?id=50972351` | 23:40:51（重试成功） | HTML 5.6 KB | 23 | L6 HN 副帖（83 分 / 1 评，定位旧提交 `82134501e6`） |
| `a-en-officechai` | `https://officechai.com/ai/openai-birch-and-swinnerton-dyer-rank-conjecture/` | 23:40:08 | HTML 270 KB | 156 | L4/L5 英文科技报道（早于 MIT 核验的快照对照） |
| `a-cn-cls-2566933` | `https://m.cls.cn/detail/2566933` | 23:39:53 | HTML 34 KB | 19 | L4 财联社快讯（12-20 10:36） |
| `a-cn-cls-2566968` | `https://m.cls.cn/detail/2566968` | 23:39:54 | HTML 50 KB | 107 | L4 财联社深度稿（12-20 14:07） |
| `a-cn-ifeng-bsd` | `https://tech.ifeng.com/c/8z0PBxZ7G4F` | 23:40:09 | HTML 219 KB | 73 | L4 凤凰网科技（12-20 10:52 / 更新 11:42，最克制对照） |
| `a-cn-sina-8255353` | `https://finance.sina.com.cn/tech/roll/2026-12-20/doc-inketzcv8255353.shtml` | 23:39:55 | HTML 120 KB | 360 | L5 新浪科技滚动（12-20 11:05，转“市场资讯”） |
| `a-cn-163-lekdafp2` | `https://www.163.com/dy/article/LEKDAFP20511AQHO.html` | 23:39:54 | HTML 192 KB | 1279 | L5 网易订阅同源稿（《突发！OpenAI宣称又攻克一道千禧年难题「BSD秩猜想」》） |
| `a-cn-163-lejbunmj` | `https://c.m.163.com/news/a/LEJBUNMJ05118O8G.html` | 23:39:54 | HTML 120 KB | 347 | L5 爱范儿网易号（12-20 11:22，《千禧年难题快被 AI 包圆了》） |
| `a-cn-sina-k` | `https://k.sina.com.cn/article_5703921756_153faf05c019059ndv.html` | 23:39:56 | HTML 104 KB | 383 | L5 新智元新浪号（12-20 12:24，《千禧年7大难题或仅剩3道！》） |
| `a-cn-sina-cj` | `https://cj.sina.cn/articles/view/4040627956/f0d716f407201qx9i` | 23:39:55 | HTML 40 KB | 230 | L5 新浪财经看点资讯 AI 生成稿（12-20 19:11，《AI连破5个千禧年难题》，所称采样次数在所查来源中未找到出处） |
| `a-cn-huxiu-15466` | `https://www.huxiu.com/ainews/15466.html` | 23:41:01（重试成功） | HTML 56 KB | 55 | 查实为 10 月 7 日旧闻（722 篇论文），仅作排除记录 |

### 受阻条目（2 条，未绕过反爬/质询）

- `a-alphaxiv-bsd`（`https://www.alphaxiv.org/abs/2612.birch-and-swinnerton-dyer-rank-conjecture`）：23:38:50 返回 `HTTP/1.1 403 Forbidden`，响应含 `cf-mitigated: challenge` 及 `_cf_chl_opt`（Cloudflare 质询），无 `.txt`。严格遵守规范未绕过质询。
- `a-alphaxiv-bsd-pdf`（`https://www.alphaxiv.org/pdf/2612.birch-and-swinnerton-dyer-rank-conjecture`）：23:42:24 同样返回 `HTTP/1.1 403 Forbidden`（Cloudflare 质询），无 `.txt`。由于 alphaXiv 展示的正是 `openai/math` 同一预印本，已直接从 `openai/math` 官方仓库核验 PDF 页数、LaTeX 源码（摘要、引言、Tunnell 推论）及 README。

## 二、热度与补充一手核验（`barking heat` / `curl` / `pdfinfo`）

1. **`barking heat`**（23:38:53 北京，写入 `a-heat.json`）：
   - HN 搜索 `"Birch and Swinnerton-Dyer"` 命中 4 条：主帖 `50972208`（323 分 / 254 评，北京 12-20 08:59 提交，指向 `alphaxiv.org`）、副帖 `50972351`（83 分 / 1 评，北京 12-20 09:22 提交，指向旧提交 `82134501e6`），均已用 `barking fetch` 抓取归档。
   - Reddit 搜索被重定向至 `old.reddit.com/login`（返回 HTML 登录页），未绕过登录，已记入 `a-heat.json` errors。
2. **公开只读社媒原帖存档**（`curl -sL` 经 `api.fxtwitter.com`，无登录/无本机 Cookie）：
   - `a-x-sama-bsd.json`（2.3 KB，23:41 北京）：Sam Altman 帖 `2134459705598894566`（`2026-12-20 01:23:44 UTC` = 北京 `09:23:44`）。
   - `a-x-danroberts-bsd.json`（2.2 KB，23:41 北京）：Dan Roberts 帖 `2134458685774876774`（`2026-12-20 01:19:41 UTC` = 北京 `09:19:41`）。
3. **GitHub API 与 PDF 页数实测**（只读 API 与 `/tmp/oai-bsd-check/` 临时下载核验，不将 14+ MB 论文大 PDF 塞入仓内）：
   - `api.github.com/repos/openai/math/commits/da599f2cec.../check-runs`：实测仅 1 条 check-run（`lock`，来自 `.github/workflows/lock-prs.yml`），无 Lean CI。
   - `api.github.com/repos/openai/math/commits/82134501e6...`：实测旧提交作者时间 `2026-12-20T00:31:14Z`，提交时间 `00:37:23Z`。
   - `pdfinfo` 实测 5 份官方 PDF：旧提交主论文 **893 页**（4.73 MB）；合入版主论文 **896 页**（4.77 MB）、Sha 有限性 **606 页**（3.34 MB）、椭圆曲线及对称幂 RH **988 页**（5.25 MB）、正特征除子 Tate 猜想 **79 页**（951 KB）；合入版 4 篇合计精确等于 **2,569 页**。
   - 直接读取合入版主论文 `build/main.tex`（L1–360 及 Tunnell 推论段 L62071–62106）核验摘要、引言边界声明与定理编号。

## 三、大文件、索引与截图说明

- **>1 MB 文件检查**：本组（`a-*`）存档中**无任何单个文件超过 1 MB**（无论纯文本还是 HTML/PDF；本组最大文件为 `a-gh-contents.txt` 676 KB 与 `a-hn-50972208.html` 368 KB）。4 篇巨幅论文 PDF（合计 14.3 MB）仅于 `/tmp/oai-bsd-check/` 临时核验页数，未写入仓内。
- **截图**：本次核心页面（GitHub PR #10、MIT Andrew Sutherland 核验页、Clay 官网 BSD 页与总表）均为稳定公开页，候选批注图 01–04 已在 `evidence-a.md` 记录精确 URL 与逐字摘句并注明“后补”，待正文定稿后统一截切批注。
- **索引刷新**：23:43 运行 `barking digest docs/2612/1219 a ... --brief` 更新 `a-digest.md`（36 份文本，2 组关键词，累计命中 630 行，26,190 字节）。
