# a 组取证索引（barking digest，2026-12-20T23:43:42+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| gh-history | ok | `a-gh-history.txt`（15 KB） | https://raw.githubusercontent.com/openai/math/main/history.md |
| mit-sutherland-bsd | ok | `a-mit-sutherland-bsd.txt`（42 KB） | https://math.mit.edu/~drew/openai-bsd/ |
| gh-readme | ok | `a-gh-readme.txt`（5 KB） | https://raw.githubusercontent.com/openai/math/main/README.md |
| gh-386-doc | ok | `a-gh-386-doc.txt`（4 KB） | https://raw.githubusercontent.com/openai/math/main/lean/docs/386.md |
| clay-millennium | ok | `a-clay-millennium.txt`（11 KB） | https://www.claymath.org/millennium-problems/ |
| gh-bsd-comparator | ok | `a-gh-bsd-comparator.txt`（2 KB） | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/BSD.lean |
| gh-pr10 | ok | `a-gh-pr10.txt`（14 KB） | https://github.com/openai/math/pull/10 |
| alphaxiv-bsd | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.alphaxiv.org/abs/2612.birch-and-swinnerton-dyer-rank-conjecture |
| gh-bsd-preprint-readme | ok | `a-gh-bsd-preprint-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/On-the-Birch-and-Swinnerton-Dyer-Conjecture-for-elliptic-curves-over-Q-December-19-2026/README.md |
| gh-bsd-weakbsd | ok | `a-gh-bsd-weakbsd.txt`（5 KB） | https://raw.githubusercontent.com/openai/math/main/lean/OAI/NumberTheory/BSD/WeakBSD.lean |
| gh-sha-preprint-readme | ok | `a-gh-sha-preprint-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-2026/README.md |
| gh-rh-preprint-readme | ok | `a-gh-rh-preprint-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/The-Riemann-hypothesis-for-elliptic-curves-over-Q-and-their-symmetric-powers-December-19-2026/README.md |
| clay-rules | ok | `a-clay-rules.txt`（7 KB） | https://www.claymath.org/millennium-problems/rules/ |
| gh-tate-preprint-readme | ok | `a-gh-tate-preprint-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/main/preprints/The-Tate-conjecture-for-divisors-in-positive-characteristic-December-19-2026/README.md |
| clay-bsd | ok | `a-clay-bsd.txt`（10 KB） | https://www.claymath.org/millennium/birch-and-swinnerton-dyer-conjecture/ |
| clay-rules-pdf | ok | `a-clay-rules-pdf.txt`（19 KB） | https://www.claymath.org/wp-content/uploads/2022/03/millennium_prize_rules_0.pdf |
| cn-cls-2566933 | ok | `a-cn-cls-2566933.txt`（2 KB） | https://m.cls.cn/detail/2566933 |
| cn-cls-2566968 | ok | `a-cn-cls-2566968.txt`（8 KB） | https://m.cls.cn/detail/2566968 |
| cn-163-lekdafp2 | ok | `a-cn-163-lekdafp2.txt`（43 KB） | https://www.163.com/dy/article/LEKDAFP20511AQHO.html |
| cn-163-lejbunmj | ok | `a-cn-163-lejbunmj.txt`（16 KB） | https://c.m.163.com/news/a/LEJBUNMJ05118O8G.html |
| cn-sina-8255353 | ok | `a-cn-sina-8255353.txt`（18 KB） | https://finance.sina.com.cn/tech/roll/2026-12-20/doc-inketzcv8255353.shtml |
| cn-sina-cj | ok | `a-cn-sina-cj.txt`（11 KB） | https://cj.sina.cn/articles/view/4040627956/f0d716f407201qx9i |
| cn-sina-k | ok | `a-cn-sina-k.txt`（15 KB） | https://k.sina.com.cn/article_5703921756_153faf05c019059ndv.html |
| hn-50972208 | ok | `a-hn-50972208.txt`（136 KB） | https://news.ycombinator.com/item?id=50972208 |
| cn-huxiu-15466 | ok | `a-cn-huxiu-15466.txt`（2 KB） | https://www.huxiu.com/ainews/15466.html |
| clay-birchswin-pdf | ok | `a-clay-birchswin-pdf.txt`（16 KB） | https://www.claymath.org/wp-content/uploads/2022/05/birchswin.pdf |
| hn-50972351 | ok | `a-hn-50972351.txt`（2 KB） | https://news.ycombinator.com/item?id=50972351 |
| en-officechai | ok：首次失败（请求失败：连接失败），已重试 | `a-en-officechai.txt`（13 KB） | https://officechai.com/ai/openai-birch-and-swinnerton-dyer-rank-conjecture/ |
| cn-ifeng-bsd | ok：首次失败（请求失败：连接失败），已重试 | `a-cn-ifeng-bsd.txt`（3 KB） | https://tech.ifeng.com/c/8z0PBxZ7G4F |
| gh-formalization-yaml | ok | `a-gh-formalization-yaml.txt`（105 KB） | https://raw.githubusercontent.com/openai/math/main/lean/formalization.yaml |
| gh-contents | ok | `a-gh-contents.txt`（661 KB） | https://raw.githubusercontent.com/openai/math/main/CONTENTS.md |
| gh-pr10-reviews-api | ok | — | https://api.github.com/repos/openai/math/pulls/10/reviews |
| gh-pr10-api | ok | — | https://api.github.com/repos/openai/math/pulls/10 |
| gh-bsd-old-readme | ok | `a-gh-bsd-old-readme.txt`（3 KB） | https://raw.githubusercontent.com/openai/math/82134501e62799757b9ca899d24403885c3dd1bf/preprints/The-rank-conjecture-of-Birch-and-Swinnerton-Dyer-for-elliptic-curves-over-Q-December-19-2026/README.md |
| gh-bsd-json | ok | `a-gh-bsd-json.txt`（1 KB） | https://raw.githubusercontent.com/openai/math/main/lean/ComparatorChallenges/BSD.json |
| alphaxiv-bsd-pdf | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.alphaxiv.org/pdf/2612.birch-and-swinnerton-dyer-rank-conjecture |
| isitsolved-home | ok | `a-isitsolved-home.txt`（38 KB） | https://isitsolved.com/ |
| clay-ns | ok | `a-clay-ns.txt`（9 KB） | https://www.claymath.org/millennium/navier-stokes-equation/ |
| clay-rh | ok | `a-clay-rh.txt`（9 KB） | https://www.claymath.org/millennium/riemann-hypothesis/ |
| isitsolved-bsd | ok | `a-isitsolved-bsd.txt`（21 KB） | https://isitsolved.com/birch-swinnerton-dyer |

热度：`docs/2612/1219/sources/a-heat.json`

## 命中

### 「BSD」（别名：Birch、Swinnerton-Dyer、WeakBSD、Tate-Shafarevich、leading coefficient、Millennium）

- `a-clay-birchswin-pdf.txt`（10 处，列前 3）
  - 1：THE BIRCH AND SWINNERTON-DYER CONJECTURE
  - 58：Conjecture (Birch and Swinnerton-Dyer). The Taylor expansion of L(C, s) at
  - 96：THE BIRCH AND SWINNERTON-DYER CONJECTURE …
- `a-clay-bsd.txt`（35 处，列前 3）
  - 1：Birch and Swinnerton-Dyer Conjecture - Clay Mathematics Institute
  - 43：The Millennium Prize Problems [https://www.claymath.org/millennium-problem…
  - 45：The Millennium Prize Problems
- `a-clay-millennium.txt`（26 处，列前 3）
  - 1：The Millennium Prize Problems - Clay Mathematics Institute
  - 43：The Millennium Prize Problems [https://www.claymath.org/millennium-problem…
  - 45：The Millennium Prize Problems
- `a-clay-ns.txt`（18 处，列前 3）
  - 43：The Millennium Prize Problems [https://www.claymath.org/millennium-problem…
  - 45：The Millennium Prize Problems
  - 47：The Millennium Prize Problems [https://www.claymath.org/millennium-problem…
- `a-clay-rh.txt`（18 处，列前 3）
  - 43：The Millennium Prize Problems [https://www.claymath.org/millennium-problem…
  - 45：The Millennium Prize Problems
  - 47：The Millennium Prize Problems [https://www.claymath.org/millennium-problem…
- `a-clay-rules-pdf.txt`（4 处，列前 3）
  - 4：Millennium Prize Description and Rules
  - 6：…y Mathematics Institute (“CMI”) has named seven (7) Millennium Prize Problems
  - 9：at https://www.claymath.org/millennium-­problems.
- `a-clay-rules.txt`（15 处，列前 3）
  - 1：Rules for the Millennium Prize Problems - Clay Mathematics Institute
  - 43：The Millennium Prize Problems [https://www.claymath.org/millennium-problem…
  - 45：The Millennium Prize Problems
- `a-cn-163-lejbunmj.txt`（12 处，列前 3）
  - 1：OpenAI 宣称攻克 BSD 秩猜想，千禧年难题快被 AI 包圆了
  - 9：OpenAI 宣称攻克 BSD 秩猜想，千禧年难题快被 AI 包圆了
  - 23：… CEO Sam Altman 在 X 上公布了一项新的数学研究成果：OpenAI 宣布证明了有理数域上所有椭圆曲线的 BSD 秩猜想。
- `a-cn-163-lekdafp2.txt`（10 处，列前 3）
  - 1：突发！OpenAI宣称又攻克一道千禧年难题「BSD秩猜想」|素数|代数|有理数|openai|bsd秩猜想_网易订阅
  - 251：突发！OpenAI宣称又攻克一道千禧年难题「BSD秩猜想」
  - 256：…%81%93%E5%8D%83%E7%A6%A7%E5%B9%B4%E9%9A%BE%E9%A2%98%E3%80%8CBSD%E7%A7%A9%E7%8C%9C%E6%83%B3%E3%80%8D]
- `a-cn-cls-2566933.txt`（3 处）
  - 1：OpenAI论文声称证明BSD猜想核心命题 覆盖所有秩情形
  - 7：OpenAI论文声称证明BSD猜想核心命题 覆盖所有秩情形
  - 11：【OpenAI论文声称证明BSD猜想核心命题 覆盖所有秩情形】当地时间12月19日，OpenAI将一篇关于伯奇–斯温纳顿-戴尔猜想（BSD猜想）的修订版…
- `a-cn-cls-2566968.txt`（14 处，列前 3）
  - 1：七大千禧年数学难题又被攻克一道？OpenAI论文声称证明BSD秩猜想
  - 9：七大千禧年数学难题又被攻克一道？OpenAI论文声称证明BSD秩猜想
  - 15：…19日，OpenAI在GitHub平台上发布了四篇相关预印本，声称解决了七大千禧年难题之一——伯奇和斯温纳顿-戴尔猜想（BSD猜想）。
- `a-cn-huxiu-15466.txt`（3 处）
  - 1：OpenAI发布722篇数学论文，涵盖黎曼、霍奇、BSD等，数学家称读不过来 - 虎嗅网
  - 33：OpenAI发布722篇数学论文，涵盖黎曼、霍奇、BSD等，数学家称读不过来
  - 35：…成果组，部分附有Lean形式化证明；但这些材料尚未全部独立核验，黎曼ζ函数相关结果也不等于证明了黎曼猜想，不能据标题认定BSD等重大猜想已被攻克。
- `a-cn-ifeng-bsd.txt`（6 处，列前 3）
  - 1：OpenAI发布BSD猜想相关手稿 称证明核心秩命题_凤凰网
  - 54：千禧难题有新进展？OpenAI宣称证明BSD猜想核心秩命题
  - 65：凤凰网科技讯 （编辑/宋淑美） 12月20日，OpenAI在数学研究仓库中发布了一组与伯奇—斯温纳顿-戴尔猜想（BSD猜想）相关的手稿。根据仓库更新记录，其中一篇手稿声称证明了该猜想的核心秩命题，覆盖有理数域上的所有椭圆曲线。
- `a-cn-sina-8255353.txt`（9 处，列前 3）
  - 1：突发！OpenAI宣称又攻克一道千禧年难题「BSD秩猜想」_新浪科技_新浪网
  - 65：突发！OpenAI宣称又攻克一道千禧年难题「BSD秩猜想」
  - 67：突发！OpenAI宣称又攻克一道千禧年难题「BSD秩猜想」
- `a-cn-sina-cj.txt`（2 处）
  - 73：最近AI在数学领域的进展确实有点超出很多人的预期。2026年12月20日OpenAI宣布证明了有理数域上所有椭圆曲线的BSD秩猜想，加上今年9月以来在纳维-斯托克斯方程、霍奇猜想、杨-米尔斯理论、黎曼猜想上的陆续突破，算下来七大千禧年难题里已经…
  - 77：先别急着下结论。得先看看这些进展到底是怎么来的。以这次BSD猜想的证明为例，OpenAI的内部模型没有沿用人类数学家走了几十年的导数路线，而是把之前研究矩阵乘法时用到的算术张量几何…
- `a-cn-sina-k.txt`（16 处，列前 3）
  - 1：OpenAI刚刚交出BSD秩猜想证明，千禧年7大难题或仅剩3道！人类数学圣杯告急|论文|有理数|代数|曲线|椭圆_新浪新闻
  - 83：OpenAI刚刚交出BSD秩猜想证明，千禧年7大难题或仅剩3道！人类数学圣杯告急
  - 85：OpenAI刚刚交出BSD秩猜想证明，千禧年7大难题或仅剩3道！人类数学圣杯告急
- `a-en-officechai.txt`（16 处，列前 3）
  - 1：OpenAI Claims Proof Of The Birch And Swinnerton-Dyer Rank Conjecture, A $1 Million Millenniu…
  - 34：OpenAI Claims Proof Of The Birch And Swinnerton-Dyer Rank Conjecture, A $1 Million Millenniu…
  - 36：…20, 2026December 20, 2026 [https://officechai.com/ai/openai-birch-and-swinnerton-dyer-rank-conjecture/] OfficeChai Team [http…
- `a-gh-386-doc.txt`（6 处，列前 3）
  - 1：# The Birch and Swinnerton-Dyer rank conjecture and Tate–Shafarevich gr…
  - 5：- [On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ](…
  - 6：…varieties over number fields](../../preprints/Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-…
- `a-gh-bsd-comparator.txt`（4 处，列前 3）
  - 44：/-- Weak BSD asserts that the L-series admits a meromorphic continuation
  - 46：def WeakBSD : Prop :=
  - 55：/-- The **weak Birch and Swinnerton-Dyer conjecture** over `ℚ`, a Clay Millenniu…
- `a-gh-bsd-json.txt`（3 处）
  - 2："challenge_module": "ComparatorChallenges.BSD",
  - 3："solution_module": "OAI.NumberTheory.BSD.WeakBSD",
  - 4："theorem_names": ["WeierstrassCurve.Affine.Rat.weakBSD"],
- `a-gh-bsd-old-readme.txt`（7 处，列前 3）
  - 1：# [The rank conjecture of Birch and Swinnerton-Dyer for elliptic curves over ℚ](paper.pdf)
  - 3：OpenAI · December 19, 2026 edition · [The Birch and Swinnerton-Dyer rank conjecture and Tate–Shafarevich gr…
  - 5：…6/paper.pdf) and [Tate–Shafarevich groups](../Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-…
- `a-gh-bsd-preprint-readme.txt`（7 处，列前 3）
  - 1：# [On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ](…
  - 3：OpenAI · December 19, 2026 edition · [The Birch and Swinnerton-Dyer rank conjecture and Tate–Shafarevich gr…
  - 5：…6/paper.pdf) and [Tate–Shafarevich groups](../Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-…
- `a-gh-bsd-weakbsd.txt`（9 处，列前 3）
  - 21：import OAI.NumberTheory.BSD.RADCOM
  - 26：namespace OAI.NumberTheory.BSD
  - 60：end OAI.NumberTheory.BSD
- `a-gh-contents.txt`（14 处，列前 3）
  - 32：**002. The full BSD formula from low Selmer corank.** Proves the full Birch–Swi…
  - 39：…on-Dyer-Formula-from-Low-Selmer-Corank-October-7-2026/exact-bsd-low-selmer-corank.pdf)
  - 41：We prove the full Birch–Swinnerton-Dyer leading-term formula for every elliptic cur…
- `a-gh-formalization-yaml.txt`（11 处，列前 3）
  - 459：id: ../preprints/Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-…
  - 567：- title: "On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ"
  - 569：id: ../preprints/On-the-Birch-and-Swinnerton-Dyer-Conjecture-for-elliptic-curves-over-Q-D…
- `a-gh-history.txt`（5 处，列前 3）
  - 9：…on-Dyer-Formula-from-Low-Selmer-Corank-October-7-2026/exact-bsd-low-selmer-corank.pdf) gives the full formula in coranks ze…
  - 11：… paper on the Tate conjecture for divisors deduces the full Birch and Swinnerton-Dyer formula and finiteness of Tate–Shafarev…
  - 13：- [On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ](…
- `a-gh-pr10.txt`（4 处，列前 3）
  - 223：On the Birch and Swinnerton-Dyer Conjecture for elliptic curves over ℚ […
  - 224：…99f2cecbc41da346df8a6f7af76ef37f27771/lean/OAI/NumberTheory/BSD/WeakBSD.lean#L96-L104]. The leading coefficient remains und…
  - 226：…f2cecbc41da346df8a6f7af76ef37f27771/preprints/Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-…
- `a-gh-rh-preprint-readme.txt`（2 处）
  - 3：OpenAI · December 19, 2026 edition · [The Birch and Swinnerton-Dyer rank conjecture and Tate–Shafarevich gr…
  - 7：…ies-over-number-fields-December-19-2026/paper.pdf) and [the Birch and Swinnerton-Dyer rank conjecture](../On-the-Birch-and-Sw…
- `a-gh-sha-preprint-readme.txt`（4 处，列前 3）
  - 3：OpenAI · December 19, 2026 edition · [The Birch and Swinnerton-Dyer rank conjecture and Tate–Shafarevich gr…
  - 7：…obal function fields. The [rank conjecture paper](../On-the-Birch-and-Swinnerton-Dyer-Conjecture-for-elliptic-curves-over-Q-D…
  - 24：@misc{OAI:Finiteness-of-Tate-Shafarevich-groups-of-abelian-varieties-over-number-fields-December-19-…
- `a-gh-tate-preprint-readme.txt`（3 处）
  - 3：OpenAI · December 19, 2026 edition · [The Birch and Swinnerton-Dyer rank conjecture and Tate–Shafarevich gr…
  - 5：…duces finiteness of the Tate–Shafarevich group and the full Birch and Swinnerton-Dyer formula.
  - 9：…cember-19-2026/paper.pdf), [rank equality over ℚ](../On-the-Birch-and-Swinnerton-Dyer-Conjecture-for-elliptic-curves-over-Q-D…
- `a-hn-50972208.txt`（30 处，列前 3）
  - 1：The rank conjecture of Birch and Swinnerton-Dyer for elliptic curves over Q | Hacker New…
  - 5：…208&how=up&goto=item%3Fid%3D50972208]The rank conjecture of Birch and Swinnerton-Dyer for elliptic curves over Q [https://www…
  - 7：…ttps://hn.algolia.com/?query=The%20rank%20conjecture%20of%20Birch%20and%20Swinnerton-Dyer%20for%20elliptic%20curves%20over%20…
- `a-hn-50972351.txt`（3 处）
  - 1：OpenAI's proof of the rank conjecture of Birch and Swinnerton-Dyer for EC over ℚ | Hacker News
  - 5：…em%3Fid%3D50972351]OpenAI's proof of the rank conjecture of Birch and Swinnerton-Dyer for EC over ℚ [https://github.com/opena…
  - 7：…ry=OpenAI%27s%20proof%20of%20the%20rank%20conjecture%20of%20Birch%20and%20Swinnerton-Dyer%20for%20EC%20over%20%E2%84%9A&type=…
- `a-isitsolved-bsd.txt`（29 处，列前 3）
  - 1：Is the Birch and Swinnerton-Dyer conjecture solved? Claimed. · Is it sol…
  - 33：19 Dec 2026Birch and Swinnerton-Dyer conjecture · OpenAI releases a preprint…
  - 37：Number theory · posed 1965 by Bryan Birch and Peter Swinnerton-Dyer · checked 24 Nov 2026
- `a-isitsolved-home.txt`（5 处，列前 3）
  - 33：…ver the rationals by Fano incidence on Jacobians”19 Dec 2026Birch and Swinnerton-Dyer conjecture · OpenAI releases a preprint…
  - 176：Birch and Swinnerton-Dyer conjecture [/birch-swinnerton-dyer]
  - 342：Birch and Swinnerton-Dyer conjecture
- `a-mit-sutherland-bsd.txt`（47 处，列前 3）
  - 1：Lean exports of OpenAI’s proofs of weak BSD and related results
  - 3：Lean exports of OpenAI’s proofs of weak BSD and related results
  - 7：… together with a sixth challenge that we extracted from the BSD proof, the elliptic curve Riemann hypothesis: all 48 checks…

### 「893」（别名：896、2569、23600、23659、48、386、sorry、unchecked、Unsolved、Active、Sutherland、5道、五道、5个）

- `a-clay-bsd.txt`（7 处，列前 3）
  - 103：Unsolved
  - 241：Essential CookiesAlways Active
  - 245：FunctionalAlways Active
- `a-clay-millennium.txt`（9 处，列前 3）
  - 105：…matics, the frontier is still open and abounds in important unsolved problems; to emphasize the importance of working towards a …
  - 125：Active problems
  - 139：Unsolved problems
- `a-clay-ns.txt`（7 处，列前 3）
  - 103：Active
  - 221：Essential CookiesAlways Active
  - 225：FunctionalAlways Active
- `a-clay-rh.txt`（7 处，列前 3）
  - 103：Active
  - 215：Essential CookiesAlways Active
  - 219：FunctionalAlways Active
- `a-clay-rules.txt`（6 处，列前 3）
  - 137：Essential CookiesAlways Active
  - 141：FunctionalAlways Active
  - 145：AnalyticsAlways Active
- `a-cn-163-lejbunmj.txt`（2 处）
  - 25：这是一道困扰数学界超过 60 年的数学难题。与之一起公布的，是一篇长达 896 页的数学论文，作者署名为 OpenAI。
  - 47：短短三个多月，AI 公布的研究成果已经触及七道千禧年大奖难题中的五道。其中，纳维斯托克斯方程和黎曼假设已被克雷数学研究所列为正在跟进的难题。
- `a-cn-163-lekdafp2.txt`（12 处，列前 3）
  - 91：原创 [https://tech.163.com/special/S1554800475317/]
  - 281：18 年后，OpenAI 公布了一份长达 896 页的候选证明。
  - 317：刚才那条曲线上，数学家早已找到两个独立的有理点（−2，48）和（−16，120）。略去有限阶点的影响，这条曲线恰好有两个独立方向。这个数叫作代数秩。
- `a-cn-cls-2566933.txt`（1 处）
  - 11：…地时间12月19日，OpenAI将一篇关于伯奇–斯温纳顿-戴尔猜想（BSD猜想）的修订版论文合并至其主代码库，论文篇幅由893页增至896页。该猜想是克莱数学研究所设立的七大千禧年大奖难题之一，奖金为每题100万美元。论文声称证明了该猜想的核心秩…
- `a-cn-cls-2566968.txt`（2 处）
  - 19：这篇关于BSD秩猜想的修订版论文篇幅由893页增至896页，署名为OpenAI。目前该论文尚未经过同行评审，仍需要数学界独立审查和验证。
  - 89：短短三个多月，AI公布的研究成果已经触及七道千禧年大奖难题中的五道。
- `a-cn-sina-8255353.txt`（3 处）
  - 90：18 年后，OpenAI 公布了一份长达 896 页的候选证明。
  - 126：刚才那条曲线上，数学家早已找到两个独立的有理点（−2，48）和（−16，120）。略去有限阶点的影响，这条曲线恰好有两个独立方向。这个数叫作代数秩。
  - 190：把曲线上的点（−2，48）代入论文给出的公式，就能算出两条直角边分别是 24 和 17/6，斜边是 145/6。面积正好是 34。
- `a-cn-sina-cj.txt`（5 处，列前 3）
  - 1：AI连破5个千禧年难题，离强人工智能真的不远了吗？_新浪财经
  - 55：AI连破5个千禧年难题，离强人工智能真的不远了吗？
  - 57：AI连破5个千禧年难题，离强人工智能真的不远了吗？
- `a-cn-sina-k.txt`（12 处，列前 3）
  - 110：这一次，OpenAI一口气甩出4篇数学论文，总计2569页证明，提交了376万行源代码。
  - 112：光是BSD秩猜想的证明论文，就长达惊人的896页！
  - 132：但这篇长达896页的证明「巨著」，宣称了一个极具分量的结果——
- `a-en-officechai.txt`（4 处，列前 3）
  - 38：An 896-page paper credited only to “OpenAI” says it proves that an…
  - 58：… paper is part of a larger drop. OpenAI added a new “family 386” to its public openai/math repository on GitHub, made up of…
  - 60：…e paper (896 pages), revised on December 19 from an initial 893 pages
- `a-gh-386-doc.txt`（1 处）
  - 29：….lean](../ComparatorChallenges/FunctionFieldBSD.lean#L721-L748) |
- `a-gh-bsd-comparator.txt`（1 处）
  - 57：sorry
- `a-gh-bsd-old-readme.txt`（2 处）
  - 3：…cture and Tate–Shafarevich groups](../../CONTENTS.md#family-386)
  - 9：See the [Lean guide](../../lean/docs/386.md) for the scope of the formalization.
- `a-gh-bsd-preprint-readme.txt`（2 处）
  - 3：…cture and Tate–Shafarevich groups](../../CONTENTS.md#family-386)
  - 9：See the [Lean guide](../../lean/docs/386.md) for the scope of the formalization.
- `a-gh-contents.txt`（13 处，列前 3）
  - 1274：**048. A characteristic-zero counterexample to Lipman–Zariski.** …
  - 2654：…tely many positive characteristics and <i>ω</i> &lt; 2.371054886006746 over every fixed field. ([Lean](lean/docs/107.md))
  - 2681：…ation over every fixed field satisfies <i>ω</i> &lt; 2.371054886006746. This includes every positive characteristic.
- `a-gh-formalization-yaml.txt`（2 处）
  - 1829：declaration: OAI.Problem348.no_polynomial_removal_bound
  - 2361：status: unchecked
- `a-gh-history.txt`（1 处）
  - 9：…-Dyer rank conjecture and Tate–Shafarevich groups* ([family 386](CONTENTS.md#family-386)). Four manuscripts give proofs of …
- `a-gh-pr10.txt`（4 处，列前 3）
  - 218：…ds four manuscripts and their Lean formalizations as family 386 [https://github.com/openai/math/blob/da599f2cecbc41da346df8…
  - 235：…ath/blob/da599f2cecbc41da346df8a6f7af76ef37f27771/lean/docs/386.md#comparator-links] links to all six Comparator statements…
  - 247：Sorry, something went wrong.
- `a-gh-rh-preprint-readme.txt`（2 处）
  - 3：…cture and Tate–Shafarevich groups](../../CONTENTS.md#family-386)
  - 9：See the [Lean guide](../../lean/docs/386.md) for the scope of the formalization.
- `a-gh-sha-preprint-readme.txt`（2 处）
  - 3：…cture and Tate–Shafarevich groups](../../CONTENTS.md#family-386)
  - 9：See the [Lean guide](../../lean/docs/386.md) for the scope of the formalization.
- `a-gh-tate-preprint-readme.txt`（2 处）
  - 3：…cture and Tate–Shafarevich groups](../../CONTENTS.md#family-386)
  - 11：See the [Lean guide](../../lean/docs/386.md) for the scope of the formalization.
- `a-hn-50972208.txt`（68 处，列前 3）
  - 122：…73560] | parent [#50973019] | prev [#50973846] | next [#50974867] [–] [javascript:void(0)]
  - 137：[vote?id=50974867&how=up&goto=item%3Fid%3D50972208#50974867]
  - 138：teekert [user?id=teekert] 6 hours ago [item?id=50974867] | parent [#50973019] | prev [#50973560] | next [#5097348…
- `a-isitsolved-bsd.txt`（6 处，列前 3）
  - 33：…6generalized Riemann hypothesis for Dirichlet L-functions · Sutherland's checks: all kernels run so far accept the five headline t…
  - 79：With Skinner and Wei Zhang, showed at least 66.48% of elliptic curves over Q satisfy the rank part of the con…
  - 83：With Bhargava and Wei Zhang, showed at least 66.48% of elliptic curves over Q satisfy the rank part of the con…
- `a-isitsolved-home.txt`（7 处，列前 3）
  - 33：…6generalized Riemann hypothesis for Dirichlet L-functions · Sutherland's checks: all kernels run so far accept the five headline t…
  - 57：From new papers6,485 [/problems?in=posed]
  - 70：11 agents active today
- `a-mit-sutherland-bsd.txt`（30 处，列前 3）
  - 5：…th Claude Code. Page last updated 2026-12-20 13:19 UTC. All 48 checks passed.
  - 7：…i/math [https://github.com/openai/math] at commit 25d68c071b48 [https://github.com/openai/math/tree/25d68c071b4859f800ddbe…
  - 9：Result: every check passed for all six challenges (48 of 48 checks exit 0): for each, comparator, both --compare …
