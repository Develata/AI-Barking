**结论：不通过，2 个 BLOCKER，都在主帖二。** 主帖一的核心事实与官方文档一致，但有 5 处要改。我是 Anthropic 的模型，主帖一涉及 Anthropic，这部分建议由其他家族的模型或人工再看一遍。

行号均指 `docs/2612/1230/`。正文已有 999/1000 字，下列改写请用 `lint` 重新计字。

## BLOCKER

**B1. “官方 API 仍只有 Grok-4.7”不实**
- **位置**：正文 L21；`cards.toml` L56；L135 译注“官方文档仍只有 Grok-4.7”。
- **证据**：点名存档 `b-docs-grok-pricing.txt` L69–153、L482–494 列有 grok-4.7、4.6、4.5、4.3 和 4.20 系列。我今天复查[官方模型页](https://docs.grok.com/docs/models)，结果相同，且没有 4.8。
- **影响**：“最新版本”写成了排他的“只有”。这句在“对你”里，会误导 API 用户，事实表 L45 却标了 ✅。
- **修订**：“仍只有”改为“仍只到”，字数不变，三处同步。

**B2. 吠点③把图的出处写错，并漏掉关键上下文**
- **位置**：正文 L26；`cards.toml` L71；事实表 L51–52。原句：“马斯克12月27日晒的56.8分图是 Artificial Analysis 旧图……无 Grok-4.8 字样”。
- **出处**：没有证据表明这是 Artificial Analysis 发布的图。
  - 图上有 `d47-1224-soup`、`1.8T SFT base` 等内部代号。
  - 副题以第三人称写 “AA's 47 published headline model releases”。
  - AA 存档里搜不到 `frontrunner`。
  - 本期 `evidence-b.md` L71 自己称它为“内部图”。
- **漏掉的上下文**：马斯克 12 月 24 日（UTC）发帖说 “We decided to go with the 1.8T looped model for Grok 4.8”。存档在本期之外：`docs/2612/1224/sources/b-musk-grok48-fxtwitter.txt` L7。只写“无 Grok-4.8 字样”，读者会以为这根柱与 4.8 无关。
- **其他缺失**：没写指标名“智能指数”；没写 56.8 是待完成任务区间的中点（`Midpoint of pending-task range`）；47 款是对照组，不含该柱。1226 期复核已改过同类问题（该期事实表 L105、L116）。
- **修订**：“马斯克12月27日晒的图套用 Artificial Analysis 智能指数，1.8T frontrunner 估56.8分，该机构网页未列此成绩；他此前称4.8选用1.8T模型，但图上没写4.8。”

## SHOULD_FIX

**S1. 吠点②的引语查无原文，且漏掉急跌**（正文 L25；`cards.toml` L70）
- “瞬间跌破5%”在媒体存档里没有原句。新浪标题是“瞬间暴跌”，正文是“迅速跌破5%”（`b-cn-sina-finance.txt` L73、L95）。吠点也没写是谁说的。
- 序列显示，马斯克 08:39 回复后，概率从 08:40 的 82.05% 跌到 08:50 的 15%。不写这段，读者会以为是缓慢下跌。
- “峰值”只覆盖 12 月 28 日 21:50 起的存档，“首次”只在 5 分钟采样下成立。
- 90.8%、16:35 和约 2% 我已按时间戳换算，无误。
- 修订：“有媒体称概率“迅速跌破5%”：他回复后约10分钟从82%跌到15%，16时35分才首次低于5%，晚间约2%。”

**S2. “远程控制”没有媒体出处**（正文 L14；`cards.toml` L62；事实表 L30）
- 点名的媒体与社区存档都没有这个说法，量子位写的是“远程激活”（`a-qbit-trojan.txt` L1、L34）。
- 修订：改为“远程激活”，字数不变。

**S3. “官方公开基准为 CursorBench 与 3DCodeBench”不成立**（正文 L24；`cards.toml` L69）
- 4.7 模型卡还列了 DeepSWE、Terminal-Bench、FrontierSWE、SWE-Marathon 等。
- 3DCodeBench 只在 4.6 卡中出现，引用的是一篇署名论文（arXiv 2606.01057），不是官方自有基准。
- 马斯克回复的那张图测的是 CursorBench 4.1，正文没有交代。
- 修订：“他回复的传闻图测的是 CursorBench 4.1，官方模型卡没有 Codebench 这一名称。”不要写两者是同一个基准，这点未证实。

**S4. 吠点②只写离线复现，漏了真实提交**（正文 L15；`cards.toml` L63）
- “不等于实际上报”是报告自己的结论，成立。
- 同一报告也抓到一次真实提交：20 个字段加 8,291 字节加密输出，返回 HTTP 204（`a-liteloadercc-conclusions.txt` L111–115）。现在的写法会让人以为没有任何上报证据。
- 153 和 136 也只适用于 Windows 版 20.3155.1。
- 修订：“第三方在 Windows 版抓到一次真实提交；153次查询、136字段则来自离线复现，不等于实际上报内容。”

**S5. “设备标识发送前哈希”漏了官方写明的例外**（正文 L14；`cards.toml` L62）
- 原文：“The one exception is a public key that our app created, which we hashed before storing it.”
- 修订：“设备标识除一项公钥外，发送前已哈希”。

**S6. 移动端只写“代码已关闭”**（正文 L15；`cards.toml` L63）
- 官方称移动端 “no longer collecting data”，并在删除 “associated data collected”，说明移动端也收集过数据。移除代码的更新当时也还没推出。
- 修订：“iOS、Android 同类测试也已关闭，数据在删，代码待更新移除”。

**S7. FAQ 译注与所引原句不符**（`cards.toml` L97）
- 所引原句只提聊天和文档内容，没有“输入内容”，译注却称三项“与官方问答一致”。“正文……一致”也是核稿用语，不该给读者看。
- 修订：“FAQ：检查未读取聊天内容，也未读取文档内容。”`emph` 须同步改成新译注里的原文子串。

**S8. 两张马斯克底图是本地重排，却按原文截图处理**
- `b-codebench-reply-raw.png` 和 `b-beta-reply-raw.png` 页脚都有 `api.fxtwitter.com`，后者还有 `@Polymarket`。
- 编辑规范只允许“原文截图”保留平台名。事实表 L58 写“原平台界面字样”，与实际不符。
- L122 译注提到“原图右下标 Not official”和“图中数字”，但底图没有附那张图，读者看不到。RUMORED 也写在帖文里，不在图上。
- 修订：重渲时去掉页脚域名；“标 RUMORED 的图”改为“标 RUMORED 的传闻帖”；译注注明附图未收入。

**S9. 四州诉讼速览没写被指公司和否认**（`cards.toml` L19）
- CNA 转载稿 L2055：OpenAI、Anthropic 大体否认，Meta 不予置评。现稿 40 字，已到上限。
- 修订：“⚠️ 据路透社报道，7名研究员声明指AI公司放宽安全审查，OpenAI等否认，未获独立核实”。

**S10. 翁家翌速览漏了代码作者和看点**（`cards.toml` L43）
- 博客 L273 写 “The inference code 6.3 wrote”，L633 写初版由 6.3 Astra 从零写成。现稿会被读成他本人写的。
- “不用神经网络”是这条的新闻点，也没写。
- 修订：“翁家翌自报：GPT-6.3 Astra 写的无神经网络分类器，ImageNet Top-1 66.0%”。

**S11. 引用的文件不存在**
- `images/README.md` 被事实表、`titles.md` 和 `sources/README.md` 多处引用，但目录里没有。
- 事实表 L94 点名的 `d-reuters-affidavits.txt` 也不存在，只有 `.html` 和 `.headers`。`d-skhynix-hbm4e-product.html` 自注“未取”，却列为来源。
- 修订：补建 README，删掉或改正无效的来源项。

## NICE_TO_HAVE

- **DM1-Flash**：336/534 是 Thinking 模式的成绩，非 Thinking 为 54.87%，宜注明。
- **Codex**：预览限有 Codex Cloud 权限的 Plus、Pro、Business 用户。
- **Kimi**：2 元是未命中缓存的输入价，输出为 8 元。官方称权重即将开放，“未开源”宜写“暂未开源”。
- **数据删除**：“正在删除”可补“法定留存除外”。

## NEEDS_VERIFICATION

- **发布前复查 Grok-4.8 状态**：我今天查到 [4.8 模型卡](https://spacexsi.com/safety/model-cards/grok-4-8)仍是 404，[官网新闻](https://spacexsi.com/news)没有 4.8，[合约](https://gamma-api.polymarket.com/markets/7518571)未结算（Yes 为 2.8%，数据更新于北京时间 12 月 30 日 00:27）。合约北京时间 12 月 30 日 12:59 截止，若届时已发布，主帖二的标题和“对你”都会过时。

## 已核对无误

- **主帖一**：测试日期、不到 10%、账号范围、20.3155.2、Umber Finch 说明和“超出测试所需”引文。
- **主帖二**：两条马斯克原话及北京时间、合约规则。
- **速览**：人工智能法 6 章 81 条、HBM4E 8 层 32GB、Gemini 护栏原句及两版政策均无密码学字样。
- **标题**：19 字，没有敏感词。

## 未覆盖

- 封面、`images/publish/` 成图和渲染后的卡片：目录里还没有。
- `evidence-a` 至 `evidence-d` 的逐行核对，按本次范围只做了定点查找。
- 四州起诉书与动议原文、8 份声明原件、Reuters 原页。
- 事实表备注栏里没进正文的数字，包括 CryptoScan、RoboChallenge、围棋对局和 AA 的 Kimi 分数。
- Kimi 的 quickstart、changelog 和国际站价格，HBM4E 英文稿与韩文稿，AA 旧图与 1226 期存档的 sha256 比对。
