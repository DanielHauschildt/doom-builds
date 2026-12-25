#!/bin/sh
# page-play.sh <shot prefix>: plays MAP01 in the page with keys and mouse, saves, moves on, loads, and prints positions
P=${1:-/tmp/play}
POS="paint.read(L.PL+2,1).then(m=>paint.read(m[0]+3,2)).then(v=>JSON.stringify({x:v[0]>>16,y:v[1]>>16,clock:paint.g[L.G_GAMECLOCK],view:paint.g[L.G_VIEW],menu:paint.g[L.G_MENU],saved:paint.g[L.G_SAVEREQ]}))"
exec "$(dirname "$0")/page.sh" "?warp=1&skill=3&canvas=2d&nolock" "until window.paint&&paint.frames>20;; js $POS;;
 down ArrowUp ArrowUp;; wait 2;; down ControlLeft Control;; wait 1.5;; up ControlLeft Control;; up ArrowUp ArrowUp;; js $POS;; shot $P-1.png;;
 key F2 F2 100;; wait 1;; key Enter Enter 100;; wait 1;; key KeyT t 80;; key KeyE e 80;; key KeyS s 80;; key KeyT t 80;; wait 0.5;; key Enter Enter 100;; wait 2;; js $POS;; shot $P-2.png;;
 key Backspace Backspace 100;; key Backspace Backspace 100;; wait 1;; mouse 120 -60;; press 0 1500;; down KeyW w;; wait 1.5;; up KeyW w;; down KeyC c;; down KeyD d;; wait 2;; shot $P-3.png;; up KeyD d;; up KeyC c;; js $POS;;
 key Tab Tab 100;; wait 2;; shot $P-4.png;; key Tab Tab 100;;
 key F3 F3 100;; wait 1;; shot $P-5.png;; key Enter Enter 100;; wait 3;; js $POS;; shot $P-6.png;; key Escape Escape 100;; wait 1;; shot $P-7.png;; js paint.errors.join()"
