import { createRequire } from "node:module"; import fs from "node:fs"; import path from "node:path"; import { fileURLToPath } from "node:url";
const {webkit}=createRequire(import.meta.url)("playwright");
setTimeout(()=>{console.log("LIMIT");process.exit(3)},+(process.env.LIM||55000)).unref();
export const here=path.dirname(fileURLToPath(import.meta.url)); const mime={".js":"text/javascript",".css":"text/css",".html":"text/html",".png":"image/png",".svg":"image/svg+xml",".woff2":"font/woff2",".wasm":"application/wasm",".json":"application/json"};
export const SHOTS=(process.env.LOOK_SHOTS||path.join(here,"shots"))+"/"; export const MOCKUP=(process.env.LOOK_MOCKUP||path.join(here,"mockup"))+"/"; fs.mkdirSync(SHOTS,{recursive:true});
export const launch=()=>webkit.launch({headless:true});
export async function open(b,{theme="light",w=1600,h=852,scale=1,dist="dist-spread",opt={}}={}){
  const c=await b.newContext({viewport:{width:w,height:h},deviceScaleFactor:scale,colorScheme:theme,locale:"es-CL",timezoneId:"America/Santiago"}); const p=await c.newPage(); p.errs=[];
  p.on("pageerror",e=>p.errs.push(String(e).slice(0,300))); p.on("console",m=>m.type()==="error"&&p.errs.push(m.text().slice(0,200)));
  await p.route("**/*",r=>{const u=new URL(r.request().url()); if(u.hostname!=="tisty.test")return r.abort(); const f=path.join(process.env.LOOK_DIST||here,dist,u.pathname==="/"?"index.html":decodeURIComponent(u.pathname)); return fs.existsSync(f)?r.fulfill({body:fs.readFileSync(f),contentType:mime[path.extname(f)]||"application/octet-stream"}):r.fulfill({status:404,body:""})});
  await p.addInitScript(o=>{window.__opt=o},{tmd:fs.readFileSync(here+'/md/tarea.md','utf8'),thtml:fs.readFileSync(here+'/md/tarea.html','utf8'),md:fs.readFileSync(here+'/md/viaje.md','utf8'),html:fs.readFileSync(here+'/md/viaje.html','utf8'),...(opt.long?{md:fs.readFileSync(here+'/md/largo.md','utf8'),html:fs.readFileSync(here+'/md/largo.html','utf8')}:{}),...opt,theme}); await p.addInitScript({path:here+"/mock.js"}); await p.goto("http://tisty.test/"); await p.waitForTimeout(1000); return p}
export const reparto=async p=>{await p.locator("aside").first().getByRole("button",{name:/^Reparto/}).first().click({timeout:5000});await p.waitForTimeout(400)};
export const view=async(p,n)=>{await p.getByRole("button",{name:n,exact:true}).click();await p.waitForTimeout(350)};
