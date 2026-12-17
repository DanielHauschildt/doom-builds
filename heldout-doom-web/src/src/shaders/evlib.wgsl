// Values taken from the neighbors of a sector (chapter 08 section 0.2).
var<private> nb_many:bool; var<private> nb_lf:i32; var<private> nb_hf:i32; var<private> nb_nf:i32; var<private> nb_lc:i32; var<private> nb_hc:i32; var<private> nb_ml:i32; var<private> nb_xl:i32;
fn across(l:i32,s:i32)->i32{ if((g[l+L_FLAGS]&4)==0){ return 0; } let f=g[l+L_FRONT]; return select(f,g[l+L_BACK],f==s); }
fn neigh(s:i32){
 let own=g[s+S_FLOORH]; nb_lf=own; nb_many=false; nb_hf=-500*FU; nb_lc=MAXI; nb_hc=0; nb_ml=g[s+S_LIGHT]; nb_xl=0; nb_nf=own; var lim=own; var n=0; var best=MAXI; var any=false;
 let a=g[s+S_LSTART]; let c=g[s+S_LCOUNT];
 for(var i=0;i<c;i++){ let o=across(g[a+i],s); if(o==0){ continue; } let fh=g[o+S_FLOORH]; let ch=g[o+S_CEILH]; let lt=g[o+S_LIGHT];
  nb_lf=min(nb_lf,fh); nb_hf=max(nb_hf,fh); nb_lc=min(nb_lc,ch); nb_hc=max(nb_hc,ch); nb_ml=min(nb_ml,lt); nb_xl=max(nb_xl,lt);
  if(fh>lim){ n+=1; best=select(min(best,fh),fh,!any); any=true; if(n==22){ lim=fh; } if(n==23){ nb_many=true; } } }
 if(any){ nb_nf=best; } }
fn strobe(s:i32,dark:i32,sync:bool){ // needs neigh(s)
 let b=g[s+S_LIGHT]; var d=nb_ml; if(d==b){ d=0; } var c=1; if(!sync){ c=(rnd()&7)+1; } let o=new_mover(K_STROBE,s,c,d,b,dark,5,0,0); g[s+S_SPECIAL]=0; }
fn msg(p:i32,t:i32){ g[p+PL_MSG]=t+1; }
// effect of a special when crossed: class+type, 0x20000 works once
fn cross_code(s:i32)->i32{ let c=g[T_CROSS+clamp(s,0,141)]; return select(c,0,s<0||s>141); }
// when used: 0x10000 can be repeated, key in bits 20 and 21 (1 blue, 2 yellow, 3 red)
fn use_code(s:i32)->i32{ let c=g[T_USE+clamp(s,0,141)]; return select(c,0,s<0||s>141); }
