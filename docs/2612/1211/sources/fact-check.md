# 1211 期事实核验清单

口径：时间一律北京时间（UTC+8），括号内保留原时区。级与结果按 `EDITORIAL.md`「事实分级」与「核验与纠错」：✅ 已对照一手 / ⚠️ 仅二手或部分支持 / ❌ 与来源不符。存档在 `docs/2612/1211/sources/`（同名文件；A 组部分存档实际文件名带双前缀 `a-a-*`，B 组为 `b-b-*`），逐字摘句见 `evidence-<组>.md`。

## 主帖一：得州 67% 没客户（A 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注（条件、时区、口径） |
|---|---|---|---|---|
| 12月10日（当地），ERCOT 提交 146 页报告 | L1 | ✅ | `a-ercot-report.pdf`、`a-ercot-cover.pdf`、`a-puc-item-101.html` | 封面 "DECEMBER 10, 2026"；PDF CreationDate 2026-12-10 12:58 CST（＝北京 12-11 02:58）；PUC File Stamp 只有日期 12/10/2026。正文写「当地」以免被读成北京 12-10 |
| 报告分析 429 个拟并网设施的回函 | L1 | ✅ | `a-ercot-report.txt` 第 4 页 | `429 of the 433 total responses received are analyzed here`；样本是 ERCOT 区域内 ≥25MW 的拟并网大型负荷（含虚拟货币挖矿），433 份回函中 4 份晚到未纳入 |
| 申报取电上限合计 177.4 吉瓦 | L1 | ✅ | 同上 | `representing 177.4 GW of requested grid demand`；是各项目自报的**非同时**最大取电需求之和，不是并网容量，也不是用电量 |
| 其中 286 个（67%）没有终端客户 | L1 | ✅ | 同报告第 121 页 | `286 of 429 facilities (67%), holding 61% of requested grid demand, report no end-use customer for their computing capacity`；另 39 个（9%）部分有、104 个（24%）全有；时点 2026 年 10 月申报 |
| ERCOT 电网的小时峰值纪录是 91.1 吉瓦 | L1 | ✅ | 同报告第 5、31 页 | `the highest demand the ERCOT grid has recorded (91.1 GW, July 22, 2026)`、`record hourly peak of 91.1 GW`；是小时峰值纪录，不是装机容量。与 177.4 并列时正文已各自写明口径（取电上限／小时峰值） |
| 报告写明结论全来自开发商回函、未核实 | L1 | ✅ | 同报告第 4 页 Executive Summary 首段 | `the conclusions in this report are based entirely on responses provided by developers and have not been independently verified by ERCOT` |
| 合计「高估了最终接入量」 | L1 | ✅ | 同报告第 12 页 KEY CAVEATS；封面信第 2 页 | `The total amount of requested grid demand overstates what will connect` |
| 对你：报告没测算电价或账单影响 | L1 | ✅ | 同报告全文 | 报告未给可靠性/充裕度评估、无电价或账单测算，也没有政策建议；只否证「报告给了电价结论」，不等于电价不会变 |
| 对你：PUC 在 17 日公开会议上讨论 | L1 | ✅ | `a-a-ercot-release.html` | 新闻稿只给日期（2026-12-17）、未给时刻，故不换算北京时间；同期写 Batch Zero 研究 2027 年 1 月恢复 |
| ①「286 个合计 108 吉瓦」是折算，报告只写占申请电量 61% | L1 | ✅ | 同报告第 121 页 | 全文 `grep "108"` 只命中页码；61%×177.4＝108.2 GW 为派生值。英文稿（Yahoo）写 roughly 108 GW、转载图表标 107.9 |
| ②通信世界写「仅 142 个已确定终端客户」 | L5（转述） | ✅ | `a-qq-ercot-2.txt` 第 19 行（news.qq.com/rain/a/20261212A090UT00，北京 12-12 12:18） | 原句「根据开发商自行申报的数据，仅142个项目已确定终端客户，其余286个项目尚未签订任何用户合同」 |
| ②报告是 104 个全有、39 个部分有，429 减 286 得 143 | L1 | ✅ | `a-ercot-report.txt` 第 121 页 | `39 facilities (9%) have customers for part of their capacity, and 104 (24%) have customers for all of it`；143＝429−286。**「已确定终端客户」把「部分有」与「全部有」并成一类，且数字差 1** |

**已撤回的一条吠点**：初稿写「财联社称审核含『开发进度』，Batch Zero 报告四类问题里没有这一项」。反向核验指出该报告 §4.2 表 2 明列 `Development activities completed and underway (site preparation, …)`（`a-ercot-batchzero.txt` 第 886 行），财联社的说法并不与原文冲突。该条已整条删除，换成通信世界 142 的口径错。

未进正文但已核：18 个项目 11,237MW 被剔除（表 1：344 个/180,072MW 通过）；252＝344−110（110 个在州长 8-3 信前已通电、不在核验范围）；4.0 万亿美元为 423 个设施自报的 `gross capital investment at full buildout`（完全建成时的总资本投资，非已投），2,140 亿补贴里仅 540 亿（25%）已获批或签执行协议、950 亿（45%）只是「已识别」。

## 主帖二：论文 900 篇是加出来的（B 组）

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 12月10日（美东），Blacklight 报告 500 篇 | L1 | ✅ | `b-b-blacklight-report.html`（dateline `2026-12-10`） | 页面只有日期、无时刻，也未写时区；「美东」是按发布方所在地与中文侧 12-11 早间起量的推断，正文可接受，事实清单如实记 |
| 500 篇论文里有数值可由随机数生成器复现、无模拟声明 | L1 | ✅ | 同上 | `In 500 published scientific papers, numbers presented as measured data match the outputs of random number generators`；命中定义＝逐位一致，且论文与补充材料均未声明为模拟。原稿写「图中当实测数据呈现的数值…逐位一致」被复核判为过强（部分匹配出自底层数据、亦有按原数据精度取整的情形），已改为现措辞 |
| 同日 Dan Elton 筛查约 796.6 万篇、标出 419 篇候选 | L1 | ✅ | `b-b-elton-blog.html`、`b-b-mso-findings.html` | `datePublished 2026-12-10T23:58:25Z`＝北京 12-11 07:58；`Papers screened 7,965,839`；419＝数据表 77＋补充材料 237＋矢量图 105（自算闭合）。原稿写「发 419 篇」易读成发表 419 篇论文，已改「标出…候选」 |
| 代码开源 | L1 | ✅ | `b-b-rngdetect-repo.html` | Apache-2.0；覆盖 18 种生成器、1,105 个种子 |
| 两家都写明不作动机判断 | L1 | ✅ | `b-b-blacklight-report.html`、`b-b-rngdetect-repo.html` | Blacklight `we make no claims about intent`，并把模拟、作图抖动、蛋白组插补列为已剔除的合法命中；README `A hit shows where the values came from. It does not show intent` |
| 对你：Blacklight 公开名单，Elton 开源检测代码 | L1 | ✅ | 同上 | 500 行 CSV 含 `source_data_link` 与复现配方 |
| 对你：被标出不等于被认定造假 | L1 | ✅ | 同上 | 发布方原句；原稿「这 500 篇无撤稿声明」已删（那是发布方 2026-12-10 自查 Crossref 的结果，范围没写清） |
| ①「900 篇」是把 500 与 419 相加，两家名单有重叠 | — | ✅ | `b-b-elton-blog.html`、`b-b-blacklight-report.html` | 500＋419＝919；两家各扫各的语料与深度 |
| ①Elton 自己写「重叠度不高」 | L1 | ✅ | `b-b-elton-blog.html` | `The overlap between our findings is not that high`；配图 Venn 为 273 / 150 / 350 |
| ②0.45% 只见于 Elton 转述，没给分母 | L3（单一转述） | ⚠️ | 同上 | `Derik told me his hit rate for Nature Communications papers in the Europe PMC corpus is 0.45%`——口头数字，Blacklight 博文与 CSV 均未发布。原稿写「0.45%是65除以89,376」中的分母出自作者所附图表、本机按二手转录识读，已整段删除，改为不报分母 |
| ②他自己的数是 0.073% | L1 | ✅ | 同上 | `much higher my hit rate for Nature Communications, which was 0.073%`（原文如此）。两数相比约 6 倍，但分母不同，正文只写「不是同一把尺子」 |

**已撤回的一条**：初稿写「并集约 773 篇」。Venn 的 MSO 一侧是 423，与博文 419 差 4 篇，773 只能由转录图得出；按正文两数算应为 769。该数字已从正文与省流删除。

未进正文但已核：419 篇里作者只人工复核 34 例（33 成立），项目页流程图另标 377 条「Not yet reviewed by a human」；`top-level` 定义为 Sonnet 5.5 判定「未披露且无合理解释」；Nature Biomedical Engineering 那篇已有 2026-11-20 编辑声明；起点 PubPeer 评论为 2026-10-02、匿名。

## 主帖三：TensorFlow 官方没说弃用（D5 条）

| 文中事实 | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 12月9日，谷歌在 TensorFlow 2.22 博客重申… | L1 | ✅ | `d-d5-tf-blog.txt`（developers.googleblog.com/whats-new-in-tensorflow-222/） | 博客署 `DEC. 9, 2026`、无时刻；GitHub `v2.22.0` release 标 30 Nov 18:02；中文媒体与 The Register 记 12-10。正文取博客署期，用「博客」归属，不给北京时刻 |
| 继续修安全漏洞与关键 bug、更新依赖 | L1 | ✅ | 同上 | `we will continue to focus our resources exclusively towards fixing critical bugs and updating dependencies`，其下列 Security and bug fixes / Dependency updates / Community contributions 三项 |
| 建议新的生成式 AI 工作看 Keras 3、JAX 与 TorchTPU | L1 | ✅ | 同上 | `we recommend exploring our latest updates for Keras 3, JAX, and TorchTPU for new work in Generative AI`；原词 recommend exploring，范围限新的生成式 AI 工作 |
| 全文没有「维护模式」 | L1 | ✅ | 同上 | 博文全文 `maintenance` 出现 0 次 |
| 也没给停更日期 | L1 | ✅ | 同上；`d-d5-tf-gh-release.txt` | 无 EOL、无 end-of-life 表述 |
| 对你：2.22 起 TensorBoard 不再默认安装，用 `tf.summary.*` 的人要自己装，否则报错 | L1 | ✅ | `d-d5-tf-gh-release.txt` | `The TensorBoard dependency is no longer included by default…please install the tensorboard package separately`，否则 `ImportError`；写在 release notes，不在博客正文 |
| ①「谷歌放弃」是媒体概括，官方没给期限 | L1 | ✅ | 同博客 | 官方只写继续修关键 bug 与更新依赖，并明写 TensorFlow 继续为生产环境提供稳定性 |
| ①The Register 把它概括为「维护模式」 | L4 | ⚠️ | The Register 报道（标题与正文，未存档全文） | 该报定性用词；正文只写「把它概括为」，不声称是最早出处、不引其原句 |
| ②这不是新政策：3 月的 2.21 已写同样三项 | L1 | ✅ | `d-d5-tf-221.txt` | `Going forward, we will exclusively focus on:` 加同样三项，并把 TensorBoard 一并列入承诺范围；2.22 是复述 |

## 视觉复核

`barking review docs/2612/1211 --visual --brief --reviewer codex --executor deepseek --run`，复核方 Codex（gpt-6.2-sol，effort medium），4 分 03 秒，报告全文 `$TMPDIR/barking-review/1211/visual-report.md`。附图 15 张（12 张 publish + 3 张批注底图），视觉检查 `PASS / no blocker`。

**两条事实性 BLOCKER，均已改并重渲：**

| 图 | 问题 | 处理 |
|---|---|---|
| `01-tldr.png` 论文栏 | 分号后省主语，单读会把 419 篇归给 Blacklight | 省流事实改为「Blacklight 报告500篇论文里有数值可由随机数生成器复现；同日 Dan Elton 标出419篇候选」。为让两段都能逐字对上，正文把 Elton 那句改成「同日 Dan Elton 标出419篇候选（筛查796.6万篇）」 |
| `02-roundup.png` 第 8 条 | 路透属 L4，成图缺 ⚠️，事实清单也标成 ✅ | 卡片改成「⚠️ 据路透报道，OpenAI 上海设供应链公司」，删去「对大陆政策未变」（路透陈述的是长期政策，不是一次变更核查）；清单同步为 L4／⚠️ |

**已采纳的 SHOULD_FIX：**

- 速览四条各补回限定：马里兰改为「州长签令称遭“AI 驱动”网攻，失业金系统下线」（删掉超出核查范围的「联邦没说技术归因」）；Meta 改为「用4人共263小时 fMRI 做离线感知重建」；Astra 改为「AA 指数每任务 $6.13，Terminal-Bench $4.40」；Kimi 补回「昇腾超节点」与「LoRA」。
- 省流 TensorFlow 栏补主张者「谷歌在 TensorFlow 2.22博客重申」。
- 三张译注按原文改：`11` 补「2.22 及后续版本」与「只用于」（原句 `exclusively`），并把「没写维护模式」标明是本号观察；`05` 补回原句后半的两个条件（不是每个项目都会建成、通电的未必按期达到计划负荷），「申请需求」改为「申报取电需求」；`08` 补一句 Venn 的 423 与博文 419 差 4 篇、作者未解释。
- 图题 `11` 改为「只修关键 bug、更新依赖」。

**未采纳（记录理由）：**

- 「省流与速览短题省掉自报口径」：省流卡三条事实都必须逐字取自正文，正文第一条已写「报告写明自报、未核实」在事件卡与批注图里；卡片本身无空间再加「ERCOT 报告称」。保留 `titles.md` 的说明。
- 「省流/速览加 `Terminal-Bench 4.1` 版本号、AA 的 max 档」：40 字上限装不下两个基准名加版本号加档位，改为在速览卡写基准名、在 `images/README.md` 与本节记全称与档位（AA Intelligence Index 为 max 档，Terminal-Bench 4.1）。
- 「批注加下划线标出 `not been independently verified`／`not that high`／`exclusively`」：属可选提示，高亮已覆盖整句，本期不加，避免同卡内两套标记互抢。
- 「§6 速览第 6 条 `Terminal-Bench` 断行」：由模板按字宽自动换行，非内容问题，记入下期模板待办。

**视觉检查结论（PASS）**：12 张图齐全、顺序与 `images/README.md` 一致；未见截断、漏行、文字互盖、缺字形或主帖标签错配；渲染文字与页脚未见需避开的平台名。封面两行标题与正文标题逐字一致，未见看板娘、圆章或预留圆框。


## 速览条目核验

本期正文不含速览段，速览只上聚合图 `images/publish/02-roundup.png`，条目文字见 `images/cards.toml` 的 `[[roundup]]`。

| 速览条目（卡片文字，逐字） | 级 | 结果 | 一手来源 | 备注 |
|---|---|---|---|---|
| 286个没有终端客户 | L1 | ✅ | 同主帖一 | 主帖短题 |
| 900篇是加出来的 | L1 | ✅ | 同主帖二 | 主帖短题 |
| 官方没说弃用 | L1 | ✅ | 同主帖三 | 主帖短题 |
| 马里兰州长签令称遭“AI 驱动”网攻，失业金系统下线 | L1 | ✅ | `d-d1-governor.txt`、`d-d1-eo.txt`（行政令 01.01.2026.23） | 「AI 驱动」是州长与行政令的定性（原句 `powered by artificial intelligence`）；联邦只见劳工部督察长「active criminal investigation」的说法，无公开技术归因。卡片不写州数——四个口径（至少 17 州受影响、至少 7 州下线、美联社实测 9 州站点离线、路透与 CNBC-TV18 写「十多个州」）都出自一名未具名州官的转述，压不进 40 字。BEACON 为保护数据暂时下线 |
| Meta 用4人共263小时 fMRI 做离线感知重建 | L1 | ✅ | `d-d2-gh-repo.txt`、`d-d2-pdf.txt`、`d-d2-demo.txt` | 4 名受试者、263 小时 fMRI；离线重建（官方 `not live decoding`）。不写「要每人单独训练」——论文写跨人仍有高于随机的表现、只是保留 41–55%；也不写 16/17（对照组是 8 个专用解码器，写不下） |
| AA 指数每任务 $6.13，Terminal-Bench $4.40 | L3/L1 | ✅ | `d-d3-aa.txt`、`d-d3-openai.txt` | 左侧是 Artificial Analysis Intelligence Index（max 档）每任务成本，右侧是 OpenAI 表里 Terminal-Bench 4.1 的每任务成本；两者的对照都是 Claude Fable 5.2（$26.54 / $49.98，约 4.33 倍与 11.36 倍）。卡片点名前只写缩写，正文与 README 给出全名 |
| 负责人称 K3.1 Pro 在昇腾超节点完成 0Day 与 LoRA 验证 | L2 | ✅ | `d-d4-c114.txt`（大会通稿）、`d-d4-ithome.txt`（现场稿引黄震昕） | 归给个人（月之暗面企业业务负责人黄震昕）；通稿只有「超节点 0Day 适配及 LoRA 微调验证」。不写 128 卡与 2.8 万亿——128 卡只见现场稿、2.8 万亿是模型规格（模型卡写 2.8T 总参数、104B 激活），40 字装不下必要条件 |
| ⚠️ 据路透报道，OpenAI 上海设供应链公司 | L4 | ⚠️ | `c-reuters.txt` | 路透引 OpenAI 发言人：该实体「为支持供应链运营而设」，并陈述公司长期不让大陆与香港用户使用其模型与 ChatGPT（原文未用「不变」字样，卡片用「未变」是对该段陈述的概括）。登记项（成立日、认缴 50 万元、经营范围）未取得一手，卡片不写 |
