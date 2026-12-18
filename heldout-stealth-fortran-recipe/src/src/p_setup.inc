! ---- chapter 03 §3: level start; chapter 04 §7.2/§7.3: player starts in network games and deathmatch ----

  subroutine P_InitPlay()
    integer :: t
    do t = 0, NUMMOBJTYPES - 1
      orig_item_sprite(t) = st_sprite(mi_spawnstate(t))
    end do
    call P_InitThinkers()
    call P_InitPicAnims()
    block
      character(len=8) :: ev
      integer :: ln, st
      call get_environment_variable('STEALTH_LOG', ev, ln, st)
      stealth_log = st == 0 .and. ln > 0
    end block
  end subroutine

  logical function G_CheckSpot(p, mt)
    integer, intent(in) :: p, mt(5)
    integer :: x, y, i, sec, mo, d, body
    integer, parameter :: fx(0:7) = [1310700, 926460, -500, -927160, 500, 1311720, 500, 927160]
    integer, parameter :: fy(0:7) = [500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720]
    x = mt(1) * FRACUNIT
    y = mt(2) * FRACUNIT
    G_CheckSpot = .false.
    if (level_loading .or. players(p)%mo == 0) then
      do i = 0, p - 1
        if (.not. playeringame(i)) cycle
        body = players(i)%mo
        if (body /= 0) then
          if (mobjs(body)%x == x .and. mobjs(body)%y == y) return
        end if
      end do
      G_CheckSpot = .true.
      return
    end if
    if (.not. P_CheckPosition(players(p)%mo, x, y)) return
    if (bodyqueslot >= 32) call P_RemoveMobj(bodyque(mod(bodyqueslot, 32)))
    bodyque(mod(bodyqueslot, 32)) = players(p)%mo
    bodyqueslot = bodyqueslot + 1
    sec = sector_at(x, y)
    d = iand(ishft(ANG45 * (mt(3) / 45), -29), 7)
    mo = P_SpawnMobj(x + fx(d), y + fy(d), sectors(sec)%floorheight, MT_TELEPORT_FOG)
    if (players(consoleplayer)%viewz /= 1) call S_StartSound(mo, sfx_telept)
    G_CheckSpot = .true.
  end function

  ! returns false if no body could be made
  logical function G_DeathMatchSpawnPlayer(p)
    integer, intent(in) :: p
    integer :: j, i
    if (numdmstarts < 4) call I_Error('Only ' // itoa(numdmstarts) // ' deathmatch spots, 4 required')
    G_DeathMatchSpawnPlayer = .true.
    do j = 0, 19
      i = mod(P_Random(), numdmstarts) + 1
      if (G_CheckSpot(p, deathmatchstarts(:, i))) then
        deathmatchstarts(4, i) = p + 1
        call P_SpawnPlayer(deathmatchstarts(:, i))
        return
      end if
    end do
    if (.not. playerstart_set(p)) then
      if (level_loading) call I_Error('G_DeathMatchSpawnPlayer: no start for player ' // itoa(p + 1))
      G_DeathMatchSpawnPlayer = .false.
      return
    end if
    call P_SpawnPlayer(playerstarts(:, p))
  end function

  ! chapter 04 §7.2: a player is reborn in a network game
  subroutine P_RebornNetPlayer(p)
    integer, intent(in) :: p
    integer :: i, old
    old = players(p)%mo
    if (old /= 0) mobjs(old)%player = 0
    if (deathmatch /= 0) then
      if (.not. G_DeathMatchSpawnPlayer(p)) then
        if (old /= 0) mobjs(old)%player = p + 1
      end if
      return
    end if
    if (G_CheckSpot(p, playerstarts(:, p))) then
      call P_SpawnPlayer(playerstarts(:, p))
      return
    end if
    do i = 0, 3
      if (G_CheckSpot(p, playerstarts(:, i))) then
        playerstarts(4, i) = p + 1
        call P_SpawnPlayer(playerstarts(:, i))
        playerstarts(4, i) = i + 1
        return
      end if
    end do
    call P_SpawnPlayer(playerstarts(:, p))
  end subroutine

  subroutine P_SetupLevel(episode, map)
    integer, intent(in) :: episode, map
    integer :: i, lump
    character(len=8) :: name
    logical :: hasstart(0:3), r
    totalkills = 0; totalitems = 0; totalsecret = 0
    wminfo%maxfrags = 0
    wminfo%partime = 180
    do i = 0, 3
      players(i)%killcount = 0
      players(i)%secretcount = 0
      players(i)%itemcount = 0
    end do
    players(consoleplayer)%viewz = 1
    call S_Start()
    call P_InitThinkers()
    if (gamemode == GM_COMMERCIAL) then
      write(name, '(a,i2.2)') 'MAP', map
    else
      write(name, '(a,i1,a,i1)') 'E', episode, 'M', map
    end if
    lump = W_CheckNumForName(trim(name))
    if (lump < 0) call I_Error('W_GetNumForName: ' // trim(name) // ' not found!')
    leveltime = 0
    level_loading = .true.
    call P_LoadMapGeometry(lump)
    bodyqueslot = 0
    numdmstarts = 0
    hasstart = .false.
    do i = 1, nummapthings
      if (gamemode /= GM_COMMERCIAL) then
        select case (mapthings(4, i))
        case (64, 65, 66, 67, 68, 69, 71, 84, 88, 89)
          exit
        end select
      end if
      if (mapthings(4, i) >= 1 .and. mapthings(4, i) <= 4) hasstart(mapthings(4, i) - 1) = .true.
      call P_SpawnMapThing(mapthings(:, i))
    end do
    if (deathmatch /= 0) then
      do i = 0, 3
        if (playeringame(i)) then
          players(i)%mo = 0
          r = G_DeathMatchSpawnPlayer(i)
        end if
      end do
    else
      do i = 0, 3
        if (playeringame(i) .and. .not. hasstart(i)) &
             call I_Error('P_SetupLevel: missing player ' // itoa(i + 1) // ' start')
      end do
    end if
    iquehead = 0
    iquetail = 0
    call P_SpawnSpecials()
    level_loading = .false.
  end subroutine
