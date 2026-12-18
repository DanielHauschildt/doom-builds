! Platform layer without window and sound. With -shotdir <dir> [-shotevery n] each n-th picture is written as a PPM file.
module i_null_state
  implicit none
  character(len=:), allocatable :: shotdir
  integer :: shotevery = 35, framecount = 0
  logical :: shots = .false.
end module

subroutine platform_init(nodraw)
  use d_args
  use i_null_state
  logical, intent(in) :: nodraw
  integer :: n
  character(len=:), allocatable :: shotdir_tmp
  if (has_value('-shotdir')) then
    shotdir = parm_value('-shotdir')
    shots = .true.
    if (has_value('-shotevery')) then
      shotdir_tmp = parm_value('-shotevery'); read(shotdir_tmp, *) n
      shotevery = n
    end if
  end if
end subroutine
subroutine platform_poll()
end subroutine
subroutine platform_wait()
end subroutine
subroutine platform_shutdown()
end subroutine
subroutine platform_audio_update()
end subroutine
subroutine platform_present()
  use iso_fortran_env, only: int8, int32
  use i_null_state
  use ui
  integer(int32) :: rgb(0:63999)
  integer(int8) :: b(0:3*64000-1)
  integer :: i, u
  character(len=512) :: fn
  character(len=32) :: hdr
  framecount = framecount + 1
  if (.not. shots) return
  if (mod(framecount, shotevery) /= 0) return
  call screen_to_rgb(rgb)
  do i = 0, 63999
    b(3*i) = int(iand(shiftr(rgb(i), 16), 255), int8)
    b(3*i+1) = int(iand(shiftr(rgb(i), 8), 255), int8)
    b(3*i+2) = int(iand(rgb(i), 255), int8)
  end do
  write(fn, '(a,a,i6.6,a)') shotdir, '/f', framecount, '.ppm'
  hdr = 'P6' // achar(10) // '320 200' // achar(10) // '255' // achar(10)
  open(newunit=u, file=trim(fn), access='stream', form='unformatted', status='replace')
  write(u) trim(hdr), b
  close(u)
end subroutine
