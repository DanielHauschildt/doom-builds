  ! ======================================================================================
  ! Recordings (chapter 12 §1-§3) and the title loop (chapter 01 §7)
  ! ======================================================================================

  subroutine G_RecordDemo(name)
    character(len=*), intent(in) :: name
    usergame = .false.
    demoname = trim(name) // '.lmp'
    demo_end = maxdemo_kb * 1024
    if (allocated(demobuf)) deallocate(demobuf)
    allocate(demobuf(0:demo_end - 1))
    demo_p = 0
    demorecording = .true.
  end subroutine

  subroutine G_BeginRecording()
    integer :: i
    demo_p = 0
    call dput(109)
    call dput(gameskill)
    call dput(gameepisode)
    call dput(gamemap)
    call dput(deathmatch)
    call dput(merge(1, 0, respawnparm))
    call dput(merge(1, 0, fastparm))
    call dput(merge(1, 0, nomonsters))
    call dput(consoleplayer)
    do i = 0, 3
      call dput(merge(1, 0, playeringame(i)))
    end do
  end subroutine

  subroutine dput(v)
    integer, intent(in) :: v
    if (demo_p < demo_end) demobuf(demo_p) = int(wrap8(v), int8)
    demo_p = demo_p + 1
  end subroutine

  ! writes the recording with its end mark
  subroutine G_WriteDemoFile()
    integer :: u, ios
    if (.not. demorecording) return
    demorecording = .false.
    if (demo_p >= demo_end) demo_p = demo_end - 1
    demobuf(demo_p) = int(-128, int8)
    open(newunit=u, file=trim(demoname), access='stream', form='unformatted', status='replace', &
         action='write', iostat=ios)
    if (ios == 0) then
      write(u, iostat=ios) demobuf(0:demo_p)
      close(u)
    end if
    write(*, '(a)') 'Demo ' // trim(demoname) // ' recorded'
  end subroutine

  subroutine G_WriteDemoTiccmd(i)
    integer, intent(in) :: i
    if (kd(kb_demo_quit)) then
      call G_CheckDemoStatus()
      return
    end if
    if (demo_p > demo_end - 16) then
      call G_CheckDemoStatus()
      return
    end if
    if (players(i)%cmd%forwardmove == -128) then
      call G_CheckDemoStatus()
      return
    end if
    call dput(players(i)%cmd%forwardmove)
    call dput(players(i)%cmd%sidemove)
    call dput(shifta(players(i)%cmd%angleturn + 128, 8))
    call dput(players(i)%cmd%buttons)
    ! the player acts on what a later playback reads
    players(i)%cmd%angleturn = wrap16(ishft(ub(demobuf(demo_p - 2)), 8))
  end subroutine

  integer function demo_byte(off)
    integer, intent(in) :: off
    demo_byte = rd8(lumppos(demo_lump) + off)
  end function

  subroutine G_ReadDemoTiccmd(i)
    integer, intent(in) :: i
    integer :: b
    if (demo_pos >= demo_len) then
      call G_CheckDemoStatus()
      return
    end if
    b = demo_byte(demo_pos)
    if (b == 128) then
      call G_CheckDemoStatus()
      return
    end if
    players(i)%cmd%forwardmove = wrap8(b)
    if (demo_pos + 3 >= demo_len) then
      ! a cut-off command: the end of the file counts as the mark
      demo_pos = demo_len
      call G_CheckDemoStatus()
      return
    end if
    players(i)%cmd%sidemove = wrap8(demo_byte(demo_pos + 1))
    players(i)%cmd%angleturn = wrap16(ishft(demo_byte(demo_pos + 2), 8))
    players(i)%cmd%buttons = demo_byte(demo_pos + 3)
    demo_pos = demo_pos + 4
  end subroutine

  ! end of a recording or playback (chapter 12 §2, §3.3)
  subroutine G_CheckDemoStatus()
    integer :: endtime
    if (timingdemo) then
      endtime = G_GetTime()
      write(*, '(a,i0,a,i0,a)') 'timed ', gametic, ' gametics in ', endtime - starttime, ' realtics'
      if (statehash_opt) call print_hash()
      call D_Quit(.false.)
    end if
    if (demoplayback) then
      if (singledemo) then
        if (statehash_opt) call print_hash()
        call D_Quit(.false.)
      end if
      demoplayback = .false.
      netdemo = .false.
      netgame = .false.
      deathmatch = 0
      playeringame(1:3) = .false.
      respawnparm = .false.
      fastparm = .false.
      nomonsters = .false.
      consoleplayer = 0
      call D_AdvanceDemo()
      return
    end if
    if (demorecording) then
      call G_WriteDemoFile()
      if (statehash_opt) call print_hash()
      call D_Quit(.false.)
    end if
  end subroutine

  subroutine print_hash()
    write(*, '(a,i0,a,i0,a,z8.8)') 'statehash gametic ', gametic, ' leveltime ', leveltime, ' hash ', G_StateHash(.true.)
  end subroutine

  ! finds the lump of a recording given on the command line: file name.lmp, else a lump
  subroutine G_DeferedPlayDemo(name)
    character(len=*), intent(in) :: name
    defdemoname = name
    gameaction = GA_PLAYDEMO
  end subroutine

  subroutine G_DoPlayDemo()
    integer :: v, i, skill, episode, map
    gameaction = GA_NOTHING
    demo_lump = W_CheckNumForName(trim(upper(defdemoname)))
    if (demo_lump < 0) call I_Error('W_GetNumForName: ' // trim(defdemoname) // ' not found!')
    demo_len = lumpsize(demo_lump)
    demo_pos = 0
    if (demo_len < 13) call I_Error('Demo ' // trim(defdemoname) // ' is too short')
    v = demo_byte(0)
    if (v /= demo_version()) call I_Error('Demo is from a different game version! (read ' // itoa(v) // &
         ', should be ' // itoa(demo_version()) // ')')
    skill = demo_byte(1)
    episode = demo_byte(2)
    map = demo_byte(3)
    deathmatch = demo_byte(4)
    respawnparm = demo_byte(5) /= 0
    fastparm = demo_byte(6) /= 0
    nomonsters = demo_byte(7) /= 0
    consoleplayer = demo_byte(8)
    do i = 0, 3
      playeringame(i) = demo_byte(9 + i) /= 0
    end do
    demo_pos = 13
    if (playeringame(1) .or. solonet .or. netdemo) then
      netgame = .true.
      netdemo = .true.
    end if
    call G_InitNew(skill, episode, map)
    usergame = .false.
    demoplayback = .true.
    starttime = G_GetTime()
  end subroutine

  integer function demo_version()
    select case (gameversion)
    case (3)
      demo_version = 106
    case (4)
      demo_version = 107
    case (5)
      demo_version = 108
    case default
      demo_version = 109
    end select
  end function

  ! ===================== title loop =====================
  subroutine D_PageTicker()
    pagetic = pagetic - 1
    if (pagetic < 0) call D_AdvanceDemo()
  end subroutine

  subroutine D_AdvanceDemo()
    advancedemo = .true.
  end subroutine

  subroutine D_StartTitle()
    gameaction = GA_NOTHING
    demosequence = -1
    call D_AdvanceDemo()
  end subroutine

  subroutine D_DoAdvanceDemo()
    integer :: nsteps
    players(consoleplayer)%playerstate = PST_LIVE
    advancedemo = .false.
    usergame = .false.
    paused = .false.
    gameaction = GA_NOTHING
    if (gameversion == GV_ULTIMATE .or. gameversion == 9) then
      nsteps = 7
    else
      nsteps = 6
    end if
    demosequence = mod(demosequence + 1, nsteps)
    select case (demosequence)
    case (0)
      if (gamemode == GM_COMMERCIAL) then
        pagetic = 385
      else
        pagetic = 170
      end if
      gamestate = GS_DEMOSCREEN
      pagename = 'TITLEPIC'
      if (gamemode == GM_COMMERCIAL) then
        call S_ChangeMusic(S_MusicNum('dm2ttl'), .false.)
      else
        call S_ChangeMusic(S_MusicNum('intro'), .false.)
      end if
    case (1)
      call G_DeferedPlayDemo('demo1')
    case (2)
      pagetic = 200
      gamestate = GS_DEMOSCREEN
      pagename = 'CREDIT'
    case (3)
      call G_DeferedPlayDemo('demo2')
    case (4)
      gamestate = GS_DEMOSCREEN
      if (gamemode == GM_COMMERCIAL) then
        pagetic = 385
        pagename = 'TITLEPIC'
        call S_ChangeMusic(S_MusicNum('dm2ttl'), .false.)
      else
        pagetic = 200
        if (gameversion >= GV_ULTIMATE) then
          pagename = 'CREDIT'
        else
          pagename = 'HELP2'
        end if
      end if
    case (5)
      call G_DeferedPlayDemo('demo3')
    case (6)
      call G_DeferedPlayDemo('demo4')
    end select
  end subroutine

  ! ===================== leaving =====================
  ! hook for d_main: what to do at the end of the program
  subroutine D_Quit(fromerror)
    logical, intent(in) :: fromerror
    if (demorecording) call G_WriteDemoFile()
    if (.not. fromerror) call M_SaveDefaults()
    if (associated(quit_hook)) call quit_hook()
    stop
  end subroutine

  subroutine G_FatalHook()
    if (demorecording) call G_WriteDemoFile()
  end subroutine
