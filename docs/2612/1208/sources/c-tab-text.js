(async()=>{const sleep=ms=>new Promise(r=>setTimeout(r,ms));const out={};
for(const [id,tab] of [['fig-IV.2','LAST 8 WEEKS'],['fig-IV.7','SPEND'],['fig-V.1','OPEN / CLOSED'],['fig-IV.1','TOKENS']]){
const f=document.getElementById(id);f.scrollIntoView({block:'center'});await sleep(1200);
const t=[...f.querySelectorAll('button,[role=tab]')].find(x=>x.innerText.trim().toUpperCase()===tab);if(t){t.click();await sleep(1500);}
out[id+' / '+tab]=f.innerText;}
return JSON.stringify(out)})()
