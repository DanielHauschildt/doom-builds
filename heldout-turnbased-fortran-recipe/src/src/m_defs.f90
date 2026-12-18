! Constants, derived types and ALL shared global game state.
! Conventions (see docs/ARCH.md "API reference"):
!  - Map element arrays (vertexes, sectors, sides, lines, segs, subsectors, nodes) are 0-BASED, with the numbers of the map
!    file; "none" is -1 for them.
!  - Objects (mobjs), thinkers and movers are 1-BASED pools; "none" is 0.
!  - Players are 0..3; a mobj's %player is 0 for none, else player number + 1.
module m_defs
  use iso_fortran_env, only: int8, int16, int32, int64
  use gen_tables
  use m_fixed
  implicit none
  public

  ! ------------------------------------------------------------------ general constants
  integer(int32), parameter :: MAXPLAYERS = 4
  integer(int32), parameter :: TICRATE = 35

  ! editions (gamemode), 16.1
  integer(int32), parameter :: GM_SHAREWARE = 0, GM_REGISTERED = 1, GM_RETAIL = 2, GM_COMMERCIAL = 3, GM_INDETERMINATE = 4
  ! games (gamemission): Chex counts as Doom and Hacx as Doom II unless a rule names them
  integer(int32), parameter :: GAME_DOOM = 0, GAME_DOOM2 = 1, GAME_TNT = 2, GAME_PLUTONIA = 3, GAME_CHEX = 4, GAME_HACX = 5
  ! versions, in the order of 16.1 so that "before"/"from on" are integer comparisons
  integer(int32), parameter :: GV_1_2 = 1, GV_1_5 = 2, GV_1_666 = 3, GV_1_7 = 4, GV_1_8 = 5, GV_1_9 = 6, GV_HACX = 7, &
                               GV_ULTIMATE = 8, GV_FINAL = 9, GV_FINAL2 = 10, GV_CHEX = 11

  ! game states (phase), 01
  integer(int32), parameter :: GS_LEVEL = 0, GS_INTERMISSION = 1, GS_FINALE = 2, GS_DEMOSCREEN = 3
  ! pending changes (gameaction), 01 sec. 3.2
  integer(int32), parameter :: GA_NOTHING = 0, GA_LOADLEVEL = 1, GA_NEWGAME = 2, GA_LOADGAME = 3, GA_SAVEGAME = 4, &
                               GA_PLAYDEMO = 5, GA_COMPLETED = 6, GA_VICTORY = 7, GA_WORLDDONE = 8, GA_SCREENSHOT = 9
  ! skills
  integer(int32), parameter :: SK_BABY = 0, SK_EASY = 1, SK_MEDIUM = 2, SK_HARD = 3, SK_NIGHTMARE = 4

  ! ------------------------------------------------------------------ fixed / map constants
  integer(int32), parameter :: MAPBLOCKUNITS = 128
  integer(int32), parameter :: MAPBLOCKSIZE = MAPBLOCKUNITS * FRACUNIT
  integer(int32), parameter :: MAPBLOCKSHIFT = FRACBITS + 7
  integer(int32), parameter :: MAPBMASK = MAPBLOCKSIZE - 1
  integer(int32), parameter :: MAPBTOFRAC = MAPBLOCKSHIFT - FRACBITS
  integer(int32), parameter :: MAXRADIUS = 32 * FRACUNIT
  integer(int32), parameter :: GRAVITY = FRACUNIT
  integer(int32), parameter :: MAXMOVE = 30 * FRACUNIT
  integer(int32), parameter :: STOPSPEED = 4096
  integer(int32), parameter :: FRICTION = int(z'E800', int32)
  integer(int32), parameter :: VIEWHEIGHT = 41 * FRACUNIT
  integer(int32), parameter :: USERANGE = 64 * FRACUNIT
  integer(int32), parameter :: MELEERANGE = 64 * FRACUNIT
  integer(int32), parameter :: MISSILERANGE = 32 * 64 * FRACUNIT
  integer(int32), parameter :: FLOATSPEED = 4 * FRACUNIT
  integer(int32), parameter :: ONFLOORZ = MININT      ! p_spawnmobj z: on the floor
  integer(int32), parameter :: ONCEILINGZ = MAXINT    ! p_spawnmobj z: at the ceiling
  integer(int32), parameter :: MAXHEALTH = 100
  ! bounding box indices
  integer(int32), parameter :: BOXTOP = 0, BOXBOTTOM = 1, BOXLEFT = 2, BOXRIGHT = 3
  ! line flags (03 sec. 2.2)
  integer(int32), parameter :: ML_BLOCKING = 1, ML_BLOCKMONSTERS = 2, ML_TWOSIDED = 4, ML_DONTPEGTOP = 8, &
                               ML_DONTPEGBOTTOM = 16, ML_SECRET = 32, ML_SOUNDBLOCK = 64, ML_DONTDRAW = 128, ML_MAPPED = 256
  ! line slope types (03 sec. 2.2)
  integer(int32), parameter :: ST_HORIZONTAL = 0, ST_VERTICAL = 1, ST_POSITIVE = 2, ST_NEGATIVE = 3
  ! node child flag (03 sec. 2.7)
  integer(int32), parameter :: NF_SUBSECTOR = 32768
  ! thing options (03 sec. 2.1)
  integer(int32), parameter :: MTF_EASY = 1, MTF_NORMAL = 2, MTF_HARD = 4, MTF_AMBUSH = 8, MTF_NOTSINGLE = 16

  ! ------------------------------------------------------------------ player constants
  integer(int32), parameter :: PST_LIVE = 0, PST_DEAD = 1, PST_REBORN = 2          ! life
  integer(int32), parameter :: PS_WEAPON = 0, PS_FLASH = 1, NUMPSPRITES = 2         ! psprites index
  integer(int32), parameter :: PW_INVULNERABILITY = 0, PW_STRENGTH = 1, PW_INVISIBILITY = 2, PW_IRONFEET = 3, &
                               PW_ALLMAP = 4, PW_INFRARED = 5, NUMPOWERS = 6
  integer(int32), parameter :: INVULNTICS = 30 * TICRATE, INVISTICS = 60 * TICRATE, INFRATICS = 120 * TICRATE, &
                               IRONTICS = 60 * TICRATE
  integer(int32), parameter :: IT_BLUECARD = 0, IT_YELLOWCARD = 1, IT_REDCARD = 2, IT_BLUESKULL = 3, &
                               IT_YELLOWSKULL = 4, IT_REDSKULL = 5, NUMCARDS = 6
  integer(int32), parameter :: WP_NOCHANGE = 10                                     ! next weapon "none"
  integer(int32), parameter :: AM_CLIP = 0, AM_SHELL = 1, AM_CELL = 2, AM_MISL = 3, NUMAMMO = 4, AM_NOAMMO = 5
  integer(int32), parameter :: maxammo_default(0:3) = [200, 50, 300, 50]
  integer(int32), parameter :: clipammo(0:3) = [10, 4, 20, 1]
  integer(int32), parameter :: CF_NOCLIP = 1, CF_GODMODE = 2, CF_NOMOMENTUM = 4      ! player cheats
  ! command buttons (04 sec. 9.1, 01 sec. 2.4, variant sec. 3.2)
  integer(int32), parameter :: BT_ATTACK = 1, BT_USE = 2, BT_CHANGE = 4, BT_WEAPONMASK = 56, BT_WEAPONSHIFT = 3, &
                               BT_WAIT = 64, BT_SPECIAL = 128, BT_SPECIALMASK = 3, BTS_PAUSE = 1, BTS_SAVEGAME = 2, &
                               BTS_SAVEMASK = 28, BTS_SAVESHIFT = 2

  ! ------------------------------------------------------------------ monster directions (06 sec. 0.2)
  integer(int32), parameter :: DI_EAST = 0, DI_NORTHEAST = 1, DI_NORTH = 2, DI_NORTHWEST = 3, DI_WEST = 4, &
                               DI_SOUTHWEST = 5, DI_SOUTH = 6, DI_SOUTHEAST = 7, DI_NODIR = 8

  ! ------------------------------------------------------------------ movers (08)
  ! door types, 08 sec. 5.2 (numbers as in the spec)
  integer(int32), parameter :: DR_NORMAL = 0, DR_CLOSE30THENOPEN = 1, DR_CLOSE = 2, DR_OPEN = 3, &
                               DR_RAISEIN5MINS = 4, DR_BLAZERAISE = 5, DR_BLAZEOPEN = 6, DR_BLAZECLOSE = 7
  ! floor types, 08 sec. 6.2
  integer(int32), parameter :: FL_LOWERFLOOR = 0, FL_LOWERFLOORTOLOWEST = 1, FL_TURBOLOWER = 2, FL_RAISEFLOOR = 3, &
                               FL_RAISEFLOORTONEAREST = 4, FL_RAISETOTEXTURE = 5, FL_LOWERANDCHANGE = 6, &
                               FL_RAISEFLOOR24 = 7, FL_RAISEFLOOR24ANDCHANGE = 8, FL_RAISEFLOORCRUSH = 9, &
                               FL_RAISEFLOORTURBO = 10, FL_DONUTRAISE = 11, FL_RAISEFLOOR512 = 12
  ! stairs, 08 sec. 6.3
  integer(int32), parameter :: STAIRS_BUILD8 = 0, STAIRS_TURBO16 = 1
  ! ceiling types, 08 sec. 7.1
  integer(int32), parameter :: CL_LOWERTOFLOOR = 0, CL_RAISETOHIGHEST = 1, CL_LOWERANDCRUSH = 2, &
                               CL_CRUSHANDRAISE = 3, CL_FASTCRUSHANDRAISE = 4, CL_SILENTCRUSHANDRAISE = 5
  ! lift (plat) types and phases, 08 sec. 8.1
  integer(int32), parameter :: PL_PERPETUALRAISE = 0, PL_DOWNWAITUPSTAY = 1, PL_RAISEANDCHANGE = 2, &
                               PL_RAISETONEARESTANDCHANGE = 3, PL_BLAZEDWUS = 4
  integer(int32), parameter :: PLAT_UP = 0, PLAT_DOWN = 1, PLAT_WAITING = 2, PLAT_INSTASIS = 3
  ! result of moving a plane
  integer(int32), parameter :: RES_OK = 0, RES_CRUSHED = 1, RES_PASTDEST = 2
  ! limits
  integer(int32), parameter :: MAXCEILINGS = 30, MAXPLATS = 30, MAXBUTTONS = 16, BUTTONTIME = 35
  integer(int32), parameter :: MAXLINEANIMS = 64, BODYQUESIZE = 32, ITEMQUESIZE = 128, MAX_DM_STARTS = 10
  integer(int32), parameter :: VDOORSPEED = 2 * FRACUNIT, VDOORWAIT = 150
  integer(int32), parameter :: FLOORSPEED = FRACUNIT, CEILSPEED = FRACUNIT, PLATSPEED = FRACUNIT, PLATWAIT = 3
  ! switch wall part
  integer(int32), parameter :: SW_TOP = 0, SW_MIDDLE = 1, SW_BOTTOM = 2

  ! ------------------------------------------------------------------ thinkers
  integer(int32), parameter :: TH_REMOVED = 0, TH_MOBJ = 1, TH_DOOR = 2, TH_FLOOR = 3, TH_CEILING = 4, TH_PLAT = 5, &
                               TH_LIGHTFLASH = 6, TH_STROBE = 7, TH_GLOW = 8, TH_FIREFLICKER = 9

  ! ================================================================== types: map
  type :: vertex_t
    integer(int32) :: x = 0, y = 0          ! fixed
  end type vertex_t

  type :: sector_t
    integer(int32) :: floorheight = 0, ceilingheight = 0   ! fixed
    integer(int32) :: floorpic = 0, ceilingpic = 0         ! flat numbers
    integer(int32) :: lightlevel = 0
    integer(int32) :: special = 0, tag = 0
    integer(int32) :: soundtraversed = 0     ! noise value (06 sec. 1), 0..2
    integer(int32) :: soundtarget = 0        ! mobj that the sector heard, 0 none
    integer(int32) :: blockbox(0:3) = 0      ! block range (03 sec. 2.8), BOXTOP.. indices
    integer(int32) :: soundorg_x = 0, soundorg_y = 0   ! center (03 sec. 2.8), z is 0
    integer(int32) :: validcount = 0
    integer(int32) :: thinglist = 0          ! first mobj in the sector list, 0 none
    integer(int32) :: specialdata = 0        ! attached mover: thinker id, 0 none (08 sec. 0.3)
    integer(int32) :: linecount = 0          ! number of lines in its list
    integer(int32) :: firstline = 0          ! index of its first line in linebuffer(:)
    integer(int32) :: bbox(0:3) = 0          ! box around its lines (raw edges as found by 03 sec. 2.8 step 2)
  end type sector_t

  type :: side_t
    integer(int32) :: textureoffset = 0, rowoffset = 0       ! fixed
    integer(int32) :: toptexture = 0, bottomtexture = 0, midtexture = 0   ! texture numbers, 0 none
    integer(int32) :: sector = 0
  end type side_t

  type :: line_t
    integer(int32) :: v1 = 0, v2 = 0          ! vertex numbers
    integer(int32) :: dx = 0, dy = 0          ! fixed lengths
    integer(int32) :: flags = 0, special = 0, tag = 0
    integer(int32) :: sidenum(0:1) = -1       ! front, back side numbers, -1 none
    integer(int32) :: bbox(0:3) = 0           ! BOXTOP..BOXRIGHT
    integer(int32) :: slopetype = 0           ! ST_xxx
    integer(int32) :: frontsector = -1, backsector = -1   ! -1 none
    integer(int32) :: validcount = 0
    integer(int32) :: specialdata = 0         ! free for movers/renderer use
  end type line_t

  type :: seg_t
    integer(int32) :: v1 = 0, v2 = 0
    integer(int32) :: offset = 0              ! fixed
    integer(int32) :: angle = 0               ! angle (upper 16 bits from the file)
    integer(int32) :: sidedef = 0             ! side number
    integer(int32) :: linedef = 0             ! line number
    integer(int32) :: side = 0                ! 0 front, 1 back
    integer(int32) :: frontsector = 0
    integer(int32) :: backsector = -1         ! -1 none; numsectors = the made-up sector (03 sec. 2.5)
  end type seg_t

  type :: subsector_t
    integer(int32) :: sector = 0
    integer(int32) :: numlines = 0, firstline = 0
  end type subsector_t

  type :: node_t
    integer(int32) :: x = 0, y = 0, dx = 0, dy = 0         ! fixed
    integer(int32) :: bbox(0:3, 0:1) = 0                     ! (BOXTOP.., right=0/left=1), fixed
    integer(int32) :: children(0:1) = 0                      ! right, left; bit NF_SUBSECTOR = subsector
  end type node_t

  type :: mapthing_t
    integer(int32) :: x = 0, y = 0, angle = 0, type = 0, options = 0   ! raw signed 16-bit values of the map
  end type mapthing_t

  ! ================================================================== types: objects
  type :: mobj_t
    integer(int32) :: x = 0, y = 0, z = 0     ! fixed; z is the bottom
    integer(int32) :: snext = 0, sprev = 0    ! sector object list links
    integer(int32) :: bnext = 0, bprev = 0    ! block object list links
    integer(int32) :: angle = 0
    integer(int32) :: sprite = 0, frame = 0   ! frame includes FF_FULLBRIGHT
    integer(int32) :: subsector = 0           ! subsector of the center
    integer(int32) :: floorz = 0, ceilingz = 0
    integer(int32) :: radius = 0, height = 0
    integer(int32) :: momx = 0, momy = 0, momz = 0
    integer(int32) :: validcount = 0
    integer(int32) :: type = 0                ! MT_xxx (also the mobjinfo index)
    integer(int32) :: tics = 0                ! remaining duration
    integer(int32) :: state = 0
    integer(int32) :: flags = 0
    integer(int32) :: health = 0
    integer(int32) :: movedir = 0             ! walking direction 0..8
    integer(int32) :: movecount = 0           ! step count
    integer(int32) :: target = 0              ! mobj id, 0 none
    integer(int32) :: reactiontime = 0
    integer(int32) :: threshold = 0           ! loyalty
    integer(int32) :: player = 0              ! 0 none, else player number + 1
    integer(int32) :: lastlook = 0            ! next player 0..3
    type(mapthing_t) :: spawnpoint            ! map entry
    integer(int32) :: tracer = 0              ! second target, 0 none
    integer(int32) :: thinker = 0             ! thinker id
    logical :: removed = .false.              ! removed (values stay readable, 04 sec. 1.3)
    integer(int32) :: blockcell = -1          ! cell it is linked into (-1 none); for unlinking
  end type mobj_t

  ! ================================================================== types: players
  type :: ticcmd_t
    integer(int32) :: forwardmove = 0     ! -128..127
    integer(int32) :: sidemove = 0        ! -128..127
    integer(int32) :: angleturn = 0       ! signed 16 bit
    integer(int32) :: consistancy = 0     ! check value (01 sec. 10.4)
    integer(int32) :: chatchar = 0
    integer(int32) :: buttons = 0         ! 0..255
  end type ticcmd_t

  type :: pspdef_t
    integer(int32) :: state = 0           ! 0 = empty
    integer(int32) :: tics = 0
    integer(int32) :: sx = 0, sy = 0      ! fixed screen position
  end type pspdef_t

  type :: player_t
    integer(int32) :: mo = 0                    ! body mobj id, 0 none
    integer(int32) :: playerstate = PST_LIVE    ! PST_xxx
    type(ticcmd_t) :: cmd
    integer(int32) :: viewz = 0                 ! eye height in the level
    integer(int32) :: viewheight = 0            ! eye height above the feet
    integer(int32) :: deltaviewheight = 0       ! change of eye height
    integer(int32) :: bob = 0
    integer(int32) :: health = 0                ! player's health
    integer(int32) :: armorpoints = 0
    integer(int32) :: armortype = 0             ! armor class 0..2
    integer(int32) :: powers(0:NUMPOWERS-1) = 0
    logical :: cards(0:NUMCARDS-1) = .false.
    logical :: backpack = .false.
    integer(int32) :: frags(0:MAXPLAYERS-1) = 0
    integer(int32) :: readyweapon = 0           ! carried weapon
    integer(int32) :: pendingweapon = WP_NOCHANGE   ! next weapon
    logical :: weaponowned(0:NUMWEAPONS-1) = .false.
    integer(int32) :: ammo(0:NUMAMMO-1) = 0
    integer(int32) :: maxammo(0:NUMAMMO-1) = 0
    logical :: attackdown = .false.             ! fire button held
    logical :: usedown = .false.                ! use button held
    integer(int32) :: cheats = 0                ! CF_xxx
    integer(int32) :: refire = 0                ! shots without a pause
    integer(int32) :: killcount = 0, itemcount = 0, secretcount = 0
    character(len=:), allocatable :: message    ! message for the player (unallocated or '' = none)
    integer(int32) :: damagecount = 0           ! red flash counter
    integer(int32) :: bonuscount = 0            ! pickup flash counter
    integer(int32) :: attacker = 0              ! mobj id, 0 none
    integer(int32) :: extralight = 0
    integer(int32) :: fixedcolormap = 0         ! fixed light table
    integer(int32) :: colormap = 0              ! color 0..3
    type(pspdef_t) :: psprites(0:NUMPSPRITES-1)
    logical :: didsecret = .false.              ! has been to a secret level
    logical :: turbo_marked = .false.           ! 01 sec. 3.3 turbo warning mark
  end type player_t

  ! level completion info for the intermission (01 sec. 6.2)
  type :: wbplayerstruct_t
    logical :: in = .false.
    integer(int32) :: skills = 0, sitems = 0, ssecret = 0, stime = 0
    integer(int32) :: frags(0:MAXPLAYERS-1) = 0
    integer(int32) :: score = 0
  end type wbplayerstruct_t

  type :: wbstartstruct_t
    integer(int32) :: epsd = 0          ! episode - 1 (0-based, as the original)
    logical :: didsecret = .false.
    integer(int32) :: last = 0, next = 0   ! completed map and next map, 0-based (map - 1)
    integer(int32) :: maxkills = 0, maxitems = 0, maxsecret = 0, maxfrags = 0
    integer(int32) :: partime = 0       ! tics
    integer(int32) :: pnum = 0          ! local player
    type(wbplayerstruct_t) :: plyr(0:MAXPLAYERS-1)
  end type wbstartstruct_t

  ! ================================================================== types: movers (08), 1-based pools
  type :: door_t                 ! vldoor_t
    integer(int32) :: thinker = 0
    integer(int32) :: type = 0             ! DR_xxx
    integer(int32) :: sector = 0
    integer(int32) :: topheight = 0
    integer(int32) :: speed = 0
    integer(int32) :: direction = 0        ! 1 up, 0 waiting, -1 down, 2 initial wait
    integer(int32) :: topwait = 0          ! wait
    integer(int32) :: topcountdown = 0     ! remaining wait
  end type door_t

  type :: floormove_t
    integer(int32) :: thinker = 0
    integer(int32) :: type = 0             ! FL_xxx (stair steps: 0)
    integer(int32) :: crush = 0            ! 0/1, stairs 10
    integer(int32) :: sector = 0
    integer(int32) :: direction = 0
    integer(int32) :: newspecial = 0
    integer(int32) :: texture = 0          ! new flat
    integer(int32) :: floordestheight = 0  ! goal
    integer(int32) :: speed = 0
  end type floormove_t

  type :: ceiling_t
    integer(int32) :: thinker = 0
    integer(int32) :: type = 0             ! CL_xxx
    integer(int32) :: sector = 0
    integer(int32) :: bottomheight = 0, topheight = 0
    integer(int32) :: speed = 0
    integer(int32) :: crush = 0
    integer(int32) :: direction = 0        ! 1 up, 0 paused, -1 down
    integer(int32) :: tag = 0
    integer(int32) :: olddirection = 0
  end type ceiling_t

  type :: plat_t
    integer(int32) :: thinker = 0
    integer(int32) :: sector = 0
    integer(int32) :: speed = 0
    integer(int32) :: low = 0, high = 0
    integer(int32) :: wait = 0
    integer(int32) :: count = 0
    integer(int32) :: status = 0           ! PLAT_xxx phase
    integer(int32) :: oldstatus = 0
    integer(int32) :: crush = 0
    integer(int32) :: tag = 0
    integer(int32) :: type = 0             ! PL_xxx
  end type plat_t

  type :: lightflash_t           ! broken light
    integer(int32) :: thinker = 0
    integer(int32) :: sector = 0
    integer(int32) :: count = 0
    integer(int32) :: maxlight = 0, minlight = 0   ! bright, dark
    integer(int32) :: maxtime = 0, mintime = 0     ! longest bright / dark time
  end type lightflash_t

  type :: strobe_t
    integer(int32) :: thinker = 0
    integer(int32) :: sector = 0
    integer(int32) :: count = 0
    integer(int32) :: minlight = 0, maxlight = 0
    integer(int32) :: darktime = 0, brighttime = 0
  end type strobe_t

  type :: glow_t
    integer(int32) :: thinker = 0
    integer(int32) :: sector = 0
    integer(int32) :: minlight = 0, maxlight = 0
    integer(int32) :: direction = 0
  end type glow_t

  type :: fireflicker_t
    integer(int32) :: thinker = 0
    integer(int32) :: sector = 0
    integer(int32) :: count = 0
    integer(int32) :: maxlight = 0, minlight = 0
  end type fireflicker_t

  ! returning switch (08 sec. 10)
  type :: button_t
    integer(int32) :: line = -1            ! -1 = free place
    integer(int32) :: where = 0            ! SW_TOP / SW_MIDDLE / SW_BOTTOM
    integer(int32) :: btexture = 0
    integer(int32) :: btimer = 0
    integer(int32) :: soundsector = -1     ! sector in front of the line (sound origin)
  end type button_t

  ! animated texture / flat cycle (08 sec. 11.1)
  type :: anim_t
    logical :: istexture = .false.
    integer(int32) :: picnum = 0, basepic = 0, numpics = 0, speed = 0
  end type anim_t

  ! traces (05 sec. 7)
  type :: divline_t
    integer(int32) :: x = 0, y = 0, dx = 0, dy = 0
  end type divline_t

  type :: intercept_t
    integer(int32) :: frac = 0
    logical :: isaline = .false.
    integer(int32) :: line = -1            ! line number if isaline
    integer(int32) :: thing = 0            ! mobj id otherwise
  end type intercept_t

  ! ================================================================== global state: identification / options
  integer(int32) :: gamemode = GM_INDETERMINATE    ! edition
  integer(int32) :: gamemission = GAME_DOOM        ! game
  integer(int32) :: gameversion = GV_1_9           ! version
  logical :: modifiedgame = .false.                ! a -file was given
  character(len=:), allocatable :: iwadfile        ! path of the game file

  integer(int32) :: gamestate = GS_DEMOSCREEN, oldgamestate = -1, wipegamestate = GS_DEMOSCREEN
  integer(int32) :: gameaction = GA_NOTHING
  ! save/load requests from the menu (10 sec. 4.3, 12 sec. 4.2): the next command carries the save button when sendsave
  logical :: sendsave = .false.
  integer(int32) :: savegameslot = 0, loadgameslot = 0
  character(len=24) :: savedescription = ''
  integer(int32) :: gameskill = SK_MEDIUM, gameepisode = 1, gamemap = 1
  integer(int32) :: prevskill = 0                  ! skill of the game before (01 sec. 4.4), 0 at start
  integer(int32) :: startskill = SK_MEDIUM, startepisode = 1, startmap = 1
  logical :: autostart = .false.
  integer(int32) :: d_skill = SK_MEDIUM, d_episode = 1, d_map = 1   ! wanted new game (G_DeferedInitNew)
  integer(int32) :: gametic = 0                    ! game clock
  integer(int32) :: leveltime = 0                  ! level clock
  logical :: netgame = .false., solonet = .false.
  integer(int32) :: deathmatch = 0                 ! 0 coop, 1 deathmatch, 2 altdeath
  logical :: paused = .false., menuactive = .false., automapactive = .false., viewactive = .true.
  logical :: usergame = .false.                    ! saving allowed
  logical :: demoplayback = .false., demorecording = .false., timingdemo = .false., singledemo = .false.
  logical :: netdemo = .false., nodrawers = .false., noblit = .false.
  logical :: respawnparm = .false., fastparm = .false., nomonsters = .false., devparm = .false.
  logical :: respawnmonsters = .false.
  logical :: nodeh = .false., nocheats = .false.
  integer(int32) :: timelimit = 0                  ! minutes (-timer / -avg)
  integer(int32) :: turbo_scale = 100
  integer(int32) :: ticdup = 1
  integer(int32) :: consoleplayer = 0, displayplayer = 0
  logical :: playeringame(0:MAXPLAYERS-1) = .false.
  type(player_t), target :: players(0:MAXPLAYERS-1)
  logical :: secretexit = .false.
  type(wbstartstruct_t) :: wminfo                  ! next map stays from the last completion (01 sec. 6.3)
  integer(int32) :: totalkills = 0, totalitems = 0, totalsecret = 0
  integer(int32) :: skytexture = 0, skyflatnum = 0
  integer(int32) :: levelstarttic = 0
  logical :: precache = .false.
  integer(int32) :: maxdemo_kb = 128

  ! ---- variant (turn-based) state; owned by the game-loop area
  integer(int32) :: tb_anchor = 0                  ! anchor angle (variant sec. 3.3)
  integer(int32) :: tb_action = 0                  ! 0 none, 1 step, 2 weapon action
  integer(int32) :: tb_action_tic = 0              ! tics of the action done so far
  type(ticcmd_t) :: tb_repeat_cmd                  ! repeated command (variant sec. 4)
  logical :: tb_fire_blocked = .false.             ! variant sec. 4: fire no longer repeated

  ! ---- cheats (01 sec. 9, 15 sec. 5): current key sequences, patched by DEHACKED
  integer(int32), parameter :: CHT_MUS = 1, CHT_CHOPPERS = 2, CHT_GOD = 3, CHT_AMMO = 4, CHT_AMMONOKEY = 5, &
                               CHT_NOCLIP = 6, CHT_COMMERCIAL_NOCLIP = 7, CHT_POWERUP_V = 8, CHT_POWERUP_S = 9, &
                               CHT_POWERUP_I = 10, CHT_POWERUP_R = 11, CHT_POWERUP_A = 12, CHT_POWERUP_L = 13, &
                               CHT_BEHOLD = 14, CHT_CLEV = 15, CHT_MYPOS = 16, CHT_MAP = 17, NUMCHEATS = 17
  character(len=16) :: cheat_codes(NUMCHEATS) = [character(len=16) :: 'idmus', 'idchoppers', 'iddqd', 'idkfa', &
      'idfa', 'idspispopd', 'idclip', 'idbeholdv', 'idbeholds', 'idbeholdi', 'idbeholdr', 'idbeholda', 'idbeholdl', &
      'idbehold', 'idclev', 'idmypos', 'iddt']
  integer(int32), parameter :: cheat_origlen(NUMCHEATS) = [5, 10, 5, 5, 4, 10, 6, 9, 9, 9, 9, 9, 9, 8, 6, 7, 4]
  integer(int32) :: cheat_len(NUMCHEATS) = cheat_origlen    ! current length; a patch may shorten it (15 sec. 5)
  ! names in a DEHACKED patch (15 sec. 5), same order as above
  character(len=16), parameter :: cheat_dehnames(NUMCHEATS) = [character(len=16) :: 'Change music', 'Chainsaw', &
      'God mode', 'Ammo & Keys', 'Ammo', 'No Clipping 1', 'No Clipping 2', 'Invincibility', 'Berserk', &
      'Invisibility', 'Radiation Suit', 'Auto-map', 'Lite-Amp Goggles', 'BEHOLD menu', 'Level Warp', &
      'Player Position', 'Map cheat']

  ! ---- finale backgrounds (10, patched by DEHACKED BGFLAT names, 15 sec. 4)
  character(len=8) :: bgflat_e(4) = [character(len=8) :: 'FLOOR4_8', 'SFLR6_1', 'MFLR8_4', 'MFLR8_3']
  character(len=8) :: bgflat06 = 'SLIME16', bgflat11 = 'RROCK14', bgflat20 = 'RROCK07', bgflat30 = 'RROCK17', &
                      bgflat15 = 'RROCK13', bgflat31 = 'RROCK19', bgcastcall = 'BOSSBACK'

  ! ================================================================== global state: map (m_data fills it)
  integer(int32) :: numvertexes = 0, numsectors = 0, numsides = 0, numlines = 0, numsegs = 0
  integer(int32) :: numsubsectors = 0, numnodes = 0, nummapthings = 0
  type(vertex_t), allocatable, target :: vertexes(:)       ! (0:numvertexes-1)
  type(sector_t), allocatable, target :: sectors(:)        ! (0:numsectors); index numsectors = made-up sector
  type(side_t), allocatable, target :: sides(:)            ! (0:numsides-1)
  type(line_t), allocatable, target :: lines(:)            ! (0:numlines-1)
  type(seg_t), allocatable, target :: segs(:)              ! (0:numsegs-1)
  type(subsector_t), allocatable, target :: subsectors(:)  ! (0:numsubsectors-1)
  type(node_t), allocatable, target :: nodes(:)            ! (0:numnodes-1)
  type(mapthing_t), allocatable :: mapthings(:)            ! (0:nummapthings-1), THINGS lump as loaded
  integer(int32), allocatable :: linebuffer(:)             ! all sector line lists, sector after sector (0-based)
  integer(int32) :: totallinebuffer = 0                    ! its length (n in 03 sec. 2.9)
  ! blockmap (03 sec. 2.10)
  integer(int32), allocatable :: blockmaplump(:)           ! (0:count-1) the whole lump as signed 16-bit values
  integer(int32) :: bmaporgx = 0, bmaporgy = 0             ! fixed
  integer(int32) :: bmapwidth = 0, bmapheight = 0
  integer(int32), allocatable :: blocklinks(:)             ! (0:w*h-1) first mobj in each cell, 0 none
  ! reject (03 sec. 2.9, decision 22): padded so every bit index is readable
  integer(int8), allocatable :: rejectmatrix(:)            ! (0:...)
  integer(int32) :: rejectlumplen = 0

  ! ================================================================== global state: objects and thinkers
  type(mobj_t), allocatable, target :: mobjs(:)            ! 1-based pool; never reallocated during a tic
  integer(int32) :: nummobjs = 0                           ! slots used since the level start

  ! thinker list in order of creation: head sentinel 0
  integer(int32), allocatable :: th_next(:), th_prev(:), th_kind(:), th_ref(:)   ! (0:cap)
  integer(int32) :: numthinkers = 0                        ! ids used since the level start

  type(door_t), allocatable :: doors(:)
  type(floormove_t), allocatable :: floors(:)
  type(ceiling_t), allocatable :: ceilings(:)
  type(plat_t), allocatable :: plats(:)
  type(lightflash_t), allocatable :: lightflashes(:)
  type(strobe_t), allocatable :: strobes(:)
  type(glow_t), allocatable :: glows(:)
  type(fireflicker_t), allocatable :: fireflickers(:)
  integer(int32) :: numdoors = 0, numfloors = 0, numceilings = 0, numplats = 0, numlightflashes = 0, numstrobes = 0, &
                    numglows = 0, numfireflickers = 0

  ! ---- lists of the playsim
  integer(int32) :: activeceilings(MAXCEILINGS) = 0        ! ceiling pool index, 0 free (08 sec. 7.3)
  integer(int32) :: activeplats(MAXPLATS) = 0              ! plat pool index, 0 free (08 sec. 8.3)
  type(button_t) :: buttonlist(MAXBUTTONS)                 ! returning switches (08 sec. 10)
  integer(int32) :: numlinespecials = 0
  integer(int32) :: linespeciallist(MAXLINEANIMS) = 0      ! scrolling lines (08 sec. 11.2)
  logical :: levelTimer = .false.
  integer(int32) :: levelTimeCount = 0
  ! starts (04 sec. 7); playerstarts persist across levels (04 sec. 7.2)
  type(mapthing_t) :: playerstarts(0:MAXPLAYERS-1)
  type(mapthing_t) :: deathmatchstarts(MAX_DM_STARTS)
  integer(int32) :: numdeathmatchstarts = 0
  integer(int32) :: bodyque(0:BODYQUESIZE-1) = 0
  integer(int32) :: bodyqueslot = 0
  ! items to come back (04 sec. 8.2)
  type(mapthing_t) :: itemrespawnque(0:ITEMQUESIZE-1)
  integer(int32) :: itemrespawntime(0:ITEMQUESIZE-1) = 0
  integer(int32) :: iquehead = 0, iquetail = 0
  ! Icon of Sin targets (06 sec. 8)
  integer(int32), allocatable :: braintargets(:)
  integer(int32) :: numbraintargets = 0, braintargeton = 0
  logical :: brain_easy = .false.

  ! ================================================================== results that outlive rules (00 sec. 5, 05 sec. 0.2)
  integer(int32) :: tmthing = 0                ! checked object
  integer(int32) :: tmflags = 0
  integer(int32) :: tmx = 0, tmy = 0
  integer(int32) :: tmbbox(0:3) = 0
  integer(int32) :: tmfloorz = 0, tmceilingz = 0, tmdropoffz = 0   ! found floor / ceiling / low floor
  integer(int32) :: ceilingline = -1           ! line that last lowered the found ceiling, -1 none
  integer(int32), allocatable :: spechit(:)    ! touched lines (all kept, decision 4)
  integer(int32) :: numspechit = 0             ! their count (can be -1, decision 27)
  logical :: floatok = .false.                 ! would fit
  logical :: crushchange = .false., nofit = .false.
  integer(int32) :: opentop = 0, openbottom = 0, openrange = 0, lowfloor = 0   ! last opening
  integer(int32) :: attackrange = 0            ! last shot range
  integer(int32) :: linetarget = 0             ! last aimed object, 0 none
  logical :: onground = .false.                ! player on ground
  integer(int32) :: validcount = 1             ! incremented for "every line once" visits

  ! ================================================================== picture data (m_data fills it)
  integer(int32) :: firstflat = 0, lastflat = 0, numflats = 0
  integer(int32) :: firstspritelump = 0, lastspritelump = 0, numspritelumps = 0
  integer(int32) :: numtextures = 0
  integer(int32), allocatable :: texturetranslation(:)    ! (0:numtextures) shown texture per texture number
  integer(int32), allocatable :: flattranslation(:)       ! (0:numflats) shown flat per flat number
  type(anim_t) :: anims(32)
  integer(int32) :: numanims = 0
  integer(int32), allocatable :: switchlist(:)            ! texture pairs off,on,off,on... (1-based)
  integer(int32) :: numswitches = 0                       ! number of pairs

  abstract interface
    subroutine fatal_hook_f()
    end subroutine fatal_hook_f
  end interface
  !> called by i_error before the program ends (e.g. the game loop writes a recording that is being made, 00 sec. 5)
  procedure(fatal_hook_f), pointer :: fatal_hook => null()
  !> 07: slope of the player's last gun aim (P_BulletSlope). Shared because 05 sec. 14.2 (143rd crossing) overwrites it.
  integer(int32) :: bulletslope = 0
  !> called by p_spawnplayer when the body of the LOCAL player (consoleplayer) was created (UI: st_start + hu_start);
  !> set by ui_init. Playsim: `if (associated(playerspawn_hook)) call playerspawn_hook()`.
  procedure(fatal_hook_f), pointer :: playerspawn_hook => null()

contains

  ! ================================================================== pool management
  !> reset objects, thinkers and movers (level start / load)
  subroutine pools_reset()
    integer :: cap
    cap = 8192
    if (.not. allocated(mobjs)) allocate (mobjs(cap))
    if (.not. allocated(th_next)) then
      allocate (th_next(0:cap), th_prev(0:cap), th_kind(0:cap), th_ref(0:cap))
    end if
    if (.not. allocated(doors)) then
      allocate (doors(256), floors(256), ceilings(256), plats(256), lightflashes(256), strobes(256), glows(256), &
                fireflickers(256))
    end if
    if (.not. allocated(spechit)) allocate (spechit(64))
    nummobjs = 0
    numthinkers = 0
    th_next(0) = 0
    th_prev(0) = 0
    th_kind(0) = TH_REMOVED
    th_ref(0) = 0
    numdoors = 0; numfloors = 0; numceilings = 0; numplats = 0
    numlightflashes = 0; numstrobes = 0; numglows = 0; numfireflickers = 0
  end subroutine pools_reset

  !> make sure the pools can take at least n more of everything without reallocating.
  !> Call only at safe points (start of a level tic, level start), never while an associate/pointer into a pool lives.
  subroutine pools_reserve(n)
    integer(int32), intent(in) :: n
    if (.not. allocated(mobjs)) call pools_reset()
    call grow_mobjs(nummobjs + n)
    call grow_thinkers(numthinkers + n)
    call grow_movers(n)
  end subroutine pools_reserve

  subroutine grow_mobjs(need)
    integer(int32), intent(in) :: need
    type(mobj_t), allocatable :: tmp(:)
    integer :: cap
    if (size(mobjs) >= need) return
    cap = max(2 * size(mobjs), need)
    allocate (tmp(cap))
    tmp(1:nummobjs) = mobjs(1:nummobjs)
    call move_alloc(tmp, mobjs)
  end subroutine grow_mobjs

  subroutine grow_thinkers(need)
    integer(int32), intent(in) :: need
    integer :: cap
    if (ubound(th_next, 1) >= need) return
    cap = max(2 * ubound(th_next, 1), need)
    call grow_i(th_next, cap); call grow_i(th_prev, cap); call grow_i(th_kind, cap); call grow_i(th_ref, cap)
  end subroutine grow_thinkers

  subroutine grow_i(a, cap)
    integer(int32), allocatable, intent(inout) :: a(:)
    integer, intent(in) :: cap
    integer(int32), allocatable :: tmp(:)
    integer :: lb
    lb = lbound(a, 1)
    allocate (tmp(lb:cap))
    tmp = 0
    tmp(lb:ubound(a, 1)) = a
    call move_alloc(tmp, a)
  end subroutine grow_i

  subroutine grow_movers(n)
    integer(int32), intent(in) :: n
    if (size(doors) < numdoors + n) then
      block
        type(door_t), allocatable :: t(:)
        allocate (t(2 * (numdoors + n))); t(1:numdoors) = doors(1:numdoors); call move_alloc(t, doors)
      end block
    end if
    if (size(floors) < numfloors + n) then
      block
        type(floormove_t), allocatable :: t(:)
        allocate (t(2 * (numfloors + n))); t(1:numfloors) = floors(1:numfloors); call move_alloc(t, floors)
      end block
    end if
    if (size(ceilings) < numceilings + n) then
      block
        type(ceiling_t), allocatable :: t(:)
        allocate (t(2 * (numceilings + n))); t(1:numceilings) = ceilings(1:numceilings); call move_alloc(t, ceilings)
      end block
    end if
    if (size(plats) < numplats + n) then
      block
        type(plat_t), allocatable :: t(:)
        allocate (t(2 * (numplats + n))); t(1:numplats) = plats(1:numplats); call move_alloc(t, plats)
      end block
    end if
    if (size(lightflashes) < numlightflashes + n) then
      block
        type(lightflash_t), allocatable :: t(:)
        allocate (t(2 * (numlightflashes + n))); t(1:numlightflashes) = lightflashes(1:numlightflashes)
        call move_alloc(t, lightflashes)
      end block
    end if
    if (size(strobes) < numstrobes + n) then
      block
        type(strobe_t), allocatable :: t(:)
        allocate (t(2 * (numstrobes + n))); t(1:numstrobes) = strobes(1:numstrobes); call move_alloc(t, strobes)
      end block
    end if
    if (size(glows) < numglows + n) then
      block
        type(glow_t), allocatable :: t(:)
        allocate (t(2 * (numglows + n))); t(1:numglows) = glows(1:numglows); call move_alloc(t, glows)
      end block
    end if
    if (size(fireflickers) < numfireflickers + n) then
      block
        type(fireflicker_t), allocatable :: t(:)
        allocate (t(2 * (numfireflickers + n))); t(1:numfireflickers) = fireflickers(1:numfireflickers)
        call move_alloc(t, fireflickers)
      end block
    end if
  end subroutine grow_movers

  !> new object slot (all fields default), NOT linked anywhere and without a thinker. Returns its id.
  !> p_spawnmobj (ch04) uses this, then th_add(TH_MOBJ, id).
  integer(int32) function mobj_alloc() result(id)
    if (nummobjs >= size(mobjs)) then
      ! emergency growth; only safe if nobody holds a pointer into mobjs (see pools_reserve)
      call grow_mobjs(nummobjs + 1024)
    end if
    nummobjs = nummobjs + 1
    id = nummobjs
    mobjs(id) = mobj_t()
  end function mobj_alloc

  ! ---- thinker list (order of creation)
  !> append a thinker of kind (TH_xxx) referring to pool index ref; returns the thinker id
  integer(int32) function th_add(kind, ref) result(id)
    integer(int32), intent(in) :: kind, ref
    if (numthinkers + 1 > ubound(th_next, 1)) call grow_thinkers(numthinkers + 1024)
    numthinkers = numthinkers + 1
    id = numthinkers
    th_kind(id) = kind
    th_ref(id) = ref
    th_next(id) = 0
    th_prev(id) = th_prev(0)
    th_next(th_prev(0)) = id
    th_prev(0) = id
  end function th_add

  !> mark a thinker removed: it takes no more turns and iteration skips it. It is unlinked lazily by th_unlink
  !> (p_runthinkers does that when it reaches it, like the original).
  subroutine th_remove(id)
    integer(int32), intent(in) :: id
    if (id <= 0) return
    th_kind(id) = TH_REMOVED
  end subroutine th_remove

  !> unlink a removed thinker from the list (its next link stays valid for an iteration standing on it)
  subroutine th_unlink(id)
    integer(int32), intent(in) :: id
    th_prev(th_next(id)) = th_prev(id)
    th_next(th_prev(id)) = th_next(id)
  end subroutine th_unlink

  !> first thinker (0 = end). Iterate: t = th_first(); do while (t /= 0); ...; t = th_next(t); end do
  !> and skip th_kind(t) == TH_REMOVED.
  integer(int32) function th_first()
    th_first = th_next(0)
  end function th_first

  !> next live mobj after thinker t (t = 0: from the start); returns the thinker id, 0 at the end.
  integer(int32) function th_next_mobj(t) result(n)
    integer(int32), intent(in) :: t
    n = th_next(t)
    do while (n /= 0)
      if (th_kind(n) == TH_MOBJ) return
      n = th_next(n)
    end do
  end function th_next_mobj

  ! ---- mover allocation: each returns the new pool index with default fields and its thinker created
  integer(int32) function new_door() result(i)
    if (numdoors >= size(doors)) call grow_movers(64)
    numdoors = numdoors + 1; i = numdoors
    doors(i) = door_t(); doors(i)%thinker = th_add(TH_DOOR, i)
  end function new_door

  integer(int32) function new_floor() result(i)
    if (numfloors >= size(floors)) call grow_movers(64)
    numfloors = numfloors + 1; i = numfloors
    floors(i) = floormove_t(); floors(i)%thinker = th_add(TH_FLOOR, i)
  end function new_floor

  integer(int32) function new_ceiling() result(i)
    if (numceilings >= size(ceilings)) call grow_movers(64)
    numceilings = numceilings + 1; i = numceilings
    ceilings(i) = ceiling_t(); ceilings(i)%thinker = th_add(TH_CEILING, i)
  end function new_ceiling

  integer(int32) function new_plat() result(i)
    if (numplats >= size(plats)) call grow_movers(64)
    numplats = numplats + 1; i = numplats
    plats(i) = plat_t(); plats(i)%thinker = th_add(TH_PLAT, i)
  end function new_plat

  integer(int32) function new_lightflash() result(i)
    if (numlightflashes >= size(lightflashes)) call grow_movers(64)
    numlightflashes = numlightflashes + 1; i = numlightflashes
    lightflashes(i) = lightflash_t(); lightflashes(i)%thinker = th_add(TH_LIGHTFLASH, i)
  end function new_lightflash

  integer(int32) function new_strobe() result(i)
    if (numstrobes >= size(strobes)) call grow_movers(64)
    numstrobes = numstrobes + 1; i = numstrobes
    strobes(i) = strobe_t(); strobes(i)%thinker = th_add(TH_STROBE, i)
  end function new_strobe

  integer(int32) function new_glow() result(i)
    if (numglows >= size(glows)) call grow_movers(64)
    numglows = numglows + 1; i = numglows
    glows(i) = glow_t(); glows(i)%thinker = th_add(TH_GLOW, i)
  end function new_glow

  integer(int32) function new_fireflicker() result(i)
    if (numfireflickers >= size(fireflickers)) call grow_movers(64)
    numfireflickers = numfireflickers + 1; i = numfireflickers
    fireflickers(i) = fireflicker_t(); fireflickers(i)%thinker = th_add(TH_FIREFLICKER, i)
  end function new_fireflicker

  ! ---- touched lines (decision 4: all are kept)
  subroutine spechit_add(line)
    integer(int32), intent(in) :: line
    integer(int32), allocatable :: tmp(:)
    if (numspechit < 0) numspechit = 0
    if (numspechit + 1 > size(spechit)) then
      allocate (tmp(2 * size(spechit))); tmp(1:size(spechit)) = spechit; call move_alloc(tmp, spechit)
    end if
    numspechit = numspechit + 1
    spechit(numspechit) = line
  end subroutine spechit_add

  ! ================================================================== small helpers
  !> fatal error (00 sec. 5): message on stderr, exit status 1
  subroutine i_error(msg)
    character(len=*), intent(in) :: msg
    procedure(fatal_hook_f), pointer :: h
    write (0, '(a)') trim(msg)
    if (associated(fatal_hook)) then
      h => fatal_hook
      fatal_hook => null()       ! no recursion if the hook fails
      call h()
    end if
    call exit(1)
  end subroutine i_error

  !> integer to string
  function itoa(i) result(s)
    integer(int32), intent(in) :: i
    character(len=:), allocatable :: s
    character(len=16) :: buf
    write (buf, '(i0)') i
    s = trim(buf)
  end function itoa

  !> upper-case copy
  pure function upper(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    r = s
    do i = 1, len(s)
      c = iachar(s(i:i))
      if (c >= 97 .and. c <= 122) r(i:i) = achar(c - 32)
    end do
  end function upper

  !> 8-character lump-style name: up to the first NUL, at most 8 letters, upper case, blank padded
  pure function name8(s) result(r)
    character(len=*), intent(in) :: s
    character(len=8) :: r
    integer :: i, n
    r = ' '
    n = min(8, len(s))
    do i = 1, n
      if (iachar(s(i:i)) == 0) exit
      r(i:i) = s(i:i)
    end do
    r = upper(r)
  end function name8

  !> mobj is a player's body? returns player number or -1
  integer(int32) function mobj_playernum(id)
    integer(int32), intent(in) :: id
    if (id <= 0) then
      mobj_playernum = -1
    else
      mobj_playernum = mobjs(id)%player - 1
    end if
  end function mobj_playernum

end module m_defs
