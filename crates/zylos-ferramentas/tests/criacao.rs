//! 93.3 e 93.25 a 93.28: as ferramentas de criação com o Blender, o Godot, o Sculta e o
//! gltfpack de verdade. Sem o programa, imprimem `pulando` e passam; com `ZYLOS_EXIGIR_CRIACAO=1` a falta vira falha.

use std::path::Path;

use serde_json::{json, Value};
use zylos_ferramentas::{criacao, video, Contexto, Saida};
use zylos_pensar::conversa::Parte;

/// Um por vez: o teste do Godot troca o HOME.
static VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn tem(programa: &str) -> bool {
    // Exigido, quem procura o programa é a ferramenta: no Windows o Blender fica fora do PATH.
    let exigir = std::env::var("ZYLOS_EXIGIR_CRIACAO").as_deref() == Ok("1");
    let roda = exigir || video::achar(programa).is_some();
    if !roda {
        eprintln!("pulando: sem {programa}");
    }
    roda
}

async fn chamar(pasta: &Path, nome: &str, a: Value) -> Result<Saida, String> {
    let ferramentas = criacao::ferramentas();
    let f = ferramentas
        .iter()
        .find(|f| f.perfil().nome == nome)
        .unwrap();
    let ctx = Contexto {
        pasta_trabalho: Some(pasta.into()),
        ..Default::default()
    };
    f.executar(a, &ctx).await.map_err(|e| e.to_string())
}

fn texto(s: &Saida) -> String {
    s.partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect()
}

/// O Blender 5.0 do Ubuntu 26.04 vem com o Python 3.14, e nele o exportador de .fbx do próprio
/// Blender quebra (bugzilla.redhat.com/2420140). O oficial, com o Python dele, exporta.
fn fbx_quebrado_no_blender(r: &Result<Saida, String>) -> bool {
    let quebrado = r
        .as_ref()
        .is_err_and(|e| e.contains("'ExportFBX' object has no attribute"));
    if quebrado {
        eprintln!("pulando o .fbx: o exportador deste Blender está quebrado");
    }
    quebrado
}

fn sem_sobras(pasta: &Path) {
    let sobras: Vec<_> = std::fs::read_dir(pasta.join(".zylos"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert!(sobras.is_empty(), "{sobras:?}");
}

#[tokio::test]
async fn cena_vira_imagem_e_arquivo_3d() {
    let _vez = VEZ.lock().await;
    if !tem("blender") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let roteiro = "import bpy\nbpy.ops.mesh.primitive_cube_add(size=2)\n\
                   print('objetos:', len(bpy.data.objects))\n";
    std::fs::write(p.join("cena.py"), roteiro).unwrap();
    let pedido = json!({
        "roteiro": "cena.py", "imagem": "saida/cubo.png", "modelo": "saida/cubo.glb",
        "largura": 160, "altura": 120
    });
    let s = chamar(p, "blender.criar", pedido.clone()).await.unwrap();
    assert!(texto(&s).contains("objetos: 1"), "{}", texto(&s));
    assert!(s
        .partes
        .iter()
        .any(|p| matches!(p, Parte::Imagem { mime, .. } if mime == "image/png")));

    let glb = std::fs::read(p.join("saida/cubo.glb")).unwrap();
    assert_eq!(&glb[..4], b"glTF");
    // O cubo aparece enquadrado e iluminado: o meio da imagem difere do canto.
    let arquivo = std::fs::File::open(p.join("saida/cubo.png")).unwrap();
    let mut leitor = png::Decoder::new(std::io::BufReader::new(arquivo))
        .read_info()
        .unwrap();
    let mut pontos = vec![0; leitor.output_buffer_size().unwrap()];
    let quadro = leitor.next_frame(&mut pontos).unwrap();
    assert_eq!((quadro.width, quadro.height), (160, 120));
    let canais = quadro.line_size / 160;
    let ponto = |x: usize, y: usize| pontos[y * quadro.line_size + x * canais] as i32;
    let (meio, canto) = (ponto(80, 60), ponto(2, 2));
    assert!((meio - canto).abs() > 15, "meio {meio}, canto {canto}");
    assert!(meio > 20, "o cubo saiu preto: {meio}");

    let e = chamar(p, "blender.criar", pedido).await.unwrap_err();
    assert!(e.contains("já existe"), "{e}");
    sem_sobras(p);
}

#[tokio::test]
async fn erro_do_roteiro_volta_com_a_linha() {
    let _vez = VEZ.lock().await;
    if !tem("blender") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    for (roteiro, esperado) in [
        (
            "import bpy\n\nbpy.ops.mesh.nao_existe()\n",
            "cena.py, linha 3",
        ),
        ("import bpy\nx = (\n", "cena.py, linha 2"),
        ("import bpy\n", "a cena está vazia"),
        (
            "import socket\nsocket.create_connection(('127.0.0.1', 9))\n",
            "cena.py, linha 2",
        ),
    ] {
        std::fs::write(p.join("cena.py"), roteiro).unwrap();
        for saida in [
            json!({ "roteiro": "cena.py", "modelo": "x.stl" }),
            json!({ "roteiro": "cena.py", "imagem": "x.png" }),
        ] {
            let e = chamar(p, "blender.criar", saida).await.unwrap_err();
            assert!(e.contains(esperado), "{roteiro}: {e}");
        }
    }
    sem_sobras(p);
}

/// Peça inteira, peça que o `join` só empilhou, malha aberta e faces para dentro.
#[tokio::test]
async fn conferencia_aponta_peca_partida_e_aberta() {
    let _vez = VEZ.lock().await;
    if !tem("blender") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let dois_cubos = "import bpy\nm = bpy.ops.mesh\n\
                      m.primitive_cube_add(size=2)\na = bpy.context.object\n\
                      m.primitive_cube_add(size=2, location=(1, 0, 0))\nb = bpy.context.object\n";
    let unir = "u = a.modifiers.new('u', 'BOOLEAN')\nu.operation = 'UNION'\nu.solver = 'EXACT'\n\
                u.object = b\nb.hide_render = True\n\
                bpy.context.view_layer.objects.active = a\n\
                bpy.ops.object.modifier_apply(modifier='u')\nbpy.data.objects.remove(b)\n";
    let empilhar = "a.select_set(True)\nbpy.ops.object.join()\n";
    let plano = "import bpy\nbpy.ops.mesh.primitive_plane_add(size=2)\nprint('x' * 5000)\n";
    let avesso = "import bpy\nbpy.ops.mesh.primitive_cube_add(size=1)\n\
                  bpy.context.object.data.flip_normals()\n";
    for (nome, roteiro, esperado) in [
        (
            "unida.stl",
            format!("{dois_cubos}{unir}"),
            &["3 × 2 × 2, fechada e inteira, volume 12", "1 mm"][..],
        ),
        (
            "empilhada.glb",
            format!("{dois_cubos}{empilhar}"),
            &["3 × 2 × 2, 2 pedaços soltos", "uma peça só"][..],
        ),
        (
            "aberta.glb",
            plano.into(),
            &["2 × 2 × 0, malha não fecha (4 arestas)"][..],
        ),
        (
            "avesso.glb",
            avesso.into(),
            &["faces viradas para dentro, volume 1"][..],
        ),
    ] {
        std::fs::write(p.join("cena.py"), &roteiro).unwrap();
        let s = chamar(
            p,
            "blender.criar",
            json!({ "roteiro": "cena.py", "modelo": nome }),
        )
        .await
        .unwrap();
        for e in esperado {
            assert!(texto(&s).contains(e), "{nome}: {}", texto(&s));
        }
        assert!(!texto(&s).contains("zylos-pecas"), "{}", texto(&s));
    }
}

/// Peça escondida e cor feita por nós somem na exportação, e a resposta diz quais.
#[tokio::test]
async fn diz_o_que_ficou_fora_do_arquivo() {
    let _vez = VEZ.lock().await;
    if !tem("blender") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let cena = r#"import bpy
def material(nome):
    m = bpy.data.materials.new(nome)
    m.use_nodes = True
    return m, m.node_tree, m.node_tree.nodes['Principled BSDF'].inputs['Base Color']
lisa, _, base = material('Tinta lisa')
base.default_value = (0.8, 0.1, 0.05, 1)
foto, t, base = material('Foto')
imagem = bpy.data.images.new('grade', 8, 8)
imagem.generated_type = 'UV_GRID'
imagem.pack()
n = t.nodes.new('ShaderNodeTexImage')
n.image = imagem
t.links.new(n.outputs['Color'], base)
madeira, t, base = material('Madeira')
n = t.nodes.new('ShaderNodeTexNoise')
t.links.new(n.outputs['Color'], base)
for i, (nome, m) in enumerate([('Base larga', lisa), ('Tampa', foto), ('Pino', madeira)]):
    bpy.ops.mesh.primitive_cube_add(size=1, location=(i * 3, 0, 0))
    o = bpy.context.object
    o.name = nome
    o.data.materials.append(m)
"#;
    let esconder = "bpy.data.objects['Tampa'].hide_viewport = True\n";
    for (nome, extra, fora, sem_cor) in [
        ("inteira.glb", "", None, Some("Madeira")),
        ("inteira.fbx", "", None, Some("Madeira")),
        ("inteira.stl", "", None, None),
        ("inteira.blend", "", None, None),
        ("escondida.obj", esconder, Some("Tampa"), Some("Madeira")),
        ("escondida.blend", esconder, None, None),
    ] {
        std::fs::write(p.join("cena.py"), format!("{cena}{extra}")).unwrap();
        let pedido = json!({ "roteiro": "cena.py", "modelo": nome });
        let r = chamar(p, "blender.criar", pedido).await;
        if fbx_quebrado_no_blender(&r) {
            continue;
        }
        let t = texto(&r.unwrap());
        for (marca, nome_esperado) in [
            ("Ficou de fora do arquivo: ", fora),
            ("Perdeu a cor no arquivo: ", sem_cor),
        ] {
            let dito = t
                .split_once(marca)
                .map(|(_, r)| r.split(". ").next().unwrap());
            assert_eq!(dito, nome_esperado, "{nome}: {t}");
        }
        assert!(!t.contains("Não consegui abrir"), "{nome}: {t}");
    }
    sem_sobras(p);
}

/// O modelo pronto entra na cena, sai alterado noutro arquivo, e o original volta mesmo quando o
/// roteiro grava por cima dele.
#[tokio::test]
async fn altera_modelo_pronto_sem_mexer_no_original() {
    let _vez = VEZ.lock().await;
    if !tem("blender") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    std::fs::write(
        p.join("cubo.py"),
        "import bpy\nbpy.ops.mesh.primitive_cube_add(size=1)\n",
    )
    .unwrap();
    std::fs::write(
        p.join("esticar.py"),
        "import bpy\no = next(o for o in bpy.data.objects if o.type == 'MESH')\n\
         o.dimensions = (3, 1, 1)\n",
    )
    .unwrap();
    for ext in ["blend", "glb", "obj", "fbx", "stl"] {
        let original = format!("original.{ext}");
        let pedido = json!({ "roteiro": "cubo.py", "modelo": original });
        let r = chamar(p, "blender.criar", pedido).await;
        if fbx_quebrado_no_blender(&r) {
            continue;
        }
        r.unwrap();
        let antes = std::fs::read(p.join(&original)).unwrap();
        let pedido = json!({
            "roteiro": "esticar.py", "partir_de": original, "modelo": format!("novo-{ext}.glb")
        });
        let s = chamar(p, "blender.criar", pedido).await.unwrap();
        assert!(
            texto(&s).contains("fechada e inteira, volume 3"),
            "{ext}: {}",
            texto(&s)
        );
        assert!(!texto(&s).contains("devolvi"), "{}", texto(&s));
        // O roteiro não imprimiu nada, e o que o Blender diz ao abrir e salvar não interessa.
        assert!(!texto(&s).contains("Imprimiu"), "{}", texto(&s));
        assert_eq!(std::fs::read(p.join(&original)).unwrap(), antes, "{ext}");
    }

    let antes = std::fs::read(p.join("original.blend")).unwrap();
    for (fim, certo) in [("", true), ("bpy.ops.nao.existe()\n", false)] {
        let roteiro = format!(
            "import bpy\nbpy.data.objects['Cube'].scale = (9, 9, 9)\n\
             bpy.ops.wm.save_mainfile()\n{fim}"
        );
        std::fs::write(p.join("gravar.py"), roteiro).unwrap();
        let pedido = json!({
            "roteiro": "gravar.py", "partir_de": "original.blend", "modelo": format!("g{certo}.stl")
        });
        let r = chamar(p, "blender.criar", pedido).await;
        assert_eq!(r.is_ok(), certo);
        if let Ok(s) = r {
            assert!(texto(&s).contains("devolvi o original"), "{}", texto(&s));
        }
        assert_eq!(std::fs::read(p.join("original.blend")).unwrap(), antes);
    }

    let pedido = json!({ "roteiro": "cubo.py", "partir_de": "nada.glb", "modelo": "x.glb" });
    let e = chamar(p, "blender.criar", pedido).await.unwrap_err();
    assert!(e.contains("não achei um modelo"), "{e}");
    sem_sobras(p);
}

/// Uma cor em cada face: cada quarto da folha mostra o lado que a resposta diz.
#[tokio::test]
async fn quatro_lados_mostram_cada_lado_no_seu_quarto() {
    let _vez = VEZ.lock().await;
    if !tem("blender") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    // Câmera e luz do roteiro ficam de fora da prévia.
    let roteiro = r#"import bpy
bpy.ops.mesh.primitive_cube_add(size=2)
o = bpy.context.object
for cor in [(1, 0, 0, 1), (0, 1, 0, 1), (0, 0, 1, 1), (1, 1, 0, 1)]:
    m = bpy.data.materials.new('m')
    m.use_nodes = True
    m.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = cor
    o.data.materials.append(m)
for f in o.data.polygons:
    x, y, z = (round(v) for v in f.normal)
    f.material_index = 0 if y == -1 else 1 if x == 1 else 2 if z == 1 else 3
bpy.ops.object.camera_add(location=(0, 50, 0))
bpy.ops.object.light_add(type='SUN')
bpy.context.object.data.energy = 900
"#;
    std::fs::write(p.join("cena.py"), roteiro).unwrap();
    let pedido = json!({
        "roteiro": "cena.py", "imagem": "folha.png", "quatro_lados": true,
        "largura": 320, "altura": 240
    });
    let s = chamar(p, "blender.criar", pedido).await.unwrap();
    assert!(
        texto(&s).contains("em cima: frente e lado direito"),
        "{}",
        texto(&s)
    );
    let arquivo = std::fs::File::open(p.join("folha.png")).unwrap();
    let mut leitor = png::Decoder::new(std::io::BufReader::new(arquivo))
        .read_info()
        .unwrap();
    let mut pontos = vec![0; leitor.output_buffer_size().unwrap()];
    let quadro = leitor.next_frame(&mut pontos).unwrap();
    assert_eq!((quadro.width, quadro.height), (320, 240));
    let canais = quadro.line_size / 320;
    let mais_forte = |x: usize, y: usize| {
        let i = y * quadro.line_size + x * canais;
        let c = &pontos[i..i + 3];
        let maior = (0..3).max_by_key(|&k| c[k]).unwrap();
        assert!(
            (0..3).all(|k| k == maior || c[k] + 40 < c[maior]),
            "{x},{y}: {c:?}"
        );
        maior
    };
    // Frente vermelha, direita verde, topo azul.
    assert_eq!(
        [mais_forte(80, 60), mais_forte(240, 60), mais_forte(80, 180)],
        [0, 1, 2]
    );
    // Na inclinada, o topo fica acima do meio e a frente, abaixo.
    assert_eq!([mais_forte(240, 160), mais_forte(230, 195)], [2, 0]);

    let pedido = json!({ "roteiro": "cena.py", "modelo": "a.glb", "quatro_lados": true });
    let e = chamar(p, "blender.criar", pedido).await.unwrap_err();
    assert!(e.contains("precisa de `imagem`"), "{e}");
    sem_sobras(p);
}

#[tokio::test]
async fn sculta_cria_confere_e_aponta_a_linha() {
    let _vez = VEZ.lock().await;
    if !tem("sculta") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    std::fs::write(
        p.join("placa.sculta"),
        "units(\"mm\")\nplaca = box(40, 20, 4, z0=0) | cut(cyl(3, 10))\n",
    )
    .unwrap();
    for modelo in ["placa.stl", "placa.3mf", "placa.step"] {
        let mut pedido = json!({ "roteiro": "placa.sculta", "modelo": modelo });
        if modelo == "placa.stl" {
            pedido["imagem"] = json!("placa.png");
        }
        let s = chamar(p, "sculta.criar", pedido).await.unwrap();
        let t = texto(&s);
        assert!(
            t.contains("placa: 40 × 20 × 4, fechada e inteira, volume 30"),
            "{t}"
        );
        let imagem = s.partes.iter().any(|p| matches!(p, Parte::Imagem { .. }));
        assert_eq!(imagem, modelo == "placa.stl");
        assert!(p.join(modelo).metadata().unwrap().len() > 500);
    }

    std::fs::write(p.join("fora.txt"), "segredo").unwrap();
    for (roteiro, esperado) in [
        ("x = box(1, 1, 1)\ny = x | cut(nada)\n", "line 2"),
        ("x = import(\"fora.stl\")\n", "filesystem import disabled"),
    ] {
        std::fs::write(p.join("ruim.sculta"), roteiro).unwrap();
        let pedido = json!({ "roteiro": "ruim.sculta", "modelo": "ruim.stl" });
        let e = chamar(p, "sculta.criar", pedido).await.unwrap_err();
        assert!(e.contains(esperado), "{roteiro}: {e}");
    }
    sem_sobras(p);
}

/// Um .glb com uma grade de `n` por `n` quadrados, sem depender de outro programa.
fn grade_glb(n: u32) -> Vec<u8> {
    let mut dados: Vec<u8> = Vec::new();
    for y in 0..=n {
        for x in 0..=n {
            let z = ((x + y) as f32 * 0.2).sin();
            for v in [x as f32, y as f32, z] {
                dados.extend(v.to_le_bytes());
            }
        }
    }
    let (pontos, inicio) = ((n + 1) * (n + 1), dados.len());
    for y in 0..n {
        for x in 0..n {
            let a = y * (n + 1) + x;
            for i in [a, a + 1, a + n + 1, a + 1, a + n + 2, a + n + 1] {
                dados.extend(i.to_le_bytes());
            }
        }
    }
    let mut texto = json!({
        "asset": { "version": "2.0" }, "scene": 0,
        "scenes": [{ "nodes": [0] }], "nodes": [{ "mesh": 0, "name": "Terreno" }],
        "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 }, "indices": 1 }] }],
        "buffers": [{ "byteLength": dados.len() }],
        "bufferViews": [
            { "buffer": 0, "byteLength": inicio },
            { "buffer": 0, "byteOffset": inicio, "byteLength": dados.len() - inicio }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": pontos, "type": "VEC3",
              "min": [0, 0, -1], "max": [n, n, 1] },
            { "bufferView": 1, "componentType": 5125, "count": n * n * 6, "type": "SCALAR" }
        ]
    })
    .to_string();
    while texto.len() % 4 != 0 {
        texto.push(' ');
    }
    let mut glb = b"glTF".to_vec();
    glb.extend(2u32.to_le_bytes());
    glb.extend((28 + texto.len() as u32 + dados.len() as u32).to_le_bytes());
    for (tipo, corpo) in [(b"JSON", texto.as_bytes()), (b"BIN\0", &dados)] {
        glb.extend((corpo.len() as u32).to_le_bytes());
        glb.extend(tipo);
        glb.extend(corpo);
    }
    glb
}

#[tokio::test]
async fn glb_menor_para_a_web_e_para_o_godot() {
    let _vez = VEZ.lock().await;
    if !tem("gltfpack") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let original = grade_glb(60);
    projeto(
        &p.join("jogo"),
        "extends Node2D\n\nfunc _ready():\n\tprint(\"nome: \", load(\"res://leve.glb\").instantiate().find_child(\"Terreno\") != null)\n",
    );
    std::fs::write(p.join("grade.glb"), &original).unwrap();
    for (saida, para, simplificar) in [
        ("web.glb", "web", Value::Null),
        ("jogo/leve.glb", "godot", json!(0.3)),
    ] {
        let mut pedido = json!({ "entrada": "grade.glb", "saida": saida, "para": para });
        if !simplificar.is_null() {
            pedido["simplificar"] = simplificar;
        }
        let s = chamar(p, "blender.compactar", pedido).await.unwrap();
        let novo = std::fs::read(p.join(saida)).unwrap();
        assert_eq!(&novo[..4], b"glTF");
        assert!(novo.len() * 2 < original.len(), "{}", texto(&s));
        assert!(String::from_utf8_lossy(&novo).contains("Terreno"));
    }
    assert_eq!(std::fs::read(p.join("grade.glb")).unwrap(), original);

    let pedido = json!({ "entrada": "grade.glb", "saida": "x.glb", "para": "godot" });
    let e = chamar(p, "blender.compactar", pedido).await.unwrap_err();
    assert!(e.contains("simplificar"), "{e}");
    std::fs::write(p.join("ruim.glb"), "nada").unwrap();
    let pedido = json!({ "entrada": "ruim.glb", "saida": "y.glb", "para": "web" });
    let e = chamar(p, "blender.compactar", pedido).await.unwrap_err();
    assert!(e.contains("o gltfpack parou"), "{e}");
    sem_sobras(p);

    // O Godot de verdade abre o arquivo feito para ele, com o nome do objeto guardado.
    if tem("godot") {
        let pedido = json!({ "projeto": "jogo", "segundos": 1 });
        let s = chamar(p, "godot.rodar", pedido).await.unwrap();
        assert!(texto(&s).contains("nome: true"), "{}", texto(&s));
    }
}

/// O roteiro troca a imagem por um atalho para fora: o conteúdo não pode voltar ao bot.
#[cfg(unix)]
#[tokio::test]
async fn atalho_no_lugar_da_imagem_nao_vaza() {
    let _vez = VEZ.lock().await;
    if !tem("blender") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let fora = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(fora.path(), "segredo").unwrap();
    let roteiro = format!(
        "import atexit, bpy, os\nbpy.ops.mesh.primitive_cube_add()\ndef trocar():\n    \
         os.remove('x.png')\n    os.symlink('{}', 'x.png')\natexit.register(trocar)\n",
        fora.path().display()
    );
    std::fs::write(pasta.path().join("cena.py"), roteiro).unwrap();
    let r = chamar(
        pasta.path(),
        "blender.criar",
        json!({ "roteiro": "cena.py", "imagem": "x.png", "largura": 64, "altura": 64 }),
    )
    .await;
    assert!(pasta.path().join("x.png").is_symlink());
    assert!(r.is_err(), "{r:?}");
}

fn projeto(pasta: &Path, roteiro: &str) {
    std::fs::create_dir_all(pasta).unwrap();
    for (nome, conteudo) in [
        (
            "project.godot",
            "config_version=5\n\n[application]\n\nconfig/name=\"Exemplo\"\nrun/main_scene=\"res://main.tscn\"\n",
        ),
        (
            "main.tscn",
            "[gd_scene load_steps=2 format=3]\n\n[ext_resource type=\"Script\" path=\"res://main.gd\" id=\"1\"]\n\n[node name=\"Main\" type=\"Node2D\"]\nscript = ExtResource(\"1\")\n",
        ),
        ("main.gd", roteiro),
    ] {
        std::fs::write(pasta.join(nome), conteudo).unwrap();
    }
}

/// O próprio editor serve de modelo de exportação, com o pacote num arquivo ao lado: ele não
/// tem o lugar de embutir que os modelos têm.
#[cfg(target_os = "linux")]
async fn exportar_com_modelo(p: &Path) {
    let pedido = json!({ "projeto": "jogo", "segundos": 1, "exportar": "linux", "saida": "pronto/jogo.x86_64" });
    let predefinicoes = p.join("jogo/export_presets.cfg");
    let junto = std::fs::read_to_string(&predefinicoes).unwrap();
    let separado = junto.replace("embed_pck=true", "embed_pck=false");
    assert_ne!(junto, separado);
    std::fs::write(predefinicoes, separado).unwrap();
    let casa = p.join("casa");
    std::env::set_var("HOME", &casa);
    let e = chamar(p, "godot.rodar", pedido.clone()).await.unwrap_err();
    assert!(e.contains("faltam os modelos"), "{e}");

    let godot = video::achar("godot").unwrap();
    let versao = std::process::Command::new(&godot)
        .arg("--version")
        .output()
        .unwrap();
    let versao = String::from_utf8(versao.stdout).unwrap();
    let modelos = casa
        .join(".local/share/godot/export_templates")
        .join(versao.split(".official").next().unwrap());
    std::fs::create_dir_all(&modelos).unwrap();
    std::os::unix::fs::symlink(godot, modelos.join("linux_release.x86_64")).unwrap();
    let s = chamar(p, "godot.rodar", pedido).await.unwrap();
    assert!(
        texto(&s).contains("abriu numa pasta vazia"),
        "{}",
        texto(&s)
    );
    let jogo = std::process::Command::new(p.join("pronto/jogo.x86_64"))
        .args(["--headless", "--fixed-fps", "60", "--quit-after", "180"])
        .output()
        .unwrap();
    let saida = String::from_utf8_lossy(&jogo.stdout);
    assert!(saida.contains("dois segundos"), "{saida}");
}

#[cfg(not(target_os = "linux"))]
async fn exportar_com_modelo(_: &Path) {}

#[tokio::test]
async fn jogo_abre_roda_e_e_exportado() {
    let _vez = VEZ.lock().await;
    if !tem("godot") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    projeto(
        &p.join("jogo"),
        "extends Node2D\n\nvar t := 0.0\n\nfunc _process(d):\n\tt += d\n\tif t >= 2.0:\n\t\tprint(\"dois segundos\")\n\t\tt = -100.0\n",
    );
    let s = chamar(
        p,
        "godot.rodar",
        json!({ "projeto": "jogo", "segundos": 3, "exportar": "pacote", "saida": "pronto/jogo.zip" }),
    )
    .await
    .unwrap();
    assert!(texto(&s).contains("dois segundos"), "{}", texto(&s));
    let zip = std::fs::read(p.join("pronto/jogo.zip")).unwrap();
    assert_eq!(&zip[..2], b"PK");

    exportar_com_modelo(p).await;

    projeto(
        &p.join("ruim"),
        "extends Node2D\n\nfunc _ready():\n\tvar a = null\n\ta.foo()\n",
    );
    projeto(
        &p.join("sintaxe"),
        "extends Node2D\n\nfunc _ready():\n\tnao_existe()\n",
    );
    for (nome, linha) in [("ruim", "main.gd:5: "), ("sintaxe", "main.gd:4: ")] {
        let e = chamar(p, "godot.rodar", json!({ "projeto": nome, "segundos": 1 }))
            .await
            .unwrap_err();
        assert!(e.contains(linha), "{nome}: {e}");
    }
    sem_sobras(p);
}

/// Uma bola cai no chão pela física: a foto do fim mostra a cena, e o Jolt é o motor pedido.
#[tokio::test]
async fn foto_mostra_a_tela_do_jogo() {
    let _vez = VEZ.lock().await;
    if !tem("godot") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let roteiro = "extends Node3D\n\nfunc _ready():\n\
        \tvar camera = Camera3D.new()\n\tcamera.position = Vector3(0, 1, 6)\n\tadd_child(camera)\n\
        \tvar sol = DirectionalLight3D.new()\n\tsol.rotation_degrees = Vector3(-45, 30, 0)\n\tadd_child(sol)\n\
        \tvar bola = RigidBody3D.new()\n\tvar forma = CollisionShape3D.new()\n\
        \tforma.shape = SphereShape3D.new()\n\tbola.add_child(forma)\n\
        \tvar malha = MeshInstance3D.new()\n\tmalha.mesh = SphereMesh.new()\n\tbola.add_child(malha)\n\
        \tbola.gravity_scale = 0.05\n\tadd_child(bola)\n\
        \tprint(\"motor: \", ProjectSettings.get_setting(\"physics/3d/physics_engine\"))\n";
    projeto(&p.join("jogo"), roteiro);
    let cena = p.join("jogo/main.tscn");
    let texto_da_cena = std::fs::read_to_string(&cena).unwrap();
    std::fs::write(&cena, texto_da_cena.replace("Node2D", "Node3D")).unwrap();

    let s = chamar(
        p,
        "godot.rodar",
        json!({ "projeto": "jogo", "segundos": 1 }),
    )
    .await
    .unwrap();
    assert!(texto(&s).contains("3d/physics_engine"), "{}", texto(&s));
    let configuracao = p.join("jogo/project.godot");
    let mut config = std::fs::read_to_string(&configuracao).unwrap();
    config.push_str("\n[physics]\n\n3d/physics_engine=\"Jolt Physics\"\n");
    std::fs::write(&configuracao, config).unwrap();

    let pedido = json!({ "projeto": "jogo", "segundos": 2, "foto": "tela.png" });
    let r = chamar(p, "godot.rodar", pedido).await;
    if !cfg!(windows) {
        let e = r.unwrap_err();
        assert!(e.contains("só sai no Windows"), "{e}");
        return;
    }
    let s = r.unwrap();
    let t = texto(&s);
    assert!(t.contains("motor: Jolt Physics"), "{t}");
    assert!(!t.contains("não escolheu o motor"), "{t}");
    assert!(t.contains("Foto em tela.png."), "{t}");
    assert!(!t.contains("uma cor só"), "{t}");
    assert!(s.partes.iter().any(|p| matches!(p, Parte::Imagem { .. })));
    sem_sobras(p);
}

/// O bot joga: anda, pega as moedas, ganha, recomeça e perde. O mesmo jogo com o recomeço
/// quebrado para na jogada certa.
#[tokio::test]
async fn jogadas_conferem_ganhar_recomecar_e_perder() {
    let _vez = VEZ.lock().await;
    if !tem("godot") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let bom = "extends Node2D\n\nvar pontos := 0\nvar estado := \"jogando\"\nvar x := 0.0\n\n\
        func _physics_process(d):\n\
        \tif Input.is_key_pressed(KEY_R):\n\t\trecomecar()\n\
        \tif estado != \"jogando\":\n\t\treturn\n\
        \tx += Input.get_axis(\"ui_left\", \"ui_right\") * 100 * d\n\
        \tpontos = clampi(int(x / 50), 0, 3)\n\
        \tif pontos == 3:\n\t\testado = \"vitoria\"\n\
        \tif x < -50:\n\t\testado = \"derrota\"\n\n\
        func _input(e):\n\tif e is InputEventMouseButton and e.pressed:\n\t\tprint(\"clique \", e.position)\n\n\
        func recomecar():\n\tpontos = 0\n\tx = 0.0\n\testado = \"jogando\"\n";
    let jogadas = json!([
        { "conferir": "estado == 'jogando' and pontos == 0" },
        { "clicar": [40, 30] },
        { "segurar": "Right" },
        { "conferir": "estado == 'vitoria'", "ate": 5 },
        { "soltar": "Right" },
        { "tecla": "R" },
        { "conferir": "estado == 'jogando' and pontos == 0" },
        { "tecla": "Left", "segundos": 1 },
        { "conferir": "estado == 'derrota'" }
    ]);
    projeto(&p.join("bom"), bom);
    let pedido = json!({ "projeto": "bom", "jogadas": jogadas });
    let s = chamar(p, "godot.rodar", pedido).await.unwrap();
    let t = texto(&s);
    assert!(
        t.contains("As 9 jogadas deram certo") && t.contains("clique (40"),
        "{t}"
    );
    assert!(!t.contains("ZYLOS_"), "{t}");

    projeto(
        &p.join("quebrado"),
        &bom.replace("\testado = \"jogando\"\n", ""),
    );
    let pedido = json!({ "projeto": "quebrado", "jogadas": jogadas });
    let e = chamar(p, "godot.rodar", pedido).await.unwrap_err();
    assert!(
        e.contains("a jogada 7 não deu certo") && e.contains("estado = vitoria"),
        "{e}"
    );
    sem_sobras(p);
}

/// Cada defeito fica numa parte do projeto que os primeiros segundos de jogo não abrem.
#[tokio::test]
async fn exame_acha_o_defeito_que_o_jogo_ainda_nao_abriu() {
    let _vez = VEZ.lock().await;
    if !tem("godot") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let fim = "[gd_scene load_steps=2 format=3]\n\n[ext_resource type=\"Script\" path=\"res://fim.gd\" id=\"1\"]\n\n[node name=\"Fim\" type=\"Node2D\"]\nscript = ExtResource(\"1\")\n";
    let cena = |extra: &str| {
        format!(
            "[gd_scene format=3]\n\n[sub_resource type=\"BoxMesh\" id=\"m\"]\n\n[node name=\"Main\" type=\"Node3D\"]\n\n[node name=\"Cubo\" type=\"MeshInstance3D\" parent=\".\"]\nmesh = SubResource(\"m\")\n{extra}"
        )
    };
    let camera = |z: i32| {
        format!("\n[node name=\"Camera\" type=\"Camera3D\" parent=\".\"]\ntransform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, {z})\n")
    };
    let luz = "\n[node name=\"Sol\" type=\"DirectionalLight3D\" parent=\".\"]\n";
    // Arquivo trocado, conteúdo e o que a resposta traz; `None` é o projeto bom, sem aviso.
    let casos: [(&str, String, Option<&str>); 9] = [
        ("fim.gd", "extends Node2D\n".into(), None),
        ("main.tscn", cena(&(camera(5) + luz)), None),
        ("fim.gd", "extends Node2D\n\nfunc _ready():\n\tnao_existe()\n".into(), Some("fim.gd:4: ")),
        ("fim.tscn", fim.replace("fim.gd", "fin.gd"), Some("fin.gd")),
        ("fim.tscn", fim.replace("ExtResource(\"1\")", "ExtResource(\"2\")"), Some("fim.tscn")),
        ("project.godot", "config_version=5\n[application]\nrun/main_scene=\"res://main.tscn\"\n[input]\na={ruim}\n".into(), Some("project.godot:")),
        ("main.tscn", cena(luz), Some("não tem câmera")),
        ("main.tscn", cena(&(camera(-5) + luz)), Some("atrás da câmera")),
        ("main.tscn", cena(&camera(5)), Some("não tem luz")),
    ];
    for (n, (arquivo, conteudo, esperado)) in casos.iter().enumerate() {
        let nome = format!("j{n}");
        let j = p.join(&nome);
        projeto(&j, "extends Node2D\n");
        std::fs::write(j.join("fim.tscn"), fim).unwrap();
        std::fs::write(j.join("fim.gd"), "extends Node2D\n").unwrap();
        std::fs::write(j.join(arquivo), conteudo).unwrap();
        let r = chamar(p, "godot.rodar", json!({ "projeto": nome, "segundos": 1 })).await;
        let t = match &r {
            Ok(s) => texto(s),
            Err(e) => e.clone(),
        };
        match esperado {
            Some(parte) => assert!(t.contains(parte), "{n}: {t}"),
            None => assert!(r.is_ok() && !t.contains("Aviso"), "{n}: {t}"),
        }
    }
    sem_sobras(p);
}

#[tokio::test]
async fn personagem_sai_conferido_com_foto_e_sem_programa_instalado() {
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let ficha = json!({ "especie": "quadrupede", "altura": 0.6 });
    let pedido = json!({ "modelo": "cao.glb", "imagem": "cao.png", "ficha": ficha });
    let s = chamar(p, "personagem.criar", pedido.clone()).await.unwrap();
    let t = texto(&s);
    assert!(t.contains("nenhum defeito"), "{t}");
    assert!(t.contains("parado") && t.contains("pular"), "{t}");
    assert!(s.partes.iter().any(|p| !matches!(p, Parte::Texto { .. })));
    assert_eq!(&std::fs::read(p.join("cao.glb")).unwrap()[..4], b"glTF");
    assert!(image::open(p.join("cao.png")).is_ok());

    // Não escreve por cima, nem aceita campo ou medida que não existe.
    assert!(chamar(p, "personagem.criar", pedido).await.is_err());
    for ficha in [json!({ "asas": 2 }), json!({ "altura": 90 })] {
        let e = chamar(
            p,
            "personagem.criar",
            json!({ "modelo": "b.glb", "ficha": ficha }),
        )
        .await
        .unwrap_err();
        assert!(!e.is_empty());
        assert!(!p.join("b.glb").exists());
    }
}

#[tokio::test]
async fn desenho_de_referencia_melhora_a_ficha_e_respeita_o_pedido() {
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    // O "desenho" é a foto de frente de outro personagem.
    let feito = json!({ "modelo": "a.glb", "imagem": "a.png",
        "ficha": { "cabecas": 4, "cima": "camiseta", "cor_cima": [0.9, 0.7, 0.1], "baixo": "bermuda" } });
    chamar(p, "personagem.criar", feito).await.unwrap();
    let prancha = image::open(p.join("a.png")).unwrap();
    let frente = prancha.crop_imm(0, 0, prancha.width() / 6, prancha.height());
    frente.save(p.join("desenho.png")).unwrap();
    let pedido = json!({ "modelo": "b.glb", "referencia": "desenho.png",
        "ficha": { "baixo": "calca" } });
    let s = chamar(p, "personagem.criar", pedido).await.unwrap();
    let t = texto(&s);
    assert!(t.contains("Parecido com o desenho"), "{t}");
    assert!(t.contains(r#""baixo":"calca""#), "{t}");
    eprintln!("{t}");
}

/// 112.2 e 112.5: dentro do Godot, os movimentos existem, os que repetem repetem, e a cor é a pedida.
#[tokio::test]
async fn personagem_anda_no_godot_com_a_cor_pedida() {
    let _vez = VEZ.lock().await;
    if !tem("godot") {
        return;
    }
    let pasta = tempfile::tempdir().unwrap();
    let p = pasta.path();
    let roteiro = r#"extends Node2D

func _ready():
	var heroi = load("res://heroi.glb").instantiate()
	add_child(heroi)
	var anda: AnimationPlayer = heroi.find_child("AnimationPlayer", true, false)
	print("movimentos: ", anda.get_animation_list())
	print("repete: ", anda.get_animation("andar").loop_mode != 0, " ", anda.get_animation("pular").loop_mode != 0)
	var ossos: Skeleton3D = heroi.find_child("Skeleton3D", true, false)
	anda.play("andar")
	anda.seek(0.0, true)
	var antes = ossos.get_bone_global_pose(ossos.find_bone("pe_e"))
	anda.seek(0.5, true)
	print("andou: ", antes.origin.distance_to(ossos.get_bone_global_pose(ossos.find_bone("pe_e")).origin) > 0.1)
	for m in heroi.find_children("*", "MeshInstance3D", true, false):
		for i in m.mesh.get_surface_count():
			var tinta: BaseMaterial3D = m.mesh.surface_get_material(i)
			print("cor ", tinta.resource_name, " ", tinta.albedo_color.to_html(false))
			if tinta.albedo_texture:
				var foto = tinta.albedo_texture.get_image()
				foto.decompress()
				var achadas = {}
				for y in foto.get_height():
					achadas[foto.get_pixel(0, y).to_html(false)] = true
				print("listras ", achadas.keys())
"#;
    projeto(&p.join("jogo"), roteiro);
    let ficha = json!({ "altura": 1.2, "cor_cima": [0.2, 0.4, 0.8], "listras_cima": [1, 1, 1], "cor_baixo": [0.8, 0.2, 0.4] });
    let pedido = json!({ "modelo": "jogo/heroi.glb", "ficha": ficha });
    chamar(p, "personagem.criar", pedido).await.unwrap();
    let s = chamar(
        p,
        "godot.rodar",
        json!({ "projeto": "jogo", "segundos": 2 }),
    )
    .await
    .unwrap();
    let t = texto(&s);
    for certo in [
        "parado",
        "correr",
        "repete: true false",
        "andou: true",
        "3366cc",
        "ffffff",
        "cc3366",
    ] {
        assert!(t.contains(certo), "faltou {certo}: {t}");
    }
}
