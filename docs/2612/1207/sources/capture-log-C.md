# 1207 期 C 组（Vidu S3）抓取日志

时间一律为北京时间（UTC+8，本机时区即 UTC+8）。取证子代理：general-purpose-3。工具：`barking fetch / shot / heat`（`cargo run --release --manifest-path tools/barking/Cargo.toml -- …`）、`opencli browser`、curl（一次性请求）、WebSearch。

## 1. 批量存档（barking fetch）

| 北京时间 | 清单 | 结果 |
|---|---|---|
| 2026-12-08 20:35:12 | `sources/c-fetch-list.txt`（8 条） | ok 8 / blocked 0 / failed 0。产出 `c-arxiv-abs`、`c-arxiv-html-v2`、`c-arxiv-pdf-v2`（PDF，29.6 MB，52 页）、`c-github-repo`、`c-github-readme-raw`、`c-hf-model`、`c-hf-papers`、`c-hf-model-raw`，各带 `.html`/`.pdf`、`.headers`、`.txt`；日志 `sources/c-fetch-log.jsonl` |
| 2026-12-08 20:50:30 | `sources/c-fetch-list2.txt`（4 条） | ok 4。`c-github-license`（LICENSE 原文）、`c-vidu-stream-avatar`（前端渲染，txt 仅 22 行导航）、`c-vidu-api-avatar-quickstart`（SPA，仅导航）、`c-hf-model-tree`（HF API JSON，无 txt） |
| 2026-12-08 20:50:59 | `sources/c-fetch-list3.txt`（2 条） | ok 2。`c-vidu-api-avatar-intro`、`c-vidu-api-avatar-params`：HTTP 200 但正文为客户端渲染，txt 里只有导航，**未取得实时档分辨率信息** |
| 2026-12-08 20:52:32 | `sources/c-fetch-list4.txt`（5 条） | ok 5。`c-qq-news-onecard`、`c-emergent-news`、`c-neuralbrew-article`、`c-knowflowhub-news`、`c-iresearch-news`（GBK 解码） |

## 2. 一次性请求

| 北京时间 | URL | 工具 | 结果 |
|---|---|---|---|
| 2026-12-08 20:52 | `https://api.github.com/repos/shengshu-ai/Vidu-S3/issues?state=all&per_page=30` | curl `--max-time 60` | 成功，仅 1 条 issue（提问，无实测报告） |

## 3. 热度（barking heat）

| 北京时间 | 查询 | 结果 |
|---|---|---|
| 2026-12-08 20:36:23 | HN "Vidu S3"、HN "arxiv 2612.05429"（自 2026-12-01 起） | 命中 0 条 |
| 2026-12-08 20:36:23 | Reddit "Vidu S3"、Reddit "shengshu Vidu" | **失败**：`old.reddit.com/search.json` 被重定向到 `old.reddit.com/login/?reason=lor2`，返回登录页 HTML（两次），已记入 `sources/c-heat.json` 的 errors；未原地重试 |

## 4. 截图（opencli browser + barking shot）

说明：本机显示器 devicePixelRatio=2，但 `opencli browser screenshot --width/--height` 输出按 CSS 像素 1x 出图，因此按派工单做法在页面上设 `document.documentElement.style.zoom='2'` 再截 1400 px 宽，得到 2 倍像素比、约 700 CSS px 版式。GitHub 与 HF 页面在浏览器里默认深色，截图前把 `data-color-mode` / `dark` 类改成浅色；为让 README 的 5 列硬件表与 HF 的 5 列 Checkpoints 表在 700 CSS px 内完整显示，临时把内容容器宽度设为 640 CSS px（只改版式宽度，不改任何文字与数字）。浏览器翻译插件的悬浮图标一律裁掉。

| 北京时间 | 页面 / 动作 | 产出 |
|---|---|---|
| 20:36–20:37 | opencli `c-shot` 打开 https://arxiv.org/abs/2612.05429 ，zoom=2，全页截图 → `sources/c-tmp-arxiv-abs.png`（1400×3238） | `barking shot lines` 取锚点后 cropbox 出 `images/26-arxiv-versions.png`（[0,1980,1010,2190]）、`images/27-arxiv-abstract-clean.png`（[0,100,868,1800]）；`images/25-arxiv-abstract.png`（[0,100,1400,1800]）含右侧栏与翻译插件入口，**列为待删除** |
| 20:38–20:39 | `barking shot pdf` 渲 `c-arxiv-pdf-v2.pdf` 第 1、8、9 页（dpi 144，1224×1584） | cropbox 出 `images/28-paper-fig7-inference.png`（p8 [100,455,1130,800]）、`images/29-paper-multi-gpu.png`（p9 [100,340,1130,625]）、`images/31-paper-abstract-consumer.png`（p1 [100,505,1130,862]）；`images/30-paper-abstract.png`（p1 [100,505,1130,870]）底部切进下一张表的表头，**列为待删除** |
| 20:41–20:46 | opencli `c-gh` 打开 https://github.com/shengshu-ai/Vidu-S3 ，浅色＋zoom=2＋容器 640 CSS px | `images/32-readme-hardware-table.png`（Quick start 标题＋完整 5 列硬件表）、`images/33-readme-key-features.png`（Key Features 三条，含 "multiple consumer GPUs"）、`images/34-readme-model-specs.png`（Model specifications 两张表，含 Pro MoE 132.8B／Mini Dense 19.2B）、`images/30-github-repo-stars.png`（Watch 1／Fork 85／Star 614，已裁掉登录头像所在的导航行） |
| 20:43–20:45 | opencli `c-hf` 打开 https://huggingface.co/GensPI/Vidu-S3 ，浅色＋zoom=2＋容器 640 CSS px | `images/35-hf-access-checkpoints.png`（`barking shot stack` 竖向拼接：Weight access 段＋Checkpoints 全表；第一段在第二段中间结束，边界落在文字行之间） |
| 20:49 | opencli `c-hf` 打开 https://huggingface.co/papers/2612.05429 ，浅色＋zoom=2 | `images/36-hf-papers-upvotes.png`（标题、Published on Dec 3、Upvote 145；右侧"+133"点赞者计数被 1320 px 裁切边截断，已如实保留） |
| 20:54 | opencli `c-hf` 回到模型卡 Weight access 段重截 | `images/25-hf-weight-access.png`（完整两段） |

全部截图已逐张用 `ViewImage` 打开目视确认（26、27、28、29、30、31、32、33、34、35、36、25）。

## 5. 失败与异常

| 北京时间 | 尝试 | 结果 |
|---|---|---|
| 20:40、20:40 | `barking shot render https://github.com/shengshu-ai/Vidu-S3#quick-start gh-quickstart --width 700 --height 2200 --scale 2` | **失败两次**：headless Chrome 以 SIGTRAP 退出（crashpad 日志在临时目录 `barking-shot/26121207-c/gh-quickstart-chrome.log`）。按规则记失败并改用 opencli，未再重试 |
| 20:41 | `opencli browser c-shot open …`（漏写 `--session`） | 命令语法错误（unknown command），改正后成功；非来源失败 |
| 20:45 | `opencli browser --session c-doc` 打开 https://platform.vidu.com/vidu-stream/doc/s3-avatar/realtime/introduction | 页面可打开（`document.body.innerText` 为空，正文在客户端渲染），`extract` 取到 2726 字符正文；全文检索 1080／768／720／2K／fps 未见实时档分辨率。**"官网实时档 768p"这一说法未找到一手来源** |
| 20:47 | opencli 页面元素对齐时一次 eval 报 "Hook operation cancelled" | 重跑一次即成功 |
| 20:36–20:56 | Reddit 搜索 | 见第 3 节，登录墙，未取得 |

## 6. 检索（WebSearch）

| 北京时间 | 查询 | 用途 |
|---|---|---|
| 20:53 | "Vidu S3 实时 1080p 消费级显卡 开源 部署 8卡" | 找中文报道与夸大说法实例 |
| 20:53 | "\"Vidu S3\" open source real-time 1080p consumer GPU requirements tested" | 找英文报道与第三方实测 |

## 7. 浏览器状态

取证期间用 `opencli browser chrome call windows.create` 单独开过一个 1400 px 宽的窗口（id 1630769354）供截图用，**已在收尾时用 `windows.remove` 关闭**；四个 opencli 会话（`c-shot`、`c-gh`、`c-hf`、`c-doc`）已 `close` 释放标签页租约。未登录任何账号、未发帖、未点赞；GitHub 与 HF 截图里的登录头像行已裁掉。
