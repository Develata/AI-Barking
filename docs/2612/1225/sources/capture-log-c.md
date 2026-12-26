# 1225 期取证抓取记录（C 组：速览）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证由主执行方（Qoder / MiniMax 家族）直接完成，未派子代理。
- **工具**：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch|heat|digest`；公开页直接抓取，未登录、未用 Cookie、未绕过任何质询或付费墙，未运行会读取本机浏览器 Cookie 的工具。存档前未保留任何抓取者昵称、头像或身份参数。
- **机器日志**：`c-list.tsv`–`c-list9.tsv`（9 份清单）、`c-fetch-log.jsonl`（47 条：45 条 result ok、2 条 blocked、0 条 failed，全部 HTTP 200）、`c-heat.json`（HN 19 组、Reddit 0 组、0 个请求失败）、`c-digest.md`（38 份文本 / 19 组关键词 / 606 行命中 / 26,938 B）。
- **超 1 MB**：三件超 1 MiB，按 1224 惯例不入 Git、走 OpenList——`c-multiverse-html.html` 2,689,042 B、`c-aliyun-new-models.html` 1,493,948 B、`c-nii-llmjp-live.pdf` 1,209,735 B。对应派生文本均未超：`c-multiverse-html.txt` 317,257 B / 6,092 行、`c-aliyun-new-models.txt` 496,870 B / 8,145 行、`c-nii-llmjp-live.txt` 20,783 B / 273 行。`c-*` 共 139 个文件，本组目录合计约 76 MB（含 A、B 两组）。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `c-tc260-notice` | https://www.tc260.org.cn/tc260/tzgg/202612/04ae3d2f4f764f3db3b5380b6ddd810f.shtml | 2026-12-27 02:34:16 | 200 | 31,019 | 3,655 B / 76 行 | ok；C2 一手来源，页面发布时间 2026-12-25；四份附件 PDF 未下载 |
| `c-aliyun-happyshrimp` | https://help.aliyun.com/zh/model-studio/happyshrimp-2-0 | 02:34:16 | 200 | 49,441 | 7,131 B / 173 行 | ok；C5 一手来源，“更新时间”字段为空 |
| `c-aliyun-new-models` | https://help.aliyun.com/en/model-studio/newly-released-models | 02:34:16 | 200 | 1,493,948 | 496,870 B / 8,145 行 | ok；C5 上线日 2026-12-25；HTML 超 1 MiB |
| `c-fmprc-1225` | https://www.fmprc.gov.cn/mfa_eng/xw/fyrbt/202612/t20261225_12086533.html | 02:34:16 | 200 | 29,048 | 12,785 B / 226 行 | ok；C7 外交部逐字稿，页面署 `Updated: December 25, 2026 18:32` |
| `c-startlux-license` | https://raw.githubusercontent.com/StartLuxLabs/StartLux-Prism/main/LICENSE.md | 02:34:17 | 200 | 7,753 | 7,753 B / 65 行 | ok；C3 一手来源，raw 文本无 HTML 包装 |
| `c-ling33-hf` | https://huggingface.co/inclusionAI/Ling-3.3-flash | 02:34:18 | 200 | 308,871 | 12,137 B / 435 行 | ok；C1 模型卡与 HF 页 |
| `c-dspine-hf` | https://huggingface.co/tencent/Qwen4-35B-A3B-DSpine2-b8 | 02:34:18 | 200 | 158,278 | 7,242 B / 389 行 | ok；C6 模型卡 |
| `c-multiverse-arxiv` | https://arxiv.org/abs/2611.37957 | 02:34:19 | 200 | 47,394 | 10,192 B / 235 行 | ok；C9 摘要页，提交日 27 Nov 2026 |
| `c-govinfo-s6088` | https://www.govinfo.gov/app/details/BILLS-119s6088enr | 02:34:19 | 200 | 44,332 | 6,698 B / 345 行 | ok；C7 一手来源；`Summary`/`Actions` 两节为 `Loading...` |
| `c-nii-llmjp-live` | https://www.nii.ac.jp/news/upload/nii_newsrelease_20261225-2.pdf | 02:34:29 | 200 | 1,209,735 | 20,783 B / 273 行 | ok；C4 一手来源，PDF 已转文本；PDF 超 1 MiB |
| `c-zhidx-ling33` | https://www.163.com/dy/article/LF3MO0BS051180F7.html | 02:36:16 | 200 | 197,676 | 41,866 B / 1,235 行 | ok；智东西（L5），C1 媒体口径 |
| `c-hf-api-dspine` | https://huggingface.co/api/models/tencent/Qwen4-35B-A3B-DSpine2-b8 | 02:36:17 | 200 | 1,872 | JSON，无 txt | ok；`lastModified 2026-12-25T16:24:25Z`、`downloads 9503`、`safetensors.total 561003636` |
| `c-hf-api-ling33` | https://huggingface.co/api/models/inclusionAI/Ling-3.3-flash | 02:36:18 | 200 | 34,947 | JSON，无 txt | ok；`lastModified 2026-12-25T16:51:22Z`、`safetensors.total 564465283888`、`license mit` |
| `c-aa-changelog` | https://artificialanalysis.ai/changelog | 02:36:18 | 200 | 267,190 | 12,833 B / 486 行 | ok；C1 的 AA 更新日志 12-25 条目 |
| `c-sglang-cookbook` | https://docs.sglang.io/cookbook/autoregressive/InclusionAI/Ling-3.3-flash | 02:36:18 | 200 | 681,469 | 441,913 B / 645 行 | ok；C1-① 的 564B 口径 |
| `c-aa-ling33` | https://artificialanalysis.ai/models/ling-3-3-flash | 02:36:18 | 200 | 785,701 | 16,710 B / 574 行 | ok；C1 的 AA 评测页；页面内嵌 29 款模型数据用于核“开源第二” |
| `c-xjb-ling33` | https://finance.eastmoney.com/a/202612263964925123.html | 02:36:19 | 200 | 66,185 | 12,569 B / 322 行 | ok；新京报贝壳财经（记者罗亦丹，12-26 13:07），L5 |
| `c-ithome-ling33` | https://i.ifeng.com/c/8zAhC0zotZf | 02:36:20 | 200 | 208,454 | 3,121 B / 83 行 | ok；IT之家原文经凤凰网大风号转载（2026-12-26 15:20:20），L5；ithome.com 原址未找到（搜索页 404） |
| `c-ling-studio` | https://ling.studio/ | 02:36:21 | 200 | 254,227 | 1,442 B / 135 行 | ok 但**误抓**：该域名是墨尔本／布里斯班／悉尼建筑事务所，非蚂蚁 Ling Studio。正文不用 |
| `c-aihot-ling33` | https://aihot.virxact.com/items/xb8s60xins2my1se0athzpy13 | 02:36:37 | 200 | 55,212 | 4,219 B / 104 行 | ok；聚合站（L5），仅作线索 |
| `c-mitnc-license` | https://raw.githubusercontent.com/the-shop/mitnc/main/LICENSE | 02:40:49 | 200 | 7,919 | 7,919 B / 119 行 | ok；main 现为 MITNC-1.1 |
| `c-multiverse-project` | https://multiverse-benchmark.com | 02:40:49 | 200 | 4,871 | 569 B / 9 行 | ok；C9 项目页 |
| `c-ling33-readme` | https://huggingface.co/inclusionAI/Ling-3.3-flash/raw/main/README.md | 02:40:49 | 200 | 10,536 | 10,536 B / 245 行 | ok；C1 README 原文，用于核基准数字 |
| `c-llmjp-live-hf` | https://huggingface.co/llm-jp/llm-jp-live-v1 | 02:40:50 | 200 | 172,644 | 13,045 B / 379 行 | ok；C4 模型卡与使用条款 |
| `c-startlux-repo` | https://github.com/StartLuxLabs/StartLux-Prism | 02:40:51 | 200 | 343,970 | 27,669 B / 824 行 | ok；C3 README 许可段 |
| `c-ithome-musk` | https://www.ithome.com/1/047/767.htm | 02:40:51 | 200 | 24,441 | 5,723 B / 146 行 | ok；C8 转述（L4/L5），无推文 ID |
| `c-aihot-musk` | https://aihot.news/items/mievj7sqbvom6vdgs8zd7j4s2 | 02:40:52 | 200 | 53,450 | 3,671 B / 89 行 | ok；聚合站（L5），仅作线索 |
| `c-aa-music` | https://artificialanalysis.ai/music | 02:40:53 | 200 | 209,915 | 3,771 B / 222 行 | ok；C10 原始榜单页（L3）；页面内嵌 Migu 条目数据 |
| `c-multiverse-html` | https://arxiv.org/html/2611.37957v1 | 02:41:22 | 200 | 2,689,042 | 317,257 B / 6,092 行 | ok；C9 全文；HTML 超 1 MiB |
| `c-mitnc-license-10` | https://raw.githubusercontent.com/the-shop/mitnc/8dea197056e8/versions/MITNC-1.0/LICENSE | 02:41:59 | 200 | 5,168 | 5,168 B / 88 行 | ok；C3-① 冻结版 MITNC-1.0；按第 2 条做空白归一后 SHA-256 与 StartLux 声明一致 |
| `c-mitnc-readme` | https://raw.githubusercontent.com/the-shop/mitnc/main/README.md | 02:41:59 | 200 | 9,815 | 9,815 B / 99 行 | ok；C3-① “Source-available, not OSI Open Source” 出处 |
| `c-jrj-startlux` | https://finance.jrj.com.cn/2026/12/26161259667866.shtml | 02:43:57 | 200 | 28,990 | 7,503 B / 162 行 | ok；金融界（L5），C3 “开源”说法样本 |
| `c-sina-anthropic` | https://k.sina.cn/article_1055710674_3eecddd200101qzt4.html | 02:43:57 | 200 | 44,682 | 7,133 B / 92 行 | ok；新浪（L5），C3 反向口径样本 |
| `c-sina-migu` | https://finance.sina.com.cn/wm/2026-12-26/doc-inkfnrfz6300356.shtml | 02:43:57 | 200 | 114,162 | 24,439 B / 429 行 | ok 但**误抓**：页面是无关文章《2027年脱困迷局：我们的新大陆在哪里？》。正文不用 |
| `c-eastmoney-anthropic` | https://finance.eastmoney.com/a/202612263965140185.html | 02:43:59 | 200 | 67,995 | 12,552 B / 328 行 | ok；东方财富（L5），C3 “开源”说法样本 |
| `c-d1ev-musk` | https://www.d1ev.com/newsflash/320348 | 02:44:00 | 200 | 53,795 | 4,938 B / 195 行 | ok；第一电动快讯，页脚自述“以上内容由AI创作”，L5 |
| `c-migu-163` | https://m.163.com/dy/article/LF3TD1AQ051492T3.html | 02:47:08 | 200 | 67,333 | 8,113 B / 194 行 | ok；红星新闻（记者彭祥萍，2026-12-26 21:35）网易号转载，C10 媒体原文 |
| `c-antling-tweet` | https://twitter.com/AntLingAGI/status/2136548667024883920 | 02:47:11 | 200 | 17,150 | 无 txt | **blocked**：正文过短（1 个非空白字符），X 页面为 JS 空壳、无 og 元数据，未绕过。推文 ID 已记录 |
| `c-gh-startlux-repo` | https://api.github.com/repos/StartLuxLabs/StartLux-Prism | 02:51:41 | 200 | 7,661 | JSON，无 txt | ok；`license.spdx_id NOASSERTION`、`stargazers_count 503`、`pushed_at 2026-12-24T09:46:43Z` |
| `c-gh-startlux-commits` | https://api.github.com/repos/StartLuxLabs/StartLux-Prism/commits?per_page=100 | 02:51:42 | 200 | 133,372 | JSON，无 txt | ok；31 条提交，12-24 仅三次许可/README 提交，上一次代码提交 10-27 |
| `c-gh-mitnc-tree` | https://api.github.com/repos/the-shop/mitnc/git/trees/8dea197056e8?recursive=1 | 02:51:42 | 200 | 1,549 | JSON，无 txt | ok；确认 `versions/MITNC-1.0/LICENSE` 5,168 B 与根 `LICENSE` 7,919 B |
| `c-gh-mitnc-commits` | https://api.github.com/repos/the-shop/mitnc/commits?per_page=100 | 02:51:42 | 200 | 6,936 | JSON，无 txt | ok；3 条提交，1.0 首发 2026-12-19T13:24:35Z、1.1 与冻结 2026-12-24T14:21:39Z |
| `c-gh-mitnc-repo` | https://api.github.com/repos/the-shop/mitnc | 02:52:03 | 200 | 6,677 | JSON，无 txt | ok；`stargazers_count 25122`、`forks_count 716`、`license.spdx_id NOASSERTION` |
| `c-cls-grok36t` | https://finance.sina.cn/2026-12-26/detail-inkfmcer6132541.d.html | 02:53:19 | 200 | 29,528 | 1,633 B / 42 行 | ok；格隆汇（新浪财经，12.26 01:16），C8 转述 |
| `c-toutiao-grok36t` | https://m.toutiao.com/article/7723507926387802624/ | 02:53:19 | 200 | 72,914 | 无 txt | **blocked**：正文过短（0 个非空白字符），JS 渲染，未绕过 |
| `c-chaincatcher-grok36t` | https://www.chaincatcher.com/article/2315511 | 02:53:20 | 200 | 80,899 | 3,955 B / 243 行 | ok；ChainCatcher 快讯，C8 转述（L5） |
| `c-aa-music-vocals` | https://artificialanalysis.ai/music/leaderboard/vocals | 02:53:21 | 200 | 209,915 | 3,771 B / 222 行 | ok；与 `c-aa-music` 字节完全相同（该路径跳回 `/music`），无分流派数据 |

清单对应关系：`c-list.tsv`（10 条）、`c-list2.tsv`（10 条）、`c-list3.tsv`（9 条）、`c-list4.tsv`（2 条）、`c-list5.tsv`（5 条）、`c-list6.tsv`（2 条）、`c-list7.tsv`（4 条）、`c-list8.tsv`（1 条）、`c-list9.tsv`（4 条），合计 47 条，与 `c-fetch-log.jsonl` 一致。

## 二、热度（`barking heat`）

取得时刻 2026-12-27T02:46:33+08:00；HN 搜索自 2026-12-20T02:46:33+08:00 起；HN 19 组、Reddit 0 组、0 个请求失败，写入 `c-heat.json`。

| 查询 | 结果 | 备注 |
|---|---|---|
| HN `Ling-3.3-flash` | 2 条：`AntLing Ling-3.3-Flash`（6 分 2 评，12-26 22:07，链接指向 X 推文 2136548667024883920）、`Ling-3.3-Flash`（5 分 0 评，12-26 13:28，链接指向 AA 模型页） | 命中即 C1；推文本身抓不到（见 `c-antling-tweet`） |
| HN `Ling 3.3 Flash` | 同上 2 条 | 与上一组重复 |
| HN `Ant Ling flash` | 2 条，含 1 条无关（`Show HN: Freehands`，19 分 13 评，12-23 11:00） | 近似词噪声 |
| HN `TC260` | 0 条 | C2 无同口径热度 |
| HN `AI content labeling China` | 0 条 | C2 无同口径热度 |
| HN `StartLux-Prism` | 0 条 | C3 仓库本身无 HN 热度 |
| HN `MITNC` | 7 条：最高 `7,500 GitHub repos adopted MITNC in 48 hours`（153 分 105 评，12-21 13:59）、`Mitnc has 24k GitHub stars and over 80 adopters`（2 分 0 评，12-26 09:30），其余 5 条为无关近似词 | C3 的热度在 MITNC 协议而非 StartLux-Prism；采用仓库数三组口径互相矛盾，不采用 |
| HN `LLM-jp-Live` | 0 条 | C4 无同口径热度 |
| HN `HappyShrimp` | 0 条 | C5 无同口径热度 |
| HN `DSpine2` | 0 条 | C6 无同口径热度 |
| HN `speculative decoding draft model` | 0 条 | C6 无同口径热度 |
| HN `Export Controls Modernization Act` | 0 条 | C7 无同口径热度 |
| HN `S. 6088` | 1 条，无关（`Watchdog asked to probe the integrity of U.S. statistics under Trump`，8 分 1 评，12-24 13:48） | 编号近似词噪声 |
| HN `SpaceX GB300 Grok` | 0 条 | C8 无同口径热度 |
| HN `Musk 220000 GB300` | 0 条 | C8 无同口径热度 |
| HN `MultiVerse benchmark` | 0 条 | C9 无同口径热度 |
| HN `multiverse-benchmark` | 0 条 | C9 无同口径热度 |
| HN `Migu Music` | 0 条 | C10 无同口径热度 |
| HN `Artificial Analysis music leaderboard` | 0 条 | C10 无同口径热度 |

结论：C1 有 HN 命中（两条，6 分与 5 分，量级很小）；C3 的热度集中在 MITNC 协议（最高一条 153 分 105 评）；C2、C4–C10 在 HN 均无同口径热度，Reddit 本轮未查（无查询项），热度证据只有官方发布页与中文媒体转载。`evidence-c.md` 各条不写“社区热议”。

## 三、截图

本组不截图（派工单第 28 条：C 组只需存档与摘句）。

## 四、派生文件

- `c-digest.md`：`barking digest docs/2612/1225 c … --brief` 生成的全文索引，2026-12-27 02:53 刷新，38 份文本 / 19 组关键词 / 606 行命中 / 26,938 B。
- `c-heat.json`：HN 19 组查询结果与 errors。
- `c-fetch-log.jsonl`：47 条抓取记录，含 `time_bj`、`url`、`final_url`、`status`、`content_type`、`bytes`、`sha256`、`outputs`、`result`、`reason`。
- `c-list.tsv`–`c-list9.tsv`：存档清单（`名字<TAB>url`，名字不带组前缀）。
- 无文字层、无截图、无 PDF 转图。

## 五、失败与未完成

- `c-antling-tweet`：`blocked`，X 页面 JS 空壳，未绕过。官方推文 ID `2136548667024883920` 已记录，正文与 `created_at` 未取得。
- `c-toutiao-grok36t`：`blocked`，JS 渲染，未绕过。该文含一句马斯克英文原话的转引，未能存档。
- `https://www.congress.gov/bill/119th-congress/senate-bill/6088/all-actions`：HTTP 403，未绕过。众议院 331 比 0 因此无法核实。
- GovInfo 页面 `Summary` 与 `Actions` 两节为脚本渲染的 `Loading...`，未取到；页面内检索 `331`、`Passed House`、`Roll Call`、`became law`、`Public Law 119` 全部 0 命中。
- `https://www.ithome.com/search/?q=Ling-3.3-flash`：HTTP 404，IT之家 Ling 原文只找到凤凰网大风号转载。
- 两件误抓存档：`c-ling-studio.*`（建筑事务所）、`c-sina-migu.*`（无关文章）。文件保留，未删除。
- 未取得的核查：蚂蚁 Ling Studio 官方页与 Ling-3.3-flash 官方定价页；StartLux 官方“国内首家”表态原文；咪咕官方模型页与清华盲测原始评测页；InfoQ 关于“全球开源第二为发布时口径”的说明；C8 原帖 ID；C2 四份附件 PDF 正文；C4 新闻稿图 2、图 3 的逐柱数值（PDF 转文本后排版错乱）。
- Reddit 热度本轮未查（未给查询项）。
