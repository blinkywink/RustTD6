"""The website's match numbers, from the Mac's latest result of every recording (run on the Mac):

    ssh <mac> python3 - < tools/rec/site_counts.py     writes /tmp/site_last.txt, site_matched.txt, site_list.txt

They become website/regression_last.txt, regression_matched.txt and recordings_list.txt (then count_progress.py).
Results: ~/catchup's pubsync builds, newest first; a recording without one counts as not matching. Recordings that lie
only at the top level (pending/_toplevel links to them) are put in a set named by their first word.
"""
import os,glob,re,collections,json
H=os.path.expanduser('~'); R=H+'/rrbtd6-regress/research/dumps/recordings'; P=R+'/pending'
SKIP=re.compile(r"_fx|fxp|rot3d|hand_lvl|menu_"); BAD=('ed9fb9422','1eeeb41d1','010df1d46')  # (their replays left passive abilities out)
COPIES=('retake','detail')  # second recordings of others
res={}
runs=sorted((d for d in glob.glob(H+'/catchup/*@*')),key=os.path.getmtime)
for d in runs:
    b=os.path.basename(d)
    for f in glob.glob(d+'/res.*'):
        for l in open(f,errors='replace'):
            p=l.rstrip('\n').split('|')
            if len(p)<2 or not p[1].split(): continue
            r=p[1].split()[0]
            if r not in('MATCH','DIFF') or (b.startswith(BAD) and r=='DIFF'): continue
            res[p[0]]=(r,b)
last=collections.OrderedDict(); matched=[]; names=[]; nores=collections.Counter(); by=collections.Counter()
for s in sorted(os.listdir(P)):
    if s.startswith('_') or s in COPIES or not os.path.isdir(P+'/'+s): continue
    fs=[f for f in sorted(os.listdir(P+'/'+s)) if f.endswith('.rec') or f.endswith('.rec.gz')]
    for f in fs:
        n=f[:-3] if f.endswith('.gz') else f
        names.append(f'pending/{s}/{n}')
        if SKIP.search(n): continue
        a=last.setdefault(s,[0,0]); a[1]+=1
        r=res.get(os.path.realpath(P+'/'+s+'/'+f))
        if r is None: nores[s]+=1; continue
        by[r[1]]+=1
        if r[0]=='MATCH': a[0]+=1; matched.append(f'{s} {n[:-4]}')
# (catchup.py replays pending/_toplevel too; until it has, the report of a compare.sh --brief _toplevel run.)
rep=H+'/catchup/toplevel_report.txt'; bad=set(); ran=os.path.exists(rep)
for l in open(rep,errors='replace') if ran else []:
    m=re.match(r'(?:DIFF|NO RESULT) +([^\s:]+)',l)
    if m: bad.add(m[1])
top=[f for f in sorted(os.listdir(P+'/_toplevel')) if f.endswith('.rec')]
for f in top:
    n=f[:-4]
    if SKIP.search(f): continue
    s=re.split(r'[_\d]',n)[0]; names.append(f'pending/{s}/{f}'); a=last.setdefault(s,[0,0]); a[1]+=1
    r=res.get(os.path.realpath(P+'/_toplevel/'+f)) or (('DIFF' if n in bad else 'MATCH','report') if ran else None)
    if r is None: nores['_toplevel/'+s]+=1
    elif r[0]=='MATCH': a[0]+=1; matched.append(f'{s} {n}')
open('/tmp/site_last.txt','w').write(''.join(f'== {s}: {a}/{b} match\n' for s,(a,b) in last.items()))
open('/tmp/site_matched.txt','w').write('\n'.join(matched)+'\n'); open('/tmp/site_list.txt','w').write('\n'.join(names)+'\n')
print('sets',len(last),'match',sum(a for a,b in last.values()),'of',sum(b for a,b in last.values()),'top-level',len(top),'no result',sum(nores.values()),dict(nores.most_common(12)))
print(by.most_common())
