# 取证任务：{MMDD} 期（{TITLE_GROUPS}）

本文件分{GROUP_COUNT_ZH}组（{GROUP_LETTERS}）。只做分给自己的组。仓库 `{REPO}`（分支 `{BRANCH}`，基线 commit `{BASELINE}`）。{UNTRACKED}。{DIRS_NOTE}。

## 交卷

在 `docs/{YYMM}/{MMDD}/sources/` 交 `evidence-<组>.md`、`capture-log-<组>.md`。存档文件名以组号开头（{PREFIXES}），组前缀取小写。目标 60 分钟，90 分钟先交已完成部分。只写本期本组文件，不写正文、不提交、不推送、不删除{KEEP_CHANGES}。

参考日志可按需查阅：{PREV_ISSUES}。

每条记录“说法 | 级 | 来源 URL 与本地存档 | 原语言逐字摘句 | 截图文件 | 单位、分母、条件与时区 | 状态”。状态用已找到、部分支持、与说法不符、未找到一手来源。核实官方页或评测原文，遇见不同数字保留双方口径。发布时间保留北京时间和原时区。{LOCAL_TZ_NOTE}

把存档目标写成 `name<TAB>url` 清单，同时抓网页、PDF 和派生文本。以下命令中，`DIR` 是本期目录，`g` 是本组小写前缀，替换成实际值；`barking` 通过仓库的 Cargo 入口运行。

```text
barking fetch DIR g 清单.tsv --digest "专名;别名" --digest "关键数字"
barking heat DIR g --hn "主题" --reddit "主题"
```

完整索引位于 `sources/<组>-digest.md`。按结果表检查 blocked、failed 与原文；新补存档后用 `barking digest DIR g "专名;别名" "关键数字" --brief` 刷新。日志注明 URL、时间、工具、结果及失败原因。只采公开材料，不自行登录、不互动；付费墙不绕过，存档前去掉抓取者昵称、头像及身份参数。不要运行会读取本机浏览器 Cookie 的工具。
{ISSUE_NOTES}

- 图片（仅 {SHOT_GROUPS} 组）：社交帖子、易删改页面、须浏览器打开的公开页面、官方评测图表当场截，保留表头、单位、图例和上下文（{IMAGE_RANGES}）。深色底页面也可以截，但在日志里注明。{ROUNDUP_SHOT_NOTE}
- 每个主帖默认只用1–2张批注图，优先截最能说明问题的一手原句。
- 其余配图逐字记摘句、注明“后补”。批量初看用 `barking sheet 输出.png 图…`，难辨处核对原图。
- 查重时检索 `daily-scan.md` 的“已发过”与“近 3 天速览已收”{UNPUBLISHED}。
- 主帖另记说法与证据、夸大原句和出处、扫描勘误、已核实的读者影响，没有就写“无”。{ROUNDUP_ACCEPT_NOTE}

## 回报

最终消息写：模型、交付文件、本组关键发现、抓取失败、未完成项及待清理文件。原件由主执行方归档，单个文本超 1 MB 须指出。

---

{GROUP_SECTIONS}
<!-- skeleton:main -->
# {GROUP} 组：{TOPIC}

主帖第{NTH}条。

## 已知情况（{DATE}，须独立核对）

（待填）

| # | 说法 | 要求 |
|---|---|---|
| {GROUP}1 | （待填） | （待填） |

候选配图（{GROUP} 组 {RANGE}）：（待填）
<!-- skeleton:roundup -->
# {GROUP} 组：{TOPIC}

速览聚合图只收有出处的事实。优先 L1 官方短事实，一条一个官方来源即可。每条给热度、原时区发布时间、一句事实、原文限定及存档，参照切片所附“速览”。页面达几百 KB 时交转换后的文本或含原句的节选，不另存整页 HTML；有争议或涉指控的条目按主帖标准存档。

| # | 条目 | 已知线索 | 核查要求 |
|---|---|---|---|
| {GROUP}1 | （待填） | （待填） | （待填） |

本组排除项及理由：（待填）
