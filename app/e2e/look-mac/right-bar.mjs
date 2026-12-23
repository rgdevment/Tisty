import fs from "node:fs"; import {launch,open} from "./lib.mjs"; import {O,side,toDoc,toTask,geo,contrast} from "./kit.mjs";
const [looks,shapes]=process.argv.slice(2).map(s=>s.split(",")); const b=await launch(); const log=[];
const job=async(look,tone,shape,theme)=>{const main=look==="harmony";const id=`${shape}-${look}.${tone}-mac-${theme}`;const low={};
 const go=async(kind,f)=>{const p=await open(b,{theme,dist:"dist-right",opt:{rich:true,stored:{"tisty.windowLook":JSON.stringify({look,tone,rightBar:shape})}}});
  const S=async(n,meas=true)=>{await p.waitForTimeout(250);await p.screenshot({path:`${O}${n}.${id}.png`});for(const x of await p.evaluate(contrast))low[x]??=n;if(meas&&theme==="light")log.push(`${n}.${id} ${await p.evaluate(geo)}`)};
  try{await f(p,S)}catch(e){console.log("FALLA",kind,id,String(e).split("\n")[0].slice(0,200))} if(p.errs.length)console.log("ERR",kind,id,p.errs.slice(0,2));await p.context().close()};
 const tabs=(p,n)=>p.locator(".side-frame").getByRole(shape==="rail"?"button":"tab",{name:n}).click({timeout:3000});
 await Promise.all([
 go("doc",async(p,S)=>{await toDoc(p);await S("documento");
  if(shape==="tabs"){await tabs(p,"Diseño");await S("documento.diseno");await tabs(p,"Datos");await S("documento.datos")}
  if(shape==="whole"){await p.locator(".side-fold summary").first().click();await S("documento.diseno")}
  if(shape==="rail"){for(const [n,k] of [["Índice","indice"],["Diseño","diseno"],["Datos","datos"],["Enlaces","enlaces"]]){try{await tabs(p,n);await S("documento."+k)}catch(e){console.log("sin",n,id)}}}}),
 go("tareas",async(p,S)=>{await p.mouse.click(700,650);await S("tareas");
  if(shape==="tabs"){await tabs(p,"Listas");await S("tareas.listas");await tabs(p,"Prioridades");await S("tareas.prioridades")}
  if(shape==="rail"){for(const [n,k] of [["Próximo","proximo"],["Listas","listas"],["Prioridades","prioridades"]]){await tabs(p,n);await S("tareas."+k)}}}),
 go("detalle",async(p,S)=>{await toTask(p);await S("detalle")})]);
 if(Object.keys(low).length)console.log("CONTRASTE",id,JSON.stringify(low))};
const T={harmony:"cool",serene:"warm",symmetry:"neutral"};
const q=looks.flatMap(l=>shapes.flatMap(s=>["light","dark"].map(t=>()=>job(l,T[l],s,t))));
await Promise.all([0,1].map(async()=>{while(q.length)await q.shift()()}));fs.writeFileSync(`log-${looks}-${shapes}.txt`,log.join("\n"));await b.close();process.exit(0)
