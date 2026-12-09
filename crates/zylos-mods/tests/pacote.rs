use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use zylos_mods::pacote::{host_permitido, ler_pacote, ler_pasta, ErroPacote, Permissoes};

fn base() -> String {
    r#"api = 1
nome = "teste"
versao = 1
"#
    .to_string()
}

/// O toml mínimo com uma das chaves do topo trocada (`chave = valor`).
fn trocar(linha: &str) -> String {
    let chave = linha.split('=').next().unwrap_or_default().trim();
    base()
        .lines()
        .map(|l| {
            if l.starts_with(&format!("{chave} =")) {
                linha.trim_end().to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn toml_valido(extra: &str) -> String {
    format!("{}{}", base(), extra)
}

#[test]
fn pacote_completo_valido() {
    let texto = r#"
api = 1
nome = "teste"
versao = 1

[permissoes]
rede = ["api.exemplo.com", "*.exemplo.org"]
ler = ["projeto:docs", "mod:dados"]
estado = true
tela = ["painel", "status"]
comandos = ["hora"]
ferramentas = ["clima.agora"]
memoria_mb = 64

[recursos]
skills = ["skills/a"]

[[comando]]
nome = "hora"
descricao = "Diz a hora"

[[ferramenta]]
nome = "clima.agora"
descricao = "Clima de agora"

[[gancho]]
nome = "g1"
evento = "inicio_turno"

[[gancho]]
nome = "g2"
evento = "fim_turno"
"#;
    let pacote = ler_pacote(texto).expect("deveria ser válido");
    assert_eq!(pacote.permissoes.rede.len(), 2);
    assert_eq!(pacote.permissoes.ler.len(), 2);
    assert!(pacote.permissoes.estado);
    assert_eq!(pacote.permissoes.memoria_mb, Some(64));
    assert_eq!(pacote.gancho.len(), 2);
}

#[test]
fn invalido_versao_zero() {
    let texto = trocar("versao = 0\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_nome_maiuscula() {
    let texto = trocar("nome = \"Teste\"\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_wasm_parente() {
    let texto = toml_valido("wasm = \"../x.wasm\"\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_wasm_absoluto() {
    let texto = toml_valido("wasm = \"/abs.wasm\"\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_wasm_ponto_simples() {
    let texto = toml_valido("wasm = \"a/./b.wasm\"\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_rede_asterisco() {
    let texto = toml_valido("[permissoes]\nrede = [\"*\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_rede_com_esquema() {
    let texto = toml_valido("[permissoes]\nrede = [\"https://a.com\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_rede_com_porta() {
    let texto = toml_valido("[permissoes]\nrede = [\"a.com:443\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_ler_sem_prefixo() {
    let texto = toml_valido("[permissoes]\nler = [\"docs\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_ler_parente() {
    let texto = toml_valido("[permissoes]\nler = [\"projeto:../x\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_tela_janela() {
    let texto = toml_valido("[permissoes]\ntela = [\"janela\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_comando_com_barra() {
    let texto = toml_valido("[permissoes]\ncomandos = [\"/hora\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_ferramenta_um_segmento() {
    let texto = toml_valido("[permissoes]\nferramentas = [\"clima\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_memoria_mb_zero() {
    let texto = toml_valido("[permissoes]\nmemoria_mb = 0\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_memoria_mb_maior() {
    let texto = toml_valido("[permissoes]\nmemoria_mb = 513\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_evento_gancho_nunca() {
    let texto = toml_valido("[[gancho]]\nnome = \"g\"\nevento = \"nunca\"\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_ganchos_mesmo_nome() {
    let texto = toml_valido(
        "[[gancho]]\nnome = \"g\"\nevento = \"inicio_turno\"\n\n[[gancho]]\nnome = \"g\"\nevento = \"fim_turno\"\n",
    );
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_ferramentas_em_fim_turno() {
    let texto =
        toml_valido("[[gancho]]\nnome = \"g\"\nevento = \"fim_turno\"\nferramentas = [\"a.b\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn invalido_campo_desconhecido() {
    let texto = toml_valido("desconhecido = 1\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Ilegivel(_)));
}

#[test]
fn invalido_rede_repetida() {
    let texto = toml_valido("[permissoes]\nrede = [\"a.com\", \"a.com\"]\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn api_velha_zero() {
    let texto = trocar("api = 0\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert_eq!(err, ErroPacote::ApiVelha(0));
}

#[test]
fn api_nova() {
    let texto = trocar("api = 2\n");
    let err = ler_pacote(&texto).unwrap_err();
    assert!(matches!(
        err,
        ErroPacote::ApiNova {
            pedida: 2,
            atual: 1
        }
    ));
}

#[test]
fn host_permitido_exato_insensivel() {
    let padroes = vec!["a.com".to_string()];
    assert!(host_permitido(&padroes, "A.COM"));
    assert!(!host_permitido(&padroes, "x.a.com"));
}

#[test]
fn host_permitido_curinga() {
    let padroes = vec!["*.a.com".to_string()];
    assert!(host_permitido(&padroes, "x.a.com"));
    assert!(host_permitido(&padroes, "y.x.a.com"));
    assert!(!host_permitido(&padroes, "a.com"));
    assert!(!host_permitido(&padroes, "xa.com"));
}

#[test]
fn resumo_permissoes_vazias() {
    let p = Permissoes::default();
    assert_eq!(p.resumo(), vec!["nenhuma permissão especial".to_string()]);
}

#[test]
fn resumo_com_rede() {
    let p = Permissoes {
        rede: vec!["api.exemplo.com".to_string()],
        ..Default::default()
    };
    let r = p.resumo();
    assert!(r.iter().any(|s| s.contains("api.exemplo.com")));
}

#[test]
fn ler_pasta_sem_wasm() {
    let dir = TempDir::new().unwrap();
    let caminho: PathBuf = dir.path().into();
    fs::write(caminho.join("mod.toml"), base()).unwrap();
    let err = ler_pasta(&caminho).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}

#[test]
fn ler_pasta_com_wasm() {
    let dir = TempDir::new().unwrap();
    let caminho: PathBuf = dir.path().into();
    fs::write(caminho.join("mod.toml"), base()).unwrap();
    fs::write(caminho.join("mod.wasm"), b"wasm").unwrap();
    let pacote = ler_pasta(&caminho).expect("deveria ler com sucesso");
    assert_eq!(pacote.nome, "teste");
}

#[cfg(unix)]
#[test]
fn ler_pasta_link_simbolico_fora() {
    use std::os::unix::fs::symlink;
    let dir_mod = TempDir::new().unwrap();
    let caminho_mod: PathBuf = dir_mod.path().into();
    fs::write(caminho_mod.join("mod.toml"), base()).unwrap();

    let dir_fora = TempDir::new().unwrap();
    let caminho_fora: PathBuf = dir_fora.path().into();
    fs::write(caminho_fora.join("externo.wasm"), b"wasm").unwrap();

    symlink(
        caminho_fora.join("externo.wasm"),
        caminho_mod.join("mod.wasm"),
    )
    .unwrap();

    let err = ler_pasta(&caminho_mod).unwrap_err();
    assert!(matches!(err, ErroPacote::Invalido(_)));
}
