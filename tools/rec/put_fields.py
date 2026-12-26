"""A new data folder: <base> with some fields of a rebuilt game.json put into every game*.json / mk file by path.
  python3 tools/rec/put_fields.py <base folder> <new folder> <rebuilt game.json> <field,field,...>
Prints (put, bad) per file: bad must be 0. Every other file is a link to the base's.
"""
import json,os,shutil,sys
if len(sys.argv)!=5: sys.exit(__doc__)
B,O,SRC=(os.path.abspath(os.path.expanduser(x)) for x in sys.argv[1:4]); KEYS=tuple(sys.argv[4].split(",")); out=[]
if os.path.exists(O): sys.exit(O+" is there already: a data folder never changes once made")
a=json.load(open(SRC))
def walk(o,p):
    if isinstance(o,dict):
        for k in KEYS:
            if k in o: out.append((k,o[k],p,o.get("pid"),o.get("name")))
        for k,v in o.items(): walk(v,p+(k,))
    elif isinstance(o,list):
        for i,v in enumerate(o): walk(v,p+(i,))
walk(a,())
on=[x for x in out if x[1]]
def apply(f,g):
    d=json.load(open(f)); n=bad=0
    for k,v,p,pid,name in on:
        o=d
        try:
            for x in p: o=o[x]
        except (KeyError,IndexError,TypeError): bad+=1; continue
        if o.get("pid")!=pid or o.get("name")!=name: bad+=1; continue
        o[k]=v; n+=1
    json.dump(d,open(g,"w"),separators=(",",":"),ensure_ascii=False); return n,bad
os.makedirs(O+"/game/mk")
for f in os.listdir(B):
    if f in("README","game"): continue
    s=B+"/"+f; os.symlink(os.readlink(s) if os.path.islink(s) else s,O+"/"+f)
for f in os.listdir(B+"/game"):
    s=B+"/game/"+f
    if f in("game.json","game_mk.json","game_mk_all.json"): print(f,apply(s,O+"/game/"+f))
    elif f!="mk": os.symlink(os.readlink(s) if os.path.islink(s) else s,O+"/game/"+f)
from collections import Counter
c=Counter()
for f in sorted(os.listdir(B+"/game/mk")):
    if f.endswith(".json"): c[apply(B+"/game/mk/"+f,O+"/game/mk/"+f)]+=1
    else: shutil.copy(B+"/game/mk/"+f,O+"/game/mk/"+f); print("copied",f)
print(c)
open(O+"/README","w").write(os.path.basename(B)+" + "+", ".join(KEYS)+" from "+SRC+"\n")
