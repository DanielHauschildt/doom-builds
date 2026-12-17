// node play.mjs '<address options>' 'cmd;cmd;...' <tag>: plays the page with scripted input; screenshots go to /home/doombuild20/t/web/<tag>-<name>.png
// commands: wait <frames> | press <key> | down <key> | up <key> | type <text> | click | move <dx> <dy> | shot <name> | eval <js> | reload [options]
import {launch,PAGE} from './cdp.mjs'; import fs from 'node:fs';
const [q,script,tag]=process.argv.slice(2); fs.mkdirSync('/home/doombuild20/t/web',{recursive:true});
const c=await launch([...(process.env.VK?['--use-angle=vulkan','--enable-features=Vulkan,DefaultANGLEVulkan,VulkanFromANGLE']:[]),'--autoplay-policy=no-user-gesture-required']); const t0=Date.now(); const sl=ms=>new Promise(r=>setTimeout(r,ms));
const ready=async()=>{for(;;){await sl(1500);const t=await c.eval(`document.getElementById('box')?.innerText??'x'`);if(!t.trim())return;if(/wrong|can't|Choose/.test(t)||Date.now()-t0>400000){console.log(t);await c.shot(`/home/doombuild20/t/web/${tag}-fail.png`);c.close();process.exit(1);}}};
await c.goto(`${PAGE}?${q}`); await ready(); console.log('started',Date.now()-t0);
const codes={enter:['Enter','Enter',13],esc:['Escape','Escape',27],space:[' ','Space',32],up:['ArrowUp','ArrowUp',38],down:['ArrowDown','ArrowDown',40],left:['ArrowLeft','ArrowLeft',37],right:['ArrowRight','ArrowRight',39],ctrl:['Control','ControlLeft',17],tab:['Tab','Tab',9],shift:['Shift','ShiftLeft',16]};
const kd=k=>{if(codes[k])return codes[k];const f=/^f(\d+)$/.exec(k);if(f)return ['F'+f[1],'F'+f[1],111+ +f[1]];return [k,/\d/.test(k)?'Digit'+k:'Key'+k.toUpperCase(),k.toUpperCase().charCodeAt(0)];};
const key=async(t,k)=>{const [key,code,vk]=kd(k);await c.S('Input.dispatchKeyEvent',{type:t?(key.length===1?'keyDown':'rawKeyDown'):'keyUp',key,code,windowsVirtualKeyCode:vk,text:t&&key.length===1?key:undefined});};
const frames=async n=>{const a=await c.eval('doom.frames');const t=Date.now();while((await c.eval('doom.frames'))<a+n){await sl(30);if(Date.now()-t>120000){console.log('no progress',await c.eval(`document.getElementById('box').innerText`));break;}}};
for(const l of script.split(script.includes('\n')?'\n':';')){const w=l.trim().split(/\s+/);switch(w[0]){
 case 'wait':await frames(+w[1]);break; case 'press':await key(1,w[1]);await frames(2);await key(0,w[1]);await frames(2);break; case 'down':await key(1,w[1]);break;case 'up':await key(0,w[1]);break;
 case 'type':for(const k of w[1]){await key(1,k);await key(0,k);await frames(1);}break;
 case 'click':await c.S('Input.dispatchMouseEvent',{type:'mousePressed',x:500,y:300,button:'left',buttons:1,clickCount:1});await sl(100);await c.S('Input.dispatchMouseEvent',{type:'mouseReleased',x:500,y:300,button:'left',buttons:0,clickCount:1});await sl(300);break;
 case 'move':await c.S('Input.dispatchMouseEvent',{type:'mouseMoved',x:500+ +w[1],y:300+ +w[2],button:'none'});break;
 case 'shot':await c.shot(`/home/doombuild20/t/web/${tag}-${w[1]}.png`);break; case 'eval':console.log(JSON.stringify(await c.eval(w.slice(1).join(' '))));break;
 case 'reload':await c.goto(`${PAGE}?${w[1]||q}`);await ready();break;
}}
c.close();process.exit(0);
