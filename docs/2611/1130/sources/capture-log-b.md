# 1130 B 组抓取日志

时间为北京时间（UTC+8，本机系统时区），2026-12-01。工具：`gh`（GitHub API）、`curl`（`--max-time` 40–90）、`opencli browser`（会话 `b1`，后台窗口）、`barking`（`shot cropbox` / `heat` / `html2txt`）、WebSearch。未登录任何站点、未发帖/点赞/评论/关注、未接受 Cookie。

| 时刻 | 目标 URL | 工具 | 结果 |
|---|---|---|---|
| 22:04 | https://raw.githubusercontent.com/Vxtzq/CrowdGPT/main/docs/technical_paper.md | curl | 成功，`b-technical_paper.md`（15,806 字节） |
| 22:04 | `repos/Vxtzq/CrowdGPT`、`/commits`（全库与按文件）、`/contents`、`/contributors`、`users/Vxtzq` | gh api | 成功，存 `b-repo.json`、`b-repo-commits.tsv`（1,248 条）、`b-paper-commits.tsv`（12 条）、`b-contents.json`；用户资料只用于记录公开项目作者身份，个人简介里的年龄信息未存档 |
| 22:05 | https://www.crowdgpt.net/ | opencli 开页（中文默认，含浏览器翻译插件；页面 lang=zh） | 先读到中文版；用页面内语言按钮切 English 后 `document.body.innerText` 取英文，存 `b-home-en-text.txt` |
| 22:06 | 同站 #about / #status / #contributors / #install / #submit / #contact | opencli eval（切 hash 后读各 `#view-*`） | 成功，存 `b-view-*-en.txt`。状态页芯片显示 “offline”；Training Pools 区部分标签是中文（站点漏译，原文如此） |
| 22:07 | 首页 hero（13）、信任段（14）、状态页、排行榜、“关于”页截图 | opencli screenshot | 先尝试 `zoom=2` + `--width 1400`：该站版式错乱（H1 逐字换行、按钮竖排）；opencli 本机 DPR=1，`--width 700` 只得 700 px 宽。改为不缩放、`--width 1400`（桌面版式）1 倍像素，再用 `barking shot cropbox` 裁掉浏览器翻译插件图标与滚动条。headless 路线（`barking shot render`）试过：默认拿到中文版且统计卡为“—”（HF 数据未回来），弃用 |
| 22:10 | https://github.com/Vxtzq/CrowdGPT/blob/main/docs/technical_paper.md | opencli 开页 + screenshot（`--width 900 --full-page`） | 成功；渲染页（深色）；页头带抓取账号头像，故截图只裁正文区；`zoom=2` 在该页导致全页截图失败（Unable to capture screenshot），弃用。15–18 用 `barking shot lines` 的 OCR 行坐标定位后 cropbox |
| 22:12 | `client.py`@53e16e40、`crowd_diloco/solo/mosaic/relora/web.py`、`hivemind_bridge.py`、`README.md`、`SECURITY.md` | curl（raw.githubusercontent.com，固定 SHA） | 成功；`client.py` 等放在 scratchpad（不入库），`README.md`、`SECURITY.md` 存 `b-repo-README.md`、`b-repo-SECURITY.md` |
| 22:13 | `docs/benchmarks/benchs.webp`（README 基准图） | curl + sips 转 PNG 目视 | 成功，原图存 `b-readme-benchs.webp`（不入库） |
| 22:14 | https://github.com/Vxtzq/CrowdEval（`repos/Vxtzq/CrowdEval`、contents、`results/summary.csv`、README） | gh api | 成功，存 `b-crowdeval-summary.csv` |
| 22:15 | HF API：models `Vxtzq/Crowd-v1`、`Vxtzq/Crowd-v1.5`、`Vxtzq/crowd-v1.5`（小写）、`Vxtzq/Crowd-v2`；datasets `Vxtzq/CrowdGPT`、`CrowdGPT/CrowdGPT`；`models?author=CrowdGPT` | curl | Crowd-v1、Crowd-v1.5、数据集 `Vxtzq/CrowdGPT` 成功；小写 `crowd-v1.5`、`Crowd-v2` 返回非 JSON（失败）；`CrowdGPT/CrowdGPT` 返回 “Invalid username or password.”（无此公开对象）；`author=CrowdGPT` 无结果。数据集 API 输出被 `head -c` 截断（curl 报 write error），仅用开头描述 |
| 22:16 | HF Crowd-v1.5 的 `README.md`、`status.json`、`nutrition.json`、`badge_tokens.json`、`leaderboard.json` | curl（resolve/main） | 成功，存 `b-hf-v15-*`（`leaderboard.json` 52 KB） |
| 22:11 | HN 搜索 “CrowdGPT”、`barking heat` | barking heat | HN 成功：50705136 527 分 200 评；50642047 3 分 2 评。Reddit 失败：被重定向到 old.reddit.com 登录页。结果 `b-heat.json` |
| 22:17 | https://hn.algolia.com/api/v1/items/50705136 | curl | 成功，`b-hn-50705136.json`（196 条评论） |
| 22:18 | `opencli reddit search "CrowdGPT"` | opencli | 失败：SECURITY_BLOCK（HTTP 403 “blocked by network security”）；按规则不再重试 |
| 22:20 | WebSearch（英文 2 次、中文 1 次） | WebSearch | 无 12/1 之后报道；命中 RuntimeWire（10/4）、remio.ai（11/9）、HF 页、其他项目 |
| 22:22 | https://runtimewire.com/article/crowdgpt-volunteer-gpu-llm-training 、https://www.remio.ai/post/crowd-v1-the-collaborative-llm-targets-community-trained-ai | curl（浏览器 UA）+ `barking html2txt` | 成功（RuntimeWire 正文有注册/付费提示，只读到副题与前段，未绕过；remio.ai HTML 1.79 MB，属 HTML 原件，不入库）。存 `b-news-*.html/.txt` |
| 22:24 | 技术报告 11/15 首次版与 11/15 末版 raw（按提交 SHA） | curl | 成功，用于核对“No held-out evaluation / overstates / fully trusted”早于 HN；存 scratchpad，另在 `/tmp` 误写了两份（见下） |

## 待删除文件（精确路径）

仓库内（均为中间或试验文件，主执行方收尾时一次 `rm`）：

- `docs/2611/1130/images/t13-home-raw.png`
- `docs/2611/1130/images/t13-home-raw2.png`
- `docs/2611/1130/images/t13-home-raw3.png`
- `docs/2611/1130/images/t14-trust-raw.png`
- `docs/2611/1130/images/t14-home-full.png`
- `docs/2611/1130/images/t14-crop-tmp.png`
- `docs/2611/1130/images/t-about-full.png`
- `docs/2611/1130/images/t-status-full.png`
- `docs/2611/1130/images/t-contributors-full.png`
- `docs/2611/1130/images/t-paper-full.png`
- `docs/2611/1130/images/t-paper3-full.png`（页头含登录账号头像，必须删，不可入库、不可传网盘）
- `docs/2611/1130/images/t-p3-probe.png`（同上，含头像）
- `docs/2611/1130/images/t15.png`
- `docs/2611/1130/images/t16.png`
- `docs/2611/1130/images/t17.png`
- `docs/2611/1130/images/t18.png`

仓库外：

- `/tmp/p_d876a02b.md`、`/tmp/p_e625f433.md`（我在一条命令里误写到 /tmp，内容是公开的技术报告历史版本，无敏感信息）

提示：`t-contributors-full.png`、`t-status-full.png`、`t-about-full.png` 删除前若要补裁（如状态页的 “Training loss history” 折线图，右上角 4.0711 与卡片 5.1359 不同），可用 `barking shot b cropbox --from …`；`t-paper3-full.png` 若要补裁 §6.3 “Honest limitation” 段，位置约 y 5400–5560、x 17–884。

## 其他说明

- 本组生成的文本存档里没有抓取者的账号信息（GitHub、HF 页面都是匿名 API/raw 取的；opencli 浏览器是已登录状态，只用于渲染官网与 GitHub 报告页的截图，并已裁掉页头）。15-paper-disclaimer.png 右侧边缘还留有一小块浏览器翻译插件图标的边缘（x≈850–867，y≈50–80），不含账号信息；若要用作正式批注底图，建议再裁掉右侧 20 px。
- 单个文件 > 1 MB：`b-news-www-remio-ai-post-crowd-v1-the-collabora.html`（1.79 MB，HTML 原件，不入库）；`b-repo-commits.tsv` 约 150 KB，其他均小于 1 MB。
