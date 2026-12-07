# 1206 期 C 组抓取与热度日志

时间一律北京时间（UTC+8）。机器可读记录在 `c-fetch-log.jsonl`（`barking fetch` 自动追加）；HN 热度在 `c-heat.json`、`c-hn-50784883.json`、`c-hn-50792703.json` 与 `c2-heat.json`。本组不需要截图，未运行 `barking shot` 命令。

清单文件保存在本目录：`c-manifest.tsv`、`c-manifest2.tsv`、`c-manifest3.tsv`。

## 一、网页存档（`barking fetch` 与 `opencli browser`）

### 第一批：`barking fetch docs/2612/1206 c docs/2612/1206/sources/c-manifest.tsv`（2026-12-07 22:59:17–22:59:21，共 16 条）

| name | URL | 状态 | 结果 | 备注 |
|---|---|---|---|---|
| c1-hym140-readme | `https://github.com/Tencent-Hunyuan/Hyra-results/blob/main/AI4Science/Results%20of%20benchmark%20HYM140/README.md` | 200 | ok | 184,574 字节 HTML，297 行文本 |
| c1-hym140-release | `https://github.com/Tencent-Hunyuan/Hyra-results/releases/tag/hym140-hy4-trajectories` | 200 | ok | 150,970 字节 HTML，272 行文本 |
| c2-formal-papers | `https://github.com/google-deepmind/formal-papers` | 200 | ok | 289,630 字节 HTML，598 行文本 |
| c2-formal-papers-api | `https://api.github.com/repos/google-deepmind/formal-papers` | 200 | ok | 7,755 字节 JSON |
| c3-orgworld-arxiv | `https://arxiv.org/abs/2612.04464` | 200 | ok | 43,317 字节 HTML，235 行文本 |
| c3-orgworld-site | `https://orgworld.2act.ai/` | 200 | ok | 44,535 字节 HTML，319 行文本 |
| c3-orgworld-hf | `https://huggingface.co/papers/2612.04464` | 200 | ok | 200,540 字节 HTML，279 行文本 |
| c4-tidal-mag | `https://tidal.com/magazine/article/ai-music-is-banned/1-99745` | 403 | **blocked** | HTTP 403 Forbidden，改用 `opencli browser` 补取 |
| c4-tidal-policy | `https://support.tidal.com/hc/en-us/articles/48031883413521-AI-Policy` | 403 | **blocked** | HTTP 403 + Cloudflare 质询头，改用 `opencli browser` 补取 |
| c4-wired-tidal | `https://www.wired.com/story/tidal-is-building-a-safe-haven-from-ai-music-slop/` | 200 | ok | 1,295,501 字节 HTML（超 1 MB，不入库），250 行文本 |
| c5-doubleai-maxwell | `https://www.doubleai.com/research/gb300-speed-on-b200-hardware` | 200 | ok | 1,954,772 字节 HTML（超 1 MB，不入库），175 行文本 |
| c6-codev-arxiv | `https://arxiv.org/abs/2612.07890` | 200 | ok | 42,617 字节 HTML，229 行文本 |
| c6-codev-hf | `https://huggingface.co/papers/2612.07890` | 200 | ok | 179,299 字节 HTML，244 行文本 |
| c7-mobileworld-arxiv | `https://arxiv.org/abs/2612.07271` | 200 | ok | 43,589 字节 HTML，230 行文本 |
| c8-minimax-dare | `https://www.minimax.io/news/dare-to-dream` | 200 | ok | 135,847 字节 HTML，212 行文本 |
| c8-openssh-commit | `https://github.com/openssh/openssh-portable/commit/fc6f265302adcbf88c5b4273e9cc9f4e5f81ab94` | 200 | ok | 727,153 字节 HTML，972 行文本 |

### 第二批：`barking fetch docs/2612/1206 c docs/2612/1206/sources/c-manifest2.tsv`（2026-12-07 23:00:37–23:00:40，共 6 条）

| name | URL | 状态 | 结果 | 备注 |
|---|---|---|---|---|
| c1-hymath-blog | `https://hy.tencent.ai/research/hymath?langVersion=en` | 200 | **blocked** | 6,314 字节 SPA 壳，需 JS 渲染；改用 `opencli browser` 补取 |
| c1-hym140-release-api | `https://api.github.com/repos/Tencent-Hunyuan/Hyra-results/releases/tags/hym140-hy4-trajectories` | 200 | ok | 4,770 字节 JSON |
| c3-orgworld-html | `https://arxiv.org/html/2612.04464v1` | 200 | ok | 1,968,128 字节 HTML（超 1 MB，不入库），2,773 行文本（127 KB） |
| c6-codev-html | `https://arxiv.org/html/2612.07890v1` | 200 | ok | 265,837 字节 HTML，1,547 行文本 |
| c7-mobileworld-html | `https://arxiv.org/html/2612.07271v1` | 200 | ok | 332,066 字节 HTML，1,579 行文本 |
| c8-openssh-commit-api | `https://api.github.com/repos/openssh/openssh-portable/commits/fc6f265302adcbf88c5b4273e9cc9f4e5f81ab94` | 200 | ok | 36,027 字节 JSON |

### 第三批：`barking fetch docs/2612/1206 c docs/2612/1206/sources/c-manifest3.tsv`（2026-12-07 23:02:05–23:02:07，共 3 条）

| name | URL | 状态 | 结果 | 备注 |
|---|---|---|---|---|
| c6-codev-site | `https://codev-project.github.io/` | 200 | ok | 73,828 字节 HTML，481 行文本 |
| c7-mobileworld-site | `https://tongyi-mai.github.io/MobileWorld-Safety` | 200 | ok | 129,612 字节 HTML，246 行文本 |
| c1-hymath-readme-commits | `https://api.github.com/repos/Tencent-Hunyuan/Hyra-results/commits?path=AI4Science/Results%20of%20benchmark%20HYM140/README.md` | 200 | ok | 1,806 字节 JSON |

### `opencli browser` 补取（均未登录态、未触发或绕过验证码）

| 目标文件 | URL | 工具与步骤 | 时刻（北京） | 结果 |
|---|---|---|---|---|
| `c-c4-tidal-mag.html` / `.txt` | `https://tidal.com/magazine/article/ai-music-is-banned/1-99745` | `opencli browser open --session c-tidal --window background` → `eval document.documentElement.outerHTML` → `barking html2txt` | 22:59:50–23:00:23 | ok，290,648 字节 HTML，214 行文本（6,261 字节） |
| `c-c4-tidal-policy.html` / `.txt` | `https://support.tidal.com/hc/en-us/articles/48031883413521-AI-Policy` | `opencli browser open --session c-tidal-policy --window background` → `eval document.documentElement.outerHTML` → `barking html2txt` | 23:00:33–23:01:00 | ok（直接渲染出正文，无人工验证码挑战），333 行文本（10,410 字节） |
| `c-c1-hymath-blog.html` / `.txt` | `https://hy.tencent.ai/research/hymath?langVersion=en` | `opencli browser open --session c-hymath --window background` → `eval document.documentElement.outerHTML` → `barking html2txt` | 23:00:54–23:01:02 | ok，203 行文本（24,294 字节） |

## 二、HN 与 Reddit 热度采样（`barking heat`）

1. **第一轮 `barking heat docs/2612/1206 c`**（`2026-12-07T22:59:27+08:00`）：
   - HN 精确条目：`50784883`（953 分，324 条嵌套评论，存入 `c-hn-50784883.json`）、`50792703`（68 分，18 条嵌套评论，存入 `c-hn-50792703.json`）。
   - HN 搜索：`formal-papers`（命中 4 条，最高 18 分）、`ORGWorld`（4 条无关）、`Tidal AI music`（1 条 6 分）、`CodeV`（426 条无关）、`MobileWorld-Safety`（0 条）、`MiniMax Partner Day`（0 条）、`openssh`（命中 `50781297` 425 分/168 评等）。
   - Reddit 搜索（`HYM140`、`ORGWorld`、`Tidal AI`、`DoubleAI`、`MobileWorld`）：5 条均被 `old.reddit.com/login/?reason=lor2` 重定向至登录 HTML，非 JSON，已记入 `c-heat.json` 的 `errors`。
2. **第二轮 `barking heat docs/2612/1206 c2`**（`2026-12-07T23:01:03+08:00`）：
   - HN 补搜：`2612.04464`（0 条）、`2612.07890`（0 条）、`2612.07271`（0 条）、`tidal.com`（0 条）、`minimax.io`（4 条，均为 12-04/12-05 旧帖）、`doubleai.com`（命中 `50792703` 68 分与另一旧帖）、`CodeV: Taming Video Generation`（0 条）、`MobileWorld-Safety`（0 条）、`Dare to Dream, Build in the Open`（0 条）。结果存入 `c2-heat.json`。

## 三、以下文件为误产生 / 待删除文件

无。

（注：此前 `opencli` 曾尝试 `get text` 未带选择器写出一行空文件 `c-c4-tidal-mag.txt`，随后已被 `barking html2txt --force` 覆盖为 214 行真实正文。）

## 四、隐私与权限自查

- 未使用 `rm`、未登录任何账号、未绕过付费墙或验证码。
- 全部 `.txt` 与 `.json` 存档均经过检索验证为真实正文/API 数据，未包含抓取者个人账号、Cookie 或令牌。
- 单个超过 1 MB 的本地文件仅 3 份 HTML 原件（`c-c4-wired-tidal.html` 1.29 MB、`c-c5-doubleai-maxwell.html` 1.95 MB、`c-c3-orgworld-html.html` 1.97 MB），均属按规范不入库、由主执行方传 OpenList 的原始 HTML。
