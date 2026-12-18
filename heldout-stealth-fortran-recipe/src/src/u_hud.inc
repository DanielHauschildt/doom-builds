! ---------------------------------------------------------------------------------------------
! Messages, chat and map title (chapter 10 §2).
! ---------------------------------------------------------------------------------------------

  subroutine line_clear(l)
    type(textline_t), intent(inout) :: l
    l%s = ' '; l%n = 0
  end subroutine

  logical function line_addchar(l, ch)
    type(textline_t), intent(inout) :: l
    character, intent(in) :: ch
    if (l%n >= HU_MAXLINE) then
      line_addchar = .false.
    else
      l%n = l%n + 1
      l%s(l%n:l%n) = ch
      line_addchar = .true.
    end if
  end function

  subroutine line_addstr(l, s)
    type(textline_t), intent(inout) :: l
    character(len=*), intent(in) :: s
    integer :: i
    logical :: ok
    do i = 1, len(s)
      ok = line_addchar(l, s(i:i))
    end do
  end subroutine

  ! a typed character on an input line (HUlib_keyInIText); true if used
  logical function line_keyin(l, c)
    type(textline_t), intent(inout) :: l
    integer, intent(in) :: c
    logical :: ok
    line_keyin = .true.
    if (c >= 32 .and. c <= 95) then
      ok = line_addchar(l, achar(c))
    else if (c == KEY_BACKSPACE) then
      if (l%n > 0) l%n = l%n - 1
    else if (c /= KEY_ENTER) then
      line_keyin = .false.
    end if
  end function

  ! draw a line (chapter 10 §2.1)
  subroutine draw_textline(l, x0, y, cursor)
    type(textline_t), intent(in) :: l
    integer, intent(in) :: x0, y
    logical, intent(in) :: cursor
    integer :: x, i, f, w
    x = x0
    do i = 1, l%n
      f = font_index(l%s(i:i))
      if (f >= 0) then
        w = pwidth(hu_font(f))
        if (x + w > SCREENWIDTH) exit
        call V_DrawPatch(x, y, hu_font(f), .false.)
        x = x + w
      else
        x = x + 4
        if (x >= SCREENWIDTH) exit
      end if
    end do
    if (cursor) then
      if (x + pwidth(hu_font(62)) <= SCREENWIDTH) call V_DrawPatch(x, y, hu_font(62), .false.)
    end if
  end subroutine

  integer function map_title_id()
    map_title_id = 0
    if (gamemode == GM_COMMERCIAL) then
      if (gamemap >= 1 .and. gamemap <= 32) map_title_id = TXT_TITLE_MAP01 + gamemap - 1
    else
      if (gameepisode >= 1 .and. gameepisode <= 4 .and. gamemap >= 1 .and. gamemap <= 9) then
        map_title_id = TXT_TITLE_E1M1 + (gameepisode - 1) * 9 + gamemap - 1
      else if (gameepisode == 5) then
        map_title_id = TXT_TITLE_EPISODE_5
      end if
    end if
  end function

  ! the local player's body was created
  subroutine HU_Start()
    integer :: i, t
    message_on = .false.
    message_priority = .false.
    message_protected = .false.
    chat_on = .false.
    players(consoleplayer)%hasmessage = .false.
    call line_clear(w_message)
    call line_clear(w_chat)
    do i = 0, 3
      call line_clear(w_inputbuffer(i))
    end do
    call line_clear(w_title)
    t = map_title_id()
    if (t > 0) call line_addstr(w_title, txt(t)%s)
    headsupactive = .true.
  end subroutine

  subroutine HU_Drawer()
    if (message_on) call draw_textline(w_message, 0, 0, .false.)
    if (chat_on) call draw_textline(w_chat, 0, font_height + 1, .true.)
    if (automapactive) call draw_textline(w_title, 0, 167 - font_height, .false.)
  end subroutine

  subroutine set_message(pl, s)
    integer, intent(in) :: pl
    character(len=*), intent(in) :: s
    players(pl)%message = s
    players(pl)%hasmessage = .true.
  end subroutine

  ! shift table of chapter 10 §2.4 (letters always become capitals)
  integer function shiftxform(c)
    integer, intent(in) :: c
    shiftxform = c
    if (c >= 97 .and. c <= 122) then
      shiftxform = c - 32
      return
    end if
    select case (c)
    case (39); shiftxform = 34
    case (44); shiftxform = 60
    case (45); shiftxform = 95
    case (46); shiftxform = 62
    case (47); shiftxform = 63
    case (92); shiftxform = 33
    case (96); shiftxform = 39
    case (48); shiftxform = 41
    case (49); shiftxform = 33
    case (50); shiftxform = 64
    case (51); shiftxform = 35
    case (52); shiftxform = 36
    case (53); shiftxform = 37
    case (54); shiftxform = 94
    case (55); shiftxform = 38
    case (56); shiftxform = 42
    case (57); shiftxform = 40
    case (59); shiftxform = 58
    case (61); shiftxform = 43
    end select
  end function

  subroutine HU_queueChatChar(c)
    integer, intent(in) :: c
    if (iand(chat_head + 1, 127) == chat_tail) then
      call set_message(consoleplayer, txt(TXT_CHAT_UNSENT)%s)
    else
      chatchars(chat_head) = c
      chat_head = iand(chat_head + 1, 127)
    end if
  end subroutine

  integer function HU_DequeueChatChar()
    if (chat_head /= chat_tail) then
      HU_DequeueChatChar = chatchars(chat_tail)
      chat_tail = iand(chat_tail + 1, 127)
    else
      HU_DequeueChatChar = 0
    end if
  end function

  ! once per tic of a level, after status bar and automap, also when paused
  subroutine HU_Ticker()
    integer :: i, c
    logical :: rc
    type(player_t), pointer :: plr
    plr => players(consoleplayer)
    if (message_counter /= 0) then
      message_counter = message_counter - 1
      if (message_counter == 0) then
        message_on = .false.
        message_protected = .false.
      end if
    end if
    if (showMessages /= 0 .or. message_priority) then
      if (plr%hasmessage .and. (.not. message_protected .or. message_priority)) then
        call line_clear(w_message)
        if (allocated(plr%message)) call line_addstr(w_message, plr%message)
        plr%hasmessage = .false.
        message_on = .true.
        message_counter = 140
        message_protected = message_priority
        message_priority = .false.
      end if
    end if
    if (netgame) then
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        c = players(i)%cmd%chatchar
        if (i /= consoleplayer .and. c /= 0) then
          if (c <= 5) then
            chat_dest(i) = c
          else
            if (c >= 97 .and. c <= 122) c = c - 32
            rc = line_keyin(w_inputbuffer(i), c)
            if (rc .and. c == KEY_ENTER) then
              if (w_inputbuffer(i)%n > 0 .and. (chat_dest(i) == consoleplayer + 1 .or. chat_dest(i) == 5)) then
                call line_clear(w_message)
                call line_addstr(w_message, txt(TXT_CHAT_PLAYER_0 + i)%s)
                call line_addstr(w_message, w_inputbuffer(i)%s(1:w_inputbuffer(i)%n))
                message_protected = .true.
                message_on = .true.
                message_counter = 140
                if (gamemode == GM_COMMERCIAL) then
                  call S_StartSound(0, sfx_radio)
                else
                  call S_StartSound(0, sfx_tink)
                end if
              end if
              call line_clear(w_inputbuffer(i))
            end if
          end if
          players(i)%cmd%chatchar = 0
        end if
      end do
    end if
  end subroutine

  ! chat and Enter (chapter 10 §2.3, §2.4); true if the key is used up
  logical function HU_Responder(ev) result(eaten)
    type(event_t), intent(in) :: ev
    integer :: i, numplayers, c, j
    integer, parameter :: destkeys(0:3) = [103, 105, 98, 114]   ! g i b r
    character(len=:), allocatable :: mac
    eaten = .false.
    numplayers = count(playeringame)
    if (ev%data1 == KEY_RSHIFT) then
      shiftdown = ev%type == EV_KEYDOWN
      return
    else if (ev%data1 == KEY_RALT) then
      altdown = ev%type == EV_KEYDOWN
      return
    end if
    if (ev%type /= EV_KEYDOWN) return
    if (.not. chat_on) then
      if (ev%data1 == KEY_ENTER) then
        message_on = .true.
        message_counter = 140
        eaten = .true.
      else if (netgame .and. ev%data1 == iachar('t')) then
        eaten = .true.
        chat_on = .true.
        call line_clear(w_chat)
        call HU_queueChatChar(5)
      else if (netgame .and. numplayers > 2) then
        do i = 0, MAXPLAYERS - 1
          if (ev%data1 == destkeys(i)) then
            if (playeringame(i) .and. i /= consoleplayer) then
              eaten = .true.
              chat_on = .true.
              call line_clear(w_chat)
              call HU_queueChatChar(i + 1)
              exit
            else if (i == consoleplayer) then
              num_nobrainers = num_nobrainers + 1
              if (num_nobrainers < 3) then
                call set_message(consoleplayer, txt(TXT_CHAT_TO_YOURSELF_1)%s)
              else if (num_nobrainers < 6) then
                call set_message(consoleplayer, txt(TXT_CHAT_TO_YOURSELF_2)%s)
              else if (num_nobrainers < 9) then
                call set_message(consoleplayer, txt(TXT_CHAT_TO_YOURSELF_3)%s)
              else if (num_nobrainers < 32) then
                call set_message(consoleplayer, txt(TXT_CHAT_TO_YOURSELF_4)%s)
              else
                call set_message(consoleplayer, txt(TXT_CHAT_TO_YOURSELF_5)%s)
              end if
            end if
          end if
        end do
      end if
    else
      c = ev%data1
      if (altdown) then
        c = c - 48
        if (c < 0 .or. c > 9) return
        mac = trim(chat_macros(c))
        call HU_queueChatChar(KEY_ENTER)
        do j = 1, len(mac)
          call HU_queueChatChar(iachar(mac(j:j)))
        end do
        call HU_queueChatChar(KEY_ENTER)
        chat_on = .false.
        call set_message(consoleplayer, mac)
        eaten = .true.
      else
        if (shiftdown .or. (c >= 97 .and. c <= 122)) c = shiftxform(c)
        eaten = line_keyin(w_chat, c)
        if (eaten) call HU_queueChatChar(c)
        if (c == KEY_ENTER) then
          chat_on = .false.
          if (w_chat%n > 0) call set_message(consoleplayer, w_chat%s(1:w_chat%n))
        else if (c == KEY_ESCAPE) then
          chat_on = .false.
        end if
      end if
    end if
  end function
