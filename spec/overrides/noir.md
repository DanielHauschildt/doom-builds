# 17 — Override: NOIR (black and white, only red survives)

This chapter changes the look. Where it differs from chapters 01–16, **this chapter wins**;
everything it does not mention stays as specified there. It always applies (no option). Game
state is not affected: state hashes are those of the unchanged game.

## 17.1 Palette

Every palette that is set (`I_SetPalette`, chapter 09 §2.7: all 14 `PLAYPAL` palettes, in levels
and on every other screen) is converted entry by entry, **before** gamma correction and the
`& 0xFC` step. `r, g, b` are the bytes from `PLAYPAL`; integer math:

```
if r >= 80 and r >= 2*g and r >= 2*b:                  // red survives
    (r, g, b) := (r, g >> 2, b >> 2)
else:
    y := (77*r + 150*g + 29*b) >> 8                    // grey
    if y < 128: y := (y*y) >> 7                        // more contrast
    else:       y := 255 - (((255-y)*(255-y)) >> 7)
    (r, g, b) := (y, y, y)
```

Palette indices, colormaps and all drawing stay as they are. The palette written by `-framedump`
and the colours in `-videoout` are the converted ones. The damage palettes are tinted red, so
more of their entries pass the red test: the screen bleeds colour when the player is hit.

## 17.2 Deeper shadows

Wherever the renderer computes a light number from a sector's light level,
`(lightlevel >> LIGHTSEGSHIFT) + extralight`, subtract 2, before any wall-orientation change and
before clamping to 0..LIGHTLEVELS−1. The places are: walls, masked middle textures, floors and
ceilings, sprites, and the player's weapon sprites. Full-bright frames, fixed colormaps, the sky
and the fuzz effect are unchanged.

## 17.3 Verification

- The state hash of every demo is the same as without this chapter.
- `(255,255,255)` stays white, `(0,0,0)` black, `(255,0,0)` pure red, `(0,255,0)` becomes grey 168.
