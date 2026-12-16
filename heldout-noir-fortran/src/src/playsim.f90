! The simulation of a level: objects, movement, monsters, weapons, sectors (chapters 04 to 08).
! One module, because the rules call each other in every direction.
module playsim
  use state
  use wad
  use texdata
  use sound
  implicit none
  public

  integer, parameter :: onfloorz = minint, onceilingz = maxint
  integer, parameter :: viewheight0 = 41*fracunit, meleerange = 64*fracunit, missilerange = 32*64*fracunit
  integer, parameter :: maxmove = 30*fracunit, gravity = fracunit, maxradius = 32*fracunit
  integer, parameter :: s_play = 149, s_play_run1 = 150, s_play_atk1 = 154, s_play_atk2 = 155, s_gibs = 895, &
    s_puff3 = 95, s_blood2 = 91, s_blood3 = 92, s_brainexplode1 = 799, s_vile_heal1 = 266, s_chain1 = 52, s_saw = 67

  type mapthing_t
    integer :: x = 0, y = 0, ang = 0, typ = 0, opt = 0
  end type
  type(mapthing_t), save :: playerstarts(0:3), deathmatchstarts(0:9)
  logical, save :: starthere(0:3) = .false., startever(0:3) = .false.
  integer, save :: numdmstarts = 0

  ! objects live in blocks that are used again when a level is loaded
  integer, parameter :: blocksize = 512
  type objblock
    type(mobj), pointer :: a(:) => null()
  end type
  type(objblock), allocatable, save :: objblocks(:)
  integer, save :: numobjblocks = 0, numobjs = 0

  ! items that come back
  type(mapthing_t), save :: itemque(0:127)
  integer, save :: itemtime(0:127) = 0, iquehead = 0, iquetail = 0
  ! bodies of dead players
  type(mobjref), save :: bodyque(0:31)
  integer, save :: bodyqueslot = 0

  ! results of the position check
  type(mobj), pointer, save :: tmthing => null()
  integer, save :: tmflags = 0, tmx = 0, tmy = 0
  integer, save :: tmleft = 0, tmright = 0, tmtop = 0, tmbottom = 0
  integer, save :: tmfloorz = 0, tmceilingz = 0, tmdropoffz = 0, ceilingline = -1
  integer, parameter :: maxspechit = 65536
  integer, save :: spechit(0:maxspechit-1) = 0, numspechit = 0
  logical, save :: floatok = .false.
  integer, save :: opentop = 0, openbottom = 0, openrange = 0, lowfloor = 0
  logical, save :: crushing = .false., nofit = .false., insqueeze = .false.

  ! traces
  integer, parameter :: maxintercepts = 65536
  type intercept_t
    integer :: frac = 0, line = -1
    type(mobj), pointer :: thing => null()
  end type
  type(intercept_t), save :: intercepts(0:maxintercepts-1)
  integer, save :: numintercepts = 0
  integer, save :: tracex = 0, tracey = 0, tracedx = 0, tracedy = 0
  ! sliding
  type(mobj), pointer, save :: slidemo => null()
  integer, save :: bestslidefrac = 0, bestslideline = -1, tmxmove = 0, tmymove = 0
  ! aiming and shooting
  type(mobj), pointer, save :: linetarget => null(), shootthing => null(), usething => null()
  integer, save :: shootz = 0, la_damage = 0, attackrange = 0, aimslope = 0, topslope = 0, bottomslope = 0
  ! sight
  integer, save :: sightzstart = 0, sx1 = 0, sy1 = 0, sx2 = 0, sy2 = 0, sdx = 0, sdy = 0, stopslope = 0, sbottom = 0

  logical, save :: onground = .false.
  integer, save :: bulletslope = 0
  type(mobjref), save :: braintargets(0:1023)
  integer, save :: numbraintargets = 0, braintargeton = 0, braineasy = 0

  ! movers and switches
  type(mobjref), save :: activeceilings(0:29), activeplats(0:29)
  integer, save :: btn_line(0:15) = -1, btn_where(0:15) = 0, btn_texture(0:15) = 0, btn_timer(0:15) = 0, btn_sector(0:15) = -1
  integer, save :: scrollers(0:63) = 0, numscrollers = 0
  integer, save :: leveltimecount = 0
  logical, save :: leveltimer = .false.
  integer, allocatable, save :: swtex(:)
  integer, save :: numswitches = 0
  integer, save :: an_base(0:63) = 0, an_num(0:63) = 0, numanims = 0
  logical, save :: an_tex(0:63) = .false.

  integer, parameter :: xspeed(0:7) = [65536, 47000, 0, -47000, -65536, -47000, 0, 47000]
  integer, parameter :: yspeed(0:7) = [0, 47000, 65536, 47000, 0, -47000, -65536, -47000]
  integer, parameter :: opposite(0:8) = [4, 5, 6, 7, 0, 1, 2, 3, 8]

  type(mobj), target, save :: nobody             ! stands in for a missing object

contains
  include 'p_mobj.inc'
  include 'p_map.inc'
  include 'p_sight.inc'
  include 'p_enemy.inc'
  include 'p_inter.inc'
  include 'p_pspr.inc'
  include 'p_user.inc'
  include 'p_spec.inc'
  include 'p_setup.inc'
end module playsim
