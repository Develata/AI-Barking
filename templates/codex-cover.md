# 封面生成模板（默认 Codex，支持其他参考图生图工具）

按[封面口径](../EDITORIAL.md#封面)和[成图顺序](../docs/workflow/harness.md#63-复核与成图)，冻结标题后从 A、B 两组签里选一组，生成一张竖版封面。文字或画面不过关再重出，累计最多五张。

## 1. 抽签

```bash
cargo run --release --manifest-path tools/barking/Cargo.toml -- cover-draw docs/<YYMM>/<MMDD>
```

输出 A、B 两组取值（画风、底色、标题、看板娘、动作）、每个值的提示，以及两行现成的 `封面抽签：…`。选更配当期新闻的一组。两组都配不上当期内容时可以加 `--redraw` 重抽一次，把理由写进 `images/README.md`。不要在两组之间拼取值。

## 2. 写提示词

只给选中的一组写。先写当期新闻里能体现反差的具体物件、它在做什么以及标题落在哪里，再把本组的画风细化到一种画法，写出底色和光源。涉及公众人物时用编辑插画。给生图工具的 `prompt.md` 只放本组的画面描述与适用的提示词段。

**通用段**（必用）。把获准出现的文字逐项写进清单，主标题必填，副标题与关键数字按需加入。只有出镜且胸牌可见时，清单才加上胸牌的「AI 吠点」。

> 主体是{新闻物件或场景}。{写明构图、画风、底色、光源和标题位置}。画面文字限于{逐项列出用途和引号内的原文}，逐字排印，主标题与背景强对比，字后有不透明底衬或字带粗描边，在手机缩略图上清楚可读。避开国旗、品牌标志和真人照片。3:4 竖版，1080×1440 或同等比例。

接下来按本组的签决定画面和附件。

- **无出镜**。只用通用段，交代新闻主体、标题与四周背景如何衔接。五轴照常记入抽签行，送去生图的文字省去抽签行、动作签、角色描述和角落占位说明。用纯文字生成，选定图直接交付。
- **探头**。选定一件现场物品作为遮挡，例如让她从仪表盘后探看读数，一只手搭在表壳上，身体仍被表壳挡住。按本期动作签写具体动作，再加出镜段。
- **小人**。交代她站或坐在哪个支撑面上，如何按动作签与道具互动。例如她踩在工作台上拉开抽屉，脚下有接触阴影，抽屉前沿遮住半截裙摆。再加出镜段。

**出镜段**仅供探头、小人使用。

> 附图只用于识别角色的五官、发型、衣着与比例。按刚才的现场关系和动作重新画她，占画面面积至多十分之一。保留二头身到二头半身的萌系二次元造型、大圆眼、脸颊红晕、清晰描边与赛璐璐色块。蓝色渐变长卷发、呆毛、白色女仆头饰、浅蓝蝴蝶结、向下垂的深蓝鳍状双耳及内侧白绒、深蓝白女仆装和鲸鱼图案白围裙依参考图。胸前有「AI 吠点」圆牌，两只正常人手，一条带白点的深蓝鲸尾，只画视角和遮挡关系下可见的部分。受光面、环境反光和落影跟随现场，手脚接触物件处有贴合的阴影。禁止把参考图裁成悬浮头像、四角贴纸、头像徽章或画中画。

把实际发送的提示词记入 `images/README.md`。重出过的，选中那份在前，其余注明“落选”。

## 3. 运行

每次生成用独立的新会话和库外草稿目录，先保存本组的 `prompt.md`。无出镜的调用附件为空。探头、小人都只附 `common_images/mascot-reference.png` 全身设定图。

在仓库根目录执行。将 `{OUT}` 换成本组草稿目录的绝对路径，`{看板娘签}` 换成这一组的实际取值。

macOS 与 Linux

```sh
(
  out='{OUT}'
  case '{看板娘签}' in
    无出镜) set -- ;;
    探头|小人) set -- -i "$(git rev-parse --show-toplevel)/common_images/mascot-reference.png" ;;
    *) echo '请填本组的看板娘签' >&2; exit 2 ;;
  esac
  codex exec -m gpt-6.2-sol -c 'model_reasoning_effort="medium"' -s workspace-write --skip-git-repo-check --ephemeral -C "$out" "$@" -o "$out/report.md" - < "$out/prompt.md"
)
```

Windows PowerShell

```powershell
$coverDir = (Resolve-Path -LiteralPath '{OUT}').Path
$refArgs = @()
switch ('{看板娘签}') {
    '无出镜' {}
    { $_ -in '探头','小人' } {
        $repoRoot = git rev-parse --show-toplevel
        $refArgs = @('-i', (Join-Path $repoRoot 'common_images/mascot-reference.png'))
    }
    default { throw '请填本组的看板娘签' }
}
$OutputEncoding = [Text.UTF8Encoding]::new($false)
Get-Content -Raw -Encoding utf8 -LiteralPath "$coverDir/prompt.md" | codex exec -m gpt-6.2-sol -c 'model_reasoning_effort="medium"' -s workspace-write --skip-git-repo-check --ephemeral -C "$coverDir" @refArgs -o "$coverDir/report.md" -
```

### prompt.md

---

你是图像生成执行者。用你的图像生成能力生成一张封面图。

- 保存竖版 3:4 封面到 `{OUT}/00-cover.png`。
- 生成工具若存到别处，复制到上述路径。只写入 `{OUT}/`，不改动其他文件，不 commit。
- 回报图的实际像素尺寸与保存路径。

=== 3:4 竖版 ===
{竖版提示词}

---

## 4. 挑选与验收（主执行方）

1. 逐字核对文字与数字。多字、漏字、错字、乱码、logo、真人脸即淘汰。小字裁出放大约 4 倍再看。
2. 出镜时，检查身体比例和可见的手、耳、尾巴。看得出哪件物体挡住她、她站在哪里或碰着什么，光向和投影与现场一致。角色超过一成、姿势照搬参考图或出现悬浮贴片的候选淘汰。无出镜时检查四边是否自然延续，出现账号头像、圆章或刻意空出的圆框即淘汰。
3. 用 `barking cover-compare docs/<YYMM>/<MMDD> <候选.png>` 与前三期封面并排看。手机缩略图里主标题要清楚、底衬或描边要撑得住、新闻主体要突出。底色、标题位置与角色姿势都雷同的候选淘汰。
4. 建好本期的 `images/publish/`，把选中图直接复制为 `00-cover.png`（1028 及更早期次在 `images/`），有落选图就留在草稿目录。在 `images/README.md` 记录选中组的整行抽签、种子、生成方式、候选数、重出理由（若有）及逐字核对结果。
