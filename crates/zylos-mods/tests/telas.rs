//! Testes de integração de telas, temas e estilos do crate `zylos-mods`.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::json;
use tempfile::tempdir;
use zylos_assinatura::Chave;
use zylos_mods::aprovacao::ARQUIVO_APROVACOES;
use zylos_mods::pacote::ler_pasta;
use zylos_mods::tela::{Bloco, Tela};
use zylos_mods::{Aprovacoes, EstiloMod, Gerente, Opcoes, SemRede, TelaMod, TemaMod};

const WASM_BYTES: &[u8] = include_bytes!("mods/guarda.wasm");
const MOD_TOML: &str = include_str!("../exemplos/guarda/mod.toml");
const TEMA: &str = include_str!("../exemplos/guarda/temas/noite.toml");
const ESTILO: &str = include_str!("../exemplos/guarda/estilos/curto.md");

/// Escreve a pasta do mod `guarda` dentro da casa (copia temas e estilos também).
fn preparar_pasta_mod(casa: &Path) {
    let pasta_mod = casa.join("mods").join("guarda");
    fs::create_dir_all(pasta_mod.join("temas")).expect("temas");
    fs::create_dir_all(pasta_mod.join("estilos")).expect("estilos");
    fs::write(pasta_mod.join("mod.toml"), MOD_TOML).expect("mod.toml");
    fs::write(pasta_mod.join("mod.wasm"), WASM_BYTES).expect("mod.wasm");
    fs::write(pasta_mod.join("temas/noite.toml"), TEMA).expect("tema");
    fs::write(pasta_mod.join("estilos/curto.md"), ESTILO).expect("estilo");
}

/// Assina a pasta do mod e aprova o pacote com uma chave nova.
fn assinar_e_aprovar(casa: &Path) {
    let pasta_mod = casa.join("mods").join("guarda");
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

fn preparar_casa(casa: &Path) {
    preparar_pasta_mod(casa);
    assinar_e_aprovar(casa);
}

fn carregar_gerente(casa: &Path) -> Gerente {
    let (gerente, avisos) = Gerente::carregar(Opcoes {
        casa: casa.to_path_buf(),
        projeto: None,
        modo_seguro: false,
        http: Arc::new(SemRede),
    });
    assert!(avisos.is_empty(), "avisos inesperados: {:?}", avisos);
    gerente
}

#[test]
fn painel_do_guarda() {
    let casa = tempdir().expect("casa temporária");
    preparar_casa(casa.path());
    let gerente = carregar_gerente(casa.path());

    let telas: Vec<TelaMod> = gerente.telas("painel", &json!({}));
    assert_eq!(telas.len(), 1, "esperava uma tela");
    let tela_mod = &telas[0];
    assert_eq!(tela_mod.mod_nome, "guarda");
    assert_eq!(tela_mod.lugar, "painel");
    let tela: &Tela = &tela_mod.tela;
    assert_eq!(tela.titulo, "Guarda");
    assert_eq!(tela.blocos.len(), 3, "esperava 3 blocos");

    match &tela.blocos[1] {
        Bloco::Progresso { rotulo, maximo, .. } => {
            assert_eq!(rotulo, "até 100 eventos");
            assert!(
                (maximo - 100.0).abs() < f64::EPSILON,
                "máximo deveria ser 100.0"
            );
        }
        outro => panic!("2º bloco deveria ser Progresso, foi {:?}", outro),
    }

    match &tela.blocos[2] {
        Bloco::Botoes { botoes } => {
            assert_eq!(botoes.len(), 1, "esperava 1 botão");
            assert_eq!(botoes[0].rotulo, "Zerar");
            assert_eq!(botoes[0].acao, "zerar");
        }
        outro => panic!("3º bloco deveria ser Botoes, foi {:?}", outro),
    }
}

#[test]
fn faixa_sem_permissao_fica_vazia() {
    let casa = tempdir().expect("casa temporária");
    preparar_casa(casa.path());
    let gerente = carregar_gerente(casa.path());

    let telas = gerente.telas("faixa", &json!({}));
    assert!(telas.is_empty(), "faixa não é permitida, deveria ser vazio");
    let telas = gerente.telas("qualquer", &json!({}));
    assert!(telas.is_empty(), "lugar desconhecido, deveria ser vazio");
}

#[test]
fn botao_zerar() {
    let casa = tempdir().expect("casa temporária");
    preparar_casa(casa.path());
    let gerente = carregar_gerente(casa.path());

    let resultado = gerente.acao_tela("guarda", "painel", "zerar");
    let tela_mod = resultado.expect("ação zerar deveria funcionar");
    let tela: &Tela = &tela_mod.tela;
    match &tela.blocos[0] {
        Bloco::Texto { texto, .. } => {
            assert!(
                texto.starts_with("0 eventos") || texto.starts_with("1 eventos"),
                "texto inesperado: {}",
                texto
            );
        }
        outro => panic!("1º bloco deveria ser Texto, foi {:?}", outro),
    }

    assert!(
        gerente.acao_tela("guarda", "faixa", "zerar").is_err(),
        "faixa não tem permissão"
    );
    assert!(
        gerente.acao_tela("guarda", "painel", "rm -rf").is_err(),
        "ação desconhecida"
    );
}

#[test]
fn tema_e_estilo() {
    let casa = tempdir().expect("casa temporária");
    preparar_casa(casa.path());
    let gerente = carregar_gerente(casa.path());

    let temas: Vec<TemaMod> = gerente.temas();
    assert_eq!(temas.len(), 1, "esperava 1 tema");
    assert_eq!(temas[0].mod_nome, "guarda");
    assert_eq!(temas[0].tema.nome, "Noite");
    assert_eq!(
        temas[0].tema.cores.get("fundo").map(String::as_str),
        Some("#0b1020")
    );

    let estilos: Vec<EstiloMod> = gerente.estilos();
    assert_eq!(estilos.len(), 1, "esperava 1 estilo");
    assert_eq!(estilos[0].mod_nome, "guarda");
    assert_eq!(estilos[0].estilo.nome, "Curto");
    assert!(
        estilos[0].estilo.tokens_por_turno > 0,
        "tokens_por_turno deveria ser positivo"
    );
}

#[test]
#[cfg(unix)]
fn tema_fora_da_pasta_e_ignorado() {
    use std::os::unix::fs::symlink;

    let casa = tempdir().expect("casa temporária");
    preparar_casa(casa.path());

    // Tema válido guardado FORA da pasta do mod.
    let fora = casa.path().join("fora.toml");
    fs::write(&fora, TEMA).expect("tema fora da pasta");

    // Troca o arquivo do tema por um link simbólico para fora da pasta.
    let link = casa.path().join("mods/guarda/temas/noite.toml");
    fs::remove_file(&link).expect("remover tema antigo");
    symlink(&fora, &link).expect("criar link simbólico");

    // F58.15: a assinatura recusa link simbólico na pasta, então nem dá para assinar o mod
    // assim; e o mod que foi assinado antes do link não carrega o tema de fora.
    let chave = Chave::gerar();
    let erro =
        zylos_assinatura::assinar_pasta(&casa.path().join("mods/guarda"), "guarda", 1, &chave);
    assert!(
        erro.is_err(),
        "assinar pasta com link simbólico deveria falhar"
    );
    let (gerente, _avisos) = Gerente::carregar(Opcoes {
        casa: casa.path().to_path_buf(),
        projeto: None,
        modo_seguro: false,
        http: Arc::new(SemRede),
    });

    let temas = gerente.temas();
    assert!(
        temas.is_empty(),
        "tema via link simbólico deveria ser ignorado"
    );
}
