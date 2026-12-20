# Playable browser version of the WGSL build

Copy of `builds/heldout-wgsl` plus a browser page. **Not a scored, zero-shot build**: the page
(`web/`) and the `DOOM_EXPORT` option were added by hand afterwards. One shader line was changed,
only in syntax (parentheses in `14_spec.wgsl`), because Chrome's WGSL parser rejected it.

`./publish.sh` builds it into `videos/play/`, served at `/doom/play/`.

`?embed` shows it as it is in the article: one button that starts the first level.

Missing: music, automap, savegames, and the pictures of the intermission and finale screens.
