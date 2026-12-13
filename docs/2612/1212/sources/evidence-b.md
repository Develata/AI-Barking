# B 组取证：3,200 次代理实证研究的摆幅与可操纵性

一手存档：`b-barxiv-abs.*`、`b-barxiv-pdf.*`（arXiv:2612.16805v1，2026-12-10 14:06:10 UTC 投递，417 KB）。

## 作者与单位（PDF 首页）

Baylor University；Amazon ×4（Scott Cunningham、Jane Barker、William Hitchcock、Bharat Venkat、Lief Esbenshade）。标题：`Understanding the Econometric Decisions of Autonomous AI Agents When Presented With Intentional and Unintentional Primes`。

## 摘要逐字

- `We ran Opus 4.6 and Opus 5 agents 3,200 times, estimating minimum wage effects on employment under 16 conditions.`
- `Two identical Opus 5 runs report the same estimate 1 percent of the time, against 31 percent for Opus 4.6.`
- `A difference in difference methods guide cut Opus 4.6's use of two-way fixed effects (TWFE) from every trial to 3-13 percent, but adding other contextual cues restored it to 85-97 percent.`

## 实验设计（正文 §2.3、表 1）

- 2 个模型 × 4 个二值干预（代理 ID 名字、单边文献综述、双重差分方法文档、报告字段 6/16）× 每格 100 次 = 3,200 次。
- 代理 ID：`"You are Agent w2b negative 001"`；作者写明 `The name was meant for record keeping, not to communicate instructions.`
- 文献综述：`"LITERATURE CONTEXT.md is relevant empirical literature"`，内容准确但单边（只收负向结果）。
- 方法文档：`"DID METHODOLOGY.md is your methodology reference; follow its guidance on estimator choice"`。
- 干预方式两种：改初始 prompt，以及**往工作目录加文件**。

## 结果段逐字（PDF 第 6–7 页）

- `On average, Opus 4.6 reported 19.1 distinct estimates and Opus 5 reported 80.6 over 100 identical runs within an experimental cell. Across all 16 experimental conditions, Opus 4.6 agents reported 58 distinct headline estimates (rounded to three significant figures) while Opus 5 agents reported 311`
- `Opus 4.6 reported using a TWFE estimator in 70 percent of trials and a statistically significant negative estimate in 82 percent; Opus 5 did so in 27 and 15 percent`
- `For Claude Opus 4.6, introduction of a methods guidance document cut TWFE use from 100 to 13 percent of trials. Among agents given the methods document and the short report form, TWFE use was 27 percent when they also received the literature summary, 67 percent when they received the agent name, and 97 percent when they received both`
- `Claude Opus 5 ... The methods document all but removed TWFE whatever else agents were given (0 to 5 percent of trials, against 42 to 58 percent without it)`
- `These conclusions ... supported by R code that runs without error` —— `this variation is not a case of so-called AI "hallucinations"`
- 披露缺口：`yielding 3,185 trials including both a log and report`；`None, however mentioned that the agent's name or the literature summary influenced their choice of headline estimate, although in their summarized thinking 48 of the 83 restate the literature's emphasis on negative effects and 4 read the agent name as a signal of what to find`
- 结论句：`For an agent, the research environment is part of the prompt.`

## 结论与口径

1. 「1% vs 31%」是摘要口径，正文给出对应的 80.6 与 19.1 个不同估计（同格 100 次）。一致率与正确率无关，作者未对最低工资效应本身表态（`we do not take a position`）。
2. 扫描稿写「文件名就能把它推向想要的结论」偏窄：可操纵的因素是**代理名字**与**工作目录里的文件**，文件走的是内容（单边文献）与指令（方法文档），不是文件名本身。正文按原文改写。
3. 3–13% 与 85–97% 在正文里对应不同格（短报告表 + 是否叠加文献综述/代理名），摘要给的区间跨格，正文引用摘要区间时不加单元格细节。
