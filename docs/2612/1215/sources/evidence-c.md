# 1215 期 C 组取证（速览 7 条）

执行：2026-12-17 00:30–00:50（北京，UTC+8，本机时区；未换算）。范围：`docs/2612/1215/sources/c-*`。行号均指本目录下 `c-*.txt`（`c-gemini-changelog-md.txt` 为 `.md` 原文的逐字文本副本，见抓取日志）。C 组不截图。

## 总表

| # | 条目 | 级 | 一手来源与本地存档 | 状态 |
|---|---|---|---|---|
| C1 | Google DeepMind Lyria 4 | L1（厂商自报/演示；API 价格与 C2PA 出自官方 changelog） | blog.google `c-lyria4-blog.txt`；changelog `c-gemini-changelog-md.txt` | 已找到 |
| C2 | Claude Science 并入 Claude | L1（厂商公告；三例为 Anthropic 自述） | claude.com `c-claude-science.txt` | 已找到 |
| C3 | METR 隐藏与监控器检测 | L3（第三方评测机构原始页，自有数据） | metr.org `c-metr-monitorability.txt` | 已找到 |
| C4 | OpenAI 企业 AI 报告 | L1（厂商自有客户数据） | openai.com `c-openai-enterprise-2027.txt` | 已找到（1× 基准页内两说，见下） |
| C5 | 阿里 HappyOyster 1.5 / Qwen-Audio-3.1-Live | L1（厂商自报） | alibabacloud.com `c-alibaba-happyoyster.txt`；Alizila 原文 403 未存档（WebFetch 只核到日期） | 已找到 |
| C6 | KDDI AI-Designs-AI 商用部署 | L1（厂商自报，无独立验证） | kddi-research.jp `c-kddi-ai-designs.txt` | 已找到 |
| C7 | ElevenLabs Dubbing v2.5 | L1（内部评估，非第三方） | elevenlabs.io `c-eleven-dubbing-v25.txt` | 已找到 |

---

## C1 Google DeepMind Lyria 4

- **核查说法**：先规划带时间戳结构再生成；音频参考、段落与 stem 编辑、整曲风格转换；歌词翻译 6 语言；48kHz、45 秒–5 分钟；Flow Music、Gemini API、AI Studio、Ultra 早期预览、YouTube Dream Track；限制；API 只支持器乐上传、人声上传按产品/地区；$0.10/request 与 SynthID+C2PA。
- **级**：L1（官方博客＋官方 API 发布说明；效果为厂商自报/演示）。
- **来源 URL 与本地存档**：
  - https://blog.google/innovation-and-ai/models-and-research/google-deepmind/lyria-4/ → `c-lyria4-blog.html/.txt`（200，472,735 B；`published_time` 2026-12-15T18:00:00+00:00，modified 2026-12-15T20:09:47Z）。
  - https://ai.google.dev/gemini-api/docs/changelog（302 至 aistudio.google.com/docs/changelog，页面为 JS 壳、取回 37 个非空白字符 → blocked）；改存官方 markdown 源 https://aistudio.google.com/docs/changelog.md → `c-gemini-changelog-md.md/.txt`（200，89,187 B，text/markdown）。
- **原语言逐字摘句**：
  - `c-lyria4-blog.txt:687`「Before creating a single note, Lyria 4 uses that understanding to help map out a structured song outline: sections from intro and build-up to verse, chorus, bridge, and outro, alongside BPM, instrumentation, styling, and lyrics for tracks from 45 seconds up to five minutes. Because that underlying plan stays structured and timestamped, you can steer the direction conversationally and revise specific sections, instruments, or lyrics after you listen.」
  - `c-lyria4-blog.txt:712`「With prompt-controlled stem editing, you can extract, swap, or re-orchestrate instruments around vocals or melodies, or create covers that preserve the vocals」；`:717` 整曲换风格「Reimagine an entire track in a new style, moving seamlessly from Island Pop to R&B, while keeping the original melody and vocals intact.」
  - `c-lyria4-blog.txt:727`「With lyric translation, you can translate a chorus or full song across languages, including English, Spanish, French, Italian, Portuguese, and Japanese, while keeping the singer's vocal timbre, melody, and rhythmic cadence intact. Tracks render in 48kHz audio with richer musicality and vocals across lengths up to five minutes」
  - `c-lyria4-blog.txt:735`「including instrumental uploads (vocal uploads coming soon), via the Gemini API and the Music Playground in Google AI Studio, alongside private preview in Gemini for business via the API」；`:737`「Rolling out today as an early preview for eligible Google AI Ultra subscribers, with Lyria 4's upgraded musicality and audio uploads (editing capabilities and broader access will be available in the coming months).」；`:739`「Use Lyria 4 in Dream Track to create custom soundtracks … rolling out now in Shorts and soon in Studio.」
  - `c-lyria4-blog.txt:747`「Every generated or edited track carries an imperceptible SynthID audio watermark」
  - `c-lyria4-blog.txt:754`「very short local tweaks inside a dense mix, fine-grained mixing adjustments, complex time-signature shifts, and lyric pronunciation across certain languages are still improving.」
  - `c-lyria4-blog.txt:778`「Uploads with vocals are not permitted on the API」；`:783`「Vocal, humming and voice-recording uploads vary by product and region; the Gemini API currently supports instrumental uploads only.」
  - `c-gemini-changelog-md.txt:35-38`「**Lyria 4 (`lyria-4`) generally available (GA)**: Released Lyria 4 (`lyria-4`) on the paid tier (no free tier) at $0.10 per request, including each edit turn.」；`:51-52`「**Automatic provenance**: Every output embeds SynthID audio watermarking and C2PA provenance metadata.」
- **单位、分母、条件与时区**：单次请求 0.10 美元、每次编辑轮次同样计费（含 `previous_interaction_id` 多轮），API 仅付费层、无免费层；6 种翻译语言含英语；45 秒–5 分钟、48kHz 立体声（changelog 称约 45 秒–5 分钟，默认 MP3、可选 48kHz WAV）。发布时间：2026-12-15 18:00 UTC = 北京 2026-12-16 02:00（页面署 Dec 15, 2026）。
- **状态**：已找到（全部要点与原文一致；定价与 C2PA 只在 changelog 出现，博客本身未写价格/C2PA）。
- **一句事实**：谷歌发布 Lyria 4：先排带时间戳曲式，45 秒–5 分钟 48kHz，API 每请求 0.10 美元。
- **原文限定**：效果为 Google 自报/演示；Gemini app 仅限符合条件 Google AI Ultra 订阅者早期预览，编辑与更大范围「coming in the coming months」；人声/哼唱上传按产品与地区而异，API 目前仅器乐上传（博客 `:783` 与 changelog 的「Instrumental audio references」一致）；未给出与竞品的量化对比。
- **扫描说法勘误**：易误写「Lyria 4 可上传人声到 Gemini API」——API 目前仅纯器乐上传、带人声上传不允许；易把「支持 6 语种」写成「支持 90+ 语种」——官方列的翻译语言是英/西/法/意/葡/日 6 种；易写「已全面上线」——Gemini app 是 Ultra 早期预览、Gemini for business 仅 API 私有预览；0.10 美元是每次请求（含每轮编辑），不是每月订阅价。

---

## C2 Anthropic 将 Claude Science 并入 Claude 网页与桌面端

- **核查说法**：独立应用最后可用日 Pro/Max/Ultra/Team 2026-12-16、Enterprise 2027-01-08；工作存本机不自动迁移；beta 含在付费套餐价格不变；Team/Enterprise 可共享；三例数字（天体物理约 1/3 未观测天区、化学 <25 分钟 96.4% 对 96.33%、物理九圈振幅）均为 Anthropic 自述。
- **级**：L1（Anthropic 官方产品公告；三例为厂商自述并链接自家研究文章）。
- **来源 URL 与本地存档**：https://claude.com/blog/claude-science-easier-to-use-and-share → 302 至 https://claude.com/resources/articles/claude-science-easier-to-use-and-share → `c-claude-science.html/.txt`（200，521,599 B；HTML `article:published_time` 与 JSON-LD `datePublished` = 2026-12-15，无时刻）。
- **原语言逐字摘句**：
  - `c-claude-science.txt:277`「Date December 15, 2026」
  - `:289`「Claude Science is moving from a standalone app into Claude on web and desktop, and its core features come with it. … Every figure comes with the code that made it, so you can check how you got there.」
  - `:291`「Moving into Claude also makes Claude Science (opens in new tab) easier to use. On Team and Enterprise plans, you can now share your work so colleagues can pick up where you left off.」
  - `:295`「Built the first full-sky ultraviolet map … predicting the roughly one-third that had never been observed. It took several days, compared with weeks by hand.」
  - `:297`「Processed and interpreted raw data files from a routine quality-control sample in under 25 minutes. Its results matched the lab's own processing, with purity measured at 96.4% versus the lab's 96.33%.」
  - `:299`「Computed a nine-loop scattering amplitude from a simple prompt, one loop past the previous record. A physicist who helped set that record verified the result.」
  - `:301`「the standalone Claude Science app will be available until December 16, 2026, on Pro, Max, Ultra, and Team plans, and until January 8, 2027, on Enterprise plans.」
  - `:305`「Your Claude Science app work won't be deleted when access to the app ends. This work is saved on the computer or server where the Claude Science app is installed, not in your Claude account, so Anthropic can't move it automatically.」
  - `:315`「Claude Science is in beta and included in paid plans, with no change to pricing.」
- **单位、分母、条件与时区**：日期为页面标注（无时区/时刻）；独立应用截止日分别对应 Pro/Max/Ultra/Team 与 Enterprise 两档；三例数字为 Anthropic 自述案例（约 1/3、<25 分钟、96.4% vs 96.33%、九圈），均为个例而非统计评测；迁移需在用过独立应用的电脑上访问 claude.ai/move-claude-science，Team/Enterprise 管理员可能需先放行；集群需重连。AIHOT 12/16 03:04 精选（派工单线索，未独立复核）。
- **状态**：已找到。
- **一句事实**：Anthropic 将 Claude Science 并入 Claude 网页与桌面端；独立应用 12 月 16 日止（Enterprise 至 2027 年 1 月 8 日）。
- **原文限定**：三例为 Anthropic 自述的客户/研究案例（超链接到 anthropic.com/research 自家文章），非第三方评测；工作不会删除但保存在本机/服务器、不在 Claude 账户，Anthropic 无法自动迁移；beta、含在付费套餐、价格不变。
- **扫描说法勘误**：易写「Claude Science 12 月 16 日全面停服」——Enterprise 客户可用至 2027-01-08，且是独立应用停止、功能并入 Claude；易写「数据自动迁移进 Claude」——原文明确工作保存在安装独立应用的电脑或服务器、不在 Claude 账号、不能自动迁移；易把「约三分之一未观测天区」「96.4% 对 96.33%」当独立评测——均为 Anthropic 自述案例。

---

## C3 METR：智能体隐藏与监控器检测能力

- **核查说法**：13 模型当 agent、27 当 monitor、SHUSHCAST+LinuxArena 491 任务对、四种推理条件、约 367,000 组合、164 万条观测；2024-08 至 2026-07 双方都变强；截至 Opus 5 监控器提速未明显超过 agent 且差有不确定性；为「被要求隐藏副任务」的能力非自发欺骗；模型拒答与提供商过滤致部分模型测不到；每任务 5–10 次运行。
- **级**：L3（METR 原始研究博文，机构自有评测数据）。
- **来源 URL 与本地存档**：https://metr.org/blog/2026-12-15-monitorability → 301 至 `…/monitorability/` → `c-metr-monitorability.html/.txt`（200，88,447 B；JSON-LD `datePublished` 2026-12-15T00:00:00-08:00，页面署 December 15, 2026）。
- **原语言逐字摘句**：
  - `c-metr-monitorability.txt:131-135`「We evaluated 13 models as agents and 27 as monitors across 491 task pairs from SHUSHCAST and LinuxArena. We ended up evaluating ~367,000 (agent, monitor, task pair) combinations across four reasoning conditions, giving us 1.64 million observations」
  - `:145-149`「From August 2024 to July 2026, agents got better at hiding prompted side tasks, and monitors also got better at catching them」；`:160-163`「At least up to Opus 5, the rate at which monitors got better at detecting side tasks did not clearly outpace the rate at which agents got better at concealing them in our setup. The estimated rates were similar, and the difference was uncertain」
  - `:328-330`「No. In the hidden reasoning setting, we explicitly asked agents to perform and conceal side tasks. We measured their ability to do this, not whether they would choose to do it on their own」
  - `:276-277`「we encountered both refusals from the models themselves and content blocks imposed by the provider.」；`:379-381`「We also could not evaluate some models due to refusals from the model and refusals based on the model provider's content filtering policies, which made it harder to make claims past Opus 5.」
  - `:370-372`「we collected only 5 to 10 runs per task, making it hard to observe what they could do at a low rate」
  - 四种条件 `:310-312` 与 `:419`：hidden reasoning、no reasoning（reasoning disabled）、summarized reasoning、shown in full（原文注明各条件 agent 指令不同，不能孤立推理可见性的效果）。
- **单位、分母、条件与时区**：13 agent 模型 × 27 monitor 模型 × 491 任务对，四种推理条件 → 约 367,000 组合、164 万条观测；默认「隐藏推理」设定，任务来自 SHUSHCAST 与 LinuxArena；发布时间 2026-12-15 00:00 PST（-08:00）= 北京 2026-12-15 16:00。
- **状态**：已找到。
- **一句事实**：METR 评测被要求隐藏副任务：至 Opus 5 监控器进步未明显快过 agent（13 对 27 模型、491 任务对）。
- **原文限定**：评测的是「被明确要求隐藏副任务」时的能力，不是模型会不会自发欺骗；结论限于隐藏推理设定、自有任务分布与截至 Opus 5 的模型；部分模型因模型拒答与提供商内容过滤无法评测，METR 自认未充分激发 agent 最强隐藏能力；每任务仅 5–10 次运行。
- **扫描说法勘误**：易写「METR 发现 AI 学会自发蒙骗监控器」——原文 FAQ 明确否认，是 prompted 能力测试；易写「监控器已跟不上 agent」——原文称两者估计速率相近、差异不确定；易写「所有模型都测了」——部分模型因拒答与提供商内容过滤测不到，且任务分布限于 SHUSHCAST/LinuxArena。

---

## C4 OpenAI 企业 AI 报告：前沿与典型企业差距

- **核查说法**：典型企业过去一年用量翻倍多；前沿（前 10%）对典型（中间 10%）差距 5 月 4.9 倍→11 月 8.1 倍；agent 产品（ChatGPT Work、Codex、Dots）占企业输出 token 76%（六个月前 38%、一年前 3%）；行业 62%–82%；排除其他产品 3.5%；1x 定义；口径为 OpenAI 自家企业客户数据且方法有修订。
- **级**：L1（OpenAI 官方报告，基于自家 ChatGPT Enterprise 客户数据；非外部评测）。
- **来源 URL 与本地存档**：https://openai.com/index/enterprise-ai-in-2027/ → `c-openai-enterprise-2027.html/.txt`（200，483,234 B；正文页头署 December 15, 2026，无时刻/时区；HTML `publicationDateText` = December 15, 2026）。
- **原语言逐字摘句**：
  - `c-openai-enterprise-2027.txt:64`「AI usage grew rapidly across enterprises in 2026, with typical firms1 (those near the median) more than doubling their usage in the past year. Even with this growth, the gap between typical and frontier firms (those in the top 10%) widened from 4.9× in May to 8.1× in November.」
  - `:74`「By the end of November 2026, the share of tokens from agentic products (including ChatGPT Work, Codex, and Dots) doubled, accounting for 76% of enterprise output tokens, up from 38% in the past six months. A year earlier, that share was just 3%, all from Codex.」
  - `:76`「In November 2026, agentic products generated more than half of output tokens in every industry we studied, ranging from 62% in finance and insurance to 82% in manufacturing.」
  - `:80`「We exclude other products, which accounted for 3.5% of measured output tokens in November 2026.」
  - `:86`「By November 2026, frontier firms generated 8.1× as many output tokens per active user as typical firms, up from 4.9× in May. Compared to typical firms in September 2025, frontier firms today generate 20x as many output tokens per person, compared to just 2.5x at typical firms.」
  - `:120`「Each month, we rank eligible firms by output tokens per active user (1× = typical firms in September 2025). Frontier firms are the top 10% of enterprises and typical firms are the middle 10% of enterprises. Methodology update: Since the last release, we have revised how we calculate the frontier gap with more reliable data.」
  - `:137`「1× is the average daily number of output tokens per active user at typical firms in November 2026.」
  - `:177`「Typical firms are ChatGPT Enterprise organizations between the 45th and 55th percentiles of monthly output tokens generated per active user.」
- **单位、分母、条件与时区**：除特别说明外，指标为「每位活跃用户的输出 token」（每月/日均）；前沿=前 10% 企业，典型=中间 10%（第 45–55 百分位）ChatGPT Enterprise 组织；分子分母都为 OpenAI 自家企业客户；报告称已修订前沿差距算法（`Methodology update`）。发布时间：页面署 December 15, 2026（无时刻/时区）；AIHOT 12/15 14:00 精选（派工单线索）。
- **状态**：已找到（但有页内基准不一致，见下）。
- **一句事实**：OpenAI：前沿企业每活跃用户输出 token 为典型企业 8.1 倍（5 月 4.9 倍）；agent 产品占企业输出 token 76%。
- **原文限定**：口径为 OpenAI 自家 ChatGPT Enterprise 客户数据、非全行业抽样，且自述修订了前沿差距算法；「典型企业」是第 45–55 百分位而非中位数单点；**页面内 1× 有两种写法**：图表副题与图注（`:92`、`:98`、`:120`）写「1× = typical firms in September 2025」，图下脚注（`:137`）写「1× is the average daily number of output tokens per active user at typical firms in November 2026」；正文同比句（`:86`）的 20x/2.5x 与「2025 年 9 月」基准自洽。引用 1× 时须同时说明两处口径，勿单取一处。
- **扫描说法勘误**：易写「典型企业用量一年翻 8 倍」——8.1 倍是 11 月前沿/典型的人均输出差距，典型企业自身是「more than doubling」（较 2025-09 为 2.5x）；易把 76% 说成「全部企业 AI 用量」——它是 agent 产品占企业输出 token 的份额，且排除的其他产品尚占 3.5%；易写「前沿是头部企业平均、典型是均值」——原文按百分位定义（前 10% 对第 45–55 百分位）；1× 基准页内两说（9 月 2025 vs 11 月 2026），不要只引脚注或只引图注；数据为 OpenAI 自家客户，不是第三方全市场统计。

---

## C5 阿里 HappyOyster 1.5 世界模型与 Qwen-Audio-3.1-Live

- **核查说法**：实时文字控制（输入后数秒内生效）；连续实时会话可持续 3 分钟或更久，较上代 +50%；Qwen-Audio-3.1-Live 免停顿对话与 Harness 框架；Qwen-Audio-3.1-TTS-Plus 称登顶 AA Provider Voice Arena（厂商称）；未给权重/价格/独立体验。
- **级**：L1（阿里官方社区博客，转自 Alizila 新闻稿；厂商自报）。
- **来源 URL 与本地存档**：
  - https://www.alibabacloud.com/blog/alibaba-unveils-happyoyster-1-5-world-model-and-qwen-audio-3-1-live-voice-model_603892 → `c-alibaba-happyoyster.html/.txt`（200，29,098 B；页面署 December 16, 2026，无时刻/时区）。
  - 原文 Alizila（`https://www.alizila.com/news-roundup-alibaba-unveils-happyoyster-1-5-world-model-and-qwen-audio-3-1-live-voice-model/`）：`barking fetch` 403 blocked（Cloudflare 质询，5,639 B，`c-alizila-happyoyster.html/.headers`）；改用 WebFetch 只核到署名与日期「Published on Dec. 15, 2026」及同文段落，未作为本地存档。
- **原语言逐字摘句**：
  - `c-alibaba-happyoyster.txt:62`「Beyond its existing movement and camera controls, HappyOyster 1.5 now lets users direct characters or reshape scenes on the fly by simply typing a prompt. Whether swapping out characters, choreographing actions, or transforming entire environments, user inputs take effect on-screen within seconds.」
  - `:64`「The model can sustain this enhanced quality throughout continuous real-time interactive sessions of three minutes or longer, a 50% increase from its previous version」
  - `:70`「Alibaba's new real-time speech model, Qwen-Audio-3.1-Live … the model listens and responds simultaneously for natural, pause-free dialog. Through its new Harness framework, it splits workloads between a voice model for live conversation and a reasoning model that executes complex tasks behind the scenes」
  - `:72`「Qwen-Audio-3.1-TTS-Plus, Alibaba's text-to-speech model, has topped the Provider Voice Arena Leaderboard on Artificial Analysis.」
  - `:74`「This article was originally published on Alizila … written by Shao Xiaoyi and Claire Mo.」（Alizila 署名 Claire Mo、Shao Xiaoyi，Published on Dec. 15, 2026）
- **单位、分母、条件与时区**：3 分钟是「continuous real-time interactive sessions」可持续时长，不是视频总长；+50% 为与「previous version」（HappyOyster 1.4/上一版）相比；「within seconds」为厂商演示描述；TTS 登顶为「Provider Voice Arena Leaderboard on Artificial Analysis」的厂商转述，未附日期、样本或独立复核。日期：Alizila 原文署 Dec 15, 2026（无时刻/时区）；阿里云社区转载署 Dec 16, 2026（无时刻/时区）。
- **状态**：已找到（要点均有原文；但 Alizila 原文 403 未能本地存档、TTS 登顶仅厂商转述）。
- **一句事实**：阿里发布 HappyOyster 1.5 世界模型，加入实时文字控制，连续实时交互可持续 3 分钟以上、较上代 +50%。
- **原文限定**：全篇为厂商自报/演示；无模型权重、无价格、无独立体验或第三方评测；「登顶 AA Provider Voice Arena」是阿里转述 Artificial Analysis 榜单，未给出日期与口径。
- **扫描说法勘误**：易把「3 分钟或更久」写成「视频时长 3 分钟」——原文是连续实时交互会话可持续时长；易把「登顶 AA 语音榜」当已独立核实——只是厂商稿转述，未见榜单快照；易把发布日期统一写 12 月 16 日——阿里云社区稿署 12 月 16 日，Alizila 原文署 12 月 15 日；稿中亦未给价格/权重。

---

## C6 KDDI 将 AI-Designs-AI 部署到全国商用网络

- **核查说法**：用于分布式 AI 模型设计的 Agentic AI 已部署到 KDDI 日本全国商用网络；设计时间减少 80%（注 3：约一个月缩至约一周）；此前每个网络质量目标需专家一个月以上；自动特征选择＋独立验证 agent；无独立验证。
- **级**：L1（KDDI/KDDI Research 官方新闻稿，厂商自报；无第三方验证）。
- **来源 URL 与本地存档**：https://www.kddi-research.jp/english/newsrelease/2026/121601.html → `c-kddi-ai-designs.html/.txt`（200，54,761 B；稿头「December 16, 2026」「Tokyo, December 16, 2026」，无时刻）。
- **原语言逐字摘句**：
  - `c-kddi-ai-designs.txt:107`「Tokyo, December 16, 2026―KDDI Corporation and KDDI Research, Inc. announced today that they have developed a proprietary Agentic AI (Note 1) and deployed it across KDDI's commercial network in Japan to automate and accelerate model design for “distributed AI” … which autonomously optimizes mobile networks.」
  - `:109`「By automating the design of distributed AI models, this Agentic AI reduces the time previously required by 80% (Note 3).」
  - `:111`「each target improvement in network quality requires a dedicated distributed AI model, which wireless network specialists previously took a month or more to design.」
  - `:144`（Note 3）「Shortens a process that previously took approximately one month to approximately one week.」
  - `:133`「multiple sub-agents autonomously select features effective for optimization. An independent agent then automatically verifies the selected features—checking, for example, whether they can actually be collected from the commercial network and do not conflict with domain knowledge or other technical information.」
- **单位、分母、条件与时区**：80% 为设计所需时间降幅（注 3 给出约 1 个月→约 1 周，约 75%–80%）；对象是每个网络质量目标对应的「distributed AI」模型设计，不是网络运行/故障指标；「已部署全国商用网络」为 KDDI 自述，无第三方核实。发布时间：Tokyo, December 16, 2026（JST；无时刻；北京同日，相差 1 小时不跨日）。
- **状态**：已找到。
- **一句事实**：KDDI 将 AI-Designs-AI 部署到日本全国商用网络，称分布式 AI 模型设计时间缩短 80%（约一月→约一周）。
- **原文限定**：KDDI 自报，无独立验证、无第三方测评；80% 仅是模型设计时间、不能外推到网络质量或运维成本；部署范围为 KDDI 日本商用网络；未来才计划结合 RAN Digital Twin 扩展到自动定义质量标准与基站参数选择。
- **扫描说法勘误**：易写「KDDI 网络优化提速 80%」——原文是「模型设计所需时间减少 80%」（注 3 约一个月→约一周），对象为分布式 AI 模型设计；易写「已通过第三方验证」——文中只有内部独立验证 agent，无外部验证；易写「每个目标都自动设计完成」——未来展望才计划覆盖质量标准定义与基站参数选择。

---

## C7 ElevenLabs 发布 Eleven Dubbing v2.5

- **核查说法**：内部评估 vs Dubbing v2：词错率 -60%、未配音片段 -64%、重复配音 -96%、源语言口音泄漏 -51%；90+ 语言；可直接处理歌曲无需分轨；「据我们所知首个能唱歌的配音模型」（公司限定）；发布伙伴 Vimeo、monday.com、eToro；上线 ElevenCreative/ElevenAPI/ElevenMusic；全部为内部评估非第三方。
- **级**：L1（ElevenLabs 官方博客，内部评估；厂商自报）。
- **来源 URL 与本地存档**：https://elevenlabs.io/blog/eleven-dubbing-v2-5 → `c-eleven-dubbing-v25.html/.txt`（200，439,214 B；JSON-LD `datePublished` 2026-12-15T12:00:00Z，`dateModified` 2026-12-15T15:20:20Z）。
- **原语言逐字摘句**：
  - `c-eleven-dubbing-v25.txt:93`「Today, ElevenLabs is launching Eleven Dubbing v2.5 … It's also, as far as we know, the first dubbing model that can sing.」
  - `:95`「Dubbing v2.5 keeps the speaker recognizable across more than 90 languages. At launch, Vimeo, monday.com, and eToro are using Dubbing v2.5」
  - `:99`「It improves on Eleven Dubbing v2, our previous state-of-the-art model … In our internal evaluations, we found:」
  - `:101`「Word error rate falls by 60%.」；`:103`「Undubbed segments fall by 64. This leaves fewer gaps where speech stays in the source language.」；`:105`「Duplicated voiceover falls by 96%.」；`:107`「Source accent leakage falls by 51%.」
  - `:117`「Eleven Dubbing v2.5 handles music directly. Pass in a full-mix audio or video file, and the model returns a full mix with localized vocals … with no stem separation or vocal isolation required.」
  - `:129`「Vimeo, monday.com and eToro are launch partners for Dubbing v2.5.」
  - `:139`「Eleven Dubbing v2.5 is available today in ElevenCreative, ElevenAPI and ElevenMusic.」
- **单位、分母、条件与时区**：四项降幅均为相对上一代 Eleven Dubbing v2 的「internal evaluations」相对变化（非绝对 WER 数值、无评测集规模/语言数/样本量）；90+ 为支持语言数而非评测语言数；发布时间 2026-12-15 12:00 UTC = 北京 2026-12-15 20:00（修改 15:20 UTC = 23:20 北京）；AIHOT 12/16 00:09 精选（派工单线索）。
- **状态**：已找到。
- **一句事实**：ElevenLabs 发布配音模型 Dubbing v2.5：内部评估称词错率较 v2 降 60%，支持 90+ 语言、可直接处理歌曲。
- **原文限定**：四项数字都是公司自己的内部评估、对照自家 Dubbing v2，无第三方基准、无绝对基线；「首个能唱歌的配音模型」带「as far as we know」；不含权重/价格；发布伙伴 Vimeo、monday.com、eToro 的引语属客户评价。
- **扫描说法勘误**：易写「第三方评测显示词错率降 60%」——原文限定为「In our internal evaluations」相对 Dubbing v2；易把「90+ 语言」当「评测覆盖 90+ 语言」——是支持语言数，评估方法与语种未披露；易删掉「as far as we know」写成「全球首个能唱歌的配音模型」；四项为相对降幅不是绝对错误率。

---

## 去重核对

- 检索 `daily-scan.md`：`Lyria`、`HappyOyster`、`KDDI`、`Dubbing v2.5`、`AI-Designs-AI` 无命中；`Claude Science` 仅见旧期无关表述；`METR` 仅在旧期无关节选中出现。近 3 天「速览已收」表（1212–1214）不含以上 7 题。

## 热度（`c-heat.json`，抓取北京 2026-12-17 00:33:58，HN 搜索窗口自 2026-12-10 00:33:58）

| 主题（HN 查询） | 结果 |
|---|---|
| Lyria 4 | 3 条；主帖 50908817《Lyria 4: Evolving music generation into co-production》124 分、121 评（12-16 02:36 北京）；另有 50909183（4 分）、50910876（2 分） |
| Claude Science | 3 条，仅 50909485《Making Claude Science easier to use and share》2 分、1 评相关，其余 2 条不相关 |
| METR monitorability | 0 条 |
| OpenAI enterprise AI | 1 条（Ask HN 50869595，6 分，不相关） |
| HappyOyster | 0 条 |
| KDDI | 20 条均为模糊匹配的不相关帖（Kodiak/Kodiak AI 等），无 KDDI 相关帖 |
| ElevenLabs dubbing | 0 条 |
| Reddit（6 组查询：Lyria 4、Claude Science、METR monitorability、HappyOyster、KDDI、ElevenLabs dubbing） | 全部失败：old.reddit.com 跳登录页返回 HTML 非 JSON（login/?reason=lor2），已记入 `errors`；未换工具绕过 |

## 未完成 / 缺口

- Gemini API changelog 的 JS 页面直取 blocked（37 个非空白字符），已用官方 `aistudio.google.com/docs/changelog.md` markdown 源补齐（89,187 B，可逐字核 Lyria 4 条目）；`ai.google.dev` 的 `.md` 变体同样 302 到 JS 壳 blocked。
- Alizila 原文 403（Cloudflare 质询），只有阿里云社区转载本地存档＋WebFetch 核到日期与同文；若需 Alizila 本地存档可后补（未绕过质询）。
- 无截图（C 组不要求）。存档单文本均 <1 MB（最大 `c-lyria4-blog.txt` 25,669 B），无超 1 MB 文本；HTML 最大 `c-claude-science.html` 521,599 B。
