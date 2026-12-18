#!/bin/sh
cd /tmp/bld && FL="-O0 -fwrapv -ffree-line-length-none -fno-range-check -fmax-errors=${2:-40}"
for f in ${1:-gen_tables m_fixed m_defs m_wad m_info m_sound p_sim}; do gfortran $FL -I ~/work/fortran-recipe/src -c ~/work/fortran-recipe/src/$f.f90 2>&1 | grep -B4 "Error" | grep -v "^ *|\|^--$\|^$" ; done
