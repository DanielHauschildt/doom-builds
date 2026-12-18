  recursive subroutine P_MobjThinker(m)
    integer, intent(in) :: m
  end subroutine
  recursive integer function P_SpawnMobj(x, y, z, t)
    integer, intent(in) :: x, y, z, t
    P_SpawnMobj = 1
  end function
  recursive subroutine P_RemoveMobj(m)
    integer, intent(in) :: m
  end subroutine
  recursive subroutine P_DamageMobj(t, i, s, d)
    integer, intent(in) :: t, i, s, d
  end subroutine
  integer function spread()
    spread = 0
  end function
  recursive logical function PIT_VileCheck(m)
    integer, intent(in) :: m
    PIT_VileCheck = .true.
  end function
  recursive subroutine set_state_void(m, s)
    integer, intent(in) :: m, s
  end subroutine
  recursive subroutine P_SpawnPuff(x, y, z)
    integer, intent(in) :: x, y, z
  end subroutine
  recursive subroutine P_SpawnBlood(x, y, z, d)
    integer, intent(in) :: x, y, z, d
  end subroutine
  recursive subroutine P_TouchSpecialThing(a, b)
    integer, intent(in) :: a, b
  end subroutine
