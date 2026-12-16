! Cheats (chapter 01 section 9)
module cheat
  use playsim
  use dehacked
  implicit none
  private
  public :: cheat_key, check_cheat, cheats, cht_map

contains

  ! Offers a key to one cheat. True if it is complete now
  logical function check_cheat(c, key) result(done)
    type(cheat_t), intent(inout) :: c
    integer, intent(in) :: key
    done = .false.
    if (.not. c%works) return
    if (c%progress < c%len) then
      if (key == iachar(c%seq(c%progress+1:c%progress+1))) then
        c%progress = c%progress + 1
      else
        c%progress = 0
      end if
      c%got = 0
    else if (c%got < c%params) then
      c%got = c%got + 1
      c%param(c%got:c%got) = achar(iand(key, 255))
    end if
    if (c%progress >= c%len .and. c%got >= c%params) then
      c%progress = 0
      c%got = 0
      done = .true.
    end if
  end function

  subroutine say(key)
    character(len=*), intent(in) :: key
    call set_message(consoleplayer, txt(key))
  end subroutine

  subroutine cheat_key(key)
    integer, intent(in) :: key
    integer :: i, a, b, n, e, m, noclip
    logical :: dummy
    if (netgame) return
    associate (p => players(consoleplayer))
      if (gameskill /= 4) then
        noclip = merge(cht_noclip2, cht_noclip1, isdoom2())
        if (check_cheat(cheats(cht_god), key)) then
          p%cheats = ieor(p%cheats, cf_godmode)
          if (iand(p%cheats, cf_godmode) /= 0) then
            if (associated(p%mo)) p%mo%health = 100
            p%health = 100
            call say('cheat god mode on')
          else
            call say('cheat god mode off')
          end if
        else if (check_cheat(cheats(cht_ammo), key)) then
          call arm()
          call say('cheat weapons')
        else if (check_cheat(cheats(cht_ammokeys), key)) then
          call arm()
          p%cards = .true.
          call say('cheat weapons and keys')
        else if (check_cheat(cheats(cht_mus), key)) then
          a = iachar(cheats(cht_mus)%param(1:1)) - 48
          b = iachar(cheats(cht_mus)%param(2:2)) - 48
          if (isdoom2() .or. version < v_ultimate) then
            n = 10*a + b
            if (n > 35 .and. version >= v_18) then
              call say('cheat no such music')
            else
              call say('cheat music')
              call s_change_music(mus_runnin + n - 1, .true.)
            end if
          else
            n = 9*(a - 1) + b - 1
            if (n > 31) then
              call say('cheat no such music')
            else
              call say('cheat music')
              call s_change_music(mus_e1m1 + n, .true.)
            end if
          end if
        else if (check_cheat(cheats(noclip), key)) then
          p%cheats = ieor(p%cheats, cf_noclip)
          if (iand(p%cheats, cf_noclip) /= 0) then
            call say('cheat no clipping on')
          else
            call say('cheat no clipping off')
          end if
        end if
        do i = 0, 5
          if (check_cheat(cheats(cht_behold + i), key)) then
            if (p%powers(i) == 0) then
              dummy = give_power(consoleplayer, i)
            else if (i /= pw_strength) then
              p%powers(i) = 1
            else
              p%powers(i) = 0
            end if
            call say('cheat power-up toggled')
          end if
        end do
        if (check_cheat(cheats(cht_beholdmenu), key)) then
          call say('cheat power-up list')
        else if (check_cheat(cheats(cht_choppers), key)) then
          p%owned(wp_chainsaw) = .true.
          p%powers(pw_invuln) = 1
          call say('cheat chainsaw')
        else if (check_cheat(cheats(cht_mypos), key)) then
          if (associated(p%mo)) call set_message(consoleplayer, &
            fill_hex(fill_hex(fill_hex(txt('cheat position'), p%mo%angle), p%mo%x), p%mo%y))
        end if
      end if
      if (check_cheat(cheats(cht_clev), key)) then
        a = iachar(cheats(cht_clev)%param(1:1)) - 48
        b = iachar(cheats(cht_clev)%param(2:2)) - 48
        if (isdoom2()) then
          e = 0
          m = 10*a + b
          if (m < 1 .or. m > 40) return
        else
          e = a
          m = b
          if (e < 1 .or. e > 4 .or. m < 1 .or. m > 9) return
          if (e == 4 .and. version < v_ultimate) return
        end if
        call say('cheat changing level')
        d_skill = gameskill; d_episode = e; d_map = m
        gameaction = ga_newgame
      end if
    end associate
  contains
    subroutine arm()
      associate (p => players(consoleplayer))
        p%armorpoints = 200
        p%armortype = 2
        p%owned = .true.
        p%ammo = p%maxammo
      end associate
    end subroutine
    function fill_hex(s, v) result(r)
      character(len=*), intent(in) :: s
      integer, intent(in) :: v
      character(len=:), allocatable :: r
      integer :: k
      r = s
      k = index(s, '%x')
      if (k > 0) r = s(1:k-1) // hex(v) // s(k+2:)
    end function
  end subroutine
end module cheat
