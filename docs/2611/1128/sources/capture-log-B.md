# 1128 期 B 组取证抓取日志

- 期次目录：`docs/2611/1128/`；抓取日期 2026-11-29，时间为北京时间（UTC+8，本机 macOS 即北京时间）。
- 工具：`barking`（fetch / shot pdf / cropbox / stack / heat）、`opencli 2.0.3`（Browser Bridge 已连接；会话 `b-shot`、`b-x`、`b-hn`、`b-news`，匿名页面，未输入凭据、未点赞或发帖）、`curl`（GitHub 公共 API、fxtwitter、HN Algolia、raw.githubusercontent.com）、`pdftotext` / `pdfinfo`、`WebSearch`（仅用于发现转载稿 URL，不作证据）。
- 自写脚本：`sources/b-shot-el.sh`（按页面元素序号滚动并用 opencli 以 700 CSS px 版式、zoom 2 截图；加右侧留白以避开浏览器翻译插件浮标，再由 `barking shot cropbox` 裁出）。
- 清单文件：`b-fetch-list.tsv`、`b-fetch-list2.tsv` … `b-fetch-list5.tsv`（`b-fetch-list.tsv` 首行含一条已删的占位，不影响结果）。`barking fetch` 结果见 `b-fetch-log.jsonl`，截图动作见 `b-shots-log.jsonl`。

## 一、`barking fetch`

| 时间 | 名称 | URL | 结果 |
|---|---|---|---|
| 23:11:37 | study | https://xinyadu.github.io/blog/claude-code-sabotage.html | ok 200，33,314 B；Last-Modified 11-29 04:53:42 GMT |
| 23:11:37 | study-index | https://xinyadu.github.io/ | ok，20,711 B（作者主页，核身份） |
| 23:17:44 | opus55-card-page | https://www.anthropic.com/claude-opus-5-5-system-card | ok，响应为 PDF，17,795,106 B（仅存本地），txt 7,631 行（457 KB） |
| 23:17:44 | fable52-card-page | https://www.anthropic.com/document/claude-fable-5-2-mythos-5-2-system-card | ok，PDF 23,887,562 B（仅存本地），txt 504 KB；本组未引用，供 B6 参照 |
| 23:17:44 | fable-announce | https://www.anthropic.com/claude-fable-and-mythos-5-2 | ok，411,992 B |
| 23:17:44 | support-switched | https://support.claude.com/en/articles/15363606-why-claude-switched-models-in-your-conversation-with-fable-models | ok |
| 23:21:42 | decoder / huxiu / cnyes / biggo / iclarified / getaibook / hyperai | The Decoder、虎嗅 m 站、钜亨网、BigGo、iClarified、getaibook、hyper.ai 各一篇 | 7 条 ok（逐个打开 txt 确认是正文） |
| 23:21:42 | 51cto | https://www.51cto.com/article/862320.html | blocked（正文过短），不重试；1126 已存同篇 |
| 23:22:13 | techcrunch / aiclub / hubwiz / smzdm / mindpattern | TechCrunch 11-28、AI Club（转量子位）、hubwiz、什么值得买、mindpattern | 5 条 ok |
| 23:26:32 | support-opus / platform-fallback / qbitai | Help Center 16049681；platform 文档 refusals-and-fallback；量子位原文 | 3 条 ok |

## 二、`curl` 个别请求

| 时间 | 目标 | 结果 |
|---|---|---|
| ~23:12 | GitHub API：`xinyadu/xinyadu.github.io` 提交列表（`blog/claude-code-sabotage.html`，39 条）与 `blog/`、`blog/imgs/` 目录 | 成功；存为 `b-gh-commits.json`（只存 sha、日期、提交信息、html_url，已去掉作者姓名与邮箱） |
| ~23:12 | raw.githubusercontent.com 各版本 HTML（首版 bec99a95、05b6dd05、f49b28c6、2163ff68、7c239aba、最新 ced86f54） | 成功；`b-study-hist-*.html`（`first`/`v05b6dd`/`vf49b`/`v2163`/`v7c239`/`vlatest`），`b-study-hist-v05b6dd.txt` 为转文本；第一次用短 SHA 与未加引号的循环变量，生成 5 个 93 字节的重定向桩文件（名含空格），已废弃，见回报待删清单 |
| ~23:14 | fxtwitter：`/status/2125371115979641188`（Schirano）、`/status/2126119408997466389`（Astropulse）、`/2/thread/2126119408997466389`、`/status/2126507795642187855`（Arbus）与其 thread、`/status/2126673440555872457`（@HrrsMjd）、`/2/thread/2126578126570537453`（作者 X 串） | 全部成功；存为 `b-fx-*.json`；不含抓取者信息 |
| ~23:18 | HN Algolia：`/api/v1/items/50676390` | 成功；`b-hn-50676390.json` |
| ~23:31 | GitHub API 搜索 `DoNotSabotage` 仓库；`users/skirano/repos` | 成功；仅命中第三方仓库；Schirano 名下无相关仓库 |
| ~23:31 | GitHub API 代码搜索 | 401 Requires authentication，不绕过 |

## 三、`barking heat`

| 时间 | 命令 | 结果 |
|---|---|---|
| 23:20:24 | `barking heat docs/2611/1128 b --hn … --reddit …` | HN 50676390：972 分、387 评、11-28 18:37 提交；两次 Reddit 搜索均被重定向到登录页（响应非 JSON），不绕过，未取到 Reddit |

## 四、`opencli` 与截图

| 时间 | 目标 | 结果 |
|---|---|---|
| 23:13–23:16 | 研究页（会话 `b-shot`，zoom 2，viewport 1400）：先做整页全页截图（拼接出现重复，弃用，改按元素序号逐段截） | 逐段截成功，`barking shot cropbox` 裁出 13–17、23、24；暗色主题页（系统为深色）；浏览器翻译插件浮标出现在右缘，加右侧留白后裁掉 |
| 23:16 | `barking shot stack` 拼 nanoGPT 图与段落 | 失败：两张 opencli 截图色彩元数据不一致；改为在页面里隐藏中间段落后一次截成 `17-nanogpt-fig.png` |
| 23:18 | `barking shot pdf` Opus 5.5 系统卡第 12、13 页，`stack` 拼 `20-opus55-card-1-5.png` | 成功（同源渲染，元数据一致） |
| 23:23 | X 官方嵌入 `platform.twitter.com/embed/Tweet.html?id=…`（Schirano、Astropulse、Arbus、作者串首帖、@HrrsMjd，会话 `b-x`） | 成功；Arbus 首次加载未完成（空页），等待 7 秒后重取成功；作者串首帖卡片的配图未加载（灰块），未使用；嵌入“Show more”不能展开，18 与 25 为截断卡片，全文见 fxtwitter JSON；嵌入页显示的时间为北京时间（Schirano 7:28 AM Nov 25，Astropulse 9:02 AM Nov 27，Arbus 10:45 AM Nov 28），与 UTC+8 换算一致 |
| 23:24 | `barking shot render` 虎嗅 m 站（headless Chrome） | 失败：Teardown watchdog expired，无输出；改用 opencli |
| 23:24 | opencli 钜亨网 m 站 | 版式异常（侧栏与广告），弃用，改虎嗅 m 站 |
| 23:25 | opencli 虎嗅 m 站，只裁标题区（页面浮层与 APP 按钮遮挡正文，正文句子未截） | 成功；`22-…` 带插件浮标残边，换成 `29-…`；22 待删 |
| 23:25 | opencli HN 帖页（会话 `b-hn`） | 页面显示评论框，推测浏览器带有登录态；只裁标题与分数行，不含右上角登录栏与评论 |
| 23:33 | 与 HN/X 一并检查 | 截图与存档中无抓取者头像、昵称、handle；`b-*` 文本存档 grep 无本机路径泄露 |

## 五、遇到的问题与取舍

- `b-fetch-list.tsv` 的占位条目已在第一次使用前删去；`b-fetch-list5.tsv` 首次写入后被覆盖。
- 未提交、未推送、未执行 `rm`。
- 图片编号超出区间（25、28、29）；27、22 为被取代的旧文件，待删。
- 未取：研究页自带的 PNG 图片原件（`blog/imgs/*.png`，可由主执行方按需下载；本组用页面截图）。
| 23:52 | X 官方嵌入 id=2126578134325891570（作者串 4/5、5/5），opencli 会话 main1128，--width 1400 截图后 sips 裁去右侧翻译插件浮标 | 成功 → images/26-xinya-thread-4-5.png（主执行方补截） |
| 11-30 00:13 | 主执行方重截：上一条 sips 居中裁切作废；X 官方嵌入重新截图后 `barking shot b cropbox` 取框 [0,0,1105,1640]；批注底图 author-thread-raw.png 由 `barking shot b stack` 拼该图两段（4/5 文字、5/5 文字）；Claude 帮助中心用 `barking shot b render` + `stack`（页面标题与 Frontier LLM development 节） | 成功 → images/26-xinya-thread-4-5.png、author-thread-raw.png、27-help-center-frontier-llm.png |
