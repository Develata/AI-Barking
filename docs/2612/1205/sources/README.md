# 1205 期来源索引

期号：1204 + 1 = 1205（北京时间 2026-12-06 制作）。派工单 `.handoff/2026-12-06-1205-evidence.md`（`barking handoff` 生成时按美东写成 12-05，主执行方按本机 +08 改名并改正时区一句）。A 组（加密联合声明）为第一条主帖，B 组（Doomers）为第二条，C 组为速览。取证细节见 `evidence-a.md`、`evidence-b.md`、`evidence-c.md` 与 `capture-log-a.md`、`capture-log-b.md`、`capture-log-c.md`；抓取记录 `a-fetch-log.jsonl`、`b-fetch-log.jsonl`、`c-fetch-log.jsonl`，截图记录 `a-shots-log.jsonl`、`b-shots-log.jsonl`。

## 主帖一：OpenAI 与 Anthropic 密码学联合声明（A 组）

- 联合声明：`https://www.anthropic.com/news/joint-statement-cryptography`（`a-anthropic-joint.*`；图 `01`、`02`）、`https://openai.com/index/joint-statement-recent-advances-cryptography/`（`a-openai-joint.*`）
- 后量子联合声明（背景）：`a-anthropic-pqc.*`、`a-openai-pqc.*`；CISA 联合声明 `a-cisa-joint.*`；英国 NCSC `a-ncsc-site.*`、`a-therecord-ncsc.*`
- NSA 公告：PDF 原件 `a-nsa-csa.pdf`（直连 403，A 组改用 opencli 在已打开的 PDF 页内取字节）→ `a-nsa-csa.txt`（图 `09-nsa-csa-curves.png`）；全文无 `P-256`、`25519`
- Chrome：`https://blog.google/security/keeping-https-connections-safe-in-chrome/`（`a-chrome-blog.*`；图 `05`、`10`）
- Let's Encrypt：`a-letsencrypt.*`（图 `07`）；OpenSSH 提交与发布说明：`a-openssh-*`（图 `06`、`11`）
- 匿名来源与转述：NBC `a-nbc-original.*`（图 `04`）、`a-nbc-anthropic-attack.*`、雅虎转载 `a-yahoo-nbc.*`；Schneier `a-schneier-nsa.*`（图 `03`、`09-schneier-implies-break.png`）
- 推论与评论：Valsorda `a-valsorda.*`、Rogers `a-rogers.*`、John D. Cook `a-johndcook.*`、int08h（附录由 AI 整理，已逐条对一手来源）`a-int08h-post.*`、Goldwasser 专栏 `a-fortune-goldwasser.*`
- P=BQP 传闻与否认（未入正文）：`a-signal-engine.*`、`a-thedecoder.*`、`a-officechai.*`、`a-x-*.json`
- 中文报道：财联社稿（21财经转载）`a-cn-21jingji-p256.*`（图 `08`）、21世纪经济报道 `a-cn-21jingji-joint.*`（图 `12`）、`a-cn-163-p256.*`、`a-cn-thepaper-joint.*`、`a-cn-sina-joint.*`、`a-cn-sohu-joint.*`、`a-cn-appinn.*`、`a-cn-abmedia.*`、`a-sina-cj.*`
- 热度：`a-heat.json`、`ah-*`、`ai-*`

## 主帖二：Doomers AI 付费发布（B 组）

- 博文：`https://tornikeo.com/your-attention-costs-100k/`（`b-blog.*`；图 `13`、`20`–`22`）
- Doomers 官网：报价页 `https://doomers.ai/guides/ai-marketing-agency`（`b-ds-rates.*`；图 `14`）、首页 `b-ds-home.*`（图 `16`）、FAQ `b-faq.*`（图 `17`、`23`）、案例页 `b-work.*`、`b-cs-*`（图 `18`）、发布页 `b-ln-*`、服务页 `b-svc-launch.*`、`b-playbook.*`、`b-terms.*`、`b-facts.*`、`b-about.*`、指南 `b-g-*`、`b-update-dec.*`、创作者报价 `b-ds-creator-rates.*`
- 网页存档：CDX 索引 `b-cdx.json`；快照 `b-wb-*`（10 月 10 日报价页 `b-wb-agency-20261010013135.*`，图 `15`）
- 论坛：HN `https://news.ycombinator.com/item?id=50772169`（`b-hn-*.json`）；“至少10万”出处 cootsnuck 评论 `b-hn-cootsnuck*.json`
- 社媒帖：fxtwitter 公开 JSON `b-fx-*.json`（图 `19`、`24`）
- 平台与监管规则：X 付费合作政策 `b-x-policy.txt`（直连 403，B 组用 opencli 取正文，已删去页头登录账号行）；美国 16 CFR 255 `b-ftc-ecfr255.*`
- 转载报道：`b-m-*`
- 热度：`b-heat.json`

## 速览（C 组）

- 微软 MAI-Transcribe-2.5：`https://microsoft.ai/news/mai-transcribe-2-5/`（`c-c-mai-news.*`）、`c-c-mai-model.*`
- Hatchery：`https://hatchery.build/blog/the-bitter-lesson-for-agent-memory`（`c-c-hatchery.*`）
- Freehand：`https://arxiv.org/abs/2612.02442`（`c-c-arxiv-freehand.*`）、`c-c-freehand.*`
- Pipedream 与 Perplexity：状态页 `c-c-pipedream-status.*`、`c-c-perplexity-status.*`
- 巴西判决：Folha 英文版 `c-c-folha.*`（原页含无效 UTF-8 字节，C 组替换解码后转出 `c-c-folha-replaced.txt`，见 `capture-log-c.md`）、葡文版 `c-c-pt-folha-eq.*`、La Voz de Galicia `c-c-lavoz.*`
- 克雷研究所：`https://www.claymath.org/news/millennium-prize-problems-update/`（`c-c-clay-update.*`）、`c-c-clay-podcast.*`、`c-c-clay-rules.*`、`c-c-numberphile.*`、腾讯新闻 `c-c-qq-clay.*`
- 已存档未入选：METR 趋势说明（`c-c-metr.*`，与扫描所给对比口径不一）、Claude 无人机博文（`c-c-drone.*`）、公安部相关报道（`c-c-sina-police.*`，Develata 终审决定不收）
- 热度：`c-heat.json`、`c2-heat.json`、`c3-heat.json`、`c4-heat.json`、`c-hn-*.json`

## 隐私处理

- `c-c-drone.txt` 第 80 行博文作者的公开邮箱已替换为占位符（原件 HTML 只存 OpenList）；`capture-log-c.md` 中的本机绝对路径改为仓库相对路径。
- `b-x-policy.txt` 页头的本机登录账号行已由 B 组删除（见 `capture-log-b.md`）。

## 收尾删除

取证组列出的失败与废弃文件已删（2026-12-07）：`a-anthropic-rss.xml`（404）、`a-heat.json`（空结果）、`ar-heat.json`（Reddit 被拦截）、`a-x-shkreli2.json`（500）、`a-schneier-search.*`（博客首页，未用）、`a-ifanr.*`、`a-cn-ifanr-joint.*`（500）、`a-openssh-release107.*`、`a-openssh-mldsa-commit.*`（404）、`a-theinformation.*`（付费墙 403）、`a-nsa-adv.*`、`a-nsa-csa-pdf.*`（403 页，PDF 原件已另取）、`b-ds-cases.*`（404）、`c-hn-50772169.json`、`c-hn-50776000.json`（误取的 HN 条目）、`images/03-schneier-p256.png`（被 `03-schneier-p256-full.png` 取代）、`a-openai-rss.xml`（861 KB 全量 RSS，两条联合声明条目已摘入 `a-openai-rss-item.txt`）。`b-x-paid-help.*`（Cloudflare 挑战页）因 `evidence-b.md` 引用而保留。
