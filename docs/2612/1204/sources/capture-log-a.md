# A 组取证日志（OpenAI 数学双案：四维庞加莱 / Dot 常重码）

记录时间：北京时间（UTC+8，本机时区），2026-12-05 22:28–23:03。执行方：claude-sonnet-5-5。工具：`barking fetch / heat / shot`、`curl`（匿名，通用 UA）、`opencli browser`（后台窗口；只读页面文本与截图，未登录、未点赞评论、未发帖）、`opencli google search / news`、`opencli 36kr search`（仅读结果列表）、WebSearch（仅发现链接）、`pdftotext`/`pdfinfo`/`ffmpeg`（只裁切预览）、Python 标准库。未使用 firecrawl，未调用 `rm`，未 commit/push。`BARKING_CHROME` 指向 macOS Chrome 应用二进制。所有批量抓取的逐条结果在 `a-fetch-log.jsonl`（62 行），截图动作在 `a-shots-log.jsonl`（29 行），热度在 `a-heat.json`；清单文件 `a-manifest1.tsv`…`a-manifest10.tsv` 保留作复现。

## 1. 网页、API 与文本抓取

| 时间 | 存档前缀（`a-…`） | URL | 工具 | 结果 | 备注 |
|---|---|---|---|---|---|
| 22:29–22:30 | `gh-tree.json`、`gh-commit-14ea6cac.json`（+ `-files.txt` 摘要） | https://api.github.com/repos/openai/math/git/trees/231fff3d…?recursive=1；…/commits/14ea6cac | curl | ok | 树接口被截断（`truncated: true`，55,188 项，18 MB，无用）；提交接口只列前 300 个文件。仓库元数据：创建 2026-10-06，Apache-2.0，size 1,012,505 KB |
| 22:30:16 | `gh-readme`、`gh-history`、`gh-lean-readme`、`gh-lean-formalization-yaml`、`gh-lean-smoothpoincare-lean/-json`、`gh-lean-lakefile`、`gh-lean-toolchain`、`gh-lean-oai`、`gh-workflow-lock`、`gh-paper-readme`、`gh-paper-pdf`（177 页，1.37 MB PDF，.txt 668 KB）、`gh-paper-monopole-pdf`（57 页）、五篇配套 README、`gh-repo-page`、`gh-repo-actions`、`gh-commit-page`（HTML 7.6 MB，.txt 272 KB） | https://raw.githubusercontent.com/openai/math/231fff3d…/…；https://github.com/openai/math{,/actions,/commit/231fff3…} | `barking fetch`（清单 1） | 25 条全部 ok | 全部固定在提交 231fff3d84657fd4e36282e32c099d048bbe6b68；`brouwer-*` 与 `dots-blog` 同批 |
| 22:30 | `dots-blog`、`brouwer-andw`、`brouwer-seed`（存为 `.bin`，ASCII 文本 631 行）、`brouwer-cwc-index` | https://echo.ls/dots-cwc/；https://aeb.win.tue.nl/codes/Andw.html；…/cwc/d12/a32.12.15.630H；…/cwc/ | `barking fetch`（清单 1） | ok | `brouwer-andw` 响应头 Date 14:30:19 GMT，Last-Modified 11:09:00 GMT |
| 22:33 | `brouwer-d12-index.html`、`brouwer-seed-a32.12.15.633H.bin`、`…640H.bin`、`…13.439H.bin` | https://aeb.win.tue.nl/codes/cwc/d12/ 等 | curl | ok | 响应头 Last-Modified：633H 10:38:35 GMT、640H 10:56:37 GMT、630H 12-03 01:01:20 GMT（另行 HEAD 取得，未存） |
| 22:34 | `heat.json`、`hn-50769342.json`、`hn-50768834.json` | HN：50769342、50768834；关键词检索 | `barking heat … --item … --hn …` | ok；Reddit 不查（上期已知搜索 JSON 跳转登录） | 50769342：226 分/145 评；50768834：703 分/350 评；50769076（97 分）也在检索结果；评论树取自 Algolia |
| 22:36 | `media-nature`、`media-mlq`、`media-emergent`、`media-unite`、`bg-clay-poincare`、`bg-fgmw-2010-abs/-pdf`、`hn-50769076`、`hn-50257092`、`openai-dots`、`dots-img`（作者聊天截图，451 KB） | 对应页面 | `barking fetch`（清单 2） | 11 ok，`media-36kr`、`bg-freedman-1982` blocked（JS/过短），`bg-perelman-clay-page` 404 | 36氪与 Project Euclid 页面改用 `opencli` 读文本（见下） |
| 22:36 | `gh-ci-check.txt`（脚本式汇总，来源 GitHub REST） | https://api.github.com/repos/openai/math/{contents/.github/workflows, commits/231fff3…/check-runs, …/status, actions/workflows, actions/runs} | curl | ok | 只有 `lock-prs.yml`；check-runs 0；status pending/0；最近 5 次 Actions 运行都是 “Lock pull requests”（1 次 startup_failure） |
| 22:37 | `gh-lean-docs-381`、`gh-pr7` | https://raw.githubusercontent.com/…/lean/docs/381.md；https://github.com/openai/math/pull/7 | `barking fetch`（清单 3） | ok | 381.md 与 PR 正文为 A2-3、A2-6 的关键证据 |
| 22:35–22:36 | `lean-sol-smoothpoincare.lean`、`lean-sol-yamabe-exoticsphere.lean`；闭包扫描 | https://raw.githubusercontent.com/openai/math/231fff3d…/lean/OAI/Geometry/SmoothPoincare.lean 及其传递导入（2,545 个 OAI 文件） | Python（`a-lean-closure.py`，线程并发，缓存放在会话临时目录，不入库） | ok，无不可取文件 | 输出 `a-lean-closure-output.txt`：模块 2,545、417,326 行；注释外 sorry/admit/axiom/native_decide/unsafe 均 0，opaque 5 处；扫描耗时约 2 分钟 |
| 22:38 | `bg-clay-milnor-pdf`、`bg-wiki-genpoincare`、`hn-50769076-x`（Firebase 接口 318 B）、`media-officechai` | 对应页面 | `barking fetch`（清单 4） | 4 ok | Milnor 文来自 Clay 站 `poincare.pdf` |
| 22:38 | `openai-dots-more`、`openai-dots-safety` | https://openai.com/index/bringing-dots-to-more-people-in-chatgpt/；…/how-we-build-safety-security-and-privacy-into-dots/ | `barking fetch`（清单 5） | 2 ok | 从 `openai-dots.html` 里抽出链接 |
| 22:39 | `media-dots-mlq`、`media-dots-cryptobriefing`、`media-dots-tokenpost`、`media-dots-aitldr` | 对应页面 | `barking fetch`（清单 6） | 4 ok | 链接来自 `opencli google search/news` 结果 |
| 22:40 | `media-c114`、`media-163-ithome`、`media-ifeng`、`media-36kr-m` | https://www.c114.net.cn/ainews/156304.html；https://www.163.com/dy/article/LDDECPTG0511B8LM.html；https://tech.ifeng.com/c/8ybr82B5c7V；https://m.36kr.com/p/4099053133497600 | `barking fetch`（清单 7） | 3 ok，`media-36kr-m` blocked（正文 54 字符） | 凤凰网与 c114 给出“第三方验证”线索，回溯到 isitsolved.com |
| 22:41 | 无（只读文本） | https://projecteuclid.org/…/10.4310/jdg/1214437136.full | `opencli browser`（后台） | ok | 取到 Freedman 1982 的期刊目录记录（无摘要），未存档 |
| 22:42 | 无存档 | Reddit r/mathematics 帖 1yd598x（评论串） | `opencli browser` 读 `innerText`，只存会话临时目录、不入库 | ok | 页面是浏览器已登录会话，含用户菜单；只读评论正文，未存档、未操作；`old.reddit.com/…json` 用 curl 试一次：302 无内容，不再试 |
| 22:43 | 无存档 | Lean Zulip 帖（Reddit 评论给的链接）；Zulip 归档页 | curl | Zulip 需登录/JS，只返回 SPA 壳；归档页 404（`a-zulip-archive.html` 为 404 页） | 记失败，不绕过 |
| 22:44 | `x-2129191808894751017.json`、`x-2129023430221558219.json` | https://api.fxtwitter.com/status/<id> | curl | ok | 两条转述帖（L6），正文里没有引用；无抓取者信息 |
| 22:45 | `brouwer-andw-wayback-20261201.html` | http://web.archive.org/web/20261201202049id_/https://aeb.win.tue.nl/codes/Andw.html | curl（`--compressed`） | ok（40 KB） | **web.archive.org 快照，仅用于查看该页 2026-12-01 20:20:49 UTC 时写了什么**：A(32,12,15) 为 629；先试一次未带 `--compressed` 得到压缩乱码，已覆盖成文本 |
| 22:46–22:52 | `isitsolved-receipt-d02985e9d68f`、`isitsolved-claim-3576/-3578/-3580`、`isitsolved-claims`、`isitsolved-receipts`、`isitsolved-latest`、`isitsolved-transactions`、`isitsolved-home`、`isitsolved-poincare`、`leanverified-home` | https://isitsolved.com/…（只读页面） | curl / `barking fetch`（清单 8–10） | ok | 用于找“Is it solved?”的第三方 Lean 回执。页面里有写给 AI agent 的操作提示（“join the desk”“register on Palomar”），本组一概未执行；claims 三页、`receipts`、`latest`、`transactions`、`home`、`poincare`、`leanverified-home` 只是定位用的中间页 |
| 22:36 起 | 搜索（未存档） | `opencli google search`、`google news`、`36kr search`；WebSearch | opencli / WebSearch | ok | 只用来发现链接，查询里没有任何个人信息。WebSearch 对 12-05 的新闻基本无索引 |

不存档的原因：Reddit/Zulip/36氪/Project Euclid 页面或需要登录、或需要 JS、或不含可引用的正文。付费墙未绕过（Nature 页面正文可读，只有登录提示）。

## 2. 计算与复核脚本（均在 `sources/`，stdlib only）

| 文件 | 作用 | 输出 |
|---|---|---|
| `a-lean-closure.py` | 导入闭包与文本扫描（A2-5）；23:01 按复核意见改过：`axiom` 改用不加行首锚点的 `\baxiom\b`，导入正则补 `public/private/meta import` 并忽略注释内的 import，重跑仍是 2,545 模块、axiom=0；另跑 skipKernelTC/addDecl/trustCompiler/run_cmd 均 0，elab/macro/syntax 声明 32 处（追加在输出末尾） | `a-lean-closure-output.txt` |
| `a-cwc-check.py` | 种子 630、补丁 633、Brouwer 的 633H/640H 文件的完整核验（A5-2、A6-2） | `a-cwc-check-output.txt` |
| `a-cwc-span.py` | 复核 Dot 自述的“affine span 2^20、重量 15 共 285,139” | `a-cwc-span-output.txt` |

## 3. 截图（均已逐张打开目视确认）

渲染方式：`barking shot … render`（headless Chrome，匿名，无登录态，DPR 2、700 CSS px 宽，输出宽 1400 px），再用 `cropbox` / `stack` 只裁切拼接、不改像素；PDF 用 `barking shot … pdf`（160 dpi，宽 1360 px，裁后 980 px）；`08` 用 headless 渲染 1000 CSS px 宽、DPR 1.4 的整页再裁（宽 1400 px，1.4 倍像素，未达 2 倍：整页有 25,644 CSS px 高，2 倍会超 Chrome 限高）；`12` 用 `opencli browser` 后台窗口、页面缩放 1.4，截三小段后拼接（来源页是公开页，未登录，截图里无账号信息，右侧翻译插件图标已避开）。

| 文件 | 来源页 | 内容 | 目视结果 |
|---|---|---|---|
| `01-poincare-abstract.png` | 预印本 PDF 第 1、2 页 | 标题与摘要；§1 末的 Theorem 1.1（1)–(3) | 清楚，浅色；980×820 |
| `02-poincare-history.png` | GitHub `history.md`（固定 231fff3） | “December 4, 2026”整段：family 381 说明、六篇标题、Lean 一句 | 清楚，深色；无头像；1400×910 |
| `03-poincare-lean-theorem.png` | GitHub `OAI/Geometry/SmoothPoincare.lean` | 面包屑 + 导入与 `SmoothConjectureFor` 定义（22–40 行）+ 定理（70–81 行） | 清楚，深色；两处接缝处各有邻行（21、41 行）残边，因同名文件已存在无法重裁 |
| `04-poincare-comparator.png` | GitHub `ComparatorChallenges/SmoothPoincare.json` | 面包屑 + 全部 14 行 | 清楚，深色 |
| `05-poincare-readme-caveat.png` | `README.md` 开头四段 + `lean/docs/381.md` Scope | 上：来源与验证程度；下：“The formalized proof differs from the arguments…” | 清楚，深色 |
| `06-poincare-hn.png` | HN 50769342 | 标题行（228 分/146 评）+ `hodgehog11` 评论与 `aleph_minus_one` 回复 | 清楚；底部“reply”被裁掉半行；HN 未登录页 |
| `06b-nature-experts.png` | Nature 新闻 | 日期与标题、副题、Wedrich 段、Manolescu 段 | 清楚；整页带 Cookie 遮罩偏灰（未点 Cookie 弹窗）；首次裁切 Wedrich 段首行上缘被裁掉一点，已用 `06b-tmp.png`（同一批像素、上边界上移）覆盖（`cp`）；序号 `06b` 因 01–12 均已占用 |
| `06c-isitsolved-receipt.png` | isitsolved.com 回执 d02985e9d68f | 标题、accepted 01:37 UTC、“no sorry, no axiom beyond…”、Lean 版本、2,517 modules、74 min | 清楚，深色；两段拼接 |
| `07-dots-blog.png` | echo.ls 博文 | 标题与导语（含“I asked it to monitor…”）、Dot 消息、对话、作者总结 | 清楚，浅色 |
| `08-cwc-table.png` | Brouwer `Andw.html` | 整张 “Bounds on A(n,12,w)” 表，A(32,12,15) = 640^Al–2511^L | 清楚，浅色；1.4 倍像素 |
| `09-dots-instruction.png` | echo.ls 博文 | 指令句 + “persistent chat interface”末段 | 清楚，浅色 |
| `10-poincare-pr-verification.png` | GitHub PR #7 | 标题、Lean coverage、Verification（“Lean and Comparator were not run…”） | 清楚，深色 |
| `11-dots-chat-screenshot.png` | echo.ls 博文内聊天截图（作者的手机界面，页面内图） | Dot 的 4:00 PM 消息与作者提问 | 清楚；顶端有一条细白边；图中无头像/账号名 |
| `12-cwc-refs.png` | Brouwer `Andw.html` 引用表 | E / Al / Sta 三条 | 清楚，浅色 |

`a-shot-andw-raw.png`、`a-shot-andw-ref-*.png` 是 `12` 的中间图（带翻译插件图标，只留本地）。

## 4. 失败与限制

- OpenAI 官方站是否另有 4 日/5 日的发布帖或 X 官方账号帖：未查（本组不用 X；未在 openai.com 站内找到相关新闻页，但没有系统检索）。
- Zulip 帖、Reddit 评论串、36氪正文、Project Euclid 摘要：未存档。
- 论文只下了 Khovanov 篇与单极子篇的 PDF；其余四篇只存了 README。
- Lean 编译未做（未装 Lean/Mathlib，且 74 分钟级；第三方回执作替代证据，已标注）。
- `a-gh-commit-page.txt` 里有 PR 的差异页文本，未逐文件看。
- 抓取时没有 CAPTCHA 或付费墙情形，无绕过。

## 5. 待删除文件（精确文件名，均在仓库内 `docs/2612/1204/sources/`）

- `a-gh-tree.json`（18 MB，截断的树，无用）
- `a-gh-commit-14ea6cac.json`（1.3 MB，已有 `a-gh-commit-14ea6cac-files.txt` 摘要代替）
- `a-zulip-archive.html`（404 页）
- `a-bg-perelman-clay-page.headers`、`a-bg-perelman-clay-page.html`（404 页）
- `a-isitsolved-home.html`、`a-isitsolved-poincare.html`、`a-isitsolved-claims.html`、`a-isitsolved-latest.headers`、`a-isitsolved-latest.html`、`a-isitsolved-latest.txt`、`a-isitsolved-transactions.headers`、`a-isitsolved-transactions.html`、`a-isitsolved-transactions.txt`、`a-isitsolved-receipts.headers`、`a-isitsolved-receipts.html`、`a-isitsolved-receipts.txt`、`a-leanverified-home.headers`、`a-leanverified-home.html`、`a-leanverified-home.txt`（定位用的中间页；回执页与三个 claim 页保留作证据）
- `a-shot-andw-raw.png`、`a-shot-andw-ref-Al--Al.png`、`a-shot-andw-ref-Sta--D.png`、`a-shot-andw-ref-Willia.png`（`08`、`12` 的中间图）
- `a-x-2129023430221558219.json`、`a-x-2129191808894751017.json`（转述帖 JSON，正文未引用，可删）
- `images/06b-tmp.png`（`06b` 重裁用的临时输出，已拷贝覆盖 `06b-nature-experts.png`）
- 文件大小 > 1 MB 的文本入库项：无（`a-gh-paper-pdf.txt` 668 KB 为最大，PDF/HTML 原件不入库：`a-gh-paper-pdf.pdf` 1.37 MB、`a-gh-paper-monopole-pdf.pdf`、`a-bg-fgmw-2010-pdf.pdf` 1.08 MB、`a-bg-clay-milnor-pdf.pdf`、`a-gh-commit-page.html` 7.6 MB，及其他 `.html`、`a-dots-img.*`，主执行方事后传网盘）。上面两个 JSON（18 MB、1.3 MB）若不删就是超 1 MB 的入库项，建议删除。

## 6. 自查

- `git status --short`：只新增 `docs/2612/1204/` 下 `a-` 前缀文件、`images/01–12 与 06b、06c` 与本组两份交付；未改动仓库其他文件。
- 泄露自查：对 `a-*` 全部文本 grep `develata`、`/Users/`、`@gmail`、`@qq.com`，仅命中 GitHub 页面里的 `/users/…` 路径误报，无本机用户名、邮箱或登录信息；脚本里的路径均为相对路径。截图里无头像、昵称、登录栏（06 的 HN 页是未登录态；GitHub 页只有 `dr-openai`/`jrl-openai` 这类机构账号名，已避开不裁入的部分）。
