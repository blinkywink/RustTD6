# First differing random draw, game against ours: rng_first_diff.py <rec> <RRBTD6_RNG_LOG=1 output> <from> <to>
import sys
A,B=int(sys.argv[3]),int(sys.argv[4])
g={};f=0
for l in open(sys.argv[1],errors='ignore'):
    s=l.split()
    if not s: continue
    if s[0]=='F': f=int(s[2])
    if f>B: break
    if s[0]=='R' and f>=A: g.setdefault(f,[]).append(s[1:])
o={}
for l in open(sys.argv[2],errors='ignore'):
    s=l.split()
    try: r=int(s[1])-1
    except: continue
    if len(s)<3 or '.' not in s[2]: continue
    if A<=r<=B: o.setdefault(r,[]).append(s[2:])
def same(x,y):
    v=float(y[0])
    if x[0]=='d': return abs(float(x[1])-v)<1e-9
    if x[0]=='m': return abs(int(v*int(x[1]))-int(x[2]))<=1
    if x[0]=='r':
        i,n,j=int(x[1]),int(x[2]),int(x[3]); return abs(int(v*(n-i))+i-j)<=1 or abs(int(v*n)-j)<=1
    return True
for f in range(A,B+1):
    a=g.get(f,[]);b=o.get(f,[])
    k=next((i for i,(x,y) in enumerate(zip(a,b)) if not same(x,y)),None)
    if k is None and len(a)!=len(b): k=min(len(a),len(b))
    if k is not None:
        print(f,'game',len(a),'ours',len(b),'first at',k)
        for x in b[max(0,k-3):k+12]: print('   ours',' '.join(x)[:80])
        print('   game',a[max(0,k-3):k+12]); break
else: print('no difference')
