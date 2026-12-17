// Shared by the passes that draw the 3D view (chapter 09).
fn cm(light:i32,c:i32)->i32{ return wb(g[G_CMAP]+light*256+c); }
fn colb(p:i32,comp:bool,e:i32)->i32{ if(comp){ return gb(p); } if(p>=e){ return 0; } return wb(p); }
fn wall_light(s:i32,q:i32)->i32{ if(q<0){ return -1-q; } let j=min(i32(u32(s)>>12u),47); return clamp(60-4*q-(160*j)/g[G_VW],0,31); }
