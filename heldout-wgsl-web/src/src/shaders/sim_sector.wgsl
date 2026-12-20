// sim_sector.wgsl — heights and lights taken from neighbors (spec 08 §0.2), shared by setup and simulation.
// GPLv2.

fn sec_line(sec: i32, i: i32) -> i32 { return lvl.linebuf[gs.sectors[sec].lineoff + i]; }
// getNextSector: neighbor across a two-sided line, or -1
fn next_sector(l: i32, sec: i32) -> i32 {
  if ((gs.lines[l].flags & ML_TWOSIDED) == 0) { return -1; }
  if (gs.lines[l].front == sec) { return gs.lines[l].back; }
  return gs.lines[l].front;
}
fn find_lowest_floor_surrounding(sec: i32) -> i32 {
  var floor = gs.sectors[sec].floorh;
  let n = gs.sectors[sec].linecount;
  for (var i = 0; i < n; i++) {
    let o = next_sector(sec_line(sec, i), sec); if (o < 0) { continue; }
    if (gs.sectors[o].floorh < floor) { floor = gs.sectors[o].floorh; }
  }
  return floor;
}
fn find_highest_floor_surrounding(sec: i32) -> i32 {
  var floor = -500 * FRACUNIT;
  let n = gs.sectors[sec].linecount;
  for (var i = 0; i < n; i++) {
    let o = next_sector(sec_line(sec, i), sec); if (o < 0) { continue; }
    if (gs.sectors[o].floorh > floor) { floor = gs.sectors[o].floorh; }
  }
  return floor;
}
// P_FindNextHighestFloor with the 20-entry overflow quirk (spec 08 §0.2)
fn find_next_highest_floor(sec: i32, currentheight: i32) -> i32 {
  var heights: array<i32, 22>;
  var h = 0;
  var height = currentheight;
  let n = gs.sectors[sec].linecount;
  for (var i = 0; i < n; i++) {
    let o = next_sector(sec_line(sec, i), sec); if (o < 0) { continue; }
    if (gs.sectors[o].floorh > height) {
      if (h == 21) { // 22nd floor collected: kept and becomes the limit
        heights[h] = gs.sectors[o].floorh; height = gs.sectors[o].floorh; h++;
        continue;
      }
      if (h >= 22) { fatal(92, sec, 0); break; }
      heights[h] = gs.sectors[o].floorh; h++;
    }
  }
  if (h == 0) { return currentheight; }
  var m = heights[0];
  for (var i = 1; i < h; i++) { if (heights[i] < m) { m = heights[i]; } }
  return m;
}
fn find_lowest_ceiling_surrounding(sec: i32) -> i32 {
  var height = MAXINT;
  let n = gs.sectors[sec].linecount;
  for (var i = 0; i < n; i++) {
    let o = next_sector(sec_line(sec, i), sec); if (o < 0) { continue; }
    if (gs.sectors[o].ceilh < height) { height = gs.sectors[o].ceilh; }
  }
  return height;
}
fn find_highest_ceiling_surrounding(sec: i32) -> i32 {
  var height = 0;
  let n = gs.sectors[sec].linecount;
  for (var i = 0; i < n; i++) {
    let o = next_sector(sec_line(sec, i), sec); if (o < 0) { continue; }
    if (gs.sectors[o].ceilh > height) { height = gs.sectors[o].ceilh; }
  }
  return height;
}
fn find_min_surrounding_light(sec: i32, maxl: i32) -> i32 {
  var m = maxl;
  let n = gs.sectors[sec].linecount;
  for (var i = 0; i < n; i++) {
    let o = next_sector(sec_line(sec, i), sec); if (o < 0) { continue; }
    if (gs.sectors[o].light < m) { m = gs.sectors[o].light; }
  }
  return m;
}
// P_FindSectorFromLineTag: next sector after `start` with the line's tag, -1 if none
fn find_sector_from_tag(tag: i32, start: i32) -> i32 {
  for (var i = start + 1; i < lvl.numsectors; i++) { if (gs.sectors[i].tag == tag) { return i; } }
  return -1;
}

// ---- light movers created at level start or by lines (spec 08 §4)
fn spawn_light_flash(sec: i32) {
  gs.sectors[sec].special = 0;
  let m = mover_alloc(TK_FLASH);
  gs.movers[m].sector = sec;
  gs.movers[m].maxlight = gs.sectors[sec].light;
  gs.movers[m].minlight = find_min_surrounding_light(sec, gs.sectors[sec].light);
  gs.movers[m].maxtime = 64; gs.movers[m].mintime = 7;
  gs.movers[m].count = (p_random() & 64) + 1;
}
fn spawn_strobe_flash(sec: i32, fast_or_slow: i32, in_sync: bool) {
  let m = mover_alloc(TK_STROBE);
  gs.movers[m].sector = sec;
  gs.movers[m].darktime = fast_or_slow; gs.movers[m].brighttime = 5;
  gs.movers[m].maxlight = gs.sectors[sec].light;
  gs.movers[m].minlight = find_min_surrounding_light(sec, gs.sectors[sec].light);
  if (gs.movers[m].minlight == gs.movers[m].maxlight) { gs.movers[m].minlight = 0; }
  gs.sectors[sec].special = 0;
  if (!in_sync) { gs.movers[m].count = (p_random() & 7) + 1; } else { gs.movers[m].count = 1; }
}
fn spawn_glowing_light(sec: i32) {
  let m = mover_alloc(TK_GLOW);
  gs.movers[m].sector = sec;
  gs.movers[m].minlight = find_min_surrounding_light(sec, gs.sectors[sec].light);
  gs.movers[m].maxlight = gs.sectors[sec].light;
  gs.movers[m].direction = -1;
  gs.sectors[sec].special = 0;
}
fn spawn_fire_flicker(sec: i32) {
  gs.sectors[sec].special = 0;
  let m = mover_alloc(TK_FIRE);
  gs.movers[m].sector = sec;
  gs.movers[m].maxlight = gs.sectors[sec].light;
  gs.movers[m].minlight = find_min_surrounding_light(sec, gs.sectors[sec].light) + 16;
  gs.movers[m].count = 4;
}
