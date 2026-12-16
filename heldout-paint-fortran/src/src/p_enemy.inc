! Monsters (chapter 06).
  recursive subroutine noisealert(src)
    integer, intent(in) :: src
    validcount = validcount + 1
    call noise(mo(src)%sec, 0, src)
  end subroutine noisealert
  recursive subroutine noise(s, blocks, src)
    integer, intent(in) :: s, blocks, src
    integer :: i, l, o
    if (sc(s)%valid == validcount .and. sc(s)%soundtrav <= blocks + 1) return
    sc(s)%valid = validcount; sc(s)%soundtrav = blocks + 1; sc(s)%soundtarget = src
    do i = sc(s)%first, sc(s)%first + sc(s)%nlines - 1
      l = linebuf(i)
      if (iand(ln(l)%flags, 4) == 0) cycle
      call opening(l)
      if (openrange <= 0) cycle
      o = merge(ln(l)%bsec, ln(l)%fsec, ln(l)%fsec == s)
      if (iand(ln(l)%flags, 64) /= 0) then
        if (blocks == 0) call noise(o, 1, src)
      else
        call noise(o, blocks, src)
      end if
    end do
  end subroutine noise
  logical function inmelee(m)
    integer, intent(in) :: m
    integer :: d, t
    inmelee = .false.
    t = mo(m)%target; if (t == 0) return
    d = adist(mo(t)%x - mo(m)%x, mo(t)%y - mo(m)%y)
    if (version < V_15) then
      if (d >= 64*FU) return
    else
      if (d >= 44*FU + ti_radius(mo(t)%typ)) return
    end if
    inmelee = sees(m, t)
  end function inmelee
  logical function wantshoot(m)
    integer, intent(in) :: m
    integer :: d, t
    wantshoot = .false.; t = mo(m)%target
    if (.not. sees(m, t)) return
    if (iand(mo(m)%flags, MF_just_hurt) /= 0) then
      mo(m)%flags = iand(mo(m)%flags, not(MF_just_hurt)); wantshoot = .true.; return
    end if
    if (mo(m)%reaction /= 0) return
    d = adist(mo(m)%x - mo(t)%x, mo(m)%y - mo(t)%y) - 64*FU
    if (ti_melee(mo(m)%typ) == 0) d = d - 128*FU
    d = shifta(d, 16)
    if (mo(m)%typ == MT_arch_vile .and. d > 896) return
    if (mo(m)%typ == MT_revenant) then
      if (d < 196) return
      d = shifta(d, 1)
    end if
    if (mo(m)%typ == MT_cyberdemon .or. mo(m)%typ == MT_spider_mastermind .or. mo(m)%typ == MT_lost_soul) d = shifta(d, 1)
    d = min(d, 200)
    if (mo(m)%typ == MT_cyberdemon) d = min(d, 160)
    wantshoot = p_rnd() >= d
  end function wantshoot
  recursive logical function step(m)
    integer, intent(in) :: m
    integer, parameter :: sx(0:7) = [65536, 47000, 0, -47000, -65536, -47000, 0, 47000]
    integer, parameter :: sy(0:7) = [0, 47000, 65536, 47000, 0, -47000, -65536, -47000]
    integer :: sp, x, y, l, d
    logical :: good
    step = .false.; d = mo(m)%movedir
    if (d == 8) return
    if (d > 8 .or. d < 0) call fatal('Weird actor->movedir!')
    sp = ti_speed(mo(m)%typ)
    if (iand(mo(m)%flags, MF_floats) == 0 .and. ismonster(mo(m)%typ)) then     ! VARIANT §4.3
      if (paintat(mo(m)%x, mo(m)%y) == 1) sp = max(1, shifta(sp, 1))
    end if
    x = mo(m)%x + sp*sx(d); y = mo(m)%y + sp*sy(d)
    if (.not. trymove(m, x, y)) then
      if (iand(mo(m)%flags, MF_floats) /= 0 .and. floatok) then
        if (mo(m)%z < tmfloorz) then; mo(m)%z = mo(m)%z + 4*FU; else; mo(m)%z = mo(m)%z - 4*FU; end if
        mo(m)%flags = ior(mo(m)%flags, MF_adjusting_height)
        step = .true.; return
      end if
      if (numspec == 0) return
      mo(m)%movedir = 8; good = .false.
      do
        if (numspec <= 0) exit
        numspec = numspec - 1
        l = spechit(numspec + 1)
        if (useline(m, l, 0)) good = .true.
      end do
      numspec = -1
      step = good; return
    end if
    mo(m)%flags = iand(mo(m)%flags, not(MF_adjusting_height))
    if (iand(mo(m)%flags, MF_floats) == 0) mo(m)%z = mo(m)%floorz
    step = .true.
  end function step
  recursive logical function trydir(m, d)
    integer, intent(in) :: m, d
    mo(m)%movedir = d
    trydir = step(m)
    if (trydir) mo(m)%movecount = iand(p_rnd(), 15)
  end function trydir
  recursive subroutine newdir(m)
    integer, intent(in) :: m
    integer, parameter :: opp(0:8) = [4, 5, 6, 7, 0, 1, 2, 3, 8]
    integer :: dx, dy, d1, d2, old, back, t, d
    if (mo(m)%target == 0) call fatal('P_NewChaseDir: called with no target')
    old = mo(m)%movedir; back = opp(old); t = mo(m)%target
    dx = mo(t)%x - mo(m)%x; dy = mo(t)%y - mo(m)%y
    d1 = 8; if (dx > 10*FU) d1 = 0; if (dx < -10*FU) d1 = 4
    d2 = 8; if (dy < -10*FU) d2 = 6; if (dy > 10*FU) d2 = 2
    if (d1 /= 8 .and. d2 /= 8) then
      if (dy > 0) then; d = merge(1, 3, dx > 0); else; d = merge(7, 5, dx > 0); end if
      if (d /= back) then; if (trydir(m, d)) return; end if
    end if
    if (p_rnd() > 200 .or. abs(dy) > abs(dx)) then; d = d1; d1 = d2; d2 = d; end if
    if (d1 == back) d1 = 8
    if (d2 == back) d2 = 8
    if (d1 /= 8) then; if (trydir(m, d1)) return; end if
    if (d2 /= 8) then; if (trydir(m, d2)) return; end if
    if (old /= 8) then; if (trydir(m, old)) return; end if
    if (iand(p_rnd(), 1) /= 0) then
      do d = 0, 7
        if (d /= back) then; if (trydir(m, d)) return; end if
      end do
    else
      do d = 7, 0, -1
        if (d /= back) then; if (trydir(m, d)) return; end if
      end do
    end if
    if (back /= 8) then; if (trydir(m, back)) return; end if
    mo(m)%movedir = 8
  end subroutine newdir
  logical function findplayer(m, allround)
    integer, intent(in) :: m
    logical, intent(in) :: allround
    integer :: c, stopat, p, an
    findplayer = .false.
    if (.not. any(ingame)) return
    c = 0; stopat = iand(mo(m)%lastlook - 1, 3)
    do
      p = mo(m)%lastlook
      if (ingame(p)) then
        if (c == 2 .or. p == stopat) return
        c = c + 1
        if (pl(p)%health > 0) then
          if (sees(m, pl(p)%mo)) then
            findplayer = .true.
            if (.not. allround) then
              an = pt2ang(mo(m)%x, mo(m)%y, mo(pl(p)%mo)%x, mo(pl(p)%mo)%y) - mo(m)%angle
              if (ugt(an, ANG90) .and. ult(an, ANG270)) then
                if (adist(mo(pl(p)%mo)%x - mo(m)%x, mo(pl(p)%mo)%y - mo(m)%y) > 64*FU) findplayer = .false.
              end if
            end if
            if (findplayer) then; mo(m)%target = pl(p)%mo; return; end if
          end if
        end if
      end if
      mo(m)%lastlook = iand(mo(m)%lastlook + 1, 3)
    end do
  end function findplayer
  recursive subroutine look(m)
    integer, intent(in) :: m
    integer :: t, s
    logical :: wake
    mo(m)%threshold = 0; wake = .false.
    t = sc(mo(m)%sec)%soundtarget
    if (t /= 0) then
      if (iand(mo(t)%flags, MF_shootable) /= 0) then
        mo(m)%target = t; wake = .true.
        if (iand(mo(m)%flags, MF_ambush) /= 0) wake = sees(m, t)
      end if
    end if
    if (.not. wake) then; if (.not. findplayer(m, .false.)) return; end if
    s = ti_seesnd(mo(m)%typ)
    if (s /= 0) then
      select case (s)
      case (SFX_posit1, SFX_posit2, SFX_posit3); s = SFX_posit1 + mod(p_rnd(), 3)
      case (SFX_bgsit1, SFX_bgsit2); s = SFX_bgsit1 + mod(p_rnd(), 2)
      end select
      if (mo(m)%typ == MT_spider_mastermind .or. mo(m)%typ == MT_cyberdemon) then; call snd_none(s); else; call snd_mo(m, s); end if
    end if
    call setstate(m, ti_see(mo(m)%typ))
  end subroutine look
  recursive subroutine chase(m)
    integer, intent(in) :: m
    integer :: d, ty
    ty = mo(m)%typ
    if (mo(m)%reaction /= 0) mo(m)%reaction = mo(m)%reaction - 1
    if (mo(m)%threshold /= 0) then
      if (version > V_12 .and. (mo(m)%target == 0 .or. mo(mo(m)%target)%health <= 0)) then
        mo(m)%threshold = 0
      else
        mo(m)%threshold = mo(m)%threshold - 1
      end if
    end if
    if (mo(m)%movedir < 8) then
      mo(m)%angle = iand(mo(m)%angle, int(z'E0000000'))
      d = mo(m)%angle - shiftl(mo(m)%movedir, 29)
      if (d > 0) then; mo(m)%angle = mo(m)%angle - ANG45; else if (d < 0) then; mo(m)%angle = mo(m)%angle + ANG45; end if
    end if
    d = mo(m)%target
    if (d == 0 .or. iand(mo(d)%flags, MF_shootable) == 0) then
      if (findplayer(m, .true.)) return
      call setstate(m, ti_spawn(ty)); return
    end if
    if (iand(mo(m)%flags, MF_just_attacked) /= 0) then
      mo(m)%flags = iand(mo(m)%flags, not(MF_just_attacked))
      if (gskill /= 4 .and. .not. fastparm) call newdir(m)
      return
    end if
    if (ti_melee(ty) /= 0) then
      if (inmelee(m)) then
        if (ti_atksnd(ty) /= 0) call snd_mo(m, ti_atksnd(ty))
        call setstate(m, ti_melee(ty)); return
      end if
    end if
    if (ti_missile(ty) /= 0) then
      if (gskill >= 4 .or. fastparm .or. mo(m)%movecount == 0) then
        if (wantshoot(m)) then
          call setstate(m, ti_missile(ty)); mo(m)%flags = ior(mo(m)%flags, MF_just_attacked); return
        end if
      end if
    end if
    if (netgame .and. mo(m)%threshold == 0) then
      if (.not. sees(m, mo(m)%target)) then
        if (findplayer(m, .true.)) return
      end if
    end if
    mo(m)%movecount = mo(m)%movecount - 1
    if (mo(m)%movecount < 0) then
      call newdir(m)
    else
      if (.not. step(m)) call newdir(m)
    end if
    if (ti_actsnd(ty) /= 0) then; if (p_rnd() < 3) call snd_mo(m, ti_actsnd(ty)); end if
  end subroutine chase
  subroutine facetarget(m)
    integer, intent(in) :: m
    integer :: t
    t = mo(m)%target; if (t == 0) return
    mo(m)%flags = iand(mo(m)%flags, not(MF_ambush))
    mo(m)%angle = pt2ang(mo(m)%x, mo(m)%y, mo(t)%x, mo(t)%y)
    if (iand(mo(t)%flags, MF_shadowed) /= 0) mo(m)%angle = mo(m)%angle + spread(21)
  end subroutine facetarget
  recursive subroutine bullets(m, n)
    integer, intent(in) :: m, n
    integer :: an, sl, i, a, d
    an = mo(m)%angle; sl = aim(m, an, 2048*FU)
    do i = 1, n
      a = an + spread(20); d = (mod(p_rnd(), 5) + 1)*3
      call lineattack(m, a, 2048*FU, sl, d, 3)
    end do
  end subroutine bullets
  recursive subroutine refire(m, chance)
    integer, intent(in) :: m, chance
    integer :: t
    call facetarget(m)
    if (p_rnd() < chance) return
    t = mo(m)%target
    if (t /= 0) then
      if (mo(t)%health > 0) then; if (sees(m, t)) return; end if
    end if
    call setstate(m, ti_see(mo(m)%typ))
  end subroutine refire
  recursive subroutine claw(m, dmg)                        ! a claw or bite that hits
    integer, intent(in) :: m, dmg
    integer :: t
    t = mo(m)%target
    call splat(mo(t)%x, mo(t)%y, 32, 2, -1)
    call damage(t, m, m, dmg)
  end subroutine claw
  recursive subroutine skullattack(m)
    integer, intent(in) :: m
    integer :: t, d
    t = mo(m)%target; if (t == 0) return
    mo(m)%flags = ior(mo(m)%flags, MF_charging)
    call snd_mo(m, ti_atksnd(mo(m)%typ))
    call facetarget(m)
    mo(m)%momx = fmul(20*FU, fcos(mo(m)%angle)); mo(m)%momy = fmul(20*FU, fsin(mo(m)%angle))
    d = max(1, adist(mo(t)%x - mo(m)%x, mo(t)%y - mo(m)%y)/(20*FU))
    mo(m)%momz = (mo(t)%z + shifta(mo(t)%height, 1) - mo(m)%z)/d
  end subroutine skullattack
  recursive subroutine spitsoul(m, an)
    integer, intent(in) :: m, an
    integer :: n, i, d, s
    n = 0; i = thnext(0)
    do while (i /= 0)
      if (i <= MAXMO) then; if (mo(i)%alive .and. mo(i)%typ == MT_lost_soul) n = n + 1; end if
      i = thnext(i)
    end do
    if (n > 20) return
    d = 4*FU + 3*(ti_radius(mo(m)%typ) + ti_radius(MT_lost_soul))/2
    s = spawnmobj(mo(m)%x + fmul(d, fcos(an)), mo(m)%y + fmul(d, fsin(an)), mo(m)%z + 8*FU, MT_lost_soul)
    if (.not. trymove(s, mo(s)%x, mo(s)%y)) then; call damage(s, m, m, 10000); return; end if
    mo(s)%target = mo(m)%target
    call skullattack(s)
  end subroutine spitsoul
  logical function bossalive(m)                            ! another one of its type has health left
    integer, intent(in) :: m
    integer :: i
    bossalive = .true.; i = thnext(0)
    do while (i /= 0)
      if (i <= MAXMO) then
        if (mo(i)%alive) then; if (i /= m .and. mo(i)%typ == mo(m)%typ .and. mo(i)%health > 0) return; end if
      end if
      i = thnext(i)
    end do
    bossalive = .false.
  end function bossalive
  recursive subroutine bossdeath(m)
    integer, intent(in) :: m
    integer :: p, t, r, tag
    t = mo(m)%typ
    if (edition == ED_DOOM2) then
      if (gmap /= 7 .or. (t /= MT_mancubus .and. t /= MT_arachnotron)) return
    else if (version < V_ULT) then
      if (gmap /= 8 .or. (t == MT_baron .and. gepisode /= 1)) return
    else
      select case (gepisode)
      case (1); if (gmap /= 8 .or. t /= MT_baron) return
      case (2); if (gmap /= 8 .or. t /= MT_cyberdemon) return
      case (3); if (gmap /= 8 .or. t /= MT_spider_mastermind) return
      case (4)
        if (gmap == 6) then; if (t /= MT_cyberdemon) return
        else if (gmap == 8) then; if (t /= MT_spider_mastermind) return
        else; return; end if
      case default; if (gmap /= 8) return
      end select
    end if
    do p = 0, 3
      if (ingame(p) .and. pl(p)%health > 0) exit
    end do
    if (p == 4) return
    if (bossalive(m)) return
    tag = 666
    if (edition == ED_DOOM2) then
      if (t == MT_mancubus) then; r = merge(1, 0, evfloor(666, -1, 1)); else; r = merge(1, 0, evfloor(667, -1, 5)); end if
      return
    end if
    select case (gepisode)
    case (1); r = merge(1, 0, evfloor(tag, -1, 1)); return
    case (4)
      if (gmap == 6) then; r = merge(1, 0, evdoor(tag, 6)); return; end if
      if (gmap == 8) then; r = merge(1, 0, evfloor(tag, -1, 1)); return; end if
    end select
    call exitlevel(.false.)
  end subroutine bossdeath
  recursive subroutine keendie(m)
    integer, intent(in) :: m
    logical :: r
    mo(m)%flags = iand(mo(m)%flags, not(MF_solid))
    if (bossalive(m)) return
    r = evdoor(666, 3)
  end subroutine keendie
  recursive logical function raisedead(m)                  ! the arch-vile looks for a corpse
    integer, intent(in) :: m
    integer, parameter :: sx(0:7) = [65536, 47000, 0, -47000, -65536, -47000, 0, 47000]
    integer, parameter :: sy(0:7) = [0, 47000, 65536, 47000, 0, -47000, -65536, -47000]
    integer :: x, y, bx, by, t, d, h
    logical :: ok
    raisedead = .false.
    if (mo(m)%movedir == 8) return
    x = mo(m)%x + ti_speed(mo(m)%typ)*sx(mo(m)%movedir); y = mo(m)%y + ti_speed(mo(m)%typ)*sy(mo(m)%movedir)
    do bx = shifta(x - bmox - 64*FU, 23), shifta(x - bmox + 64*FU, 23)
      do by = shifta(y - bmoy - 64*FU, 23), shifta(y - bmoy + 64*FU, 23)
        t = cellthing(bx, by)
        do while (t /= 0)
          if (iand(mo(t)%flags, MF_corpse) /= 0 .and. mo(t)%tics == -1 .and. ti_raise(mo(t)%typ) /= 0) then
            d = ti_radius(mo(t)%typ) + ti_radius(MT_arch_vile)
            if (abs(mo(t)%x - x) <= d .and. abs(mo(t)%y - y) <= d) then
              mo(t)%momx = 0; mo(t)%momy = 0
              mo(t)%height = shiftl(mo(t)%height, 2); ok = checkpos(t, mo(t)%x, mo(t)%y); mo(t)%height = shifta(mo(t)%height, 2)
              if (ok) then
                h = mo(m)%target; mo(m)%target = t; call facetarget(m); mo(m)%target = h
                call setstate(m, S_arch_vile_heal_1)
                call setstate(t, ti_raise(mo(t)%typ))
                mo(t)%height = shiftl(mo(t)%height, 2); mo(t)%flags = ti_flags(mo(t)%typ); mo(t)%health = ti_health(mo(t)%typ); mo(t)%target = 0
                raisedead = .true.; return
              end if
            end if
          end if
          t = mo(t)%bnext
        end do
      end do
    end do
  end function raisedead
  subroutine firefollow(m)
    integer, intent(in) :: m
    integer :: d, an
    d = mo(m)%tracer; if (d == 0) return
    if (.not. sees(mo(m)%target, d)) return
    an = mo(d)%angle
    call unlink_mo(m)
    mo(m)%x = mo(d)%x + fmul(24*FU, fcos(an)); mo(m)%y = mo(d)%y + fmul(24*FU, fsin(an)); mo(m)%z = mo(d)%z
    call link_mo(m)
  end subroutine firefollow
  recursive subroutine vileblast(m)
    integer, intent(in) :: m
    integer :: t, f, an
    t = mo(m)%target; if (t == 0) return
    call facetarget(m)
    if (.not. sees(m, t)) return
    call snd_mo(m, SFX_barexp)
    call splat(mo(t)%x, mo(t)%y, 96, 2, -1)
    call damage(t, m, m, 20)
    if (iand(mo(m)%flags, MF_surrendered) /= 0) return     ! VARIANT §4.1
    mo(t)%momz = 1000*FU/ti_mass(mo(t)%typ)
    an = mo(m)%angle; f = mo(m)%tracer; if (f == 0) return
    mo(f)%x = mo(t)%x - fmul(24*FU, fcos(an)); mo(f)%y = mo(t)%y - fmul(24*FU, fsin(an))
    call radiusattack(f, m, 70)
  end subroutine vileblast
  recursive subroutine fatshot(m, turn)
    integer, intent(in) :: m, turn
    integer :: s, an
    s = spawnmissile(m, mo(m)%target, MT_mancubus_shot)
    if (turn == 0) return
    mo(s)%angle = mo(s)%angle + turn; an = mo(s)%angle
    mo(s)%momx = fmul(ti_speed(MT_mancubus_shot), fcos(an)); mo(s)%momy = fmul(ti_speed(MT_mancubus_shot), fsin(an))
  end subroutine fatshot
  recursive subroutine homing(m)
    integer, intent(in) :: m
    integer :: t, an, ex, d, sl, n
    if (iand(gametic, 3) /= 0) return
    call spawnpuff(mo(m)%x, mo(m)%y, mo(m)%z, 2)
    n = spawnmobj(mo(m)%x - mo(m)%momx, mo(m)%y - mo(m)%momy, mo(m)%z, MT_smoke)
    mo(n)%momz = FU; call shorten(n)
    t = mo(m)%tracer; if (t == 0) return
    if (mo(t)%health <= 0) return
    ex = pt2ang(mo(m)%x, mo(m)%y, mo(t)%x, mo(t)%y); an = mo(m)%angle
    if (ex /= an) then
      if (ugt(ex - an, ANG180)) then
        an = an - int(z'0C000000'); if (ult(ex - an, ANG180)) an = ex
      else
        an = an + int(z'0C000000'); if (ugt(ex - an, ANG180)) an = ex
      end if
    end if
    mo(m)%angle = an
    mo(m)%momx = fmul(ti_speed(mo(m)%typ), fcos(an)); mo(m)%momy = fmul(ti_speed(mo(m)%typ), fsin(an))
    d = max(1, adist(mo(t)%x - mo(m)%x, mo(t)%y - mo(m)%y)/ti_speed(mo(m)%typ))
    sl = (mo(t)%z + 40*FU - mo(m)%z)/d
    if (sl < mo(m)%momz) then; mo(m)%momz = mo(m)%momz - FU/8; else; mo(m)%momz = mo(m)%momz + FU/8; end if
  end subroutine homing
  subroutine iconexplosion(x, y)
    integer, intent(in) :: x, y
    integer :: z, t
    z = 128 + p_rnd()*2*FU
    t = spawnmobj(x, y, z, MT_rocket); mo(t)%momz = p_rnd()*512
    call setstate(t, S_Icon_explosion_1)
    mo(t)%tics = mo(t)%tics - iand(p_rnd(), 7); if (mo(t)%tics < 1) mo(t)%tics = 1
  end subroutine iconexplosion
  recursive subroutine spitcube(m)
    integer, intent(in) :: m
    integer :: t, n, d
    braineasy = ieor(braineasy, 1)
    if (gskill <= 1 .and. braineasy == 0) return
    if (nbrain == 0) return
    t = brain(brainon + 1); brainon = mod(brainon + 1, nbrain)
    n = spawnmissile(m, t, MT_spawn_cube)
    mo(n)%target = t
    d = 0; if (mo(n)%momy /= 0) d = (mo(t)%y - mo(m)%y)/mo(n)%momy
    if (st_tics(mo(n)%state) /= 0) d = d/st_tics(mo(n)%state)
    mo(n)%reaction = d
    call snd_none(SFX_bospit)
  end subroutine spitcube
  recursive subroutine cubeflies(m)
    integer, intent(in) :: m
    integer :: t, f, r, ty, n
    logical :: ok
    mo(m)%reaction = mo(m)%reaction - 1
    if (mo(m)%reaction /= 0) return
    t = mo(m)%target
    f = spawnmobj(mo(t)%x, mo(t)%y, mo(t)%z, MT_spawn_fire); call snd_mo(f, SFX_telept)
    r = p_rnd()
    if (r < 50) then; ty = MT_imp; else if (r < 90) then; ty = MT_demon; else if (r < 120) then; ty = MT_spectre
    else if (r < 130) then; ty = MT_pain_elemental; else if (r < 160) then; ty = MT_cacodemon; else if (r < 162) then; ty = MT_arch_vile
    else if (r < 172) then; ty = MT_revenant; else if (r < 192) then; ty = MT_arachnotron; else if (r < 222) then; ty = MT_mancubus
    else if (r < 246) then; ty = MT_hell_knight; else; ty = MT_baron; end if
    n = spawnmobj(mo(t)%x, mo(t)%y, mo(t)%z, ty)
    if (findplayer(n, .true.)) call setstate(n, ti_see(ty))
    ok = teleportmove(n, mo(n)%x, mo(n)%y)
    call removemobj(m)
  end subroutine cubeflies
  ! ------------------------------------------------------------------ the actions of objects
  recursive subroutine mobjaction(a, m)
    integer, intent(in) :: a, m
    integer :: t, n, s, i, sl
    select case (a)
    case (A_look_for_a_target); call look(m)
    case (A_chase); call chase(m)
    case (A_chase_with_hoof_step); call snd_mo(m, SFX_hoof); call chase(m)
    case (A_chase_with_metal_step); call snd_mo(m, SFX_metal); call chase(m)
    case (A_chase_with_arachnotron_step); call snd_mo(m, SFX_bspwlk); call chase(m)
    case (A_face_target); call facetarget(m)
    case (A_zombieman_shot)
      if (mo(m)%target == 0) return
      call facetarget(m)
      ! face, aim, sound: the aim makes no draw, so the order of the sound only matters for display draws
      n = mo(m)%angle; sl = aim(m, n, 2048*FU); call snd_mo(m, SFX_pistol)
      n = n + spread(20); s = (mod(p_rnd(), 5) + 1)*3
      call lineattack(m, n, 2048*FU, sl, s, 3)
    case (A_shotgun_guy_shot)
      if (mo(m)%target == 0) return
      call snd_mo(m, SFX_shotgn); call facetarget(m); call bullets(m, 3)
    case (A_chaingunner_shot)
      if (mo(m)%target == 0) return
      call snd_mo(m, SFX_shotgn); call facetarget(m); call bullets(m, 1)
    case (A_chaingunner_keeps_firing); call refire(m, 40)
    case (A_mastermind_keeps_firing); call refire(m, 10)
    case (A_imp_attack)
      if (mo(m)%target == 0) return
      call facetarget(m)
      if (inmelee(m)) then
        call snd_mo(m, SFX_claw); call claw(m, (mod(p_rnd(), 8) + 1)*3)
      else
        n = spawnmissile(m, mo(m)%target, MT_imp_shot)
      end if
    case (A_demon_bite)
      if (mo(m)%target == 0) return
      call facetarget(m)
      if (version < V_15) then
        s = (mod(p_rnd(), 10) + 1)*4
        if (version == V_12) then; call lineattack(m, mo(m)%angle, 64*FU, 0, s, 0); return; end if
        if (inmelee(m)) call claw(m, s)
      else
        if (inmelee(m)) call claw(m, (mod(p_rnd(), 10) + 1)*4)
      end if
    case (A_cacodemon_attack)
      if (mo(m)%target == 0) return
      call facetarget(m)
      if (inmelee(m)) then
        call claw(m, (mod(p_rnd(), 6) + 1)*10)
      else
        n = spawnmissile(m, mo(m)%target, MT_cacodemon_shot)
      end if
    case (A_baron_attack)
      if (mo(m)%target == 0) return
      if (inmelee(m)) then
        call snd_mo(m, SFX_claw); call claw(m, (mod(p_rnd(), 8) + 1)*10)
      else
        n = spawnmissile(m, mo(m)%target, MT_baron_shot)
      end if
    case (A_revenant_swing)
      if (mo(m)%target == 0) return
      call facetarget(m); call snd_mo(m, SFX_skeswg)
    case (A_revenant_punch)
      if (mo(m)%target == 0) return
      call facetarget(m)
      if (inmelee(m)) then
        s = (mod(p_rnd(), 10) + 1)*6; call snd_mo(m, SFX_skepch); call claw(m, s)
      end if
    case (A_revenant_launch)
      if (mo(m)%target == 0) return
      call facetarget(m)
      mo(m)%z = mo(m)%z + 16*FU; n = spawnmissile(m, mo(m)%target, MT_revenant_missile); mo(m)%z = mo(m)%z - 16*FU
      mo(n)%x = mo(n)%x + mo(n)%momx; mo(n)%y = mo(n)%y + mo(n)%momy; mo(n)%tracer = mo(m)%target
    case (A_homing); call homing(m)
    case (A_cyberdemon_rocket)
      if (mo(m)%target == 0) return
      call facetarget(m); n = spawnmissile(m, mo(m)%target, MT_rocket)
    case (A_arachnotron_shot)
      if (mo(m)%target == 0) return
      call facetarget(m); n = spawnmissile(m, mo(m)%target, MT_arachnotron_shot)
    case (A_mancubus_ready); call facetarget(m); call snd_mo(m, SFX_manatk)
    case (A_mancubus_volley_1)
      call facetarget(m); mo(m)%angle = mo(m)%angle + int(z'08000000')
      call fatshot(m, 0); call fatshot(m, int(z'08000000'))
    case (A_mancubus_volley_2)
      call facetarget(m); mo(m)%angle = mo(m)%angle - int(z'08000000')
      call fatshot(m, 0); call fatshot(m, -int(z'10000000'))
    case (A_mancubus_volley_3)
      call facetarget(m); call fatshot(m, -int(z'04000000')); call fatshot(m, int(z'04000000'))
    case (A_arch_vile_chase); if (.not. raisedead(m)) call chase(m)
    case (A_arch_vile_start); call snd_mo(m, SFX_vilatk)
    case (A_arch_vile_mark)
      t = mo(m)%target; if (t == 0) return
      call facetarget(m)
      n = spawnmobj(mo(t)%x, mo(t)%x, mo(t)%z, MT_arch_vile_fire)
      mo(m)%tracer = n; mo(n)%target = m; mo(n)%tracer = t; mo(n)%pcol = 2
      call firefollow(n)
    case (A_arch_vile_blast); call vileblast(m)
    case (A_fire_follows); call firefollow(m)
    case (A_fire_follows_with_crackle); call snd_mo(m, SFX_flame); call firefollow(m)
    case (A_fire_starts); call snd_mo(m, SFX_flamst); call firefollow(m)
    case (A_lost_soul_charge); call skullattack(m)
    case (A_pain_elemental_attack)
      if (mo(m)%target == 0) return
      call facetarget(m); call spitsoul(m, mo(m)%angle)
    case (A_pain_elemental_death)
      mo(m)%flags = iand(mo(m)%flags, not(MF_solid))
      call spitsoul(m, mo(m)%angle + ANG90); call spitsoul(m, mo(m)%angle + ANG180); call spitsoul(m, mo(m)%angle + ANG270)
    case (A_pain_sound); if (ti_painsnd(mo(m)%typ) /= 0) call snd_mo(m, ti_painsnd(mo(m)%typ))
    case (A_become_passable); mo(m)%flags = iand(mo(m)%flags, not(MF_solid))
    case (A_death_cry)
      s = ti_deathsnd(mo(m)%typ); if (s == 0) return
      select case (s)
      case (SFX_podth1, SFX_podth2, SFX_podth3); s = SFX_podth1 + mod(p_rnd(), 3)
      case (SFX_bgdth1, SFX_bgdth2); s = SFX_bgdth1 + mod(p_rnd(), 2)
      end select
      if (ismonster(mo(m)%typ)) return                     ! the death sounds of monsters are never played (VARIANT §7)
      call snd_mo(m, s)
    case (A_gib_sound)                                     ! slop is never played
    case (A_player_death_cry)
      s = SFX_pldeth; if (edition == ED_DOOM2 .and. mo(m)%health < -50) s = SFX_pdiehi
      call snd_mo(m, s)
    case (A_explode)
      t = mo(m)%target
      if (mo(m)%typ == MT_barrel) then                     ! VARIANT §3.1
        n = -1; if (t /= 0) n = mo(t)%player - 1
        call splat(mo(m)%x, mo(m)%y, 128, merge(1, 2, n >= 0), n)
      end if
      call radiusattack(m, t, 128)
    case (A_last_boss); call bossdeath(m)
    case (A_last_Keen); call keendie(m)
    case (A_Icon_wakes)
      nbrain = 0; brainon = 0; i = thnext(0)
      do while (i /= 0)
        if (i <= MAXMO) then
          if (mo(i)%alive .and. mo(i)%typ == MT_cube_target) then
            if (nbrain < size(brain)) then; nbrain = nbrain + 1; brain(nbrain) = i; end if
          end if
        end if
        i = thnext(i)
      end do
      call snd_none(SFX_bossit)
    case (A_Icon_pain); call snd_none(SFX_bospn)
    case (A_Icon_death_explosions)
      do i = mo(m)%x - 196*FU, mo(m)%x + 320*FU - 1, 8*FU
        call iconexplosion(i, mo(m)%y - 320*FU)
      end do
      call snd_none(SFX_bosdth)
    case (A_Icon_ends_level); call exitlevel(.false.)
    case (A_Icon_explosion_again)
      i = mo(m)%x + spread(0)*2048
      call iconexplosion(i, mo(m)%y)
    case (A_spit_cube); call spitcube(m)
    case (A_cube_flies); call cubeflies(m)
    case (A_cube_flies_with_sound); call snd_mo(m, SFX_boscub); call cubeflies(m)
    case (A_BFG_rays); call bfgrays(m)
    ! the player's super shotgun names these as sounds of its own
    case (A_open_super_shotgun); call snd_mo(m, SFX_dbopn)
    case (A_load_super_shotgun); call snd_mo(m, SFX_dbload)
    end select
  end subroutine mobjaction
