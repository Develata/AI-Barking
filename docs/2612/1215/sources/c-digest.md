# c 组取证索引（barking digest，2026-12-17T00:35:18+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| lyria4-blog | ok | `c-lyria4-blog.txt`（26 KB） | https://blog.google/innovation-and-ai/models-and-research/google-deepmind/lyria-4/ |
| openai-enterprise-2027 | ok | `c-openai-enterprise-2027.txt`（16 KB） | https://openai.com/index/enterprise-ai-in-2027/ |
| metr-monitorability | ok | `c-metr-monitorability.txt`（23 KB） | https://metr.org/blog/2026-12-15-monitorability |
| alibaba-happyoyster | ok | `c-alibaba-happyoyster.txt`（8 KB） | https://www.alibabacloud.com/blog/alibaba-unveils-happyoyster-1-5-world-model-and-qwen-audio-3-1-live-voice-model_603892 |
| claude-science | ok | `c-claude-science.txt`（19 KB） | https://claude.com/blog/claude-science-easier-to-use-and-share |
| kddi-ai-designs | ok | `c-kddi-ai-designs.txt`（11 KB） | https://www.kddi-research.jp/english/newsrelease/2026/121601.html |
| eleven-dubbing-v25 | ok | `c-eleven-dubbing-v25.txt`（11 KB） | https://elevenlabs.io/blog/eleven-dubbing-v2-5 |
| gemini-changelog | blocked：正文过短（37 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://ai.google.dev/gemini-api/docs/changelog |
| gemini-changelog-md | ok | — | https://aistudio.google.com/docs/changelog.md |
| gemini-changelog-txt | blocked：正文过短（37 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://ai.google.dev/gemini-api/docs/changelog.md |
| alizila-happyoyster | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.alizila.com/news-roundup-alibaba-unveils-happyoyster-1-5-world-model-and-qwen-audio-3-1-live-voice-model/ |

抓取日志以外的文本：`c-gemini-changelog-md.txt`

热度：`docs/2612/1215/sources/c-heat.json`

## 命中

### 「Lyria」（别名：lyria-4、0.10、C2PA、SynthID）

- `c-gemini-changelog-md.txt`（35 处，列前 3）
  - 35：* **Lyria 4 (`lyria-4`) generally available (GA)**: Released
  - 36：[Lyria 4](/docs/models/lyria-4) (`lyria-4`) on the
  - 37：[paid tier](/docs/billing) (no free tier) at $0.10 per request, including
- `c-lyria4-blog.txt`（42 处，列前 3）
  - 1：Lyria 4: AI music generation and co-production
  - 7：Lyria 4: Evolving music generation into co-production
  - 503：Lyria 4: Evolving music generation into co-production

### 「Claude Science」（别名：96.4、96.33、January 8）

- `c-claude-science.txt`（14 处，列前 3）
  - 1：Making Claude Science easier to use and share | Claude by Anthropic
  - 39：Claude Science [/product/claude-science]
  - 269：Making Claude Science easier to use and share
- `c-gemini-changelog-md.txt`（1 处）
  - 1208：## January 8, 2026 {#01-08-2026}

### 「monitor」（别名：SHUSHCAST、1.64、Opus 5）

- `c-metr-monitorability.txt`（101 处，列前 3）
  - 97：[/monitorability-scores-december-2026.zip]
  - 106：@misc{metr-2026-monitorability,
  - 109：howpublished = {\url{https://metr.org/blog/2026-12-15-monitorability/}},
- `c-openai-enterprise-2027.txt`（2 处）
  - 155：…ng responsibilities. Identify a recurring activity, such as monitoring business performance or tracking competitive development…
  - 161：…ty, limit its access to what it needs, and ensure teams can monitor its activity and intervene when necessary.

### 「frontier」（别名：8.1、4.9、76%、3.5%）

- `c-claude-science.txt`（2 处）
  - 477：Frontier Academy [/programs/frontier-academy]
  - 681：Frontier Academy [/programs/frontier-academy]
- `c-gemini-changelog-md.txt`（3 处）
  - 345：frontier-level intelligence with fast end-to-end task completion acr…
  - 937：sustained frontier performance on agentic and coding tasks.
  - 1224：frontier-class performance that rivals larger models at a fraction o…
- `c-metr-monitorability.txt`（2 处）
  - 123：them, is a key question in assessing risks posed by frontier AI development. One way to study
  - 483：Frontier AI Safety Policies [/fsp]
- `c-openai-enterprise-2027.txt`（28 处，列前 3）
  - 42：Frontier firms preview how enterprise AI will evolve in 2027.
  - 50：Frontier firms offer a glimpse into the future of enterprise AI [#fr…
  - 52：Frontier firms can go further with AI [#frontier-firms-can-go-furthe…

### 「HappyOyster」（别名：Harness、50%、three minutes）

- `c-alibaba-happyoyster.txt`（14 处，列前 3）
  - 1：Alibaba Unveils HappyOyster 1.5 World Model and Qwen-Audio-3.1-Live Voice Model - Aliba…
  - 35：…https%3A%2F%2Fwww.alibabacloud.com%2Fblog%2Falibaba-unveils-happyoyster-1-5-world-model-and-qwen-audio-3-1-live-voice-model_603892%…
  - 38：…https%3A%2F%2Fwww.alibabacloud.com%2Fblog%2Falibaba-unveils-happyoyster-1-5-world-model-and-qwen-audio-3-1-live-voice-model_603892%…

### 「AI-Designs-AI」（别名：Automated Feature Selection、80%）

- `c-kddi-ai-designs.txt`（9 处，列前 3）
  - 1：KDDI Deploys "AI-Designs-AI" Mobile Network Optimization Technology across Its Nationwi…
  - 95：KDDI Deploys "AI-Designs-AI" Mobile Network Optimization Technology across Its Nationwi…
  - 97：KDDI Deploys "AI-Designs-AI" Mobile Network Optimization Technology across Its Nationwi…

### 「Dubbing」（别名：60%、64%、96%、51%）

- `c-eleven-dubbing-v25.txt`（27 处，列前 3）
  - 1：Eleven Dubbing V2.5: Natural Sounding Dubs In 90+ Languages.
  - 52：Learn more [/dubbing-studio]
  - 58：The world's first dubbing model that can sing
