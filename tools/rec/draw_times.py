# draw_times.py <clone log with RRBTD6_RNG_LOG=1> <recording> <n>: the first n synced draws made at another time than in the game.
import sys
C=[];
for l in open(sys.argv[1],errors='replace'):
    a=l.split()
    if l.startswith('RNG ') : C.append((float(a[2]),int(a[1]),' '.join(a[3:5])))
R=[];rt=0
for l in open(sys.argv[2],errors='replace'):
    a=l.split()
    if not a: continue
    if a[0]=='F': rt=int(a[2])
    elif a[0]=='R': R.append((float(a[2]) if a[1]=='d' else None,rt,' '.join(a[1:5])))
idx={}
for i,c in enumerate(C): idx.setdefault(c[0],i)
n=0;last=None;bad=0
for j,r in enumerate(R):
    if r[0] is None or r[0] not in idx: continue
    i=idx[r[0]]; d=C[i][1]-r[1]
    if d!=1:
        print('game',r[1:],'ours',C[i][1:],'prev ours',C[i-1][1:]); bad+=1
        if bad>=int(sys.argv[3]) : break
print(len(C),len(R))
