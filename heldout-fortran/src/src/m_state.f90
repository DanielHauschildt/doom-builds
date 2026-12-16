! Global types and game state
module m_state
  use m_base
  implicit none
  integer, parameter :: shareware=0, registered=1, commercial=2, retail=3, indetermined=4
  integer, parameter :: gm_doom=0, gm_doom2=1, pack_tnt=2, pack_plut=3, pack_chex=4, pack_hacx=5, gm_none=9
  integer, parameter :: exe_doom_1_2=0, exe_doom_1_5=1, exe_doom_1_666=2, exe_doom_1_7=3, exe_doom_1_8=4, &
    exe_doom_1_9=5, exe_hacx=6, exe_ultimate=7, exe_final=8, exe_final2=9, exe_chex=10
  integer, parameter :: GS_LEVEL=0, GS_INTERMISSION=1, GS_FINALE=2, GS_DEMOSCREEN=3
  integer, parameter :: sk_baby=0, sk_easy=1, sk_medium=2, sk_hard=3, sk_nightmare=4
  integer, parameter :: ga_nothing=0, ga_loadlevel=1, ga_newgame=2, ga_loadgame=3, ga_savegame=4, ga_playdemo=5, &
    ga_completed=6, ga_victory=7, ga_worlddone=8, ga_screenshot=9
  integer, parameter :: PST_LIVE=0, PST_DEAD=1, PST_REBORN=2
  integer, parameter :: CF_NOCLIP=1, CF_GODMODE=2, CF_NOMOMENTUM=4
  integer, parameter :: wp_fist=0, wp_pistol=1, wp_shotgun=2, wp_chaingun=3, wp_missile=4, wp_plasma=5, wp_bfg=6, &
    wp_chainsaw=7, wp_supershotgun=8, wp_nochange=10
  integer, parameter :: am_clip=0, am_shell=1, am_cell=2, am_misl=3, am_noammo=5
  integer, parameter :: pw_invulnerability=0, pw_strength=1, pw_invisibility=2, pw_ironfeet=3, pw_allmap=4, pw_infrared=5
  integer, parameter :: it_bluecard=0, it_yellowcard=1, it_redcard=2, it_blueskull=3, it_yellowskull=4, it_redskull=5
  integer, parameter :: ps_weapon=0, ps_flash=1
  integer, parameter :: BT_ATTACK=1, BT_USE=2, BT_CHANGE=4, BT_WEAPONMASK=56, BT_SPECIAL=128
  integer, parameter :: BTS_PAUSE=1, BTS_SAVEGAME=2
  integer, parameter :: ML_BLOCKING=1, ML_BLOCKMONSTERS=2, ML_TWOSIDED=4, ML_DONTPEGTOP=8, ML_DONTPEGBOTTOM=16, &
    ML_SECRET=32, ML_SOUNDBLOCK=64, ML_DONTDRAW=128, ML_MAPPED=256
  integer, parameter :: ST_HORIZONTAL=0, ST_VERTICAL=1, ST_POSITIVE=2, ST_NEGATIVE=3
  integer, parameter :: NF_SUBSECTOR=32768
  integer, parameter :: VIEWHEIGHT=41*FRACUNIT, MAXRADIUS=32*FRACUNIT, MELEERANGE=64*FRACUNIT, MISSILERANGE=2048*FRACUNIT
  integer, parameter :: ONFLOORZ=MININT, ONCEILINGZ=MAXINT
  integer, parameter :: FF_FULLBRIGHT=32768
  integer, parameter :: TICRATE=35

  ! thinker function ids (positive = kind number of spec chapter 14; 99 = mobj)
  integer, parameter :: TH_REMOVED=-1, TH_NULL=0, TH_DOOR=1, TH_FLOOR=2, TH_CEILING=3, TH_PLAT=4, TH_LIGHTFLASH=5, &
    TH_STROBE=6, TH_GLOW=7, TH_FLICKER=8, TH_MOBJ=99

  type mapthing_t
    integer :: x=0, y=0, angle=0, type=0, options=0
  end type

  ! one record for every mover/light thinker; only the fields of its kind are used
  type special_t
    integer :: kind=0, sector=0, type=0
    integer :: topheight=0, bottomheight=0, speed=0, direction=0, topwait=0, topcountdown=0
    integer :: crush=0, newspecial=0, texture=0, floordestheight=0
    integer :: tag=0, olddirection=0, low=0, high=0, wait=0, count=0, status=0, oldstatus=0
    integer :: maxlight=0, minlight=0, maxtime=0, mintime=0, darktime=0, brighttime=0
    type(mobj_t), pointer :: th => null()
  end type

  ! map object; also the thinker-list node for specials (sp associated)
  type mobj_t
    integer :: func = 0
    type(mobj_t), pointer :: prev => null(), next => null()
    type(special_t), pointer :: sp => null()
    integer :: x=0, y=0, z=0
    type(mobj_t), pointer :: snext => null(), sprev => null(), bnext => null(), bprev => null()
    integer :: angle=0, sprite=0, frame=0
    integer :: subsector=0
    integer :: floorz=0, ceilingz=0, radius=0, height=0, momx=0, momy=0, momz=0
    integer :: type=0, tics=0, state=0, flags=0, health=0, movedir=0, movecount=0
    type(mobj_t), pointer :: target => null(), tracer => null()
    integer :: reactiontime=0, threshold=0
    integer :: player=-1
    integer :: lastlook=0
    type(mapthing_t) :: spawnpoint
    integer :: hidx=-1
    type(mobj_t), pointer :: alloc_next => null()
  end type
  type mobj_ref
    type(mobj_t), pointer :: p => null()
  end type
  type special_ref
    type(special_t), pointer :: p => null()
  end type

  type pspdef_t
    integer :: state=0, tics=0, sx=0, sy=0
  end type
  type ticcmd_t
    integer :: forwardmove=0, sidemove=0, angleturn=0, consistancy=0, chatchar=0, buttons=0
  end type
  type player_t
    type(mobj_t), pointer :: mo => null()
    integer :: playerstate=0
    type(ticcmd_t) :: cmd
    integer :: viewz=0, viewheight=0, deltaviewheight=0, bob=0, health=0, armorpoints=0, armortype=0
    integer :: powers(0:5)=0
    logical :: cards(0:5)=.false.
    logical :: backpack=.false.
    integer :: frags(0:3)=0, readyweapon=0, pendingweapon=0
    logical :: weaponowned(0:8)=.false.
    integer :: ammo(0:3)=0, maxammo(0:3)=0
    logical :: attackdown=.false., usedown=.false.
    integer :: cheats=0, refire=0, killcount=0, itemcount=0, secretcount=0
    logical :: hasmsg=.false.
    character(len=160) :: message=' '
    integer :: damagecount=0, bonuscount=0
    type(mobj_t), pointer :: attacker => null()
    integer :: extralight=0, fixedcolormap=0, colormap=0
    type(pspdef_t) :: psprites(0:1)
    logical :: didsecret=.false.
  end type

  type sector_t
    integer :: floorheight=0, ceilingheight=0, floorpic=0, ceilingpic=0, lightlevel=0, special=0, tag=0
    integer :: soundtraversed=0, validcount=0, linecount=0, firstline=0, blockbox(0:3)=0, soundx=0, soundy=0
    type(mobj_t), pointer :: soundtarget => null(), thinglist => null()
    type(special_t), pointer :: specialdata => null()
  end type
  type line_t
    integer :: v1=0, v2=0, x1=0, y1=0, x2=0, y2=0, dx=0, dy=0, flags=0, special=0, tag=0
    integer :: sidenum(0:1)=-1, bbox(0:3)=0, slopetype=0, front=-1, back=-1, validcount=0
  end type
  type side_t
    integer :: textureoffset=0, rowoffset=0, toptexture=0, bottomtexture=0, midtexture=0, sector=0
  end type
  type seg_t
    integer :: v1=0, v2=0, x1=0, y1=0, x2=0, y2=0, angle=0, offset=0, linedef=0, sidedef=0, front=0, back=-1
  end type
  type subsector_t
    integer :: sector=0, numlines=0, firstline=0
  end type
  type node_t
    integer :: x=0, y=0, dx=0, dy=0, bbox(0:3,0:1)=0, children(0:1)=0
  end type

  ! level data
  type(sector_t), allocatable, target, save :: sectors(:)
  type(line_t), allocatable, target, save :: lines(:)
  type(side_t), allocatable, target, save :: sides(:)
  type(seg_t), allocatable, target, save :: segs(:)
  type(subsector_t), allocatable, target, save :: subsectors(:)
  type(node_t), allocatable, target, save :: nodes(:)
  integer, allocatable, save :: linebuffer(:)          ! shared sector line lists
  integer, save :: numsectors=0, numlines=0, numsides=0, numsegs=0, numsubsectors=0, numnodes=0, totallines=0
  integer, allocatable, save :: blockmaplump(:)
  integer, save :: bmaporgx=0, bmaporgy=0, bmapwidth=0, bmapheight=0
  type(mobj_ref), allocatable, target, save :: blocklinks(:)
  integer, save :: rejectpos=0, rejectsize=0
  integer, save :: validcount=1
  type(mobj_t), target, save :: thinkercap

  ! game state
  type(player_t), target, save :: players(0:3)
  logical, save :: playeringame(0:3)=.false.
  integer, save :: gamemode=indetermined, gamemission=gm_none, gameversion=exe_doom_1_9
  integer, save :: gamestate=GS_DEMOSCREEN, gameaction=ga_nothing, wipegamestate=GS_DEMOSCREEN
  integer, save :: gameskill=0, gameepisode=1, gamemap=1, gametic=0, leveltime=0, levelstarttic=0
  integer, save :: consoleplayer=0, displayplayer=0, deathmatch=0
  logical, save :: netgame=.false., netdemo=.false., paused=.false., usergame=.false., nomonsters=.false.
  logical, save :: respawnparm=.false., fastparm=.false., respawnmonsters=.false., demoplayback=.false.
  logical, save :: demorecording=.false., singledemo=.false., secretexit=.false., viewactive=.false.
  logical, save :: automapactive=.false., menuactive=.false., modifiedgame=.false., advancedemo=.false.
  logical, save :: devparm=.false., nodrawers=.false.
  integer, save :: totalkills=0, totalitems=0, totalsecret=0
  integer, save :: skyflatnum=0, skytexture=0
  type(ticcmd_t), save :: netcmd                      ! local command of the console player for this tic

  type wbplayer_t
    logical :: in=.false.
    integer :: skills=0, sitems=0, ssecret=0, stime=0, frags(0:3)=0
  end type
  type wbstart_t
    integer :: epsd=0, last=0, next=0, maxkills=0, maxitems=0, maxsecret=0, maxfrags=0, partime=0, pnum=0
    logical :: didsecret=.false.
    type(wbplayer_t) :: plyr(0:3)
  end type
  type(wbstart_t), target, save :: wminfo
  integer, save :: pars1(9,3), cpars(32)
  data pars1 /30,75,120,90,165,180,180,30,165, 90,90,90,120,90,360,240,30,170, 90,45,90,150,90,90,165,30,135/
  data cpars /30,90,120,120,90,150,120,120,270,90, 210,150,150,150,210,150,420,150,210,150, &
    240,150,180,150,150,300,330,420,300,180, 120,30/
contains
  subroutine set_message(p, msg)
    integer, intent(in) :: p
    character(len=*), intent(in) :: msg
    players(p)%hasmsg = .true.
    players(p)%message = msg
  end subroutine
end module m_state
