! Chapter 01 sec. 3.1 "the level" / chapter 04 sec. 1.1: one tic of a level, and the thinker loop.
submodule (m_play) p_tick
  implicit none
contains

  !> 01 sec. 3.1 level steps 3-7 (the caller has already decided that the level runs this tic)
  module procedure p_ticker
    integer(int32) :: i
    call pools_reserve(4096)          ! the only point where object/mover pools may grow (no pointers live here)
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i)) call p_playerthink(i)
    end do
    call p_runthinkers()
    call p_updatespecials()
    call p_respawnspecials()          ! returns at once unless deathmatch == 2 (04 sec. 8.2)
    leveltime = leveltime + 1
  end procedure p_ticker

  !> every object and mover in order of creation; new ones (appended at the end) still get their turn this tic.
  !> Removed thinkers are unlinked when the loop reaches them (their next link stays valid).
  module procedure p_runthinkers
    integer(int32) :: t
    t = th_next(0)
    do while (t /= 0)
      select case (th_kind(t))
      case (TH_REMOVED)
        call th_unlink(t)
      case (TH_MOBJ)
        call p_mobjthinker(th_ref(t))
      case (TH_DOOR)
        call t_verticaldoor(th_ref(t))
      case (TH_FLOOR)
        call t_movefloor(th_ref(t))
      case (TH_CEILING)
        call t_moveceiling(th_ref(t))
      case (TH_PLAT)
        call t_platraise(th_ref(t))
      case (TH_LIGHTFLASH)
        call t_lightflash(th_ref(t))
      case (TH_STROBE)
        call t_strobeflash(th_ref(t))
      case (TH_GLOW)
        call t_glow(th_ref(t))
      case (TH_FIREFLICKER)
        call t_fireflicker(th_ref(t))
      end select
      t = th_next(t)
    end do
  end procedure p_runthinkers

  !> 01 sec. 3.1 level steps 1-2 (without the variant): does the level run in this tic?
  module procedure p_levelruns
    runs = .true.
    if (paused) then
      runs = .false.
    else if (.not. netgame .and. menuactive .and. .not. demoplayback .and. players(consoleplayer)%viewz /= 1) then
      runs = .false.
    end if
  end procedure p_levelruns

end submodule p_tick
