! Game flow (chapter 01), recordings and saved games (chapter 12), the patch of the game file (chapter 15) and
! the choice of edition and version (chapter 16).
!
! Parts in include files:
!   g_input.inc   settings file, input reports, making a command, cheats
!   g_demo.inc    recordings, title loop
!   g_save.inc    saved games
!   g_deh.inc     DEHACKED patch, edition and version
module g_game
  use iso_fortran_env, only: int8, int16, int32, int64
  use fixed
  use gen_tables
  use doomdata
  use wad
  use rdata
  use mapload
  use sound
  use render
  use ui
  use play
  implicit none

  ! ---- commands ----
  integer, parameter :: BACKUPTICS = 16
  type(ticcmd_t) :: netcmds(0:3, 0:BACKUPTICS-1)
  integer :: maketic = 0
  integer :: consistancy(0:3, 0:127) = 0
  logical :: turbodetected(0:3) = .false.

  ! ---- speeds (chapter 01 §2.4) ----
  integer :: forwardmove(0:1) = [25, 50], sidemove(0:1) = [24, 40]
  integer, parameter :: angleturn(0:2) = [640, 1280, 320]
  integer, parameter :: SLOWTURNTICS = 6

  ! ---- controls (chapter 01 §8.2), internal key codes ----
  integer :: key_right = KEY_RIGHTARROW, key_left = KEY_LEFTARROW, key_up = KEY_UPARROW, key_down = KEY_DOWNARROW
  integer :: key_strafeleft = 44, key_straferight = 46
  integer :: key_fire = KEY_RCTRL, key_use = 32, key_strafe = KEY_RALT, key_speed = KEY_RSHIFT
  integer :: kb_pause = KEY_PAUSE, kb_spy = KEY_F12, kb_demo_quit = 113
  integer :: key_weapon(8) = [49, 50, 51, 52, 53, 54, 55, 56]
  integer :: key_prevweapon = 0, key_nextweapon = 0
  integer :: use_mouse = 1, use_joystick = 0
  integer :: mouseb_fire = 0, mouseb_strafe = 1, mouseb_forward = 2, mouseb_speed = 3
  integer :: mouseb_strafeleft = -1, mouseb_straferight = -1, mouseb_turnleft = -1, mouseb_turnright = -1
  integer :: mouseb_backward = -1, mouseb_use = -1, mouseb_prevweapon = -1, mouseb_nextweapon = -1
  integer :: joyb_fire_s = 0, joyb_strafe = 1, joyb_use_s = 3, joyb_speed = 2
  integer :: joyb_strafeleft = -1, joyb_straferight = -1, joyb_prevweapon = -1, joyb_nextweapon = -1
  integer :: dclick_use = 1
  character(len=80) :: chatmacro(0:9) = ' '
  character(len=512) :: configfile = ' '

  ! ---- input state ----
  logical :: gamekeydown(0:255) = .false.
  logical :: mousebuttons(0:7) = .false., joybuttons(0:7) = .false.
  integer :: mousex = 0, mousey = 0, joyxmove = 0, joyymove = 0, joystrafemove = 0
  integer :: turnheld = 0
  logical :: sendpause = .false., sendsave = .false.
  integer :: savegameslot = 0
  integer :: next_weapon = 0
  integer :: dclicktime = 0, dclicks = 0, dclicktime2 = 0, dclicks2 = 0
  logical :: dclickstate = .false., dclickstate2 = .false.
  integer :: carry_turn = 0
  logical :: shorttics = .false.
  logical :: playdemo_opt = .false.       ! started with -playdemo (keys work as in a game)

  ! ---- title loop ----
  integer :: demosequence = -1, pagetic = 0
  logical :: advancedemo = .false.

  ! ---- recordings ----
  character(len=512) :: demoname = ' ', defdemoname = ' '
  integer(int8), allocatable :: demobuf(:)
  integer :: demo_p = 0, demo_end = 0          ! recording: write position / size of the space
  integer :: demo_lump = -1, demo_pos = 0, demo_len = 0   ! playback: lump, offset into it, its size
  logical :: netdemo = .false.
  integer :: starttime = 0
  integer :: maxdemo_kb = 128
  logical :: quit_requested = .false.

  ! ---- saved games ----
  character(len=512) :: loadname = ' '
  integer :: resave_slot = -1                  ! debug: write the loaded game again at once into this slot
  logical :: debug_savehash = .false.

  ! ---- cheats ----
  integer, parameter :: NCHEATS = 19, NSETTINGS = 58
  integer, parameter :: CH_MUS = 1, CH_CHOPPERS = 2, CH_GOD = 3, CH_KFA = 4, CH_FA = 5, CH_NOCLIP1 = 6, &
       CH_NOCLIP2 = 7, CH_BEHOLDV = 8, CH_BEHOLDS = 9, CH_BEHOLDI = 10, CH_BEHOLDR = 11, CH_BEHOLDA = 12, &
       CH_BEHOLDL = 13, CH_BEHOLD = 14, CH_CLEV = 15, CH_MYPOS = 16, CH_MAP = 17
  character(len=16) :: cheat_seq(NCHEATS) = [character(len=16) :: 'idmus', 'idchoppers', 'iddqd', 'idkfa', &
       'idfa', 'idspispopd', 'idclip', 'idbeholdv', 'idbeholds', 'idbeholdi', 'idbeholdr', 'idbeholda', &
       'idbeholdl', 'idbehold', 'idclev', 'idmypos', 'iddt', ' ', ' ']
  integer :: cheat_len(NCHEATS) = [5, 10, 5, 5, 4, 10, 6, 9, 9, 9, 9, 9, 9, 8, 6, 7, 4, 0, 0]
  integer :: cheat_nparam(NCHEATS) = 0
  logical :: cheat_never(NCHEATS) = .false.
  integer :: cheat_pos(NCHEATS) = 0
  integer :: cheat_param(2, NCHEATS) = 0
  logical :: nocheats_opt = .false.

  ! ---- debug / test ----
  logical :: statehash_opt = .false.

  ! clock
  integer(int64) :: clock_base = -1
  procedure(noarg_sub), pointer :: quit_hook => null()

contains

  ! ===================== time (chapter 01 §3.5) =====================
  integer function G_GetTime()
    integer(int64) :: c, r
    call system_clock(c, r)
    if (clock_base < 0) clock_base = c
    G_GetTime = int(((c - clock_base) * 1000_int64 / r) * 35_int64 / 1000_int64)
  end function

  ! message for the local player
  subroutine g_msg(s)
    character(len=*), intent(in) :: s
    players(consoleplayer)%message = s
    players(consoleplayer)%hasmessage = .true.
  end subroutine

  include 'g_input.inc'
  include 'g_demo.inc'
  include 'g_save.inc'
  include 'g_deh.inc'

  ! ===================== one tic (chapter 01 §3.1) =====================
  subroutine G_Ticker()
    integer :: i, buf, b
    ! 2. title loop
    if (advancedemo) call D_DoAdvanceDemo()
    ! 3. rebirth
    do i = 0, 3
      if (playeringame(i)) then
        if (players(i)%playerstate == PST_REBORN) call G_DoReborn(i)
      end if
    end do
    ! 4. pending changes
    do while (gameaction /= GA_NOTHING)
      select case (gameaction)
      case (GA_LOADLEVEL)
        call G_DoLoadLevel()
      case (GA_NEWGAME)
        call G_DoNewGame()
      case (GA_LOADGAME)
        call G_DoLoadGame()
      case (GA_SAVEGAME)
        call G_DoSaveGame()
      case (GA_PLAYDEMO)
        call G_DoPlayDemo()
      case (GA_COMPLETED)
        call G_DoCompleted()
      case (GA_VICTORY)
        gameaction = GA_NOTHING
        call start_finale()
      case (GA_WORLDDONE)
        call G_DoWorldDone()
      case (GA_SCREENSHOT)
        call G_DoScreenShot()
      case default
        gameaction = GA_NOTHING
      end select
    end do
    ! 5. commands
    buf = mod(gametic / ticdup, BACKUPTICS)
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      players(i)%cmd = netcmds(i, buf)
      if (mod(gametic, ticdup) /= 0) then
        players(i)%cmd%chatchar = 0
        if (iand(players(i)%cmd%buttons, BT_SPECIAL) /= 0) players(i)%cmd%buttons = 0
      end if
      if (demoplayback) call G_ReadDemoTiccmd(i)
      if (demorecording) call G_WriteDemoTiccmd(i)
      if (players(i)%cmd%forwardmove > 50) turbodetected(i) = .true.
      if (mod(gametic, 32) == 0 .and. mod(gametic / 32, 4) == i .and. turbodetected(i)) then
        call g_msg(txt(106 + i)%s // ' is turbo!')
        turbodetected(i) = .false.
      end if
      if (netgame .and. .not. netdemo .and. .not. demoplayback .and. mod(gametic, ticdup) == 0) then
        if (gametic > 128 .and. consistancy(i, mod(gametic / ticdup, 128)) /= players(i)%cmd%consistancy) &
             call I_Error('consistency failure (' // itoa(players(i)%cmd%consistancy) // ' should be ' // &
             itoa(consistancy(i, mod(gametic / ticdup, 128))) // ')')
        if (players(i)%mo /= 0) then
          consistancy(i, mod(gametic / ticdup, 128)) = iand(mobjs(players(i)%mo)%x, 255)
        else
          consistancy(i, mod(gametic / ticdup, 128)) = rndindex
        end if
      end if
    end do
    ! 6. pause and save buttons
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      b = players(i)%cmd%buttons
      if (iand(b, BT_SPECIAL) == 0) cycle
      select case (iand(b, 3))
      case (BTS_PAUSE)
        paused = .not. paused
        if (paused) then
          call S_PauseSound()
        else
          call S_ResumeSound()
        end if
      case (BTS_SAVEGAME)
        if (len_trim(savedescription) == 0) savedescription = txt(TXT_SAVE_NAME_IN_NETWORK_GAME)%s
        savegameslot = ishft(iand(b, BTS_SAVEMASK), -BTS_SAVESHIFT)
        gameaction = GA_SAVEGAME
      end select
    end do
    ! 7. the phase
    select case (gamestate)
    case (GS_LEVEL)
      call P_Ticker()
      call ST_Ticker()
      call AM_Ticker()
      call HU_Ticker()
    case (GS_INTERMISSION)
      call WI_Ticker()
      if (req_worlddone) then
        req_worlddone = .false.
        call G_WorldDone()
      end if
    case (GS_FINALE)
      call F_Ticker()
    case (GS_DEMOSCREEN)
      call D_PageTicker()
    end select
    call G_CheckRequests()
  end subroutine

  ! ===================== starting games and levels (chapter 01 §4) =====================
  subroutine G_DeferedInitNew(skill, episode, map)
    integer, intent(in) :: skill, episode, map
    d_skill = skill; d_episode = episode; d_map = map
    gameaction = GA_NEWGAME
  end subroutine

  subroutine G_DoNewGame()
    demoplayback = .false.
    netdemo = .false.
    netgame = .false.
    deathmatch = 0
    playeringame(1:3) = .false.
    respawnparm = .false.
    fastparm = .false.
    nomonsters = .false.
    consoleplayer = 0
    call G_InitNew(d_skill, d_episode, d_map)
    gameaction = GA_NOTHING
  end subroutine

  subroutine G_InitNew(skill0, episode0, map0)
    integer, intent(in) :: skill0, episode0, map0
    integer :: skill, episode, map, i
    skill = skill0; episode = episode0; map = map0
    if (paused) then
      paused = .false.
      call S_ResumeSound()
    end if
    if (skill > 4) skill = 4
    if (gameversion >= GV_ULTIMATE) then
      if (episode == 0) episode = 4
    else
      if (episode < 1) episode = 1
      if (episode > 3) episode = 3
    end if
    if (gamemode == GM_SHAREWARE .and. episode > 1) episode = 1
    if (map < 1) map = 1
    if (gamemode /= GM_COMMERCIAL .and. map > 9) map = 9
    call M_ClearRandom()
    respawnmonsters = (skill == 4 .or. respawnparm)
    ! fast monsters (chapter 01 §4.4)
    if (fastparm .or. (skill == 4 .and. gameskill /= 4)) then
      do i = 477, 489
        st_tics(i) = shifta(st_tics(i), 1)
      end do
      mi_speed(MT_BARON_SHOT) = 20 * FRACUNIT
      mi_speed(MT_CACODEMON_SHOT) = 20 * FRACUNIT
      mi_speed(MT_IMP_SHOT) = 20 * FRACUNIT
    else if (skill /= 4 .and. gameskill == 4) then
      do i = 477, 489
        st_tics(i) = st_tics(i) * 2
      end do
      mi_speed(MT_BARON_SHOT) = 15 * FRACUNIT
      mi_speed(MT_CACODEMON_SHOT) = 10 * FRACUNIT
      mi_speed(MT_IMP_SHOT) = 10 * FRACUNIT
    end if
    do i = 0, 3
      players(i)%playerstate = PST_REBORN
    end do
    usergame = .true.
    paused = .false.
    demoplayback = .false.
    automapactive = .false.
    viewactive = .true.
    gameepisode = episode
    gamemap = map
    gameskill = skill
    ! sky
    if (gamemode == GM_COMMERCIAL) then
      if (gamemap < 12) then
        skytexture = R_TextureNumForName('SKY1')
      else if (gamemap < 21) then
        skytexture = R_TextureNumForName('SKY2')
      else
        skytexture = R_TextureNumForName('SKY3')
      end if
    else
      select case (gameepisode)
      case (2)
        skytexture = R_TextureNumForName('SKY2')
      case (3)
        skytexture = R_TextureNumForName('SKY3')
      case (4)
        skytexture = R_TextureNumForName('SKY4')
      case default
        skytexture = R_TextureNumForName('SKY1')
      end select
    end if
    call G_DoLoadLevel()
  end subroutine

  subroutine G_DoLoadLevel()
    integer :: i
    force_wipe = .true.
    gamestate = GS_LEVEL
    do i = 0, 3
      if (playeringame(i) .and. players(i)%playerstate == PST_DEAD) players(i)%playerstate = PST_REBORN
      players(i)%frags = 0
    end do
    turbodetected = .false.
    call P_SetupLevel(gameepisode, gamemap)
    displayplayer = consoleplayer
    starttime = G_GetTime()
    gameaction = GA_NOTHING
    gamekeydown = .false.
    joyxmove = 0; joyymove = 0; joystrafemove = 0
    mousex = 0; mousey = 0
    sendpause = .false.; sendsave = .false.
    paused = .false.
    mousebuttons = .false.
    joybuttons = .false.
  end subroutine

  ! chapter 01 §5.1
  subroutine G_DoReborn(p)
    integer, intent(in) :: p
    if (.not. netgame) then
      gameaction = GA_LOADLEVEL
    else
      call P_RebornNetPlayer(p)
    end if
  end subroutine

  ! ===================== finishing a level (chapter 01 §6) =====================
  subroutine G_PlayerFinishLevel(p)
    integer, intent(in) :: p
    players(p)%powers = 0
    players(p)%cards = .false.
    if (players(p)%mo /= 0) mobjs(players(p)%mo)%flags = iand(mobjs(players(p)%mo)%flags, not(MF_SHADOWED))
    players(p)%extralight = 0
    players(p)%fixedcolormap = 0
    players(p)%damagecount = 0
    players(p)%bonuscount = 0
  end subroutine

  integer function G_ParTime(ep, map)
    integer, intent(in) :: ep, map
    integer, parameter :: pars(9, 3) = reshape([30, 75, 120, 90, 165, 180, 180, 30, 165, &
         90, 90, 90, 120, 90, 360, 240, 30, 170, 90, 45, 90, 150, 90, 90, 165, 30, 135], [9, 3])
    integer, parameter :: cpars(32) = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, &
         150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30]
    G_ParTime = 0
    if (gamemode == GM_COMMERCIAL) then
      if (map >= 1 .and. map <= 32) then
        G_ParTime = TICRATE * cpars(map)
      else if (map == 33) then
        G_ParTime = -168538955
      end if
    else
      if (ep >= 1 .and. ep <= 3 .and. map >= 1 .and. map <= 9) then
        G_ParTime = TICRATE * pars(map, ep)
      else if (ep == 4 .and. map >= 1 .and. map <= 9) then
        G_ParTime = TICRATE * cpars(map + 1)
      end if
    end if
  end function

  subroutine G_DoCompleted()
    integer :: i
    gameaction = GA_NOTHING
    ! the secret exit counts as normal in a Doom II file without MAP31 (§6.1)
    if (gamemode == GM_COMMERCIAL .and. W_CheckNumForName('MAP31') < 0) secretexit = .false.
    do i = 0, 3
      if (playeringame(i)) call G_PlayerFinishLevel(i)
    end do
    if (automapactive) call AM_Stop()
    if (gamemode /= GM_COMMERCIAL) then
      if (gamemap == 8) then
        gameaction = GA_VICTORY
        return
      end if
      if (gamemap == 9) then
        do i = 0, 3
          players(i)%didsecret = .true.
        end do
      end if
    end if
    wminfo%didsecret = players(consoleplayer)%didsecret
    wminfo%epsd = gameepisode - 1
    wminfo%last = gamemap - 1
    ! next map (§6.3), 0-based; "unchanged" keeps the value of the last completed level
    if (gamemode == GM_COMMERCIAL) then
      if (secretexit) then
        select case (gamemap)
        case (15)
          wminfo%next = 30
        case (31)
          wminfo%next = 31
        end select
      else
        select case (gamemap)
        case (31, 32)
          wminfo%next = 15
        case default
          wminfo%next = gamemap
        end select
      end if
    else
      if (secretexit) then
        wminfo%next = 8
      else if (gamemap == 9) then
        select case (gameepisode)
        case (1)
          wminfo%next = 3
        case (2)
          wminfo%next = 5
        case (3)
          wminfo%next = 6
        case (4)
          wminfo%next = 2
        end select
      else
        wminfo%next = gamemap
      end if
    end if
    wminfo%maxkills = totalkills
    wminfo%maxitems = totalitems
    wminfo%maxsecret = totalsecret
    wminfo%maxfrags = 0
    wminfo%partime = G_ParTime(gameepisode, gamemap)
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
    viewactive = .false.
    automapactive = .false.
    call WI_Start()
  end subroutine

  ! intermission over (§6.4)
  subroutine G_WorldDone()
    gameaction = GA_WORLDDONE
    if (secretexit) players(consoleplayer)%didsecret = .true.
    if (gamemode == GM_COMMERCIAL) then
      select case (gamemap)
      case (15, 31)
        if (secretexit) call start_finale()
      case (6, 11, 20, 30)
        call start_finale()
      end select
    end if
  end subroutine

  ! the finale, with the backgrounds of the patch (chapter 15 §4)
  subroutine start_finale()
    call F_StartFinale()
    if (gamemode == GM_COMMERCIAL) then
      select case (gamemap)
      case (6);  finaleflat = deh_bgflat(5)
      case (11); finaleflat = deh_bgflat(6)
      case (20); finaleflat = deh_bgflat(7)
      case (30); finaleflat = deh_bgflat(8)
      case (15); finaleflat = deh_bgflat(9)
      case (31); finaleflat = deh_bgflat(10)
      end select
    else
      select case (gameepisode)
      case (1:4)
        finaleflat = deh_bgflat(gameepisode)
      end select
    end if
  end subroutine

  subroutine G_DoWorldDone()
    gamestate = GS_LEVEL
    gamemap = wminfo%next + 1
    call G_DoLoadLevel()
    gameaction = GA_NOTHING
    viewactive = .true.
  end subroutine

  subroutine G_DoScreenShot()
    character(len=64) :: nm
    integer :: i
    logical :: ex
    gameaction = GA_NOTHING
    do i = 0, 99
      write(nm, '(a,i2.2,a)') 'DOOM', i, '.ppm'
      inquire(file=trim(nm), exist=ex)
      if (.not. ex) exit
    end do
    call I_WritePPM(trim(nm))
    call g_msg(txt(TXT_SCREENSHOT)%s)
  end subroutine

  ! ===================== requests of the menus (INTERFACES.md) =====================
  subroutine G_CheckRequests()
    if (req_newgame) then
      req_newgame = .false.
      call G_DeferedInitNew(d_skill, d_episode, d_map)
    end if
    if (req_loadgame) then
      req_loadgame = .false.
      call G_LoadGame(req_slot)
    end if
    if (req_savegame) then
      req_savegame = .false.
      savegameslot = req_slot
      sendsave = .true.
    end if
    if (req_starttitle) then
      req_starttitle = .false.
      call D_StartTitle()
    end if
    if (req_cheat_zero) then
      req_cheat_zero = .false.
      call cheat_responder(0)
    end if
    if (req_worlddone) then
      req_worlddone = .false.
      call G_WorldDone()
    end if
    if (req_quit) quit_requested = .true.
  end subroutine

  ! ===================== debug: a hash of the game state =====================
  subroutine hmix(h, v)
    integer, intent(inout) :: h
    integer, intent(in) :: v
    h = ieor(h, v) * 16777619
    h = ieor(h, ishft(h, -15))
  end subroutine

  ! full = .false.: only values that a saved game keeps
  integer function G_StateHash(full)
    logical, intent(in) :: full
    integer :: h, i, n, m, pass
    h = -2128831035
    call hmix(h, leveltime)
    if (full) call hmix(h, prndindex)
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      associate (p => players(i))
        call hmix(h, p%playerstate); call hmix(h, p%viewz); call hmix(h, p%health)
        call hmix(h, p%armorpoints); call hmix(h, p%readyweapon); call hmix(h, p%pendingweapon)
        call hmix(h, sum(p%ammo)); call hmix(h, sum(p%powers)); call hmix(h, p%killcount)
        call hmix(h, p%psp_state(0)); call hmix(h, p%psp_tics(0)); call hmix(h, p%psp_sy(0))
        call hmix(h, p%damagecount); call hmix(h, p%bob)
      end associate
    end do
    do pass = 1, 2
    n = th_next(0)
    do while (n /= 0)
      if (.not. th_dead(n) .and. (th_kind(n) == TK_MOBJ .eqv. pass == 1)) then
        m = th_idx(n)
        if (th_kind(n) == TK_MOBJ) then
          if (.not. mobjs(m)%removed) then
            associate (o => mobjs(m))
              call hmix(h, o%x); call hmix(h, o%y); call hmix(h, o%z); call hmix(h, o%angle)
              call hmix(h, o%state); call hmix(h, o%tics); call hmix(h, o%health); call hmix(h, o%flags)
              call hmix(h, o%momx); call hmix(h, o%momy); call hmix(h, o%momz); call hmix(h, o%type)
              call hmix(h, o%movedir); call hmix(h, o%movecount); call hmix(h, o%reactiontime)
              call hmix(h, o%lastseen)
              if (full) then
                call hmix(h, o%target); call hmix(h, o%threshold); call hmix(h, o%tracer)
              end if
            end associate
          end if
        else if (.not. movers(m)%removed .and. (full .or. (movers(m)%kind /= TK_FIREFLICKER .and. &
             .not. (movers(m)%kind == TK_PLAT .and. movers(m)%inactive)))) then
          call hmix(h, movers(m)%kind); call hmix(h, movers(m)%sector); call hmix(h, movers(m)%direction)
        end if
      end if
      n = th_next(n)
    end do
    end do
    do i = 0, numsectors - 1
      if (full) then
        call hmix(h, sectors(i)%floorheight); call hmix(h, sectors(i)%ceilingheight)
      else
        call hmix(h, shifta(sectors(i)%floorheight, 16)); call hmix(h, shifta(sectors(i)%ceilingheight, 16))
      end if
      call hmix(h, sectors(i)%lightlevel)
    end do
    G_StateHash = h
  end function
end module g_game
