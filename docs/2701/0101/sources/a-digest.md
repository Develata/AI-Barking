# a 组取证索引（barking digest，2027-01-01T20:50:36+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| a-sift-support | ok | `a-a-sift-support.txt`（6 KB） | https://support.claude.com/en/articles/19350237-chat-titles-and-location-data-erroneously-shared-with-our-fraud-prevention-provider |
| bellamy-readme | ok | `a-bellamy-readme.txt`（4 KB） | https://raw.githubusercontent.com/DavidBellamy/claude-sift-beacon-evidence/main/README.md |
| trust-subprocessors | blocked：正文过短（20 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://trust.anthropic.com/subprocessors |
| bellamy-repo-api | ok | — | https://api.github.com/repos/DavidBellamy/claude-sift-beacon-evidence |
| post-en-163 | ok | `a-post-en-163.txt`（40 KB） | https://www.163.com/dy/article/LFI9A9420511B8LM.html |
| umber-finch | ok | `a-umber-finch.txt`（10 KB） | https://support.claude.com/en/articles/19289096-removing-a-fraud-prevention-test-from-claude |
| sina-post-cn | ok | `a-sina-post-cn.txt`（2 KB） | https://wap.cj.sina.cn/pc/7x24/5314362 |
| toms-sift | ok | `a-toms-sift.txt`（52 KB） | https://www.tomshardware.com/tech-industry/cyber-security/claude-desktop-sent-plaintext-chat-titles-to-third-party-tracker-sift-through-a-cloaked-subdomain-telemetry-included-hardware-details-timestamps-and-chat-urls-with-zero-exemptions-for-enterprise-customers |
| bi-sift | ok | `a-bi-sift.txt`（12 KB） | https://www.businessinsider.com/anthropic-collected-sent-user-data-to-vendor-for-2-years-2026-12 |
| cnyes-sift | ok | `a-cnyes-sift.txt`（10 KB） | https://news.cnyes.com/news/id/6711115 |
| sohu-sift | ok | `a-sohu-sift.txt`（9 KB） | https://www.sohu.com/a/1122718034_130887 |
| ifeng-sift | ok | `a-ifeng-sift.txt`（5 KB） | https://news.ifeng.com/c/8zKrAAJuzJj |
| aihot-hot | ok | `a-aihot-hot.txt`（10 KB） | https://aihot.news/hot |
| aihot-home | ok | `a-aihot-home.txt`（15 KB） | https://aihot.news/ |
| huxiu-sift | failed：未取得响应：请求失败：超时（预算不足，未重试） | — | https://www.huxiu.com/article/4919096.html |
| bi-apology | ok | `a-bi-apology.txt`（13 KB） | https://www.businessinsider.com/anthropic-staffer-apology-claude-desktop-test-2026-12 |
| story-sift | ok | `a-story-sift.txt`（4 KB） | https://aihot.news/story/495b3317-b5db-4630-aea2-d05b6bd04e6f |
| story-apology | ok | `a-story-apology.txt`（3 KB） | https://aihot.news/story/04dfcb3a-9bea-416c-a139-98388dbd2128 |
| huxiu-sift-b | ok | `a-huxiu-sift-b.txt`（14 KB） | https://www.huxiu.com/article/4919096.html |
| aihot-item-apology | ok | `a-aihot-item-apology.txt`（4 KB） | https://aihot.news/items/th0gh5mso7daz27hdl1hs9fve |
| fx-anthropic-2138823724597948788 | ok | — | https://api.fxtwitter.com/AnthropicAI/status/2138823724597948788 |
| hn-item-51141937 | ok | — | https://hn.algolia.com/api/v1/items/51141937 |
| hn-item-51141938 | ok | — | https://hn.algolia.com/api/v1/items/51141938 |
| hn-item-51130170 | ok | — | https://hn.algolia.com/api/v1/items/51130170 |
| hn-item-51128617 | ok | — | https://hn.algolia.com/api/v1/items/51128617 |
| hn-item-51143717 | ok | — | https://hn.algolia.com/api/v1/items/51143717 |
| hn-item-51134890 | ok | — | https://hn.algolia.com/api/v1/items/51134890 |

热度：`docs/2701/0101/sources/a-heat.json`

## 命中

### 「Sift」（别名：Sift Science）

- `a-a-sift-support.txt`（5 处，列前 3）
  - 52：… unintentionally sent chat, project, and artifact titles to Sift, a vendor we use to detect fake accounts and fraud. In some…
  - 54：What was shared with Sift included:
  - 56：…ote prompts word-for-word, and be edited by users directly. Sift has assured us it does not use this title data to train its…
- `a-aihot-hot.txt`（2 处）
  - 124：Anthropic 承认错误向 Sift 共享用户信息 [/story/495b3317-b5db-4630-aea2-d05b6bd04e6f]
  - 126：Anthropic 承认错误地向欺诈防控服务商 Sift 共享了聊天标题、网页地址和位置等本无必要提供的用户信息，最早可追溯至 2024 年 6 月。Anthropic 正为所…
- `a-bellamy-readme.txt`（10 处，列前 3）
  - 1：# Raw Claude Desktop Cache Evidence: Sift Science (`s-cdn.anthropic.com`)
  - 3：…aude/Cache/Cache_Data`) showing third-party fraud tracker **Sift Science** loaded via CNAME cloaking (`s-cdn.anthropic.com` …
  - 5：> **Context:** Anthropic lists Sift on its public Subprocessor List for *"Fraud and abuse detec…
- `a-bi-sift.txt`（2 处）
  - 239：…ome users, Anthropic said it "unintentionally" sent data to Sift, a vendor it uses to detect fake accounts and fraud. That i…
  - 241："Sift doesn't need all of this data, and we shouldn't have sent i…
- `a-cnyes-sift.txt`（5 处，列前 3）
  - 123：2.公司被指將用戶資料誤傳Sift，並在Claude桌面版部署隱藏掃描程式，引發集體訴訟。
  - 151：其中一起爭議涉及Anthropic將部分Claude用戶資料傳送給反詐欺服務商Sift。根據Claude官網說明，Sift主要協助辨識虛假帳戶及詐欺行為，但Anthropic承認，供應商並不需要取得所有遭傳…
  - 155：…laude自動產生的簡短摘要，但部分標題可能直接引用用戶輸入的提示詞，而且用戶也能自行修改。不過，完整對話內容並未傳送給Sift。Sift則向Anthropic保證，不會利用這些標題資料訓練模型。
- `a-huxiu-sift-b.txt`（14 处，列前 3）
  - 33：**Anthropic承认，因反欺诈将用户聊天标题等敏感信息误发给Sift长达两年半，并部署超范围设备检测，波及企业客户，暴露AI隐私风险。**
  - 37：**1. Sift数据共享持续两年半且覆盖企业客户**
  - 39：2024年6月至2026年12月，聊天标题、项目名和Artifacts标题被发往Sift，网页与桌面端所有订阅方案均受影响，含企业客户。
- `a-ifeng-sift.txt`（1 处）
  - 71：…至2026年12月，该公司将旗下AI产品Claude网页端和桌面端用户的聊天标题、项目标题等信息发送给第三方反欺诈服务商Sift，就连企业版用户也未能幸免。
- `a-sohu-sift.txt`（6 处，列前 3）
  - 1：Anthropic工程主管道歉：承认隐私处理失误，正在审查数据收集做法_Claude_用户_Sift
  - 38：Claude官网披露，聊天、项目和Artifact标题被意外发送给反欺诈供应商Sift，少数情况下还涉及移动端位置数据。部分产品受影响的时间最早可追溯至2024年6月。Anthropic称不应发送这些数据，…
  - 67：Claude官网的说明显示，Sift是Anthropic用于识别虚假账户和欺诈行为的供应商。Anthropic承认，Sift并不需要上述全部数据，公司本不应…
- `a-story-sift.txt`（9 处，列前 3）
  - 1：Anthropic 承认错误向 Sift 共享用户信息 · AIHOT
  - 25：Anthropic 承认错误向 Sift 共享用户信息
  - 31：Anthropic 承认错误向 Sift 共享用户信息
- `a-toms-sift.txt`（28 处，列前 3）
  - 1：…e Desktop sent plaintext chat titles to third-party tracker Sift through a cloaked subdomain — telemetry included hardware d…
  - 235：…e-desktop-sent-plaintext-chat-titles-to-third-party-tracker-sift-through-a-cloaked-subdomain-telemetry-included-hardware-det…
  - 239：…e-desktop-sent-plaintext-chat-titles-to-third-party-tracker-sift-through-a-cloaked-subdomain-telemetry-included-hardware-det…

### 「2024」（别名：2026）

- `a-a-sift-support.txt`（5 处，列前 3）
  - 58：Claude on the web and Claude Desktop, all plans: June 2024 to December 2026
  - 60：Claude Code on the web: January to May 2026
  - 62：Claude Code on Claude Desktop: January to December 2026
- `a-aihot-home.txt`（5 处，列前 3）
  - 21：…beian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 103：2026年12月31日
  - 148：2026年12月30日
- `a-aihot-hot.txt`（3 处）
  - 21：…beian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 110：OpenAI 确认，Codex 应用在 2026 年 6 月的一次更新中引入 bug，导致分析功能关闭后仍会把本地代码变更上传到服务器。OpenAI 员工 Tibo 称…
  - 126：…ropic 承认错误地向欺诈防控服务商 Sift 共享了聊天标题、网页地址和位置等本无必要提供的用户信息，最早可追溯至 2024 年 6 月。Anthropic 正为所有用户修复该问题，移动端需更新至 1.260709 或更高版本，网页版与 Cla…
- `a-aihot-item-apology.txt`（2 处）
  - 21：…beian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 66：… day for this (NYE), but I wanted to share while it’s still 2026 (somewhere). We have a lot to do together in 2027. Thanks f…
- `a-bellamy-readme.txt`（2 处）
  - 15：…955d269728b92145d0c` | Raw `HTTP/1.1 200` beacon response (`2026-09-11 20:46:34 GMT`) from `https://s-cdn.anthropic.com/imag…
  - 16：…c75ebd5f` | Raw cached `https://s-cdn.anthropic.com/s.js` (`2026-11-24`, gzip-compressed Sift script bundling `fingerprintjs…
- `a-bi-apology.txt`（9 处，列前 3）
  - 208：2026-12-29T16:30:54.584Z
  - 216：…insider.com%2Fanthropic-staffer-apology-claude-desktop-test-2026-12&]
  - 224：…2Fbi%2Fpost%2Fanthropic-staffer-apology-claude-desktop-test-2026-12&af_force_deeplink=true&is_retargeting=true&deep_link_val…
- `a-bi-sift.txt`（7 处，列前 3）
  - 216：…%2Fanthropic-collected-sent-user-data-to-vendor-for-2-years-2026-12&]
  - 224：…%2Fanthropic-collected-sent-user-data-to-vendor-for-2-years-2026-12&af_force_deeplink=true&is_retargeting=true&deep_link_val…
  - 231：…any now says affected some Claude users' data going back to 2024.
- `a-cnyes-sift.txt`（5 处，列前 3）
  - 153：…外分享的資訊包括聊天、專案及Artifact標題，少數情況還涉及行動裝置的位置資料。部分產品受到影響的期間，最早可追溯至2024年6月。
  - 157：…面，Anthropic表示，只有少數用戶受到影響。如果用戶曾授權Claude行動應用程式取得位置資訊，在2025年9月至2026年7月期間發布的部分應用程式版本中，Sift可能取得設備位置資料。
  - 167：兩名Claude付費用戶於2026年12月30日透過Hall Attorneys律師事務所，向美國加州北區聯邦地方法院提起擬議中的全國性集體訴訟，指控An…
- `a-huxiu-sift-b.txt`（7 处，列前 3）
  - 39：2024年6月至2026年12月，聊天标题、项目名和Artifacts标题被发往Sift，网页与桌面端所有订阅方案均受影响，含企…
  - 99：从 2026 年 12 月 15 日到 27 日，Anthropic 在部分 Claude 桌面客户端上开展了一项反欺诈测试。根据设…
  - 121：2026 年的最后一天，AI 研究人员 David Bellamy 在 X 上公布了自己的发现。
- `a-ifeng-sift.txt`（3 处）
  - 71：根据Anthropic公布的情况，从2024年6月至2026年12月，该公司将旗下AI产品Claude网页端和桌面端用户的聊天标题、项目标题等信息发送给第三方反欺诈…
  - 79：2026年12月底，有软件开发者发现，Claude桌面客户端内置了一个此前未公开的设备检测模块。在离线测试中，该模块执行了153…
  - 87：事实上，Anthropic在数据获取问题上早有斑斑劣迹。2026年7月，美国一家联邦法院最终批准了一项15亿美元（约合100亿元人民币）的版权侵权和解协议，涉及该公司从盗版网站下载的近…
- `a-post-en-163.txt`（42 处，列前 3）
  - 279：风波源于Anthropic在2026年12月15日至27日期间开展的一项内部测试。为了打击账户欺诈和倒卖行为，Anthropic在测试中引入了设备指纹识别代…
  - 293：… day for this (NYE), but I wanted to share while it’s still 2026 (somewhere). We have a lot to do together in 2027. Thanks f…
  - 312：雷科技 2026-07-21 22:11:33
- `a-sina-post-cn.txt`（1 处）
  - 11：…加在这一领域的人员配置和基础设施投入，避免再出现这一整类问题。今天（除夕）来发布这些内容有点不合时宜，但我想趁现在还是 2026 年（在某些地方）时分享出来。2027 年，我们还有很多事情要一起完成。感谢大家今年的所有反馈与支持。期待 2027 年…
- `a-sohu-sift.txt`（3 处）
  - 38：…和Artifact标题被意外发送给反欺诈供应商Sift，少数情况下还涉及移动端位置数据。部分产品受影响的时间最早可追溯至2024年6月。Anthropic称不应发送这些数据，正在修复问题，Sift也在配合删除。
  - 53：Patil的道歉帖发布于跨年夜。他称这个发帖日子有些特别，但希望趁世界上某些地方还处于2026年时把情况告诉用户。他同时感谢用户一年来的反馈与合作，并表示2027年双方还有很多事情要一起做。
  - 77：官网称位置数据的分享属于少数情况。如果用户曾向Claude移动应用授予位置权限，在2025年9月至2026年7月间发布的应用版本上，Sift可能收集了设备位置。
- `a-story-apology.txt`（1 处）
  - 21：…beian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
- `a-story-sift.txt`（3 处）
  - 21：…beian.mps.gov.cn/#/query/webSearch?code=11010502063419]京ICP备2026012723号-5 [https://beian.miit.gov.cn/]
  - 41：…opic] 承认错误地向欺诈防控服务商 Sift 共享了聊天标题、网页地址和位置等本无必要提供的用户信息，最早可追溯至 2024 年 6 月。Anthropic 正为所有用户修复该问题，移动端需更新至 1.260709 或更高版本，网页版与 Cla…
  - 64：…ropic 承认错误地向欺诈防控服务商 Sift 共享了聊天标题、网页地址和位置等本无必要提供的用户信息，最早可追溯至 2024 年 6 月。Anthropic 正为所有用户修复该问题，移动端需更新至 1.260709 或更高版本，网页版与 Cla…
- `a-toms-sift.txt`（6 处，列前 3）
  - 1413：…-here-are-some-last-minute-digital-gift-ideas-for-christmas-2026-for-the-techie-in-your-life]
  - 1417：…w.tomshardware.com/desktops/gaming-pcs/best-ram-combo-deals-2026-make-pc-builds-and-upgrades-more-affordable-with-the-best-r…
  - 1451：31 December 2026
- `a-umber-finch.txt`（1 处）
  - 60：…een banned or live in regions we don't support. In December 2026, we ran a test designed to help us better identify the acco…

### 「chat titles」（别名：location）

- `a-a-sift-support.txt`（6 处，列前 3）
  - 1：Chat titles and location data erroneously shared with our fraud prevent…
  - 44：…support.claude.com/en/collections/4078534-privacy-and-legal]Chat titles and location data erroneously shared with our fraud prevent…
  - 46：Chat titles and location data erroneously shared with our fraud prevent…
- `a-bellamy-readme.txt`（1 处）
  - 3：…m` → `b-0.hexagon-cdn.com`) and receiving plaintext private chat titles alongside account UUIDs and device fingerprints.
- `a-toms-sift.txt`（6 处，列前 3）
  - 1：Claude Desktop sent plaintext chat titles to third-party tracker Sift through a cloaked subdomain — t…
  - 1441：Claude Desktop sent plaintext chat titles to third-party tracker Sift through a cloaked subdomain — t…
  - 1453：The company stopped sharing chat titles with Sift after a recent Claude Desktop update.
- `a-umber-finch.txt`（1 处）
  - 141：Chat titles and location data erroneously shared with our fraud prevent…
