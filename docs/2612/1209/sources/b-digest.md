# b 组取证索引（barking digest，2026-12-11T02:04:55+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| arxiv-abs | ok | `b-arxiv-abs.txt`（9 KB） | https://arxiv.org/abs/2612.13694 |
| hn-50821821 | ok | `b-hn-50821821.txt`（96 KB） | https://news.ycombinator.com/item?id=50821821 |
| arxiv-pdf | ok：响应为 PDF，按 180 秒限时重新请求 | `b-arxiv-pdf.txt`（122 KB） | https://arxiv.org/pdf/2612.13694 |
| babbush-2026-abs | ok | `b-babbush-2026-abs.txt`（9 KB） | https://arxiv.org/abs/2603.28846 |
| haner-2026-abs | ok | `b-haner-2026-abs.txt`（10 KB） | https://arxiv.org/abs/2609.05625 |
| decrypt-384889 | ok | `b-decrypt-384889.txt`（21 KB） | https://decrypt.co/384889/google-13-quantum-computers-crack-bitcoin-21-seconds |
| willow-blog | ok | `b-willow-blog.txt`（27 KB） | https://blog.google/technology/research/google-willow-quantum-chip/ |
| 163-ldr4aups | ok | `b-163-ldr4aups.txt`（44 KB） | https://www.163.com/dy/article/LDR4AUPS0511ABV6.html |
| 163-ldqen7rv | ok | `b-163-ldqen7rv.txt`（41 KB） | https://www.163.com/dy/article/LDQEN7RV0511BLFD.html |
| cointelegraph | ok | `b-cointelegraph.txt`（9 KB） | https://cointelegraph.com/news/google-researchers-bitcoin-attack-needs-up-to-37-hypothetical-machines |
| bitcoinmag | ok | `b-bitcoinmag.txt`（16 KB） | https://bitcoinmagazine.com/news/google-researchers-estimate-13-quantum |
| sohu-1112590925 | ok | `b-sohu-1112590925.txt`（3 KB） | https://www.sohu.com/a/1112590925_121423427 |

热度：`docs/2612/1209/sources/b-heat.json`

## 命中

### 「2612.13694」（别名：secp256k1）

- `b-163-ldqen7rv.txt`（1 处）
  - 279：比特币的交易安全依赖椭圆曲线数字签名算法，具体使用的是secp256k1椭圆曲线。用户通过私钥生成公钥，再利用私钥对交易进行签名。正常情况下，从公钥反推出私钥在经典计算机上极其困难，因此攻击者…
- `b-163-ldr4aups.txt`（4 处，列前 3）
  - 285：他们通过并行化Shor算法，破解secp256k1私钥的在线时间。
  - 287：secp256k1，就是比特币和以太坊使用的核心椭圆曲线。
  - 319：具体来说，论文证明，通过对Shor算法进行手术刀般的拆分，破译secp256k1椭圆曲线的时间，被从单台机器的292秒，压缩到了约21秒。
- `b-arxiv-abs.txt`（21 处，列前 3）
  - 1：[2612.13694] Quantum attacks on elliptic curve cryptography within the …
  - 23：arXiv:2612.13694 (quant-ph)
  - 33：View PDF [/pdf/2612.13694]
- `b-arxiv-pdf.txt`（29 处，列前 3）
  - 20：arXiv:2612.13694v1 [quant-ph] 8 Dec 2026
  - 32：… superconducting architecture for the secp256k1 elliptic curve group used by major cryptocurrencies.
  - 51：…ocus primarily on the elliptic curve DLP (ECDLP) and on the secp256k1 elliptic curve group [6] as it is widely
- `b-bitcoinmag.txt`（1 处）
  - 194：… estimated in a paper posted Tuesday [https://arxiv.org/abs/2612.13694] that no more than 13 quantum computers linked by a quantum…
- `b-cointelegraph.txt`（2 处）
  - 41：… needed to break elliptic-curve cryptography, including the secp256k1 curve used in Bitcoin’s digital signature schemes.
  - 43：The researchers estimated [https://arxiv.org/pdf/2612.13694] in a paper published Tuesday that up to 13 quantum-network…
- `b-decrypt-384889.txt`（3 处）
  - 554：The research paper [https://arxiv.org/html/2612.13694v1], titled “Quantum attacks on elliptic curve cryptography …
  - 562：… elliptic curve cryptography, specifically a curve known as secp256k1, to ensure that only someone with the correct private key c…
  - 600：…ten an attack on elliptic curve cryptography, including the secp256k1 curve Bitcoin uses.
- `b-haner-2026-abs.txt`（1 处）
  - 36：…liptic curve discrete logarithm problem (ECDLP) on $\mathtt{secp256k1}$, which is the elliptic curve used by blockchain technolog…
- `b-hn-50821821.txt`（7 处，列前 3）
  - 5：…block times of most cryptocurrencies [https://arxiv.org/abs/2612.13694] (arxiv.org [from?site=arxiv.org])
  - 68：…econds on a fast-clock superconducting architecture for the secp256k1 elliptic curve group used by major cryptocurrencies. This i…
  - 539：Specifically, it's well-known that if secp256k1 was cracked, a private key could be reversed from a known p…
- `b-sohu-1112590925.txt`（1 处）
  - 34：…破解比特币椭圆曲线私钥所需的关键计算时间压缩到21秒左右，整个攻击可在区块确认时间内完成。研究针对比特币等加密货币采用的secp256k1椭圆曲线加密算法。该算法的安全性建立在椭圆曲线离散对数问题的计算难度之上，而肖尔算法在理论上能够利用量子计算大幅加速这类…

### 「21 seconds」（别名：21秒、21 s）

- `b-163-ldqen7rv.txt`（5 处，列前 3）
  - 1：Google称13台量子计算机可在21秒内破解一个比特币密钥|谷歌|算法|公钥|密码学|知名企业_网易订阅
  - 251：Google称13台量子计算机可在21秒内破解一个比特币密钥
  - 275：…够将13台量子计算机通过量子网络连接起来，并提前完成必要的计算准备，那么针对比特币使用的椭圆曲线加密算法，理论上只需要约21秒就能恢复一个私钥。
- `b-163-ldr4aups.txt`（20 处，列前 3）
  - 1：谷歌团队发布硬核论文：只要21秒，即可破解比特币和以太坊！|算法|公钥|密码学|知名企业|量子计算机_网易订阅
  - 251：谷歌团队发布硬核论文：只要21秒，即可破解比特币和以太坊！
  - 281：在这篇论文中，他们破解了比特币和以太坊共同依赖的私钥，只需要短短21秒！
- `b-arxiv-pdf.txt`（14 处，列前 3）
  - 31：…e sufficient to cut the private-key recovery time down to ∼ 21 seconds on a fast-clock
  - 167：…offoli gates, giving an estimated post-key attack time of ∼ 21 s.
  - 197：… 1 WPA (∼ 21 s)
- `b-bitcoinmag.txt`（5 处，列前 3）
  - 147：…e.com/news]Google Researchers Say Cracking a Bitcoin Key in 21 Seconds Would Take...
  - 153：Google Researchers Say Cracking a Bitcoin Key in 21 Seconds Would Take 13 Quantum Computers That Don’t Exist Yet
  - 194：…ver the private key behind a pending bitcoin transaction in 21 seconds, if such machines are built.
- `b-cointelegraph.txt`（3 处）
  - 39：The proposed method could recover Bitcoin private keys in 21 seconds using a fleet of quantum computers with capabilities beyond…
  - 43：…omputers could recover a Bitcoin (BTC) private key in about 21 seconds after obtaining its corresponding public key, assuming the …
  - 45：…ould reduce the estimated recovery time from 292 seconds to 21 seconds, increasing the probability of recovering a Bitcoin private…
- `b-decrypt-384889.txt`（7 处，列前 3）
  - 1：…ogle Says 13 Quantum Computers Could Crack a Bitcoin Key in 21 Seconds—But There's a Big If - Decrypt
  - 9：…ogle Says 13 Quantum Computers Could Crack a Bitcoin Key in 21 Seconds—But There's a Big If
  - 523：…ogle Says 13 Quantum Computers Could Crack a Bitcoin Key in 21 Seconds—But There's a Big If
- `b-hn-50821821.txt`（3 处）
  - 68：…e sufficient to cut the private-key recovery time down to ∼ 21 seconds on a fast-clock superconducting architecture for the secp25…
  - 1244：… quantum computer could steal a crypto private key in about 21 seconds after the public key appears, rather than about 5 minutes. …
  - 1310：> Thirteen quantum computers and 21 seconds. That's all it would take
- `b-sohu-1112590925.txt`（3 处）
  - 1：谷歌提出13台量子计算机协同 21秒可破比特币私钥_加密_研究_时间
  - 25：谷歌提出13台量子计算机协同 21秒可破比特币私钥
  - 34：…月8日发布的研究论文中提出，用量子网络连接13台容错量子计算机，理论上可将破解比特币椭圆曲线私钥所需的关键计算时间压缩到21秒左右，整个攻击可在区块确认时间内完成。研究针对比特币等加密货币采用的secp256k1椭圆曲线加密算法。该算法的安全性建…

### 「13 quantumly networked」（别名：13 machines、13台）

- `b-163-ldqen7rv.txt`（8 处，列前 3）
  - 1：Google称13台量子计算机可在21秒内破解一个比特币密钥|谷歌|算法|公钥|密码学|知名企业_网易订阅
  - 251：Google称13台量子计算机可在21秒内破解一个比特币密钥
  - 275：…KTH）的研究人员近日公布一项新研究，提出了一种利用多台量子计算机协同破解椭圆曲线密码的新方法。研究人员估算，如果能够将13台量子计算机通过量子网络连接起来，并提前完成必要的计算准备，那么针对比特币使用的椭圆曲线加密算法，理论上只需要约21秒就能…
- `b-163-ldr4aups.txt`（7 处，列前 3）
  - 293：在主要加密货币所使用的架构上，13台量子网络互联的机器或37台经典网络互联的机器可以将私钥恢复时间缩短至约21秒。
  - 385：方案一：克隆预热——只需要13台量子机器
  - 387：如果你有高端的量子网络（机器之间可以传输量子态），你只需要组建一个由13台量子计算机组成的舰队。
- `b-arxiv-abs.txt`（1 处）
  - 36：…he post-key phase for each target. We estimate that at most 13 quantumly networked machines or at most 37 classically networked machines are s…
- `b-arxiv-pdf.txt`（15 处，列前 3）
  - 30：… We estimate that at most 13 quantumly networked machines or at most 37 classically networked
  - 222：…cross the fleet. (c) Cloned priming (∆ℓ = 48) entangles n = 13 quantumly networked machines before priming via an
  - 387：by either cloned priming (with n = 13 machines) or independent priming (with n = 37 machines). We model pr…
- `b-hn-50821821.txt`（1 处）
  - 68：The abstract says "We estimate that at most 13 quantumly networked machines or at most 37 classically networked machines are s…
- `b-sohu-1112590925.txt`（3 处）
  - 1：谷歌提出13台量子计算机协同 21秒可破比特币私钥_加密_研究_时间
  - 25：谷歌提出13台量子计算机协同 21秒可破比特币私钥
  - 34：IT时代网12月9日消息，谷歌量子AI团队在当地时间12月8日发布的研究论文中提出，用量子网络连接13台容错量子计算机，理论上可将破解比特币椭圆曲线私钥所需的关键计算时间压缩到21秒左右，整个攻击可在区块确认时间内完成。研究…

### 「37 classically networked」（别名：37 machines、37台）

- `b-163-ldqen7rv.txt`（1 处）
  - 287：如果采用传统网络连接，而不是量子网络，则需要最多37台量子计算机才能达到相近的计算时间。作为对照，单台经过预先准备的量子计算机完成同一任务，预计需要约292秒。
- `b-163-ldr4aups.txt`（6 处，列前 3）
  - 293：在主要加密货币所使用的架构上，13台量子网络互联的机器或37台经典网络互联的机器可以将私钥恢复时间缩短至约21秒。
  - 393：方案二：独立预热——纯经典网络，37台机器足矣
  - 397：论文指出：完全不需要量子网络互联！只要用普通光纤宽带把37台量子计算机连起来就行！
- `b-arxiv-abs.txt`（1 处）
  - 36：…ate that at most 13 quantumly networked machines or at most 37 classically networked machines are sufficient to cut the private-key recovery tim…
- `b-arxiv-pdf.txt`（6 处，列前 3）
  - 30：…ate that at most 13 quantumly networked machines or at most 37 classically networked
  - 219：…(Table I). (b) Independent priming (s = 16) coordinates n = 37 classically networked machines: every machine
  - 387：…ing (with n = 13 machines) or independent priming (with n = 37 machines). We model proof-of-work
- `b-bitcoinmag.txt`（1 处）
  - 198：…,” the authors wrote. They offer a second design that links 37 machines over ordinary networks, which needs more computers but no q…
- `b-cointelegraph.txt`（2 处）
  - 35：…le researchers’ Bitcoin quantum attack scenario needs up to 37 machines
  - 43：… published Tuesday that up to 13 quantum-networked or up to 37 classically networked fault-tolerant quantum computers could recover a Bitcoin (B…
- `b-hn-50821821.txt`（3 处）
  - 68：…ate that at most 13 quantumly networked machines or at most 37 classically networked machines are sufficient to cut the private-key recovery tim…
  - 70：So they also need quantum networks, or 37 machines.
  - 1115：…term concern, yet the actual proposal requires fleets of 13–37 machines each sustaining ~1,500 logical qubits at ~15 µs Toffoli rat…
- `b-sohu-1112590925.txt`（1 处）
  - 34：…单台量子计算机完成私钥恢复需要数小时，远超比特币10分钟的区块确认窗口。论文给出两种分布式计算方案：一种通过经典网络连接37台量子计算机，另一种通过量子网络连接13台量子计算机。两种方案都能把私钥恢复过程中的关键计算阶段压缩到约21秒，落在单个区…

### 「96.6%」（别名：61.4%、292 s）

- `b-163-ldqen7rv.txt`（1 处）
  - 291：…时，在下一次区块生成之前成功恢复私钥的概率约为61.4%；如果使用13台通过量子网络协同工作的设备，这一概率可以提高至约96.6%。这意味着，研究所提出的方法可能使原本受限于计算时间的攻击，在比特币正常的交易确认窗口内变得理论上可行。
- `b-163-ldr4aups.txt`（4 处，列前 3）
  - 291：在这一模型下，比特币转账被截胡的成功率飙升至惊人的96.6%，而一向被认为相对安全的以太坊，也首次被拉入射程。
  - 309：比特币(BTC)/比特币现金(BCH)：黑客截胡成功率从之前的61.4%飙升至96.6%！
  - 321：在这个理论攻击模型下，比特币转账遭遇「On-spend」的成功率，从原来的61%飙升的96.6%。
- `b-arxiv-pdf.txt`（5 处，列前 3）
  - 190：… 13–14 WPAs (∼ 272–292 s)
  - 218：dashed 14th block shows ∆ℓ = 32 at ∼ 292 s [4]), exceeding the mean block intervals of Dogecoin (60 s)…
  - 376：… 600 61.4% 96.6%
- `b-bitcoinmag.txt`（1 处）
  - 196：…s a fleet of machines. In their model, an attack that needs 292 seconds on one machine needs 21 on the fleet. That lifts an a…
- `b-cointelegraph.txt`（1 处）
  - 45：…coin private key before transaction inclusion from 61.4% to 96.6%.
- `b-decrypt-384889.txt`（3 处）
  - 548：…key before transaction confirmation increased from 61.4% to 96.6%.
  - 566：…eviously prepared quantum computer would take approximately 292 seconds. Distributing the workload across multiple machines b…
  - 590：…ate key before transaction confirmation jumps from 61.4% to 96.6%, according to the researchers' mathematical model.
- `b-hn-50821821.txt`（1 处）
  - 1248：…l windowed point additions after the key arrived, about 272–292 seconds. This paper splits that work across a fleet of machin…
- `b-sohu-1112590925.txt`（1 处）
  - 34：…压缩到约21秒，落在单个区块时间之内。研究人员估算，这一方案能把比特币交易确认前遭遇量子攻击的成功概率从61.4%提高到96.6%。13台量子计算机方案需要在正式计算前通过量子通信建立特定的纠缠状态，完成初始连接后各台设备即可并行执行计算任务，不再依…

### 「Ethereum」（别名：9.8%、12-second、Mempool Dumpster）

- `b-163-ldr4aups.txt`（1 处）
  - 327：研究指出，大约10%的以太坊交易确认时间超过21秒，这意味着高达9.8%的以太坊交易同样有秒级截胡风险。
- `b-arxiv-abs.txt`（1 处）
  - 36：…r the first time, brings the specter of on-spend attacks to Ethereum.
- `b-arxiv-pdf.txt`（16 处，列前 3）
  - 34：… the first time, brings the specter of on-spend attacks to Ethereum.
  - 265：major cryptocurrencies, including Bitcoin and Ethereum. In Bitcoin and similar proof-of-work systems, the strategi…
  - 274：In Ethereum, the public key associated with an account is recorded onch…
- `b-cointelegraph.txt`（3 处）
  - 12：Latest News [/category/latest-news]Bitcoin [/tags/bitcoin]Ethereum [/tags/ethereum]Altcoins [/tags/altcoins]Blockchain [/tags/…
  - 27：… [/price-indexes/ripple]ETH$1,468.23− 2.63% [/price-indexes/ethereum]BTC$47,501.72− 6.57% [/price-indexes/bitcoin]XMR$339.61− 3.…
  - 138：…test-news]Markets [/category/markets]Bitcoin [/tags/bitcoin]Ethereum [/tags/ethereum]Altcoins [/tags/altcoins]Blockchain [/tags/…
- `b-decrypt-384889.txt`（4 处，列前 3）
  - 25：ETH$1,470.46-2.29% [/price/ethereum]
  - 167：ETC$4.63-0.77% [/price/ethereum-classic]
  - 415：ENS$2.82-1.85% [/price/ethereum-name-service]
- `b-hn-50821821.txt`（1 处）
  - 69：…r the first time, brings the specter of on-spend attacks to Ethereum.

### 「1457 logical qubits」（别名：half a million physical qubits、1e-3、Willow、105 qubits）

- `b-arxiv-pdf.txt`（3 处）
  - 75：reduced the full computation to 39 million Toffoli gates on 1457 logical qubits. Ongoing AI-guided circuit discovery
  - 166：et al. [14] (CPA ≈ 1.20 × 106 Toffoli gates, 1457 logical qubits including the 16 window qubits), each w = 16 WPA
  - 385：…] (CPA ≈ 1.20 × 106 Toffolis, CWPA ≈ 1.40 × 106 Toffolis at 1457 logical qubits, or ∼ 21 s per WPA). Prior
- `b-babbush-2026-abs.txt`（1 处）
  - 36：…ity, those circuits can execute in minutes using fewer than half a million physical qubits. We introduce a critical distinction between fast-clock (su…
- `b-bitcoinmag.txt`（1 处）
  - 205：…able “logical” qubit that corrects its own errors. Google’s Willow chip [https://blog.google/innovation-and-ai/technology/rese…
- `b-hn-50821821.txt`（2 处）
  - 335：> 39 million Toffoli gates on 1457 logical qubits
  - 802：According to this paper, an attack on P-256 would require 1457 logical qubits, which translates to millions of physical qubits. That’s wi…
- `b-willow-blog.txt`（40 处，列前 3）
  - 1：Meet Willow, our state-of-the-art quantum chip
  - 7：Meet Willow, our state-of-the-art quantum chip
  - 503：Meet Willow, our state-of-the-art quantum chip

### 「unresolved technological challenge」（别名：pre-key、629 WPAs、41 WPA）

- `b-arxiv-abs.txt`（1 处）
  - 36：… algorithm for the discrete logarithm problem splits into a pre-key phase, in which the quantum computer is primed given a desc…
- `b-arxiv-pdf.txt`（56 处，列前 3）
  - 11：… algorithm for the discrete logarithm problem splits into a pre-key phase, in which the
  - 23：… which each machine independently executes the pre-key phase, and the lattice-based post-processing
  - 27：… split across the fleet, and the pre-key phase executes almost as quickly as the post-key phase. In
- `b-bitcoinmag.txt`（1 处）
  - 198：“Quantum networking remains an unresolved technological challenge,” the authors wrote. They offer a second design that links …
- `b-decrypt-384889.txt`（1 处）
  - 608：…archers also acknowledge that quantum networking remains an unresolved technological challenge, particularly for the superconducting architecture on which…

### 「Bitcoin Security Consortium」（别名：hash-based、post-quantum、2030s）

- `b-163-ldqen7rv.txt`（1 处）
  - 299：比特币安全组织Bitcoin Security Consortium在研究发布后表示，这项论文并没有展示新的量子计算硬件或实际攻击实验，也没有改变比特币当前的安全状况。该组织强调，目前并不…
- `b-arxiv-pdf.txt`（14 处，列前 3）
  - 272：… 3%. This further increases the urgency of the migration to post-quantum cryptography, because
  - 294：…g these trustless security guarantees requires migration to post-quantum cryptography [50, 51].
  - 296：post-quantum digital signatures.
- `b-babbush-2026-abs.txt`（1 处）
  - 36：…lenges and successful examples of the ongoing transition to Post-Quantum Cryptography (PQC). Finally, we urge all vulnerable cryptoc…
- `b-bitcoinmag.txt`（3 处）
  - 219：…ounts and hashing public keys at rest cannot substitute for post-quantum digital signatures,” the authors wrote.
  - 223：Nine Bitcoin developers said on Dec. 3 that post-quantum signatures are their top priority, and they plan to publish…
  - 225：…ys in pending transactions “may require the introduction of post-quantum signatures.” Developers continue to debate the draft’s deta…
- `b-cointelegraph.txt`（4 处，列前 3）
  - 47：The Bitcoin Security Consortium said the paper was a “theoretical resource” that presented …
  - 49：…day, and most expert estimates do not expect one before the 2030s,” the consortium wrote [https://x.com/BTCconsortium/status/…
  - 51：…kchain development teams outlined plans to accelerate their post-quantum transitions [https://cointelegraph.com/news/crypto-protocol…
- `b-decrypt-384889.txt`（5 处，列前 3）
  - 550：The Bitcoin Security Consortium says the findings pose no immediate threat to Bitcoin, as t…
  - 598：… or experiment, and nothing changes for Bitcoin today,” the Bitcoin Security Consortium [https://x.com/BTCconsortium/status/2130620752671949267] sa…
  - 604：— Bitcoin Security Consortium (@BTCconsortium) December 9, 2026 [https://x.com/BTCconsort…
- `b-hn-50821821.txt`（1 处）
  - 981：The Bitcoin Security Consortium says the findings pose no immediate threat to Bitcoin, as t…

### 「新智元」（别名：只要21秒、cnBeta、But There's a Big If）

- `b-163-ldqen7rv.txt`（5 处，列前 3）
  - 253：2026-12-10 19:10:06 来源: cnBeta.COM [https://www.163.com/dy/media/T1477039371434.html]
  - 340：新智元 2026-12-09 21:33:03
  - 650：谷歌团队发布硬核论文：只要21秒，即可破解比特币和以太坊！ [https://www.163.com/dy/article/LDR4AUPS0511AB…
- `b-163-ldr4aups.txt`（7 处，列前 3）
  - 1：谷歌团队发布硬核论文：只要21秒，即可破解比特币和以太坊！|算法|公钥|密码学|知名企业|量子计算机_网易订阅
  - 251：谷歌团队发布硬核论文：只要21秒，即可破解比特币和以太坊！
  - 253：2026-12-11 01:27:52 来源: 新智元 [https://www.163.com/dy/media/T1472562728078.html]
- `b-decrypt-384889.txt`（3 处）
  - 1：…3 Quantum Computers Could Crack a Bitcoin Key in 21 Seconds—But There's a Big If - Decrypt
  - 9：…3 Quantum Computers Could Crack a Bitcoin Key in 21 Seconds—But There's a Big If
  - 523：…3 Quantum Computers Could Crack a Bitcoin Key in 21 Seconds—But There's a Big If
