\ hu.fs - HUD font, messages, map title (chapter 10.2)
63 cell-array hufont
: hu-load 63 0 do s" STCFN0" l$ i 33 + dup 10 / l+n 10 mod l+n lpatch hufont i th ! loop ;
: glyph ( c -- patch|0 ) upc dup [char] ! >= over [char] _ <= and if 33 - hufont swap th @ else drop 0 then ;
: fonth ( -- h ) hufont @ pt.height ;
: drawTextLine { a u x y -- x' }
  u 0 ?do a i + c@ glyph ?dup if { p }
      x p pt.width + 320 > if leave then
      x y 0 p DrawPatch x p pt.width + to x
    else x 4 + to x x 320 >= if leave then then loop x ;
true value showMessages 0 value message_on 0 value message_counter
0 value msg_force 0 value msg_sticky      \ message_dontfuckwithme / message_nottobefuckedwith
create msgline 256 allot 0 value msgliner
create titleid 16 allot
0 value chat_on create chatline 84 allot 0 value chatlen
: hu-start false to message_on false to msg_force false to msg_sticky false to chat_on ;
: show-line ( a u -- ) 80 min dup to msgliner msgline swap move true to message_on 140 to message_counter ;
: (HU_Ticker)
  message_counter if -1 +to message_counter message_counter 0= if false to message_on false to msg_sticky then then
  consoleplr { p }
  showMessages msg_force or if
    p pl.message @ 0<> msg_sticky 0= msg_force or and if
      p pl.message @ p pl.messagelen @ $$ show-line 0 p pl.message !
      msg_force to msg_sticky false to msg_force then then ;
' (HU_Ticker) is HU_Ticker
: maptitle ( -- a u ) \ title of the current map
  gamemode commercial = if s" HUSTR_" l$ gamemap 10 >= if gamemap 10 / l+n then gamemap 10 mod l+n
  else s" HUSTR_E" l$ gameepisode l+n [char] M l+c gamemap l+n then
  lname lnamelen find-str ?dup if dup str.val @ swap str.vlen @ else s" NEWLEVEL" then ;
: HU_Erase \ restore the border behind the text line; equivalent to the original's needsupdate logic
  automapactive 0= viewwindowx 0<> and if
    fonth 1+ chat_on if fonth 1+ + then 0 ?do
      i viewwindowy < i viewwindowy viewheight + >= or if i 320 * 320 VideoErase
      else i 320 * viewwindowx VideoErase i 320 * viewwindowx + scaledviewwidth + viewwindowx VideoErase then loop then ;
: HU_Drawer
  message_on if msgline msgliner 0 0 drawTextLine drop then
  automapactive if maptitle 0 167 fonth - drawTextLine drop then ;
:noname st-start hu-start ; is ST_HU_Start
