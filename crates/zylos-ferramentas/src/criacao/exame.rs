//! O exame do projeto antes de rodar o jogo (93.30): abre o que o jogo ainda não usou e acha
//! arquivo citado com o nome errado.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

pub(super) const ROTEIRO: &str = include_str!("exame.gd");
const MARCA: &str = "ZYLOS_AVISO ";

/// O que o exame disse da câmera e da luz.
pub(super) fn avisos(saida: &str) -> impl Iterator<Item = &str> {
    saida.lines().filter_map(|l| l.strip_prefix(MARCA))
}

#[derive(Default, Debug, PartialEq)]
pub(super) struct Citados {
    /// Maiúscula trocada: abre no Windows e quebra no jogo exportado.
    pub erros: Vec<String>,
    /// Arquivo que o roteiro abre e não existe; pode ser criado pelo próprio jogo.
    pub avisos: Vec<String>,
}

enum Achado {
    Certo,
    Trocado(String),
    Falta,
}

pub(super) fn arquivos_citados(projeto: &Path) -> Citados {
    static CITA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(load|change_scene_to_file)?\(?"res://([^"]+)""#).unwrap());
    let mut c = Citados::default();
    let arquivos = walkdir::WalkDir::new(projeto)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !(e.file_name().to_string_lossy().starts_with('.') || e.file_name() == "addons")
        })
        .flatten()
        .filter(|e| e.file_type().is_file());
    for e in arquivos {
        let ext = e.path().extension().unwrap_or_default();
        if !["gd", "tscn", "tres", "godot"].iter().any(|x| ext == *x) {
            continue;
        }
        let texto = std::fs::read_to_string(e.path()).unwrap_or_default();
        let nome = e
            .path()
            .strip_prefix(projeto)
            .unwrap_or(e.path())
            .to_string_lossy()
            .replace('\\', "/");
        for (n, linha) in texto.lines().enumerate() {
            if ext == "gd" && linha.trim_start().starts_with('#') {
                continue;
            }
            for cita in CITA.captures_iter(linha) {
                let onde = format!("{nome}:{}", n + 1);
                match procurar(projeto, &cita[2]) {
                    Achado::Certo => {}
                    Achado::Trocado(certo) => c.erros.push(format!(
                        "{onde}: o arquivo se chama res://{certo}, e não res://{}: no Windows \
                         abre, no jogo exportado não",
                        &cita[2]
                    )),
                    Achado::Falta if ext == "gd" && cita.get(1).is_some() => c
                        .avisos
                        .push(format!("{onde}: res://{} não existe.", &cita[2])),
                    Achado::Falta => {}
                }
            }
        }
    }
    c
}

/// Compara nome por nome, porque o Windows aceita maiúscula trocada.
fn procurar(projeto: &Path, citado: &str) -> Achado {
    let mut pasta = projeto.to_path_buf();
    let mut certo = Vec::new();
    for parte in citado.split('/').filter(|p| !p.is_empty()) {
        let nomes: Vec<String> = std::fs::read_dir(&pasta)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        let achado = nomes.iter().find(|n| *n == parte).or_else(|| {
            nomes
                .iter()
                .find(|n| n.to_lowercase() == parte.to_lowercase())
        });
        let Some(nome) = achado else {
            return Achado::Falta;
        };
        pasta.push(nome);
        certo.push(nome.clone());
    }
    let certo = certo.join("/");
    if certo == citado.replace("//", "/").trim_matches('/') {
        Achado::Certo
    } else {
        Achado::Trocado(certo)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_trocado_e_erro_e_arquivo_que_falta_e_aviso() {
        let pasta = tempfile::tempdir().unwrap();
        let p = pasta.path();
        std::fs::create_dir_all(p.join("Fases")).unwrap();
        std::fs::create_dir_all(p.join("addons/x")).unwrap();
        std::fs::write(p.join("Fases/dois.tscn"), "").unwrap();
        std::fs::write(p.join("addons/x/a.gd"), "load(\"res://nada.gd\")").unwrap();
        std::fs::write(
            p.join("main.gd"),
            "var a = load(\"res://Fases//dois.tscn\")\n# load(\"res://velho.gd\")\n\
             change_scene_to_file(\"res://fases/dois.tscn\")\nload(\"res://tres.tscn\")\n\
             var salvo = \"res://salvo.json\"\n",
        )
        .unwrap();
        let c = arquivos_citados(p);
        assert_eq!(c.erros.len(), 1, "{c:?}");
        assert!(c.erros[0].starts_with("main.gd:3: ") && c.erros[0].contains("res://Fases/dois"));
        assert_eq!(c.avisos, ["main.gd:4: res://tres.tscn não existe."]);
    }
}
