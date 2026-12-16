! Types and global variables of the running game
module state
  use util
  implicit none
  public

  type mobj            ! an object, or a mover (kind > 0)
    type(mobj), pointer :: prev => null(), next => null()   ! order of creation
    integer :: kind = 0
    logical :: removed = .false.
    integer :: num = -1
    integer :: x = 0, y = 0, z = 0
    type(mobj), pointer :: snext => null(), sprev => null(), bnext => null(), bprev => null()
    integer :: angle = 0, sprite = 0, frame = 0
    integer :: subsec = 0, sec = 0
    integer :: floorz = 0, ceilingz = 0, radius = 0, height = 0
    integer :: momx = 0, momy = 0, momz = 0
    integer :: typ = 0, tics = 0, state = 0, flags = 0, health = 0
    integer :: movedir = 0, movecount = 0
    type(mobj), pointer :: target => null(), tracer => null()
    integer :: reactiontime = 0, threshold = 0
    integer :: player = -1
    integer :: lastlook = 0
    integer :: spx = 0, spy = 0, spang = 0, sptype = 0, spopt = 0   ! map entry
    ! movers
    integer :: mtype = 0, crush = 0, direction = 0, newspecial = 0, newflat = 0
    integer :: dest = 0, speed = 0, bottom = 0, top = 0, wait = 0, countdown = 0
    integer :: low = 0, high = 0, cnt = 0, status = 0, oldstatus = 0, tag = 0, olddir = 0
    integer :: minlight = 0, maxlight = 0, mintime = 0, maxtime = 0
    logical :: paused = .false.
  end type
  integer, parameter :: k_mobj = 0, k_door = 1, k_floor = 2, k_ceil = 3, k_plat = 4
  integer, parameter :: k_lightflash = 5, k_strobe = 6, k_glow = 7, k_fire = 8

  type mobjref
    type(mobj), pointer :: p => null()
  end type

  type ticcmd
    integer :: forward = 0, side = 0, turn = 0, consist = 0, chat = 0, buttons = 0
  end type

  type player_t
    type(mobj), pointer :: mo => null()
    integer :: life = 0                  ! 0 alive, 1 dead, 2 waiting to be reborn
    type(ticcmd) :: cmd
    integer :: viewz = 0, viewheight = 0, deltaviewheight = 0, bob = 0
    integer :: health = 0, armorpoints = 0, armortype = 0
    integer :: powers(0:5) = 0
    logical :: cards(0:5) = .false.
    logical :: backpack = .false.
    integer :: frags(0:3) = 0
    integer :: ready = 0, pending = 0
    logical :: owned(0:8) = .false.
    integer :: ammo(0:3) = 0, maxammo(0:3) = 0
    logical :: attackdown = .false., usedown = .false.
    integer :: cheats = 0
    integer :: refire = 0
    integer :: kills = 0, items = 0, secrets = 0
    logical :: hasmsg = .false.
    character(len=256) :: msg = ' '
    integer :: damagecount = 0, bonuscount = 0
    type(mobj), pointer :: attacker => null()
    integer :: extralight = 0, fixedcolormap = 0, colormap = 0
    integer :: psp_state(0:1) = 0, psp_tics(0:1) = 0, psp_x(0:1) = 0, psp_y(0:1) = 0
    logical :: didsecret = .false.
  end type
  integer, parameter :: cf_noclip = 1, cf_godmode = 2, cf_nomomentum = 4
  integer, parameter :: wp_fist = 0, wp_pistol = 1, wp_shotgun = 2, wp_chaingun = 3, wp_missile = 4, &
    wp_plasma = 5, wp_bfg = 6, wp_chainsaw = 7, wp_supershotgun = 8, wp_nochange = 10
  integer, parameter :: am_clip = 0, am_shell = 1, am_cell = 2, am_misl = 3, am_noammo = 5
  integer, parameter :: pw_invuln = 0, pw_strength = 1, pw_invis = 2, pw_ironfeet = 3, pw_allmap = 4, pw_infrared = 5

  type(player_t), save, target :: players(0:3)
  logical, save :: playeringame(0:3) = .false.

  ! map
  type sector_t
    integer :: floorh = 0, ceilh = 0, floorpic = 0, ceilpic = 0, light = 0, special = 0, tag = 0
    integer :: soundtraversed = 0
    type(mobj), pointer :: soundtarget => null()
    integer :: validcount = 0
    type(mobj), pointer :: things => null()
    type(mobj), pointer :: mover => null()
    integer :: firstline = 0, nlines = 0
    integer :: bbl = 0, bbr = 0, bbt = 0, bbb = 0     ! block range: columns l..r, rows b..t
    integer :: sx = 0, sy = 0                         ! centre
    integer :: drawn = 0                              ! renderer: last picture in which objects were added
  end type
  type line_t
    integer :: v1 = 0, v2 = 0, x1 = 0, y1 = 0, dx = 0, dy = 0
    integer :: flags = 0, special = 0, tag = 0
    integer :: side(0:1) = -1
    integer :: bleft = 0, bright = 0, btop = 0, bbottom = 0
    integer :: slope = 0                              ! 0 horizontal, 1 vertical, 2 rising, 3 falling
    integer :: front = -1, back = -1
    integer :: validcount = 0
  end type
  type side_t
    integer :: xoff = 0, yoff = 0, top = 0, bottom = 0, mid = 0, sector = 0
  end type
  type seg_t
    integer :: v1 = 0, v2 = 0, angle = 0, line = 0, side = 0, offset = 0, sidedef = 0, front = 0, back = -1
  end type
  type subsec_t
    integer :: n = 0, first = 0, sector = 0
  end type
  type node_t
    integer :: x = 0, y = 0, dx = 0, dy = 0
    integer :: bbox(0:3, 0:1) = 0                     ! top, bottom, left, right
    integer :: child(0:1) = 0
  end type
  integer, parameter :: ml_blocking = 1, ml_blockmonsters = 2, ml_twosided = 4, ml_dontpegtop = 8, &
    ml_dontpegbottom = 16, ml_secret = 32, ml_soundblock = 64, ml_dontdraw = 128, ml_mapped = 256
  integer, save :: numsectors = 0, numlines = 0, numsides = 0, numverts = 0, numsegs = 0, numsubs = 0, numnodes = 0
  type(sector_t), allocatable, save, target :: sectors(:)
  type(line_t), allocatable, save, target :: lines(:)
  type(side_t), allocatable, save, target :: sides(:)
  type(seg_t), allocatable, save, target :: segs(:)
  type(subsec_t), allocatable, save, target :: subs(:)
  type(node_t), allocatable, save, target :: nodes(:)
  integer, allocatable, save :: vx(:), vy(:)
  integer, allocatable, save :: seclines(:)
  integer, save :: totalseclines = 0
  integer, allocatable, save :: blockmap(:)           ! the lump as numbers, from 0
  integer, save :: bmaporgx = 0, bmaporgy = 0, bmapwidth = 0, bmapheight = 0, bmapcells = 0
  integer, allocatable, save :: reject(:)
  type(mobjref), allocatable, save :: blocklinks(:)
  integer, save :: validcount = 1

  type(mobj), target, save :: thinkhead

  ! game
  integer, parameter :: gs_level = 0, gs_intermission = 1, gs_finale = 2, gs_demoscreen = 3
  integer, parameter :: ga_nothing = 0, ga_loadlevel = 1, ga_newgame = 2, ga_loadgame = 3, ga_savegame = 4, &
    ga_playdemo = 5, ga_completed = 6, ga_victory = 7, ga_worlddone = 8, ga_screenshot = 9
  integer, save :: gamestate = gs_demoscreen, gameaction = ga_nothing, wipegamestate = gs_demoscreen
  integer, save :: gameepisode = 1, gamemap = 1, gameskill = 2
  integer, save :: gametic = 0, leveltime = 0
  logical, save :: paused = .false., menuactive = .false., automapactive = .false., viewactive = .false.
  logical, save :: netgame = .false., demoplayback = .false., demorecording = .false., usergame = .false.
  logical, save :: singledemo = .false., timingdemo = .false.
  integer, save :: deathmatch = 0
  logical, save :: respawnmonsters = .false., respawnparm = .false., fastparm = .false., nomonsters = .false.
  integer, save :: consoleplayer = 0, displayplayer = 0
  integer, save :: totalkills = 0, totalitems = 0, totalsecret = 0
  logical, save :: secretexit = .false.
  logical, save :: advancedemo = .false.
  integer, save :: timelimit = 0
  logical, save :: devparm = .false., nodraw = .false., checkmode = .false.

  integer, parameter :: ed_shareware = 0, ed_registered = 1, ed_retail = 2, ed_doom2 = 3
  integer, parameter :: gm_doom = 0, gm_doom2 = 1, gm_tnt = 2, gm_plutonia = 3, gm_chex = 4, gm_hacx = 5
  integer, parameter :: v_12 = 1, v_15 = 2, v_1666 = 3, v_17 = 4, v_18 = 5, v_19 = 6, v_hacx = 7, v_ultimate = 8, &
    v_final = 9, v_final2 = 10, v_chex = 11
  integer, save :: edition = ed_registered, mission = gm_doom, version = v_19
  integer, save :: skytexture = 0, skyflatnum = -1

  ! settings
  integer, save :: cfg_mouse = 5, cfg_sfxvol = 8, cfg_musvol = 8, cfg_messages = 1, cfg_blocks = 9, cfg_detail = 0, &
    cfg_channels = 8, cfg_gamma = 0, cfg_pitch = 0

  ! intermission parameters
  type wbplayer
    logical :: in = .false.
    integer :: kills = 0, items = 0, secrets = 0, time = 0, frags(0:3) = 0
  end type
  type wbstart_t
    integer :: epsd = 0, last = 0, next = 0, maxkills = 0, maxitems = 0, maxsecret = 0, partime = 0, pnum = 0
    logical :: didsecret = .false.
    type(wbplayer) :: plyr(0:3)
  end type
  type(wbstart_t), save :: wbs

  ! requests of menu, cheats and command line to the game flow
  integer, save :: d_skill = 2, d_episode = 1, d_map = 1
  integer, save :: saveslot = 0, loadslot = 0
  character(len=24), save :: savedescription = ' '
  character(len=:), allocatable, save :: savedir
  logical, save :: sendpause = .false., sendsave = .false., quit_wanted = .false., singleplaydemo = .false.
  logical, save :: want_title = .false.               ! the menu ended the game
  integer, save :: viewwidth = 288, viewheight = 144, viewwindowx = 16, viewwindowy = 12, detailshift = 0
  integer, save :: scaledviewwidth = 288              ! in pixels; viewwidth is half of it in low detail

  ! reports from the keyboard and the mouse
  type event_t
    integer :: kind = 0, a = 0, x = 0, y = 0          ! a: the key, or the buttons of the mouse
  end type
  integer, parameter :: ev_down = 1, ev_up = 2, ev_mouse = 3
  integer, parameter :: key_right = 174, key_left = 172, key_up = 173, key_down = 175, key_escape = 27, key_enter = 13, &
    key_tab = 9, key_f1 = 187, key_f2 = 188, key_f3 = 189, key_f4 = 190, key_f5 = 191, key_f6 = 192, key_f7 = 193, &
    key_f8 = 194, key_f9 = 195, key_f10 = 196, key_f11 = 215, key_f12 = 216, key_backspace = 127, key_pause = 255, &
    key_ctrl = 157, key_shift = 182, key_alt = 184
  logical, save :: setsizeneeded = .true.             ! a changed size of the view takes effect with the next picture

  ! requests from the simulation to the display modules (set by the modules themselves at start)
  procedure(player_proc), pointer, save :: on_player_spawned => null()
  procedure(plain_proc), pointer, save :: on_close_automap => null()
  procedure(plain_proc), pointer, save :: on_automap_closed => null()
  abstract interface
    subroutine player_proc(p)
      integer, intent(in) :: p
    end subroutine
  end interface

contains

  subroutine set_message(p, s)
    integer, intent(in) :: p
    character(len=*), intent(in) :: s
    players(p)%msg = s
    players(p)%hasmsg = .true.
  end subroutine

  logical function isdoom2()
    isdoom2 = edition == ed_doom2
  end function

  ! Subsector of a point (chapter 05 section 1.3)
  pure integer function point_on_node_side(x, y, n) result(s)
    integer, intent(in) :: x, y, n
    s = point_on_raw_side(x, y, nodes(n)%x, nodes(n)%y, nodes(n)%dx, nodes(n)%dy)
  end function

  ! R_PointOnSide: used for splits and wall pieces. 0 front, 1 back
  pure integer function point_on_raw_side(x, y, lx, ly, ldx, ldy) result(s)
    integer, intent(in) :: x, y, lx, ly, ldx, ldy
    integer :: dx, dy, l, r
    if (ldx == 0) then
      if (x <= lx) then
        s = merge(1, 0, ldy > 0)
      else
        s = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        s = merge(1, 0, ldx < 0)
      else
        s = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx
    dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      s = merge(1, 0, ieor(ldy, dx) < 0)
      return
    end if
    l = fmul(shifta(ldy, 16), dx)
    r = fmul(dy, shifta(ldx, 16))
    s = merge(0, 1, r < l)
  end function

  pure integer function point_in_subsector(x, y) result(n)
    integer, intent(in) :: x, y
    n = 0
    if (numnodes == 0) return
    n = numnodes - 1
    do while (iand(n, 32768) == 0)
      n = nodes(n)%child(point_on_node_side(x, y, n))
    end do
    n = iand(n, 32767)
  end function
end module state
