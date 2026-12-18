!> Messages, chat, map title (10 sec. 2)
submodule (m_ui) hu_stuff
  use m_sound
  implicit none

  integer(int32), parameter :: HU_MAXLINE = 80, HU_MSGTIMEOUT = 140, HU_BROADCAST = 5

  character(len=HU_MAXLINE) :: msg_line = ''
  integer(int32) :: msg_len = 0
  logical :: msg_on = .false., msg_nottobefuckedwith = .false., msg_dontfuckwithme = .false.
  integer(int32) :: msg_counter = 0

  character(len=HU_MAXLINE) :: chat_line = ''
  integer(int32) :: chat_len = 0
  character(len=HU_MAXLINE) :: inbuf(0:MAXPLAYERS-1) = ''
  integer(int32) :: inbuf_len(0:MAXPLAYERS-1) = 0
  integer(int32) :: chat_dest(0:MAXPLAYERS-1) = 0

  character(len=HU_MAXLINE) :: title_line = ''
  integer(int32) :: title_len = 0

  integer(int32) :: chatq(0:127) = 0, qhead = 0, qtail = 0
  logical :: shiftdown = .false., altdown = .false.
  integer(int32) :: num_nobrainers = 0

contains

  integer(int32) function shiftxform(c) result(r)
    integer(int32), intent(in) :: c
    r = c
    if (c >= 97 .and. c <= 122) then
      r = c - 32
      return
    end if
    select case (achar(c))
    case ("'"); r = iachar('"')
    case (','); r = iachar('<')
    case ('-'); r = iachar('_')
    case ('.'); r = iachar('>')
    case ('/'); r = iachar('?')
    case ('\'); r = iachar('!')
    case ('1'); r = iachar('!')
    case ('2'); r = iachar('@')
    case ('3'); r = iachar('#')
    case ('4'); r = iachar('$')
    case ('5'); r = iachar('%')
    case ('6'); r = iachar('^')
    case ('7'); r = iachar('&')
    case ('8'); r = iachar('*')
    case ('9'); r = iachar('(')
    case ('0'); r = iachar(')')
    case (';'); r = iachar(':')
    case ('='); r = iachar('+')
    case ('`'); r = iachar("'")
    end select
  end function shiftxform

  subroutine queue_chat(c)
    integer(int32), intent(in) :: c
    if (iand(qhead + 1, 127) == qtail) then
      players(consoleplayer)%message = get_text(TXT_CHAT_UNSENT)
    else
      chatq(qhead) = c
      qhead = iand(qhead + 1, 127)
    end if
  end subroutine queue_chat

  module procedure hu_nextchatchar
    if (qhead /= qtail) then
      c = chatq(qtail)
      qtail = iand(qtail + 1, 127)
    else
      c = 0
    end if
  end procedure hu_nextchatchar

  module procedure hu_setmessage
    players(consoleplayer)%message = text
    msg_dontfuckwithme = priority
  end procedure hu_setmessage

  subroutine set_msgline(s)
    character(len=*), intent(in) :: s
    msg_len = min(len(s), HU_MAXLINE)
    msg_line = s(1:msg_len)
  end subroutine set_msgline

  function maptitle() result(s)
    character(len=:), allocatable :: s
    integer(int32) :: id
    id = 0
    if (gamemode == GM_COMMERCIAL) then
      if (gamemap >= 1 .and. gamemap <= 32) then
        select case (gamemission)
        case (GAME_PLUTONIA); id = TXT_TITLE_PLUTONIA_MAP01 + gamemap - 1
        case (GAME_TNT); id = TXT_TITLE_TNT_MAP01 + gamemap - 1
        case default; id = TXT_TITLE_MAP01 + gamemap - 1
        end select
      end if
    else
      if (gameepisode >= 1 .and. gameepisode <= 4 .and. gamemap >= 1 .and. gamemap <= 9) then
        id = TXT_TITLE_E1M1 + (gameepisode - 1) * 9 + gamemap - 1
      else if (gameepisode == 5) then
        id = TXT_TITLE_EPISODE_5
      end if
    end if
    if (id == 0) then
      s = ''
    else
      s = get_text(id)
    end if
  end function maptitle

  module procedure hu_start
    character(len=:), allocatable :: t
    integer(int32) :: i
    msg_on = .false.
    msg_dontfuckwithme = .false.
    msg_nottobefuckedwith = .false.
    hu_chat_on = .false.
    msg_len = 0; msg_line = ''
    t = maptitle()
    title_len = min(len(t), HU_MAXLINE)
    title_line = ''
    if (title_len > 0) title_line = t(1:title_len)
    chat_len = 0
    do i = 0, MAXPLAYERS - 1
      inbuf_len(i) = 0
    end do
    if (allocated(players(consoleplayer)%message)) deallocate (players(consoleplayer)%message)
  end procedure hu_start

  ! ---------------------------------------------------------------------- drawing
  subroutine draw_line(x0, y, s, n, cursor)
    integer(int32), intent(in) :: x0, y, n
    character(len=*), intent(in) :: s
    logical, intent(in) :: cursor
    integer(int32) :: x, i, k, w
    x = x0
    do i = 1, n
      k = ui_fontidx(iachar(s(i:i)))
      if (k >= 0 .and. s(i:i) /= ' ') then
        w = v_patch_width(hu_fontlump(k))
        if (x + w > SCREENWIDTH) exit
        call v_drawpatch(x, y, 0, hu_fontlump(k))
        x = x + w
      else
        x = x + 4
        if (x >= SCREENWIDTH) exit
      end if
    end do
    if (cursor) then
      k = ui_fontidx(iachar('_'))
      if (x + v_patch_width(hu_fontlump(k)) <= SCREENWIDTH) call v_drawpatch(x, y, 0, hu_fontlump(k))
    end if
  end subroutine draw_line

  module procedure hu_drawer
    if (msg_on) call draw_line(0, 0, msg_line, msg_len, .false.)
    if (hu_chat_on) call draw_line(0, hu_fontheight + 1, chat_line, chat_len, .true.)
    if (automapactive) call draw_line(0, 167 - hu_fontheight, title_line, title_len, .false.)
  end procedure hu_drawer

  !> 10 sec. 0.5 "Behind texts"
  module procedure hu_erase
    integer(int32) :: v, h, wx, wy, vw, y, row, lh, ln
    if (automapactive) return
    if (screenblocks >= 10) return
    v = 32 * screenblocks
    h = iand((screenblocks * 168) / 10, not(7))
    wx = (320 - v) / 2
    wy = (168 - h) / 2
    vw = v
    if (detaillevel /= 0) vw = v / 2
    lh = hu_fontheight + 1
    do ln = 0, 1
      do row = ln * lh, ln * lh + lh - 1
        y = row
        if (y < wy .or. y >= wy + h) then
          screens(:, y, 0) = screens(:, y, 1)
        else
          screens(0:wx-1, y, 0) = screens(0:wx-1, y, 1)
          screens(wx+vw:wx+vw+wx-1, y, 0) = screens(wx+vw:wx+vw+wx-1, y, 1)
        end if
      end do
    end do
  end procedure hu_erase

  ! ---------------------------------------------------------------------- ticker
  module procedure hu_ticker
    integer(int32) :: i, c
    type(player_t), pointer :: pl
    logical :: ent
    character(len=:), allocatable :: txt
    pl => players(consoleplayer)
    if (msg_counter /= 0) then
      msg_counter = msg_counter - 1
      if (msg_counter == 0) then
        msg_on = .false.
        msg_nottobefuckedwith = .false.
      end if
    end if
    if (showmessages .or. msg_dontfuckwithme) then
      if (allocated(pl%message)) then
        if (.not. msg_nottobefuckedwith .or. msg_dontfuckwithme) then
          call set_msgline(pl%message)
          deallocate (pl%message)
          msg_on = .true.
          msg_counter = HU_MSGTIMEOUT
          msg_nottobefuckedwith = msg_dontfuckwithme
          msg_dontfuckwithme = .false.
        end if
      end if
    end if
    if (netgame) then
      do i = 0, MAXPLAYERS - 1
        if (.not. playeringame(i)) cycle
        if (i == consoleplayer) cycle
        c = players(i)%cmd%chatchar
        if (c == 0) cycle
        if (c <= HU_BROADCAST) then
          chat_dest(i) = c
        else
          if (c >= 97 .and. c <= 122) c = shiftxform(c)
          ent = key_in_buffer(inbuf(i), inbuf_len(i), c)
          if (ent .and. c == KEY_ENTER) then
            if (inbuf_len(i) > 0 .and. (chat_dest(i) == consoleplayer + 1 .or. chat_dest(i) == HU_BROADCAST)) then
              txt = get_text(TXT_CHAT_PLAYER_0 + i) // inbuf(i)(1:inbuf_len(i))
              call set_msgline(txt)
              msg_nottobefuckedwith = .true.
              msg_on = .true.
              msg_counter = HU_MSGTIMEOUT
              if (gamemode == GM_COMMERCIAL) then
                call s_startsound(0, SFX_RADIO)
              else
                call s_startsound(0, SFX_TINK)
              end if
            end if
            inbuf_len(i) = 0
          end if
        end if
        players(i)%cmd%chatchar = 0
      end do
    end if
  end procedure hu_ticker

  !> HUlib_keyInIText: .true. if the key is used
  logical function key_in_buffer(buf, n, ch) result(used)
    character(len=HU_MAXLINE), intent(inout) :: buf
    integer(int32), intent(inout) :: n
    integer(int32), intent(in) :: ch
    used = .false.
    if (ch >= 32 .and. ch <= 95) then
      if (n < HU_MAXLINE) then
        n = n + 1
        buf(n:n) = achar(ch)
      end if
      used = .true.
    else if (ch == KEY_BACKSPACE) then
      if (n > 0) n = n - 1
      used = .true.
    else if (ch == KEY_ENTER) then
      used = .true.
    end if
  end function key_in_buffer

  ! ---------------------------------------------------------------------- responder
  module procedure hu_responder
    integer(int32) :: i, c, numplayers, m
    character(len=:), allocatable :: mm
    character(len=1), parameter :: destkeys(0:3) = ['g', 'i', 'b', 'r']
    eaten = .false.
    numplayers = 0
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i)) numplayers = numplayers + 1
    end do
    if (ev%type == EV_KEYDOWN .or. ev%type == EV_KEYUP) then
      if (ev%data1 == KEY_RSHIFT) then
        shiftdown = (ev%type == EV_KEYDOWN)
        return
      else if (ev%data1 == KEY_RALT) then
        altdown = (ev%type == EV_KEYDOWN)
        return
      end if
    end if
    if (ev%type /= EV_KEYDOWN) return
    if (.not. hu_chat_on) then
      if (ev%data1 == KEY_ENTER) then
        msg_on = .true.
        msg_counter = HU_MSGTIMEOUT
        eaten = .true.
      else if (netgame .and. ev%data1 == iachar('t')) then
        eaten = .true.
        hu_chat_on = .true.
        chat_len = 0
        call queue_chat(HU_BROADCAST)
      else if (netgame .and. numplayers > 2) then
        do i = 0, MAXPLAYERS - 1
          if (ev%data1 == iachar(destkeys(i))) then
            if (playeringame(i) .and. i /= consoleplayer) then
              eaten = .true.
              hu_chat_on = .true.
              chat_len = 0
              call queue_chat(HU_BROADCAST)
              exit
            else if (i == consoleplayer) then
              num_nobrainers = num_nobrainers + 1
              if (num_nobrainers < 3) then
                m = TXT_CHAT_TO_YOURSELF_1
              else if (num_nobrainers < 6) then
                m = TXT_CHAT_TO_YOURSELF_2
              else if (num_nobrainers < 9) then
                m = TXT_CHAT_TO_YOURSELF_3
              else if (num_nobrainers < 32) then
                m = TXT_CHAT_TO_YOURSELF_4
              else
                m = TXT_CHAT_TO_YOURSELF_5
              end if
              players(consoleplayer)%message = get_text(m)
            end if
          end if
        end do
      end if
    else
      c = ev%data1
      if (altdown) then
        c = c - iachar('0')
        if (c < 0 .or. c > 9) return
        if (len_trim(chatmacros(c)) > 0) then
          mm = trim(chatmacros(c))
        else
          mm = get_text(TXT_CHAT_MACRO_0 + c)
        end if
        call queue_chat(KEY_ENTER)
        do i = 1, len(mm)
          call queue_chat(iachar(mm(i:i)))
        end do
        call queue_chat(KEY_ENTER)
        hu_chat_on = .false.
        players(consoleplayer)%message = mm
        eaten = .true.
      else
        if (shiftdown .or. (c >= 97 .and. c <= 122)) c = shiftxform(c)
        eaten = key_in_buffer(chat_line, chat_len, c)
        if (eaten) call queue_chat(c)
        if (c == KEY_ENTER) then
          hu_chat_on = .false.
          if (chat_len > 0) players(consoleplayer)%message = chat_line(1:chat_len)
        else if (c == KEY_ESCAPE) then
          hu_chat_on = .false.
        end if
      end if
    end if
  end procedure hu_responder

end submodule hu_stuff
