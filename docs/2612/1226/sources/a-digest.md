# a 组取证索引（barking digest，2026-12-28T00:26:57+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| gh-readme-main | ok | `a-gh-readme-main.txt`（5 KB） | https://raw.githubusercontent.com/openai/math/main/README.md |
| gh-api-repo | ok | — | https://api.github.com/repos/openai/math |
| gh-history-main | ok | `a-gh-history-main.txt`（17 KB） | https://raw.githubusercontent.com/openai/math/main/history.md |
| gh-api-commits | ok | — | https://api.github.com/repos/openai/math/commits?per_page=30 |
| gh-repo-page | ok | `a-gh-repo-page.txt`（13 KB） | https://github.com/openai/math |
| gh-api-contents | ok | — | https://api.github.com/repos/openai/math/contents/ |
| gh-history-blob | ok | `a-gh-history-blob.txt`（24 KB） | https://github.com/openai/math/blob/main/history.md |
| gh-api-branches | ok | — | https://api.github.com/repos/openai/math/branches |
| gh-api-pulls | ok | — | https://api.github.com/repos/openai/math/pulls?state=all&sort=updated&direction=desc&per_page=30 |
| clay-millennium | ok | `a-clay-millennium.txt`（11 KB） | https://www.claymath.org/millennium-problems/ |
| clay-bsd | ok | `a-clay-bsd.txt`（10 KB） | https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/ |
| clay-rules | ok | `a-clay-rules.txt`（7 KB） | https://www.claymath.org/millennium-problems/rules/ |
| clay-rules-pdf | ok | `a-clay-rules-pdf.txt`（19 KB） | https://www.claymath.org/wp-content/uploads/2022/03/millennium_prize_rules_0.pdf |
| clay-birchswin-pdf | ok | `a-clay-birchswin-pdf.txt`（16 KB） | https://www.claymath.org/wp-content/uploads/2022/05/birchswin.pdf |
| gh-strongbsd-readme | ok | `a-gh-strongbsd-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/The-strong-Birch-and-Swinnerton-Dyer-conjecture-for-elliptic-curves-over-Q-December-25-2026/README.md |
| gh-pr11-reviews | ok | — | https://api.github.com/repos/openai/math/pulls/11/reviews |
| gh-arthol-readme | ok | `a-gh-arthol-readme.txt`（2 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/Artin-holomorphy-and-positive-interpolation-December-25-2026/README.md |
| gh-bsd387-readme | ok | `a-gh-bsd387-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/The-Birch-and-Swinnerton-Dyer-conjecture-for-abelian-varieties-over-number-fields-December-25-2026/README.md |
| gh-pr11-api | ok | — | https://api.github.com/repos/openai/math/pulls/11 |
| gh-synth1-readme | ok | `a-gh-synth1-readme.txt`（2 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/Synthetic-arithmetic-cohomology-I-Construction-and-Riemann-Roch-December-25-2026/README.md |
| gh-pr11-comments | ok | — | https://api.github.com/repos/openai/math/issues/11/comments |
| gh-synth2-readme | ok | `a-gh-synth2-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/Synthetic-arithmetic-cohomology-II-Comparison-to-Galois-cohomology-December-25-2026/README.md |
| gh-synth3-readme | ok | `a-gh-synth3-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/Synthetic-arithmetic-cohomology-III-Periods-heights-and-regulators-December-25-2026/README.md |
| gh-pr11 | ok | `a-gh-pr11.txt`（13 KB） | https://github.com/openai/math/pull/11 |
| gh-commit-merge | ok | — | https://api.github.com/repos/openai/math/commits/0364b3e06d |
| gh-synth4-readme | ok | `a-gh-synth4-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/Synthetic-arithmetic-cohomology-IV-L-functions-of-abelian-varieties-December-25-2026/README.md |
| gh-artintwist-readme | ok | `a-gh-artintwist-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/Artin-twists-and-the-equivariant-Birch-and-Swinnerton-Dyer-conjecture-December-25-2026/README.md |
| gh-commit-1225 | ok | — | https://api.github.com/repos/openai/math/commits/5fb5af031f |
| gh-formalization-yaml | ok | `a-gh-formalization-yaml.txt`（110 KB） | https://raw.githubusercontent.com/openai/math/main/lean/formalization.yaml |
| gh-api-preprint387 | ok | — | https://api.github.com/repos/openai/math/contents/preprints/The-Birch-and-Swinnerton-Dyer-conjecture-for-abelian-varieties-over-number-fields-December-25-2026 |
| gh-lean-387-doc | ok | `a-gh-lean-387-doc.txt`（6 KB） | https://raw.githubusercontent.com/openai/math/main/lean/docs/387.md |
| gh-lean-readme | ok | `a-gh-lean-readme.txt`（1 KB） | https://raw.githubusercontent.com/openai/math/main/lean/README.md |
| gh-cf-numberfieldbsd-lean | ok | `a-gh-cf-numberfieldbsd-lean.txt`（22 KB） | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/NumberFieldBSD.lean |
| gh-api-lean-docs | ok | — | https://api.github.com/repos/openai/math/contents/lean/docs |
| gh-cf-strongbsd-lean | ok | `a-gh-cf-strongbsd-lean.txt`（8 KB） | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/StrongBSD.lean |
| gh-av-bsd-lean | ok | `a-gh-av-bsd-lean.txt`（2 KB） | https://raw.githubusercontent.com/openai/math/main/lean/OAI/AlgebraicGeometry/AbelianVariety/BirchSwinnertonDyer.lean |
| gh-ec-minimaleq-lean | ok | `a-gh-ec-minimaleq-lean.txt`（7 KB） | https://raw.githubusercontent.com/openai/math/main/lean/OAI/NumberTheory/EllipticCurve/BSD/MinimalEquation.lean |
| gh-weakbsd-lean | ok | `a-gh-weakbsd-lean.txt`（4 KB） | https://raw.githubusercontent.com/openai/math/main/lean/OAI/NumberTheory/BSD/WeakBSD.lean |
| gh-readme-prev | ok | `a-gh-readme-prev.txt`（5 KB） | https://raw.githubusercontent.com/openai/math/25d68c071b4859f800ddbe07a3d51f37830104d2/README.md |
| gh-pr11-files | ok | — | https://api.github.com/repos/openai/math/pulls/11/files?per_page=100 |
| gh-contents-md | ok | `a-gh-contents-md.txt`（669 KB） | https://raw.githubusercontent.com/openai/math/main/CONTENTS.md |
| gh-cf-numberfieldbsd-json | ok | `a-gh-cf-numberfieldbsd-json.txt`（1 KB） | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/NumberFieldBSD.json |
| gh-cf-strongbsd-json | ok | `a-gh-cf-strongbsd-json.txt`（1 KB） | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/StrongBSD.json |
| gh-cf-fcstrongbsd-json | ok | `a-gh-cf-fcstrongbsd-json.txt`（1 KB） | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/FCStrongBSD.json |
| gh-cf-readme | ok | `a-gh-cf-readme.txt`（1 KB） | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/README.md |
| gh-lean-386-doc | ok | `a-gh-lean-386-doc.txt`（4 KB） | https://raw.githubusercontent.com/openai/math/main/lean/docs/386.md |
| gh-fin-readme | ok | `a-gh-fin-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-2026/README.md |
| fx-danintheory | ok | — | https://api.fxtwitter.com/danintheory/status/2137083755848438014 |
| hn-51072320 | ok | `a-hn-51072320.txt`（7 KB） | https://news.ycombinator.com/item?id=51072320 |
| hn-51071424 | ok | `a-hn-51071424.txt`（4 KB） | https://news.ycombinator.com/item?id=51071424 |
| mit-sutherland-bsd | ok | `a-mit-sutherland-bsd.txt`（53 KB） | https://math.mit.edu/~drew/openai-bsd/ |
| clay-news | ok | `a-clay-news.txt`（12 KB） | https://www.claymath.org/news/ |
| hn-51072974 | ok | `a-hn-51072974.txt`（3 KB） | https://news.ycombinator.com/item?id=51072974 |
| hn-51074363 | ok | `a-hn-51074363.txt`（2 KB） | https://news.ycombinator.com/item?id=51074363 |
| isitsolved-bsd | ok | `a-isitsolved-bsd.txt`（22 KB） | https://isitsolved.com/birch-swinnerton-dyer |
| clay-bsd-html | ok | `a-clay-bsd-html.txt`（10 KB） | https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/ |
| gh-api-github-dir | ok | — | https://api.github.com/repos/openai/math/contents/.github |
| gh-api-checkruns | ok | — | https://api.github.com/repos/openai/math/commits/0364b3e06d/check-runs |
| hn-50972208 | ok | `a-hn-50972208.txt`（166 KB） | https://news.ycombinator.com/item?id=50972208 |
| cn-sina-2026keji | ok | `a-cn-sina-2026keji.txt`（25 KB） | https://k.sina.cn/article_2748597475_a3d444e302701q2k5.html?from=science |
| cn-youth-early | ok：按 GBK 解码 | `a-cn-youth-early.txt`（11 KB） | https://news.youth.cn/jsxw/202612/t20261225_17032284.htm |
| cn-ce-2026keji | ok | `a-cn-ce-2026keji.txt`（24 KB） | http://wap.ce.cn/xwzx/kj/202612/t20261225_3341864.shtml |
| cn-zqb-434632 | ok | `a-cn-zqb-434632.txt`（11 KB） | http://zqb.cyol.com/pc/content/202612/25/content_434632.html |
| gh-paper387-pdf | ok | `a-gh-paper387-pdf.txt`（394 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/The-Birch-and-Swinnerton-Dyer-conjecture-for-abelian-varieties-over-number-fields-December-25-2026/paper.pdf |
| cn-finance-sina-2026keji | ok | `a-cn-finance-sina-2026keji.txt`（25 KB） | https://finance.sina.cn/2026-12-25/detail-inkfhyfr6669669.d.html |
| cn-cas-2026keji | ok | `a-cn-cas-2026keji.txt`（67 KB） | https://www.cas.cn/cm/202612/t20261225_5127373.shtml |
| gh-api-workflows | ok | — | https://api.github.com/repos/openai/math/contents/.github/workflows |
| gh-api-readme-commits | ok | — | https://api.github.com/repos/openai/math/commits?path=README.md&per_page=5 |
| fx-danintheory-2 | ok | — | https://api.fxtwitter.com/status/2137083755848438014 |
| isitsolved-bsd-work | ok | `a-isitsolved-bsd-work.txt`（15 KB） | https://isitsolved.com/claims/5851 |
| cn-sina-it-1227 | ok | `a-cn-sina-it-1227.txt`（11 KB） | https://finance.sina.com.cn/tech/digi/2026-12-27/doc-inkfqynv4995028.shtml |
| aihot-home | failed：首次失败（请求失败：连接失败），已重试；未取得响应：请求失败：连接失败（已重试 1 次） | — | https://aihot.virxact.com/ |
| ithome-1227 | ok | `a-ithome-1227.txt`（7 KB） | https://www.ithome.com/html/it/1048260.htm |
| fx-gdb-status | ok | — | https://api.fxtwitter.com/gdb/status/2137109245749575957 |
| fx-gdb-profile | failed：HTTP/1.1 404 Not Found | — | https://api.fxtwitter.com/gdb |
| wb-clay-bsd-1226 | ok | `a-wb-clay-bsd-1226.txt`（10 KB） | https://web.archive.org/web/20261226172552id_/https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/ |
| wb-clay-bsd-1221 | ok | `a-wb-clay-bsd-1221.txt`（10 KB） | https://web.archive.org/web/20261221151419id_/https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/ |
| wb-clay-mill-1220 | ok | `a-wb-clay-mill-1220.txt`（11 KB） | https://web.archive.org/web/20261220163613id_/https://www.claymath.org/millennium-problems/ |
| wb-clay-mill-1227 | ok | `a-wb-clay-mill-1227.txt`（11 KB） | https://web.archive.org/web/20261227093454id_/https://www.claymath.org/millennium-problems/ |

热度：`docs/2612/1226/sources/a-heat.json`

## 命中

### 「Birch」（别名：Swinnerton、BSD、伯奇）

- `a-clay-birchswin-pdf.txt`（10 处，列前 3）
  - 1：THE BIRCH AND SWINNERTON-DYER CONJECTURE
  - 58：Conjecture (Birch and Swinnerton-Dyer). The Taylor expansion of L(C, s) at
  - 96：THE BIRCH AND SWINNERTON-DYER CONJECTURE …
- `a-clay-bsd-html.txt`（21 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
  - 101：… Problems [https://www.claymath.org/millennium-problems/] — Birch and Swinnerton-Dyer Conjecture
- `a-clay-bsd.txt`（21 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
  - 101：… Problems [https://www.claymath.org/millennium-problems/] — Birch and Swinnerton-Dyer Conjecture
- `a-clay-millennium.txt`（3 处）
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
  - 127：Birch and Swinnerton-Dyer Conjecture
  - 131：[https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/]
- `a-clay-news.txt`（1 处）
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
- `a-clay-rules.txt`（1 处）
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
- `a-cn-cas-2026keji.txt`（2 处）
  - 624：…2篇数学手稿，覆盖对各类数学命题的证明与证伪研究。12月19日，OpenAI又发布论文称证明了伯奇和斯维纳顿-戴尔猜想（BSD猜想），这一猜想一度被视为数学界的“千禧年难题”之一。
  - 728：…2篇数学手稿，覆盖对各类数学命题的证明与证伪研究。12月19日，OpenAI又发布论文称证明了伯奇和斯维纳顿-戴尔猜想（BSD猜想），这一猜想一度被视为数学界的“千禧年难题”之一。然而高效并非都被拥抱。《科学》杂志同时审慎指出，AI生成的数学成果…
- `a-cn-ce-2026keji.txt`（1 处）
  - 75：…2篇数学手稿，覆盖对各类数学命题的证明与证伪研究。12月19日，OpenAI又发布论文称证明了伯奇和斯维纳顿-戴尔猜想(BSD猜想)，这一猜想一度被视为数学界的“千禧年难题”之一。
- `a-cn-finance-sina-2026keji.txt`（1 处）
  - 91：…2篇数学手稿，覆盖对各类数学命题的证明与证伪研究。12月19日，OpenAI又发布论文称证明了伯奇和斯维纳顿-戴尔猜想（BSD猜想），这一猜想一度被视为数学界的“千禧年难题”之一。
- `a-cn-sina-2026keji.txt`（1 处）
  - 88：…2篇数学手稿，覆盖对各类数学命题的证明与证伪研究。12月19日，OpenAI又发布论文称证明了伯奇和斯维纳顿-戴尔猜想（BSD猜想），这一猜想一度被视为数学界的“千禧年难题”之一。
- `a-cn-sina-it-1227.txt`（9 处，列前 3）
  - 1：再攻数论核心难题：OpenAI 宣称证明强 BSD 猜想，距发布弱形式证明仅隔 6 天_新浪科技_新浪网
  - 65：再攻数论核心难题：OpenAI 宣称证明强 BSD 猜想，距发布弱形式证明仅隔 6 天
  - 67：再攻数论核心难题：OpenAI 宣称证明强 BSD 猜想，距发布弱形式证明仅隔 6 天
- `a-gh-arthol-readme.txt`（1 处）
  - 3：OpenAI · December 25, 2026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
- `a-gh-artintwist-readme.txt`（8 处，列前 3）
  - 1：# [Artin twists and the equivariant Birch and Swinnerton-Dyer conjecture](paper.pdf)
  - 3：OpenAI · December 25, 2026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 5：…aracters, the [BSD formula over intermediate fields](../The-Birch-and-Swinnerton-Dyer-conjecture-for-abelian-varieties-over-n…
- `a-gh-av-bsd-lean.txt`（3 处）
  - 9：open OAI.NumberTheory.BirchSwinnertonDyer.BSDSpec.Abelian
  - 13：/-- Strong BSD for an abelian variety over a number field. All choices of
  - 15：theorem birchSwinnertonDyer (A : Points K) (hA : A.IsAV) :
- `a-gh-bsd387-readme.txt`（6 处，列前 3）
  - 1：# [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 3：OpenAI · December 25, 2026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 5：…rank $r$ of $A(K)$, and $L^{(r)}(A/K,1)/r!$ is given by the Birch and Swinnerton-Dyer formula. Theorem 1.1 gives a single-val…
- `a-gh-cf-fcstrongbsd-json.txt`（3 处）
  - 2："challenge_module": "ComparatorChallenges.FCStrongBSD",
  - 3："solution_module": "OAI.NumberTheory.EllipticCurve.BSD.FormalConjectures",
  - 5："WeierstrassCurve.Affine.Rat.strongBSD"
- `a-gh-cf-numberfieldbsd-json.txt`（3 处）
  - 2："challenge_module": "ComparatorChallenges.NumberFieldBSD",
  - 3："solution_module": "OAI.AlgebraicGeometry.AbelianVariety.BirchSwinnertonDyer",
  - 5："OAI.AlgebraicGeometry.AbelianVariety.birchSwinnertonDyer"
- `a-gh-cf-numberfieldbsd-lean.txt`（8 处，列前 3）
  - 9：namespace OAI.NumberTheory.BirchSwinnertonDyer.BSDSpec.Abelian
  - 175：end OAI.NumberTheory.BirchSwinnertonDyer.BSDSpec.Abelian
  - 177：namespace OAI.NumberTheory.BirchSwinnertonDyer.BSDSpec.Abelian
- `a-gh-cf-strongbsd-json.txt`（3 处）
  - 2："challenge_module": "ComparatorChallenges.StrongBSD",
  - 3："solution_module": "OAI.NumberTheory.EllipticCurve.BSD.MinimalEquation",
  - 5："OAI.NumberTheory.EllipticCurve.BSD.strong_bsd"
- `a-gh-cf-strongbsd-lean.txt`（4 处，列前 3）
  - 144：namespace OAI.NumberTheory.EllipticCurve.BSD
  - 150：/-- Strong Birch–Swinnerton-Dyer over ℚ. The arithmetic data exist, and the …
  - 153：theorem strong_bsd :
- `a-gh-contents-md.txt`（19 处，列前 3）
  - 32：… full BSD formula from low Selmer corank.** Proves the full Birch–Swinnerton-Dyer leading-term formula for every elliptic cur…
  - 39：&emsp;[Exact Birch–Swinnerton-Dyer Formula from Low Selmer Corank](preprints/E…
  - 41：We prove the full Birch–Swinnerton-Dyer leading-term formula for every elliptic cur…
- `a-gh-ec-minimaleq-lean.txt`（16 处，列前 3）
  - 4：public import OAI.NumberTheory.EllipticCurve.BSD.HeightComparison
  - 5：public import OAI.NumberTheory.EllipticCurve.BSD.MinimalFactors
  - 8：import OAI.NumberTheory.BirchSwinnertonDyer.BSD.Common.Cubic.Change.Change
- `a-gh-fin-readme.txt`（2 处）
  - 3：OpenAI · December 19, 2026 edition · [The Birch and Swinnerton-Dyer rank conjecture and Tate–Shafarevich gr…
  - 7：…obal function fields. The [rank conjecture paper](../On-the-Birch-and-Swinnerton-Dyer-Conjecture-for-elliptic-curves-over-Q-D…
- `a-gh-formalization-yaml.txt`（38 处，列前 3）
  - 317：- title: "Artin twists and the equivariant Birch and Swinnerton-Dyer conjecture"
  - 319：id: ../preprints/Artin-twists-and-the-equivariant-Birch-and-Swinnerton-Dyer-conjecture-December-25-2026/paper.pdf
  - 577：- title: "On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ"
- `a-gh-history-blob.txt`（8 处，列前 3）
  - 253：The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 263：The strong Birch and Swinnerton-Dyer conjecture for elliptic curves over ℚ […
  - 267：The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
- `a-gh-history-main.txt`（8 处，列前 3）
  - 9：*The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 15：- [The strong Birch and Swinnerton-Dyer conjecture for elliptic curves over ℚ](…
  - 17：- [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
- `a-gh-lean-386-doc.txt`（5 处，列前 3）
  - 1：# The Birch and Swinnerton-Dyer rank conjecture and Tate–Shafarevich gr…
  - 5：- [On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ](…
  - 18：Over global function fields, Lean proves the full Birch and Swinnerton-Dyer formula for every abelian variety: the …
- `a-gh-lean-387-doc.txt`（9 处，列前 3）
  - 1：# The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 9：- [The strong Birch and Swinnerton-Dyer conjecture for elliptic curves over ℚ](…
  - 11：- [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
- `a-gh-paper387-pdf.txt`（110 处，列前 3）
  - 1：The Birch and Swinnerton-Dyer conjecture
  - 5：Abstract. We prove the Birch and Swinnerton-Dyer conjecture for every abelian variety ov…
  - 22：model modulo p. Birch and Swinnerton-Dyer [8, p. 7] studied the growth of p≤X (Np…
- `a-gh-pr11.txt`（6 处，列前 3）
  - 218：…TENTS.md#family-387]. The main theorem establishes the full Birch and Swinnerton-Dyer formula for abelian varieties over numb…
  - 225：…blob/5fb5af031f96140e0879663415a68e2969072960/preprints/The-Birch-and-Swinnerton-Dyer-conjecture-for-abelian-varieties-over-n…
  - 226：…415a68e2969072960/lean/OAI/AlgebraicGeometry/AbelianVariety/BirchSwinnertonDyer.lean#L15-L29]
- `a-gh-strongbsd-readme.txt`（6 处，列前 3）
  - 1：# [The strong Birch and Swinnerton-Dyer conjecture for elliptic curves over ℚ](…
  - 3：OpenAI · December 25, 2026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 5：The Birch and Swinnerton-Dyer leading coefficient formula holds for e…
- `a-gh-synth1-readme.txt`（1 处）
  - 3：OpenAI · December 25, 2026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
- `a-gh-synth2-readme.txt`（1 处）
  - 3：OpenAI · December 25, 2026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
- `a-gh-synth3-readme.txt`（3 处）
  - 3：OpenAI · December 25, 2026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 5：…ithmetic volumes, the leading coefficients predicted by the Birch and Swinnerton-Dyer conjecture.
  - 7：…-25-2026/paper.pdf). The [elliptic BSD paper](../The-strong-Birch-and-Swinnerton-Dyer-conjecture-for-elliptic-curves-over-Q-D…
- `a-gh-synth4-readme.txt`（3 处）
  - 3：OpenAI · December 25, 2026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over n…
  - 5：…e absolute value of the leading coefficient is given by the Birch and Swinnerton-Dyer formula.
  - 7：… that each constant is zero. The [general BSD paper](../The-Birch-and-Swinnerton-Dyer-conjecture-for-abelian-varieties-over-n…
- `a-gh-weakbsd-lean.txt`（10 处，列前 3）
  - 20：public import OAI.NumberTheory.BSD.FormalConjectures
  - 21：import OAI.NumberTheory.BSD.RADCOM
  - 26：namespace OAI.NumberTheory.BSD
- `a-hn-50972208.txt`（23 处，列前 3）
  - 1：The rank conjecture of Birch and Swinnerton-Dyer for elliptic curves over Q | Hacker New…
  - 5：…208&how=up&goto=item%3Fid%3D50972208]The rank conjecture of Birch and Swinnerton-Dyer for elliptic curves over Q [https://www…
  - 7：…ttps://hn.algolia.com/?query=The%20rank%20conjecture%20of%20Birch%20and%20Swinnerton-Dyer%20for%20elliptic%20curves%20over%20…
- `a-hn-51071424.txt`（5 处，列前 3）
  - 1：OpenAI proves the non-rank part of BSD as well | Hacker News
  - 5：…oto=item%3Fid%3D51071424]OpenAI proves the non-rank part of BSD as well [https://github.com/openai/math/blob/main/CONTENTS.…
  - 7：…a.com/?query=OpenAI%20proves%20the%20non-rank%20part%20of%20BSD%20as%20well&type=story&dateRange=all&sort=byDate&storyText=…
- `a-hn-51072320.txt`（3 处）
  - 1：Full Birch and Swinnerton-Dyer Conjecture | Hacker News
  - 5：[vote?id=51072320&how=up&goto=item%3Fid%3D51072320]Full Birch and Swinnerton-Dyer Conjecture [https://github.com/openai/m…
  - 7：…m?id=51072320] | past [https://hn.algolia.com/?query=Full%20Birch%20and%20Swinnerton-Dyer%20Conjecture&type=story&dateRange=a…
- `a-hn-51072974.txt`（4 处，列前 3）
  - 1：OpenAI announces proof of full BSD conjecture | Hacker News
  - 5：…up&goto=item%3Fid%3D51072974]OpenAI announces proof of full BSD conjecture [https://twitter.com/danintheory/status/21370837…
  - 7：…algolia.com/?query=OpenAI%20announces%20proof%20of%20full%20BSD%20conjecture&type=story&dateRange=all&sort=byDate&storyText…
- `a-hn-51074363.txt`（3 处）
  - 1：OpenAl full BSD conjecture proof [pdf] | Hacker News
  - 5：…tps://github.com/openai/math/blob/main/preprints/The-strong-Birch-and-Swinnerton-Dyer-conjecture-for-elliptic-curves-over-Q-D…
  - 7：…4363] | past [https://hn.algolia.com/?query=OpenAl%20full%20BSD%20conjecture%20proof&type=story&dateRange=all&sort=byDate&s…
- `a-isitsolved-bsd-work.txt`（7 处，列前 3）
  - 1：On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ ·…
  - 33：19 Dec 2026Birch and Swinnerton-Dyer conjecture · OpenAI releases a preprint…
  - 37：On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ
- `a-isitsolved-bsd.txt`（27 处，列前 3）
  - 1：Is the Birch and Swinnerton-Dyer conjecture solved? Claimed. · Is it sol…
  - 33：19 Dec 2026Birch and Swinnerton-Dyer conjecture · OpenAI releases a preprint…
  - 37：Number theory · posed 1965 by Bryan Birch and Peter Swinnerton-Dyer · checked 24 Nov 2026
- `a-ithome-1227.txt`（11 处，列前 3）
  - 1：再攻数论核心难题：OpenAI 宣称证明强 BSD 猜想，距发布弱形式证明仅隔 6 天 - IT之家
  - 68：再攻数论核心难题：OpenAI 宣称证明强 BSD 猜想，距发布弱形式证明仅隔 6 天
  - 78：… [https://www.ithome.com/] 12 月 27 日消息，继 6 天前提出伯奇和斯温纳顿-戴尔猜想（BSD 猜想）弱形式的证明后，OpenAI 已于当地时间 12 月 25 日在其官方 GitHub 数学仓库中推送了新的预印本…
- `a-mit-sutherland-bsd.txt`（52 处，列前 3）
  - 1：Verification files for Lean proofs of the weak Birch and Swinnerton-Dyer conjecture and related results
  - 3：Verification files for Lean proofs of the weak Birch and Swinnerton-Dyer conjecture and related results
  - 9：… together with a sixth challenge that we extracted from the BSD proof, the elliptic curve Riemann hypothesis: all 48 checks…
- `a-wb-clay-bsd-1221.txt`（21 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
  - 101：… Problems [https://www.claymath.org/millennium-problems/] — Birch and Swinnerton-Dyer Conjecture
- `a-wb-clay-bsd-1226.txt`（21 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
  - 101：… Problems [https://www.claymath.org/millennium-problems/] — Birch and Swinnerton-Dyer Conjecture
- `a-wb-clay-mill-1220.txt`（3 处）
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
  - 141：Birch and Swinnerton-Dyer Conjecture
  - 145：[https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/]
- `a-wb-clay-mill-1227.txt`（3 处）
  - 51：Birch and Swinnerton-Dyer Conjecture [https://www.claymath.org/mi…
  - 127：Birch and Swinnerton-Dyer Conjecture
  - 131：[https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/]

### 「family 387」（别名：StrongBSD、NumberFieldBSD、阿贝尔簇、abelian varieties）

- `a-clay-birchswin-pdf.txt`（2 处）
  - 165：…he closure of) all subvarieties that are images of P1 or of abelian varieties, then
  - 170：curves or abelian varieties in V . In the latter case we can hope to use methods
- `a-cn-sina-it-1227.txt`（3 处）
  - 84：…tHub 数学仓库中推送了新的预印本论文与配套文件，宣称证明了强 BSD 猜想（包含首项非零系数公式）以及更广泛的数域上阿贝尔簇的 BSD 猜想。
  - 86：根据仓库更新日志，OpenAI 于 12 月 25 日上传了多篇数学手稿，其中包括阿贝尔簇版本论文《The Birch and Swinnerton-Dyer conjecture for abelian va…
  - 88：发布说明中概括道：“对于数域上的任意阿贝尔簇，我们证明了其 L 函数在 1 处的首项系数，恰好等于伯奇和斯温纳顿-戴尔所预测的数值。其零点阶数等于莫德尔-韦伊秩。”…
- `a-gh-arthol-readme.txt`（1 处）
  - 3：…026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../CONTENTS.md#family-387)
- `a-gh-artintwist-readme.txt`（1 处）
  - 3：…026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../CONTENTS.md#family-387)
- `a-gh-bsd387-readme.txt`（3 处）
  - 1：# [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](paper.pdf)
  - 3：…026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../CONTENTS.md#family-387)
  - 24：title = {{The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields}},
- `a-gh-cf-fcstrongbsd-json.txt`（2 处）
  - 2："challenge_module": "ComparatorChallenges.FCStrongBSD",
  - 5："WeierstrassCurve.Affine.Rat.strongBSD"
- `a-gh-cf-numberfieldbsd-json.txt`（1 处）
  - 2："challenge_module": "ComparatorChallenges.NumberFieldBSD",
- `a-gh-cf-numberfieldbsd-lean.txt`（1 处）
  - 16：/-! ### Abelian varieties -/
- `a-gh-cf-strongbsd-json.txt`（1 处）
  - 2："challenge_module": "ComparatorChallenges.StrongBSD",
- `a-gh-contents-md.txt`（19 处，列前 3）
  - 16：…specialization.** Proves Milne's rationality conjecture for abelian varieties over $`\overline{\mathbb Q}`$ with good reduction: speciali…
  - 23：&emsp;[Milne's rationality conjecture for abelian varieties](preprints/Milnes-rationality-conjecture-for-abelian-variet…
  - 25：We prove Milne's rationality conjecture for abelian varieties, including residue characteristic 2. After good reduction, …
- `a-gh-fin-readme.txt`（2 处）
  - 1：# [Finiteness of Tate–Shafarevich groups of abelian varieties over number fields](paper.pdf)
  - 40：title = {{Finiteness of Tate--Shafarevich groups of abelian varieties over number fields}},
- `a-gh-formalization-yaml.txt`（9 处，列前 3）
  - 467：- title: "Finiteness of Tate–Shafarevich groups of abelian varieties over number fields"
  - 782：… title: "Synthetic arithmetic cohomology IV. L-functions of abelian varieties"
  - 807：- title: "The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields"
- `a-gh-history-blob.txt`（9 处，列前 3）
  - 253：…n-Dyer conjecture for abelian varieties over number fields (family 387 [/openai/math/blob/main/CONTENTS.md#family-387]). For every…
  - 265：Synthetic arithmetic cohomology IV. L-functions of abelian varieties [/openai/math/blob/main/preprints/Synthetic-arithmetic-coho…
  - 267：The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields [/openai/math/blob/main/preprints/The-Bi…
- `a-gh-history-main.txt`（9 处，列前 3）
  - 9：…Dyer conjecture for abelian varieties over number fields* ([family 387](CONTENTS.md#family-387)). For every abelian variety over a…
  - 16：… [Synthetic arithmetic cohomology IV. <i>L</i>-functions of abelian varieties](preprints/Synthetic-arithmetic-cohomology-IV-L-functions-o…
  - 17：- [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](preprints/The-Birch-and-Swinnerton-Dyer…
- `a-gh-lean-386-doc.txt`（2 处）
  - 6：- [Finiteness of Tate–Shafarevich groups of abelian varieties over number fields](../../preprints/Finiteness-of-Tate-Shaf…
  - 28：| Finiteness of the Tate–Shafarevich group for abelian varieties over number fields | [ShaAV.lean](../ComparatorChallenges/S…
- `a-gh-lean-387-doc.txt`（8 处，列前 3）
  - 1：# The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields
  - 10：- [Synthetic arithmetic cohomology IV. $L$-functions of abelian varieties](../../preprints/Synthetic-arithmetic-cohomology-IV-L-funct…
  - 11：- [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../preprints/The-Birch-and-Swinnerto…
- `a-gh-paper387-pdf.txt`（125 处，列前 3）
  - 2：for abelian varieties over number fields
  - 62：… The Birch and Swinnerton-Dyer conjecture for abelian varieties
  - 114：… The Birch and Swinnerton-Dyer conjecture for abelian varieties 3
- `a-gh-pr11.txt`（4 处，列前 3）
  - 218：…ase adds eight manuscripts and their Lean formalizations as family 387 [https://github.com/openai/math/blob/5fb5af031f96140e087966…
  - 224：Abelian varieties over number fields
  - 226：…31f96140e0879663415a68e2969072960/lean/ComparatorChallenges/NumberFieldBSD.lean#L626-L631] · Proof [https://github.com/openai/math/blo…
- `a-gh-readme-main.txt`（1 处）
  - 46：…mann zeta function and proof of the Hodge Conjecture for CM abelian varieties. Additionally, the writeup for the Re(s) > 11/12 zero-free …
- `a-gh-readme-prev.txt`（1 处）
  - 46：…mann zeta function and proof of the Hodge Conjecture for CM abelian varieties. Additionally, the writeup for the Re(s) > 11/12 zero-free …
- `a-gh-repo-page.txt`（1 处）
  - 365：…mann zeta function and proof of the Hodge Conjecture for CM abelian varieties. Additionally, the writeup for the Re(s) > 11/12 zero-free …
- `a-gh-strongbsd-readme.txt`（1 处）
  - 3：…026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../CONTENTS.md#family-387)
- `a-gh-synth1-readme.txt`（1 处）
  - 3：…026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../CONTENTS.md#family-387)
- `a-gh-synth2-readme.txt`（1 处）
  - 3：…026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../CONTENTS.md#family-387)
- `a-gh-synth3-readme.txt`（2 处）
  - 3：…026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../CONTENTS.md#family-387)
  - 7：…y a determinant formula for any two geometrically isogenous abelian varieties over ℚ with the same rational rank. On an extension of each…
- `a-gh-synth4-readme.txt`（3 处）
  - 1：# [Synthetic arithmetic cohomology IV. L-functions of abelian varieties](paper.pdf)
  - 3：…026 edition · [The Birch and Swinnerton-Dyer conjecture for abelian varieties over number fields](../../CONTENTS.md#family-387)
  - 24：…le = {{Synthetic arithmetic cohomology IV. $L$-functions of abelian varieties}},
- `a-isitsolved-bsd-work.txt`（2 处）
  - 67：…ric powers, and on finiteness of Tate-Shafarevich groups of abelian varieties over number fields. A reader checking this claim has to che…
  - 69：…cope document: the rank equality over Q; Sha finiteness for abelian varieties over number fields, with the p-primary Selmer corank equal …
- `a-isitsolved-bsd.txt`（2 处）
  - 117：…rves over Q and on finiteness of Tate–Shafarevich groups of abelian varieties over number fields. The release says Lean proves the rank e…
  - 221：…ptic curve over Q, finiteness of Tate–Shafarevich groups of abelian varieties over number fields, the elliptic Riemann hypothesis used in…
- `a-ithome-1227.txt`（3 处）
  - 78：…tHub 数学仓库中推送了新的预印本论文与配套文件，宣称证明了强 BSD 猜想（包含首项非零系数公式）以及更广泛的数域上阿贝尔簇的 BSD 猜想。
  - 80：根据仓库更新日志，OpenAI 于 12 月 25 日上传了多篇数学手稿，其中包括阿贝尔簇版本论文《The Birch and Swinnerton-Dyer conjecture for abelian va…
  - 82：发布说明中概括道：“对于数域上的任意阿贝尔簇，我们证明了其 L 函数在 1 处的首项系数，恰好等于伯奇和斯温纳顿-戴尔所预测的数值。其零点阶数等于莫德尔-韦伊秩。”…
- `a-mit-sutherland-bsd.txt`（2 处）
  - 24：…ldBSD.lean]The full BSD formula, and finiteness of Sha, for abelian varieties over global function fieldsOAI.ArithmeticGeometry.FunctionF…
  - 421：The full BSD formula, and finiteness of Sha, for abelian varieties over global function fieldsOAI.ArithmeticGeometry.FunctionF…

### 「leading coefficient」（别名：首项系数、full formula、完整公式）

- `a-cn-sina-it-1227.txt`（1 处）
  - 88：发布说明中概括道：“对于数域上的任意阿贝尔簇，我们证明了其 L 函数在 1 处的首项系数，恰好等于伯奇和斯温纳顿-戴尔所预测的数值。其零点阶数等于莫德尔-韦伊秩。”如果这些论文无误，那么在这一猜想提出 60 …
- `a-gh-artintwist-readme.txt`（2 处）
  - 5：…p over the extension. The paper computes the modulus of the leading coefficient. For rational-valued characters, the [BSD formula over inte…
  - 9：…for-elliptic-curves-over-Q-December-25-2026/paper.pdf) with leading coefficients at highly ramified characters to prove Kato’s cyclotomic m…
- `a-gh-av-bsd-lean.txt`（1 处）
  - 14：arithmetic data give the same positive leading coefficient. -/
- `a-gh-cf-numberfieldbsd-lean.txt`（1 处）
  - 625：arithmetic data give the same positive leading coefficient. -/
- `a-gh-contents-md.txt`（8 处，列前 3）
  - 4220：…er polynomial <i>h</i> of degree <i>k</i> ≥ 2 with positive leading coefficient, proves that a subset of $`\{1,\ldots,N\}`$ avoiding nonzer…
  - 4229：…an intersective polynomial of degree <i>k</i> with positive leading coefficient, satisfies $`|A|=O_h(N^{1-c_k})`$. The implied constant may…
  - 4238：…xed integer polynomial of degree at least two with positive leading coefficient, having a unit root modulo every positive integer. We prove…
- `a-gh-ec-minimaleq-lean.txt`（1 处）
  - 53：/-- Compute the leading coefficient on a minimal equation, transporting the
- `a-gh-history-blob.txt`（2 处）
  - 253：…very abelian variety over a number field, we prove that the leading coefficient of its L-function at 1 is exactly the value predicted by Bi…
  - 280：…eties over number fields. The rank result over ℚ leaves the leading coefficient undetermined in general. Our earlier paper on low Selmer co…
- `a-gh-history-main.txt`（2 处）
  - 9：…very abelian variety over a number field, we prove that the leading coefficient of its <i>L</i>-function at 1 is exactly the value predicte…
  - 28：…eties over number fields. The rank result over ℚ leaves the leading coefficient undetermined in general. Our [earlier paper on low Selmer c…
- `a-gh-lean-386-doc.txt`（1 处）
  - 18：…y: the rank equals the order of vanishing at $s=1$, and the leading coefficient has the predicted value. The Tate–Shafarevich group is fini…
- `a-gh-lean-387-doc.txt`（1 处）
  - 20：… This Comparator statement gives the order, not the twisted leading coefficient.
- `a-gh-paper387-pdf.txt`（13 处，列前 3）
  - 7：order and the absolute value of the leading coefficient. For Frobenius traces divided by the
  - 11：leading coefficient.
  - 17：… determines the central order and the absolute value of the leading coefficient on the
- `a-gh-strongbsd-readme.txt`（1 处）
  - 5：The Birch and Swinnerton-Dyer leading coefficient formula holds for every elliptic curve over ℚ. For example,…
- `a-gh-synth3-readme.txt`（1 处）
  - 5：…ℚ is zero. The paper compares their arithmetic volumes, the leading coefficients predicted by the Birch and Swinnerton-Dyer conjecture.
- `a-gh-synth4-readme.txt`（2 处）
  - 5：…equals the Mordell–Weil rank, and the absolute value of the leading coefficient is given by the Birch and Swinnerton-Dyer formula.
  - 7：…s a single-valued continuation from $\Re s>1$ with positive leading coefficient.
- `a-hn-50972208.txt`（1 处）
  - 26：…ew Wiles’s official statement. The stronger formula for the leading coefficient is listed separately as a refinement.
- `a-isitsolved-bsd-work.txt`（2 处）
  - 69：…r global function fields the full BSD formula including the leading coefficient. Explicitly outside the formalization: the third paper's ex…
  - 71：What is not claimed: over Q the rank equality leaves the leading coefficient undetermined, so the refined formula is not claimed there. …
- `a-isitsolved-bsd.txt`（1 处）
  - 117：… is outside the formalization. The rank equality leaves the leading coefficient undetermined over Q, so the refined formula is not claimed …
- `a-ithome-1227.txt`（1 处）
  - 82：发布说明中概括道：“对于数域上的任意阿贝尔簇，我们证明了其 L 函数在 1 处的首项系数，恰好等于伯奇和斯温纳顿-戴尔所预测的数值。其零点阶数等于莫德尔-韦伊秩。”如果这些论文无误，那么在这一猜想提出 60 …

### 「danintheory」（别名：gdb、Brockman、Roberts）

- `a-hn-50972208.txt`（1 处）
  - 1621：Dan Roberts: https://x.com/danintheory/status/2134458685774876774 [https://x.com/danintheory/statu…
- `a-hn-51072974.txt`（1 处）
  - 5：…announces proof of full BSD conjecture [https://twitter.com/danintheory/status/2137083755848438014] (twitter.com/danintheory [from?…

### 「Unsolved」（别名：Active、克雷、Clay、未解）

- `a-clay-bsd-html.txt`（70 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]
- `a-clay-bsd.txt`（70 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]
- `a-clay-millennium.txt`（66 处，列前 3）
  - 1：The Millennium Prize Problems - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]
- `a-clay-news.txt`（88 处，列前 3）
  - 1：News Archive - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]
- `a-clay-rules-pdf.txt`（3 处）
  - 6：1. The Clay Mathematics Institute (“CMI”) has named seven (7) M…
  - 9：at https://www.claymath.org/millennium-­problems.
  - 191：Board of Directors of the Clay Mathematics Institute. It supersedes all earlier sta…
- `a-clay-rules.txt`（55 处，列前 3）
  - 1：Rules for the Millennium Prize Problems - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]
- `a-cn-sina-it-1227.txt`（1 处）
  - 98：按照克雷数学研究所的规则，千禧年大奖（100 万美元）需成果在符合条件的期刊发表、经过至少两年并获得数学界普遍认可后才可能评定，…
- `a-gh-contents-md.txt`（4 处，列前 3）
  - 5507：… potential has a divergent repulsive core, a nontrivial attractive interval, and an integrable tail satisfying $`\phi(r)=o(r^{…
  - 7956：…the optimal similarity making its conformal disk image contractive is attained with condition number at most two. For the simi…
  - 8822：…n decay. Stable finite-range radial potentials may have attractive wells and a singular repulsive core; initial pair exclusion…
- `a-gh-paper387-pdf.txt`（26 处，列前 3）
  - 2815：and u spare words x′ of b0 digits. These T = rM + 2ub0 active digits are followed by s0
  - 2816：inactive digits reserved for Section 8. At each source y choose a li…
  - 2856：In each fiber the active strings are in bijection with the b0 -digit words. Indeed l…
- `a-gh-weakbsd-lean.txt`（1 处）
  - 83：…e **weak Birch and Swinnerton-Dyer conjecture** over `ℚ`, a Clay Millennium Prize Problem. -/
- `a-hn-50972208.txt`（4 处，列前 3）
  - 26：> The Birch and Swinnerton-Dyer conjecture is one of the Clay Mathematics Institute’s seven $1 million Millennium Prize P…
  - 1514：…nnium prize problems he has and he said he just goes to the Clay Mathematics Institute and gets a new Millennium prize probl…
  - 1577：Hey AI. Busy beaver 6 is still unsolved.
- `a-isitsolved-bsd-work.txt`（1 处）
  - 65：…rder of vanishing of L(E,s) at s = 1. That is the statement Clay asks for, so the Millennium problem is the whole of what is…
- `a-isitsolved-bsd.txt`（7 处，列前 3）
  - 41：The 19 December 2026 claim covers the rank statement Clay asks for and carries a Lean formalization. Nobody outside t…
  - 87：…e, for curves with complex multiplication (1977); wrote the Clay problem description (2000).
  - 117：…der of vanishing of L(E,s) at s = 1, which is the statement Clay asks for. The paper proves the two inequalities separately …
- `a-ithome-1227.txt`（1 处）
  - 92：按照克雷数学研究所的规则，千禧年大奖（100 万美元）需成果在符合条件的期刊发表、经过至少两年并获得数学界普遍认可后才可能评定，…
- `a-mit-sutherland-bsd.txt`（1 处）
  - 88：…e **weak Birch and Swinnerton-Dyer conjecture** over `ℚ`, a Clay Millennium Prize Problem. -/
- `a-wb-clay-bsd-1221.txt`（70 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]
- `a-wb-clay-bsd-1226.txt`（70 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]
- `a-wb-clay-mill-1220.txt`（66 处，列前 3）
  - 1：The Millennium Prize Problems - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]
- `a-wb-clay-mill-1227.txt`（66 处，列前 3）
  - 1：The Millennium Prize Problems - Clay Mathematics Institute
  - 3：[https://www.claymath.org]
  - 5：[https://www.claymath.org]

### 「peer review」（别名：同行评审、verification、Lean、Comparator）

- `a-cn-sina-it-1227.txt`（3 处）
  - 86：…）和《Artin holomorphy and positive interpolation》等配套系列论文，并附带了 Lean 形式化证明文件。
  - 92：截至目前，OpenAI 新增的强 BSD 猜想证明尚未经过学术期刊同行评审，也暂未有主流权威科学媒体发布独立核实报道。
  - 96：麻省理工学院数论学家 Andrew Sutherland 随后在 12 月 20 日表示，该弱形式版本的 Lean 形式化证明通过了他的 48 项独立计算机内核检查（其中 8 项针对秩猜想）。
- `a-gh-cf-fcstrongbsd-json.txt`（1 处）
  - 2："challenge_module": "ComparatorChallenges.FCStrongBSD",
- `a-gh-cf-numberfieldbsd-json.txt`（1 处）
  - 2："challenge_module": "ComparatorChallenges.NumberFieldBSD",
- `a-gh-cf-readme.txt`（4 处，列前 3）
  - 1：# [Comparator](https://github.com/leanprover/comparator) challenges
  - 3：Install `comparator`, `landrun`, and `lean4export`, and make them available on `PATH`.
  - 4：Then, from `lean/`:
- `a-gh-cf-strongbsd-json.txt`（1 处）
  - 2："challenge_module": "ComparatorChallenges.StrongBSD",
- `a-gh-contents-md.txt`（275 处，列前 3）
  - 66：…ent proof of the zero-free half-plane $`\Re s\gt 11/12`$. ([Lean](lean/docs/003.md))
  - 125：…constant $`G=\sum_{j\ge0}(-1)^j/(2j+1)^2`$ is irrational. ([Lean](lean/docs/005.md))
  - 166：…ed Dirichlet character times $`n^{it}`$ for $`|t|\le X`$. ([Lean](lean/docs/007.md))
- `a-gh-ec-minimaleq-lean.txt`（3 处）
  - 9：import OAI.NumberTheory.BirchSwinnertonDyer.BSD.Comparator.Elliptic.Mount
  - 10：import OAI.NumberTheory.BirchSwinnertonDyer.BSD.Comparator.Elliptic.BridgeAI
  - 19：open BirchSwinnertonDyer.BSD.Comparator.Elliptic BSDSpec.Elliptic
- `a-gh-fin-readme.txt`（1 处）
  - 9：See the [Lean guide](../../lean/docs/386.md) for the scope of the formali…
- `a-gh-formalization-yaml.txt`（657 处，列前 3）
  - 2：…papers with a formalized main result. Paths are relative to lean/.
  - 7：description: "Lean formalizations accompanying a mathematics manuscript collec…
  - 347：… title: "Beyond the Square-Root Exponent for Depth-Three Boolean Circuits"
- `a-gh-history-blob.txt`（7 处，列前 3）
  - 342：…#family-384]) by sharing their formal problem statements in Lean [https://alpo.ge/statements_only.tar.gz]. We wanted to shar…
  - 363：The accompanying Lean proof establishes that a smooth four-manifold exists which …
  - 370：…ave added nine manuscripts across two result families, with Lean formalizations of selected results from each manuscript.
- `a-gh-history-main.txt`（7 处，列前 3）
  - 73：…family-384)) by sharing their [formal problem statements in Lean](https://alpo.ge/statements_only.tar.gz). We wanted to shar…
  - 88：The accompanying Lean proof establishes that a smooth four-manifold exists which …
  - 94：…ave added nine manuscripts across two result families, with Lean formalizations of selected results from each manuscript.
- `a-gh-lean-386-doc.txt`（13 处，列前 3）
  - 3：The following describes the scope of the Lean formalization related to the following accompanying paper(s…
  - 14：… variety over a number field is finite. For each prime $p$, Lean also proves that the $p$-primary Selmer corank equals the M…
  - 16：…every zero of its completed $L$-function has real part $1$. Lean proves this elliptic Riemann hypothesis as part of the rank…
- `a-gh-lean-387-doc.txt`（18 处，列前 3）
  - 3：The following describes the scope of the Lean formalization related to the following accompanying paper(s…
  - 18：For elliptic curves over $\mathbb Q$, Lean proves the formula for any global minimal Weierstrass equat…
  - 20：…s multiplicity in the complexified Mordell–Weil group. This Comparator statement gives the order, not the twisted leading coeffici…
- `a-gh-lean-readme.txt`（4 处，列前 3）
  - 1：# Lean formalizations
  - 3：This directory contains Lean formalizations of some results in this repository.
  - 6：See the [Comparator README](ComparatorChallenges/README.md) for more informatio…
- `a-gh-pr11.txt`（10 处，列前 3）
  - 1：Add December 25 mathematics manuscripts and Lean formalizations by dr-openai · Pull Request #11 · openai/mat…
  - 181：Add December 25 mathematics manuscripts and Lean formalizations - #11
  - 196：Add December 25 mathematics manuscripts and Lean formalizations [#top]#11
- `a-gh-readme-main.txt`（2 处）
  - 7：This collection includes results at different stages of verification. Not all have accompanying Lean formalizations. We will con…
  - 21：…e the available formal proofs, their associated papers, and verification configurations. See the [Comparator instructions](lean/Comp…
- `a-gh-readme-prev.txt`（2 处）
  - 7：This collection includes results at different stages of verification. Not all have accompanying Lean formalizations. We will con…
  - 21：…e the available formal proofs, their associated papers, and verification configurations. See the [Comparator instructions](lean/Comp…
- `a-gh-repo-page.txt`（4 处，列前 3）
  - 247：lean [/openai/math/tree/main/lean]
  - 249：lean [/openai/math/tree/main/lean]
  - 300：This collection includes results at different stages of verification. Not all have accompanying Lean formalizations. We will con…
- `a-hn-50972208.txt`（18 处，列前 3）
  - 230：…nym", it kinda makes sense why it pairs very well with Lean verification. To me it seems like it's based in inferring one result bec…
  - 239：…onfident assertion that it did so (along with an unreadable Lean proof that might even have a term with a name like arithmet…
  - 271：… giving it a way to verify that it did what you asked? Like Lean statements or asking for a Lean proof? That's what makes th…
- `a-hn-51071424.txt`（1 处）
  - 37：…ode was committed as well so we should wait for third-party verification.
- `a-isitsolved-bsd-work.txt`（11 处，列前 3）
  - 15：…[/posed]Questionssmall, sharp questions to take [/questions]Lean proofsprove a conjecture, checked here [/lean]Talkconversat…
  - 21：…indexthousands more, all fields [/open]AtlasErdős problems, Lean conjectures, constants [/atlas]The long list62,000 others c…
  - 30：…ntributors [/contributors]Desk [/desk]Questions [/questions]Lean proofs [/lean]Talk [/talk]Teams [/teams]Reviewers [/reviewe…
- `a-isitsolved-bsd.txt`（15 处，列前 3）
  - 15：…[/posed]Questionssmall, sharp questions to take [/questions]Lean proofsprove a conjecture, checked here [/lean]Talkconversat…
  - 21：…indexthousands more, all fields [/open]AtlasErdős problems, Lean conjectures, constants [/atlas]The long list62,000 others c…
  - 30：…ntributors [/contributors]Desk [/desk]Questions [/questions]Lean proofs [/lean]Talk [/talk]Teams [/teams]Reviewers [/reviewe…
- `a-ithome-1227.txt`（3 处）
  - 80：…）和《Artin holomorphy and positive interpolation》等配套系列论文，并附带了 Lean 形式化证明文件。
  - 86：截至目前，OpenAI 新增的强 BSD 猜想证明尚未经过学术期刊同行评审，也暂未有主流权威科学媒体发布独立核实报道。
  - 90：麻省理工学院数论学家 Andrew Sutherland 随后在 12 月 20 日表示，该弱形式版本的 Lean 形式化证明通过了他的 48 项独立计算机内核检查（其中 8 项针对秩猜想）。
- `a-mit-sutherland-bsd.txt`（75 处，列前 3）
  - 1：Verification files for Lean proofs of the weak Birch and Swinnerton-Dyer…
  - 3：Verification files for Lean proofs of the weak Birch and Swinnerton-Dyer…
  - 9：…ath/tree/25d68c071b4859f800ddbe07a3d51f37830104d2] contains Lean proofs of the results of its scope document 386 [https://gi…

### 「October 7」（别名：withdrawn、撤回、revised 14）

- `a-gh-history-blob.txt`（5 处，列前 3）
  - 246：For any withdrawn papers, their README files explain the gap and link to the …
  - 431：October 7, 2026
  - 436：…truction used by two dependent papers. As a result, we have withdrawn the following three manuscripts:
- `a-gh-history-main.txt`（5 处，列前 3）
  - 3：For any withdrawn papers, their README files explain the gap and link to the …
  - 144：## October 7, 2026
  - 148：…truction used by two dependent papers. As a result, we have withdrawn the following three manuscripts:

### 「48」（别名：25d68c071b48、Sutherland）

- `a-cn-cas-2026keji.txt`（5 处，列前 3）
  - 267：….com/publications/lists?matrix=39DF671BA6A0467795AC820CBE42F48A]
  - 408：…精神并开展纪检业务培训 [//www.cas.cn/../../djcx/ff/202611/t20261123_5124827.shtml]
  - 424：…响管乐大思政课”活动 [//www.cas.cn/../../djcx/wm/202610/t20261019_5122487.shtml]
- `a-cn-sina-it-1227.txt`（2 处）
  - 70：IT之家 [https://www.ithome.com/1/048/260.htm]
  - 96：…家 Andrew Sutherland 随后在 12 月 20 日表示，该弱形式版本的 Lean 形式化证明通过了他的 48 项独立计算机内核检查（其中 8 项针对秩猜想）。
- `a-cn-youth-early.txt`（1 处）
  - 126：京ICP备13016345号-8 [//beian.miit.gov.cn] | 京公网安备 11010102004843号 [//www.beian.gov.cn/portal/registerSystemInfo?recordcode…
- `a-gh-contents-md.txt`（7 处，列前 3）
  - 1274：**048. A characteristic-zero counterexample to Lipman–Zariski.** …
  - 2654：…tely many positive characteristics and <i>ω</i> &lt; 2.371054886006746 over every fixed field. ([Lean](lean/docs/107.md))
  - 2681：…ation over every fixed field satisfies <i>ω</i> &lt; 2.371054886006746. This includes every positive characteristic.
- `a-gh-formalization-yaml.txt`（1 处）
  - 1898：declaration: OAI.Problem348.no_polynomial_removal_bound
- `a-gh-lean-386-doc.txt`（1 处）
  - 29：….lean](../ComparatorChallenges/FunctionFieldBSD.lean#L721-L748) |
- `a-gh-paper387-pdf.txt`（9 处，列前 3）
  - 396：For a single abelian variety, Costa, Fité and Sutherland [21, Propositions 1 and 2, Corollary 4]
  - 2614：48 The Birch and Swinnerton-Dyer conjectur…
  - 3342：…ion of the set function Ct evaluated at the weights (ay )y [48], [90, Definition 3.1,
- `a-hn-50972208.txt`（81 处，列前 3）
  - 30：[vote?id=51004648&how=up&goto=item%3Fid%3D50972208#51004648]
  - 31：doetoe [user?id=doetoe] 5 days ago [item?id=51004648] | root [#50974431] | parent [#50999664] | next [#50976010]…
  - 35：reply [reply?id=51004648&goto=item%3Fid%3D50972208%2351004648]
- `a-hn-51072320.txt`（11 处，列前 3）
  - 12：…loose-cannon] 2 hours ago [item?id=51073627] | next [#51073748] [–] [javascript:void(0)]
  - 33：…243] | parent [#51073627] | prev [#51073736] | next [#51073748] [–] [javascript:void(0)]
  - 39：[vote?id=51073748&how=up&goto=item%3Fid%3D51072320#51073748]
- `a-hn-51072974.txt`（1 处）
  - 5：…njecture [https://twitter.com/danintheory/status/2137083755848438014] (twitter.com/danintheory [from?site=twitter.com/dani…
- `a-isitsolved-bsd-work.txt`（1 处）
  - 33：…6generalized Riemann hypothesis for Dirichlet L-functions · Sutherland's checks: all kernels run so far accept the five headline t…
- `a-isitsolved-bsd.txt`（4 处，列前 3）
  - 33：…6generalized Riemann hypothesis for Dirichlet L-functions · Sutherland's checks: all kernels run so far accept the five headline t…
  - 79：With Skinner and Wei Zhang, showed at least 66.48% of elliptic curves over Q satisfy the rank part of the con…
  - 83：With Bhargava and Wei Zhang, showed at least 66.48% of elliptic curves over Q satisfy the rank part of the con…
- `a-ithome-1227.txt`（4 处，列前 3）
  - 71：来源：IT之家 [https://www.ithome.com/1/048/260.htm]
  - 90：…家 Andrew Sutherland 随后在 12 月 20 日表示，该弱形式版本的 Lean 形式化证明通过了他的 48 项独立计算机内核检查（其中 8 项针对秩猜想）。
  - 97：…/shareqq/index.html?url=https%3a%2f%2fwww.ithome.com%2f1%2f048%2f260.htm&title=%e5%86%8d%e6%94%bb%e6%95%b0%e8%ae%ba%e6%a0%…
- `a-mit-sutherland-bsd.txt`（29 处，列前 3）
  - 5：Andrew V. Sutherland
  - 7：Page last updated 2026-12-24 04:33 UTC. All 48 checks passed.
  - 9：…i/math [https://github.com/openai/math] at commit 25d68c071b48 [https://github.com/openai/math/tree/25d68c071b4859f800ddbe…
