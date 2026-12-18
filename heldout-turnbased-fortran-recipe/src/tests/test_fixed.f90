! Checks of chapter 02 against values stated in the spec text.
program test_fixed
  use iso_fortran_env, only: int32
  use m_fixed
  use gen_tables
  implicit none
  integer :: nfail = 0
  ! 02 sec. 2
  call check('mul -1*1', fixedmul(-1, 1), -1)
  call check('mul 2.0*3.0', fixedmul(2*FRACUNIT, 3*FRACUNIT), 6*FRACUNIT)
  call check('mul wrap', fixedmul(MAXINT, 2*FRACUNIT), -2)
  ! 02 sec. 3 table
  call check('div b=0 a>=0', fixeddiv(5, 0), MAXINT)
  call check('div b=0 a=0', fixeddiv(0, 0), MAXINT)
  call check('div b=0 a<0', fixeddiv(-5, 0), MININT)
  call check('div a=0', fixeddiv(0, 12345), 0)
  call check('div b=min a>=0', fixeddiv(7, MININT), MININT)
  call check('div b=min a<0', fixeddiv(-7, MININT), MAXINT)
  call check('div 1/2', fixeddiv(FRACUNIT, 2*FRACUNIT), FRACUNIT/2)
  call check('div -3/2 trunc', fixeddiv(-3, 2*FRACUNIT), -1)
  call check('div overflow same sign', fixeddiv(16384*5, 4), MAXINT)
  call check('div limit', fixeddiv(16384*4, 5), 16384*4*65536/5)
  call check('div a=min b=1 wraps', fixeddiv(MININT, 1), 0)
  call check('div a=min b=65536', fixeddiv(MININT, 65536), MININT)
  ! 02 sec. 5
  call check('angle east', point_to_angle(0, 0, 100*FRACUNIT, 0), 0)
  call check('angle north', point_to_angle(0, 0, 0, 100*FRACUNIT), int(z'3FFFFFFF', int32))
  call check('angle west', point_to_angle(0, 0, -100*FRACUNIT, 0), int(z'7FFFFFFF', int32))
  call check('angle south', point_to_angle(0, 0, 0, -100*FRACUNIT), ANG270)
  call check('angle same', point_to_angle(5, 5, 5, 5), 0)
  call check('angle close = 45', point_to_angle(0, 0, 100, 0), ANG45)
  call check('angle 45', point_to_angle(0, 0, 100*FRACUNIT, 100*FRACUNIT), ANG90 - 1 - tantoangle(2048))
  ! 02 sec. 6
  call check('dist 3,4', approx_distance(3*FRACUNIT, -4*FRACUNIT), 4*FRACUNIT + 3*FRACUNIT - (3*FRACUNIT)/2)
  call check('dist odd', approx_distance(-3, 0), 3)
  call check('dist min (smaller is MININT)', approx_distance(MININT, 0), -1073741824)
  ! 02 sec. 7
  call check('walldist 0', point_to_dist(0, 0, 0, 0), 0)
  call check('walldist axis', point_to_dist(0, 0, 100*FRACUNIT, 0), fixeddiv(100*FRACUNIT, finesine(shiftr(tantoangle(0)+ANG90, 19))))
  ! 02 sec. 4 tables
  call check('sine 0', finesine(0), 25)
  call check('cos idx 0', finecosine(0), finesine(2048))
  call check('tan past end', finetangent_x(4096 + 3), finesine(3))
  call check('sine before start', finesine_x(-2), finetangent(4094))
  call check('atan 2048 = 45deg', tantoangle(2048), ANG45)
  ! 02 sec. 9
  call m_clearrandom()
  call check('first draw', p_random(), 8)
  call check('second draw', p_random(), 109)
  call check('display first', m_random(), 8)
  call check('subrandom', p_subrandom(), 220 - 222)
  call check('unsigned lt', merge(1, 0, ult(1, -1)), 1)
  call check('unsigned gt', merge(1, 0, ugt(ANG180, ANG90)), 1)
  if (nfail > 0) then
    write (*, '(i0,a)') nfail, ' FAILED'
    error stop 1
  end if
  write (*, '(a)') 'all ok'
contains
  subroutine check(name, got, want)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: got, want
    if (got /= want) then
      write (*, '(a,a,i0,a,i0)') name, ': got ', got, ' want ', want
      nfail = nfail + 1
    end if
  end subroutine check
end program test_fixed
