! Messages, chat and the title of the map (chapter 10 section 2)
module hud
  use state
  use video
  use sound
  implicit none
  private
  public :: hu_start, hu_ticker, hu_drawer, hu_erase, hu_responder, hu_dequeue, chat_on, message_priority, chatmacros

  logical, save :: chat_on = .false., message_priority = .false.
  logical, save :: message_on = .false., protected = .false.
  integer, save :: countdown = 0
  character(len=80), save :: line = ' ', title = ' ', chatline = ' ', inline(0:3) = ' '
  integer, save :: linelen = 0, titlelen = 0, chatlen = 0, inlen(0:3) = 0
  integer, save :: queue(0:127) = 0, qhead = 0, qtail = 0, dest(0:3) = 0, mumbles = 0
  logical, save :: shiftdown = .false., altdown = .false.
  character(len=80), save :: chatmacros(0:9) = [character(len=80) :: 'No', "I'm ready to kick butt!", "I'm OK.", &
    "I'm not looking too good!", 'Help!', 'You suck!', 'Next time, scumbag...', 'Come here!', "I'll take care of it.", 'Yes']

contains

  ! The local player's body was created
  subroutine hu_start()
    character(len=:), allocatable :: s
    message_on = .false.; message_priority = .false.; protected = .false.
    chat_on = .false.
    linelen = 0; chatlen = 0; inlen = 0
    s = ''
    if (isdoom2()) then
      if (gamemap <= 32) then
        select case (mission)
        case (gm_plutonia); s = 'title Plutonia MAP'
        case (gm_tnt); s = 'title TNT MAP'
        case default; s = 'title MAP'
        end select
        s = txt(s // two(gamemap))
      end if
    else if (gameepisode <= 4) then
      s = txt('title E' // itoa(max(1, gameepisode)) // 'M' // itoa(gamemap))
    else
      s = txt('title episode 5')
    end if
    title = s
    titlelen = min(80, len(s))
  end subroutine

  function two(n) result(s)
    integer, intent(in) :: n
    character(len=2) :: s
    write (s, '(i2.2)') n
  end function

  subroutine show(s)
    character(len=*), intent(in) :: s
    line = s
    linelen = min(80, len(s))
    message_on = .true.
    countdown = 140
  end subroutine

  subroutine hu_ticker()
    integer :: i, c
    logical :: dummy
    if (countdown /= 0) then
      countdown = countdown - 1
      if (countdown == 0) then
        message_on = .false.
        protected = .false.
      end if
    end if
    associate (p => players(consoleplayer))
      if (cfg_messages /= 0 .or. message_priority) then
        if (p%hasmsg .and. (.not. protected .or. message_priority)) then
          call show(trim(p%msg))
          p%hasmsg = .false.
          protected = message_priority
          message_priority = .false.
        end if
      end if
    end associate
    if (.not. netgame) return
    do i = 0, 3
      if (.not. playeringame(i) .or. i == consoleplayer) cycle
      c = players(i)%cmd%chat
      if (c == 0) cycle
      players(i)%cmd%chat = 0
      if (c >= 1 .and. c <= 5) then
        dest(i) = c
      else
        if (c == key_enter) then
          if (inlen(i) > 0 .and. (dest(i) == consoleplayer + 1 .or. dest(i) == 5)) then
            call show(txt('chat player ' // itoa(i)) // inline(i)(1:inlen(i)))
            protected = .true.
            call s_start_none(merge(sfx_radio, sfx_tink, isdoom2()))
          end if
          inlen(i) = 0
        else
          dummy = type_key(inline(i), inlen(i), c)
        end if
      end if
    end do
  end subroutine

  ! Adds or removes a character. True if the key has a meaning in a line
  logical function type_key(s, n, c0) result(used)
    character(len=80), intent(inout) :: s
    integer, intent(inout) :: n
    integer, intent(in) :: c0
    integer :: c
    c = c0
    if (c >= 97 .and. c <= 122) c = c - 32
    used = .true.
    if (c >= 32 .and. c <= 95) then
      if (n < 80) then
        n = n + 1
        s(n:n) = achar(c)
      end if
    else if (c == key_backspace) then
      n = max(0, n - 1)
    else
      used = .false.
    end if
  end function

  subroutine queue_char(c)
    integer, intent(in) :: c
    if (iand(qhead + 1, 127) == qtail) then
      call set_message(consoleplayer, txt('chat unsent'))
    else
      queue(qhead) = c
      qhead = iand(qhead + 1, 127)
    end if
  end subroutine

  integer function hu_dequeue() result(c)
    c = 0
    if (qhead /= qtail) then
      c = queue(qtail)
      qtail = iand(qtail + 1, 127)
    end if
  end function

  integer function shifted(c) result(r)
    integer, intent(in) :: c
    character(len=*), parameter :: plain = "',-./\1234567890;=`", sh = '"<_>?!!@#$%^&*():+' // "'"
    integer :: i
    r = c
    i = index(plain, achar(c))
    if (i > 0) r = iachar(sh(i:i))
  end function

  logical function hu_responder(ev) result(eaten)
    type(event_t), intent(in) :: ev
    integer :: n, i, c
    character(len=*), parameter :: keyof = 'gibr'
    eaten = .false.
    if (ev%kind == ev_mouse) return
    n = count(playeringame)
    if (ev%a == key_shift) then
      shiftdown = ev%kind == ev_down
      return
    else if (ev%a == key_alt) then
      altdown = ev%kind == ev_down
      return
    end if
    if (ev%kind /= ev_down) return
    if (.not. chat_on) then
      if (ev%a == key_enter) then
        message_on = .true.
        countdown = 140
        eaten = .true.
      else if (netgame .and. ev%a == iachar('t')) then
        eaten = .true.
        call open_chat()
      else if (netgame .and. n > 2) then
        do i = 0, 3
          if (ev%a /= iachar(keyof(i+1:i+1))) cycle
          if (playeringame(i) .and. i /= consoleplayer) then
            eaten = .true.
            call open_chat()
            exit
          else if (i == consoleplayer) then
            mumbles = mumbles + 1
            select case (mumbles)
            case (:2); c = 1
            case (3:5); c = 2
            case (6:8); c = 3
            case (9:31); c = 4
            case default; c = 5
            end select
            call set_message(consoleplayer, txt('chat to yourself ' // itoa(c)))
          end if
        end do
      end if
      return
    end if
    if (altdown) then
      c = ev%a - 48
      if (c < 0 .or. c > 9) return
      call queue_char(key_enter)
      do i = 1, len_trim(chatmacros(c))
        call queue_char(iachar(chatmacros(c)(i:i)))
      end do
      call queue_char(key_enter)
      chat_on = .false.
      call set_message(consoleplayer, trim(chatmacros(c)))
      eaten = .true.
      return
    end if
    c = ev%a
    if (shiftdown .and. c < 128) c = shifted(c)
    eaten = type_key(chatline, chatlen, c)
    if (eaten) then
      if (c >= 97 .and. c <= 122) c = c - 32
      call queue_char(c)
    end if
    if (c == key_enter) then
      call queue_char(c)
      chat_on = .false.
      eaten = .true.
      if (chatlen > 0) call set_message(consoleplayer, chatline(1:chatlen))
    end if
  contains
    subroutine open_chat()
      chat_on = .true.
      chatlen = 0
      call queue_char(5)
    end subroutine
  end function

  subroutine draw_line(x0, y, s, cursor)
    integer, intent(in) :: x0, y
    character(len=*), intent(in) :: s
    logical, intent(in) :: cursor
    integer :: i, x, w, c
    x = x0
    do i = 1, len(s)
      c = iachar(upper(s(i:i)))
      w = char_width(s(i:i))
      if (c >= 33 .and. c <= 95) then
        if (x + w > 320) exit
        call draw_char(x, y, s(i:i))
        x = x + w
      else
        x = x + 4
        if (x >= 320) exit
      end if
    end do
    if (cursor) then
      if (x + char_width('_') <= 320) call draw_char(x, y, '_')
    end if
  end subroutine

  subroutine hu_drawer()
    if (message_on) call draw_line(0, 0, line(1:linelen), .false.)
    if (chat_on) call draw_line(0, fontheight + 1, chatline(1:chatlen), .true.)
    if (automapactive) call draw_line(0, 167 - fontheight, title(1:titlelen), .false.)
  end subroutine

  ! Puts the border back behind the two lines
  subroutine hu_erase(border)
    integer, intent(in) :: border(0:)
    integer :: y, a
    if (automapactive .or. viewwindowx == 0) return
    do y = 0, 2*(fontheight + 1) - 1
      a = y*320
      if (y < viewwindowy .or. y >= viewwindowy + viewheight) then
        scr(a:a+319) = border(a:a+319)
      else
        scr(a:a+viewwindowx-1) = border(a:a+viewwindowx-1)
        a = a + viewwindowx + viewwidth
        scr(a:a+viewwindowx-1) = border(a:a+viewwindowx-1)
      end if
    end do
  end subroutine
end module hud
