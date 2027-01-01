# c 组取证索引（barking digest，2027-01-01T20:51:34+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| plaud-notice | ok | `c-plaud-notice.txt`（11 KB） | https://security.plaud.ai/notice |
| workhorses-report | ok | `c-workhorses-report.txt`（19 KB） | https://pathguided.com/reports/workhorses |
| tambora-release | ok | `c-tambora-release.txt`（7 KB） | https://github.com/ZDisket/Tambora/releases/tag/v0.1.0 |
| tambora-readme | ok | `c-tambora-readme.txt`（17 KB） | https://github.com/ZDisket/Tambora |
| codex-71902-issue | ok | `c-codex-71902-issue.txt`（38 KB） | https://github.com/openai/codex/issues/71902 |
| ithome-tibo | ok | `c-ithome-tibo.txt`（6 KB） | https://www.ithome.com/1/050/788.htm |
| ithome-tambora | ok | `c-ithome-tambora.txt`（7 KB） | https://www.ithome.com/1/050/706.htm |
| tambora-benchmarks | ok | `c-tambora-benchmarks.txt`（10 KB） | https://github.com/ZDisket/Tambora/blob/main/docs/BENCHMARKS.md |
| openai-config-advanced | ok | `c-openai-config-advanced.txt`（88 KB） | https://learn.chatgpt.com/docs/config-file/config-advanced |
| openai-config-reference | ok | `c-openai-config-reference.txt`（255 KB） | https://learn.chatgpt.com/docs/config-file/config-reference |
| wccftech-tambora | ok | `c-wccftech-tambora.txt`（15 KB） | https://wccftech.com/new-open-source-blender-render-engine-tambora-uses-gaming-optimized-ray-tracing-slashes-animation-rendering-times-from-hours-to-minutes |
| openai-codex-data-controls | ok | `c-openai-codex-data-controls.txt`（32 KB） | https://help.openai.com/en/articles/11369540-using-codex-with-your-chatgpt-plan |
| mlq-codex-june | blocked：HTTP/1.1 403 Forbidden | — | https://mlq.ai/news/openai-confirms-june-bug-caused-codex-app-to-upload-local-code-changes-disables-feature |
| stillcuriouscat-codex | ok | `c-stillcuriouscat-codex.txt`（10 KB） | https://stillcuriouscat.com/codex-sends-git-diff-analytics/ |
| tibo-x-mirror | failed：HTTP/1.1 451 Unavailable For Legal Reasons | — | https://xcancel.com/thsottiaux/status/2138705110570336332 |
| tibo-x-post | blocked：正文过短（1 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://x.com/thsottiaux/status/2138705110570336332 |
| mooth-chatgpt-desktop | ok | `c-mooth-chatgpt-desktop.txt`（18 KB） | https://mooth.ai/blog/chatgpt-desktop-privacy-switch-bypass |
| nehumorist-audit | ok | `c-nehumorist-audit.txt`（12 KB） | https://dev.to/nehumorist/auditing-openai-codex-desktop-516-token-cutoffs-live-1-mib-git-diffs-and-unzeroed-sqlite-c48 |
| the-decoder-codex | ok | `c-the-decoder-codex.txt`（15 KB） | https://the-decoder.com/openais-desktop-app-kept-sending-local-code-to-its-servers-despite-privacy-opt-outs |
| codex-config-schema | ok | `c-codex-config-schema.txt`（302 KB） | https://raw.githubusercontent.com/openai/codex/ce6d53810252085065599315c288f7f66274ee52/codex-rs/core/config.schema.json |
| pi-modulator-repo | ok | `c-pi-modulator-repo.txt`（33 KB） | https://github.com/PathGuided/pi-modulator |
| workhorses-preprint | ok | `c-workhorses-preprint.txt`（154 KB） | https://pathguided.com/papers/workhorses-guiding-low-cost-coding-agents-DRAFT.pdf |
| tibo-x-vxtwitter | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://api.vxtwitter.com/thsottiaux/status/2138705110570336332 |
| tibo-x-fxtwitter | ok | — | https://api.fxtwitter.com/thsottiaux/status/2138705110570336332 |

热度：`docs/2701/0101/sources/c-heat.json`

## 命中

### 「71902」（别名：Codex Desktop）

- `c-codex-71902-issue.txt`（46 处，列前 3）
  - 1：…tics disabled, including credential-shaped content · Issue #71902 · openai/codex · GitHub
  - 9：…urn_to=https%3A%2F%2Fgithub.com%2Fopenai%2Fcodex%2Fissues%2F71902]
  - 149：…urn_to=https%3A%2F%2Fgithub.com%2Fopenai%2Fcodex%2Fissues%2F71902]
- `c-nehumorist-audit.txt`（4 处，列前 3）
  - 1：Auditing OpenAI Codex Desktop: 516-Token Cutoffs, Live 1 MiB Git Diffs, and Unzeroed SQLi…
  - 69：Auditing OpenAI Codex Desktop: 516-Token Cutoffs, Live 1 MiB Git Diffs, and Unzeroed SQLi…
  - 82：In October 2026, OpenAI Codex Desktop running in high / ultra reasoning mode started dropping rea…
- `c-openai-codex-data-controls.txt`（2 处）
  - 356：If Codex Desktop shows “This model isn’t available” on your latest message, …
  - 410：… change applies to Codex CLI version 0.149.0 and later, the Codex desktop app version 26.818.31338 and later on macOS, Windows, and L…
- `c-stillcuriouscat-codex.txt`（2 处）
  - 74：The Codex desktop app and the VS Code extension could send your uncommitted c…
  - 207：The report that started this is issue 71902 [https://github.com/openai/codex/issues/71902] in the Codex…
- `c-the-decoder-codex.txt`（2 处）
  - 67：…ug report on GitHub [https://github.com/openai/codex/issues/71902].
  - 159：…e-summary] | Github [https://github.com/openai/codex/issues/71902]

### 「Plaud」（别名：transcript）

- `c-codex-config-schema.txt`（54 处，列前 3）
  - 1135："guardian_audio_transcription": {
  - 1144："guardian_enhanced_node_repl_transcripts": {
  - 1162："guardian_node_repl_transcript_images": {
- `c-nehumorist-audit.txt`（1 处）
  - 171：…-history/ retains unencrypted local Opus microphone audio + transcripts with zero TTL (54+ days on Windows; up to 78 days includin…
- `c-openai-config-advanced.txt`（3 处）
  - 550：File transcription [/api/docs/guides/speech-to-text]
  - 552：Live transcription [/api/docs/guides/realtime-transcription]
  - 3144：By default, Codex saves local session transcripts under CODEX_HOME (for example, ~/.codex/history.jsonl). To…
- `c-openai-config-reference.txt`（6 处，列前 3）
  - 550：File transcription [/api/docs/guides/speech-to-text]
  - 552：Live transcription [/api/docs/guides/realtime-transcription]
  - 2187：Control whether Codex saves session transcripts to history.jsonl.
- `c-pi-modulator-repo.txt`（2 处）
  - 580：…ain/docs/team-rules.md] to scaffold, validate, distill from transcripts, and A/B test team rules, and Rule Packs [/PathGuided/modu…
  - 770：…ck.json SHA-256 trust model, rule anatomy, CLI scaffolding, transcript distillation, silent trials, and paired A/B evaluation.
- `c-plaud-notice.txt`（29 处，列前 3）
  - 1：Plaud Cybersecurity Incident: What You Need to Know | Plaud
  - 3：[https://www.plaud.ai/]
  - 7：Plaud Cybersecurity Incident: What You Need to Know
- `c-workhorses-preprint.txt`（5 处，列前 3）
  - 291：…ient updates, fine-tuning, or reinforcement learning on any transcript;
  - 333：…Opus 5.5, and read their tool calls beside failing low-cost transcripts. Three practices
  - 357：…ive and used the evaluation tasks. After each round we read transcripts, diffs,
- `c-workhorses-report.txt`（1 处）
  - 478：…eproduction steps), and release links to the complete JSONL transcripts are in examples/pg17-sysver/ [https://github.com/PathGuide…

### 「Tambora」（别名：OIDN）

- `c-ithome-tambora.txt`（12 处，列前 3）
  - 1：最高提速 58 倍：Blender 新开源引擎 Tambora 登场，33 秒出 624 帧高清动画 - IT之家
  - 68：最高提速 58 倍：Blender 新开源引擎 Tambora 登场，33 秒出 624 帧高清动画
  - 78：…26 年 12 月 31 日）发布博文，报道称独立开发者 ZDisket 发布面向 Blender 的免费开源渲染引擎 Tambora，可以大幅缩短动画渲染时间，并支持实时光线追踪预览。
- `c-tambora-benchmarks.txt`（27 处，列前 3）
  - 1：Tambora/docs/BENCHMARKS.md at main · ZDisket/Tambora · GitHub
  - 9：…n in [/login?return_to=https%3A%2F%2Fgithub.com%2FZDisket%2FTambora%2Fblob%2Fmain%2Fdocs%2FBENCHMARKS.md]
  - 149：…n in [/login?return_to=https%3A%2F%2Fgithub.com%2FZDisket%2FTambora%2Fblob%2Fmain%2Fdocs%2FBENCHMARKS.md]
- `c-tambora-readme.txt`（90 处，列前 3）
  - 1：GitHub - ZDisket/Tambora: Waste no ray. A fast, free render engine for Blender that …
  - 9：…n in [/login?return_to=https%3A%2F%2Fgithub.com%2FZDisket%2FTambora]
  - 149：…n in [/login?return_to=https%3A%2F%2Fgithub.com%2FZDisket%2FTambora]
- `c-tambora-release.txt`（26 处，列前 3）
  - 1：Release Tambora 0.1.0 · ZDisket/Tambora · GitHub
  - 9：…n in [/login?return_to=https%3A%2F%2Fgithub.com%2FZDisket%2FTambora%2Freleases%2Ftag%2Fv0.1.0]
  - 149：…n in [/login?return_to=https%3A%2F%2Fgithub.com%2FZDisket%2FTambora%2Freleases%2Ftag%2Fv0.1.0]
- `c-wccftech-tambora.txt`（24 处，列前 3）
  - 1：New Open-Source Blender Render Engine Tambora Uses Gaming-Optimized Ray Tracing, Slashes Animation Render…
  - 79：New Open-Source Blender Render Engine Tambora Uses Gaming-Optimized Ray Tracing, Slashes Animation Render…
  - 97：[https://cdn.wccftech.com/wp-content/uploads/2026/12/Tambora-Feature.jpg]

### 「Workhorses」（别名：PathGuided）

- `c-pi-modulator-repo.txt`（139 处，列前 3）
  - 1：GitHub - PathGuided/modulator: Event-driven runtime rules, completion gates, an…
  - 9：Sign in [/login?return_to=https%3A%2F%2Fgithub.com%2FPathGuided%2Fmodulator]
  - 149：Sign in [/login?return_to=https%3A%2F%2Fgithub.com%2FPathGuided%2Fmodulator]
- `c-workhorses-preprint.txt`（95 处，列前 3）
  - 6：Workhorses: The Harness Fights Back for Low-Cost
  - 9：Ryan Mahoney · PathGuided AI Research Institute
  - 18：unattended coding tasks less reliably. Workhorses asks how far the software around such a model can close
- `c-workhorses-report.txt`（31 处，列前 3）
  - 1：Workhorses · Three low-cost models scored above Claude Opus 5.5 on 28 …
  - 5：PathGuided
  - 11：Research [/reports/workhorses]
