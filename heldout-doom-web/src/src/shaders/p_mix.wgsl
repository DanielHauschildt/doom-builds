// One block of sound: 315 stereo frames with 11025 Hz (chapter 11 section 6.2), one invocation per frame.
@compute @workgroup_size(8) fn main(@builtin(global_invocation_id) id:vec3<u32>){
 if(g[G_PC]!=P_WMIX){ return; } let i=i32(id.x); if(i==319){ g[G_PARDONE]=1; } if(i>=315){ return; } var l=0; var r=0;
 for(var c=0;c<16;c++){ let h=CHAN+c*8; if(g[h]==0||g[h+5]<=0){ continue; } let k=(i*(g[h+6]>>16u))/11025; if(k>=g[h+5]){ continue; } let s=(wb(g[h+4]+k)-128)*256; l+=(s*(((254-g[h+3])*g[h+2])/127))/255; r+=(s*((g[h+3]*g[h+2])/127))/255; }
 g[AUQ+g[G_AUN]*315+i]=(clamp(l,-32768,32767)&0xffff)|(clamp(r,-32768,32767)<<16u); }
