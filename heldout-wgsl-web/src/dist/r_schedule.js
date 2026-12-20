// 3D view pipelines (renderer, spec 09). [pipeline, param slot, workgroups x, workgroups y]
// r_prep: view constants and tables (4096 threads) -> r_bsp: walk, stretches, surfaces, objects (1 workgroup)
// -> r_walls: wall columns (column x stretch) -> r_planes: floors/ceilings/sky (row x surface)
// -> r_masked mode 0: count shadow rows -> r_sort: object order + shadow steps -> r_masked mode 1: objects, walls with holes, weapon.
window.R_SCHEDULE = [
  ['r_prep', 0, 64, 1],
  ['r_bsp', 0, 1, 1],
  ['r_walls', 0, 5, 256],
  ['r_planes', 0, 4, 128],
  ['r_masked', 0, 5, 1],
  ['r_sort', 0, 1, 1],
  ['r_masked', 1, 5, 1],
];
