# 1205 期标题候选

规则见 `EDITORIAL.md`“标题”“对比”：硬上限 20 字（保守口径：空格、标点、字母、数字各算 1 字），钩子为具体反常事实，需纠正的说法写成“说法 + 实际”。标题默认只给第一条主帖（加密联合声明）。

| # | 候选标题 | 字数 | 钩子类型 | 句式 | 说法+实际 | 核验/备注 |
|---|---|---|---|---|---|---|
| 1 | 两家AI公司称找到加密弱点，没说哪种 | 18 | 当事人反差 | 陈述+转折 | ✅ | **现选**。说法：联合声明 “separately found weaknesses in some of the cryptography that protects the internet”（`a-anthropic-joint.txt`、`a-openai-joint.txt`）；实际：全文不点名算法，且 “are not publishing our methods”（`a-anthropic-joint.txt:57`）。原文主语是两家的研究人员，标题以公司作主语（见 `fact-check.md` 待审点） |
| 2 | 两家AI公司说加密有弱点，不公布方法 | 18 | 当事人反差 | 陈述+转折 | ✅ | 两半均 ✅（`:57` “not publishing our methods or exact discovery timelines”）；“不公布方法”是常规做法，反差弱于 #1 |
| 3 | 加密弱点在哪？两家AI公司不说 | 15 | 悬念 | 问句+回答 | — | ✅；与 #1 同义，问句形式更短，可作缩略图备选 |
| 4 | 称P-256被破的，只有匿名转述 | 16 | 反常结论 | 陈述 | ✅ | 吠点②的钩子。说法：Schneier “I just heard from a reliable source that ECC P-256 was broken”（`a-schneier-nsa.txt`）；实际：NBC 单一匿名来源只说时间线“显著缩短”。“P-256”对普通读者陌生，需正文解释 |
| 5 | Chrome停信P-256？只管签发机构 | 20 | 当事人反差 | 问句+纠正 | ✅ | 吠点①。说法：财联社稿题“将淘汰加密算法P-256”（`a-cn-21jingji-p256.txt`）；实际：Chrome “intends to stop trusting Certification Authority (CA) keys”（`a-chrome-blog.txt`）。术语密，顶到 20 字上限 |
| 6 | AI新品刷屏背后：推广起价20万美元 | 18 | 反常数字 | 陈述 | — | 第二主帖。✅ “launches start at $200,000”（`b-ds-rates.txt`）；“起价”不等于四家实付，标题须保留“起价” |
| 7 | 博文称刷屏花了10万美元，官网只写起价 | 19 | 当事人反差 | 对峙 | ✅ | 第二主帖。说法：博文 “paid Doomers AI $100,000 (actually $200,000 now)”（`b-blog.txt:28`）；实际：官网只写起价、“10万”源自论坛网友推测（`b-hn-cootsnuck.json`） |

选 **#1**，已冻结，Develata 终审确认（2026-12-07）（读者稿检查排第一，第一、二轮反向核验未对标题提异议）。另两个最好候选按读者排序取 **#6**、**#2**。
