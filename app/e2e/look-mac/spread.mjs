import {launch,open,reparto,view,SHOTS} from "./lib.mjs"; const out=SHOTS; const b=await launch();
await Promise.all(["light","dark"].map(async theme=>{const p=await open(b,{theme}); try{await reparto(p); for(const [n,v] of [["w","Semana"],["g","Agenda"],["m","Mes"]]){await view(p,v);await p.screenshot({path:`${out}reparto.${n}-mac-${theme}.png`})}}catch(e){console.log(String(e).slice(0,400));await p.screenshot({path:out+"err.png"})}
 console.log(theme,p.errs.slice(0,5),await p.evaluate(()=>JSON.stringify(window.__miss)))}));await b.close();process.exit(0)
