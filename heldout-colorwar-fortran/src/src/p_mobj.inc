! Objects, their turns, players' bodies and tics, the paint (chapter 04, VARIANT §1-§6).
  ! ------------------------------------------------------------------ order of turns
  subroutine th_add(n)
    integer, intent(in) :: n
    thprev(n) = thprev(0); thnext(n) = 0; thnext(thprev(0)) = n; thprev(0) = n
  end subroutine th_add
  subroutine th_unlink(n)
    integer, intent(in) :: n
    thnext(thprev(n)) = thnext(n); thprev(thnext(n)) = thprev(n)
  end subroutine th_unlink
  integer function newmover(kind, s, attach)
    integer, intent(in) :: kind, s
    logical, intent(in) :: attach
    integer :: i
    if (nfreemv > 0) then
      newmover = freemv(nfreemv); nfreemv = nfreemv - 1
    else
      nmv = nmv + 1; if (nmv > MAXMV) call fatal('too many movers')
      newmover = nmv
    end if
    i = newmover
    mv(i) = mv(0); mv(i)%kind = kind; mv(i)%sec = s; mv(i)%alive = .true.
    if (attach) sc(s)%mover = i
    call th_add(MAXMO + i)
  end function newmover
  subroutine endmover(i)                                   ! a door, floor, ceiling or lift that ends
    integer, intent(in) :: i
    sc(mv(i)%sec)%mover = 0; mv(i)%alive = .false.
  end subroutine endmover
  recursive subroutine run_thinkers()
    integer :: n, nx
    n = thnext(0)
    do while (n /= 0)
      if (n <= MAXMO) then
        if (mo(n)%alive) then
          call mobjthink(n); nx = thnext(n)
        else
          nx = thnext(n); call th_unlink(n)
          call recycle(n)
        end if
      else
        if (mv(n-MAXMO)%alive) then
          call moverthink(n - MAXMO); nx = thnext(n)
        else
          nx = thnext(n); call th_unlink(n)
          nfreemv = nfreemv + 1; freemv(nfreemv) = n - MAXMO
        end if
      end if
      n = nx
    end do
  end subroutine run_thinkers
  subroutine recycle(n)                                    ! removed objects that nobody can remember are used again
    integer, intent(in) :: n
    if (mo(n)%typ == MT_bullet_puff .or. mo(n)%typ == MT_smoke .or. mo(n)%typ == MT_teleport_fog) then
      nfreemo = nfreemo + 1; freemo(nfreemo) = n
    end if
  end subroutine recycle
  ! ------------------------------------------------------------------ states
  recursive subroutine setstate(m, s0)
    integer, intent(in) :: m, s0
    integer :: s, n
    if (iand(mo(m)%flags, MF_surrendered) /= 0) return     ! stands there until the level ends
    s = s0; n = 0
    do
      if (s == 0) then
        mo(m)%state = 0; call removemobj(m); return
      end if
      mo(m)%state = s; mo(m)%tics = st_tics(s); mo(m)%sprite = st_sprite(s); mo(m)%frame = st_frame(s)
      if (st_action(s) /= 0) call mobjaction(st_action(s), m)
      if (mo(m)%tics /= 0) return
      s = st_next(s); n = n + 1
      if (n > 1000000) call fatal('P_SetMobjState: endless chain of states')
    end do
  end subroutine setstate
  integer function spawnmobj(x, y, z, typ) result(m)
    integer, intent(in) :: x, y, z, typ
    if (nfreemo > 0) then
      m = freemo(nfreemo); nfreemo = nfreemo - 1
    else
      nmo = nmo + 1; m = nmo
      if (nmo > MAXMO) call fatal('too many objects')
    end if
    mo(m) = mo(0)
    associate (t => mo(m))
      t%alive = .true.; t%typ = typ; t%x = x; t%y = y; t%ox = x; t%oy = y
      t%radius = ti_radius(typ); t%height = ti_height(typ); t%flags = ti_flags(typ); t%health = ti_health(typ)
      if (gskill /= 4) t%reaction = ti_react(typ)
      t%lastlook = mod(p_rnd(), 4)
      t%state = ti_spawn(typ); t%tics = st_tics(t%state); t%sprite = st_sprite(t%state); t%frame = st_frame(t%state)
      call link_mo(m)
      t%floorz = sc(t%sec)%fh; t%ceilz = sc(t%sec)%ch
      if (z == ONFLOOR) then
        t%z = t%floorz
      else if (z == ONCEIL) then
        t%z = t%ceilz - t%height
      else
        t%z = z
      end if
    end associate
    call th_add(m)
  end function spawnmobj
  subroutine removemobj(m)
    integer, intent(in) :: m
    if (.not. mo(m)%alive) return
    if (iand(mo(m)%flags, MF_pickup) /= 0 .and. iand(mo(m)%flags, MF_dropped) == 0 .and. mo(m)%typ /= MT_invulnerability .and. mo(m)%typ /= MT_partial_invisibility) then
      iq_spawn(:, iq_head) = mo(m)%spawn; iq_time(iq_head) = leveltime
      iq_head = iand(iq_head + 1, 127)
      if (iq_head == iq_tail) iq_tail = iand(iq_tail + 1, 127)
    end if
    call unlink_mo(m)
    call stopsrc(SRC_MOBJ, m)
    mo(m)%alive = .false.
  end subroutine removemobj
  subroutine shorten(m)
    integer, intent(in) :: m
    mo(m)%tics = mo(m)%tics - iand(p_rnd(), 3)
    if (mo(m)%tics < 1) mo(m)%tics = 1
  end subroutine shorten
  ! ------------------------------------------------------------------ missiles, puffs, blood
  recursive subroutine explodemissile(m)
    integer, intent(in) :: m
    integer :: r, s, o
    r = 0; s = 2; o = mo(m)%target
    select case (mo(m)%typ)                                ! VARIANT §3.1, §4.2
    case (MT_rocket)
      if (o /= 0) then; r = 128; if (mo(o)%player /= 0) s = 1; end if
    case (MT_plasma_shot); r = 40; s = 1
    case (MT_BFG_shot); r = 192; s = 1
    case (MT_imp_shot, MT_cacodemon_shot); r = 32
    case (MT_baron_shot, MT_revenant_missile); r = 40
    case (MT_arachnotron_shot); r = 24
    case (MT_mancubus_shot); r = 56
    end select
    if (r > 0) then
      if (s == 1 .and. mo(m)%typ /= MT_BFG_shot) then
        call splat(mo(m)%x, mo(m)%y, r, 1, mo(o)%player - 1)
      else
        call splat(mo(m)%x, mo(m)%y, r, s, -1)
      end if
      if (.not. nodraw) call decal_ahead(m, min(32, r), s)
    end if
    mo(m)%momx = 0; mo(m)%momy = 0; mo(m)%momz = 0
    call setstate(m, ti_death(mo(m)%typ))
    call shorten(m)
    mo(m)%flags = iand(mo(m)%flags, not(MF_missile))
    if (ti_deathsnd(mo(m)%typ) /= 0) call snd_mo(m, ti_deathsnd(mo(m)%typ))
  end subroutine explodemissile
  recursive subroutine checkmissilespawn(m)
    integer, intent(in) :: m
    call shorten(m)
    mo(m)%x = mo(m)%x + shifta(mo(m)%momx, 1); mo(m)%y = mo(m)%y + shifta(mo(m)%momy, 1); mo(m)%z = mo(m)%z + shifta(mo(m)%momz, 1)
    if (.not. trymove(m, mo(m)%x, mo(m)%y)) call explodemissile(m)
  end subroutine checkmissilespawn
  recursive integer function spawnmissile(src, dst, typ) result(m)
    integer, intent(in) :: src, dst, typ                   ! dst 0: as if it were at 0, 0, 0
    integer :: an, d
    m = spawnmobj(mo(src)%x, mo(src)%y, mo(src)%z + 32*FU, typ)
    mo(m)%pcol = 2
    if (ti_seesnd(typ) /= 0) call snd_mo(m, ti_seesnd(typ))
    mo(m)%target = src
    an = pt2ang(mo(src)%x, mo(src)%y, mo(dst)%x, mo(dst)%y)
    if (iand(mo(dst)%flags, MF_shadowed) /= 0) an = an + spread(20)
    mo(m)%angle = an
    mo(m)%momx = fmul(ti_speed(typ), fcos(an)); mo(m)%momy = fmul(ti_speed(typ), fsin(an))
    d = max(1, adist(mo(dst)%x - mo(src)%x, mo(dst)%y - mo(src)%y)/ti_speed(typ))
    mo(m)%momz = (mo(dst)%z - mo(src)%z)/d
    call checkmissilespawn(m)
  end function spawnmissile
  recursive subroutine playermissile(src, typ)
    integer, intent(in) :: src, typ
    integer :: an, sl, m
    an = mo(src)%angle; sl = aim(src, an, 1024*FU)
    if (linetarget == 0) then
      an = an + int(z'04000000'); sl = aim(src, an, 1024*FU)
      if (linetarget == 0) then
        an = an - int(z'08000000'); sl = aim(src, an, 1024*FU)
      end if
      if (linetarget == 0) then; an = mo(src)%angle; sl = 0; end if
    end if
    m = spawnmobj(mo(src)%x, mo(src)%y, mo(src)%z + 32*FU, typ)
    mo(m)%pcol = 1
    if (ti_seesnd(typ) /= 0) call snd_mo(m, ti_seesnd(typ))
    mo(m)%target = src; mo(m)%angle = an
    mo(m)%momx = fmul(ti_speed(typ), fcos(an)); mo(m)%momy = fmul(ti_speed(typ), fsin(an)); mo(m)%momz = fmul(ti_speed(typ), sl)
    call checkmissilespawn(m)
  end subroutine playermissile
  subroutine spawnpuff(x, y, z0, col)
    integer, intent(in) :: x, y, z0, col
    integer :: m, z
    z = z0 + spread(10)
    m = spawnmobj(x, y, z, MT_bullet_puff)
    mo(m)%pcol = col; mo(m)%momz = FU
    call shorten(m)
    if (attackrange == 64*FU) call setstate(m, S_bullet_puff_3)
  end subroutine spawnpuff
  subroutine spawnblood(x, y, z0, dmg, col)
    integer, intent(in) :: x, y, z0, dmg, col
    integer :: m, z
    z = z0 + spread(10)
    m = spawnmobj(x, y, z, MT_blood)
    mo(m)%pcol = col; mo(m)%momz = 2*FU
    call shorten(m)
    if (dmg <= 12 .and. dmg >= 9) then; call setstate(m, 91); else if (dmg < 9) then; call setstate(m, 92); end if
  end subroutine spawnblood
  ! ------------------------------------------------------------------ an object's turn
  recursive subroutine mobjthink(m)
    integer, intent(in) :: m
    integer :: p
    mo(m)%ox = mo(m)%x; mo(m)%oy = mo(m)%y
    if (mo(m)%momx /= 0 .or. mo(m)%momy /= 0 .or. iand(mo(m)%flags, MF_charging) /= 0) then
      call xymove(m); if (.not. mo(m)%alive) return
    end if
    if ((mo(m)%typ == MT_plasma_shot .or. mo(m)%typ == MT_BFG_shot) .and. iand(mo(m)%flags, MF_missile) /= 0) then
      if (mo(m)%typ == MT_plasma_shot) then
        p = mo(mo(m)%target)%player - 1
        call splat(mo(m)%x, mo(m)%y, 16, 1, p)
      else
        call splat(mo(m)%x, mo(m)%y, 48, 1, -1)
      end if
    end if
    if (mo(m)%z /= mo(m)%floorz .or. mo(m)%momz /= 0) then
      call zmove(m); if (.not. mo(m)%alive) return
    end if
    if (mo(m)%tics /= -1) then
      mo(m)%tics = mo(m)%tics - 1
      if (mo(m)%tics == 0) call setstate(m, st_next(mo(m)%state))
    else if (iand(mo(m)%flags, MF_counts_as_kill) /= 0 .and. iand(mo(m)%flags, MF_surrendered) == 0 .and. respawnmon) then
      mo(m)%movecount = mo(m)%movecount + 1
      if (mo(m)%movecount < 420) return
      if (iand(leveltime, 31) /= 0) return
      if (p_rnd() > 4) return
      call nightmarerespawn(m)
    end if
  end subroutine mobjthink
  recursive subroutine xymove(m)
    integer, intent(in) :: m
    integer :: p, xm, ym, px, py
    logical :: two, sky
    associate (t => mo(m))
      if (t%momx == 0 .and. t%momy == 0) then
        if (iand(t%flags, MF_charging) /= 0) then
          t%flags = iand(t%flags, not(MF_charging)); t%momx = 0; t%momy = 0; t%momz = 0
          call setstate(m, ti_spawn(t%typ))
        end if
        return
      end if
      p = t%player - 1
      t%momx = max(-30*FU, min(30*FU, t%momx)); t%momy = max(-30*FU, min(30*FU, t%momy))
      xm = t%momx; ym = t%momy
      do
        two = xm > 15*FU .or. ym > 15*FU
        if (p >= 0 .and. (xm < -15*FU .or. ym < -15*FU)) two = .true.     ! VARIANT §5
        if (two) then
          px = t%x + xm/2; py = t%y + ym/2; xm = shifta(xm, 1); ym = shifta(ym, 1)
        else
          px = t%x + xm; py = t%y + ym; xm = 0; ym = 0
        end if
        if (.not. trymove(m, px, py)) then
          if (p >= 0) then
            call slidemove(m)
          else if (iand(t%flags, MF_missile) /= 0) then
            sky = .false.
            if (ceilingline >= 0) then
              if (ln(ceilingline)%bsec >= 0) sky = sc(ln(ceilingline)%bsec)%cpic == skyflat
            end if
            if (sky) then; call removemobj(m); return; end if
            call explodemissile(m)
            if (.not. t%alive) return
          else
            t%momx = 0; t%momy = 0
          end if
        end if
        if (xm == 0 .and. ym == 0) exit
      end do
      if (p >= 0) then
        if (iand(pl(p)%cheats, 4) /= 0) then; t%momx = 0; t%momy = 0; return; end if
      end if
      if (iand(t%flags, MF_missile + MF_charging) /= 0) return
      if (t%z > t%floorz) return
      if (iand(t%flags, MF_corpse) /= 0) then
        if (t%momx > FU/4 .or. t%momx < -FU/4 .or. t%momy > FU/4 .or. t%momy < -FU/4) then
          if (t%floorz /= sc(t%sec)%fh) return
        end if
      end if
      if (t%momx > -4096 .and. t%momx < 4096 .and. t%momy > -4096 .and. t%momy < 4096) then
        two = p < 0
        if (.not. two) two = pl(p)%cmd%fwd == 0 .and. pl(p)%cmd%side == 0
        if (two) then
          if (p >= 0) then
            if (mo(pl(p)%mo)%state >= S_player_chase_1 .and. mo(pl(p)%mo)%state < S_player_chase_1 + 4) call setstate(pl(p)%mo, S_player)
          end if
          t%momx = 0; t%momy = 0; return
        end if
      end if
      t%momx = fmul(t%momx, int(z'E800')); t%momy = fmul(t%momy, int(z'E800'))
    end associate
  end subroutine xymove
  recursive subroutine zmove(m)
    integer, intent(in) :: m
    integer :: p, d, gap
    associate (t => mo(m))
      p = t%player - 1
      if (p >= 0 .and. t%z < t%floorz) then
        pl(p)%viewh = pl(p)%viewh - (t%floorz - t%z)
        pl(p)%dviewh = shifta(41*FU - pl(p)%viewh, 3)
      end if
      t%z = t%z + t%momz
      if (iand(t%flags, MF_floats) /= 0 .and. t%target /= 0) then
        if (iand(t%flags, MF_charging + MF_adjusting_height) == 0) then
          d = adist(t%x - mo(t%target)%x, t%y - mo(t%target)%y)
          gap = mo(t%target)%z + shifta(t%height, 1) - t%z
          if (gap < 0 .and. d < -(gap*3)) then
            t%z = t%z - 4*FU
          else if (gap > 0 .and. d < gap*3) then
            t%z = t%z + 4*FU
          end if
        end if
      end if
      if (t%z <= t%floorz) then
        if (version >= V_ULT .and. iand(t%flags, MF_charging) /= 0) t%momz = -t%momz
        if (t%momz < 0) then
          if (p >= 0 .and. t%momz < -8*FU) then
            pl(p)%dviewh = shifta(t%momz, 3); call snd_mo(m, SFX_oof)
          end if
          t%momz = 0
        end if
        t%z = t%floorz
        if (version < V_ULT .and. iand(t%flags, MF_charging) /= 0) t%momz = -t%momz
        if (iand(t%flags, MF_missile) /= 0 .and. iand(t%flags, MF_no_clipping) == 0) then
          call explodemissile(m); return
        end if
      else if (iand(t%flags, MF_no_gravity) == 0) then
        if (t%momz == 0) then; t%momz = -2*FU; else; t%momz = t%momz - FU; end if
      end if
      if (t%z + t%height > t%ceilz) then
        if (t%momz > 0) t%momz = 0
        t%z = t%ceilz - t%height
        if (iand(t%flags, MF_charging) /= 0) t%momz = -t%momz
        if (iand(t%flags, MF_missile) /= 0 .and. iand(t%flags, MF_no_clipping) == 0) call explodemissile(m)
      end if
    end associate
  end subroutine zmove
  ! ------------------------------------------------------------------ placing things
  pure integer function entryangle(a)
    integer, intent(in) :: a
    entryangle = ANG45*(a/45)
  end function entryangle
  integer function typebynum(n)
    integer, intent(in) :: n
    do typebynum = 0, NUMTYPES-1
      if (ti_num(typebynum) == n) return
    end do
    call fatal('P_SpawnMapThing: Unknown type '//itoa(n))
  end function typebynum
  subroutine nightmarerespawn(m)
    integer, intent(in) :: m
    integer :: x, y, n, s, z, e(5)
    e = mo(m)%spawn; x = shiftl(e(1), 16); y = shiftl(e(2), 16)
    if (.not. checkpos(m, x, y)) return
    n = spawnmobj(mo(m)%x, mo(m)%y, sc(mo(m)%sec)%fh, MT_teleport_fog); call snd_mo(n, SFX_telept)
    s = secat(x, y)
    n = spawnmobj(x, y, sc(s)%fh, MT_teleport_fog); call snd_mo(n, SFX_telept)
    z = merge(ONCEIL, ONFLOOR, iand(ti_flags(mo(m)%typ), MF_hangs_from_ceiling) /= 0)
    n = spawnmobj(x, y, z, mo(m)%typ)
    mo(n)%spawn = e; mo(n)%angle = entryangle(e(3))
    if (iand(e(5), 8) /= 0) mo(n)%flags = ior(mo(n)%flags, MF_ambush)
    mo(n)%reaction = 18
    call removemobj(m)
  end subroutine nightmarerespawn
  subroutine respawnitems()
    integer :: e(5), x, y, s, n, i, z
    if (deathmatch /= 2) return
    if (iq_head == iq_tail) return
    if (leveltime - iq_time(iq_tail) < 1050) return
    e = iq_spawn(:, iq_tail); x = shiftl(e(1), 16); y = shiftl(e(2), 16); s = secat(x, y)
    n = spawnmobj(x, y, sc(s)%fh, MT_item_fog); call snd_mo(n, SFX_itmbk)
    i = typebynum(e(4))
    z = merge(ONCEIL, ONFLOOR, iand(ti_flags(i), MF_hangs_from_ceiling) /= 0)
    n = spawnmobj(x, y, z, i); mo(n)%spawn = e; mo(n)%angle = entryangle(e(3))
    iq_tail = iand(iq_tail + 1, 127)
  end subroutine respawnitems
  subroutine spawnmapthing(e)
    integer, intent(in) :: e(5)
    integer :: i, m, bit, z
    if (e(4) == 11) then
      if (ndm < 10) then; ndm = ndm + 1; dmstart(:, ndm) = e; end if
      return
    end if
    if (e(4) <= 0) return
    if (e(4) <= 4) then
      pstart(:, e(4)-1) = e; pstart_ok(e(4)-1) = .true.
      if (deathmatch == 0) call spawnplayer(e)
      return
    end if
    if (.not. netgame .and. iand(e(5), 16) /= 0) return
    if (gskill < 0) then
      if (e(5) >= 0) return
    else
      select case (gskill)
      case (0, 1); bit = 1
      case (4, 3); bit = 4
      case default; bit = 2
      end select
      if (iand(e(5), bit) == 0) return
    end if
    i = typebynum(e(4))
    if (deathmatch /= 0 .and. iand(ti_flags(i), MF_not_in_deathmatch) /= 0) return
    if (nomonsters .and. (i == MT_lost_soul .or. iand(ti_flags(i), MF_counts_as_kill) /= 0)) return
    z = merge(ONCEIL, ONFLOOR, iand(ti_flags(i), MF_hangs_from_ceiling) /= 0)
    m = spawnmobj(shiftl(e(1), 16), shiftl(e(2), 16), z, i)
    mo(m)%spawn = e
    if (mo(m)%tics > 0) mo(m)%tics = 1 + mod(p_rnd(), mo(m)%tics)
    if (iand(mo(m)%flags, MF_counts_as_kill) /= 0) totkills = totkills + 1
    if (iand(mo(m)%flags, MF_counts_as_item) /= 0) totitems = totitems + 1
    mo(m)%angle = entryangle(e(3))
    if (iand(e(5), 8) /= 0) mo(m)%flags = ior(mo(m)%flags, MF_ambush)
  end subroutine spawnmapthing
  ! ------------------------------------------------------------------ players' bodies
  subroutine startvalues(p)                                ! G_PlayerReborn
    integer, intent(in) :: p
    type(player_t) :: n
    n%frags = pl(p)%frags; n%kills = pl(p)%kills; n%items = pl(p)%items; n%secrets = pl(p)%secrets; n%mo = pl(p)%mo
    n%usedown = 1; n%attdown = 1; n%life = 0; n%health = defhealth; n%ready = 1; n%pend = 1
    n%own(0) = .true.; n%own(1) = .true.
    n%maxammo = [200, 50, 300, 50]
    n%ammo(0) = 200                                        ! VARIANT §3.1: a full tank and the storm
    n%own(6) = edition /= ED_SHAREWARE
    n%giveup = pl(p)%giveup; n%usehold = pl(p)%usehold; n%protect = pl(p)%protect
    pl(p) = n
  end subroutine startvalues
  subroutine spawnplayer(e)
    integer, intent(in) :: e(5)
    integer :: p, m
    p = e(4) - 1
    if (.not. ingame(p)) return
    if (pl(p)%life == 2) call startvalues(p)
    m = spawnmobj(shiftl(e(1), 16), shiftl(e(2), 16), ONFLOOR, MT_player)
    mo(m)%flags = mo(m)%flags + p*67108864
    mo(m)%angle = entryangle(e(3)); mo(m)%player = p + 1; mo(m)%health = pl(p)%health
    associate (q => pl(p))
      q%mo = m; q%life = 0; q%refire = 0; q%dmgcount = 0; q%bonus = 0; q%extralight = 0; q%fixedcm = 0; q%viewh = 41*FU
      if (allocated(q%msg)) deallocate (q%msg)
      q%ps(0)%state = 0; q%ps(1)%state = 0
      q%pend = q%ready
      call bringup(p)
      if (deathmatch /= 0) q%key = .true.
    end associate
    if (p == lplayer) then; if (associated(on_local_spawn)) call on_local_spawn(); end if
  end subroutine spawnplayer
  logical function checkspot(p, e)
    integer, intent(in) :: p, e(5)
    integer :: x, y, i, m, s
    integer, parameter :: fx(0:7) = [1310700, 926460, -500, -927160, 500, 1311720, 500, 927160]
    integer, parameter :: fy(0:7) = [500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720]
    checkspot = .false.
    if (pl(p)%mo == 0) then
      do i = 0, p-1
        if (pl(i)%mo == 0) cycle
        if (ingame(i) .and. mo(pl(i)%mo)%x == shiftl(e(1), 16) .and. mo(pl(i)%mo)%y == shiftl(e(2), 16)) return
      end do
      checkspot = .true.; return
    end if
    x = shiftl(e(1), 16); y = shiftl(e(2), 16)
    if (.not. checkpos(pl(p)%mo, x, y)) return
    if (bodyslot >= 32) call removemobj(bodyque(mod(bodyslot, 32)))
    bodyque(mod(bodyslot, 32)) = pl(p)%mo; bodyslot = bodyslot + 1
    s = secat(x, y); i = iand(e(3)/45, 7)
    m = spawnmobj(x + fx(i), y + fy(i), sc(s)%fh, MT_teleport_fog)
    if (pl(lplayer)%viewz /= 1) call snd_mo(m, SFX_telept)
    checkspot = .true.
  end function checkspot
  subroutine deathmatchspawn(p)
    integer, intent(in) :: p
    integer :: j, i, e(5)
    if (ndm < 4) call fatal('Only '//itoa(ndm)//' deathmatch spots, 4 required')
    do j = 1, 20
      i = mod(p_rnd(), ndm) + 1
      if (checkspot(p, dmstart(:, i))) then
        e = dmstart(:, i); e(4) = p + 1; call spawnplayer(e); return
      end if
    end do
    if (pstart_ok(p) .or. pstart(4, p) > 0) call spawnplayer(pstart(:, p))
  end subroutine deathmatchspawn
  subroutine reborn(p)                                     ! at the start of a tic, chapter 01 §5.1
    integer, intent(in) :: p
    integer :: i, e(5)
    if (.not. netgame) then; gaction = GA_LOADLEVEL; return; end if
    if (pl(p)%mo /= 0) mo(pl(p)%mo)%player = 0
    if (deathmatch /= 0) then; call deathmatchspawn(p); return; end if
    if (checkspot(p, pstart(:, p))) then; call spawnplayer(pstart(:, p)); return; end if
    do i = 0, 3
      if (checkspot(p, pstart(:, i))) then
        e = pstart(:, i); e(4) = p + 1; call spawnplayer(e); return
      end if
    end do
    call spawnplayer(pstart(:, p))
  end subroutine reborn
  ! ------------------------------------------------------------------ a player's tic
  recursive subroutine playerthink(p)
    integer, intent(in) :: p
    integer :: m, w
    m = pl(p)%mo
    associate (q => pl(p), t => mo(pl(p)%mo))
      if (iand(q%cheats, 1) /= 0) then; t%flags = ior(t%flags, MF_no_clipping); else; t%flags = iand(t%flags, not(MF_no_clipping)); end if
      if (iand(t%flags, MF_just_attacked) /= 0) then
        q%cmd%turn = 0; q%cmd%fwd = 100; q%cmd%side = 0; t%flags = iand(t%flags, not(MF_just_attacked))
      end if
      if (q%life == 1) then; call deadthink(p); return; end if
      ! VARIANT §1: giving up
      if (.not. netgame .and. iand(q%cmd%btn, 128) == 0 .and. iand(q%cmd%btn, 2 + 64) == 2 + 64) then
        q%giveup = q%giveup + 1
        if (q%giveup == 70) q%life = 2
      else
        q%giveup = 0
      end if
      call playerpaint(p)
      if (t%reaction /= 0) then; t%reaction = t%reaction - 1; else; call movepl(p); end if
      call calcheight(p)
      if (sc(t%sec)%special /= 0) call specialsector(p)
      if (iand(q%cmd%btn, 128) /= 0) q%cmd%btn = 0
      if (iand(q%cmd%btn, 4) /= 0) then
        w = iand(shiftr(q%cmd%btn, 3), 7)
        if (w == 0 .and. q%own(7) .and. .not. (q%ready == 7 .and. q%power(1) /= 0)) w = 7
        if (edition == ED_DOOM2 .and. w == 2 .and. q%own(8) .and. q%ready /= 8) w = 8
        if (hasweapon(p, w) .and. w /= q%ready) then
          if ((w /= 5 .and. w /= 6) .or. edition /= ED_SHAREWARE) q%pend = w
        end if
      end if
      if (iand(q%cmd%btn, 2) /= 0) then
        if (q%usedown == 0) then; call uselines(p); q%usedown = 1; end if
      else
        q%usedown = 0
      end if
      call movepsprites(p)
      if (q%power(1) /= 0) q%power(1) = q%power(1) + 1
      if (q%power(0) /= 0) q%power(0) = q%power(0) - 1
      if (q%power(2) /= 0) then
        q%power(2) = q%power(2) - 1
        if (q%power(2) == 0) mo(q%mo)%flags = iand(mo(q%mo)%flags, not(MF_shadowed))
      end if
      if (q%power(5) /= 0) q%power(5) = q%power(5) - 1
      if (q%power(3) /= 0) q%power(3) = q%power(3) - 1
      if (q%dmgcount /= 0) q%dmgcount = q%dmgcount - 1
      if (q%bonus /= 0) q%bonus = q%bonus - 1
      if (q%power(0) /= 0) then
        q%fixedcm = merge(32, 0, q%power(0) > 128 .or. iand(q%power(0), 8) /= 0)
      else if (q%power(5) /= 0) then
        q%fixedcm = merge(1, 0, q%power(5) > 128 .or. iand(q%power(5), 8) /= 0)
      else
        q%fixedcm = 0
      end if
    end associate
  end subroutine playerthink
  subroutine playerpaint(p)                                ! VARIANT §5
    integer, intent(in) :: p
    associate (q => pl(p), t => mo(pl(p)%mo))
      if (q%protect /= 0) q%protect = q%protect - 1
      q%square = paintat(t%x, t%y)
      if (t%z > t%floorz) q%square = 0
      q%dive = q%square == 1 .and. iand(q%cmd%btn, 128) == 0 .and. iand(q%cmd%btn, 64) /= 0
      if (q%square == 2 .and. q%power(3) == 0 .and. iand(leveltime, 15) == 0 .and. q%health > 50) then
        q%health = q%health - 1; t%health = t%health - 1
      end if
      if (q%dive) then
        if (iand(leveltime, 7) == 0 .and. q%health < 100) then; q%health = q%health + 1; t%health = t%health + 1; end if
        q%cmd%btn = iand(q%cmd%btn, not(1))                ! the fire button counts as not pressed
      end if
      if (iand(leveltime, 15) == 0) call addpaint(p, 1)
      if (q%dive) call addpaint(p, 2)
    end associate
  end subroutine playerpaint
  subroutine addpaint(p, n)
    integer, intent(in) :: p, n
    if (pl(p)%ammo(0) < pl(p)%maxammo(0)) pl(p)%ammo(0) = min(pl(p)%maxammo(0), pl(p)%ammo(0) + n)
  end subroutine addpaint
  subroutine movepl(p)
    integer, intent(in) :: p
    associate (q => pl(p), t => mo(pl(p)%mo))
      t%angle = t%angle + shiftl(q%cmd%turn, 16)
      onground = t%z <= t%floorz
      if (q%cmd%fwd /= 0 .and. onground) call thrust(t%angle, q%cmd%fwd*2048)
      if (q%cmd%side /= 0 .and. onground) call thrust(t%angle - ANG90, q%cmd%side*2048)
      if ((q%cmd%fwd /= 0 .or. q%cmd%side /= 0) .and. t%state == S_player) call setstate(q%mo, S_player_chase_1)
    end associate
  contains
    subroutine thrust(a, f0)
      integer, intent(in) :: a, f0
      integer :: f
      f = f0
      if (pl(p)%square == 1) then
        f = shifta(f*merge(7, 5, pl(p)%dive), 2)
      else if (pl(p)%square == 2 .and. pl(p)%power(3) == 0) then
        f = shifta(f, 1)
      end if
      mo(pl(p)%mo)%momx = mo(pl(p)%mo)%momx + fmul(f, fcos(a)); mo(pl(p)%mo)%momy = mo(pl(p)%mo)%momy + fmul(f, fsin(a))
    end subroutine thrust
  end subroutine movepl
  subroutine calcheight(p)
    integer, intent(in) :: p
    integer :: a, b
    associate (q => pl(p), t => mo(pl(p)%mo))
      q%bob = min(16*FU, shifta(fmul(t%momx, t%momx) + fmul(t%momy, t%momy), 2))
      if (iand(q%cheats, 4) /= 0 .or. .not. onground) then
        q%viewz = t%z + q%viewh; return
      end if
      a = iand(409*leveltime, 8191); b = fmul(q%bob/2, sintab(a))
      if (q%life == 0) then
        q%viewh = q%viewh + q%dviewh
        if (q%viewh > 41*FU) then; q%viewh = 41*FU; q%dviewh = 0; end if
        if (q%viewh < 41*FU/2) then
          q%viewh = 41*FU/2; if (q%dviewh <= 0) q%dviewh = 1
        end if
        if (q%dviewh /= 0) then
          q%dviewh = q%dviewh + FU/4; if (q%dviewh == 0) q%dviewh = 1
        end if
      end if
      q%viewz = t%z + q%viewh + b
      if (q%viewz > t%ceilz - 4*FU) q%viewz = t%ceilz - 4*FU
    end associate
  end subroutine calcheight
  subroutine deadthink(p)
    integer, intent(in) :: p
    integer :: an, d
    call movepsprites(p)
    associate (q => pl(p), t => mo(pl(p)%mo))
      if (q%viewh > 6*FU) q%viewh = q%viewh - FU
      if (q%viewh < 6*FU) q%viewh = 6*FU
      q%dviewh = 0; onground = t%z <= t%floorz
      call calcheight(p)
      if (q%attacker /= 0 .and. q%attacker /= q%mo) then
        an = pt2ang(t%x, t%y, mo(q%attacker)%x, mo(q%attacker)%y); d = an - t%angle
        if (ult(d, int(z'038E38E3')) .or. ugt(d, -int(z'038E38E3'))) then
          t%angle = an; if (q%dmgcount /= 0) q%dmgcount = q%dmgcount - 1
        else if (ult(d, ANG180)) then
          t%angle = t%angle + int(z'038E38E3')
        else
          t%angle = t%angle - int(z'038E38E3')
        end if
      else if (q%dmgcount /= 0) then
        q%dmgcount = q%dmgcount - 1
      end if
      if (iand(q%cmd%btn, 2) /= 0) q%life = 2
    end associate
  end subroutine deadthink
  ! ------------------------------------------------------------------ the level's tic (chapter 04 §1.1)
  recursive subroutine level_tick()
    integer :: p
    logical :: halt
    if (paused) return
    halt = .false.
    if (.not. netgame .and. menu_open .and. .not. demoplay) halt = pl(lplayer)%viewz /= 1
    if (halt) return
    do p = 0, 3
      if (ingame(p)) call playerthink(p)
    end do
    call run_thinkers()
    call update_specials()
    call respawnitems()
    leveltime = leveltime + 1
    call checkclear()
  end subroutine level_tick
  subroutine checkclear()                                  ! VARIANT §1
    integer :: i, p
    logical :: done
    if (.not. hadmonsters) return
    i = thnext(0); done = .true.
    do while (i /= 0)
      if (i <= MAXMO) then
        if (mo(i)%alive) then
          if (mo(i)%typ == MT_Icon_of_Sin) done = .false.
          if (iand(mo(i)%flags, MF_surrendered) == 0) then
            if (ismonster(mo(i)%typ)) done = .false.
          end if
          if (.not. done) exit
        end if
      end if
      i = thnext(i)
    end do
    if (.not. done) then; clearcount = -1; return; end if
    if (clearcount < 0) then
      clearcount = 1050; pl(:)%usehold = 0; return
    end if
    done = .false.
    if (clearcount > 0) clearcount = clearcount - 1
    if (clearcount == 0) done = .true.
    do p = 0, 3
      if (.not. ingame(p)) cycle
      if (iand(pl(p)%cmd%btn, 2) /= 0 .and. iand(pl(p)%cmd%btn, 128) == 0) then; pl(p)%usehold = pl(p)%usehold + 1; else; pl(p)%usehold = 0; end if
      if (pl(p)%usehold == 35) done = .true.
    end do
    if (done .and. gaction /= GA_COMPLETED) call exitlevel(.false.)
  end subroutine checkclear
