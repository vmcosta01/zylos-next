//! 93.2: `video.editar` com o FFmpeg de verdade, em vídeos gerados aqui.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};
use zylos_ferramentas::video::{achar, todas};
use zylos_ferramentas::{Contexto, ErroFerramenta, Saida};

struct Mesa(tempfile::TempDir);

impl Mesa {
    /// Sem FFmpeg na máquina não há o que testar.
    fn nova() -> Option<Self> {
        if achar("ffmpeg").is_none() || achar("ffprobe").is_none() {
            eprintln!("ffmpeg não encontrado, pulando");
            return None;
        }
        Some(Self(tempfile::tempdir().unwrap()))
    }

    fn em(&self, nome: &str) -> PathBuf {
        self.0.path().join(nome)
    }

    fn ffmpeg(&self, args: &[&str]) -> Vec<u8> {
        let s = Command::new(achar("ffmpeg").unwrap())
            .args(["-loglevel", "error", "-nostdin", "-y"])
            .args(args)
            .current_dir(self.0.path())
            .output()
            .unwrap();
        assert!(s.status.success(), "{}", String::from_utf8_lossy(&s.stderr));
        s.stdout
    }

    fn video(&self, nome: &str, segundos: u32, tamanho: &str, som: bool) {
        let imagem = format!("testsrc=duration={segundos}:size={tamanho}:rate=25");
        let tom = format!("sine=duration={segundos}");
        let mut args = vec!["-f", "lavfi", "-i", &imagem];
        if som {
            args.extend(["-f", "lavfi", "-i", &tom]);
        }
        args.extend(["-pix_fmt", "yuv420p", nome]);
        self.ffmpeg(&args);
    }

    fn som(&self, nome: &str, segundos: u32) {
        let tom = format!("sine=frequency=880:duration={segundos}");
        self.ffmpeg(&["-f", "lavfi", "-i", &tom, nome]);
    }

    /// Um quadro como imagem crua, para comparar.
    fn quadro(&self, nome: &str, segundo: &str) -> Vec<u8> {
        let fim = ["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "gray", "-"];
        self.ffmpeg(&[&["-ss", segundo, "-i", nome], &fim[..]].concat())
    }

    /// Chama a ferramenta e confere que as entradas não mudaram e nada ficou pela metade.
    async fn editar(&self, a: Value) -> Result<Saida, ErroFerramenta> {
        let antes = retrato(self.0.path());
        let ctx = Contexto {
            pasta_trabalho: Some(self.0.path().to_path_buf()),
            ..Default::default()
        };
        let f = todas()
            .into_iter()
            .find(|f| f.perfil().nome == "video.editar")
            .unwrap();
        let r = f.executar(a, &ctx).await;
        let depois = retrato(self.0.path());
        for (nome, bytes) in &antes {
            let agora = depois.iter().find(|(n, _)| n == nome);
            assert!(agora.is_some_and(|(_, b)| b == bytes), "{nome} mudou");
        }
        assert_eq!(depois.len(), antes.len() + usize::from(r.is_ok()));
        r
    }
}

fn retrato(pasta: &Path) -> Vec<(String, Vec<u8>)> {
    std::fs::read_dir(pasta)
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| (p.display().to_string(), std::fs::read(&p).unwrap()))
        .collect()
}

/// Duração, tamanho e tipo das faixas, medidos por fora.
fn medir(p: PathBuf) -> (f64, String, String) {
    let s = Command::new(achar("ffprobe").unwrap())
        .args([
            "-v",
            "error",
            "-of",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(p)
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&s.stdout).unwrap();
    let faixas = v["streams"].as_array().unwrap();
    let tipos: Vec<&str> = faixas
        .iter()
        .map(|f| f["codec_type"].as_str().unwrap())
        .collect();
    (
        v["format"]["duration"].as_str().unwrap().parse().unwrap(),
        format!("{}x{}", faixas[0]["width"], faixas[0]["height"]),
        tipos.join(" "),
    )
}

fn perto(a: f64, b: f64) {
    assert!((a - b).abs() < 0.15, "esperava {b} s, veio {a} s");
}

#[tokio::test]
async fn corta_o_trecho_pedido() {
    let Some(m) = Mesa::nova() else { return };
    // O nome tem tudo o que atrapalharia num filtro ou num terminal.
    let nome = "férias, 'praia' 1%.mp4";
    m.video(nome, 5, "320x240", true);
    let a = json!({ "operacao": "cortar", "entradas": [nome], "saida": "c.mp4", "inicio": 1, "fim": 3 });
    let s = m.editar(a).await.unwrap();
    let (d, tamanho, faixas) = medir(m.em("c.mp4"));
    perto(d, 2.0);
    assert_eq!(
        (tamanho.as_str(), faixas.as_str()),
        ("320x240", "video audio")
    );
    assert_eq!(s.dados.unwrap()["info"]["tem_audio"], true);
    let a = json!({ "operacao": "cortar", "entradas": [nome], "saida": "d.mp4", "inicio": 6 });
    assert!(m.editar(a).await.is_err());
}

#[tokio::test]
async fn junta_tamanhos_diferentes_e_completa_o_som() {
    let Some(m) = Mesa::nova() else { return };
    m.video("a.mp4", 2, "320x240", true);
    m.video("b.mkv", 3, "200x300", false);
    let a = json!({ "operacao": "juntar", "entradas": ["a.mp4", "b.mkv"], "saida": "j.mp4" });
    m.editar(a).await.unwrap();
    let (d, tamanho, faixas) = medir(m.em("j.mp4"));
    perto(d, 5.0);
    assert_eq!(
        (tamanho.as_str(), faixas.as_str()),
        ("320x240", "video audio")
    );
    let a = json!({ "operacao": "juntar", "entradas": ["b.mkv", "b.mkv"], "saida": "k.webm" });
    m.editar(a).await.unwrap();
    assert_eq!(medir(m.em("k.webm")).2, "video");
}

#[tokio::test]
async fn legenda_desenhada_ou_em_faixa() {
    let Some(m) = Mesa::nova() else { return };
    m.video("v.mp4", 4, "320x240", true);
    let srt = "1\n00:00:02,000 --> 00:00:04,000\nAção\n";
    let latin1: Vec<u8> = srt.chars().map(|c| c as u8).collect();
    std::fs::write(m.em("l, 'x'.srt"), latin1).unwrap();
    let pedido = |saida: &str, fixa: bool| json!({ "operacao": "legendar", "entradas": ["v.mp4"], "legenda": "l, 'x'.srt", "fixa": fixa, "saida": saida });
    m.editar(pedido("f.mp4", true)).await.unwrap();
    // Recodificar mexe em cada ponto da imagem um pouco; a letra branca mexe muito em alguns.
    let muito = |s: &str| {
        let (x, y) = (m.quadro("v.mp4", s), m.quadro("f.mp4", s));
        x.iter()
            .zip(&y)
            .filter(|(a, b)| a.abs_diff(**b) > 90)
            .count()
    };
    assert!(
        muito("3") > muito("1") + 50,
        "{} e {}",
        muito("3"),
        muito("1")
    );
    for saida in ["s.mp4", "s.mkv", "s.webm"] {
        m.editar(pedido(saida, false)).await.unwrap();
        assert_eq!(medir(m.em(saida)).2, "video audio subtitle", "{saida}");
    }
    let texto = m.ffmpeg(&["-i", "s.mkv", "-map", "0:s:0", "-f", "srt", "-"]);
    assert!(String::from_utf8(texto).unwrap().contains("Ação"));
}

#[tokio::test]
async fn som_novo_fica_com_a_duracao_do_video() {
    let Some(m) = Mesa::nova() else { return };
    m.video("v.mp4", 4, "320x240", true);
    m.video("mudo.mp4", 3, "320x240", false);
    m.som("curto.mp3", 1);
    m.som("longo.mp3", 9);
    for (n, (video, som, misturar, duracao)) in [
        ("v.mp4", "curto.mp3", false, 4.0),
        ("v.mp4", "longo.mp3", true, 4.0),
        ("mudo.mp4", "curto.mp3", true, 3.0),
    ]
    .into_iter()
    .enumerate()
    {
        let saida = format!("t{n}.mp4");
        let a = json!({ "operacao": "trocar_som", "entradas": [video], "som": som, "misturar": misturar, "saida": saida });
        m.editar(a).await.unwrap();
        let (d, _, faixas) = medir(m.em(&saida));
        perto(d, duracao);
        assert_eq!(faixas, "video audio");
    }
}

#[tokio::test]
async fn converte_formato_e_tamanho() {
    let Some(m) = Mesa::nova() else { return };
    m.video("v.mp4", 2, "320x240", true);
    for (saida, tamanho, esperado, faixas) in [
        ("a.webm", json!({}), "320x240", "video audio"),
        ("b.gif", json!({ "largura": 160 }), "160x120", "video"),
        ("c.mov", json!({ "altura": 120 }), "160x120", "video audio"),
        (
            "d.mp4",
            json!({ "largura": 200, "altura": 300 }),
            "200x300",
            "video audio",
        ),
        ("e.mp3", json!({}), "nullxnull", "audio"),
        ("f.wav", json!({}), "nullxnull", "audio"),
    ] {
        let mut a = json!({ "operacao": "converter", "entradas": ["v.mp4"], "saida": saida });
        a.as_object_mut()
            .unwrap()
            .extend(tamanho.as_object().unwrap().clone());
        m.editar(a).await.unwrap();
        let (d, t, f) = medir(m.em(saida));
        perto(d, 2.0);
        assert_eq!((t.as_str(), f.as_str()), (esperado, faixas), "{saida}");
    }
}

#[tokio::test]
async fn pedido_errado_nao_cria_nada() {
    let Some(m) = Mesa::nova() else { return };
    m.video("v.mp4", 1, "320x240", true);
    std::fs::write(m.em("texto.mp4"), "não é vídeo").unwrap();
    // Uma lista de reprodução disfarçada faria o FFmpeg abrir outro arquivo do computador.
    let lista = format!("#EXTM3U\n#EXTINF:1,\n{}\n", m.em("v.mp4").display());
    std::fs::write(m.em("lista.m3u8"), lista).unwrap();
    for (a, trecho) in [
        (
            json!({ "operacao": "cortar", "entradas": ["v.mp4"], "saida": "v.mp4" }),
            "já existe",
        ),
        (
            json!({ "operacao": "cortar", "entradas": ["v.mp4"], "saida": "../x.mp4" }),
            "",
        ),
        (
            json!({ "operacao": "cortar", "entradas": ["../v.mp4"], "saida": "x.mp4" }),
            "",
        ),
        (
            json!({ "operacao": "cortar", "entradas": ["nada.mp4"], "saida": "x.mp4" }),
            "não encontrado",
        ),
        (
            json!({ "operacao": "cortar", "entradas": ["texto.mp4"], "saida": "x.mp4" }),
            "",
        ),
        (
            json!({ "operacao": "converter", "entradas": ["texto.mp4"], "saida": "x.mp4" }),
            "não conseguiu",
        ),
        (
            json!({ "operacao": "converter", "entradas": ["lista.m3u8"], "saida": "x.mp4" }),
            "não conseguiu",
        ),
        (
            json!({ "operacao": "cortar", "entradas": ["v.mp4"], "saida": "x.mp4", "som": "a.mp3" }),
            "`som` não vale",
        ),
        (
            json!({ "operacao": "cortar", "entradas": ["v.mp4"], "saida": "x.gif" }),
            "gif",
        ),
        (
            json!({ "operacao": "juntar", "entradas": ["v.mp4"], "saida": "x.mp4" }),
            "2 a 20",
        ),
        (
            json!({ "operacao": "converter", "entradas": ["v.mp4"], "saida": "x.mp4", "largura": 101 }),
            "par",
        ),
        (
            json!({ "operacao": "converter", "entradas": ["v.mp4"], "saida": "x.mp3", "largura": 100 }),
            "só de som",
        ),
        (
            json!({ "operacao": "cortar", "entradas": ["v.mp4", 42], "saida": "x.mp4" }),
            "lista de caminhos",
        ),
        (
            json!({ "operacao": "cortar", "entradas": ["v.mp4"], "saida": "x.mp4", "inicio": "5" }),
            "em segundos",
        ),
        (
            json!({ "operacao": "trocar_som", "entradas": ["v.mp4"], "saida": "x.mp4", "som": "v.mp4", "misturar": "false" }),
            "true ou false",
        ),
    ] {
        let e = m.editar(a.clone()).await.unwrap_err().to_string();
        assert!(e.contains(trecho), "{a}: {e}");
    }
}
