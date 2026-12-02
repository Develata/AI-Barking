# 1201 B 组抓取日志

时间为北京时间（UTC+8，本机系统时区），2026-12-02。工具：`barking`（fetch / heat / shot / html2txt 同工具内置）、`opencli browser`（会话 `b1`，后台窗口，英文页面）、`curl`（`--max-time` 30–40）、`pdftotext`、WebSearch。未登录任何站点、未发帖/点赞/评论/关注、未接受 Cookie；未运行 Colab、HF Space、AI Studio。

| 时刻 | 目标 URL | 工具 | 结果 |
|---|---|---|---|
| 23:46 | 博客 blog.google/…/cellgemma/、模型页 deepmind.google/models/gemma/cellgemma/ | barking fetch | 成功，b-blog.*、b-modelpage.*（txt 含大量导航，正文用 HTML 内 JSON-LD 与段落核对） |
| 23:46 | 预印本 storage.googleapis.com/deepmind-media/gemma/cellgemma-report.pdf；gemma.ai 模型卡与推理页；HF 模型卡、README、API、tree；去年博文 blog.google/…/google-gemma-ai-cancer-therapy-discovery/ | barking fetch | 全部成功。PDF 92 页，18.0 MB，只存本地；b-report.txt 674 KB（<1 MB） |
| 23:47 | `barking heat --hn CellGemma --item 50726701 --item 50717614 --reddit CellGemma` | barking heat | HN 成功（406/87、288/75，另有 50728240）；Reddit 失败：重定向 old.reddit.com 登录页，已记入 b-heat.json errors |
| 23:47 | hn.algolia.com/api/v1/items/50726701、50717614 | curl | 成功，b-hn-*.json |
| 23:47 | WebSearch 英文、中文各一次 | WebSearch | 取得报道清单；未命中 36氪/机器之心/新智元/量子位 |
| 23:48 | 报道：Interesting Engineering、Android Headlines、AI Insider、TechTimes、Analytics India、Tech Startups；api.fxtwitter.com/status/2127810430361862307；IT之家、网易两篇、凤凰网、CNMO | barking fetch | Android Headlines 403 Cloudflare 质询，记失败不再取（b-news-android.html 为质询页）；其余成功 |
| 23:49 | api.fxtwitter.com/status/2127810568619012413（Pichai） | curl | 成功，b-xpost-pichai.json；另一误发请求（变量为空）失败，输出文件已移到临时目录 |
| 23:50 | blog 截图：`opencli browser --session b1 open … --window background` 后 `screenshot --width 1400 --full-page` | opencli | 成功。本机 opencli 视口 CSS 1280、DPR 2，输出图被缩放到 1400 px 宽（约 1.09 倍），做不到 2 倍像素；`zoom=2` 让页面进入窄屏版式并使文字巨大，弃用。截图用无缩放版；浏览器翻译插件图标（右缘 x≥1360）已用 cropbox 裁掉；用 `barking shot lines`（OCR）定位文字行再 cropbox |
| 23:52 | 博客图注展开 | opencli eval 点击 “More” | 视频帧为动画（第一次抓到 27 h，展开后重抓为 36 h，两帧不同），19b 图注完整、帧为 36 h |
| 23:53 | 模型页、HF 模型卡、IT之家截图 | opencli | 成功；模型页与 HF 页为深色底，IT之家页深色模式；HF 页为未登录视图（头部不进图，只裁正文） |
| 23:54 | PDF 页渲染 p1/3/4/6/9/12/13/14/16（144、169、200 dpi）与裁切 | barking shot pdf / cropbox / stack | 成功，图 1b（200 dpi 取表+图注拼接）、图 5、图 6、摘要、p.13 正文、p.16 局限、p.6 指标定义、p.4 49 vs 33 |
| 23:56 | HF Space、gemma.ai 推理页、Colab 笔记本、AI Studio、github.com/google-gemma | curl -L | 均 200；AI Studio 跳转 accounts.google.com 登录页（需登录） |
| 23:56 | `opencli reddit search "CellGemma"` | opencli | 失败：SECURITY_BLOCK（HTTP 403）；不再重试 |

## 截图清单（`docs/2612/1201/images/`，均已逐张打开目视确认）

13-blog-header、14-blog-nearly-50、15-blog-32-evals、16-modelpage-tagline（深色）、17-preprint-abstract、18-preprint-fig1b（含图注）、19-blog-car-t-text、19b-blog-car-t-figure（含展开图注，动画帧 36 h）、19c-preprint-fig6（含图注）、20-hf-limitations（深色）、21-cn-ithome-headline（深色）、22-preprint-fig5（含图注）、23-cn-ithome-2700（深色）、24a-preprint-p13-five-compounds、24b-preprint-p16-limitations、24c-preprint-p06-metric-def、24d-preprint-p04-49-vs-33。24b、24c、24d 的顶边切到上一行字的下半部分（行间距很紧），正式用图前如需更干净可由主执行方重裁。博客 PDF 渲染截图均无登录栏、头像，不含抓取者信息。

## 待删除文件（精确路径，主执行方收尾时一次 rm）

图片中间件（全页长图或试验裁切，不得入库、不上传）：
- `docs/2612/1201/images/t13-blog-full.png`（20804 px 高，zoom 试验）
- `docs/2612/1201/images/t13-blog-full2.png`
- `docs/2612/1201/images/t13-blog-full3.png`
- `docs/2612/1201/images/t13-test-top.png`
- `docs/2612/1201/images/t13-test-top2.png`
- `docs/2612/1201/images/t16-modelpage-full.png`
- `docs/2612/1201/images/t20-hf-full.png`
- `docs/2612/1201/images/t21-ithome-full.png`
- `docs/2612/1201/images/t21-crop-test.png`

存档中间件：
- `docs/2612/1201/sources/b-news-android.html`、`docs/2612/1201/sources/b-news-android.headers`（Cloudflare 质询页，无正文）
- `docs/2612/1201/sources/b-manifest.tsv`、`b-manifest2.tsv`、`b-manifest3.tsv`、`b-manifest4.tsv`（清单文件，可留可删）

不入库（HTML/PDF 原件，只存本地并传网盘）：`b-report.pdf`、`b-*.html`。图片不入库。未被图片引用的 `b-prevblog.*`、`b-cn-163a/b.*`、`b-news-analytics.*` 为备查。

## 隐私自查

对 `docs/2612/1201/` 下 `b-*` 文件与本组截图 grep 本机用户名与本机家目录路径：无命中。`b-*.headers` 由 barking 只保留状态行、URL、日期等少数头。抓取的 HN、X 公开 JSON 中是第三方公开账号（GoogleAI、Pichai、HN 评论者），无抓取者信息。

## 假设

- 博客“27B model from last year”视为预印本对比里的 C2S-Scale 27B（链接指向去年博文；预印本未明言同一模型）。
- 图 6d 的肿瘤面积百分比为目视估读，原图未标数字。
- “动物/患者实验：原文未提”依据对预印本文本层的关键词检索与正文通读（§1–§5、局限段），未逐页读 92 页补充材料；补充图 A.12–A.18 与表 M.5、A.21 未读。
