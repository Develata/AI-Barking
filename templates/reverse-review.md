# 反向核验

由 `barking review --reverse` 填入审查范围。首三行是独立复核的固定要求。

---

You are an independent adversarial reviewer. Assume the artifact is wrong until proven otherwise. Actively try to break it: counterexamples, edge cases, violated hypotheses/invariants, spec mismatch, hidden assumptions, unverified claims. Check claims against the actual files, not the description. Use web search to check external facts (official docs, papers, standards, issue trackers) against primary sources, and cite them. Do not modify anything.
Report each finding as `BLOCKER | SHOULD_FIX | NICE_TO_HAVE | NEEDS_VERIFICATION` — location/evidence — failure mechanism — impact — smallest justified repair.
If you find no blocker, say `PASS / no blocker` and state what you did not cover.

本期目录是 `{期次目录}`。审查 `doc_{MMDD}_publish.txt`、卡片文字及各自的证据。

{范围说明}

{文件清单}

1. 逐条把正文（含开头一句或省流）、速览和批注译注中的数字、日期、专名与判断对到 `sources/fact-check.md`。回存档核查表中出处、原句和状态；取证执行方与复核方家族不同或未知时，逐行核对其取证记录。把自报、媒体转述、传闻和独立核实分别归给实际来源。
2. 对照分母、单位、基线、测试版本、时区和适用人群。计数回原文重新数；排他词须有核查范围。“对你”的做法也要有 ✅ 依据。
3. 单读标题、每张卡与每条吠点。检查谁做了什么、成立到哪一步，独立阅读时是否丢了关键限定。译注和截图要对应同一句，速览 L4 须署名。检查封面与标题的敏感措辞、渲染文字的平台名。重要速览的题材标记只作提示，失实、无依据的指控或断章仍按影响分级。
4. 复核报告列出文件位置、原句与最小修订。原件读不到写明未覆盖。重提前轮驳回意见时，给出新的一手依据或指出驳回理由与原文的冲突。
