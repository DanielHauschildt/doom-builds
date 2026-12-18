#!/bin/sh
# debug build with runtime checks in /tmp/dbg
mkdir -p /tmp/dbg && cd /tmp/dbg && cp ~/work/fortran-recipe/src/*.f90 ~/work/fortran-recipe/src/*.inc ~/work/fortran-recipe/src/Makefile . && make FFLAGS="-O0 -g -fwrapv -ffree-line-length-none -fno-range-check -fcheck=bounds,pointer,do,mem -ffpe-trap=invalid,zero" 2>&1 | grep -i error
