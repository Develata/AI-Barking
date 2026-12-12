# b 组取证索引（barking digest，2026-12-12T23:59:36+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| b-pubpeer-thread | blocked：HTTP/1.1 403 Forbidden | — | https://pubpeer.com/publications/EFB5C468100FD85BE8CC935CC960F7 |
| b-blacklight-home | ok | `b-b-blacklight-home.txt`（1 KB） | https://blacklight.science/ |
| b-elton-blog | ok | `b-b-elton-blog.txt`（38 KB） | https://moreisdifferent.blog/p/detecting-random-number-generator |
| b-rngdetect-repo | ok | `b-b-rngdetect-repo.txt`（29 KB） | https://github.com/The-Metascience-Observatory/metascience-observatory-rng-detector |
| b-blacklight-report | ok | `b-b-blacklight-report.txt`（8 KB） | https://blacklight.science/posts/papers-report-rng-data |
| b-elton-blog-alt | failed：HTTP/1.1 404 Not Found | — | https://moreisdifferent.blog/p/detecting-random-number-generation-in-scientific-papers |
| b-hn-item | ok | `b-b-hn-item.txt`（61 KB） | https://news.ycombinator.com/item?id=50859662 |
| b-blacklight-about | failed：HTTP/1.1 404 Not Found | — | https://blacklight.science/about |
| b-mso-about | failed：HTTP/1.1 404 Not Found | — | https://metascienceobservatory.org/about |
| b-mso-findings | ok | `b-b-mso-findings.txt`（6 KB） | https://metascienceobservatory.org/scaling-forensic-metascience/findings |
| b-neuroskeptic | ok | `b-b-neuroskeptic.txt`（9 KB） | https://neuroskepticbsky.substack.com/p/the-sherlock-holmes-of-science-sleuths |
| b-nature-bme | ok | `b-b-nature-bme.txt`（58 KB） | https://www.nature.com/articles/s41551-026-01666-y |
| b-mso-scaling | ok | `b-b-mso-scaling.txt`（13 KB） | https://metascienceobservatory.org/scaling-forensic-metascience |
| b-mso-rng-project | ok | `b-b-mso-rng-project.txt`（14 KB） | https://metascienceobservatory.org/scaling-forensic-metascience/findings/projects/europepmc-rng |

热度：`docs/2612/1211/sources/b-heat.json`

## 命中

### 「Blacklight」（别名：Derik Kauffman）

- `b-b-blacklight-home.txt`（6 处，列前 3）
  - 1：Blacklight
  - 3：Blacklight
  - 13：…l now, finding them took hours of line-by-line review. With Blacklight, they light up.
- `b-b-blacklight-report.txt`（6 处，列前 3）
  - 1：…dreds of papers report randomly generated numbers as data · Blacklight
  - 3：Blacklight [https://blacklight.science]
  - 224：Blacklight’s mission is to screen the scientific record for errors and…
- `b-b-elton-blog.txt`（3 处）
  - 29：Today Blacklight [https://blacklight.science/], a new research integrity com…
  - 33：Derik Kauffman, the founder of Blacklight, first tipped me off to this method about 6–7 weeks ago, an…
  - 77：Based on the original PubPeer comment, Derik Kauffman from Blacklight [https://blacklight.science/] started screening the vector …
- `b-b-hn-item.txt`（2 处）
  - 853：…e subtle problems in bogus papers, with mixed results. What Blacklight are doing isn't a new idea.
  - 860：There are gazillions of examples like this. Blacklight and other investigators can use as much fancy tech as they …

### 「Dan Elton」（别名：Metascience Observatory、rngdetect）

- `b-b-elton-blog.txt`（11 处，列前 3）
  - 11：The Metascience Observatory’s latest work on the cutting edge of forensic metascience
  - 15：Dan Elton [https://substack.com/@moreisdifferent]
  - 115：[View in Metascience Observatory Explorer [http://explore.metascienceobservatory.org/doi/10.…
- `b-b-mso-findings.txt`（3 处）
  - 1：Findings | Scaling Forensic Metascience | The Metascience Observatory
  - 3：The Metascience Observatory
  - 334：© 2026 The Metascience Observatory. The Metascience Observatory is fiscally sponsored by the M…
- `b-b-mso-rng-project.txt`（3 处）
  - 1：…for RNG-generated data | Scaling Forensic Metascience | The Metascience Observatory
  - 3：The Metascience Observatory
  - 273：© 2026 The Metascience Observatory. The Metascience Observatory is fiscally sponsored by the M…
- `b-b-mso-scaling.txt`（5 处，列前 3）
  - 1：Scaling Forensic Metascience | The Metascience Observatory
  - 3：The Metascience Observatory
  - 9：The Metascience Observatory's [/] research [https://moreisdifferent.blog/p/what-weve-le…
- `b-b-rngdetect-repo.txt`（30 处，列前 3）
  - 1：…tascience-Observatory/metascience-observatory-rng-detector: rngdetect: screen published tables, spreadsheets and figures for valu…
  - 196：rngdetect: screen published tables, spreadsheets and figures for valu…
  - 265：rngdetect [/The-Metascience-Observatory/metascience-observatory-rng-d…

### 「Nature Communications」（别名：0.45%、0.073%）

- `b-b-blacklight-report.txt`（1 处）
  - 214：The journals that appear most often in our list, such as Nature Communications, are the ones that require authors to publish the source da…
- `b-b-elton-blog.txt`（4 处，列前 3）
  - 100：Derik told me his hit rate for Nature Communications papers in the Europe PMC corpus is 0.45%. That is much high…
  - 172：… metabolites [https://doi.org/10.1038/s41467-022-35074-y]”. Nature Communications. 13, 7405, 2022.
  - 285：It is not surprising to see Nature Communications, PLOS ONE, and Scientific Reports on top since they are all…
- `b-b-mso-rng-project.txt`（15 处，列前 3）
  - 23：Deyuan Zou et al. Nature Communications (2021). doi:10.1038/s41467-021-26414-5 · Supplementary file…
  - 33：Sergei Butenko et al. Nature Communications (2024). doi:10.1038/s41467-024-50072-y · Supplementary file…
  - 43：Junyi Chen et al. Nature Communications (2022). doi:10.1038/s41467-022-34277-7 · Supplementary file…

### 「PubPeer」（别名：seed 42、NumPy 42）

- `b-b-blacklight-report.txt`（3 处）
  - 21：This is the pattern of NumPy’s random normal generator with seed 42:
  - 23：The first 15 draws of np.random.randn() with seed 42
  - 27：…enodo.17702665]) are 3.58 + 0.25 * np.random.randn(15) with seed 42.
- `b-b-elton-blog.txt`（11 处，列前 3）
  - 27：An anonymous PubPeer [https://pubpeer.com/publications/EFB5C468100FD85BE8CC935CC…
  - 37：It’s worth pointing out that Derik learned about the PubPeer comment from this Substack post [https://neuroskepticbsky.s…
  - 39：The OG PubPeer comment
- `b-b-hn-item.txt`（1 处）
  - 830：I enjoy how commenters on PubPeer will accuse authors of blatant scientific fraud in comments…
- `b-b-mso-findings.txt`（10 处，列前 3）
  - 10：Findings are sometimes posted on PubPeer under these accounts - Daniel C. Elton [https://pubpeer.com…
  - 36：PubPeer comments
  - 62：…ing papers that are already retracted or have image-related PubPeer comments.
- `b-b-neuroskeptic.txt`（8 处，列前 3）
  - 27：…akes a lot to impress me, but this recent anonymous post on PubPeer [https://pubpeer.com/publications/EFB5C468100FD85BE8CC935CC…
  - 35：…ata in the published paper were randomly generated, but the PubPeer sleuth has worked out exactly how they were generated.
  - 43：Somehow, the PubPeer commenter was able to work out precisely what code was run …
- `b-b-rngdetect-repo.txt`（1 处）
  - 335：The method generalises a PubPeer [https://pubpeer.com] analysis which showed that the "indiv…

### 「419」（别名：500、0.0052%）

- `b-b-blacklight-report.txt`（3 处）
  - 9：In 500 published scientific papers, numbers presented as measured …
  - 11：…common generators produce from common seeds. In each of the 500 presented here, the values are plotted or tabulated as data…
  - 62：1119.423419.4234
- `b-b-elton-blog.txt`（3 处）
  - 29：…arch integrity company, has announced an initial tranche of 500 papers [https://x.com/BlacklightSci/status/2131172367703605…
  - 98：…n access papers downloaded from Europe PMC, I ended up with 419 papers with “top-level” findings (77 from data tables, 237 …
  - 316：…eening than what I did, that means there are potentially 16,500 papers with unreported random number generator usage out th…
- `b-b-hn-item.txt`（1 处）
  - 576：500 papers report randomly generated numbers as data
- `b-b-mso-rng-project.txt`（2 处）
  - 31：…ng-forensic-metascience/findings/papers/10.1038--s41467-024-50072-y]
  - 33：…et al. Nature Communications (2024). doi:10.1038/s41467-024-50072-y · Supplementary files
- `b-b-mso-scaling.txt`（1 处）
  - 113：… set of custom data-interrogation tools I am scanning about 500,000 supplementary data files from Europe PMC for signs of d…
- `b-b-nature-bme.txt`（4 处，列前 3）
  - 83：ORCID: orcid.org/0000-0002-4199-2304 [https://orcid.org/0000-0002-4199-2304]8 [#Aff8],
  - 648：…roceedings.neurips.cc/paper_files/paper/2024/file/9c3828adf1500f5de3c56f6550dfe43c-Paper-Conference.pdf [https://proceeding…
  - 679：…PubMed Central [http://www.ncbi.nlm.nih.gov/pmc/articles/PMC5008686]
