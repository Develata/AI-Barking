# 1223 期取证抓取记录（B 组：荷兰阿姆斯特丹地区法院禁售 Meta 智能眼镜）

- **时间口径**：未特别说明均为北京时间（UTC+8，本机时区）。取证由主执行方（Qoder / MiniMax 家族）直接完成，未派子代理。
- **工具**：`barking fetch`、`barking shot`、`curl`（仅用于 `data.rechtspraak.nl` 的 XML）；公开页直接抓取，未登录、未绕过任何质询，未运行会读取本机浏览器 Cookie 的工具。
- **机器日志**：`b-list.tsv`、`b-fetch-log.jsonl`（7 条：6 条 ok、1 条 blocked）、`b-shots-log.jsonl`。
- **内部风控标记**：外国法院裁决。正文与卡片只做中性转述，写清主张者（阿姆斯特丹地区法院临时救济法官）、裁决范围、罚款起算日与上诉进展，不加评论；正文与卡片自有文字不出现境外平台名（原文截图与存档保留原名）。
- **超 1 MB**：`b-consumentenbond-uitspraak.html` 1,009,464 B，未超 1 MiB（1,048,576 B）；最大派生文本 `b-rbams-12601-ruling.txt` 68,841 B，未超。

## 一、文本抓取（`barking fetch`）

| 存档名 | URL | 时间（北京） | HTTP | HTML 字节 | txt 字节 / 行 | 结果与备注 |
|---|---|---|---|---|---|---|
| `b-rbams-press` | https://www.rechtspraak.nl/organisatie-en-contact/organisatie/rechtbanken/rechtbank-amsterdam/nieuws/2026/12/verkoop-meta-bril-in-nederland-verboden | 2026-12-25 01:48:15 | 200 | 186,251 | 8,559 B / 95 行 | ok；法院新闻稿，`Laatst gewijzigd op: 24 december 2026 om 15:25`（L22） |
| `b-rbams-12601` | https://data.rechtspraak.nl/uitspraken/content?id=ECLI:NL:RBAMS:2026:12601 | 2026-12-25 01:48:15 | 200 | 43,458 | 230 B / 10 行 | **日志记 ok，但内容是 F5/TSPD 人机校验页，不是判决正文**（见下） |
| `b-rbams-12602` | https://data.rechtspraak.nl/uitspraken/content?id=ECLI:NL:RBAMS:2026:12602 | 2026-12-25 01:48:15 | 200 | 47,387 | 230 B / 10 行 | 同上 |
| `b-consumentenbond-uitspraak` | https://www.consumentenbond.nl/nieuws/2026/verbod-op-camerabril-van-meta-consumentenbond-ontzettend-blij-met-uitspraak | 2026-12-25 01:48:21 | 200 | 1,009,464 | 24,569 B / 683 行 | ok；原告方新闻稿，`datePublished":"2026-12-24T12:17:00"`；当事人陈述，正文未采用其评价 |
| `b-cls-meta-glasses` | https://www.cls.cn/detail/2572158 | 2026-12-25 01:48:14 | 200 | 22,131 | 4,852 B / 103 行 | ok；财联社（L4），Meta 上诉声明的转述来源 |
| `b-ithome-meta-glasses` | https://www.ithome.com/html/it/1047182.htm | 2026-12-25 01:48:18 | 200 | 24,401 | 5,572 B / 144 行 | ok；IT之家（L4），存档备查，正文未引用 |
| `b-toutiao-meta-glasses` | https://m.toutiao.com/article/7722865021881860659/ | 2026-12-25 01:48:15 | 200 | 72,914 | 无（正文 0 个非空白字符） | **blocked**：需 JavaScript 渲染，未重试、未绕过；其“三道合计最高 3000 万”口径已由两份判决主文直接推出，不需要该来源 |

### `data.rechtspraak.nl` 的人机校验与 curl 补抓

`barking fetch` 的固定 Chrome UA（`tools/barking/src/fetch.rs` 的 `USER_AGENT`）在 `data.rechtspraak.nl` 触发 F5/TSPD 人机校验：HTTP 200、HTML 43,458 B / 47,387 B，派生 `.txt` 各 230 B，日志却记为 `ok`。改用 `curl -H "User-Agent: barking-archive/1.0"` 抓取同一 URL 的 XML 并在本地派生文本：

| 存档名 | 来源 | 字节 / 行 | 说明 |
|---|---|---|---|
| `b-rbams-12601.xml` | curl 抓 `data.rechtspraak.nl`（ECLI:NL:RBAMS:2026:12601） | 98,807 B / 1174 行 | 判决正文原件（`Vonnis in kort geding van 24 december 2026`，C/13/795186 / KG ZA 26-899） |
| `b-rbams-12601-ruling.txt` | 由 XML 本地派生 | 68,841 B / 412 行 | 判决正文文本，核对表行号以此为准 |
| `b-rbams-12602.xml` | curl 抓 `data.rechtspraak.nl`（ECLI:NL:RBAMS:2026:12602） | 74,130 B / 894 行 | 判决正文原件（C/13/795193 / KG ZA 26-901） |
| `b-rbams-12602-ruling.txt` | 由 XML 本地派生 | 52,073 B / 308 行 | 判决正文文本，核对表行号以此为准 |

两份人机校验页（`b-rbams-12601.{html,headers,txt}`、`b-rbams-12602.{html,headers,txt}`）保留为存档，如实记录抓取障碍，不当作判决正文使用。

## 二、截图（`barking shot`）

| 动作 | 名称 | 说明 | 结果 |
|---|---|---|---|
| page | `rbams-press` | 直接截 `rechtspraak.nl` 新闻页（700 CSS px，DPR 2，DevTools capture with DOM text layer） | 返回 Akamai `Access Denied`（words=17、blocks=4），弃用 |
| render | `b-press` | `file://` 打开 `b-rbams-press-reflow.html`（720 CSS px，DPR 2，`--no-sandbox`） | 1440×2200 → 1440×2500（末次为定稿） |
| render | `b-dictum` | `file://` 打开 `b-rbams-dictum-reflow.html`（720 CSS px，DPR 2，`--no-sandbox`） | 1440×3000 |
| lines | `b-press` / `b-dictum` | Tesseract OCR 文字层（无 DOM 文字层） | 22 行 / 30 行 |
| crop | `b-press` → 临时 `b-ban-dwangsom.png` | 盒 [0,77,1440,665]；锚点 `Verkoop Meta-bril in Nederland verboden` → `duizend euro per dag, met een maximum van 10 miljoen euro betalen.` | 1440×588；**未采用**（见下） |
| crop | `b-dictum` → 临时 `b-dictum.png` | 盒 [0,408,1440,1756]；锚点 `5.1. verbiedt MPT Ltd met onmiddellijke ingang` → `een maximum van € 10.000.000 is bereikt,` | 1440×1348；**未采用**（见下） |
| page | `b-press-page` | `file://` 打开同一份 `b-rbams-press-reflow.html`（720 CSS px，DPR 2，DevTools capture with DOM text layer，`--no-sandbox`） | 1440×2500，250 词、22 行、6 块 |
| page | `b-dictum-page` | `file://` 打开同一份 `b-rbams-dictum-reflow.html`（同上） | 1440×3000，303 词、18 块 |
| cropbox | `b-press-page` → `images/ban-dwangsom-raw.png` | 像素盒 [0,77,1440,665]（与上一轮同框） | 1440×588；文字层 `sources/text-layer/ban-dwangsom-raw.tsv`（102 词） |
| cropbox | `b-dictum-page` → `images/dictum-raw.png` | 像素盒 [0,408,1440,1756]（与上一轮同框） | 1440×1348；文字层 `sources/text-layer/dictum-raw.tsv`（241 词） |
| page | `b-press-page2` | `file://` 打开改过日期行的同一份 `b-rbams-press-reflow.html`（720 CSS px，DPR 2，DevTools capture with DOM text layer，`--no-sandbox`） | 1440×2500，247 词、22 行、6 块 |
| page | `b-dictum-page2` | `file://` 打开补回 5.1 第二句并加宽文本区的 `b-rbams-dictum-reflow.html`（同上） | 1440×3000，328 词、18 块 |
| cropbox | `b-press-page2` → `images/ban-dwangsom-raw.png` | 像素盒 [0,77,1440,665]（框未变） | 1440×588；文字层 `sources/text-layer/ban-dwangsom-raw.tsv`（99 词） |
| cropbox | `b-dictum-page2` → `images/dictum-raw.png` | 像素盒 [0,336,1440,1653]（上移带回小标题 `De beslissing — de voorzieningenrechter`） | 1440×1317；文字层 `sources/text-layer/dictum-raw.tsv`（271 词） |

**底图改用 `shot page` + `cropbox` 重出（02:23）**：首轮 `render` + Tesseract 锚点裁切没有 DOM 文字层，`barking card` 只能对底图跑 OCR。实测 Tesseract 把荷兰语正文里的 `AI-modellen` 读成 `Al-modellen`、把 `Meta Ierland` 读成 `Meta lerland`，`ban-dwangsom` 第 1 条 quote 与 `dictum` 第 3 条 quote 定位失败；`dictum` 第 2 条原下划线 `tot een maximum van € 10.000.000 is bereikt` 在主文 5.3 与 5.6 各出现一次，本身不唯一。改用 `barking shot page`（同一份本地重排稿、同一 720 CSS px / DPR 2、同一裁切框）后底图带 DOM 文字层并写入 `sources/text-layer/`；`dictum` 三条 quote 相应去掉行首的条号（`5.1.`／`5.3.`／`5.4.`，条号在重排稿里是独立文本块，跨块会被拒），第 2 条下划线改为 `veroordeelt MPT Ltd … voor iedere dag of gedeelte daarvan`（唯一），译注强调改为“每违规一天或不足一天”。旧底图已备份后删除，未使用 `--force` 覆盖。

派生重排稿（非抓取所得）：

- `b-rbams-press-reflow.html`（2,600 B）：从 `b-rbams-press.txt` 逐字抽新闻稿标题、日期行、首段与「Inbreuk op persoonlijke levenssfeer」段，页脚注明“原文存档本地重排渲染，已去掉页面内术语释义气泡（2026-12-25）”。原页内联的术语释义气泡（如 `dwangsomBedraag dat iemand moet betalen…`）会被压平进派生文本并出现在截图里，故重排稿按清洗后的段落文字重建，未改原文字段。**03:22 改动**：日期行原为重排稿自拼的 `Rechtbank Amsterdam · Nieuws · 24 december 2026`，按异家族视觉复核第 1 轮意见改回存档原文 L25 的 `Amsterdam|24 december 2026`（`<span class="location">`＋`<span class="sep">`＋`<time>` 结构，新增 `.date .sep` 样式）。
- `b-rbams-dictum-reflow.html`（3,413 B）：从 `b-rbams-12601-ruling.txt` 逐字抽判决主文 5.1–5.6 与 5.11，加案号、当事人、日期与页脚“data.rechtspraak.nl/uitspraken/content?id=ECLI:NL:RBAMS:2026:12601 · 原文存档本地重排渲染（2026-12-25）”。**03:22 改动**：主文 5.1 补回第二句（`waarbij de door Offlimits en Firewall als productie 16 ingediende lijst van brillen die als Meta-bril moeten worden aangemerkt, zal worden aangehecht aan dit vonnis,`）；`.wrap` 左右内边距由 36px 改为 16px 加宽文本区（底图高度 1348→1317，底图字号偏小的问题随之改善）。案号、当事人与日期仍保留在重排稿里，只是 03:22 的裁切框 [0,336,1440,1653] 从小标题起截，底图不含这三项，也不含 5.11 与页脚。

**底图按视觉复核第 1 轮意见重出（03:22）**：异家族复核指出 `08` 底图的日期行是重排稿自拼、`09` 底图裁掉了表头与 5.1 后半句（而 README 声称含案号、当事人、日期）。改完两份重排稿后用新截图名 `b-press-page2`、`b-dictum-page2` 重新 `shot page`（避免覆盖旧截图），再 `cropbox` 重出 `images/ban-dwangsom-raw.png`（99 词）与 `images/dictum-raw.png`（271 词）；旧底图与旧文字层备份到 `/tmp/barking-1223-rebase/backup/` 后删除，未使用 `--force` 覆盖。重出后 `dictum` 第 2 条 quote 因「€」落在行末触发连续性校验而截短到 `… voldoet,`（`rects` 与 `underline` 互斥，无法改用 `rects`），上限口径由 `08` 卡第 2 条高亮承担。

一次 render 因 Chrome “Teardown watchdog expired; recording dump and terminating” 失败，原命令重试后成功；另有一次把 B 组重排稿误渲到 `a` 组临时目录，已按 `b` 组重渲。

## 三、缺口

- 未取得 Meta 官方上诉声明原文（仅有财联社转述，L4）；正文写“据财联社报道，Meta 表示将上诉”，不引用其“隐私保护远超任何智能手机”的比较性表述。
- 荷兰最高法院或上诉法院的后续程序信息：判决当日尚无。
- productie 16 型号清单附件未随判决公开下载，禁售型号只能按判决 r.o. 4.46 的文字表述转述。
