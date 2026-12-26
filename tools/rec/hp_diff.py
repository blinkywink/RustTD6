# hp.py <rec.txt> <our output with RRBTD6_REC_AT> : bloons whose health differs (matched by kind and distance), first ones
import sys,re
G={};n=None
for l in open(sys.argv[1],errors='replace'):
    if l.startswith('F '): n=int(l.split()[2])
    elif l.startswith('B ') and n is not None:
        p=l.split(); G.setdefault(n,[]).append((p[2],float(p[3]),int(float(p[6])),p[1]))
seen=set();out=0
for l in open(sys.argv[2],errors='replace'):
    m=re.match(r'\s*rt (\d+) clone bloons (.*)',l)
    if not m: continue
    n=int(m[1]); O={}
    for i,k,d,h in re.findall(r'\((\d+), "(\w+)", ([\d.]+), (-?\d+)',m[2]): O.setdefault((k,round(float(d),3)),[]).append((int(h),i))
    g={}
    for k,d,h,i in G.get(n,[]): g.setdefault((k,round(d,3)),[]).append((h,i))
    for q in g:
        a=sorted(g[q]); b=sorted(O.get(q,[]))
        if len(a)==len(b)==1 and a[0][0]!=b[0][0] and a[0][1] not in seen:
            seen.add(a[0][1]); print('rt',n,q,'game',a[0],'ours',b[0]); out+=1
            if out>=int(sys.argv[3] if len(sys.argv)>3 else 6): sys.exit()
