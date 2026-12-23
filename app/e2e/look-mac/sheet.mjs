import fs from "node:fs"; import {launch,MOCKUP} from "./lib.mjs"; import {O} from "./kit.mjs"; const M=MOCKUP;
const sheets=JSON.parse(fs.readFileSync(process.argv[2],"utf8")); const b=await launch();
await Promise.all(Object.entries(sheets).map(async([name,{x,w,h,items,y=0}])=>{const p=await b.newPage({viewport:{width:(w+6)*items.length,height:h+20}});
 const u=f=>"data:image/png;base64,"+fs.readFileSync((f.startsWith("M:")?M+f.slice(2):f.startsWith("/")?f:O+f)+".png").toString("base64");
 await p.setContent(`<body style="margin:0;background:#a33;display:flex;gap:6px;font:12px sans-serif;color:#fff">`+items.map(f=>`<div><div style="height:20px">${f}</div><div style="width:${w}px;height:${h}px;background:url(${u(f)}) -${x}px -${y}px"></div></div>`).join(""));await p.waitForTimeout(300);await p.screenshot({path:O+"lamina-"+name+".png"});await p.close()}));await b.close();process.exit(0)
