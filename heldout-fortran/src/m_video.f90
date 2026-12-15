! Software frame buffer and patch drawing (spec chapters 09 §V and 10 §10.0)
module m_video
  use m_wad
  implicit none
  integer, parameter :: SCREENW=320, SCREENH=200
  ! 0 = visible frame, 1 = view border / intermission background, 4 = status bar background (rows 168..199)
  integer, save :: screens(0:SCREENW*SCREENH-1, 0:4)=0
  integer, save :: palnum=0                   ! current PLAYPAL page
  integer, save :: hufont(0:62)=-1
  logical, save :: font_ready=.false.
contains
  integer function patch_width(l)
    integer, intent(in) :: l
    patch_width = i16(lumppos(l))
  end function
  integer function patch_height(l)
    integer, intent(in) :: l
    patch_height = i16(lumppos(l)+2)
  end function

  subroutine V_DrawPatch(x0, y0, scrn, l, flipped)
    integer, intent(in) :: x0, y0, scrn, l
    logical, intent(in), optional :: flipped
    integer :: p, w, h, x, y, c, cc, q, td, n, i, d
    logical :: fl
    if (l < 0) return
    p = lumppos(l)
    w = i16(p); h = i16(p+2)
    x = x0 - i16(p+4); y = y0 - i16(p+6)
    if (x < 0 .or. y < 0 .or. x + w > SCREENW .or. y + h > SCREENH) return
    fl = .false.
    if (present(flipped)) fl = flipped
    do c = 0, w-1
      cc = c
      if (fl) cc = w - 1 - c
      q = p + i32(p + 8 + 4*cc)
      do
        td = u8(q)
        if (td == 255) exit
        n = u8(q+1)
        d = (y + td)*SCREENW + x + c
        do i = 0, n-1
          if (d >= 0 .and. d < SCREENW*SCREENH) screens(d, scrn) = u8(q + 3 + i)
          d = d + SCREENW
        end do
        q = q + n + 4
      end do
    end do
  end subroutine

  subroutine V_CopyRect(x, y, src, w, h, dst)
    integer, intent(in) :: x, y, src, w, h, dst
    integer :: j, o
    do j = y, y+h-1
      o = j*SCREENW + x
      screens(o:o+w-1, dst) = screens(o:o+w-1, src)
    end do
  end subroutine

  subroutine V_DrawName(x, y, name)
    integer, intent(in) :: x, y
    character(len=*), intent(in) :: name
    call V_DrawPatch(x, y, 0, W_GetNumForName(name))
  end subroutine

  subroutine font_init()
    integer :: i
    character(len=8) :: n
    if (font_ready) return
    do i = 0, 62
      write(n, '("STCFN",i3.3)') i+33
      hufont(i) = W_GetNumForName(n)
    end do
    font_ready = .true.
  end subroutine

  ! HUD style text line; stops at the right screen edge
  subroutine V_DrawText(x0, y, text, cursor)
    integer, intent(in) :: x0, y
    character(len=*), intent(in) :: text
    logical, intent(in) :: cursor
    integer :: x, i, c, w
    x = x0
    do i = 1, len(text)
      c = iachar(text(i:i))
      if (c >= 97 .and. c <= 122) c = c - 32
      if (c >= 33 .and. c <= 95) then
        w = patch_width(hufont(c-33))
        if (x + w > SCREENW) exit
        call V_DrawPatch(x, y, 0, hufont(c-33))
        x = x + w
      else
        x = x + 4
        if (x >= SCREENW) exit
      end if
    end do
    if (cursor) then
      if (x + patch_width(hufont(62)) <= SCREENW) call V_DrawPatch(x, y, 0, hufont(62))
    end if
  end subroutine

  integer function V_TextWidth(text) result(w)
    character(len=*), intent(in) :: text
    integer :: i, c
    w = 0
    do i = 1, len(text)
      c = iachar(text(i:i))
      if (c >= 97 .and. c <= 122) c = c - 32
      if (c >= 33 .and. c <= 95) then
        w = w + patch_width(hufont(c-33))
      else
        w = w + 4
      end if
    end do
  end function
end module m_video
