#!/bin/sh
# print the command/state fields of a trace, one line per change: gametic cmd state wanted-facing mouse-aims
awk '{c="";for(i=2;i<=NF;i++) if($i ~ /^c-?[0-9]+,/ || $i ~ /^wf=/ || $i~/^ma=/) c=c" "$i; if(c!=last){print $1 c; last=c}}' "$1"
