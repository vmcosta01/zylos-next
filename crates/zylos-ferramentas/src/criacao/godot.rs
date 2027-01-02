//! `godot.rodar`: examina o projeto, abre o jogo sem janela, joga, mostra os erros com a linha,
//! fotografa a tela e exporta.

use std::path::{Path, PathBuf};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_sandbox::executor::{caminho_simples, pasta_zylos_segura, ResultadoExecucao};

use super::{
    arquivo_novo, criado, falha_de_arquivo, impresso, invalido, mostrar, raiz, rodar,
    ultimas_linhas,
};
use super::{
    exame,
    jogadas::{self, Jogadas},
};
use crate::{arquivos, video, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Quadros por segundo da gravação de onde sai a foto. A física roda a 60 passos por segundo
/// e o Godot faz no máximo 8 por quadro: abaixo de 8 quadros, o jogo sairia em câmera lenta.
const QUADROS_DA_FOTO: u64 = 10;

/// Para onde o jogo pode ser exportado.
struct Alvo {
    plataforma: &'static str,
    extensoes: &'static [&'static str],
    /// O modelo de exportação que o Godot exige; o pacote não precisa.
    modelo: Option<&'static str>,
}

fn alvo(nome: &str) -> Option<Alvo> {
    let (plataforma, extensoes, modelo): (_, &[&str], _) = match nome {
        "windows" => (
            "Windows Desktop",
            &["exe"],
            Some("windows_release_x86_64.exe"),
        ),
        "linux" => ("Linux", &["x86_64"], Some("linux_release.x86_64")),
        "web" => ("Web", &["html"], Some("web_nothreads_release.zip")),
        "pacote" => ("Linux", &["zip", "pck"], None),
        _ => return None,
    };
    Some(Alvo {
        plataforma,
        extensoes,
        modelo,
    })
}

pub struct Godot {
    perfil: Perfil,
}

impl Godot {
    pub fn nova() -> Self {
        let mut perfil = Perfil::novo(
            "godot.rodar",
            "Roda um jogo do Godot desta máquina, sem janela, por alguns segundos, e devolve o que \
             ele imprimiu e os erros com arquivo e linha. Com `jogadas`, aperta as teclas e \
             confere o resultado: jogue antes de dizer que está pronto. Com `exportar`, gera também a versão \
             pronta; com `foto`, mostra a tela no último instante (só no Windows). Escreva antes \
             o projeto (project.godot, cenas .tscn e roteiros .gd). Para criar um jogo, leia antes a \
             skill `jogos-godot`.",
            json!({
                "type": "object",
                "properties": {
                    "projeto": { "type": "string", "description": "Pasta com o project.godot (padrão: a pasta da execução)" },
                    "segundos": { "type": "integer", "minimum": 1, "maximum": 60, "description": "Tempo de jogo a simular (padrão 5)" },
                    "jogadas": jogadas::esquema(),
                    "foto": { "type": "string", "description": "Imagem .png nova com a tela do jogo ao fim de `segundos`" },
                    "exportar": { "type": "string", "enum": ["windows", "linux", "web", "pacote"], "description": "pacote gera um .zip ou .pck que abre no Godot, sem precisar dos modelos de exportação" },
                    "saida": { "type": "string", "description": "Arquivo novo da exportação: .exe, .x86_64, .html, ou .zip e .pck no pacote" }
                },
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        );
        perfil.tempo_limite = Duration::from_secs(40 * 60);
        Self { perfil }
    }
}

#[async_trait]
impl Ferramenta for Godot {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let nome = a["projeto"].as_str().unwrap_or(".");
        let projeto = arquivos::resolver(&raiz, nome)?;
        if !projeto.join("project.godot").is_file() {
            return Err(invalido(format!("não achei o project.godot em {nome}")));
        }
        let segundos = match &a["segundos"] {
            Value::Null => 5,
            v => v
                .as_u64()
                .filter(|s| (1..=60).contains(s))
                .ok_or_else(|| invalido("`segundos` precisa ser de 1 a 60"))?,
        };
        let jogadas = Jogadas::ler(&a["jogadas"])?;
        let exportar = match (a["exportar"].as_str(), a["saida"].as_str()) {
            (None, None) => None,
            (Some(para), Some(saida)) => {
                let alvo =
                    alvo(para).ok_or_else(|| invalido(format!("não sei exportar para {para}")))?;
                let destino = arquivo_novo(&raiz, saida, alvo.extensoes)?;
                Some((alvo, saida, caminho_simples(&destino)))
            }
            _ => return Err(invalido("`exportar` e `saida` vão juntos")),
        };
        let foto = match a["foto"].as_str() {
            None => None,
            // No Linux, a janela exigiria abrir ao jogo os soquetes do sistema, por onde ele
            // sairia do sandbox.
            Some(_) if !cfg!(windows) => {
                return Err(invalido(
                    "a `foto` do jogo só sai no Windows: rode sem ela para ver os erros",
                ))
            }
            Some(foto) => Some((foto, arquivo_novo(&raiz, foto, &["png"])?)),
        };
        let original = video::achar("godot")
            .or_else(|| video::achar("godot4"))
            .ok_or_else(|| {
                ErroFerramenta::falhou(
                    "Godot não encontrado: baixe de https://godotengine.org/download e aponte \
                     ZYLOS_GODOT para o executável",
                )
            })?;

        // O Godot grava temporários e preferências em pastas que o sandbox fecha. Com `_sc_`
        // ao lado do executável ele usa `editor_data/` ali mesmo.
        let casa = tempfile::Builder::new()
            .prefix("godot-")
            .tempdir_in(pasta_zylos_segura(&raiz).map_err(falha_de_arquivo)?)
            .map_err(falha_de_arquivo)?;
        let copia = casa
            .path()
            .join(if cfg!(windows) { "godot.exe" } else { "godot" });
        std::fs::copy(&original, &copia)
            .and_then(|_| std::fs::write(casa.path().join("_sc_"), ""))
            .map_err(falha_de_arquivo)?;

        let _vaga = crate::fundo::vaga_pesada("godot.rodar".into(), ctx).await?;
        let passo = |argumentos: &[&str]| {
            let mut args = vec!["--path".into(), caminho_simples(&projeto).into()];
            args.extend(argumentos.iter().map(Into::into));
            rodar(&copia, args, &raiz, 10, 4)
        };
        let r = passo(&["--headless", "--import"]).await?;
        if r.codigo_saida != 0 {
            return Err(falhou("a importação", &r));
        }
        let mut avisos = String::new();
        let citados = exame::arquivos_citados(&projeto);
        if !citados.erros.is_empty() {
            return Err(ErroFerramenta::falhou(format!(
                "o exame do projeto deu erro:\n{}",
                citados.erros.join("\n")
            )));
        }
        let roteiro = casa.path().join("exame.gd");
        std::fs::write(&roteiro, exame::ROTEIRO).map_err(falha_de_arquivo)?;
        let roteiro = caminho_simples(&roteiro);
        let r = passo(&[
            "--headless",
            "--fixed-fps",
            "60",
            "--quit-after",
            "600",
            "--script",
            &roteiro,
        ])
        .await?;
        conferir("o exame do projeto", &r)?;
        for aviso in exame::avisos(&r.saida).chain(citados.avisos.iter().map(String::as_str)) {
            avisos.push_str(&format!("\nAviso: {aviso}"));
        }

        let (jogo, feito) = match &jogadas {
            None => {
                let quadros = (segundos * 60).to_string();
                let jogo =
                    passo(&["--headless", "--fixed-fps", "60", "--quit-after", &quadros]).await?;
                conferir("o jogo", &jogo)?;
                (jogo, format!("O jogo rodou {segundos} s sem erro."))
            }
            Some(jogadas) => {
                let args = jogadas.preparar(casa.path())?;
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                let jogo = passo(&args).await?;
                conferir("o jogo", &jogo)?;
                let feito = jogadas.resultado(&jogo)?;
                (jogo, feito)
            }
        };

        let mut tela = None;
        if let Some((relativo, destino)) = &foto {
            let pasta = casa.path().join("foto");
            std::fs::create_dir(&pasta).map_err(falha_de_arquivo)?;
            let gravacao = caminho_simples(&pasta.join("q.png"));
            let quadros = (segundos * QUADROS_DA_FOTO).to_string();
            let fps = QUADROS_DA_FOTO.to_string();
            // A janela abre fora da área visível, para não atrapalhar quem usa o computador.
            let mut args = vec![
                "--windowed",
                "--position",
                "-20000,-20000",
                "--audio-driver",
                "Dummy",
                "--fixed-fps",
                &fps,
                "--quit-after",
                &quadros,
                "--write-movie",
                &gravacao,
            ];
            let mut r = passo(&args).await?;
            let mut ultimo = ultimo_quadro(&pasta);
            if ultimo.is_none() {
                // Placa ou driver que não abre preso: desenha pelo Direct3D 11, mais simples.
                args.extend([
                    "--rendering-method",
                    "gl_compatibility",
                    "--rendering-driver",
                    "opengl3_angle",
                ]);
                r = passo(&args).await?;
                ultimo = ultimo_quadro(&pasta);
            }
            match ultimo {
                Some(quadro) => {
                    let png = std::fs::read(quadro).map_err(falha_de_arquivo)?;
                    std::fs::write(destino, &png).map_err(falha_de_arquivo)?;
                    avisos.push_str(&format!(" Foto em {relativo}."));
                    if de_uma_cor_so(&png) {
                        avisos.push_str(
                            " A tela saiu toda de uma cor só: confira a câmera, a luz e a \
                             posição dos objetos.",
                        );
                    }
                    tela = Some(png);
                }
                None => avisos.push_str(&format!(
                    " A foto não saiu, mas o jogo rodou: {}",
                    ultimas_linhas(&r)
                )),
            }
        }
        if sem_jolt(&projeto) {
            avisos.push_str(
                "\nO jogo tem física 3D e não escolheu o motor. Para usar o Jolt, mais estável e já \
                 dentro do Godot, ponha no project.godot, na seção [physics]: \
                 3d/physics_engine=\"Jolt Physics\"",
            );
        }

        if let Some((alvo, saida, destino)) = &exportar {
            if let Some(modelo) = alvo.modelo {
                let r = passo(&["--headless", "--version"]).await?;
                let versao = r.saida.trim();
                let versao = versao.split_once(".official").map_or(versao, |(v, _)| v);
                copiar_modelo(modelo, versao, casa.path())?;
            }
            let presets = format!("{nome}/export_presets.cfg");
            let predefinicao = garantir_predefinicao(&arquivos::resolver(&raiz, &presets)?, alvo)?;
            let modo = match alvo.modelo {
                Some(_) => "--export-release",
                None => "--export-pack",
            };
            let r = passo(&["--headless", modo, &predefinicao, destino]).await?;
            conferir("a exportação", &r)?;
            let pronto = criado(&raiz, saida).ok_or_else(|| falhou("a exportação", &r))?;
            // O sandbox não deixa o Godot marcar o jogo como executável.
            if cfg!(unix) && alvo.plataforma == "Linux" && alvo.modelo.is_some() {
                marcar_executavel(&pronto).map_err(falha_de_arquivo)?;
            }
            if alvo.plataforma == ESTE_SISTEMA && alvo.modelo.is_some() {
                abrir_longe(&pronto, casa.path(), &raiz).await?;
                avisos.push_str(" A versão exportada abriu numa pasta vazia.");
            }
        }
        let exportado = match a["saida"].as_str() {
            Some(s) => format!(" Exportado em {s}."),
            None => String::new(),
        };
        let mut saida = Saida::texto(format!(
            "{feito}{exportado}{avisos}{}",
            impresso(&jogadas::sem_marca(&jogo.saida), &["Godot Engine v"])
        ))
        .com_dados(json!({ "segundos": segundos, "saida": a["saida"], "foto": a["foto"] }));
        if let Some(png) = tela {
            mostrar(&mut saida, &png);
        }
        Ok(saida)
    }
}

const ESTE_SISTEMA: &str = if cfg!(windows) {
    "Windows Desktop"
} else {
    "Linux"
};

/// Abre a versão pronta fora do projeto, para pegar o arquivo que ficou para trás.
async fn abrir_longe(pronto: &Path, casa: &Path, raiz: &Path) -> Result<(), ErroFerramenta> {
    let longe = casa.join("longe");
    std::fs::create_dir(&longe).map_err(falha_de_arquivo)?;
    let destino = longe.join(pronto.file_name().unwrap_or_default());
    std::fs::copy(pronto, &destino).map_err(falha_de_arquivo)?;
    // Sem o pacote embutido, o Godot põe um .pck com o mesmo nome ao lado.
    let pacote = pronto.with_extension("pck");
    if pacote.is_file() {
        std::fs::copy(pacote, destino.with_extension("pck")).map_err(falha_de_arquivo)?;
    }
    let args = ["--headless", "--fixed-fps", "60", "--quit-after", "180"];
    let r = rodar(&destino, args.map(Into::into).into(), raiz, 5, 4).await?;
    match r.codigo_saida {
        0 => Ok(()),
        _ => Err(falhou("a versão exportada, aberta numa pasta vazia,", &r)),
    }
}

/// A gravação sai em q00000000.png, q00000001.png... `file_type` não segue atalho.
fn ultimo_quadro(pasta: &Path) -> Option<PathBuf> {
    std::fs::read_dir(pasta)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "png"))
        .max()
}

fn de_uma_cor_so(png: &[u8]) -> bool {
    image::load_from_memory(png).is_ok_and(|i| {
        let i = i.to_rgb8();
        let mut pontos = i.pixels();
        let primeiro = pontos.next();
        pontos.all(|p| Some(p) == primeiro)
    })
}

/// O projeto usa corpos 3D e deixou o motor de física no antigo, que é o padrão do Godot para
/// projeto escrito à mão.
fn sem_jolt(projeto: &Path) -> bool {
    let ler = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    if ler(&projeto.join("project.godot")).contains("3d/physics_engine") {
        return false;
    }
    walkdir::WalkDir::new(projeto)
        .into_iter()
        .filter_entry(|e| e.file_name() != ".godot" && e.file_name() != "addons")
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter(|e| {
            let ext = e.path().extension().unwrap_or_default();
            ext == "tscn" || ext == "gd"
        })
        .any(|e| ler(e.path()).contains("Body3D"))
}

#[cfg(unix)]
fn marcar_executavel(p: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn marcar_executavel(_: &Path) -> std::io::Result<()> {
    Ok(())
}

fn falhou(etapa: &str, r: &ResultadoExecucao) -> ErroFerramenta {
    ErroFerramenta::falhou(format!("{etapa} falhou:\n{}", ultimas_linhas(r)))
}

fn conferir(etapa: &str, r: &ResultadoExecucao) -> Result<(), ErroFerramenta> {
    let erros = erros_do_jogo(&r.erros);
    if !erros.is_empty() {
        return Err(ErroFerramenta::falhou(format!(
            "{etapa} deu erro:\n{}",
            erros.join("\n")
        )));
    }
    match r.codigo_saida {
        0 => Ok(()),
        _ => Err(falhou(etapa, r)),
    }
}

/// O Godot sai com código 0 mesmo com erro de roteiro. Conta o que cita o projeto
/// (`res://`); o resto é ruído do próprio Godot, que reclama da rede fechada.
fn erros_do_jogo(texto: &str) -> Vec<String> {
    let mut erros: Vec<String> = Vec::new();
    let mut linhas = texto.lines().peekable();
    while let Some(linha) = linhas.next() {
        let (roteiro, mensagem) = match linha.split_once("ERROR: ") {
            Some(("SCRIPT ", m)) => (true, m),
            Some(("" | "USER ", m)) => (false, m),
            _ => continue,
        };
        let onde = linhas
            .peek()
            .and_then(|l| l.trim_start().strip_prefix("at: "))
            .and_then(|l| l.split_once("(res://"))
            .map(|(_, l)| l.trim_end_matches(')'));
        let erro = match onde {
            Some(onde) => format!("{onde}: {mensagem}"),
            // Com o project.godot estragado, o jogo abre sem as teclas e sem aviso no código de saída.
            None if mensagem.contains("project.godot' at line") => {
                let resto = mensagem
                    .rsplit_once("project.godot' at line ")
                    .map_or(mensagem, |(_, m)| m);
                match resto.split_once(':') {
                    Some((linha, m)) => format!("project.godot:{linha}:{m}"),
                    None => mensagem.to_string(),
                }
            }
            None if roteiro || mensagem.contains("res://") => mensagem.to_string(),
            None => continue,
        };
        if !erros.contains(&erro) {
            erros.push(erro);
        }
    }
    erros
}

/// O nome da primeira predefinição de exportação daquela plataforma.
fn predefinicao(texto: &str, plataforma: &str) -> Option<String> {
    let (mut nome, mut da_plataforma) = (None, false);
    for linha in texto.lines().map(str::trim) {
        if linha.starts_with('[') {
            (nome, da_plataforma) = (None, false);
        } else if let Some(v) = linha.strip_prefix("name=") {
            nome = Some(v.trim_matches('"').to_string());
        } else if let Some(v) = linha.strip_prefix("platform=") {
            da_plataforma = v.trim_matches('"') == plataforma;
        }
        if da_plataforma && nome.is_some() {
            return nome;
        }
    }
    None
}

fn garantir_predefinicao(arquivo: &Path, alvo: &Alvo) -> Result<String, ErroFerramenta> {
    let mut texto = match std::fs::read_to_string(arquivo) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        lido => lido.map_err(falha_de_arquivo)?,
    };
    let plataforma = alvo.plataforma;
    if let Some(nome) = predefinicao(&texto, plataforma) {
        return Ok(nome);
    }
    // O Godot lê preset.0, preset.1... e para no primeiro número que faltar.
    let n = (0..)
        .find(|n| !texto.contains(&format!("[preset.{n}]")))
        .unwrap_or(0);
    let nome = format!("zylos {plataforma}");
    let junto = match plataforma {
        "Web" => "",
        _ => "binary_format/embed_pck=true\n",
    };
    texto.push_str(&format!(
        "\n[preset.{n}]\n\nname=\"{nome}\"\nplatform=\"{plataforma}\"\nrunnable=true\n\
         export_filter=\"all_resources\"\ninclude_filter=\"\"\nexclude_filter=\"\"\n\
         export_path=\"\"\n\n[preset.{n}.options]\n\n{junto}"
    ));
    std::fs::write(arquivo, texto).map_err(falha_de_arquivo)?;
    Ok(nome)
}

fn copiar_modelo(modelo: &str, versao: &str, casa: &Path) -> Result<(), ErroFerramenta> {
    let em = Path::new("export_templates").join(versao);
    let origem = dados_do_godot().map(|d| d.join(&em).join(modelo));
    let Some(origem) = origem.filter(|o| o.is_file()) else {
        return Err(ErroFerramenta::falhou(format!(
            "faltam os modelos de exportação do Godot {versao}: abra o Godot e baixe em Editor > \
             Gerenciar modelos de exportação, ou use exportar \"pacote\""
        )));
    };
    let destino = casa.join("editor_data").join(em);
    std::fs::create_dir_all(&destino)
        .and_then(|()| std::fs::copy(origem, destino.join(modelo)))
        .map_err(falha_de_arquivo)?;
    Ok(())
}

fn dados_do_godot() -> Option<PathBuf> {
    let casa = |v: &str| std::env::var_os(v).map(PathBuf::from);
    if cfg!(windows) {
        Some(casa("APPDATA")?.join("Godot"))
    } else if cfg!(target_os = "macos") {
        Some(casa("HOME")?.join("Library/Application Support/Godot"))
    } else {
        Some(casa("HOME")?.join(".local/share/godot"))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn erros_trazem_arquivo_e_linha_sem_o_ruido_da_rede() {
        let texto = r#"ERROR: Condition "_sock == -1" is true. Returning: FAILED
   at: _inet_open (drivers/unix/net_socket_unix.cpp:288)
SCRIPT ERROR: Invalid call. Nonexistent function 'foo' in base 'Nil'.
          at: _ready (res://main.gd:5)
          GDScript backtrace (most recent call first):
              [0] _ready (res://main.gd:5)
SCRIPT ERROR: Invalid call. Nonexistent function 'foo' in base 'Nil'.
          at: _ready (res://main.gd:5)
ERROR: Failed to load script "res://b.gd" with error "Parse error".
   at: load (modules/gdscript/gdscript.cpp:3022)
"#;
        assert_eq!(
            erros_do_jogo(texto),
            [
                "main.gd:5: Invalid call. Nonexistent function 'foo' in base 'Nil'.",
                "Failed to load script \"res://b.gd\" with error \"Parse error\".",
            ]
        );
        let texto = "ERROR: Error parsing '/x/project.godot' at line 23: Expected ':' File might be corrupted.\n   at: _load_settings_text (core/config/project_settings.cpp:978)\n";
        assert_eq!(
            erros_do_jogo(texto),
            ["project.godot:23: Expected ':' File might be corrupted."]
        );
    }

    #[test]
    fn avisa_do_jolt_so_com_corpo_3d_e_sem_escolha() {
        let pasta = tempfile::tempdir().unwrap();
        let por = |nome: &str, texto: &str| std::fs::write(pasta.path().join(nome), texto).unwrap();
        por("project.godot", "config_version=5\n");
        por("a.gd", "extends Node3D\n");
        assert!(!sem_jolt(pasta.path()));
        por("a.tscn", "[node name=\"Bola\" type=\"RigidBody3D\"]\n");
        assert!(sem_jolt(pasta.path()));
        por(
            "project.godot",
            "[physics]\n3d/physics_engine=\"Jolt Physics\"\n",
        );
        assert!(!sem_jolt(pasta.path()));
    }

    #[test]
    fn foto_e_o_ultimo_quadro_e_tela_lisa_e_notada() {
        let pasta = tempfile::tempdir().unwrap();
        assert_eq!(ultimo_quadro(pasta.path()), None);
        let mut imagem = image::RgbImage::new(4, 4);
        for nome in ["q00000001.png", "q00000010.png", "q00000009.png"] {
            imagem.save(pasta.path().join(nome)).unwrap();
        }
        std::fs::write(pasta.path().join("q.wav"), "").unwrap();
        let ultimo = ultimo_quadro(pasta.path()).unwrap();
        assert!(ultimo.ends_with("q00000010.png"));
        assert!(de_uma_cor_so(&std::fs::read(&ultimo).unwrap()));
        imagem.put_pixel(3, 3, image::Rgb([9, 0, 0]));
        imagem.save(&ultimo).unwrap();
        assert!(!de_uma_cor_so(&std::fs::read(&ultimo).unwrap()));
    }

    #[test]
    fn predefinicao_e_a_da_plataforma() {
        let texto = "[preset.0]\nname=\"Site\"\nplatform=\"Web\"\n[preset.0.options]\n[preset.1]\nname=\"PC\"\nplatform=\"Windows Desktop\"\n";
        assert_eq!(
            predefinicao(texto, "Windows Desktop").as_deref(),
            Some("PC")
        );
        assert_eq!(predefinicao(texto, "Linux"), None);
    }
}
