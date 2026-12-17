// node hash.mjs <wad> <demo> <tics> <reference statehash file>: state hashes of the page against the native program's
import {launch,PAGE} from './cdp.mjs'; import fs from 'node:fs';
const [wad,demo,tics,ref]=process.argv.slice(2); const c=await launch(); const t0=Date.now();
await c.goto(`${PAGE}?iwad=${wad}&demo=${demo}&hash=${tics}`);
for(;;){await new Promise(r=>setTimeout(r,3000)); const t=await c.eval(`document.getElementById('box').innerText`);
 if(await c.eval('!!window.hashLines')){const l=await c.eval('hashLines'); const r=fs.readFileSync(ref,'utf8').trim().split('\n').slice(0,l.length); const b=l.findIndex((x,i)=>x!==r[i]);
  console.log(wad,demo,'lines',l.length,b<0?'ALL EQUAL':'differs at '+b+'\n'+l[b]+'\n'+r[b], ((Date.now()-t0)/1000).toFixed(0)+'s');break;}
 if(/wrong|can't/.test(t)||Date.now()-t0>+(process.env.TMO||550)*1000){console.log(t);break;}}
c.close();process.exit(0);
