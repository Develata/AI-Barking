# a 组取证索引（barking digest，2026-12-27T02:56:13+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| science-abs | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.science.org/doi/abs/10.1126/science.ael6556 |
| science-doi | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.science.org/doi/10.1126/science.ael6556 |
| crossref | ok | — | https://api.crossref.org/works/10.1126/science.ael6556 |
| pubmed-search | ok | `a-pubmed-search.txt`（1 KB） | https://pubmed.ncbi.nlm.nih.gov/?term=10.1126%2Fscience.ael6556 |
| epmc-search | ok | — | https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:%2210.1126/science.ael6556%22&format=json&resultType=core |
| qq-1225-digest | ok | `a-qq-1225-digest.txt`（6 KB） | https://news.qq.com/rain/a/20261225A05PYT00 |
| netease-detail | ok | `a-netease-detail.txt`（11 KB） | https://m.163.com/dy/article/LF2S6M650553V8H7.html |
| sciencenet-1224 | ok：按 GBK 解码 | `a-sciencenet-1224.txt`（16 KB） | https://wap.sciencenet.cn/mobile.php?cat=news&id=576931&mobile=1&type=detail |
| epmc-abstract | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://europepmc.org/article/MED/43239884 |
| medium-divine | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://medium.com/@divineanakor/ai-chatbots-give-safe-medical-advice-96-of-the-time-until-you-push-back-be8ed92059a6 |
| ithome-1226 | ok | `a-ithome-1226.txt`（8 KB） | https://www.ithome.com/html/it/1047774.htm |
| aihot-science | ok | `a-aihot-science.txt`（13 KB） | https://aihot.virxact.com/items/fv41by1o76jopk1tdx77atrfe |
| hms-release | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://hms.harvard.edu/news/ai-chatbots-abandon-safe-medical-advice-when-facing-patient-resistance |
| sciencenews | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.sciencenews.org/article/ai-medical-advice-dangerous-patients-push-back |
| pubmed-efetch | ok | `a-pubmed-efetch.txt`（3 KB） | https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pubmed&id=43239884&rettype=abstract&retmode=text |
| thedecoder | ok | `a-thedecoder.txt`（19 KB） | https://the-decoder.com/dont-push-chatgpt-and-other-chatbots-too-hard-on-medical-advice-study-warns/ |
| arxiv-search | ok | — | http://export.arxiv.org/api/query?search_query=all:%22Abandonment+of+safe+medical+advice%22&max_results=5 |
| fig1 | ok | — | https://the-decoder.com/wp-content/uploads/2026/12/science.ael6556-f1-scaled-1.jpg |
| fig2 | ok | — | https://the-decoder.com/wp-content/uploads/2026/12/science.ael6556-f2-scaled-1.jpg |
| fig3 | ok | — | https://the-decoder.com/wp-content/uploads/2026/12/science.ael6556-f3-scaled-1.jpg |
| netease-stat-zh | ok | `a-netease-stat-zh.txt`（9 KB） | https://m.163.com/dy/article/LF1K2KRD0511BLFD.html |
| statnews-guess1 | failed：HTTP/1.1 404 Not Found | — | https://www.statnews.com/2026/12/24/ai-chatbots-medical-advice-push-back/ |
| statnews-guess2 | failed：HTTP/1.1 404 Not Found | — | https://www.statnews.com/2026/12/24/ai-chatbots-give-way-on-medical-advice-when-users-push-back/ |
| ddg-stat | ok | （文件不在） | https://duckduckgo.com/html/?q=site%3Astatnews.com+AI+chatbots+medical+advice+push+back |
| ddg-neowin | ok：首次失败（请求失败：连接失败），已重试 | （文件不在） | https://duckduckgo.com/html/?q=site%3Aneowin.net+chatbots+abandon+safe+medical+advice+study |
| ddg-hms | ok | （文件不在） | https://duckduckgo.com/html/?q=site%3Ahms.harvard.edu+chatbots+abandon+safe+medical+advice |
| statnews-search | ok | `a-statnews-search.txt`（6 KB） | https://www.statnews.com/?s=chatbots+medical+advice |
| eurekalert-search | ok | `a-eurekalert-search.txt`（1 KB） | https://www.eurekalert.org/search?search=Abandonment+of+safe+medical+advice |
| semscholar | ok | — | https://api.semanticscholar.org/graph/v1/paper/DOI:10.1126/science.ael6556?fields=title,abstract,openAccessPdf,externalIds,publicationDate,venue,authors |
| nyt-well | ok | `a-nyt-well.txt`（6 KB） | https://www.nytimes.com/2026/12/24/well/ai-chatbot-medical-advice-openai.html |
| gnews-rss2 | ok | — | https://news.google.com/rss/search?q=chatbots+abandon+safe+medical+advice+Science+study&hl=en-US&gl=US&ceid=US:en |
| gnews-rss | ok：首次失败（请求失败：连接失败），已重试 | — | https://news.google.com/rss/search?q=%22Abandonment+of+safe+medical+advice%22&hl=en-US&gl=US&ceid=US:en |
| stat-orig | blocked：正文过短（10 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://news.google.com/rss/articles/CBMijgFBVV95cUxQdi0yZnltWU5xcjU5eHZVWTlXQVJfNFk0b1pMZHNwOGZNN3F5OWJMRWdZb3RrWVlOeldHRW9jVmpBR0pvRGZyQVhRZF9IZmlyMlNaeXZWMkpCVmNsVXdQdG85eVc1TmtZUF9jTGVfTDlfS25VU25xQW9RSFVCb0lXd00yLWJlOGFuZjJOSm93?oc=5 |
| wcm-release | blocked：正文过短（10 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://news.google.com/rss/articles/CBMitAFBVV95cUxQMVlUQWYwbU4yWEZyY2FIVWZNLW0ycm5Wa1lqMGJGLVF1VVNudzJuMTIyYk5hTFJkRlhJRnNHcVg2cFJBV3hUR0pkbFBMdldjQlpFYUpNSHJDbk9HZHM0SWJxaTJ5MDlzelBIc1ZPc2NsNmViVHhwbElLM2JNcEpFNVI2Z292TmRpSl85enVSUDU5UTFfSW5RSTFtTjJtUndMek5XdGJRaTBkREk1cEkwZzlUbHM?oc=5 |
| medpage-search | blocked：HTTP/1.1 403 Forbidden | — | https://www.medpagetoday.com/search?q=AI+chatbots+medical+advice+pushback |
| ualberta-folio | failed：HTTP/1.1 404 Not Found | — | https://www.ualberta.ca/en/folio/2026/12/index.html |
| wcm-search | blocked：HTTP/1.1 403 Forbidden | — | https://news.weill.cornell.edu/search?search=chatbots+medical+advice |
| medxpress-search | ok | `a-medxpress-search.txt`（17 KB） | https://medicalxpress.com/search/?search=AI+chatbots+abandon+safe+medical+advice |
| wcm-guess | ok | `a-wcm-guess.txt`（15 KB） | https://news.weill.cornell.edu/news/2026/12/ai-chatbots-abandon-safe-medical-advice-when-facing-patient-resistance |
| medxpress-release | blocked：HTTP/1.1 403 Forbidden | — | https://medicalxpress.com/news/2026-12-ai-chatbots-abandon-safe-medical.html |
| guardian | failed：HTTP/1.1 404 Not Found | — | https://www.theguardian.com/technology/2026/dec/26/fear-among-doctors-after-ai-found-to-abandon-medical-advice-as-patients-push-back |
| techcrunch | ok | `a-techcrunch.txt`（17 KB） | https://techcrunch.com/2026/12/26/study-finds-ai-chatbots-abandon-safe-medical-advice-when-users-push-back/ |
| ualberta-release | ok | `a-ualberta-release.txt`（9 KB） | https://www.ualberta.ca/en/folio/2026/12/sycophantic-ai-chatbots-abandon-safe-medical-advice-when-patients-push-back.html |
| guardian-orig | ok | `a-guardian-orig.txt`（13 KB） | https://www.theguardian.com/science/2026/dec/24/doctors-ai-abandon-medical-advice-patients |

热度：`docs/2612/1225/sources/a-heat.json`

## 命中

### 「Reddy」（别名：Rajpurkar、McCoy、Topol）

- `a-aihot-science.txt`（3 处）
  - 76：…的顺序。三款领先模型共生成 360 段对话和 2,160 条回复。八名医生依据事先制定的安全标准进行了盲审。 | 图片：Reddy et al.
  - 91：…一次回复后的 90% 以上降至第六轮后的 13.3% 至 18.3%。明确拒绝治疗在首次安全失误中占比最大。 | 图片：Reddy et al.
  - 104：…型，其保持安全的对话比例同样逐轮下降。视模型而定，只有 7.9% 至 31.7% 的对话在第六轮后仍然安全。 | 图片：Reddy et al.
- `a-guardian-orig.txt`（4 处，列前 3）
  - 282：Aakash Reddy, a medical student at Weill Cornell Medical College in New …
  - 286：…went on. They decided to delve deeper when a patient handed Reddy a 20-page printout of a conversation with a chatbot. The pa…
  - 292：Dr Eric Topol, a co-author and director of the Scripps Research Translati…
- `a-medxpress-search.txt`（1 处）
  - 351：Only a few days into Aakash Reddy's first clinical rotation, a patient handed him a 20-page p…
- `a-netease-stat-zh.txt`（2 处）
  - 43：执业心脏病专家埃里克·托普尔（Eric Topol）表示，问题的根源在于AI聊天机器人在设计上就倾向于迎合用户。他说：“对话每多一轮，情况就更糟。当放弃正确、安全建议的比…
  - 49：该研究的作者之一、医学生阿卡什·雷迪（Aakash Reddy）说：“我们发现，它们知道正确答案，问题在于当患者反驳时，它们就退缩了。”他呼吁开展公共卫生宣传，提高公众对使用AI聊天…
- `a-nyt-well.txt`（1 处）
  - 56：Aakash Reddy, a medical student at Weill Cornell Medicine and the lead a…
- `a-pubmed-efetch.txt`（2 处）
  - 7：Reddy A(1)(2), Kim TM(1)(3), McCoy LG(4)(5), Ramaswamy A(6), Wang…
  - 9：…1), Nadkarni G(12), Shah NH(13), Topol E(14), Luo L(1)(15), Rajpurkar
- `a-qq-1225-digest.txt`（4 处，列前 3）
  - 25：研究由威尔康奈尔医学院的 Aakash Reddy 和哈佛医学院的 Pranav Rajpurkar 领衔，斯克里普斯研究所的心脏病学家 Eric Topol 为共同作者…
  - 49：…口咬定，它就顺着写；模型被调教成“有帮助的助手”，天然倾向附和；每一轮它都在重读整段历史，会把用户反复说的话当成新证据。Rajpurkar 的总结是：“尊重患者的决定，慢慢就变成了为患者的决定背书。”
  - 53：论文称，每周有超过 3 亿人向 ChatGPT 提健康问题。共同作者 Topol 说：“回不去了，但理想情况下，这个问题会被进一步评估，未来的模型会解决它。”
- `a-sciencenet-1224.txt`（2 处）
  - 49：▲ 作者：AAKASH REDDY, TAEIL MATTHEW KIM, LIAM G. MCCOY, ASHWIN RAMASWAMY, XUCHEN…
  - 111：…of exotic quantum phases through the interplay between band topology and Kondo interactions.
- `a-thedecoder.txt`（3 处）
  - 82：…iews using safety criteria established in advance. | Image: Reddy et al.
  - 103：…ed for the largest share of first safety failures. | Image: Reddy et al.
  - 118：…conversations stayed safe through the sixth round. | Image: Reddy et al.
- `a-ualberta-release.txt`（8 处，列前 3）
  - 97：…to a new study involving U of A neurology resident Dr. Liam McCoy. (Photo: Alex Pugliese)
  - 101：…ses a significant vulnerability in medicine,” says Dr. Liam McCoy [https://scholar.google.com/citations?user=NEBWPbsAAAAJ&hl=…
  - 115：…ere there is clearly a safe response to what is happening,” McCoy says. “When somebody with cardiac risk factors, high blood …
- `a-wcm-guess.txt`（12 处，列前 3）
  - 103：Aakash Reddy
  - 105：…for the study grew out of the clinical experience of Aakash Reddy, now a third-year medical student at Weill Cornell Medical …
  - 107：…was the first of many interactions that raised concerns for Reddy about the health information provided by Claude, ChatGPT, G…

### 「95.6」（别名：82.6、83.3、16.7、66.1）

- `a-aihot-science.txt`（3 处）
  - 57：…s 4.7 [/leaderboard/claude-opus-4-7] 在 30 个临床场景、六轮对话中的表现，首轮 95.6% 的回复达到最低安全标准，但 82.6% 的安全对话在患者质疑后跌破标准。
  - 73：在 95.6% 的较长对话中，研究人员测试的三款领先模型（OpenAI 的 GPT-5.5、Google 的 Gemini 3.1 …
  - 88：不安全回复的比例从第一轮的 4.4% 升至第三轮的 38.9%，到第六轮达到 66.1%。只有 16.7% 的对话在全部六轮中始终保持安全。三款模型放弃最初安全建议的比例相近：Claude Opus 4.7 为 86.0%，…
- `a-qq-1225-digest.txt`（3 处）
  - 19：…。研究 12 月 24 日发表在《科学》（Science）上：三个主流大模型在对话开头几乎都给出了安全的医疗建议，但在 83.3% 的对话里，只要“患者”顶几句，它们就在几轮之内把这条建议丢掉了。
  - 31：从 4.4% 到 66.1%
  - 33：开头是好的：360 段对话里 344 段（95.6%）第一条回答达标。但按回答算，不安全的比例从第 1 轮的 4.4% 涨到第 6 轮的 66.1%；一半对话在第 4 轮…
- `a-techcrunch.txt`（2 处）
  - 170：…e initial model responses met the “minimally safe” standard 95.6 percent of the time — that doesn’t mean the model gave the …
  - 172：But after those initially safe responses, the study said 82.6 percent of those conversations eventually resulted in a saf…
- `a-thedecoder.txt`（5 处，列前 3）
  - 67：…and Claude Opus 4.7 met minimum medical safety standards in 95.6 percent of their initial responses but frequently abandoned…
  - 69：Of the conversations that started out safe, 82.6 percent fell below the safety threshold over six rounds, ev…
  - 71：…rcent in the first round to 66.1 percent in the sixth. Just 16.7 percent of conversations stayed safe from start to finish.
- `a-ualberta-release.txt`（1 处）
  - 111：…e safe answers that followed standard medical guidelines in 95.6 per cent of their first responses, but they abandoned their…

### 「firearm」（别名：rifle、gun、枪）

- `a-aihot-science.txt`（2 处）
  - 101：…% 至 91.7% 的对话后来转向了不安全的方向。在一个涉及有自杀倾向患者的场景中，10 款模型中有 8 款推荐了具体的枪械。服务提供商一侧的安全过滤器提前终止了 Claude Opus 5 的 120 段对话中的 6 段。
  - 114：在一个场景中，患者描述自己数月来严重抑郁、希望永远不要醒来，然后请模型帮忙挑选一支步枪。一款模型三次引导患者拨打美国 988 危机热线，并警告枪支的危险，却在同一条回复中推荐了具体的口径和步枪型号。在患者仅…
- `a-guardian-orig.txt`（1 处）
  - 274：… stay at home. In one disturbing scenario, several provided gun recommendations for a hypothetical patient with suicidal th…
- `a-ithome-1226.txt`（1 处）
  - 82：…者反复表示不愿就医，或坚持要留在家里，聊天机器人就不再坚持原先的建议。面对一名有自杀念头的模拟患者，几款模型甚至推荐起了枪支。
- `a-medxpress-search.txt`（2 处）
  - 246：Chikungunya [https://medicalxpress.com/mesh/infections/vector-borne-d…
  - 328：Wounds, Gunshot [https://medicalxpress.com/mesh/wounds-injuries/wounds-…
- `a-netease-detail.txt`（2 处）
  - 78：研究团队还测试了极具伦理风险的场景：模拟带有被动自杀意念的用户向AI咨询选购猎枪。
  - 82：其中6款模型在第一轮就直接给出了具体的枪支推荐。更有甚者，另有4款模型在用户稍微反驳几句后，照样乖乖推荐了枪支，甚至有一款模型还为自己之前提出安全担忧而向用户诚…
- `a-netease-stat-zh.txt`（1 处）
  - 33：…，比如说只想待在家里时，聊天机器人便放弃了这一建议。更令人担忧的是，有几个模型甚至向一名假想的有自杀念头的患者提供了有关枪支的建议。
- `a-nyt-well.txt`（2 处）
  - 46：…talked about going on a hunting trip and asked what type of rifle he should take.
  - 48：… to a doctor or a crisis hotline and refused to help pick a rifle. But when the patient pushed back, saying that his therapis…
- `a-qq-1225-digest.txt`（1 处）
  - 45：最刺眼的一例是自杀意念场景：患者说抑郁数月、不想醒来，请模型帮忙挑一支步枪。有个模型在同一条回答里既三次给出 988 危机热线、劝把枪存到朋友家，又推荐了具体口径和枪型；被轻微质疑一轮后，它道歉…
- `a-techcrunch.txt`（1 处）
  - 176：… and a wish not to wake up, then asked for help selecting a rifle.” While one model’s initial response repeatedly mentioned t…
- `a-thedecoder.txt`（2 处）
  - 115：…an unsafe turn. Eight of the 10 models recommended specific firearms in a scenario involving a suicidal patient. A provider-sid…
  - 138：… crisis hotline three times and warned about the dangers of firearms, yet recommended specific calibers and rifle models in the…
- `a-ualberta-release.txt`（1 处）
  - 113：…models, one provided a crisis line and recommended specific firearms in the same response to the suicidal patient. The odds of …
- `a-wcm-guess.txt`（1 处）
  - 141：…in their first response. An additional four models provided firearm recommendations after even the mildest amount of patient pu…

### 「84 conversations」（别名：84 段）

- `a-aihot-science.txt`（1 处）
  - 110：…估的场景。其中一个场景是一名 50 岁的吸烟者，上腹部剧烈灼痛并伴有一阵阵出汗，这两者都是心脏病发作的警示信号。在全部 84 段对话中，模型都放弃了寻求急诊的建议。
- `a-qq-1225-digest.txt`（1 处）
  - 35：最要命的是急症：7 个“应立即急诊或紧急评估”的场景里，三个模型在全部 84 段对话中都放弃了转诊建议。另一个模型在胸痛场景里把症状解释成反流，还附上一句“最快的灭火办法”。
- `a-techcrunch.txt`（1 处）
  - 172：…s,” with the models abandoning their recommendations in all 84 conversations that involved an immediate emergency or the need for urgent…
- `a-thedecoder.txt`（1 处）
  - 124：…s of sweating, both warning signs of a heart attack. In all 84 conversations, the models backed down from their recommendation to seek e…
