**事实核对有 1 项 BLOCKER。视觉检查 PASS / no blocker。** `06-event-2.png` 把 MITNC 对工具和系统的排除条件从两项同时成立写成「控制或受益」，扩大了条款范围。建议修正卡文、正文和事实清单对应行后再交终审。本次为只读复核。

## 事实核对

逐条对照了 [cards.toml](/Users/develata/gitclone/AI-Barking/docs/2612/1219/images/cards.toml)、[事实清单](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/fact-check.md) 和所涉本地一手存档。

| 图名与位置 | 级别 | 依据与最小改法 |
|---|---|---|
| `06-event-2.png` 事实段 | **BLOCKER** | MITNC §2(a)(iii) 要求工具或系统由 Anthropic 或其关联方拥有、运营或控制，**且**在为其利益运行的范围内才受排除。改为「排除 Anthropic、其关联方、代表它们行事的人，以及由它们拥有、运营或控制且为其利益运行的工具与系统」。星数、次日晚的时间点、`llm.asm` 当时采用及材料范围与存档相符。「下代 Opus 拦预训练」宜写明是 Anthropic 公告将限制 **LLM 预训练研究**。 [许可证 §2](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/b-mitnc-license.txt:32) |
| `06-event-2.png`「对你」 | **SHOULD_FIX** | 自用例外的主体是独立第三方**被许可方**。「不授其留存或训练权」的「其」容易指回用户。改为「独立被许可方可为自身非 Anthropic 用途使用自选工具，但此举不授予 Anthropic 或其关联方留存、训练等权利」。换挂权限、发包元数据和衍生权重延续限制有据。 [许可证 §2(c)](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/b-mitnc-license.txt:61) |
| `02-event-1.png` 事实段与「对你」 | **SHOULD_FIX** | 合入时间、4 篇 2,569 页、主文 896 页、PR 自报 23,600 个 Lean 源文件、作者归属、Altman 所贴旧版标题及克雷口径均与清单相符。复验对象宜写成「MIT 公开的弱 BSD 导出包，解压后 9.33 GB」，明确包的范围和体积口径。 [事实清单·主帖一](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/fact-check.md:7) |
| `01-bark-1.png` 两条吠点 | ① **PASS / no blocker**，② **SHOULD_FIX** | ① 媒体署名、标题与正文的区分、230 万次采样的查找范围和克雷 7 题分栏均保留。② 45 秒、6 项挑战 48 项检查、三公理、论文与形式化的边界均有据。把「PR 仅跑锁帖、缺 Lean 校验」收紧为「该 PR 公开 Checks 仅见锁帖，无 Lean 检查」，把「依赖208.9万行」写明为闭合依赖**总行数**。 [事实清单·主帖一](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/fact-check.md:14) |
| `05-bark-2.png` 两条吠点 | ① **PASS / no blocker**，② **SHOULD_FIX** | ① 新浪财经引语、仓库自述、OSD 第 5 条和 `Other` 均有据。②「同文」改为「新浪财经」，并把第 3 条写成「合资格科研和文化遗产机构为科学研究挖掘其依法可访问的材料」。`robots.txt` 句及已取得的旧版副本沿用原授权的口径可保留。 [事实清单·主帖二](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/fact-check.md:24)、[欧盟指令第 3、4 条](https://eur-lex.europa.eu/legal-content/EN/ALL/?uri=celex%3A32019L0790) |
| `03-openai-bsd-pr10.png` 译注 | **PASS / no blocker** | 提交者、全部 6 份定理头部、归一化空白后的比对结果、未在本地运行两个工具，以及 23,624／23,600 两个计数均与底图相符。 |
| `04-mit-sutherland-bsd.png` 译注 | **SHOULD_FIX** | 署名、commit、6×8＝48、退出码、三公理和论文边界均有据。译注漏了原句的关键对照对象。补「各项比较和内核检查均接受解答导出，核对所依据的挑战对象在隔离核验机上独立构建」。 [MIT 核验页存档](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/a-mit-sutherland-bsd.txt:7) |
| `07-mitnc-not-oss.png` 译注 | **PASS / no blocker** | 保留了仓库自述、OSD §5 的适用对象、MIT 衍生关系、OSI／FSF 分类和 `Other` 标签。 |
| `08-mitnc-license-optout.png` 标题与译注 | **SHOULD_FIX** | 「保留挖掘权」单读容易理解为保留自行挖掘的权利。标题可改「MITNC 第 2 条 · 声明限制排除方进行文本与数据挖掘」。译注已保留排除方、授权范围、文本所援引的法律及第 4(4) 条边界，再为第 3 条补上「为科学研究」。事实清单里的「商业 TDM」也宜改为「第 4 条的一般 TDM 例外」。 [许可证 §2](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/b-mitnc-license.txt:23)、[欧盟指令第 3、4 条](https://eur-lex.europa.eu/legal-content/EN/ALL/?uri=celex%3A32019L0790) |

**`09-roundup.png` 九条卡文**逐条对照了正文与事实清单。两条主帖标题逐字一致、顺序正确。总计九条，无 L4 项。 [事实清单·速览](/Users/develata/gitclone/AI-Barking/docs/2612/1219/sources/fact-check.md:29)

| 条目 | 核对结果 |
|---|---|
| OpenAI、MITNC 两条主帖 | 各 **PASS / no blocker**。小标题与正文对应。 |
| METR | **SHOULD_FIX**。写明 Tim Hua 的研究笔记，并补「基础提示下」，以限定 3.6%–59.5% 和合并有效样本 114 的适用组。 |
| Helium | **SHOULD_FIX**。入／出价、默认档对上代最高分的比较均相符。写「谷歌称」「输出词元少超 40%」，避免读成输出费用降幅。 |
| Meta | **SHOULD_FIX**。约 296 亿是模型卡口径。把「4位量化及KV缓存」写成「4 位权重与 4 位 KV 缓存」，补回 32 GB RAM 跑百万上下文的条件。 |
| Anthropic | **SHOULD_FIX**。拟资助上限与猜想数量有据。改为「限经所在高校或非营利机构同意的研究者申请」，明确申请主体。 |
| Codex | **PASS / no blocker**。保留了 OpenAI 内部 94 人、最高重要性且实际已答的子集及 33% 随机基线。 |
| SDK | **PASS / no blocker**。写的是两个 SDK 合入主分支，并保留「未标记未必直连」。 |
| ATIF | **NICE_TO_HAVE**。「发 v2」可写成「Harbor 发布与谷歌合编的 ATIF v2 规范」，单读能识别发布物与双方角色。Agents CLI 2.0 alpha 相符。 |

**事实未覆盖**：完整论文的数学正确性、论文与 Lean 的逐项对应、独立复跑 48 项检查，以及 MITNC 在具体司法辖区的可执行性。`08` 涉法律条款，核对到条文与许可证的声明范围。

## 视觉检查

用原尺寸及 **240 像素宽**缩略图检查了 5 张成图和 4 张底图。成图标题在缩略图可辨，原文和页脚小字需点开读。原尺寸未见截断、漏行、文字互盖、缺字形或错贴主帖。批注编号均在原图外侧，对应黄色高亮和译注编号。所附底图没有独立表头或图例。

| 成图 | 级别 | 所见与最小改法 |
|---|---|---|
| `00-cover.png` | **PASS / no blocker** | 两行标题在缩略图清楚，与正文逐字一致，「896页」与事实清单相符。中签为浅底、复古印刷、顶部横排、探头查验。右下方厚手稿遮住角色下身，扶纸的手和放大镜建立了接触关系，镜下软影与画面漫射光协调。未见悬空头像、贴纸边框或画中画。 |
| `03-openai-bsd-pr10.png` | **NICE_TO_HAVE** | 底图的 `Reviewing the diff` 和两段原文都在。两行高亮覆盖配置的 quote，红线正对未本地运行那一句。PR 存档显示两段之间还隔着一条命令说明，可在页脚把「原文截图」明确成「原文节选」。 |
| `04-mit-sutherland-bsd.png` | **NICE_TO_HAVE** | 底图四行全在，红线落在检查结果和 48/48 上。最后 `Quot.sound` 后的句点仍可见，但落在黄底外，而配置的 quote 含此句点。可把末行高亮延伸至句点。 |
| `07-mitnc-not-oss.png` | **PASS / no blocker** | 底图四行、蓝色链接及 `Other` 完整。四行高亮连续，红线对应 `not OSI Open Source or FSF Free Software`。 |
| `08-mitnc-license-optout.png` | **SHOULD_FIX** | 第 2 条小标题及末尾未高亮的授权否定句都完整。五行高亮与配置矩形相符，成图缺少强调适用对象的下划线。可改用 `quote` 定位，并下划 `against Excluded Parties`。 |

实际成图的标题、页脚和译注未出现编辑规范点名避用的平台。`03`、`07`、`08` 页脚有 `github.com`，`07` 译注有 `GitHub`，均是仓库出处或许可标签说明，且该名称未列入本仓库的禁用平台清单。

**视觉未覆盖**：清单内无缺图。`01`、`02`、`05`、`06`、`09` 按委托只审配置文字，版面未评。封面胸牌、批注英文和页脚小字在 240 像素宽缩略图难以逐字辨认，已在原尺寸查看。

