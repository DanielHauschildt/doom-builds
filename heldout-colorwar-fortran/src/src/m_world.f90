! The whole state of the game: level, objects, movers, players, paint (chapters 00, 03, 04, 08, VARIANT §1-§6).
module m_world
  use m_base
  implicit none
  public
  integer, parameter :: MAXMO = 600000, MAXMV = 40000, MAXTH = MAXMO + MAXMV
  integer, parameter :: MF_surrendered = int(z'10000000')
  type mobj_t
    integer :: typ, x, y, z, angle, momx, momy, momz, floorz, ceilz, radius, height
    integer :: health, state, tics, sprite, frame, flags, movedir, movecount, reaction
    integer :: threshold, lastlook, target, tracer
    integer :: player                                  ! 1 to 4, 0 for none
    integer :: sec, sub, snext, sprev, bnext, bprev
    integer :: spawn(5)                                    ! the map entry: x, y, angle, number, options
    integer :: id                                     ! number for the state check
    integer :: pcol                                    ! only for the eye: 1 orange, 2 blue
    integer :: ox, oy                              ! only for the eye: where it was a tic ago
    logical :: alive
  end type mobj_t
  type(mobj_t), target :: mo(0:MAXMO)                      ! object 0 stands for "none": all values 0
  integer :: nmo = 0
  integer, allocatable :: freemo(:)
  integer :: nfreemo = 0
  integer, parameter :: K_DOOR = 1, K_FLOOR = 2, K_CEIL = 3, K_PLAT = 4, K_FLASH = 5, K_STROBE = 6, K_GLOW = 7, K_FIRE = 8
  type mover_t
    integer :: kind, typ, sec, speed, dir, crush, tag
    integer :: top, wait, count                ! door: top height, wait, remaining wait. lift: wait, count
    integer :: newspec, newflat, dest          ! floor
    integer :: bottom, olddir                      ! ceiling: direction before the pause
    integer :: low, high, phase, oldphase  ! lift
    integer :: bright, dark, btime, dtime  ! lights
    logical :: alive
  end type mover_t
  type(mover_t), target :: mv(0:MAXMV)
  integer :: nmv = 0
  integer :: thnext(0:MAXTH), thprev(0:MAXTH)      ! turns in order of creation: n is object n, MAXMO+n is mover n
  ! ---- map
  type line_t
    integer :: v1 = 0, v2 = 0, x1 = 0, y1 = 0, x2 = 0, y2 = 0, dx = 0, dy = 0, flags = 0, special = 0, tag = 0
    integer :: side(0:1) = -1, fsec = -1, bsec = -1
    integer :: top = 0, bottom = 0, left = 0, right = 0, slope = 0  ! 0 horizontal, 1 vertical, 2 rising, 3 falling
    integer :: valid = 0
  end type line_t
  type side_t
    integer :: xoff = 0, yoff = 0, top = 0, bot = 0, mid = 0, sec = 0
  end type side_t
  type sector_t
    integer :: fh = 0, ch = 0, fpic = 0, cpic = 0, light = 0, special = 0, tag = 0
    integer :: soundtrav = 0, soundtarget = 0, valid = 0, things = 0, mover = 0
    integer :: nlines = 0, first = 0, sox = 0, soy = 0
    integer :: bx1 = 0, bx2 = 0, by1 = 0, by2 = 0          ! block range
  end type sector_t
  type seg_t
    integer :: x1 = 0, y1 = 0, x2 = 0, y2 = 0, angle = 0, off = 0, side = 0, line = 0, fsec = 0, bsec = -1, sd = 0
  end type seg_t
  type sub_t
    integer :: sec = 0, n = 0, first = 0
  end type sub_t
  type node_t
    integer :: x = 0, y = 0, dx = 0, dy = 0, bb(0:3, 0:1) = 0, ch(0:1) = 0
  end type node_t
  type(line_t), allocatable, target :: ln(:)
  type(side_t), allocatable, target :: sd(:)
  type(sector_t), allocatable, target :: sc(:)             ! the last one is the made-up sector of chapter 03 §2.5
  type(seg_t), allocatable, target :: sg(:)
  type(sub_t), allocatable :: ss(:)
  type(node_t), allocatable :: nd(:)
  integer, allocatable :: vx(:), vy(:), linebuf(:), bmap(:), blinks(:)
  integer(int8), allocatable :: reject(:)
  integer :: nln = 0, nsd = 0, nsc = 0, nsg = 0, nss = 0, nnd = 0, nvx = 0, nlb = 0
  integer :: bmox = 0, bmoy = 0, bmw = 0, bmh = 0, validcount = 1
  integer :: mapserial = 0                                 ! goes up with every loaded level
  integer :: dmstart(5, 10) = 0, ndm = 0, pstart(5, 0:3) = 0
  logical :: pstart_ok(0:3) = .false.
  ! ---- players
  type pspr_t
    integer :: state = 0, tics = 0, sx = 0, sy = 0         ! state 0: empty
  end type pspr_t
  type cmd_t
    integer :: fwd = 0, side = 0, turn = 0, cons = 0, chat = 0, btn = 0
  end type cmd_t
  type player_t
    integer :: mo = 0, life = 0                            ! 0 alive, 1 dead, 2 waiting to be reborn
    type(cmd_t) :: cmd
    integer :: viewz = 0, viewh = 0, dviewh = 0, bob = 0
    integer :: health = 0, armor = 0, armorcl = 0, power(0:5) = 0
    logical :: key(0:5) = .false., backpack = .false., own(0:8) = .false.
    integer :: frags(0:3) = 0, ready = 0, pend = 0, ammo(0:3) = 0, maxammo(0:3) = 0
    integer :: attdown = 0, usedown = 0, cheats = 0, refire = 0, kills = 0, items = 0, secrets = 0
    integer :: dmgcount = 0, bonus = 0, attacker = 0, extralight = 0, fixedcm = 0
    type(pspr_t) :: ps(0:1)
    logical :: didsecret = .false.
    character(len=:), allocatable :: msg
    ! the variant
    integer :: meter = 0, points = 0, protect = 0, covered = 0, giveup = 0, usehold = 0
    logical :: dive = .false.
    integer :: square = 0                                  ! what is under the body: 0 bare, 1 yours, 2 theirs
  end type player_t
  type(player_t), target :: pl(0:3)
  logical :: ingame(0:3) = .false.
  ! ---- the running game
  integer :: gametic = 0, leveltime = 0, gskill = 2, gepisode = 1, gmap = 1, deathmatch = 0, lplayer = 0, vplayer = 0
  logical :: netgame = .false., paused = .false., respawnmon = .false., respawnparm = .false., fastparm = .false., nomonsters = .false.
  integer :: totkills = 0, totitems = 0, totsecrets = 0, totfrags = 0
  integer, parameter :: ED_SHAREWARE = 0, ED_REGISTERED = 1, ED_RETAIL = 2, ED_DOOM2 = 3
  integer, parameter :: G_DOOM = 0, G_DOOM2 = 1, G_TNT = 2, G_PLUT = 3, G_CHEX = 4, G_HACX = 5
  integer, parameter :: V_12 = 1, V_15 = 2, V_1666 = 3, V_17 = 4, V_18 = 5, V_19 = 6, V_HACX = 7, V_ULT = 8, V_FINAL = 9, V_FINAL2 = 10, V_CHEX = 11
  integer :: edition = ED_RETAIL, game = G_DOOM, version = V_ULT
  integer, parameter :: GA_NONE = 0, GA_LOADLEVEL = 1, GA_NEWGAME = 2, GA_LOADGAME = 3, GA_SAVEGAME = 4, GA_PLAYDEMO = 5, GA_COMPLETED = 6, GA_VICTORY = 7, GA_WORLDDONE = 8, GA_SHOT = 9
  integer :: gaction = GA_NONE
  logical :: secretexit = .false.
  integer, parameter :: GS_LEVEL = 0, GS_INTER = 1, GS_FINALE = 2, GS_DEMO = 3
  integer :: gstate = GS_DEMO
  logical :: demoplay = .false., demorec = .false.
  logical :: automap = .false.
  integer :: timelimit = 0, leveltimer = 0                 ! minutes; tics, 0 for none
  integer :: defammo = 50, defhealth = 100
  ! ---- results that outlive a rule (chapter 05 §0.2)
  integer :: tmthing = 0, tmflags = 0, tmx = 0, tmy = 0, tmtop = 0, tmbottom = 0, tmleft = 0, tmright = 0
  integer :: tmfloorz = 0, tmceilz = 0, tmdropoffz = 0, ceilingline = -1, numspec = 0
  integer, allocatable :: spechit(:)
  logical :: floatok = .false.
  integer :: opentop = 0, openbottom = 0, openrange = 0, lowfloor = 0
  integer :: attackrange = 0, linetarget = 0, bulletslope = 0
  logical :: onground = .false.
  ! ---- specials
  integer, parameter :: MAXBTN = 16
  integer :: btn_line(MAXBTN) = -1, btn_where(MAXBTN) = 0, btn_tex(MAXBTN) = 0, btn_time(MAXBTN) = 0, btn_sec(MAXBTN) = -1
  integer :: actceil(30) = 0, actplat(30) = 0
  integer :: scrolls(64) = 0, nscroll = 0
  integer :: iq_spawn(5, 0:127) = 0, iq_time(0:127) = 0, iq_head = 0, iq_tail = 0
  integer :: bodyque(0:31) = 0, bodyslot = 0
  integer, allocatable :: brain(:)
  integer :: nbrain = 0, brainon = 0, braineasy = 0
  ! ---- paint
  integer :: pgx = 0, pgy = 0, pgw = 0, pgh = 0            ! first column and row, size
  integer(int8), allocatable :: paint(:, :)                ! 0 bare, 1 yours, 2 theirs
  logical, allocatable :: inside(:, :)
  integer :: ninside = 0, nyours = 0, ntheirs = 0, clearcount = -1, paintserial = 0
  logical :: hadmonsters = .false.
  integer :: lcx = 0, lcy = 0, lcw = 0, lch = 0            ! cells of 128 units with the lines that touch them
  integer, allocatable :: lcstart(:), lclist(:)
  ! ---- only for the eye
  type decal_t
    integer :: side = -1, part = 0, u = 0, v = 0, r = 0, col = 0, seed = 0
    ! part: 0 middle, measured from the floor; 1 upper, from the back ceiling; 2 lower, from the back floor
    integer :: next = 0
  end type decal_t
  integer, parameter :: MAXDECAL = 512
  type(decal_t) :: dec(MAXDECAL)
  integer :: decpos = 0
  integer, allocatable :: dechead(:)                       ! per side
  integer, allocatable :: lineseen(:)
  logical :: nodraw = .false.
  integer :: coverfx(0:3) = 0                              ! game clock at which the player was covered last
contains
  integer function secat(x, y)                             ! the sector at a point
    integer, intent(in) :: x, y
    secat = ss(subat(x, y))%sec
  end function secat
  integer function subat(x, y)
    integer, intent(in) :: x, y
    integer :: n
    if (nnd == 0) then; subat = 0; return; end if
    n = nnd - 1
    do while (iand(n, 32768) == 0)
      n = nd(n)%ch(nodeside(x, y, nd(n)%x, nd(n)%y, nd(n)%dx, nd(n)%dy))
    end do
    subat = iand(n, 32767)
  end function subat
  pure integer function nodeside(x, y, lx, ly, ldx, ldy)   ! R_PointOnSide
    integer, intent(in) :: x, y, lx, ly, ldx, ldy
    integer :: dx, dy, a, b
    if (ldx == 0) then
      if (x <= lx) then; nodeside = merge(1, 0, ldy > 0); else; nodeside = merge(1, 0, ldy < 0); end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then; nodeside = merge(1, 0, ldx < 0); else; nodeside = merge(1, 0, ldx > 0); end if
      return
    end if
    dx = x - lx; dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      nodeside = merge(1, 0, ieor(ldy, dx) < 0); return
    end if
    a = fmul(shifta(ldy, 16), dx); b = fmul(dy, shifta(ldx, 16))
    nodeside = merge(0, 1, b < a)
  end function nodeside
  pure integer function paintat(x, y)                      ! the color of the square at a point
    integer, intent(in) :: x, y
    integer :: i, j
    i = shifta(x, 20) - pgx; j = shifta(y, 20) - pgy
    paintat = 0
    if (i >= 0 .and. i < pgw .and. j >= 0 .and. j < pgh) paintat = paint(i, j)
  end function paintat
  pure integer function share()                            ! the share that is yours, in percent
    share = 0
    if (ninside > 0) share = int(nyours*100_int64/ninside)
  end function share
  pure logical function ismonster(t)                       ! a type that can surrender
    integer, intent(in) :: t
    ismonster = iand(ti_flags(t), MF_counts_as_kill) /= 0 .or. t == MT_lost_soul
  end function ismonster
  integer function monsters_left()
    integer :: i
    monsters_left = 0
    i = thnext(0)
    do while (i /= 0)
      if (i <= MAXMO) then
        if (mo(i)%alive) then
          if (iand(mo(i)%flags, MF_surrendered) == 0) then
            if (ismonster(mo(i)%typ)) monsters_left = monsters_left + 1
          end if
        end if
      end if
      i = thnext(i)
    end do
  end function monsters_left
  subroutine setmsg(p, s)
    integer, intent(in) :: p
    character(len=*), intent(in) :: s
    pl(p)%msg = s
  end subroutine setmsg
end module m_world
