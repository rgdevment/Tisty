import {launch,open,SHOTS} from "./lib.mjs"; const sets=process.argv.slice(2).map(s=>s.split(".")); const b=await launch(); const side=(p,n)=>p.locator("aside").first().getByRole("button",{name:n}).first();
const cr=()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});const rgba=s=>{c.clearRect(0,0,1,1);c.fillStyle="rgba(0,0,0,0)";c.fillStyle=s;c.fillRect(0,0,1,1);const d=c.getImageData(0,0,1,1).data;return[d[0],d[1],d[2],d[3]/255]};const over=(a,b)=>[0,1,2].map(i=>a[i]*a[3]+b[i]*(1-a[3])).concat(1);const lum=x=>{const f=x.slice(0,3).map(v=>{v/=255;return v<=.03928?v/12.92:((v+.055)/1.055)**2.4});return .2126*f[0]+.7152*f[1]+.0722*f[2]};const R=(a,b)=>{const x=lum(a),y=lum(b);return(Math.max(x,y)+.05)/(Math.min(x,y)+.05)};
 const base=document.documentElement.dataset.theme==="dark"?[24,24,26,1]:[255,255,255,1];const out={};
 for(const e of document.body.querySelectorAll("*")){const t=[...e.childNodes].filter(n=>n.nodeType===3&&n.data.trim()).map(n=>n.data.trim()).join(" ");if(!t||e.offsetWidth<4||getComputedStyle(e).visibility==="hidden")continue;let bgs=[base],op=1;const ch=[];for(let q=e;q;q=q.parentElement){ch.push(q);op*=+getComputedStyle(q).opacity}
  for(const q of ch.reverse()){const s=getComputedStyle(q);bgs=bgs.map(x=>over(rgba(s.backgroundColor),x));if(s.backgroundImage.includes("gradient")){const cs=s.backgroundImage.match(/rgba?\([^)]*\)/g)||[];bgs=cs.map(rgba).filter(x=>x[3]>.9)}if(!bgs.length)bgs=[base]}
  const s=getComputedStyle(e),col=rgba(s.color);col[3]*=op;let r=99,w;for(const x of bgs){const v=R(over(col,x),x);if(v<r){r=v;w=x}}const k=s.color+w;if(r<4.5&&!(k in out))out[k]=`${r.toFixed(2)} ${s.fontSize} «${t.slice(0,24)}» sobre ${w.slice(0,3).map(Math.round)}`}
 return Object.values(out)};
const job=async([look,tone],theme)=>{const opt={rich:true,stored:{"tisty.windowLook":JSON.stringify({look,tone})}};const low={};
 const run=async(w,h,pre,views)=>{const p=await open(b,{theme,w,h,dist:"dist-looks",opt});for(const n of views){try{
  if(n==="detalle")await p.locator("[data-row]").first().click({timeout:3000});
  if(n==="prioridades"){await p.keyboard.press("Escape");await p.keyboard.press("Escape");await side(p,/^Prioridades/).click({timeout:3000})}
  if(n==="carpeta")await side(p,/^Viajes/).click({timeout:3000});
  if(n==="resumen")await side(p,/^(Configuración|Ajustes)/).click({timeout:3000});
  if(n==="aspecto")await p.getByText(/^Aspecto y ventana$/).first().click({timeout:3000});
  await p.waitForTimeout(400);if(n==="tareas"){await p.evaluate(()=>window.__foc=document.activeElement?.outerHTML.slice(0,90));if(look==="harmony"&&pre==="")console.log("foco al abrir:",await p.evaluate(()=>window.__foc))}
  await p.screenshot({path:`${SHOTS}${pre}${n}-${look}.${tone}-mac-${theme}.png`});for(const x of await p.evaluate(cr))low[x]??=n}catch(e){console.log(look,tone,theme,n,String(e).split("\n")[0].slice(0,160))}}await p.context().close()};
 await run(1600,852,"",["tareas","detalle","prioridades","carpeta","resumen","aspecto"]);await run(1200,760,"angosta1200.",["tareas","prioridades"]);
 console.log(`${look}.${tone} ${theme} bajo 4,5:`,JSON.stringify(low,null,0))};
const q=sets.flatMap(s=>["light","dark"].map(t=>()=>job(s,t)));await Promise.all([0,1,2,3,4].map(async()=>{while(q.length)await q.shift()()}));await b.close();process.exit(0)
