

# Roda depois do roteiro do bot: exporta o modelo, fotografa a cena e confere o arquivo.
import array
import math
import struct
import tempfile

import bmesh
from mathutils import Vector

print("\nzylos-roteiro", flush=True)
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
    triangulos = sum(len(f.vertices) - 2 for f in malha.polygons)
    usados = {f.material_index for f in malha.polygons}
    materiais = [m.name for i, m in enumerate(malha.materials) if m and i in usados]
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
        # Cada formato, e cada versão do Blender, olha uma das duas para deixar a peça de fora.
        "sem_render": objeto.hide_render,
        "sem_vista": not objeto.visible_get(),
        "triangulos": triangulos,
        "materiais": materiais,
    }
    bm.free()
    return peca


def cor(material):
    """A cor que se vê: "imagem", "calculada" por nós, ou os três números. None: não dá para saber."""
    if not material.use_nodes:
        return tuple(material.diffuse_color)[:3]
    saida = next((n for n in material.node_tree.nodes if n.type == "OUTPUT_MATERIAL" and n.is_active_output), None)
    if saida is None or not saida.inputs["Surface"].links:
        return None
    superficie = saida.inputs["Surface"].links[0].from_node
    # O .glb guarda a cor da luz noutro campo.
    if superficie.type == "EMISSION":
        return None
    entradas = superficie.inputs
    entrada = entradas.get("Base Color") or entradas.get("Color")
    if entrada is None:
        return None
    if not entrada.links:
        return tuple(entrada.default_value)[:3]
    # Há imagem em algum ponto do caminho até a cor?
    fila, vistos = [entrada.links[0].from_node], set()
    while fila:
        no = fila.pop()
        if no in vistos:
            continue
        vistos.add(no)
        if no.type == "TEX_IMAGE":
            return "imagem"
        # Cor pintada nos pontos muda de lugar no arquivo, e grupo esconde o que tem dentro.
        if no.type in {"VERTEX_COLOR", "ATTRIBUTE", "GROUP"}:
            return None
        fila.extend(l.from_node for e in no.inputs for l in e.links)
    if entrada.links[0].from_node.type == "RGB":
        return tuple(entrada.links[0].from_node.outputs[0].default_value)[:3]
    return "calculada"


def cor_mudou(antes, depois):
    if antes is None or depois is None:
        return False
    if isinstance(antes, str) or isinstance(depois, str):
        # Imagem ou conta que virou cor lisa foi perdida.
        return isinstance(antes, str) and not isinstance(depois, str)
    return any(abs(a - b) > 0.05 for a, b in zip(antes, depois))


def exportar(modelo):
    ext = extensao(modelo)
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


def no_arquivo(modelo, pecas, cores):
    """Lê o arquivo salvo e diz o que ficou de fora. Apaga a cena: é a última coisa a fazer."""
    if extensao(modelo) == ".stl":
        # O .stl é uma malha só, sem nomes: sobra contar os triângulos.
        with open(modelo, "rb") as f:
            lidos = struct.unpack("<I", f.read(84)[80:])[0]
        total = sum(p["triangulos"] for p in pecas)
        if lidos >= total:
            return {}
        for escondida in (
            lambda p: p["sem_render"],
            lambda p: p["sem_vista"],
            lambda p: p["sem_render"] or p["sem_vista"],
        ):
            fora = [p for p in pecas if escondida(p)]
            if lidos == total - sum(p["triangulos"] for p in fora):
                return {"faltam": [p["nome"] for p in fora]}
        return {"triangulos": [lidos, total]}
    cena_vazia()
    ler(modelo)
    # O .obj troca espaço por sublinhado.
    igual = lambda nome: nome.replace(" ", "_")
    nomes = {igual(o.name) for o in bpy.data.objects}
    depois = {igual(m.name): cor(m) for m in bpy.data.materials}
    faltam = [p["nome"] for p in pecas if igual(p["nome"]) not in nomes]
    levados = {m for p in pecas if p["nome"] not in faltam for m in p["materiais"]}
    return {
        "faltam": faltam,
        "cores": sorted(m for m in levados if cor_mudou(cores[m], depois.get(igual(m)))),
    }


def mirar(camera, objetos, direcao, largura, altura):
    """Põe a câmera na direção pedida, com os objetos inteiros no quadro."""
    cantos = [o.matrix_world @ Vector(c) for o in objetos if not o.hide_render for c in o.bound_box] or [Vector()]
    menor = Vector(min(c[i] for c in cantos) for i in range(3))
    maior = Vector(max(c[i] for c in cantos) for i in range(3))
    centro = (menor + maior) / 2
    raio = max((maior - menor).length / 2, 0.01)
    # `angle` vale para o lado maior da imagem; quem corta a cena é o lado menor.
    angulo = 2 * math.atan(math.tan(camera.data.angle / 2) * min(largura, altura) / max(largura, altura))
    distancia = raio / math.sin(angulo / 2)
    camera.data.clip_start = distancia / 1000
    camera.data.clip_end = distancia + raio * 4
    camera.location = centro + Vector(direcao).normalized() * distancia
    camera.rotation_euler = (centro - camera.location).to_track_quat("-Z", "Y").to_euler()


def novo(nome, dados):
    objeto = bpy.data.objects.new(nome, dados)
    cena.collection.objects.link(objeto)
    return objeto


def novo_sol():
    sol = novo("Sol", bpy.data.lights.new("Sol", "SUN"))
    sol.data.energy = 3
    return sol


def novo_mundo():
    cena.world = bpy.data.worlds.new("Mundo")
    cena.world.use_nodes = True
    fundo = cena.world.node_tree.nodes["Background"]
    fundo.inputs["Color"].default_value = (0.8, 0.8, 0.8, 1)
    fundo.inputs["Strength"].default_value = 0.5


def renderizar(caminho, largura, altura, amostras, tirar_ruido):
    cena.render.engine = "CYCLES"
    cena.cycles.device = "CPU"
    cena.cycles.samples = amostras
    cena.cycles.time_limit = 600
    # Algumas compilações do Blender vêm sem o removedor de ruído, e aí o render falha.
    import _cycles
    cena.cycles.use_denoising = tirar_ruido and getattr(_cycles, "with_openimagedenoise", False)
    cena.render.resolution_x = largura
    cena.render.resolution_y = altura
    cena.render.resolution_percentage = 100
    cena.render.image_settings.file_format = "PNG"
    cena.render.filepath = caminho
    bpy.ops.render.render(write_still=True)


def fotografar(caminho, largura, altura):
    cameras = [o for o in cena.objects if o.type == "CAMERA"]
    if cameras:
        cena.camera = cena.camera or cameras[0]
    else:
        cena.camera = novo("Câmera", bpy.data.cameras.new("Câmera"))
        mirar(cena.camera, objetos, (1, -1.4, 0.9), largura, altura)
    if not any(o.type == "LIGHT" for o in cena.objects):
        novo_sol().rotation_euler = (math.radians(50), math.radians(10), math.radians(20))
    if cena.world is None:
        novo_mundo()
    renderizar(caminho, largura, altura, 64, True)


def quatro_lados(caminho, largura, altura):
    """Frente e direita em cima, topo e inclinada embaixo, com luz própria em cada vista."""
    largura, altura = largura // 2, altura // 2
    for o in cena.objects:
        if o.type == "LIGHT":
            o.hide_render = True
    cena.camera = novo("Câmera", bpy.data.cameras.new("Câmera"))
    sol = novo_sol()
    novo_mundo()
    folha = array.array("f", bytes(largura * altura * 4 * 4 * 4))
    # O Blender guarda a linha de baixo primeiro.
    vistas = [((0, -1, 0), 0, 1), ((1, 0, 0), 1, 1), ((0, -0.001, 1), 0, 0), ((1, -1.4, 0.9), 1, 0)]
    with tempfile.TemporaryDirectory(dir=os.path.dirname(caminho)) as pasta:
        for i, (direcao, coluna, fileira) in enumerate(vistas):
            mirar(cena.camera, objetos, direcao, largura, altura)
            # A luz vem de cima do ombro de quem olha.
            sol.rotation_euler = cena.camera.rotation_euler
            sol.rotation_euler.rotate_axis("X", math.radians(-25))
            sol.rotation_euler.rotate_axis("Y", math.radians(-25))
            vista = os.path.join(pasta, f"{i}.png")
            # Tirar o ruído levaria mais tempo do que a própria vista.
            renderizar(vista, largura, altura, 16, False)
            imagem = bpy.data.images.load(vista)
            pontos = array.array("f", bytes(largura * altura * 4 * 4))
            imagem.pixels.foreach_get(pontos)
            bpy.data.images.remove(imagem)
            passo = largura * 4
            for y in range(altura):
                inicio = ((fileira * altura + y) * 2 + coluna) * passo
                folha[inicio:inicio + passo] = pontos[y * passo:(y + 1) * passo]
    imagem = bpy.data.images.new("Folha", largura * 2, altura * 2)
    imagem.pixels.foreach_set(folha)
    imagem.filepath_raw = caminho
    imagem.file_format = "PNG"
    imagem.save()


modelo, pecas = pedido["modelo"], []
if modelo:
    cena_avaliada = bpy.context.evaluated_depsgraph_get()
    pecas = [p for p in (conferir(o, cena_avaliada) for o in objetos) if p]
    cores = {m: cor(bpy.data.materials[m]) for p in pecas for m in p["materiais"]}
    exportar(modelo)
if pedido["imagem"]:
    foto = quatro_lados if pedido["quatro_lados"] else fotografar
    foto(pedido["imagem"], pedido["largura"], pedido["altura"])
if modelo:
    try:
        arquivo = no_arquivo(modelo, pecas, cores)
    except Exception as e:
        arquivo = {"erro": str(e)[-300:]}
    print("\nzylos-pecas " + json.dumps({"pecas": pecas, "arquivo": arquivo}), flush=True)
