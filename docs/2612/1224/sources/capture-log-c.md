# 1224 期取证抓取记录（C 组：速览一手核验）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证由主执行方（Qoder / MiniMax 家族）直接完成，未派子代理。本组不截图。
- **工具**：`cargo run --release --manifest-path tools/barking/Cargo.toml -- fetch`；公开页直接抓取，未登录、未绕过任何质询，未运行会读取本机浏览器 Cookie 的工具。两条社交原帖取自公开镜像接口 `api.fxtwitter.com`（无需登录）。
- **机器日志**：`c-list.tsv`–`c-list4.tsv`、`c-fetch-log.jsonl`（16 条：14 条 ok、2 条 blocked）。C2 的原帖存档在 B 组清单内（`b-musk-grok48-fxtwitter.json`），抓取记录见 `capture-log-b.md`。
- **超 1 MB**：`c-openai-eci.html` 2,009,208 B 超 1 MiB（1,048,576 B），原件走 OpenList，不入 Git；派生文本 `c-openai-eci.txt` 37,719 B / 559 行未超。其余均未超。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `c-glm54-hf` | https://huggingface.co/zai-org/GLM-5.4 | 2026-12-26 02:49:24 | 200 | 505,298 | 12,386 B / 412 行 | ok；L1，`License: other`（L102）、`754B params`（L332）；存档文本内无模型卡正文 |
| `c-vllm-glm54` | https://vllm.ai/blog/2026-12-23-glm54-day0 | 2026-12-26 02:49:24 | 200 | 202,089 | 22,005 B / 326 行 | ok；L3，页面署期 `December 23, 2026`（L16）；参数、上下文、层结构、吞吐、昇腾单机限制见 L48–L184 |
| `c-openai-eci` | https://openai.com/index/research-acceleration-jagged-frontier/ | 2026-12-26 02:49:24 | 200 | 2,009,208 | 37,719 B / 559 行 | ok；L1，页内 `Update on December 23, 2026`（L70）；HTML 超 1 MiB 走 OpenList |
| `c-leanslop-cosign` | https://mathandcobb.org/cosign/ | 2026-12-26 02:49:24 | 200 | 19,783 | 11,819 B / 77 行 | ok；L1（公开信本身），关键句 L35、L51、L61、L63；签名列表由脚本加载（L25 `Loading signatures…`），签名数未核实 |
| `c-socradar-artex` | https://socradar.io/blog/artex-ai-pentest-consoles-us | 2026-12-26 02:49:24 | 403 | 5,380 | — | blocked：Cloudflare 质询，未绕过 |
| `c-aihot-openai-voice` | https://aihot.virxact.com/items/lqfl06ja8j1nna6e8q788ivg4 | 2026-12-26 02:49:32 | 200 | 56,541 | 2,711 B / 93 行 | ok；聚合站（L5），仅作线索 |
| `c-aihot-grok48` | https://aihot.virxact.com/story/5c9176b1-a1bf-4c9f-b2fb-2c081d1ff28c | 2026-12-26 02:49:38 | 200 | 63,624 | 3,564 B / 124 行 | ok；聚合站（L5），仅作线索 |
| `c-aihot-nvidia-70b` | https://aihot.virxact.com/items/akp9bo6ipq1yvb7esr0ovmb8z | 2026-12-26 02:49:39 | 200 | 53,568 | 4,493 B / 93 行 | ok；聚合站（L5），仅作线索 |
| `c-aihot-venus` | https://aihot.virxact.com/items/qeo4xzr1jnr7j1drko0skwzzt | 2026-12-26 02:49:44 | 200 | 79,518 | 11,715 B / 743 行 | ok；聚合站（L5），仅作线索 |
| `c-aihot-glm54` | https://aihot.virxact.com/items/hxbj8e55vff0f2q7icfaqk9yr | 2026-12-26 02:49:45 | 200 | 59,397 | 3,127 B / 100 行 | ok；聚合站（L5），仅作线索 |
| `c-ithome-nvidia` | https://www.ithome.com/1/046/558.htm | 2026-12-26 02:52:09 | 200 | 24,564 | 6,348 B / 144 行 | ok；IT之家转述 CNBC（L5），未取得 CNBC 原文与英伟达 10-Q，**不进速览** |
| `c-venus-hf` | https://huggingface.co/inclusionAI/Agent-Venus-125BA6B | 2026-12-26 02:52:10 | 200 | 291,491 | 20,269 B / 1,100 行 | ok；L1，`License: qwen-community-1.0`（L120） |
| `c-cyberscoop-artex` | https://cyberscoop.com/exposed-servers-artex-ai-agents-target-us-government-defense-suppliers/ | 2026-12-26 02:52:10 | 200 | 121,233 | 16,581 B / 387 行 | ok；L4，By Greg Otto，`research published Wednesday`（L118）；关键句 L99、L118–L140 |
| `c-venus-gh` | https://github.com/inclusionAI/Agent-Venus | 2026-12-26 02:52:10 | 200 | 359,460 | 25,179 B / 1,132 行 | ok；L1，`Apache-2.0 license`（L208）、`Venus Team, Ant Group`（L309）、模型与跑分 L313–L392 |
| `c-socradar-research` | https://socradar.io/research/artex-agents-us-government-networks/ | 2026-12-26 02:52:19 | 403 | 5,424 | — | blocked：Cloudflare 质询（含 `_cf_chl_opt`），未绕过 |
| `c-openai-voice-fxtwitter` | https://api.fxtwitter.com/OpenAIDevs/status/2135893530501685493 | 2026-12-26 02:52:39 | 200 | 5,490 | — | ok；L1，JSON 存档，`created_at: Thu Dec 24 00:21:15 +0000 2026`；互动快照 18,363 赞 / 5,030,454 浏览；附一条演示视频，未下载、未存档 |

## 二、派生文件

- `c-openai-voice-fxtwitter.txt`：由 `/tmp/barking-1224/json2txt.py` 从同名 `.json` 存档逐字导出（作者、账号、`created_at`、互动快照、`tweet.text` 全文），未改字；导出目的是让 `barking digest` 与全文检索能覆盖一手正文。
- `c-digest.md`：`barking fetch … --digest` 生成的全文索引，导出上述文本后刷新为 14 份文本。

## 三、失败与未完成

- SOCRadar 一手报告两个 URL 均 Cloudflare 403，未绕过；ARTEX 条目只能按 L4（CyberScoop）写，扫描中“1 家确认被攻破、2 家未授权访问、2 家确认暴露、167 家只在目标名单”未取得原文，不写入正文与速览。
- `c-openai-voice-fxtwitter` 的演示视频未下载（`video.twimg.com` 链接仅记录，未取用）。
- 未抓取 Agent-Venus 技术报告 arXiv 2612.39625（速览不引跑分细项）。
- Leanslop 联署人数未核实（签名列表由脚本加载）。
- 未取得 CNBC 原文与英伟达 10-Q，英伟达投资条目排除。
