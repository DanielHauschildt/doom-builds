; ===========================================================================
; r_defs.inc - renderer constants and private structures (module render)
; ===========================================================================

%define LIGHTLEVELS      16
%define LIGHTSEGSHIFT    4
%define MAXLIGHTSCALE    48
%define LIGHTSCALESHIFT  12
%define MAXLIGHTZ        128
%define LIGHTZSHIFT      20
%define NUMCOLORMAPS     32
%define MAXVISPLANES     128
%define MAXOPENINGS      (SCREENWIDTH*64)
%define MAXDRAWSEGS      256
%define MAXVISSPRITES    128
%define MAXSEGS          32
%define SIL_NONE         0
%define SIL_BOTTOM       1
%define SIL_TOP          2
%define SIL_BOTH         3
%define HEIGHTBITS       12
%define HEIGHTUNIT       (1<<HEIGHTBITS)
%define FUZZTABLE        50
%define MINZ             (FRACUNIT*4)
%define BASEYCENTER      100
%define MAXSHORT         0x7fff
%define ANGLETOSKYSHIFT  22

; texture (our layout; textures[] holds pointers to these)
struc r_texture_t
  .name       resb 12       ; 8 chars + zero padding (printable with %s)
  .width      resd 1
  .height     resd 1
  .patchcount resd 1
  .patches:                 ; patchcount x { originx, originy, lump } dwords
endstruc
%define R_TEXPATCH_SIZE 12

struc drawseg_t
  .curline         resd 1
  .x1              resd 1
  .x2              resd 1
  .scale1          resd 1
  .scale2          resd 1
  .scalestep       resd 1
  .silhouette      resd 1
  .bsilheight      resd 1
  .tsilheight      resd 1
  .sprtopclip      resd 1   ; short* (indexed by x)
  .sprbottomclip   resd 1
  .maskedtexturecol resd 1
endstruc

struc vissprite_t
  .x1         resd 1
  .x2         resd 1
  .gx         resd 1
  .gy         resd 1
  .gz         resd 1
  .gzt        resd 1
  .startfrac  resd 1
  .scale      resd 1
  .xiscale    resd 1
  .texturemid resd 1
  .patch      resd 1
  .colormap   resd 1
  .mobjflags  resd 1
endstruc

struc visplane_t
  .height     resd 1
  .picnum     resd 1
  .lightlevel resd 1
  .minx       resd 1
  .maxx       resd 1
  .pad1       resb 1
  .top        resb SCREENWIDTH
  .pad2       resb 1
  .pad3       resb 1
  .bottom     resb SCREENWIDTH
  .pad4       resb 1
  .pad5       resb 3
endstruc

struc spritedef_t
  .numframes    resd 1
  .spriteframes resd 1
endstruc

struc spriteframe_t
  .rotate resd 1
  .lump   resd 8
  .flip   resb 8
endstruc
