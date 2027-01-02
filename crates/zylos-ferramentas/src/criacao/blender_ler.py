# Vem antes do prólogo e do epílogo, que abrem arquivos 3D prontos.
import json
import os
import sys

import bpy

pedido = json.loads(sys.argv[sys.argv.index("--") + 1])


def extensao(caminho):
    return os.path.splitext(caminho)[1].lower()


def ler(caminho):
    """Põe na cena o que há num arquivo 3D; o .blend troca a cena inteira."""
    ext = extensao(caminho)
    if ext == ".blend":
        bpy.ops.wm.open_mainfile(filepath=caminho)
    elif ext == ".glb":
        bpy.ops.import_scene.gltf(filepath=caminho)
    elif ext == ".fbx":
        bpy.ops.import_scene.fbx(filepath=caminho)
    elif ext == ".obj":
        bpy.ops.wm.obj_import(filepath=caminho)
    elif bpy.app.version >= (4, 1):
        bpy.ops.wm.stl_import(filepath=caminho)
    else:
        bpy.ops.import_mesh.stl(filepath=caminho)


def cena_vazia():
    bpy.ops.wm.read_factory_settings(use_empty=True)
