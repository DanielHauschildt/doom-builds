! Command line helpers
module m_args
  implicit none
contains
  integer function arg_index(name) result(r)
    character(len=*), intent(in) :: name
    character(len=64) :: a
    integer :: i
    r = 0
    do i = 1, command_argument_count()
      call get_command_argument(i, a)
      if (a == name) then
        r = i
        return
      end if
    end do
  end function
  logical function has_arg(name)
    character(len=*), intent(in) :: name
    has_arg = arg_index(name) > 0
  end function
  subroutine get_arg(name, val, found)
    character(len=*), intent(in) :: name
    character(len=*), intent(out) :: val
    logical, intent(out) :: found
    integer :: i
    i = arg_index(name)
    val = ' '
    found = i > 0 .and. i < command_argument_count()
    if (found) call get_command_argument(i+1, val)
  end subroutine
  integer function int_arg(name, default) result(r)
    character(len=*), intent(in) :: name
    integer, intent(in) :: default
    character(len=64) :: v
    logical :: f
    integer :: ios
    r = default
    call get_arg(name, v, f)
    if (.not. f) return
    read(v, *, iostat=ios) r
    if (ios /= 0) r = default
  end function
end module m_args
