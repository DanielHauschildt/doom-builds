// Minimal DevTools-protocol driver for headless Chrome over the pipe (fd 3/4), for testing the page.
import {spawn} from 'node:child_process'; import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path';
export async function launch(extra=[]){
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'chr-'));
 const p=spawn('google-chrome',['--headless=new','--no-sandbox','--enable-unsafe-webgpu','--enable-unsafe-swiftshader','--use-webgpu-adapter=swiftshader','--allow-file-access-from-files','--user-data-dir='+dir,'--remote-debugging-pipe','--window-size=1000,800',...extra],{stdio:['ignore','ignore',process.env.CHROME_LOG?'inherit':'ignore','pipe','pipe']});
 let id=0,buf=Buffer.alloc(0); const pend=new Map(), ev=[];
 p.stdio[4].on('data',d=>{buf=Buffer.concat([buf,d]);let i;while((i=buf.indexOf(0))>=0){const m=JSON.parse(buf.subarray(0,i).toString());buf=buf.subarray(i+1);if(m.id){const f=pend.get(m.id);pend.delete(m.id);m.error?f[1](new Error(JSON.stringify(m.error))):f[0](m.result);}else for(const f of ev)f(m);}});
 const send=(method,params={},sessionId)=>new Promise((a,b)=>{const i=++id;pend.set(i,[a,b]);p.stdio[3].write(JSON.stringify({id:i,method,params,sessionId})+'\0');});
 const {targetId}=await send('Target.createTarget',{url:'about:blank'});
 const {sessionId}=await send('Target.attachToTarget',{targetId,flatten:true});
 const S=(m,q)=>send(m,q,sessionId); await S('Page.enable');await S('Runtime.enable');await S('Log.enable');
 ev.push(m=>{if(m.method==='Page.javascriptDialogOpening'){S('Page.handleJavaScriptDialog',{accept:true});}
  if(m.method==='Runtime.consoleAPICalled')console.log('[page]',m.params.args.map(a=>a.value??a.description).join(' ')); if(m.method==='Runtime.exceptionThrown')console.log('[exc]',m.params.exceptionDetails.exception?.description??m.params.exceptionDetails.text);});
 return {S,goto:u=>S('Page.navigate',{url:u}),eval:async e=>{const r=await S('Runtime.evaluate',{expression:e,awaitPromise:true,returnByValue:true});if(r.exceptionDetails)throw new Error(r.exceptionDetails.exception?.description??r.exceptionDetails.text);return r.result.value;},shot:async f=>{const r=await S('Page.captureScreenshot',{format:'png'});fs.writeFileSync(f,Buffer.from(r.data,'base64'));},close:()=>{p.kill('SIGKILL');try{fs.rmSync(dir,{recursive:true,force:true,maxRetries:5})}catch{}}};
}
export const PAGE='file://'+path.resolve(path.dirname(new URL(import.meta.url).pathname),'../../dist/index.html');
