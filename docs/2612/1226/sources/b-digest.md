# b 组取证索引（barking digest，2026-12-28T00:24:24+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| congress-hr11301 | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://www.congress.gov/bill/119th-congress/house-bill/11301 |
| govinfo-hr11301-ih | ok | `b-govinfo-hr11301-ih.txt`（11 KB） | https://www.govinfo.gov/content/pkg/BILLS-119hr11301ih/xhtml/BILLS-119hr11301ih.html |
| govinfo-hr11301-ih-pdf | ok | `b-govinfo-hr11301-ih-pdf.txt`（41 KB） | https://www.govinfo.gov/content/pkg/BILLS-119hr11301ih/pdf/BILLS-119hr11301ih.pdf |
| thenewstack-trace | blocked：HTTP/1.1 403 Forbidden；Cloudflare 质询（cf-mitigated: challenge）；Cloudflare 质询（含 _cf_chl_opt） | — | https://thenewstack.io/trace-act-chinese-open-weight/ |
| fftf-trace | ok | `b-fftf-trace.txt`（5 KB） | https://www.fightforthefuture.org/actions/trace-act |
| osaidefense | ok | `b-osaidefense.txt`（11 KB） | https://osaidefense.org/ |
| hn-51068225 | ok | `b-hn-51068225.txt`（41 KB） | https://news.ycombinator.com/item?id=51068225 |
| gottheimer-release | failed：HTTP/1.1 404 Not Found | — | https://gottheimer.house.gov/posts/release-gottheimer-moolenaar-introduce-bipartisan-legislation-to-stop-cybercriminals-from-using-open-source-ai-hacking-tools |
| biomedupdate-trace | ok | `b-biomedupdate-trace.txt`（33 KB） | https://www.biometricupdate.com/202612/us-bill-would-require-identity-checks-to-download-certain-ai-models |
| hn-51070257 | ok | `b-hn-51070257.txt`（38 KB） | https://news.ycombinator.com/item?id=51070257 |
| uscode-18741 | failed：HTTP/1.1 404 Not Found | — | https://uscode.house.gov/view.xhtml?req=granuleid:USC-prelim-title42-section18741&num=0&edition=prelim |
| fftf-statement | ok | `b-fftf-statement.txt`（5 KB） | https://www.fightforthefuture.org/news/2026-12-15-statement-congress-is-trying-to-kill-open-source-we-wont-let-them |
| osai-who | ok | `b-osai-who.txt`（9 KB） | https://osaidefense.org/who-we-are/ |
| globenewswire-osai | blocked：HTTP/1.1 403 Forbidden | — | https://www.globenewswire.com/news-release/2026/12/14/3421079/0/en/open-source-ai-defense-launches-to-keep-ai-open-affordable-and-in-everyone-s-hands.html |
| osai-campaign-trace | ok | `b-osai-campaign-trace.txt`（13 KB） | https://osaidefense.org/campaigns/stop-the-trace-act/ |
| osai-about | ok | `b-osai-about.txt`（9 KB） | https://osaidefense.org/about/ |
| osai-tracker-trace | ok | `b-osai-tracker-trace.txt`（18 KB） | https://osaidefense.org/policy-tracker/us-119-hr-11301/ |
| billstatus-119hr11301 | ok | — | https://www.govinfo.gov/bulkdata/BILLSTATUS/119/hr/BILLSTATUS-119hr11301.xml |
| uscode-18741-gov | ok | `b-uscode-18741-gov.txt`（24 KB） | https://www.govinfo.gov/content/pkg/USCODE-2024-title42/html/USCODE-2024-title42-chap162-subchapII-sec18741.htm |
| uscode-4872-gov | ok | `b-uscode-4872-gov.txt`（11 KB） | https://www.govinfo.gov/content/pkg/USCODE-2024-title10/html/USCODE-2024-title10-subtitleA-partV-subpartI-chap385-subchapIII-sec4872.htm |
| osai-press | ok | `b-osai-press.txt`（8 KB） | https://osaidefense.org/resources/press/ |
| osai-github | ok | `b-osai-github.txt`（10 KB） | https://github.com/OSAIDefense |
| gottheimer-release-wayback | ok | `b-gottheimer-release-wayback.txt`（8 KB） | http://web.archive.org/web/20261217035323/https://gottheimer.house.gov/posts/release-gottheimer-moolenaar-introduce-bipartisan-legislation-to-stop-cybercriminals-from-using-open-source-ai-hacking-tools |

热度：`docs/2612/1226/sources/b-heat.json`

## 命中

### 「TRACE Act」（别名：11301、Gottheimer、Moolenaar）

- `b-biomedupdate-trace.txt`（11 处，列前 3）
  - 244：The TRACE Act [https://www.govinfo.gov/content/pkg/BILLS-119hr11301ih/xht…
  - 252：The TRACE Act would extend similar principles to another way of acquiring…
  - 274：The TRACE Act would impose federally mandated user registration requireme…
- `b-fftf-statement.txt`（2 处）
  - 49：…26, Reps. Josh Gottheimer and John Moolenaar introduced the TRACE Act [https://www.congress.gov/bill/119th-congress/house-bill/11…
  - 53：“The TRACE Act’s authors claim it is necessary to stop foreign hackers, bu…
- `b-fftf-trace.txt`（5 处，列前 3）
  - 1：Tell Congress: Don’t Help Big AI Kill Open Source, Stop The TRACE Act
  - 3：Tell Congress: Don’t Help Big AI Kill Open Source, Stop The TRACE Act
  - 5：…e to open source software anonymously. The newly introduced TRACE Act (read the text here [https://www.congress.gov/bill/119th-co…
- `b-gottheimer-release-wayback.txt`（27 处，列前 3）
  - 1：RELEASE: Gottheimer, Moolenaar Introduce Bipartisan Legislation to Stop Cybercr…
  - 5：33 captures [/web/20261217035323*/https://gottheimer.house.gov/posts/release-gottheimer-moolenaar-introduce-bipa…
  - 30：…eb/20261217035323/http://web.archive.org/screenshot/https://gottheimer.house.gov/posts/release-gottheimer-moolenaar-introduce-bipa…
- `b-govinfo-hr11301-ih-pdf.txt`（24 处，列前 3）
  - 8：… H. R. 11301
  - 18：… Mr. GOTTHEIMER (for himself and Mr. MOOLENAAR) introduced the following
  - 34：… 4 This Act may be cited as the ‘‘TRACE Act’’.
- `b-govinfo-hr11301-ih.txt`（4 处，列前 3）
  - 1：H. R. 11301 (Introduced-in-House)
  - 7：H. R. 11301
  - 15：Mr. Gottheimer (for himself and Mr. Moolenaar) introduced the following bi…
- `b-hn-51068225.txt`（5 处，列前 3）
  - 358：Notes on the TRACE Act
  - 360：Amodei wants to destroy open LLMs through the TRACE Act?
  - 497：The dipshits behind this are: Democratic Rep. Josh Gottheimer and Republican Rep. John Moolenaar
- `b-osai-campaign-trace.txt`（9 处，列前 3）
  - 145：The TRACE Act would make people hand over personal details before downloa…
  - 155：…sh Gottheimer and John Moolenaar introduced H.R. 11301, the TRACE Act. Sites that host covered AI models would have to collect a …
  - 173：… or write your U.S. representative. Ask them to oppose H.R. 11301 as written, and not to support the same ID and registration…
- `b-osai-tracker-trace.txt`（12 处，列前 3）
  - 1：H.R. 11301: TRACE Act | OSAI Defense
  - 143：TRACE Act
  - 145：H.R. 11301Proposed: not lawIn committee
- `b-osaidefense.txt`（3 处）
  - 226：FederalHouseH.R. 11301Proposed
  - 228：TRACE Act
  - 231：[/policy-tracker/us-119-hr-11301/]

### 「foreign entity of concern」（别名：derived from、fine-tuning、distilling、merging、quantizing）

- `b-biomedupdate-trace.txt`（3 处）
  - 190：… ID [https://www.biometricupdate.com/202412/navigating-the-emerging-apac-market-for-digital-id]
  - 276：…els, agents, and specified tools developed or provided by a foreign entity of concern, as well as certain derivatives of foundation models origin…
  - 282：…he legislation expressly encompasses models derived through fine-tuning, distillation, merging, quantization, or other modification…
- `b-govinfo-hr11301-ih-pdf.txt`（6 处，列前 3）
  - 99：… 13 mation derived from registration information, to—
  - 281：… 13 (ii) derived from a foundation model
  - 314：… 10 (8) DERIVED FROM.—The term ‘‘derived from’’,
- `b-govinfo-hr11301-ih.txt`（6 处，列前 3）
  - 52：…rm may not use registration information, or any information derived from registration information, to—
  - 126：(i) developed or provided by a foreign entity of concern; or
  - 128：… derived from a foundation model developed or provided by a foreign entity of concern; and
- `b-osai-campaign-trace.txt`（4 处，列前 3）
  - 155：…ave to give a government ID. The bill covers models from a "foreign entity of concern" and anything derived from them. It is in the House Energy …
  - 161：ArgumentThe bill reaches models built from a covered one by fine-tuning, merging or quantizing, whoever did the work, so an America…
  - 198：It covers anything derived from a covered model, so versions built by American developers c…
- `b-osai-tracker-trace.txt`（8 处，列前 3）
  - 165：…weights. A covered model is one developed or provided by a 'foreign entity of concern' (as defined in 42 U.S.C. 18741(a)), or derived from such a…
  - 175：…also reaches models built from a foreign-developed model by fine-tuning, distilling, merging or quantizing, whoever did the work. A…
  - 183：…(govinfo), read with 42 U.S.C. 18741(a) for the meaning of 'foreign entity of concern'.
- `b-osaidefense.txt`（1 处）
  - 183：…odelsPractical posts: running a model on your own hardware, fine-tuning for a job, hosting, costs, and stories from businesses and …
- `b-uscode-18741-gov.txt`（6 处，列前 3）
  - 45：(5) Foreign entity of concern
  - 47：The term "foreign entity of concern" means a foreign entity that is—
  - 139：… not use battery material supplied by or originating from a foreign entity of concern; and

### 「50,000」（别名：10,000、2 years、30 days、10 business days）

- `b-biomedupdate-trace.txt`（2 处）
  - 290：Platforms could face fines of up to $50,000 per violation, while users knowingly providing false inform…
  - 328：…and the Commerce secretary would have to be notified within 30 days of discovering unauthorized access.
- `b-govinfo-hr11301-ih-pdf.txt`（4 处，列前 3）
  - 131：… 9 ing to a user not later than 2 years after the ac-
  - 176：… 18 $50,000 per violation.
  - 179：… 21 shall be fined up to $10,000 per violation.
- `b-govinfo-hr11301-ih.txt`（5 处，列前 3）
  - 64：… registration information relating to a user not later than 2 years after the account of the user on the platform was last acce…
  - 74：(8) BREACH NOTIFICATION.—Not later than 30 days after discovering unauthorized access to registration infor…
  - 84：…platform in violation of this section shall be fined up to $50,000 per violation.
- `b-osai-tracker-trace.txt`（5 处，列前 3）
  - 161：…years after the account was last accessed. Fines run up to $50,000 per violation for platforms and up to $10,000 per violation…
  - 205：…ly gives false registration information can be fined up to $10,000 per violation. (2(d)(2))
  - 209：…ties as a large one. A violation can bring a fine of up to $50,000. (2(f)(6); 2(d)(1))
- `b-uscode-18741-gov.txt`（7 处，列前 3）
  - 119：(i) $50,000,000 for an eligible entity carrying out 1 or more projects …
  - 123：(iii) $50,000,000 for an eligible entity carrying out 1 or more projects …
  - 185：(i) $50,000,000 for an eligible entity carrying out 1 or more projects …
