#!/bin/sh
# Makes ~/rrbtd6-regress/data/<name> on the mini PC identical to the Mac's ~/rrbtd6-data/<name> (read-only there, never changed once
# made; the JSON files shrink about 10x with gzip, so only the differing files are sent, compressed): hardlink copy of the newest numbered folder here, then only the files whose md5 differ are sent (through this PC), checked
# at the end. Does nothing when the folder is there. Usage: sh tools/rec/minipc_data.sh <name>   (e.g. 102)
set -e; export LC_ALL=C
n=${1:?name of the data folder}
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
S="ssh -o BatchMode=yes umbrel@10.1.10.222"
# One copy per folder: the others wait for it (a lock whose process is dead is taken over), then find it there.
L=$HOME/.minipc_data_locks; mkdir -p $L
until mkdir $L/$n 2>/dev/null; do
  o=$(cat $L/$n/pid 2>/dev/null || true)
  if [ -n "$o" ] && ! kill -0 "$o" 2>/dev/null; then rm -rf $L/$n; continue; fi
  if [ -z "$o" ] && [ -n "$(find $L/$n -maxdepth 0 -mmin +2 2>/dev/null)" ]; then rm -rf $L/$n; continue; fi
  echo "data $n: another copy is running, waiting"; sleep 10
done
echo $$ > $L/$n/pid
trap 'rm -rf $L/$n' EXIT
$S "test -f ~/rrbtd6-regress/data/$n/.synced" && { echo "data $n: there"; exit 0; }
t=$(mktemp -d)
$M "cd ~/rrbtd6-data/$n && find -L . -type f ! -path './cache/*' ! -name '*.broken*' | sort | tr '\n' '\0' | xargs -0 md5 -r" > $t/mac
prev=$($S "cd ~/rrbtd6-regress/data && ls | grep -v '^$n\$' | grep -E '^[0-9]+[a-z]?\$' | sort -V | tail -1")
echo "data $n: copying from $prev, then the differing files"
$S "cd ~/rrbtd6-regress/data && rm -rf $n.part $n.part.* && cp -al $prev $n.part.$$; for l in \$(find $n.part.$$ -type l); do o=\$(echo \$l | sed s/^$n.part.$$/$prev/); r=\$(readlink -f \$o); if [ -d \$r ]; then rm \$l; cp -al \$r \$l; elif [ -f \$r ]; then rm \$l; cp -l \$r \$l; else rm \$l; fi; done; cd $n.part.$$ && find -L . -type f ! -path './cache/*' | sort | tr '\n' '\0' | xargs -0 md5sum" > $t/box
# differing or new files (mac side), files only on the box
norm() { sed 's/^\([0-9a-f]\{32\}\) \{1,2\}/\1\t/'; }
norm < $t/mac | sort -t "$(printf '\t')" -k2 > $t/m; norm < $t/box | sort -t "$(printf '\t')" -k2 > $t/b
join -t "$(printf '\t')" -1 2 -2 2 -a1 -o 0,1.1,2.1 $t/m $t/b | awk -F'\t' '$2!=$3{print $1}' > $t/send
join -t "$(printf '\t')" -1 2 -2 2 -v2 -o 0 $t/m $t/b > $t/del
echo "data $n: $(wc -l < $t/send) files to send, $(wc -l < $t/del) to remove"
if [ -s $t/send ]; then
  $M "cd ~/rrbtd6-data/$n && tar -chf - -T - | gzip -1" < $t/send | $S "cd ~/rrbtd6-regress/data/$n.part.$$ && gunzip | tar -xf -"
fi
if [ -s $t/del ]; then $S "cd ~/rrbtd6-regress/data/$n.part.$$ && tr '\n' '\0' | xargs -0 rm -f" < $t/del; fi
$S "cd ~/rrbtd6-regress/data/$n.part.$$ && find -L . -type f ! -path './cache/*' | sort | tr '\n' '\0' | xargs -0 md5sum" > $t/box2
norm < $t/box2 | sort -t "$(printf '\t')" -k2 > $t/b2
cmp -s $t/m $t/b2 || { echo "data $n: the copy differs from the Mac's, left as $n.part.$$"; diff $t/m $t/b2 | head -5; exit 1; }
$S "cd ~/rrbtd6-regress/data && touch $n.part.$$/.synced && rm -rf $n && mv $n.part.$$ $n"
echo "data $n: done"
