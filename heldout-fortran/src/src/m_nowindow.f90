! Stand-in for m_window in the build that does not link SDL2
module m_window
  use m_menu
  implicit none
  logical, parameter :: have_window = .false.
contains
  logical function window_run(scale, maxtics, fullscreen_) result(ok)
    integer, intent(in) :: scale, maxtics
    logical, intent(in) :: fullscreen_
    ok = .false.
    if (scale < 0 .or. maxtics < 0 .or. fullscreen_) return
  end function
end module m_window
