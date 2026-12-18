! Shared types and global state of the engine. Every other module uses this.
! Index conventions:
!   map arrays (vertexes, lines, sides, sectors, segs, subsectors, nodes) are 0-based like the map file,
!   -1 means "none".
!   objects (mobjs) are 1-based, 0 means "none". Slots are never reused within a level, so a
!   reference to a removed object keeps reading the values it had when removed (chapter 04 §1.3).
module doomdata
  use iso_fortran_env, only: int8, int16, int32, int64
  use fixed
  use gen_tables
  implicit none

  ! ---- game modes / versions ----
  integer, parameter :: GM_SHAREWARE = 1, GM_REGISTERED = 2, GM_RETAIL = 3, GM_COMMERCIAL = 4
  integer, parameter :: GV_19 = 6, GV_ULTIMATE = 8
  integer :: gamemode = GM_RETAIL
  integer :: gameversion = GV_ULTIMATE

  ! ---- game states and actions ----
  integer, parameter :: GS_LEVEL = 0, GS_INTERMISSION = 1, GS_FINALE = 2, GS_DEMOSCREEN = 3
  integer, parameter :: GA_NOTHING = 0, GA_LOADLEVEL = 1, GA_NEWGAME = 2, GA_LOADGAME = 3, GA_SAVEGAME = 4, &
       GA_PLAYDEMO = 5, GA_COMPLETED = 6, GA_VICTORY = 7, GA_WORLDDONE = 8, GA_SCREENSHOT = 9

  integer, parameter :: MAXPLAYERS = 4
  integer, parameter :: TICRATE = 35

  ! player states
  integer, parameter :: PST_LIVE = 0, PST_DEAD = 1, PST_REBORN = 2

  ! weapons
  integer, parameter :: WP_FIST = 0, WP_PISTOL = 1, WP_SHOTGUN = 2, WP_CHAINGUN = 3, WP_MISSILE = 4, &
       WP_PLASMA = 5, WP_BFG = 6, WP_CHAINSAW = 7, WP_SUPERSHOTGUN = 8, WP_NOCHANGE = 10
  integer, parameter :: AM_CLIP = 0, AM_SHELL = 1, AM_CELL = 2, AM_MISL = 3, AM_NOAMMO = 5
  ! powers
  integer, parameter :: PW_INVULNERABILITY = 0, PW_STRENGTH = 1, PW_INVISIBILITY = 2, PW_IRONFEET = 3, &
       PW_ALLMAP = 4, PW_INFRARED = 5
  integer, parameter :: INVULNTICS = 1050, INVISTICS = 2100, INFRATICS = 4200, IRONTICS = 2100
  ! cards
  integer, parameter :: IT_BLUECARD = 0, IT_YELLOWCARD = 1, IT_REDCARD = 2, IT_BLUESKULL = 3, &
       IT_YELLOWSKULL = 4, IT_REDSKULL = 5
  ! cheats bits
  integer, parameter :: CF_NOCLIP = 1, CF_GODMODE = 2, CF_NOMOMENTUM = 4
  ! command buttons
  integer, parameter :: BT_ATTACK = 1, BT_USE = 2, BT_CHANGE = 4, BT_WEAPONMASK = 56, BT_WEAPONSHIFT = 3, &
       BT_SPECIAL = 128, BTS_PAUSE = 1, BTS_SAVEGAME = 2, BTS_SAVEMASK = 28, BTS_SAVESHIFT = 2

  integer, parameter :: VIEWHEIGHT = 41 * FRACUNIT
  integer, parameter :: MAXRADIUS = 32 * FRACUNIT
  integer, parameter :: MAPBLOCKUNITS = 128
  integer, parameter :: MAPBLOCKSIZE = 128 * FRACUNIT
  integer, parameter :: MAPBLOCKSHIFT = 23
  integer, parameter :: MAXMOVE = 30 * FRACUNIT
  integer, parameter :: USERANGE = 64 * FRACUNIT
  integer, parameter :: MELEERANGE = 64 * FRACUNIT
  integer, parameter :: MISSILERANGE = 32 * 64 * FRACUNIT
  integer, parameter :: ONFLOORZ = MININT, ONCEILINGZ = MAXINT
  integer, parameter :: GRAVITY = FRACUNIT
  integer, parameter :: FLOATSPEED = 4 * FRACUNIT
  integer, parameter :: STOPSPEED = 4096
  integer, parameter :: FRICTION = 59392
  integer, parameter :: MAXHEALTH = 100

  ! ---- command ----
  type ticcmd_t
    integer :: forwardmove = 0, sidemove = 0, angleturn = 0, consistancy = 0, chatchar = 0, buttons = 0
  end type

  ! ---- objects ----
  type mobj_t
    integer :: x = 0, y = 0, z = 0
    integer :: snext = 0, sprev = 0          ! sector list links (object indices)
    integer :: bnext = 0, bprev = 0          ! block list links
    integer :: angle = 0
    integer :: sprite = 0, frame = 0         ! frame includes 32768 for full bright
    integer :: subsector = 0                 ! subsector index the object is linked in
    integer :: sector = 0                    ! sector of that subsector
    integer :: floorz = 0, ceilingz = 0
    integer :: radius = 0, height = 0
    integer :: momx = 0, momy = 0, momz = 0
    integer :: validcount = 0
    integer :: type = 0
    integer :: tics = 0, state = 0
    integer :: flags = 0
    integer :: health = 0
    integer :: movedir = 0, movecount = 0
    integer :: target = 0
    integer :: reactiontime = 0, threshold = 0
    integer :: player = 0                    ! 0 none, else player number + 1
    integer :: lastlook = 0
    integer :: tracer = 0
    integer :: sp_x = 0, sp_y = 0, sp_angle = 0, sp_type = 0, sp_options = 0   ! spawn point (map entry)
    integer :: lastseen = 0                  ! stealth variant: time last seen
    integer :: thinker = 0                   ! thinker node
    integer :: blockcell = -1                ! cell it is linked in (-1 none)
    logical :: removed = .false.
    logical :: insector = .false.
  end type
  type(mobj_t), allocatable :: mobjs(:)
  integer :: nummobjs = 0

  ! ---- movers ----
  integer, parameter :: TK_MOBJ = 1, TK_DOOR = 2, TK_FLOOR = 3, TK_CEILING = 4, TK_PLAT = 5, &
       TK_FIREFLICKER = 6, TK_LIGHTFLASH = 7, TK_STROBE = 8, TK_GLOW = 9
  type mover_t
    integer :: kind = 0
    integer :: type = 0, sector = 0, speed = 0, direction = 0
    integer :: topheight = 0, bottomheight = 0, crush = 0, tag = 0, olddirection = 0
    integer :: topwait = 0, topcountdown = 0
    integer :: newspecial = 0, texture = 0, floordestheight = 0
    integer :: low = 0, high = 0, wait = 0, count = 0, status = 0, oldstatus = 0
    integer :: minlight = 0, maxlight = 0, darktime = 0, brighttime = 0, maxtime = 0, mintime = 0
    integer :: thinker = 0
    logical :: inactive = .false.           ! paused (in stasis)
    logical :: removed = .false.
  end type
  type(mover_t), allocatable :: movers(:)
  integer :: nummovers = 0

  ! thinker list (node 0 is the head)
  integer, allocatable :: th_next(:), th_prev(:), th_kind(:), th_idx(:)
  logical, allocatable :: th_dead(:)
  integer :: numthnodes = 0

  ! ---- map ----
  type vertex_t
    integer :: x = 0, y = 0
  end type
  type sector_t
    integer :: floorheight = 0, ceilingheight = 0
    integer :: floorpic = 0, ceilingpic = 0
    integer :: lightlevel = 0, special = 0, tag = 0
    integer :: soundtraversed = 0            ! noise value 0,1,2
    integer :: soundtarget = 0
    integer :: noiseshot = 0                 ! stealth: id of the shot that last reached it
    integer :: blockbox(0:3) = 0             ! top,bottom,left,right (block numbers)
    integer :: soundorg_x = 0, soundorg_y = 0
    integer :: validcount = 0
    integer :: thinglist = 0                 ! first object in sector list
    integer :: specialdata = 0               ! attached mover (mover index), 0 none
    integer :: linecount = 0, firstline = 0  ! into linebuffer
    ! renderer may use these
    integer :: bbox(0:3) = 0
  end type
  type side_t
    integer :: textureoffset = 0, rowoffset = 0
    integer :: toptexture = 0, bottomtexture = 0, midtexture = 0
    integer :: sector = 0
  end type
  integer, parameter :: ST_HORIZONTAL = 0, ST_VERTICAL = 1, ST_POSITIVE = 2, ST_NEGATIVE = 3
  integer, parameter :: BOXTOP = 0, BOXBOTTOM = 1, BOXLEFT = 2, BOXRIGHT = 3
  type line_t
    integer :: v1 = 0, v2 = 0
    integer :: dx = 0, dy = 0
    integer :: flags = 0, special = 0, tag = 0
    integer :: sidenum(0:1) = -1
    integer :: bbox(0:3) = 0
    integer :: slopetype = 0
    integer :: frontsector = -1, backsector = -1
    integer :: validcount = 0
  end type
  integer, parameter :: ML_BLOCKING = 1, ML_BLOCKMONSTERS = 2, ML_TWOSIDED = 4, ML_DONTPEGTOP = 8, &
       ML_DONTPEGBOTTOM = 16, ML_SECRET = 32, ML_SOUNDBLOCK = 64, ML_DONTDRAW = 128, ML_MAPPED = 256
  type seg_t
    integer :: v1 = 0, v2 = 0
    integer :: offset = 0, angle = 0
    integer :: sidedef = 0, linedef = 0
    integer :: side = 0
    integer :: frontsector = 0, backsector = -1
  end type
  type subsector_t
    integer :: sector = 0, numlines = 0, firstline = 0
  end type
  type node_t
    integer :: x = 0, y = 0, dx = 0, dy = 0
    integer :: bbox(0:3, 0:1) = 0
    integer :: children(0:1) = 0
  end type

  integer :: numvertexes = 0, numsectors = 0, numsides = 0, numlines = 0, numsegs = 0, &
       numsubsectors = 0, numnodes = 0
  type(vertex_t), allocatable :: vertexes(:)
  type(sector_t), allocatable :: sectors(:)      ! (0:numsectors) ; index numsectors is the made-up sector
  type(side_t), allocatable :: sides(:)
  type(line_t), allocatable :: lines(:)
  type(seg_t), allocatable :: segs(:)
  type(subsector_t), allocatable :: subsectors(:)
  type(node_t), allocatable :: nodes(:)
  integer, allocatable :: linebuffer(:)          ! concatenated sector line lists (0-based)
  integer :: linebuffersize = 0
  integer(int8), allocatable :: rejectmatrix(:)  ! padded per chapter 03 §2.9
  integer :: rejectsize = 0
  ! blockmap
  integer, allocatable :: blockmaplump(:)        ! 0-based list of signed 16-bit values
  integer :: bmaporgx = 0, bmaporgy = 0, bmapwidth = 0, bmapheight = 0
  integer :: bmap_cells_alloc = 0
  integer, allocatable :: blocklinks(:)          ! (0:bmapwidth*bmapheight-1) first object
  ! map things
  integer, allocatable :: mapthings(:,:)         ! (5, n): x, y, angle, type, options
  integer :: nummapthings = 0

  ! player starts
  integer :: playerstarts(5, 0:3) = 0
  logical :: playerstart_set(0:3) = .false.
  integer :: deathmatchstarts(5, 10) = 0
  integer :: numdmstarts = 0

  ! ---- players ----
  type player_t
    integer :: mo = 0
    integer :: playerstate = PST_REBORN
    type(ticcmd_t) :: cmd
    integer :: viewz = 0, viewheight = 0, deltaviewheight = 0, bob = 0
    integer :: health = 0, armorpoints = 0, armortype = 0
    integer :: powers(0:5) = 0
    logical :: cards(0:5) = .false.
    logical :: backpack = .false.
    integer :: frags(0:3) = 0
    integer :: readyweapon = 0, pendingweapon = 0
    logical :: weaponowned(0:8) = .false.
    integer :: ammo(0:3) = 0, maxammo(0:3) = 0
    logical :: attackdown = .false., usedown = .false.
    integer :: cheats = 0, refire = 0
    integer :: killcount = 0, itemcount = 0, secretcount = 0
    character(len=:), allocatable :: message
    logical :: hasmessage = .false.
    integer :: damagecount = 0, bonuscount = 0
    integer :: attacker = 0
    integer :: extralight = 0, fixedcolormap = 0, colormap = 0
    integer :: psp_state(0:1) = 0, psp_tics(0:1) = 0, psp_sx(0:1) = 0, psp_sy(0:1) = 0
    logical :: didsecret = .false.
    logical :: turbomark = .false.
  end type
  type(player_t), target :: players(0:3)
  logical :: playeringame(0:3) = .false.
  integer :: consoleplayer = 0, displayplayer = 0
  integer, parameter :: PS_WEAPON = 0, PS_FLASH = 1

  ! ---- global game state ----
  integer :: gamestate = GS_DEMOSCREEN, gameaction = GA_NOTHING
  integer :: gameskill = 2, gameepisode = 1, gamemap = 1
  integer :: d_skill = 2, d_episode = 1, d_map = 1      ! for pending new game
  logical :: netgame = .false., solonet = .false.
  integer :: deathmatch = 0
  logical :: respawnparm = .false., fastparm = .false., nomonsters = .false.
  logical :: respawnmonsters = .false.
  logical :: paused = .false., menuactive = .false., usergame = .false.
  logical :: demoplayback = .false., demorecording = .false., singledemo = .false., timingdemo = .false.
  logical :: automapactive = .false., viewactive = .true.
  logical :: nodrawers = .false.
  integer :: leveltime = 0, gametic = 0
  integer :: totalkills = 0, totalitems = 0, totalsecret = 0
  integer :: levelstarttic = 0
  integer :: skytexture = 0, skyflatnum = -1
  integer :: oldskill_for_fast = 0
  logical :: secretexit = .false.
  integer :: validcount = 1
  integer :: ticdup = 1
  integer :: levelTimeCount = 0
  logical :: levelTimer = .false.
  integer :: timelimit = 0
  integer :: bodyqueslot = 0
  integer :: bodyque(0:31) = 0
  logical :: viewangleoffset_set = .false.
  integer :: viewangleoffset = 0
  logical :: devparm = .false.
  integer :: startepisode = 1, startmap = 1, startskill = 2
  logical :: autostart = .false.
  integer :: rndindex = 0, prndindex = 0
  integer :: wipegamestate = GS_DEMOSCREEN
  logical :: gamemap_has_map01 = .true.
  integer :: last_nextmap = 1            ! "unchanged" next map (chapter 01 §6.3)

  ! intermission info
  type wbplayer_t
    logical :: in = .false.
    integer :: skills = 0, sitems = 0, ssecret = 0, stime = 0
    integer :: frags(0:3) = 0
    integer :: score = 0
  end type
  type wbstart_t
    integer :: epsd = 0
    logical :: didsecret = .false.
    integer :: last = 0, next = 0
    integer :: maxkills = 0, maxitems = 0, maxsecret = 0, maxfrags = 0
    integer :: partime = 0
    integer :: pnum = 0
    type(wbplayer_t) :: plyr(0:3)
  end type
  type(wbstart_t) :: wminfo

  ! ---- texture / flat registry shared by game and renderer ----
  integer :: numtextures = 0
  character(len=8), allocatable :: texturenames(:)     ! 0-based
  integer, allocatable :: textureheight(:)             ! whole pixels
  integer, allocatable :: texturewidth(:)
  integer, allocatable :: texturetranslation(:)        ! animation: shown picture for texture number
  integer :: firstflat = 0, lastflat = -1, numflats = 0
  integer, allocatable :: flattranslation(:)           ! indexed by flat number (0-based); may be out of range for weird flats
  integer :: firstspritelump = 0, lastspritelump = -1, numspritelumps = 0

  ! ---- screen ----
  integer, parameter :: SCREENWIDTH = 320, SCREENHEIGHT = 200
  integer(int8) :: screen(0:SCREENWIDTH*SCREENHEIGHT-1) = 0_int8   ! color numbers 0..255 (as unsigned bytes)
  integer :: cur_palette = 0                 ! palette number to show 0..13
  integer :: usegamma = 0
  integer :: screenblocks = 9, detaillevel = 0
  logical :: setsizeneeded = .true.

  ! view of the current picture (set by the game before drawing)
  integer :: viewx = 0, viewy = 0, viewz = 0, viewangle = 0

  ! settings
  integer :: mouseSensitivity = 5, sfxVolume = 8, musicVolume = 8, showMessages = 1
  integer :: snd_channels = 8

  ! ---- switch buttons that return (chapter 08 §10); kept here because sounds come from them ----
  integer, parameter :: MAXBUTTONS = 16
  integer :: buttonlist_line(0:15) = -1, buttonlist_where(0:15) = 0, buttonlist_btexture(0:15) = 0
  integer :: buttonlist_btimer(0:15) = 0, buttonlist_sector(0:15) = -1

  ! ---- view window on the screen (set by the renderer's R_ExecuteSetViewSize) ----
  integer :: viewwindowx = 16, viewwindowy = 12   ! top-left screen pixel of the view
  integer :: scaledviewwidth = 288                ! width in screen pixels (V)
  integer :: viewheight_px = 144                  ! height in rows (H)
  integer :: detailshift = 0                      ! 0 high, 1 low

  ! ---- input events ----
  integer, parameter :: EV_KEYDOWN = 0, EV_KEYUP = 1, EV_MOUSE = 2, EV_JOYSTICK = 3
  type event_t
    integer :: type = 0, data1 = 0, data2 = 0, data3 = 0
  end type
  ! internal key codes: printable keys are their lower-case ASCII code
  integer, parameter :: KEY_RIGHTARROW = 174, KEY_LEFTARROW = 172, KEY_UPARROW = 173, KEY_DOWNARROW = 175
  integer, parameter :: KEY_ESCAPE = 27, KEY_ENTER = 13, KEY_TAB = 9, KEY_BACKSPACE = 127
  integer, parameter :: KEY_F1 = 187, KEY_F2 = 188, KEY_F3 = 189, KEY_F4 = 190, KEY_F5 = 191, KEY_F6 = 192, &
       KEY_F7 = 193, KEY_F8 = 194, KEY_F9 = 195, KEY_F10 = 196, KEY_F11 = 215, KEY_F12 = 216
  integer, parameter :: KEY_PAUSE = 255, KEY_EQUALS = 61, KEY_MINUS = 45
  integer, parameter :: KEY_RSHIFT = 182, KEY_RCTRL = 157, KEY_RALT = 184
  integer, parameter :: KEY_HOME = 199, KEY_END = 207, KEY_PGUP = 201, KEY_PGDN = 209, KEY_INS = 210, KEY_DEL = 211
  integer, parameter :: KEY_CAPSLOCK = 186, KEY_SCRLCK = 198, KEY_PRTSCR = 254

  ! ---- requests from menus to the game flow (handled by g_game) ----
  logical :: req_newgame = .false.          ! d_skill, d_episode, d_map set
  logical :: req_loadgame = .false.         ! req_slot
  logical :: req_savegame = .false.         ! req_slot, savedescription
  logical :: req_quit = .false.             ! program ends (after quit sound delay)
  logical :: req_starttitle = .false.       ! end game: back to the title loop
  logical :: req_cheat_zero = .false.       ! automap closed: feed key 0 to the cheats
  logical :: req_worlddone = .false.        ! intermission over: G_WorldDone
  character(len=256) :: savedir = "."
  integer :: req_slot = 0
  character(len=24) :: savedescription = ' '
  integer :: quickSaveSlot = -1
  logical :: local_body_created = .false.   ! set by play when the local player's body is created
  logical :: am_hides_view = .false.        ! mark "automap hides the view" (chapter 10 §0.5)


  ! ---- event queue (chapter 01 §2.1), filled by the platform layer, emptied by the game ----
  type(event_t) :: events(0:63)
  integer :: eventhead = 0, eventtail = 0
  ! ---- patch (chapter 15) values the UI may read ----
  character(len=8) :: deh_bgflat(10) = ['FLOOR4_8', 'SFLR6_1 ', 'MFLR8_4 ', 'MFLR8_3 ', 'SLIME16 ', 'RROCK14 ', &
       'RROCK07 ', 'RROCK17 ', 'RROCK13 ', 'RROCK19 ']   ! E1..E4, MAP06, MAP11, MAP20, MAP30, MAP15, MAP31
  character(len=8) :: deh_bgcastcall = 'BOSSBACK'
  character(len=16) :: cheat_mapseq = 'iddt'           ! automap cheat (patch name "Map cheat")
  abstract interface
    subroutine noarg_sub()
    end subroutine
  end interface
  procedure(noarg_sub), pointer :: fatal_cb => null()
contains

  ! ---- random numbers (chapter 02 §9) ----
  integer function P_Random()
    prndindex = iand(prndindex + 1, 255)
    P_Random = rndtable(prndindex)
  end function
  integer function M_Random()
    rndindex = iand(rndindex + 1, 255)
    M_Random = rndtable(rndindex)
  end function
  subroutine M_ClearRandom()
    rndindex = 0; prndindex = 0
  end subroutine

  ! ---- angles and distance (chapter 02 §5, §6) ----
  integer function SlopeDiv(num, den)
    integer, intent(in) :: num, den
    integer(int64) :: n, d, a
    d = u32(den)
    if (d < 512_int64) then
      SlopeDiv = SLOPERANGE
      return
    end if
    n = iand(u32(num) * 8_int64, 4294967295_int64)
    a = n / (d / 256_int64)
    if (a > SLOPERANGE) a = SLOPERANGE
    SlopeDiv = int(a)
  end function

  integer function R_PointToAngle2(x1, y1, x2, y2)
    integer, intent(in) :: x1, y1, x2, y2
    integer :: x, y
    x = x2 - x1
    y = y2 - y1
    if (x == 0 .and. y == 0) then
      R_PointToAngle2 = 0
      return
    end if
    if (x >= 0) then
      if (y >= 0) then
        if (x > y) then
          R_PointToAngle2 = tantoangle(SlopeDiv(y, x))
        else
          R_PointToAngle2 = ANG90 - 1 - tantoangle(SlopeDiv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          R_PointToAngle2 = -tantoangle(SlopeDiv(y, x))
        else
          R_PointToAngle2 = ANG270 + tantoangle(SlopeDiv(x, y))
        end if
      end if
    else
      x = -x
      if (y >= 0) then
        if (x > y) then
          R_PointToAngle2 = ANG180 - 1 - tantoangle(SlopeDiv(y, x))
        else
          R_PointToAngle2 = ANG90 + tantoangle(SlopeDiv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          R_PointToAngle2 = ANG180 + tantoangle(SlopeDiv(y, x))
        else
          R_PointToAngle2 = ANG270 - 1 - tantoangle(SlopeDiv(x, y))
        end if
      end if
    end if
  end function

  integer function P_AproxDistance(dx0, dy0)
    integer, intent(in) :: dx0, dy0
    integer :: dx, dy
    dx = abs(dx0); dy = abs(dy0)
    if (dx < dy) then
      P_AproxDistance = dx + dy - shifta(dx, 1)
    else
      P_AproxDistance = dx + dy - shifta(dy, 1)
    end if
  end function

  integer function finecosine(i)
    integer, intent(in) :: i
    finecosine = finesine(i + 2048)
  end function

  ! ---- stealth variant §1: visibility of a player, 0..18 ----
  integer function P_Visibility(pnum)
    integer, intent(in) :: pnum
    integer :: mo, l, v
    mo = players(pnum)%mo
    if (mo <= 0) then
      P_Visibility = 0
      return
    end if
    l = sectors(mobjs(mo)%sector)%lightlevel
    l = max(0, min(255, l))
    v = l / 16 + 8 * players(pnum)%extralight
    if (players(pnum)%cmd%forwardmove /= 0 .or. players(pnum)%cmd%sidemove /= 0) v = v + 3
    if (iand(mobjs(mo)%flags, MF_SHADOWED) /= 0) v = v - 6
    P_Visibility = max(0, min(18, v))
  end function

  integer function P_SightRange(pnum)
    integer, intent(in) :: pnum
    integer :: v
    v = P_Visibility(pnum)
    if (v <= 2) then
      P_SightRange = 0
    else
      P_SightRange = 96 * (v - 2) * FRACUNIT
    end if
  end function

  ! fatal error
  subroutine I_Error(msg)
    character(len=*), intent(in) :: msg
    write(0, '(a)') trim(msg)
    call fatal_hook()
    error stop 1
  end subroutine

  subroutine fatal_hook()
    ! a recording being made is written by the game module through this hook
    if (associated(fatal_cb)) call fatal_cb()
  end subroutine

  ! integer to string
  function itoa(i) result(s)
    integer, intent(in) :: i
    character(len=:), allocatable :: s
    character(len=16) :: b
    write(b, '(i0)') i
    s = trim(b)
  end function

  function upper(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    r = s
    do i = 1, len(s)
      c = iachar(s(i:i))
      if (c >= 97 .and. c <= 122) r(i:i) = achar(c - 32)
    end do
  end function

  function lower(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    r = s
    do i = 1, len(s)
      c = iachar(s(i:i))
      if (c >= 65 .and. c <= 90) r(i:i) = achar(c + 32)
    end do
  end function

  integer function ub(b)
    integer(int8), intent(in) :: b
    ub = iand(int(b), 255)
  end function
  ! adds an input report to the ring of 64 (chapter 01 §2.1; no overflow protection)
  subroutine D_PostEvent(ev)
    type(event_t), intent(in) :: ev
    events(eventhead) = ev
    eventhead = iand(eventhead + 1, 63)
  end subroutine
end module doomdata
