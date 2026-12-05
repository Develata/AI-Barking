#!/bin/zsh
# B 组截图辅助（站点特定：Andon 页是 SPA 且表格在窄屏横向滚动，故先注入仅改版式的 CSS，不改任何文字与数字）
# 前置：opencli browser --session b-shot --window background open https://andonlabs.com/evals/mmm-bench
#       再 eval 设置 zoom=2、隐藏固定导航条、去掉主容器横向内边距（见 capture-log-b.md）
# 用法：b-shot.sh <输出绝对路径> <文本锚点> <距锚点元素顶部的偏移(设备像素,可负)> <截图高度(CSS px,宽 1280=640 CSS px×2 倍)> [第几个匹配,默认 1]
OUT="$1"; ANCHOR="$2"; OFF="$3"; H="$4"; N="${5:-1}"
RES=$(opencli browser --session b-shot eval "(()=>{const els=[...document.querySelectorAll('h1,h2,h3,figure,table,p,li,blockquote,div')].filter(e=>e.children.length<8&&(e.innerText||'').trim().startsWith(${(qqq)ANCHOR}));const e=els[${N}-1];if(!e)return 'NOTFOUND';const y=e.getBoundingClientRect().top+window.scrollY+(${OFF});window.scrollTo(0,y);return 'y='+Math.round(y)})()")
echo "$RES"
sleep 1
opencli browser --session b-shot screenshot "$OUT" --width 1280 --height "$H"
