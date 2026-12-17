    // ======== the player's tic (04 §9) ========
    case PC_pthink: {
      let p = a0; let m = G.pl[p].mo; push(p);
      if ((G.pl[p].cheats & 1) != 0) { G.mo[m].flags |= MF_no_clipping; } else { G.mo[m].flags &= ~MF_no_clipping; }
      if ((G.mo[m].flags & MF_just_attacked) != 0) { G.pl[p].turn = 0; G.pl[p].fwd = 100; G.pl[p].side = 0; G.mo[m].flags &= ~MF_just_attacked; }
      if (G.pl[p].pst == 1) { call(PC_movepsp, PC_pdead); break; }
      if (G.mo[m].reaction != 0) { G.mo[m].reaction -= 1; }
      else {
        G.mo[m].angle += G.pl[p].turn << 16u; G.onground = i32(G.mo[m].z <= G.mo[m].floorz);
        let f = G.pl[p].fwd; let s = G.pl[p].side;
        if (f != 0 && G.onground != 0) { thrust(m, G.mo[m].angle, f * 2048); }
        if (s != 0 && G.onground != 0) { thrust(m, G.mo[m].angle - A90, s * 2048); }
        if ((f != 0 || s != 0) && G.mo[m].st == S_player) { putstate(m, S_player_chase_1); }
      }
      calcheight(p); pc = PC_pthink2;
      let s = G.mo[m].sec; let sp_ = G.sec[s].special;
      if (sp_ != 0 && G.mo[m].z == G.sec[s].floorh) {
        let hurt = (G.leveltime & 31) == 0; let suit = G.pl[p].powers[PW_SUIT] != 0; a0 = m; a1 = 0; a2 = 0; a3 = 0;
        switch (sp_) {
          case 5: { if (!suit) { a3 = 10; } } case 7: { if (!suit) { a3 = 5; } }
          case 4, 16: { var d = !suit; if (suit) { d = rnd() < 5; } if (d) { a3 = 20; } }
          case 9: { G.pl[p].secrets += 1; G.sec[s].special = 0; }
          case 11: { G.pl[p].cheats &= ~2; a3 = 20; }
          default: { fail(30, sp_); }
        }
        if (a3 != 0 && hurt) { push(sp_); call(PC_damage, PC_pthink1); } else if (sp_ == 11 && G.pl[p].health <= 10) { doexit(false); }
      }
    }
    case PC_pthink1: { if (pop() == 11 && G.pl[top(0)].health <= 10) { doexit(false); } pc = PC_pthink2; }
    case PC_pthink2: {
      let p = top(0); if ((G.pl[p].buttons & 128) != 0) { G.pl[p].buttons = 0; }
      let b = G.pl[p].buttons;
      if ((b & 4) != 0) {
        var w = (b >> 3u) & 7; let r = G.pl[p].ready;
        if (w == 0 && G.pl[p].owned[7] != 0 && !(r == 7 && G.pl[p].powers[PW_STR] != 0)) { w = 7; }
        if (G.commercial != 0 && w == 2 && G.pl[p].owned[8] != 0 && r != 8) { w = 8; }
        if (G.pl[p].owned[w] != 0 && w != r && !((w == 5 || w == 6) && G.shareware != 0)) { G.pl[p].pending = w; }
      }
      pc = PC_pthink3;
      if ((b & 2) != 0) { if (G.pl[p].usedown == 0) { G.pl[p].usedown = 1; a0 = p; call(PC_uselines, PC_pthink3); } } else { G.pl[p].usedown = 0; }
    }
    case PC_pthink3: { a0 = top(0); call(PC_movepsp, PC_pthink4); }
    case PC_pthink4: {
      let p = pop(); let w = G.pl[p].powers;
      if (w[PW_STR] != 0) { G.pl[p].powers[PW_STR] += 1; }
      if (w[PW_INVUL] != 0) { G.pl[p].powers[PW_INVUL] -= 1; }
      if (w[PW_INVIS] != 0) { G.pl[p].powers[PW_INVIS] -= 1; if (w[PW_INVIS] == 1) { G.mo[G.pl[p].mo].flags &= ~MF_shadowed; } }
      if (w[PW_VISOR] != 0) { G.pl[p].powers[PW_VISOR] -= 1; }
      if (w[PW_SUIT] != 0) { G.pl[p].powers[PW_SUIT] -= 1; }
      if (G.pl[p].damagecount != 0) { G.pl[p].damagecount -= 1; }
      if (G.pl[p].bonuscount != 0) { G.pl[p].bonuscount -= 1; }
      let i = G.pl[p].powers[PW_INVUL]; let v = G.pl[p].powers[PW_VISOR]; var fx = 0;
      if (i != 0) { if (i > 128 || (i & 8) != 0) { fx = 32; } } else if (v != 0) { if (v > 128 || (v & 8) != 0) { fx = 1; } }
      G.pl[p].fixedcm = fx; ret(0);
    }
    case PC_pdead: {
      let p = pop(); let m = G.pl[p].mo;
      if (G.pl[p].viewheight > 6 * FU) { G.pl[p].viewheight -= FU; } if (G.pl[p].viewheight < 6 * FU) { G.pl[p].viewheight = 6 * FU; }
      G.pl[p].dvh = 0; G.onground = i32(G.mo[m].z <= G.mo[m].floorz); calcheight(p);
      let k = G.pl[p].attacker; var dec = true;
      if (k != 0 && k != m) {
        let an = ptoa(G.mo[m].x, G.mo[m].y, G.mo[k].x, G.mo[k].y); let d = u32(an - G.mo[m].angle);
        if (d < 0x038E38E3u || d > 0xFC71C71Du) { G.mo[m].angle = an; }
        else { dec = false; if (d < 0x80000000u) { G.mo[m].angle += 0x038E38E3; } else { G.mo[m].angle -= 0x038E38E3; } }
      }
      if (dec && G.pl[p].damagecount != 0) { G.pl[p].damagecount -= 1; }
      if ((G.pl[p].buttons & 2) != 0) { G.pl[p].pst = 2; }
      ret(0);
    }
    // ======== weapon pictures (07) ========
    case PC_movepsp: {
      let p = a0; push(p); pc = PC_movepsp1;
      if (G.pl[p].psp[0].st != 0 && G.pl[p].psp[0].tics != -1) {
        G.pl[p].psp[0].tics -= 1; if (G.pl[p].psp[0].tics == 0) { a1 = 0; a2 = G.states[G.pl[p].psp[0].st].next; call(PC_setpsp, PC_movepsp1); }
      }
    }
    case PC_movepsp1: {
      let p = top(0); pc = PC_movepsp2;
      if (G.pl[p].psp[1].st != 0 && G.pl[p].psp[1].tics != -1) {
        G.pl[p].psp[1].tics -= 1; if (G.pl[p].psp[1].tics == 0) { a0 = p; a1 = 1; a2 = G.states[G.pl[p].psp[1].st].next; call(PC_setpsp, PC_movepsp2); }
      }
    }
    case PC_movepsp2: { let p = pop(); G.pl[p].psp[1].sx = G.pl[p].psp[0].sx; G.pl[p].psp[1].sy = G.pl[p].psp[0].sy; ret(0); }
    case PC_setpsp: { // player, picture, state
      let p = a0; let i = a1; var s = a2; var n = 0;
      loop {
        if (s == 0) { G.pl[p].psp[i].st = 0; ret(0); break; }
        G.pl[p].psp[i].st = s; G.pl[p].psp[i].tics = G.states[s].tics;
        if (G.states[s].xoff != 0) { G.pl[p].psp[i].sx = G.states[s].xoff << 16u; G.pl[p].psp[i].sy = G.states[s].yoff << 16u; }
        let act = G.states[s].act;
        if (act != 0) { push(p); push(i); call(act, PC_setpsp1); break; }
        if (G.pl[p].psp[i].tics != 0) { ret(0); break; }
        s = G.states[s].next; n += 1; if (n > 1000) { fail(25, s); break; }
      }
    }
    case PC_setpsp1: {
      let i = pop(); let p = pop(); let s = G.pl[p].psp[i].st;
      if (s != 0 && G.pl[p].psp[i].tics == 0) { a0 = p; a1 = i; a2 = G.states[s].next; pc = PC_setpsp; } else { ret(0); }
    }
    case PC_bringup: {
      let p = a0; if (G.pl[p].pending == 10) { G.pl[p].pending = G.pl[p].ready; }
      let w = G.pl[p].pending; if (w == 7) { snd(G.pl[p].mo, SFX_sawup); }
      G.pl[p].pending = 10; G.pl[p].psp[0].sy = 128 * FU; a1 = 0; a2 = G.weapons[w * 6 + 1]; pc = PC_setpsp;
    }
    case ACT_weapon_ready: {
      let p = a0; let m = G.pl[p].mo; let r = G.pl[p].ready; let s = G.mo[m].st;
      if (s == S_player_attack_1 || s == S_player_attack_2) { putstate(m, S_player); }
      if (r == 7 && G.pl[p].psp[0].st == S_chainsaw_ready) { snd(m, SFX_sawidl); }
      if (G.pl[p].pending != 10 || G.pl[p].health == 0) { a1 = 0; a2 = G.weapons[r * 6 + 2]; pc = PC_setpsp; break; }
      if ((G.pl[p].buttons & 1) != 0) { if (G.pl[p].attackdown == 0 || (r != 4 && r != 6)) { G.pl[p].attackdown = 1; pc = PC_wfire; break; } }
      else { G.pl[p].attackdown = 0; }
      let a = (128 * G.leveltime) & 8191; let b = G.pl[p].bob;
      G.pl[p].psp[0].sx = FU + fmul(b, T[T_SINE + 2048 + a]); G.pl[p].psp[0].sy = 32 * FU + fmul(b, T[T_SINE + (a & 4095)]); ret(0);
    }
    case PC_wfire: {
      let p = a0; a1 = 0;
      if (enoughammo(p) == 0) { a2 = G.weapons[G.pl[p].ready * 6 + 2]; pc = PC_setpsp; break; }
      putstate(G.pl[p].mo, S_player_attack_1); push(p); a2 = G.weapons[G.pl[p].ready * 6 + 4]; call(PC_setpsp, PC_wfire1);
    }
    case PC_wfire1: { // the noise spreads
      let m = G.pl[pop()].mo; G.validcount += 1; let vc = G.validcount; var n = 0; var s = G.mo[m].sec; var b = 0; var i = 0;
      G.sec[s].valid = vc; G.sec[s].noise = 1; G.sec[s].heard = m;
      loop {
        if (i >= G.sec[s].lcount) { if (n == 0) { break; } n -= 2; s = G.nstk[n]; i = G.nstk[n + 1] >> 1u; b = G.nstk[n + 1] & 1; continue; }
        let l = G.seclines[G.sec[s].lstart + i]; i += 1;
        if ((G.ln[l].flags & 4) == 0) { continue; }
        opening(l); if (G.openrange <= 0) { continue; }
        let o = select(G.ln[l].front, G.ln[l].back, G.ln[l].front == s); var nb_ = b;
        if ((G.ln[l].flags & 64) != 0) { if (b != 0) { continue; } nb_ = 1; }
        if (G.sec[o].valid == vc && G.sec[o].noise <= nb_ + 1) { continue; }
        G.nstk[n] = s; G.nstk[n + 1] = (i << 1u) | b; n += 2;
        s = o; b = nb_; i = 0; G.sec[s].valid = vc; G.sec[s].noise = b + 1; G.sec[s].heard = m;
      }
      ret(0);
    }
    case ACT_refire: {
      let p = a0;
      if ((G.pl[p].buttons & 1) != 0 && G.pl[p].pending == 10 && G.pl[p].health != 0) { G.pl[p].refire += 1; pc = PC_wfire; break; }
      G.pl[p].refire = 0; pc = ACT_check_reload;
    }
    case ACT_check_reload: { if (enoughammo(a0) == 0) { a1 = 0; a2 = G.weapons[G.pl[a0].ready * 6 + 2]; pc = PC_setpsp; } else { ret(0); } }
    case ACT_lower_weapon: {
      let p = a0; let y = G.pl[p].psp[0].sy + 6 * FU; G.pl[p].psp[0].sy = y;
      if (y < 128 * FU) { ret(0); break; }
      if (G.pl[p].pst == 1) { G.pl[p].psp[0].sy = 128 * FU; ret(0); break; }
      if (G.pl[p].health == 0) { G.pl[p].psp[0].st = 0; ret(0); break; }
      G.pl[p].ready = G.pl[p].pending; pc = PC_bringup;
    }
    case ACT_raise_weapon: {
      let p = a0; let y = G.pl[p].psp[0].sy - 6 * FU; G.pl[p].psp[0].sy = y; if (y > 32 * FU) { ret(0); break; }
      G.pl[p].psp[0].sy = 32 * FU; a1 = 0; a2 = G.weapons[G.pl[p].ready * 6 + 3]; pc = PC_setpsp;
    }
    case ACT_gun_flash: { let p = a0; putstate(G.pl[p].mo, S_player_attack_2); a1 = 1; a2 = G.weapons[G.pl[p].ready * 6 + 5]; pc = PC_setpsp; }
    case ACT_light_off: { G.pl[a0].extralight = 0; ret(0); }
    case ACT_light_1: { G.pl[a0].extralight = 1; ret(0); }
    case ACT_light_2: { G.pl[a0].extralight = 2; ret(0); }
    case ACT_open_super_shotgun: { snd(G.pl[a0].mo, SFX_dbopn); ret(0); }
    case ACT_load_super_shotgun: { snd(G.pl[a0].mo, SFX_dbload); ret(0); }
    case ACT_close_super_shotgun: { snd(G.pl[a0].mo, SFX_dbcls); pc = ACT_refire; }
    case ACT_BFG_charge_sound: { snd(G.pl[a0].mo, SFX_bfg); ret(0); }
    case ACT_fire_rocket, ACT_fire_BFG: {
      let p = a0; let am = G.weapons[G.pl[p].ready * 6]; let bfg = pc == ACT_fire_BFG;
      if (am < 4) { G.pl[p].ammo[am] -= select(1, 40, bfg); } a0 = G.pl[p].mo; a1 = select(MT_rocket, MT_BFG_shot, bfg); pc = PC_pmissile;
    }
    case ACT_fire_plasma: {
      let p = a0; let am = G.weapons[G.pl[p].ready * 6]; if (am < 4) { G.pl[p].ammo[am] -= 1; }
      a1 = 1; a2 = G.weapons[G.pl[p].ready * 6 + 5] + (rnd() & 1); push(p); call(PC_setpsp, PC_plasma1);
    }
    case PC_plasma1: { a0 = G.pl[pop()].mo; a1 = MT_plasma_shot; pc = PC_pmissile; }
    case ACT_punch, ACT_saw: {
      let p = a0; let saw = pc == ACT_saw; var d = ((rnd() % 10) + 1) * 2; if (!saw && G.pl[p].powers[PW_STR] != 0) { d *= 10; }
      let m = G.pl[p].mo; let an = G.mo[m].angle + (rsub() << 18u); let rg = 64 * FU + i32(saw);
      push(m); push(i32(saw)); push(d); push(rg); push(an); a0 = m; a1 = an; a2 = rg; call(PC_aim, PC_fist1);
    }
    case PC_fist1: { a1 = pop(); a2 = pop(); a4 = pop(); a3 = rv; a0 = top(1); call(PC_shoot, PC_fist2); }
    case PC_fist2: {
      let saw = pop() != 0; let m = pop(); let t = G.linetarget; ret(0);
      if (t == 0) { if (saw) { snd(m, SFX_sawful); } break; }
      snd(m, select(SFX_punch, SFX_sawhit, saw)); let an = ptoa(G.mo[m].x, G.mo[m].y, G.mo[t].x, G.mo[t].y);
      if (!saw) { G.mo[m].angle = an; break; }
      let d = u32(an - G.mo[m].angle);
      if (d > 0x80000000u) { if (d < 0xFCCCCCCDu) { G.mo[m].angle = an + 0x030C30C3; } else { G.mo[m].angle -= 0x03333333; } }
      else if (d > 0x03333333u) { G.mo[m].angle = an - 0x030C30C3; } else { G.mo[m].angle += 0x03333333; }
      G.mo[m].flags |= MF_just_attacked;
    }
    case ACT_fire_pistol, ACT_fire_shotgun, ACT_fire_super_shotgun, ACT_fire_chaingun: {
      let p = a0; let m = G.pl[p].mo; let r = G.pl[p].ready; let am = G.weapons[r * 6]; let ssg = pc == ACT_fire_super_shotgun; let cg = pc == ACT_fire_chaingun;
      var n = 1; var k = 0; var s = SFX_pistol; if (ssg) { n = 20; k = 2; s = SFX_dshtgn; } else if (pc == ACT_fire_shotgun) { n = 7; k = 1; s = SFX_shotgn; }
      snd(m, s); if (cg && am < 4) { if (G.pl[p].ammo[am] == 0) { ret(0); break; } }
      putstate(m, S_player_attack_2); if (am < 4) { G.pl[p].ammo[am] -= select(1, 2, ssg); }
      a1 = 1; a2 = G.weapons[r * 6 + 5]; if (cg) { a2 += G.pl[p].psp[0].st - S_chaingun_fire_1; }
      push(p); push(k); push(n); call(PC_setpsp, PC_gun1);
    }
    case PC_gun1: { a0 = G.pl[top(2)].mo; call(PC_bslope, PC_gun2); }
    case PC_gun2: {
      G.bulletslope = rv; let p = top(2); if (top(1) == 0 && G.pl[p].refire != 0) { stk[sp - 2] = 1; } pc = PC_gun3;
    }
    case PC_gun3: {
      let n = top(0); if (n == 0) { sp -= 3; ret(0); break; } stk[sp - 1] = n - 1;
      let k = top(1); let m = G.pl[top(2)].mo; a4 = ((rnd() % 3) + 1) * 5; a1 = G.mo[m].angle; a3 = G.bulletslope;
      if (k == 1) { a1 += rsub() << 18u; } else if (k == 2) { a1 += rsub() << 19u; a3 += rsub() << 5u; }
      a0 = m; a2 = 2048 * FU; call(PC_shoot, PC_gun3);
    }
    case ACT_BFG_rays: { push(a0); push(0); pc = PC_rays; }
    case PC_rays: {
      let i = top(0); let m = top(1); if (i == 40) { sp -= 2; ret(0); break; } stk[sp - 1] = i + 1;
      a0 = G.mo[m].tgt; a1 = G.mo[m].angle - A45 + i * 0x1999999; a2 = 1024 * FU; call(PC_aim, PC_rays1);
    }
    case PC_rays1: {
      let t = G.linetarget; if (t == 0) { pc = PC_rays; break; }
      a0 = G.mo[t].x; a1 = G.mo[t].y; a2 = G.mo[t].z + (G.mo[t].height >> 2u); a3 = MT_BFG_hit; call(PC_spawn, PC_rays2);
    }
    case PC_rays2: { var d = 0; for (var i = 0; i < 15; i++) { d += (rnd() & 7) + 1; } a0 = G.linetarget; a1 = G.mo[top(1)].tgt; a2 = a1; a3 = d; call(PC_damage, PC_rays); }

    // ======== monsters (06) ========
    case PC_sight: { ret(sight(a0, a1)); }
    case PC_lookpl: { // object, all around?
      push((G.mo[a0].lastlook - 1) & 3); push(a1); push(0); push(a0); rv = 0; a3 = 0; pc = PC_lookpl1;
    }
    case PC_lookpl1: { // a3: coming back from the sight check
      let m = pop(); var c = pop(); let all = pop(); let stop = pop(); var l = G.mo[m].lastlook; var r = 0; var back = a3 != 0; var wait = false;
      loop {
        if (G.pl[l].ingame != 0) {
          if (!back) {
            if (c == 2 || l == stop) { break; }
            c += 1; if (G.pl[l].health > 0) { wait = true; break; }
          }
          let t = G.pl[l].mo;
          if (back && rv != 0) {
            var ok = true;
            if (all == 0) { let d = u32(ptoa(G.mo[m].x, G.mo[m].y, G.mo[t].x, G.mo[t].y) - G.mo[m].angle); if (d > 0x40000000u && d < 0xC0000000u && mdist(m, t) > 64 * FU) { ok = false; } }
            if (ok) { G.mo[m].tgt = t; r = 1; break; }
          }
        }
        back = false; l = (l + 1) & 3;
      }
      G.mo[m].lastlook = l;
      if (wait) { push(stop); push(all); push(c); push(m); a0 = m; a1 = G.pl[l].mo; a3 = 1; call(PC_sight, PC_lookpl1); } else { ret(r); }
    }
    case ACT_look_for_a_target: {
      let m = a0; G.mo[m].threshold = 0; let t = G.sec[G.mo[m].sec].heard; push(m);
      if (t != 0 && (G.mo[t].flags & MF_shootable) != 0) {
        G.mo[m].tgt = t; if ((G.mo[m].flags & MF_ambush) == 0) { pc = PC_seeyou; break; }
        a1 = t; call(PC_sight, PC_look1); break;
      }
      rv = 0; pc = PC_look1;
    }
    case PC_look1: { if (rv != 0) { pc = PC_seeyou; break; } a0 = top(0); a1 = 0; call(PC_lookpl, PC_look2); }
    case PC_look2: { if (rv != 0) { pc = PC_seeyou; } else { sp -= 1; ret(0); } }
    case PC_seeyou: {
      let m = pop(); var s = minfo(m, I_seesnd);
      if (s >= SFX_posit1 && s <= SFX_posit3) { s = SFX_posit1 + rnd() % 3; } else if (s == SFX_bgsit1 || s == SFX_bgsit2) { s = SFX_bgsit1 + (rnd() & 1); }
      if (s != 0) { snd(loudorg(m), s); } a0 = m; a1 = minfo(m, I_see); pc = PC_setstate;
    }
    case PC_melee: { // within reach of its target?
      let t = G.mo[a0].tgt; if (t == 0 || mdist(a0, t) >= 44 * FU + minfo(t, I_radius)) { ret(0); } else { a1 = t; pc = PC_sight; }
    }
    case PC_wantshoot: { push(a0); a1 = G.mo[a0].tgt; call(PC_sight, PC_wantshoot1); }
    case PC_wantshoot1: {
      let m = pop(); if (rv == 0) { ret(0); break; }
      if ((G.mo[m].flags & MF_just_hurt) != 0) { G.mo[m].flags &= ~MF_just_hurt; ret(1); break; }
      if (G.mo[m].reaction != 0) { ret(0); break; }
      var d = mdist(m, G.mo[m].tgt) - 64 * FU; if (minfo(m, I_melee) == 0) { d -= 128 * FU; } d = d >> 16u; let t = G.mo[m].typ;
      if (t == MT_arch_vile && d > 896) { ret(0); break; }
      if (t == MT_revenant) { if (d < 196) { ret(0); break; } d = d >> 1u; }
      if (t == MT_cyberdemon || t == MT_spider_mastermind || t == MT_lost_soul) { d = d >> 1u; }
      d = min(d, 200); if (t == MT_cyberdemon) { d = min(d, 160); }
      ret(i32(rnd() >= d));
    }
    case PC_move: {
      let m = a0; let d = G.mo[m].movedir; if (d == 8) { ret(0); break; } if (d > 8 || d < 0) { fail(31, d); break; }
      let v = minfo(m, I_speed); push(m); a1 = G.mo[m].x + v * dirx(d); a2 = G.mo[m].y + v * dirx(d + 6); call(PC_trymove, PC_move1);
    }
    case PC_move1: {
      let m = pop(); let f = G.mo[m].flags;
      if (rv != 0) { G.mo[m].flags = f & ~MF_adjusting_height; if ((f & MF_floats) == 0) { G.mo[m].z = G.mo[m].floorz; } ret(1); break; }
      if ((f & MF_floats) != 0 && G.floatok != 0) { G.mo[m].z += select(-4 * FU, 4 * FU, G.mo[m].z < G.tmfloorz); G.mo[m].flags = f | MF_adjusting_height; ret(1); break; }
      if (G.numspec == 0) { ret(0); break; }
      G.mo[m].movedir = 8; push(m); push(0); pc = PC_move2;
    }
    case PC_move2: {
      if (G.numspec <= 0) { G.numspec = -1; let g = pop(); sp -= 1; ret(g); break; }
      G.numspec -= 1; a0 = top(1); a1 = G.spechit[G.numspec]; a2 = 0; call(PC_useline, PC_move3);
    }
    case PC_move3: { if (rv != 0) { stk[sp - 1] = 1; } pc = PC_move2; }
    case PC_newdir: {
      let m = a0; let t = G.mo[m].tgt; if (t == 0) { fail(32, m); break; }
      let dx = G.mo[t].x - G.mo[m].x; let dy = G.mo[t].y - G.mo[m].y;
      var wx = 8; var wy = 8; if (dx > 10 * FU) { wx = 0; } else if (dx < -10 * FU) { wx = 4; } if (dy < -10 * FU) { wy = 6; } else if (dy > 10 * FU) { wy = 2; }
      push(m); push(G.mo[m].movedir); push(wx); push(wy); push(i32(abs(dy) > abs(dx))); push(0); pc = PC_newdir1;
    }
    case PC_newdir1: { // stack: m old wx wy yfar phase
      let m = top(5); let old = top(4); var back = 8; if (old < 8) { back = old ^ 4; } var ph = top(0); var d = 8;
      loop {
        d = 8; let wx = top(3); let wy = top(2);
        switch (ph) {
          case 0: { if (wx != 8 && wy != 8) { d = array<i32, 4>(3, 1, 5, 7)[select(0, 2, wy == 6) + i32(wx == 0)]; } ph = 1; }
          case 1: { if (rnd() > 200 || top(1) != 0) { stk[sp - 4] = wy; stk[sp - 3] = wx; } d = top(3); ph = 2; }
          case 2: { d = wy; ph = 3; }
          case 3: { d = old; ph = 4; }
          case 4: { ph = select(20, 10, (rnd() & 1) != 0); }
          case 30: { d = back; ph = 31; }
          case 31: { ph = 32; }
          default: { if (ph < 20) { d = ph - 10; ph += 1; if (ph == 18) { ph = 30; } } else { d = 27 - ph; ph += 1; if (ph == 28) { ph = 30; } } }
        }
        if (ph == 32) { break; }
        if (d != 8 && (d != back || ph == 31)) { break; }
      }
      if (ph == 32) { G.mo[m].movedir = 8; sp -= 6; ret(0); break; }
      stk[sp - 1] = ph; G.mo[m].movedir = d; a0 = m; call(PC_move, PC_newdir2);
    }
    case PC_newdir2: { if (rv != 0) { G.mo[top(5)].movecount = rnd() & 15; sp -= 6; ret(0); } else { pc = PC_newdir1; } }
    case ACT_chase_with_hoof_step: { snd(a0, SFX_hoof); pc = ACT_chase; }
    case ACT_chase_with_metal_step: { snd(a0, SFX_metal); pc = ACT_chase; }
    case ACT_chase_with_arachnotron_step: { snd(a0, SFX_bspwlk); pc = ACT_chase; }
    case ACT_chase: {
      let m = a0; let t = G.mo[m].tgt; if (G.mo[m].reaction != 0) { G.mo[m].reaction -= 1; }
      if (G.mo[m].threshold != 0) { if (t == 0 || G.mo[t].health <= 0) { G.mo[m].threshold = 0; } else { G.mo[m].threshold -= 1; } }
      if (G.mo[m].movedir < 8) {
        let an = G.mo[m].angle & bitcast<i32>(0xE0000000u); let d = an - (G.mo[m].movedir << 29u);
        G.mo[m].angle = an + select(select(0, A45, d < 0), -A45, d > 0);
      }
      push(m);
      if (t == 0 || (G.mo[t].flags & MF_shootable) == 0) { a1 = 1; call(PC_lookpl, PC_chaselost); break; }
      if ((G.mo[m].flags & MF_just_attacked) != 0) { G.mo[m].flags &= ~MF_just_attacked; sp -= 1; if (G.skill != 4 && G.fast == 0) { pc = PC_newdir; } else { ret(0); } break; }
      if (minfo(m, I_melee) != 0) { call(PC_melee, PC_chasemelee); } else { rv = 0; pc = PC_chasemelee; }
    }
    case PC_chaselost: { let m = pop(); if (rv != 0) { ret(0); } else { a0 = m; a1 = minfo(m, I_spawn); pc = PC_setstate; } }
    case PC_chasemelee: {
      let m = top(0); a0 = m; if (rv != 0) { sp -= 1; snd(m, minfo(m, I_atksnd)); a1 = minfo(m, I_melee); pc = PC_setstate; break; }
      if (minfo(m, I_missile) != 0 && (G.skill == 4 || G.fast != 0 || G.mo[m].movecount == 0)) { call(PC_wantshoot, PC_chaseshoot); } else { rv = 0; pc = PC_chaseshoot; }
    }
    case PC_chaseshoot: {
      let m = top(0); a0 = m; if (rv != 0) { a1 = minfo(m, I_missile); call(PC_setstate, PC_chaseshot); break; }
      if (G.netgame != 0 && G.mo[m].threshold == 0) { a1 = G.mo[m].tgt; call(PC_sight, PC_chasenet); } else { pc = PC_chasewalk; }
    }
    case PC_chaseshot: { let m = pop(); G.mo[m].flags |= MF_just_attacked; ret(0); }
    case PC_chasenet: { if (rv != 0) { pc = PC_chasewalk; } else { a0 = top(0); a1 = 1; call(PC_lookpl, PC_chasenet1); } }
    case PC_chasenet1: { if (rv != 0) { sp -= 1; ret(0); } else { pc = PC_chasewalk; } }
    case PC_chasewalk: { let m = top(0); a0 = m; G.mo[m].movecount -= 1; if (G.mo[m].movecount < 0) { rv = 0; pc = PC_chasewalk1; } else { call(PC_move, PC_chasewalk1); } }
    case PC_chasewalk1: { if (rv != 0) { pc = PC_chasenoise; } else { a0 = top(0); call(PC_newdir, PC_chasenoise); } }
    case PC_chasenoise: { let m = pop(); let s = minfo(m, I_actsnd); if (s != 0) { if (rnd() < 3) { snd(m, s); } } ret(0); }
    case ACT_arch_vile_chase: {
      let m = a0; let d = G.mo[m].movedir; if (d == 8) { pc = ACT_chase; break; }
      let v = minfo(m, I_speed); let x = G.mo[m].x + v * dirx(d); let y = G.mo[m].y + v * dirx(d + 6);
      push(m); push(x); push(y); push((x - 64 * FU - G.bmapx) >> 23u); push((y - 64 * FU - G.bmapy) >> 23u); push(-1); pc = PC_vile1;
    }
    case PC_vile1: { // stack: m x y bx by object
      let m = top(5); let x = top(4); let y = top(3); var bx = top(2); var by = top(1); var c = top(0);
      let xh = (x + 64 * FU - G.bmapx) >> 23u; let yh = (y + 64 * FU - G.bmapy) >> 23u; let yl = (y - 64 * FU - G.bmapy) >> 23u; var found = 0;
      while (bx <= xh) {
        while (by <= yh) {
          if (c == -1) { c = 0; if (bx >= 0 && by >= 0 && bx < G.bmapw && by < G.bmaph) { c = G.blk[by * G.bmapw + bx]; } }
          while (c != 0) {
            if ((G.mo[c].flags & MF_corpse) != 0 && G.mo[c].tics == -1 && minfo(c, I_raise) != 0) {
              let md = minfo(c, I_radius) + info(MT_arch_vile, I_radius);
              if (abs(G.mo[c].x - x) <= md && abs(G.mo[c].y - y) <= md) { found = c; break; }
            }
            c = G.mo[c].bnext;
          }
          if (found != 0) { break; } by += 1; c = -1;
        }
        if (found != 0) { break; } bx += 1; by = yl; c = -1;
      }
      if (found == 0) { sp -= 6; a0 = m; pc = ACT_chase; break; }
      stk[sp - 3] = bx; stk[sp - 2] = by; stk[sp - 1] = c;
      G.mo[c].momx = 0; G.mo[c].momy = 0; G.mo[c].height = G.mo[c].height << 2u; a0 = c; a1 = G.mo[c].x; a2 = G.mo[c].y; call(PC_checkpos, PC_vile2);
    }
    case PC_vile2: {
      let c = top(0); G.mo[c].height = G.mo[c].height >> 2u;
      if (rv == 0) { stk[sp - 1] = G.mo[c].bnext; pc = PC_vile1; break; }
      let m = top(5); sp -= 6; let t = G.mo[m].tgt; G.mo[m].tgt = c; facetgt(m); G.mo[m].tgt = t; push(c);
      a0 = m; a1 = S_arch_vile_heal_1; call(PC_setstate, PC_vile3);
    }
    case PC_vile3: { let c = top(0); snd(c, SFX_slop); a0 = c; a1 = minfo(c, I_raise); call(PC_setstate, PC_vile4); }
    case PC_vile4: { let c = pop(); G.mo[c].height = G.mo[c].height << 2u; G.mo[c].flags = minfo(c, I_flags); G.mo[c].health = minfo(c, I_health); G.mo[c].tgt = 0; ret(0); }
    // ---- attacks: most face the target first ----
    case ACT_mancubus_ready: { facetgt(a0); snd(a0, SFX_manatk); ret(0); }
    case ACT_arch_vile_start: { snd(a0, SFX_vilatk); ret(0); }
    case ACT_mancubus_volley_1, ACT_mancubus_volley_2, ACT_mancubus_volley_3, ACT_chaingunner_keeps_firing, ACT_mastermind_keeps_firing,
         ACT_face_target, ACT_zombieman_shot, ACT_shotgun_guy_shot, ACT_chaingunner_shot, ACT_imp_attack, ACT_demon_bite, ACT_cacodemon_attack,
         ACT_cyberdemon_rocket, ACT_arachnotron_shot, ACT_revenant_swing, ACT_revenant_punch, ACT_revenant_launch, ACT_arch_vile_mark, ACT_arch_vile_blast,
         ACT_pain_elemental_attack: { facetgt(a0); a1 = pc; pc = PC_attack; }
    case ACT_baron_attack: { a1 = pc; pc = PC_attack; }
    case PC_attack: {
      let m = a0; let act = a1; let t = G.mo[m].tgt;
      if (act == ACT_chaingunner_keeps_firing || act == ACT_mastermind_keeps_firing) {
        if (rnd() < select(10, 40, act == ACT_chaingunner_keeps_firing)) { ret(0); break; }
        push(m); if (t == 0 || G.mo[t].health <= 0) { rv = 0; pc = PC_keep1; } else { a1 = t; call(PC_sight, PC_keep1); } break;
      }
      if (act >= ACT_mancubus_volley_1 && act <= ACT_mancubus_volley_3) {
        let k = act - ACT_mancubus_volley_1; let sw = 0x08000000; G.mo[m].angle += array<i32, 3>(sw, -sw, 0)[k];
        push(m); push(k); a1 = t; a2 = MT_mancubus_shot; call(PC_missile, PC_volley1); break;
      }
      if (t == 0) { ret(0); break; }
      a1 = t;
      switch (act) {
        case ACT_zombieman_shot: { snd(m, SFX_pistol); a1 = 1; pc = PC_bul; }
        case ACT_shotgun_guy_shot: { snd(m, SFX_shotgn); a1 = 3; pc = PC_bul; }
        case ACT_chaingunner_shot: { snd(m, SFX_shotgn); a1 = 1; pc = PC_bul; }
        case ACT_imp_attack: { push(8); push(3); push(SFX_claw); push(MT_imp_shot); push(m); call(PC_melee, PC_claw); }
        case ACT_demon_bite: { push(10); push(4); push(0); push(0); push(m); call(PC_melee, PC_claw); }
        case ACT_cacodemon_attack: { push(6); push(10); push(0); push(MT_cacodemon_shot); push(m); call(PC_melee, PC_claw); }
        case ACT_baron_attack: { push(8); push(10); push(SFX_claw); push(MT_baron_shot); push(m); call(PC_melee, PC_claw); }
        case ACT_revenant_punch: { push(10); push(6); push(SFX_skepch); push(0); push(m); call(PC_melee, PC_claw); }
        case ACT_cyberdemon_rocket: { a2 = MT_rocket; pc = PC_missile; }
        case ACT_arachnotron_shot: { a2 = MT_arachnotron_shot; pc = PC_missile; }
        case ACT_revenant_swing: { snd(m, SFX_skeswg); ret(0); }
        case ACT_revenant_launch: { G.mo[m].z += 16 * FU; push(m); a2 = MT_revenant_missile; call(PC_missile, PC_tracer1); }
        case ACT_arch_vile_mark: { push(m); push(t); a0 = G.mo[t].x; a1 = a0; a2 = G.mo[t].z; a3 = MT_arch_vile_fire; call(PC_spawn, PC_mark1); }
        case ACT_arch_vile_blast: { push(m); call(PC_sight, PC_vblast1); }
        case ACT_pain_elemental_attack: { a1 = G.mo[m].angle; pc = PC_spit; }
        default: { ret(0); }
      }
    }
    case PC_keep1: { let m = pop(); if (rv == 0) { a0 = m; a1 = minfo(m, I_see); pc = PC_setstate; } else { ret(0); } }
    case PC_bul: { push(a0); push(a1); a1 = G.mo[a0].angle; a2 = 2048 * FU; call(PC_aim, PC_bul1); }
    case PC_bul1: { push(rv); push(G.mo[top(2)].angle); pc = PC_bul2; }
    case PC_bul2: { // stack: m count slope angle
      let n = top(2); if (n == 0) { sp -= 4; ret(0); break; } stk[sp - 3] = n - 1;
      a0 = top(3); a1 = top(0) + (rsub() << 20u); a4 = ((rnd() % 5) + 1) * 3; a3 = top(1); a2 = 2048 * FU; call(PC_shoot, PC_bul2);
    }
    case PC_claw: { // stack: sides factor sound missile m
      let m = pop(); let ms = pop(); let s = pop(); let k = pop(); let n = pop(); a0 = m; a1 = G.mo[m].tgt;
      if (rv != 0) { snd(m, s); a3 = ((rnd() % n) + 1) * k; a0 = a1; a1 = m; a2 = m; pc = PC_damage; }
      else if (ms != 0) { a2 = ms; pc = PC_missile; } else { ret(0); }
    }
    case PC_tracer1: { let m = pop(); G.mo[m].z -= 16 * FU; let k = rv; G.mo[k].x += G.mo[k].momx; G.mo[k].y += G.mo[k].momy; G.mo[k].tracer = G.mo[m].tgt; ret(0); }
    case ACT_homing: { if ((G.gametic & 3) != 0) { ret(0); break; } push(a0); let m = a0; a0 = G.mo[m].x; a1 = G.mo[m].y; a2 = G.mo[m].z; call(PC_puff, PC_homing1); }
    case PC_homing1: { let m = top(0); a0 = G.mo[m].x - G.mo[m].momx; a1 = G.mo[m].y - G.mo[m].momy; a2 = G.mo[m].z; a3 = MT_smoke; call(PC_spawn, PC_homing2); }
    case PC_homing2: {
      let m = pop(); G.mo[rv].momz = FU; shorten(rv); ret(0); let d = G.mo[m].tracer; if (d == 0 || G.mo[d].health <= 0) { break; }
      let ex = ptoa(G.mo[m].x, G.mo[m].y, G.mo[d].x, G.mo[d].y); var an = G.mo[m].angle;
      if (ex != an) {
        if (u32(ex - an) > 0x80000000u) { an -= 0x0C000000; if (u32(ex - an) < 0x80000000u) { an = ex; } }
        else { an += 0x0C000000; if (u32(ex - an) > 0x80000000u) { an = ex; } }
      }
      let sd = G.mspeed[G.mo[m].typ]; G.mo[m].angle = an; G.mo[m].momx = fmul(sd, fcos(an)); G.mo[m].momy = fmul(sd, fsin(an));
      let k = max(mdist(m, d) / sd, 1); let sl_ = (G.mo[d].z + 40 * FU - G.mo[m].z) / k; G.mo[m].momz += select(FU / 8, -FU / 8, sl_ < G.mo[m].momz);
    }
    case PC_volley1: {
      let k = top(0); let m = top(1); if (k == 2) { let f = rv; let an = G.mo[f].angle - 0x04000000; let sd = G.mspeed[G.mo[f].typ]; G.mo[f].angle = an; G.mo[f].momx = fmul(sd, fcos(an)); G.mo[f].momy = fmul(sd, fsin(an)); }
      a0 = m; a1 = G.mo[m].tgt; a2 = MT_mancubus_shot; call(PC_missile, PC_volley2);
    }
    case PC_volley2: {
      let k = pop(); sp -= 1; let f = rv; let an = G.mo[f].angle + array<i32, 3>(0x08000000, -0x10000000, 0x04000000)[k]; let sd = G.mspeed[G.mo[f].typ];
      G.mo[f].angle = an; G.mo[f].momx = fmul(sd, fcos(an)); G.mo[f].momy = fmul(sd, fsin(an)); ret(0);
    }
    case PC_mark1: { let t = pop(); let m = pop(); G.mo[m].tracer = rv; G.mo[rv].tgt = m; G.mo[rv].tracer = t; a0 = rv; pc = ACT_fire_follows; }
    case ACT_fire_starts: { snd(a0, SFX_flamst); pc = ACT_fire_follows; }
    case ACT_fire_follows_with_crackle: { snd(a0, SFX_flame); pc = ACT_fire_follows; }
    case ACT_fire_follows: { let d = G.mo[a0].tracer; if (d == 0) { ret(0); break; } push(a0); a0 = G.mo[a0].tgt; a1 = d; call(PC_sight, PC_follow1); }
    case PC_follow1: {
      let f = pop(); if (rv != 0) { let d = G.mo[f].tracer; unlink(f); G.mo[f].x = G.mo[d].x + fmul(24 * FU, fcos(G.mo[d].angle)); G.mo[f].y = G.mo[d].y + fmul(24 * FU, fsin(G.mo[d].angle)); G.mo[f].z = G.mo[d].z; link(f); } ret(0);
    }
    case PC_vblast1: { let m = top(0); if (rv == 0) { sp -= 1; ret(0); break; } snd(m, SFX_barexp); a0 = G.mo[m].tgt; push(a0); a1 = m; a2 = m; a3 = 20; call(PC_damage, PC_vblast2); }
    case PC_vblast2: {
      let t = pop(); let m = pop(); G.mo[t].momz = 1000 * FU / minfo(t, I_mass); let f = G.mo[m].tracer; if (f == 0) { ret(0); break; }
      let an = G.mo[m].angle; G.mo[f].x = G.mo[t].x - fmul(24 * FU, fcos(an)); G.mo[f].y = G.mo[t].y - fmul(24 * FU, fsin(an)); a0 = f; a1 = m; a2 = 70; pc = PC_blast;
    }
    case ACT_lost_soul_charge: {
      let m = a0; let t = G.mo[m].tgt; ret(0); if (t == 0) { break; }
      G.mo[m].flags |= MF_charging; snd(m, minfo(m, I_atksnd)); facetgt(m); let an = G.mo[m].angle;
      G.mo[m].momx = fmul(20 * FU, fcos(an)); G.mo[m].momy = fmul(20 * FU, fsin(an)); let k = max(mdist(m, t) / (20 * FU), 1);
      G.mo[m].momz = (G.mo[t].z + (G.mo[t].height >> 1u) - G.mo[m].z) / k;
    }
    case ACT_pain_elemental_death: { G.mo[a0].flags &= ~MF_solid; push(a0); a1 = G.mo[a0].angle + A90; call(PC_spit, PC_pedie1); }
    case PC_pedie1: { a0 = top(0); a1 = G.mo[a0].angle + bitcast<i32>(0x80000000u); call(PC_spit, PC_pedie2); }
    case PC_pedie2: { a0 = pop(); a1 = G.mo[a0].angle - A90; pc = PC_spit; }
    case PC_spit: { // object angle
      let m = a0; var n = 0; var t = G.thhead; while (t != 0) { if (t < MAXMO && G.mo[t].gone == 0 && G.mo[t].typ == MT_lost_soul) { n += 1; } t = G.thn[t]; }
      if (n > 20) { ret(0); break; }
      let ps = 4 * FU + 3 * (minfo(m, I_radius) + info(MT_lost_soul, I_radius)) / 2; push(m); let an = a1;
      a0 = G.mo[m].x + fmul(ps, fcos(an)); a1 = G.mo[m].y + fmul(ps, fsin(an)); a2 = G.mo[m].z + 8 * FU; a3 = MT_lost_soul; call(PC_spawn, PC_spit1);
    }
    case PC_spit1: { push(rv); a0 = rv; a1 = G.mo[rv].x; a2 = G.mo[rv].y; call(PC_trymove, PC_spit2); }
    case PC_spit2: { let n = pop(); let m = pop(); a0 = n; if (rv == 0) { a1 = m; a2 = m; a3 = 10000; pc = PC_damage; break; } G.mo[n].tgt = G.mo[m].tgt; pc = ACT_lost_soul_charge; }
    // ---- pain, death, bosses ----
    case ACT_pain_sound: { snd(a0, minfo(a0, I_painsnd)); ret(0); }
    case ACT_become_passable: { G.mo[a0].flags &= ~MF_solid; ret(0); }
    case ACT_gib_sound: { snd(a0, SFX_slop); ret(0); }
    case ACT_player_death_cry: { snd(a0, select(SFX_pldeth, SFX_pdiehi, G.commercial != 0 && G.mo[a0].health < -50)); ret(0); }
    case ACT_death_cry: {
      var s = minfo(a0, I_deathsnd); if (s >= SFX_podth1 && s <= SFX_podth3) { s = SFX_podth1 + rnd() % 3; } else if (s == SFX_bgdth1 || s == SFX_bgdth2) { s = SFX_bgdth1 + (rnd() & 1); }
      if (s != 0) { snd(loudorg(a0), s); } ret(0);
    }
    case ACT_explode: { a1 = G.mo[a0].tgt; a2 = 128; pc = PC_blast; }
    case ACT_last_boss, ACT_last_Keen: {
      let m = a0; let ty = G.mo[m].typ; var todo = 0; // 1 floor down 666, 2 floor up 667, 3 exit, 4 fast door, 5 door
      if (pc == ACT_last_Keen) { G.mo[m].flags &= ~MF_solid; todo = 5; }
      else if (G.commercial != 0) { if (G.map == 7) { if (ty == MT_mancubus) { todo = 1; } else if (ty == MT_arachnotron) { todo = 2; } } }
      else if (G.ultimate != 0) {
        switch (G.episode) {
          case 1: { if (G.map == 8 && ty == MT_baron) { todo = 1; } } case 2: { if (G.map == 8 && ty == MT_cyberdemon) { todo = 3; } }
          case 3: { if (G.map == 8 && ty == MT_spider_mastermind) { todo = 3; } }
          case 4: { if (G.map == 6 && ty == MT_cyberdemon) { todo = 4; } else if (G.map == 8 && ty == MT_spider_mastermind) { todo = 1; } }
          default: { if (G.map == 8) { todo = 3; } }
        }
      } else if (G.map == 8) { if (G.episode == 1) { todo = 1; } else if (ty != MT_baron) { todo = 3; } }
      if (todo == 0) { ret(0); break; }
      if (todo != 5) { var any = false; for (var i = 0; i < 4; i++) { if (G.pl[i].ingame != 0 && G.pl[i].health > 0) { any = true; } } if (!any) { ret(0); break; } }
      var t = G.thhead; while (t != 0) { if (t < MAXMO && t != m && G.mo[t].gone == 0 && G.mo[t].typ == ty && G.mo[t].health > 0) { break; } t = G.thn[t]; }
      if (t != 0) { ret(0); break; }
      if (todo == 3) { doexit(false); ret(0); break; }
      a1 = -1; a2 = select(666, 667, todo == 2); pc = PC_ev;
      if (todo == 1) { a0 = e3(1, K_FLOOR, 1); } else if (todo == 2) { a0 = e3(1, K_FLOOR, 5); } else if (todo == 4) { a0 = e3(1, K_DOOR, 6); } else { a0 = e3(1, K_DOOR, 3); }
    }
    case ACT_Icon_wakes: {
      G.nbossspots = 0; G.newspec = 0; var t = G.thhead;
      while (t != 0) { if (t < MAXMO && G.mo[t].gone == 0 && G.mo[t].typ == MT_cube_target && G.nbossspots < 128) { G.bspots[G.nbossspots] = t; G.nbossspots += 1; } t = G.thn[t]; }
      snd(0, SFX_bossit); ret(0);
    }
    case ACT_Icon_pain: { snd(0, SFX_bospn); ret(0); }
    case ACT_Icon_ends_level: { doexit(false); ret(0); }
    case ACT_Icon_death_explosions: { push(a0); push(G.mo[a0].x - 196 * FU); pc = PC_icon1; }
    case PC_icon1: {
      let m = top(1); let x = top(0); if (x >= G.mo[m].x + 320 * FU) { sp -= 2; snd(0, SFX_bosdth); ret(0); break; }
      stk[sp - 1] = x + 8 * FU; a0 = x; a1 = G.mo[m].y - 320 * FU; call(PC_iconboom, PC_icon1);
    }
    case ACT_Icon_explosion_again: { let m = a0; a0 = G.mo[m].x + rsub() * 2048; a1 = G.mo[m].y; pc = PC_iconboom; }
    case PC_iconboom: { a2 = 128 + rnd() * 2 * FU; a3 = MT_rocket; call(PC_spawn, PC_iconboom1); }
    case PC_iconboom1: { G.mo[rv].momz = rnd() * 512; push(rv); a0 = rv; a1 = S_Icon_explosion_1; call(PC_setstate, PC_iconboom2); }
    case PC_iconboom2: { let m = pop(); G.mo[m].tics = max(G.mo[m].tics - (rnd() & 7), 1); ret(0); }
    case ACT_spit_cube: {
      let m = a0; G.bossflip ^= 1; if ((G.skill <= 1 && G.bossflip == 0) || G.nbossspots == 0) { ret(0); break; }
      let t = G.bspots[G.newspec]; G.newspec = (G.newspec + 1) % G.nbossspots; push(m); push(t); a1 = t; a2 = MT_spawn_cube; call(PC_missile, PC_cube1);
    }
    case PC_cube1: {
      let t = pop(); let m = pop(); let c = rv; G.mo[c].tgt = t; let d = G.mo[c].momy; let k = G.states[G.mo[c].st].tics; var r = 0;
      if (d != 0 && k != 0) { r = (G.mo[t].y - G.mo[m].y) / d / k; } G.mo[c].reaction = r; snd(0, SFX_bospit); ret(0);
    }
    case ACT_cube_flies_with_sound: { snd(a0, SFX_boscub); pc = ACT_cube_flies; }
    case ACT_cube_flies: {
      let m = a0; G.mo[m].reaction -= 1; if (G.mo[m].reaction != 0) { ret(0); break; }
      let t = G.mo[m].tgt; push(m); push(t); a0 = G.mo[t].x; a1 = G.mo[t].y; a2 = G.mo[t].z; a3 = MT_spawn_fire; call(PC_spawn, PC_fly1);
    }
    case PC_fly1: {
      snd(rv, SFX_telept); let t = pop(); let r = rnd(); var k = MT_baron;
      if (r < 50) { k = MT_imp; } else if (r < 90) { k = MT_demon; } else if (r < 120) { k = MT_spectre; } else if (r < 130) { k = MT_pain_elemental; } else if (r < 160) { k = MT_cacodemon; }
      else if (r < 162) { k = MT_arch_vile; } else if (r < 172) { k = MT_revenant; } else if (r < 192) { k = MT_arachnotron; } else if (r < 222) { k = MT_mancubus; } else if (r < 246) { k = MT_hell_knight; }
      a0 = G.mo[t].x; a1 = G.mo[t].y; a2 = G.mo[t].z; a3 = k; call(PC_spawn, PC_fly2);
    }
    case PC_fly2: { push(rv); a0 = rv; a1 = 1; call(PC_lookpl, PC_fly3); }
    case PC_fly3: { if (rv != 0) { a0 = top(0); a1 = minfo(a0, I_see); call(PC_setstate, PC_fly4); } else { pc = PC_fly4; } }
    case PC_fly4: { let n = pop(); a0 = n; a1 = G.mo[n].x; a2 = G.mo[n].y; call(PC_telemove, PC_fly5); }
    case PC_fly5: { removemo(pop()); ret(0); }

    // ======== placing the things of a map (04 §5, §7; 08 §12) ========
    case PC_things: { push(0); push(0); pc = PC_things1; }
    case PC_things1: { // stack: starts seen, index
      let i = top(0); if (i >= G.numthings) { pc = PC_things4; break; } stk[sp - 1] = i + 1;
      let q = G.thingsoff + i * 10; let t = MapThing(ws(q), ws(q + 2), ws(q + 4), ws(q + 6), ws(q + 8)); let ty = t.typ;
      if (G.commercial == 0 && ((ty >= 64 && ty <= 69) || ty == 71 || ty == 84 || ty == 88 || ty == 89)) { pc = PC_things4; break; }
      if (ty == 11) { if (G.ndmstarts < 10) { G.dmstarts[G.ndmstarts] = t; G.ndmstarts += 1; } break; }
      if (ty <= 0) { break; }
      if (ty <= 4) { G.starts[ty - 1] = t; stk[sp - 2] |= 1 << u32(ty); if (G.deathmatch == 0) { a0 = ty - 1; a1 = t.x; a2 = t.y; a3 = t.ang; call(PC_spawnplayer, PC_things1); } break; }
      if ((t.opts & 16) != 0 && G.netgame == 0) { break; }
      var bit = 1; if (G.skill < 0) { bit = 1 << 30u; } else if (G.skill == 2) { bit = 2; } else if (G.skill >= 3) { bit = 4; }
      if ((t.opts & bit) == 0) { break; }
      var k = 0; while (k < NTYPES && info(k, I_num) != ty) { k += 1; } if (k == NTYPES) { fail(33, ty); break; }
      let f = info(k, I_flags);
      if (G.deathmatch != 0 && (f & MF_not_in_deathmatch) != 0) { break; }
      if (G.nomon != 0 && (k == MT_lost_soul || (f & MF_counts_as_kill) != 0)) { break; }
      a0 = t.x << 16u; a1 = t.y << 16u; a2 = select(ONFLOOR, ONCEIL, (f & MF_hangs_from_ceiling) != 0); a3 = k; call(PC_spawn, PC_things2);
    }
    case PC_things2: {
      let m = rv; let q = G.thingsoff + (top(0) - 1) * 10; pc = PC_things1;
      G.mo[m].spx = ws(q); G.mo[m].spy = ws(q + 2); G.mo[m].spang = ws(q + 4); G.mo[m].sptype = ws(q + 6); G.mo[m].spopts = ws(q + 8);
      if (G.mo[m].tics > 0) { G.mo[m].tics = 1 + rnd() % G.mo[m].tics; }
      let f = G.mo[m].flags; if ((f & MF_counts_as_kill) != 0) { G.totkills += 1; } if ((f & MF_counts_as_item) != 0) { G.totitems += 1; }
      G.mo[m].angle = mapangle(G.mo[m].spang); if ((G.mo[m].spopts & 8) != 0) { G.mo[m].flags |= MF_ambush; }
    }
    case PC_things4: {
      sp -= 1; let seen = pop(); push(0); pc = PC_things5;
      if (G.deathmatch == 0) { for (var i = 0; i < 4; i++) { if (G.pl[i].ingame != 0 && (seen & (2 << u32(i))) == 0) { fail(34, i); } } pc = PC_things6; }
    }
    case PC_things5: {
      let p = top(0); if (p == 4) { pc = PC_things6; break; } stk[sp - 1] = p + 1;
      if (G.pl[p].ingame != 0) { G.pl[p].mo = 0; a0 = p; call(PC_dmspawn, PC_things5); }
    }
    case PC_things6: {
      sp -= 1; G.itqhead = 0; G.itqtail = 0; G.leveltimer = G.timelimit * 2100;
      for (var s = 0; s < G.numsectors; s++) {
        let sp_ = G.sec[s].special; if (sp_ == 0) { continue; }
        around(s); let li = G.sec[s].light; let dk = nb[5]; var zero = true;
        switch (sp_) {
          case 1: { let d = newmv(5, s); G.mv[d].dest = li; G.mv[d].low = dk; G.mv[d].wait = 64; G.mv[d].olddir = 7; G.mv[d].count = (rnd() & 64) + 1; }
          case 2, 3, 4, 12, 13: {
            let d = newmv(6, s); G.mv[d].dest = li; G.mv[d].low = select(dk, 0, dk == li); G.mv[d].olddir = 5; G.mv[d].wait = select(15, 35, sp_ == 3 || sp_ == 12);
            if (sp_ < 12) { G.mv[d].count = (rnd() & 7) + 1; } else { G.mv[d].count = 1; } zero = sp_ != 4;
          }
          case 8: { let d = newmv(7, s); G.mv[d].dest = li; G.mv[d].low = dk; G.mv[d].dir = -1; }
          case 9: { G.totsecret += 1; zero = false; }
          case 10: { let d = mkdoor(s, 0); G.mv[d].wait = 0; G.mv[d].count = 1050; }
          case 14: { let d = mkdoor(s, 4); G.mv[d].dir = 2; G.mv[d].count = 10500; G.mv[d].dest = nb[3] - 4 * FU; }
          case 17: { let d = newmv(8, s); G.mv[d].dest = li; G.mv[d].low = dk + 16; G.mv[d].count = 4; }
          default: { zero = false; }
        }
        if (zero) { G.sec[s].special = 0; }
      }
      G.nscroll = 0;
      for (var l = 0; l < G.numlines; l++) { if (G.ln[l].special == 48) { if (G.nscroll >= 64) { fail(35, 0); break; } G.scroll[G.nscroll] = l; G.nscroll += 1; } }
      for (var i = 0; i < 30; i++) { G.activeceil[i] = 0; G.activeplat[i] = 0; } for (var i = 0; i < 16; i++) { G.buttons[i] = Button(0, 0, 0, 0, 0); }
      ret(0);
    }
    case PC_spawnplayer: { // player x y angle in degrees
      let p = a0; if (G.pl[p].ingame == 0) { ret(0); break; }
      if (G.pl[p].pst == 2) {
        var n: Player; n.ingame = 1; n.frags = G.pl[p].frags; n.kills = G.pl[p].kills; n.items = G.pl[p].items; n.secrets = G.pl[p].secrets; n.mo = G.pl[p].mo;
        n.usedown = 1; n.attackdown = 1; n.health = G.dcf[0]; n.ready = 1; n.pending = 1; n.owned[0] = 1; n.owned[1] = 1; n.ammo[0] = G.dcf[1];
        n.maxammo = array<i32, 4>(200, 50, 300, 50); n.turbo = G.pl[p].turbo; G.pl[p] = n;
      }
      push(a3); push(p); a0 = a1 << 16u; a1 = a2 << 16u; a2 = ONFLOOR; a3 = MT_player; call(PC_spawn, PC_spawnplayer1);
    }
    case PC_spawnplayer1: {
      let p = pop(); let m = rv; G.mo[m].flags |= p << 26u; G.mo[m].angle = mapangle(pop()); G.mo[m].player = p; G.mo[m].health = G.pl[p].health;
      G.pl[p].mo = m; G.pl[p].pst = 0; G.pl[p].refire = 0; G.pl[p].msg = -1; G.pl[p].damagecount = 0; G.pl[p].bonuscount = 0; G.pl[p].extralight = 0; G.pl[p].fixedcm = 0;
      G.pl[p].viewheight = 41 * FU; G.pl[p].psp[0].st = 0; G.pl[p].psp[1].st = 0; G.pl[p].pending = G.pl[p].ready;
      if (G.deathmatch != 0) { for (var i = 0; i < 6; i++) { G.pl[p].cards[i] = 1; } }
      if (p == G.consolep) { G.st_first = 1; } a0 = p; pc = PC_bringup;
    }
    case PC_reborn: { // in a network game
      let p = a0; G.mo[G.pl[p].mo].player = -1; if (G.deathmatch != 0) { pc = PC_dmspawn; break; }
      push(p); push(-1); pc = PC_reborn1; // stack: player, start tried
    }
    case PC_reborn1: {
      let p = top(1); let k = top(0); let s = select(k, p, k < 0); if (k == 4) { let t = G.starts[p]; sp -= 2; a0 = p; a1 = t.x; a2 = t.y; a3 = t.ang; pc = PC_spawnplayer; break; }
      stk[sp - 1] = k + 1; push(s); a0 = p; let t = G.starts[s]; a1 = t.x; a2 = t.y; a3 = t.ang; call(PC_checkspot, PC_reborn2);
    }
    case PC_reborn2: { let t = G.starts[pop()]; if (rv == 0) { pc = PC_reborn1; break; } let p = top(1); sp -= 2; a0 = p; a1 = t.x; a2 = t.y; a3 = t.ang; pc = PC_spawnplayer; }
    case PC_dmspawn: { if (G.ndmstarts < 4) { fail(36, 0); break; } push(a0); push(0); pc = PC_dmspawn1; }
    case PC_dmspawn1: {
      let n = top(0); let p = top(1); stk[sp - 1] = n + 1;
      if (n == 20) { let t = G.starts[p]; sp -= 2; if (t.typ == 0) { if (G.pl[p].mo == 0) { fail(34, p); } ret(0); break; } a0 = p; a1 = t.x; a2 = t.y; a3 = t.ang; pc = PC_spawnplayer; break; }
      let k = rnd() % G.ndmstarts; let t = G.dmstarts[k]; push(k); a0 = p; a1 = t.x; a2 = t.y; a3 = t.ang;
      if (G.pl[p].mo == 0) { rv = 1; for (var i = 0; i < p; i++) { if (G.pl[i].ingame != 0 && G.mo[G.pl[i].mo].x == (t.x << 16u) && G.mo[G.pl[i].mo].y == (t.y << 16u)) { rv = 0; } } pc = PC_dmspawn2; break; }
      call(PC_checkspot, PC_dmspawn2);
    }
    case PC_dmspawn2: { let t = G.dmstarts[pop()]; if (rv == 0) { pc = PC_dmspawn1; break; } let p = top(1); sp -= 2; a0 = p; a1 = t.x; a2 = t.y; a3 = t.ang; pc = PC_spawnplayer; }
    case PC_checkspot: { push(a0); push(a3); push(a1); push(a2); a0 = G.pl[a0].mo; a1 = a1 << 16u; a2 = a2 << 16u; call(PC_checkpos, PC_checkspot1); }
    case PC_checkspot1: {
      let y = pop(); let x = pop(); let an = pop(); let p = pop(); if (rv == 0) { ret(0); break; }
      let q = G.bodyq & 31; if (G.bodyq >= 32) { removemo(G.bodyque[q]); } G.bodyque[q] = G.pl[p].mo; G.bodyq += 1;
      let d = u32(mapangle(an)) >> 29u;
      a0 = (x << 16u) + array<i32, 8>(1310700, 926460, -500, -927160, 500, 1311720, 500, 927160)[d]; a1 = (y << 16u) + array<i32, 8>(500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720)[d];
      a2 = G.sec[ptsec(x << 16u, y << 16u)].floorh; a3 = MT_teleport_fog; call(PC_spawn, PC_checkspot2);
    }
    case PC_checkspot2: { if (G.pl[G.consolep].viewz != 1) { snd(rv, SFX_telept); } ret(1); }
    default: { fail(40, pc); pc = GA_dead; }
  }
}
@compute @workgroup_size(1)
fn main() {
  if (G.pc == COMPPC) { G.pc = PC_things; } // the textures of a new level are ready
  if (G.pc < 1000 || G.error != 0) { return; }
  restore();
  steps(P.v[PV_STEPS]); // written by gen.py from step(): does one step after the other
  save();
}
