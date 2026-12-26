"""Names for native addresses (a recording's XS stack lines): python -I tools/il2cpp/who.py 0x18115a56a [..]
The first run builds research/dumps/amap582.json (git-ignored)."""
import sys,os,bisect,json
R=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,R)
C=os.path.join(R,'..','..','research','dumps','amap582.json')
if not os.path.exists(C):
    import calls
    from codegen import PE64,find_module,method_pointers,game_dir
    from metadata_v39 import Metadata
    g=str(game_dir()); import glob
    pe=PE64(glob.glob(g+'/**/GameAssembly.dll',recursive=True)[0]); md=Metadata(glob.glob(g+'/**/global-metadata.dat',recursive=True)[0])
    m=calls.build_map(pe,md,C+'.x'); json.dump({str(k):v for k,v in m.items()},open(C,'w'))
m={int(k):v for k,v in json.load(open(C)).items()}; ks=sorted(m)
for a in sys.argv[1:]:
    v=int(a,16); v=v-0x180000000 if v>0x180000000 else v
    k=ks[bisect.bisect_right(ks,v)-1]; print(a,m[k].split('!')[-1].replace('Assets.Scripts.','')[-90:],'+%x'%(v-k))
