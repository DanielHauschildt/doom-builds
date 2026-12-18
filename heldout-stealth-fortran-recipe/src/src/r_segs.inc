  ! ------------------------------------------------------------------
  ! Wall stretches (§5.2 to §5.5, §9.1)
  ! ------------------------------------------------------------------

  ! ch02 §7
  integer function point_to_dist(x, y)
    integer, intent(in) :: x, y
    integer :: dx, dy, t, idx
    dx = abs(x - viewx)
    dy = abs(y - viewy)
    if (dy > dx) then
      t = dx; dx = dy; dy = t
    end if
    if (dx == 0 .and. dy == 0) then
      point_to_dist = 0
      return
    end if
    idx = shifta(fixdiv(dy, dx), 5)
    if (idx < 0) idx = 0
    if (idx > 2048) idx = 2048
    point_to_dist = fixdiv(dx, finesine(ishft(tantoangle(idx) + ANG90, -19)))
  end function

  ! §5.2 true scale
  integer function scale_from_angle(visangle, normalangle, rw_distance)
    integer, intent(in) :: visangle, normalangle, rw_distance
    integer :: anglea, angleb, sinea, sineb, num, den
    anglea = ANG90 + (visangle - viewangle)
    angleb = ANG90 + (visangle - normalangle)
    sinea = finesine(ishft(anglea, -19))
    sineb = finesine(ishft(angleb, -19))
    num = ishft(fixmul(projection, sineb), dshift)
    den = fixmul(rw_distance, sinea)
    if (den > shifta(num, 16)) then
      scale_from_angle = fixdiv(num, den)
      if (scale_from_angle > 64 * FRACUNIT) then
        scale_from_angle = 64 * FRACUNIT
      else if (scale_from_angle < 256) then
        scale_from_angle = 256
      end if
    else
      scale_from_angle = 64 * FRACUNIT
    end if
  end function

  ! 0xFFFFFFFF / scale, both unsigned, result taken as signed
  integer function inv_scale(scale)
    integer, intent(in) :: scale
    if (scale == 0) then
      inv_scale = -1
    else
      inv_scale = wrap32(4294967295_int64 / u32(scale))
    end if
  end function

  integer function light_row(lightlevel, sg)
    integer, intent(in) :: lightlevel, sg
    integer :: ln
    ln = shifta(lightlevel, 4) + extralight
    if (sg >= 0) then
      if (vertexes(segs(sg)%v1)%y == vertexes(segs(sg)%v2)%y) then
        ln = ln - 1
      else if (vertexes(segs(sg)%v1)%x == vertexes(segs(sg)%v2)%x) then
        ln = ln + 1
      end if
    end if
    light_row = max(0, min(15, ln))
  end function

  subroutine store_wall_range(start, stop)
    integer, intent(in) :: start, stop
    integer :: sd, ld, fs, bs, ds, sg
    integer :: rw_normalangle, offsetangle, distangle, hyp, sineval, rw_distance
    integer :: rw_x, rw_stopx, rw_scale, rw_scalestep
    integer :: worldtop, worldbottom, worldhigh, worldlow
    integer :: midtex, toptex, bottomtex, maskbase, vtop
    logical :: masked, markfloor, markceiling, segtextured
    integer :: midtexmid, toptexmid, bottomtexmid, rw_offset, rw_centerangle
    integer :: lrow, topfrac, topstep, bottomfrac, bottomstep
    integer :: pixhigh, pixhighstep, pixlow, pixlowstep
    integer :: x, yl, yh, top, bottom, mid, angle, texcol, idx, cm, iscale
    integer :: cp, fp

    if (ndrawsegs == MAXDRAWSEGS) return
    ds = ndrawsegs
    sg = curline
    sd = segs(sg)%sidedef
    ld = segs(sg)%linedef
    fs = frontsector
    bs = backsector
    lines(ld)%flags = ior(lines(ld)%flags, ML_MAPPED)

    rw_normalangle = segs(sg)%angle + ANG90
    offsetangle = abs(rw_normalangle - rw_angle1)
    if (ugt(offsetangle, ANG90)) offsetangle = ANG90
    distangle = ANG90 - offsetangle
    hyp = point_to_dist(vertexes(segs(sg)%v1)%x, vertexes(segs(sg)%v1)%y)
    sineval = finesine(ishft(distangle, -19))
    rw_distance = fixmul(hyp, sineval)

    rw_x = start
    ds_x1(ds) = start
    ds_x2(ds) = stop
    ds_seg(ds) = sg
    rw_stopx = stop + 1

    rw_scale = scale_from_angle(viewangle + xtoviewangle(start), rw_normalangle, rw_distance)
    ds_scale1(ds) = rw_scale
    rw_scalestep = 0
    if (stop > start) then
      ds_scale2(ds) = scale_from_angle(viewangle + xtoviewangle(stop), rw_normalangle, rw_distance)
      rw_scalestep = (ds_scale2(ds) - rw_scale) / (stop - start)
    else
      ds_scale2(ds) = ds_scale1(ds)
    end if
    ds_scalestep(ds) = rw_scalestep

    worldtop = sectors(fs)%ceilingheight - viewz
    worldbottom = sectors(fs)%floorheight - viewz
    worldhigh = 0; worldlow = 0
    midtex = 0; toptex = 0; bottomtex = 0; masked = .false.
    midtexmid = 0; toptexmid = 0; bottomtexmid = 0
    ds_mask(ds) = NOCLIP
    maskbase = 0

    if (bs < 0) then
      midtex = texturetranslation(sides(sd)%midtexture)
      markfloor = .true.; markceiling = .true.
      if (iand(lines(ld)%flags, ML_DONTPEGBOTTOM) /= 0) then
        vtop = sectors(fs)%floorheight + textureheight(sides(sd)%midtexture) * FRACUNIT
        midtexmid = vtop - viewz
      else
        midtexmid = worldtop
      end if
      midtexmid = midtexmid + sides(sd)%rowoffset
      ds_sil(ds) = SIL_TOP + SIL_BOTTOM
      ds_top(ds) = OP_SCREENH
      ds_bot(ds) = OP_NEGONE
      ds_bsil(ds) = MAXINT
      ds_tsil(ds) = MININT
    else
      ds_top(ds) = NOCLIP; ds_bot(ds) = NOCLIP
      ds_sil(ds) = 0
      ds_bsil(ds) = 0; ds_tsil(ds) = 0
      if (sectors(fs)%floorheight > sectors(bs)%floorheight) then
        ds_sil(ds) = SIL_BOTTOM
        ds_bsil(ds) = sectors(fs)%floorheight
      else if (sectors(bs)%floorheight > viewz) then
        ds_sil(ds) = SIL_BOTTOM
        ds_bsil(ds) = MAXINT
      end if
      if (sectors(fs)%ceilingheight < sectors(bs)%ceilingheight) then
        ds_sil(ds) = ior(ds_sil(ds), SIL_TOP)
        ds_tsil(ds) = sectors(fs)%ceilingheight
      else if (sectors(bs)%ceilingheight < viewz) then
        ds_sil(ds) = ior(ds_sil(ds), SIL_TOP)
        ds_tsil(ds) = MININT
      end if
      if (sectors(bs)%ceilingheight <= sectors(fs)%floorheight) then
        ds_bot(ds) = OP_NEGONE
        ds_bsil(ds) = MAXINT
        ds_sil(ds) = ior(ds_sil(ds), SIL_BOTTOM)
      end if
      if (sectors(bs)%floorheight >= sectors(fs)%ceilingheight) then
        ds_top(ds) = OP_SCREENH
        ds_tsil(ds) = MININT
        ds_sil(ds) = ior(ds_sil(ds), SIL_TOP)
      end if
      worldhigh = sectors(bs)%ceilingheight - viewz
      worldlow = sectors(bs)%floorheight - viewz
      ! between two skies (§5.3)
      if (sectors(fs)%ceilingpic == skyflatnum .and. sectors(bs)%ceilingpic == skyflatnum) worldtop = worldhigh

      markfloor = worldlow /= worldbottom .or. sectors(bs)%floorpic /= sectors(fs)%floorpic .or. &
           sectors(bs)%lightlevel /= sectors(fs)%lightlevel
      markceiling = worldhigh /= worldtop .or. sectors(bs)%ceilingpic /= sectors(fs)%ceilingpic .or. &
           sectors(bs)%lightlevel /= sectors(fs)%lightlevel
      if (sectors(bs)%ceilingheight <= sectors(fs)%floorheight .or. &
           sectors(bs)%floorheight >= sectors(fs)%ceilingheight) then
        markceiling = .true.; markfloor = .true.
      end if

      if (worldhigh < worldtop) then
        toptex = texturetranslation(sides(sd)%toptexture)
        if (iand(lines(ld)%flags, ML_DONTPEGTOP) /= 0) then
          toptexmid = worldtop
        else
          vtop = sectors(bs)%ceilingheight + textureheight(sides(sd)%toptexture) * FRACUNIT
          toptexmid = vtop - viewz
        end if
      end if
      if (worldlow > worldbottom) then
        bottomtex = texturetranslation(sides(sd)%bottomtexture)
        if (iand(lines(ld)%flags, ML_DONTPEGBOTTOM) /= 0) then
          bottomtexmid = worldtop
        else
          bottomtexmid = worldlow
        end if
      end if
      toptexmid = toptexmid + sides(sd)%rowoffset
      bottomtexmid = bottomtexmid + sides(sd)%rowoffset

      if (sides(sd)%midtexture /= 0) then
        masked = .true.
        maskbase = lastopening - rw_x
        ds_mask(ds) = maskbase
        lastopening = lastopening + rw_stopx - rw_x
      end if
    end if

    segtextured = midtex /= 0 .or. toptex /= 0 .or. bottomtex /= 0 .or. masked
    rw_offset = 0; rw_centerangle = 0
    if (segtextured) then
      offsetangle = rw_normalangle - rw_angle1
      if (ugt(offsetangle, ANG180)) offsetangle = -offsetangle
      if (ugt(offsetangle, ANG90)) offsetangle = ANG90
      sineval = finesine(ishft(offsetangle, -19))
      rw_offset = fixmul(hyp, sineval)
      if (ult(rw_normalangle - rw_angle1, ANG180)) rw_offset = -rw_offset
      rw_offset = rw_offset + sides(sd)%textureoffset + segs(sg)%offset
      rw_centerangle = ANG90 + viewangle - rw_normalangle
    end if

    lrow = 0
    if (fixedcm < 0) lrow = light_row(sectors(fs)%lightlevel, sg)

    if (sectors(fs)%floorheight >= viewz) markfloor = .false.
    if (sectors(fs)%ceilingheight <= viewz .and. sectors(fs)%ceilingpic /= skyflatnum) markceiling = .false.

    worldtop = shifta(worldtop, 4)
    worldbottom = shifta(worldbottom, 4)
    topstep = -fixmul(rw_scalestep, worldtop)
    topfrac = shifta(centeryfrac, 4) - fixmul(worldtop, rw_scale)
    bottomstep = -fixmul(rw_scalestep, worldbottom)
    bottomfrac = shifta(centeryfrac, 4) - fixmul(worldbottom, rw_scale)
    pixhigh = 0; pixhighstep = 0; pixlow = 0; pixlowstep = 0
    if (bs >= 0) then
      worldhigh = shifta(worldhigh, 4)
      worldlow = shifta(worldlow, 4)
      if (worldhigh < worldtop) then
        pixhigh = shifta(centeryfrac, 4) - fixmul(worldhigh, rw_scale)
        pixhighstep = -fixmul(rw_scalestep, worldhigh)
      end if
      if (worldlow > worldbottom) then
        pixlow = shifta(centeryfrac, 4) - fixmul(worldlow, rw_scale)
        pixlowstep = -fixmul(rw_scalestep, worldlow)
      end if
    end if

    if (markceiling) ceilingplane = check_plane(ceilingplane, rw_x, rw_stopx - 1)
    if (markfloor) floorplane = check_plane(floorplane, rw_x, rw_stopx - 1)
    cp = ceilingplane; fp = floorplane

    ! R_RenderSegLoop
    texcol = 0; iscale = 0; cm = 0
    do x = rw_x, rw_stopx - 1
      yl = shifta(topfrac + 4095, 12)
      if (yl < ceilingclip(x) + 1) yl = ceilingclip(x) + 1
      if (markceiling) then
        top = ceilingclip(x) + 1
        bottom = yl - 1
        if (bottom >= floorclip(x)) bottom = floorclip(x) - 1
        if (top <= bottom) then
          pl_top(x, cp) = iand(top, 255)
          pl_bot(x, cp) = iand(bottom, 255)
        end if
      end if
      yh = shifta(bottomfrac, 12)
      if (yh >= floorclip(x)) yh = floorclip(x) - 1
      if (markfloor) then
        top = yh + 1
        bottom = floorclip(x) - 1
        if (top <= ceilingclip(x)) top = ceilingclip(x) + 1
        if (top <= bottom) then
          pl_top(x, fp) = iand(top, 255)
          pl_bot(x, fp) = iand(bottom, 255)
        end if
      end if
      if (segtextured) then
        angle = ishft(rw_centerangle + xtoviewangle(x), -19)
        texcol = shifta(rw_offset - fixmul(tanx(angle), rw_distance), 16)
        if (fixedcm >= 0) then
          cm = fixedcm
        else
          idx = ishft(rw_scale, -12)
          if (idx < 0 .or. idx >= 48) idx = 47
          cm = scalelight(idx, lrow)
        end if
        iscale = inv_scale(rw_scale)
      end if
      if (midtex /= 0) then
        call draw_tex_column(midtex, texcol, x, yl, yh, midtexmid, iscale, cm)
        ceilingclip(x) = vheight
        floorclip(x) = -1
      else
        if (toptex /= 0) then
          mid = shifta(pixhigh, 12)
          pixhigh = pixhigh + pixhighstep
          if (mid >= floorclip(x)) mid = floorclip(x) - 1
          if (mid >= yl) then
            call draw_tex_column(toptex, texcol, x, yl, mid, toptexmid, iscale, cm)
            ceilingclip(x) = w16(mid)
          else
            ceilingclip(x) = w16(yl - 1)
          end if
        else if (markceiling) then
          ceilingclip(x) = w16(yl - 1)
        end if
        if (bottomtex /= 0) then
          mid = shifta(pixlow + 4095, 12)
          pixlow = pixlow + pixlowstep
          if (mid <= ceilingclip(x)) mid = ceilingclip(x) + 1
          if (mid <= yh) then
            call draw_tex_column(bottomtex, texcol, x, mid, yh, bottomtexmid, iscale, cm)
            floorclip(x) = w16(mid)
          else
            floorclip(x) = w16(yh + 1)
          end if
        else if (markfloor) then
          floorclip(x) = w16(yh + 1)
        end if
        if (masked) openings(maskbase + x) = w16(texcol)
      end if
      rw_scale = rw_scale + rw_scalestep
      topfrac = topfrac + topstep
      bottomfrac = bottomfrac + bottomstep
    end do

    ! remember the limits for objects (§9.1)
    if ((iand(ds_sil(ds), SIL_TOP) /= 0 .or. masked) .and. ds_top(ds) == NOCLIP) then
      openings(lastopening:lastopening + rw_stopx - start - 1) = ceilingclip(start:rw_stopx - 1)
      ds_top(ds) = lastopening - start
      lastopening = lastopening + rw_stopx - start
    end if
    if ((iand(ds_sil(ds), SIL_BOTTOM) /= 0 .or. masked) .and. ds_bot(ds) == NOCLIP) then
      openings(lastopening:lastopening + rw_stopx - start - 1) = floorclip(start:rw_stopx - 1)
      ds_bot(ds) = lastopening - start
      lastopening = lastopening + rw_stopx - start
    end if
    if (masked .and. iand(ds_sil(ds), SIL_TOP) == 0) then
      ds_sil(ds) = ior(ds_sil(ds), SIL_TOP)
      ds_tsil(ds) = MININT
    end if
    if (masked .and. iand(ds_sil(ds), SIL_BOTTOM) == 0) then
      ds_sil(ds) = ior(ds_sil(ds), SIL_BOTTOM)
      ds_bsil(ds) = MAXINT
    end if
    ndrawsegs = ndrawsegs + 1
  end subroutine
