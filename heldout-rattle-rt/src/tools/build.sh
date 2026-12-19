#!/bin/bash
# Fast build without proofs (for development). Usage: tools/build.sh APP [cc options]
#   APP is a binary crate in src/APP (headless, sdl, or a test program). RATTLE_O3=1 for an optimized build.
# Compiles the standard library once, then this project's crates in dependency order,
# and links build/APP. Proved builds use Bazel instead (see REPORT.md).
set -euo pipefail
cd "$(dirname "$0")/.."
R=${RATTLE:-/opt/rattle/bin/rattle}; L=${RATTLE_LIB:-/opt/rattle/rattle/library}
APP=$1; shift
O=build/steps${RATTLE_O3:+-o3}; OPT=(); [ "${RATTLE_O3:-}" = 1 ] && OPT=(-O3)
LC=core,os,access,heap,global,alloc,std
STD="core os access heap global alloc std"
declare -A ROOTS=([core]=$L/core/src/lib.rt [os]=$L/os/src/lib.rt [access]=$L/access/src/lib.rt [heap]=$L/heap/src/lib.rt [global]=$L/global/src/lib.rt [alloc]=$L/alloc/src/lib.rt [std]=$L/std/src/lib.rt)
declare -A DEPS=([core]="" [os]="core" [access]="core os" [heap]="core access os" [global]="core" [alloc]="core global" [std]="core access alloc global heap os")
# Project crates: name, root, deps (in order).
OWN="fixed info sound game render ui engine"
ROOTS[fixed]=src/fixed/src/lib.rt;   DEPS[fixed]="$STD"
ROOTS[info]=src/info/src/lib.rt;     DEPS[info]="$STD"
ROOTS[sound]=src/sound/src/lib.rt;   DEPS[sound]="$STD fixed info"
ROOTS[game]=src/game/src/lib.rt;     DEPS[game]="$STD fixed info sound"
ROOTS[render]=src/render/src/lib.rt; DEPS[render]="$STD fixed info sound game"
ROOTS[ui]=src/ui/src/lib.rt;         DEPS[ui]="$STD fixed info sound game"
ROOTS[engine]=src/engine/src/lib.rt; DEPS[engine]="$STD fixed info sound game render ui"
ROOTS[headless]=src/headless/src/main.rt; DEPS[headless]="$STD fixed info sound game render ui engine"
ROOTS[sdl]=src/sdl/src/main.rt;      DEPS[sdl]="$STD fixed info sound game render ui engine"
# Any other APP: src/APP/src/main.rt, depending on all project crates (e.g. a test program).
if [ -z "${ROOTS[$APP]:-}" ]; then ROOTS[$APP]=src/$APP/src/main.rt; DEPS[$APP]="$STD $OWN"; fi
# Any other APP: src/APP/src/main.rt, using all crates (for test programs).
if [ -z "${ROOTS[$APP]:-}" ]; then ROOTS[$APP]=src/$APP/src/main.rt; DEPS[$APP]="$STD $OWN"; fi
# Only build crates that exist and that APP needs.
NEED=""
for c in $OWN; do [[ " ${DEPS[$APP]} " == *" $c "* ]] && [ -e "${ROOTS[$c]}" ] && NEED="$NEED $c"; done
ALL="$STD$NEED $APP"
mkdir -p $O
stamp() { find "$(dirname "$(dirname "${ROOTS[$1]}")")/src" -name '*.rt' -newer "$O/$1.object" 2>/dev/null | head -1; }
rebuilt=""
for c in $ALL; do
  w=(); ex=(); dirty=""
  for d in ${DEPS[$c]}; do
    [[ " $ALL " == *" $d "* ]] || continue
    w+=(--interface $O/$d.interface --codegen-interface $O/$d.codegen-interface); ex+=($O/$d.rtg)
    [[ " $rebuilt " == *" $d "* ]] && dirty=1
    [ -e $O/$c.object ] && [ $O/$d.object -nt $O/$c.object ] && dirty=1
  done
  if [ ! -e $O/$c.object ] || [ -n "$dirty" ] || { [[ " $STD " != *" $c "* ]] && [ -n "$(stamp $c)" ]; }; then
    echo "== $c" >&2
    for k in interface codegen-interface; do $R $k --crate-name $c --library-crates $LC --output $O/$c.$k "${w[@]}" ${ROOTS[$c]}; done
    $R bodies --crate-name $c --library-crates $LC --output $O/$c.bodies --export-output $O/$c.rtg "${w[@]}" ${ROOTS[$c]}
    $R object --crate-name $c --library-crates $LC "${OPT[@]}" --output $O/$c.object "${w[@]}" $O/$c.bodies "${ex[@]}"
    rebuilt="$rebuilt $c"
  fi
done
OBJ=(); for c in $ALL; do OBJ+=($O/$c.object); done
$R imports --crate-name $APP --library-crates $LC --output $O/imports.o "${OBJ[@]}"
cc $O/imports.o -o $O/image "$@"
$R link --unproved --crate-name $APP --library-crates $LC --output build/$APP --image $O/image "${OBJ[@]}"
echo "built build/$APP" >&2
