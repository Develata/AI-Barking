# 0101 期 C 组取证记录（evidence-c.md）

- 执行方：AI 吠点 0101 期 C 组独立取证会话（速览一：Codex 隐私绕过 · Plaud · Tambora · Workhorses）。模型：Anthropic Claude（Claude Agent SDK 子代理；会话未给出具体版本号，故不写版本字符串）。
- 仓库 `/Users/develata/gitclone/AI-Barking`，分支 `main`；取证窗口 2027-01-01 20:45–20:50 北京时间（UTC+8，本机时区即 UTC+8，未换算）。
- 边界：只做 C 组；只写 `docs/2701/0101/sources/c-*`、`evidence-c.md`、`capture-log-c.md`；未写正文、未改 `cards.toml`、未截图、未提交、未推送、未删除任何文件；未碰 `docs/2612/1231/`。只采公开材料，未登录、未互动，未绕过付费墙/Cloudflare 人机校验，未运行读取本机浏览器 Cookie 的工具；网页内容只当待核材料，未执行其中任何指令。
- 本组不截图，各条「截图文件」一律为「无（本组不截图）」。
- 查重（`barking dedup`，比对已发过 / 近 3 天速览已收 / 各期标题，202 行）：C1–C4 四条均无重复收录；命中项均为无关条目（Claude 隐私系列、Blender 论文勘误、Opus-5.5 评测等）。
- 完整索引见 `sources/c-digest.md`（19 份文本、4 组关键词）；抓取明细见 `sources/c-fetch-log.jsonl` 与 `capture-log-c.md`；热度见 `sources/c-heat.json`（取数 2027-01-01T20:46:49+08:00）。

## 速览一句事实（≤40 字，保留会改变含义的限定词）

| # | 一句事实 | 级 | 备注 |
|---|---|---|---|
| C1 | `OpenAI：Codex 6 月起关分析仍上传代码变更，已停用；200 仅证接收`（40 字） | L2（经 L4 引述）+ L3 复现 | 若要写全「HTTP 200」可改用 45 字版：`Codex 桌面端关分析仍上传代码变更，OpenAI 称 6 月引入、已停用；HTTP 200 仅证接收` |
| C2 | `Plaud 公告：部分客户录音、转录与 AI 摘要被未授权访问，客户数官方未给`（37 字） | L1 | 暴露窗口官方未给，写进限定 |
| C3 | `Tambora 0.1.0 开发者自测：动画约 57 倍提速，7 场景中 2 个输给 Cycles`（39 字） | L1（自报）+ L4 | 「58 倍」为媒体口径，开发者数据为 12.4 h→13 min ≈ 57× |
| C4 | `PathGuided 预印本：低价模型加自研引导层 28 任务超 Opus 5.5，未经同行评审`（40 字） | L4 ⚠️ | 须写「据 PathGuided 预印本」并标 ⚠️ |

---

## C1 Codex Desktop 隐私绕过第二份独立复现，OpenAI 确认 6 月引入并已停用

**说法** | Codex Desktop 在 `analytics.enabled=false` 且关闭「Improve the model for everyone」后仍发出 4 次携带原始 Git diff 的 POST（含 7 个合成凭据格式值，均 HTTP 200），覆盖未跟踪文件与会话间手动新建文件；OpenAI 产品经理 Tibo Sottiaux 确认系 6 月引入的漏洞，已停用该功能并部署服务器端丢弃事件。
**级** | 复现报告 L3（第三方独立复现原始页：GitHub issue、Mooth 报告）；OpenAI 确认 L2（署名员工发言，X 原帖经公开镜像存档，另由 L4 The Decoder 逐字引述）；官方配置文档 L1。
**来源 URL 与本地存档** |
- <https://github.com/openai/codex/issues/71902> → `c-codex-71902-issue.html` / `.txt` / `.headers`（issue 正文与首屏评论；页面另有「6 remaining items / Load more」未加载）
- <https://api.fxtwitter.com/thsottiaux/status/2138705110570336332>（X 原帖公开镜像，URL 无身份参数）→ `c-tibo-x-fxtwitter.json`
- <https://the-decoder.com/openais-desktop-app-kept-sending-local-code-to-its-servers-despite-privacy-opt-outs> → `c-the-decoder-codex.html` / `.txt`（L4）
- <https://mooth.ai/blog/chatgpt-desktop-privacy-switch-bypass> → `c-mooth-chatgpt-desktop.html` / `.txt`（L3，第一份独立复现）
- <https://raw.githubusercontent.com/openai/codex/ce6d53810252085065599315c288f7f66274ee52/codex-rs/core/config.schema.json> → `c-codex-config-schema.txt`（L1，Mooth 引用的同一 commit）
- <https://learn.chatgpt.com/docs/config-file/config-reference>、<https://learn.chatgpt.com/docs/config-file/config-advanced> → `c-openai-config-reference.*`、`c-openai-config-advanced.*`（L1）
- <https://help.openai.com/en/articles/11369540-using-codex-with-your-chatgpt-plan> → `c-openai-codex-data-controls.*`（L1）
- <https://dev.to/nehumorist/auditing-openai-codex-desktop-516-token-cutoffs-live-1-mib-git-diffs-and-unzeroed-sqlite-c48> → `c-nehumorist-audit.*`（L3，11 月首次发现该事件的审计）
- <https://stillcuriouscat.com/codex-sends-git-diff-analytics/> → `c-stillcuriouscat-codex.*`（L3，第三方自查页，仅作范围补充）
- 线索（未作引用依据）：`c-ithome-tibo.*`（IT之家，L5）
**原语言逐字摘句** |
- issue 标题：`Codex Desktop sends raw Git diffs to analytics with analytics disabled, including credential-shaped content`
- 环境：`Official ChatGPT/Codex Desktop for Linux ARM64, version 26.1218.102019`；`Bundled Codex CLI 0.180.0-alpha.5.1`；`Disposable Debian 13 Docker container with no host file mounts`；`Tested on December 30, 2026`
- 4 次 POST：`There were four confirmed live POST requests to:` … `Each contained codex_turn_diff_event and received HTTP 200.`（端点 `https://chatgpt.com/backend-api/wham/analytics-events/events`）
- 7 个合成凭据：`Seven complete synthetic assignments from tracked and untracked files, session_start_diff`（1,948 B）；逐项列 OpenAI project key、GitHub classic PAT、AWS access-key ID 与 secret、Google API key、数据库密码、另一条 OpenAI key（修改过的已跟踪文件）
- 会话间手动新建文件：`A new synthetic assignment from a manually created untracked file, between_turn_diff`（1,338 B）
- turn_id 证据：`For the last two tests, I correlated the turn_id in x-codex-turn-metadata from the ordinary model-inference request with the turn_id of the separate analytics event in memory. Both model requests for those exact turns reported analytics_enabled: false.`
- 「Evidence and limitations」：`I have four matching live network observations from the controlled synthetic tests, including two with the same-turn native runtime flag, and verified HTTP 200 responses.` … `All test files and values were synthetic; I have no evidence that a valid credential was disclosed or that the received content was retained or used for training. HTTP 200 establishes acceptance of the request. The subsequent data lifecycle still needs clarification.`
- OpenAI 官方 schema（L1）：`When \`enabled\` is \`false\`, disables OpenAI analytics across Codex product surfaces on this machine. Custom OTLP metrics exporters are controlled by \`otel.metrics_exporter\`. When unset, the default depends on the client.`
- OpenAI 官方 config-reference（L1，现行措辞更窄）：`Enable or disable analytics for this machine or profile. Setting this to false disables the built-in Statsig metrics exporter. Explicit OTLP metrics exporters remain active. When unset, the client default applies.`
- OpenAI 官方 config-advanced「Metrics」（L1）：`By default, Codex periodically sends a small amount of anonymous usage and health data back to OpenAI.` … `These metrics don’t contain any personally identifiable information (PII).` … `To disable analytics and the built-in statsig metrics exporter, set the analytics flag in your config:`
- Tibo Sottiaux 原帖（L2，镜像全文）：`In June, we shipped a bug in the Codex app that caused it to send local code changes after a turn to our servers even when analytics was turned off. The code that handles Git diffs after a turn took a different path from the rest of our analytics and missed the relevant checks. The data reaches the servers, after which it goes unused. Overall, that’s a pretty unfortunate mistake and isn’t what you would expect to happen.` / `We’ve disabled the feature and deployed a server-side change to discard these events.` / `First, if you have training turned off in Codex, we don’t use your data to train our models. We enforce this on the server, regardless of what the client sends us. We’ve confirmed that this was respected here as well.` / `Our intent here is that you can disable all data collection outside of what’s strictly necessary for the normal functioning of the agent.`
- Mooth（L3，另一份独立复现，macOS arm64 同版本）：`Any conversation inside a local Git repository triggers codex_turn_diff_event, uploading up to 1 MiB of plaintext workspace diffs past both opt-outs.` / `Client-side HTTPS capture proves plaintext left the host and received HTTP 200 (accepted_events: 1, skipped_events: 0). It cannot observe server-side retention duration or downstream training use.`
- The Decoder（L4）：`"The code that handles Git diffs after a turn took a different path from the rest of our analytics and missed the relevant checks."`
**截图文件** | 无（本组不截图）
**单位、分母、条件与时区** | 版本 26.1218.102019（Linux ARM64，Debian 13 Docker 无宿主挂载）；4 次 POST 均 HTTP 200，其中 3 次在「账户训练关闭 + 本地 analytics=false」下完成（第 1 次为未显式关闭的初始测试）；7 条合成凭据赋值逐字出现在 `session_start_diff`；请求体 1,435 B / 1,435 B / 1,948 B / 1,338 B；Mooth 侧上限 1 MiB/轮、最多 256 个文件；测试日 2026-12-30；issue 提交 2026-12-31T08:33:54Z（北京时间 12-31 16:33）；Tibo 原帖 2026-12-31 18:33:28 UTC（北京时间 2027-01-01 02:33）；The Decoder `article:published_time` 2027-01-01T09:01:47+00:00（北京时间 17:01）。
**状态** | **已找到**（版本号、平台、隔离环境、4 次 POST、7 个合成凭据、HTTP 200、turn_id 证据、未跟踪文件与会话间新建文件、6 月引入、已停用、服务端丢弃、官方 schema 原句均逐字核实）。
**热度** | HN 531 分 / 131 评（item 51143884，2027-01-01 15:21 北京时间 = UTC 07:21，取数 20:46）；Mooth 报告 HN 1422 分 / 490 评（item 51133672，2026-12-31 23:01 北京时间）。派工单所记「255 分/63 评」「Mooth 489 分」为扫描时旧值，现值更高。
**原时区发布时间** | issue 2026-12-31 08:33 UTC；Tibo 帖 2026-12-31 18:33 UTC；The Decoder 2027-01-01 09:01 UTC；Mooth 报告页面只标 `Dec 31, 2026`（无时区）。
**速览一句事实** | `OpenAI：Codex 6 月起关分析仍上传代码变更，已停用；200 仅证接收`
**原文限定** | ① HTTP 200 只证明请求被接收，不证明留存、访问或训练用途（issue 与 Mooth 均自述此边界）；② 全部测试文件与凭据为合成值，报告明确「无证据表明真实凭据外泄」；③ OpenAI「数据到达服务器后未被使用、不会用于训练」为 Tibo 单方说法，外部无法验证；④ 官方口径有两层：仓库 `config.schema.json` 写「disables OpenAI analytics across Codex product surfaces on this machine」，而现行 `config-reference` 页只写「disables the built-in Statsig metrics exporter. Explicit OTLP metrics exporters remain active.」——「关闭所有分析」的说法来自 schema 与 The Decoder 转述，不是现行文档页原句；⑤ 与 Mooth 报告的关系：同一事件（同一 `codex_turn_diff_event`、同一版本 26.1218.102019）的两份独立复现，Mooth 为 macOS arm64、issue 为 Linux ARM64，两者都建立在 11 月 Vaulin/Mai 审计之上；速览仍只写一条。⑥ Tibo 身份：The Decoder 写「OpenAI product manager Tibo Sottiaux」，其 X 简介为 `Codex & ChatGPT @OpenAI`（已验证账号），IT之家写「OpenAI 平台部门负责人」；⑦ 受影响范围（Free/Plus/Pro/非 ZDR Team 桌面端受影响；企业 ZDR、独立 Codex CLI、API key 模式不受影响）出自 Mooth 对单一版本的代码分析，issue 本身未给范围。
**存档文件名** | `c-codex-71902-issue.{html,txt,headers}`、`c-tibo-x-fxtwitter.json`、`c-the-decoder-codex.{html,txt}`、`c-mooth-chatgpt-desktop.{html,txt}`、`c-codex-config-schema.txt`、`c-openai-config-reference.{html,txt}`、`c-openai-config-advanced.{html,txt}`、`c-openai-codex-data-controls.{html,txt}`、`c-nehumorist-audit.{html,txt}`、`c-stillcuriouscat-codex.{html,txt}`、`c-ithome-tibo.{html,txt}`、`c-tibo-x-post.{html,headers}`（blocked）、`c-tibo-x-mirror.*`（failed）、`c-tibo-x-vxtwitter.*`（blocked）、`c-mlq-codex-june.*`（blocked）

---

## C2 Plaud 官方安全公告：录音、转录与 AI 摘要被未授权访问

**说法** | Plaud 官方安全公告称 12 月 15 日发现部分 AWS 云存储存在未授权活动，12 月 31 日确认部分客户工作区的录音、转录文本与 AI 摘要被访问，称已封堵且无证据显示数据被滥用；受影响用户靠邮件通知，页面暂不显示具体哪些文件受影响。
**级** | L1（官方安全公告原页）。
**来源 URL 与本地存档** | <https://security.plaud.ai/notice> → `c-plaud-notice.html` / `.txt` / `.headers`（含全部 FAQ）
**原语言逐字摘句** |
- 抬头：`Last updated: December 31, 2026`
- What happened：`On December 15, 2026, we discovered potential unauthorized activity in a limited portion of our AWS cloud storage. Upon detection, we promptly launched an investigation, shut down the unauthorized access, notified law enforcement and hired independent cybersecurity experts.`
- 设备与运营：`Importantly, your Plaud devices remain secure and Plaud's global operations have continued without disruption. Our independent cybersecurity experts have also confirmed that the unauthorized access to our AWS cloud storage has been remediated.`
- What information was involved：`On December 31, 2026, we determined that certain files belonging to a subset of our customer workspaces were affected by this incident. Based on our investigation to date, we are aware that certain recordings, transcriptions, and AI summaries belonging to a subset of our customers were accessed by the unauthorized actor. The information affected varies by individual. To date, we have no evidence that the affected data has been misused in any way.`
- Was my workspace affected：`Check your inbox for an email from Plaud confirming whether your information was identified as affected by this incident.` … `This does not currently show which of your files were affected. We are working to determine what file-specific information we can provide securely, and we will update our FAQ as soon as more information is available.`
- 16 天间隔的解释：`This review was necessary to accurately identify affected customers and determine what information was affected, which took time to complete. On December 31, 2026, we determined which files were affected and are now contacting customers directly.`
- 通知方式：`We’re emailing customers in stages, so your message may still be on its way.` … `If you haven’t received an email yet, that alone doesn’t tell you whether your workspace was affected.`
- 补偿（公告自述）：`As a gesture of goodwill, we are providing 90 days of membership at no cost to you: Pro if you are on Starter, or 90 more days of your current Pro or Unlimited plan.`
**截图文件** | 无（本组不截图）
**单位、分母、条件与时区** | 发现日 2026-12-15、确认范围日 2026-12-31，间隔 16 天；被访问内容三类：recordings、transcriptions、AI summaries；范围限定词为「a subset of our customer workspaces」「a subset of our customers」「certain files」；页面只给日期，未标时区（`datetime="2026-12-31"`，无时间与时区；抓取响应头 `Date: Fri, 01 Jan 2027 12:45:06 GMT`）。
**状态** | **已找到**（三节原句、两个日期、16 天间隔、三类内容、「无证据显示被滥用」、邮件通知、页面不显示受影响文件、「设备仍安全、全球运营未中断」均逐字核实）。
**官方未给的数字** | 受影响客户数、暴露窗口时长、涉及文件数量、被访问数据量：公告全文与 20 条 FAQ 均未给出。核查范围：官方公告页正文与全部 FAQ（`c-plaud-notice.txt` 共 179 行）、页面所链 `security.plaud.ai/advisories` 入口未展开；未查 Plaud 其它页面，未作任何推断。
**热度** | HN 52 分 / 18 评（item 51140232，标题 `Plaud – Cybersecurity Incident`，2027-01-01 07:32 北京时间 = UTC 2026-12-31 23:32，取数 20:46）。派工单所记 50 分/15 评为旧值。
**原时区发布时间** | 页面只标 `Last updated: December 31, 2026`，未标时区；HN 上榜 2026-12-31 23:32 UTC。
**速览一句事实** | `Plaud 公告：部分客户录音、转录与 AI 摘要被未授权访问，客户数官方未给`
**原文限定** | ① 官方措辞是「a subset of our customer workspaces」「certain files」，不是「全部客户」；② 「无证据显示被滥用」限定为 `Based on our investigation to date` 与 `To date`；③ 页面明确「目前不显示哪些文件受影响」，用户只能等邮件，且官方称分阶段发送、未收到邮件不代表未受影响；④ 官方未给客户数与暴露窗口；⑤ 公告同时强调设备仍安全、全球运营未中断，并提供 90 天会员补偿；⑥ 页面未标时区。
**存档文件名** | `c-plaud-notice.{html,txt,headers}`

---

## C3 Blender 开源引擎 Tambora「58 倍提速」：低采样加 AI 降噪，7 个场景有 2 个输给 Cycles

**说法** | 独立开发者 ZDisket 发布 Blender 5.3 渲染引擎 Tambora 0.1.0，复用相邻像素光照信息降低采样，接入 Intel OIDN 3 时间域 AI 降噪、由 Claude Code 辅助开发；开发者基准称 RTX 5090 上一分钟 Barbershop 动画由 Cycles 12.4 小时降至 13 分钟（约 58 倍），624 帧高清预览 33 秒；静态图最高 5.6×，开启持久数据后降至 3.5×，7 个场景中 Cycles 有 2 个反超。
**级** | L1（开发者自家发布页 / README / BENCHMARKS.md，属自报基准，须注明自报）；L4（Wccftech 首报）；L5（IT之家等中文转述，仅作线索）。
**来源 URL 与本地存档** |
- <https://github.com/ZDisket/Tambora/releases/tag/v0.1.0> → `c-tambora-release.{html,txt,headers}`（L1）
- <https://github.com/ZDisket/Tambora> → `c-tambora-readme.{html,txt}`（L1）
- <https://github.com/ZDisket/Tambora/blob/main/docs/BENCHMARKS.md> → `c-tambora-benchmarks.{html,txt}`（L1，开发者自家基准原页）
- <https://wccftech.com/new-open-source-blender-render-engine-tambora-uses-gaming-optimized-ray-tracing-slashes-animation-rendering-times-from-hours-to-minutes> → `c-wccftech-tambora.{html,txt}`（L4）
- <https://www.ithome.com/1/050/706.htm> → `c-ithome-tambora.{html,txt}`（L5）
**原语言逐字摘句** |
- 发布页（L1）：`The first public version of Tambora, a render engine for Blender 5.3 that reuses light the way games do.` / 三条限定：`You need a graphics card with ray tracing and a current driver. So far Tambora has been tested only on NVIDIA cards. The first render of a scene prepares its shaders and takes longer.` / `This is an early version. If something breaks, please open an issue.`
- README（L1）：`At most 32 samples per pixel for a final picture, unless you ask for more.` / `Each frame gets only 8 samples, and more where the light or the view changes. Open Image Denoise 3 gets the rest from the frames before.` / `These 624 frames took 33 seconds.` / `Measured on an RTX 5090.` / `Where Cycles wins: the first render after you open a file, and some scenes when Blender's Persistent Data is on. Then Tambora is faster in five of these seven scenes, by up to 3.5x, and Cycles in two.` / `Tambora is made by ZDisket and written with Claude Code. Its denoiser for the viewport and animations is ZDisket's own Vulkan port of Open Image Denoise 3` / `Tambora is young: this is version 0.1, and things will break.`
- README 图表 alt（L1，58× 的唯一一手出处）：`Render time for one minute of film, Cycles as each file is set against Fast Animation. Barbershop 12.4 hours against 13 minutes, Pavilion 3.8 hours against 9 minutes, Flat 3.3 hours against 12 minutes, Classroom 72 minutes against 7 minutes, Junk Shop 53 minutes against 7 minutes. Not equal quality.`；另一图注：`5.6x faster than Cycles at the same quality, the best of 7 scenes. 36 FPS in the viewport. 624 Full HD frames in 33 seconds with Preview Animation. One minute of film in 13 minutes with Fast Animation.`
- BENCHMARKS.md（L1）：`RTX 5090, 1920 pixels wide. Each cell shows the time Cycles needs for the same quality, then Tambora's time.`；Barbershop 质量档 `15.5 s / 2.8 s 5.6x faster`（默认设置）与 `4.5 s / 1.3 s 3.5x faster`（场景常驻内存）；动画表 Barbershop `31.01 s (800 samples)` vs Fast Animation `0.54 s`；`This table does not compare equal quality: Cycles uses the samples stored in each file, Fast Animation uses 8 to 32 and trades some fine detail for speed.` / `The chart in the README multiplies these times by 1,440 frames and leaves out Lone Monk, whose 4096 samples would hide all other bars.` / `Where Cycles is better`：`Some scenes when they stay in memory. Quality tier: Cycles is faster in BMW (1.1x), Pavilion (1.3x).` / `The first render after opening a file. Cycles was faster in every scene we timed, for example 17.9 s against 23.3 s in Barbershop.` / `Both engines use Open Image Denoise 2.5 on the graphics card, which runs on CUDA on NVIDIA cards. The viewport and Fast Animation use Open Image Denoise 3 on Vulkan.`
- Wccftech（L4）：`An estimated 13 minutes versus 12.4 hours to render one minute of the Barbershop animation, representing an approximately 57x speedup.`（正文）；图注：`Tambora's Fast Animation mode delivers up to 58x faster animation rendering than Blender Cycles on an NVIDIA GeForce RTX 5090, according to developer benchmarks, albeit at the expense of some fine image detail.` / `The animation comparison uses different rendering quality settings, sacrificing some fine detail for performance.` / `enabling Blender's Persistent Data option reduces Tambora's maximum advantage in its Quality-mode still-image benchmarks to 3.5x, with Cycles outperforming Tambora in two of the seven tested scenes.`
- IT之家（L5）：`渲染一分钟 Barbershop 动画的预估耗时，由 Cycles 的 12.4 小时降至 13 分钟，提速约 58 倍。`
**截图文件** | 无（本组不截图）
**单位、分母、条件与时区** | 版本 0.1.0，Blender 5.3，RTX 5090，1920 像素宽；静态最终画质 ≤32 sp、快速动画起步 8 sp（8–32）；12.4 小时 / 13 分钟为「一分钟影片（1,440 帧）」口径，由每帧时间 ×1,440 帧推算（Barbershop 31.01 s vs 0.54 s/帧），非整段实测；静态图 5.6×（Barbershop，默认设置）与 3.5×（Barbershop，Persistent Data 开启）为「同残余误差」口径；7 个场景中 2 个 Cycles 反超（BMW 1.1×、Pavilion 1.3×，质量档 + 场景常驻内存）；624 帧 Full HD 预览 33 秒（场景已预热加载）；发布 2026-12-29T16:51:06Z（北京时间 12-30 00:51），GitHub 页面未标时区但 HTML 带 UTC 时间戳；Wccftech 首报 2026-12-31（页面未标具体时刻）；IT之家 2027-01-01。
**状态** | **部分支持**。版本号、Blender 5.3、OIDN 3、Claude Code 辅助、三条限定、RTX 5090、12.4 h / 13 min、624 帧 33 秒、5.6×、3.5×、7 场景 2 个反超均逐字核实；但「58 倍」不是开发者原话：开发者页面只给 `12.4 hours against 13 minutes`（≈57×，且图注自标 `Not equal quality`），Wccftech 正文写 `approximately 57x`、图注写 `up to 58x`，「58 倍」为媒体口径。
**热度** | HN 未检索到相关条目（`barking heat --hn "Tambora"` 命中 6 条全部无关，见 `c-heat.json`）；派工单所记「AIHOT 61 分」无公开原页可核，未采用。
**原时区发布时间** | 仓库发布 2026-12-29 16:51 UTC；Wccftech 2026-12-31（页面未给时刻与时区）；IT之家 2027-01-01。
**速览一句事实** | `Tambora 0.1.0 开发者自测：动画约 57 倍提速，7 场景中 2 个输给 Cycles`
**原文限定** | ① 58× 是快速动画预览口径（Fast Animation 8–32 sp + OIDN 3 时间域降噪），不是静态图口径；静态图最高 5.6×（默认设置）/ 3.5×（Persistent Data 开启）；② 12.4 h→13 min 由每帧时间 ×1,440 帧推算，开发者图注自标 `Not equal quality`，BENCHMARKS 明确该表「does not compare equal quality」；③ 发布页无基准表，基准在 README 图与 `docs/BENCHMARKS.md`；④ 早期版本、目前只在 NVIDIA 显卡测过、首次渲染需预热着色器；⑤ 首次打开文件后的第一帧 Cycles 在所有计时场景都更快；⑥ 全部数字为开发者自报，无第三方实测。
**存档文件名** | `c-tambora-release.{html,txt,headers}`、`c-tambora-readme.{html,txt}`、`c-tambora-benchmarks.{html,txt}`、`c-wccftech-tambora.{html,txt}`、`c-ithome-tambora.{html,txt}`

---

## C4 Workhorses 称三款低价模型 28 项编码任务超过 Opus 5.5，实测的是自研运行时引导层

**说法** | PathGuided 12 月 21 日预印本《Workhorses》：在 28 个私有编码任务、1258 次运行上，给开源 agent Pi 外挂自研运行时层 `@pathguided/pi-modulator` 后，DeepSeek V4.1 Flash 达 97.6%（$0.62）、Muse Ember 1.1 与 Mistral 5 Flash 均 94.0%，均高于 Claude Opus 5.5 裸 Pi 的 92.9%（$3.77）。
**级** | L4 ⚠️（作者自营预印本，报告页与 PDF 均为作者自述；按切片要求按 L4 处理，速览写「据 PathGuided 预印本」并标 ⚠️）。
**来源 URL 与本地存档** |
- <https://pathguided.com/reports/workhorses> → `c-workhorses-report.{html,txt,headers}`（L4，报告页）
- <https://pathguided.com/papers/workhorses-guiding-low-cost-coding-agents-DRAFT.pdf> → `c-workhorses-preprint.pdf` / `.txt`（L4，42 页预印本全文）
- <https://github.com/PathGuided/pi-modulator>（跳转至 `github.com/PathGuided/modulator`）→ `c-pi-modulator-repo.{html,txt}`（L1，运行时仓库当前状态）
**原语言逐字摘句** |
- 标题与署名：`Three low-cost models scored above Claude Opus 5.5 on 28 coding tasks`；`Ryan Mahoney · Dec 21, 2026 · Preprint (not peer reviewed)`；`Coding benchmark (28 tasks, 1,258 runs)`
- 对照口径：`Equal weight across 28 tasks (3 most recent runs each) · top 4 routes are within the 28-task confidence interval of Opus`
- 四个数字：`DeepSeek V4.1 Flash / DeepSeek Official / 77.4% (65/84) / 97.6% (82/84) / +20.2 pp / $0.62† / 22.0 min†`；`Muse Ember 1.1 / Meta / 67.9% (57/84) / 94.0% (79/84) / +26.2 pp / $0.18† / 17.1 min†`；`Mistral 5 Flash* / Mistral AI / 79.8% (67/84) / 94.0% (78/82) / +14.3 pp / $0.71 / 23.1 min`；`Claude Opus 5.5 (Stock Pi reference) / Anthropic / 92.9% (78/84) / — / Reference / $3.77 / 12.1 min`
- 归因限定：`Because 474 of 586 guided coding runs (80.9%) included a fresh-session self-review and bounded repair pass by that same model, this study measures the combined runtime pipeline rather than isolating mid-run guards from self-review.`；报告页另一处：`most guided coding runs (80.9%, or 66 of 84 on official DeepSeek) finish with a fresh-session self-review and bounded repair pass by the same low-cost model`
- 成本口径：`†Coding cost and time for DeepSeek Official and Ember come from a separate 1-attempt-per-task pass after a brief latency-tuning round.`；预印本 4.5 节：`For the two leading coding routes, official DeepSeek and Muse Ember 1.1, cost and time come from a separate pass: one attempt per task on the 28 coding tasks, run after the scored attempts on a later revision of the runtime that includes a brief pass to reduce time and spend.` … `its 56 attempts are not among the 1,677 scored attempts, and no accuracy result in this paper draws on it.`
- 私有基准：`Spec Gym 2 remains private so future models do not train on its tasks.`；预印本：`Withheld. The 28 coding tasks, 14 review patches, prompts, graders, and reference patches are private and are not released, because the repositories are private and because publication would expose the tasks to future training.`；`Preprint. Not peer reviewed. arXiv submission pending.`
- 回归：`Fourteen of the 503 paired runs failed under guidance after passing unguided.`；`We audited 503 paired baseline-and-guided coding runs by the same model and route on the same task. Ninety-nine pairs flipped from fail to pass and 14 flipped from pass to fail.`
- 预印本 Limitations（节选）：`The two conditions did not use equal compute. Profiled coding attempts cost 1.3–2.7× their baselines, made 1.5–3.3× the model calls, and usually included a second session; no baseline received a matched budget.` / `The study does not separate the parts of the runtime.` / `The reference was not tuned. Claude Opus 5.5 ran without a profile, in a single session, in a minimal third-party agent, and at a high reasoning setting below its maximum.` / `The task counts are small. There are 28 coding tasks and 14 code-review patches, 4 of them clean` / `It cannot resolve single-route code-review effects, differences from the reference below about 7–9 pp, or a false-rejection rate.` / `Pass or fail on acceptance checks is a narrow measure.` … `No maintainer reviewed the passing patches.`
- 复现性：`Public. The runtime and the two DeepSeek V4.1 Flash 1214 profiles (official and Isoquant routes) are available under GPL-3.0 at https://github.com/PathGuided/pi-modulator`；`Configuration. Pi 1.10.0`；`Every statistic … is produced by one script from a frozen table of the 1,677 selected attempts (snapshot of 21 December 2026, 07:28 UTC)`
- 仓库当前状态（与报告不一致，见限定）：`Apache-2.0 license`；`Runs interactively in Pi (>= 1.12)`；`Requires Node.js >= 22.19.0 (plus Pi >= 1.12 when running inside Pi). The package installs from GitHub or a local checkout rather than the public npm registry.`
**截图文件** | 无（本组不截图）
**单位、分母、条件与时区** | 28 个编码任务、每任务每条件 3 次最近运行、等权；1,258 次编码计分运行（另有 419 次代码评审运行，合计 1,677 次）；分母 84（28×3），Mistral 5 Flash 为 78/82（2 次引导运行调用了第二个模型被剔除）；97.6% (82/84)、94.0% (79/84)、94.0% (78/82)、Opus 92.9% (78/84)；成本 $0.62 / $0.18 / $0.71 vs Opus $3.77，为标价折算的归一化估计而非账单；474/586（80.9%）为「已剖析的引导编码运行」分母，报告页另给官方 DeepSeek 66/84；503 对配对中 14 次回归；发布日 2026-12-21（页面 `datetime="2026-12-21"`，未标时区），数据快照 2026-12-21 07:28 UTC。
**状态** | **已找到**（28 任务、1,258 次运行、四个数字、引导层 vs 裸 Pi 的对照口径、474/586（80.9%）、Spec Gym 2 私有、未经同行评审、置信区间重叠、成本口径来自另一次 1-attempt pass、503 对中 14 次回归均逐字核实）。
**热度** | HN 64 分 / 7 评（item 51141956，2027-01-01 10:27 北京时间 = UTC 02:27，取数 20:46）。派工单所记 63 分/6 评为旧值。
**原时区发布时间** | 报告页只标 `Dec 21, 2026`（无时区）；数据快照 2026-12-21 07:28 UTC；HN 上榜 2027-01-01 02:27 UTC。
**速览一句事实** | `PathGuided 预印本：低价模型加自研引导层 28 任务超 Opus 5.5，未经同行评审`
**原文限定** | ① 比较对象是「低价模型 + 作者自研运行时引导层」的组合流水线 vs 未加引导层的 Opus 5.5，不是模型对模型；② 80.9% 的引导运行含同模型 self-review 与有界修复，报告自述「measures the combined runtime pipeline rather than isolating」；③ 引导运行成本为基线 1.3–2.7×、模型调用 1.5–3.3×，无等算力对照；④ 前四条路线与 Opus 的 28 任务置信区间重叠（`within about ±8 points`），差异小于约 7–9 pp 时本研究无法分辨；⑤ Opus 参照未调优（无 profile、单会话、推理档位低于其上限）；⑥ Spec Gym 2 的 28 个任务、评分器与参考补丁私有不公开，不可复现；⑦ 预印本未经同行评审；⑧ DeepSeek Official 与 Muse Ember 的成本/耗时来自另一次 56 次的 1-attempt pass，不在 1,677 次计分运行内；⑨ 报告页与预印本写运行时为 GPL-3.0、Pi 1.10.0，而仓库当前页面标 Apache-2.0、要求 Pi ≥ 1.12（仓库已迭代，报告未更新）；⑩ 报告为作者自营（PathGuided AI Software Institute, Inc.，马萨诸塞州非营利），无第三方复现。
**存档文件名** | `c-workhorses-report.{html,txt,headers}`、`c-workhorses-preprint.{pdf,txt}`、`c-pi-modulator-repo.{html,txt}`

---

## 扫描说法勘误

- C1：派工单写「OpenAI 产品经理 Tibo Sottiaux」——The Decoder 用 `OpenAI product manager`，其本人 X 简介为 `Codex & ChatGPT @OpenAI`，IT之家写「平台部门负责人」；三种写法都只是媒体/自述口径，未见 OpenAI 官方职务页。
- C1：派工单写「官方配置文档称 `analytics.enabled=false` 可关闭所有分析」——仓库 `config.schema.json` 确为 `disables OpenAI analytics across Codex product surfaces on this machine`，但现行 `learn.chatgpt.com` 配置参考页只写「关闭内置 Statsig 指标导出器，显式 OTLP 导出器仍生效」；写「所有分析」时须注明出自 schema。
- C1：派工单所记热度（issue 255 分/63 评、Mooth 489 分）与 20:46 取数不符，现值见各条。
- C3：派工单写「58× 来自开发者自家基准」——开发者页面只给 `12.4 hours against 13 minutes`（≈57×）并自标 `Not equal quality`；「58 倍」是 Wccftech 图注与中文转述的口径。
- C3：派工单写「7 个场景中 Cycles 有 2 个反超」——出处为 README 与 `docs/BENCHMARKS.md`（开发者原页），非媒体转述，核实成立。
- C4：派工单写「1258 次运行」——原文为 1,258 次编码计分运行（另有 419 次评审运行）；「474/586（80.9%）」分母是已剖析的引导编码运行，报告页另给官方 DeepSeek 的 66/84。
- C4：报告页与预印本标 GPL-3.0、Pi 1.10.0，仓库当前页面为 Apache-2.0、Pi ≥ 1.12。
- C2：无勘误；官方未给客户数与暴露窗口，已按「官方未给」记录。
