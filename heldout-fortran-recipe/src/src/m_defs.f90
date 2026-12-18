! Shared game state: objects, players, map, movers.
module m_defs
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_fixed
  implicit none

  integer, parameter :: MAXPLAYERS = 4
  integer(int32), parameter :: MAXRADIUS = 32*FRACUNIT, MAXMOVE = 30*FRACUNIT
  integer(int32), parameter :: GRAVITY = FRACUNIT, VIEWHEIGHT = 41*FRACUNIT
  integer(int32), parameter :: MAPBLOCKUNITS = 128, MAPBLOCKSIZE = 128*FRACUNIT, MAPBLOCKSHIFT = 23
  integer(int32), parameter :: MAPBTOFRAC = 7
  integer(int32), parameter :: USERANGE = 64*FRACUNIT, MELEERANGE = 64*FRACUNIT, MISSILERANGE = 32*64*FRACUNIT
  integer(int32), parameter :: FLOATSPEED = 4*FRACUNIT, STOPSPEED = 4096, FRICTION = 59392
  integer(int32), parameter :: ONFLOORZ = MININT, ONCEILINGZ = MAXINT

  ! player states
  integer, parameter :: PST_LIVE = 0, PST_DEAD = 1, PST_REBORN = 2
  ! cheats
  integer, parameter :: CF_NOCLIP = 1, CF_GODMODE = 2, CF_NOMOMENTUM = 4
  ! powers
  integer, parameter :: PW_INVULN = 1, PW_STRENGTH = 2, PW_INVIS = 3, PW_IRONFEET = 4, PW_ALLMAP = 5, PW_INFRARED = 6
  integer, parameter :: INVULNTICS = 1050, INVISTICS = 2100, INFRATICS = 4200, IRONTICS = 2100
  ! weapons
  integer, parameter :: WP_FIST = 0, WP_PISTOL = 1, WP_SHOTGUN = 2, WP_CHAINGUN = 3, WP_MISSILE = 4, WP_PLASMA = 5, &
       WP_BFG = 6, WP_CHAINSAW = 7, WP_SUPERSHOTGUN = 8, WP_NOCHANGE = 10
  integer, parameter :: AM_CLIP = 0, AM_SHELL = 1, AM_CELL = 2, AM_MISL = 3, AM_NOAMMO = 5
  integer, parameter :: BT_ATTACK = 1, BT_USE = 2, BT_CHANGE = 4, BT_WEAPONMASK = 56, BT_WEAPONSHIFT = 3, &
       BT_SPECIAL = 128, BT_SPECIALMASK = 3, BTS_PAUSE = 1, BTS_SAVEGAME = 2, BTS_SAVEMASK = 28, BTS_SAVESHIFT = 2
  integer, parameter :: PS_WEAPON = 1, PS_FLASH = 2

  ! editions / games
  integer, parameter :: ED_SHAREWARE = 0, ED_REGISTERED = 1, ED_RETAIL = 2, ED_COMMERCIAL = 3
  integer, parameter :: GV_12 = 1, GV_15 = 2, GV_1666 = 3, GV_17 = 4, GV_18 = 5, GV_19 = 6, GV_HACX = 7, &
       GV_ULTIMATE = 8, GV_FINAL = 9, GV_FINAL2 = 10, GV_CHEX = 11

  type :: ticcmd_t
    integer(int32) :: forwardmove = 0, sidemove = 0, angleturn = 0, consistancy = 0, chatchar = 0, buttons = 0
  end type

  type :: mapthing_t
    integer(int32) :: x = 0, y = 0, angle = 0, type = 0, options = 0
  end type

  type :: mobj_t
    integer(int32) :: x = 0, y = 0, z = 0
    integer :: snext = 0, sprev = 0, bnext = 0, bprev = 0
    integer(int32) :: angle = 0
    integer :: sprite = 0, frame = 0
    integer :: subsector = 0
    integer(int32) :: floorz = 0, ceilingz = 0, radius = 0, height = 0
    integer(int32) :: momx = 0, momy = 0, momz = 0
    integer :: validcount = 0
    integer :: type = 0
    integer :: tics = 0, state = 0
    integer(int32) :: flags = 0
    integer(int32) :: health = 0
    integer :: movedir = 0, movecount = 0
    integer :: target = 0
    integer :: reactiontime = 0, threshold = 0
    integer :: player = -1          ! player number or -1
    integer :: lastlook = 0
    type(mapthing_t) :: spawnpoint
    integer :: tracer = 0
    integer :: thinker = 0
    logical :: removed = .false.
    logical :: inuse = .false.
  end type

  type :: pspdef_t
    integer :: state = 0            ! 0 = empty
    integer :: tics = 0
    integer(int32) :: sx = 0, sy = 0
  end type

  type :: player_t
    integer :: mo = 0
    integer :: playerstate = 0
    type(ticcmd_t) :: cmd
    integer(int32) :: viewz = 0, viewheight = 0, deltaviewheight = 0, bob = 0
    integer(int32) :: health = 0, armorpoints = 0, armortype = 0
    integer :: powers(6) = 0
    logical :: cards(6) = .false.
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
    type(pspdef_t) :: psprites(2)
    logical :: didsecret = .false.
  end type

  type :: vertex_t
    integer(int32) :: x = 0, y = 0
  end type

  type :: sector_t
    integer(int32) :: floorheight = 0, ceilingheight = 0
    integer :: floorpic = 0, ceilingpic = 0
    integer :: lightlevel = 0, special = 0, tag = 0
    integer :: soundtraversed = 0, soundtarget = 0
    integer :: blockbox(4) = 0        ! top, bottom, left, right
    integer(int32) :: sox = 0, soy = 0  ! sound origin
    integer :: validcount = 0
    integer :: thinglist = 0
    integer :: specialdata = 0
    integer :: linecount = 0, lines = 0   ! offset into linebuffer
  end type

  type :: side_t
    integer(int32) :: textureoffset = 0, rowoffset = 0
    integer :: toptexture = 0, bottomtexture = 0, midtexture = 0
    integer :: sector = 0
  end type

  integer, parameter :: ST_HORIZONTAL = 0, ST_VERTICAL = 1, ST_POSITIVE = 2, ST_NEGATIVE = 3
  integer, parameter :: BOXTOP = 1, BOXBOTTOM = 2, BOXLEFT = 3, BOXRIGHT = 4

  type :: line_t
    integer :: v1 = 0, v2 = 0
    integer(int32) :: dx = 0, dy = 0
    integer :: flags = 0, special = 0, tag = 0
    integer :: sidenum(2) = -1
    integer(int32) :: bbox(4) = 0
    integer :: slopetype = 0
    integer :: frontsector = -1, backsector = -1
    integer :: validcount = 0
  end type

  type :: seg_t
    integer :: v1 = 0, v2 = 0
    integer(int32) :: offset = 0, angle = 0
    integer :: sidedef = 0, linedef = 0, side = 0
    integer :: frontsector = -1, backsector = -1
  end type

  type :: subsector_t
    integer :: sector = 0, numlines = 0, firstline = 0
  end type

  type :: node_t
    integer(int32) :: x = 0, y = 0, dx = 0, dy = 0
    integer(int32) :: bbox(4, 2) = 0
    integer :: children(2) = 0
  end type

  ! movers
  integer, parameter :: TK_MOBJ = 1, TK_CEILING = 2, TK_DOOR = 3, TK_FLOOR = 4, TK_PLAT = 5, &
       TK_FLASH = 6, TK_STROBE = 7, TK_GLOW = 8, TK_FIRE = 9
  type :: mover_t
    integer :: kind = 0
    integer :: type = 0, sector = 0
    integer(int32) :: speed = 0
    integer :: crush = 0
    integer :: direction = 0, olddirection = 0, tag = 0
    integer(int32) :: bottomheight = 0, topheight = 0     ! ceiling
    integer(int32) :: topwait = 0, topcountdown = 0      ! door
    integer :: newspecial = 0, texture = 0               ! floor
    integer(int32) :: floordestheight = 0
    integer(int32) :: low = 0, high = 0                  ! plat
    integer :: wait = 0, count = 0, status = 0, oldstatus = 0
    integer :: minlight = 0, maxlight = 0, maxtime = 0, mintime = 0, darktime = 0, brighttime = 0  ! lights
    integer :: thinker = 0
    logical :: active = .true.      ! false when paused (thinker function cleared)
    logical :: removed = .false.
  end type

  ! ---------------------------------------------------------------- global state
  ! objects
  type(mobj_t), allocatable :: mo(:)
  integer :: nmo = 0
  ! movers
  type(mover_t), allocatable :: mv(:)
  integer :: nmv = 0
  ! thinker list (order of creation)
  integer, allocatable :: th_next(:), th_prev(:), th_kind(:), th_ref(:)
  logical, allocatable :: th_removed(:)
  integer :: nth = 0
  integer :: th_head = 0     ! sentinel node index 0 is not used; head/tail tracked
  integer :: th_tail = 0

  type(player_t) :: players(0:3)
  logical :: playeringame(0:3) = .false.
  integer :: consoleplayer = 0, displayplayer = 0
  type(mapthing_t) :: playerstarts(0:3)
  logical :: playerstart_set(0:3) = .false.
  type(mapthing_t) :: deathmatchstarts(0:9)
  integer :: numdeathmatchstarts = 0

  ! map
  integer :: numvertexes = 0, numsectors = 0, numsides = 0, numlines = 0, numsegs = 0, numsubsectors = 0, numnodes = 0
  type(vertex_t), allocatable :: vertexes(:)
  type(sector_t), allocatable :: sectors(:)     ! 0..numsectors (last one is the made-up sector)
  type(side_t), allocatable :: sides(:)
  type(line_t), allocatable :: lines(:)
  type(seg_t), allocatable :: segs(:)
  type(subsector_t), allocatable :: subsectors(:)
  type(node_t), allocatable :: nodes(:)
  integer, allocatable :: linebuffer(:)
  integer :: totallinebuffer = 0
  integer(int8), allocatable :: rejectmatrix(:)
  integer :: rejectlen = 0
  integer, allocatable :: blockmaplump(:)
  integer :: blockmapofs = 4
  integer :: bmapwidth = 0, bmapheight = 0
  integer(int32) :: bmaporgx = 0, bmaporgy = 0
  integer, allocatable :: blocklinks(:)
  integer :: nblocklinks = 0
  integer :: validcount = 1

  ! game
  integer :: gameskill = 2, gameepisode = 1, gamemap = 1
  integer :: gamemode = ED_COMMERCIAL, gameversion = GV_19
  logical :: is_doom2 = .true.
  logical :: netgame = .false., deathmatch_any = .false.
  integer :: deathmatch = 0
  logical :: respawnmonsters = .false., fastparm = .false., nomonsters = .false., respawnparm = .false.
  logical :: demoplayback = .false., demorecording = .false.
  logical :: paused = .false.
  integer :: leveltime = 0, gametic = 0
  integer :: totalkills = 0, totalitems = 0, totalsecret = 0
  integer :: wminfo_maxfrags = 0, wminfo_partime = 0
  logical :: exit_pending = .false., secretexit = .false.
  integer :: levelTimeCount = 0
  logical :: levelTimer = .false.
  integer :: skytexture = 0
  logical :: menuactive = .false.
  logical :: automapactive = .false.
  logical :: viewactive = .true.
  logical :: st_restart = .false.

  ! results that outlive rules (chapter 05 0.2)
  integer :: tmthing = 0
  integer(int32) :: tmx = 0, tmy = 0, tmflags = 0
  integer(int32) :: tmbbox(4) = 0
  integer(int32) :: tmfloorz = 0, tmceilingz = 0, tmdropoffz = 0
  integer :: ceilingline = -1
  integer, allocatable :: spechit(:)
  integer :: numspechit = 0
  logical :: floatok = .false.
  integer(int32) :: opentop = 0, openbottom = 0, openrange = 0, lowfloor = 0
  integer(int32) :: attackrange = 0
  integer :: linetarget = 0
  logical :: onground = .false.
  ! crush state
  logical :: crushchange = .false., nofit = .false.
  logical :: in_change_sector = .false.

  ! misc
  integer :: bodyque(0:31) = 0
  integer :: bodyqueslot = 0
  integer :: itemrespawnque(0:127)
  integer :: itemrespawntime(0:127)
  type(mapthing_t) :: itemrespawnmt(0:127)
  integer :: iquehead = 0, iquetail = 0
  integer :: braintargets(0:31) = 0
  integer :: numbraintargets = 0, braintargeton = 0
  integer :: brain_easy = 0

  ! texture / flat info needed by the game
  integer :: numtextures = 0
  character(len=8), allocatable :: texname(:)
  integer, allocatable :: texheight(:), texwidth(:)
  integer, allocatable :: texturetranslation(:)
  integer :: numflats = 0, firstflat = 0
  integer, allocatable :: flattranslation(:)
  integer :: skyflatnum = -1

  ! switches that return (chapter 08 section 10)
  integer, parameter :: MAXBUTTONS = 16
  integer :: btn_line(MAXBUTTONS) = -1, btn_where(MAXBUTTONS) = 0, btn_texture(MAXBUTTONS) = 0
  integer :: btn_timer(MAXBUTTONS) = 0, btn_sector(MAXBUTTONS) = -1
  ! sound origin codes: 0 nowhere, >0 object, -1-s sector s, -1000000-k switch place k (0-based)
  integer, parameter :: SO_SWITCHBASE = -1000000
contains

  subroutine fatal(msg)
    character(len=*), intent(in) :: msg
    write(0, '(a)') trim(msg)
    call fatal_hook()
    error stop 1
  end subroutine

  subroutine fatal_hook()
    ! filled in by the game: write a recording that is being made
    external :: game_on_fatal
    call game_on_fatal()
  end subroutine

end module m_defs
