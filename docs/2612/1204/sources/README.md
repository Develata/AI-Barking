# 1204 期来源索引

期号：1203 + 1 = 1204（北京时间 2026-12-05 制作）。派工单 `.handoff/2026-12-05-1204-evidence.md`（`barking handoff` 生成时按美东写成 12-04，主执行方按本机 +08 改名并改正时区一句）。派工单 A 组（OpenAI 数学双案）在正文为第二条主帖，B 组（Andon）为第一条。

## 主帖一：Andon Labs Make Me a Million-Bench（B 组）

- 原页：`https://andonlabs.com/evals/mmm-bench`（`b-mmm-page.*`；图 `13`–`24-mmm-*.png`）
- 官方帖：Andon Labs 官方账号 2026-12-05 08:57 北京（`b-fx-andonlabs-x.json`，fxtwitter 公开 JSON）
- Pion 平台页：`https://andonlabs.com/pion`（`b-pion.*`）
- Vending-Bench 背景：`https://andonlabs.com/evals/vending-bench-2`（`b-vb2.*`）、`b-vb1.*`
- 媒体：Zeli、vc.ru、赢政天下、博客园等（`b-media-*.*`，见 `evidence-b.md` “夸大说法实例”）
- 社区：HN `https://news.ycombinator.com/item?id=50769052`（`b-hn-50769052.json`、`b-heat.json`）

## 主帖二：OpenAI 四维光滑庞加莱猜想稿件与 Dot 常重码（A 组）

- OpenAI 数学仓库 `https://github.com/openai/math`（快照 231fff3）：README（`a-gh-readme.txt`）、`history.md`（`a-gh-history.txt`）、`lean/docs/381.md`（`a-gh-lean-docs-381.txt`）、`lean/formalization.yaml`（`a-gh-lean-formalization-yaml.txt`）、`SmoothPoincare.lean`（`a-gh-lean-smoothpoincare-lean.txt`）、Comparator 配置（`a-gh-lean-smoothpoincare-json.txt`）、PR #7（`a-gh-pr7.*`）、Khovanov 篇论文 PDF（`a-gh-paper-pdf.pdf` 存 OpenList，文本 `a-gh-paper-pdf.txt`）、单极子篇（`a-gh-paper-monopole-pdf.*`）
- Lean 文本扫描：`a-lean-closure.py` → `a-lean-closure-output.txt`（导入闭包 2,545 个 OAI 模块，无 sorry/admit/axiom）
- 第三方构建回执：`https://isitsolved.com/lean/receipts/d02985e9d68f`（`a-isitsolved-receipt-d02985e9d68f.*`；图 `06c-isitsolved-receipt.png`）。该站页面含写给 AI agent 的操作提示，取证组未执行
- 背景：Clay 研究所庞加莱猜想页（`a-bg-clay-poincare.*`）、Milnor 问题说明 PDF（`a-bg-clay-milnor-pdf.*`）、Freedman 等 2010 arXiv（`a-bg-fgmw-2010-*`）
- 专家反应：Nature 新闻（`a-media-nature.*`；图 `06b-nature-experts.png`）
- Dot 博文：`https://echo.ls/dots-cwc/`（`a-dots-blog.*`；图 `07`、`09`、`11`）
- Brouwer 常重码下界表：`https://aeb.win.tue.nl/codes/Andw.html`（`a-brouwer-andw.*`；图 `08-cwc-table.png`、`12-cwc-refs.png`）；种子与 633H、640H 文件（`a-brouwer-seed*.bin`）；复算脚本 `a-cwc-check.py` → `a-cwc-check-output.txt`
- OpenAI Dots 官方页：`https://openai.com/index/introducing-dots/`（`a-openai-dots.*`）、`https://openai.com/index/bringing-dots-to-more-people-in-chatgpt/`（`a-openai-dots-more.*`）、安全页（`a-openai-dots-safety.*`）
- 媒体：凤凰网、IT之家（网易）、通信世界网、MLQ 等（`a-media-*.*`）
- 社区：HN 50769342、50768834、50769076（`a-hn-*.json`、`a-heat.json`）
- 补拍：GitHub PR #7 与 `381.md` 浅色版整页（headless Chrome，`--blink-settings=preferredColorScheme=1`），裁成批注底图 `poincare-pr-raw.png`、`poincare-scope-raw.png`（`m-shots-log.jsonl`）；取证组的 `03`、`04`、`10` 等为深色版

## 速览（C 组）

- FantasticML：`https://arxiv.org/abs/2612.03329`（`c-c1-arxiv-*`）、`https://fantastic-ml.com`（`c-c1-fantastic-ml.*`）、GitHub（`c-c1-github.*`）
- Replit：`https://replit.com/blog/encryption-y2k-moment`（`c-c4-replit.*`）
- Amazon Chronos-3：`https://www.amazon.science/blog/introducing-chronos-3-steering-forecasts-with-natural-language`（`c-c6-chronos3.*`）
- Recraft FLUX 3.1：`https://www.recraft.ai/blog/flux-3-1-image`（`c-c5-recraft.*`）、更新日志（`c-c5-recraft-changelog.*`）、BFL 原文（`c-c5-bfl-flux31.*`）
- Anthropic：`https://www.anthropic.com/research/measuring-capabilities-pacing-frontier`（`c-c7-anthropic-pacing.*`）
- 已存档未入选：迪奇利基金会 AI 原则（`c-c3-ditchley.*`，风控）、IEEE Spectrum 安全披露（`c-c8-ieee-anthropic.*`）；OpenAI 北极星备忘录未取得原文

## 收尾删除

取证组列出的废弃与重复文件已删（2026-12-05）：`b-algolia-hn.*`（与 `b-hn-50769052.json` 重复）、`a-gh-tree.json`（18 MB 截断树）、`a-gh-commit-14ea6cac.json`（1.3 MB，以 `-files.txt` 摘要代替）、`a-zulip-archive.html`、`a-bg-perelman-clay-page.*`（404）、isitsolved 定位用中间页（home、poincare、claims、latest、transactions、receipts）与 `a-leanverified-home.*`、`a-shot-andw-*.png`、`a-x-2129023430221558219.json`、`a-x-2129191808894751017.json`、`images/06b-tmp.png`、`c-c3-principles-pdf.*`（Salesforce 拦截页，失败已记入 `capture-log-c.md`）。
