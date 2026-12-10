# 1209 期 D 组（速览）抓取日志

执行方：Gemini 3 Pro（Antigravity 子代理）。所有时间均为北京时间（UTC+8）。完整机读抓取日志见 `d-fetch-log.jsonl`，热度机读文件见 `d-heat.json`、`d-extra-heat.json` 及 `d-hn-*.json`。

## 一、网页与 API 存档（`barking fetch` / `curl`）

| 时间（北京） | 编号 | URL | 工具 | 结果 | 存档文件 | 备注 |
|---|---|---|---|---|---|---|
| 12-11 01:59 | D1 | https://www.swissre.com/reinsurance/insights/waymo-safety.html | `barking fetch` | 200 ok | `d-d1-swissre.html/.txt/.headers` | 140 KB，624 行文本 |
| 12-11 01:59 | D1 | https://waymo.com/blog/2026/12/swissre220milestudy/ | `barking fetch` | 200 ok | `d-d1-waymo.html/.txt/.headers` | 86 KB，233 行文本 |
| 12-11 01:59 | D2 | https://github.com/QwenLM/Qwen-SVG | `barking fetch` | 200 ok | `d-d2-qwen-svg.html/.txt/.headers` | 259 KB，440 行文本 |
| 12-11 01:59 | D2 | https://raw.githubusercontent.com/QwenLM/Qwen-SVG/main/README.md | `barking fetch` | 200 ok | `d-d2-qwen-svg-readme.txt/.headers` | 15 KB，122 行文本 |
| 12-11 02:00 | D2 | https://api.github.com/repos/QwenLM/Qwen-SVG | `barking fetch` | 200 ok | `d-d2-qwen-svg-api.json/.headers` | 6.3 KB，确认 `license: null`、创建时间 |
| 12-11 02:01 | D2 | https://api.github.com/repos/QwenLM/Qwen-SVG/commits?per_page=5 | `barking fetch` | 200 ok | `d-d2-qwen-svg-commits.json/.headers` | 24 KB，确认最新提交时刻 |
| 12-11 02:01 | D2 | https://api.github.com/repos/QwenLM/Qwen-SVG/releases | `barking fetch` | 200 ok | `d-d2-qwen-svg-releases.json/.headers` | 5 B，空数组 `[]` |
| 12-11 02:01 | D2 | https://qwen.ai/blog?id=qwen-svg | `barking fetch` | 200 blocked | `d-d2-qwen-blog.html/.headers` | 正文仅 27 非空白字符（SPA 需 JS 渲染）；主事实已由 GitHub README 与 API 覆盖，未再开浏览器 |
| 12-11 01:59 | D3 | https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-transcribe-1/ | `barking fetch` | 200 ok | `d-d3-gemini-transcribe.html/.txt/.headers` | 470 KB，930 行文本 |
| 12-11 01:59 | D4 | https://blog.google/innovation-and-ai/technology/developers-tools/google-ai-ultra-eligible-coding-agents/ | `barking fetch` | 200 ok | `d-d4-ultra-agents.html/.txt/.headers` | 437 KB，893 行文本 |
| 12-11 01:59 | D5 | https://github.com/facebookresearch/universal-brain | `barking fetch` | 200 ok | `d-d5-universal-brain-gh.html/.txt/.headers` | 310 KB，671 行文本 |
| 12-11 01:59 | D5 | https://raw.githubusercontent.com/facebookresearch/universal-brain/main/README.md | `barking fetch` | 200 ok | `d-d5-universal-brain-readme.txt/.headers` | 13 KB，170 行文本 |
| 12-11 01:59 | D5 | https://huggingface.co/facebook/universal-brain-base | `barking fetch` | 200 ok | `d-d5-universal-brain-hf.html/.txt/.headers` | 141 KB，359 行文本 |
| 12-11 02:00 | D5 | https://api.github.com/repos/facebookresearch/universal-brain | `barking fetch` | 200 ok | `d-d5-universal-brain-api.json/.headers` | 7.5 KB，确认 MIT 协议与创建时间 |
| 12-11 01:59 | D6 | https://bfl.ai/blog/black-forest-labs-acquires-mimic-robotics | `barking fetch` | 200 ok | `d-d6-bfl-mimic.html/.txt/.headers` | 211 KB，88 行文本 |
| 12-11 02:01 | D6 | https://bfl.ai/robotics | `barking fetch` | 200 ok | `d-d6-bfl-robotics.html/.txt/.headers` | 241 KB，168 行文本 |
| 12-11 02:01 | D6 | https://api.fxtwitter.com/status/2122343940653224018 | `barking fetch` | 200 ok | `d-d6-mimic-robolab-fx.json/.headers` | 6.6 KB，mimic 官方 RoboLab 帖原文（无抓取者信息） |
| 12-11 02:01 | D6 | https://www.globenewswire.com/news-release/2026/12/10/3418852/0/en/black-forest-labs-acquires-mimic-robotics-to-unite-frontier-ai-research-and-real-world-robot-deployment.html | `barking fetch` / `curl` | 403 blocked | `d-d6-bfl-globenewswire.html/.headers`（及测试文件 `d-d6-globenewswire-ua.html`，列待删） | 两次请求均 403 Forbidden，记失败 |
| 12-11 01:59 | D7 | https://status.pipedream.com/incidents/b0z0nrj3gdk9 | `barking fetch` | 200 ok | `d-d7-pipedream.html/.txt/.headers` | 73 KB，179 行文本 |
| 12-11 01:59 | D8 | https://blog.google/innovation-and-ai/technology/xr-ar/google-intelligent-eyewear-on-shelf/ | `barking fetch` | 200 ok | `d-d8-google-eyewear.html/.txt/.headers` | 438 KB，920 行文本 |
| 12-11 02:01 | D8 | https://blog.google/innovation-and-ai/technology/xr-ar/google-intelligent-eyewear-collections-pre-order/ | `barking fetch` | 200 ok | `d-d8-google-eyewear-preorder.html/.txt/.headers` | 474 KB，955 行文本（回溯价格与型号） |
| 12-11 01:59 | D9 | https://allenai.org/blog/google-cloud-neurips | `barking fetch` | 200 ok | `d-d9-ai2-olmo.html/.txt/.headers` | 1.1 MB HTML（本地原件不入库），11 KB / 211 行文本 |
| 12-11 02:00 | D10 | https://support.claude.com/en/articles/18324300-get-started-with-claude-sheets | `barking fetch` | 200 ok | `d-d10-claude-sheets.html/.txt/.headers` | 236 KB，265 行文本 |
| 12-11 01:59 | D11 | https://openrouter.ai/announcements | `barking fetch` | 200 ok | `d-d11-openrouter-index.html/.txt/.headers` | 59 KB，221 行文本（定位实际文章 URL） |
| 12-11 02:00 | D11 | https://openrouter.ai/blog/insights/what-are-claude-skills/ | `barking fetch` | 200 ok | `d-d11-openrouter-skills.html/.txt/.headers` | 91 KB，368 行文本 |

## 二、热度采样（`barking heat`）

| 时间（北京） | 命令 | 结果 | 输出文件 |
|---|---|---|---|
| 12-11 02:00 | `barking heat docs/2612/1209 d --item 50837516 50841026 50830140 50832741 --hn ... --reddit ...` | HN 7 组查询 + 4 个条目全部成功；Reddit 11 组查询均被 `old.reddit.com/login/` 拦截返回 HTML（记入 `errors`） | `d-heat.json`、`d-hn-50837516.json`、`d-hn-50841026.json`、`d-hn-50830140.json`、`d-hn-50832741.json` |
| 12-11 02:02 | `barking heat docs/2612/1209 d-extra --hn "Waymo 220" "Swiss Re Waymo" "What Are Claude Skills" "mimic robotics" "Claude Sheets"` | HN 5 组补充查询全部成功 | `d-extra-heat.json` |

## 三、失败与未抓项汇总

1. **GlobeNewswire D6 通稿**（`https://www.globenewswire.com/news-release/2026/12/10/3418852/...`）：`barking fetch` 与 `curl`（浏览器 UA）均返回 `403 Forbidden`，按“失败两次记失败”原则停止重试。
2. **Qwen-SVG 官方博客页**（`https://qwen.ai/blog?id=qwen-svg`）：HTTP 200 但为 SPA 壳（仅 27 非空白字符），未再开浏览器渲染，核心事实已由 GitHub 官方 README 与 API 完整核实。
3. **Reddit 全组热度查询**（11 组）：`old.reddit.com/search.json` 全部 302 跳转至登录页返回 HTML，已如实记入 `d-heat.json` 的 `errors`。
4. **D10 Ado Kukic 公开帖**：经 Web 搜索未定位到对应电子表格 Beta 的公开帖 URL，已以 L1 官方帮助中心文档 `support.claude.com/en/articles/18324300-get-started-with-claude-sheets` 完成核验。
