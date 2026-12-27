# 1226 期取证抓取记录（A 组：OpenAI 数学仓库称证完 BSD 猜想）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区；北京时间 = 本机时间；UTC +8 小时）。本组执行方直接完成，未再派子代理。
- **工具**：现成二进制 `/Users/develata/gitclone/AI-Barking/tools/barking/target/release/barking`（`fetch` / `heat` / `shot` / `sheet` / `digest`），配合无头 Chrome；未依赖 opencli（本机未安装，`barking shot` 正常完成），未登录、未用 Cookie、未互动、未绕过付费墙或任何质询，未运行会读取本机浏览器 Cookie 的工具。
- **机器日志**：`a-list.tsv`–`a-list10.tsv`（10 份清单）、`a-fetch-log.jsonl`（79 条，00:11:40–00:21:44）、`a-shots-log.jsonl`（26 条，00:22:28–00:24:47）、`a-heat.json`（fetched_bj `2026-12-28T00:12:13+08:00`）、`a-digest.md`（2026-12-28T00:26:57+08:00）。本组未用 `a-shots.toml`，截图直接用 `shot page`、`shot blocks --find`、`shot block` 与 `sheet`。
- **超 1 MB**：本组恰有 **2 个**超 1,000,000 B 文件，均保留、未删，特此标出：`sources/a-gh-commit-1225.json` **1,092,747 B**（文本 JSON，GitHub commit API 返回，文件列表被截断为 300 项）；`sources/a-gh-paper387-pdf.pdf` **1,075,386 B**（二进制 PDF，文本提取件 `a-gh-paper387-pdf.txt` 5,329 行）。其余 `a-*` 均小于 1 MB（最大 `a-gh-contents-md.txt` 684,153 B、`a-gh-pr11-files.json` 658,953 B、`a-hn-50972208.html` 452,175 B）。
- **一手来源状态**：GitHub 官方仓库文件、family 387 论文 PDF、Lean 文档与 Comparator、GitHub API、克雷现行页/总表/规则网页与 PDF、Wayback 4 个快照、MIT Sutherland 页、isitsolved 页、IT之家、中国青年报（三家转载）、fxtwitter 两条状态 JSON 均已取到；AIHOT 首页、Reddit 搜索、fxtwitter `/gdb` 资料端点、《科学》原文、OpenAI 官方团队页、12-21 至 12-26 之间 Clay 快照未取到（详见“五、失败与未完成”）。

## 一、文本抓取（`barking fetch`）

均记录于 `a-fetch-log.jsonl`：79 条中 **77 条 HTTP 200、1 条 HTTP 404、1 条失败（status=null）**。下列按主题归组，具体 URL/时间/字节/哈希以日志与清单为准。

### 成功且本组实际取用

| 存档名 | URL | 时间（北京） | HTTP | 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `a-gh-history-main` | https://raw.githubusercontent.com/openai/math/main/history.md | 00:11:41 | 200 | 16,738 | 16,738 B / 170 行 | ok；12-25 节 L5–L22（family 387、8 篇）、12-19 节 L24–L34、10-07 节 L144–L170；核心主张原文 |
| `a-gh-readme-main` | https://raw.githubusercontent.com/openai/math/main/README.md | 00:11:40 | 200 | 4,417 | 4,417 B / 53 行 | ok；L3 未具名内部模型、L7 不同验证阶段、L12 raw research data、L16 764 篇/382 家族、L21 ~42%、L44 约 4,000 题、每个结果平均 3 小时 ChatGPT Pro 思考算力 |
| `a-gh-contents-md` | https://raw.githubusercontent.com/openai/math/main/CONTENTS.md | 00:13:18 | 200 | 684,153 | —（大文本，L9543 为 family 387） | ok；family 387 条目在 L9543 |
| `a-gh-bsd387-readme` | https://raw.githubusercontent.com/openai/math/main/preprints/The-Birch-and-Swinnerton-Dyer-conjecture-for-abelian-varieties-over-number-fields-December-25-2026/README.md | 00:12:33 | 200 | 2,129 | 2,129 B / 29 行 | ok；L3 edition 日期、L5 主陈述与“全局亚纯延拓和函数方程仍开放” |
| `a-gh-strongbsd-readme` | https://raw.githubusercontent.com/openai/math/main/preprints/The-strong-Birch-and-Swinnerton-Dyer-conjecture-for-elliptic-curves-over-Q-December-25-2026/README.md | 00:12:32 | 200 | 2,097 | 2,097 B / 29 行 | ok；L5 有理数域椭圆曲线 strong BSD 表述 |
| `a-gh-artintwist-readme` | https://raw.githubusercontent.com/openai/math/main/preprints/Artin-twists-and-the-equivariant-Birch-and-Swinnerton-Dyer-conjecture-December-25-2026/README.md | 00:12:34 | 200 | 2,653 | 2,653 B / 31 行 | ok；L5 模/系数、phase 与 integral equivariant Tamagawa number conjecture 仍开放 |
| `a-gh-arthol-readme` / `a-gh-synth1-readme`–`a-gh-synth4-readme` | 同 family 387 各目录 README（Artin holomorphy、Synthetic arithmetic cohomology I–IV） | 00:12:32–00:12:34 | 200 | 1,896 / 1,874 / 2,245 / 2,272 / 2,196 | 小文本（各 20–30 行） | ok；确认 8 篇中其余 5 篇均存在，L3 均为 `OpenAI · December 25, 2026 edition · [The Birch...](../../CONTENTS.md#family-387)` |
| `a-gh-paper387-pdf` | https://raw.githubusercontent.com/openai/math/main/preprints/The-Birch-and-Swinnerton-Dyer-conjecture-for-abelian-varieties-over-number-fields-December-25-2026/paper.pdf | 00:14:48 | 200 | **1,075,386** | PDF 文本 `a-gh-paper387-pdf.txt` 5,329 行 | ok；超 1 MB 二进制；L1–L11 标题/摘要、L37–L44 Theorem 1.1 |
| `a-gh-fin-readme` | https://raw.githubusercontent.com/openai/math/main/preprints/Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-2026/README.md | 00:13:42 | 200 | 2,822 | 2,822 B / 45 行 | ok；L11–L23 12-25 单句更正（Proposition 18.3，生成元计数；theorem statement unchanged） |
| `a-gh-api-repo` | https://api.github.com/repos/openai/math | 00:11:41 | 200 | 6,494 | —（JSON） | ok；L68 创建 10-06、L70 pushed 12-27 07:10:02Z、L77 22,166 star、L86 2,341 fork、L110 main |
| `a-gh-api-commits` | https://api.github.com/repos/openai/math/commits?per_page=30 | 00:11:41 | 200 | 104,772 | —（JSON） | ok；最近提交：`0364b3e06d` merge 07:10:00Z、`5fb5af031f` Dan Roberts 06:53:23Z、`25d68c071b` 12-20、`da599f2cec` 12-20 等 |
| `a-gh-api-readme-commits` | https://api.github.com/repos/openai/math/commits?path=README.md&per_page=5 | 00:15:23 | 200 | 19,538 | —（JSON） | ok；L3–L16 README 改动提交为 `5fb5af031f`，Dan Roberts `<dr@openai.com>` 2026-12-27T06:53:23Z，L35 GitHub author `dr-openai` |
| `a-gh-commit-merge` | https://api.github.com/repos/openai/math/commits/0364b3e06d | 00:12:34 | 200 | 5,394 | —（JSON） | ok；merge commit，作者 `dr-openai` 2026-12-27T07:10:00Z，消息 `Merge pull request #11 from openai/codex/update-12-25` |
| `a-gh-commit-1225` | https://api.github.com/repos/openai/math/commits/5fb5af031f | 00:12:34 | 200 | **1,092,747** | —（JSON） | ok；超 1 MB 文本；Dan Roberts `<dr@openai.com>` 2026-12-27T06:53:23Z，4,280,748 additions / 130 deletions；files 列表 API 截断为 300 项 |
| `a-gh-pr11-api` / `a-gh-pr11` | https://api.github.com/repos/openai/math/pulls/11 ；https://github.com/openai/math/pull/11 | 00:12:33 | 200 | 22,278 / 218,733 | 22,278 B JSON / 12,748 B、389 行 txt | ok；PR 正文 L39、created 07:08:38Z / merged 07:10:01Z（L43–L47）、`changed_files: 20964`、`additions: 4280748`（L379–L382）；网页版 L218、L232 Lean 说明 |
| `a-gh-pr11-reviews` / `a-gh-pr11-comments` | https://api.github.com/repos/openai/math/pulls/11/reviews ；.../issues/11/comments | 00:12:32–33 | 200 | 1,887 / 5 | —（JSON） | ok；reviews 仅 1 条 `balexeev-oai` 空正文 `APPROVED`/`COLLABORATOR`；comments 数组为空（`[\n\n]`） |
| `a-gh-pr11-files` | https://api.github.com/repos/openai/math/pulls/11/files?per_page=100 | 00:13:17 | 200 | 658,953 | —（JSON） | ok；仅前 100 个文件（API 上限），首项 CONTENTS.md；不能当作 20,964 个改动文件全量 |
| `a-gh-api-branches` / `a-gh-api-checkruns` / `a-gh-api-workflows` / `a-gh-api-contents` | https://api.github.com/repos/openai/math/branches 等 | 00:11:42–00:15:23 | 200 | 239 / 47 / 913 / 7,632 | —（JSON） | ok；仅 `main` protected 指 `0364b3e06d...`；check-runs `total_count: 0`；唯一 workflow `lock-prs.yml`；根目录 10 项，无单独 VERIFY 文件 |
| `a-gh-api-preprint387` / `a-gh-api-lean-docs` / `a-gh-api-github-dir` | https://api.github.com/repos/openai/math/contents/... | 00:13:15–00:14:45 | 200 | 4,119 / 209,306 / 763 | —（JSON） | ok；family 387 目录含 README.md、build、paper.pdf；`lean/docs` 列表与 `.github` 目录留档 |
| `a-gh-lean-387-doc` / `a-gh-lean-readme` / `a-gh-lean-386-doc` | https://raw.githubusercontent.com/openai/math/main/lean/docs/387.md 等 | 00:13:15–00:13:42 | 200 | 5,622 / 650 / 3,415 | 5,622 B / 40 行；650 B；3,415 B | ok；387 文档 L5–L12 八篇、L16 scope、L20 Artin 仅 order、L24 Kato 比较、L28–L40 11 个 Comparator |
| `a-gh-formalization-yaml` | https://raw.githubusercontent.com/openai/math/main/lean/formalization.yaml | 00:13:15 | 200 | 112,106 | 112,106 B / 2,455 行 | ok；L1202 `scope: "Partial progress."`、L1609/L1945/L2149/L2249 等 11 个 Comparator 配置、L2450 `status: unchecked`；无字面量 `387` 字段 |
| `a-gh-cf-numberfieldbsd-lean` / `a-gh-cf-strongbsd-lean` / `a-gh-av-bsd-lean` / `a-gh-ec-minimaleq-lean` / `a-gh-weakbsd-lean` | https://raw.githubusercontent.com/openai/math/main/lean/... | 00:13:16 | 200 | 22,512 / 7,269 / 1,211 / 6,347 / 3,765 | 小文本 | ok；用于核 Comparator 与 Lean 模块路径；未编译/校验 Lean |
| `a-gh-cf-numberfieldbsd-json` / `a-gh-cf-strongbsd-json` / `a-gh-cf-fcstrongbsd-json` / `a-gh-cf-readme` | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/NumberFieldBSD.json 等 | 00:13:41–00:13:42 | 200 | 371 / 349 / 345 / 287 | 小文本 | ok；NumberFieldBSD 配置 L3 solution_module、L4–L5 theorem、L8–L11 三公理、L13 `enable_nanoda: false` |
| `a-clay-bsd` / `a-clay-millennium` | https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/ ；https://www.claymath.org/millennium-problems/ | 00:11:49 | 200 | 207,501 / 184,501 | 9,664 B / 265 行；10,488 B / 219 行 | ok；BSD 页 L103 `Active`；总表 L125 Active（BSD/NS/RH）、L145 Unsolved（Hodge/P vs NP/Yang-Mills）、L165 Solved（Poincaré） |
| `a-clay-rules` / `a-clay-rules-pdf` | https://www.claymath.org/millennium-problems/rules/ ；https://www.claymath.org/wp-content/uploads/2022/03/millennium_prize_rules_0.pdf | 00:11:49–00:11:50 | 200 | 172,265 / 43,263 | 6,359 B / 161 行；18,600 B / 206 行 | ok；规则 2018-09-26 通过；L109 不接受直接提交、L113 三条件；PDF L32–L41 四条条件、L75–L76 Qualifying Outlet |
| `a-clay-birchswin-pdf` / `a-clay-news` | https://www.claymath.org/wp-content/uploads/2022/05/birchswin.pdf ；https://www.claymath.org/news/ | 00:11:50 / 00:14:43 | 200 | 142,908 / 189,772 | — / `a-clay-news.txt` | ok；规则/问题说明与新闻页留档；news 页未检索到针对本批 proof 的公告 |
| `a-wb-clay-bsd-1221` / `a-wb-clay-bsd-1226` | Wayback `20261221151419id_` / `20261226172552id_` 的 BSD 页 | 00:21:39 / 00:21:38 | 200 | 207,503 / 207,501 | 9,666 B / 265 行；9,664 B / 265 行 | ok；L103 分别为 `Unsolved` / `Active`（UTC 快照时间见正文） |
| `a-wb-clay-mill-1220` / `a-wb-clay-mill-1227` | Wayback `20261220163613id_` / `20261227093454id_` 的总表页 | 00:21:43 / 00:21:44 | 200 | 184,501 / 184,501 | 10,488 B / 219 行；10,488 B / 219 行 | ok；12-20 快照 BSD 在 L141/Unsolved；12-27 快照 L127 在 Active |
| `a-fx-danintheory` | https://api.fxtwitter.com/danintheory/status/2137083755848438014 | 00:14:42 | 200 | 2,272 | —（JSON，单行 L1） | ok；Dan Roberts `@danintheory` 原帖、时间 2026-12-27T07:10:47Z、bio、互动快照 |
| `a-fx-gdb-status` | https://api.fxtwitter.com/gdb/status/2137109245749575957 | 00:21:36 | 200 | 3,638 | —（JSON，单行 L1） | ok；Greg Brockman `@gdb` 引用帖、时间 2026-12-27T08:52:04Z、`quote` 对象带 Dan 帖、bio 与互动快照 |
| `a-hn-51072320` / `a-hn-51071424` / `a-hn-51072974` / `a-hn-51074363` | https://news.ycombinator.com/item?id=... | 00:14:43–44 | 200 | 22,043 / 10,731 / 7,089 / 4,345 | 6,981 B / 111 行（51072320）等 | ok；12-27 新帖点数/评论与 `a-heat.json` 一致：47/13、19/5、22/2、5/0 |
| `a-hn-50972208` | https://news.ycombinator.com/item?id=50972208 | 00:14:45 | 200 | 452,175 | 168,972 B / 2,366 行 | ok；12-19 旧秩猜想帖快照：L7 `388 points ... 301 comments`；L17–L18 评论区分 rank 与完整公式；只作前次热度 |
| `a-mit-sutherland-bsd` | https://math.mit.edu/~drew/openai-bsd/ | 00:14:43 | 200 | 71,628 | 54,026 B / 557 行 | ok；L7 更新 2026-12-24 04:33 UTC，L9 旧 commit `25d68c071b48`/scope document 386，L11 48/48 检查；非 family 387 复核 |
| `a-isitsolved-bsd` / `a-isitsolved-bsd-work` | https://isitsolved.com/birch-swinnerton-dyer ；https://isitsolved.com/claims/5851 | 00:14:44 / 00:15:23 | 200 | 48,430 / 30,256 | 22,079 B / 324 行 | ok；仍只写 12-19 claim（L41、L123），未更新到 12-25 |
| `a-ithome-1227` | https://www.ithome.com/html/it/1048260.htm | 00:15:53 | 200 | 25,150 | 6,473 B / 146 行 | ok（L4/L5）；L78 12-27 消息、L82 “彻底解决”条件句、L86 尚未同行评审、L92 称克雷仍列未解决 |
| `a-cn-ce-2026keji` | http://wap.ce.cn/xwzx/kj/202612/t20261225_3341864.shtml（最终 http://www.ce.cn/...） | 00:14:46 | 200 | 46,628 | 23,845 B / 199 行 | ok；中国经济网转载《中国青年报》2026-12-25 08:07，L5 标题、L75/L77 引语、L177 署名、L179 08 版 |
| `a-cn-cas-2026keji` | https://www.cas.cn/cm/202612/t20261225_5127373.shtml | 00:15:22 | 200 | 154,561 | 68,083 B / 751 行 | ok；中科院转载同文，L558 署名、L624/L626 引语、L728 注明原载《中国青年报》2026-12-25 08 版 |
| `a-cn-sina-2026keji` / `a-cn-finance-sina-2026keji` | https://k.sina.cn/article_2748597475_a3d444e302701q2k5.html?from=science ；https://finance.sina.cn/2026-12-25/detail-inkfhyfr6669669.d.html | 00:14:46 / 00:15:22 | 200 | 63,746 / 61,856 | 25,190 B / 222 行；25,097 B / 217 行 | ok；新浪两处转载同文，作互证；L88/L90 引语、L190/L192 署名、L194 版次 |
| `a-cn-sina-it-1227` | https://finance.sina.com.cn/tech/digi/2026-12-27/doc-inkfqynv4995028.shtml | 00:15:49 | 200 | 109,633 | —（新浪 IT 转载） | ok；与 IT之家 12-27 稿同文互证（L84/L86/L88/L92 等） |
| `a-clay-bsd-html` | https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/ | 00:14:44 | 200 | 207,501 | 9,664 B / 265 行 | ok；同页第二次抓取，字节数同 `a-clay-bsd`，哈希因动态页面略异，用作复核 |

### 成功但无有效内容 / 无关链接 / 重复件

| 存档名 | URL | 时间（北京） | HTTP | 字节 | 结果与备注 |
|---|---|---|---|---|---|
| `a-cn-youth-early` | https://news.youth.cn/jsxw/202612/t20261225_17032284.htm | 00:14:46 | 200 | 30,968 | ok 但**不是目标文章**：中国青年网“青年早新闻｜《中国青年报》今日推出年终专题…”（`a-cn-youth-early.txt` L1；发稿时间 2026-12-25 08:32），是导览稿；未用于证据，列入待清理 |
| `a-cn-zqb-434632` | http://zqb.cyol.com/pc/content/202612/25/content_434632.html | 00:14:46 | 200 | 30,092 | ok 但**不是目标文章**：页面为“第04版：海外”文章《以创新作答 中国贡献科创方案》（`a-cn-zqb-434632.txt` L1–L3）；未用于证据，列入待清理 |
| `a-fx-danintheory-2` | https://api.fxtwitter.com/status/2137083755848438014 | 00:15:23 | 200 | 2,272 | ok；与 `a-fx-danintheory.json` 逐字节相同（sha256 `3b6beacd...`），重复抓取；列入待清理 |
| `a-gh-repo-page` / `a-gh-history-blob` / `a-gh-api-pulls` / `a-gh-api-github-dir` / `a-gh-api-lean-docs` | GitHub 仓库/API 辅助页 | 00:11:41–00:15:23 | 200 | 229,817 / 296,031 / 216,471 / 763 / 209,306 | ok；保留作页面/目录辅助，未直接引用正文；`a-gh-api-pulls` 可在需要时查 PR 列表 |
| `a-gh-readme-prev` | https://raw.githubusercontent.com/openai/math/25d68c071b48.../README.md | 00:13:17 | 200 | 4,417 | ok；12-19 旧版 README（L16 756 篇/381 家族），用于对照新版 764 篇/382 家族，未单独引用 |
| `a-gh-lean-readme` / `a-gh-lean-386-doc` | Lean README / scope 386 文档 | 00:13:15–00:13:42 | 200 | 650 / 3,415 | ok；背景材料，仅用于确认 Lean 目录结构与旧 scope 386 |

### 失败 / 被拦截（均未绕过）

| 存档名 | URL | 时间（北京） | HTTP | 字节 | 结果与原因 |
|---|---|---|---|---|---|
| `a-aihot-home` | https://aihot.virxact.com/ | 00:15:53 | 无（status=null） | 无正文；仅 `a-aihot-home.headers` 101 B | **failed**；`首次失败（请求失败：连接失败），已重试；未取得响应：请求失败：连接失败（已重试 1 次）`；未能核 AIHOT 评分 74 / 今日精选 |
| `a-fx-gdb-profile` | https://api.fxtwitter.com/gdb | 00:21:36 | 404 | 39 | **failed**；`HTTP/1.1 404 Not Found`；无独立 profile，但 `@gdb` 作者字段（bio/认证/粉丝数）已含在 `a-fx-gdb-status.json` |

## 二、热度（`barking heat`）

`a-heat.json` 抓取时刻 **2026-12-28T00:12:13+08:00**；查询 HN 四组关键词（`openai math BSD`、`Birch and Swinnerton-Dyer`、`BSD conjecture`、`openai math`），并尝试 Reddit；`items` 为空。

| 平台 / 查询 | 命中（ID） | 点数 / 评论 | 时间（北京） | 标题与链接 | 备注 |
|---|---|---|---|---|---|
| HN `openai math BSD` | 51071424 | 19 / 5 | 2026-12-27 15:32:47 | OpenAi proves the non-rank part of BSD as well（CONTENTS.md） | 本次新帖；`a-hn-51071424.txt` L5–L7 |
| HN `openai math BSD`、`Birch and Swinnerton-Dyer`、`BSD conjecture`、`openai math` | 51074363 | 5 / 0 | 2026-12-27 22:48:36 | OpenAl full BSD conjecture proof [pdf]（strong BSD PDF） | 本次；标题有 `OpenAl` 错字；`a-hn-51074363.txt` L5–L7 |
| HN `Birch and Swinnerton-Dyer`、`openai math` | 51072320 | **47 / 13** | 2026-12-27 18:10:21 | Full Birch and Swinnerton-Dyer Conjecture（strong BSD 预印本目录） | 本次最高；`a-hn-51072320.txt` L5–L7 |
| HN `BSD conjecture` | 51072974 | 22 / 2 | 2026-12-27 20:07:35 | OpenAI announces proof of full BSD conjecture（Dan 的 X 帖链接） | 本次；`a-hn-51072974.txt` L5–L7 |
| HN `openai math BSD`、`Birch and Swinnerton-Dyer`、`openai math` | 50978705 | 5 / 0 | 2026-12-21 00:48:00 | OpenAI just solved another million-dollar math problem: BSDonjecture（Scientific American） | 12-21 旧闻，不是 12-27 新帖；`a-heat.json` L5–L12 |
| HN `openai math`（无关） | 50990663 | 363 / 170 | 2026-12-21 21:56:21 | GPT‑Ada helps physicists make progress on decades-old problems | 与 BSD 无关，不计入；`a-heat.json` L107–L114 |
| HN 旧帖（手动抓取，非本次 heat 返回） | 50972208 | **388 / 301** | 页面 `7 days ago`（12-19 秩猜想旧帖） | The rank conjecture of Birch and Swinnerton-Dyer for elliptic curves over Q（alphaxiv） | 仅前次快照；`a-hn-50972208.txt` L5–L7；评论 L17–L18 明说当时只给秩/不给首项系数，不可写成当前 388/301 |
| Reddit 搜索 | — | — | — | — | 失败：重定向到 `https://old.reddit.com/login/?reason=lor2...`，响应为 HTML（339,997 B）非 JSON，`a-heat.json` errors L120；未绕过 |
| AIHOT | — | — | — | — | 未在 `a-heat.json` 中；首页抓取连接失败（见上）；无同口径热度，不能核“评分 74/今日精选” |

## 三、截图（`barking shot` / `sheet`）

共 26 条截图日志（`a-shots-log.jsonl`，00:22:28–00:24:47），全部成功，无失败项；均用无头 Chrome（DevTools capture + DOM 文字层）独立完成，未依赖 opencli。中间大图与块/行/词表存于仓库外临时目录 `/var/folders/.../T/barking-shot/26121226-a/`；裁切后的底图存 `images/`，文字层存 `sources/text-layer/a-*.tsv`。

| 动作 | 名称 / 输出 | 说明 | 结果 |
|---|---|---|---|
| `page` | `history` | https://github.com/openai/math/blob/main/history.md#december-25-2026；800 CSS px、DPR 2、scroll_y 434 | ok；1600×6000，855 词、69 块；中间图在临时目录 |
| `blocks` + `block` | `a-history-387-raw.png` | `history` 块 11–13（DOM block crop） | ok；1440×421，文字层 `text-layer/a-history-387-raw.tsv`（59 词项）；首选用图，未改字 |
| `page` | `history-oct` | https://github.com/openai/math/blob/main/history.md；scroll 2500 CSS px | ok；1600×7000，993 词、72 块 |
| `blocks` + `block` | `a-history-oct7-raw.png` | `history-oct` 块 56–64 | ok；1446×901，文字层 105 词项；10-07 撤回/修订段 |
| `page` | `clay` | https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/ | ok；1600×3600，292 词、16 块 |
| `blocks` + `block` | `a-clay-bsd-raw.png` | `clay` 块 8–11 | ok；1495×1190，文字层 75 词项；**该裁切为页面头图区，底色为蓝色/偏深的青蓝（petrol blue，非白底），白字，含 `Active` 标签与 BSD 标题/简介**；配图说明与抓取日志须注明，不与浅色卡混排时误认色差 |
| `page` | `readme` | https://github.com/openai/math/blob/main/README.md | ok；1600×6000，534 词、42 块 |
| `blocks` + `block` | `a-readme-raw.png` | `readme` 块 21–26 | ok；1420×926，文字层 142 词项；README 验证阶段/raw data 段 |
| `page` | `dan-reflow` | 本地 `docs/2612/1226/sources/a-dan-reflow.html`；700 CSS px、DPR 2 | ok；1400×2400，57 词、4 块；来源 `a-fx-danintheory.json` |
| `page` | `gdb-reflow` | 本地 `docs/2612/1226/sources/a-gdb-reflow.html`；700 CSS px、DPR 2 | ok；1400×2800，82 词、6 块；来源 `a-fx-gdb-status.json` |
| `block` | `a-dan-reflow-raw.png` | `dan-reflow` 块 1–4 | ok；1309×485，文字层 57 词项；无头像、无抓取者身份参数、未改字 |
| `block` | `a-gdb-reflow-raw.png` | `gdb-reflow` 块 1–6 | ok；1295×848，文字层 82 词项；含引用 Dan 帖与页脚，无头像、未改字 |
| `sheet` | `a-sheet.png` | 6 张 raw 底图按 2 列×3 行拼联系表 | ok；900×1074，编号 #1–#6（仅供选图，不直接作正文配图） |

**重排页来源与去身份处理**：`a-dan-reflow.html` 仅由 `a-fx-danintheory.json` 取 Dan Roberts 原帖的显示名、handle、时间、正文与链接；`a-gdb-reflow.html` 仅由 `a-fx-gdb-status.json` 取 Greg Brockman 原帖及其中 `quote` 引用的 Dan 帖；页面均无抓取者昵称、头像、Cookie/追踪身份参数或 X 原页脚本，也没有加头像/附图。两页页脚分别见 `a-dan-reflow.html` L22 与 `a-gdb-reflow.html` L21：`公开镜像存档（api.fxtwitter.com）本地重排渲染（2026-12-28）· 未改字、未加头像与附图`。按派工要求，来源须注明“公开镜像存档本地重排渲染”；社交图若入正文建议按“后补”底图标示。

**其他页面说明**：GitHub 原文页与重排页为浅色底；只有 `a-clay-bsd-raw.png` 为蓝/深青蓝底白字（如上述），已在此明确记录；所有裁切均未拼接或改字。截图均成功，没有像往期那样因 Cloudflare/脚本壳弃用的页面。

## 四、派生文件

| 文件 | 生成时间 / 规模 | 说明 |
|---|---|---|
| `a-digest.md` | 2026-12-28T00:26:57+08:00 刷新；57 个文本、8 个关键词组、2,777 命中行、57,803 B | `barking digest ... --brief` 生成；8 组关键词含 Birch/BSD、family 387/StrongBSD/NumberFieldBSD/阿贝尔簇/abelian varieties、leading coefficient/首项系数/full formula/完整公式、danintheory/gdb/Brockman/Roberts、Unsolved/Active/克雷/Clay/未解、peer review/同行评审/verification/Lean/Comparator、October 7/withdrawn/撤回/revised 14、48/25d68c071b48/Sutherland。仅作全文索引，含每个词至多 3 处命中；未命中不等于原文没有 |
| `a-heat.json` | 2026-12-28T00:12:13+08:00 | HN 四组关键词结果 + Reddit 错误；见上表 |
| `a-fetch-log.jsonl` | 79 条，00:11:40–00:21:44 | 77×200 / 1×404 / 1 failed（无 status）；含 URL、final_url、status、bytes、sha256、outputs、result/reason |
| `a-shots-log.jsonl` | 26 条，00:22:28–00:24:47 | page/blocks/block 操作、尺寸、块号、文字层生成；无失败 |
| `a-list.tsv`–`a-list10.tsv` | 10 份 | 抓取清单；`a-list10.tsv` 含 `fx-gdb-status`、`fx-gdb-profile`（404）与 4 个 Wayback URL |
| `sources/text-layer/a-*.tsv` | 6 个 | `a-history-387-raw.tsv`（59 词项）、`a-history-oct7-raw.tsv`（105）、`a-clay-bsd-raw.tsv`（75）、`a-readme-raw.tsv`（142）、`a-dan-reflow-raw.tsv`（57）、`a-gdb-reflow-raw.tsv`（82）；由 `barking shot block` 自动生成，供 OCR/校对参考 |
| `a-dan-reflow.html` / `a-gdb-reflow.html` | 本地手写重排（非抓取 HTML） | 仅由 fxtwitter JSON 取字段生成，页脚注明“公开镜像存档本地重排渲染”；见上节 |
| 原始页面/PDF/JSON | 见 `a-fetch-log.jsonl` | `.html`/`.pdf`/`.json`/`.headers` 原件均留 `sources/`；PDF 文本 `a-gh-paper387-pdf.txt` 5,329 行；其他 `.txt` 由 `barking fetch` 自动抽取 |

## 五、失败与未完成

- **AIHOT**：`https://aihot.virxact.com/` 解析后连接失败，重试 1 次仍未取得响应（`a-fetch-log.jsonl` 00:15:53；`a-aihot-home.headers` 仅 2 行 101 B）；未取得条目页、AI 评分 74 或“今日精选”标识，无法核实；因此没有同口径热度，不写入事实。
- **Reddit**：`barking heat` 的搜索被重定向到 `old.reddit.com/login/?reason=lor2...`，返回 339,997 B HTML 而非 JSON（`a-heat.json` L120）；未登录、未绕过，未取到任何 Reddit 结果。
- **fxtwitter 资料端点**：`https://api.fxtwitter.com/gdb` 404（39 B，`a-fx-gdb-profile.json`）；`@gdb` 的 bio、认证、粉丝数、原帖与引用对象已从 `a-fx-gdb-status.json` 取得；`fx-gdb-profile` 仅作为失败记录保留。
- **社交扩展信息**：此前对 fxtwitter `/2/status/<id>/quotes`、`/2/search` 的试探返回 503，Nitter 镜像 451/410/000，syndication 429；未绕过，没有取到回复串、转引名单或更早上下文。仅以两条状态 JSON 与本地重排页为证。
- **《科学》原文**：中国青年报引语经中国经济网、中科院、新浪三家转载核对（同稿）；未直接取到《科学》年度十大突破原文或原句页面。25 位菲尔兹奖得主 9-11 声明也未独立核对原文。
- **OpenAI 官方团队页**：未抓；`@danintheory` 的“OpenAI 数学团队成员”未获官方独立确认（仅 bio + 仓库提交记录），Brockman 的“总裁”仅见认证账号 bio，未抓 OpenAI 官方领导层页面独立确认。
- **第三方复核**：未找到 family 387 的公开第三方复核；MIT Sutherland 页只验旧 commit `25d68c071b48` / scope 386（更新 12-24 04:33 UTC，48/48）；isitsolved 页停留 12-19 claim；`a-gh-pr11-files.json` 只有前 100 个文件（API 每页上限）、`a-gh-commit-1225.json` 文件列表截断 300 项，未逐文件核 20,964 个改动，也未运行 Lean 验证。
- **克雷变化时刻**：Wayback 仅有 12-20、12-21、12-26、12-27 快照，12-21 15:14:19 UTC 到 12-26 17:25:52 UTC 之间无中间快照；`a-clay-news.txt` 未见本批公告；确切变更时间未知。
- **误抓的无关链接**：`a-cn-youth-early`（中国青年网早新闻导览）与 `a-cn-zqb-434632`（中国青年报第 04 版另一篇文章）不是目标《中国青年报》2026-12-25 08 版《2026，科技重划边界》，未用于证据，文件保留待清理；目标文最终由中国经济网/中科院/新浪转载取得。
- **重复抓取**：`a-fx-danintheory-2.*` 与 `a-fx-danintheory.*` 字节完全相同；`a-clay-bsd-html.*` 是 `a-clay-bsd.*` 的同页第二次抓取（字节数相同、动态哈希略异）；均非失败，重复项列待清理/可选保留。
- **未做**：未登录、未互动、未绕过付费墙/质询，未提交、未推送、未删除任何文件；未写正文、标题、`fact-check`；不对数学证明正确性作判断。

## 六、临时文件与待清理

- **仓库外截图临时目录（本组）**：`/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-shot/26121226-a/`，约 **4.5 MB**，含 6 个中间大图（`history.png`、`history-oct.png`、`clay.png`、`readme.png`、`dan-reflow.png`、`gdb-reflow.png`）及 `.blocks.tsv`/`.lines.tsv`/`.words.tsv`/.tool.txt/chrome.log；可交卷后清理。相邻 `/var/folders/.../T/barking-shot/26121226-b/`（约 4.5 MB）属 B 组，未触碰。
- **仓库外其他临时检查**：检查 `/tmp` 未发现本组 `a1226*` 残留临时目录；`barking-shot` 父目录下另有 `barking-card`、`barking-review` 等非本组产物，未动。
- **本组待清理候选（保留原件但建议主执行方决定是否移出交付/归档）**：
  - 无关抓取：`sources/a-cn-youth-early.{headers,html,txt}`、`sources/a-cn-zqb-434632.{headers,html,txt}`；
  - 重复件：`sources/a-fx-danintheory-2.{headers,json}`（与 `a-fx-danintheory.*` 同哈希）、可选的 `sources/a-clay-bsd-html.{headers,html,txt}`；
  - 失败留档：`sources/a-aihot-home.headers`、`sources/a-fx-gdb-profile.{headers,json}`（保留作为失败证据亦可）。
- **超 1 MB 标记**：`sources/a-gh-commit-1225.json`（1,092,747 B）与 `sources/a-gh-paper387-pdf.pdf`（1,075,386 B）；按交付边界，PDF 原件通常走 OpenList，Git 只收文字与 `sources/offsite.tsv`，是否将 PDF 移至离站归档由主执行方处理，本组未删除、未移动。
- **未提交/未推送**：本组只写了 `docs/2612/1226/sources/evidence-a.md`、`capture-log-a.md`、`a-*` 取证文件及 `docs/2612/1226/images/a-*`；未执行 git commit/push，也未删除其他文件。
