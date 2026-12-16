! The screen of 320 x 200 and drawing pictures on it (chapter 10 §0.2, chapter 09 §1.2).
module m_draw
  use m_res
  implicit none
  public
  integer(int16), target :: scr(0:319, 0:199) = 0          ! color numbers; -1 is see-through, for the views of 640 x 400
  integer(int16), target :: sbar(0:319, 0:31) = 0          ! the empty status bar
  integer(int16), target :: back(0:319, 0:199) = 0         ! the view border
  integer :: fonth = 7
contains
  subroutine patch(x0, y0, name, flip)
    integer, intent(in) :: x0, y0
    character(len=*), intent(in) :: name
    logical, intent(in), optional :: flip
    call patchto(scr, 200, x0, y0, getpicn(name), flip)
  end subroutine patch
  subroutine patchto(b, h, x0, y0, p, flip)
    integer, intent(in) :: h, x0, y0
    integer(int16), intent(inout) :: b(0:319, 0:h-1)
    type(pic_t), intent(in) :: p
    logical, intent(in), optional :: flip
    integer :: x, y, i, j, c
    logical :: f
    x = x0 - p%lo; y = y0 - p%to
    if (x < 0 .or. x + p%w > 320 .or. y < 0 .or. y + p%h > h) call fatal('Bad V_DrawPatch')
    f = .false.; if (present(flip)) f = flip
    do i = 0, p%w-1
      c = merge(p%w-1-i, i, f)
      do j = 0, p%h-1
        if (p%px(j, c) >= 0) b(x+i, y+j) = p%px(j, c)
      end do
    end do
  end subroutine patchto
  subroutine tile(b, h, flat)                              ! a flat in tiles of 64 from the top left corner
    integer, intent(in) :: h, flat
    integer(int16), intent(inout) :: b(0:319, 0:h-1)
    integer(int8), pointer, contiguous :: f(:)
    integer :: x, y
    f => flatpx(flat)
    do y = 0, h-1; do x = 0, 319; b(x, y) = int(u8(f(iand(y, 63)*64 + iand(x, 63))), int16); end do; end do
  end subroutine tile
  function fontpic(c) result(p)                            ! the picture of a character, or null
    character(len=1), intent(in) :: c
    type(pic_t), pointer :: p
    integer :: k
    character(len=8) :: n
    k = iachar(c); if (k >= 97 .and. k <= 122) k = k - 32
    p => null(); if (k < 33 .or. k > 95) return
    write (n, '("STCFN",i3.3)') k
    p => getpicn(n)
  end function fontpic
  integer function textw(s)
    character(len=*), intent(in) :: s
    integer :: i
    type(pic_t), pointer :: p
    textw = 0
    do i = 1, len(s)
      p => fontpic(s(i:i))
      if (associated(p)) then; textw = textw + p%w; else; textw = textw + 4; end if
    end do
  end function textw
  subroutine print(x0, y, s)                               ! one line of a menu or the like
    integer, intent(in) :: x0, y
    character(len=*), intent(in) :: s
    integer :: i, x, yy
    type(pic_t), pointer :: p
    x = x0; yy = y
    do i = 1, len(s)
      if (s(i:i) == achar(10)) then; x = x0; yy = yy + 12; cycle; end if
      p => fontpic(s(i:i))
      if (.not. associated(p)) then; x = x + 4; cycle; end if
      if (x + p%w > 320) exit
      if (yy - p%to >= 0 .and. yy - p%to + p%h <= 200 .and. x - p%lo >= 0) call patchto(scr, 200, x, yy, p)
      x = x + p%w
    end do
  end subroutine print
end module m_draw
