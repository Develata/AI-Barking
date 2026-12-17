**1216 期建议返修后再交终审。** 事实核对有一处 BLOCKER，`09-hf-wandr.png` 的标题把固定 99 题子集上的厂商自报结果写成了未限定子集的 WANDR 均分。成图视觉检查 **PASS / no blocker**。另有一处交付 BLOCKER，`sources/offsite.tsv` 的 8 条图片记录与本地成品字节数不符。

本次只读检查了 11 张正式成图和 4 张批注底图，逐张查看原尺寸与宽 270 px 的手机缩略图。核对依据为本期的[事实清单](/Users/develata/gitclone/AI-Barking/docs/2612/1216/sources/fact-check.md)、[一手材料摘录](/Users/develata/gitclone/AI-Barking/docs/2612/1216/sources/evidence-a.md)、[发布正文](/Users/develata/gitclone/AI-Barking/docs/2612/1216/doc_1216_publish.txt)和[卡片配置](/Users/develata/gitclone/AI-Barking/docs/2612/1216/images/cards.toml)。没有修改文件。

## 事实核对

### 需处理的问题

| 级别 | 图名与位置 | 依据与最小改法 |
|---|---|---|
| **BLOCKER** | `09-hf-wandr.png` 顶部标题 | 成图和 `cards.toml` 都写「厂商称 WANDR 均分追平 Opus 5.5」。技术报告限定固定 99 题子集，且比较的是 Hydra 高／最高档对 Opus 5.5 高档。现有译注保留了两项限定，标题仍容易被单独读成整个基准的结论。按事实清单已采纳的改法，改成「厂商称 Hydra 在 WANDR 99题子集上追平 Opus 5.5」，档位继续放在译注。 |
| **SHOULD_FIX** | `06-event-2.png` 底部「对你」 | 「自建推理鉴权可选，可关」把「可关」接在鉴权后。官方指南把自建端点的鉴权列为可选，把 `--no-search` 用于关闭检索。改为「官方 API 需 key，自建推理鉴权可选，内置检索需 key、可关闭」。 |
| **SHOULD_FIX** | `07-bark-2.png` 第②、③条 | ② 的「厂商自报」可由卡头识别为 Perplexity，但单读「同权重零样本」缺少「评测」。③ 的「据模型卡」「官方」没有写明主张者和定价方。改为「Perplexity 自报……K=8/16 同权重零样本评测」，以及「据 Perplexity 模型卡，Hydra 在 Vals 用单代理」和「Perplexity 每百万……」。法律榜 `$0.09/题` 与 API 单价本身核对一致。 |
| **SHOULD_FIX** | `01-tldr.png` 第二条、`06-event-2.png` 事实段末 | `第10/47` 有榜页依据，事实清单将两榜的 12月18日定义为抓取快照。省流未标日期，事件卡「Vals 榜12月18日」也没说是快照。分别补「12月18日快照」和「Vals 12月18日快照」。 |

### 逐条核对结果

| 图名 | 逐条结论 |
|---|---|
| `01-tldr.png` | **Cline** 的收购、停新注册、代码仍开源分别对应 Replit 与 Cline 公告。**Hydra** 的开放权重、法律研究 v2 第 10/47 对应模型卡及 Vals 模型页，快照日期见上。 |
| `02-roundup.png` | **① Cline、② Hydra** 按省流顺序排在前面，短标题与正文逐字一致，② 保留「厂商称」「部分题」。**③ Opensky** 的开源桌面代理和 4.5k 星均见 GitHub 原页，保留了 12月18日快照。清单混列的 L6 对应未上图的社区线索，建议把该行的图上事实只归到仓库原页。**④ Gemini Live Duplex 1** 的全双工和首登 AA 第 1 对应 Google 博客，Google 标签与「称」共同给出归属。**⑤ Meta** 保留单段最长 30 秒和音画同步。**⑥ Cognition** 保留「宣布收购」「交易金额」，与公告的进行中口径一致。**⑦ Gemini Titanium** 保留「首批对外」「获批伙伴」，与 Google 公告一致。共 7 条，无 L4 条目。⑦ 的来源涉及政府准入主体，可在内部标风控，成图仍可照常收录。 |
| `03-event-1.png`、`04-bark-1.png` | 事件段及「对你」保留了两份公告的日期口径、续费对象、积分和 ClinePass 的期限、Apache 2.0 及优惠券资格。吠点①有 Replit 署名，并把未列金额限定在双方公告。②的开源范围和期限成立，Cline 主体由卡头给出。③写清 Cline 署名、公告后 60 天和保留例外。 |
| `06-event-2.png`、`07-bark-2.png` | 321B 总参数、每 MoE 层的路由专家口径、MIT 权重许可、WANDR 99 题子集、档位、厂商自报的 1→4 代理结果，以及 Vals 两榜不同指标和分母均对得上。吠点①保留权重、API 和本地推理的区别。②保留建模延时，③保留每题成本与 token 单价，独立阅读时的署名和条件见上。 |
| `05-cline-join.png` 译注 | **PASS / no blocker**。主张者是 Cline，译文保留加入 Replit 及其目的。 |
| `08-hf-hydra.png` 译注 | **PASS / no blocker**。保留 321B 总参数、从 288 个路由专家中每 token 选 8 个、底模、训练方法和用途。 |
| `09-hf-wandr.png` 译注 | **PASS / no blocker**。译注保留厂商自报、单代理、同档增益、每任务成本，并用报告补足 99 题子集与双方档位。建议把「报告限定」也用于引出 99 题，方便读者区分截图原句与报告补充。标题另按 BLOCKER 处理。 |
| `10-vals-hydra.png` 译注 | **PASS / no blocker**。保留 Perplexity、开放权重、发布日期、最佳成绩、法律研究 v2 及第 10/47。 |

**事实覆盖边界**：本次核对的是本地一手存档与最终成图。AA 语音名次沿用 Google 署名自述，未独立核对 AA 榜页。WANDR 成绩未独立复现，Vals 名次和 GitHub 星数仅核对本期快照。Cline 关注册、续费、积分和数据删除条款有公告文本，`05` 只展示加入 Replit 的首段。

## 视觉检查

**成图可读性与证据呈现 PASS / no blocker。** 原尺寸下未见截断、漏行、文字覆盖、缺字形或错标主帖。渲染标题、页脚、译注及来源行未见编辑规范列出的规避平台名。四张批注都保留了底图中的完整文字块。底图均为段落截图，所截范围内没有表头或图例。四组编号 1 均能对应黄色原文高亮与蓝底译注。

| 图名 | 缩略图与原尺寸检查 |
|---|---|
| `00-cover.png` | **PASS / no blocker**。两行标题在缩略图上清楚，逐字与正文一致。符合 B 组「立体模型、浅色、标题嵌进物件、小人、查验」。看板娘双脚踩在卷帘门前的木台沿，脚下有接触阴影，左上暖光与柜台、铜锁一致。放大镜朝向挂锁。胸牌固定在衣服上，未见悬空头像、贴纸边框或画中画。 |
| `01-tldr.png` | **NICE_TO_HAVE**。两条都能读全，第二条把「权重」拆成两行。把「权重」作为一组换行即可。 |
| `02-roundup.png` | **PASS / no blocker**。7 条完整，首两条的底框与「详见前页」对应主帖。后 5 条序号、标签和续行无重叠。 |
| `03-event-1.png` | **PASS / no blocker**。事实段和「对你」分框，末行完整。 |
| `04-bark-1.png` | **NICE_TO_HAVE**。三条都完整，①的序号和开引号贴得很近。给开引号前留少量间距。 |
| `05-cline-join.png` ↔ `cline-join-raw.png` | **NICE_TO_HAVE**。标题、首段与两行高亮齐全，前一句末尾的 `today.` 留在高亮之外。红线末端带上了 `Replit` 后的逗号，配置的下划线止于 `Replit`。收短到词尾。 |
| `06-event-2.png` | **SHOULD_FIX**。这是文字最密的事件卡，缩略图表格数字偏挤，「12月18日」跨行。修事实文案时把日期与「快照」放在同一行，保留两榜数字和指标。 |
| `07-bark-2.png` | **PASS / no blocker**。三条与编号对齐，价格、版本及 `vLLM/SGLang` 在原尺寸可辨。 |
| `08-hf-hydra.png` ↔ `hf-hydra-raw.png` | **PASS / no blocker**。三行 quote 高亮完整，红线从 `321B-parameter` 跨行延续到 `token)`。底模链接自带的下划线仍可辨认。 |
| `09-hf-wandr.png` ↔ `hf-wandr-raw.png` | **SHOULD_FIX**。原文段完整，红线对应成本比较句。第一行 `medium,` 的逗号落在黄底之外，红线末端把 `task` 后的句点也带上了。补齐逗号的高亮，将红线收至 `task`。`Scaling team size…` 起的后续原文保留在高亮之外，符合 quote 的范围。 |
| `10-vals-hydra.png` ↔ `vals-hydra-raw.png` | **NICE_TO_HAVE**。三行原文完整，红线准确落在 `#10 of 47`。黄底末端带上了配置 quote 未包含的句点，建议把句点纳入 quote。 |

**缺图与小字**：本次 15 张图齐全。宽 270 px 时，页脚和批注英文细字需要点开，逐字核对已在原尺寸完成。Replit 新闻稿截图、Cline 折叠问答和 Vals 榜表未出现在这套成图里，四张批注也没有裁掉这些内容来支撑译注。

**交付 BLOCKER**：`01`、`03`、`04`、`06`、`07`、`09`、`10` 七张成图及 `vals-hydra-raw.png` 的字节数与 [offsite 清单](/Users/develata/gitclone/AI-Barking/docs/2612/1216/sources/offsite.tsv)不同。Vals 底图实测为 **883×168**，对应 01:58 的窄视口重拍，[配图说明](/Users/develata/gitclone/AI-Barking/docs/2612/1216/images/README.md)和事实清单仍指向 **1308×124** 的旧底图。最小改法是按[补拍记录](/Users/develata/gitclone/AI-Barking/docs/2612/1216/sources/b-shots-log.jsonl:3)更新底图出处，等返修成图确定后，用最终文件重生成字节数和 SHA-256，再核对上传对象。远端对象未在本次复核中验证。