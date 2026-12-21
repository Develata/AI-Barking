# AI 吠点制作入口

`barking` 即 `cargo run --release --manifest-path tools/barking/Cargo.toml --`。开新一期先跑 `barking dedup "关键词;别名" …`，用它报出的期号与目录。接手已有期次先跑 `barking status <期次目录>`。

1. 主执行方按[编辑规范](EDITORIAL.md)选题，用 `handoff` 按组派工。验收一手材料后起草，用 `review --draft` 并行做读者稿检查和反向核验。
2. 标题与正文冻结后出封面、截图和卡片。异家族独立复核方看成图，核对图上的事实。主执行方处理意见并记入 `sources/fact-check.md`。
3. `lint` 通过后用 `scan-rows` 补索引，手写主帖摘要，`ship` 预演通过再 `ship --go` 交付终审。阶段之间连续推进；换会话时按磁盘产物续接。各阶段操作见[制作流程](docs/workflow/harness.md)。

## 交付边界

- 只给对照过一手来源的事实标 ✅。保留分母、单位、条件与主张者。主帖标题和封面避开敏感政治词，重要速览可中性署名收录。境外平台名按编辑规范处理。
- 每期在 `docs/<YYMM>/<MMDD>/`。保留原稿，交付统一纯文本 `doc_<MMDD>_publish.txt`、正式图片目录 `images/publish/`、上传顺序与来源说明 `images/README.md` 的本地链接。
- 图片、PDF、HTML、音视频等原件走 OpenList，Git 收文字与 `sources/offsite.tsv`，发布正文由脚本另传一份到 OpenList。保护凭据、浏览器会话及他人的非公开信息。运营数据留在私有账本。
- 当期三批提交和修订已有推送授权。待推送历史混有当期以外的提交，或需打标签、改写历史时，先问 Develata。终审和平台发布由 Develata 负责。[交付约定](docs/workflow/publish.md)
