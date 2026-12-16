! Stands in for the window when SDL2 isn't installed: only runs without a window work
module window
  use state, only: event_t
  use, intrinsic :: iso_fortran_env, only: int16
  implicit none
contains
  logical function win_open()
    win_open = .false.
  end function
  subroutine win_close()
  end subroutine
  logical function win_poll(ev, quit, lost, wheel)
    type(event_t), intent(out) :: ev
    logical, intent(out) :: quit, lost
    integer, intent(out) :: wheel
    ev = event_t(); quit = .false.; lost = .false.; wheel = 0
    win_poll = .false.
  end function
  subroutine win_show(pic, rgb)
    integer, intent(in) :: pic(0:63999), rgb(0:2, 0:255)
    if (pic(0) + rgb(0, 0) < 0) return
  end subroutine
  subroutine win_grab(on)
    logical, intent(in) :: on
    if (on) return
  end subroutine
  integer function win_ms()
    win_ms = 0
  end function
  subroutine win_sleep(ms)
    integer, intent(in) :: ms
    if (ms > 0) return
  end subroutine
  integer function win_audio_waiting()
    win_audio_waiting = -1
  end function
  subroutine win_audio(buf)
    integer(int16), intent(in) :: buf(:)
    if (size(buf) == 0) return
  end subroutine
end module window
