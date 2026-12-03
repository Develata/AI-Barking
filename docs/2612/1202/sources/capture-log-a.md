# A 组取证日志（生数科技 Motubrain 2.0）

记录时间：北京时间（UTC+8）。工具：`barking fetch`、`barking heat`、`barking shot`、`opencli browser`、`curl`（仅用于解析搜索重定向 URL）。

## 1. 网页、API 与 PDF 抓取记录

| 时间（北京时间） | 存档文件前缀 | URL | 工具 | 结果 | 备注 |
|---|---|---|---|---|---|
| 2026-12-03 23:33:02 | `a-github-repo` | `https://github.com/shengshu-ai/Motubrain-2.0` | `barking fetch` | 200 ok | HTML 351 KB，TXT 907 行 |
| 2026-12-03 23:33:02 | `a-github-readme-raw` | `https://raw.githubusercontent.com/shengshu-ai/Motubrain-2.0/main/README.md` | `barking fetch` | 200 ok | 359 行，含 News、模型表、Agentic/RSI 表、License |
| 2026-12-03 23:33:02 | `a-github-license-raw` | `https://raw.githubusercontent.com/shengshu-ai/Motubrain-2.0/main/LICENSE` | `barking fetch` | 200 ok | 437 行，CC BY-NC-SA 4.0 全文 |
| 2026-12-03 23:33:02 | `a-github-api-repo` | `https://api.github.com/repos/shengshu-ai/Motubrain-2.0` | `barking fetch` | 200 ok | JSON，确认建库 `2026-12-01T14:25:03Z` |
| 2026-12-03 23:33:02 | `a-github-api-commits` | `https://api.github.com/repos/shengshu-ai/Motubrain-2.0/commits?per_page=10` | `barking fetch` | 200 ok | JSON，确认首次提交 `2026-12-01T14:42:12Z` |
| 2026-12-03 23:33:02 | `a-hf-collection` | `https://huggingface.co/collections/GensPI/motubrain-20` | `barking fetch` | 200 ok | HTML 153 KB，TXT 195 行 |
| 2026-12-03 23:33:02 | `a-hf-api-collection` | `https://huggingface.co/api/collections/GensPI/motubrain-20` | `barking fetch` | 200 ok | JSON，11 个模型清单与更新时刻 |
| 2026-12-03 23:33:07 | `a-heat.json` | HN + Reddit 搜索 `Motubrain` | `barking heat` | 部分失败 | HN 命中 0 条；Reddit JSON 接口跳转登录页失败（改用 opencli 查具体帖） |
| 2026-12-03 23:34:07 | `a-tech-report` | `https://www.motubrain.com/assets/motubrain-2-tech-report.pdf` | `barking fetch` | 200 ok | PDF 15.73 MB（本地存档不入库），转出 TXT 4,993 行 |
| 2026-12-03 23:34:07 | `a-blog-en` | `https://www.motubrain.cn/en/blog/motubrain-2/` | `barking fetch` | 200 ok | 官方英文博客，标日期 `2026/11/24` |
| 2026-12-03 23:34:07 | `a-blog-zh` | `https://www.motubrain.cn/blog/motubrain-2/` | `barking fetch` | 404 failed | 路径错误，实际中文博客在 `/zh/blog/motubrain-2/` |
| 2026-12-03 23:34:07 | `a-github-org-repos` | `https://api.github.com/orgs/shengshu-ai/repos?sort=updated&per_page=20` | `barking fetch` | 200 ok | JSON，核实 `Motubrain-2.0-Audition`、`RealWorldInference`、`Motubrain-2-data` 建库时刻 |
| 2026-12-03 23:34:07 | `a-docs-usage` | `https://raw.githubusercontent.com/shengshu-ai/Motubrain-2.0/main/docs/usage.md` | `barking fetch` | 200 ok | 201 行，含 GPU/显存/MXFP8/encoder-offload 门槛 |
| 2026-12-03 23:34:07 | `a-docs-astribot-s1` | `https://raw.githubusercontent.com/shengshu-ai/Motubrain-2.0/main/docs/astribot-s1.md` | `barking fetch` | 200 ok | 244 行 |
| 2026-12-03 23:34:07 | `a-docs-nano-s1` | `https://raw.githubusercontent.com/shengshu-ai/Motubrain-2.0/main/docs/Nano/astribot-s1.md` | `barking fetch` | 200 ok | 138 行，含 RTX 5090 MXFP8 部署说明 |
| 2026-12-03 23:34:07 | `a-rwi-readme` / `a-rwi-license` | `https://raw.githubusercontent.com/shengshu-ai/RealWorldInference/main/{README.md,LICENSE}` | `barking fetch` | 200 ok | 确认 RealWorldInference 亦为 CC BY-NC-SA 4.0 |
| 2026-12-03 23:34:07 | `a-hf-base-card` / `a-hf-nano-card` | `https://huggingface.co/GensPI/Motubrain2.0-{Base,Nano-Base}/raw/main/README.md` | `barking fetch` | 200 ok | 确认权重大小（39.05 GB / 16.68 GB / 10.34 GB）与许可 |
| 2026-12-03 23:34:07 | `a-hf-datasets-api` | `https://huggingface.co/api/datasets?author=GensPI` | `barking fetch` | 200 ok | 确认数据集 `GensPI/Motubrain-Astribot-S1` 创建于 `2026-11-25T10:11:47Z` |
| 2026-12-03 23:35:19 | `a-audition-readme` / `a-audition-license` | `https://raw.githubusercontent.com/shengshu-ai/Motubrain-2.0-Audition/main/{README.md,LICENSE}` | `barking fetch` | 200 ok | 确认 60 项质检算子与 CC BY-NC-SA 4.0 |
| 2026-12-03 23:35:19 | `a-hf-dataset-card` | `https://huggingface.co/datasets/GensPI/Motubrain-Astribot-S1/raw/main/README.md` | `barking fetch` | 200 ok | 确认 CC BY-NC-SA 4.0 与 1,000 小时计划/准备上传状态 |
| 2026-12-03 23:35:19 | `a-blog-zh-alt` | `https://www.motubrain.cn/zh/blog/motubrain-2/` | `barking fetch` | 200 ok | 官方中文博客全文（321 行） |
| 2026-12-03 23:35:54 | `a-data-hub-api` / `a-github-tree` / `a-hf-dataset-tree` | GitHub/HF 目录树 API | `barking fetch` | 200 ok | 确认 `Motubrain-2.0` 108 个文件中无 Harness 代码 |
| 2026-12-03 23:35:54 | `a-live-page` | `https://www.motubrain.com/motubrain2.0-live/` | `barking fetch` | 200 blocked | SPA 静态壳正文过短（27 字符），未再展开（直播细节已有技术报告与多篇报道佐证） |
| 2026-12-03 23:36:33 | `a-data-hub-readme` / `a-data-hub-opendata` / `a-data-hub-opensource` | `Motubrain-2-data` 仓库元数据 | `barking fetch` | 200 ok | 定位 `overview.json` |
| 2026-12-03 23:37:39 | `a-data-hub-overview` | `https://raw.githubusercontent.com/shengshu-ai/Motubrain-2-data/main/open-data/overview.json` | `barking fetch` | 200 ok | 确认 `36,688` episodes / `288.015` 小时 / `179` 主题 |
| 2026-12-03 23:37:39 | `a-media-infoq` | `https://www.infoq.cn/news/4vFAyqkyFFlgTZossQqF` | `barking fetch` | 200 blocked | SPA 正文过短；随后 23:45–23:46 两次用 `opencli browser`（后台/前台）取到 `<title>`，但 `document.body.innerText` 均为空，记为部分失败 |
| 2026-12-03 23:38:29 | `a-media-leiphone1` | `https://www.leiphone.com/category/ai/0DEts3fxmZTZ7ojp.html` | `barking fetch` | 200 ok | 雷锋网 2026-11-26 20:50 深度稿 |
| 2026-12-03 23:38:29 | `a-media-leiphone2` | `https://m.leiphone.com/category/zaobao/TaYBp58OxQSPMi10.html` | `barking fetch` | 200 ok | 雷锋网 2026-11-26 早报 |
| 2026-12-03 23:38:29 | `a-media-163-1` | `https://www.163.com/dy/article/LD7814I70511CSAO.html` | `barking fetch` | 200 ok | AppSo 2026-12-03 08:07:36 早报 |
| 2026-12-03 23:38:29 | `a-media-163-2` | `https://www.163.com/dy/article/LD78KPFB05118O8G.html` | `barking fetch` | 200 ok | 爱范儿 2026-12-03 08:18:20 早报 |
| 2026-12-03 23:38:29 | `a-media-sohu-1` / `a-media-sohu-2` | `https://www.sohu.com/a/1106844172_114877`、`https://www.sohu.com/a/1106826226_115865` | `barking fetch` | 200 ok | 搜狐转载（11-26） |
| 2026-12-03 23:38:29 | `a-media-csdn` | `https://tianqi.csdn.net/6b10d71c40858c2d881fcef8.html` | `barking fetch` | 200 ok | CSDN/AtomGit 2026-12-03 10:41:42 AI 日报 |
| 2026-12-03 23:38:29 | `a-media-chinadaily` | `https://ex.chinadaily.com.cn/exchange/partners/82/rss/channel/cn/columns/snl9a7/stories/WS6ad9d12ce4b09a165c790f8e.html` | `barking fetch` | 200 ok | 10-22 直播启动旧闻 |
| 2026-12-03 23:46:43 | `a-reddit-rl.txt` | `https://www.reddit.com/r/reinforcementlearning/comments/1yauo1c/motubrain_20_from_largescale_world_action_model/` | `opencli browser` | ok | 1 天前发帖，0 条实质技术评论 |

## 2. 候选配图与目视验收记录（A 组区间 `01–12`）

所有截图动作已由 `barking shot` 自动记入 `docs/2612/1202/sources/a-shots-log.jsonl`。均已通过 `read_file` 逐张目视确认清晰度与裁切边界。

| 文件名 | 尺寸（px） | 来源 | 底色 | 验收状态 |
|---|---|---|---|---|
| `images/01-motubrain-license.png` | `1400×1190` | `https://github.com/shengshu-ai/Motubrain-2.0/blob/main/LICENSE`（headless Chrome DPR 2 渲染裁切） | **深色底** | 通过：仓库名、文件名、CC BY-NC-SA 4.0 首段完整清晰，无顶栏 |
| `images/02-motubrain-table.png` | `1200×902` | `motubrain-2-tech-report.pdf` p.50 Table 29 + p.52 Table 32（160 dpi 渲页竖拼） | 浅色底 | 通过：完整展示 4 项/6 项（含无 WAM 行）及 V1–V6 10 项受控任务逐项数据 |
| `images/03-motubrain-duration.png` | `1200×345` | `motubrain-2-tech-report.pdf` p.51 Table 31（160 dpi 渲页裁切） | 浅色底 | 通过：完整展示 V1 vs V6 耗时 144→487s、工具调用 14→62、Tokens 0.67→5.19M 及 GPT-6.1-sol 脚注 |
| `images/04-motubrain-media.png` | `1400×600` | `https://www.163.com/dy/article/LD7814I70511CSAO.html`（opencli 2x Retina 截图后裁切） | 浅色底 | 通过：完整展示 AppSo 2026-12-03 早报混写段落，无侧边栏/翻译图标/广告 |
| `images/05-motubrain-rsi-tasks.png` | `1200×600` | `motubrain-2-tech-report.pdf` p.52 Table 32 单独裁切（160 dpi） | 浅色底 | 通过：完整展示 6 项桌面 + 4 项移动共 10 项受控任务 V1–V6 明细 |
