(() => {
  const RD=Date, off=RD.now()-new RD(2026,11,22,10,5).getTime();
  window.Date=class extends RD{constructor(...a){a.length?super(...a):super(RD.now()-off)} static now(){return RD.now()-off}};
  const O=window.__opt||{};
  for(const [k,v] of Object.entries(O.stored||{})) localStorage.setItem(k,v);
  const day=n=>{const d=new Date();d.setDate(d.getDate()+n);return d.toLocaleDateString("sv-SE")};
  const at=(n,h)=>({at:day(n)+(h?` ${h}:00`:" 00:00:00"),tz:"America/Santiago",floating:true,has_time:!!h});
  const L=[["l1","Trabajo"],["l2","Casa"],["l3","Estudio"],["l4","Salud"]].map(([id,name],i)=>({id,name,order:"a"+i}));
  let n=0; const T=(title,list,d,x={})=>{const id="01"+String(++n).padStart(3,"0");return {id,title,status:"open",priority:"unset",order:"a"+id,steps:[],log:[],volume:{},print:id,...(list?{list}:{}),...(d===null?{}:{date:Array.isArray(d)?at(...d):at(d)}),...x}};
  const tasks=[
    T("Preparar la presentación del trimestre","l1",0,{priority:"do",description:"Reunir las cifras de cada equipo.",steps:[{id:"s1",text:"Pedir las cifras",done:true,order:"1"},{id:"s2",text:"Armar el borrador",done:false,order:"2"}]}),
    T("Responder a Camila sobre el contrato","l1",0,{priority:"do"}),
    T("Leer el capítulo 4 de tipografía","l3",0),T("Pagar la cuenta de la luz","l2",0),T("Ordenar el escritorio","l2",0),T("Llamar al taller por la revisión del auto","l2",0),
    T("Entregar la encuesta al equipo","l1",1),T("Comprar los regalos que faltan","l2",1),T("Enviar las fotos del paseo a la familia","l2",1),T("Reservar hora con el dentista","l4",1),
    T("Definir el tema del taller de enero","l1",2),T("Revisar el presupuesto de la cocina","l2",6),T("Regar las plantas","l2",7),
    T("Renovar la suscripción del diario",null,null),T("Elegir el libro del club",null,null),T("Cambiar la ampolleta del pasillo",null,null)];
  if(O.dense){tasks.push(
    T("Actualizar el informe de gastos compartidos","l1",-6),T("Devolver el libro","l3",-3),
    T("Reunión con diseño","l1",[1,"09:30"],{priority:"decide"}),T("Confirmar la asistencia de los proveedores internacionales al desayuno de cierre","l1",1,{deadline:at(1)}),T("Electroencefalografista: pedir interconsulta","l4",3,{priority:"delegate"}),
    T("Cena de Nochebuena","l2",[2,"21:00"]),T("Comprar pan de pascua","l2",2),T("Caminar","l4",4,{priority:"minor"}),T("Llamar a la abuela","l2",5),
    T("Pagar el arriendo","l2",8,{priority:"do"}),T("Cerrar el año contable","l1",9),T("Brindis","l2",9),
    T("Ordenar las fotos de 2019","l2",null),T("Buscar una receta nueva para el domingo en familia","l2",null),T("Aprender a afinar la guitarra",null,null),T("Vender la bicicleta",null,null));
    for(let i=0;i<5;i++)tasks.push(T(["Revisar correos","Subir las fotos","Enviar la factura","Hacer la copia","Preparar la mochila"][i],"l1",0))}
  if(O.empty) tasks.length=0;
  const tag=(i,x)=>Object.assign(tasks[i]||{},x);
  if(O.rich){tag(0,{tags:["informe"]});tag(1,{tags:["contrato"]});tag(2,{tags:["lectura"]});tag(5,{priority:"minor"});tag(6,{priority:"delegate"});tag(10,{priority:"decide"});tag(11,{priority:"decide"});tasks[12].repeat={from:"due",each:{every:1,unit:"week"}}}
  const F=[["f1","Viajes",null],["f2","Trabajo",null],["f3","Casa",null]].map(([id,name,parent])=>({id,name,parent,icon:null,holds:2,archived:false,away:false}));
  const docs=!O.rich?[]:[["d1","Viaje al sur","f1"],["d2","Ruta de los lagos","f1"],["d3","Informe del trimestre","f2"],["d4","Ideas para el taller de enero","f2"],["d5","Notas de cocina","f3"],["d6","Plan del huerto",null]].map(([id,title,folder],i)=>({id,file:"demo-000"+i,title,told:true,bytes:900+i*500,wrote:day(-i)+"T21:27:00Z",folder,archived:false,away:false,tags:i%2?[]:["viaje"]}));
  const has=(t,f)=>t.date&&f(t.date.at.slice(0,10));
  const cnt=()=>({tasks:tasks.length,tray:tasks.filter(t=>!t.date).length,today:tasks.filter(t=>has(t,d=>d===day(0))).length,upcoming:tasks.filter(t=>has(t,d=>d>day(0))).length,repeating:tasks.filter(t=>t.repeat).length,all:tasks.length,overdue:0,late:tasks.filter(t=>has(t,d=>d<day(0))).length,quadrants:tasks.filter(t=>t.priority==="unset").length,due:tasks.filter(t=>has(t,d=>d===day(0))).length,now:6,...Object.fromEntries(["do","decide","delegate","minor"].map(k=>[k,tasks.filter(t=>t.priority===k).length])),inbox:3,undated:3,docs:docs.length,...Object.fromEntries(L.map(l=>[l.id,tasks.filter(t=>t.list===l.id).length]))});
  const settings={quiet:["beaver"],holds:{},shares:false,onlySharedAbove:0,locale:"es",historyDays:30};
  const log=window.__calls=[],miss=window.__miss={},ears={};
  const snap=(v={})=>{const o=v.archive?[]:tasks.filter(x=>v.window==="today"?has(x,d=>d<=day(0)):v.window==="upcoming"?has(x,d=>d>day(0)):v.list?x.list===v.list:true);
    return {tasks:o,total:o.length,soonest:{},ahead:tasks.filter(t=>has(t,d=>d>day(0))).map(task=>({task,on:task.date.at.slice(0,10),due:false})),routines:[],lists:L,every:L,shelved:[],tags:[],counts:cnt(),locale:"es",agents:{},wholes:{}}};
  const find=a=>tasks.find(x=>x.id===a.id);
  const H={settle_in:()=>({ran:false,brought:false,agrees:true}),sync_state:()=>({asked:true,greets:false,clouds:[],mode:"none"}),snapshot:a=>snap(a.view),task:find,task_of:a=>{const t={...find(a)};delete t.print;return t},
    docs:()=>({folders:O.rich?F:[],docs,trashed:0}),docs_with_task:()=>[],docs_catch_up:()=>[],task_story:a=>({id:a.id,pages:[]}),read:a=>({title:a.text||"",tags:[],spans:[],offers:[]}),
    settings:()=>settings,keep_settings:a=>a.settings,waking:()=>({offered:true,wakes:false,theirs:false}),shortcut:()=>"cmd+shift+space",shortcuts_offered:()=>["cmd+shift+space"],
    places_rules:()=>null,about:()=>({version:"1.60.0",build:"demo"}),update_look:()=>true,update_ready:()=>null,
    "plugin:event|listen":a=>{(ears[a.event]??=[]).push(a.handler);return 1},"plugin:event|unlisten":()=>null,"plugin:window|is_focused":()=>true,"plugin:window|theme":()=>O.theme||"light",
    draws_heic:()=>true,twinned:()=>[],icons:()=>[],families:()=>[],plugins_listed:()=>[],plugins_community:()=>false,search:()=>({tasks:[],docs:[]}),tip_due:()=>null,star_due:()=>false,door_due:()=>null,
    doc_opened:()=>({body:O.md,print:"p1"}),doc_read:()=>O.md,task_doc_open:()=>({file:'t_x-0001',body:O.tmd,held:true}),doc_placed:a=>[...new TextEncoder().encode(a.body===O.tmd?O.thtml:O.html)],doc_drawn:()=>[...new TextEncoder().encode(O.html)],doc_placed_near:()=>null,doc_facts:()=>({made:Math.floor(Date.now()/1000)-600,wrote:Math.floor(Date.now()/1000)-600,bytes:611,pages:0,author:null,editor:null,born:null,signedAs:null,editedAs:null}),doc_versions:()=>({versions:[],kept:0}),doc_backable:()=>false,doc_heads:()=>[],mends_in:()=>[],cards_drawn:()=>[],doc_cited_by:()=>[],mothers_offered:()=>[]};
  let cb=0; window.__args=[];
  window.__TAURI_INTERNALS__={metadata:{currentWindow:{label:"main"},currentWebview:{windowLabel:"main",label:"main"}},plugins:{},
    transformCallback(f){const id=++cb;window["_"+id]=f;return id},unregisterCallback(){},convertFileSrc:(p,s="asset")=>`${s}://localhost/${encodeURIComponent(p)}`,
    async invoke(cmd,args={}){log.push(cmd);window.__args.push([cmd,JSON.stringify(args).slice(0,300)]);
      if(/patch|edit|update_task|change/.test(cmd)&&args.id&&find(args)){const p=args.patch||args.changes||args.change||args; const t=find(args); if(p.noDate)delete t.date; else if(p.date)t.date={at:p.date.length>10?p.date:p.date+" 00:00:00",tz:"America/Santiago",floating:true,has_time:p.date.length>10}; return structuredClone(t)}
      if(cmd in H) return structuredClone(await H[cmd](args)); miss[cmd]=(miss[cmd]||0)+1; return null}};
  window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};
})();
