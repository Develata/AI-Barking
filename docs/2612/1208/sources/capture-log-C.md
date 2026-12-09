# 1208 期 C 组抓取日志

时间一律北京时间（UTC+8，本机时区）。`barking fetch` 的逐条记录另见 `c-fetch-log.jsonl`；`barking shot` 动作见 `c-shots-log.jsonl`；HN 采样见 `c-heat.json`。

## 批量存档（barking fetch，匿名 GET）

| 时间 | 名称 | URL | 结果 |
|---|---|---|---|
| 00:02:19 | report | https://openrouter.ai/state-of-ai/2026 | ok 200。**图表为客户端渲染占位**，`c-report.txt` 无图中数字；图内数字另取（见下） |
| 00:02:19 | openrouter-home | https://openrouter.ai | ok 200（站点首页，无关键信息） |
| 00:02:19 | stripe-news | https://stripe.com/newsroom | ok 200；用途：全站导航里 OpenRouter 条目（C7b 佐证）；页内没有 OpenRouter 交割新闻 |
| 00:02:17 | caixin-lian | https://www.cls.cn/search?keyword=OpenRouter | failed 404（我随手猜的搜索 URL；无用，`c-caixin-lian.*` 待删除） |
| 00:02:58 | or-about | https://openrouter.ai/about | ok 200 |
| 00:02:58 | or-blog | https://openrouter.ai/blog | ok 200 |
| 00:03:02 | or-joining-stripe | https://openrouter.ai/blog/announcements/openrouter-is-joining-stripe | ok 200（页面日期 8/19/2026） |
| 00:08:23 | cls-2557321 | https://www.cls.cn/detail/2557321 | ok 200 |
| 00:08:23 | qq-20261209a08k2u00 | https://news.qq.com/rain/a/20261209A08K2U00 | ok 200 |
| 00:08:23 | 10jqka-c682693369 | https://field.10jqka.com.cn/20261209/c682693369.shtml | ok 200 |
| 00:08:24 | zhiding-3209097 | https://www.zhiding.cn/ai-economy/2026/1209/3209097.shtml | ok 200（GBK 解码） |
| 00:08:24 | nbd-4673866 | https://www.nbd.com.cn/articles/2026-12-09/4673866.html | ok 200 |
| 00:08:25 | longbridge-wscn | https://longbridge.com/zh-CN/news/308152829 | **blocked 403**；改用 opencli 浏览器取文本，存 `c-longbridge-wscn-opencli.txt`（00:19，匿名/已登录浏览器会话，仅取页面可见文字） |
| 00:08:26 | ifeng-8yifqfwvgaa | https://tech.ifeng.com/c/8yiFQfwvGAa | ok 200 |
| 00:08:27 | ifeng-8yigtiensc | https://tech.ifeng.com/c/8yigTiEnsCc | ok 200 |
| 00:08:26 | hn-item | https://news.ycombinator.com/item?id=50810899 | ok 200（页面存档；评论数据另用 Algolia API，见 heat） |
| 00:08:26 | stripe-agrees | https://stripe.com/newsroom/news/stripe-agrees-to-acquire-openrouter | ok 200（8 月 19 日新闻稿） |
| 00:08:26 | unite-ai | https://www.unite.ai/openrouter-reports-25-fold-token-growth-as-agent-use-surges/ | ok 200（线索，未引用） |
| 00:08:30 | prtimes-stripe-jp | https://prtimes.jp/a/?c=77879&f=d77879-142-e0398a2a9def0a9aebf02b3414004edc.pdf&r=142 | ok 200（PDF，Stripe Japan 11 月 16 日完成交割新闻稿；`.pdf` 593 KB 只存本地） |
| 00:17:27 | mlq-ai | https://mlq.ai/news/openrouters-state-of-ai-2026-token-use-grew-25x-to-31-quadrillion/ | ok 200；用途：从中取 @OpenRouter 官方帖链接（推文 ID）；本身是 L5，未引用 |

## 浏览器（opencli，会话 `c-report`、`c-lb`）

| 时间 | 动作 | 结果 |
|---|---|---|
| 00:03–00:07 | 打开 https://openrouter.ai/state-of-ai/2026，滚动整页触发图表渲染（`c-dump-figs.js`、`/` 滚动脚本在临时目录），抓取 45 个 `figure` 的 `innerText` | 成功，写入 `c-report-figures.txt`。页面共 45 个 figure，渲染后无 `figurePending`。含 FIG. VIII.2 Definitions 全文 |
| 00:12 | 点 FIG. IV.1 的 SPEND 标签读末点（`c-click-spend.js`） | Closed 71% / Open-weight 29% |
| 00:15 | 依次点 FIG. IV.2 “Last 8 weeks”、IV.7 “Spend”、V.1 “Open / Closed”、IV.1 “Tokens”，抓 `innerText`（`c-tab-text.js`） | 成功，写入 `c-report-tabs.txt`。按钮文字随浏览器本地化显示，图内数据为英文原样 |
| 00:12–00:14 | 为截 FIG. IV.1 Spend 标签与 FIG. V.2 方法说明展开：用 `c-isolate-fig.js`（隐藏页面其余元素、还原为英文“Share”、zoom=2）+ `opencli browser screenshot --width 1400` | 成功但主题为深色；IV.1 Tokens 标签用同法截时纵轴标签被裁（切换版式后重绘），作废 |
| 00:19 | 打开 https://longbridge.com/zh-CN/news/308152829 取可见文字 | 成功（页面写“12 小时前”，无绝对时刻） |

## 截图与热度

| 时间 | 工具 | 内容 |
|---|---|---|
| 00:06–00:10 | `barking shot c page` / `block`（匿名 headless Chrome，700 CSS px，DPR 2，浅色） | 报告页多个滚动快照（`report`、`intro2`、`scan*`、`snap*`，页面是懒加载，每个快照的版面略有漂移，故用同一快照裁块）；裁出 `25/26/27/29/30/31/32/33/34` |
| 00:14 | `barking shot c cropbox --from`（opencli 截屏） | `28-openweight-spend.png`、`35-price-shapley-note.png`；深色主题，右侧翻译插件浮标已裁掉 |
| 00:16 | `barking heat docs/2612/1208 c --item 50810899 --hn "openrouter state of ai" --reddit "OpenRouter State of AI 2026"` | HN：551 分/190 评（嵌套评论 190 条存 `c-hn-50810899.json`）；**Reddit：失败**（old.reddit 返回登录页，非 JSON） |
| 00:17 | fxtwitter https://api.fxtwitter.com/status/2130331829920207278 | 成功，`c-x-openrouter-report.json`：@OpenRouter 官方帖，`created_at` Tue Dec 08 16:01:02 +0000 2026；只含该官方账号的数据，无抓取者信息 |
| 00:17、00:18 | `barking shot c page` 与 `render`：https://platform.twitter.com/embed/Tweet.html?id=2130331829920207278（两次） | **失败**：两次都是空白页（page：0 词 0 块；render：整图空白）；按“同一来源失败两次”规则停止，不再重试。无帖子截图（编号 36 未用） |

## 搜索（线索定位，不作引用）

使用 exa 搜索定位：Stripe 8 月 19 日新闻稿、Stripe 交割完成报道（第三方，含 PR TIMES 链接）、各中文媒体原文 URL、@OpenRouter 官方帖推文 ID。搜索摘要里的数字没有被取入证据表；表内引文均来自上面的本地存档。

## 失败与未取到

- longbridge.com（华尔街见闻转载）：fetch 403，改浏览器取文字，无绝对发布时刻；华尔街见闻原站页未取到（未找到可靠原站 URL）。
- caixin-lian：猜测 URL 404。
- Reddit：搜索被登录页拦截。
- 官方帖截图：X 嵌入渲染为空白两次。
- Stripe 与 OpenRouter 11 月 10 日官方帖原帖：未亲自取（只有第三方转引，不采信）。
- 腾讯新闻原文页没有显式“编辑/来源”以外的更新时间；发布时间取页面“2026-12-09 14:40发布”。

## 待删除（我没有调用 rm）

- `docs/2612/1208/sources/c-caixin-lian.headers`、`docs/2612/1208/sources/c-caixin-lian.html`（404 页）
- `docs/2612/1208/sources/c-iv1-spend-tab.js`、`docs/2612/1208/sources/c-iv1-spend-tab2.js`（早期试验脚本，已被 `c-isolate-fig.js` 取代）
- `docs/2612/1208/sources/c-list.tsv`、`c-list4.tsv`、`c-list-media.tsv`（批量清单；可留作记录，也可删）
- `docs/2612/1208/sources/c-longbridge-wscn.headers`、`c-longbridge-wscn.html`（403 页，保留也可）
- 仓库外：`/tmp/c-list2.tsv`、`/tmp/c-list3.tsv`
- 临时目录（`/var/folders/.../barking-shot/26121208-c/` 与 scratchpad）里的试验图，非仓库文件

## 自查

- 对 `docs/2612/1208/` 中 `c-*` 文件与 25–35 号图 grep 过本机用户名/路径：`c-scan-figs.sh` 里原有本机绝对路径，已改为 `$REPO`/`$TMPDIR_SCRATCH` 变量；其余无。
- 存档里没有登录态页面，没有抓取者头像、昵称或 handle；`c-x-openrouter-report.json` 只含官方账号 @OpenRouter 的公开数据。
- 超过 1 MB 的文件：无（最大 `c-stripe-news.html` 约 0.6 MB）。
- 滚动加载脚本已存为 `c-scroll-load-figs.js`；opencli 会话 c-report、c-lb 已关闭。longbridge 文本顶部无账号名（仅行情栏）。
