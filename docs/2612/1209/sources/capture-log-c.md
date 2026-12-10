# C 组抓取与截图日志（1209 期：DeepMind AlphaFold Kinome）

> 记录时间均为北京时间（UTC+8）。

## 网页与文档抓取记录

| 时间（UTC+8） | 名称 | URL | 工具 | 结果 | 存档路径 / 备注 |
|---|---|---|---|---|---|
| 2026-12-11 01:59:21 | deepmind-blog | https://deepmind.google/blog/alphafold-kinome-mapping-the-internal-wiring-of-the-cell/ | `barking fetch` | HTTP 200 ok（165,524 B，744 行） | `sources/c-deepmind-blog.{html,headers,txt}`；JSON-LD `datePublished`: `2026-12-10T14:00:00+00:00`（北京时间 `12-10 22:00:00`） |
| 2026-12-11 01:59:24 | heat-hn | HN Algolia API (`AlphaFold Kinome`) | `barking heat` | ok（命中 1 条：50838361，171 分 / 20 评） | `sources/c-heat.json` |
| 2026-12-11 01:59:24 | heat-reddit | Reddit search (`AlphaFold Kinome`) | `barking heat` | 失败（被重定向至 `old.reddit.com/login/`，返回 HTML 非 JSON） | 已改用 `opencli reddit read` 补抓 |
| 2026-12-11 01:59:46 | preprint | https://storage.googleapis.com/deepmind-media/DeepMind.com/Blog/alphafold-kinome-mapping-the-internal-wiring-of-the-cell/Structure-based%20prediction%20of%20kinase%20signalling%20across%20evolution.pdf | `barking fetch` | HTTP 200 ok（2,798,368 B，28 页，2,281 行） | `sources/c-preprint.{pdf,headers,txt}`（PDF 仅存本地不入库，`.txt` 约 214 KB） |
| 2026-12-11 01:59:46 | af-ebi | https://alphafold.ebi.ac.uk/ | `barking fetch` | HTTP 200 ok（144,545 B，231 行） | `sources/c-af-ebi.{html,headers,txt}`；含 What's new 与 CC BY-NC 4.0 许可声明 |
| 2026-12-11 01:59:46 | antigravity-science | https://antigravity.google/use-cases/science/ | `barking fetch` | HTTP 200 ok（201,313 B，281 行） | `sources/c-antigravity-science.{html,headers,txt}` |
| 2026-12-11 01:59:46 | hn-50838361 | https://news.ycombinator.com/item?id=50838361 | `barking fetch` | HTTP 200 ok（35,185 B，170 行） | `sources/c-hn-50838361.{html,headers,txt}` |
| 2026-12-11 02:00:16 | embl-news | https://www.embl.org/news/science-technology/alphafold-database-to-integrate-kinase-data/ | `barking fetch` | HTTP 200 ok（61,420 B，159 行） | `sources/c-embl-news.{html,headers,txt}`；`datePublished`: `2026-12-10T14:00:31+00:00`（北京时间 `12-10 22:00:31`） |
| 2026-12-11 02:00:38 | science-skills-gh | https://github.com/google-deepmind/science-skills | `barking fetch` | HTTP 200 ok（240,842 B，460 行） | `sources/c-science-skills-gh.{html,headers,txt}`；确认 Apache-2.0 / CC-BY-4.0 许可 |
| 2026-12-11 02:00:38 | af-ebi-download | https://alphafold.ebi.ac.uk/download | `barking fetch` | HTTP 200 ok（93,005 B，201 行） | `sources/c-af-ebi-download.{html,headers,txt}`；含 CC BY-NC 4.0 与非临床免责声明 |
| 2026-12-11 02:00:38 | af-ebi-faq | https://alphafold.ebi.ac.uk/faq | `barking fetch` | HTTP 200 ok（79,875 B，111 行） | `sources/c-af-ebi-faq.{html,headers,txt}` |
| 2026-12-11 02:01:31 | media-uniteai | https://www.unite.ai/alphafold-kinome-predicts-kinase-substrate-links-in-six-species/ | `barking fetch` | HTTP 200 ok（585,670 B，482 行） | `sources/c-media-uniteai.{html,headers,txt}` |
| 2026-12-11 02:01:31 | media-thedefiant | https://thedefiant.io/frontier/ai/deepmind-releases-alphafold-kinome-signaling-predictions | `barking fetch` | HTTP 403 blocked | Cloudflare/防爬拦截，未生成 `.txt`，已有其余 3 篇代表性媒体报道故未硬绕 |
| 2026-12-11 02:01:31 | media-newmobilelife | https://www.newmobilelife.com/2026/12/11/alphafold-kinome/ | `barking fetch` | HTTP 200 ok（178,668 B，167 行） | `sources/c-media-newmobilelife.{html,headers,txt}` |
| 2026-12-11 02:01:31 | media-mlq | https://mlq.ai/news/google-deepmind-introduces-alphafold-kinome-to-map-cellular-kinase-signaling-networks/ | `barking fetch` | HTTP 200 ok（85,717 B，156 行） | `sources/c-media-mlq.{html,headers,txt}` |
| 2026-12-11 02:02 | reddit-singularity (curl) | https://www.reddit.com/r/singularity/comments/1yhk1dd/google_deepmind_launches_alphafold_kinome_an_ai.json | `curl` | blocked（Reddit 网络策略拦截） | 生成的拦截页 `sources/c-reddit-singularity.json` 已列待删除 |
| 2026-12-11 02:02 | reddit-accelerate (curl) | https://www.reddit.com/r/accelerate/comments/1yhmeuz/alphafold_kinome_mapping_the_internal_wiring_of.json | `curl` | blocked（Reddit 网络策略拦截） | 生成的拦截页 `sources/c-reddit-accelerate.json` 已列待删除 |
| 2026-12-11 02:02 | reddit-singularity-opencli | https://www.reddit.com/r/singularity/comments/1yhk1dd/google_deepmind_launches_alphafold_kinome_an_ai/ | `opencli reddit read` | ok（401 分，25 条含主帖） | `sources/c-reddit-singularity-opencli.json` |
| 2026-12-11 02:02 | reddit-accelerate-opencli | https://www.reddit.com/r/accelerate/comments/1yhmeuz/alphafold_kinome_mapping_the_internal_wiring_of/ | `opencli reddit read` | ok（55 分，8 条含主帖） | `sources/c-reddit-accelerate-opencli.json` |
| 2026-12-11 02:02 | x-search | X 搜索 `AlphaFold Kinome` | `opencli twitter search` | ok（10 条，含 `@GoogleDeepMind`、`@demishassabis`、`@pushmeet` 等） | `sources/c-x-search.json` |
| 2026-12-11 02:03 | x-zh-search | X 搜索 `AlphaFold Kinome 癌症 OR 破解 OR 发现 OR 1.5亿` | `opencli twitter search` | ok（8 条，含 `@piazzzzzz` 中文帖） | `sources/c-x-zh-search.json` |

## 当场截图记录（C 组区间 25–36，共 5 张，均为官方图表）

所有截图均由 `barking shot pdf --dpi 160`（宽 1360 px ≤ 1400 px，浅色白底）裁切生成，并已通过 `barking sheet` 联系表目视核对清晰、完整、无遮挡。详细像素框与文字层见 `sources/c-shots-log.jsonl` 与 `sources/text-layer/`。

| 文件名 | 类别 | 来源页 | 尺寸 | 内容说明 |
|---|---|---|---|---|
| `images/25-preprint-table1-benchmark.png` | 官方图表 | 预印本 p. 12 Table 1 | 1360×503 px | 人类测试集（n=617, K=372）完整基准对比表：AFK vs KolossuS / DARKIN / AF3-Pairformer / AF3-iPAE / PSSM，含 MTKR=12.0、ATKR=56.40、Accuracy@10=47.00% 及完整脚注 |
| `images/26-preprint-fig1-human-recovery.png` | 官方图表 | 预印本 p. 2 Fig. 1 | 1360×1360 px | Fig. 1 完整面板（a–f）与图注：人类 Ser/Thr 激酶组恢复（MTKR 柱状图、8 大激酶组、38 家族及远端对接案例） |
| `images/27-preprint-fig2-trust-tiers.png` | 官方图表 | 预印本 p. 5 Fig. 2 | 1360×1185 px | Fig. 2 完整面板（a–e）与图注：架构、消融、ETD@10 五档信任分（MTKR 51→5）与 PINK1 单成员激酶边界示意 |
| `images/28-preprint-table2-six-species.png` | 官方图表 | 预印本 p. 17 Table 2 | 1360×460 px | 六物种 AFDB 发布汇总表：548,045 位点、1,303 激酶、154,683,151 项预测及各物种 ETD@10 分档阈值 |
| `images/29-preprint-fig3-yeast-ark1.png` | 官方图表 | 预印本 p. 7 Fig. 3 | 1360×1385 px | Fig. 3 完整面板（a–g）与图注：裂殖酵母零样本迁移（MTKR=4 vs 17）、候选池降采样对照（d：人类预期 4.3）及活酵母 Ark1 抑制时间序列与 16 个验证位点 |

- 失败截图尝试：`barking shot page "https://platform.twitter.com/embed/Tweet.html?id=2131052223035810213" x-demis` 返回空白（0 词，临时目录内未输出到 `images/`），已由 `sources/c-x-search.json` 保留逐字原文。
