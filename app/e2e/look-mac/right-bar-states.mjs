import fs from "node:fs"; import {launch,open} from "./lib.mjs"; import {O,side,toDoc,toTask,geo} from "./kit.mjs"; const part=process.argv[2];
const b=await launch(); const log=[]; const T={harmony:"cool",serene:"warm",symmetry:"neutral"};
const J=[]; const add=(n,o,f)=>J.push(async()=>{const {look="harmony",shape="tabs",theme="light",w=1600,h=852,long}=o;const p=await open(b,{theme,w,h,dist:"dist-right",opt:{rich:true,long,stored:{"tisty.windowLook":JSON.stringify({look,tone:T[look],rightBar:shape})}}});const id=`${shape}-${look}-mac-${theme}`;
 const S=async x=>{await p.waitForTimeout(300);await p.screenshot({path:`${O}${n}${x||""}.${id}.png`});log.push(`${n}${x||""}.${id} ${await p.evaluate(geo)}`)};
 try{await f(p,S)}catch(e){console.log("FALLA",n,id,String(e).split("\n")[0].slice(0,200))}if(p.errs.length)console.log("ERR",n,id,p.errs.slice(0,2));await p.context().close()});
const turn=p=>p.locator("[data-side-turn]:visible").first().click({timeout:3000});
if(part==="a"){ // detalle completo y listas
 for(const look of ["harmony","serene","symmetry"])for(const theme of ["light","dark"]){add("detalle2",{look,theme},async(p,S)=>{await toTask(p);await p.waitForTimeout(500);await S()});
  add("tareas2.listas",{look,theme},async(p,S)=>{await p.mouse.click(700,650);await p.getByRole("tab",{name:"Listas"}).click();await S()})}
 add("datos2",{},async(p,S)=>{await toDoc(p);await p.getByRole("tab",{name:"Datos"}).click();await S()});
 add("tareas2",{shape:"whole"},async(p,S)=>{await p.mouse.click(700,650);await S()})}
if(part==="b"){ // anchos
 for(const w of [1200,1360])for(const shape of ["tabs","whole","rail"]){add("a"+w+".doc",{w,h:760,shape},async(p,S)=>{await toDoc(p);await S()});add("a"+w+".tareas",{w,h:760,shape},async(p,S)=>{await p.mouse.click(700,650);await S();await toTask(p);await S(".detalle")})}
 add("a1200.doc",{w:1200,h:760,theme:"dark"},async(p,S)=>{await toDoc(p);await S()})}
if(part==="c"){ // oculto, plegada, índice largo, exportar, otras vistas con detalle
 add("oculta.doc",{},async(p,S)=>{await toDoc(p);await turn(p);await S()});add("oculta.tareas",{},async(p,S)=>{await turn(p);await p.mouse.click(700,650);await S()});
 for(const look of ["harmony","serene"])add("plegada.doc",{look},async(p,S)=>{await toDoc(p);await p.getByRole("button",{name:/Plegar la barra/}).first().click();await S()});
 for(const shape of ["tabs","whole","rail"])add("largo.doc",{shape,long:true},async(p,S)=>{await toDoc(p);if(shape==="rail")await p.locator(".side-frame").getByRole("button",{name:"Índice"}).click();await S()});
 add("exportar.doc",{},async(p,S)=>{await toDoc(p);await p.locator(".side-foot").getByRole("button",{name:/Exportar/}).click();await S()});
 add("exportar.doc",{shape:"rail"},async(p,S)=>{await toDoc(p);await p.locator(".side-frame").getByRole("button",{name:/Exportar/}).click();await S()});
 add("foco.doc",{},async(p,S)=>{await toDoc(p);await p.getByRole("tab",{name:"Índice"}).focus();await p.keyboard.press("ArrowRight");await S()});
 add("prioridades",{},async(p,S)=>{await side(p,/^Prioridades/).click();await p.waitForTimeout(300);await p.getByText("Responder a Camila").first().click();await p.waitForTimeout(500);await S(".detalle")})}
if(part==="d"){for(const w of [1200,1360])for(const shape of ["tabs","whole","rail"])for(const theme of w===1200?["light","dark"]:["light"])if(!(w===1360&&shape==="rail"))add("a"+w+".docabierto",{w,h:760,shape,theme},async(p,S)=>{await toDoc(p);await turn(p);await S();if(shape==="rail"&&theme==="light"){await p.locator(".side-frame").getByRole("button",{name:"Índice"}).click();await S(".indice")}})}
if(part==="e"){
 for(const [look,theme] of [["harmony","light"],["harmony","dark"],["serene","light"]])add("encima.doc",{look,theme},async(p,S)=>{await toDoc(p);await p.getByRole("tab",{name:"Diseño"}).click();await p.locator(".side-measures").getByRole("button",{name:/Completo/}).click();await S();});
 add("encima1200.doc",{w:1200,h:760},async(p,S)=>{await toDoc(p);await turn(p);await p.getByRole("tab",{name:"Diseño"}).click();await p.locator(".side-measures").getByRole("button",{name:/Completo/}).click();await S()});
 add("esc",{},async(p,S)=>{await toTask(p);log.push("x {}");const f=()=>p.evaluate(()=>(document.activeElement?.getAttribute("aria-label")||document.activeElement?.innerText||document.activeElement?.tagName).slice(0,40));console.log("foco con detalle:",await f());await p.locator("[data-side-turn]:visible").click();await p.waitForTimeout(300);console.log("foco al cerrar:",await f(),"| detalle abierto:",await p.locator(".side-task").count(),"| panel Próximo:",await p.locator(".side-frame:visible").count())});
 add("esc2",{},async(p,S)=>{const X=()=>p.evaluate(()=>Math.round(document.querySelector("h1,h2").getBoundingClientRect().x));const a=await X();await toTask(p);const c=await X();await p.keyboard.press("Escape");await p.waitForTimeout(400);console.log("título x: con Próximo",a,"con detalle",c,"tras Esc",await X(),"detalle",await p.locator(".side-task").count())});
 add("colores",{look:"symmetry"},async(p,S)=>{await toDoc(p);console.log("pista/bloque simetría",await p.evaluate(()=>[".side-tabs",".side-pile"].map(q=>getComputedStyle(document.querySelector(q)).backgroundColor)))});
 add("colores",{look:"serene"},async(p,S)=>{await toDoc(p);console.log("pista/bloque sereno",await p.evaluate(()=>[".side-tabs",".side-block"].map(q=>getComputedStyle(document.querySelector(q)).backgroundColor)))});
 add("menu",{},async(p,S)=>{await toDoc(p);await p.locator(".side-foot").getByRole("button",{name:/Exportar/}).click();await p.waitForTimeout(200);console.log("menú",await p.evaluate(()=>{const r=document.querySelector("[role=menu]").getBoundingClientRect();return [r.x,r.y,r.width,r.height].map(Math.round)}))});
 add("compartir",{theme:"dark"},async(p,S)=>{await toDoc(p);await p.getByRole("tab",{name:"Datos"}).click();await p.getByText("Compartido").click();await S()});
}
await Promise.all([0,1,2].map(async()=>{while(J.length)await J.shift()()}));fs.writeFileSync(`log2-${part}.txt`,log.join("\n"));await b.close();process.exit(0)
