// UI pipelines (spec 10) around the 3D view. [pipeline, param slot, workgroups x, workgroups y]
// before the view: decide the picture (view size, melt start, background), full-screen background in parallel,
// then automap / status bar / intermission / finale (one thread).
window.UI_SCHEDULE_PRE = [['uidec', 0, 1], ['uipar', 0, 1000], ['uidraw', 0, 1]];
// after the view: messages and border decision, border + help page in parallel, pause sign + menu + melt steps,
// melted picture in parallel, the menu on top of it during a melt.
window.UI_SCHEDULE_POST = [['uidec', 1, 1], ['uipar', 1, 1000], ['uimenu', 0, 1], ['uipar', 2, 1000], ['uimenu', 1, 1]];
