  ! ------------------------------------------------------------------
  ! Objects (§8, §9), walls with holes (§10), the weapon (§11)
  ! ------------------------------------------------------------------
  subroutine add_sprites(s)
    integer, intent(in) :: s
    integer :: th
    if (secframe(s) == framecount) return
    secframe(s) = framecount
    spritelightrow = max(0, min(15, shifta(sectors(s)%lightlevel, 4) + extralight))
    th = sectors(s)%thinglist
    do while (th /= 0)
      call project_sprite(th)
      th = mobjs(th)%snext
    end do
  end subroutine

  subroutine project_sprite(th)
    integer, intent(in) :: th
    integer :: tr_x, tr_y, gxt, gyt, tz, xscale, tx, sp, fr, ang, rot, lump, x1, x2, v, lp, iscale, idx
    integer :: width, leftoff, topoff
    logical :: flip
    tr_x = mobjs(th)%x - viewx
    tr_y = mobjs(th)%y - viewy
    gxt = fixmul(tr_x, viewcos)
    gyt = -fixmul(tr_y, viewsin)
    tz = gxt - gyt
    if (tz < 4 * FRACUNIT) return
    xscale = fixdiv(projection, tz)
    gxt = -fixmul(tr_x, viewsin)
    gyt = fixmul(tr_y, viewcos)
    tx = -(gyt + gxt)
    if (abs(tx) > ishft(tz, 2)) return
    sp = mobjs(th)%sprite
    fr = iand(mobjs(th)%frame, 32767)
    if (sp < 0 .or. sp >= NUMSPRITES) call I_Error('R_ProjectSprite: invalid sprite number ' // itoa(sp))
    if (fr >= sprdefs(sp)%numframes) call I_Error('R_ProjectSprite: invalid sprite frame ' // itoa(sp) // ' : ' // itoa(fr))
    if (sprdefs(sp)%frames(fr)%rotate) then
      ang = R_PointToAngle2(viewx, viewy, mobjs(th)%x, mobjs(th)%y)
      rot = ishft(ang - mobjs(th)%angle + (ANG180 + 268435456), -29)
      lump = sprdefs(sp)%frames(fr)%lump(rot)
      flip = sprdefs(sp)%frames(fr)%flip(rot)
    else
      lump = sprdefs(sp)%frames(fr)%lump(0)
      flip = sprdefs(sp)%frames(fr)%flip(0)
    end if
    lp = lumppos(lump)
    width = rd16(lp) * FRACUNIT
    leftoff = rd16(lp + 4) * FRACUNIT
    topoff = rd16(lp + 6) * FRACUNIT
    tx = tx - leftoff
    x1 = shifta(centerxfrac + fixmul(tx, xscale), 16)
    if (x1 > viewwidth) return
    tx = tx + width
    x2 = shifta(centerxfrac + fixmul(tx, xscale), 16) - 1
    if (x2 < 0) return
    if (nvis == MAXVISSPRITES) return
    v = nvis
    nvis = nvis + 1
    vs_flags(v) = mobjs(th)%flags
    vs_scale(v) = ishft(xscale, dshift)
    vs_gx(v) = mobjs(th)%x
    vs_gy(v) = mobjs(th)%y
    vs_gz(v) = mobjs(th)%z
    vs_gzt(v) = mobjs(th)%z + topoff
    vs_mid(v) = vs_gzt(v) - viewz
    vs_x1(v) = max(x1, 0)
    vs_x2(v) = min(x2, viewwidth - 1)
    iscale = fixdiv(FRACUNIT, xscale)
    if (flip) then
      vs_startfrac(v) = width - 1
      vs_xiscale(v) = -iscale
    else
      vs_startfrac(v) = 0
      vs_xiscale(v) = iscale
    end if
    if (vs_x1(v) > x1) vs_startfrac(v) = vs_startfrac(v) + vs_xiscale(v) * (vs_x1(v) - x1)
    vs_lump(v) = lump
    if (iand(mobjs(th)%flags, MF_SHADOWED) /= 0) then
      vs_cm(v) = -1
    else if (fixedcm >= 0) then
      vs_cm(v) = fixedcm
    else if (iand(mobjs(th)%frame, 32768) /= 0) then
      vs_cm(v) = 0
    else
      idx = shifta(xscale, 12 - dshift)
      if (idx >= 48) idx = 47
      if (idx < 0) idx = 0
      vs_cm(v) = scalelight(idx, spritelightrow)
    end if
  end subroutine

  ! draw an object or weapon picture between the limits cliptop/clipbot
  subroutine draw_vis_sprite(lump, x1, x2, startfrac, xiscale, scale, texmid, cm, flags)
    integer, intent(in) :: lump, x1, x2, startfrac, xiscale, scale, texmid, cm, flags
    integer :: lp, width, frac, x, col, mode, tr, iscale, topscreen
    lp = lumppos(lump)
    width = rd16(lp)
    tr = 0
    if (cm < 0) then
      mode = 1
    else if (iand(flags, MF_COLOR) /= 0) then
      mode = 2
      tr = ishft(iand(flags, MF_COLOR), -26)
    else
      mode = 0
    end if
    iscale = shifta(abs(xiscale), dshift)
    topscreen = centeryfrac - fixmul(texmid, scale)
    frac = startfrac
    do x = x1, x2
      col = shifta(frac, 16)
      if (col < 0 .or. col >= width) call I_Error('R_DrawSpriteRange: bad texturecolumn')
      call draw_masked_column(wadbytes, lp + rd32(lp + 8 + 4 * col), BIGPOS, x, cliptop(x), clipbot(x), &
           topscreen, scale, texmid, iscale, max(cm, 0), mode, tr)
      frac = frac + xiscale
    end do
  end subroutine

  ! §10: the middle texture of a stretch with a back sector, columns x1..x2
  subroutine render_masked_seg_range(ds, x1, x2)
    integer, intent(in) :: ds, x1, x2
    integer :: sg, fs, bs, texnum, lrow, scalestep, spryscale, texmid, x, cm, idx, col, e, pos, endpos
    sg = ds_seg(ds)
    fs = segs(sg)%frontsector
    bs = segs(sg)%backsector
    texnum = texturetranslation(sides(segs(sg)%sidedef)%midtexture)
    lrow = light_row(sectors(fs)%lightlevel, sg)
    scalestep = ds_scalestep(ds)
    spryscale = ds_scale1(ds) + (x1 - ds_x1(ds)) * scalestep
    if (iand(lines(segs(sg)%linedef)%flags, ML_DONTPEGBOTTOM) /= 0) then
      texmid = max(sectors(fs)%floorheight, sectors(bs)%floorheight)
      texmid = texmid + textureheight(texnum) * FRACUNIT - viewz
    else
      texmid = min(sectors(fs)%ceilingheight, sectors(bs)%ceilingheight)
      texmid = texmid - viewz
    end if
    texmid = texmid + sides(segs(sg)%sidedef)%rowoffset
    cm = max(fixedcm, 0)
    do x = x1, x2
      if (openings(ds_mask(ds) + x) /= 32767) then
        if (fixedcm < 0) then
          idx = ishft(spryscale, -12)
          if (idx < 0 .or. idx >= 48) idx = 47
          cm = scalelight(idx, lrow)
        end if
        col = openings(ds_mask(ds) + x)
        e = tex_colpos(tex_colbase(texnum) + iand(col, tex_widthmask(texnum)))
        if (e >= 0) then
          call draw_masked_column(wadbytes, e - 3, BIGPOS, x, openings(ds_top(ds) + x), openings(ds_bot(ds) + x), &
               centeryfrac - fixmul(texmid, spryscale), spryscale, texmid, inv_scale(spryscale), cm, 0, 0)
        else
          pos = -e - 1
          endpos = tex_compstart(texnum) + tex_compend(texnum)
          ! the first put-together column has no strip heads before it: nothing is drawn
          if (pos > tex_compstart(texnum)) then
            call draw_masked_column(texcomp, pos - 3, endpos, x, openings(ds_top(ds) + x), openings(ds_bot(ds) + x), &
                 centeryfrac - fixmul(texmid, spryscale), spryscale, texmid, inv_scale(spryscale), cm, 0, 0)
          end if
        end if
        openings(ds_mask(ds) + x) = 32767
      end if
      spryscale = spryscale + scalestep
    end do
  end subroutine

  integer function point_on_seg_side(x, y, sg)
    integer, intent(in) :: x, y, sg
    integer :: lx, ly
    lx = vertexes(segs(sg)%v1)%x
    ly = vertexes(segs(sg)%v1)%y
    point_on_seg_side = point_on_side(x, y, lx, ly, vertexes(segs(sg)%v2)%x - lx, vertexes(segs(sg)%v2)%y - ly)
  end function

  subroutine draw_sprite(v)
    integer, intent(in) :: v
    integer :: x, ds, r1, r2, lowscale, scale, sil
    do x = vs_x1(v), vs_x2(v)
      clipbot(x) = -2
      cliptop(x) = -2
    end do
    do ds = ndrawsegs - 1, 0, -1
      if (ds_x1(ds) > vs_x2(v) .or. ds_x2(ds) < vs_x1(v) .or. (ds_sil(ds) == 0 .and. ds_mask(ds) == NOCLIP)) cycle
      r1 = max(ds_x1(ds), vs_x1(v))
      r2 = min(ds_x2(ds), vs_x2(v))
      if (ds_scale1(ds) > ds_scale2(ds)) then
        lowscale = ds_scale2(ds); scale = ds_scale1(ds)
      else
        lowscale = ds_scale1(ds); scale = ds_scale2(ds)
      end if
      if (scale < vs_scale(v) .or. (lowscale < vs_scale(v) .and. &
           point_on_seg_side(vs_gx(v), vs_gy(v), ds_seg(ds)) == 0)) then
        if (ds_mask(ds) /= NOCLIP) call render_masked_seg_range(ds, r1, r2)
        cycle
      end if
      sil = ds_sil(ds)
      if (vs_gz(v) >= ds_bsil(ds)) sil = iand(sil, not(SIL_BOTTOM))
      if (vs_gzt(v) <= ds_tsil(ds)) sil = iand(sil, not(SIL_TOP))
      if (iand(sil, SIL_BOTTOM) /= 0) then
        do x = r1, r2
          if (clipbot(x) == -2) clipbot(x) = openings(ds_bot(ds) + x)
        end do
      end if
      if (iand(sil, SIL_TOP) /= 0) then
        do x = r1, r2
          if (cliptop(x) == -2) cliptop(x) = openings(ds_top(ds) + x)
        end do
      end if
    end do
    do x = vs_x1(v), vs_x2(v)
      if (clipbot(x) == -2) clipbot(x) = vheight
      if (cliptop(x) == -2) cliptop(x) = -1
    end do
    call draw_vis_sprite(vs_lump(v), vs_x1(v), vs_x2(v), vs_startfrac(v), vs_xiscale(v), vs_scale(v), vs_mid(v), &
         vs_cm(v), vs_flags(v))
  end subroutine

  subroutine draw_masked()
    integer :: i, j, k, ds
    ! order by scale, smallest first; equal scales keep the order in which they were looked at
    do i = 0, nvis - 1
      vs_order(i) = i
    end do
    do i = 1, nvis - 1
      k = vs_order(i)
      j = i - 1
      do while (j >= 0)
        if (vs_scale(vs_order(j)) <= vs_scale(k)) exit
        vs_order(j + 1) = vs_order(j)
        j = j - 1
      end do
      vs_order(j + 1) = k
    end do
    do i = 0, nvis - 1
      call draw_sprite(vs_order(i))
    end do
    do ds = ndrawsegs - 1, 0, -1
      if (ds_mask(ds) /= NOCLIP) call render_masked_seg_range(ds, ds_x1(ds), ds_x2(ds))
    end do
  end subroutine

  subroutine draw_player_sprites(pnum)
    integer, intent(in) :: pnum
    integer :: i, st, sp, fr, lump, lp, tx, x1, x2, width, leftoff, topoff, vx1, vx2, startfrac, xiscale, cm
    integer :: lrow, mo, pw
    logical :: flip
    mo = players(pnum)%mo
    lrow = max(0, min(15, shifta(sectors(mobjs(mo)%sector)%lightlevel, 4) + extralight))
    cliptop(0:viewwidth-1) = -1
    clipbot(0:viewwidth-1) = vheight
    do i = 0, 1
      st = players(pnum)%psp_state(i)
      if (st == 0) cycle
      sp = st_sprite(st)
      fr = iand(st_frame(st), 32767)
      if (sp < 0 .or. sp >= NUMSPRITES) call I_Error('R_ProjectSprite: invalid sprite number ' // itoa(sp))
      if (fr >= sprdefs(sp)%numframes) call I_Error('R_ProjectSprite: invalid sprite frame ' // itoa(sp) // &
           ' : ' // itoa(fr))
      lump = sprdefs(sp)%frames(fr)%lump(0)
      flip = sprdefs(sp)%frames(fr)%flip(0)
      lp = lumppos(lump)
      width = rd16(lp) * FRACUNIT
      leftoff = rd16(lp + 4) * FRACUNIT
      topoff = rd16(lp + 6) * FRACUNIT
      tx = players(pnum)%psp_sx(i) - 160 * FRACUNIT
      tx = tx - leftoff
      x1 = shifta(centerxfrac + fixmul(tx, pspritescale), 16)
      if (x1 > viewwidth) cycle
      tx = tx + width
      x2 = shifta(centerxfrac + fixmul(tx, pspritescale), 16) - 1
      if (x2 < 0) cycle
      vx1 = max(x1, 0)
      vx2 = min(x2, viewwidth - 1)
      if (flip) then
        xiscale = -pspriteiscale
        startfrac = width - 1
      else
        xiscale = pspriteiscale
        startfrac = 0
      end if
      if (vx1 > x1) startfrac = startfrac + xiscale * (vx1 - x1)
      pw = players(pnum)%powers(PW_INVISIBILITY)
      if (pw > 4 * 32 .or. iand(pw, 8) /= 0) then
        cm = -1
      else if (fixedcm >= 0) then
        cm = fixedcm
      else if (iand(st_frame(st), 32768) /= 0) then
        cm = 0
      else
        cm = scalelight(47, lrow)
      end if
      call draw_vis_sprite(lump, vx1, vx2, startfrac, xiscale, ishft(pspritescale, dshift), &
           100 * FRACUNIT + FRACUNIT / 2 - (players(pnum)%psp_sy(i) - topoff), cm, 0)
    end do
  end subroutine
