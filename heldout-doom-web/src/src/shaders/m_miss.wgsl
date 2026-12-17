// Launching missiles (chapter 04 section 6.2)
case P_MISSILE:{ // a0 from, a1 at, a2 type; rv missile
 push(a0); push(a1); let o=a0; a3=a2; a0=g[o+O_X]; a1=g[o+O_Y]; a2=g[o+O_Z]+32*FU; call(P_SPAWN,P_MISSILE1); }
case P_MISSILE1:{ let d=pop(); let s=pop(); let m=rv; let v=info(m,I_SEESND); if(v!=0){ snd(m,v); } g[m+O_TARGET]=s;
 var an=p2a(g[d+O_X]-g[s+O_X],g[d+O_Y]-g[s+O_Y]); if((g[d+O_FLAGS]&MF_shadowed)!=0){ an+=spread(20u); }
 let spd=info(m,I_SPEED); g[m+O_ANG]=an; g[m+O_MX]=fmul(spd,fcos(an)); g[m+O_MY]=fmul(spd,fsin(an));
 let t=max(1,adist(g[d+O_X]-g[s+O_X],g[d+O_Y]-g[s+O_Y])/spd); g[m+O_MZ]=(g[d+O_Z]-g[s+O_Z])/t; a0=m; pc=P_CHKMIS; }
case P_CHKMIS:{ let m=a0; push(m); g[m+O_TICS]=max(1,g[m+O_TICS]-(rnd()&3)); let x=g[m+O_X]+(g[m+O_MX]>>1u); let y=g[m+O_Y]+(g[m+O_MY]>>1u);
 g[m+O_X]=x; g[m+O_Y]=y; g[m+O_Z]+=g[m+O_MZ]>>1u; a1=x; a2=y; call(P_TRYMOVE,P_CHKMIS1); }
case P_CHKMIS1:{ if(rv==0){ a0=g[STK+sp-1]; call(P_EXPLODE,P_CHKMIS2); } else { rv=pop(); ret(); } }
case P_CHKMIS2:{ rv=pop(); ret(); }
