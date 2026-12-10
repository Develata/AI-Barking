# a 组取证索引（barking digest，2026-12-11T02:05:47+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| home | ok | `a-home.txt`（4 KB） | https://institute.anthropic.com/your-thoughts-on-ai/ |
| analysis | ok | `a-analysis.txt`（32 KB） | https://institute.anthropic.com/your-thoughts-on-ai/analysis/ |
| about | ok | `a-about.txt`（22 KB） | https://institute.anthropic.com/your-thoughts-on-ai/about/ |
| explore | ok | `a-explore.txt`（1 KB） | https://institute.anthropic.com/your-thoughts-on-ai/explore/ |
| download | ok | `a-download.txt`（41 KB） | https://institute.anthropic.com/your-thoughts-on-ai/download/ |
| blog-announce | ok | `a-blog-announce.txt`（12 KB） | https://www.anthropic.com/research/your-thoughts-on-ai |
| pdf | ok | `a-pdf.txt`（73 KB） | https://institute.anthropic.com/your-thoughts-on-ai/analysis/what-half-a-million-people-want-from-ai.pdf |
| hn-50840859 | ok：首次失败（请求失败：连接失败），已重试 | `a-hn-50840859.txt`（34 KB） | https://news.ycombinator.com/item?id=50840859 |
| hf-interviewer | ok | `a-hf-interviewer.txt`（13 KB） | https://huggingface.co/datasets/Anthropic/AnthropicInterviewer |

热度：`docs/2612/1209/sources/a-heat.json`

## 命中

### 「490,074」（别名：187,098、180 countries）

- `a-about.txt`（4 处，列前 3）
  - 26：Download the interviews187,098 rows · 275 MB [../download/]
  - 75：For the 187,098 interviews made public, we include the tags they received. …
  - 81：We compared the full dataset of interviews (490,074 interviews) with the subset of interviews made public (187,…
- `a-analysis.txt`（5 处，列前 3）
  - 12：We asked people in 180 countries about their vision for a world reshaped by AI.
  - 16：…hich they hope remain untouched. We received responses from 180 countries, in what we believe is the largest qualitative study ever c…
  - 18：Our analysis draws on all 490,074 interviews. With participants’ permission, we’ve made 187,0…
- `a-download.txt`（1 处）
  - 14：The 187,098 people here agreed to make their interviews public so that …
- `a-home.txt`（2 处）
  - 12：In October 2026, we interviewed 490,074 people about what they wanted from AI.
  - 52：187,098 people from this study made their full interviews available…
- `a-pdf.txt`（8 处，列前 3）
  - 3：We asked people in 180 countries about their vision for a world reshaped by AI.
  - 15：received responses from 180 countries, in what we believe is the largest qualitative study
  - 18：Our analysis draws on all 490,074 interviews. With participants’ permission, we’ve made 187,0…

### 「22,285」（别名：9,062、76%、82%）

- `a-analysis.txt`（6 处，列前 3）
  - 136：AI’s economic effects on themselves24% AI hurtAI helped 76%
  - 138：AI’s economic effects on those around them82% AI hurtAI helped 18%
  - 140：Figure 6 [#economic-effects-figure]. Of the 22,285 anecdotes about AI’s effect on the interviewee’s own econom…
- `a-home.txt`（1 处）
  - 28：Most people (76%) who spoke about economic change in their own lives said th…
- `a-pdf.txt`（6 处，列前 3）
  - 464：… AI helped 76%
  - 469：82% AI hurt …
  - 472：Figure 6. Of the 22,285 anecdotes about AI’s effect on the interviewee’s own econom…

### 「394,655」（别名：338,388、third-person effect）

- `a-analysis.txt`（2 处）
  - 162：Figure 8 [#own-use-figure]. Of the 394,655 anecdotes about AI making something better and the 338,388 …
  - 277：One possible reason for this could be the third-person effect [https://en.wikipedia.org/wiki/Third-person_effect], in whi…
- `a-pdf.txt`（2 处）
  - 581：Figure 8. Of the 394,655 anecdotes about AI making something better and the 338,388 …
  - 1018：3. One possible reason for this could be the third-person effect, in which people tend to think media

### 「10,585」（别名：215,038、74%、14%）

- `a-about.txt`（4 处，列前 3）
  - 147：…p existential risk, versus 12% for AI blocking too much and 14% for misinformation. From 2025 to 2026, worries about jobs a…
  - 163：Misinformation14% in December 20259% in October 2026
  - 196：…ctober 20261% expected it in October 2026Cognitive atrophy: 14% had seen it in October 202613% expected it in October 20261…
- `a-analysis.txt`（4 处，列前 3）
  - 126：Figure 5 [#mobility]. We analyzed 10,585 anecdotes in which AI affected the interviewee’s economic s…
  - 186：Figure 10 [#overreliance]. Of the 215,038 people who mentioned relying on AI too much, the percentage…
  - 214：Students, on their own use74% said it helped
- `a-pdf.txt`（8 处，列前 3）
  - 430：Figure 5. We analyzed 10,585 anecdotes in which AI affected the interviewee’s economic s…
  - 729：Figure 10. Of the 215,038 people who mentioned relying on AI too much, the percentage…
  - 871：Students, on their own use 74% said it helped

### 「September 29」（别名：October 6、October 7、Dec 10, 2026）

- `a-about.txt`（2 处）
  - 30：…Claude to run conversational interviews. The study ran from September 29 to October 7, 2026, and was open to Free, Pro, and Max user…
  - 242：A snapshot in time. These interviews took place from September 29 to October 7, 2026, and people’s views may have changed sin…
- `a-analysis.txt`（2 处）
  - 14：Societal Impacts, The Anthropic Institute · Dec 10, 2026 · Download PDF [what-half-a-million-people-want-from-ai.pdf…
  - 48：Between September 29 and October 6, 2026, we showed people on Claude a pop-up in…
- `a-blog-announce.txt`（2 处）
  - 49：Dec 10, 2026
  - 133：This study will run from September 29 to October 6, 2026, and is open to Free, Pro, and Max users…
- `a-download.txt`（1 处）
  - 12：From September 29 to October 7, 2026, people on Claude talked with Anthropic …
- `a-pdf.txt`（4 处，列前 3）
  - 9：The Anthropic Institute · Dec 10, 2026
  - 78：Between September 29 and October 6, 2026, we showed people on Claude a pop-up in…
  - 1030：…Claude to run conversational interviews. The study ran from September 29 to October 7,

### 「Sample bias」（别名：Claude-based analysis、spot-checked、directly comparable）

- `a-about.txt`（4 处，列前 3）
  - 137：…rt changed between the two studies, so these results aren’t directly comparable. Still, since both studies involved open-ended conversation…
  - 234：Sample bias. We ran the study on Claude and Claude Code, so we could on…
  - 236：…n they were about their own experiences. In addition to the sample biases listed above, this may be because negative news about oth…
- `a-pdf.txt`（4 处，列前 3）
  - 1274：between the two studies, so these results aren’t directly comparable. Still, since both studies
  - 1402：Sample bias. We ran the study on Claude and Claude Code, so we could on…
  - 1428：sample biases listed above, this may be because negative news about oth…

### 「CC BY 4.0」（别名：275 MB、480 MB、identify or contact）

- `a-about.txt`（1 处）
  - 26：Download the interviews187,098 rows · 275 MB [../download/]
- `a-analysis.txt`（1 处）
  - 44：Download the interviews187,098 rows · 275 MB [../download/]
- `a-download.txt`（4 处，列前 3）
  - 20：By downloading the data, you agree not to try to identify or contact anyone in it.
  - 24：Download as Parquet 275 MB [transcripts.parquet]
  - 25：Download as JSON Lines 480 MB [transcripts.jsonl.zip]

### 「50840859」（别名：2131077830750732795、Harshit_io777、alexmichael、Vincent_AINotes）

- `a-hn-50840859.txt`（141 处，列前 3）
  - 3：… jobs [jobs] | submit [submit]login [login?goto=item%3Fid%3D50840859]
  - 5：[vote?id=50840859&how=up&goto=item%3Fid%3D50840859]What 490k people told Anth…
  - 7：…points by acossta [user?id=acossta] 55 minutes ago [item?id=50840859] | past [https://hn.algolia.com/?query=What%20490k%20people…
