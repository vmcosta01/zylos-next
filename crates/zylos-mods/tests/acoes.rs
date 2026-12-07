//! Testes de integração: comandos, ferramentas, status e desligar do `zylos-mods`.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::json;
use tempfile::tempdir;
use zylos_assinatura::Chave;
use zylos_mods::aprovacao::ARQUIVO_APROVACOES;
use zylos_mods::pacote::ler_pasta;
use zylos_mods::{
    desligados, nativo_ligado, nativos, Aprovacoes, Gerente, Opcoes, SemRede, ARQUIVO_DESLIGADOS,
};

const WASM_BYTES: &[u8] = include_bytes!("mods/guarda.wasm");
const MOD_TOML: &str = include_str!("../exemplos/guarda/mod.toml");

fn preparar_casa(casa: &Path) {
    let pasta_mod = casa.join("mods").join("guarda");
    fs::create_dir_all(&pasta_mod).expect("pasta do mod");
    fs::write(pasta_mod.join("mod.toml"), MOD_TOML).expect("mod.toml");
    fs::write(pasta_mod.join("mod.wasm"), WASM_BYTES).expect("mod.wasm");
    let pacote = ler_pasta(&pasta_mod).expect("pacote");
    let chave = Chave::gerar();
    zylos_assinatura::assinar_pasta(&pasta_mod, "guarda", 1, &chave).expect("assinar");
    fs::write(
        casa.join("mods-chaves.txt"),
        format!("{}\n", chave.publica_hex()),
    )
    .expect("chaves");
    let mut aprovacoes = Aprovacoes::do_arquivo(&casa.join(ARQUIVO_APROVACOES));
    aprovacoes.aprovar(&pacote).expect("aprovar");
}

fn gerente(casa: &Path) -> Gerente {
    let opcoes = Opcoes {
        casa: casa.to_path_buf(),
        projeto: None,
        modo_seguro: false,
        http: Arc::new(SemRede),
    };
    let (gerente, _avisos) = Gerente::carregar(opcoes);
    gerente
}

#[test]
fn lista_comando_oi_com_descricao() {
    let dir = tempdir().expect("tempdir");
    preparar_casa(dir.path());
    let gerente = gerente(dir.path());

    let comandos = gerente.comandos();
    assert_eq!(comandos.len(), 1, "deve haver exatamente 1 comando");
    let cmd = &comandos[0];
    assert_eq!(cmd.mod_nome, "guarda");
    assert_eq!(cmd.nome, "oi");
    assert_eq!(cmd.descricao, "Responde oi para o texto dado");
}

#[test]
fn roda_comando_com_e_sem_prefixo() {
    let dir = tempdir().expect("tempdir");
    preparar_casa(dir.path());
    let gerente = gerente(dir.path());

    assert_eq!(
        gerente.rodar_comando("/oi", "mundo").expect("com prefixo"),
        "oi, mundo"
    );
    assert_eq!(
        gerente.rodar_comando("oi", "mundo").expect("sem prefixo"),
        "oi, mundo"
    );
    assert_eq!(
        gerente
            .rodar_comando("/guarda:oi", "mundo")
            .expect("com modulo"),
        "oi, mundo"
    );
    assert!(
        gerente.rodar_comando("/nada", "").is_err(),
        "comando desconhecido deve dar Err"
    );
}

#[test]
fn lista_e_roda_ferramenta() {
    let dir = tempdir().expect("tempdir");
    preparar_casa(dir.path());
    let gerente = gerente(dir.path());

    let ferramentas = gerente.ferramentas();
    assert_eq!(ferramentas.len(), 1, "deve haver exatamente 1 ferramenta");
    let ferr = &ferramentas[0];
    assert_eq!(ferr.mod_nome, "guarda");
    assert_eq!(ferr.nome, "guarda.contar");
    assert!(ferr.usa_rede, "ferramenta do guarda declara rede");
    assert_eq!(ferr.esquema["type"], "object");

    let resposta = gerente
        .rodar_ferramenta("guarda", "guarda.contar", &json!({}))
        .expect("rodar ferramenta");
    let valor: serde_json::Value = serde_json::from_str(&resposta).expect("resposta valida");
    let eventos = valor["eventos"].as_u64().expect("eventos numerico");
    assert!(eventos >= 1, "eventos deve ser >= 1, foi {}", eventos);

    assert!(
        gerente
            .rodar_ferramenta("guarda", "x.y", &json!({}))
            .is_err(),
        "ferramenta desconhecida deve dar Err"
    );
}

#[test]
fn status_do_mod() {
    let dir = tempdir().expect("tempdir");
    preparar_casa(dir.path());
    let gerente = gerente(dir.path());

    let status = gerente.status();
    assert_eq!(status.len(), 1, "deve haver exatamente 1 status");
    let item = &status[0];
    assert_eq!(item.mod_nome, "guarda");
    assert!(
        item.texto.starts_with("guarda: ") && item.texto.ends_with(" eventos"),
        "texto inesperado: {}",
        item.texto
    );
}

#[test]
fn desligar_e_ligar() {
    let dir = tempdir().expect("tempdir");
    preparar_casa(dir.path());
    let gerente = gerente(dir.path());

    assert_eq!(gerente.lista().len(), 1, "mod carregado antes de desligar");

    gerente.desligar("guarda").expect("desligar");
    assert!(
        gerente.lista().is_empty(),
        "lista deve ficar vazia apos desligar"
    );
    assert!(
        desligados(dir.path()).contains("guarda"),
        "guarda deve constar em desligados"
    );

    let (gerente_novo, _avisos) = Gerente::carregar(Opcoes {
        casa: dir.path().to_path_buf(),
        projeto: None,
        modo_seguro: false,
        http: Arc::new(SemRede),
    });
    assert_eq!(
        gerente_novo.lista().len(),
        0,
        "novo gerente nao deve carregar mod desligado"
    );

    gerente.ligar("guarda").expect("ligar");
    let (_avisos, mudancas) = gerente.recarregar();
    assert_eq!(
        gerente.lista().len(),
        1,
        "mod deve voltar apos ligar e recarregar"
    );
    assert!(
        mudancas
            .iter()
            .any(|(nome, acao)| nome == "guarda" && *acao == "carregado"),
        "recarregar deve indicar guarda carregado"
    );
}

#[test]
fn nativos_desligaveis() {
    let dir = tempdir().expect("tempdir");
    let casa = dir.path();

    let lista = nativos(casa);
    assert_eq!(lista.len(), 5, "devem existir 5 nativos");
    for nativo in &lista {
        assert!(nativo.ligado, "nativo {} deveria estar ligado", nativo.nome);
    }

    fs::write(casa.join(ARQUIVO_DESLIGADOS), "nativo:lsp\n").expect("gravar desligados");

    assert!(!nativo_ligado(casa, "lsp"), "lsp foi desligado");
    assert!(nativo_ligado(casa, "memoria"), "memoria continua ligado");
}
