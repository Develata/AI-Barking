# c 组取证索引（barking digest，2026-12-11T02:06:03+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| deepmind-blog | ok | `c-deepmind-blog.txt`（26 KB） | https://deepmind.google/blog/alphafold-kinome-mapping-the-internal-wiring-of-the-cell/ |
| hn-50838361 | ok | `c-hn-50838361.txt`（14 KB） | https://news.ycombinator.com/item?id=50838361 |
| antigravity-science | ok | `c-antigravity-science.txt`（13 KB） | https://antigravity.google/use-cases/science/ |
| af-ebi | ok | `c-af-ebi.txt`（12 KB） | https://alphafold.ebi.ac.uk/ |
| preprint | ok | `c-preprint.txt`（243 KB） | https://storage.googleapis.com/deepmind-media/DeepMind.com/Blog/alphafold-kinome-mapping-the-internal-wiring-of-the-cell/Structure-based%20prediction%20of%20kinase%20signalling%20across%20evolution.pdf |
| embl-news | ok | `c-embl-news.txt`（8 KB） | https://www.embl.org/news/science-technology/alphafold-database-to-integrate-kinase-data/ |
| af-ebi-faq | ok | `c-af-ebi-faq.txt`（4 KB） | https://alphafold.ebi.ac.uk/faq |
| af-ebi-download | ok | `c-af-ebi-download.txt`（10 KB） | https://alphafold.ebi.ac.uk/download |
| science-skills-gh | ok | `c-science-skills-gh.txt`（13 KB） | https://github.com/google-deepmind/science-skills |
| media-thedefiant | blocked：HTTP/1.1 403 Forbidden | — | https://thedefiant.io/frontier/ai/deepmind-releases-alphafold-kinome-signaling-predictions |
| media-newmobilelife | ok | `c-media-newmobilelife.txt`（10 KB） | https://www.newmobilelife.com/2026/12/11/alphafold-kinome/ |
| media-mlq | ok | `c-media-mlq.txt`（9 KB） | https://mlq.ai/news/google-deepmind-introduces-alphafold-kinome-to-map-cellular-kinase-signaling-networks/ |
| media-uniteai | ok | `c-media-uniteai.txt`（21 KB） | https://www.unite.ai/alphafold-kinome-predicts-kinase-substrate-links-in-six-species/ |

热度：`docs/2612/1209/sources/c-heat.json`

## 命中

### 「AlphaFold Kinome」（别名：AFK）

- `c-af-ebi-download.txt`（1 处）
  - 78：…4.0 [https://creativecommons.org/licenses/by/4.0/]), except AlphaFold Kinome data, which are available under the Creative Commons Attrib…
- `c-af-ebi.txt`（5 处，列前 3）
  - 92：AlphaFold Kinome annotations - December 2026
  - 94：AlphaFold Database now integrates AlphaFold Kinome annotations from Google DeepMind, providing predictions of …
  - 96：AlphaFold Kinome predictions cover human, mouse, fruit fly, roundworm, buddi…
- `c-deepmind-blog.txt`（26 处，列前 3）
  - 1：AlphaFold Kinome: Mapping the internal wiring of the cell — Google DeepMind
  - 489：AlphaFold Kinome: Mapping the internal wiring of the cell
  - 491：AlphaFold Kinome team
- `c-embl-news.txt`（8 处，列前 3）
  - 21：AlphaFold Kinome bridges 3D structural biology and cell-wide interaction net…
  - 23：…e machinery that copies DNA into RNA in baker’s yeast, with AlphaFold Kinome annotations highlighting sites of phosphorylation (purple s…
  - 25：Google DeepMind and EMBL-EBI are adding AlphaFold Kinome annotations to the AlphaFold Protein Structure Database [ht…
- `c-hn-50838361.txt`（2 处）
  - 1：AlphaFold Kinome: Mapping the internal wiring of the cell | Hacker News
  - 5：[vote?id=50838361&how=up&goto=item%3Fid%3D50838361]AlphaFold Kinome: Mapping the internal wiring of the cell [https://deepmind.…
- `c-media-mlq.txt`（9 处，列前 3）
  - 1：DeepMind's AlphaFold Kinome maps cellular kinase signaling networks | MLQ.ai
  - 28：DeepMind's AlphaFold Kinome maps cellular kinase signaling networks
  - 40：Google DeepMind introduced AlphaFold Kinome on Dec. 10, a molecular biology model built on AlphaFold 3 …
- `c-media-newmobilelife.txt`（3 处）
  - 1：AlphaFold Kinome 發布 DeepMind 免費開放 1.5 億條激酶訊號預測 - 流動日報
  - 61：AlphaFold Kinome 發布 DeepMind 免費開放 1.5 億條激酶訊號預測
  - 65：…phafold-kinome-mapping-the-internal-wiring-of-the-cell/] 發布 AlphaFold Kinome。這個建基於 AlphaFold 3 的分子生物模型，預測激酶如何為目標蛋白質加上磷酸標記，即細胞內把蛋白質開關的機制，…
- `c-media-uniteai.txt`（11 处，列前 3）
  - 1：AlphaFold Kinome Predicts Kinase–Substrate Links in Six Species – Unite.AI
  - 145：AlphaFold Kinome Predicts Kinase–Substrate Links in Six Species
  - 350：AlphaFold Kinome Predicts Kinase–Substrate Links in Six Species
- `c-preprint.txt`（131 处，列前 3）
  - 20：scores. Here we present AlphaFold Kinome (AFK), an AlphaFold 3-derived architecture 3 that predicts …
  - 21：…e-site complementarity and distal selectivity determinants, AFK
  - 23：KSIs. Alongside calibrated interaction probabilities, AFK provides site-level trust scores separating high-confidence

### 「154,683,151」（别名：154.7、150 million、1.5）

- `c-deepmind-blog.txt`（1 处）
  - 504：…L-EBI [https://www.ebi.ac.uk/]), we are releasing more than 150 million kinase signaling predictions across six species — humans an…
- `c-media-newmobilelife.txt`（4 处，列前 3）
  - 1：AlphaFold Kinome 發布 DeepMind 免費開放 1.5 億條激酶訊號預測 - 流動日報
  - 61：AlphaFold Kinome 發布 DeepMind 免費開放 1.5 億條激酶訊號預測
  - 65：…phaFold 3 的分子生物模型，預測激酶如何為目標蛋白質加上磷酸標記，即細胞內把蛋白質開關的機制，同日免費開放超過 1.5 億個激酶訊號預測。
- `c-media-uniteai.txt`（3 处）
  - 363：Key PointsAlphaFold Kinome ranks candidate kinases for 154.7 million kinase–site pairs across six…
  - 366：AlphaFold Kinome ranks candidate kinases for 154.7 million kinase–site pairs across six species.
  - 372：… and threonine sites on proteins, drawing on a new atlas of 154.7 million kinase–site pairs across six species. Released on D…
- `c-preprint.txt`（13 处，列前 3）
  - 444：within the top 5 for 13, with a median rank of 1.5 (Fig. 3g).
  - 618：…mprise nearly 550,000 sites across 1,303 kinases, totalling 154.7 million kinase–site predictions. We
  - 702：… 1.5× 2.5× ≥4.5× −log10 q

### 「MTKR」（别名：ATKR、56.40、47.00%）

- `c-media-mlq.txt`（1 处）
  - 57：AlphaFold Kinome true kinase rank (MTKR) and Acc@10 across site trust score tiers. Source: Google D…
- `c-preprint.txt`（24 处，列前 3）
  - 67：… Median true kinase rank (MTKR) ↓
  - 149：(MTKR; lower is better) across held-out human Ser/Thr sites (n = …
  - 170：the known kinase across sites (median true-kinase rank, MTKR; 1 is best) and by the area under the cumulative rank

### 「ETD@10」（别名：Very High、Very Low、PINK1）

- `c-deepmind-blog.txt`（3 处）
  - 532：…ikely kinases, sorting it into five tiers, from Very Low to Very High. A higher site trust score correlates with a higher confide…
  - 534：…roughly 80% of catalogued human protein sites. In the human Very High trust tier, the true kinase reaches a median rank of 5, app…
  - 536：…ich kinase-target pairs to test in the lab. Importantly, on Very Low trust sites, the trust tier flags predictions for abstentio…
- `c-embl-news.txt`（2 处）
  - 53：…dence score for each substrate across all predicted kinases ETD@10(s).
  - 55：A confidence classification score bucketed into 5 tiers (Very High, High, Medium, Low, Very Low [Abstain]).
- `c-media-mlq.txt`（2 处）
  - 42：…-lab peptide screens, and reaches a median rank of 5 in its Very High trust tier [1] [https://deepmind.google/blog/alphafold-kino…
  - 52：…ver roughly 80% of catalogued human protein sites, with the Very High trust tier reaching a median rank of 5, while Very Low trus…
- `c-preprint.txt`（59 处，列前 3）
  - 255：true discoveries, ETD@10; hereafter ETD), which provides a trust score for each site…
  - 260：…ity (Appendix Fig. 2c,d). For example, the singleton kinase PINK1 targets Ubiquitin
  - 261：at S65, which AFK places in the Very Low ETD tier even though AFK correctly ranks PINK1 first with h…

### 「Schizosaccharomyces pombe」（别名：S. pombe、Ark1、109、Paul Nurse）

- `c-deepmind-blog.txt`（5 处，列前 3）
  - 550：…we used the model to predict signaling in the fission yeast Schizosaccharomyces pombe, an organism that diverged from mammals more than 1 billion…
  - 552：…s, placing the true kinase at a median rank of 4 across all 109 active yeast kinases, with performance approaching ground t…
  - 554：…ww.crick.ac.uk/], who engineered live fission yeast so that Ark1, an essential cell-division kinase, could be rapidly switch…
- `c-embl-news.txt`（1 处）
  - 47：…udding yeast (Saccharomyces cerevisiae), and fission yeast (Schizosaccharomyces pombe).
- `c-media-mlq.txt`（2 处）
  - 44：…s, validated zero-shot in live fission yeast cells with Sir Paul Nurse's lab at the Francis Crick Institute [1] [https://deepmind.…
  - 54：…use data, the model generalized zero-shot to fission yeast (Schizosaccharomyces pombe), ranking true kinases at a median of 4 across 109 active y…
- `c-media-newmobilelife.txt`（1 处）
  - 75：…隊與 Francis Crick Institute 的 Paul Nurse 實驗室合作，改造裂殖酵母令細胞分裂激酶 Ark1 可即時關閉；關閉後數分鐘，新預測的目標蛋白即失去磷酸標記，涉及染色體分離與核內 RNA 處理。
- `c-media-uniteai.txt`（5 处，列前 3）
  - 370：Ark1 perturbation in fission yeast confirmed rapid phosphate los…
  - 388：…ata, the model was tested without fission-yeast examples in Schizosaccharomyces pombe, which diverged from mammals more than one billion years ag…
  - 390：…ctions in living cells. The researchers engineered yeast so Ark1, an essential cell-division kinase, could be rapidly inhibi…
- `c-preprint.txt`（131 处，列前 3）
  - 6：Demis Hassabis1 , Paul Nurse2 & Pushmeet Kohli1,*
  - 406：a median position of 4 out of 109 serine/threonine kinases, compared with 17 for human PSSMs …
  - 414：…humans because of the smaller kinome size in fission yeast (109

### 「tyrosine」（别名：non-catalytic、cyclins、retrospective）

- `c-embl-news.txt`（2 处）
  - 33：…s of phosphosites in the human body: serine, threonine, and tyrosine. The first two account for 98-99% of all phosphorylation ev…
  - 35：…milar, so the same types of kinases can phosphorylate them. Tyrosine phosphosites are rare and require a specific type of kinase…
- `c-media-uniteai.txt`（2 处）
  - 396：…ld Database and other scientific models and databases. In a retrospective analysis, a Gemini agent combined Kinome predictions with p…
  - 400：The release covers serine/threonine kinases only; tyrosine-kinase predictions were neither evaluated nor released. Oth…
- `c-preprint.txt`（9 处，列前 3）
  - 634：…pression of de novo CoA synthesis 43 , this case provides a retrospective illustration where combining the
  - 650：… infer the functions of poorly characterised proteins. In a retrospective test, we
  - 829：…core kinase–substrate complex at inference without explicit non-catalytic regulatory subunits, so recognition

### 「CC BY-NC」（别名：non-commercial、code and model weights、science-skills）

- `c-af-ebi-download.txt`（1 处）
  - 78：…ommons Attribution–NonCommercial 4.0 International license (CC BY-NC 4.0 [https://creativecommons.org/licenses/by-nc/4.0/]). Com…
- `c-af-ebi.txt`（2 处）
  - 98：…ys and model organisms. The dataset is freely available for non-commercial use under a CC-BY-NC licence.
  - 112：…ommons Attribution–NonCommercial 4.0 International license (CC BY-NC 4.0 [https://creativecommons.org/licenses/by-nc/4.0/]). Com…
- `c-deepmind-blog.txt`（1 处）
  - 560：…ing precomputed AlphaFold Kinome predictions at no cost for non-commercial research within the AlphaFold Database [https://alphafold.e…
- `c-media-mlq.txt`（2 处）
  - 44：DeepMind released free non-commercial precomputed predictions in the EMBL-EBI AlphaFold Database …
  - 54：…l/]. DeepMind is releasing precomputed predictions free for non-commercial research via the EMBL-EBI AlphaFold Database across humans,…
- `c-media-uniteai.txt`（2 处）
  - 374：… The Kinome data are free for non-commercial research under CC BY-NC 4.0; commercial use is not permitted under that licence.
  - 400：…ipt undergoes peer review; complete methodological details, code and model weights are planned for final publication.
- `c-preprint.txt`（4 处，列前 3）
  - 2026：https://alphafold.ebi.ac.uk/; CC BY-NC 4.0 for non-commercial use). Upstream phosphorylation catal…
  - 2029：science-skills), the Kinase Library v1.2.0, KolossuS, DARKIN, ESM, MaxQuan…
  - 2076：…atabase outputs are released for non-commercial use under a CC BY-NC 4.0 licence. J.C. and P.N.
- `c-science-skills-gh.txt`（45 处，列前 3）
  - 1：GitHub - google-deepmind/science-skills: GDM Science Skills to speed up agentic scientific workflow…
  - 9：…ogin?return_to=https%3A%2F%2Fgithub.com%2Fgoogle-deepmind%2Fscience-skills]
  - 149：…ogin?return_to=https%3A%2F%2Fgithub.com%2Fgoogle-deepmind%2Fscience-skills]

### 「50838361」（别名：randomImmigrant、on average）

- `c-deepmind-blog.txt`（1 处）
  - 542：…me ranks a known kinase in its top 12 out of 372 candidates on average for tested sites. Lower is better.
- `c-hn-50838361.txt`（44 处，列前 3）
  - 3：… jobs [jobs] | submit [submit]login [login?goto=item%3Fid%3D50838361]
  - 5：[vote?id=50838361&how=up&goto=item%3Fid%3D50838361]AlphaFold Kinome: Mapping …
  - 7：…71 points by acossta [user?id=acossta] 3 hours ago [item?id=50838361] | past [https://hn.algolia.com/?query=AlphaFold%20Kinome%3…
- `c-media-mlq.txt`（2 处）
  - 42：…nases, AlphaFold Kinome ranks the true kinase in the top 12 on average versus top 33 for wet-lab peptide screens, and reaches a me…
  - 52：… Kinome placed a known kinase within its top 12 predictions on average, compared with top 33 for wet-lab peptide screens, cutting …
