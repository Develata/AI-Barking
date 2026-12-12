# 1211 期配图说明

上传：全选 `publish/` 文件夹，按文件名升序依次上传（`publish/00-cover.png` 为首图）。只出 3:4 封面，无横版。`cards.toml` 的 `date = "12月13日"` 是刊期（卡片页脚日期），不是制图日；本期的取证与成图都在 2026-12-12 夜间至 12-13 凌晨。

## 封面

- 封面抽签：画风=技术图版；底色=亮色；标题=顶部横排；看板娘=无出镜；动作=查验
- 抽签种子：首抽，种子 `15978162927808715368`（由 `barking cover-draw docs/2612/1211` 生成）；本期排除项：画风（东方传统 1208、像素游戏 1209、黑白漫画 1210）、底色（深色 1210）、标题（手写字 1210）、看板娘（角标 1210）、动作（反应 1209、旁观 1210）
- 生成方式：`codex exec -m gpt-6.2-sol`（`model_reasoning_effort="medium"`，`-s workspace-write`，`--ephemeral`），内置 `image_generation`；B 组为「无出镜」，调用不带参考图。输出 1086×1448（3:4）。codex 侧两次把成图复制到指定路径被沙箱拒绝，成图从 `~/.codex/generated_images/<会话>/<执行>.png` 取出后逐字核对
- 候选数：2 张（A 拟物版面雨夜变电站 + 探头；B 技术图版亮橙 + 无出镜），未追加
- 实际提示词：`/tmp/barking-cover/1211/A/prompt.md` 与 `/tmp/barking-cover/1211/B/prompt.md`（库外草稿，选 B）
- 选中理由：选 **B**。① 亮橙高饱和底 + 深蓝单线剖面图，手机缩略图里标题和图形都清楚，是前 3 期没有的配色与画法；② 图面把「一张并网图上大部分格子空着」画成了虚线连下去的一排方框，只有前两格打了勾，放大镜压在空格上——和正文口径（429 个里 286 个没有客户）同向，不夸大；③ 标题横贯顶部，两行都是主句的一半，不受缩略图裁切影响
- 与正文标题的关系：封面主标题与正文标题逐字一致「286个数据中心没客户，报告说没核实」，不拆两半、不改语序，也无副标题
- 落选原因：**A**（雨夜变电站 + 贴在外壳上的并网申请单 + 看板娘探头）——① 与 1210 期封面同为「深蓝雨夜 + 闪电 + 输电铁塔」构图，并排看会当成同一系列；② 标题只占表单中部，缩略图里比 B 小一档；③ 建出的角色只露一只手与一截鲸尾，手部与纸边接触处的阴影偏淡。A 只作画风底稿保留在库外
- 逐字核对结果（B，1086×1448）：放大核对两行标题——第一行「286个数据中心没客户」、第二行「报告说没核实」，无错字、漏字、多字；画面其他位置无汉字、字母、数字、logo、国旗；无真人照片；橙色底上的线稿不含品牌标志
- 前 3 期对比：`barking cover-compare docs/2612/1211 …` 联系表并排 1208（米白印刷 + 淡彩绘本）、1209（亮黄像素 + 二次元）、1210（黑白分格 + 深蓝夜色）与两个候选，本期 B 是唯一的亮橙技术图版，无系列雷同

## 正式配图（封面之后，按 `publish/` 文件名升序）

| 序号 | 文件 | 内容 | 对应正文 |
|---|---|---|---|
| 00 | `publish/00-cover.png` | 封面 | 标题「286个数据中心没客户，报告说没核实」 |
| 01 | `publish/01-tldr.png` | 省流卡（三条主帖各一句事实） | 省流段 |
| 02 | `publish/02-roundup.png` | 速览聚合图，8 条（主帖 3 条在最前） | 主帖小标题 + 速览 5 条 |
| 03 | `publish/03-event-1.png` | 事件卡：得州 67% | 一、得州（事实段含「对你」句） |
| 04 | `publish/04-bark-1.png` | 吠点卡：得州（2 条） | 一、吠点段 |
| 05 | `publish/05-ercot-key-caveats.png` | 批注截图：报告 KEY CAVEATS 的「未独立核实」与「高估了最终接入量」 | 一、标题后半与事实段 |
| 06 | `publish/06-event-2.png` | 事件卡：论文名单 | 二、论文（事实段含「对你」句） |
| 07 | `publish/07-bark-2.png` | 吠点卡：论文（2 条） | 二、吠点段 |
| 08 | `publish/08-elton-overlap.png` | 批注截图：Elton 原文「重叠度并不高」 | 二、吠点① |
| 09 | `publish/09-event-3.png` | 事件卡：TensorFlow 2.22 | 三、TensorFlow（事实段含「对你」句） |
| 10 | `publish/10-bark-3.png` | 吠点卡：TensorFlow（2 条） | 三、吠点段 |
| 11 | `publish/11-tf-blog-focus.png` | 批注截图：官方博客「只修关键 bug 与更新依赖」 | 三、吠点① |

## 批注底图（留在 `images/`，不入上传集）

| 底图 | 来源页/页序 | 出图方式 |
|---|---|---|
| `ercot-key-caveats-raw.png` | ERCOT 报告 PDF 第 12 页 KEY CAVEATS 整节（1110×548） | 取证阶段 `03-report-key-caveats-full.png` 原样复制（像素未改），高亮按文字层定位 |
| `elton-overlap-raw.png` | Elton 原文首屏（含 Venn 图与结论句，840×840） | 取证阶段 `19-elton-overlap-venn.png` 原样复制 |
| `tf-blog-focus-raw.png` | Google 官方博客首屏：标题、`DEC. 9, 2026` 署名与两段政策原文（860×541） | `opencli browser screenshot --full-page --width 900` 全页截图 → `barking shot e stack` 拼两段（标题+日期、政策段落），像素未改 |

`tf-blog-focus` 的底图是本机 headless Chrome 在沙箱内报 SIGTRAP 后改用浏览器桥取的；`barking shot page` 对网络页拒绝 `--no-sandbox`，故走 opencli。

## 取证截图验收（当场截图，编号按组区间）

| 组 | 区间 | 保留 | 说明 |
|---|---|---|---|
| A（得州） | 01–12 | `01-ercot-report-cover.png`、`02-report-power-177gw-full.png`、`03-report-key-caveats-full.png`、`04-report-f1-no-customer.png`、`05-report-a3-25pct.png`、`06-batchzero-table1-full.png`、`07-batchzero-deficiencies.png`、`08-cover-letter-puc-59142.png`、`11-puc-item-101.png`、`12b-cls-claim.png` | 10 张，超出「一般不超过 6 张」，均为官方 PDF 图表与转述稿原句，A 组已在回报逐张说明 |
| B（论文） | 13–24 | `13-blacklight-500-journals.png`、`14-blacklight-legit-matches.png`、`15-blacklight-no-intent.png`、`16-mso-screened-7965839.png`、`17-elton-419-hitrate.png`、`18-elton-nc-045-0073.png`、`19-elton-overlap-venn.png`、`20-elton-34-cases-footnote.png`、`22-rngdetect-readme-coverage.png` | 9 张；B 组截图降为 1×（1400px 宽代 700×2），已在 `capture-log-b.md` 记录 |
| C（OpenAI 上海） | 25–36 | `25-reuters-supply-chain-quote.png`、`26-reuters-registration-oct12.png`、`27-reuters-china-hongkong-policy.png`、`28-reuters-headline-timestamp.png`、`30-ithome-1211-registry.png`、`31-ithome-business-scope.png`、`33-openai-countries-intro.png` | 7 张；本组降为速览一条，图片只作存档依据 |
| D（速览） | — | 无 | 速览组不截图 |
| 主执行方后补 | e | `tf-blog-focus.png` | 主帖三批注底图，出自 opencli 全页截图的拼接 |


其余留存截图（只作存档依据，不进 `publish/`）：`09-cover-letter-caveats.png`（封面信里的「合计高估」句）、`21-mso-405-sonnet55.png`（项目页的 Sonnet 5.5 说明）、`23-pubpeer-fig5-seed42.png` 与 `24-pubpeer-correlation.png`（起点 PubPeer 评论的复现方法与相关系数）、`29b-gsxt-home-entry.png`（工商查询入口，未取得登记页）、`32b-caijing-registry-details.png`（财经稿引公示系统的登记项）、`34b-paper-headline-china.png`（澎湃稿标题）、`35b-fortune-2027-sentence.png`（财富稿推迟句）、`36-cna-headline.png`（中央社稿标题）。

## 清理结论（阶段 ④，2026-12-13 交付后核查）

原列的中间产物已全部随取证存档登记进 `sources/offsite.tsv` 并上传 OpenList，**本地不能按字面删除**：`publish-check` 第 4 步比对清单与本地原件，已登记而本地缺失的会直接判失败（提示「确属应删除的，确认后手动从清单删去对应行」）。删一件 = 删本地文件 + 删清单对应行，否则后续任何一次 `publish-check` / `ship` 都会卡住。

- `b-raw-*.png`（12 个）：核查时已不在本地，无需处理。
- 其余图片（A 组重复与作废 8 张、C 组首版废稿 4 张、`ercot-no-customer-raw.png`、`tf-blog-focus.png`）：均为 OpenList 归档原件，**保留**。它们与在用件源自同一批截图，重复的是裁切版本，归档完整性优先于省几兆磁盘。
- `sources/` 下 `.headers`/`.txt` 一律不入 `offsite.tsv`（按交付边界，图片 PDF HTML 音视频等原件才走 OpenList，文字随 Git 入库），因此不在清理范围：`a-a-*`、`b-manifest*.tsv`、`d-d2-paper.*`、`d-d5-tf-org.*`、`d-d1-reuters.*` 均保留。
- `a-puc-101-p1.pdf`（83 MB）与 `d-d2-pdf.pdf`（10 MB）、`a-ercot-report.pdf`（8.1 MB）：已登记归档，保留；期次目录 134 MB 主要来自这三件。
- 是否要从归档中剔除作废裁切件，留 Develata 定；要剔除时连同清单行一起删，再跑一次 `ship` 让远端与清单对齐。

## 卡片版式记录

- 省流卡首版溢出 152 px（三条事实过长），按「删减条目或缩短事实句」处理：三条均改为正文中较短的逐字样句；`11` 的页脚来源从 `developers.googleblog.com` 缩为 `googleblog`，仍保留域名主体与存档日期
- 批注卡首版的底图（`04-report-f1-no-customer.png`，1191×147 的窄条）在 1080×1440 版面上留白过多，改用 `03-report-key-caveats-full.png`（1110×548）；这张同时支撑标题后半「报告说没核实」，并带两条译注
- 批注 08 的译注按第二轮反向核验意见删去了 Venn 三块计数（273/150/350 与博文 419 差 4 篇，作者未解释），只保留「重叠度不高」这一句的判断
