//! 93.3: `blender.criar` e `godot.rodar` com o Blender e o Godot de verdade. Sem o programa,
//! imprimem `pulando` e passam; com `ZYLOS_EXIGIR_CRIACAO=1` a falta vira falha.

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
    let texto = std::fs::read_to_string(&predefinicoes).unwrap();
    let separado = texto.replace("embed_pck=true", "embed_pck=false");
    assert_ne!(texto, separado);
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
    chamar(p, "godot.rodar", pedido).await.unwrap();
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
