! The game simulation (chapters 04-08 and the Stealth variant). One module built from include files so that
! the many mutually recursive rules can call each other freely.
module play
  use fixed
  use gen_tables
  use doomdata
  use wad
  use rdata
  use mapload
  use sound
  use ui
  implicit none

  integer, parameter :: WEAPONTOP = 32 * FRACUNIT, WEAPONBOTTOM = 128 * FRACUNIT
  integer, parameter :: LOWERSPEED = 6 * FRACUNIT, RAISESPEED = 6 * FRACUNIT
  integer :: orig_item_sprite(0:NUMMOBJTYPES-1) = -1
  ! ---- callback modes ----
  integer, parameter :: CB_CHECKLINE = 1, CB_ADDLINES = 2
  integer, parameter :: CB_CHECKTHING = 11, CB_ADDTHINGS = 12, CB_RADIUSATTACK = 13, CB_CHANGESECTOR = 14, &
       CB_STOMP = 15, CB_VILECHECK = 16
  integer, parameter :: TR_SLIDE = 21, TR_AIM = 22, TR_SHOOT = 23, TR_USE = 24

  ! ---- results that later rules read (chapter 05 §0.2) ----
  integer :: opentop = 0, openbottom = 0, lowfloor = 0, openrange = 0
  integer :: tmthing = 0, tmflags = 0, tmx = 0, tmy = 0
  integer :: tmbbox(0:3) = 0
  integer :: tmfloorz = 0, tmceilingz = 0, tmdropoffz = 0
  integer :: ceilingline = -1
  integer, allocatable :: spechit(:)
  integer :: numspechit = 0
  logical :: floatok = .false.
  logical :: crushchange = .false., nofit = .false.
  integer :: attackrange = 0, linetarget = 0, aimslope = 0, shootz = 0, shootthing = 0, la_damage = 0
  integer :: topslope = 0, bottomslope = 0
  integer :: bombspot = 0, bombsource = 0, bombdamage = 0
  integer :: usething = 0
  integer :: slidemo = 0, bestslidefrac = 0, bestslideline = -1, tmxmove = 0, tmymove = 0
  ! traces
  integer :: trace_x = 0, trace_y = 0, trace_dx = 0, trace_dy = 0
  integer, allocatable :: ic_frac(:), ic_d(:)
  logical, allocatable :: ic_isline(:)
  integer :: numintercepts = 0
  logical :: earlyout = .false.
  integer :: bulletslope = 0
  ! sight
  integer :: strace_x = 0, strace_y = 0, strace_dx = 0, strace_dy = 0, sight_t2x = 0, sight_t2y = 0
  integer :: sightzstart = 0, sight_topslope = 0, sight_bottomslope = 0

  ! ---- player movement ----
  logical :: onground = .false.

  ! ---- items to come back (chapter 04 §8.2) ----
  integer :: itemrespawnque(5, 0:127) = 0
  integer :: itemrespawntime(0:127) = 0
  integer :: iquehead = 0, iquetail = 0

  ! ---- monsters ----
  integer :: soundtarget_shot = 0        ! counter identifying a noise spreading (stealth hearing)
  integer :: braintargets(0:63) = 0
  integer :: numbraintargets = 0, braintargeton = 0
  logical :: brain_easy = .false.
  integer :: vileobj = 0, corpsehit = 0, viletryx = 0, viletryy = 0

  ! level
  logical :: level_loading = .false.
  logical :: stealth_log = .false.   ! diagnostic: STEALTH_LOG=1 prints every Stealth rule that fires
  integer :: maxammo_start(0:3) = [200, 50, 300, 50]
  integer :: deh_initial_health = 100, deh_initial_bullets = 50

  include 'p_spec_vars.inc'

contains

  ! ===================== callback dispatch =====================
  recursive logical function line_callback(mode, ld)
    integer, intent(in) :: mode, ld
    select case (mode)
    case (CB_CHECKLINE)
      line_callback = PIT_CheckLine(ld)
    case (CB_ADDLINES)
      line_callback = PIT_AddLineIntercepts(ld)
    case default
      line_callback = .true.
    end select
  end function

  recursive logical function thing_callback(mode, m)
    integer, intent(in) :: mode, m
    select case (mode)
    case (CB_CHECKTHING)
      thing_callback = PIT_CheckThing(m)
    case (CB_ADDTHINGS)
      thing_callback = PIT_AddThingIntercepts(m)
    case (CB_RADIUSATTACK)
      thing_callback = PIT_RadiusAttack(m)
    case (CB_CHANGESECTOR)
      thing_callback = PIT_ChangeSector(m)
    case (CB_STOMP)
      thing_callback = PIT_StompThing(m)
    case (CB_VILECHECK)
      thing_callback = PIT_VileCheck(m)
    case default
      thing_callback = .true.
    end select
  end function

  recursive logical function traverse_callback(mode, ic)
    integer, intent(in) :: mode, ic
    select case (mode)
    case (TR_SLIDE)
      traverse_callback = PTR_SlideTraverse(ic)
    case (TR_AIM)
      traverse_callback = PTR_AimTraverse(ic)
    case (TR_SHOOT)
      traverse_callback = PTR_ShootTraverse(ic)
    case (TR_USE)
      traverse_callback = PTR_UseTraverse(ic)
    case default
      traverse_callback = .true.
    end select
  end function

  ! ===================== thinkers =====================
  subroutine P_InitThinkers()
    if (allocated(th_next)) deallocate(th_next, th_prev, th_kind, th_idx, th_dead)
    allocate(th_next(0:1023), th_prev(0:1023), th_kind(0:1023), th_idx(0:1023), th_dead(0:1023))
    th_next(0) = 0; th_prev(0) = 0; th_kind(0) = 0; th_idx(0) = 0; th_dead(0) = .false.
    numthnodes = 0
    if (allocated(mobjs)) deallocate(mobjs)
    allocate(mobjs(1:1024))
    nummobjs = 0
    if (allocated(movers)) deallocate(movers)
    allocate(movers(1:256))
    nummovers = 0
    if (.not. allocated(spechit)) allocate(spechit(64))
    if (.not. allocated(ic_frac)) allocate(ic_frac(256), ic_d(256), ic_isline(256))
  end subroutine

  integer function P_AddThinker(kind, idx)
    integer, intent(in) :: kind, idx
    integer :: n, last
    integer, allocatable :: t(:)
    logical, allocatable :: tl(:)
    n = numthnodes + 1
    if (n > ubound(th_next, 1)) then
      allocate(t(0:2*n)); t(0:n-1) = th_next(0:n-1); call move_alloc(t, th_next)
      allocate(t(0:2*n)); t(0:n-1) = th_prev(0:n-1); call move_alloc(t, th_prev)
      allocate(t(0:2*n)); t(0:n-1) = th_kind(0:n-1); call move_alloc(t, th_kind)
      allocate(t(0:2*n)); t(0:n-1) = th_idx(0:n-1); call move_alloc(t, th_idx)
      allocate(tl(0:2*n)); tl(0:n-1) = th_dead(0:n-1); call move_alloc(tl, th_dead)
    end if
    numthnodes = n
    th_kind(n) = kind; th_idx(n) = idx; th_dead(n) = .false.
    last = th_prev(0)
    th_next(last) = n
    th_prev(n) = last
    th_next(n) = 0
    th_prev(0) = n
    P_AddThinker = n
  end function

  ! marks a thinker as removed; it is unlinked when the run of thinkers reaches it
  subroutine P_RemoveThinker(n)
    integer, intent(in) :: n
    th_dead(n) = .true.
  end subroutine

  ! new mover of a kind, with its thinker appended
  integer function P_NewMover(kind)
    integer, intent(in) :: kind
    type(mover_t), allocatable :: t(:)
    if (nummovers + 1 > size(movers)) then
      allocate(t(1:2*size(movers)))
      t(1:nummovers) = movers(1:nummovers)
      call move_alloc(t, movers)
    end if
    nummovers = nummovers + 1
    movers(nummovers) = mover_t()
    movers(nummovers)%kind = kind
    movers(nummovers)%thinker = P_AddThinker(kind, nummovers)
    P_NewMover = nummovers
  end function

  subroutine P_RemoveMover(m)
    integer, intent(in) :: m
    movers(m)%removed = .true.
    call P_RemoveThinker(movers(m)%thinker)
  end subroutine

  subroutine P_RunThinkers()
    integer :: n, nx
    n = th_next(0)
    do while (n /= 0)
      if (th_dead(n)) then
        nx = th_next(n)
        th_next(th_prev(n)) = nx
        th_prev(nx) = th_prev(n)
        n = nx
        cycle
      end if
      if (th_kind(n) == TK_MOBJ) then
        call P_MobjThinker(th_idx(n))
      else
        if (.not. movers(th_idx(n))%inactive) call T_MoverThinker(th_idx(n))
      end if
      n = th_next(n)
    end do
  end subroutine

  include 'p_maputl.inc'
  include 'p_map.inc'
  include 'p_mobj.inc'
  include 'p_enemy.inc'
  include 'p_pspr.inc'
  include 'p_inter.inc'
  include 'p_user.inc'
  include 'p_spec.inc'
  include 'p_setup.inc'
end module play
