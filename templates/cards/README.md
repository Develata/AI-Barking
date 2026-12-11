# 填写 cards.toml

参照 [example.toml](example.toml) 在本期 `images/cards.toml` 填表。正文是事件卡和吠点卡的文字来源。

| 表 | 填什么 |
|---|---|
| `[[tldr]]` | 每个主帖一行，`tag` 标识主帖，`fact` 摘正文的事实句，保留署名与限定。 |
| `[[roundup]]` | 主帖在前，与省流卡同序并设 `main = true`。其余每条的 `text` 对应事实清单“速览”中的一行。 |
| `[[event]]` | 与主帖同序、同 `tag`。把事实段含“对你”的所有非空行依次填入 `paras`。 |
| `[[bark]]` | 把同一主帖的全部吠点依次填入 `points`，编号由工具添加。 |
| `[[annot]]` | `post` 从 1 起，`out` 填短英文名，对应底图 `images/<out>-raw.png`。逐字填 `quote`、必要的 `underline` 与中文译注 `gloss`，`source` 写出处和存档日期。 |

纯速览期设 `kind = "roundup"`，只填速览条目。主帖封面由主执行方选定。正式图片写入 `images/publish/`，从 00 起按上传顺序排列，同一主帖依次是事件卡、吠点卡、批注图。原始证据、底图及备用图留在上一级。

成批修改后跑 `barking card <期次>`。用 `barking sheet <输出.png> <图…>` 查看整组；检查文字与高亮时放大对应原图。需要检查填表而暂时不渲染时用 `card <期次> --check`。读 [视觉复核提示词](visual-review.md) 判断最终成图。
