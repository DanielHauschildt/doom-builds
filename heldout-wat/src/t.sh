#!/bin/bash
# run all 8 built-in demos headless and compare the line counts with spec ch13 §13.2
mkdir -p out; W=${IWADS:-/home/doombuild/spec/iwads}
i=0; want=(7117 7089 6042 3136 2664 5444 2743 4662)
for w in freedoom1 freedoom2; do for d in 1 2 3 4; do
  s=$(date +%s.%N); r=$(./doom-wat -iwad $W/$w.wad -playdemo DEMO$d -nodraw -statehash out/$w-$d.txt 2>&1)
  echo "$w DEMO$d: $(wc -l < out/$w-$d.txt) lines (want ${want[$i]}) $(echo "$(date +%s.%N)-$s"|bc | cut -c1-5)s $r"; i=$((i+1)); tail -1 out/$w-$d.txt
done; done
