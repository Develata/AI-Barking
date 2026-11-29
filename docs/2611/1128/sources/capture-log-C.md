# 1128 期 C 组取证日志

时区：北京时间（UTC+8）。单次搜索与 opencli 调用未逐条计时，时刻按所在批次标注，“约”表示估算。

| 北京时间 | 工具 | URL 或查询 | 结果 | 备注 |
|---|---|---|---|---|
| 2026-11-29 23:11:50 | barking fetch（清单 6 条，并发 6） | c1-knuth-moratorium、c2-malspark、c3-openrouter-jevons、c4-mountsinai、c6-heretic-601、c7-uk-committee-pub | ok 4，blocked 2（c4 HTTP 403；c7 HTTP 403，Cloudflare 质询） | 日志 `sources/c-fetch-log.jsonl`；清单在会话暂存目录，未入库；清单中 c8 WSJ 首页已剔除（付费墙，不抓） |
| 2026-11-29 23:12:12 | barking heat（HN，--item 与 --hn 查询） | HN 50674452、50676752、50676672；查询 “OpenRouter Jevons paradox”、“drug ads AI treatment recommendations”、“College Board security”、“Aschenbrenner fund loss”、“METR report Anthropic parliament” | 3 个条目全取；查询仅 “College Board security” 命中 1 条（50679859，3 分，0 评）；其余 4 个查询 0 命中 | 写入 `sources/c-heat.json`，原始 `sources/c-hn-50674452.json`、`c-hn-50676752.json`、`c-hn-50676672.json` |
| 约 23:15 | opencli browser（session c-news，background）open + extract | mountsinai 文章 URL | 只取到页脚与“关于”段，正文未出 | 未绕过 403；只存 extract 结果未另存文件（正文以 EurekAlert 副本代替，见下） |
| 约 23:15 | opencli browser open + extract | committees.parliament.uk/publications/56062 | 页面 “This page does not exist” | 议会页 404，不绕过质询 |
| 约 23:15 | opencli browser open + extract | newsroom.collegeboard.org/securityupdate | 取到全文，“Updated 11.27.2026 8:30 PM EST” | 已写入 `sources/c-c5-collegeboard.txt` |
| 约 23:20 | WebSearch（standard） | OpenRouter Jevons paradox 44x tokens 7.6x spend | 未找到 44x/7.6x 原文；命中 GPT-5.6 折扣实验相关的博文与二手报道 | 未采用为证据；与 C3 原博文不是同一篇 |
| 约 23:20 | WebSearch | Mount Sinai drug ads … 258,559 responses | 找到 Mount Sinai 研究的多家报道与 EurekAlert 副本 | 见下 WebFetch |
| 约 23:20 | WebSearch | College Board security incident Reuters | 未找到 Reuters 11-28 报道 | C5 Reuters 项记为未找到 |
| 约 23:20 | WebSearch | 英国议会委员会 Anthropic METR 未删节报告 12-4 | 未找到 11-27 信件；只见 9 月信件标题与 AISI 9 月回复标题 | 二手列表，未原页核 |
| 约 23:20 | WebSearch | Aschenbrenner fund Q3 65% | 未找到 65%；见 7 月单月 67%（Reuters 转述）与 13F 降幅 92.2%（ChainCatcher） | 全为二手，WSJ/CNBC/Bloomberg 原文未取到 |
| 约 23:25 | WebSearch | OpenRouter Jevons breakdown cache 47% … X post | 未找到 X 拆解帖（$0.84→$0.15、47%、30%、<1%） | C3 相关数字未核实 |
| 约 23:25 | WebSearch | Hugging Face removes malicious GGUF Mir2k Malspark statement | 未找到 Mir2k/Malspark 相关 HF 回应；只见 2025 年及其它案例 | C2 “HF 回应”未找到 |
| 约 23:25 | WebSearch | The Decoder Anthropic UK committee METR letter | 未找到 The Decoder 报道；只见议会页列表与 Cybernews 报道 | C7 未找到 |
| 约 23:28 | WebSearch | NY Post drug ads 13 scenarios | 未找到 NY Post 原文；多家报道写 33 场景 | C4 “13 场景”项 |
| 约 23:28 | WebSearch | Aschenbrenner 65% CNBC/Bloomberg | 未找到 65%；转述与二手 | C8 |
| 约 23:30 | WebFetch（small model 摘录） | https://www.eurekalert.org/news-releases/1151505 | 返回：标题、论文标题、11-Nov-2026、12 模型、33 场景、258,559 条、47.6% vs 35%、限制句 | 这是模型摘录，不是逐字原页；引用前须人工对原页核对 |
| 2026-11-29 约 23:33 | 本地命令（grep 与 cat 写盘） | `c-c5-collegeboard.txt`、`c-c3-openrouter-jevons.txt` | 写入 C5 存档；grep 确认 “83”“0.84”“47%”“30%” 在 C3 存档中无数字命中，“44x”“7.6x” 命中 | 为 C3 “83%” 未找到的依据 |

## 失败与未取到

- c4 Mount Sinai 原页 403（fetch）与 opencli 正文不全；期刊页 Lancet Digital Health 未尝试（403 不绕过）。
- c7 议会页 Cloudflare 质询（fetch）与 404（opencli）。
- C8 WSJ 付费墙，未访问；CNBC、Bloomberg 原文未取到。
- C3 X 11-28 拆解帖：未找到。
- C2 Hugging Face 回应：未找到。
- C1 Knuth 页无日期，只能以 HN 发帖时刻作为线索（不是页面时间）。

## 假设

- C4 的 47.6% 与 35% 原句取自 WebFetch 摘录，视为待原页核对。
- C5 的 HN 帖时“11-29 01:26”按 barking 输出的北京时间记。
- 搜索摘要中的数字（C8 的 67%、92.2%、$35B/$45B）只作线索，不进入正文。
