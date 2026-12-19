# a 组取证索引（barking digest，2026-12-20T01:39:28+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| anthropic-expanding-safeguards | ok | `a-anthropic-expanding-safeguards.txt`（13 KB） | https://www.anthropic.com/news/expanding-safeguards-ai-research |
| anthropic-rsi | ok | `a-anthropic-rsi.txt`（36 KB） | https://www.anthropic.com/institute/recursive-self-improvement |
| dario-pace-part-2 | ok | `a-dario-pace-part-2.txt`（31 KB） | https://darioamodei.com/post/we-must-pace-the-frontier-part-2 |
| support-switched-models | ok | `a-support-switched-models.txt`（14 KB） | https://support.claude.com/en/articles/15363606-why-claude-switched-models-in-your-conversation-with-fable-models |
| platform-refusals-fallback | ok | `a-platform-refusals-fallback.txt`（91 KB） | https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback |
| anthropic-independent-evaluators | ok | `a-anthropic-independent-evaluators.txt`（9 KB） | https://www.anthropic.com/news/an-update-on-independent-evaluators |
| anthropic-distillation-defenses | ok | `a-anthropic-distillation-defenses.txt`（16 KB） | https://www.anthropic.com/news/distillation-defenses |
| anthropic-aird-risk-update | ok：响应为 PDF，按 180 秒限时重新请求 | `a-anthropic-aird-risk-update.txt`（116 KB） | https://www.anthropic.com/dec-2026-aird-risk-update |
| cn-cls-2566735 | ok | `a-cn-cls-2566735.txt`（2 KB） | https://m.cls.cn/detail/2566735 |
| cn-cls-2566746 | ok | `a-cn-cls-2566746.txt`（2 KB） | https://m.cls.cn/detail/2566746 |
| en-interconnects | ok | `a-en-interconnects.txt`（19 KB） | https://www.interconnects.ai/p/anthropics-guardrails-against-open |
| en-euronext-reuters | ok | `a-en-euronext-reuters.txt`（35 KB） | https://live.euronext.com/en/financial-news/anthropic-expands-claude-safeguards-ai-research |
| hn-50960304 | ok | `a-hn-50960304.txt`（389 KB） | https://news.ycombinator.com/item?id=50960304 |
| cn-zaobao-10177753 | ok | `a-cn-zaobao-10177753.txt`（10 KB） | https://www.zaobao.com/news/world/story20261219-10177753 |
| support-opus-switched | ok | `a-support-opus-switched.txt`（13 KB） | https://support.claude.com/en/articles/16049681-why-claude-switched-models-in-your-conversation-with-opus-5-or-opus-5-5 |
| cn-sina-usstock | ok | `a-cn-sina-usstock.txt`（21 KB） | https://finance.sina.com.cn/stock/usstock/c/2026-12-19/doc-inkerrvq5498430.shtml |
| cn-sohu-1 | ok | `a-cn-sohu-1.txt`（2 KB） | https://www.sohu.com/a/1116955101_616824 |
| cn-ifeng | ok | `a-cn-ifeng.txt`（8 KB） | https://finance.ifeng.com/c/8yyiNGQ61te |
| cn-36kr | blocked：正文过短（54 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://36kr.com/newsflashes/4118531321155588 |
| cn-sina-bjnews1 | ok | `a-cn-sina-bjnews1.txt`（10 KB） | https://finance.sina.com.cn/tech/roll/2026-12-19/doc-inkerrvq5547384.shtml |
| cn-sina-bjnews5 | ok | `a-cn-sina-bjnews5.txt`（12 KB） | https://finance.sina.com.cn/tech/digi/2026-12-19/doc-inkerrvq5555808.shtml |
| cn-sina-bjnews3 | ok | `a-cn-sina-bjnews3.txt`（9 KB） | https://cj.sina.cn/articles/view/5953189932/162d6782c067056izt?froms=ggmp |
| cn-eet | failed：未取得响应：请求失败：超时（预算不足，未重试） | — | https://www.eet-china.com/mp/a547808.html |
| cn-bjnews-orig | ok | `a-cn-bjnews-orig.txt`（7 KB） | https://www.bjnews.com.cn/detail/1797648032129853.html |
| cn-winzheng | ok | `a-cn-winzheng.txt`（10 KB） | https://www.winzheng.com/article/anthropic-limits-claude-ai-research-capabilities |

热度：`docs/2612/1218/sources/a-heat.json`

## 命中

### 「Opus」（别名：Fable、Mythos、Claude）

- `a-anthropic-aird-risk-update.txt`（42 处，列前 3）
  - 238：…to be improving faster than they had historically. Although Claude
  - 239：Mythos Preview was substantially above the historical capability t…
  - 264：…el 3” in METR’s AI R&D assessment is now released as Claude Mythos 5.2. Model
- `a-anthropic-distillation-defenses.txt`（20 处，列前 3）
  - 11：Try Claude
  - 47：Disrupting the use of Claude in a deceptive recruitment operation for Russia’s war in Uk…
  - 51：…ss on reducing the effectiveness of distillation attacks on Claude using new methods, as we outline in this blog. Early eviden…
- `a-anthropic-expanding-safeguards.txt`（19 处，列前 3）
  - 11：Try Claude
  - 31：Claude Opus [/search?topic=claude-opus]
  - 55：…n the use of Claude for AI research. Starting with our next Opus model, we will block research on pretraining, the first sta…
- `a-anthropic-independent-evaluators.txt`（5 处，列前 3）
  - 11：Try Claude
  - 77：…is is a step toward robust safety oversight [https://assets.claude.com/0a58d567024a8b448ff15158ebc3625328dfcc1f.pdf]. We’re mo…
  - 99：…l weapons chapter of our August Risk Report [https://assets.claude.com/f61d49fa5596956a5dec75fea0e973bf6a6a8378.pdf], after co…
- `a-anthropic-rsi.txt`（33 处，列前 3）
  - 11：Try Claude
  - 29：Building the first Claude
  - 55：…rain models themselves. If this happens, future versions of Claude could be continuously improved by Claude itself.
- `a-cn-bjnews-orig.txt`（6 处，列前 3）
  - 1：Anthropic限制下一代Opus参与大模型预训练研究 — 新京报
  - 57：Anthropic限制下一代Opus参与大模型预训练研究
  - 63：…任扩展官（Responsible Scaling Officer）Sam McCandlish在公司官网发文称，从下一代Opus模型开始，将限制Claude被用于大语言模型预训练研究。
- `a-cn-cls-2566735.txt`（3 处）
  - 1：Anthropic扩大Claude AI研究安全防护 将限制下一代Opus模型参与大模型预训练研究
  - 7：Anthropic扩大Claude AI研究安全防护 将限制下一代Opus模型参与大模型预训练研究
  - 11：【Anthropic扩大Claude AI研究安全防护 将限制下一代Opus模型参与大模型预训练研究】财联社12月19日电，Anthropic当地时间12月18日宣布扩大Claude在AI研究领域…
- `a-cn-cls-2566746.txt`（1 处）
  - 11：…一旦此类算法被发现，就很难继续对其保密。Anthropic称，这是公司扩大Claude AI研究安全防护措施、限制下一代Opus模型参与大语言模型预训练研究的原因之一。
- `a-cn-ifeng.txt`（7 处，列前 3）
  - 60：Anthropic将对Claude的AI研究用途扩大限制：从下一代Opus模型开始，封锁大模型预训练相关研究；同时在训练环节作出调整，压低公开发布的模型在AI研发上的进步速度。这两项措施的共同目…
  - 62：…架构、优化器和扩展（scaling），且不论模型规模大小一律适用。封锁对用户可见：被拦截的任务在应用中会自动回退到更早的Claude模型，API开发者也可自行选择是否启用回退。限制默认对所有用户生效，理由是公司往往无法判断请求来自谁，而算法扩散速度极快…
  - 70：下一代Opus的封锁清单集中在预训练数据、分词器、模型架构、优化器和扩展，公司认为这些是风险最高的领域。大部分强化学习（RL）和ker…
- `a-cn-sina-bjnews1.txt`（6 处，列前 3）
  - 1：Anthropic限制下一代Opus参与大模型预训练研究_新浪科技_新浪网
  - 65：Anthropic限制下一代Opus参与大模型预训练研究
  - 67：Anthropic限制下一代Opus参与大模型预训练研究
- `a-cn-sina-bjnews3.txt`（4 处，列前 3）
  - 1：Anthropic将禁止在下一代Opus模型中进行大模型预训练研究，马斯克回应_新浪财经
  - 55：Anthropic将禁止在下一代Opus模型中进行大模型预训练研究，马斯克回应
  - 57：Anthropic将禁止在下一代Opus模型中进行大模型预训练研究，马斯克回应
- `a-cn-sina-bjnews5.txt`（7 处，列前 3）
  - 1：拒绝让 AI 造出“脱缰野马”：Claude 下一代 Opus 不再帮你研究大模型预训练_新浪科技_新浪网
  - 65：拒绝让 AI 造出“脱缰野马”：Claude 下一代 Opus 不再帮你研究大模型预训练
  - 67：拒绝让 AI 造出“脱缰野马”：Claude 下一代 Opus 不再帮你研究大模型预训练
- `a-cn-sina-usstock.txt`（4 处，列前 3）
  - 1：Anthropic将暂停下一代Opus大模型预训练工作_新浪财经_新浪网
  - 73：Anthropic将暂停下一代Opus大模型预训练工作
  - 75：Anthropic将暂停下一代Opus大模型预训练工作
- `a-cn-sohu-1.txt`（5 处，列前 3）
  - 1：Anthropic限制下一代Opus参与大模型预训练研究_Claude_工作_分词器
  - 25：Anthropic限制下一代Opus参与大模型预训练研究
  - 34：…任扩展官（Responsible Scaling Officer）Sam McCandlish在公司官网发文称，从下一代Opus模型开始，将限制Claude被用于大语言模型预训练研究。
- `a-cn-winzheng.txt`（13 处，列前 3）
  - 1：Anthropic 12月18日宣布限制Claude研究能力 首设模型天花板 | 赢政天下
  - 17：中文 [/article/anthropic-limits-claude-ai-research-capabilities]
  - 18：English [/en/article/anthropic-limits-claude-ai-research-capabilities]
- `a-cn-zaobao-10177753.txt`（13 处，列前 3）
  - 1：Anthropic加强Claude保障措施 限制预训练研究 | 联合早报
  - 151：…://twitter.com/intent/tweet?text=Anthropic%E5%8A%A0%E5%BC%BAClaude%E4%BF%9D%E9%9A%9C%E6%8E%AA%E6%96%BD%20%E9%99%90%E5%88%B6%E9…
  - 153：…rld/story20261219-10177753&title=Anthropic%E5%8A%A0%E5%BC%BAClaude%E4%BF%9D%E9%9A%9C%E6%8E%AA%E6%96%BD%20%E9%99%90%E5%88%B6%E9…
- `a-dario-pace-part-2.txt`（2 处）
  - 69：…nthropic.com/system-cards] and risk reports [https://assets.claude.com/f61d49fa5596956a5dec75fea0e973bf6a6a8378.pdf] that ofte…
  - 85：…tware, the secure construction of which has been sped up by Claude.
- `a-en-euronext-reuters.txt`（8 处，列前 3）
  - 1：Anthropic expands Claude safeguards on AI research | live
  - 16：en [/en/financial-news/anthropic-expands-claude-safeguards-ai-research]
  - 557：Anthropic Expands Claude Safeguards On AI Research
- `a-en-interconnects.txt`（8 处，列前 3）
  - 37：…members are getting introduced to Meta’s Muse, Instinct, or Claude Code for the first time and prodded at why it’s the future.…
  - 51：Starting with our next Opus model, we will block research on pretraining, the first sta…
  - 53：…y’re applied, users can continue blocked work on an earlier Claude model.
- `a-hn-50960304.txt`（138 处，列前 3）
  - 352：… in a bubble, but I know a lot of anthropic fanboys who use Claude for LLM research.
  - 500：Consider that when fable got released, they openly stated that it will silently degr…
  - 510：… infrastructure has already been built with “RSI”, they had claude code internally I’m sure before they released it publicly s…
- `a-platform-refusals-fallback.txt`（283 处，列前 3）
  - 1：Refusals and fallback - Claude Platform Docs
  - 6：Claude Platform Docs
  - 10：Build with ClaudeBuild [/docs/en/home]
- `a-support-opus-switched.txt`（64 处，列前 3）
  - 1：Why Claude switched models in your conversation with Opus 5 or Opus 5.5 | Claude Help Center
  - 7：API docs [https://docs.claude.com/en/docs/intro]Release notes [https://support.claude.com…
  - 14：Claude [https://support.claude.com/en/collections/4078531-claude]
- `a-support-switched-models.txt`（59 处，列前 3）
  - 1：Why Claude switched models in your conversation with Fable models | Claude Help Center
  - 7：API docs [https://docs.claude.com/en/docs/intro]Release notes [https://support.claude.com…
  - 14：Claude [https://support.claude.com/en/collections/4078531-claude]

### 「safeguards」（别名：pretraining、tokenizer、optimizer、scaling、fallback、June、honesty、1,137、86.7、75.9、82.9）

- `a-anthropic-aird-risk-update.txt`（29 处，列前 3）
  - 32：3.2.1 Delaying our next major pretraining run​ 20
  - 43：6.1 Details related to our Responsible Scaling Policy​ 33
  - 65：Responsible Scaling Policy’s (RSP) threshold1 for “Automated R&D in key domains…
- `a-anthropic-distillation-defenses.txt`（15 处，列前 3）
  - 23：Safeguards [/news/safeguards]
  - 27：Safeguards [/search?topic=safeguards]
  - 49：View more [/search?topic=safeguards]
- `a-anthropic-expanding-safeguards.txt`（15 处，列前 3）
  - 1：Expanding our safeguards on AI research \ Anthropic
  - 15：Expanding our safeguards on AI research
  - 23：Safeguards [/news/safeguards]
- `a-anthropic-independent-evaluators.txt`（3 处）
  - 63：…models have become more powerful, they’ve required stronger safeguards and more challenging risk assessments. We want to be public…
  - 71：…visibility into how those models were trained, into how our safeguards function, and more.
  - 101：…ing models, conducting alignment assessments, testing model safeguards, and building capabilities across our organizations.
- `a-anthropic-rsi.txt`（1 处）
  - 153：…rom a great one might be a capability that cannot come from scaling up training inputs like compute and data. If so, getting pa…
- `a-cn-bjnews-orig.txt`（1 处）
  - 63：新京报贝壳财经讯 当地时间12月18日，Anthropic联合创始人兼负责任扩展官（Responsible Scaling Officer）Sam McCandlish在公司官网发文称，从下一代Opus模型开始，将限制Claude被用于大语言…
- `a-cn-ifeng.txt`（2 处）
  - 62：根据Anthropic最新官方文章，封锁将覆盖LLM预训练数据、分词器、模型架构、优化器和扩展（scaling），且不论模型规模大小一律适用。封锁对用户可见：被拦截的任务在应用中会自动回退到更早的Claude模型，API开发者也可…
  - 92：数据方面，与未经上述训练的版本相比，Fable 5.2的诚实度为1137对1118 Elo；在“未陈述错误事实”一项为86.7对87.3；在编码和传统机器学习任务上的差异均在噪声范围内。Anthropic也表示，Claude有时仍会过度谨慎、请求…
- `a-cn-sina-bjnews1.txt`（1 处）
  - 84：新京报贝壳财经讯 当地时间12月18日，Anthropic联合创始人兼负责任扩展官（Responsible Scaling Officer）Sam McCandlish在公司官网发文称，从下一代Opus模型开始，将限制Claude被用于大语言…
- `a-cn-sohu-1.txt`（1 处）
  - 34：新京报贝壳财经讯 当地时间12月18日，Anthropic联合创始人兼负责任扩展官（Responsible Scaling Officer）Sam McCandlish在公司官网发文称，从下一代Opus模型开始，将限制Claude被用于大语言…
- `a-cn-winzheng.txt`（1 处）
  - 98：[/article/anthropic-flashprove-provable-safeguards-30x-faster]
- `a-cn-zaobao-10177753.txt`（1 处）
  - 181：据悉，Anthropic所限制的研究范畴，涵盖训练数据、分词器（tokenizers）、模型架构、优化器，以及不同规模模型的扩展研究。
- `a-dario-pace-part-2.txt`（9 处，列前 3）
  - 21：… a cyberattack or build a biological weapon depends on what safeguards its developers put in place, and how they test them. Whethe…
  - 23：… technical methods for shaping the AI’s behavior and strong safeguards for preventing its misuse, making thoughtful governance dec…
  - 65：…long [https://www.anthropic.com/news/anthropics-responsible-scaling-policy] history [https://www.anthropic.com/news/activating-…
- `a-en-euronext-reuters.txt`（7 处，列前 3）
  - 1：Anthropic expands Claude safeguards on AI research | live
  - 16：en [/en/financial-news/anthropic-expands-claude-safeguards-ai-research]
  - 557：Anthropic Expands Claude Safeguards On AI Research
- `a-en-interconnects.txt`（5 处，列前 3）
  - 33：…Officer Sam McCandlish posted an update, expanding on their safeguards on AI research [https://www.anthropic.com/news/expanding-sa…
  - 51：…tarting with our next Opus model, we will block research on pretraining, the first stage of building large language models (LLMs). …
  - 57：we’ll block work on LLM pretraining data, tokenizers, model architectures, optimizers, and scal…
- `a-hn-50960304.txt`（64 处，列前 3）
  - 1：Expanding our safeguards on AI research | Hacker News
  - 5：…?id=50960304&how=up&goto=item%3Fid%3D50960304]Expanding our safeguards on AI research [https://www.anthropic.com/news/expanding-sa…
  - 7：…04] | past [https://hn.algolia.com/?query=Expanding%20our%20safeguards%20on%20AI%20research&type=story&dateRange=all&sort=byDate&s…
- `a-platform-refusals-fallback.txt`（299 处，列前 3）
  - 1：Refusals and fallback - Claude Platform Docs
  - 37：…-claude/microsoft-foundry-data-handling]Enterprise Frontier Safeguards [/docs/en/manage-claude/enterprise-frontier-safeguards/over…
  - 40：…cy]Human Review [/docs/en/manage-claude/enterprise-frontier-safeguards/human-review-and-access-transparency]Safety Cases [/docs/en…
- `a-support-opus-switched.txt`（21 处，列前 3）
  - 40：Safeguards [https://support.claude.com/en/collections/4078535-safeguar…
  - 56：… improve on Claude Opus 4.8 across the board. We've set its safeguards in line with those capability gains.
  - 58：…ing the risk of misuse. We continue working to refine these safeguards so they block fewer legitimate requests. That includes fine…
- `a-support-switched-models.txt`（23 处，列前 3）
  - 40：Safeguards [https://support.claude.com/en/collections/4078535-safeguar…
  - 58：…ls with these capabilities comes with risks. Without strong safeguards, Fable's advanced capabilities in areas like cybersecurity …
  - 60：…y of Fable's capabilities, we've launched these models with safeguards that redirect or block their responses in some specific are…
