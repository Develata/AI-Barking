# 证明材料：`umber-finch`

这个目录保存主报告 [README.md](../../README.md) 中用到的桌面端设备检查原始载荷、解密密钥、解密后的程序与调用代码，方便任何人离线复核。

> **后续更新（2026-12-28）：** 最新稳定版 **20.3155.2**（macOS arm64 与 Windows x64）已经移除了 `umber-finch`。我们复核了官方 macOS DMG 与 Windows Squirrel 安装包：两个平台的 `resources/` 下都没有 `umber-finch.bin`，`app.asar` 中 `umber-finch`、`umberFinch`、`sendUmberFinch`、`umberFinchAsk`、`device_check_token`、`4002574122` 的命中次数均为 0，`heavy-work-worker` 中也没有 `umberFinchAsk` 调用。因此这里只保留 `19.39161.4` 与 `20.3155.1` 的载荷；20.3155.2 的复核记录见 [`20.3155.2/verification.json`](20.3155.2/verification.json)。

> 这里只放研究所需的载荷和代码，不放真实账号、组织 UUID、完整抓包日志、原始 `grant/challenge`、`report.json`、`memory.bin` 或其他包含本机标识的私密数据。

## 文件清单

```text
evidence/umber-finch/
├─ README.md                    # 本说明
├─ key.hex                      # 32 字节 AES-256-GCM 密钥（hex，65 字节含换行）
├─ decrypt.mjs                  # 离线解密 / 验证脚本（仅 Node.js 内置模块）
├─ SHA256SUMS                   # 本目录全部文件的 SHA-256 校验表
├─ 20.3155.2/
│  └─ verification.json         # 最新稳定版已移除 umber-finch 的逐字节复核记录（无载荷）
├─ 20.3155.1/
│  ├─ umber-finch.bin           # 官方 20.3155.1 原始加密载荷，255,597 B
│  ├─ descriptor.json           # 解密后的 JSON descriptor（格式化显示）
│  ├─ program.wasm              # 解密后的 wasm 程序，61,712 B
│  ├─ program.wat               # wasm2wat 生成的 WebAssembly 文本（582,554 B）
│  ├─ summary.json              # 容器块 / 导入导出 / wasm 摘要
│  ├─ wrapper.js                # 从 app.asar 提取的 umber-finch 包装与发送代码（原文）
│  ├─ worker-extract.txt        # 从 heavyWorkWorker.js 提取的块解密与 VM 启动代码片段
│  └─ asks.txt                  # 离线执行时记录的 153 条原生查询（不含返回值）
└─ 19.39161.4/
   ├─ umber-finch.bin           # 旧版原始加密载荷，191,337 B
   ├─ descriptor.json           # 解密后的 descriptor（与新版相同）
   ├─ program.wasm              # 解密后的旧版 wasm，61,447 B
   └─ summary.json              # 旧版容器摘要
```

### `key.hex`

```text
89908c13caebf57114fc8ce7b4462821854f10c2a8d5213b2037b73d28920a62
```

- 这是 `grant` 解码后的**前 32 字节**，用作 AES-256-GCM 密钥。
- 它来自 2026-12-25 对 Windows Claude Desktop `20.3155.1`（1p 登录态）的一次 `POST /api/organizations/{org}/device_check_token` 响应（`g` 字段 894 个 base64url 字符，解码 670 字节）。
- 同一把密钥也能解开 `19.39161.4` 的载荷。完整 `grant/challenge`、完整响应和对应组织 UUID 没有放进这里——解密候选块只需要这 32 字节。
- 在日志里 `grant` 是服务端临时下发的东西；这把密钥是否按 cohort、账号或轮换批次分发，目前未知。

## 离线复核

只需要 Node.js 18+，不联网，也不需要 Claude 或原生 bindings：

```bash
cd evidence/umber-finch
node decrypt.mjs
node decrypt.mjs --input 19.39161.4/umber-finch.bin
```

脚本会按顺序尝试容器里的候选块，找到能通过 GCM 认证的那一块，打印容器大小、块位置、明文长度和 wasm SHA-256；`--out <dir>` 可以写出 `container.plain.bin`、`descriptor.json`、`program.wasm`。

实测结果：

| 版本 | 加密载荷 | 认证块（从 0 数） | 明文 | descriptor | wasm | wasm SHA-256 |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| 20.3155.1 | 255,597 B | 1 | 62,530 B | 814 B | 61,712 B | `1efe5bdff8112c22eb6af7cbac356b2c5585b07c06afbed8757a876b9c7ae896` |
| 19.39161.4 | 191,337 B | 1 | 62,265 B | 814 B | 61,447 B | `d74a24a070e603ddfb32c0dc20789f7737dc9a6799eb7be7812a790699c82ca8` |

两个版本解出的 descriptor 原始字节 SHA-256 相同：`382ddf097937deeb97b53c0b6e95d3b89ae5b074ae52e35845d3b0ad389dd554`。

## 后续版本：`20.3155.2` 已移除 `umber-finch`

2026-12-28 复核最新稳定版 `20.3155.2` 的官方 macOS arm64 包（DMG，279,048,383 字节）与 Windows x64 包（Squirrel 安装包，283,837,600 字节，内含 `AnthropicClaude-20.3155.2-full.nupkg`）时确认，两个平台都已经不再包含 `umber-finch`：

- 两个平台的 `resources/` 下都没有 `umber-finch.bin`；Windows nupkg 的文件清单里也没有任何路径名包含 `umber` 或 `finch`；
- macOS `app.asar`（157,901,298 字节，归档内 2,172 个文件）与 Windows `app.asar`（155,520,904 字节，归档内 2,131 个文件）中 `umber-finch`、`umberFinch`、`sendUmberFinch`、`umberFinchAsk`、`device_check_token` 和远程开关 `4002574122` 的命中次数均为 0；两个平台 `heavy-work-worker` 的 4 个 JS 文件里 `umberFinchAsk`、`umberFinch`、`askNative`、`device_check` 也均为 0；
- 两个平台的 `ion-dist.asar` 中都仅剩 1 处 `device_check_token`，位于随包网页代码的 `session_report` 相关逻辑里，不是原生的 `umber-finch` 包装或 worker 调用；
- 两个平台的 `app.asar` 都仍保留 1 处 `device_check_unavailable` 错误码字符串，以及 heavy-work-worker 归档名等通用命中，不构成设备检查实现；Windows 的 `claude.exe`、`claude-native-binding.node` 与 `Update.exe` 中也检不到相关标识。

因此本目录不再提供 `20.3155.2/umber-finch.bin`（该文件已不存在）；完整检索结果（含 Windows 安装包、nupkg 与关键文件的 SHA-256 和计数）以及 macOS `Info.plist` 中 `ElectronAsarIntegrity` 记录的 asar 头哈希见 [`20.3155.2/verification.json`](20.3155.2/verification.json)。

容器格式（每个候选块）：

```text
u32_be(L) | nonce[12] | ciphertext[L-28] | tag[16]
```

解密后的明文：

```text
u32_be(descriptorLen) | descriptor JSON (814 B) | program.wasm
```

## 关于“源代码”

- `program.wat` 是对解密后 wasm 运行 `wasm2wat` 得到的 WebAssembly 文本反汇编（582 KB），可以看到函数体和导入导出；`program.wasm` 是实际执行的原字节。原始高级语言源码不在安装包里。
- `wrapper.js` 是从 Claude Desktop `20.3155.1` 的 `app.asar` 中提取的包装代码。它展示了触发条件、`grant` 请求、外层 `dNN` 字段白名单、`d39` 硬件密钥证明、键鼠 5 秒计数以及 `umberFinch` worker 请求的拼装过程。文件里的声明性字符串是原文的一部分，这里按原样保留作为证据。
- `worker-extract.txt` 是 `heavyWorkWorker.js` 中与 `umber-finch` 有关的解密和 VM 启动片段：它解释了为什么候选块需要 `grant[0:32]` 并通过 AES-256-GCM 认证，以及如何用 `unpack/enter` 启动 wasm。
- `asks.txt` 是离线 harness 实际发起过的 153 条原生查询（标签 + 模块/函数/参数），不包含查询返回值。

## 隐私与边界

- **没有包含**：完整 `grant.txt`、`device_check_response.json`、原始 `2026-12-25` 网络日志（46.7 MB，含所有会话内容）、`capture.json`、离线 harness 的 `report.json`（内含测试机真实的机器标识）、`memory.bin`、`ask-outputs.json`。
- 因此你无法用本目录直接伪造一次“与真实抓包完全相同”的报告输出；这里能复核的是载荷、解密、wasm 内容、查询清单和包装逻辑。
- 离线 harness 运行在普通 `node.exe` 中且 `given` 有占位值，所以 `summary.json` 里记录的 136 字段报告不是任何真实用户的外发内容。

## 来源

- 加密载荷来自 Windows Claude Desktop `20.3155.1` 与 `19.39161.4` 的官方安装包 `resources/umber-finch.bin`。
- 20.3155.2 的复核来源：[20.3155.2 macOS arm64 DMG](https://downloads.claude.ai/releases/darwin/arm64/20.3155.2/Claude-1847149e60d3b83cb48e04053a2fc80581d4eea5.dmg)、[20.3155.2 Windows x64 安装包](https://downloads.claude.ai/releases/win32/x64/20.3155.2/Claude-1847149e60d3b83cb48e04053a2fc80581d4eea5.exe)（两个安装包都已不含 `umber-finch.bin`）。
- 解密、离线执行和分析的完整文字记录见主仓库：
  - [umber-finch 全流程分析报告](https://github.com/LiteLoaderCC/LiteloaderCC/blob/main/docs/device-check-umber-finch-conclusions.md)
  - [桌面端风控/检测逻辑静态分析](https://github.com/LiteLoaderCC/LiteloaderCC/blob/main/docs/claude-desktop-risk-control.md)
  - [LiteLoaderCC](https://github.com/LiteLoaderCC/LiteloaderCC)
