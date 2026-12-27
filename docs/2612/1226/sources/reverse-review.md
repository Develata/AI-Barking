**不通过：2 个 BLOCKER。** 另外 `images/cards.toml` 不存在，所有卡片文字和译注都没法审。

下列增减字数按每字符计 1；全文 999 字是作者自报，我只确认它在 990–1000 之间。

## BLOCKER

**1. 吠点②把全仓库标记当成本批 BSD 的状态**（`doc_1226_publish.txt:15`，`fact-check.md:33`）
- **原句**：“但仓库文件自标‘Partial progress.’‘unchecked’”。
- **证据**：
  - 两处分别是 `a-gh-formalization-yaml.txt:1202` 的顶层 `status.scope` 和 `:2450` 的顶层 `review.status`。这个文件是整个仓库的形式化目录。
  - [v0.4 schema](https://raw.githubusercontent.com/mathlib-initiative/formalization.yaml/main/schema/v0.4.schema.json) 把 `scope` 定义为 “describe the scope of the project”。
  - MIT 查过的旧提交 [25d68c07](https://raw.githubusercontent.com/openai/math/25d68c071b4859f800ddbe07a3d51f37830104d2/lean/formalization.yaml) 里，这两行已经存在。
- **影响**：读者会以为 OpenAI 自认这批 BSD 只完成一部分、未经检查。这是断章，而且撑着吠点②的转折。
- **修订**：改成“，也写明 Artin 扭曲只验到零点阶”（−19 字）。依据是 `a-gh-pr11.txt:232`。

**2. Fusi 速览误译**（`fact-check.md:98`）
- **原句**：“静默删病毒检测”。
- **证据**：`d-fusi-fx.json` 原文是 “silently dropped the viral assays from proteingym”，指蛋白质基准里的病毒类实验项目。
- **影响**：读者会理解成删了杀毒或病毒检测功能。
- **修订**：“微软研究院 Fusi 称 GPT 6.3 Astra 静默漏掉基准里病毒类实验”（39 字）。

## SHOULD_FIX：主帖一

**3. README 引文缺了前一句**（正文 15 行）
- **证据**：`a-gh-bsd387-readme.txt:5` 先说 Theorem 1.1 已给出 1 附近圆盘上的全纯延拓，再说全局延拓和函数方程仍开放。
- **影响**：只引后半句，会让人以为主定理有缺口。这句话也只在主论文 README 里，`fact-check.md:35` 并列的仓库 README 没有。
- **修订**：“主论文 README 称已得1附近的解析延拓，全局延拓和函数方程一般仍开放”（+9 字）。

**4. 克雷改列 Active 缺时间**（正文 11 行）
- **证据**：Wayback 显示，北京时间 12-27 01:25 前已是 Active，本次合入在 15:10。
- **影响**：现在的写法像是克雷在回应这批手稿。存档里也没有 Active 的定义。
- **修订**：“克雷官网在此次合入前已把 BSD 改列 Active”（+6 字）。

**5. “同组织”是推断**（正文 14 行）
- **证据**：API 只给出 `COLLABORATOR`，组织归属是从 `-oai` 后缀猜的。
- **修订**：改“协作者”（0 字）。

## SHOULD_FIX：主帖二

**6. “美众院拟登记”主体错**（正文 5、17 行）
- **证据**：BillStatus 只有两名议员提出和转交委员会，众议院没有表决。第 5 行还漏了“特定”。
- **修订**：小标题改“美两议员提案登记特定 AI 模型下载者”（+2 字），第 5 行同步改（+4 字）。

**7. 漏了法案即将失效**（正文 21 行）
- **证据**：本届国会 1 月 3 日届满，未成法的法案作废，须重新提出（[国会图书馆](https://ask.loc.gov/law/faq/334496)、[参议院](https://www.senate.gov/general/common/generic/NewCongress_faq.htm)）。
- **影响**：这是“对你”里最有用的一条，正文和事实清单都没有。
- **修订**：补“；本届国会1月3日届满，未过须重提”（+17 字）。

**8. “不是‘下载实名’”站不住**（正文 24 行）
- **证据**：下载者要交姓名、验证过的邮箱和电话，明知造假要罚款，这正是多数读者理解的实名。“外部常见概括”也没有存档出处。
- **修订**：“下载者不用交政府证件，但要交姓名、国家、单位、验证邮箱和电话等”（−4 字）。

**9. 范围和罚则不准**（正文 19、21、25 行）
- “改外国模型”过宽，法条只限 FEOC 的基础模型。改“改 FEOC 模型”（+4 字）。
- 参数门槛不是唯一入口，部长指定或上传者声明也算。改“由商务部长定，也可直接指定”（+4 字）。
- 用户罚款漏了“每次”（+2 字）。
- FEOC 全文没有解释。首次出现写“受关注外国实体（FEOC）”（+7 字）。

**字数**：第 1、3–9 条合计约 +32 字。删掉“；原文没写‘国籍’‘人脸’或‘生物识别’”（−20）和“‘下载’含网站、命令行和 API，”（−17），全文约 994 字。

## SHOULD_FIX：速览与记录

**10. Grok 4.8**（`fact-check.md:95`）
- **证据**：
  - 晒图帖没提 Grok 4.8、56.8 或第 6，图上写的是 “1.8T frontrunner”。
  - 副标题写明分数是 “Midpoint of pending-task range”，事实清单漏记。
  - “last AA benchmarks” 更像“最近一次”，不是“旧”。
  - 原图没有入库，我看的是 `/tmp/c-fx/chart.jpg`。
- **修订**：“马斯克晒图：未发布的 1.8T 模型测得 56.8 分，按 AA 榜可排第6”（38 字）。原图归档，备注补上中点口径。

**11. Mistral**（`fact-check.md:96`）
- **证据**：24 小时 44 分是工单从创建到关闭的时间。修复约 4.5 小时后已在推送，之后是整夜观察。12 月 22 日另有一起故障，“两起”需要时间范围。
- **修订**：“Mistral 近两日两起故障已恢复，较长一起工单历时24小时44分，未公布根因”（40 字）。

**12. 《华尔街日报》**（`fact-check.md:94`）
- **证据**：转载原文是 “including” 四款工具，用于几乎每个环节；筛选数据的是 “AI-built tools”。原句把两处拼成了“用四款工具筛选”。
- **修订**：“据《华尔街日报》报道，与朝鲜相关黑客几乎每步都用美国 AI，含筛选窃得数据”（37 字）。

**13. 过程记录与实际不符**
- `sources/README.md:11、15` 称速览与 `cards.toml` 逐字一致，并指向 lint 结果，但文件不存在。
- `titles.md:25` 称读者稿检查和反向核验后保留标题，`fact-check.md` 却写“待执行”。
- **修订**：按实际状态改写。

## NICE_TO_HAVE
- **`fact-check.md:25`、`:28`**：反引号里的英文不是逐字原文。例如克雷原文是 “global mathematics community”。
- **`fact-check.md:30`**：写 check-runs 为 0，但 PR 页面显示 “1 check passed”，应并记。
- **`titles.md:3`**：“提交与 PR 合并相隔 83 秒”有误，83 秒是 PR 创建到合并。
- **幻觉引用**：128193 出自 Haas 发布稿，《自然》摘要只写“逾 10 万”，备注应分清。
- **AI-Hulud**：两家原文都写 “AI Hulud”，没有连字符。

## 已核无误
- **主帖一**：标题的主张者、83 秒、提交时间、8 篇与 11 个 Comparator、Brockman 引语、MIT 48/48 的范围。
- **主帖二**：法案日期、登记字段、2 年删除期限、罚款金额。

## 未覆盖
- **卡片与成图**：全部卡片文字、译注、封面和正式配图。`cards.toml` 补齐后须重审。
- **取证记录**：四份 `evidence-*.md` 没有逐行核对。主执行方与我不同家族，按要求应补。
- **未打开的点名存档**：
  - A 组：新浪稿、strongbsd、isitsolved、`a-fx-danintheory-2.json`
  - B 组：FFTF、OSAI
  - C 组：AA 模型页、Cornell、FBI、《耶路撒冷邮报》、Neon 2 泄露帖、新智元
  - D 组：FMF 三份、CSO、TechCrunch、Douglas 两份、January、Mistral summary 与 components
- **只做了定点查找**：Artin twist README、commit JSON、BillStatus、两份 USC、IT之家、Tovima、AIR、GitGuardian。
- **读不到或未判断**：《自然》全文、《华尔街日报》原文；数学证明是否正确。
