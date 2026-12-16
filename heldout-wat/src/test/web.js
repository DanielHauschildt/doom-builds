// Browser page check without any network: Chrome is driven over a pipe and every request is answered from local files.
// usage: node test/web.js <iwad> <output dir>
const fs=require('fs'),path=require('path'),{spawn}=require('child_process');
const root=path.join(__dirname,'..'),iwad=process.argv[2],out=process.argv[3];
const prof=fs.mkdtempSync('/tmp/doomweb-');
const ch=spawn('google-chrome',['--headless=new','--no-sandbox','--disable-gpu','--no-first-run','--disable-background-networking','--no-proxy-server',
 '--host-resolver-rules=MAP * ~NOTFOUND','--autoplay-policy=no-user-gesture-required','--remote-debugging-pipe','--user-data-dir='+prof,'--window-size=800,700','about:blank'],
 {stdio:['ignore','ignore','ignore','pipe','pipe']});
const done=c=>{ch.kill();setTimeout(()=>{fs.rmSync(prof,{recursive:true,force:true,maxRetries:5});process.exit(c);},700);};
setTimeout(()=>{console.log('TIMEOUT');done(1);},60000);
let id=0,buf=Buffer.alloc(0),sid,errs=0;const p={};
const c=(method,params={})=>new Promise(r=>{p[++id]=r;ch.stdio[3].write(JSON.stringify({id,method,params,sessionId:sid})+'\0');});
const types={'.html':'text/html','.js':'text/javascript','.wasm':'application/wasm'};
function ev(d){
 if(d.method==='Fetch.requestPaused'){const u=new URL(d.params.request.url).pathname,f=u==='/iwad.wad'?iwad:path.join(root,u);
  if(!fs.existsSync(f)){console.log('404',u);return c('Fetch.fulfillRequest',{requestId:d.params.requestId,responseCode:404});}
  c('Fetch.fulfillRequest',{requestId:d.params.requestId,responseCode:200,responseHeaders:[{name:'Content-Type',value:types[path.extname(f)]||'application/octet-stream'}],body:fs.readFileSync(f).toString('base64')});}
 if(d.method==='Runtime.exceptionThrown'){errs++;console.log('EXCEPTION',JSON.stringify(d.params).slice(0,600));}}
ch.stdio[4].on('data',b=>{buf=Buffer.concat([buf,b]);let i;while((i=buf.indexOf(0))>=0){const d=JSON.parse(buf.subarray(0,i));buf=buf.subarray(i+1);if(d.id){if(d.error)console.log('CDP',d.error.message);p[d.id](d.result||{});}else ev(d);}});
const z=n=>new Promise(r=>setTimeout(r,n));
const shot=async n=>fs.writeFileSync(path.join(out,n+'.png'),Buffer.from((await c('Page.captureScreenshot',{format:'png'})).data,'base64'));
const key=(type,code)=>c('Input.dispatchKeyEvent',{type,code,key:code});
const k=async(code,ms=80)=>{await key('keyDown',code);await z(ms);await key('keyUp',code);await z(200);};
(async()=>{
 const t=await c('Target.createTarget',{url:'about:blank'});sid=(await c('Target.attachToTarget',{targetId:t.targetId,flatten:true})).sessionId;
 await c('Runtime.enable');await c('Page.enable');await c('Fetch.enable',{patterns:[{urlPattern:'*'}]});
 await c('Page.navigate',{url:'http://localhost/web/index.html?iwad=/iwad.wad'});await z(5000);await shot('web-title');
 await k('Enter');await shot('web-menu');await k('Enter');await k('Enter');await z(2500);await shot('web-start');
 await k('ArrowUp',600);await key('keyDown','ControlLeft');await z(250);await shot('web-fire');await key('keyUp','ControlLeft');
 await k('Tab');await z(300);await shot('web-map');
 console.log('state',JSON.stringify((await c('Runtime.evaluate',{expression:'[document.getElementById("status").textContent, audio&&audio.state, audioTime]',returnByValue:true})).result));
 console.log('exceptions',errs);done(errs?1:0);
})();
