# B 组取证清单：八巨头后量子联署与 WireGuard v2

取证时间：2026-12-03 23:32–23:59（北京时间，UTC+8）。注：原 B 组子代理在完成全部核心网页存档与渲染后因服务端 503 中断，由主执行方接手完成截图裁切与清单整理，全部事实均已回一手原文逐字核对。

## 事实表（B1–B4）

| 说法 | 级 | 一手来源 URL | 原文摘句（原语言，逐字） | 截图文件 | 条件/口径/时区 | 状态 |
|---|---|---|---|---|---|---|
| B1：八家公司联合声明原文与缺口 | L1 | `https://openai.com/index/joint-statement-post-quantum-cryptography/`、`https://www.anthropic.com/news/joint-statement-post-quantum-cryptography`、`https://x.com/Cloudflare/status/2128329287031800088` | 1) OpenAI / Anthropic 官网（8 家名单）：`A joint statement from Amazon, Anthropic, Apple, Cloudflare, Google, Microsoft, OpenAI, and Oracle.` / `We strongly support the guidance issued by the U.S. government urging organizations to move to the algorithms in the National Institute of Standards and Technology (NIST) Post-Quantum Cryptography (PQC) standards and to accelerate the migration as soon as possible. We are working to support organizations and governments in implementing this change across the internet.`<br>2) Cloudflare 官方社媒帖（9 家名单，含 SpaceX）：`Joint statement from Amazon, Anthropic, Apple, Cloudflare, Google, Microsoft, OpenAI, Oracle, and SpaceX on transition to post-quantum cryptography:` | `13-pqc-joint-statement.png` | OpenAI/Anthropic 网页日期 `December 2, 2026`（未给时刻）；Anthropic 官方社媒帖发于北京 `2026-12-03 11:18:54`（UTC `03:18:54`，浏览 3,040 万）；Cloudflare 官方社媒帖发于北京 `2026-12-03 11:23:39`（UTC `03:23:39`）。声明正文仅两句，未披露具体受影响算法、攻击成本、受影响系统清单或共同强制期限，也未提及 1130 期 Anthropic 格密码论文。 | 已找到 |
| B2：ONCD/NSA/CISA 联合声明与 NSA NSS 迁移建议 | L1 | `https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662453/joint-statement-from-oncd-nsa-and-cisa-on-recent-advances-in-cryptographic-and/`、`https://www.cisa.gov/news-events/news/joint-statement-recent-advances-cryptographic-and-cybersecurity-capabilities`、`https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662430/nsa-advises-immediate-transition-to-post-quantum-cryptography-to-protect-nation/` | 1) 三机构联合声明：`Recently, American SI companies have disclosed discoveries that impact the security of some cryptography currently in use. Our current assessment, in consultation with these technology companies, is that recent SI advances do not present an immediate and widespread threat to that cryptography.`<br>2) NSA 公告：`NSA advises National Security Systems (NSS) owners, operators, and vendors to immediately accelerate the transition to post-quantum cryptography (PQC).` / `NSS owners and operators must prioritize implementation of Commercial National Security Algorithm Suite 2.0 (CNSA 2.0)` | `14-pqc-agency-risk.png` | 均标 `Dec. 2, 2026`（未给时刻）。三机构明确评估近期 SI（白宫对前沿 AI 的称呼）进展**不构成对现役加密的广泛且即时威胁**；NSA 立即加速迁移的强制对象为国家安全系统（NSS）拥有者、运营者与供应商，未点名具体论文或已发生破解。 | 已找到 |
| B3：WireGuard 创始人 Jason A. Donenfeld 邮件原文 | L2（项目创始人公开邮件） | `https://lists.zx2c4.com/pipermail/wireguard/2026-December/009817.html` | `Firstly, it seems this is as good of a time as any to mention that WireGuard has a 256-bit pre-shared key option. If you have the ability to use this, and you're worried about the implications of the various advances being made, you might consider using it.` / `Moving forward, I've already begun investigating updating the protocol for a WireGuard v2. This is not an invitation to "let's all design it in a mailing list thread" or something. Rather, this is to inform you that things are in the works.` / `When things are broken (well, hopefully before things are broken), we'll roll out new software, just like every other software issue that gets fixed.` | `15-wireguard-v2-mail.png` | 发送时刻：北京 `2026-12-03 05:05:49`（`Wed Dec 2 21:05:49 UTC 2026`）。脚注 `[1]` 链向 NSA 的 NSS 公告。只是**开始研究**更新协议（预防性工作），并未发布 WireGuard v2 规范或软件，也未称现役 WireGuard 已被破解。 | 已找到 |
| B4：社区热度、高管表态与媒体夸大实例 | L2 / L4 / L5 | `https://x.com/eastdakota/status/2128329678633287903`、`https://c.m.163.com/news/a/LD8JQRST0511D3QS.html`、`https://news.ycombinator.com/item?id=50730738`、`https://news.ycombinator.com/item?id=50736464` | 1) Cloudflare CEO Matthew Prince（北京 12-03 11:25:12，1,118 万浏览）：`Do not ignore this. Do not underestimate it. Yes, we were briefed on something. Yes, it’s a big deal. No, we can’t give you all the details yet. But it is urgent to move encrypted systems to post-quantum (maybe more appropriately called post-AI) standards.`<br>2) 网易转载 InfoQ（北京 12-03 20:53）标题：`突发！Anthropic、OpenAI等八大科技巨头罕见联合声明，HTTPS、SSH背后加密方法恐被破解` | — | HN 23:32 采样（`b-heat.json`）：NSA 公告 `50730738` 2536 分/1212 评；WireGuard 邮件 `50736464` 925 分/204 评；OpenAI 联合声明 `50740554` 433 分/399 评；Cloudflare 2027 全面后量子博文 `50744609` 336 分/178 评。 | 已找到 |

## 可能的吠点（说法 vs 证据）

1. **“HTTPS、SSH 加密方法恐被破解” vs 联合声明仅两句话、官方评估无广泛即时威胁**
   - 说法：InfoQ（网易转载，2026-12-03 20:53）标题写“八大科技巨头罕见联合声明，HTTPS、SSH背后加密方法恐被破解”。
   - 证据：科技公司联合声明全文仅两句，只表示支持加速采用 NIST 后量子标准，未披露任何具体受影响算法、攻击成本、受影响系统或共同强制完成日期（`b-openai-pqc.txt`）；三家美国网络安全机构联合声明明确写“当前评估认为近期进展不构成对现役加密的广泛且即时威胁”（`b-nsa-joint.txt`）。
2. **“八家公司”版本不一 + 听取简报却不公开细节**
   - 证据：OpenAI 与 Anthropic 网页列 8 家公司（Amazon、Anthropic、Apple、Cloudflare、Google、Microsoft、OpenAI、Oracle），Cloudflare 官方社媒帖名单多出 SpaceX 为 9 家；Cloudflare CEO 发帖称“确实听取了简报、这是大事”，但同时表示“现在还不能给出全部细节”，外界无法独立核实所谓私下披露的数学发现究竟触及哪些现役算法，也无法核实其与 1130 期 Anthropic 格密码论文的因果关系。
3. **WireGuard v2 是“开始研究”的预防性工作，不是已发布升级或已被攻破**
   - 证据：创始人 Jason A. Donenfeld 在邮件中明言“已开始研究更新协议做 WireGuard v2”（`already begun investigating`），并坦承用现有后量子原语兼顾 WireGuard 特性颇具挑战，目前没有发布新版规范或软件，也未声称现役 WireGuard 已被破解（`b-wireguard-mail.txt`）。

## 夸大说法实例

- **InfoQ（网易新闻转载）**：`https://c.m.163.com/news/a/LD8JQRST0511D3QS.html`，发布时间 `2026-12-03 20:53`（北京）。标题：`突发！Anthropic、OpenAI等八大科技巨头罕见联合声明，HTTPS、SSH背后加密方法恐被破解`。正文随后亦注明“HTTPS、SSH 首当其冲”系密码工程师 Filippo Valsorda 根据 NSA 措辞的个人技术研判，而非官方公告内容。

## 扫描说法勘误

- HTML 扫描称 NSA 帖 HN 分数“从 1538 回落到 1307”，实测 `23:32` 已达 **2536 分 / 1212 评**，持续走高。
- 扫描仅列 8 家公司，实查 Cloudflare 官方社媒帖联署名单含 SpaceX（9 家）。

## 对读者

- **普通用户**：日常浏览器、手机和常用 App 的传输加密由平台和服务端推进后量子升级，普通人目前不需要停用现有服务或手动更换加密协议。
- **自建 WireGuard 用户**：创始人 Jason Donenfeld 在公开邮件中明确给出当前可用的加固做法——开启 WireGuard 现有的 **256 位预共享密钥（PSK）** 选项（通过安全离线方式预共享，或在已建立的隧道内跑后量子密钥交换后填入 PSK 槽，部分 VPN 服务商已在采用）（`b-wireguard-mail.txt`）。
