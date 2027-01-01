# 取证任务：{MMDD} 期（{TITLE_GROUPS}）

本文件分{GROUP_COUNT_ZH}组（{GROUP_LETTERS}）。只做分给自己的组。仓库 `{REPO}`（分支 `{BRANCH}`，基线 commit `{BASELINE}`）。{UNTRACKED}。{DIRS_NOTE}。

## 交卷

在 `docs/{YYMM}/{MMDD}/sources/` 只交 `evidence-<组>.md`，开头不重抄本文件的边界与背景。存档文件名以组号开头（{PREFIXES}），组前缀取小写。{EVIDENCE_LIMITS}。只写本期本组文件，不写正文、不提交、不推送、不删除{KEEP_CHANGES}。

- 主帖每条：说法 | 级别 | 存档文件名与行号 | 原语言逐字摘句 | 单位、分母、条件与原时区时间 | 状态（已找到、部分支持、与说法不符、未找到一手来源）。只摘要进正文、批注图或用来纠偏的核心句，数字不同时保留双方口径。
- 速览每条至多 10–15 行：级别 | 一手存档与行号 | 支撑该句及关键例外的 1–3 句原文 | 原时区发布时间 | 40 字以内的草稿。
- 末尾用至多 5 行写“失败 / 缺口 / 待清理临时文件”。URL、时间与哈希已在 `<组>-fetch-log.jsonl`，不再手写抓取日志；没经 `barking fetch` 的存档在条目里补 URL。

{LOCAL_TZ_NOTE}

## 取证边界

- 拿到 L1–L3 一手源后，不再抓聚合站和二手媒体；找不到一手时最多留 1 份 L4。L5 只作线索，不存档。
- 主帖首批 6–10 个核心一手 URL，最多补抓 1 轮，进不了正文的周边子页不抓。速览每条 1–2 个，有争议的最多 3 个。
- 每轮的 URL 攒齐成一份 `name<TAB>url` 清单，只跑一次 `fetch`。读存档先查 digest 或 `rg`，再按行号读局部，不整份读入上百 KB 的文本。

`DIR` 是本期目录，`g` 是本组小写前缀；`barking` 通过仓库的 Cargo 入口运行。

```text
主帖组  barking fetch DIR g 清单.tsv --digest "专名;别名" --digest "关键数字"
        barking heat DIR g --hn "主题" --reddit "主题"
速览组  barking fetch DIR g 清单.tsv --no-html --digest "专名;别名"   （不跑 heat）
```

回显只列前 3 个没抓到的，全部 blocked、failed 在 `sources/<组>-fetch-log.jsonl` 里查；补了存档再用 `barking digest DIR g "专名;别名" --brief` 刷新 `sources/<组>-digest.md`。只采公开材料，不自行登录、不互动；付费墙不绕过，存档前去掉抓取者昵称、头像及身份参数。不要运行会读取本机浏览器 Cookie 的工具。
{ISSUE_NOTES}

- 图片（仅 {SHOT_GROUPS} 组）：每条主帖当场只截 2–3 张最核心的一手原句，宁缺勿滥，不够由主执行方后补。优先易删改的帖子、须浏览器打开的页面和官方评测图表，保留表头、单位、图例和上下文（{IMAGE_RANGES}）。深色底页面也可以截，但要注明。{ROUNDUP_SHOT_NOTE}
- 查重时检索 `daily-scan.md` 的“已发过”与“近 3 天速览已收”{UNPUBLISHED}。
- 主帖另记夸大原句和出处、扫描勘误、已核实的读者影响，没有就写“无”。{ROUNDUP_ACCEPT_NOTE}

## 回报

最终消息写：模型、交付文件、关键发现、未完成项，各一两句，不复述 evidence。单个文本超 1 MB 须指出。

---

{GROUP_SECTIONS}
<!-- skeleton:main -->
# {GROUP} 组：{TOPIC}

主帖第{NTH}条。

## 待核主张（{DATE}，须独立核对）

| # | 主张 | 已知一手 URL |
|---|---|---|
| {GROUP}1 | （待填） | （待填） |

关键问号（3–5 个）：（待填）

候选配图（{GROUP} 组 {RANGE}）：按上面的原则由本组选 2–3 张。
<!-- skeleton:roundup -->
# {GROUP} 组：{TOPIC}

速览聚合图只收有出处的事实，优先 L1 官方短事实。每条先核：有没有 L1–L3 一手源，40 字内能否写清关键限定，有没有硬伤（如未经评审的自营预印本）。不过就写 1 行理由淘汰，不下载大 PDF 和周边页。入选的只核该句，以及可能推翻它的例外、生效日、分母和前提。涉及指控的按主帖标准核。

| # | 待核主张 | 已知一手 URL | 关键问号 |
|---|---|---|---|
| {GROUP}1 | （待填） | （待填） | （待填） |

派工时已排除的条目：无。
