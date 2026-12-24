# b 组取证索引（barking digest，2026-12-25T01:51:14+08:00）

> 只是索引：每个词在各文本里命中的行，每个文件至多 3 处，大小写不敏感的子串匹配。没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。

## 来源

| 名称 | 结果 | 文本 | 网址 |
|---|---|---|---|
| cls-meta-glasses | ok | `b-cls-meta-glasses.txt`（5 KB） | https://www.cls.cn/detail/2572158 |
| toutiao-meta-glasses | blocked：正文过短（0 个非空白字符），可能要 JavaScript 渲染或被拦截 | — | https://m.toutiao.com/article/7722865021881860659/ |
| rbams-12601 | ok | `b-rbams-12601.txt`（1 KB） | https://data.rechtspraak.nl/uitspraken/content?id=ECLI:NL:RBAMS:2026:12601 |
| rbams-12602 | ok | `b-rbams-12602.txt`（1 KB） | https://data.rechtspraak.nl/uitspraken/content?id=ECLI:NL:RBAMS:2026:12602 |
| rbams-press | ok | `b-rbams-press.txt`（9 KB） | https://www.rechtspraak.nl/organisatie-en-contact/organisatie/rechtbanken/rechtbank-amsterdam/nieuws/2026/12/verkoop-meta-bril-in-nederland-verboden |
| ithome-meta-glasses | ok | `b-ithome-meta-glasses.txt`（6 KB） | https://www.ithome.com/html/it/1047182.htm |
| consumentenbond-uitspraak | ok | `b-consumentenbond-uitspraak.txt`（24 KB） | https://www.consumentenbond.nl/nieuws/2026/verbod-op-camerabril-van-meta-consumentenbond-ontzettend-blij-met-uitspraak |

抓取日志以外的文本：`b-rbams-12601-ruling.txt`、`b-rbams-12602-ruling.txt`

## 命中

### 「Meta-bril」（别名：Ray-Ban、Oakley）

- `b-rbams-12601-ruling.txt`（61 处，列前 3）
  - 61：…ok op sterkte verkrijgbaar zijn (hierna wordt elk model ‘de Meta-bril’ genoemd). Luxottica is eigenaar van het merk Ray-Ban en is…
  - 63：Hieronder zijn ter illustratie drie Meta-brillen afgebeeld:
  - 65：Voor de installatie en het gebruik van de Meta-bril is nodig dat een gebruiker de Meta AI-app downloadt, waarin…
- `b-rbams-12602-ruling.txt`（52 处，列前 3）
  - 53：…ok op sterkte verkrijgbaar zijn (hierna wordt elk model ‘de Meta-bril’ genoemd). De Consumentenbond heeft in een door haar inged…
  - 55：Hieronder zijn ter illustratie drie Meta-brillen afgebeeld:
  - 57：Voor de installatie en het gebruik van de Meta-bril is nodig dat de gebruiker de Meta AI-app downloadt, waarin …
- `b-rbams-press.txt`（9 处，列前 3）
  - 1：Verkoop Meta-bril in Nederland verboden | Rechtspraak
  - 18：Verkoop Meta-bril in Nederland verboden
  - 24：Verkoop Meta-bril in Nederland verboden

### 「dwangsom」（别名：10 miljoen euro、100.000）

- `b-consumentenbond-uitspraak.txt`（1 处）
  - 584：…ywet te laten voldoen. Doen zij dat niet, dan moet Meta een dwangsom betalen.
- `b-rbams-12601-ruling.txt`（15 处，列前 3）
  - 82：: Meta op straffe van een dwangsom met onmiddellijke ingang te verbieden om in Nederland een b…
  - 87：: Meta op straffe van een dwangsom met onmiddellijke ingang te gebieden met betrekking tot de …
  - 90：III. Meta op straffe van een dwangsom met onmiddellijke ingang te verbieden met behulp van de Met…
- `b-rbams-12602-ruling.txt`（6 处，列前 3）
  - 100：XIV. Meta hoofdelijk te veroordelen tot betaling van een dwangsom van
  - 101：…t XIII opgelegde verboden en geboden, met een maximum van € 100.000.000;
  - 239：…in de eerste plaats de vraag op of een gebod op straffe van dwangsommen tot het nemen van ‘passende maatregelen’ ter voorkoming …
- `b-rbams-press.txt`（3 处）
  - 28：… verboden houdt, moet het vanaf maandag 18 januari 2027 een dwangsom van 100 duizend euro per dag, met een maximum van 10 miljoe…
  - 45：Verbod en dwangsom
  - 47：… niet aan houdt, moet zij vanaf maandag 18 januari 2027 een dwangsomBedrag dat iemand moet betalen als hij niet voldoet aan een …

### 「Luxottica」（别名：Offlimits、Firewall、Consumentenbond）

- `b-cls-meta-glasses.txt`（2 处）
  - 51：此次裁决涉及两起民事诉讼，一起由荷兰消费者协会（Consumentenbond）提起，另一起由维权组织Offlimits和The Firewall共同提起。
  - 69：此次禁令仅适用于荷兰。11月24日，德国消费者组织联合会也宣布对Meta和雷朋眼镜制造商Luxottica采取法律行动。
- `b-consumentenbond-uitspraak.txt`（22 处，列前 3）
  - 1：Verbod camerabril van Meta. Consumentenbond blij met uitslag
  - 7：Homepage van de Consumentenbond [/]
  - 30：Download de app [/uitgelicht/consumentenbond-app]
- `b-ithome-meta-glasses.txt`（1 处）
  - 82：今年 9 月，荷兰公益组织 Offlimits 和 The Firewall 因隐私问题，要求 Meta 及眼镜制造商依视路陆逊梯卡停止在当地销售智能眼镜，双方随后对…
- `b-rbams-12601-ruling.txt`（76 处，列前 3）
  - 7：STICHTING OFFLIMITS,
  - 11：STICHTING FIREWALL
  - 34：LUXOTTICA GROUP S.P.A.
- `b-rbams-12602-ruling.txt`（52 处，列前 3）
  - 6：VERENIGING DE CONSUMENTENBOND
  - 33：Eiseres zal hierna de Consumentenbond worden genoemd. Gedaagden zullen hierna afzonderlijk Facebo…
  - 37：…ewall als eiseressen en Meta (zonder Facebook Nederland) en Luxottica Group S.p.A. als gedaagden. Ter zitting hebben alle eisers …
- `b-rbams-press.txt`（3 处）
  - 28：…ts en Firewall en de Consumentenbond startten tegen Meta en Luxottica, de aanbieders van de bril. Als Meta zich niet aan de verbo…
  - 31：… tegen verschillende bedrijven van Meta en brillenfabrikant Luxottica. In deze zaken gaat het om verschillende varianten van de z…
  - 47：…Offlimits en Firewall de vorderingen tegen brillenfabrikant Luxottica onvoldoende hebben onderbouwd, worden die vorderingen afgew…

### 「reeds verkochte」（别名：afgewezen）

- `b-rbams-12601-ruling.txt`（5 处，列前 3）
  - 87：… met onmiddellijke ingang te gebieden met betrekking tot de reeds verkochte exemplaren van de Meta-bril die in Nederland worden gebruik…
  - 117：…ng daartoe. De vorderingen ten aanzien van Luxottica worden afgewezen omdat deze onvoldoende zijn onderbouwd.
  - 269：… gebod om op straffe van dwangsommen de functionaliteit van reeds verkochte Meta-brillen aan te passen, zodat het niet langer mogelijk …
- `b-rbams-12602-ruling.txt`（8 处，列前 3）
  - 234：…gevorderde onder punt IV van het petitum zal dan ook worden afgewezen.
  - 243：Dit betekent dat vordering III wordt afgewezen.
  - 246：Omdat de primaire vorderingen gedeeltelijk worden afgewezen zullen de subsidiaire vorderingen worden beoordeeld.
- `b-rbams-press.txt`（1 处）
  - 47：…ttica onvoldoende hebben onderbouwd, worden die vorderingen afgewezen.

### 「Telegramgroep」（别名：32.000）

- `b-rbams-12601-ruling.txt`（1 处）
  - 231：…ische feesten, waarbij het beeldmateriaal is gedeeld in een Telegramgroep met 32.000 leden. Meta heeft niet weersproken dat dergelijk…
- `b-rbams-press.txt`（1 处）
  - 35：…llen zijn gefilmd, waarbij de beelden werden gedeeld in een Telegramgroep met ruim dertigduizend leden.
