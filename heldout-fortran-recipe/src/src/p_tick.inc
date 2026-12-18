  ! ---------------------------------------------------------------- thinkers (chapter 04 section 1)
  subroutine thinkers_clear()
    if (.not. allocated(th_next)) then
      allocate(th_next(4096), th_prev(4096), th_kind(4096), th_ref(4096), th_removed(4096))
    end if
    nth = 0; th_head = 0; th_tail = 0
    if (.not. allocated(mo)) allocate(mo(4096))
    if (.not. allocated(mv)) allocate(mv(1024))
    nmo = 0; nmv = 0
  end subroutine

  integer function thinker_add(kind, ref)
    integer, intent(in) :: kind, ref
    integer :: n
    integer, allocatable :: t(:)
    logical, allocatable :: tl(:)
    if (nth + 1 > size(th_next)) then
      n = size(th_next) * 2
      allocate(t(n)); t(1:nth) = th_next(1:nth); call move_alloc(t, th_next)
      allocate(t(n)); t(1:nth) = th_prev(1:nth); call move_alloc(t, th_prev)
      allocate(t(n)); t(1:nth) = th_kind(1:nth); call move_alloc(t, th_kind)
      allocate(t(n)); t(1:nth) = th_ref(1:nth); call move_alloc(t, th_ref)
      allocate(tl(n)); tl(1:nth) = th_removed(1:nth); call move_alloc(tl, th_removed)
    end if
    nth = nth + 1
    th_next(nth) = 0; th_prev(nth) = th_tail; th_kind(nth) = kind; th_ref(nth) = ref; th_removed(nth) = .false.
    if (th_tail /= 0) then
      th_next(th_tail) = nth
    else
      th_head = nth
    end if
    th_tail = nth
    thinker_add = nth
  end function

  subroutine thinker_unlink(n)
    integer, intent(in) :: n
    if (th_prev(n) /= 0) then
      th_next(th_prev(n)) = th_next(n)
    else
      th_head = th_next(n)
    end if
    if (th_next(n) /= 0) then
      th_prev(th_next(n)) = th_prev(n)
    else
      th_tail = th_prev(n)
    end if
  end subroutine

  integer function new_mobj_slot()
    type(mobj_t), allocatable :: t(:)
    if (nmo + 1 > size(mo)) then
      allocate(t(size(mo) * 2))
      t(1:nmo) = mo(1:nmo)
      call move_alloc(t, mo)
    end if
    nmo = nmo + 1
    mo(nmo) = mobj_t()
    mo(nmo)%inuse = .true.
    new_mobj_slot = nmo
  end function

  integer function new_mover(kind)
    integer, intent(in) :: kind
    type(mover_t), allocatable :: t(:)
    if (nmv + 1 > size(mv)) then
      allocate(t(size(mv) * 2))
      t(1:nmv) = mv(1:nmv)
      call move_alloc(t, mv)
    end if
    nmv = nmv + 1
    mv(nmv) = mover_t()
    mv(nmv)%kind = kind
    mv(nmv)%thinker = thinker_add(kind, nmv)
    new_mover = nmv
  end function

  subroutine remove_mover(m)
    integer, intent(in) :: m
    mv(m)%removed = .true.
    th_removed(mv(m)%thinker) = .true.
  end subroutine

  subroutine run_thinkers()
    integer :: n, nx
    n = th_head
    do while (n /= 0)
      if (th_removed(n)) then
        nx = th_next(n)
        call thinker_unlink(n)
        n = nx
        cycle
      end if
      select case (th_kind(n))
      case (TK_MOBJ)
        call mobj_thinker(th_ref(n))
      case (TK_CEILING)
        if (mv(th_ref(n))%active) call t_move_ceiling(th_ref(n))
      case (TK_DOOR)
        call t_vertical_door(th_ref(n))
      case (TK_FLOOR)
        call t_move_floor(th_ref(n))
      case (TK_PLAT)
        if (mv(th_ref(n))%active) call t_plat_raise(th_ref(n))
      case (TK_FLASH)
        call t_light_flash(th_ref(n))
      case (TK_STROBE)
        call t_strobe_flash(th_ref(n))
      case (TK_GLOW)
        call t_glow(th_ref(n))
      case (TK_FIRE)
        call t_fire_flicker(th_ref(n))
      end select
      n = th_next(n)
    end do
  end subroutine
