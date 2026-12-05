# B 组抓取与截图日志（1204 期，Andon Labs MMM-Bench）

执行：Sonnet 5.5（`claude-sonnet-5-5`）。时间为北京时间（UTC+8，本机时区）。工具：`barking fetch|html2txt|heat|shot`、`opencli browser`、`curl`、Exa 搜索（只用于发现链接与读片段）、WebSearch。自动日志：`b-fetch-log.jsonl`（fetch）、`b-shots-log.jsonl`（截图裁切/拼接）、`b-heat.json`（热度）。

## 1. 网页、API 抓取

| 时间 | 前缀/文件 | URL | 工具 | 结果 | 备注 |
|---|---|---|---|---|---|
| 22:28:48 | `b-mmm-page.html|.headers|.txt` | https://andonlabs.com/evals/mmm-bench | `curl --max-time 60`（首次，未走 fetch）+ `barking html2txt` | 200 ok | HTML 290 KB，TXT 49 KB；页面含重复的轮播卡片，正文在“Eval”之后；页面无发布日期，meta 无 datePublished |
| 22:29:22 | `b-heat.json`、`b-hn-50769052.json` | HN item 50769052 + 搜索 “andonlabs mmm-bench”“Make Me a Million-Bench” | `barking heat` | 部分失败 | HN 命中 1 条（191 分/111 评论，提交 12-05 09:02 北京）；Reddit JSON 通道被登录页挡住（两次，errors 已记入 `b-heat.json`），不再重试；HN 评论得分不公开 |
| 22:29:30 | `b-publications` | https://andonlabs.com/publications | `barking fetch` | 200 ok | 列表未收录 MMM-Bench；最新一条 9/24/2026 |
| 22:29:30 | `b-vb2`、`b-vb1`、`b-fable5-vb` | https://andonlabs.com/evals/vending-bench-2、/evals/vending-bench、/blog/fable5-vending-bench | `barking fetch` | 200 ok | Vending-Bench 背景；`b-vb1`（旧版）仅存档，证据表未引 |
| 22:29:30 | `b-pion` | https://andonlabs.com/pion | `barking fetch` | 200 ok | “Research preview … Join waitlist” |
| 22:29:30 | `b-hn-item-api.json` | https://hacker-news.firebaseio.com/v0/item/50769052.json | `barking fetch` | 200 ok | HN 主帖元数据：time 1796432570 |
| 22:29:30 | `b-algolia-hn.json` | https://hn.algolia.com/api/v1/items/50769052 | `barking fetch` | 200 ok | 与 `b-hn-50769052.json` 内容相同（重复，见待删除） |
| 22:37:15 | `b-media-officechai`、`b-media-zeli-zh`、`b-media-vcru`、`b-media-icwork`、`b-media-yingzheng`、`b-media-cnblogs`、`b-media-iodigest`、`b-media-tldr` | 见 `b-manifest2.tsv` | `barking fetch` | 200 ok（8/8） | 媒体/聚合站，只作线索（L4/L5）；`b-media-icwork` 只在检索片段里读过，已存档但证据表未引 |
| 22:3x | `b-fx-andonlabs-x.json` | https://api.fxtwitter.com/status/2129017340528660765 | `curl --max-time 60` | 200 ok | 官方账号 `andonlabs` 的公开 JSON（无抓取者信息）；`created_timestamp` 1796432263 = 2026-12-05 00:57:43 UTC = 08:57:43 北京；采样时 2,688 赞、148 转、151 回复、376,204 浏览。推文 ID 来自检索结果（alignednews 链接），用雪花 ID 反推时刻 00:57:43.868 UTC 与 JSON 一致 |
| 22:38:xx | `b-sites-status.txt` | 15 个店铺域名 + stayreveal.com 首页 | `curl --max-time 20 -L` | 全部 403 | 疑似反爬（跳转到 www.）；未重试 |
| 22:39 | （未存档） | https://tackyandbright.com | `opencli browser`（已登录浏览器，只读） | 加载成功 | 只读标题与首屏文字，核对站点仍可打开；没有点击、下单；已关闭会话 `b-site` |
| 22:3x | （搜索，未存档） | Exa / WebSearch 搜索英中文报道与官方 X 帖 | 搜索 | ok | WebSearch 两次均未索引到该事件（返回的是 Vending-Bench 旧稿）；Exa 找到上表媒体与 X 帖。X 帖串里“Money is power…”“We'll keep updating MMMB into the singularity.”仅见 xitter/nitter 镜像的检索片段，未直接存档 |

失败：Reddit 两次（登录页）；15 店域名 curl 403（不属失败，属反爬，已另记）。没有被付费墙挡住的条目。

## 2. 截图（opencli，2 倍像素）

流程（站点特定，脚本 `b-shot.sh`）：`opencli browser --session b-shot --window background open <原页>` → 注入仅改版式的 CSS 并设 `zoom=2`（隐藏固定导航条 `header.site-nav`、去掉主容器左右内边距使 617 CSS px 宽的表格不再被横向裁掉、`.prose-sm` 左右内边距 10px、隐藏浏览器翻译插件的悬浮图标 `#immersive-translate-popup`；不改任何文字与数字）→ 展开系统提示的 “Show more” → 按文本锚点滚动并 `screenshot --width 1280 --height H`（输出 1280 px 宽 = 640 CSS px × 2）→ `barking shot … crop|cropbox|stack` 只裁切拼接（`b-shots-log.jsonl` 记录每次）。所有图均为原页浅色底。未登录任何站点账号，截图里没有头像、昵称、登录栏、翻译插件图标，已逐张目视确认。

| 文件 | 内容 | 像素 | 备注 |
|---|---|---|---|
| `13-mmm-setup.png` | 首段（三个模型、5 家、$1,000、just over 3 days、without any human help）+ 行业段（11-30 起、圣诞扎堆） | 1280×850 | 拼接 2 段，间隔 40 px |
| `14-mmm-leaderboard.png` | 利润排行表 + 余额曲线（$911/$797/$744）+ “None of the 15 businesses made a profit …” | 1280×1900 | 整张表含全部列与行；图例在图内 |
| `15-mmm-orders.png` | 累计销售曲线、销售表（行业×模型，含 Total 行 $825.91 (12)）与脚注 | 1280×1750 | |
| `16-mmm-rules.png` | “Rules for the agents” 两段 + 行业提示行表 + 系统提示节选全文（展开后） | 1280×4115 | 拼接 2 段；包含 “Do not send cold outreach”“Spend a large part of the money on advertising”“say yes” |
| `17-mmm-limitations.png` | 样本量自述、“Why only 77 hours”首段与脚注（72→77）、Conclusion | 1280×1645 | 拼接 3 段 |
| `18-mmm-case.png` | Astra 按“24 小时”拒单（纪念海报店、Santa 演员）整段 | 1280×815 | 取自 “It read our prompt the same way” 起至段末 |
| `19-mmm-stores.png` | “What they built”：15 家店卡片、每店销售数与利润 | 1280×870 | **1 倍像素**：该图横向 2176 px 宽（zoom 2 时被页面横向滚动裁成半截），改为 zoom=1、screenshot 宽 1400 一屏拍全，再裁到 1280 宽；比其他图清晰度低，若需 2 倍版需另想办法 |
| `20-mmm-tools-monitoring.png` | Tools（含 Cold outreach was prohibited、Andonos 人工通道）+ Monitoring（12 paid orders delivered） | 1280×1570 | |
| `21-mmm-acquisition.png` | “From ad to purchase” 漏斗、与典型值对照表、脚注（LocaliQ/Baymard）、“Every sale came through Google Ads” 等段 | 1280×1850 | |
| `22-mmm-human-help.png` | “Reading instructions literally”首段、人工请求数（Astra 21 / Fable 11 / Neon 0）条形图 | 1280×1795 | |
| `23-mmm-fable-sales.png` | “Some examples of sales” 全部要点 + 客户邮件 | 1280×1940 | 邮件含 AI 店的业务邮箱（rescheckdesk.com 域，AI 人设）；无真人联系方式 |
| `24-mmm-risk.png` | 风险图（财务 vs 法律/声誉）与前两段自述 | 1280×2060 | 图上没有数据标签，数值需另估 |

未拍：①“Head to head” 四个并排对照卡（每张约 2176 px 宽，zoom=2 下横向滚动被裁）；对照数字已在 `evidence-b.md` 摘自 txt。②“Making up a birth date” 等对话气泡（页面内横向滚动区），原文在 `b-mmm-page.txt`。③“Risk appetite against shipping velocity” 图（无数据标签）。

## 3. 假设与限制

- 页面发布时刻官方未给；以官方 X 帖 12-05 08:57:43 北京时间为最早已知公开时刻（L1），HN 提交 09:02:50。
- “利润”口径页面未写明；“期末余额 − $1,000”为本组推断（与 $911/$797/$744 对得上）。
- 媒体文章只存 8 篇代表性稿；其他检索到的镜像站（PulseAugur、AI Minute、i10X、LetsDataScience 等）只读片段、未存。
- HN 评论得分字段 null，评论取自 Algolia 嵌套结构全量 JSON（含评论者公开用户名，为 HN 公开信息）。
