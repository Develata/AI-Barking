#!/bin/zsh
# b-shot-el.sh <out.png> <startIdx> <endIdx> [padTop] [padBottom]
# 以页面中 h1,h2,h3,figure,p,blockquote 序列的下标定位，滚动到起点后用 opencli 截 700 CSS px 版式（zoom 2）；输出到 scratchpad。
S=b-shot
OUT=$1; A=$2; B=$3; PT=${4:-30}; PB=${5:-30}
opencli browser --session $S eval "(()=>{document.documentElement.style.zoom='2';document.body.style.paddingRight='70px';const L=[...document.querySelectorAll('h1,h2,h3,figure,p.tldr,blockquote,p')];window.scrollTo(0,0);const a=L[$A].getBoundingClientRect().top+scrollY-$PT;const b=L[$B].getBoundingClientRect().bottom+scrollY+$PB;window.scrollTo(0,a);return JSON.stringify([a,b,b-a])})()" | tail -1 > /tmp/b-shot-el.out 2>/dev/null
cat /tmp/b-shot-el.out
H=$(python3 -I -c "
import json,re
s=open('/tmp/b-shot-el.out').read()
m=re.search(r'\[([\d\.\-]+),([\d\.\-]+),([\d\.\-]+)\]',s)
print(int(float(m.group(3)))+4)")
sleep 1
opencli browser --session $S screenshot "$OUT" --width 1400 --height $H | tail -1
