# 1129 期 A 组取证：谷歌开发者三事

取证时间 2026-11-30 23:05–23:40（北京时间，本机系统时区即北京时间）。执行方 claude-sonnet-5-5。状态用词：已找到 / 部分支持 / 与说法不符 / 未找到一手来源。文件均在 `docs/2611/1129/sources/` 下（前缀 `a-`…`a5-`），截图在 `docs/2611/1129/images/`。

## 一、价格页（A1，最优先）

价格页 `https://ai.google.dev/gemini-api/docs/pricing`（浏览器实际跳转到 `aistudio.google.com/docs/pricing`，同一页）。

| # | 说法 | 状态 | 证据 | 原文摘句 | 备注 |
|---|---|---|---|---|---|
| A1-1 | Carbon Standard：$2/$10/$0.10 到 11-30，12-01 起 $4/$20/$0.20 | 已找到 | 图 01；`a-gemini-pricing-t0.txt`、`-t1.txt`（同一内容） | “Input price … $2.00 through November 30, 2026. $4.00 starting December 1, 2026.”；“Output price (including thinking tokens) … $10.00 through November 30, 2026. $20.00 starting December 1, 2026.”；“Context caching price … $0.10 through November 30, 2026. $0.20 starting December 1, 2026.” | 北京 23:06 截图；23:35 复读，文字未改。页面无时区。 |
| A1-2 | Argon Standard 同 Carbon | 已找到 | 图 02（另 02a Batch、02b Flex、02c Priority） | 同上；Argon 另有 “Contributor” 标签页（未截） | Batch/Flex $1.00/$5.00 → $2.00/$10.00（图 02a/02b OCR 核对）；Priority $3.60/$18.00 → $7.20/$36.00（图 02c）。 |
| A1-3 | Carbon Batch/Flex/Priority | 已找到 | 图 03a/03b/03c | Batch、Flex：$1.00 / $5.00 through November 30, 2026 → $2.00 / $10.00 starting December 1, 2026，缓存 $0.05 → $0.10；Priority：$3.60 / $18.00 → $7.20 / $36.00 | 所有档位同为翻倍。 |
| A1-4 | Neon 无日期 | 已找到 | 图 04a；`a-doc-models-gemini-4-neon.md` | Standard 输入 “$3.00”、输出 “$15.00”、缓存 $0.15 | 页面无 “through” 字样。 |
| A1-5 | Hydrogen 无日期、有免费档 | 已找到 | 图 04b | 输入 $1.50（免费档 “Free of charge”）、输出 $7.50、缓存 $0.075 | |
| A1-6 | 交卷前价格页是否已改写 | 已找到 | `a-gemini-pricing-t1.*`（北京 23:35:xx 取） | “through November 30, 2026” 在 .md/.txt 各出现 24 次，与 t0 逐行 diff 仅标题行差异 | **交卷时未改写**。首次见到改写的时刻：无（截至 23:35 未见）。 |
| A1-7 | 价格变动按哪个时区生效 | 未找到一手来源 | `a-doc-pricing.md`、`a-doc-billing.md`、`a-doc-whats-new-gemini-4-carbon.md`、`a-vertex-pricing.txt` 均无 | 价格页只写 “November 30 / December 1, 2026” 的日期 | 旁证（非价格生效规则）：Cloud Billing 报表文档 “A 24-hour time period in the Cloud Billing report starts at midnight US and Canadian Pacific Time (UTC-8)”（`a-cloudbilling-reports.html`）；Gemini API 速率限制文档 “quotas reset at midnight Pacific time”（`a-doc-rate-limits.md`，指配额）。这两条都不是“价格切换时刻”的规定，不要据此写具体北京时刻。第三方 ofox（11-19）也写 “没有说明时区、跨午夜请求、Batch 跨日怎么算”。 |

## 二、A2 到期日何时写上

| # | 说法 | 状态 | 证据 | 摘句 | 备注 |
|---|---|---|---|---|---|
| A2-1 | Carbon 行一出现就带 “through November 30” | 已找到 | Gemini API 官方 changelog（`a-doc-changelog.md`，`https://ai.google.dev/gemini-api/docs/changelog`）；wayback 快照 | “November 10, 2026 … Gemini 4 Carbon (`gemini-4-carbon`) generally available (GA) … at introductory pricing of $2.00 per 1M input tokens and $10.00 per 1M output tokens through November 30, 2026.” | **纠正“无日期”的印象**：Carbon 在 API 价格页上线时（11-10）就带日期。1028 期只是博客脚注没写日期（脚注原文：“After the introductory period expires, the price of $4 per 1M input tokens and $20 per 1M output tokens will apply.”，`a-carbon-blog.txt`），当时 API 价格页还没有 Carbon（`docs/2610/1028/sources/fact-check.md`）。 |
| A2-2 | wayback 定位 | 已找到 | `a-wayback-aistudio-pricing-20261110031238.html`（无 Carbon 段）、`a-wayback-aistudio-pricing-20261111083048.html`（有 “Gemini 4 Carbon” 段，“through November 30” 出现次数 12→24） | web.archive.org 时间戳为 UTC：2026-11-10 03:12:38Z（北京 11:12）无 Carbon；2026-11-11 08:30:48Z（北京 16:30）已有。 | 区间内无更细快照；与 changelog 11-10 一致。10-26 至 11-02 的 `ai.google.dev/…/pricing` 快照（`a-wayback-aidev-pricing-20261030113335.html`）只有 Argon 带 “through November 30”，无 Carbon。CDX 见 `a-wayback-pricing-cdx.json`。 |
| A2-3 | Carbon 博客现状 | 已找到 | `a-carbon-blog.txt/.html`（`blog.google/…/introducing-gemini-4-carbon/`） | “Gemini 4 Carbon will launch at the same introductory price [1] as Argon at $2 per million input tokens and $10 per million output tokens, with cached input tokens priced at 95% off input token price.”；脚注 1 “After the introductory period expires, …$4 … $20 will apply.” | JSON-LD：datePublished 2026-10-28T17:00:00Z（北京 10-29 01:00），dateModified 2026-11-10T21:47:38Z（北京 11-11 05:47）。博客至今无脚注日期。 |

## 三、A3 Vertex 口径

| # | 说法 | 状态 | 证据 | 摘句 | 备注 |
|---|---|---|---|---|---|
| A3-1 | Vertex 上是“50% credits”促销 | 已找到 | `a-vertex-pricing.txt`（`cloud.google.com/vertex-ai/generative-ai/pricing`，11-30 23:12 取） | 表头 “Gemini 4 Carbon* through November 30, 2026”（输入 $2.00、缓存 $0.10、输出 $10.00，global）；“Gemini 4 Carbon (Starting December 1, 2026), Gemini 4 Carbon Cyber Permissive”（$4.00/$0.20/$20.00）；脚注 “* Promotional pricing provided through 50% credits back on net spend on select models within a given period. Promotional pricing does not apply to Gemini 4 Argon Cyber Permissive, Gemini 4 Carbon Cyber Permissive and Gemini 4 Neon Cyber Permissive.” | Vertex 把 $2/$10 写成“促销价、以 50% 返还赠金方式提供”，非挂牌价；非 global 区域加价 10%（$2.20/$11.00）。同页另有 PT 促销段：“Effective October 13, 2026 through November 30, 2026 for Gemini 4 Argon (excluding Gemini 4 Argon Cyber Permissive) … Google Cloud is injecting a monthly billing credit equal to 50% of net eligible Provisioned Throughput spending”，该段只点名 Argon，未点名 Carbon。页面未写时区。 |
| A3-2 | 2026-11-13 起 “>32K token 请求超时失败仍计费” | 已找到（仅 Vertex 页） | `a-vertex-pricing.txt` 脚注 | “** Gemini 4 can generate completions up to 1 million tokens in length. When a completion exceeds 32K tokens in length, users will be charged for retrievable token usage even if the request ultimately fails due to client or server timeouts. This will take effect on November 13 2026.” | 只在 Vertex 价格页找到；Gemini API 价格页与 billing 文档未找到同类规则（grep `32K|timeout|retrievable` 无）。Gemini API billing 文档 “Am I charged for failed…” 表另说：HTTP 4xx/5xx 不计费；流中途取消 “May be billed up to the last delivered chunk”。 |

## 四、A4 档位关系

| # | 说法 | 状态 | 证据 | 摘句 | 备注 |
|---|---|---|---|---|---|
| A4-1 | Neon 发布与定位 | 已找到 | `a2-neon-blog.txt`；`a-doc-changelog.md`；`a-doc-whats-new-gemini-4-neon.md` | 博客 datePublished 2026-11-18T21:00:00Z（北京 11-19 05:00）；changelog “November 18, 2026 … Gemini 4 Neon generally available (GA) … $3.00 per 1M input tokens and $15.00 per 1M output tokens”；“It sits between Gemini 4 Hydrogen and Gemini 4 Carbon for high-frequency complex tasks.” | Hydrogen GA 11-12，$1.50/$7.50，免费档可用（changelog “November 12, 2026”）。 |
| A4-2 | Google 自述 Neon 比 Carbon 便宜 | 已找到（厂商自述） | `a2-neon-blog.txt` | “At its default high thinking level, it pairs a high Artificial Analysis Intelligence Index score with a 32% lower cost per task than Carbon.” | 厂商口径，基线是哪个价格（$2/$10 还是 $4/$20）博客没写。 |
| A4-3 | AA 综合指数与单任务成本（读取 2026-11-30 23:13 北京，`a2-aa-board.txt`、`a2-aa-carbon/neon/argon.txt`） | 已找到 | 指标均为 Artificial Analysis Intelligence Index（页面写“v5.0”于 Google 博客；AA 页面本身只写 “Intelligence Index”） | Carbon (High) 60，$7.76 / Intelligence Index task，输出 205M tokens，价格 “$4.00 per 1M input tokens … $20.00 per 1M output tokens”；Neon (Xhigh) 62，$6.44/task，283M tokens，$3.00/$15.00；Argon (High) 51，$7.06/task，113M tokens，$4.00/$20.00；Hydrogen (Xhigh) 54，$3.16/task | **AA 已按 12-01 后的 $4/$20 计 Carbon、Argon**（页面价格即 $4.00/$20.00），所以其 $/task 是“新价”口径，不是首发价口径。发布时 Carbon (high) 为 59（1028 期记录），现 60。Neon 页面还显示 high 档未读（板上用 Xhigh 档）。 |

## 五、A5 中文“涨价/翻倍”稿

| 序号 | 站点与标题（逐字） | URL | 发布时间 | 发布方 | 评价 |
|---|---|---|---|---|---|
| 1 | “Gemini 4 Carbon 和 Argon 12 月 1 日价格翻倍：账单怎么重算，怎么省” | https://ofox.ai/zh/blog/gemini-4-carbon-argon-december-price-change/ | 2026-11-19（更新 11-20） | Ofox（API 聚合平台自家博客，利益相关） | 内容与价格页一致（Carbon、Argon 翻倍；Neon、Hydrogen 不变），主动写明“页面没有说明时区”。标题“价格翻倍”未区分“首发价到期”，正文开头写“公布的所有 token 费率都翻倍”，没提“introductory”。图 11。 |
| 2 | “Gemini 4 Carbon 一般提供 - 2美元/10美元入门价与12月1日后的单价”（braindetox 中文版） | https://braindetox.kr/zh/posts/gemini_4_carbon_general_availability.html | 2026-11-11 | braindetox.kr | 把 $2/$10 叫“入门价”，较准确。 |
| 3 | apiyi 文章（标题见页）：“…11 月 30 日的涨价条款到底点的是哪一个” | https://help.apiyi.com/?p=37214 | 2026-11-12（+08:00） | apiyi（API 中转平台） | **说错**：写“Google 脚注点名的是面向公众的 Carbon，条款里没有写 Argon”“条款没提 Argon，不能推出 Argon 确定不涨”；实际 Argon 价格页自 10 月起就写 “through November 30”（1001 期已记；`a-wayback-aidev-pricing-20261030113335.html`），且 11-10 起 Carbon 与 Argon 同页同写法。 |
| 4 | “Gemini 4 Argon and Carbon double on December 1”（英文） | https://aitoolranked.com/news/gemini-api-price-increase-december-1-argon-carbon-double | 2026-11-15 | AIToolRanked（个人站） | 原句 “Gemini 4 Argon and Carbon double on December 1, 2026, from $2 and $10 to $4 and $20 per million tokens. Hydrogen stays at $1.50 and $7.50.” 不是“全面涨价”，但标题与首句都不写“introductory/首发价”。 |
| 5 | “Gemini 4 Argon: API prices double in December” / “…Google doubles API prices as of December 1st” | https://www.tutkit.com/en/news/952-gemini-4-argon-api-prices | 2026-11-03 | tutkit.com | 只写 Argon；写“Google doubles the prices”，没写“首发期满”。 |

没有找到把 Neon、Hydrogen 或所有 Gemini 都写成涨价的中文稿（搜了两轮，大陆主流科技媒体 机器之心/36氪/量子位/IT之家 没搜到本事件的稿）。**夸大实例：未找到**；上面 3 是事实错误（Argon 不在条款里），1/4/5 是省略“首发价/introductory”的“翻倍”叙事。

## 六、A6 Antigravity CLI issue #1890

仓库 `google-antigravity/antigravity-cli`。存档 `a-gh-1890-issue.json`、`a-gh-1890-comments.json`（50 条）、`a-gh-1890-comments-t1.json`（23:37 复取，仍 50 条）、`a-gh-1890-events.json`。

| # | 说法 | 状态 | 证据 | 摘句 | 备注 |
|---|---|---|---|---|---|
| A6-1 | issue 基本信息 | 已找到 | 图 05、05b | 标题 “[Bug]: agy acp --agent <custom-agent> consumes 4x Gemini quota per token in 1.5.17 vs 1.5.16”；mascarenhas（author_association NONE）2026-11-26T05:49:44Z（北京 13:49:44）开；状态 closed，state_reason completed，closed_at 2026-11-27T21:40:55Z（北京 11-28 05:40:55）；labels：bug、comp:billing/quota、regression issue、ACP、1.5.17 等 | 关闭时刻比 yaoshengzhe 的 “intentional” 评论只晚 3 秒（同一人关闭）。 |
| A6-2 | “4x”由谁、什么版本、怎么测 | 已找到 | 图 05b（表）；`a-gh-1890-issue.json` | 报告人自述：Linux x86_64（Fedora 45）、“consumer OAuth plan, Gemini Models”、agy 1.5.16 vs 1.5.17、`Gemini 4 Neon (XHigh)`、每组 1 个 turn、“single isolated process per run”；按 API 价（$3/M 输入、$15/M 输出）把 token 折成“API 等价美元”，再对 /usage 的 weekly 与 5h 百分点变化：1.5.16 自定义 agent $6.0022/百分点，1.5.17 自定义 agent $1.5001/百分点，“Relative burn 4.001×”；默认 agent 两版均 ≈$6.00/百分点（1.00×） | 样本是单次短请求（每行 2 次 streamGenerateContent）。“4×”是报告人的归一化测量，**不是官方倍率**；官方评论只说 “higher rate”，没给数字。 |
| A6-3 | 官方（COLLABORATOR）称“故意” | 已找到 | 图 06 | yaoshengzhe（COLLABORATOR），2026-11-27T21:40:52Z（北京 11-28 05:40:52）：“This is intentional, not a regression. Conversations run by a custom agent (`.agents/agents/*`, plugin agents, and their subagents) are billed as custom-agent requests, which draw quota at a higher rate than the default agent. The default agent and built-in agents are unchanged. For the standard rate, run without `--agent` and put your instructions in rules (`AGENTS.md` / `GEMINI.md`) or skills.” | 该评论反应：👎 581、👍 1、😕 12、😄 9、🎉 2、❤️ 1、🚀 2、👀 5（API，23:3x 读取）。 |
| A6-4 | 官方撤回 | 已找到 | 图 07 | yaoshengzhe，2026-11-30T06:00:32Z（北京 14:00:32）：“Thank you for the detailed reports and measurements on custom agent quota usage. As context, we initially made this change to combat abuse and the analytics suggested this would not have a meaningful impact to what our users could get done, but analytics don’t replace user feedback. We have reverted this change, no update required on your end. We will look into additional ways to curtail abuse, and continue to invite feedback.” | 反应 👍 22、🎉 2、🚀 2。issue 保持 closed（未重开）。**撤回后无用户回帖确认额度恢复**（撤回之后仅 3 条评论：erikdemarco、canxin121 各引用该条，canxin121 转谈 #1886；erikdemarco 称“这几天 Ultra 订阅里 Gemini 响应感觉快”，是感受，不是测量）。 |
| A6-5 | yaoshengzhe 公开身份 | 已找到 | `a-gh-user-yaoshengzhe.json` | GitHub 公开资料：name “Shengzhe”，company “Google”，bio “Software Engineer@Google” | 只记职业身份。 |
| A6-6 | CLI 1.5.16–1.5.20 changelog 是否提到自定义 agent 计费 | 未找到一手来源 | `a-gh-changelog.md`、`a-gh-releases.json`（1.5.16：2026-11-24T04:06:53Z；1.5.17：11-25T07:23:02Z；1.5.18：11-26T05:52:00Z；1.5.19：11-28T08:03:00Z；1.5.20：11-29T03:17:42Z） | 全文 grep “multiplier / custom-agent request / higher rate” 无命中；1.5.17 条目只列 UI/OAuth/企业钱包等；仅 1.5.2、1.5.16 提到 “model quota tracking” 的显示改进 | 与报告人 “Nothing in the 1.5.17 release notes mentions a 4× multiplier” 一致。 |
| A6-7 | Antigravity 文档/额度页是否写过自定义 Agent 倍率 | 未找到一手来源 | `a-ag-pricing.txt`、`a5-ag-plans.txt`（`antigravity.google/docs/plans`）、`a5-ag-blog-custom.txt` | plans 页与定价页只写 “Baseline agent quota refreshed weekly”“Generous agent quota refreshed every 5 hours” 等；自定义 agent 博客（Aug）称 “keeps your active context clean, minimizes token overhead” | 1128 之外的 issue 评论 hgd3470 引用此句作反差（评论链接 https://github.com/google-antigravity/antigravity-cli/issues/1890#issuecomment-7239635516，L6 线索）。 |
| A6-8 | “企业 Plus 1.5.20 / Neon Medium 测试未复现” | 已找到（评论） | `a-gh-1890-comments.json`，aberoham，2026-11-29T17:12:46Z | “I checked for the reported 4x difference on one Gemini Enterprise Plus project and didn't see it. I ran agy 1.5.20 six times on Gemini 4 Neon (Medium) …” | 另有 bgrablin（评论 7245253505，11-28T20:23:38Z，agy 1.5.19 `-p`，Neon Low，“about 4x”）复现；wbkepler（7259798517）称 headless `agy -p` 无 `--agent` 约 1.0×。 |

## 七、A7 Antigravity 条款

| # | 说法 | 状态 | 证据 | 摘句 | 备注 |
|---|---|---|---|---|---|
| A7-1 | “第三方软件”条款 | 已找到 | `a-ag-terms.txt/.html`（`https://antigravity.google/terms`，11-30 23:12 取）；图 10 | 有序列表第 6 条：“You must not abuse, harm, interfere with, or disrupt the Service. This includes, but is not limited to, using the Service in connection with products not provided by us. Using third party software, tools, or services to access the Service (e.g. using OpenClaw with Antigravity OAuth) is a breach of this Agreement. Such actions may be grounds for suspension or termination of your Antigravity and/or Gemini CLI accounts.” | 页面标题 “Google Antigravity Additional Terms of Service”，**页面未写生效日**。wayback 最早检查快照 2026-08-12T16:10:44Z（`a-wayback-ag-terms-20260812161044.html`）已含该句；更早未查。图 10 是我用 JS 隐藏其他条款并把列表起点设为 6 的隔离截图，非整页。 |

## 八、A8 账号误封

| # | 说法 | 状态 | 证据 | 摘句 | 备注 |
|---|---|---|---|---|---|
| A8-1 | NewsFromGoogle 帖 | 已找到 | `a-fx-news.json`（fxtwitter）；图 08（官方嵌入卡片，只显示开头，需 “Show more”） | 2026-11-30T02:03:47Z（北京 10:03:47）；约 2,643,146 浏览、14,561 赞、1,546 转、1,529 回复（fxtwitter 读取时）。“This was a mistake on our part, and has nothing to do with AI usage.”；“This temporary account suspension was not the result of Antigravity or Gemini usage.”；“For Antigravity or Gemini users who do violate prohibited use policies, our standard approach is to disable access to that particular service (and we would warn the user first). If that service is disabled, it would not affect access to the rest of your Google account.”；“We are significantly expanding the use of SMS verification in situations like this … This change will start rolling out tomorrow.”；“if your account is ever temporarily locked, we do not delete your emails, photos, or files.” | 卡片只露出开头一段，关键句要用 JSON 原文或另截 X 页面（未做，匿名嵌入不展开）。 |
| A8-2 | Pichai 帖 | 已找到 | `a-fx-pichai.json`；图 09 | 2026-11-30T04:06:57Z（北京 12:06:57）；约 1,366,626 浏览、15,986 赞：“Thank you for raising this. Confirming it was automated account security signals, not Antigravity usage, that caused this temporary account lockdown. Glad it’s resolved.”“Starting tomorrow, we’re expanding the usage of SMS verification in situations like this …” | 引用 itsnoahd 更新帖。 |
| A8-3 | 当事人是谁 | 已找到 | `a-fx-itsnoahd-2126815531189596363.json`、`a-fx-itsnoahd-2127063986550034473.json`、`a-fx-complexmaths.json`；图 08b、08c、08d | **官方所指当事人是 @itsnoahd（display name “Noah”，公开简介 “Support Eng @railway”）**。原帖 2026-11-28T23:08:31Z（北京 11-29 07:08:31）“Sigh… my google account got banned.”（带封禁页截图；约 5,032,950 浏览、9,148 赞）；更新帖 2026-11-29T15:35:47Z（北京 11-29 23:35:47）“This account has since been unbanned and I am back in action.” 并自述 “I didn't use the account for a while. On top of that, I activated a gift which was a trial period. The combination of these two things tripped a few fraud signals and understandably disabled the account … this was not directly related to my usage of the Antigravity products.” **@complex_maths（Jon Klaric）是另一个人**：他 2026-11-29T02:23:34Z（北京 10:23:34）引用 itsnoahd 原帖说 “I’ve been a Gmail user for close to twenty years … This shit absolutely terrifies me about using Gemini …”，自己没被封；HN 50687973 链接的就是这条（`https://twitter.com/complex_maths/status/2126864616538165581`），不是被封当事人的帖。 | 封禁页截图（原帖图）逐字：“Your account has been disabled … It looks like this account was created or used with multiple other accounts to violate Google’s policies. The account might have been created by a computer program or bot. This account became unavailable on Nov 28, 2026. Starting on Oct 24, 2027, this account will be considered for deletion.”（谷歌系统界面文字）。**图 08c 内含当事人邮箱地址，不要用于正式配图（或先遮挡）**。Android Authority 称这是“secondary account”，Digital Trends 称他“manually created the account a few years ago and left it inactive until he tried to redeem a trial offer”。 |
| A8-4 | Android Authority | 已找到 | `a4-androidauth.txt/.html` | 标题 “Google responds to viral account ban with a promise to make account recovery easier”；URL https://www.androidauthority.com/google-account-suspension-mistake-antigravity-gemini-3741096/ ；datePublished 2026-11-30T03:39:30Z（北京 11:39:30）；署名 Adamya Sharma | 摘要：Google 称这是 “a mistake on our part” caused by anti-hijacking systems。另提：Logan Kilpatrick 回复 “don’t be, we will fix, you have my word.”（别家帖），另一位开发者的 Payments 冻结被误传为整号封禁。 |
| A8-5 | Digital Trends | 已找到 | `a4-digitaltrends.txt/.html` | 标题 “Google thought this developer was a bot. Then it locked him out of everything”；https://www.digitaltrends.com/computing/google-thought-this-developer-was-a-bot-then-it-locked-him-out-of-everything/ ；“Published November 30, 2026 1:19 AM”（页面时区未标，疑为美东） | 内容与官方帖一致。 |
| A8-6 | 谷歌帮助中心有无“SMS 验证解封”扩大页面 | 未找到一手来源 | 未取到 | — | 本次只存了官方帖与新闻；帮助中心页面未单独检索（时间所限）。官方称扩大“将于明天（12-01）开始推出”。 |
| A8-7 | 把“被封”传成“用 Gemini 被封” | 已找到 | HN 50687973 标题 | HN 标题 “Google account banned due to Gemini usage?”（591 分/370 评，2026-11-29 22:01:07 北京提交，链接 complex_maths 帖） | 标题是疑问句；评论里 ketzu 指出链接的推文只是在“假设”，并未显示封号。官方与当事人更新帖都说与 Antigravity/Gemini 使用无关。 |

## 九、A9 热度（`barking heat`，2026-11-30 23:20:57 北京，`a-heat.json`，HN 评论的分数公开接口不提供，只记链接与内容）

| HN | 标题 | 分/评 | 提交时刻（北京） | 链接目标 |
|---|---|---|---|---|
| 50686688 | Google Antigravity ACP using "custom-agent" consumes 4x quota per token | 646 / 313（含嵌套 307） | 11-29 18:46:31 | github #1890 |
| 50687973 | Google account banned due to Gemini usage? | 591 / 370 | 11-29 22:01:07 | twitter.com/complex_maths/status/2126864616538165581 |
| 50695375 | Update on Google Account Suspensions | 46 / 13 | 11-30 11:21:31 | NewsFromGoogle 帖 |
| 50695970 | Google CEO promises to review Gemini-related Google account bans | 46 / 14 | 11-30 13:12:15 | Pichai 帖 |

（派工单写 50686688 为 643 分，23:20 读为 646。）

## 十、可能的吠点（说法 vs 证据；L6 线索除外均有一手出处）

1. **“4×”不是官方倍率。** 说法：HN/issue 标题 “consumes 4x Gemini quota per token”。证据：4.001× 来自报告人单个账号、1.5.16 vs 1.5.17、Neon XHigh、一次短请求的“API 等价美元/配额百分点”归一化（图 05b）；官方评论只说 “draw quota at a higher rate than the default agent”（图 06），从未给出数字；Enterprise Plus 1.5.20 Neon Medium 六次测试“didn't see it”（aberoham，评论 7259512082，L6）；bgrablin 在 1.5.19 `-p` 复现 “about 4x”（7245253505，L6）。
2. **“故意”一天半后被撤回，理由不是 bug。** 11-27 21:40Z “intentional, not a regression”；11-30 06:00Z “we initially made this change to combat abuse … analytics suggested this would not have a meaningful impact … We have reverted this change”。issue 全程 closed（completed），撤回只在评论里说，CLI 1.5.16–1.5.20 changelog 与 plans 文档均无倍率说明（A6-6/7）。撤回后无用户测量确认恢复。
3. **官方让用户“改用 AGENTS.md/GEMINI.md”与自家博客相反。** 博客（8 月）称自定义 agent “keeps your active context clean, minimizes token overhead”；官方评论建议为拿标准费率“run without `--agent`”（hgd3470，L6）。
4. **首发价到期不是新涨价，也只涉 Carbon、Argon。** 说法：“12/1 起翻倍”。证据：价格页自 10 月起 Argon、11-10 起 Carbon 即写 “through November 30, 2026”（A2）；Neon $3/$15、Hydrogen $1.50/$7.50 无日期（图 04a/04b）；12-01 起 Carbon/Argon Standard $4/$20，**高于 Neon 的 $3/$15**（同页）。AA 已用 $4/$20 计 Carbon，Carbon (High) 60 分、$7.76/task，Neon (Xhigh) 62 分、$6.44/task（A4-3，读取 23:13）；Google 自称 Neon “32% lower cost per task than Carbon”（A4-2）。不下结论“Carbon 不值”。
5. **Vertex 与 Gemini API 口径不同。** Vertex 把 $2/$10 写成 “Promotional pricing provided through 50% credits back on net spend”，Gemini API 页写 “introductory pricing”；Vertex 非 global 区域 $2.20/$11.00 → $4.40/$22.00；Vertex 另有“>32K 完成超时仍计费，2026-11-13 起”（A3），只在 Vertex 页找到。
6. **时区未写。** 价格页、billing 文档、模型页均未写 “November 30/December 1” 的时区（A1-7）；Cloud Billing 报表日按 Pacific 午夜，但不是价格切换规则。主帖不要写具体北京时刻。
7. **误封：官方说“错误”，但机制与“与 AI 使用无关”是官方单方说法。** 封禁页文字 “created or used with multiple other accounts to violate Google’s policies … might have been created by a computer program or bot”；当事人自述触发是“久未使用 + 激活赠送试用”；官方帖称 “automated systems that look for anomalous signals of potential account hijacking”，两种机制描述不同；官方帖是 “temporary account suspension”，封禁页写 “Starting on Oct 24, 2027, this account will be considered for deletion”。官方帖明确：违反 Antigravity/Gemini 政策的标准做法是 “disable access to that particular service (and we would warn the user first)”。但条款第 6 条列的是 “suspension or termination of your Antigravity and/or Gemini CLI accounts”，没写“先警告”（A7）。
8. **HN 题“banned due to Gemini usage?”链接的是非当事人的推测帖**（A8-3/A8-7）。评论 ketzu（50688087）指出所链接推文没有展示封号过程。

（主执行方注：上条“一天半后被撤回”有误，两条评论为 2026-11-27T21:40:52Z 与 2026-11-30T06:00:32Z，即北京 11-28 05:40 → 11-30 14:00，相隔约 56 小时；第三轮反向核验指出。）

## 十一、扫描说法勘误

- “Carbon 的到期日是后来才写上的”（1028 期印象）：**与证据不符**。API 价格页上 Carbon 一上线（11-10 changelog 与 wayback）就带 “through November 30, 2026”；1028 只是博客脚注无日期、价格页当时还没有 Carbon。
- “Vertex 称 50% credits 促销到期”：**属实但口径要说清**：Vertex 价格页 Carbon/Argon 行是“promotional pricing provided through 50% credits back”；PT 的 50% 额度段只点名 Argon 与 Flash，没点 Carbon。
- “32K token 超时仍计费规则”：**仅在 Vertex 页找到**，脚注原文写 “will take effect on November 13 2026”；Gemini API 页未找到。
- “4 倍是官方倍率”：**不符**，是单人测量（见十.1）。
- “Enterprise Plus 1.5.20 / Neon Medium 测试未复现”：属实（aberoham 评论，L6，一个企业项目）。
- “条款第 6 节”：**属实**（有序列表第 6 条，A7）；但页面无生效日，8 月快照已有。
- “封号当事人长期未用账号 + 激活赠送试用”：当事人本人更新帖自述，属实（A8-3）；“整号停用、2027-10-24 起考虑删除”：属实（封禁页截图文字）。“长期未用”是自述，不是谷歌说法。
- “HN 50687973 的推文来自当事人”：**不符**，来自 @complex_maths（另一人）。
- “中文侧成组‘账单翻倍’实操文”：属实，3–5 篇已记（A5）；其中 apiyi 一篇有事实错误。
- 派工单写“HN 50686688 643 分”：读取时 646 分/313 评。

## 十二、对读者（均有出处，无则写无）

1. **价格：** Gemini API 价格页写明 Carbon、Argon 在 2026-12-01 起，Standard/Batch/Flex/Priority 各档输入、输出、缓存价均翻倍（Standard $2→$4 输入、$10→$20 输出；缓存 $0.10→$0.20）（图 01–03）。
2. **不受影响：** Gemini 4 Neon（$3.00/$15.00）、Hydrogen（$1.50/$7.50，有免费档）页面上无日期，价格不变（图 04a/04b）；Gemini 3.8 Flash、3.6 Flash 写 “$0.75 through December 31, 2026. $1.50 starting January 1, 2027.”（`a-gemini-pricing-t0.txt`，非本事件，另有 12-31 到期）。
3. **Vertex 用户：** Vertex 价格页把 $2/$10 写成“促销价，以 50% 赠金返还方式提供”，12-01 起 $4/$20；非 global 区域另加 10%（A3-1）。Vertex 另有 11-13 起 “>32K token 补全即使因超时失败也按可取回 token 计费”（A3-2）。
4. **想省钱的选项（均来自官方页面事实，不是建议）：** Neon 同页价格 $3/$15；Google 称 Neon 单任务成本比 Carbon 低 32%（高思考档，厂商口径）（A4-2）。
5. **Antigravity CLI 自定义 Agent：** 11-27 官方称自定义 agent 倍率更高；11-30 06:00Z（北京 14:00）官方称已撤回、“no update required on your end”（图 07）。撤回后恢复情况无用户实测确认（A6-4）。不受影响：默认 agent、内置 agent 在 1.5.16 与 1.5.17 之间配额消耗一致（图 05b、官方评论）。
6. **账号：** 官方称：违反 Antigravity/Gemini 政策的标准做法是先警告、只停用该服务，不影响账号其余服务；被临时锁定的账号不会删除邮件、照片、文件；验证或申诉成功后恢复完整访问；SMS 验证扩大 “will start rolling out tomorrow”（官方帖，北京 11-30 10:03 发出，指 12-01）（图 08，`a-fx-news.json`）。条款第 6 条：用第三方软件/工具访问服务（例：OpenClaw 用 Antigravity OAuth）属违约，可停用 Antigravity 和/或 Gemini CLI 账号（图 10）。
7. **时区：** 价格切换的时区官方页面未写（A1-7），读者如要跨日大批量作业，没有官方答案可引。
