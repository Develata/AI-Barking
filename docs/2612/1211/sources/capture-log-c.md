# C 组抓取与截图日志（1211 期）

> 执行时间：2026-12-12 23:46–2026-12-13 00:55 北京时间（UTC+8，本机时区即 UTC+8，未做换算）。自动记录另见 `c-fetch-log.jsonl`、`c-shots-log.jsonl`、`c-heat.json`。本组只碰 `docs/2612/1211/` 下 `c-` 前缀文件与 `images/25-*`–`images/36-*`。

## 1. 批量存档（`barking fetch docs/2612/1211 c <清单>`）

**第一批**（清单 `sources/c-list1.tsv`，开始 2026-12-12 23:46:34）

| name | URL | 结果 | 备注 |
|---|---|---|---|
| reuters | https://www.reuters.com/business/retail-consumer/openai-sets-up-first-mainland-china-subsidiary-2026-12-11/ | 401 blocked（774 B） | 该 slug 亦不存在；正确路径为 `/world/china/…`，见 §2 |
| reuters-yomiuri | https://japannews.yomiuri.co.jp/news-services/reuters/20261212-363833/ | 202 blocked（0 个非空白字符） | 需 JS，未重试 |
| ithome | https://www.ithome.com/1/040/962.htm | 200 ok（24,172 B，148 行） | 12-12 15:49:43，转路透回应 |
| cna | https://www.cna.com.tw/news/acn/202612110286.aspx | 200 ok（118,573 B，601 行） | 中央社 12-11 22:18 |
| zaobao | https://www.zaobao.com.sg/news/china/story20261211-10141840 | 200 ok（180,297 B，436 行） | 发布 12-11 19:19，更新 12-12 19:34 |
| ltn | https://ec.ltn.com.tw/article/breakingnews/5670313 | 200 ok（146,361 B，242 行） | 自由财经 12-11 19:10 |
| ctee | https://www.ctee.com.tw/news/20261212700472-430704 | 200 ok（80,540 B，462 行） | 工商时报 12-12 13:30 |
| yahoo-proactive | https://finance.yahoo.com/technology/articles/openai-sets-first-mainland-china-152200746.html | 200 ok（908,261 B，630 行） | Proactive，`datePublished` 2026-12-11T15:22:00Z |
| quartz | https://qz.com/openai-first-mainland-china-subsidiary-supply-chain-121126 | 403 blocked（Cloudflare 质询） | 引 SCMP 的 74,864 美元换算，转引搜索结果 |
| maccus | https://maccus.fr/en/openai-china-subsidiary | 200 ok（107,818 B，245 行） | 二手汇总，含 Bonovich 职务与出资期限线索 |
| openai-countries | https://help.openai.com/en/articles/7947663-chatgpt-supported-countries | 200 ok（82,597 B，254 行） | 302 到 `…/chatgpt-and-openai-api-supported-countries-and-territories` |
| gsxt | https://www.gsxt.gov.cn/index.html | 521 failed（重试后仍 521） | 见 §3 一手入口尝试 |

**第二批**（`c-list2.tsv`，开始 23:52:30）

| name | URL | 结果 | 备注 |
|---|---|---|---|
| sina-cj | https://cj.sina.com.cn/articles/view/1905628462/7195952e01901sdmv | 200 ok（41,576 B，251 行） | 新浪财经头条，引公示系统 |
| ths | https://m.10jqka.com.cn/20261211/c682800466.shtml | 200 ok（66,144 B，340 行） | 同花顺，引天眼查 |
| straitstimes | https://www.straitstimes.com/business/companies-markets/openai-sets-up-first-mainland-china-subsidiary-as-it-expands-into-consumer-hardware | 200 ok（127,543 B，164 行） | 路透通稿全文（SPH 转载），Published Dec 11, 2026, 05:57 PM |
| aol | https://www.aol.com/articles/openai-sets-first-mainland-china-092647000.html | 200 ok（616,325 B，581 行） | 路透通稿全文，句子与 reuters.com 一致 |
| reuters-fortune | https://www.reuters.com/business/retail-consumer/openai-will-not-reveal-hardware-device-2026-planned-fortune-reports-2026-12-12/ | 401 blocked | 改由 investing.com 摘句（亦 403，最终用搜索结果与路透页 Read Next 时刻） |
| ithome-1211 | https://www.ithome.com/1/040/454.htm | 200 ok（24,794 B，144 行） | **关键**：12-11 14:52:02，含经营范围全文 |

**第三批**（`c-list3.tsv`，开始 23:53:17）

| name | URL | 结果 | 备注 |
|---|---|---|---|
| fortune | https://fortune.com/2026/12/11/openai-will-not-reveal-hardware-device-in-2026-as-planned-ceo-sam-altman-says-leaks-could-start-to-happen/ | 200 ok（473,100 B，265 行） | 全文可读，无付费墙；`datePublished` 2026-12-12T00:17:29Z |
| cna-aopl | https://www.cna.com.tw/news/aopl/202612120123.aspx | 200 ok（116,793 B，632 行） | 中央社 12-12 转 Fortune |
| thepaper | https://www.thepaper.cn/newsDetail_forward_34677657 | 200 ok（24,770 B，114 行） | 澎湃，引天眼查 |
| investing | https://au.investing.com/news/stock-market-news/openai-will-not-reveal-hardware-device-in-2026-as-planned-fortune-reports-4830554 | 403 blocked | Cloudflare |

## 2. 路透原稿（`barking fetch` 401，改浏览器）

- 23:57 用 `opencli browser --session reu` 打开 `/world/china/openai-sets-up-first-mainland-china-subsidiary-2026-12-11/`（先从站内搜索 `site-search/?query=Aolian Shanghai` 拿到正确路径，第一条猜测的 `/business/retail-consumer/…` 返回「We can't find that page」）。
- 正文由 `browser extract` + `browser eval`（`[data-testid=ArticleBody]` 的 innerText）取出，写入 `sources/c-reuters.txt`（3,210 B，含 url/title/headline/正文）。未截登录墙、未绕过任何付费限制（该文公开可读）。
- 时刻取自页面 JSON-LD：`datePublished 2026-12-11T09:26:57.527Z`、`dateModified 2026-12-12T03:13:23.467Z`；页面 `<time>` 显示「December 11, 2026 5:26 PM」。

## 3. 工商登记一手入口尝试（全部失败，逐条留痕）

| 时刻（北京） | 入口 | 动作 | 结果 |
|---|---|---|---|
| 23:59 | https://www.gsxt.gov.cn/index.html | `opencli browser --session gsxt` 打开 | 首页正常；`barking fetch` 直取 521 |
| 00:00 | 同上 | `fill #keyword "奥联（上海）供应链管理有限公司"` → `click #btn_query` | 点击成功（`click_method: cdp, hit: target`）但页面无任何反应 |
| 00:01 | 同上 | `eval` 检查 | 表单 `#search_form` POST 到 `/corp-query-search-1.html`，依赖 `#geetest_*` 隐藏域；`typeof window.initGeetest === "undefined"`（`gt.js` 未生效），滑块弹层无法出现 → 无法提交 |
| 00:03 | https://sh.gsxt.gov.cn/index.html | 同上 | 先显示 `Environment Checking`，6 秒后进入（页脚「主办单位：上海市市场监督管理局」）；同样 `initGeetest` undefined |
| 00:06 | https://www.creditchina.gov.cn/xinyongfuwu/?navPage=4 | 打开 | 「目前页面正在维护中，请稍后重试！」 |
| 00:08 | https://www.cods.org.cn/cods/dmcx/ | 填 `#checkContent` → 点搜索 | 跳 `https://ss.cods.org.cn/isearch`，提示「拖动滑块完成拼图」；未解（不作验证码绕过） |
| 00:10 | https://aiqicha.baidu.com/s?q=奥联（上海）供应链管理有限公司 | 打开 | 302 到登录页；按规则不登录，放弃 |

结论写入 `evidence-c.md` C1：**未找到一手来源**，登记项一律按「媒体引述公示系统」处理。

## 4. 截图（C 组 25–36）

工具：`barking shot page/render` 在本机仍不可用（见 §5），改用 `opencli browser screenshot`（视口 1280×723 CSS、`devicePixelRatio=2` → PNG 2560×1446，即 2 倍像素比），再以 `barking shot cropbox --from` / `stack` 按文字层坐标裁切，像素未缩放。坐标由页面 `getBoundingClientRect()` 读数得出，不猜框。

| 文件 | 尺寸 | 类别 | 来源 | 说明 |
|---|---|---|---|---|
| `25-reuters-supply-chain-quote.png` | 1470×610 | 权威媒体原稿 | 路透（上表 §2） | 「An OpenAI spokesperson said the unit … was established to support supply chain operations.」及相邻两段（中国供应商、美国产能） |
| `26-reuters-registration-oct12.png` | 1470×180 | 同上 | 同上 | 「Registered in Shanghai's free trade zone on October 12, its listed business activities include software development, industrial design and the sale of electronic products and machinery.」 |
| `27-reuters-china-hongkong-policy.png` | 1470×230 | 同上 | 同上 | 「It has a long-standing policy of making its AI models and ChatGPT unavailable to users in mainland China and Hong Kong.」 |
| `28-reuters-headline-timestamp.png` | 1510×390 | 同上 | 同上 | 标题、署名 Eduardo Baptista、「December 11, 2026 5:26 PM」 |
| `29-gsxt-home-entry.png` | 1680×550 | 官方入口（作废草稿） | https://www.gsxt.gov.cn/index.html | 首版裁框偏左，标题右端被切，**不用** |
| `29b-gsxt-home-entry.png` | 1850×620 | 官方入口 | 同上 | 系统名称、搜索框内已填企业名、查询按钮；用于说明一手入口存在但查询被验证码挡住 |
| `30-ithome-1211-registry.png` | 1360×710 | 易删改网页（深色底） | https://www.ithome.com/1/040/454.htm | 标题、`2026/12/11 14:52:02`、首段（公示系统、10 月 12 日成立、50 万元、Bonovich） |
| `31-ithome-business-scope.png` | 1350×490 | 同上（深色底） | 同上 | 经营范围两段全文（一般项目 3 项 + 自主展示 11 项） |
| `32-caijing-registry-details.png` | 1300×639 | 作废草稿 | 新浪转载《财经》 | 拼接时页面弹「发现新版本」浮层压住正文，**不用** |
| `32b-caijing-registry-details.png` | 1290×1090 | 易删改网页 | https://finance.sina.com.cn/roll/2026-12-11/doc-inkcunfe5908236.shtml | 注册地「奥纳路 55 号 1 幢 607 室（集中登记地）」、认缴期限 2031-09-22、股东与认缴表（表内为第三方数据，二手） |
| `33-openai-countries-intro.png` | 1660×930 | 官方文档 | https://help.openai.com/en/articles/7947663-chatgpt-and-openai-api-supported-countries | 标题、「Updated: 11 天前」、三句说明（含「If a location is not included in the list below, our API is not available there.」） |
| `34-paper-headline-china.png` | 1050×840 | 作废草稿 | 澎湃号 | 裁框偏左，标题首字被切，**不用** |
| `34b-paper-headline-china.png` | 1400×1060 | 易删改网页 | https://www.thepaper.cn/newsDetail_forward_34677100 | 标题「OpenAI在中国开公司了」、首句「OpenAI 真来中国开公司了。」、2026-12-11 17:09、来源标天眼查 |
| `35-fortune-2027-delay.png` | 1530×400 | 作废草稿 | Fortune | 两屏拼接时带上吸顶导航与半截文字，**不用** |
| `35b-fortune-2027-sentence.png` | 1505×176 | 权威媒体原稿 | https://fortune.com/2026/12/11/openai-will-not-reveal-hardware-device-in-2026-as-planned-…/ | 「OpenAI will not reveal … until 2027, rather than provide a first look in 2026 as initially planned…」 |
| `36-cna-headline.png` | 1520×400 | 易删改网页 | https://www.cna.com.tw/news/acn/202612110286.aspx | 标题与「2026/12/11 22:18（12/12 07:16 更新）」 |

- 深色底页面：`30`、`31`（IT之家深色主题）。
- 已知瑕疵：`26`、`27` 底边各残留下一行被切断的半行（裁框下限压得偏深）。两句目标原句本身完整；因工具拒绝覆盖、且本组不删除文件，未就地重出。若主执行方删掉这两张后可原位重出（`26` 用框 [190,250,1660,402]，`27` 用 [190,390,1660,574]，源截图 `/tmp/reuB.png` 已过期，需按 §2 重新截取）。
- 隐私：截图只含公开登记项（企业名、类型、资本、法人姓名与职务、地址、经营范围）；未出现身份证号、手机号、股东个人证件信息。页面内第三方 APP 推广浮层（新浪、澎湃、中央社分享条）在裁切时已避开或未纳入；`32b` 底部含第三方「发现新版本」残留之外的页面元素，无账号信息。
- 未截「后补」：路透文中中国市场政策段的英文全文另有 `27`；Fortune 上下半段（`c-fortune.txt:74`）与 The Information 原报道（付费墙）未截。

## 5. 工具故障

1. **`barking shot page` / `render` 全不可用**：`shot page` 报「Chrome 断开了调试连接」；`shot render` 报 `Chrome 失败（signal: 5 (SIGTRAP)）`，日志 `…/barking-shot/26121211-c/c-reu2-chrome.log`（Chrome 158.0.8127.109，crashpad `small size 0`）。与 1210 期同一故障，未修。
2. **`barking shot` 拒绝覆盖**：首版裁框偏低的 `29`/`32`/`34`/`35` 无法就地重出（报「已存在，拒绝覆盖」），按「不删除任何文件」的约定保留，另出 `29b`/`32b`/`34b`/`35b` 作为正式用图。
3. **Reddit 热度**：`barking heat --reddit` 跳 `old.reddit.com/login`，返回 HTML 非 JSON；HN 搜索 0 命中（`c-heat.json`）。

## 6. 身份与泄露自查

- 未登录任何站点、未发帖、未点赞；未读取本机浏览器 Cookie；未解任何验证码。
- 存档与截图均来自公开页面；`c-*.txt` 不含抓取者昵称、头像或身份参数；`c-fetch-log.jsonl`/`c-shots-log.jsonl` 由工具生成，只记仓库相对路径。
- 浏览器会话 `reu`/`gsxt`/`sh`/`cods`/`xy`/`aqc`/`ith`/`cj`/`oai`/`pp`/`pp2`/`ft`/`cna` 均为本次新建，未绑定用户标签页。
