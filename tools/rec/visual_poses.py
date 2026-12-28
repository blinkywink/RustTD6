# real animator clips vs our B lines, all scenes: poses.py <ours> [filter]
import sys,json,glob,os,re
O=sys.argv[1]; F=sys.argv[2] if len(sys.argv)>2 else ''
metas={}
for f in glob.glob('run2/local_extracted/models/*/tiers/*/meta.json')+glob.glob('run2/local_extracted/models/*/meta.json')+glob.glob('run2/local_extracted/models/extra/**/meta.json',recursive=True): metas.setdefault(os.path.basename(os.path.dirname(f)),f)
C={}
def clips(d):
    if d not in C:
        try: C[d]=[(a['name'],a['duration']) for a in json.load(open(metas[d]))['anims']]
        except Exception: C[d]=None
    return C[d]
res={}
for r,o in(('late','_late'),('vyo','_vyo')):
    for f in sorted(glob.glob(f'{r}/vb_*.fx')):
        n=os.path.basename(f)[3:-3]; g=f'{O}{o}/vb_{n}.fx'
        if F not in n or not os.path.exists(g): continue
        real={}; k=None
        for l in open(f):
            if l.startswith('VT'): k=int(l.split()[1])
            elif l[:3] in('VL ','VA ') and 'Engine/Objects' in l:
                w=l.split(' '); nm=w[1].replace('Engine/Objects/','').split('/')[0].replace('(Clone)','')
                try:
                    if l[1]=='L': real.setdefault((k,nm),{})[w[3]]=round(float(w[4])*60)
                    else: real.setdefault((k,nm),{})[w[8]]=round(float(w[4])%1*float(w[5])*60)
                except Exception: pass
        for l in open(g):
            if l.startswith('B '):
                w=l.split(); k=int(w[1])-39; R=real.get((k,w[3]))
                if not R: continue
                c=clips(w[3]); 
                if not c or int(w[4])>=len(c): continue
                a,dur=c[int(w[4])]; t=round(float(w[5])*60); t=t%max(1,round(dur*60)) if 'dle' in a else t
                m=next((x for x in R if x==a),None)
                res.setdefault((n,w[3]),[]).append((k,f'{a} {t}',f'{t-R[m]:+d}' if m else '/'.join(f'{x} {y}' for x,y in list(R.items())[:2])))
for (n,d),v in res.items():
    bad=[x for x in v if x[2]!='+0']
    print(n,d,f'{len(v)-len(bad)}/{len(v)} same',' | '.join(f'{k}: {a} -> {b}' for k,a,b in bad)[:230])
