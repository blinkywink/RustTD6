"""Run in Blender: blender --background robot.blend --python tools/blender_mod_model.py --
--out mods/my-mod/assets/robot --idle 1 60 --attack 61 90 --release 70 --texture atlas.png

Put exported meshes in a collection named RustTD6 (or all visible meshes are used).
Feet: world origin. Blender Z is up, -Y is forward. Add an Empty named Muzzle
at the hand/barrel. Animate using the normal Blender timeline, including rigs.
The evaluated deformation is baked; no custom code executes in the game.
"""
import argparse
from pathlib import Path
import sys
import bpy

sys.path.insert(0,str(Path(__file__).resolve().parent))
from mod_model import VERTICES,bake,check_png,too_large


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out',required=True,type=Path)
    parser.add_argument('--idle',nargs=2,type=int,default=[1,60])
    parser.add_argument('--attack',nargs=2,type=int,required=True)
    parser.add_argument('--release',type=int,required=True)
    parser.add_argument('--texture',type=Path)
    if '--' not in sys.argv:raise ValueError('Put -- before the options of this script: blender --background robot.blend --python tools/blender_mod_model.py -- --out ...')
    args=parser.parse_args(sys.argv[sys.argv.index('--')+1:])
    scene=bpy.context.scene
    fps=scene.render.fps/scene.render.fps_base
    if not 1<=fps<=120:raise ValueError(f'The scene runs at {fps:g} FPS; set it between 1 and 120')
    for name,(start,end) in [('--idle',args.idle),('--attack',args.attack)]:
        if end<start or end-start>=600:raise ValueError(f'{name} {start} {end}: give the first and the last frame, 1–600 frames in all')
    if not args.attack[0]<=args.release<=args.attack[1]:raise ValueError(f'Release must be inside the attack frame range: --release {args.release} is outside --attack {args.attack[0]} {args.attack[1]}')
    if args.texture:
        if not args.texture.is_file():raise ValueError(f'No such file: {args.texture}')
        check_png(args.texture)
    muzzle=bpy.data.objects.get('Muzzle')
    if not muzzle:raise ValueError('Add an Empty named Muzzle at the release point')
    collection=bpy.data.collections.get('RustTD6')
    objects=sorted((o for o in (collection.all_objects if collection else scene.objects) if o.type=='MESH' and not o.hide_render),key=lambda o:o.name)
    if not objects:raise ValueError('No mesh objects to export: '+('the RustTD6 collection holds none that is shown in renders' if collection else 'the scene has none that is shown in renders'))
    def xyz(p):return (float(p.x),float(p.z),float(-p.y))
    def evaluate(frame,rest=False):
        scene.frame_set(frame);graph=bpy.context.evaluated_depsgraph_get()
        positions=[];verts=[];indices=[]
        for obj in objects:
            evaluated=obj.evaluated_get(graph);mesh=evaluated.to_mesh()
            try:
                mesh.calc_loop_triangles()
                uv=mesh.uv_layers.active
                # A mirrored object (a negative scale) has its faces inside out: turn them back.
                mirrored=evaluated.matrix_world.determinant()<0
                for triangle in mesh.loop_triangles:
                    for loop in reversed(triangle.loops) if mirrored else triangle.loops:
                        vertex=mesh.loops[loop].vertex_index
                        point=xyz(evaluated.matrix_world@mesh.vertices[vertex].co)
                        positions.append(point)
                        if rest:
                            tex=tuple(uv.data[loop].uv) if uv else (0.,0.)
                            verts.append((*point,*tex));indices.append(len(indices))
            finally:evaluated.to_mesh_clear()
        return (verts,indices) if rest else positions
    vertices,indices=evaluate(args.idle[0],True)
    if len(vertices)>VERTICES:raise too_large('This scene',len(vertices),len(indices)//3)
    clips=[]
    for name,(start,end),loop in [('CustomIdle',args.idle,True),('CustomAttack',args.attack,False)]:
        clips.append((name,[evaluate(frame) for frame in range(start,end+1)],fps,loop))
    scene.frame_set(args.release)
    marker=muzzle.evaluated_get(bpy.context.evaluated_depsgraph_get()).matrix_world.translation
    bake(args.out,vertices,indices,clips,texture=args.texture,muzzle=xyz(marker),release=(args.release-args.attack[0])/fps)
    print('RustTD6 model exported:',args.out)


if __name__=='__main__':
    # One line saying what to fix, and a failed exit: Blender reports success after a script's traceback.
    try:main()
    except (ValueError,OSError) as error:
        print('blender_mod_model:',error,file=sys.stderr);sys.exit(1)
