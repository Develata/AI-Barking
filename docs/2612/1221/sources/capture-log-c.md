# 1221 期 C 组抓取与操作日志（capture-log-c）

> 本文件记录 C 组（速览 L1/L3 一手核验组）全部抓取、热度查询、查重、索引刷新与非 `fetch` 派生存档操作。所有时间均为**北京时间（UTC+8）**，本机时区即 UTC+8；日志内 ISO 字段保留原始 `+08:00` 写法。
> **工具约定**：网页/API/PDF 抓取统一使用预编译二进制 `B=/Users/develata/gitclone/AI-Barking/tools/barking/target/release/barking`，工作目录统一为仓库根 `/Users/develata/gitclone/AI-Barking`，命令形如 `$B fetch docs/2612/1221 c <TSV>`（未在并行期使用 `cargo run`）。每条 `fetch` 日志同时机器可读地记录在 `sources/c-fetch-log.jsonl`（58 行，含 `time_bj/name/url/final_url/status/content_type/bytes/sha256/outputs/result/reason`）。
> **清单一致性**：`sources/c-list.tsv` 已汇总全部 **58 个** `name<TAB>url`（58 行、name 无重复），与 `c-fetch-log.jsonl` 的 58 个 name **集合完全一致**（已用脚本断言双向相等）。各批次临时 TSV 位于 `/tmp`（首跑清单为 `sources/c-list.tsv` 初始 11 行，后已追加其余批次 URL 合并为 58 行终稿）。
> **合规与边界声明**：全程公开只读访问；**未登录、未互动、未绕过付费墙/Cloudflare/CAPTCHA/JS 拦截**；**未使用 opencli 或任何读取本机浏览器 Cookie 的工具**；**未截图**（派工单规定 C 组不截图）；**未下载或运行任何恶意包/利用代码**（C6 只读公开网页，恶意链接未点击）；**未删除任何文件**；**未执行 `git add`/`git commit`/`git push`/`git status`**；只写入 `docs/2612/1221/sources/` 下 `c-*` 与交付文件 `evidence-c.md`、`capture-log-c.md`。临时 TSV 与生成脚本放在 `/tmp`，不写入仓库其他位置。

---

## 一、`barking fetch` 全 58 条批次明细

总计 **58** 条：`result=ok` **56** 条，`result=blocked` **1** 条，`result=failed`（HTTP 404）**1** 条。下表 `响应字节数` 取 JSONL `bytes` 字段（服务端响应原始字节数），“本地派生文件规模”为当前磁盘文件实测字节数与文本行数（`.headers` 均同时保存，表中省略不重复列）。

### 批 1（首跑 11 项，`sources/c-list.tsv` 初始内容）

- TSV：`sources/c-list.tsv` 当前已汇总全部 58 行；本批对应其最初写入的 11 个 name/url（成员集合与 JSONL 前 11 条逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c sources/c-list.tsv --digest "Opus 5.6;Sonnet 5.6" "AA-Briefcase;Briefcase" "K3.2" ":tee" "Model 8;等待期" "LeaderboardCoup;skills.sh" "Pi Roam" "GPT-6.2 Cyber" "AL4" "Interests"`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 备注：首批原命令带 `--digest` 同步生成初版 `c-digest.md`（后于 01:09:35 统一刷新定稿）；命令中的 `sources/c-list.tsv` 指首跑时的 11 行版本；现为 58 行汇总清单，如需重放单批请使用对应子集 TSV，勿直接拿现 58 行清单重复执行本批
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:49:53+08:00` 至 `2026-12-23T00:49:56+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:49:53 北京（`2026-12-23T00:49:53+08:00`） | `kimi-code-models` | `https://www.kimi.com/code/docs/en/kimi-code/models.html` | HTTP 200 / `ok` | 82,521 | `sources/c-kimi-code-models.html`（82,521 B）；`sources/c-kimi-code-models.txt`（13,939 B / 382 行） | C3：Kimi Code 模型列表、模型 ID `k3.2-flash`、上下文上限与会员档位、思考开关 |
| 2 | 00:49:54 北京（`2026-12-23T00:49:54+08:00`） | `anthropic-speed-limit` | `https://www.anthropic.com/news/piloting-a-speed-limit` | HTTP 200 / `ok` | 187,688 | `sources/c-anthropic-speed-limit.html`（187,688 B）；`sources/c-anthropic-speed-limit.txt`（17,430 B / 199 行） | C5：Anthropic 14 天等待期试点复盘（0.3% vs 12%、CI、排除项、规则取消、范围） |
| 3 | 00:49:54 北京（`2026-12-23T00:49:54+08:00`） | `jfrog-leaderboardcoup` | `https://research.jfrog.com/post/leaderboardcoup-skills-sh-campaign-windows-infostealer/` | HTTP 200 / `ok` | 87,410 | `sources/c-jfrog-leaderboardcoup.html`（87,410 B）；`sources/c-jfrog-leaderboardcoup.txt`（50,027 B / 838 行） | C6：JFrog LeaderboardCoup 安全研究报告（数量、安装量疑伪造、三家审计、样本行为、12-22 更新） |
| 4 | 00:49:54 北京（`2026-12-23T00:49:54+08:00`） | `openrouter-tee` | `https://openrouter.ai/blog/announcements/securing-the-inference-supply-chain`<br>最终 URL：`https://openrouter.ai/blog/announcements/securing-the-inference-supply-chain/` | HTTP 200 / `ok` | 69,759 | `sources/c-openrouter-tee.html`（69,759 B）；`sources/c-openrouter-tee.txt`（15,489 B / 251 行） | C4：派工单 URL（同日 OpenRouter 供应链/ZDR 公告，交叉印证 16 模型、ZDR 定义） |
| 5 | 00:49:54 北京（`2026-12-23T00:49:54+08:00`） | `anthropic-opus-5-6` | `https://www.anthropic.com/claude-opus-5-6-and-sonnet-5-6` | HTTP 200 / `ok` | 552,206 | `sources/c-anthropic-opus-5-6.html`（552,206 B）；`sources/c-anthropic-opus-5-6.txt`（47,735 B / 689 行） | C1：Anthropic Opus 5.6 / Sonnet 5.6 官方发布页（价格、强制思考、免费默认范围、脚注 2、促销） |
| 6 | 00:49:54 北京（`2026-12-23T00:49:54+08:00`） | `kimi-k3-2-flash-blog` | `https://www.kimi.ai/blog/kimi-k3-2-flash` | HTTP 200 / `ok` | 279,304 | `sources/c-kimi-k3-2-flash-blog.html`（279,304 B）；`sources/c-kimi-k3-2-flash-blog.txt`（13,298 B / 205 行） | C3：Kimi K3.2 Flash 官方博客（发布日期、API 价格将来时、权重计划、K3.1 Pro 更强自认） |
| 7 | 00:49:54 北京（`2026-12-23T00:49:54+08:00`） | `anthropic-aligning-claude` | `https://www.anthropic.com/research/aligning-claude` | HTTP 200 / `ok` | 145,233 | `sources/c-anthropic-aligning-claude.html`（145,233 B）；`sources/c-anthropic-aligning-claude.txt`（4,171 B / 97 行） | C10-①：Anthropic 对齐方法总览（评测盲区、缩减 inoculation prompting 原句） |
| 8 | 00:49:55 北京（`2026-12-23T00:49:55+08:00`） | `anthropic-ai-research` | `https://www.anthropic.com/research/ai-changing-ai-research` | HTTP 200 / `ok` | 363,766 | `sources/c-anthropic-ai-research.html`（363,766 B）；`sources/c-anthropic-ai-research.txt`（53,514 B / 585 行） | C9：Anthropic《How AI is changing AI research》（100 倍、AL4/AL5、任务/权限/crisp 各分母、191%、非标准） |
| 9 | 00:49:55 北京（`2026-12-23T00:49:55+08:00`） | `pi-roam` | `https://pi.dev/roam` | HTTP 200 / `ok` | 36,915 | `sources/c-pi-roam.html`（36,915 B）；`sources/c-pi-roam.txt`（4,003 B / 97 行） | C7：Pi Roam 官方产品页（Alpha · Open source、Alpha 提示、Radius 可选付费与自带基础设施） |
| 10 | 00:49:56 北京（`2026-12-23T00:49:56+08:00`） | `aa-opus-5-6` | `https://artificialanalysis.ai/models/claude-opus-5-6` | HTTP 200 / `ok` | 958,173 | `sources/c-aa-opus-5-6.html`（958,173 B）；`sources/c-aa-opus-5-6.txt`（24,178 B / 799 行） | C2：Artificial Analysis Opus 5.6 模型页（II 65、标价、token 数与 RSC 成本/Briefcase/GDP.pdf 原值） |
| 11 | 00:49:56 北京（`2026-12-23T00:49:56+08:00`） | `openai-gpt-6-2-cyber` | `https://openai.com/index/introducing-gpt-6-2-cyber/` | HTTP 200 / `ok` | 550,867 | `sources/c-openai-gpt-6-2-cyber.html`（550,867 B）；`sources/c-openai-gpt-6-2-cyber.txt`（22,436 B / 382 行） | C8：OpenAI GPT-6.2 Cyber 官方博客（ExploitBench、RemoteExploitBench、Zero Energy 归属、Daybreak 分级） |

### 批 2（b2，9 项）

- TSV：`/tmp/c-fetch-1221-b2.tsv`（9 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b2.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:50:23+08:00` 至 `2026-12-23T00:50:24+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:50:23 北京（`2026-12-23T00:50:23+08:00`） | `pi-github-roam-license` | `https://raw.githubusercontent.com/earendil-works/pi/main/apps/roam/LICENSE` | HTTP 404 / `failed`<br>原因：HTTP/1.1 404 Not Found | 14 | `sources/c-pi-github-roam-license.bin`（14 B） | C7：`apps/roam/LICENSE` 子路径 LICENSE 存在性检验（HTTP 404 证明无子目录独立许可） |
| 2 | 00:50:23 北京（`2026-12-23T00:50:23+08:00`） | `pi-github-license` | `https://raw.githubusercontent.com/earendil-works/pi/main/LICENSE` | HTTP 200 / `ok` | 1,069 | `sources/c-pi-github-license.txt`（1,069 B / 21 行） | C7：`earendil-works/pi` 仓库根 LICENSE（MIT License 原文） |
| 3 | 00:50:23 北京（`2026-12-23T00:50:23+08:00`） | `openrouter-tee-dedicated` | `https://openrouter.ai/blog/announcements/tee-encrypted-inference/` | HTTP 200 / `ok` | 60,378 | `sources/c-openrouter-tee-dedicated.html`（60,378 B）；`sources/c-openrouter-tee-dedicated.txt`（9,668 B / 225 行） | C4：`:tee` 专文 `tee-encrypted-inference`（明文可见、不回退、16 模型、110 万请求、76B token、ZDR 关系） |
| 4 | 00:50:23 北京（`2026-12-23T00:50:23+08:00`） | `pi-github-repo-api` | `https://api.github.com/repos/earendil-works/pi` | HTTP 200 / `ok` | 6,929 | `sources/c-pi-github-repo-api.json`（6,929 B） | C7：GitHub 官方仓库 API（`license.spdx_id=MIT`、默认分支与 monorepo 星数口径） |
| 5 | 00:50:23 北京（`2026-12-23T00:50:23+08:00`） | `pi-github-roam-api` | `https://api.github.com/repos/earendil-works/pi/contents/apps/roam` | HTTP 200 / `ok` | 11,622 | `sources/c-pi-github-roam-api.json`（11,622 B） | C7：GitHub `apps/roam` 目录 API 辅助核对（路径与仓库归属） |
| 6 | 00:50:23 北京（`2026-12-23T00:50:23+08:00`） | `earendil-pi-roam-post` | `https://earendil.com/posts/pi-roam/` | HTTP 200 / `ok` | 21,472 | `sources/c-earendil-pi-roam-post.html`（21,472 B）；`sources/c-earendil-pi-roam-post.txt`（5,850 B / 102 行） | C7：Earendil 官方 Pi Roam 专文（public alpha 原句、无沙箱/完整机器权限警告 L86） |
| 7 | 00:50:24 北京（`2026-12-23T00:50:24+08:00`） | `schneier-meta-muse` | `https://www.schneier.com/blog/archives/2026/12/meta-spies-on-muse-conversations.html` | HTTP 200 / `ok` | 92,854 | `sources/c-schneier-meta-muse.html`（92,854 B）；`sources/c-schneier-meta-muse.txt`（30,843 B / 536 行） | C10-②：Schneier 个人博客（L4/评论级“现有用户默认关”对照，与官方 L1 区分） |
| 8 | 00:50:24 北京（`2026-12-23T00:50:24+08:00`） | `muse-interests-official` | `https://muse.ai/blog/muse-interests-connector` | HTTP 200 / `ok` | 60,484 | `sources/c-muse-interests-official.html`（60,484 B）；`sources/c-muse-interests-official.txt`（3,000 B / 44 行） | C10-②：Muse Interests 官方一手博客（新用户默认开、只共享摘要、广告不早于 3/31） |
| 9 | 00:50:24 北京（`2026-12-23T00:50:24+08:00`） | `engadget-meta-interests` | `https://www.engadget.com/2351296/meta-interests-personalize-ads-facebook-and-instagram/` | HTTP 200 / `ok` | 60,429 | `sources/c-engadget-meta-interests.html`（60,429 B）；`sources/c-engadget-meta-interests.txt`（8,895 B / 273 行） | C10-②：Engadget 报道（L4 对照现有用户设置开关表述） |

### 批 3（b3，3 项）

- TSV：`/tmp/c-fetch-1221-b3.tsv`（3 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b3.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:50:40+08:00` 至 `2026-12-23T00:50:40+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:50:40 北京（`2026-12-23T00:50:40+08:00`） | `techcrunch-pi-roam` | `https://techcrunch.com/2026/12/21/earendil-releases-pi-roam-an-open-source-agentic-operating-system/` | HTTP 200 / `ok` | 235,368 | `sources/c-techcrunch-pi-roam.html`（235,368 B）；`sources/c-techcrunch-pi-roam.txt`（17,784 B / 322 行） | C7：TechCrunch 报道（L4 交叉印证融资，及 CEO 对媒体自述 Pi Durable 周下载 2.4M 出处） |
| 2 | 00:50:40 北京（`2026-12-23T00:50:40+08:00`） | `vercel-skills-bulletin` | `https://vercel.com/kb/bulletin/security-bulletin-malicious-agent-skills-listed-on-skills-sh` | HTTP 200 / `ok` | 331,184 | `sources/c-vercel-skills-bulletin.html`（331,184 B）；`sources/c-vercel-skills-bulletin.txt`（7,807 B / 398 行） | C6：Vercel 官方安全公告（下架处置、已安装本机自查与处置建议） |
| 3 | 00:50:40 北京（`2026-12-23T00:50:40+08:00`） | `aws-opus-5-6` | `https://aws.amazon.com/blogs/machine-learning/introducing-claude-opus-5-6-and-claude-sonnet-5-6-on-aws/` | HTTP 200 / `ok` | 1,596,508 | `sources/c-aws-opus-5-6.html`（1,596,508 B）；`sources/c-aws-opus-5-6.txt`（23,309 B / 688 行） | C1 辅助旁证：AWS 官方模型可用性博文（其 `published_time` 仅 AWS 自身发布时间） |

### 批 4（b4，1 项）

- TSV：`/tmp/c-fetch-1221-b4.tsv`（1 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b4.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:50:52+08:00` 至 `2026-12-23T00:50:52+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:50:52 北京（`2026-12-23T00:50:52+08:00`） | `usv-earendil` | `https://www.usv.com/writing/earendil` | HTTP 200 / `ok` | 53,825 | `sources/c-usv-earendil.html`（53,825 B）；`sources/c-usv-earendil.txt`（3,788 B / 62 行） | C7：领投方 USV 官方投资博文（同步发布时点 `17:00Z` 旁证） |

### 批 5（b5，5 项）

- TSV：`/tmp/c-fetch-1221-b5.tsv`（5 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b5.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:51:54+08:00` 至 `2026-12-23T00:51:55+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:51:54 北京（`2026-12-23T00:51:54+08:00`） | `aa-opus-5-5` | `https://artificialanalysis.ai/models/claude-opus-5-5` | HTTP 200 / `ok` | 933,433 | `sources/c-aa-opus-5-5.html`（933,433 B）；`sources/c-aa-opus-5-5.txt`（25,289 B / 855 行） | C2/C1：Artificial Analysis Opus 5.5 模型页（前代 II 55、$4/$20、Briefcase 1787、成本 $12.22） |
| 2 | 00:51:54 北京（`2026-12-23T00:51:54+08:00`） | `aa-sonnet-5-6` | `https://artificialanalysis.ai/models/claude-sonnet-5-6` | HTTP 200 / `ok` | 957,378 | `sources/c-aa-sonnet-5-6.html`（957,378 B）；`sources/c-aa-sonnet-5-6.txt`（24,200 B / 793 行） | C2：Artificial Analysis Sonnet 5.6 模型页（Sonnet 线 Briefcase 与 GDP.pdf 对照） |
| 3 | 00:51:54 北京（`2026-12-23T00:51:54+08:00`） | `aa-sonnet-5-5` | `https://artificialanalysis.ai/models/claude-sonnet-5-5` | HTTP 200 / `ok` | 932,756 | `sources/c-aa-sonnet-5-5.html`（932,756 B）；`sources/c-aa-sonnet-5-5.txt`（25,203 B / 841 行） | C1/C2：Artificial Analysis Sonnet 5.5 模型页（前代 $2/$10、Briefcase 1804、GDP.pdf 44.0%） |
| 4 | 00:51:54 北京（`2026-12-23T00:51:54+08:00`） | `aa-fable-5-2` | `https://artificialanalysis.ai/models/claude-fable-5-2` | HTTP 200 / `ok` | 964,054 | `sources/c-aa-fable-5-2.html`（964,054 B）；`sources/c-aa-fable-5-2.txt`（24,646 B / 827 行） | C2：Artificial Analysis Fable 5.2 模型页（II 62、$32.63/$18.26、$8/$40、333k 输出 token） |
| 5 | 00:51:55 北京（`2026-12-23T00:51:55+08:00`） | `aa-briefcase-eval` | `https://artificialanalysis.ai/evaluations/aa-briefcase` | HTTP 200 / `ok` | 1,238,624 | `sources/c-aa-briefcase-eval.html`（1,238,624 B）；`sources/c-aa-briefcase-eval.txt`（45,066 B / 1940 行） | C2：AA-Briefcase v1.1 评测页（91 任务、4 项目、Elo 组成与 CI 截断定义、模型榜单 RSC） |

### 批 6（b6，4 项）

- TSV：`/tmp/c-fetch-1221-b6.tsv`（4 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b6.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:52:36+08:00` 至 `2026-12-23T00:52:37+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:52:36 北京（`2026-12-23T00:52:36+08:00`） | `kimi-api-pricing-page` | `https://www.kimi.ai/membership/pricing?tab=api`<br>最终 URL：`https://www.kimi.ai/membership/pricing` | HTTP 200 / `blocked`<br>原因：正文过短（50 个非空白字符），可能要 JavaScript 渲染或被拦截 | 77,460 | `sources/c-kimi-api-pricing-page.html`（77,460 B） | C3 受阻项：Kimi 会员定价页 `?tab=api`（SPA 正文过短判 blocked，未绕过，改用官方 `.md` 与搜索接口替代） |
| 2 | 00:52:36 北京（`2026-12-23T00:52:36+08:00`） | `kimi-platform-pricing` | `https://platform.kimi.ai/docs/pricing/chat` | HTTP 200 / `ok` | 254,102 | `sources/c-kimi-platform-pricing.html`（254,102 B）；`sources/c-kimi-platform-pricing.txt`（158,523 B / 178 行） | C3：Kimi 开放平台 pricing 文档页 HTML（核对上下文窗口与文档结构） |
| 3 | 00:52:36 北京（`2026-12-23T00:52:36+08:00`） | `anthropic-thinking-docs` | `https://platform.claude.com/docs/en/build-with-claude/thinking` | HTTP 200 / `ok` | 1,138,241 | `sources/c-anthropic-thinking-docs.html`（1,138,241 B）；`sources/c-anthropic-thinking-docs.txt`（59,034 B / 1318 行） | C1 辅助：Claude thinking 官方文档（核查 thinking 参数与约束背景） |
| 4 | 00:52:37 北京（`2026-12-23T00:52:37+08:00`） | `kimi-platform-models` | `https://platform.kimi.ai/docs/models` | HTTP 200 / `ok` | 264,946 | `sources/c-kimi-platform-models.html`（264,946 B）；`sources/c-kimi-platform-models.txt`（153,912 B / 290 行） | C3 辅助：Kimi 开放平台模型列表文档（模型 ID 与可用状态背景） |

### 批 7（b7，4 项）

- TSV：`/tmp/c-fetch-1221-b7.tsv`（4 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b7.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:54:29+08:00` 至 `2026-12-23T00:54:29+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:54:29 北京（`2026-12-23T00:54:29+08:00`） | `anthropic-align-interventions` | `https://alignment.anthropic.com/training/interventions/` | HTTP 200 / `ok` | 148,226 | `sources/c-anthropic-align-interventions.html`（148,226 B）；`sources/c-anthropic-align-interventions.txt`（39,658 B / 318 行） | C10-①：Anthropic 对齐技术分报告（interventions，发布日期与分论点） |
| 2 | 00:54:29 北京（`2026-12-23T00:54:29+08:00`） | `anthropic-align-evaluations` | `https://alignment.anthropic.com/training/evaluations/` | HTTP 200 / `ok` | 624,233 | `sources/c-anthropic-align-evaluations.html`（624,233 B）；`sources/c-anthropic-align-evaluations.txt`（34,941 B / 273 行） | C10-①：Anthropic 对齐技术分报告（evaluations，发布日期与评测局限） |
| 3 | 00:54:29 北京（`2026-12-23T00:54:29+08:00`） | `kimi-context-caching` | `https://platform.kimi.ai/docs/guide/context-caching` | HTTP 200 / `ok` | 357,961 | `sources/c-kimi-context-caching.html`（357,961 B）；`sources/c-kimi-context-caching.txt`（193,934 B / 441 行） | C3：Kimi 上下文缓存官方指南（缓存 TTL 与计费规则辅助核对） |
| 4 | 00:54:29 北京（`2026-12-23T00:54:29+08:00`） | `kimi-k3-2-flash-quickstart` | `https://platform.kimi.ai/docs/guide/kimi-k3-2-flash-quickstart` | HTTP 200 / `ok` | 524,878 | `sources/c-kimi-k3-2-flash-quickstart.html`（524,878 B）；`sources/c-kimi-k3-2-flash-quickstart.txt`（272,798 B / 691 行） | C3 核心：K3.2 Flash quickstart（公网 API 未开放需联系销售 L208/L242、全 1M 不分档价格 L218、L581） |

### 批 8（b8，2 项）

- TSV：`/tmp/c-fetch-1221-b8.tsv`（2 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b8.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:54:38+08:00` 至 `2026-12-23T00:54:38+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:54:38 北京（`2026-12-23T00:54:38+08:00`） | `anthropic-removing-inoculation` | `https://alignment.anthropic.com/training/removing-inoculation-prompting/` | HTTP 200 / `ok` | 313,598 | `sources/c-anthropic-removing-inoculation.html`（313,598 B）；`sources/c-anthropic-removing-inoculation.txt`（24,611 B / 382 行） | C10-①：缩减 inoculation prompting 署名技术分报告（L97 减少 reward hacking、L107 无显著变化） |
| 2 | 00:54:38 北京（`2026-12-23T00:54:38+08:00`） | `claude-thinking-adaptive` | `https://platform.claude.com/docs/en/build-with-claude/thinking/adaptive` | HTTP 200 / `ok` | 795,874 | `sources/c-claude-thinking-adaptive.html`（795,874 B）；`sources/c-claude-thinking-adaptive.txt`（44,634 B / 903 行） | C1 辅助：Claude adaptive thinking 文档（思考不可关背景核对） |

### 批 9（b9，1 项）

- TSV：`/tmp/c-fetch-1221-b9.tsv`（1 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b9.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:54:48+08:00` 至 `2026-12-23T00:54:48+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:54:48 北京（`2026-12-23T00:54:48+08:00`） | `kimi-pricing-md` | `https://platform.kimi.ai/docs/pricing/chat.md` | HTTP 200 / `ok` | 4,389 | `sources/c-kimi-pricing-md.md`（4,389 B / 79 行） | C3：官方 pricing Markdown 原文件（`.md` 直存；L21 API 未开放、L31 默认 5m TTL、L59 按量付费无订阅、L68 命中不再收写费） |

### 批 10（b10，7 项）

- TSV：`/tmp/c-fetch-1221-b10.tsv`（7 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b10.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:56:24+08:00` 至 `2026-12-23T00:56:25+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:56:24 北京（`2026-12-23T00:56:24+08:00`） | `pi-roam-package-json` | `https://raw.githubusercontent.com/earendil-works/pi/main/apps/roam/package.json` | HTTP 200 / `ok` | 7,451 | `sources/c-pi-roam-package-json.txt`（7,451 B / 193 行） | C7：`@earendil-works/pi-roam` raw `package.json`（`fetch` 将 raw JSON 存为 `.txt`，确认无独立 license 字段） |
| 2 | 00:56:24 北京（`2026-12-23T00:56:24+08:00`） | `aisi-zero-energy` | `https://www.aisi.gov.uk/blog/gpt-6-astra-and-gpt-6-2-astra-solve-zero-energy-our-hardest-cyber-range-to-date` | HTTP 200 / `ok` | 34,586 | `sources/c-aisi-zero-energy.html`（34,586 B）；`sources/c-aisi-zero-energy.txt`（12,140 B / 182 行） | C8：UK AISI Zero Energy 官方一手评测博客（GPT-6/6.2 Astra 解题分母、关防护、起点配置失误披露、12-01 日期） |
| 3 | 00:56:25 北京（`2026-12-23T00:56:25+08:00`） | `earendil-pi-durable-post` | `https://earendil.com/posts/pi-durable/` | HTTP 200 / `ok` | 59,901 | `sources/c-earendil-pi-durable-post.html`（59,901 B）；`sources/c-earendil-pi-durable-post.txt`（30,422 B / 850 行） | C7 辅助：Earendil Pi Durable 官方介绍（Pi Roam 底层 harness 背景） |
| 4 | 00:56:25 北京（`2026-12-23T00:56:25+08:00`） | `openai-daybreak` | `https://openai.com/daybreak/` | HTTP 200 / `ok` | 581,325 | `sources/c-openai-daybreak.html`（581,325 B）；`sources/c-openai-daybreak.txt`（12,058 B / 344 行） | C8 辅助：OpenAI Daybreak 官方介绍页（Daybreak 项目与基础插件背景） |
| 5 | 00:56:25 北京（`2026-12-23T00:56:25+08:00`） | `openai-daybreak-access` | `https://openai.com/daybreak/access/` | HTTP 200 / `ok` | 400,872 | `sources/c-openai-daybreak-access.html`（400,872 B）；`sources/c-openai-daybreak-access.txt`（10,976 B / 332 行） | C8 辅助：OpenAI Daybreak 访问说明页（与 Help Center 交叉核对） |
| 6 | 00:56:25 北京（`2026-12-23T00:56:25+08:00`） | `gpt-6-2-cyber-system-card` | `https://deploymentsafety.openai.com/gpt-6-2-cyber` | HTTP 200 / `ok` | 308,288 | `sources/c-gpt-6-2-cyber-system-card.html`（308,288 B）；`sources/c-gpt-6-2-cyber-system-card.txt`（37,044 B / 1038 行） | C8 辅助：GPT-6.2 Cyber 系统卡页（安全评测背景参考） |
| 7 | 00:56:25 北京（`2026-12-23T00:56:25+08:00`） | `earendil-posts-index` | `https://earendil.com/posts/` | HTTP 200 / `ok` | 20,718 | `sources/c-earendil-posts-index.html`（20,718 B）；`sources/c-earendil-posts-index.txt`（1,949 B / 130 行） | C7 辅助：Earendil 官方博客索引（核对同日发布公告入口） |

### 批 11（b11，3 项）

- TSV：`/tmp/c-fetch-1221-b11.tsv`（3 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b11.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:56:51+08:00` 至 `2026-12-23T00:56:53+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:56:51 北京（`2026-12-23T00:56:51+08:00`） | `earendil-seed-announcement` | `https://earendil.com/posts/announcing-roam-and-seed/` | HTTP 200 / `ok` | 18,298 | `sources/c-earendil-seed-announcement.html`（18,298 B）；`sources/c-earendil-seed-announcement.txt`（3,567 B / 66 行） | C7 核心：Earendil 种子轮与 Roam 发布官方公告（$25M 与 USV/Accel/Balderton 领投 L40、MIT/开源、Radius alpha 免费） |
| 2 | 00:56:52 北京（`2026-12-23T00:56:52+08:00`） | `aisi-zero-energy-report` | `https://cdn.prod.website-files.com/663bd486c5e4c81588db7a1d/6b0f0232e65ca0fe164a66ee_Zero_Energy_Cyber_Report.pdf` | HTTP 200 / `ok` | 337,279 | `sources/c-aisi-zero-energy-report.pdf`（337,279 B）；`sources/c-aisi-zero-energy-report.txt`（39,264 B / 675 行） | C8 辅助：AISI Zero Energy 官方 PDF 报告（`pdftotext` 转 `.txt`，测试参数交叉参考） |
| 3 | 00:56:53 北京（`2026-12-23T00:56:53+08:00`） | `openai-daybreak-help` | `https://help.openai.com/en/articles/20001258-openai-daybreak-trusted-access-for-cyber-overview`<br>最终 URL：`https://help.openai.com/en/articles/20001258-openai-daybreak-trusted-access` | HTTP 200 / `ok` | 150,880 | `sources/c-openai-daybreak-help.html`（150,880 B）；`sources/c-openai-daybreak-help.txt`（21,494 B / 261 行） | C8 核心：OpenAI Help Center Daybreak 权限说明（邀请制、GPT-6.2 Cyber 审批表与 API 配置原句） |

### 批 12（b12，4 项）

- TSV：`/tmp/c-fetch-1221-b12.tsv`（4 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b12.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:57:28+08:00` 至 `2026-12-23T00:57:30+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:57:28 北京（`2026-12-23T00:57:28+08:00`） | `npm-pi-durable-week` | `https://api.npmjs.org/downloads/point/last-week/@earendil-works/pi-durable` | HTTP 200 / `ok` | 100 | `sources/c-npm-pi-durable-week.json`（100 B） | C7：npm 官方下载计数 API（`@earendil-works/pi-durable` 周下载原值 2,414,540） |
| 2 | 00:57:28 北京（`2026-12-23T00:57:28+08:00`） | `npm-pi-agent-week` | `https://api.npmjs.org/downloads/point/last-week/@earendil-works/pi-coding-agent` | HTTP 200 / `ok` | 105 | `sources/c-npm-pi-agent-week.json`（105 B） | C7 对照：npm 官方下载计数 API（`@earendil-works/pi-coding-agent` 同周 9,950,411） |
| 3 | 00:57:28 北京（`2026-12-23T00:57:28+08:00`） | `openai-daybreak-req-help` | `https://help.openai.com/en/articles/20001734-openai-daybreak-trusted-access-requirements` | HTTP 200 / `ok` | 115,703 | `sources/c-openai-daybreak-req-help.html`（115,703 B）；`sources/c-openai-daybreak-req-help.txt`（10,732 B / 102 行） | C8：OpenAI Help Center Daybreak 资格要求（Red 机构限定、Blue 前置、SSO/MFA 与 WIF/IP 白名单生效日） |
| 4 | 00:57:30 北京（`2026-12-23T00:57:30+08:00`） | `openai-api-pricing` | `https://openai.com/api/pricing/`<br>最终 URL：`https://openai.com/business/pricing/` | HTTP 200 / `ok` | 863,023 | `sources/c-openai-api-pricing.html`（863,023 B）；`sources/c-openai-api-pricing.txt`（24,469 B / 858 行） | C8 勘误用：原 `openai.com/api/pricing/` 实跳转到 `openai.com/business/pricing/` 商业套餐页（证明查 token 单价须去开发者站） |

### 批 13（b13，1 项）

- TSV：`/tmp/c-fetch-1221-b13.tsv`（1 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-1221-b13.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T00:58:40+08:00` 至 `2026-12-23T00:58:40+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 00:58:40 北京（`2026-12-23T00:58:40+08:00`） | `kimi-pricing-search-cache` | `https://platform.kimi.ai/docs/.well-known/search?q=kimi-k3.2-flash%20cache%20write%20price%205m%201h`<br>最终 URL：`https://platform.kimi.ai/docs/.well-known/search` | HTTP 200 / `ok` | 50,691 | `sources/c-kimi-pricing-search-cache.md`（50,691 B / 1006 行） | C3 关键补证：官方文档搜索接口返回的 pricing markdown 源码（含完整 6 列缓存写入价 L929，解决 `.md` 表格 `<tbody>` 空渲染问题） |

### 补抓 extra1（2 项）

- TSV：`/tmp/c-fetch-extra1.tsv`（2 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-extra1.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 备注：首次误在 `sources/` 子目录用相对路径 `docs/2612/1221` 执行报“不是目录”立即退出（未发请求未产生文件/日志），随后回仓库根目录重跑成功
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T01:03:36+08:00` 至 `2026-12-23T01:03:36+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 01:03:36 北京（`2026-12-23T01:03:36+08:00`） | `openai-dev-api-pricing` | `https://developers.openai.com/api/docs/pricing` | HTTP 200 / `ok` | 647,749 | `sources/c-openai-dev-api-pricing.html`（647,749 B）；`sources/c-openai-dev-api-pricing.txt`（49,761 B / 2054 行） | C8 定价核心：`developers.openai.com/api/docs/pricing`（L1920 `gpt-6.2-cyber` Standard 档 6 组 Short/Long 单价与 L1722 272k 门槛） |
| 2 | 01:03:36 北京（`2026-12-23T01:03:36+08:00`） | `exploitbench-plus` | `https://exploitbench.ai/plus/` | HTTP 200 / `ok` | 231,859 | `sources/c-exploitbench-plus.html`（231,859 B）；`sources/c-exploitbench-plus.txt`（29,885 B / 594 行） | C8/C2 L3 核对：ExploitBench Plus 官方站（52 cases、9/10 T0、pass@1、V8 开/OS 沙箱关 `--no-sandbox`、Daybreak Red 权限、脚手架差异） |

### 补抓 extra2（1 项）

- TSV：`/tmp/c-fetch-extra2.tsv`（1 个 name/url，成员集合与 JSONL 对应切片逐一核对一致）；因 `fetch` 并发完成顺序与 TSV 行序略有差异，表内按实际完成记录顺序列出
- 命令模板：`$B fetch docs/2612/1221 c /tmp/c-fetch-extra2.tsv`（工作目录 `/Users/develata/gitclone/AI-Barking`）
- 实际执行时间范围（首末完成记录 `time_bj`）：`2026-12-23T01:03:52+08:00` 至 `2026-12-23T01:03:52+08:00`

| # | 完成时间（北京 UTC+8） | name | 请求 URL 与最终 URL | HTTP 状态 / result（失败原因） | 响应字节数 | 本地派生文件规模 | 用途 |
|---|---|---|---|---|---|---|---|
| 1 | 01:03:52 北京（`2026-12-23T01:03:52+08:00`） | `exploitbench-plus-results` | `https://exploitbench.ai/plus/results/` | HTTP 200 / `ok` | 1,532,438 | `sources/c-exploitbench-plus-results.html`（1,532,438 B）；`sources/c-exploitbench-plus-results.txt`（108,711 B / 343 行） | C8 L3 核对：ExploitBench Plus 官方结果表（L87 列模型/harness 顺序，L91 ACE 43/52、33/52、19/52 与 OpenAI 82.7%/63.5%/36.5% 一致） |


---

## 二、blocked / failed 与操作异常明细

### 2.1 `result=blocked`（唯一 1 条，HTTP 200 但 SPA 正文过短）

- **name**：`kimi-api-pricing-page`；**时间**：`2026-12-23T00:52:36+08:00`（北京 `00:52:36`）
- **请求 URL**：`https://www.kimi.ai/membership/pricing?tab=api` → **最终 URL**：`https://www.kimi.ai/membership/pricing`（发生跳转，去掉 `?tab=api`）
- **HTTP / result / bytes**：`HTTP 200` / `blocked` / `77,460 B`
- **工具 reason 原样**：`正文过短（50 个非空白字符），可能要 JavaScript 渲染或被拦截`
- **磁盘文件**：仅有 `sources/c-kimi-api-pricing-page.headers` 与 `sources/c-kimi-api-pricing-page.html`（77,460 B），**无 `.txt`**（因 `barking fetch` 提取正文仅 50 个非空白字符判为需 JS 渲染/被拦截）。
- **处置与替代（未绕过、未截图、未用 Cookie）**：遵守“遇拦截不绕过、C 组不截图”规范，未做任何绕过尝试。改用同一 Kimi 官方文档站 `platform.kimi.ai` 公开静态/Markdown 接口完整核到所需信息：
  1. `kimi-k3-2-flash-quickstart`（HTTP 200 `ok`）L208、L242 与 L218、L581 给出公网 API 未开放需联系销售及全 1M 价格；
  2. `kimi-pricing-md`（`https://platform.kimi.ai/docs/pricing/chat.md`，`text/markdown` 存为 `.md`）给出缓存 TTL 与无订阅按量计费规则；
  3. `kimi-pricing-search-cache`（官方 `.well-known/search` 接口）返回的 pricing markdown 源码 L921–L929 给出完整 6 列价格数组（补足 `chat.md` 静态表格 `<tbody>` 为空的问题）。
- 该受阻项对应信息**已 100% 由其他官方一手源覆盖**，不影响 C3 结论。

### 2.2 `result=failed`（唯一 1 条，HTTP 404，属预期存在性检验）

- **name**：`pi-github-roam-license`；**时间**：`2026-12-23T00:50:23+08:00`（北京 `00:50:23`）
- **URL**：`https://raw.githubusercontent.com/earendil-works/pi/main/apps/roam/LICENSE`（GitHub 仓库 `apps/roam/LICENSE` 子路径）
- **HTTP / result / bytes / reason**：`HTTP 404` / `failed` / `14 B` / `HTTP/1.1 404 Not Found`
- **磁盘文件**：`sources/c-pi-github-roam-license.headers` 与 `sources/c-pi-github-roam-license.bin`（14 B，内容原样为 `404: Not Found`），无 `.txt`。
- **意义与处置**：404 是**有意验证** `apps/roam` 是否有独立子目录许可证的结果——结论为无，适用仓库根 MIT `LICENSE`（同批 `pi-github-license` HTTP 200 已存档 MIT 原文）。14 B `.bin` 保留不删除（遵守“不删除”规范）。

### 2.3 命令行操作异常（未产生网络请求或多余文件）

- 在补抓 `extra1` 时，首次从 `docs/2612/1221/sources/` 子目录运行 `$B fetch docs/2612/1221 c /tmp/c-fetch-extra1.tsv`（相对路径在子目录下解析不到期次目录），CLI 立即报“不是目录”退出，**未发出 HTTP 请求、未产生新文件或 JSONL 记录**。
- 随后 `cd /Users/develata/gitclone/AI-Barking` 回到仓库根目录重跑，于 `01:03:36` 北京成功完成 `openai-dev-api-pricing` 与 `exploitbench-plus`（JSONL 精确时间 `2026-12-23T01:03:36+08:00`）。

---

## 三、非 `barking fetch` 采集、派生存档与其他 `barking` 工具记录

### 3.1 非 `fetch` 生成的 `c-*` 文件（6 个，均非绕过或第三方抓取器）

| 文件 | 当前字节数 | 磁盘 mtime（北京） | 生成方法 | 网络来源 | 内部时间字段说明 |
|---|---|---|---|---|---|
| `sources/c-heat.json` | 11,678 B | 2026-12-23 00:50:31 北京 | 由 `$B heat` 写出（工具输出非 `fetch` 项） | `$B heat` 内部 API 请求 | `2026-12-23T00:50:24+08:00`（内部 `fetched_bj`） |
| `sources/c-aa-models-extract.json` | 7,970 B | 2026-12-23 00:52:22 北京 | 本地 Python 解析 `barking fetch` 保存的 AA `.html` 中 Next.js RSC `self.__next_f.push` 数据生成（第一版模型指标提取） | 无网络请求（本地解析已存档 `.html`） | 内部记录字段 |
| `sources/c-aa-verified-extract.txt` | 6,373 B | 2026-12-23 01:05:55 北京 | 本地 Python 重新解析 6 个模型**各自自家 `.html`** 与 Briefcase `.html` 的 RSC JSON，用 `json.JSONDecoder().raw_decode` 提取 II/cost/Elo/outTok/gdpPdfAllPass 原值与 CI 并人工复核生成（最终版 62 行，供 `evidence-c.md` 精确行号引用） | 无网络请求（本地派生自 `aa-opus-5-6`、`aa-opus-5-5`、`aa-sonnet-5-6`、`aa-sonnet-5-5`、`aa-fable-5-2`、`aa-briefcase-eval` 的 `.html`） | 内部说明 L1–L3 |
| `sources/c-hn-algolia.json` | 33,279 B | 2026-12-23 01:08:30 北京 | 本地 Python `urllib` 匿名 GET `https://hn.algolia.com/api/v1/search`（`search_by_date`/`search` 公开只读 API）补查 HN 对应帖分数与评论数 | HN Algolia 公开 API（无 Cookie/无登录） | 内部 `fetched_bj` `2026-12-23T00:57:30.272090+08:00` 与追加 `queries_extra_check` 的 `2026-12-23T01:08:30.137586+08:00` |
| `sources/c-kimi-pricing-search.json` | 48,868 B | 2026-12-23 00:55:54 北京 | 本地 Python `urllib.request` 带 `User-Agent: Mozilla/5.0` 匿名 GET Kimi 官方文档搜索接口原始 JSON（辅助核对缓存写入价来源） | 公开只读 GET，无 Cookie | 响应未含统一发布时间字段，以文件 mtime 为准 |
| `sources/c-openai-news-rss.xml` | 916,190 B | 2026-12-23 00:56:28 北京 | 本地 Python `urllib.request` 带 `User-Agent: Mozilla/5.0` 匿名 GET OpenAI 官方 RSS（用于核对 GPT-6.2 Cyber `<pubDate>`） | 公开只读 GET，无 Cookie | RSS 内条目 `pubDate`（本文目标条目为 `Mon, 21 Dec 2026 00:00:00 GMT` 午夜占位） |


补充说明：
- `c-aa-verified-extract.txt` 与 `c-aa-models-extract.json` 是对**本目录已存档 `.html` 原件**的本地二次解析（不新增网络访问），目的是把客户端 JS 渲染的 Artificial Analysis 图表数值（Briefcase Elo 与 95% CI、单任务成本、输出 token、`gdpPdfAllPass`）以 RSC JSON 原字段值形式固定成行号可引用的文本；引用时 `evidence-c.md` 同时给出底层 `.html` 与可见 `.txt` 佐证行。
- `c-kimi-pricing-search.json` 与 `kimi-pricing-search-cache` 访问的是同一 Kimi 官方文档搜索端点（不同 query 参数：`%20price` 短查询 vs `%20price%205m%201h` 完整查询，后者由 `barking fetch` 正式归档并写入 JSONL/`c-list.tsv`）。
- 早期仅用 `WebSearch` 辅助**定位官方页面 URL**（例如 Muse 官方博客入口、OpenAI Daybreak Help Center 文章号、ExploitBench Plus 页面与 OpenAI 开发者定价路径）；`evidence-c.md` 中的所有事实、数字与逐字摘句**均来自上述已落盘的官方本地存档**，未把搜索摘要当证据。

### 3.2 `barking heat` 热度命令记录

- 实际执行命令（10 个 `--hn` 参数与 `c-heat.json` 内 `hn` 键逐一核对一致）：
  ```bash
  $B heat docs/2612/1221 c --hn "Claude Opus 5.6" --hn "Kimi K3.2" --hn "OpenRouter TEE" --hn "skills.sh" --hn "Pi Roam" --hn "GPT-6.2 Cyber" --hn "speed limit" --hn "AI research Anthropic" --hn "aligning Claude" --hn "Interests Muse"
  ```
- 结果文件：`sources/c-heat.json`（11,678 B），内部 `fetched_bj` = `2026-12-23T00:50:24+08:00`，`errors` = `[]`，`reddit` 为空对象（本命令仅用 `--hn` 查询 HN，未查 Reddit）。
- 注意：`c-heat.json` 中部分泛关键词的 top 命中是**无关帖**（如 `OpenRouter TEE` top 34 分为 ML News Show HN、`AI research Anthropic` top 826 分为 12-19 safeguards 文、`aligning Claude` top 39 分为无关 HTML 工具 Show HN、`Interests Muse` top 290 分为欧盟股价 API 帖），`evidence-c.md` 已逐项标明勿误用。

### 3.3 HN Algolia 补查记录（`sources/c-hn-algolia.json`）

- 端点：HN 官方 Algolia 搜索公开只读 API（匿名 GET，无登录/Cookie）。主批次 `fetched_bj` = `2026-12-23T00:57:30.272090+08:00`；追加批次 `queries_extra_check.fetched_bj` = `2026-12-23T01:08:30.137586+08:00`。文件大小 33,279 B。

| 查询标签 | 搜索 query 字符串 | 保存 hits 数 | 前两条命中（id / 分 / 评 / UTC 时间） |
|---|---|---|---|
| C1_opus_sonnet_5_6 | `Opus 5.6` | 8 | `50995718` 1268分/1356评（2026-12-21T19:36:02Z）；`51000903` 744分/114评（2026-12-22T02:25:42Z） |
| C2_aa_briefcase | `Artificial Analysis Briefcase` | 6 | `48999291` 877分/450评（2026-07-21T22:35:24Z）；`48593225` 13分/2评（2026-06-18T23:57:48Z） |
| C2_aa_opus_5_6 | `Opus 5.6 Artificial Analysis` | 2 | `50996185` 11分/5评（2026-12-21T19:59:25Z）；`50999170` 3分/2评（2026-12-21T23:28:50Z） |
| C3_kimi_flash | `Kimi K3.2 Flash` | 2 | `51000756` 835分/156评（2026-12-22T02:10:43Z）；`51002331` 2分/0评（2026-12-22T05:50:26Z） |
| C4_openrouter_tee | `OpenRouter TEE` | 8 | `48629769` 3分/0评（2026-06-22T13:20:58Z）；`44028680` 4分/0评（2025-05-19T11:33:31Z） |
| C4_openrouter_zdr | `OpenRouter inference supply chain` | 0 | 0 命中 |
| C4_openrouter_seal | `OpenRouter encrypted inference` | 1 | `45348232` 7分/1评（2025-09-23T15:13:15Z） |
| C5_speed_limit | `Anthropic speed limit` | 8 | `50710810` 3分/1评（2026-12-01T04:33:07Z）；`50999483` 9分/1评（2026-12-21T23:57:42Z） |
| C5_pacing | `Piloting a speed limit on AI self-improvement` | 1 | `50999483` 9分/1评（2026-12-21T23:57:42Z） |
| C6_jfrog_skills | `skills.sh infostealer` | 3 | `50992330` 329分/98评（2026-12-21T15:50:02Z）；`51007812` 1分/0评（2026-12-22T15:11:15Z） |
| C6_leaderboardcoup | `LeaderboardCoup` | 2 | `50992330` 329分/98评（2026-12-21T15:50:02Z）；`51007812` 1分/0评（2026-12-22T15:11:15Z） |
| C7_pi_roam | `Pi Roam` | 8 | `50993391` 886分/252评（2026-12-21T17:05:56Z）；`51007333` 2分/0评（2026-12-22T14:39:03Z） |
| C7_earendil | `Earendil` | 8 | `47687464` 68分/40评（2026-04-08T09:13:17Z）；`50290757` 13分/1评（2026-10-29T15:35:55Z） |
| C8_gpt62_cyber | `GPT-6.2 Cyber` | 2 | `50996913` 27分/0评（2026-12-21T20:36:38Z）；`50719395` 5分/2评（2026-12-01T19:01:44Z） |
| C9_ai_research | `How AI is changing AI research` | 8 | `50999490` 6分/1评（2026-12-21T23:58:11Z）；`43864474` 3分/2评（2025-05-01T23:23:00Z） |
| C10_aligning_claude | `aligning Claude` | 8 | `50994035` 3分/0评（2026-12-21T17:50:07Z）；`51006564` 1分/0评（2026-12-22T13:44:20Z） |
| C10_muse_interests | `Muse Interests` | 8 | `31494498` 178分/153评（2022-05-24T16:51:01Z）；`50201860` 9分/2评（2026-10-22T22:18:40Z） |
| extra:muse_interests_meta | `Meta Muse Interests` | 5 | `31494498` 178分/153评（2022-05-24T16:51:01Z）；`39430664` 1分/0评（2024-02-19T15:17:54Z） |
| extra:openrouter_tee_enc | `OpenRouter TEE inference` | 5 | `48346443` 5分/0评（2026-05-31T15:24:12Z）；`44314884` 4分/0评（2025-06-19T02:24:54Z） |
| extra:openrouter_tee_slug | `openrouter tee` | 5 | `48629769` 3分/0评（2026-06-22T13:20:58Z）；`44028680` 4分/0评（2025-05-19T11:33:31Z） |


### 3.4 `barking dedup` 查重记录（只读）

- 早期用带 `;` 别名的分组跑过一次（说明：`dedup` 对同一引号内 `;` 分隔词按 OR 匹配，因此 `GPT-6.2;Cyber`、`OpenRouter;...` 会命中大量旧期泛词提及，均已人工核对为旧模型/旧话题非重复事件）。
- 定稿前精确主题查重命令（工作目录仓库根）：
  ```bash
  $B dedup "Opus 5.6" "Sonnet 5.6" "Briefcase" "K3.2 Flash" "OpenRouter :tee" "LeaderboardCoup" "Pi Roam" "GPT-6.2 Cyber" "ExploitBench Plus" "Inoculation" "Interests connector"
  ```
- 输出结果：比对范围 `已发过、近 3 天速览已收与各期标题，共 197 行`，上述 **11 个精确主题词全部输出 `0 处`**。另只读核对 `daily-scan.md` 的近 3 天速览已收标签，本组建议 `tag` 全部避开。

### 3.5 `barking digest` 关键词索引刷新记录

- 首次抓取时随批 1 `--digest` 生成初版索引；后续补抓完成后，于 `# c 组取证索引（barking digest，2026-12-23T01:09:35+08:00）` 统一刷新最终版 `sources/c-digest.md`（当前大小 **22,942 B**，`## 来源` 表列出全部 **50** 个抓取来源，正文索引覆盖 **51** 份本地 `.txt`、**10** 组关键词、累计命中 **730** 处）。
- 刷新命令（10 组关键词位置参数与 `c-digest.md` `## 命中` 下 10 个 `###` 标题逐一核对一致）：
  ```bash
  $B digest docs/2612/1221 c "Opus 5.6;Sonnet 5.6" "AA-Briefcase;Briefcase" "K3.2" ":tee" "Model 8;等待期" "LeaderboardCoup;skills.sh" "Pi Roam" "GPT-6.2 Cyber" "AL4" "Interests" --brief
  ```
  10 组在 `c-digest.md` 中的标题依次为：`「Opus 5.6」（别名：Sonnet 5.6）`；`「AA-Briefcase」（别名：Briefcase）`；`「K3.2」`；`「:tee」`；`「Model 8」（别名：等待期）`；`「LeaderboardCoup」（别名：skills.sh）`；`「Pi Roam」`；`「GPT-6.2 Cyber」`；`「AL4」`；`「Interests」`。
- **重要顺序保证**：`c-digest.md` 的 01:09:35 刷新发生在最后一次改动任何 `c-*.txt`（`c-aa-verified-extract.txt` 于 01:05:55 定稿）**之后**，此后再未修改任何 `.txt`，索引与磁盘文本保持同步。

---

## 四、文件体积与规范自查

- 本目录 `c-*` 文件共 **173** 个；其中 `.txt` 文本 **51** 个，最大为 `sources/c-kimi-k3-2-flash-quickstart.txt`（**272,798 B**），**全部 `.txt` 均未超过 1 MB**（按 1,000,000 B 或 1,048,576 B 计均成立）。
- 超过 1,000,000 B 的 `c-*` 文件共 **4** 个，**全部是 `.html` 原始网页快照**（无 `.txt`/`.md`/`.json`/`.xml`/`.pdf` 超 1 MB）：

| `.html` 原件（位于 `sources/`） | 精确字节数 | MB（十进制） |
|---|---|---|
| `c-aa-briefcase-eval.html` | 1,238,624 | 1.239 |
| `c-anthropic-thinking-docs.html` | 1,138,241 | 1.138 |
| `c-aws-opus-5-6.html` | 1,596,508 | 1.597 |
| `c-exploitbench-plus-results.html` | 1,532,438 | 1.532 |


- 按 AGENTS.md 交付边界，HTML/PDF/JSON 原件属离站归档对象（走 OpenList / `offsite.tsv` 流程），Git 收文字与索引；本组**未删除任何文件**（包括 `kimi-api-pricing-page` 的受阻 `.html` 与 `pi-github-roam-license.bin` 14 B 文件），交由主执行方统一走后续 `offsite`/`ship` 流程。
- 境外社交平台名（`X`、`Facebook`、`Instagram` 等）仅出现在 `sources/` 内部存档原文、`evidence-c.md` 明确标注“仅内部记录”的引句说明或 HN URL 记录中；所有推荐给正文/`cards.toml` 的 `text` 与 `tag` 均已用 Python 断言不含这些名称及字母 `x`/`X`。
