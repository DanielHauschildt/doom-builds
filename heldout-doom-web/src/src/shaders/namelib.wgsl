// Finding lumps and textures by name.  Names are two words, in capitals, filled up with zeros.
fn nhash(a:i32,b:i32,m:i32)->i32{ let h=(u32(a)*0x9E3779B1u)^(u32(b)*0x85EBCA6Bu); return i32((h^(h>>15u))&u32(m)); }
fn find_lump(a:i32,b:i32)->i32{ var h=nhash(a,b,8191); for(var n=0;n<8192;n++){ let e=g[LHASH+h]; if(e==0){ return -1; } let l=LDIR+(e-1)*4; if(g[l+2]==a&&g[l+3]==b){ return e-1; } h=(h+1)&8191; } return -1; }
fn tex_find(a:i32,b:i32)->i32{ if((a&255)==45){ return 0; } var h=nhash(a,b,4095); for(var n=0;n<4096;n++){ let e=g[THASH+h]; if(e==0){ return -1; } let l=TEXD+(e-1)*TEXSZ; if(g[l]==a&&g[l+1]==b){ return e-1; } h=(h+1)&4095; } return -1; }
fn rdname(p:i32)->vec2<i32>{ var r=vec2<i32>(0,0); for(var i=0;i<8;i++){ var c=wb(p+i); if(c==0){ break; } if(c>=97&&c<=122){ c-=32; } if(i<4){ r.x|=c<<u32(i*8); } else { r.y|=c<<u32(i*8-32); } } return r; }
fn tex_at(p:i32)->i32{ let n=rdname(p); return tex_find(n.x,n.y); }
fn flat_at(p:i32)->i32{ let n=rdname(p); let l=find_lump(n.x,n.y); if(l<0){ return MINI; } return l-g[G_FLATBASE]; }
