! IWAD DEHACKED lump, Freedoom subset (spec chapter 15)
module m_deh
  use m_wad
  use m_state
  use m_strings
  implicit none
contains
  subroutine deh_apply()
    integer :: l, p, pend, n, block, idx, e, v, ios, a, b, c, i, k
    character(len=2000) :: line, key, val, acc
    logical :: cont
    l = W_CheckNumForName('DEHACKED')
    if (l < 0) return
    p = lumppos(l); pend = p + lumpsize(l)
    block = 0; idx = 0; cont = .false.; acc = ' '
    do while (p < pend)
      n = 0; line = ' '
      do while (p < pend)
        c = u8(p); p = p + 1
        if (c == 10) exit
        if (c == 13) cycle
        if (c == 9) c = 32
        if (n < len(line)) then
          n = n + 1; line(n:n) = achar(c)
        end if
      end do
      line = adjustl(line)
      if (cont) then
        acc = trim(acc)//trim(line)
        call finish_string(); cycle
      end if
      if (line == ' ' .or. line(1:1) == '#') cycle
      e = index(line, '=')
      ! block headers
      if (line(1:1) == '[') then
        block = 0
        if (upper(line(1:6)) == '[PARS]') block = 2
        if (upper(line(1:9)) == '[STRINGS]') block = 3
        cycle
      end if
      if (block /= 3 .and. e == 0) then
        if (block == 2 .and. line(1:4) == 'par ') then
          i = index(line, '#')
          if (i > 0) line = line(1:i-1)
          read(line(5:), *, iostat=ios) a, b, c
          if (ios == 0) then
            if (a >= 1 .and. a <= 3 .and. b >= 1 .and. b <= 9) pars1(b, a) = c
          else
            read(line(5:), *, iostat=ios) a, b
            if (ios == 0 .and. a >= 1 .and. a <= 32) cpars(a) = b
          end if
          cycle
        end if
        block = 0
        if (line(1:6) == 'Frame ') then
          read(line(7:), *, iostat=ios) idx
          if (ios == 0 .and. idx >= 0 .and. idx < NUMSTATES) block = 1
        end if
        cycle
      end if
      if (e == 0) cycle
      key = line(1:e-1); val = adjustl(line(e+1:))
      select case (block)
      case (1)
        read(val, *, iostat=ios) v
        if (ios /= 0) cycle
        select case (key)
        case ('Sprite number'); st_sprite(idx) = v
        case ('Sprite subnumber'); st_frame(idx) = v
        case ('Duration'); st_tics(idx) = v
        case ('Next frame'); st_next(idx) = v
        case ('Unknown 1'); st_misc1(idx) = v
        case ('Unknown 2'); st_misc2(idx) = v
        end select
      case (3)
        acc = val
        call finish_string()
      end select
    end do
  contains
    subroutine finish_string()
      integer :: j, m, q
      character(len=2000) :: r
      j = len_trim(acc)
      if (j > 0) then
        if (acc(j:j) == '\') then
          acc(j:j) = ' '; cont = .true.
          return
        end if
      end if
      cont = .false.
      r = ' '; m = 0; q = 1
      do while (q <= j)
        if (acc(q:q) == '\' .and. q < j) then
          if (acc(q+1:q+1) == 'n') then
            m = m + 1; r(m:m) = nl; q = q + 2; cycle
          end if
        end if
        m = m + 1; r(m:m) = acc(q:q); q = q + 1
      end do
      do k = 1, NUMSTRINGS
        if (strname(k) == key) strtab(k) = r
      end do
    end subroutine
  end subroutine
end module m_deh
