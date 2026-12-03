# B 组抓取与截图日志（1202 期）

| 时间（北京） | 目标 URL / 动作 | 工具 | 结果 | 产出文件 |
|---|---|---|---|---|
| 2026-12-03 23:32 | `https://openai.com/index/joint-statement-post-quantum-cryptography/` | `barking fetch` | 200 ok | `b-openai-pqc.{html,txt,headers}` |
| 2026-12-03 23:32 | `https://lists.zx2c4.com/pipermail/wireguard/2026-December/009817.html` | `barking fetch` | 200 ok | `b-wireguard-mail.{html,txt,headers}` |
| 2026-12-03 23:32–23:36 | NSA 联合声明与 NSS 公告 | `barking fetch` + `opencli` | 200 ok（`fetch` 被拦截后经浏览器提取正文） | `b-nsa-joint.txt`、`b-nsa-nss.txt` |
| 2026-12-03 23:32 | HN 热度采样（`post-quantum`） | `barking heat` | 成功 | `b-heat.json` |
| 2026-12-03 23:35 | Anthropic / Cloudflare CEO 官方社媒帖 | fxtwitter 公开 API | 200 ok | `b-x-anthropic-pqc.json`、`b-x-cloudflare-ceo-main.json` |
| 2026-12-03 23:39–23:43 | 网易 InfoQ、爱范儿、Decrypt 报道 | `barking fetch` | 200 ok | `b-media-163.*`、`b-media-ifanr.*`、`b-media-decrypt.*` |
| 2026-12-03 23:44–23:59 | 官方声明与邮件截图渲染及裁切 | `barking shot render` + `cropbox` | 成功，3 张均已目视验收 | `images/13-pqc-joint-statement.png`、`14-pqc-agency-risk.png`、`15-wireguard-v2-mail.png` |
