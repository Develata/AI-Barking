# 0101 期 A 组抓取与截图日志（capture-log-a）

- 执行：独立取证会话（模型 Claude Fable 5.2），北京时间 2027-01-01（本机 UTC+8，北京时间＝本机时间）。
- 工具：`tools/barking/target/release/barking`（fetch / digest / heat / shot），未重新 `cargo build`。
- 只采公开材料；未登录、未互动；付费墙未绕过；未绕过 CAPTCHA 或签名校验；未运行读取本机浏览器 Cookie 的工具。
- 存档文件名前缀由工具生成（`sources/a-<name>.*`）；清单里的 name 不带 `a-`。主执行方已抓的 `a-a-sift-support.*` 保留原样，本组未重抓、未覆盖、未删除。

## 1. 网页与接口存档（`barking fetch`，日志 `sources/a-fetch-log.jsonl`）

| 北京时间 | name | URL | 工具 | 结果 |
|---|---|---|---|---|
| 20:38:55 | a-sift-support（主执行方） | https://support.claude.com/en/articles/19350237-chat-titles-and-location-data-erroneously-shared-with-our-fraud-prevention-provider | barking fetch | ok，200，213,320 字节，sha256 9e253fc9…adf2 |
| 20:46:57 | bellamy-readme | https://raw.githubusercontent.com/DavidBellamy/claude-sift-beacon-evidence/main/README.md | barking fetch | ok，200，3,089 字节 |
| 20:46:57 | bellamy-repo-api | https://api.github.com/repos/DavidBellamy/claude-sift-beacon-evidence | barking fetch | ok，200，6,491 字节（JSON） |
| 20:46:57 | trust-subprocessors | https://trust.anthropic.com/subprocessors | barking fetch | **blocked**：HTTP 200 但正文仅 20 个非空白字符（Vanta 单页应用，需 JavaScript）。未绕过，见第 4 节 |
| 20:46:58 | umber-finch | https://support.claude.com/en/articles/19289096-removing-a-fraud-prevention-test-from-claude | barking fetch | ok，200，224,237 字节 |
| 20:46:58 | post-en-163 | https://www.163.com/dy/article/LFI9A9420511B8LM.html | barking fetch | ok，200，190,832 字节 |
| 20:46:58 | sina-post-cn | https://wap.cj.sina.cn/pc/7x24/5314362 | barking fetch | ok，200，5,671 字节 |
| 20:46:58 | toms-sift | https://www.tomshardware.com/tech-industry/cyber-security/claude-desktop-sent-plaintext-chat-titles-to-third-party-tracker-sift-through-a-cloaked-subdomain-telemetry-included-hardware-details-timestamps-and-chat-urls-with-zero-exemptions-for-enterprise-customers | barking fetch | ok，200，1,905,369 字节（**>1 MB**） |
| 20:46:59 | bi-sift | https://www.businessinsider.com/anthropic-collected-sent-user-data-to-vendor-for-2-years-2026-12 | barking fetch | ok，200，402,249 字节；付费墙未绕过，存档含可见段落 |
| 20:47:00 | cnyes-sift | https://news.cnyes.com/news/id/6711115 | barking fetch | ok，200，227,768 字节 |
| 20:47:01 | sohu-sift | https://www.sohu.com/a/1122718034_130887 | barking fetch | ok，200，30,581 字节 |
| 20:47:01 | ifeng-sift | https://news.ifeng.com/c/8zKrAAJuzJj | barking fetch | ok，200，225,385 字节 |
| 20:47:04 | aihot-home | https://aihot.news/ | barking fetch | ok，200，312,188 字节 |
| 20:47:04 | aihot-hot | https://aihot.news/hot | barking fetch | ok，200，312,925 字节 |
| 20:48:02 | huxiu-sift | https://www.huxiu.com/article/4919096.html | barking fetch | **failed**：未取得响应，请求超时（预算不足，未重试）。留下 `sources/a-huxiu-sift.headers` 空壳，未删除 |
| 20:48:49 | bi-apology | https://www.businessinsider.com/anthropic-staffer-apology-claude-desktop-test-2026-12 | barking fetch | ok，200，405,305 字节；付费墙未绕过 |
| 20:48:50 | story-sift | https://aihot.news/story/495b3317-b5db-4630-aea2-d05b6bd04e6f | barking fetch | ok，200，73,527 字节 |
| 20:48:55 | story-apology | https://aihot.news/story/04dfcb3a-9bea-416c-a139-98388dbd2128 | barking fetch | ok，200，77,692 字节 |
| 20:49:02 | huxiu-sift-b | https://www.huxiu.com/article/4919096.html | barking fetch | ok，200，139,375 字节（换 name 重抓，未删旧空壳） |
| 20:49:18 | aihot-item-apology | https://aihot.news/items/th0gh5mso7daz27hdl1hs9fve | barking fetch | ok，200，52,299 字节（含原推链接与英文原文） |
| 20:49:24 | fx-anthropic-2138823724597948788 | https://api.fxtwitter.com/AnthropicAI/status/2138823724597948788 | barking fetch | ok，200，6,357 字节（公开镜像 JSON，无抓取者身份参数） |
| 20:50:34–36 | hn-item-51141937 / 51141938 / 51130170 / 51128617 / 51143717 / 51134890 | https://hn.algolia.com/api/v1/items/<id> | barking fetch | 全部 ok，200；51134890 为 313,878 字节 |

`barking digest` 随每次抓取刷新（20:48:02、20:49:10、20:49:23、20:50:33），最终 `sources/a-digest.md`：17 份文本、3 组关键词（Sift;Sift Science／2024;2026／chat titles;location）。结果表内 1 条 blocked、1 条 failed 已按要求逐条核过原文。

## 2. 热度（`barking heat`）

| 北京时间 | 命令 | 结果 |
|---|---|---|
| 20:49:34 | `barking heat docs/2701/0101 a --hn "Claude Sift" --hn "Anthropic privacy" --hn "chat titles" --hn "Rahul Patil" --hn "Sift beacon" --hn "Anthropic Sift chat titles"` | 写入 `sources/a-heat.json`（HN 6 组、Reddit 0 组、条目 0 个、0 失败）。"Rahul Patil" 与 "Anthropic Sift chat titles" 命中 0 条 |
| 20:49 前后 | `cp sources/a-heat.json sources/a-heat1.json` | 备份副本（内容与 `a-heat.json` 相同；后续重跑被拒，故保留） |
| 20:50 | 第二次 `barking heat … --item 51141937 …` | **被工具拒绝**：`sources/` 下已有 `a-heat.json`，拒绝覆盖。改用 `barking fetch` 存档 6 个 HN 条目 JSON（`a-hn-item-*.json`），未删除任何文件 |
| 20:52 | 直接查询 `https://hn.algolia.com/api/v1/search?query=businessinsider anthropic data&tags=story`（curl） | 找到 Business Insider 条目 51143717（30 分／4 评，2027-01-01T06:52:09Z），已存档 |

## 3. 截图（`barking shot`）

失败与绕行说明（如实记录）：

1. `shot page <网络 URL>`（Sift 文档，20:51 两次，含一次在沙箱外重试）：**失败**，`Chrome 断开了调试连接`。手动启动 Chrome 复现：`sandbox initialization failed: Operation not permitted` → GPU 进程退出 → `GPU process isn't usable. Goodbye.`。即本环境 Chrome 无法初始化自身沙箱。
2. `barking` 按设计拒绝对网络页使用 `--no-sandbox`（`src/shot.rs:493`），本组**未绕过该限制**。
3. 采用工具允许的路径：`shot render file://<已存档 HTML> --chrome-arg=--no-sandbox`（仅 file:// 本地页面可用），再 `lines`（Tesseract OCR）定位、`stack`/`crop` 裁切。CSS 由网络加载、JS 未执行；**图像不是实时原页截图**，内容与存档页逐字一致。
4. `barking sheet`（批量联系表）**失败**：同样因 Chrome 沙箱；残留 `/var/folders/…/barking-sheet-5275/sheet-1.html`。改为逐张 `ViewImage` 核对。
5. 裁图来自 OCR（`--from`），未生成 `sources/text-layer/*.tsv`。

| 北京时间 | 动作 | 输入 | 产出 |
|---|---|---|---|
| 20:53:55 | render | `file://…/sources/a-a-sift-support.html` | 临时图 `sift-support-offline.png`（1400×3200） |
| 20:54:11 | lines（OCR） | 同上 | 44 行 |
| 20:54:38 | stack | 框 [0,180,1400,500]＋[0,1095,1400,1500] | `images/a-01-sift-title-surfaces.png`（**第二段顶行被裁半行，备选**） |
| 20:54:57 | stack | 框 [0,180,1400,500]＋[0,1118,1400,1500] | `images/a-02-sift-surfaces.png`（首选批注底图，A1） |
| 20:54:57 | stack | 框 [0,180,1400,500]＋[0,1700,1400,1850] | `images/a-03-sift-location.png`（首选批注底图，A2） |
| 20:54:58 | crop | 锚点 "Chat titles. In most cases these are short summaries" → "Full conversations were not" | `images/a-04-sift-chat-titles.png`（**下沿压到下一行，备选**） |
| 20:54:59 | crop | 锚点 "What happens next" → "further updates." | `images/a-05-sift-what-next.png` |
| 20:55:12 | crop | 同 a-04，`--pad-bottom 4` | `images/a-06-sift-chat-titles.png`（A4 用，下沿不压行） |
| 20:55:20 | render | `file://…/sources/a-umber-finch.html` | 临时图 `umber-finch-offline.png`（1400×5200） |
| 20:55:22 | render | `file://…/sources/a-aihot-item-apology.html` | 临时图 `aihot-apology-offline.png`（1400×5200） |
| 20:55:26 | render | `file://…/sources/a-bi-sift.html` | 临时图 `bi-sift-offline.png`（1400×5200，正文被截断） |
| 20:55:41 | stack | 框 [0,180,1400,500]＋[0,1960,1400,2240] | `images/a-07-umber-finch-scope.png`（A3） |
| 20:55:49 | stack | 框 [0,2240,1400,2540]＋[0,3100,1400,4200] | `images/a-08-apology-aihot.png`（A5，AIHOT 条目页，非 X 原站） |
| 20:56:14 | render | `file://…/sources/a-bi-sift.html`，`--height 6000` | 临时图 `bi-sift-offline2.png`（1400×12000） |
| 20:56:23 | stack | 框 [0,4650,1400,5010]＋[0,7230,1400,8290] | `images/a-09-bi-headline.png`（A6／A9，BI 标题与前六段） |

全部出图记录在 `sources/a-shots-log.jsonl`。候选编号 01–09 已用；10–12 未出图（子处理商名单页无法渲染、致歉帖 X 原站需登录、其余为备选未做）。

## 4. 未取得与失败项

- **子处理商名单页**（A7）：`trust.anthropic.com/subprocessors` 直接抓取 blocked（Vanta SPA）。进一步核查：页面数据走 GraphQL，`POST https://trust.anthropic.com/graphql` 返回 `{"errors":[{"message":"Missing \`signature\` or \`signedAt\`"}]}`（HTTP 400），需客户端签名；**未绕过签名校验**。名单原文仅以「搜索引擎返回的该页渲染文本」形式记录在 `evidence-a.md`，并用 Tom's Hardware 与 Bellamy README 两处转述交叉印证；列出时间官方未给。
- **致歉帖 X 原站**：未直接打开（需登录）；原文经公开镜像 `api.fxtwitter.com` 与 AIHOT 条目页取得，两者文本一致。
- **Business Insider 两篇**：付费墙未绕过，仅存档可见段落与标题。
- **实时原页截图**：本环境 Chrome 沙箱不可用，全部截图改为离线渲染存档 HTML（见第 3 节）。
- **`barking heat` 第二次运行**（补 `--item`）：工具拒绝覆盖 `a-heat.json`，未删除，改为 fetch 存档条目 JSON。

## 5. 待清理与需注意的文件

仓库外临时文件（本组创建，均可删）：

- `/tmp/a-list.tsv`、`/tmp/a-list2.tsv`、`/tmp/a-list3.tsv`、`/tmp/a-list4.tsv`、`/tmp/a-list5.tsv`（存档清单）
- `/tmp/a-vanta/`（`page.html`、`index-trust-report-DCFbUn7d.js`、`shared-packages-C8ZaVqca.js`、`vendor-services-bqjqORSD.js`）
- `/tmp/chrome-test/`、`/tmp/chrome-test2/`、`/tmp/chrome-out.log`、`/tmp/chrome-err.log`、`/tmp/chrome-out2.log`、`/tmp/chrome-err2.log`（Chrome 诊断）
- `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-shot/27010101-a/`（render 中间图与 Chrome 日志）
- `/var/folders/hp/f92qcyq13vl60r97clcqkv8w0000gn/T/barking-sheet-5275/`（sheet 失败残留 HTML）

仓库内需注意：

- `sources/a-toms-sift.html` **1,905,369 字节（>1 MB）**，本组唯一超 1 MB 的文本。
- `sources/a-heat1.json` 与 `sources/a-heat.json` 内容相同（备份副本，工具拒绝覆盖后保留），可由主执行方决定是否去掉其一。
- `sources/a-huxiu-sift.headers` 为首次抓取失败留下的空壳（120 字节），正文另存于 `a-huxiu-sift-b.*`。
- 未触碰 `docs/2612/1231/`；未写正文、未改 `cards.toml`、未提交、未推送、未删除任何文件。
