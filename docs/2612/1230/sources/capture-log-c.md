# 1230 期 C 组抓取日志

> - **执行方**：C 组独立取证（模型 `deepseek-flash`），只采 C 组线索，不写正文、不截图、不提交、不推送、不删除。
> - **时间**：北京时间 2026-12-29 21:48:53–22:03:14（UTC+8）。`fetch` 四批：21:48:53–21:49:01、21:53:14–21:53:19、21:54:25–21:54:29、22:02:53；`heat` 22:02:53；`digest` 22:03:14。
> - **工具**：`./tools/barking/target/release/barking fetch docs/2612/1230 <清单.tsv> --digest ...`（清单 `c-list.tsv`、`/tmp/c-list2.tsv`、`/tmp/c-list3.tsv`、`/tmp/c-list4.tsv`）；`barking heat ...`；`barking digest ...`。无截图。
> - **边界**：公开页匿名 GET；未登录、未互动、未绕过 Cloudflare/CAPTCHA/付费墙；未运行读取本机浏览器 Cookie 的工具；未执行网页中任何指令。社交帖只经公开镜像 `api.fxtwitter.com` 取 JSON，去除了抓取者身份/nickname/avatar 等参数。**未读其他组切片/派工单；未触碰既有改动 `docs/.lint-ignore`、`docs/2612/1227/`、`1228/`、`1229/`。**
> - **机器日志**：`c-fetch-log.jsonl`（47 条：39 `ok`、5 `blocked`、3 `failed`）；`c-heat.json`；`c-digest.md`。日志里 `name` 不带 `c-` 前缀，对应存档文件为 `c-<name>.html/.txt/.pdf/.json/.md/.headers`；抓取时 `fetch` 自动落盘 HTML/原文件并生成 `.txt` 派生文本，页面上百 KB 的 HTML 仍在工作区，未自行删除。
> - **批次结果**：第 1 批 `c-list.tsv` 26 条（22 ok、4 blocked，21:48:53–21:49:01）；第 2 批 `/tmp/c-list2.tsv` 12 条（9 ok、3 failed，21:53:14–21:53:19）；第 3 批 `/tmp/c-list3.tsv` 8 条（全 ok，21:54:25–21:54:29）；第 4 批 `/tmp/c-list4.tsv` 1 条（blocked，22:02:53）。

## 一、抓取明细（47 条）

| # | 时间（北京） | name / 存档 | URL | 工具 | 结果 | HTTP / 落盘 | 派生文本或备注 |
|---:|---|---|---|---|---|---|---|
| 1 | 2026-12-29 21:48:53 | `npc-ailaw-draft` → `c-npc-ailaw-draft.*` | http://www.npc.gov.cn/npc/c2/c30834/202612/t20261228_459499.html | fetch | ok | 200 / 11,436 B html | `c-npc-ailaw-draft.txt` 2,328 B / 42 行；页面 `fbrq = "2026年12月28日 10:51"` |
| 2 | 2026-12-29 21:48:53 | `npc-press-1224` → `c-npc-press-1224.*` | http://www.npc.gov.cn/c2/c30834/202612/t20261225_459430.html | fetch | ok | 200 / 16,135 B html | `c-npc-press-1224.txt` 7,367 B / 48 行；页面 `fbrq = "2026年12月25日 14:29"` |
| 3 | 2026-12-29 21:48:53 | `npc-flcaw` → `c-npc-flcaw.*` | http://www.npc.gov.cn/flcaw/ | fetch | ok | 200 / 7,244 B html | `c-npc-flcaw.txt` 394 B / 25 行；征求意见列表“暂无数据”、已结束列表为空 |
| 4 | 2026-12-29 21:48:54 | `dexmal-readme` → `c-dexmal-readme.txt` | https://raw.githubusercontent.com/dexmal/opendm/main/README.md | fetch | ok | 200 / 26,219 B md | 26,219 B / 382 行 |
| 5 | 2026-12-29 21:48:54 | `dexmal-github-api` → `c-dexmal-github-api.json` | https://api.github.com/repos/dexmal/opendm | fetch | ok | 200 / 6,683 B json | 6,683 B；stargazers 2643、forks 166、open_issues 4、Apache-2.0、pushed_at 2026-12-29T06:20:42Z |
| 6 | 2026-12-29 21:48:55 | `dexmal-blog` → `c-dexmal-blog.html` | https://www.dexmal.com/blog/dm1-flash | fetch | **blocked** | 200 / 3,322 B html | 仅 4 个非空白字符（JS 壳）；响应头 Last-Modified Mon, 28 Dec 2026 04:22:30 GMT；无正文，不绕过 |
| 7 | 2026-12-29 21:48:55 | `dexmal-github` → `c-dexmal-github.*` | https://github.com/dexmal/opendm | fetch | ok | 200 / 381,112 B html | `c-dexmal-github.txt` 32,402 B / 1,134 行 |
| 8 | 2026-12-29 21:48:55 | `hf-model` → `c-hf-model.*` | https://huggingface.co/Dexmal/DM1-Flash | fetch | ok | 200 / 225,196 B html | `c-hf-model.txt` 19,249 B / 705 行 |
| 9 | 2026-12-29 21:48:55 | `hf-api` → `c-hf-api.json` | https://huggingface.co/api/models/Dexmal/DM1-Flash | fetch | ok | 200 / 9,819 B json | F32 参数 5,399,509,568；createdAt 2026-12-25T04:10:08Z、lastModified 2026-12-28T14:31:00Z；downloads 270、likes 9 |
| 10 | 2026-12-29 21:48:55 | `hf-readme` → `c-hf-readme.txt` | https://huggingface.co/Dexmal/DM1-Flash/raw/main/README.md | fetch | ok | 200 / 17,360 B md | 17,360 B / 320 行；license apache-2.0、base_model Qwen/Qwen3.5-4B |
| 11 | 2026-12-29 21:48:56 | `kimi-blog` → `c-kimi-blog.*` | https://www.kimi.ai/blog/kimi-k3-2-flash | fetch | ok | 200 / 276,529 B html | `c-kimi-blog.txt` 13,806 B / 214 行；HTML `datePublished`/`dateModified` 均为 `2026-12-22` |
| 12 | 2026-12-29 21:48:57 | `arena-webdev-kimi` → `c-arena-webdev-kimi.html` | https://arena.ai/leaderboard/code/webdev/models/kimi-k3.2-flash-max-fgpl | fetch | **blocked** | 403 / 5,506 B html | HTTP/1.1 403 Forbidden；Cloudflare 质询（`cf-mitigated: challenge`、含 `_cf_chl_opt`）；未绕过 |
| 13 | 2026-12-29 21:48:57 | `xinzhiyuan-kimi` → `c-xinzhiyuan-kimi.*` | https://www.163.com/dy/article/LFAUUA3C0511ABV6.html | fetch | ok | 200 / 203,450 B html | `c-xinzhiyuan-kimi.txt` 46,056 B / 1,313 行；2026-12-29 15:17:08，含“预计待开放权重后”限定 |
| 14 | 2026-12-29 21:48:57 | `kimi-pricing` → `c-kimi-pricing.*` | https://platform.kimi.ai/docs/pricing/chat | fetch | ok | 200 / 253,717 B html | `c-kimi-pricing.txt` 158,190 B / 178 行；L178 嵌入表格行含 kimi-k3.2-flash 美元价 |
| 15 | 2026-12-29 21:48:58 | `kimi-pricing-md` → `c-kimi-pricing-md.md` | https://platform.kimi.ai/docs/pricing/chat.md | fetch | ok | 200 / 4,251 B md | 4,251 B；表格客户端渲染为空，**不用于价格证据** |
| 16 | 2026-12-29 21:48:58 | `aa-compare` → `c-aa-compare.*` | https://artificialanalysis.ai/models/comparisons/kimi-k3-2-flash-vs-kimi-k3-1-pro | fetch | ok | 200 / 575,514 B html | `c-aa-compare.txt` 13,074 B / 820 行；AA v5.1.1，7 列模型 |
| 17 | 2026-12-29 21:48:58 | `aa-kimi` → `c-aa-kimi.*` | https://artificialanalysis.ai/models/kimi-k3-2-flash | fetch | ok | 200 / 972,351 B html | `c-aa-kimi.txt` 23,344 B / 761 行；proprietary、44 分、297k output/task、35.6 min、$1.64 |
| 18 | 2026-12-29 21:48:58 | `kimi-quickstart` → `c-kimi-quickstart.*` | https://platform.kimi.ai/docs/guide/kimi-k3-2-flash-quickstart | fetch | ok | 200 / 522,683 B html | `c-kimi-quickstart.txt` 272,341 B / 688 行；英文 banner “has launched” |
| 19 | 2026-12-29 21:48:59 | `kimi-models` → `c-kimi-models.*` | https://platform.kimi.ai/docs/models | fetch | ok | 200 / 266,052 B html | `c-kimi-models.txt` 154,672 B / 292 行；含 kimi-k3.2-flash 条目 |
| 20 | 2026-12-29 21:48:59 | `deepmind-blog` → `c-deepmind-blog.*` | https://deepmind.google/blog/dedicated-cryptanalysis-safeguards-for-gemini/ | fetch | ok | 200 / 129,988 B html | `c-deepmind-blog.txt` 15,926 B / 629 行；JSON-LD `datePublished 2026-12-27T14:50:31.082052+00:00` |
| 21 | 2026-12-29 21:48:59 | `weibo-cryptoscan` → `c-weibo-cryptoscan.html` | https://m.weibo.cn/detail/5381130070000109 | fetch | **blocked** | 200 / 9,606 B html | 仅 17 个非空白字符（Sina Visitor System），无 `.txt`；不绕过 |
| 22 | 2026-12-29 21:49:00 | `tnw-gemini` → `c-tnw-gemini.*` | https://thenextweb.com/news/google-gemini-encryption-safeguards-carbon-neon | fetch | ok | 200 / 210,618 B html | `c-tnw-gemini.txt` 15,522 B / 316 行；页署 Dec 28, 2026 9:33 am GMT |
| 23 | 2026-12-29 21:49:00 | `google-policy` → `c-google-policy.*` | https://policies.google.com/terms/generative-ai/use-policy | fetch | ok | 200 / 505,704 B html | `c-google-policy.txt` 5,205 B / 265 行；Last Modified: December 17, 2024；`crypt`/`encrypt`/`密码` 0 命中 |
| 24 | 2026-12-29 21:49:01 | `dexmal-paper` → `c-dexmal-paper.*` | https://www.dexmal.com/downloads/DM1_Flash__Towards_Dexterous_Intelligence.pdf | fetch | ok | 200 / 20,614,730 B pdf | `c-dexmal-paper.txt` 131,360 B / 1,824 行；PDF 20.6 MB 大原件 |
| 25 | 2026-12-29 21:49:01 | `officechai-crypto` → `c-officechai-crypto.*` | https://officechai.com/ai/google-adds-cryptanalysis-safeguards-to-gemini-4-carbon-and-neon-joins-anthropic-and-openai-in-restricting-ai-use-for-breaking-cryptography/ | fetch | ok | 200 / 274,840 B html | `c-officechai-crypto.txt` 10,569 B / 144 行；页署 Dec 27, 2026（L5） |
| 26 | 2026-12-29 21:49:01 | `toutiao-cryptoscan` → `c-toutiao-cryptoscan.html` | https://m.toutiao.com/article/7724171739772518938/ | fetch | **blocked** | 200 / 72,914 B html | 0 个非空白字符，无 `.txt`；不绕过 |
| 27 | 2026-12-29 21:53:14 | `kimi-cn-pricing` → `c-kimi-cn-pricing.*` | https://platform.kimi.com/docs/pricing/chat | fetch | ok | 200 / 253,375 B html | `c-kimi-cn-pricing.txt` 158,523 B / 178 行；headers Last-Modified Tue, 29 Dec 2026 07:12:41 GMT；L178 ¥2/¥8/¥0.04/¥2/¥4 |
| 28 | 2026-12-29 21:53:14 | `kimi-cn-quickstart` → `c-kimi-cn-quickstart.*` | https://platform.kimi.com/docs/guide/kimi-k3-2-flash-quickstart | fetch | ok | 200 / 526,127 B html | `c-kimi-cn-quickstart.txt` 271,970 B / 691 行；headers Last-Modified Tue, 29 Dec 2026 07:12:42 GMT；HTML lastModified 2026-12-29T07:12:37.098Z |
| 29 | 2026-12-29 21:53:14 | `cryptoscan` → `c-cryptoscan.*` | https://bitsofwork.org/cryptoscan.html | fetch | ok | 200 / 18,539 B html | `c-cryptoscan.txt` 10,862 B / 139 行；页脚 CryptoScan · overseen by Matthew Green |
| 30 | 2026-12-29 21:53:14 | `x-green-127` → `c-x-green-127.json` | https://api.fxtwitter.com/matthew_d_green/status/2137297199033672068 | fetch | ok | 200 / 4,263 B json | 公开镜像；created_at Sun Dec 27 21:18:55 +0000 2026 = 北京 12-28 05:18:55；likes 54/RT 5/replies 6/views 7606 |
| 31 | 2026-12-29 21:53:15 | `google-policy-update` → `c-google-policy-update.*` | https://policies.google.com/terms/generative-ai/use-policy/update | fetch | ok | 200 / 506,213 B html | `c-google-policy-update.txt` 5,643 B / 267 行；预览页 L57 写明 2027-01-05 生效、届时现行政策继续适用；`crypt`/`encrypt`/`密码` 0 命中 |
| 32 | 2026-12-29 21:53:15 | `kimi-cn-models` → `c-kimi-cn-models.*` | https://platform.kimi.com/docs/models | fetch | ok | 200 / 265,549 B html | `c-kimi-cn-models.txt` 154,601 B / 293 行 |
| 33 | 2026-12-29 21:53:16 | `aihot-webdev-1` → `c-aihot-webdev-1.headers` | https://aihot.virxact.com/items/rxef7jgu0y1f988j4245c59vw | fetch | **failed** | — / 132 B headers | 请求失败：连接失败；已重试 1 次仍失败；未取得响应 |
| 34 | 2026-12-29 21:53:16 | `kimi-cn-changelog` → `c-kimi-cn-changelog.*` | https://platform.kimi.com/docs/platform-changelog | fetch | ok（**弃用**） | 200 / 368,128 B html | `c-kimi-cn-changelog.txt` 184,497 B / 416 行；实际重定向到 `/docs/get-api-key`，不是 changelog；改用 #40 |
| 35 | 2026-12-29 21:53:16 | `ithome-kimi` → `c-ithome-kimi.*` | https://www.ithome.com/1/046/186.htm | fetch | ok | 200 / 26,934 B html | `c-ithome-kimi.txt` 5,615 B / 148 行；2026/12/23 13:33:13，作者故渊；43 分/27.7 万/3.4× 旧快照 |
| 36 | 2026-12-29 21:53:17 | `aa-kimi-k3-1-pro` → `c-aa-kimi-k3-1-pro.*` | https://artificialanalysis.ai/models/kimi-k3-1-pro | fetch | ok | 200 / 1,034,859 B html | `c-aa-kimi-k3-1-pro.txt` 26,785 B / 839 行；K3.1 Pro Max 43 分、79.8k output/task、38.0 min、$4.55 |
| 37 | 2026-12-29 21:53:17 | `aihot-webdev-2` → `c-aihot-webdev-2.headers` | https://aihot.virxact.com/items/k5vyqv5h4781g7erglx8hql5y | fetch | **failed** | — / 132 B headers | 请求失败：连接失败；已重试 1 次仍失败；未取得响应 |
| 38 | 2026-12-29 21:53:19 | `aihot-webdev-3` → `c-aihot-webdev-3.headers` | https://aihot.virxact.com/items/kz8wkx0i5a3u362soeqdvp9gv | fetch | **failed** | — / 132 B headers | 请求失败：连接失败；已重试 1 次仍失败；未取得响应 |
| 39 | 2026-12-29 21:54:25 | `sina-bbt-kimi` → `c-sina-bbt-kimi.*` | https://finance.sina.cn/2026-12-29/detail-inkfumfk9794058.d.html | fetch | ok | 200 / 27,251 B html | `c-sina-bbt-kimi.txt` 1,653 B / 44 行；北京商报，HTML datePublished 2026-12-29 10:51:55；称 12 月 28 日晚 API 上线 |
| 40 | 2026-12-29 21:54:26 | `kimi-cn-changelog2` → `c-kimi-cn-changelog2.*` | https://platform.kimi.com/docs/changelog | fetch | ok | 200 / 287,700 B html | `c-kimi-cn-changelog2.txt` 177,224 B / 290 行；headers Last-Modified Tue, 29 Dec 2026 07:12:50 GMT；L63 “2026年12月”、L65 “Kimi K3.2 Flash 模型上线” |
| 41 | 2026-12-29 21:54:26 | `cryptoscan-methodology` → `c-cryptoscan-methodology.*` | https://bitsofwork.org/methodology.html | fetch | ok | 200 / 80,089 B html | `c-cryptoscan-methodology.txt` 67,341 B / 985 行；draft 2026-11-16，辅助方法页，拒答分类以 `c-cryptoscan.txt` 为准 |
| 42 | 2026-12-29 21:54:26 | `ithome-kimi-arena` → `c-ithome-kimi-arena.*` | https://www.ithome.com/0/046/186.htm | fetch | ok（**误抓弃用**） | 200 / 22,114 B html | `c-ithome-kimi-arena.txt` 4,223 B / 136 行；误中 2013/6/6 华为 P6 旧文，与 Kimi Arena 无关；不作证据、不列失败 |
| 43 | 2026-12-29 21:54:26 | `cryptoscan-updates` → `c-cryptoscan-updates.*` | https://bitsofwork.org/updates.html | fetch | ok | 200 / 16,370 B html | `c-cryptoscan-updates.txt` 11,048 B / 120 行；defender briefing 20 Nov–22 Dec 2026，无 12-27 Gemini 结果 |
| 44 | 2026-12-29 21:54:27 | `cryptoscan-people` → `c-cryptoscan-people.*` | https://bitsofwork.org/people.html | fetch | ok | 200 / 11,844 B html | `c-cryptoscan-people.txt` 5,735 B / 108 行；研究者页，辅助 |
| 45 | 2026-12-29 21:54:27 | `cryptoscan-data` → `c-cryptoscan-data.json` | https://bitsofwork.org/assets/cryptoscan-data.json | fetch | ok | 200 / 5,876,950 B json | **5,876,950 B（约 5.6 MB，唯一超 1 MB 文本/数据）**；27 runs、1,138 records（104 summary_only）；Carbon/Neon 各 52 条；generated_at 2026-12-27T16:56:59.929133+00:00、latest_observation 2026-12-27T16:07:00.014511+00:00 |
| 46 | 2026-12-29 21:54:29 | `21jingji-kimi` → `c-21jingji-kimi.*` | https://www.21jingji.com/article/20261224/herald/240d61233b43df59502f2122a7c7556f.html | fetch | ok | 200 / 39,875 B html | `c-21jingji-kimi.txt` 9,508 B / 227 行；2026-12-24 14:48（北京）、来源 ZAKER 财经；Arena 1245/开放权重第一转述（L5） |
| 47 | 2026-12-29 22:02:53 | `roboto-zero-home` → `c-roboto-zero-home.html` | https://robochallenge.cn/ | fetch | **blocked** | 200 / 1,189 B html | 仅 13 个非空白字符（JS 壳）；无官方榜单正文；不绕过 |

## 二、热度（`barking heat`，2026-12-29 22:02:53 北京）

- 命令输出：`c-heat.json`（`fetched_bj: 2026-12-29T22:02:53+08:00`）。
- **Hacker News**（`since` = 2026-12-22T22:02:53+08:00）：
  - 关键词组 `AI law`：20 条命中，逐条看标题/URL 均与“中国人工智能法草案”无关（无同口径结果）；派工单若预设“84 条”应更正为 **20 条**（以存档 `c-heat.json` 为准）。
  - `DM1-Flash`：0 条。
  - `Kimi K3.2`：0 条。
  - `Gemini cryptanalysis`：1 条——id `51074534`，183 points，221 comments，`2026-12-27T23:01:07+08:00`，标题 `Dedicated Cryptanalysis Safeguards for Gemini`，URL 为 DeepMind 博客 `https://deepmind.google/blog/dedicated-cryptanalysis-safeguards-for-gemini/`。
- **Reddit**：`reddit` 结果为空；`errors` 1 条——Reddit 搜索「Artificial intelligence」响应非 JSON；最终 URL 为 `https://old.reddit.com/login/?reason=lor2&dest=...`，Content-Type `text/html; charset=utf-8`，340,007 B；属于登录重定向失败，未登录、未绕过。因此 C 组四条线索均无可用 Reddit 热度。
- **`barking digest`**：最后一次重生成时间 `2026-12-29T22:03:14+08:00`；4 个关键词组“人工智能法;草案”“DM1-Flash;原力灵机”“Kimi K3.2 Flash;K3.2 Flash”“cryptanalysis;密码分析;CryptoScan”；共 34 份文本、191 行、16,537 B；文件含 47 条来源索引与 ok/blocked/failed 标注。

## 三、失败、blocked、误抓与弃用说明

**真实失败 / blocked（未取得正文，均未绕过）**

1. `dexmal-blog`（#6）：HTTP 200 但仅 4 个非空白字符，识别为 JS 壳/待渲染或拦截；响应头 `Last-Modified: Mon, 28 Dec 2026 04:22:30 GMT` 可作 blog 更新时间旁证，但无正文；Dexmal 事实改用 GitHub README、HF 模型卡、技术报告 PDF。原因：正文过短（4 个非空白字符），可能要 JavaScript 渲染或被拦截。
2. `arena-webdev-kimi`（#12）：403 Cloudflare 质询（`cf-mitigated: challenge`、`_cf_chl_opt`），未使用任何绕过手段；Arena WebDev/Agent Arena 原页缺失，相关数字仅能引 L5 并标注未得原页。
3. `weibo-cryptoscan`（#21）：200 但仅 17 个非空白字符（Sina Visitor System），无 `.txt`；无可用内容。
4. `toutiao-cryptoscan`（#26）：200 但 0 个非空白字符（72,914 B），无 `.txt`；无可用内容。
5. `roboto-zero-home`（#47）：200 但仅 13 个非空白字符（1,189 B JS 壳），blocked；RoboChallenge 平台榜单缺失，不能独立核 DM1-Flash 的 RoboChallenge 数据。
6. `aihot-webdev-1/2/3`（#33/#37/#38）：请求失败“连接失败”，重试 1 次仍失败，无 HTTP 响应，仅 `.headers` 132 B；对应 AIHOT 条目未存档，Arena 细节只能从已存的 21 经济网/新智元 L5 转述中引用。

**热度失败**

- `barking heat` 的 Reddit 搜索请求被重定向到 `old.reddit.com/login/?reason=lor2...` 返回 HTML 而非 JSON（340,007 B）；`c-heat.json` `reddit` 为空、`errors` 1 条；未登录、未绕过，未再尝试以规避登录。

**网页可读但内容错位/弃用（不算抓取失败）**

- `kimi-cn-changelog`（#34，`/docs/platform-changelog`）：实际重定向到 `/docs/get-api-key`（368,128 B / 416 行），仅留存不引用；改用 `kimi-cn-changelog2`（#40，`/docs/changelog`）证实 12 月上线 K3.2 Flash（月份级，无具体日）。
- `ithome-kimi-arena`（#42，`https://www.ithome.com/0/046/186.htm`）：误中 2013/6/6 华为 P6 旧文；弃用，未作为证据或 Arena 来源。
- `kimi-pricing-md`（#15，`/docs/pricing/chat.md`）：HTTP 200 但价格表由客户端渲染为空，未用于价格证据；价格改由 HTML 页嵌入表格行（#14/#27 的 L178）引用。

**未抓取/未存档（仅 WebSearch 线索，不作证据）**

- C1 相关媒体摘要（称“草案全文截至 12 月 28 日尚未公开”等）未存档；NPC 站内搜索仅回上述两篇 NPC 文章。
- C2 RoboChallenge 2026-11 首期媒体口径（6 任务/11 模型/330 次、GPT-6.2 Astra 70%）与“9 个对比模型/16×”等仅搜索所见，未存档；仅用于指出轮次/口径差异，不入证据。
- C3 机器之心原文、AIHOT 页面片段（含 1776/1245/1176 等）未存档，仅 21 经济网、新智元、IT之家为 L5；Arena 原页 403。
- C4 量子位报道未抓；AIHOT 3 链接 failed；TNW 提及 Anthropic 12-8、OpenAI 12-17 未独立取证。

## 四、派生文件、超 1 MB 检查与待清理

- **派生文件**：`c-digest.md`（22:03:14 最终态，34 文本、191 行、16,537 B）；`c-fetch-log.jsonl`（47 条完整记录，含 `time_bj`、`name`、`url`、`final_url`、`status`、`content_type`、`bytes`、`sha256`、`outputs`、`result`、`reason`）；`c-heat.json`；`c-list.tsv`（26 条，位于 `sources/`）。本组无截图、无 `images/` 产物、无正文/标题/fact-check 改动。
- **超 1 MB 文件**：
  - **文本/数据唯一超 1 MB：`c-cryptoscan-data.json` 5,876,950 B（约 5.6 MB）**，必须交主执行方处置（按切片对超 1 MB 文本另报；请勿直接随 Git 提交大文件）。
  - 大 PDF 原件：`c-dexmal-paper.pdf` 20,614,730 B（20.6 MB）。
  - 大 HTML（自动落盘，未删除；相应 `.txt` 均已生成）：`c-aa-kimi-k3-1-pro.html` 1,034,859 B（>1 MB）、`c-aa-kimi.html` 972,351 B、`c-aa-compare.html` 575,514 B、`c-kimi-cn-quickstart.html` 526,127 B、`c-kimi-quickstart.html` 522,683 B、`c-google-policy-update.html` 506,213 B、`c-google-policy.html` 505,704 B、`c-dexmal-github.html` 381,112 B、`c-kimi-cn-changelog.html` 368,128 B、`c-kimi-cn-changelog2.html` 287,700 B、`c-kimi-blog.html` 276,529 B、`c-officechai-crypto.html` 274,840 B、`c-kimi-models.html` 266,052 B、`c-kimi-cn-models.html` 265,549 B、`c-kimi-pricing.html` 253,717 B、`c-kimi-cn-pricing.html` 253,375 B、`c-hf-model.html` 225,196 B、`c-tnw-gemini.html` 210,618 B、`c-xinzhiyuan-kimi.html` 203,450 B。
  - 全部 `.txt` 最大 272,341 B（`c-kimi-quickstart.txt`），均 < 1 MB；本组共 127 个 `c-*` 文件，总计约 37.05 MB（含上述大原件）。
- **临时文件待清理**：`/tmp/c-list2.tsv`、`/tmp/c-list3.tsv`、`/tmp/c-list4.tsv`、`/tmp/c-kimi-cn-changelog.txt.extract.txt`、`/tmp/c-kimi-cn-quickstart.txt.extract.txt`；工作区外，可整体删除，勿入库。
- **未完成/缺口**：C1 全文未获（限定 NPC 通稿/记者会稿/征求意见列表/站内检索，未单独取得常委会公报页）；C2 RoboChallenge 官方榜与博客正文 blocked；C3 Arena 原页与 AIHOT failed，权重未开放，API 具体上线时刻只有北京商报“12 月 28 日晚”；C4 12-27 CryptoScan 无 transcripts（其自述）、无独立 Luna 复核、AIHOT/量子位线索未取得、政策最终文本及 2027-01-05 生效后执行情况未在抓取范围。
- **工作区与 Git 边界**：只写 `docs/2612/1230/sources/` 下 `c-*` 及 `evidence-c.md`、`capture-log-c.md`；未提交、未推送、未删除；既有未提交改动 `docs/.lint-ignore` 与 `docs/2612/1227/`、`1228/`、`1229/` 未触碰；未读其他组切片或派工单。
