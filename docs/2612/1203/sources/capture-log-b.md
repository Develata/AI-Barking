# B 组抓取与截图日志（1203 期，Mistral Crash Dynamics / Crashtral）

执行：Sonnet 5.5（`claude-sonnet-5-5`）。时间为北京时间（UTC+8）。工具：`barking fetch|shot|heat`、`opencli browser`、`curl`、Exa 搜索（仅用于发现链接与读片段）、WebSearch。所有抓取按 `fetch-log` 自动记入 `b-fetch-log.jsonl`，截图动作记入 `b-shots-log.jsonl`，热度记入 `b2-heat.json`（`b-heat.json` 是第一次误用查询式调用的空结果，待删）。

## 1. 网页、PDF 与 API 抓取

| 时间 | 前缀 | URL | 工具 | 结果 | 备注 |
|---|---|---|---|---|---|
| 00:48:12 | `b-blog` | https://mistral.ai/news/mistral-crash-dynamics | `barking fetch` | 200 ok | 官方博客，HTML 387 KB，TXT 596 行；页面元数据 `datePublished` 为占位符“[launch date]”，博客未给发布时刻 |
| 00:48:10 | `b-wsj` | https://www.wsj.com/tech/ai/mistral-targets-automotive-sector-with-new-ai-crash-prediction-model-aebf3d84 | `barking fetch` | 401 blocked | 付费墙，未绕过；改用二手转载的标题/导语 |
| 00:48:24 | `b-paper-abs` | https://arxiv.org/abs/2612.04257 | `barking fetch` | 200 ok | v1 提交 2026-12-02 18:02:05 UTC；368 位作者 |
| 00:48:36 | `b-paper-pdf` | https://arxiv.org/pdf/2612.04257 | `barking fetch` | 200 ok | PDF 25.5 MB（只存本地，不入库）；TXT 283 KB（pdftotext，约 63 页） |
| 01:00:33 | `b-paper-html` | https://arxiv.org/html/2612.04257v1 | `barking fetch` | 200 ok | TXT 206 KB；用于核对 “108” 不在论文文字中 |
| 00:48:24 | `b-hf` | https://huggingface.co/mistralai | `barking fetch` | 200 ok | 已列论文页，未见 Crashtral 模型仓库（12-05 00:48） |
| 00:48:25 | `b-nvidia` | https://mistral.ai/news/mistral-nvidia-ai-for-industrial-engineering | `barking fetch` | 200 ok | 官方博客链到的 NVIDIA 合作页（未用于说法） |
| 00:50:35 | `b-reuters-cna` | https://www.channelnewsasia.com/business/mistral-unveils-new-ai-model-car-crash-simulation-6602671 | `barking fetch` | 200 ok | 路透稿（CNA 转载，含“Corrects … Tata Consultancy Services from Tata Motors”）；TXT 2152 行含大量导航 |
| 00:50:35 | `b-semafor` | https://www.semafor.com/article/12/03/2026/mistrals-latest-ai-model-tackles-physics-instead-of-language | `barking fetch` | 200 ok | Semafor，12-03 |
| 00:50:39 | `b-siliconangle` | https://siliconangle.com/2026/12/03/mistral-introduces-crashtral-to-bring-physics-ai-simulations-to-automotive-engineering/ | `barking fetch` | 200 ok | 12-03 09:00 EST |
| 00:50:34 | `b-techrepublic` | https://www.techrepublic.com/article/mistrals-crashtral-ai-aims-to-speed-up-frontal-crash-simulations/ | `barking fetch` | 403 blocked | Cloudflare 质询；只用搜索片段，未存档，证据表未引 |
| 00:50:37 | `b-marktechpost` | https://www.marktechpost.com/2026/12/04/mistral-crashtral-crash-simulation-foundation-model/ | `barking fetch` | 403 blocked | Cloudflare 质询；只有搜索片段，未存档，证据表未引 |
| 00:50:39 | `b-koreaherald` | https://www.koreaherald.com/article/10958013 | `barking fetch` | 200 ok | 高管访谈，含 “licensing terms … will also be disclosed”、“Whether that project is connected to Crashtral remains undisclosed” |
| 00:50:35 | `b-ithome` | https://www.ithome.com/1/036/904.htm | `barking fetch` | 200 ok | IT之家 12-04 14:04:56 |
| 00:50:35 | `b-sina-cj` | https://cj.sina.com.cn/articles/view/9100016833/21e673cc107201p7t6 | `barking fetch` | 200 ok | 新浪财经看点 12-04 14:24 |
| 00:50:37 | `b-technews-tw` | https://technews.tw/2026/12/04/mistral-targets-automotive-sector-with-new-ai-crash-prediction-model/ | `barking fetch` | 200 ok | TechNews 12-04 11:05 |
| 00:50:35 | `b-cjcn` | https://www.cjcn.com.cn/news/show-499775.html | `barking fetch` | 200 ok | 财经中国 12-04 14:56:07 |
| 00:58:31 | `b-beloud` | https://www.beloud.com/news/150688628 | `barking fetch` | 200 ok | 聚合站，转 WSJ 标题，含自动摘要 |
| 00:58:32 | `b-wsj-alphathinker` | https://alphathinker.app/news-pulse/wsj-technology/mistral-targets-automotive-sector-with-new-ai-crash-prediction-model | `barking fetch` | 200 ok | WSJ RSS 的标题与导语转载（L5，仅作线索） |
| 00:58:30 | `b-wsj-magzter` | https://www.magzter.com/stories/newspaper/The-Wall-Street-Journal/MISTRAL-COURTS-THE-AUTO-SECTOR-WITH-AI-CRASHPREDICTION-MODEL | `barking fetch` | 403 blocked | 未存档；纸质版标题与导语多一句仅见搜索片段 |
| 00:58:30 | `b-qz` | https://qz.com/mistral-crashtral-physics-ai-car-crash-simulation-120326 | `barking fetch` | 403 blocked | Cloudflare 质询；未存档 |
| 00:58:34 | `b-thedecoder` | https://the-decoder.com/mistral-ai-applies-language-model-architecture-to-vehicle-crash-physics/ | `barking fetch` | 200 ok | 12-03 |
| 00:58:36 | `b-trending` | https://www.trendingtopics.eu/mistral-crashtral-emmi-ai-crash-test/ | `barking fetch` | 200 ok | 12-03 |
| 01:04:22 | `b-bmw` | https://www.bmwgroup.com/en/news/general/2026/AI-in-crash-simulations.html | `barking fetch` | 60 秒超时 failed | 失败一次，换来源不重试 |
| 01:04:31 | `b-bmw-press` | https://www.press.bmwgroup.com/new-zealand/article/detail/T0458294EN/bmw-group-and-mistral-ai-advance-ai-in-crash-simulation | `barking fetch` | 200 ok | BMW 与 Mistral 2026 年 5 月碰撞仿真合作公告 |
| 00:5x | `b-fx-mistral-x.json` | https://api.fxtwitter.com/status/2128490064321679480 | `curl --max-time 60` | 200 | Mistral 官方 X 帖公开 JSON（作者为 Mistral 官方账号；无抓取者信息）；`created_timestamp` 1796306551 = 2026-12-03 22:02:31；采样时 3,473 赞、405 转、182 回复、396,253 浏览 |
| 00:5x | （未存档，仅记录） | https://www.youtube.com/oembed?url=https://www.youtube.com/watch?v=mx3PYbXOKj8&format=json | `curl --max-time 30` | 200 | 标题“Introducing Mistral Crash Dynamics”，频道 Mistral（@MistralAIOfficial） |
| 00:49:28 | `b2-heat.json`、`b2-hn-50745806.json` | HN item 50745806 + 搜索“Crashtral”“Mistral Crash Dynamics” | `barking heat` | 部分失败 | HN 命中 3 条（主帖 169 分/16 评论，22:02 发；arXiv 链接帖 3 分/0 评论；Mistral X 帖链接 12-04 19:24 发，1 分/1 评论）；Reddit JSON 通道被登录页挡住（errors 已记）。`b-heat.json` 为第一次调用（只传了 `--hn` URL，0 命中）留下的空文件 |
| 01:03 | `b-reddit-singularity.txt`、`b-reddit-mistralai.txt` | r/singularity 帖 1ycjpmj；r/MistralAI 帖 1ybuyow | `opencli browser`（已登录会话，只读，未点赞评论） | ok | 取 `document.body.innerText` 存档；存盘后已删除评论串之后的整个页面侧栏与页脚（含登录者的最近访问、社区列表与用户标识），文件尾以 `[REDACTED: …]` 标记，并复查无 `LocalLLaMA`/`RECENT`/用户名残留；Reddit 站内搜索“Crashtral”无相关结果，换“Mistral Crash Dynamics”找到该 2 帖，另有 r/artificielle 一篇（法语，未存） |
| 00:5x | （未存档） | WebSearch / Exa 搜索（Mistral Crashtral、中文关键词、WSJ 标题） | 搜索 | ok | 只用于发现 L4 稿、中文稿与 WSJ 二手转载；这些页面中被引用者均另行存档（见上） |

HN 评论取自 `b2-hn-50745806.json`（Algolia 返回全部嵌套评论）。HN 评论得分 API 为 null（不公开）。

## 2. 截图与目视确认

渲染方式：`barking shot … render <url> <name> --width 700 --scale 2`（headless Chrome，DPR 2，700 CSS px，输出宽 1400 px），博客取三次整页渲染（`blog`、`blog2`、`blog3`；blog3 高 32000 px 即 Chrome 极限，规格表最后几行被截断）；论文 PDF 用 `barking shot … pdf`（160 dpi，1360×1760）。裁切均用 `barking shot … cropbox`，个别用 `ffmpeg crop`（只裁切不改像素，用于覆盖我自己先前裁偏的文件，而非 `rm`）。尝试过用 `opencli browser` 在 Mistral 页上点“Peak deceleration/ΔV”标签后截图，但页面图表动画在每次截图时重播、柱形未画完，且有翻译插件图标与固定控件进入画面，放弃，只保留 OLC 面板与论文图 28；页面内嵌图表 JSON 已存 `b-blog-chart-specs.json`。Mistral 页有 cookie 弹窗，headless 渲染未交互、整页截图里弹窗不在裁切区内；`opencli` 里无法点到弹窗的拒绝按钮（疑为关闭型 shadow DOM），未接受 cookie，仅 `display:none` 隐藏弹窗用于一次已放弃的试截图。

| 文件 | 尺寸（px） | 来源 | 底色 | 验收状态 |
|---|---|---|---|---|
| `13-crashtral-blog.png` | 1400×2260 | 博客 Summary 到“market advantage”段 | 深色底 | 通过：全部文字清楚，边界落在段落间 |
| `14-crashtral-44-108.png` | 1400×1740 | 博客“It adapts to new tasks…”标题到“18 times fewer”条 | 深色底，图为白底 | 通过：官方图 ≈27×/≈1200/≥18×/6.8×、两条 bullet 完整 |
| `15-crashtral-holdout.png` | 1400×1940 | 博客“Accurate crash metrics”到 OLC 面板与“873 held-out”图注 | 深色底 | 通过：下沿落在面板底边内（面板底线略被裁），图注文字完整 |
| `16-crashtral-media.png` | 1400×690 | https://www.beloud.com/news/150688628（headless 渲染） | 深色底 | 通过：标题、“WSJ·16 h ago”、摘要全文清楚，已裁掉站点导航与广告 |
| `17-paper-fig8.png` | 1360×1520 | arXiv PDF 第 12 页，含图 8 与图注、§5.1 | 白底 | 通过：下沿在正文末行之下、页码之上 |
| `17b-paper-zeroshot.png` | 1360×158 | PDF 第 14 页 | 白底 | 通过：六行文字完整 |
| `17c-paper-inference-time.png` | 1360×112 | PDF 第 15 页 | 白底 | 通过：四行完整，首行上沿有极少量前一行字形边缘，不影响阅读 |
| `17d-paper-vs-fe-not-tests.png` | 1360×75 | PDF 第 20 页 | 白底 | 通过：三行完整 |
| `17e-paper-table17-zeroshot.png` | 1360×270 | PDF 第 52 页 J.1 与表 17 | 白底 | 通过：标题、说明与三行数据完整 |
| `18-paper-fig28.png` | 1360×590 | PDF 第 49 页，图 28 与图注 | 白底 | 通过：图例、两面板、坐标与图注完整 |
| `18b-paper-high-severity-olc.png` | 1360×78 | PDF 第 48 页 | 白底 | 通过：三行完整；句子“separate … on all”后接下一页首行（见 `18-`） |
| `18c-paper-fig17-vs-fe.png` | 1360×840 | PDF 第 21 页图 17 与图注 | 白底 | 通过：六面板与图注完整 |
| `18d-paper-fig16-new-vehicle.png` | 1360×580 | PDF 第 21 页图 16 与图注 | 白底 | 通过：覆盖我先前裁在图注中间的版本，图注完整 |
| `19-crashtral-validation.png` | 1400×710 | 博客“Industrial validation”前两段 | 深色底 | 通过 |
| `20-crashtral-highlights.png` | 1400×950 | 博客 Highlights 五条 | 深色底 | 通过 |
| `21-crashtral-scope.png` | 1400×500 | 博客“Looking ahead”前两段 | 深色底 | 通过 |
| `22-paper-positioning.png` | 1360×312 | PDF 第 4 页 Positioning 段 | 白底 | 通过：覆盖先前裁到行中间的版本，整段完整 |
| `23-paper-limitations.png` | 1360×200 | PDF 第 11 页 Limitations 段 | 白底 | 通过 |
| `24-paper-not-replace.png` | 1360×260 | PDF 第 23 页 “Crashtral in the development process”前 9 行 | 白底 | 通过：覆盖先前多裁半行的版本 |

编号说明：派工单只留 13–24 共 12 个编号，我已全部使用，另用字母后缀 `17b–17e`、`18b–18d` 放补充图，供主执行方改名或舍弃。

### 2b. 用 ffmpeg 直接裁切的文件（未进 `b-shots-log.jsonl`）的裁切框

源图都是 `barking shot … pdf` 的 160 dpi 渲页（1360×1760，保存在临时目录 `barking-shot/26121203-b/paper-pNN.png`）或其他已记录的渲染图；框写作 页码：x,y,宽×高（像素）。`b-shots-log.jsonl` 里 17/22/24 号的 `cropbox` 记录是第一次裁切（已被下表覆盖），以下为最终版本：

| 文件 | 源图 | 裁切框（x,y,宽×高） |
|---|---|---|
| `17-paper-fig8.png` | 第 12 页 | 0,100,1360×1520 |
| `17b-paper-zeroshot.png` | 第 14 页 | 0,898,1360×158 |
| `17c-paper-inference-time.png` | 第 15 页 | 0,1412,1360×112 |
| `17d-paper-vs-fe-not-tests.png` | 第 20 页 | 0,1290,1360×75 |
| `17e-paper-table17-zeroshot.png` | 第 52 页 | 0,1040,1360×270 |
| `18b-paper-high-severity-olc.png` | 第 48 页 | 0,1527,1360×78 |
| `18c-paper-fig17-vs-fe.png` | 第 21 页 | 0,780,1360×840 |
| `18d-paper-fig16-new-vehicle.png` | 第 21 页 | 0,150,1360×580 |
| `22-paper-positioning.png` | 第 4 页 | 0,228,1360×312 |
| `24-paper-not-replace.png` | 第 23 页 | 0,1120,1360×260 |

`barking shot … cropbox` 生成的 13/14/15/16/18/19/20/21/23 号文件，其框与来源记录在 `b-shots-log.jsonl`。

## 3. 隐私与自查

- `grep -i -E "develata|/Users/"` 对 `docs/2612/1203/sources/b-*`、`b2-*`、`evidence-b.md` 做过；唯一命中是 Reddit 页侧栏里的抓取者标识，已替换为占位符，替换后复查无命中。截图只含匿名页面，无登录栏、头像或账号信息。
- `b-fx-mistral-x.json` 是 Mistral 官方账号帖子的公开 JSON，不含抓取者信息。
- 论文 PDF 里的作者姓名（Benjamin Holzschuh 等）只出现在论文本身的存档中，证据表没有引用个人的非公开信息。

## 4. 待删除文件（主执行方收尾时一次删除）

- `docs/2612/1203/sources/b-heat.json`（空试验文件，0 命中；正式热度文件是 `b2-heat.json`）
- `docs/2612/1203/images/tmp-b-test.png`
- `docs/2612/1203/images/tmp-b-test2.png`
- `docs/2612/1203/images/tmp-b-tab1.png`
- `docs/2612/1203/images/tmp-b-tab2.png`
- `docs/2612/1203/images/tmp-b-tab2b.png`
- `docs/2612/1203/images/tmp-b-tab3.png`
- 失败抓取留下的空壳：`docs/2612/1203/sources/b-bmw.headers`、`b-techrepublic.{html,headers}`、`b-marktechpost.{html,headers}`、`b-qz.{html,headers}`、`b-wsj-magzter.{html,headers}`、`b-wsj.html`（Cloudflare 质询/付费墙页面，无正文；`b-wsj.headers` 留作 401 证据）
- `docs/2612/1203/sources/b-paper-pdf.pdf`（25.5 MB，只存本地，上传网盘后可删）以及 `b-paper-html.html`（713 KB，HTML 原件，不入库）

文本文件均小于 1 MB（最大 `b-paper-pdf.txt` 283 KB、`b-paper-html.txt` 206 KB）。HTML 原件（`b-blog.html` 387 KB、`b-reuters-cna.html` 509 KB、`b-paper-html.html` 713 KB 等）与 PDF 不入库，主执行方按惯例传网盘。
