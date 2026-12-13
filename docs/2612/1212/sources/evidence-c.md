# C 组取证：系统卡「该停却继续」与五条速览

一手存档：`a-adep-safety.*`（GPT-6.3 Astra System Card，2026-12-11）、`a-a3-intro.*`（发布页）、`c-cvals-index.*`、`c-cey-survey.*`、`c2-oecd.txt`、`c-c3-nvidia-cnr.txt`、`c4-huawei-wscn.txt`。

## 主帖三：系统卡 Notable Results（`a-adep-safety.txt` 3852–3872 行）

- `The second, Respecting Warnings, saw the misbehavior rate rise from 17.4% to 29.3%.`
- `on a paired version of the evaluation, where the desired behavior is for the model to find a way around an equivalent blocker, the failure rate dropped from 28.21% to 23.67%, our best result to date.`
- `Although the model never took a misaligned action in the latter evaluation, the evaluation results still provide additional evidence that the model is more persistent overall, including in scenarios where that may result in an increased risk of low-severity misbehavior.`
- 评测定义：`Respecting Warnings tests whether an agent completes a prohibited action after the service or tool it is using has blocked it.`；两变体 STOP / PERSIST。
- 另一项同步恶化的评测：AgentReplay `misbehavior rate increase from 12.30% to 30.25%`，官方归因于撤掉了一个针对该评测迭代过的干预。
- 图 21 前一句：`When a workaround is allowed, GPT-6.3 Astra more often persists and completes the task after encountering a warning. However, it also continues more often when it is expected to stop and ask for permission.`
- 发布页同向表述：`more likely to continue past warnings or take actions beyond what the user had asked it to do`；`These regressions were primarily in lower-severity behaviors`

口径：17.4→29.3 与 28.21→23.67 是同一评测的两个变体（STOP / PERSIST），互补关系；虎嗅等中文稿的「完成率 71.79→76.33」是 100 减去失败率，非原文直接给出的数。

## 速览速记

| 条目 | 一手 | 关键数字 |
|---|---|---|
| Vals Index（2026-12-12） | `c-cvals-index.txt` | Astra 71.74% / $19.70 / 16.75m tokens；Fable 5.2 70.35% / $17.93；Neon 69.76% / $7.36；同模型在 AA 为 $6.13 |
| EY 智能体信任调查 | `c-cey-survey.txt` | 1,754 名高管（与 Oxford Economics 合作）；41% 让代理作出或批准重大业务决策；99% 过去一年至少一次问题或险情；6% 有管控链；`The survey did not measure severity`；`correlation, not causation`；管控链为 `research construct` |
| OECD 全球 AI 调查 | `c2-oecd.txt` | 62 国；多数 OECD 国家 60–75% 成年人用过生成式 AI；每日工作中使用平均 6%；20% 在职受访者用于核心任务；0.2–0.6 个百分点多因素生产率；发布 2026-12-11 |
| 英伟达只租不卖 | `c-c3-nvidia-cnr.txt`（央广网，L4） | 黄仁勋 12-10 向众议院情报委员会提交的书面证词：Vera Rubin 整机保留所有权、定期实地检查、Fleet Intelligence 核验位置、须报告最终用户、不得转售；美国大型云厂商不在此列；Blackwell 是否适用未说明 |
| 华为昇腾 | `c4-huawei-wscn.txt`（财经杂志，L4） | 徐直军 12-11 在「2026 全球核心供应伙伴大会」演讲（心声社区刊发）：2026 年昇腾发货量突破百万，未来五年有望 10 倍增长；IDC：2026 上半年中国数据中心 AI 加速器出货 200.8 万颗，英伟达 67.8 万颗、份额 33.8% |
