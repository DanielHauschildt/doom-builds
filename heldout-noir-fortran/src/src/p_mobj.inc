  ! ===================================================== objects (chapter 04)

  function new_thinker() result(m)
    type(mobj), pointer :: m
    type(objblock), allocatable :: t(:)
    type(mobj) :: blank
    integer :: b
    b = numobjs / blocksize
    if (.not. allocated(objblocks)) allocate (objblocks(0:63))
    if (b > ubound(objblocks, 1)) then
      allocate (t(0:2*b))
      t(0:b-1) = objblocks(0:b-1)
      call move_alloc(t, objblocks)
    end if
    if (b >= numobjblocks) then
      allocate (objblocks(b)%a(0:blocksize-1))
      numobjblocks = b + 1
    end if
    m => objblocks(b)%a(mod(numobjs, blocksize))
    numobjs = numobjs + 1
    m = blank
    m%prev => thinkhead%prev
    m%next => thinkhead
    thinkhead%prev%next => m
    thinkhead%prev => m
  end function

  subroutine init_thinkers()
    thinkhead%prev => thinkhead
    thinkhead%next => thinkhead
    numobjs = 0
  end subroutine

  recursive subroutine run_thinkers()
    type(mobj), pointer :: t, n
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%removed) then
        n => t%next
        t%next%prev => t%prev
        t%prev%next => t%next
      else
        if (t%kind == k_mobj) then
          call mobj_thinker(t)
        else if (.not. t%paused) then
          call mover_thinker(t)
        end if
        n => t%next
      end if
      t => n
    end do
  end subroutine

  ! False if the object was removed
  recursive logical function set_mobj_state(mo, st0) result(ok)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: st0
    integer :: st, guard
    st = st0
    guard = 0
    do
      if (st == 0) then
        mo%state = 0
        call remove_mobj(mo)
        ok = .false.
        return
      end if
      mo%state = st
      mo%tics = st_tics(st)
      mo%sprite = st_sprite(st)
      mo%frame = st_frame(st)
      if (st_action(st) /= 0) call mobj_action(mo, st_action(st))
      st = st_next(st)
      if (mo%tics /= 0) exit
      guard = guard + 1
      if (guard > 1000000) call fatal('endless chain of states without duration')
    end do
    ok = .true.
  end function

  recursive subroutine set_state(mo, st)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: st
    logical :: dummy
    dummy = set_mobj_state(mo, st)
  end subroutine

  recursive subroutine explode_missile(mo)
    type(mobj), pointer, intent(in) :: mo
    mo%momx = 0; mo%momy = 0; mo%momz = 0
    call set_state(mo, mi_deathstate(mo%typ))
    mo%tics = max(1, mo%tics - iand(p_random(), 3))
    mo%flags = iand(mo%flags, not(mf_missile))
    if (mi_deathsound(mo%typ) /= 0) call s_start_mobj(mo, mi_deathsound(mo%typ))
  end subroutine

  recursive subroutine xy_movement(mo)
    type(mobj), pointer, intent(in) :: mo
    integer :: p, xmove, ymove, ptryx, ptryy
    logical :: sky
    if (mo%momx == 0 .and. mo%momy == 0) then
      if (iand(mo%flags, mf_charging) /= 0) then
        mo%flags = iand(mo%flags, not(mf_charging))
        mo%momx = 0; mo%momy = 0; mo%momz = 0
        call set_state(mo, mi_spawnstate(mo%typ))
      end if
      return
    end if
    p = mo%player
    mo%momx = max(-maxmove, min(maxmove, mo%momx))
    mo%momy = max(-maxmove, min(maxmove, mo%momy))
    xmove = mo%momx
    ymove = mo%momy
    do
      if (xmove > maxmove/2 .or. ymove > maxmove/2) then
        ptryx = mo%x + xmove/2
        ptryy = mo%y + ymove/2
        xmove = shifta(xmove, 1)
        ymove = shifta(ymove, 1)
      else
        ptryx = mo%x + xmove
        ptryy = mo%y + ymove
        xmove = 0; ymove = 0
      end if
      if (.not. try_move(mo, ptryx, ptryy)) then
        if (mo%player >= 0) then
          call slide_move(mo)
        else if (iand(mo%flags, mf_missile) /= 0) then
          sky = .false.
          if (ceilingline >= 0) then
            if (lines(ceilingline)%back >= 0) sky = sectors(lines(ceilingline)%back)%ceilpic == skyflatnum
          end if
          if (sky) then
            call remove_mobj(mo)
            return
          end if
          call explode_missile(mo)
        else
          mo%momx = 0; mo%momy = 0
        end if
      end if
      if (xmove == 0 .and. ymove == 0) exit
    end do
    ! slowing down
    if (p >= 0) then
      if (iand(players(p)%cheats, cf_nomomentum) /= 0) then
        mo%momx = 0; mo%momy = 0
        return
      end if
    end if
    if (iand(mo%flags, ior(mf_missile, mf_charging)) /= 0) return
    if (mo%z > mo%floorz) return
    if (iand(mo%flags, mf_corpse) /= 0) then
      if (mo%momx > fracunit/4 .or. mo%momx < -fracunit/4 .or. mo%momy > fracunit/4 .or. mo%momy < -fracunit/4) then
        if (mo%floorz /= sectors(mo%sec)%floorh) return
      end if
    end if
    if (mo%momx > -4096 .and. mo%momx < 4096 .and. mo%momy > -4096 .and. mo%momy < 4096) then
      if (p < 0) then
        mo%momx = 0; mo%momy = 0
        return
      else if (players(p)%cmd%forward == 0 .and. players(p)%cmd%side == 0) then
        if (players(p)%mo%state >= s_play_run1 .and. players(p)%mo%state < s_play_run1 + 4) &
          call set_state(players(p)%mo, s_play)
        mo%momx = 0; mo%momy = 0
        return
      end if
    end if
    mo%momx = fmul(mo%momx, int(z'E800'))
    mo%momy = fmul(mo%momy, int(z'E800'))
  end subroutine

  recursive subroutine z_movement(mo)
    type(mobj), pointer, intent(in) :: mo
    integer :: dist, delta, p
    logical :: bounce
    p = mo%player
    if (p >= 0 .and. mo%z < mo%floorz) then
      players(p)%viewheight = players(p)%viewheight - (mo%floorz - mo%z)
      players(p)%deltaviewheight = shifta(viewheight0 - players(p)%viewheight, 3)
    end if
    mo%z = mo%z + mo%momz
    if (iand(mo%flags, mf_floats) /= 0 .and. associated(mo%target)) then
      if (iand(mo%flags, ior(mf_charging, mf_adjusting_height)) == 0) then
        dist = approx_distance(mo%x - mo%target%x, mo%y - mo%target%y)
        delta = mo%target%z + shifta(mo%height, 1) - mo%z
        if (delta < 0 .and. dist < -(delta*3)) then
          mo%z = mo%z - 4*fracunit
        else if (delta > 0 .and. dist < delta*3) then
          mo%z = mo%z + 4*fracunit
        end if
      end if
    end if
    if (mo%z <= mo%floorz) then
      bounce = version >= v_ultimate
      if (bounce .and. iand(mo%flags, mf_charging) /= 0) mo%momz = -mo%momz
      if (mo%momz < 0) then
        if (p >= 0 .and. mo%momz < -gravity*8) then
          players(p)%deltaviewheight = shifta(mo%momz, 3)
          call s_start_mobj(mo, sfx_oof)
        end if
        mo%momz = 0
      end if
      mo%z = mo%floorz
      if (.not. bounce .and. iand(mo%flags, mf_charging) /= 0) mo%momz = -mo%momz
      if (iand(mo%flags, mf_missile) /= 0 .and. iand(mo%flags, mf_no_clipping) == 0) then
        call explode_missile(mo)
        return
      end if
    else if (iand(mo%flags, mf_no_gravity) == 0) then
      if (mo%momz == 0) then
        mo%momz = -gravity*2
      else
        mo%momz = mo%momz - gravity
      end if
    end if
    if (mo%z + mo%height > mo%ceilingz) then
      if (mo%momz > 0) mo%momz = 0
      mo%z = mo%ceilingz - mo%height
      if (iand(mo%flags, mf_charging) /= 0) mo%momz = -mo%momz
      if (iand(mo%flags, mf_missile) /= 0 .and. iand(mo%flags, mf_no_clipping) == 0) call explode_missile(mo)
    end if
  end subroutine

  ! Place and angle of a map entry
  pure integer function entry_angle(a)
    integer, intent(in) :: a
    entry_angle = (a / 45) * ang45
  end function

  recursive subroutine nightmare_respawn(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: f
    integer :: x, y, z, s
    x = shiftl(mo%spx, 16)
    y = shiftl(mo%spy, 16)
    if (.not. check_position(mo, x, y)) return
    f => spawn_mobj(mo%x, mo%y, sectors(mo%sec)%floorh, mt_teleport_fog)
    call s_start_mobj(f, sfx_telept)
    s = subs(point_in_subsector(x, y))%sector
    f => spawn_mobj(x, y, sectors(s)%floorh, mt_teleport_fog)
    call s_start_mobj(f, sfx_telept)
    z = merge(onceilingz, onfloorz, iand(mi_flags(mo%typ), mf_hangs_from_ceiling) /= 0)
    f => spawn_mobj(x, y, z, mo%typ)
    f%spx = mo%spx; f%spy = mo%spy; f%spang = mo%spang; f%sptype = mo%sptype; f%spopt = mo%spopt
    f%angle = entry_angle(mo%spang)
    if (iand(mo%spopt, 8) /= 0) f%flags = ior(f%flags, mf_ambush)
    f%reactiontime = 18
    call remove_mobj(mo)
  end subroutine

  recursive subroutine mobj_thinker(mo)
    type(mobj), pointer, intent(in) :: mo
    if (mo%momx /= 0 .or. mo%momy /= 0 .or. iand(mo%flags, mf_charging) /= 0) then
      call xy_movement(mo)
      if (mo%removed) return
    end if
    if (mo%z /= mo%floorz .or. mo%momz /= 0) then
      call z_movement(mo)
      if (mo%removed) return
    end if
    if (mo%tics /= -1) then
      mo%tics = mo%tics - 1
      if (mo%tics == 0) call set_state(mo, st_next(mo%state))
    else
      if (iand(mo%flags, mf_counts_as_kill) == 0) return
      if (.not. respawnmonsters) return
      mo%movecount = mo%movecount + 1
      if (mo%movecount < 12*35) return
      if (iand(leveltime, 31) /= 0) return
      if (p_random() > 4) return
      call nightmare_respawn(mo)
    end if
  end subroutine

  function spawn_mobj(x, y, z, typ) result(mo)
    integer, intent(in) :: x, y, z, typ
    type(mobj), pointer :: mo
    integer :: st
    mo => new_thinker()
    mo%typ = typ
    mo%x = x; mo%y = y
    mo%radius = mi_radius(typ)
    mo%height = mi_height(typ)
    mo%flags = mi_flags(typ)
    mo%health = mi_spawnhealth(typ)
    if (gameskill /= 4) mo%reactiontime = mi_reactiontime(typ)
    mo%lastlook = mod(p_random(), 4)
    st = mi_spawnstate(typ)
    mo%state = st
    mo%tics = st_tics(st)
    mo%sprite = st_sprite(st)
    mo%frame = st_frame(st)
    call set_thing_position(mo)
    mo%floorz = sectors(mo%sec)%floorh
    mo%ceilingz = sectors(mo%sec)%ceilh
    if (z == onfloorz) then
      mo%z = mo%floorz
    else if (z == onceilingz) then
      mo%z = mo%ceilingz - mi_height(typ)
    else
      mo%z = z
    end if
  end function

  recursive subroutine remove_mobj(mo)
    type(mobj), pointer, intent(in) :: mo
    if (iand(mo%flags, mf_pickup) /= 0 .and. iand(mo%flags, mf_dropped) == 0 .and. &
        mo%typ /= mt_invulnerability .and. mo%typ /= mt_partial_invisibility) then
      itemque(iquehead) = mapthing_t(mo%spx, mo%spy, mo%spang, mo%sptype, mo%spopt)
      itemtime(iquehead) = leveltime
      iquehead = iand(iquehead + 1, 127)
      if (iquehead == iquetail) iquetail = iand(iquetail + 1, 127)
    end if
    call unset_thing_position(mo)
    call s_stop_mobj(mo)
    mo%removed = .true.
  end subroutine

  subroutine respawn_specials()
    type(mobj), pointer :: mo
    type(mapthing_t) :: mt
    integer :: x, y, i, z
    if (deathmatch /= 2) return
    if (iquehead == iquetail) return
    if (leveltime - itemtime(iquetail) < 30*35) return
    mt = itemque(iquetail)
    x = shiftl(mt%x, 16); y = shiftl(mt%y, 16)
    mo => spawn_mobj(x, y, sectors(subs(point_in_subsector(x, y))%sector)%floorh, mt_item_fog)
    call s_start_mobj(mo, sfx_itmbk)
    i = type_of_thing(mt%typ)
    z = merge(onceilingz, onfloorz, iand(mi_flags(i), mf_hangs_from_ceiling) /= 0)
    mo => spawn_mobj(x, y, z, i)
    mo%spx = mt%x; mo%spy = mt%y; mo%spang = mt%ang; mo%sptype = mt%typ; mo%spopt = mt%opt
    mo%angle = entry_angle(mt%ang)
    iquetail = iand(iquetail + 1, 127)
  end subroutine

  integer function type_of_thing(n) result(i)
    integer, intent(in) :: n
    do i = 0, numtypes - 1
      if (mi_doomednum(i) == n) return
    end do
    call fatal('Unknown thing type ' // itoa(n))
  end function

  subroutine player_reborn(p)
    integer, intent(in) :: p
    type(player_t) :: blank
    integer :: fr(0:3), k, i, s
    fr = players(p)%frags
    k = players(p)%kills; i = players(p)%items; s = players(p)%secrets
    players(p) = blank
    players(p)%frags = fr
    players(p)%kills = k; players(p)%items = i; players(p)%secrets = s
    players(p)%usedown = .true.; players(p)%attackdown = .true.
    players(p)%life = 0
    players(p)%health = 100
    players(p)%ready = wp_pistol; players(p)%pending = wp_pistol
    players(p)%owned(wp_fist) = .true.; players(p)%owned(wp_pistol) = .true.
    players(p)%ammo(am_clip) = 50
    players(p)%maxammo = [200, 50, 300, 50]
  end subroutine

  subroutine spawn_player(p, mt)
    integer, intent(in) :: p
    type(mapthing_t), intent(in) :: mt
    type(mobj), pointer :: mo
    if (.not. playeringame(p)) return
    if (players(p)%life == 2) call player_reborn(p)
    mo => spawn_mobj(shiftl(mt%x, 16), shiftl(mt%y, 16), onfloorz, mt_player)
    mo%flags = ior(mo%flags, shiftl(p, 26))
    mo%angle = entry_angle(mt%ang)
    mo%player = p
    mo%health = players(p)%health
    players(p)%mo => mo
    players(p)%life = 0
    players(p)%refire = 0
    players(p)%hasmsg = .false.
    players(p)%damagecount = 0
    players(p)%bonuscount = 0
    players(p)%extralight = 0
    players(p)%fixedcolormap = 0
    players(p)%viewheight = viewheight0
    call setup_psprites(p)
    if (deathmatch /= 0) players(p)%cards = .true.
    if (p == consoleplayer .and. associated(on_player_spawned)) call on_player_spawned(p)
  end subroutine

  subroutine spawn_map_thing(mt)
    type(mapthing_t), intent(in) :: mt
    type(mobj), pointer :: mo
    integer :: bit, i, z
    if (mt%typ == 11) then
      if (numdmstarts < 10) then
        deathmatchstarts(numdmstarts) = mt
        numdmstarts = numdmstarts + 1
      end if
      return
    end if
    if (mt%typ <= 0) return
    if (mt%typ <= 4) then
      playerstarts(mt%typ - 1) = mt
      starthere(mt%typ - 1) = .true.
      startever(mt%typ - 1) = .true.
      if (deathmatch == 0) call spawn_player(mt%typ - 1, mt)
      return
    end if
    if (.not. netgame .and. iand(mt%opt, 16) /= 0) return
    if (gameskill < 0) then
      bit = shiftl(1, 30)
    else if (gameskill == 0) then
      bit = 1
    else if (gameskill == 4) then
      bit = 4
    else
      bit = shiftl(1, gameskill - 1)
    end if
    if (iand(mt%opt, bit) == 0) return
    i = type_of_thing(mt%typ)
    if (deathmatch /= 0 .and. iand(mi_flags(i), mf_not_in_deathmatch) /= 0) return
    if (nomonsters .and. (i == mt_lost_soul .or. iand(mi_flags(i), mf_counts_as_kill) /= 0)) return
    z = merge(onceilingz, onfloorz, iand(mi_flags(i), mf_hangs_from_ceiling) /= 0)
    mo => spawn_mobj(shiftl(mt%x, 16), shiftl(mt%y, 16), z, i)
    mo%spx = mt%x; mo%spy = mt%y; mo%spang = mt%ang; mo%sptype = mt%typ; mo%spopt = mt%opt
    if (mo%tics > 0) mo%tics = 1 + mod(p_random(), mo%tics)
    if (iand(mo%flags, mf_counts_as_kill) /= 0) totalkills = totalkills + 1
    if (iand(mo%flags, mf_counts_as_item) /= 0) totalitems = totalitems + 1
    mo%angle = entry_angle(mt%ang)
    if (iand(mt%opt, 8) /= 0) mo%flags = ior(mo%flags, mf_ambush)
  end subroutine

  subroutine spawn_puff(x, y, z)
    integer, intent(in) :: x, y, z
    type(mobj), pointer :: th
    integer :: zz
    zz = z + shiftl(p_subrandom(), 10)
    th => spawn_mobj(x, y, zz, mt_bullet_puff)
    th%momz = fracunit
    th%tics = max(1, th%tics - iand(p_random(), 3))
    if (attackrange == meleerange) call set_state(th, s_puff3)
  end subroutine

  subroutine spawn_blood(x, y, z, damage)
    integer, intent(in) :: x, y, z, damage
    type(mobj), pointer :: th
    integer :: zz
    zz = z + shiftl(p_subrandom(), 10)
    th => spawn_mobj(x, y, zz, mt_blood)
    th%momz = fracunit*2
    th%tics = max(1, th%tics - iand(p_random(), 3))
    if (damage <= 12 .and. damage >= 9) then
      call set_state(th, s_blood2)
    else if (damage < 9) then
      call set_state(th, s_blood3)
    end if
  end subroutine

  recursive subroutine check_missile_spawn(th)
    type(mobj), pointer, intent(in) :: th
    th%tics = max(1, th%tics - iand(p_random(), 3))
    th%x = th%x + shifta(th%momx, 1)
    th%y = th%y + shifta(th%momy, 1)
    th%z = th%z + shifta(th%momz, 1)
    if (.not. try_move(th, th%x, th%y)) call explode_missile(th)
  end subroutine

  recursive function spawn_missile(source, dest0, typ) result(th)
    type(mobj), pointer, intent(in) :: source, dest0
    integer, intent(in) :: typ
    type(mobj), pointer :: th, dest
    integer :: an, dist
    dest => dest0
    if (.not. associated(dest)) dest => nobody
    th => spawn_mobj(source%x, source%y, source%z + 4*8*fracunit, typ)
    if (mi_seesound(typ) /= 0) call s_start_mobj(th, mi_seesound(typ))
    th%target => source
    an = point_to_angle2(source%x, source%y, dest%x, dest%y)
    if (iand(dest%flags, mf_shadowed) /= 0) an = an + shiftl(p_subrandom(), 20)
    th%angle = an
    th%momx = fmul(mi_speed(typ), acos32(an))
    th%momy = fmul(mi_speed(typ), asin32(an))
    dist = approx_distance(dest%x - source%x, dest%y - source%y) / mi_speed(typ)
    if (dist < 1) dist = 1
    th%momz = (dest%z - source%z) / dist
    call check_missile_spawn(th)
  end function

  recursive subroutine spawn_player_missile(source, typ)
    type(mobj), pointer, intent(in) :: source
    integer, intent(in) :: typ
    type(mobj), pointer :: th
    integer :: an, slope
    an = source%angle
    slope = aim_line_attack(source, an, 16*64*fracunit)
    if (.not. associated(linetarget)) then
      an = an + shiftl(1, 26)
      slope = aim_line_attack(source, an, 16*64*fracunit)
      if (.not. associated(linetarget)) then
        an = an - shiftl(2, 26)
        slope = aim_line_attack(source, an, 16*64*fracunit)
      end if
      if (.not. associated(linetarget)) then
        an = source%angle
        slope = 0
      end if
    end if
    th => spawn_mobj(source%x, source%y, source%z + 4*8*fracunit, typ)
    if (mi_seesound(typ) /= 0) call s_start_mobj(th, mi_seesound(typ))
    th%target => source
    th%angle = an
    th%momx = fmul(mi_speed(typ), acos32(an))
    th%momy = fmul(mi_speed(typ), asin32(an))
    th%momz = fmul(mi_speed(typ), slope)
    call check_missile_spawn(th)
  end subroutine

  ! --------------------------------------------------- players at their starts (section 7)

  logical function check_spot(p, mt) result(ok)
    integer, intent(in) :: p
    type(mapthing_t), intent(in) :: mt
    type(mobj), pointer :: f
    integer, parameter :: fx(0:7) = [1310700, 926460, -500, -927160, 500, 1311720, 500, 927160]
    integer, parameter :: fy(0:7) = [500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720]
    integer :: x, y, i, a
    ok = .false.
    if (.not. associated(players(p)%mo)) then
      do i = 0, p - 1
        if (.not. playeringame(i)) cycle
        if (.not. associated(players(i)%mo)) cycle
        if (players(i)%mo%x == shiftl(mt%x, 16) .and. players(i)%mo%y == shiftl(mt%y, 16)) return
      end do
      ok = .true.
      return
    end if
    x = shiftl(mt%x, 16); y = shiftl(mt%y, 16)
    if (.not. check_position(players(p)%mo, x, y)) return
    if (bodyqueslot >= 32) call remove_mobj(bodyque(mod(bodyqueslot, 32))%p)
    bodyque(mod(bodyqueslot, 32))%p => players(p)%mo
    bodyqueslot = bodyqueslot + 1
    a = iand(entry_angle(mt%ang), not(int(z'1FFFFFFF')))
    a = shiftr(a, 29)
    f => spawn_mobj(x + fx(a), y + fy(a), sectors(subs(point_in_subsector(x, y))%sector)%floorh, mt_teleport_fog)
    if (players(consoleplayer)%viewz /= 1) call s_start_mobj(f, sfx_telept)
    ok = .true.
  end function

  subroutine deathmatch_spawn(p, loading)
    integer, intent(in) :: p
    logical, intent(in) :: loading
    integer :: i, j
    if (numdmstarts < 4) call fatal('Only ' // itoa(numdmstarts) // ' deathmatch spots, 4 required')
    do j = 1, 20
      i = mod(p_random(), numdmstarts)
      if (check_spot(p, deathmatchstarts(i))) then
        call spawn_player(p, deathmatchstarts(i))
        return
      end if
    end do
    if (startever(p)) then
      call spawn_player(p, playerstarts(p))
    else if (loading) then
      call fatal('no start for player ' // itoa(p+1))
    end if
  end subroutine

  subroutine reborn_in_net_game(p)
    integer, intent(in) :: p
    integer :: i
    if (associated(players(p)%mo)) players(p)%mo%player = -1
    if (deathmatch /= 0) then
      call deathmatch_spawn(p, .false.)
      return
    end if
    if (check_spot(p, playerstarts(p))) then
      call spawn_player(p, playerstarts(p))
      return
    end if
    do i = 0, 3
      if (check_spot(p, playerstarts(i))) then
        call spawn_player(p, playerstarts(i))
        return
      end if
    end do
    call spawn_player(p, playerstarts(p))
  end subroutine
