# Roda depois do roteiro do bot: exporta o modelo e fotografa a cena.
import json
import math
import os
import sys

import bpy
from mathutils import Vector

pedido = json.loads(sys.argv[sys.argv.index("--") + 1])
cena = bpy.context.scene
bpy.context.view_layer.update()
objetos = [o for o in cena.objects if o.type in {"MESH", "CURVE", "FONT", "SURFACE", "META"}]
if not objetos:
    sys.exit("a cena está vazia: o roteiro não criou nenhum objeto")

modelo = pedido["modelo"]
if modelo:
    ext = os.path.splitext(modelo)[1].lower()
    if ext == ".glb":
        bpy.ops.export_scene.gltf(filepath=modelo, export_format="GLB")
    elif ext == ".fbx":
        bpy.ops.export_scene.fbx(filepath=modelo)
    elif ext == ".obj":
        bpy.ops.wm.obj_export(filepath=modelo)
    elif ext == ".blend":
        bpy.ops.wm.save_as_mainfile(filepath=modelo, copy=True)
    elif bpy.app.version >= (4, 1):
        bpy.ops.wm.stl_export(filepath=modelo)
    else:
        bpy.ops.export_mesh.stl(filepath=modelo)

if not pedido["imagem"]:
    sys.exit(0)

cameras = [o for o in cena.objects if o.type == "CAMERA"]
if cameras:
    cena.camera = cena.camera or cameras[0]
else:
    cantos = [o.matrix_world @ Vector(c) for o in objetos if not o.hide_render for c in o.bound_box] or [Vector()]
    menor = Vector(min(c[i] for c in cantos) for i in range(3))
    maior = Vector(max(c[i] for c in cantos) for i in range(3))
    centro = (menor + maior) / 2
    raio = max((maior - menor).length / 2, 0.01)
    dados = bpy.data.cameras.new("Câmera")
    largura, altura = pedido["largura"], pedido["altura"]
    # `angle` vale para o lado maior da imagem; quem corta a cena é o lado menor.
    menor_angulo = 2 * math.atan(math.tan(dados.angle / 2) * min(largura, altura) / max(largura, altura))
    distancia = raio / math.sin(menor_angulo / 2)
    dados.clip_start = distancia / 1000
    dados.clip_end = distancia + raio * 4
    cena.camera = bpy.data.objects.new("Câmera", dados)
    cena.collection.objects.link(cena.camera)
    cena.camera.location = centro + Vector((1, -1.4, 0.9)).normalized() * distancia
    cena.camera.rotation_euler = (centro - cena.camera.location).to_track_quat("-Z", "Y").to_euler()

if not any(o.type == "LIGHT" for o in cena.objects):
    sol = bpy.data.objects.new("Sol", bpy.data.lights.new("Sol", "SUN"))
    sol.data.energy = 3
    sol.rotation_euler = (math.radians(50), math.radians(10), math.radians(20))
    cena.collection.objects.link(sol)
if cena.world is None:
    cena.world = bpy.data.worlds.new("Mundo")
    cena.world.use_nodes = True
    fundo = cena.world.node_tree.nodes["Background"]
    fundo.inputs["Color"].default_value = (0.8, 0.8, 0.8, 1)
    fundo.inputs["Strength"].default_value = 0.5

cena.render.engine = "CYCLES"
cena.cycles.device = "CPU"
cena.cycles.samples = 64
cena.cycles.time_limit = 600
# Algumas compilações do Blender vêm sem o removedor de ruído, e aí o render falha.
import _cycles
cena.cycles.use_denoising = getattr(_cycles, "with_openimagedenoise", False)
cena.render.resolution_x = pedido["largura"]
cena.render.resolution_y = pedido["altura"]
cena.render.resolution_percentage = 100
cena.render.image_settings.file_format = "PNG"
cena.render.filepath = pedido["imagem"]
bpy.ops.render.render(write_still=True)
