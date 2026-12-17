// What items give (chapter 07 section 4).
fn give_ammo(p:i32,am:i32,n:i32)->bool{
 if(am>3){ return false; } let a=p+PL_AMMO+am; let old=g[a]; let mx=g[p+PL_MAXAMMO+am]; if(old==mx){ return false; }
 let load=g[T_LOAD+am]; var c=select(load/2,load*n,n>0); let sk=g[G_SKILL]; if(sk==0||sk==4){ c*=2; } g[a]=min(mx,old+c); if(old!=0){ return true; }
 let r=g[p+PL_READY]; let o=p+PL_OWNED;
 if(am==0&&r==0){ g[p+PL_PENDING]=select(1,3,g[o+3]!=0); } if(am==1&&r<=1&&g[o+2]!=0){ g[p+PL_PENDING]=2; }
 if(am==2&&r<=1&&g[o+5]!=0){ g[p+PL_PENDING]=5; } if(am==3&&r==0&&g[o+4]!=0){ g[p+PL_PENDING]=4; } return true; }
fn give_weapon(p:i32,w:i32,dr:bool)->bool{ let am=g[WPT+w*8]; let own=p+PL_OWNED+w; let dm=g[G_DEATHMATCH];
 if(g[G_NETGAME]!=0&&dm!=2&&!dr){ if(g[own]!=0){ return false; } g[p+PL_BONUSCNT]+=6; g[own]=1; let r=give_ammo(p,am,select(2,5,dm!=0)); g[p+PL_PENDING]=w; g[G_GAVEW]=1; return false; }
 var ok=false; if(am<4){ ok=give_ammo(p,am,select(2,1,dr)); } if(g[own]==0){ g[own]=1; g[p+PL_PENDING]=w; ok=true; } return ok; }
fn give_body(p:i32,n:i32)->bool{ if(g[p+PL_HEALTH]>=100){ return false; } let h=min(100,g[p+PL_HEALTH]+n); g[p+PL_HEALTH]=h; g[g[p+PL_MO]+O_HEALTH]=h; return true; }
fn give_armor(p:i32,c:i32)->bool{ if(g[p+PL_ARMOR]>=100*c){ return false; } g[p+PL_ARMCLASS]=c; g[p+PL_ARMOR]=100*c; return true; }
fn give_power(p:i32,w:i32)->bool{ let q=p+PL_POWER+w; switch(w){ case 0:{ g[q]=1050; } case 1:{ let r=give_body(p,100); g[q]=1; } case 2:{ g[q]=2100; g[g[p+PL_MO]+O_FLAGS]|=MF_shadowed; }
  case 3:{ g[q]=2100; } case 4:{ if(g[q]!=0){ return false; } g[q]=1; } default:{ g[q]=4200; } } return true; }
