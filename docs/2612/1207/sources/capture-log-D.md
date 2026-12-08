# 1207 期 D 组抓取日志（capture-log-D）

执行方：general-purpose-4（WorkBuddy 子代理）。本机 macOS，时区北京时间（UTC+8），北京时间 = 本机时间。
取证时段：2026-12-08 20:35–21:00（本机时钟）。
工具缩写：`barking fetch` = `tools/barking/target/release/barking fetch`；`barking heat` = 同二进制 `heat` 子命令；`opencli` = `opencli browser --session d-shot --window background`（opencli 2.0.3，扩展 1.0.27 已连接）。
机器可读记录：`d-fetch-log.jsonl`（barking fetch 自动写，24 条）、`d-heat.json` / `d2-heat.json` / `d3-heat.json`（barking heat 自动写）。清单：`d-manifest1.tsv`（15 条）、`d-manifest2.tsv`（9 条）。
本组不截图，无 `d-shots-log.jsonl`。

## 一、批量存档（`barking fetch`）

### 1.1 第一轮 `d-manifest1.tsv`（开始于 2026-12-08T20:35:37+08:00，用时 6 秒，并发 6）

| 北京时间 | 名称 | URL | 工具 | HTTP | 结果 | 字节 | 备注 |
|---|---|---|---|---|---|---|---|
| 20:35:37 | meta-muse-eu | https://about.fb.com/news/2026/12/meet-muse-your-personal-ai-agent-now-in-the-eu/ | barking fetch | 200 | ok | 650937 | 正文，823 行 txt |
| 20:35:37 | reuters-muse-eu | https://www.reuters.com/technology/meta-launches-muse-ai-agent-eu-2026-12-07/ | barking fetch | 401 | blocked | 774 | 无 .txt，改用 opencli（见二） |
| 20:35:37 | cohere-transcribe2 | https://cohere.com/blog/transcribe-2 | barking fetch | 200 | ok | 556407 | 正文，1680 行 txt |
| 20:35:37 | nanolize-arxiv | https://arxiv.org/html/2612.10354v1 | barking fetch | 200 | ok | 360048 | 正文，1218 行 txt |
| 20:35:37 | nanolize-repo | https://github.com/NVlabs/nanolize | barking fetch | 200 | ok | 312679 | 331 stars / 21 forks |
| 20:35:37 | nanolize-faq | https://nvlabs.github.io/nanolize/doc/project/faq/ | barking fetch | 200 | ok | 11815 | 正文 |
| 20:35:37 | nanolize-hfpapers | https://huggingface.co/papers/2612.10354 | barking fetch | 200 | ok | 172998 | 页面显示 GitHub 256（缓存旧值） |
| 20:35:37 | scale-ai4sci-blog | https://labs.scale.com/blog/ai4sci | barking fetch | 200 | ok | 73860 | 正文，87 行 txt |
| 20:35:37 | scale-ai4sci-board | https://labs.scale.com/ai4science | barking fetch | 200 | ok | 147622 | 正文，446 行 txt |
| 20:35:37 | scale-ai4sci-papers | https://labs.scale.com/papers/ai4sci | barking fetch | 200 | ok | 60222 | 正文，29 行 txt |
| 20:35:37 | cursor-changelog | https://prod.cursor.com/en-US/changelog | barking fetch | 200 | ok | 132662 | 正文，含 Dec 7 条目 |
| 20:35:37 | icontext-site | https://interoperable-context.org/ | barking fetch | 200 | ok | 30756 | **HTTP 200，跳转 /letter，正文完整**（与扫描"打不开"不符） |
| 20:35:37 | verge-icontext | https://www.theverge.com/ai-artificial-intelligence/1051371/nvidia-microsoft-openai-ai-agents-connect | barking fetch | 200 | ok | 396787 | 正文，570 行 txt |
| 20:35:37 | pipedream-status | https://status.pipedream.com/incidents/b0z0nrj3gdk9 | barking fetch | 200 | ok | 70926 | 正文，145 行 txt |
| 20:35:37 | openai-release-notes | https://help.openai.com/en/articles/6825453-chatgpt-release-notes | barking fetch | 200 | ok | 902742 | 正文，4045 行 txt |

### 1.2 第二轮 `d-manifest2.tsv`（开始于 2026-12-08T20:37:33+08:00，用时 4 秒，并发 6）

| 北京时间 | 名称 | URL | 工具 | HTTP | 结果 | 字节 | 备注 |
|---|---|---|---|---|---|---|---|
| 20:37:33 | ms-copilot-code | https://blogs.windows.com/windows-insider/2026/12/04/copilot-code-preview-now-available-to-windows-insiders-build-the-tool-youve-been-wishing-for | barking fetch | 200 | ok | 124688 | 正文，240 行 txt |
| 20:37:33 | nanolize-abs | https://arxiv.org/abs/2612.10354 | barking fetch | 200 | ok | 43019 | v1 提交时刻 2026-12-07 05:09:03 UTC |
| 20:37:33 | nanolize-project | https://nvlabs.github.io/nanolize/ | barking fetch | 200 | ok | 1026119 | 正文；**html 原件 1,026,119 B（略超 1 MB）** |
| 20:37:33 | scale-ai4sci-lb | https://labs.scale.com/leaderboard/ai4sci | barking fetch | 200 | ok | 87189 | 正文，154 行 txt |
| 20:37:33 | scale-ai4sci-pdf | https://static.remotasks.com/uploads/6a8dcf7f9a28fc4d7f8ba553/AI4Sci_Bench_v2.pdf | barking fetch | 200 | ok | 685778 | PDF 转文本成功，2135 行 |
| 20:37:33 | openai-composer-help | https://help.openai.com/articles/20001601 | barking fetch | 200 | ok | 78924 | 正文，141 行 txt |
| 20:37:33 | cursor-multiplayer | https://cursor.com/changelog/multiplayer-slack | barking fetch | 200 | ok | 97076 | 正文，209 行 txt |
| 20:37:33 | scale-ai4sci-repo | https://github.com/scaleapi/ai4sci-benchmark-public | barking fetch | 200 | ok | 298969 | 仓库页 |
| 20:37:33 | cohere-t2-hf | https://huggingface.co/CohereLabs/cohere-transcribe-2 | barking fetch | 401 | blocked | 55465 | 无 .txt；许可证已在官方博客（L1）核到，未再重试 |

合计：ok 22，blocked 2，failed 0。

## 二、opencli 浏览器取证（`fetch` 报 blocked 的条目）

| 北京时间 | 目标 | 工具 | 结果 |
|---|---|---|---|
| 20:41 | https://www.reuters.com/technology/meta-launches-muse-ai-agent-eu-2026-12-07/ | opencli `open` + `eval document.body.innerText` | 成功。标题 "Meta launches Muse AI agent in EU"；`article:published_time` 2026-12-07T14:29:41.648Z。正文写入 `d-reuters-muse-eu.txt` |
| 20:44 | https://www.reuters.com/business/nvidia-openai-microsoft-form-consortium-make-ai-agents-interoperable-bloomberg-2026-12-07/ | opencli `open` + `eval` | 成功。标题 "Nvidia, OpenAI, Microsoft to form consortium to make AI agents interoperable"；`article:published_time` 2026-12-07T17:31:21.837Z。正文写入 `d-reuters-icontext.txt`。会话随后 `close` 释放 |

两份 txt 均为页面 `innerText`，已 grep 确认不含抓取者昵称、handle 或头像链接。

## 三、热度采样（`barking heat`）

| 北京时间 | 组前缀 | 查询 | 结果 |
|---|---|---|---|
| 20:38:07 | d | HN ×9：Meta Muse EU / Cohere Transcribe 2 / nanolize / AI4Sci-Bench / Cursor cloud agents / Interoperable Context / Composer predictions / Copilot Code / Pipedream；Reddit ×8 | HN 9 组全部返回（写 `d-heat.json`）；**Reddit 8 组全部失败**：old.reddit.com 重定向到 `/login/?reason=lor2`，返回 text/html，非 JSON。未绕过，记"未取得" |
| 20:39 | d2 | HN ×8：Muse Meta agent / Meta AI agent Europe / AI4Sci / Scale AI benchmark science agents / Cursor / Copilot Code Preview Windows / Windows Copilot / OpenAI Composer | HN 8 组返回（写 `d2-heat.json`）；无一条与 D1/D4/D5/D7/D8 对应 |
| 20:40 | d3 | HN ×3：Meta Muse / Muse AI agent / Meta personal AI agent | HN 3 组返回（写 `d3-heat.json`）；无 Meta Muse 欧盟相关帖 |

### 关键热度读数（分数/评论/发帖时刻，均为北京时间，读数时刻 20:38–20:40）

| 条目 | HN | 备注 |
|---|---|---|
| D1 Meta Muse 欧盟 | 无相关帖 | 三组查询均未命中 |
| D2 Cohere Transcribe 2 | 50799662 **384 分 111 评**，发帖 12-08 03:49；50795981 22 分 5 评，发帖 12-07 22:58 | |
| D3 nanolize | 50803739 **5 分 0 评**，发帖 12-08 11:02 | |
| D4 AI4Sci-Bench | 无相关帖 | 三组查询均未命中 |
| D5 Cursor 云端 Agent | 无相关帖 | |
| D6 Interoperable Context | 50798372 **14 分 3 评**，发帖 12-08 02:11；50806711 1 分 0 评，发帖 12-08 19:00 | |
| D7 Composer predictions | 无相关帖 | |
| D8 Copilot Code | 无相关帖 | |
| D9 Pipedream | 50770684 39 分 7 评，发帖 12-05 13:43；50773855 1 分 0 评，12-05 22:21；50797755 1 分 0 评，12-08 01:19 | 1205 期已收，仅作跟进参考 |

## 四、其他一次性请求

| 北京时间 | 目标 | 工具 | 结果 |
|---|---|---|---|
| 20:36 | 定位 D8 官方博客 URL | WebSearch | 找到 blogs.windows.com/windows-insider/2026/12/04/… 官方页 |
| 20:37 | 定位 D6 Reuters URL | WebSearch | 找到 reuters.com/business/nvidia-openai-microsoft-form-consortium-… 官方页 |

## 五、失败与未取得汇总

- `d-reuters-muse-eu`（barking fetch 401 blocked）→ 已用 opencli 取得，未记失败。
- `d-cohere-t2-hf`（barking fetch 401 blocked）→ 未重试。许可证与模型大小已在 Cohere 官方博客（L1）逐字核到，本条不依赖 HF 模型卡。
- Reddit 热度 8 组全部被登录墙拦截 → 记"未取得"，未尝试绕过（按派工单"付费墙/登录墙不绕过"）。
- D1、D4、D5、D7、D8 的 HN 热度：多次换查询仍无相关帖 → 记"未取得（无相关帖）"，不是抓取失败。
- D6 原站：扫描称打不开，本组实际取得 HTTP 200 与完整正文（见 evidence-D.md 勘误第 1 条）。

## 六、假设

1. `barking heat` 输出的 `time_bj` 为北京时间（本组核对了 `d-heat.json` 字段名与取值）。
2. Scale AI4Sci blog 页 `datePublished` 2026-12-08T12:34:56.915Z 疑为 CMS 生成时刻，与页面显示的 "12/7/2026" 不一致；本组按页面显示日期记 12-07，并把 papers 页的 2026-12-07T12:13:00.000Z（北京 12-07 20:13）作参考，两者都写进 evidence-D.md。
3. Cursor changelog、Interoperable Context 原站、OpenAI release notes、OpenAI 帮助页四处官方只给日期，按派工单写"官方未给时刻"。
4. D9 判定"跟进但不收"基于抓取时刻（20:35 北京）的页面状态；承诺的更新时点（北京 12-09 04:00）之后若出现正式延期或确定恢复时间，需重新核。
