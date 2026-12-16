! The play simulation: everything that affects game state.
! The pieces are mutually recursive, so they live in one module, split into include files.
module m_play
  use m_base
  use m_wad
  use m_state
  use m_strings
  use m_rdata
  use m_sound
  use m_ui
  use m_am
  use m_inter
  implicit none

  ! ---- collision globals (chapter 05) ----
  type(mobj_t), pointer, save :: tmthing => null()
  integer, save :: tmflags=0, tmx=0, tmy=0, tmbbox(0:3)=0, tmfloorz=0, tmceilingz=0, tmdropoffz=0
  integer, save :: ceilingline=-1
  logical, save :: floatok=.false.
  integer, parameter :: SPECHITMAX=4096
  integer, save :: spechit(0:SPECHITMAX-1)=0, numspechit=0
  integer, save :: opentop=0, openbottom=0, openrange=0, lowfloor=0
  type(mobj_t), pointer, save :: linetarget => null(), shootthing => null()
  integer, save :: shootz=0, la_damage=0, attackrange=0, aimslope=0, topslope=0, bottomslope=0
  type divline_t
    integer :: x=0, y=0, dx=0, dy=0
  end type
  type(divline_t), save :: trace
  type intercept_t
    integer :: frac=0
    logical :: isaline=.false.
    integer :: line=0
    type(mobj_t), pointer :: thing => null()
  end type
  integer, parameter :: INTERCEPTSMAX=8192
  type(intercept_t), save, target :: intercepts(0:INTERCEPTSMAX-1)
  integer, save :: intercept_n=0
  logical, save :: earlyout=.false.
  integer, save :: bestslidefrac=0, secondslidefrac=0, bestslideline=-1, secondslideline=-1, tmxmove=0, tmymove=0
  type(mobj_t), pointer, save :: slidemo => null(), usething => null()
  type(mobj_t), pointer, save :: bombspot => null(), bombsource => null()
  integer, save :: bombdamage=0
  logical, save :: nofit=.false.
  integer, save :: crushchange=0
  integer, save :: bulletslope=0
  integer, save :: sightzstart=0, t2x=0, t2y=0
  type(divline_t), save :: strace

  ! ---- objects ----
  type(mobj_t), pointer, save :: allnodes => null()
  type(mapthing_t), save :: itemrespawnque(0:127)
  integer, save :: itemrespawntime(0:127)=0, iquehead=0, iquetail=0
  logical, save :: onground=.false.

  ! ---- monsters ----
  type(mobj_t), pointer, save :: soundtarget => null(), corpsehit => null(), vileobj => null()
  integer, save :: viletryx=0, viletryy=0
  type(mobj_ref), save :: braintargets(0:255)
  integer, save :: numbraintargets=0, braintargeton=0, brain_easy=0
  integer, parameter :: FATSPREAD=ANG90/8, TRACEANGLE=int(z'0C000000')
  integer, parameter :: opposite(0:8) = [4,5,6,7,0,1,2,3,8]
  integer, parameter :: diags(0:3) = [3,1,5,7]
  integer, parameter :: xspeed(0:7) = [FRACUNIT,47000,0,-47000,-FRACUNIT,-47000,0,47000]
  integer, parameter :: yspeed(0:7) = [0,47000,FRACUNIT,47000,0,-47000,-FRACUNIT,-47000]

  ! ---- specials ----
  integer, parameter :: MAXCEILINGS=30, MAXPLATS=30, MAXBUTTONS=16
  type(special_ref), save :: activeceilings(0:MAXCEILINGS-1), activeplats(0:MAXPLATS-1)
  integer, save :: linespeciallist(0:65)=0, numlinespecials=0
  logical, save :: levelTimer=.false.
  integer, save :: levelTimeCount=0, opt_timer=-1
  logical, save :: opt_avg=.false.
  type button_t
    integer :: line=-1, where=0, btexture=0, btimer=0, soundorg=-1
  end type
  type(button_t), save :: buttonlist(0:MAXBUTTONS-1)
  integer, save :: switchlist(0:99)=0, numswitches=0
  type anim_t
    logical :: istexture=.false.
    integer :: picnum=0, basepic=0, numpics=0, speed=0
  end type
  type(anim_t), save :: anims(0:31)
  integer, save :: numanims=0
  ! vldoor_e, floor_e, ceiling_e, plattype_e
  integer, parameter :: dNormal=0, dClose30ThenOpen=1, dClose=2, dOpen=3, dRaiseIn5=4, dBlazeRaise=5, dBlazeOpen=6, dBlazeClose=7
  integer, parameter :: lowerFloor=0, lowerFloorToLowest=1, turboLower=2, raiseFloor=3, raiseFloorToNearest=4, &
    raiseToTexture=5, lowerAndChange=6, raiseFloor24=7, raiseFloor24AndChange=8, raiseFloorCrush=9, raiseFloorTurbo=10, &
    donutRaise=11, raiseFloor512=12
  integer, parameter :: lowerToFloor=0, raiseToHighest=1, lowerAndCrush=2, crushAndRaise=3, fastCrushAndRaise=4, &
    silentCrushAndRaise=5
  integer, parameter :: perpetualRaise=0, downWaitUpStay=1, raiseAndChange=2, raiseToNearestAndChange=3, blazeDWUS=4
  integer, parameter :: plUp=0, plDown=1, plWaiting=2, plStasis=3
  integer, parameter :: mpOk=0, mpCrushed=1, mpPastdest=2

  ! ---- game ----
  type(mapthing_t), save :: playerstarts(0:3), deathmatchstarts(0:9)
  integer, save :: numdmstarts=0, bodyqueslot=0
  type(mobj_ref), save :: bodyque(0:31)
  integer, save :: d_skill=0, d_episode=1, d_map=1
  integer(int8), allocatable, save, target :: demobuf(:)
  integer, save :: demo_p=0, demo_end=0
  logical, save :: demo_finished=.false., quit_requested=.false.
  character(len=256), save :: defdemoname=' ', savename=' '
  character(len=24), save :: savedescription=' '
  integer, save :: savegameslot=0
  logical, save :: sendpause=.false., sendsave=.false.

  abstract interface
    logical function thing_fn(thing)
      import mobj_t
      type(mobj_t), target :: thing
    end function
    logical function line_fn(li)
      integer, value :: li
    end function
    logical function trav_fn(in)
      import intercept_t
      type(intercept_t), intent(in) :: in
    end function
  end interface
contains
  include 'p_maputl.inc'
  include 'p_map.inc'
  include 'p_sight.inc'
  include 'p_mobj.inc'
  include 'p_user.inc'
  include 'p_enemy.inc'
  include 'p_pspr.inc'
  include 'p_inter.inc'
  include 'p_spec.inc'
  include 'p_movers.inc'
  include 'p_setup.inc'
  include 'g_game.inc'
  include 'p_saveg.inc'
end module m_play
