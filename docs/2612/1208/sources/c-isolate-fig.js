// 用法：把 FIGID 换成图 id（如 fig-IV.1）；可选 TAB（点哪个标签）与 OPENDETAILS（展开 details）。仅隔离版面（隐藏同级其他内容），不改图中任何数据；
// 浏览器翻译插件把按钮 "Share" 改成了 "占比"，这里还原为英文原文。
(async()=>{const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const FIGID='__FIGID__', TAB='__TAB__', OPEN=__OPEN__;
document.documentElement.style.zoom='1';
const f=document.getElementById(FIGID);
f.scrollIntoView({block:'center'});await sleep(1200);
if(TAB){const t=[...f.querySelectorAll('button,[role=tab]')].find(x=>x.innerText.trim().toUpperCase()===TAB);if(t)t.click();await sleep(1500);}
if(OPEN){f.querySelectorAll('details').forEach(d=>d.open=true);await sleep(800);}
f.querySelectorAll('button').forEach(b=>{if(b.innerText.trim()==='占比')b.innerText='Share'});
f.querySelectorAll('a,span').forEach(b=>{if(b.innerText&&b.innerText.trim()==='占比')b.innerText='Share'});
let n=f;while(n&&n!==document.body){const p=n.parentElement;if(!p)break;[...p.children].forEach(c=>{if(c!==n)c.style.display='none'});n=p;}
document.querySelectorAll('header,nav,footer,[class*=topBar],[class*=sticky]').forEach(e=>{if(!e.contains(f))e.style.display='none'});
n=f.parentElement;while(n&&n!==document.documentElement){n.style.maxWidth='none';n.style.width='auto';n.style.padding='0';n.style.margin='0';n.style.display='block';n.style.position='static';n.style.minHeight='0';n.style.height='auto';n.style.overflow='visible';n=n.parentElement;}
f.style.width='680px';f.style.margin='0 10px';f.style.maxWidth='680px';
document.documentElement.style.zoom='2';window.dispatchEvent(new Event('resize'));
window.scrollTo(0,0);await sleep(1800);
const r=f.getBoundingClientRect();
return JSON.stringify({top:r.top,h:r.height,w:r.width,left:r.left,text:f.innerText.replace(/\n/g,' | ').slice(0,300)})})()
