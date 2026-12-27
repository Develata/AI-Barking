**PASS / no blocker**：没有 BLOCKER，有 8 条 SHOULD_FIX。正文的数字、日期、罚款和引语，除下列各条外都与存档一致。

第 1–4 条全部采纳后，我手数净增 1 字，按自报的 998 字算约 999 字。`cards.toml` 的对应文字要同步改。

## SHOULD_FIX：主帖一

**1. “83秒合并”暗示审证草率，证据不支持**（正文 7、14 行；`cards.toml:5、54`）
- **证据**：83 秒是 PR 从创建到合并的时间（07:08:38Z→07:10:01Z），与证明审了多久无关。`titles.md:26` 自己也写明不能写成“研究只花83秒”。
- **影响**：速览图单读时没有任何限定。读者稿检查说过这句看不懂，但只改了总标题，小标题没动。
- **另外**：14:53 没标北京时间。换成美国太平洋时间是 12月26日 22:53，与“12月25日”的差距被放大。
- **修订**：
  - 小标题改“OpenAI 称证完 BSD，克雷未列已解”（+1 字）。
  - 吠点①前半改“标“12月25日”的更新，北京时间12月27日提交；PR #11从创建到合并83秒，非审证耗时。”（−3 字）

**2. Artin 一句丢了主语“形式化陈述”**（正文 15 行；`cards.toml:55`）
- **证据**：`a-gh-pr11.txt:232` 写的是 “the **formal statement** gives the order”。论文 README（`a-gh-artintwist-readme.txt:5`）称还算出了首项系数的模，有理值特征标时给出系数本身。
- **影响**：读者会以为论文本身只做到零点阶。
- **修订**：“也写明 Artin 扭曲只给零点阶”改“Artin 扭曲的形式化只到零点阶”（0 字）。

**3. “MIT 的48/48只查旧批次”没说结果**（同上两处）
- **证据**：`a-mit-sutherland-bsd.txt:7、11、88` 写明 48 项全部通过。其中包括有理数域上的弱 BSD，代码注释称它是 “a Clay Millennium Prize Problem”。
- **影响**：正文只剩否定的一半。配上标题，读者会以为没有任何独立核验通过。这也是 Sutherland 的个人页面，不是 MIT 机构结论。
- **修订**：“MIT 学者只查了12月19日旧批次，48项全过”（+3 字）。

**4. 克雷“规则要求”没说是评奖条件**（正文 11 行；`cards.toml:41`）
- **证据**：[克雷规则](https://www.claymath.org/wp-content/uploads/2022/03/millennium_prize_rules_0.pdf)第 4 节是授奖条件，没提网站何时列 Solved。
- **影响**：紧接“未列 Solved”，会被读成列为已解的条件。
- **修订**：“规则要求”改“评奖要求”（0 字）。

## SHOULD_FIX：卡片

**5. 《华尔街日报》速览把两句拼成一句**（`cards.toml:19`）
- **证据**：`c-tovima-wsj-facestealer.txt:194` 先说行动 “powered **in part** by American” AI 工具，再说 “used AI at nearly every stage”。原文没说每步用的都是美国 AI；第 230 行筛选数据的是 “AI-built tools”。
- **说明**：现句是上一轮复核建议的，但与第 194 行不符。
- **修订**：“据《华尔街日报》报道，与朝鲜相关黑客几乎每个环节都用 AI，含多款美国工具”（37 字）。

**6. AI Hulud 速览单读不懂，也没有日期**（`cards.toml:31`）
- **证据**：
  - 没说它是什么。AIR 原文称它是窃取凭据的蠕虫（`d-air-hulud.txt:188、204`）。
  - 超 400 仓库是截至 12 月 10 日的数，约三分之一由操作者自己生成（同文件 300 行）。
  - “脚本扫荡”的依据是同一账号内仓库相隔数秒中招（`d-gitguardian-hulud.txt:88`），现句看不出它在反驳什么。
- **修订**：“安全公司 AIR 称，窃凭据的 AI Hulud 至12月10日波及超400仓库”（40 字）。事实清单补记 AIR 自称 worm。

**7. Grok 速览缺指标名和分母**（`cards.toml:23`）
- **证据**：IT之家（`c-ithome-grok48.txt:84、88`）写明是 Artificial Analysis Intelligence Index v5.1.1，在 47 款已发布模型中排第 6。
- **影响**：“AA 榜”是圈内简称，“第6”没有分母。
- **修订**：“马斯克晒图：未发布 1.8T 模型 AA 智能指数估56.8分，47款中可排第6”（40 字）。

**8. 登记卡译注漏了付款信息**（`cards.toml:107`）
- **证据**：引文含 “and payment information (if applicable)”，译注没有译。
- **修订**：“验证邮箱和电话”后加“，适用时另交付款信息”。

## NICE_TO_HAVE
- **幻觉引用**（`cards.toml:15`）：“四库”单读不懂；128193 只见于两校发布稿，《自然》摘要只写逾 10 万。可改“《自然》论文作者估四个论文库2025年有128193条幻觉引用，已扣历史基线”。
- **Fusi**（`cards.toml:35`）：这是个人的一次经历，也没说是什么基准。可改“微软 Fusi 称 GPT 6.3 Astra 曾静默漏掉蛋白质基准里病毒类实验”。
- **克雷卡**（`cards.toml:94`）：“Wayback 12-26”是 UTC，北京时间是 12-27 01:25，与同句的 12-28 混用时区。
- **法案范围**（正文 25 行）：漏了上传者自行申报用途这条路径，也没提法案还管 AI 代理和工具（`b-govinfo-hr11301-ih.txt:122–136`）。
- **记录错误**：
  - `fact-check.md:28、96` 自称已改为逐字原文，仍写 “mathematical community”，原文是 “mathematics”。28 行的 “referred” 应为 “refereed”。
  - `fact-check.md:25` 反引号里的首项系数引文也不是原句。
  - `fact-check.md:32、33` 把 “not the twisted leading coefficient” 归给 Artin README，实际在 `a-gh-lean-387-doc.txt:20`。
  - `images/README.md:70` 把 14:53 写成 PR 合入时间，那是提交时间，合并在 15:10。
  - `titles.md:7、26` 把 Brockman 的 “proof of the full…” 归给仓库和 PR，PR 原文是 “full … formula”。

## 已核无误
- **主帖一**：8 篇手稿、11 个 Comparator（逐条数过）、提交人与 Brockman 引语、解析延拓一句。
- **克雷状态**：Active 快照早于合入，抓取日志显示没有跳转到别的快照。[官网总表](https://www.claymath.org/millennium-problems/)现仍列 Active，未给定义。
- **MIT 页面**：[现页](https://math.mit.edu/~drew/openai-bsd/)仍只覆盖旧提交，没提 family 387。
- **主帖二**：提案人与日期、登记字段、2 年删除、两档罚款、“源自”定义、国会届满规则、新闻稿点名中国。
- **Mistral**：24 小时 44 分，近两日两起。
- **译注引文**：四张批注图的引文都与文字层一致。

## 未覆盖
- **图片**：封面、成图和 Grok 原图不在点名范围，没有打开。56.8 分和第 6 名只有 IT之家旁证。
- **取证记录**：四份 `evidence-*.md` 没有逐行核对，只定点查了 A 组的克雷部分。
- **没打开的点名存档**：`a-fx-danintheory-2.json`、`a-gh-formalization-old.txt`、`a-gh-formalization-schema-v04.txt`、FFTF、OSAI、新智元、Neon 2 泄露帖、FMF 三份、Douglas 两份、January、Mistral summary 与 components。
- **读不到**：《华尔街日报》原文、《自然》全文。
- **未判断**：数学证明是否正确；全文字数没有用工具复算。
