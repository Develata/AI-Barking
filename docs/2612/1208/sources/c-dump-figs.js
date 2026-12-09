JSON.stringify({t:new Date().toISOString(),title:document.title,figs:[...document.querySelectorAll('figure')].map(f=>({id:f.id,text:f.innerText}))})
