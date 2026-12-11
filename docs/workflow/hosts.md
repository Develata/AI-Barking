# 换机开工

1. 在检出根目录跑 `barking doctor` 检查 Chrome、Poppler、字体、Tesseract 语言包、图片工具与复核 CLI。Windows 上 Codex 复核经 WSL；macOS 与 Linux 用本机 CLI。有扩展截图任务时另跑一次 `opencli doctor`。
2. 按 [.env.example](../../.env.example) 从私有配置恢复 OpenList 和身份扫描键。浏览器或工具需指定可执行文件时，使用 `doctor` 提示的环境变量。不要将实际值贴入派工单。
3. 从 OpenList 或原工作机取回要用的底图、封面与原件，按各期 `sources/offsite.tsv` 校验。临时目录、绝对路径和命令执行环境以当前机器为准。

历史安装差异见[旧版主机对照表](https://github.com/Develata/AI-Barking/blob/d09a47e6a73f291f8cf9eb7c14d028c70b9a3391/docs/workflow/hosts.md)。
