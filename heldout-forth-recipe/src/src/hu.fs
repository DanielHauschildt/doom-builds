\ hu.fs -- message line, map title, view border, melt draws (spec 10 §0, §2; spec 09 §14)
defer HU_Drawer

create hu-font 63 cells allot
: HU_Init 63 0 do s" STCFN" i 33 + 0 <# # # # #> s+ patch-named hu-font i cells + ! loop ;
: font-height ( -- h ) hu-font @ 2 + pw@ ;
: char-patch ( c -- patch|0 ) upc dup 33 96 within if 33 - cells hu-font + @ else drop 0 then ;
: draw-text { x y a u -- }
  u 80 min to u
  u 0 ?do
    a i + c@ char-patch ?dup if
      dup pw@ x + 320 > if drop leave then
      dup pw@ >r x y rot V_DrawPatch x r> + to x
    else x 4 + to x x 320 >= if leave then then
  loop ;
: text-width { a u -- w }
  0 u 0 ?do a i + c@ char-patch ?dup if pw@ + else 4 + then loop ;

variable message-on variable message-counter variable message-nottobe variable message-dontfuck
variable show-messages 1 show-messages !
2variable message-text
create message-buf 256 allot
2variable map-title
: hu-message-set ( a u -- ) 255 min dup >r message-buf swap move message-buf r> message-text 2!str ;
: (HU_Start)
  false message-on ! false message-nottobe ! false message-dontfuck !
  0 0 message-text 2!str
  0 consoleplayer @ player# p.message !
  commercial? if gamemap @ 33 < if T:title-map01 gamemap @ + 1- txt else 0 0 then
  else gameepisode @ 5 < if T:title-e1m1 gameepisode @ 1- 9 * + gamemap @ + 1- txt
    else T:title-episode-5 txt then then
  map-title 2!str ;
' (HU_Start) is HU_Start
: (HU_Ticker)
  message-counter @ if message-counter 1-! message-counter @ 0= if
      false message-on ! false message-nottobe ! then then
  consoleplayer @ player# { p }
  show-messages @ message-dontfuck @ or if
    p p.message @ message-nottobe @ 0= message-dontfuck @ or and if
      p p.message @ p p.messagelen @ hu-message-set 0 p p.message !
      true message-on ! 140 message-counter ! message-dontfuck @ message-nottobe ! false message-dontfuck !
    then then ;
: (HU_Drawer)
  message-on @ if 0 0 message-text 2@str draw-text then
  automapactive @ if 0 167 font-height - map-title 2@str draw-text then ;
' (HU_Ticker) is HU_Ticker
' (HU_Drawer) is HU_Drawer

\ ---------- view border (spec 09 §14.1) ----------
create backscreen 64000 allot  backscreen 64000 erase
: R_FillBackScreen
  scaledviewwidth 320 = if exit then
  commercial? if s" GRNROCK" else s" FLOOR7_2" then W_GetNumForName lump-data { src }
  168 0 do 320 0 do src j 63 and 64 * + i 63 and + c@ backscreen j 320 * + i + c! loop loop
  backscreen to vbuf
  viewwindowx viewwindowy scaledviewwidth viewheight { l t w h }
  l w + l ?do i t 8 - s" BRDR_T" V_DrawPatchName 8 +loop
  l w + l ?do i t h + s" BRDR_B" V_DrawPatchName 8 +loop
  t h + t ?do l 8 - i s" BRDR_L" V_DrawPatchName 8 +loop
  t h + t ?do l w + i s" BRDR_R" V_DrawPatchName 8 +loop
  l 8 - t 8 - s" BRDR_TL" V_DrawPatchName
  l w + t 8 - s" BRDR_TR" V_DrawPatchName
  l 8 - t h + s" BRDR_BL" V_DrawPatchName
  l w + t h + s" BRDR_BR" V_DrawPatchName
  screen to vbuf ;
: R_VideoErase ( ofs count -- ) >r dup backscreen + swap screen + r> move ;
: R_DrawViewBorder
  scaledviewwidth 320 = if exit then
  168 viewheight - 2/ 320 * { top }
  0 top R_VideoErase
  168 viewheight - 2/ viewheight + 320 * 168 320 * over - R_VideoErase
  viewheight 0 ?do
    viewwindowy i + 320 * dup viewwindowx R_VideoErase
    viewwindowx + scaledviewwidth + viewwindowx R_VideoErase
  loop ;
: erase-textline ( y -- )
  automapactive @ 0= viewwindowx 0<> and if
    font-height 1+ over + swap ?do
      i 320 * { ofs }
      i viewwindowy < i viewwindowy viewheight + >= or if ofs 320 R_VideoErase
      else ofs viewwindowx R_VideoErase ofs viewwindowx + viewwidth + viewwindowx R_VideoErase then
    loop
  else drop then ;
: HU_Erase 0 erase-textline ;
