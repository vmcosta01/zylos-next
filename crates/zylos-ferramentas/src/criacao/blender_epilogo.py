# Roda depois do roteiro do bot: exporta o modelo e fotografa a cena.
import json
import math
import os
import sys

import bmesh
import bpy
from mathutils import Vector

pedido = json.loads(sys.argv[sys.argv.index("--") + 1])
cena = bpy.context.scene
bpy.context.view_layer.update()
objetos = [o for o in cena.objects if o.type in {"MESH", "CURVE", "FONT", "SURFACE", "META"}]
if not objetos:
    sys.exit("a cena está vazia: o roteiro não criou nenhum objeto")


def conferir(objeto, cena_avaliada):
    """Medidas da malha como ela sai no arquivo, com os modificadores aplicados."""
    avaliado = objeto.evaluated_get(cena_avaliada)
    malha = avaliado.to_mesh()
    if malha is None or not malha.polygons:
        return None
    bm = bmesh.new()
    bm.from_mesh(malha)
    bm.transform(objeto.matrix_world)
    avaliado.to_mesh_clear()
    # Ponto solto não vai para o arquivo e não conta na medida.
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    lados = [[f(v.co[i] for v in bm.verts) for i in range(3)] for f in (min, max)]
    tamanho = [b - a for a, b in zip(*lados)]
    # Quem lê o arquivo junta os pontos iguais; sem isto, malha fechada pareceria aberta.
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=max(tamanho) * 1e-6)
    pedacos, vistos = 0, set()
    for v in bm.verts:
        if v in vistos:
            continue
        pedacos += 1
        fila = [v]
        vistos.add(v)
        while fila:
            for a in fila.pop().link_edges:
                for w in a.verts:
                    if w not in vistos:
                        vistos.add(w)
                        fila.append(w)
    peca = {
        "nome": objeto.name,
        "pedacos": pedacos,
        "abertas": sum(len(a.link_faces) != 2 for a in bm.edges if a.link_faces),
        "tamanho": tamanho,
        "volume": bm.calc_volume(signed=True),
    }
    bm.free()
    return peca


modelo = pedido["modelo"]
if modelo:
    cena_avaliada = bpy.context.evaluated_depsgraph_get()
    pecas = [p for p in (conferir(o, cena_avaliada) for o in objetos) if p]
    print("\nzylos-pecas " + json.dumps(pecas), flush=True)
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
