  ! ===== g_game: game flow, players, demos (chapters 01 and 12) =====
  subroutine G_Ticker()
    integer :: i, act
    type(player_t), pointer :: p
    integer, parameter :: plrname(0:3) = [str_HUSTR_PLRGREEN, str_HUSTR_PLRINDIGO, str_HUSTR_PLRBROWN, str_HUSTR_PLRRED]
    do i = 0, 3
      if (playeringame(i) .and. players(i)%playerstate == PST_REBORN) call G_DoReborn(i)
    end do
    do while (gameaction /= ga_nothing)
      act = gameaction
      select case (act)
      case (ga_loadlevel); call G_DoLoadLevel()
      case (ga_newgame); call G_DoNewGame()
      case (ga_loadgame); call G_DoLoadGame()
      case (ga_savegame); call G_DoSaveGame()
      case (ga_playdemo); call G_DoPlayDemo()
      case (ga_completed); call G_DoCompleted()
      case (ga_victory); call F_StartFinale()
      case (ga_worlddone); call G_DoWorldDone()
      case default; gameaction = ga_nothing
      end select
    end do
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      p => players(i)
      p%cmd = ticcmd_t()
      if (i == consoleplayer) p%cmd = netcmd
      if (demoplayback) then
        call G_ReadDemoTiccmd(p%cmd)
        if (demo_finished) return
      end if
      if (demorecording) call G_WriteDemoTiccmd(p%cmd)
      if (p%cmd%forwardmove > 50 .and. iand(gametic, 31) == 0 .and. iand(shifta(gametic, 5), 3) == i) &
        call set_message(consoleplayer, trim(strtab(plrname(i)))//' is turbo!')
    end do
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      p => players(i)
      if (iand(p%cmd%buttons, BT_SPECIAL) == 0) cycle
      select case (iand(p%cmd%buttons, 3))
      case (BTS_PAUSE); paused = .not. paused
      case (BTS_SAVEGAME)
        if (savedescription == ' ') savedescription = 'NET GAME'
        savegameslot = shifta(iand(p%cmd%buttons, 28), 2)
        gameaction = ga_savegame
      end select
    end do
    select case (gamestate)
    case (GS_LEVEL)
      call P_Ticker()
      call ST_Ticker()
      call AM_Ticker()
      call HU_Ticker()
    case (GS_INTERMISSION)
      call WI_Ticker()
      if (wi_finished) then
        wi_finished = .false.
        call G_WorldDone()
      end if
    case (GS_FINALE); call F_Ticker()
    case default; call D_PageTicker()
    end select
  end subroutine

  subroutine G_InitNew(skill0, episode0, map0)
    integer, intent(in) :: skill0, episode0, map0
    integer :: skill, episode, map, i
    skill = min(skill0, sk_nightmare); episode = episode0; map = map0
    paused = .false.
    if (gameversion >= exe_ultimate) then
      if (episode == 0) episode = 4
    else
      episode = max(1, min(3, episode))
    end if
    if (episode > 1 .and. gamemode == shareware) episode = 1
    if (map < 1) map = 1
    if (map > 9 .and. gamemode /= commercial) map = 9
    call M_ClearRandom()
    respawnmonsters = skill == sk_nightmare .or. respawnparm
    if (fastparm .or. (skill == sk_nightmare .and. gameskill /= sk_nightmare)) then
      do i = S_SARG_RUN1, S_SARG_PAIN2
        st_tics(i) = shifta(st_tics(i), 1)
      end do
      mi_speed(MT_BRUISERSHOT) = 20*FRACUNIT; mi_speed(MT_HEADSHOT) = 20*FRACUNIT; mi_speed(MT_TROOPSHOT) = 20*FRACUNIT
    else if (skill /= sk_nightmare .and. gameskill == sk_nightmare) then
      do i = S_SARG_RUN1, S_SARG_PAIN2
        st_tics(i) = shiftl(st_tics(i), 1)
      end do
      mi_speed(MT_BRUISERSHOT) = 15*FRACUNIT; mi_speed(MT_HEADSHOT) = 10*FRACUNIT; mi_speed(MT_TROOPSHOT) = 10*FRACUNIT
    end if
    players(:)%playerstate = PST_REBORN
    usergame = .true.; paused = .false.; demoplayback = .false.
    automapactive = .false.; viewactive = .true.
    gameepisode = episode; gamemap = map; gameskill = skill
    ! the sky is only chosen here, not on level changes (ch13 #11)
    if (gamemode == commercial) then
      if (gamemap < 12) then
        skytexture = R_TextureNumForName('SKY1')
      else if (gamemap < 21) then
        skytexture = R_TextureNumForName('SKY2')
      else
        skytexture = R_TextureNumForName('SKY3')
      end if
    else
      skytexture = R_TextureNumForName('SKY'//itoa(max(1, min(4, gameepisode))))
    end if
    call G_DoLoadLevel()
  end subroutine

  subroutine G_DoLoadLevel()
    integer :: i
    skyflatnum = R_FlatNumForName('F_SKY1')
    levelstarttic = gametic
    if (wipegamestate == GS_LEVEL) wipegamestate = -1
    gamestate = GS_LEVEL
    do i = 0, 3
      if (playeringame(i) .and. players(i)%playerstate == PST_DEAD) players(i)%playerstate = PST_REBORN
      players(i)%frags = 0
    end do
    call P_SetupLevel()
    displayplayer = consoleplayer
    gameaction = ga_nothing
    sendpause = .false.; sendsave = .false.; paused = .false.
  end subroutine

  subroutine G_DoNewGame()
    demoplayback = .false.; netdemo = .false.; netgame = .false.; deathmatch = 0
    playeringame(1:3) = .false.
    respawnparm = .false.; fastparm = .false.; nomonsters = .false.
    consoleplayer = 0
    call G_InitNew(d_skill, d_episode, d_map)
    gameaction = ga_nothing
  end subroutine
  subroutine G_DeferedInitNew(skill, ep, map)
    integer, intent(in) :: skill, ep, map
    d_skill = skill; d_episode = ep; d_map = map
    gameaction = ga_newgame
  end subroutine

  subroutine G_PlayerReborn(pn)
    integer, intent(in) :: pn
    type(player_t) :: n
    n%frags = players(pn)%frags
    n%killcount = players(pn)%killcount
    n%itemcount = players(pn)%itemcount
    n%secretcount = players(pn)%secretcount
    n%usedown = .true.; n%attackdown = .true.
    n%playerstate = PST_LIVE
    n%health = 100
    n%readyweapon = wp_pistol; n%pendingweapon = wp_pistol
    n%weaponowned(wp_fist) = .true.; n%weaponowned(wp_pistol) = .true.
    n%ammo(am_clip) = 50
    n%maxammo = [200, 50, 300, 50]
    players(pn) = n
  end subroutine

  logical function G_CheckSpot(pn, mt) result(r)
    integer, intent(in) :: pn
    type(mapthing_t), intent(in) :: mt
    type(mobj_t), pointer :: mo
    integer :: i, x, y, an, xa, ya
    r = .false.
    x = mt%x*65536; y = mt%y*65536
    if (.not. associated(players(pn)%mo)) then
      do i = 0, pn-1
        if (.not. associated(players(i)%mo)) cycle
        if (players(i)%mo%x == x .and. players(i)%mo%y == y) return
      end do
      r = .true.
      return
    end if
    if (.not. P_CheckPosition(players(pn)%mo, x, y)) return
    if (bodyqueslot >= 32) then
      mo => bodyque(mod(bodyqueslot, 32))%p
      call P_RemoveMobj(mo)
    end if
    bodyque(mod(bodyqueslot, 32))%p => players(pn)%mo
    bodyqueslot = bodyqueslot + 1
    an = shiftr(ANG45*(mt%angle/45), 19)
    ! the DOS executable indexes before the tables for angles >= 180 (ch01 §8.3)
    select case (an)
    case (4096); xa = finetangent(2048); ya = finetangent(0)
    case (5120); xa = finetangent(3072); ya = finetangent(1024)
    case (6144); xa = finesine(0); ya = finetangent(2048)
    case (7168); xa = finesine(1024); ya = finetangent(3072)
    case default; xa = finecos(an); ya = finesine(an)
    end select
    mo => P_SpawnMobj(x + 20*xa, y + 20*ya, sectors(subsectors(R_PointInSubsector(x, y))%sector)%floorheight, MT_TFOG)
    if (players(consoleplayer)%viewz /= 1) call S_StartSound(mo, sfx_telept)
    r = .true.
  end function

  subroutine G_DeathMatchSpawnPlayer(pn)
    integer, intent(in) :: pn
    integer :: i, j
    if (numdmstarts < 4) call I_Error('Only '//itoa(numdmstarts)//' deathmatch spots, 4 required')
    do j = 1, 20
      i = mod(P_Random(), numdmstarts)
      if (G_CheckSpot(pn, deathmatchstarts(i))) then
        deathmatchstarts(i)%type = pn + 1
        call P_SpawnPlayer(deathmatchstarts(i))
        return
      end if
    end do
    call P_SpawnPlayer(playerstarts(pn))
  end subroutine

  subroutine G_DoReborn(pn)
    integer, intent(in) :: pn
    integer :: i
    if (.not. netgame) then
      gameaction = ga_loadlevel
      return
    end if
    players(pn)%mo%player = -1
    if (deathmatch /= 0) then
      call G_DeathMatchSpawnPlayer(pn)
      return
    end if
    if (G_CheckSpot(pn, playerstarts(pn))) then
      call P_SpawnPlayer(playerstarts(pn))
      return
    end if
    do i = 0, 3
      if (G_CheckSpot(pn, playerstarts(i))) then
        playerstarts(i)%type = pn + 1
        call P_SpawnPlayer(playerstarts(i))
        playerstarts(i)%type = i + 1
        return
      end if
    end do
    call P_SpawnPlayer(playerstarts(pn))
  end subroutine

  subroutine G_ExitLevel()
    secretexit = .false.
    gameaction = ga_completed
  end subroutine
  subroutine G_SecretExitLevel()
    secretexit = .true.
    if (gamemode == commercial) secretexit = W_CheckNumForName('MAP31') >= 0
    gameaction = ga_completed
  end subroutine

  subroutine G_DoCompleted()
    integer :: i
    type(player_t), pointer :: p
    integer, parameter :: after9(4) = [3, 5, 6, 2]
    gameaction = ga_nothing
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      p => players(i)
      p%powers = 0; p%cards = .false.
      p%mo%flags = iand(p%mo%flags, not(MF_SHADOW))
      p%extralight = 0; p%fixedcolormap = 0; p%damagecount = 0; p%bonuscount = 0
    end do
    if (automapactive) call AM_Stop()
    if (gamemode /= commercial) then
      if (gameversion == exe_chex .and. gamemap == 5) then
        gameaction = ga_victory
        return
      end if
      if (gamemap == 8) then
        gameaction = ga_victory
        return
      end if
      if (gamemap == 9) players(:)%didsecret = .true.
    end if
    wminfo%didsecret = players(consoleplayer)%didsecret
    wminfo%epsd = gameepisode - 1
    wminfo%last = gamemap - 1
    if (gamemode == commercial) then
      if (secretexit) then
        if (gamemap == 15) wminfo%next = 30
        if (gamemap == 31) wminfo%next = 31
      else if (gamemap == 31 .or. gamemap == 32) then
        wminfo%next = 15
      else
        wminfo%next = gamemap
      end if
    else
      if (secretexit) then
        wminfo%next = 8
      else if (gamemap == 9) then
        wminfo%next = after9(min(4, gameepisode))
      else
        wminfo%next = gamemap
      end if
    end if
    wminfo%maxkills = totalkills; wminfo%maxitems = totalitems; wminfo%maxsecret = totalsecret; wminfo%maxfrags = 0
    if (gamemode == commercial) then
      wminfo%partime = 35*cpars(gamemap)
    else if (gameepisode <= 3) then
      wminfo%partime = 35*pars1(gamemap, gameepisode)
    else
      wminfo%partime = 0
    end if
    wminfo%pnum = consoleplayer
    do i = 0, 3
      wminfo%plyr(i)%in = playeringame(i)
      wminfo%plyr(i)%skills = players(i)%killcount
      wminfo%plyr(i)%sitems = players(i)%itemcount
      wminfo%plyr(i)%ssecret = players(i)%secretcount
      wminfo%plyr(i)%stime = leveltime
      wminfo%plyr(i)%frags = players(i)%frags
    end do
    gamestate = GS_INTERMISSION
    viewactive = .false.; automapactive = .false.
    call WI_Start()
  end subroutine

  subroutine G_WorldDone()
    gameaction = ga_worlddone
    if (secretexit) players(consoleplayer)%didsecret = .true.
    if (gamemode == commercial) then
      select case (gamemap)
      case (15, 31); if (secretexit) call F_StartFinale()
      case (6, 11, 20, 30); call F_StartFinale()
      end select
    end if
  end subroutine
  subroutine G_DoWorldDone()
    gamestate = GS_LEVEL
    gamemap = wminfo%next + 1
    call G_DoLoadLevel()
    gameaction = ga_nothing
    viewactive = .true.
  end subroutine

  ! ---- demos ----
  subroutine G_DoPlayDemo()
    integer :: l, v, n, i, sk, ep, mp, code
    logical :: ok, old
    integer(int8), allocatable :: tmp(:)
    gameaction = ga_nothing
    if (allocated(demobuf)) deallocate(demobuf)
    l = -1
    if (len_trim(defdemoname) <= 8) l = W_CheckNumForName(trim(defdemoname))
    if (l >= 0) then
      n = lumpsize(l)
      allocate(demobuf(0:n-1))
      demobuf = wad(lumppos(l):lumppos(l)+n-1)
    else
      call read_file(trim(defdemoname), tmp, ok)
      if (.not. ok) call read_file(trim(defdemoname)//'.lmp', tmp, ok)
      if (.not. ok) call I_Error('W_GetNumForName: '//trim(defdemoname)//' not found!')
      n = size(tmp)
      allocate(demobuf(0:n-1))
      demobuf = tmp
    end if
    demo_p = 0; demo_end = n
    v = db()
    code = demo_version()
    old = v <= 4 .and. gameversion <= exe_doom_1_2
    if (.not. old .and. v /= code) call I_Error('Demo is from a different game version! (read '//itoa(v)//', should be '//itoa(code)//')')
    if (old) demo_p = 0
    sk = db(); ep = db(); mp = db()
    deathmatch = 0; respawnparm = .false.; fastparm = .false.; nomonsters = .false.; consoleplayer = 0
    if (.not. old) then
      deathmatch = db(); respawnparm = db() /= 0; fastparm = db() /= 0; nomonsters = db() /= 0; consoleplayer = db()
    end if
    do i = 0, 3
      playeringame(i) = db() /= 0
    end do
    if (playeringame(1)) then
      netgame = .true.; netdemo = .true.
    end if
    call G_InitNew(sk, ep, mp)
    usergame = .false.
    demoplayback = .true.
  end subroutine

  integer function db()
    db = -1
    if (demo_p < demo_end) db = iand(int(demobuf(demo_p)), 255)
    demo_p = demo_p + 1
  end function

  subroutine G_ReadDemoTiccmd(cmd)
    type(ticcmd_t), intent(inout) :: cmd
    logical :: atend
    integer :: v
    atend = demo_p >= demo_end
    if (.not. atend) atend = int(demobuf(demo_p)) == -128
    if (atend) then
      call G_CheckDemoStatus()
      return
    end if
    v = db(); cmd%forwardmove = v - merge(256, 0, v > 127)
    v = db(); cmd%sidemove = v - merge(256, 0, v > 127)
    v = db(); cmd%angleturn = (v - merge(256, 0, v > 127))*256
    cmd%buttons = db()
  end subroutine

  subroutine G_CheckDemoStatus()
    if (demoplayback) then
      if (singledemo) then
        demo_finished = .true.
        return
      end if
      demoplayback = .false.; netdemo = .false.; netgame = .false.; deathmatch = 0
      playeringame(1:3) = .false.
      respawnparm = .false.; fastparm = .false.; nomonsters = .false.
      consoleplayer = 0
      advancedemo = .true.
    else if (demorecording) then
      call rec(-128)
      call write_demo()
      demorecording = .false.
    end if
  end subroutine

  subroutine rec(v)
    integer, intent(in) :: v
    integer(int8), allocatable :: t(:)
    if (demo_p >= size(demobuf)) then
      allocate(t(0:2*size(demobuf)-1))
      t(0:size(demobuf)-1) = demobuf
      call move_alloc(t, demobuf)
    end if
    demobuf(demo_p) = int(v - merge(256, 0, v > 127), int8)
    demo_p = demo_p + 1
  end subroutine
  integer function demo_version() result(code)
    code = 109
    if (gameversion == exe_doom_1_666) code = 106
    if (gameversion == exe_doom_1_7) code = 107
    if (gameversion == exe_doom_1_8) code = 108
  end function
  subroutine G_BeginRecording()
    integer :: i
    if (allocated(demobuf)) deallocate(demobuf)
    allocate(demobuf(0:131071))
    demo_p = 0
    if (gameversion > exe_doom_1_2) call rec(demo_version())
    call rec(gameskill); call rec(gameepisode); call rec(gamemap)
    if (gameversion > exe_doom_1_2) then
      call rec(deathmatch); call rec(merge(1, 0, respawnparm)); call rec(merge(1, 0, fastparm))
      call rec(merge(1, 0, nomonsters)); call rec(consoleplayer)
    end if
    do i = 0, 3
      call rec(merge(1, 0, playeringame(i)))
    end do
    demorecording = .true.
  end subroutine
  subroutine G_WriteDemoTiccmd(cmd)
    type(ticcmd_t), intent(inout) :: cmd
    integer :: a
    a = iand(shifta(cmd%angleturn + 128, 8), 255)
    call rec(cmd%forwardmove); call rec(cmd%sidemove); call rec(a); call rec(cmd%buttons)
    cmd%angleturn = (a - merge(256, 0, a > 127))*256       ! play back exactly what was written
  end subroutine
  subroutine write_demo()
    integer :: u
    open(newunit=u, file=trim(defdemoname)//'.lmp', access='stream', form='unformatted', status='replace')
    write(u) demobuf(0:demo_p-1)
    close(u)
    write(*, '(a)') 'Demo '//trim(defdemoname)//'.lmp recorded'
  end subroutine
