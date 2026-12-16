! The game itself: everything that happens in a level (chapters 04 to 08 and VARIANT §1 to §6).
module m_sim
  use m_world
  use m_res
  use m_snd
  implicit none
  public
  logical :: crushchange = .false., nofit = .false.
  integer :: trx = 0, try = 0, trdx = 0, trdy = 0
  integer, parameter :: MAXIC = 200000
  integer :: icn = 0, icbase = 0, ic_frac(MAXIC), ic_id(MAXIC)
  logical :: ic_line(MAXIC)
  integer :: slidemo = 0, bestslide = 0, bestline = -1
  integer :: shooter = 0, shootz = 0, topslope = 0, botslope = 0, aimslope = 0, attdmg = 0, attpaint = 0, attang = 0
  logical :: atthit = .false.
  integer :: usemo = 0, mark_frac = -1
  integer :: sgx = 0, sgy = 0, sgz = 0, sgx2 = 0, sgy2 = 0, sgdx = 0, sgdy = 0, sgtop = 0, sgbot = 0
  logical :: stormdmg = .false.
  integer :: splatcount = 0
  integer, allocatable :: splatmark(:)
  integer :: freemv(MAXMV) = 0, nfreemv = 0
  logical :: menu_open = .false.
  integer, parameter :: ONFLOOR = MININT, ONCEIL = MAXINT
  abstract interface
    subroutine hook_i()
    end subroutine hook_i
  end interface
  procedure(hook_i), pointer :: on_local_spawn => null()
  integer :: nanim = 0, anfirst(32) = 0, ancount(32) = 0, nswitch = 0, swtex(100) = -1, maplump = 0
  logical :: anflat(32) = .false.
contains
  include 'p_map.inc'
  include 'p_mobj.inc'
  include 'p_inter.inc'
  include 'p_enemy.inc'
  include 'p_pspr.inc'
  include 'p_spec.inc'
  include 'p_setup.inc'
end module m_sim
