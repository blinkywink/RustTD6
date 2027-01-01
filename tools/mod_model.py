"""Bake author-owned OBJ meshes into RustTD6's native model/animation format.

python tools/mod_model.py template mods/throwbot
python tools/mod_model.py import robot.obj --out mods/my-mod/assets/robot --texture robot.png
OBJ uses game coordinates: Y up, +Z forward, feet at the origin. Apply transforms
when exporting from Blender. Optional --attack frame*.obj bakes a throw sequence.
No Python, OBJ parsing or rig evaluation runs during gameplay.
"""
import argparse
import json
import math
from pathlib import Path
import re
import shutil
import struct
import sys
import zlib


FLOAT = 3.4028234e38  # The largest 32-bit float: the game's files hold no larger number.
VERTICES = 60000


def coordinate(word):
    value = float(word)
    if not -FLOAT <= value <= FLOAT:
        raise ValueError(f"{word[:40]} is not a size the game can hold; check the export's scale (a tower is about 14 units tall)")
    return value


def too_large(path, corners, triangles):
    return ValueError(f'{path}: the model has {corners:,} split vertices and {triangles:,} triangles; the limit is 60,000 of each. '
                      'Lower its poly count (Decimate in Blender) and export it again')


def obj(path):
    """(vertices, triangles) of an OBJ file. A mistake in the file raises ValueError naming the file
    and the line, since the author fixes it there."""
    positions, uv, vertices, triangles, corners, faces = [], [], [], [], 0, 0
    data = Path(path).read_bytes()
    if b'\0' in data[:4096]:
        raise ValueError(f'{path}: this is not a text OBJ file (another model format, or text saved as UTF-16). Export the mesh as a Wavefront OBJ')
    # (errors="replace": exporters write object names and comments in the system's code page.)
    for number, line in enumerate(data.decode("utf-8", errors="replace").splitlines(), 1):
        words = line.split()
        if not words or words[0].startswith('#'):
            continue
        try:
            if words[-1] == '\\':
                raise ValueError('the line goes on after a backslash, which is not read; put it all on one line')
            if words[0] == 'v':
                if len(words) < 4:
                    raise ValueError('a vertex needs three numbers (v x y z)')
                positions.append(tuple(map(coordinate, words[1:4])))
            elif words[0] == 'vt':
                if len(words) < 3:
                    raise ValueError('a texture coordinate needs two numbers (vt u v)')
                uv.append(tuple(map(coordinate, words[1:3])))
            elif words[0] == 'f':
                if len(words) < 4:
                    raise ValueError('a face needs at least three corners')
                corners += len(words) - 1; faces += len(words) - 3
                if corners > VERTICES:  # Counted to the end for the message, not kept.
                    continue
                face = []
                for word in words[1:]:
                    fields = word.split('/')
                    def index(value, size, what):
                        if not re.fullmatch(r'[+-]?[0-9]{1,18}', value):
                            raise ValueError(f'{value[:40]!r} is not the number of a {what}; a corner is v, v/vt, v//vn or v/vt/vn')
                        i = int(value)
                        if i == 0 or not -size <= i <= size:
                            raise ValueError(f'{what} {i} is out of bounds (the file has {size} so far)')
                        return i - 1 if i > 0 else size + i
                    xyz = positions[index(fields[0], len(positions), 'vertex')]
                    tex = uv[index(fields[1], len(uv), 'texture coordinate')] if len(fields) > 1 and fields[1] else (0., 0.)
                    face.append(len(vertices)); vertices.append((*xyz, *tex))
                for i in range(1, len(face) - 1):
                    triangles.extend((face[0], face[i], face[i+1]))
        except ValueError as error:
            raise ValueError(f'{path}, line {number}: {str(error)[:200]}') from None
    if corners > VERTICES:
        raise too_large(path, corners, faces)
    if not vertices:
        raise ValueError(f'{path}: no faces found. Export the mesh as a Wavefront OBJ with its faces (f lines)')
    return vertices, triangles


def check_png(path):
    """Raises ValueError when the game couldn't open the picture: it would draw the model without it."""
    data = Path(path).read_bytes()
    def bad(why):
        return ValueError(f'{path}: {why}. Save the picture as a PNG again')
    if not data.startswith(b'\x89PNG\r\n\x1a\n'):
        raise bad('the file is empty' if not data else 'this is not a PNG, though its name ends in .png' + (' (it is a JPEG)' if data.startswith(b'\xff\xd8') else ''))
    at, picture, header, ended = 8, [], None, False
    while at < len(data) and not ended:
        size, kind = struct.unpack('>I4s', data[at:at + 8].ljust(8, b'\0'))
        body = data[at + 8:at + 8 + size]
        if len(data) < at + size + 12:
            raise bad('the PNG is cut off')
        if zlib.crc32(kind + body) != struct.unpack('>I', data[at + 8 + size:at + 12 + size])[0]:
            raise bad('the PNG is damaged')
        if header is None:
            if kind != b'IHDR' or size != 13:
                raise bad('the PNG is damaged')
            header = struct.unpack('>2I5B', body)
        elif kind == b'IDAT':
            picture.append(body)
        ended = kind == b'IEND'
        at += size + 12
    if not ended or not picture:
        raise bad('the PNG is cut off')
    width, height, depth, color, _, _, interlaced = header
    if not 0 < width <= 65535 or not 0 < height <= 65535 or width * height > 128 * 1024 * 1024:
        raise ValueError(f'{path}: the picture is {width:,} x {height:,} pixels, more than the game opens; 1024 x 1024 is plenty for a model')
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(color)
    if channels is None:
        raise bad('the PNG is damaged')
    want, have, unpack = height * (1 + (width * channels * depth + 7) // 8), 0, zlib.decompressobj()
    try:
        for body in picture:
            while body and have <= want:
                have += len(unpack.decompress(body, 1 << 20))
                body = unpack.unconsumed_tail
    except zlib.error:
        raise bad('the PNG is damaged') from None
    if have < want and not interlaced:
        raise bad('the PNG is cut off')


def solid_png(path, rgb=(255,255,255)):
    def chunk(tag, body):
        return struct.pack('>I',len(body))+tag+body+struct.pack('>I',zlib.crc32(tag+body)&0xffffffff)
    Path(path).write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',1,1,8,2,0,0,0))+
                          chunk(b'IDAT',zlib.compress(b'\0'+bytes(rgb)))+chunk(b'IEND',b''))


def palette_png(path, colors=None):
    colors=colors or [(27,83,135),(65,180,230),(98,213,237),(98,115,134),(15,30,50),(255,202,55),(221,241,255),(240,95,65)]
    def chunk(tag,body):return struct.pack('>I',len(body))+tag+body+struct.pack('>I',zlib.crc32(tag+body)&0xffffffff)
    Path(path).write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',len(colors),1,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(b'\0'+bytes(c for rgb in colors for c in rgb)))+chunk(b'IEND',b''))


def bake(out, vertices, indices, clips, *, texture=None, muzzle=(0,8,5), release=.15):
    out = Path(out)
    if not math.isfinite(release) or release < 0 or release > 5:
        raise ValueError(f'The release time is {release:g}; use the seconds into the attack, from zero to five')
    if len(muzzle) != 3 or not all(-FLOAT <= x <= FLOAT for x in muzzle):
        raise ValueError('The muzzle is three numbers in game units: right, up and forward, such as 0 8 5')
    if len(vertices)>VERTICES:raise too_large(out,len(vertices),len(indices)//3)
    if not vertices or not indices or any(i<0 or i>=len(vertices) for i in indices):
        raise ValueError('Invalid model topology: the model has no triangles, or one that names a vertex it does not have')
    frames, anims = [], []
    for name, poses, fps, loop in clips:
        if not poses or len(poses)>600 or not 1 <= fps <= 120:
            raise ValueError(f'Clips need 1–600 frames at 1–120 FPS; {name} has {len(poses):,} at {fps:g}')
        for number, pose in enumerate(poses, 1):
            if len(pose)!=len(vertices):
                raise ValueError(f'Every animation frame must have identical topology: frame {number} of {name} has {len(pose):,} split vertices, '
                                 f'the model {len(vertices):,}. Remove modifiers that add or take away faces over time')
        duration=(len(poses) if loop else max(1,len(poses)-1))/fps
        anims.append(dict(name=name,frames=len(poses),fps=fps,loop=loop,offset=len(frames),duration=duration))
        frames.extend(poses)
    if len(frames)*len(vertices)*24>128*1024*1024:
        raise ValueError(f'Baked animation exceeds 128 MiB: {len(frames):,} frames of {len(vertices):,} split vertices are '
                         f'{len(frames)*len(vertices)*24/1024/1024:,.0f} MiB. Reduce vertices, frames or FPS')
    if not all(-FLOAT <= v <= FLOAT for rows in (vertices,*frames) for row in rows for v in row):
        raise ValueError('The model or its animation contains non-finite coordinates (nan, inf or beyond 3.4e38)')
    if texture:
        if Path(texture).suffix.lower() != '.png':raise ValueError(f'{texture}: use a PNG texture')
        check_png(texture)
    for folder in (out,*out.parents):
        if folder.exists() and not folder.is_dir():raise ValueError(f'{folder} is a file; the model needs a folder there')
    out.mkdir(parents=True,exist_ok=True)
    if texture:
        if Path(texture).resolve()!=(out/'texture.png').resolve():shutil.copyfile(texture,out/'texture.png')
    else:solid_png(out/'texture.png')
    (out/'verts.bin').write_bytes(b''.join(struct.pack('<5f',*v) for v in vertices))
    (out/'idx.bin').write_bytes(struct.pack('<'+'I'*len(indices),*indices))
    with (out/'anim.bin').open('wb') as stream:
        for frame in frames:
            # Compute actual face normals for native silhouettes.
            normals=[[0.,0.,0.] for _ in vertices]
            for a,b,c in zip(indices[::3],indices[1::3],indices[2::3]):
                u=[frame[b][i]-frame[a][i] for i in range(3)];v=[frame[c][i]-frame[a][i] for i in range(3)]
                n=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0])
                for k in (a,b,c):
                    for i in range(3):normals[k][i]+=n[i]
            for xyz,n in zip(frame,normals):
                length=math.sqrt(sum(v*v for v in n)) or 1
                stream.write(struct.pack('<6f',*xyz,*(v/length for v in n)))
    part=dict(name='CustomModel',voff=0,vcount=len(vertices),ioff=0,icount=len(indices),texture='texture.png',tint=[[1,1,1,1]],outline=.25)
    meta=dict(vertex_count=len(vertices),parts=[part],anims=anims,mod_socket=dict(muzzle=list(muzzle),release=release))
    (out/'meta.json').write_text(json.dumps(meta,indent=2),encoding='utf-8')


def template(out, *, overwrite=False):
    """An original animated training robot; no game assets are bundled."""
    out=Path(out)
    identifier=out.resolve().name
    if not re.fullmatch(r'[a-z0-9][a-z0-9_-]{0,63}',identifier):raise ValueError(f'{identifier!r}: use a lowercase mod folder name with letters, digits, underscores or hyphens')
    if (out/"mod.py").exists() and not overwrite:raise ValueError("Template already exists; use --force only to replace it")
    vertices=[];indices=[];arm=[]
    def box(center,size,moving=False,color=0):
        start=len(vertices)
        for x,y,z in [(-1,-1,-1),(1,-1,-1),(1,1,-1),(-1,1,-1),(-1,-1,1),(1,-1,1),(1,1,1),(-1,1,1)]:
            vertices.append((center[0]+x*size[0]/2,center[1]+y*size[1]/2,center[2]+z*size[2]/2,(color+.5)/8,.5))
        for face in [(0,3,2,1),(4,5,6,7),(0,1,5,4),(3,7,6,2),(0,4,7,3),(1,2,6,5)]:
            for i in (face[0],face[1],face[2],face[0],face[2],face[3]):indices.append(start+i)
        if moving:arm.extend(range(start,len(vertices)))
    box((0,5,0),(6,8,5),color=0);box((0,11,0),(7,5,6),color=1);box((4,8,3),(2,2,7),True,color=2)
    box((-2,1,0),(2,2,4),color=3);box((2,1,0),(2,2,4),color=3)
    box((0,11,3.1),(5,3,.3),color=4)
    box((-1.3,11.2,3.35),(.9,.9,.3),color=5);box((1.3,11.2,3.35),(.9,.9,.3),color=5)
    box((0,5,2.6),(2,2,.3),color=6)
    rest=[v[:3] for v in vertices];throw=[]
    for frame in range(31):
        pose=list(rest);t=frame/60
        angle=math.sin(math.pi*min(t/.15,1))*.9 if t<=.15 else -.45*math.sin(math.pi*(t-.15)/.35)
        for i in arm:
            x,y,z=rest[i];y-=8;z-=.5
            pose[i]=(x,8+y*math.cos(angle)-z*math.sin(angle),.5+y*math.sin(angle)+z*math.cos(angle))
        throw.append(pose)
    bake(out/'assets/robot',vertices,indices,[('RobotIdle',[rest],60,True),('RobotAttack',throw,60,False)],muzzle=(4,8,6),release=.15)
    palette_png(out/'assets/robot/texture.png')
    shutil.copytree(out/'assets/robot',out/'assets/robot-upgraded',dirs_exist_ok=True)
    palette_png(out/'assets/robot-upgraded/texture.png',[(160,55,30),(240,135,60),(255,185,85),(98,115,134),(15,30,50),(255,230,90),(221,241,255),(240,95,65)])
    bolt=[(-.5,-.5,-2,0,0),(.5,-.5,-2,1,0),(.5,.5,-2,1,1),(-.5,.5,-2,0,1),(0,0,2,0,0)]
    triangles=[0,1,4,1,2,4,2,3,4,3,0,4,0,3,2,0,2,1]
    bake(out/'assets/bolt',bolt,triangles,[('BoltIdle',[[v[:3] for v in bolt]],60,True)])
    solid_png(out/'assets/bolt/texture.png',(255,195,55))
    script='''# Build: python tools/modsdk.py build mods/throwbot/mod.py
mod = Mod("throwbot", "Throwbot", description="An original animated model with a timed throw.")
tower = mod.tower("robot", base="DartMonkey", cost=250)
tower.model("robot")  # Reads the exported muzzle and release timing automatically.
tower.projectile(display=mod.model("bolt"), damage=2, pierce=3)
tower.upgrade(0, 1, cost=150, stats={"range":40}, weapon={"rate":0.5},
              projectile=mod.projectile("upgraded-bolt", display=mod.model("bolt"), damage=5, pierce=5),
              model="robot-upgraded")
'''
    script=script.replace('mods/throwbot/',f'mods/{identifier}/').replace('Mod("throwbot",',f'Mod("{identifier}",')
    (out/'mod.py').write_text(script,encoding='utf-8')


def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__,formatter_class=argparse.RawDescriptionHelpFormatter)
    sub=parser.add_subparsers(dest='command',required=True)
    t=sub.add_parser('template');t.add_argument('out',type=Path);t.add_argument('--force',action='store_true')
    i=sub.add_parser('import');i.add_argument('obj',type=Path);i.add_argument('--out',required=True,type=Path)
    i.add_argument('--texture',type=Path);i.add_argument('--attack',nargs='+',type=Path)
    i.add_argument('--fps',type=float,default=60);i.add_argument('--muzzle',nargs=3,type=float,default=[0,8,5]);i.add_argument('--release',type=float,default=.15)
    args=parser.parse_args(argv)
    # A console in another code page prints a path it can't show as \\x.. instead of raising.
    for stream in (sys.stdout,sys.stderr):
        if hasattr(stream,'reconfigure'):stream.reconfigure(errors='backslashreplace')
    # A mistake in the author's files is one line saying what to fix, not a Python traceback.
    try:run(args)
    except (ValueError,OSError) as error:
        missing=isinstance(error,FileNotFoundError) and error.filename
        reason=f'{error.filename}: {error.strerror}' if isinstance(error,OSError) and error.filename else error
        print(f"mod_model: {'no such file: '+str(missing) if missing else reason}",file=sys.stderr)
        return 1
    return 0


def run(args):
    if args.command=='template':template(args.out,overwrite=args.force);return
    for path in [args.obj,*(args.attack or []),*([args.texture] if args.texture else [])]:
        if not path.is_file():raise FileNotFoundError(2,'No such file',str(path))
    if args.texture and args.texture.suffix.lower()!='.png':raise ValueError(f'{args.texture}: use a PNG texture')
    vertices,indices=obj(args.obj);clips=[('CustomIdle',[[v[:3] for v in vertices]],args.fps,True)]
    if args.attack:
        poses=[]
        for path in args.attack:
            frame,triangles=obj(path)
            if triangles!=indices or len(frame)!=len(vertices):raise ValueError(f'{path}: attack OBJ files must use the same topology and face order as {args.obj}')
            poses.append([v[:3] for v in frame])
        clips.append(('CustomAttack',poses,args.fps,False))
    bake(args.out,vertices,indices,clips,texture=args.texture,muzzle=args.muzzle,release=args.release)
    # An OBJ only names its pictures, and an export can leave their coordinates out: say so, since the model just looks wrong.
    if not args.texture:
        if re.search(rb'(?m)^\s*(mtllib|usemtl)\s',args.obj.read_bytes()):print('The model is plain white: the materials of an OBJ are not read. Add --texture picture.png')
    elif all(v[3:]==(0.,0.) for v in vertices):print(f'{args.obj} has no texture coordinates (vt), so one pixel of the texture colors the whole model. Export it with UVs')


if __name__=='__main__':sys.exit(main())
