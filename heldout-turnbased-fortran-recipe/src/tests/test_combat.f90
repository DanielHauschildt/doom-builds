! Chapters 06/07 exercise: loads MAP01 of freedoom2.wad, gives/touches items, deals damage, spawns monsters in front
! of player 0 and fires with every weapon for some tics while monsters act. Skips if the IWAD or the ch04 code is missing.
program test_combat
  use iso_fortran_env, only: int32
  use m_defs
  use m_wad
  use m_data
  use m_deh
  use m_play
  implicit none
  character(len=512) :: path, home
  integer :: l, st, nf
  integer(int32) :: pmo, imp, it, i, h0, w, tic, mons(8), nm, dead, ammo0, shots
  logical :: ex, ok
  ! ammo used in 60 tics: first shot / repeat of 07 sec. 3.8
  integer(int32), parameter :: expected(0:8) = [0, 4, 2, 15, 3, 20, 40, 0, 4]
  integer(int32), parameter :: heavy(11) = [MT_ARCH_VILE, MT_REVENANT, MT_MANCUBUS, MT_PAIN_ELEMENTAL, &
    MT_ARACHNOTRON, MT_CACODEMON, MT_BARON, MT_LOST_SOUL, MT_CHAINGUNNER, MT_BARREL, MT_SPECTRE]
  integer(int32), parameter :: montypes(4) = [MT_IMP, MT_ZOMBIEMAN, MT_SHOTGUN_GUY, MT_DEMON]
  call get_environment_variable('FORTDOOM_IWAD', path, l, st)
  if (st /= 0) then
    call get_environment_variable('HOME', home)
    path = trim(home) // '/spec/iwads/freedoom2.wad'
  end if
  inquire (file=trim(path), exist=ex)
  if (.not. ex) then
    write (*, '(a)') 'skipped (no IWAD)'
    stop
  end if
  call init_texts()
  if (.not. w_addfile(trim(path))) error stop 1
  call d_identify(trim(path), '', '')
  call d_apply_version_patches(trim(path))
  call d_init_data()
  nf = 0
  gameskill = SK_MEDIUM; gameepisode = 1; gamemap = 1
  playeringame = .false.; playeringame(0) = .true.
  players(0)%playerstate = PST_REBORN
  call p_setuplevel(1, 1)
  pmo = players(0)%mo
  if (pmo == 0) then
    write (*, '(a)') 'skipped (no player body: ch04 code not in yet)'
    stop
  end if
  write (*, '(a,i0,a,i0,a,i0)') 'player health ', players(0)%health, ' weapon ', players(0)%readyweapon, &
    ' bullets ', players(0)%ammo(AM_CLIP)
  call check(players(0)%health == 100 .and. players(0)%ammo(AM_CLIP) == 50, 'start values')

  ! ---- 07 sec. 4/5: items
  ok = p_giveammo(0, AM_SHELL, 1)
  call check(ok .and. players(0)%ammo(AM_SHELL) == 4, 'give shells')
  ok = p_giveweapon(0, WP_SHOTGUN, .false.)
  call check(ok .and. players(0)%weaponowned(WP_SHOTGUN) .and. players(0)%pendingweapon == WP_SHOTGUN .and. &
             players(0)%ammo(AM_SHELL) == 12, 'give shotgun')
  it = p_spawnmobj(mobjs(pmo)%x, mobjs(pmo)%y, mobjs(pmo)%z, MT_CLIP)
  call p_touchspecialthing(it, pmo)
  call check(players(0)%ammo(AM_CLIP) == 60 .and. mobjs(it)%removed, 'touch clip')
  write (*, '(a)') 'message: [' // players(0)%message // ']'
  call check(players(0)%message == get_text(TXT_PICKUP_CLIP), 'clip message')
  it = p_spawnmobj(mobjs(pmo)%x, mobjs(pmo)%y, mobjs(pmo)%z, MT_MEDIKIT)
  call p_touchspecialthing(it, pmo)
  call check(.not. mobjs(it)%removed, 'medikit refused at full health')
  it = p_spawnmobj(mobjs(pmo)%x, mobjs(pmo)%y, mobjs(pmo)%z, MT_BACKPACK)
  call p_touchspecialthing(it, pmo)
  call check(players(0)%maxammo(AM_CLIP) == 400 .and. players(0)%ammo(AM_CLIP) == 70, 'backpack')
  it = p_spawnmobj(mobjs(pmo)%x, mobjs(pmo)%y, mobjs(pmo)%z, MT_GREEN_ARMOR)
  call p_touchspecialthing(it, pmo)
  call check(players(0)%armortype == 1 .and. players(0)%armorpoints == 100, 'armor')
  do w = 0, NUMWEAPONS - 1
    players(0)%weaponowned(w) = .true.
  end do
  players(0)%ammo = players(0)%maxammo

  ! ---- 07 sec. 6: damage to the player (armor class 1 absorbs a third)
  h0 = players(0)%health
  call p_damagemobj(pmo, 0, 0, 30)
  call check(players(0)%health == h0 - 20 .and. players(0)%armorpoints == 90 .and. mobjs(pmo)%health == h0 - 20, &
             'player damage with armor')

  ! ---- monsters in front of the player
  nm = 0
  do i = 1, 4
    nm = nm + 1
    mons(nm) = p_spawnmobj(mobjs(pmo)%x + along_x(128 * FRACUNIT, mobjs(pmo)%angle + (i - 2) * ANG1 * 10), &
                           mobjs(pmo)%y + along_y(128 * FRACUNIT, mobjs(pmo)%angle + (i - 2) * ANG1 * 10), &
                           ONFLOORZ, montypes(i))
  end do
  imp = mons(1)
  call p_damagemobj(imp, 0, 0, 10)
  call check(mobjs(imp)%health == 50, 'imp damage')

  ! fire every weapon for 60 tics (godmode: rockets at short range)
  players(0)%cheats = CF_GODMODE
  shots = 0
  do w = 0, NUMWEAPONS - 1
    players(0)%pendingweapon = w
    players(0)%cmd = ticcmd_t()
    do tic = 1, 80                          ! weapon change
      call p_ticker()
    end do
    it = p_spawnmobj(mobjs(pmo)%x + along_x(160 * FRACUNIT, mobjs(pmo)%angle), &
                     mobjs(pmo)%y + along_y(160 * FRACUNIT, mobjs(pmo)%angle), ONFLOORZ, MT_IMP)
    ammo0 = sum(players(0)%ammo)
    players(0)%cmd%buttons = BT_ATTACK
    do tic = 1, 60
      call p_ticker()
      if (players(0)%health <= 0) exit
    end do
    write (*, '(a,i0,a,i0,a,i0,a,i0)') 'weapon ', w, ' ready ', players(0)%readyweapon, ' ammo used ', &
      ammo0 - sum(players(0)%ammo), ' player health ', players(0)%health
    if (ammo0 /= sum(players(0)%ammo)) shots = shots + 1
    call check(ammo0 - sum(players(0)%ammo) == expected(w), 'ammo use (07 sec. 3.8 rates)')
    if (players(0)%health <= 0) exit
  end do
  dead = 0
  do i = 1, nm
    if (mobjs(mons(i))%health <= 0) dead = dead + 1
    write (*, '(a,i0,a,i0,a,i0)') 'monster type ', mobjs(mons(i))%type, ' health ', mobjs(mons(i))%health, &
      ' state ', mobjs(mons(i))%state
  end do
  write (*, '(a,i0,a,i0,a,i0)') 'kills ', players(0)%killcount, ' dead ', dead, ' prndindex ', prndindex
  call check(shots >= 5, 'weapons used ammo')
  call check(dead >= 1, 'some monster died')

  ! a long run with many kinds of monsters acting (all awake, player as target)
  players(0)%cmd = ticcmd_t()
  players(0)%cheats = 0
  players(0)%health = 100000; mobjs(pmo)%health = 100000
  do i = 1, size(heavy)
    it = p_spawnmobj(mobjs(pmo)%x + along_x(300 * FRACUNIT, mobjs(pmo)%angle + (i - 6) * ANG1 * 12), &
                     mobjs(pmo)%y + along_y(300 * FRACUNIT, mobjs(pmo)%angle + (i - 6) * ANG1 * 12), ONFLOORZ, heavy(i))
    mobjs(it)%target = pmo
    if (mobjinfo(heavy(i))%seestate /= 0) ok = p_setmobjstate(it, mobjinfo(heavy(i))%seestate)
  end do
  do tic = 1, 700
    if (mod(tic, 50) == 0) players(0)%cmd%buttons = ieor(players(0)%cmd%buttons, BT_ATTACK)
    call p_ticker()
  end do
  dead = 0
  i = th_next_mobj(0)
  do while (i /= 0)
    if (iand(mobjs(th_ref(i))%flags, MF_CORPSE) /= 0) dead = dead + 1
    i = th_next_mobj(i)
  end do
  write (*, '(a,i0,a,i0,a,i0)') 'corpses ', dead, ' kills ', players(0)%killcount, ' damage taken (red) ', &
    players(0)%damagecount
  write (*, '(a,i0,a,i0)') 'after 700 more tics: player health ', players(0)%health, ' prndindex ', prndindex
  call check(players(0)%health < 100000, 'monsters hurt the player')
  if (nf > 0) then
    write (*, '(i0,a)') nf, ' check(s) FAILED'
    error stop 1
  end if
  write (*, '(a)') 'ok'
contains
  subroutine check(cond, what)
    logical, intent(in) :: cond
    character(*), intent(in) :: what
    if (.not. cond) then
      write (*, '(a)') 'FAIL: ' // what
      nf = nf + 1
    end if
  end subroutine check
end program test_combat
