# A 组抓取日志（Meta Mini-Frontier-Lab）

取证子代理模型 ID：`claude-fable-5-2`（Anthropic Claude 家族）
时间一律为北京时间（UTC+8，本机时区即 UTC+8，不需要换算）。每条外部请求都设了超时（curl `--max-time 60`，PDF 由 `barking fetch` 限时 180 秒）。

## 1. 批量存档（`barking fetch`）

命令：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch docs/2612/1207 a <清单>`
清单：`docs/2612/1207/sources/a-list-1.txt`、`a-list-2.txt`
逐条结果见 `docs/2612/1207/sources/a-fetch-log.jsonl`。

| 北京时间 | name | URL | 工具 | 结果 |
|---|---|---|---|---|
| 2026-12-08 20:35:13 | a-site-home | https://mini-frontier-lab.ai/ | barking fetch | **blocked**：HTTP 200 但正文仅 17 个非空白字符（JS 渲染的 SPA）。改用 opencli 浏览器取，见第 3 节 |
| 2026-12-08 20:35:13 | a-scale-leaderboard | https://labs.scale.com/ai4science | barking fetch | ok，147,622 字节，446 行文本 |
| 2026-12-08 20:35:13 | a-scale-blog | https://labs.scale.com/blog/ai4sci | barking fetch | ok，73,860 字节，87 行文本 |
| 2026-12-08 20:35:14 | a-github-repo | https://github.com/facebookresearch/mini-frontier-lab | barking fetch | ok，289,276 字节，656 行文本（跳转到 `Mini-Frontier-Lab`） |
| 2026-12-08 20:35:14 | a-scale-papers | https://labs.scale.com/papers/ai4sci | barking fetch | ok，60,222 字节，29 行文本 |
| 2026-12-08 20:35:15 | a-tasp | https://tasp-alliance.org/ai-news/mini-frontier-lab-agent-model-training | barking fetch | ok，106,596 字节，231 行文本 |
| 2026-12-08 20:35:15 | a-paper-pdf | https://mini-frontier-lab.ai/paper/mini-frontier-lab.pdf | barking fetch | ok，2,248,959 字节，34 页，pdftotext 得 2,455 行 |
| 2026-12-08 20:50:46 | a-aifrontierpost | https://aifrontierpost.com/articles/meta-mini-frontier-lab-ai-agent-benchmark | barking fetch | ok，22,021 字节，132 行文本 |
| 2026-12-08 20:50:46 | a-toolai | https://www.toolai.io/info/4649 | barking fetch | ok，42,748 字节，214 行文本 |
| 2026-12-08 20:50:46 | a-emergent | https://emergent.sh/news/meta-fair-mini-frontier-lab-top-agent-clears | barking fetch | ok，148,508 字节，383 行文本 |
| 2026-12-08 20:50:46 | a-aidose | https://www.aidose.in/news/meta-mini-frontier-lab-benchmark-ai-agents-llm-training | barking fetch | **blocked**：HTTP 402 Payment Required，1,592 字节。付费墙不绕过，记失败 |
| 2026-12-08 20:50:46 | a-weixin-ai01 | https://mp.weixin.qq.com/s?__biz=MzY5NTE3MTY1Nw==&mid=2247490898&idx=1&sn=42fdee91bd8414f2e28868f9afe5a539 | barking fetch | **blocked**：HTTP 200 但正文仅 69 个非空白字符（JS 渲染/拦截）。opencli 未再试（时间预算），该条只凭搜索摘要记录，标为未核实 |
| 2026-12-08 20:50:46 | a-explainx | https://explainx.ai/blog/mini-frontier-lab-meta-facebookresearch-29-llm-training-tasks-agents-recursive-self-improvement-benchmark-december-2026 | barking fetch | ok，186,488 字节，325 行文本 |

## 2. 一次性请求（curl）

| 北京时间 | URL | 工具 | 结果 |
|---|---|---|---|
| 2026-12-08 20:48 | https://hn.algolia.com/api/v1/items/50788424 | curl `--max-time 60` | ok，存 `sources/a-hn-item-50788424.json`。HN 帖 "Mini-Frontier-Lab"，2 分、1 评，created 2026-12-06T22:17:27Z；唯一评论是提交者 frozenseven 自贴仓库链接 |
| 2026-12-08 20:49 | https://www.reddit.com/search.json?q=Mini-Frontier-Lab&sort=relevance&t=month&limit=25 | curl `--max-time 60`（带 UA） | **失败**：HTTP 403，返回 189,908 字节 HTML。这是 Reddit 的第二次失败（第一次见第 4 节），按规则记失败、不再重试 |
| 2026-12-08 20:51 | https://api.github.com/repos/facebookresearch/Mini-Frontier-Lab | curl `--max-time 60` | ok，存 `sources/a-github-api-repo.json`。created_at 2026-12-06T03:13:06Z、pushed_at 2026-12-06T13:58:11Z、60 stars、5 forks、60 watchers、0 open issues、MIT、Python、main |

## 3. 浏览器取证（opencli）

`opencli doctor`（2026-12-08 20:44）：cliVersion 2.0.3，daemonRunning true，extensionConnected true，extensionVersion 1.0.27，issues 空。会话名 `a-shot`，窗口模式 `background`。

| 北京时间 | 动作 | 结果 |
|---|---|---|
| 2026-12-08 20:45 | `opencli browser --session a-shot open https://github.com/facebookresearch/Mini-Frontier-Lab --window background` | ok |
| 2026-12-08 20:45 | `eval "document.documentElement.style.zoom='2'"` → `screenshot --width 1400 --height 2400` | ok，1400×2400 px。第一次截图有 "About" 悬停提示遮挡 |
| 2026-12-08 20:46 | 滚动回顶部 + 派发 mousemove 后重截（`gh-repo2.png`） | ok，1400×2400 px，提示消失 |
| 2026-12-08 20:47 | 滚动到 README "Scores" 标题（`getElementById('scores')` 未找到，改用 h2/h3 文本匹配）→ `screenshot --width 1400 --height 1300`（`gh-readme2.png`） | ok |
| 2026-12-08 20:53 | `opencli browser --session a-shot open https://mini-frontier-lab.ai/ --window background` | ok。`eval "document.body.innerText"` 取到 13,703 字符，存 `sources/a-site-home-opencli.txt`（**这是 `a-site-home` blocked 后的补救**） |

浏览器截图里出现了一个红色圆形浏览器扩展图标（右侧固定定位，DOM 里查不到，疑似插件浮标）与右上角的登录头像，均已在裁切时避开：仓库页用 `stack` 分两段（上段全宽、下段收窄到 x<1312）拼成 `11-github-repo-stars-forks.png`；README 段裁到 x<1000。交付前已对 `docs/2612/1207/` 检索，未见抓取者头像链接、昵称或 handle。

## 4. 热度（`barking heat`）

| 北京时间 | 命令 | 结果 |
|---|---|---|
| 2026-12-08 20:48:58 | `heat docs/2612/1207 a --hn "Mini-Frontier-Lab" --hn "mini-frontier-lab" --reddit "Mini-Frontier-Lab" --reddit "mini frontier lab Meta agents"` | HN 两组各命中 1 条（同一帖 50788424：2 分、1 评、2026-12-07T06:17:27+08:00）。**Reddit 两组均失败**：最终 URL 跳到 `old.reddit.com/login/?reason=lor2`，返回 HTML 而非 JSON。写入 `sources/a-heat.json` |
| 2026-12-08 20:49 | 想补 `--item 50788424` 与新 Reddit 查询 | **失败**：`a-heat.json` 已存在，工具拒绝覆盖。改用 curl 直接取 HN Algolia API（第 2 节）与 Reddit search.json（403） |

Reddit 共失败两次（barking heat 登录墙 + curl 403），按规则记失败、不再换来源重试。**Reddit 热度未取得。**

## 5. 截图（`barking shot`）

PDF 渲页用 poppler（`/opt/homebrew/bin/pdftoppm`）。中间图在 `/var/folders/…/T/barking-shot/26121207-a/`，成图在 `docs/2612/1207/images/`，每次动作记入 `sources/a-shots-log.jsonl`。所有成图都已逐张打开目视确认。

| 北京时间 | 成图 | 来源与做法 | 目视确认 |
|---|---|---|---|
| 20:39 | `01-paper-title.png` 1230×960 | 论文第 1 页，`--dpi 200` 渲 `q1` 后 cropbox [235,225,1465,1185] | 标题、25 位作者、6 个机构、完整摘要、Date/Correspondence/Code 三行齐全 |
| 20:40 | `02-table2-leaderboard.png` 1066×650 | 论文第 6 页，`--dpi 288` 渲 `p6hi` 后 cropbox [264,2250,1330,2900] | 表标题（Table 2 Main leaderboard）、列头（Model / Frontier rate / Frontier score / Median per trial hours·turns·tokens (M)）、8 行模型、完整三行表注全部在图内 |
| 20:42 | `03-figure23-frontier-score-full.png` 1325×510 | 论文第 24 页，`--dpi 200` 渲 `q24` 后 cropbox [189,400,1514,910] | 8 个 agent 行、×k 计数、mean ± sd 列、Baseline/Frontier 轴、完整两行图注在图内 |
| 20:43 | `04-protocol-464-trials.png` 1325×849 | 论文第 6 页，`--dpi 200` 渲 `q6` 后 cropbox [189,336,1514,1185] | §3 Experiments、§3.1 Agents 与 Protocol（含 "464 trials and 3,390 agent hours"）、§3.2 Main results 三段齐全 |
| 20:44 | `05-figure10-tblite-2055.png` 1325×920 | 论文第 8 页，`--dpi 200` 渲 `q8` 后 cropbox [189,752,1514,1672] | Figure 10 四联图 + 完整图注（含 "no model solved any of the 2,055 final TB-Lite attempts"）+ 下方 "None of the seven checkpoints solved a single terminal task (0 of 2,055 attempts…)" 段 |
| 20:45 | `06-table11-fullloop.png` 1325×550 | 论文第 28 页，`--dpi 200` 渲 `q28` 后 cropbox [189,930,1514,1480] | 附录 G 标题、Table 11 九列表头、7 行检查点、完整三行表注（含 "TB-Lite is 0 for every model"） |
| 20:46 | `07-fullloop-seven-agents.png` 1325×523 | 论文第 7 页，`--dpi 200` 渲 `q7` 后 cropbox [189,1375,1514,1898] | §3.3 标题、"Seven agents ran the full-loop…" 段、"One score per model." 段齐全 |
| 20:47 | `08-table6-29-tasks.png` 1325×880 | 论文第 19 页，`--dpi 200` 渲 `q19` 后 cropbox [189,292,1514,1172] | 表头、1–29 全部 29 行、完整两行表注在图内 |
| 20:48 | `09-scoring-frontier-definition.png` 1325×352 | 论文第 3 页，`--dpi 200` 渲 `q3` 后 cropbox [189,790,1514,1142] | "Scoring." 段（baseline/frontier 定义、Frontier score 公式、Frontier rate pass@1）与 "Golden recipes." 段齐全 |
| 20:49 | `10-limitations.png` 1325×1005 | 论文第 15 页，`--dpi 200` 渲 `q15` 后 cropbox [189,385,1514,1390] | §6 Discussion and limitations 五段（Moving bars / One node / Public methods / AI reliability / Outlook）全齐，Outlook 末句完整 |
| 20:50 | `11-github-repo-stars-forks.png` 1380×1115 | opencli 截图 `gh-repo2.png`（1400×2400，zoom=2）→ `stack` 两段：[20,235,1400,665] + [20,665,1312,1350]，gap 0 | 仓库名 + Public、Watch 0 / Fork 5 / Star 60、About 描述、mini-frontier-lab.ai 链接、Readme、MIT license、60 stars / 0 watching / 5 forks 全在图内；红色扩展图标与登录头像已避开。深色底页面 |
| 20:51 | `12-readme-scores-definitions.png` 980×890 | opencli 截图 `gh-readme2.png`（1400×1300，zoom=2）→ cropbox [20,100,1000,990] | README "Scores" 标题、`uv run mfl score jobs/`、三行定义表（Frontier level / Frontier rate "within one SD" / Frontier score）全在图内；右侧扩展图标与滚动条已避开。深色底页面 |

### 废弃文件（未删除，留给主执行方收尾时统一删除）

以下 5 个文件是同一批裁切中被更好版本取代的旧图，**都留在 `docs/2612/1207/images/` 原处**：

- `docs/2612/1207/images/03-figure23-frontier-score.png`（982×727，只有图没有图注，被 `03-figure23-frontier-score-full.png` 取代）
- `docs/2612/1207/images/10-limitations-one-node.png`（1325×950，Outlook 末句被裁掉，被 `10-limitations.png` 取代）
- `docs/2612/1207/images/11-github-repo-stars.png`（1380×528，星标侧栏被裁掉，被 `11-github-repo-stars-forks.png` 取代）
- `docs/2612/1207/images/11-github-repo-stars-full.png`（1380×1115，含红色浏览器扩展图标，被 `11-github-repo-stars-forks.png` 取代）
- `docs/2612/1207/images/11-github-repo.png`（1292×1115，About 描述右侧被裁断，被 `11-github-repo-stars-forks.png` 取代）
- `docs/2612/1207/sources/a-reddit-search.json`（189,908 字节，Reddit 返回的 HTTP 403 登录墙 HTML 页面，不是 JSON，无参考价值；失败事实已记在本日志第 2 节）

另外 `docs/2612/1207/sources/a-list-1.txt`、`a-list-2.txt` 是本组自写的抓取清单（按派工单"自写脚本放 sources/、文件名以组号开头"的要求保留），不是废弃文件。

## 6. 未完成 / 未取得

- **Reddit 热度**：两次失败（登录墙、HTTP 403），未取得。
- **aidose.in 报道**：HTTP 402 付费墙，未存档（内容仅凭搜索摘要，未进事实清单）。
- **微信公众号"AI-01"长文**：正文被拦，未存档。该文的两处可疑数字（"30% 直接认输交卷"、"距离黄金参考上限（38.8 分）仅差 1.4 分"）只凭搜索摘要记录，标为未核实，不建议进正文。
- **官网排行榜页截图**：本组 01–12 编号已用满，未截。官网首页全文已存 `sources/a-site-home-opencli.txt`（含 "META SUPERINTELLIGENCE LABS"、Frontier score 写成百分数、"0 of 2,055 attempts solved, by every model" 等），如需配图可由主执行方腾出一个编号。
- **官方发布精确时刻**：论文只写 "Date: December 2026"，官网未标日期，官方未给时刻。仓库 created_at 2026-12-06T03:13:06Z（北京 12-06 11:13:06）是可核的最早时间点。

## 7. 假设

- 把"8 配置"理解为论文的 "eight agents"（模型 + 厂商自家 harness），扫描报告的"8 种模型及编排配置"按此理解核对。
- A9（Scale AI4Sci-Bench）按派工单只做存档与摘句，未截图；其数字已逐项与官方博客、榜单页核对。
- HN 帖的 1 条评论经 Algolia API 确认是提交者自贴链接，判定为"无实质讨论"。
- 仓库 stars/forks 以 2026-12-08 20:35 与 20:51（北京时间）两次读取为准；扫描报告的 54 stars 是更早时刻的旧值，不算扫描出错。
