#!/bin/bash
# rule_sweep.sh <build in ~/rrbtd6-train/bin> <list of .rec files> <out folder>: replays the list once per rule switch
# (RRBTD6_NO_*) and prints which switch makes a differing recording match, or differ in far fewer frames.
E=$HOME/rrbtd6-train/bin/$1; L=$2; O=$3; mkdir -p $O; cd ~/rrbtd6-train/renderer
export RRBTD6_REC_DATA=${RRBTD6_REC_DATA:-$HOME/rrbtd6-data/87} RUST_MIN_STACK=268435456 RRBTD6_REC_LIST=$L E O
one() { [ -s $O/$1 ] || { env ${1:+$1=1} nice -n 15 $E compare_recording --ignored --nocapture 2>&1 | awk '/REC /{sub(/^.*REC /,""); p=$0; next} p!="" && /^(MATCH|DIFF)/{print p "|" $0; p=""}' > $O/.$1.t; mv $O/.$1.t $O/$1; }; }
export -f one; one base; [ -s $O/base ] || { echo "no base result"; exit 1; }
strings -a $E | grep -oE "RRBTD6_NO_[A-Z0-9]+" | sort -u | xargs -P ${RRBTD6_JOBS:-5} -I{} bash -c 'one {}'
python3 - $O <<'P'
import sys,os,re
o=sys.argv[1]
def rd(f):
    d={}
    for l in open(os.path.join(o,f),errors='replace'):
        r,_,t=l.partition('|'); g=lambda k:int((re.search(k+r' differing (\d+)',t) or [0,0])[1])
        d[r]=(0,0) if t.startswith('MATCH') else (1,g('bloon frames')+g('position frames')+g('state frames'))
    return d
b=rd('base'); fix=[]; less=[]
for f in sorted(os.listdir(o)):
    if not f.startswith('RRBTD6_'): continue
    for r,v in rd(f).items():
        if r not in b or b[r][0]==0: continue
        n=r.split('/')[-1][:-4]
        if v[0]==0: fix.append((n,f))
        elif v[1]*3<b[r][1]: less.append((n,f,b[r][1],v[1]))
print(len(b),'recordings,',sum(1 for v in b.values() if v[0]),'differ;',len(set(n for n,_ in fix)),'match with one rule off')
for x in fix: print('MATCH',*x)
print(len(set(x[0] for x in less)),'more differ in under a third of the frames')
for x in sorted(less,key=lambda x:x[3]/x[2])[:60]: print('LESS',*x)
P
