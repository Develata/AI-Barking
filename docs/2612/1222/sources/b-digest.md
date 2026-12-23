# b 组取证索引（barking digest，2026-12-24T02:09:31+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| jfrog-leaderboardcoup | ok | `b-jfrog-leaderboardcoup.txt`（75 KB） | https://research.jfrog.com/post/leaderboardcoup-skills-sh-campaign-windows-infostealer/ |
| vercel-bulletin | ok | `b-vercel-bulletin.txt`（8 KB） | https://vercel.com/kb/bulletin/security-bulletin-malicious-agent-skills-listed-on-skills-sh |

## 命中

### 「10,000」（别名：3,778、6,247、349、4,628、Azure-upgrade、Gen Agent Trust Hub）

- `b-jfrog-leaderboardcoup.txt`（17 处，列前 3）
  - 57：About 10,000 malicious skills in total, made up of:
  - 59：3,778 fake skills on 33 free surge.sh sites. They filled the top …
  - 61：6,247 skills in 488 GitHub -kit repositories. We read the helper …

### 「surge.sh」（别名：-kit、Safe、malicious）

- `b-jfrog-leaderboardcoup.txt`（123 处，列前 3）
  - 1：…rdCoup - Massive skills.sh campaign uses 8,000+ “top rated” malicious skills to deliver a Windows infostealer - JFrog Security Re…
  - 27：…rdCoup - Massive skills.sh campaign uses 8,000+ “top rated” malicious skills to deliver a Windows infostealer
  - 31：…s.sh directory. The operator published the skills from free surge.sh sites, made them look popular, and pushed them to the top o…
- `b-vercel-bulletin.txt`（7 处，列前 3）
  - 1：Security bulletin: Malicious agent skills listed on skills.sh | Vercel Knowledge Base
  - 159：Security bulletin: Malicious agent skills listed on skills.sh
  - 161：Learn how to check whether you installed a malicious agent skill listed on skills.sh and what to do if you find …
