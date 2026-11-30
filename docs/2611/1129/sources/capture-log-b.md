# 1129 期 B 组取证抓取日志

期次目录 `docs/2611/1129/`；北京时间 2026-11-30（UTC+8，本机 macOS）。执行方 claude-sonnet-5-5。工具：`barking`（fetch / shot render|pdf|cropbox / heat）、`opencli 2.0.3`（会话 `b-shot`、`b-x`、`b-rubin`，匿名页面，未登录、未发帖或点赞）、`curl`（Algolia、fxtwitter、web.archive.org CDX、MPC 每日轨道更新）、`WebSearch` 与 Exa 搜索（只用于发现转载稿 URL，不作证据）。自写脚本：无。清单文件：`b-fetch-list.tsv` … `b-fetch-list6.tsv`。结果日志：`b-fetch-log.jsonl`、`b2-…`、`b3-…`、`b4-…`、`b5-…`、`b6-fetch-log.jsonl`；截图动作 `b-shots-log.jsonl`；`b-heat.json` 为一次无命中的 `barking heat`（条目 0），HN 数据改用 Algolia JSON。

## 一、`barking fetch`

| 时间 | 批次/名称 | URL | 结果 |
|---|---|---|---|
| 23:05:41 | b / wolk | https://www.joshuawolk.com/writing/claude-and-i-found-a-dwarf-planet-candidate | ok 200，29,226 B，txt 46 行（正文已核） |
| 23:05:41 | b / wolk-home | https://www.joshuawolk.com/ | ok，84,505 B（核身份） |
| 23:05:41 | b / wolk-about、wolk-rss | /about、/rss.xml | failed（404，站点无此页） |
| 23:05:41 | b / iau | https://www.iau.org/static/resolutions/Resolution_GA26-5-6.pdf | failed（404，iau.org 当前返回错误页；改用 Wayback 快照，见 b4） |
| 23:05:41 | b / mpc-neocp | https://minorplanetcenter.net/iau/NEO/toconfirm_tabular.html | ok（NEOCP，TNO 不会在此，仅存档） |
| 23:06:55 | b2 / sciam | https://www.scientificamerican.com/article/amateur-astronomers-and-ai-spot-a-potential-dwarf-planet/ | ok，139,048 B（全文，无付费墙截断） |
| 23:06:55 | b2 / wiki-2025mn45 | https://en.wikipedia.org/wiki/2025_MN45 | ok，**与本事件无关**（一颗 0.71 km 快速自转小行星），可删 |
| 23:06:55 | b2 / madrobot | https://madrobot.blog/2026/11/30/claude-dwarf-planet-candidate-rubin-amateurs/ | failed（TLS/协议错误），不重试，未引用 |
| 23:06:55 | b2 / runtimewire、biggo、mlq、digg | 各一篇转载稿 | ok（仅作线索，未引用为证据） |
| 23:06:55 | b2 / mpc-db、mpc-mpec | https://minorplanetcenter.net/db_search 、/mpec/RecentMPECs.html | ok（最近 100 条 MPEC，W163 至 W77） |
| 23:06:55 | b2 / iau-wiki、macrogrants | Wikipedia Definition_of_planet；https://www.macrogrants.com/ | ok |
| 23:07:34 | b3 / claudestronomy | https://claudestronomy.com/ | ok |
| 23:07:34 | b3 / mpc-tnolist | https://minorplanetcenter.net/iau/lists/TNOs.html | ok，882,456 B（页尾 last updated 2026-11-30.53） |
| 23:07:34 | b3 / mpc-distant、iau-pr、iau-res | 三个猜测的 URL | failed（404） |
| 23:07:34 | b3 / sciam-holman | SciAm 另一篇（Holman 团队候选） | ok，未细读 |
| 23:07:34 | b3 / rubin-dp1、rubin-policy | rubinobservatory.org 两页 | blocked（需 JavaScript）；用 opencli 打开 data-preview-1，得到服务器渲染报错页，放弃，B6 条款未取得 |
| 23:09:55 | b4 / iau-vote | https://www.iau.org/IAU/Iau/News/PR2006/iau-2006-general-assembly-resolution-votes.aspx | ok（IAU 2006 新闻稿） |
| 23:09:55 | b4 / mpc-dwarf | https://www.minorplanetcenter.net/dwarf_planets | ok |
| 23:09:55 | b4 / iau-res-wb | https://web.archive.org/web/20250324081414id_/https://www.iau.org/static/resolutions/Resolution_GA26-5-6.pdf | ok（PDF，Wayback 2025-03-24 快照，文本与定义原文一致） |
| 23:09:55 | b4 / mpec-w77 | https://minorplanetcenter.net/mpec/K26/K26W77.html | ok，但是每日轨道更新，html 3,726,144 B、txt 3,320,959 B，**txt 超 1 MB，建议删除不入库**；用途仅是确认 ED138 的参考 |
| 23:09:55 | b4 / arxiv-size | https://arxiv.org/pdf/1807.08593 | ok，PDF 877 KB，未精读，不引用 |
| 23:11:?? | b5 / ax0x、emergent、cellcog、urgent、explainx | 转载/聚合页 | 5 条 ok（emergent 作夸大实例） |
| 23:11:?? | b5 / agihunt | https://agihunt.info/en/p/1a1cd6c7e1f03069551deeb158d | blocked（Cloudflare 质询），不绕 |
| 23:11:45 | b6 / fxxz、toolnavs、veryin、abmedia、aialt、infobae | 中文及西语稿各一篇 | 6 条 ok |

## 二、`curl` 个别请求

| 时间 | 目标 | 结果 |
|---|---|---|
| ~23:06 | web.archive.org：CDX（joshuawolk.com 该文章与 /writing）、available API；各快照 `id_` 原始 HTML（20261129234026、20261130021829、20261130083349、20261130113345、/writing 20261129234045） | 成功；响应为 gzip，已就地解压成 HTML；文字一致。`b-wolk-wb-*.html` |
| ~23:07 | Algolia：`/api/v1/items/50693649` | 成功，442 分，评论树 155 条；`b-hn-50693649.json` |
| ~23:10 | fxtwitter：`/status/2127162390374699443`、`/2127170096758206829`（DePue 11-29）、`/2126994668185354325`（SciAm）、`/2120632732107907471`（DePue 11-11 宣布） | 成功；`b-fx-*.json`（公开帖，不含抓取者信息）。`/joshuawolk` 用户接口 404（不适用） |
| ~23:12 | MPC 每日轨道更新 MPEC 2026-W163、W150、W149（`K26WG3`、`K26WF0`、`K26WE9`）下载到草稿目录并解析（>3 MB，不入库） | 成功；仅用于 B5b 的轨道匹配 |
| ~23:08 | `barking heat … --hn "https://news.ycombinator.com/item?id=50693649"`、`--hn "dwarf planet candidate"` | 前者命中 0 条；后者因已有 `b-heat.json` 被拒，改 Algolia 单项 |

## 三、截图（`images/`，2 倍像素比，宽 ≤1400）

| 时间 | 文件 | 来源与方法 | 备注 |
|---|---|---|---|
| ~23:20 | `13-wolk-title.png`、`14-…role`、`15-…13-images-0p08`、`16-…size-albedo`、`17-…mpc-thanks`、`18-…archive-images` | `barking shot render` 全页（700 CSS px，DPR 2）→ `cropbox` | 页面浅色；18 内含存档影像及图注（原作者图，非转载） |
| ~23:22 | `19-hn-50693649-top.png`、`22-hn-wolk-comment-claude-role.png` | `barking shot render` HN 页（未登录）→ 裁切 | 只含 HN 标题与评论，右上 login 已裁出范围外 |
| ~23:23 | `20-fxxz-zh-title.png` | `barking shot render`；深色底页面 | 页头含站点导航已裁掉 |
| ~23:24 | `21-depue-tweet-nov11.png` | opencli 打开 X 官方嵌入卡片（`platform.twitter.com/embed/Tweet.html?id=2120632732107907471`），zoom 2，裁到卡片 | 卡片长文被折叠（“Show more”），全文见 JSON；含 DePue 与 Wolk 的公开头像和 handle（第三方公开账号）；抓取者无登录态；浏览器翻译插件图标已裁出；`barking shot render` 对该嵌入页渲染为空白 |
| ~23:25 | `23-iau-resolution-b5.png`、`23b-iau-b5-dwarf-planet.png` | `barking shot pdf` 渲 Wayback 快照 PDF 第 1 页 → 裁切 | 来源是 web.archive.org 快照 |
| ~23:26 | `24-claudestronomy-affiliation.png` | `barking shot render` claudestronomy.com | 深色底 |

关于截图方法的一点说明：opencli 全页截图配 zoom 2 时，该页面布局变宽，文字栏落在 1400 px 之外（版式不对），所以改用 `barking shot render`（headless Chrome，700 CSS px，DPR 2）。

## 四、失败与降级

- iau.org 当前 404（多个路径）→ Wayback 快照（注明）。
- Rubin 官网两页需 JavaScript，渲染报错 → 未取得（B6 条款）。
- madrobot.blog TLS 失败；agihunt.info Cloudflare 质询 → 放弃。
- 未登录 LinkedIn，未读 Wolk 的 Google Drive 简历。
- HN 评论得分不公开。

## 五、隐私自查

- 已 grep `docs/2611/1129/` 本组文件：无抓取者账号、头像链接、昵称、handle；X 内容均为他人公开帖（DePue、SciAm、Wolk 引用卡片）。截图 21 含第三方公开头像，属公开帖本身。

## 六、待删除文件清单（供主执行方一次删除）

- `docs/2611/1129/images/zz-bad-13-wolk-title.png`、`zz-bad-14-wolk-claude-role.png`、`zz-bad-15-wolk-13-images-0p08.png`、`zz-bad-15-wolk-orbits-fit.png`、`zz-bad-16-wolk-size-albedo.png`、`zz-bad-17-wolk-mpc-thanks.png`、`zz-bad-18-wolk-archive-images.png`（版式错误的废图）
- `docs/2611/1129/sources/b4-mpec-w77.html`、`b4-mpec-w77.txt`（3.7 MB / 3.3 MB，无用）
- `docs/2611/1129/sources/b2-wiki-2025mn45.html`、`.txt`、`.headers`（无关页面）
- 可选：`docs/2611/1129/sources/b-heat.json`（空结果）、`b-fetch-list.tsv` 里已 404 的条目无需处理
