! The game simulation: objects, movement, monsters, weapons, specials, level loading.
module p_sim
  use iso_fortran_env, only: int8, int16, int32, int64
  use gen_tables
  use m_fixed
  use m_defs
  use m_wad
  use m_info
  use m_sound
  implicit none

  ! callback codes
  integer, parameter :: CB_CHECKLINE = 1, CB_ADDLINES = 2, CB_CHECKTHING = 3, CB_ADDTHINGS = 4, CB_STOMP = 5, &
       CB_RADIUS = 6, CB_CHANGESECTOR = 7, CB_VILECHECK = 8
  integer, parameter :: TRAV_SLIDE = 1, TRAV_AIM = 2, TRAV_SHOOT = 3, TRAV_USE = 4
  ! plane move results
  integer, parameter :: RES_OK = 0, RES_CRUSHED = 1, RES_PASTDEST = 2
  ! door types
  integer, parameter :: DR_NORMAL = 0, DR_CLOSE30THENOPEN = 1, DR_CLOSE = 2, DR_OPEN = 3, DR_RAISEIN5MINS = 4, &
       DR_BLAZERAISE = 5, DR_BLAZEOPEN = 6, DR_BLAZECLOSE = 7
  ! floor types
  integer, parameter :: FT_LOWERFLOOR = 0, FT_LOWERTOLOWEST = 1, FT_TURBOLOWER = 2, FT_RAISEFLOOR = 3, &
       FT_RAISEFLOORTONEAREST = 4, FT_RAISETOTEXTURE = 5, FT_LOWERANDCHANGE = 6, FT_RAISEFLOOR24 = 7, &
       FT_RAISEFLOOR24ANDCHANGE = 8, FT_RAISEFLOORCRUSH = 9, FT_RAISEFLOORTURBO = 10, FT_DONUTRAISE = 11, &
       FT_RAISEFLOOR512 = 12
  ! ceiling types
  integer, parameter :: CT_LOWERTOFLOOR = 0, CT_RAISETOHIGHEST = 1, CT_LOWERANDCRUSH = 2, CT_CRUSHANDRAISE = 3, &
       CT_FASTCRUSHANDRAISE = 4, CT_SILENTCRUSHANDRAISE = 5
  ! lift types
  integer, parameter :: PT_PERPETUALRAISE = 0, PT_DOWNWAITUPSTAY = 1, PT_RAISEANDCHANGE = 2, &
       PT_RAISETONEARESTANDCHANGE = 3, PT_BLAZEDWUS = 4

  integer, parameter :: deh_initial_health = 100, deh_initial_bullets = 50

  ! traces (chapter 05)
  integer(int32) :: tr_x = 0, tr_y = 0, tr_dx = 0, tr_dy = 0
  integer(int32), allocatable :: ic_frac(:)
  logical, allocatable :: ic_isaline(:)
  integer, allocatable :: ic_ref(:)
  integer :: nintercepts = 0
  integer(int32) :: st_x = 0, st_y = 0, st_dx = 0, st_dy = 0, t2x = 0, t2y = 0
  integer(int32) :: sightzstart = 0, topslope = 0, bottomslope = 0
  integer(int32) :: bulletslope = 0
  ! movement and attacks
  integer :: slidemo = 0, bestslideline = -1
  integer(int32) :: bestslidefrac = 0, tmxmove = 0, tmymove = 0
  integer :: shootthing = 0
  integer(int32) :: shootz = 0, aimslope = 0
  integer :: la_damage = 0
  integer :: usething = 0
  integer :: bombspot = 0, bombsource = 0, bombdamage = 0
  integer(int32) :: viletryx = 0, viletryy = 0
  integer :: corpsehit = 0
  integer :: soundtarget = 0

  ! specials
  integer :: activeceilings(30) = 0, activeplats(30) = 0
  integer :: switchlist(0:2*NUMSWITCHES+1) = 0
  integer :: numswitchlist = 0
  integer :: numanims = 0
  logical :: anim_istexture(NUMANIMDEFS) = .false.
  integer :: anim_basepic(NUMANIMDEFS) = 0, anim_numpics(NUMANIMDEFS) = 0, anim_speed(NUMANIMDEFS) = 8
  integer :: linespeciallist(66) = 0
  integer :: numlinespecials = 0
  integer :: timelimit = 0

  ! texture definitions (for the renderer)
  integer, allocatable :: tex_npatch(:), tex_pfirst(:)
  integer, allocatable :: tp_x(:), tp_y(:), tp_lump(:)
  integer :: ntp = 0
  integer :: lastflat = 0

contains
  include 'p_tick.inc'
  include 'p_maputl.inc'
  include 'p_map.inc'
  include 'p_mobj.inc'
  include 'p_enemy.inc'
  include 'p_pspr.inc'
  include 'p_inter.inc'
  include 'p_user.inc'
  include 'p_spec.inc'
  include 'p_setup.inc'
end module p_sim
