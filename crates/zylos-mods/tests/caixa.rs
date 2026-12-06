//! Testes da caixa de areia dos mods (F41.2) com o mod de exemplo `guarda` já compilado.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use zylos_mods::{ler_pacote, CaixaMod, ClienteHttp, Contexto, ErroMod, EstadoMod, Pacote};

struct ClienteHttpFalso {
    chamadas: AtomicUsize,
}

impl ClienteHttpFalso {
    fn novo() -> Self {
        ClienteHttpFalso {
            chamadas: AtomicUsize::new(0),
        }
    }

    fn contar_chamadas(&self) -> usize {
        self.chamadas.load(Ordering::SeqCst)
    }
}

impl ClienteHttp for ClienteHttpFalso {
    fn pedir(&self, _metodo: &str, _url: &str, _corpo: &str) -> Result<(u16, String), String> {
        self.chamadas.fetch_add(1, Ordering::SeqCst);
        Ok((200, "ok".into()))
    }
}

fn contexto(http: Arc<dyn ClienteHttp>) -> Contexto {
    Contexto {
        pasta_projeto: None,
        estado: EstadoMod::default(),
        http,
        logs: Vec::new(),
    }
}

fn carregar_guarda() -> (CaixaMod, Pacote) {
    let pacote = ler_pacote(include_str!("../exemplos/guarda/mod.toml")).unwrap();
    let pasta = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplos/guarda"));
    let wasm = include_bytes!("mods/guarda.wasm");
    let caixa = CaixaMod::de_bytes(wasm, pacote.clone(), &pasta).unwrap();
    (caixa, pacote)
}

#[test]
fn bloqueio_gancho() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"evento":"antes_ferramenta","ferramenta":"arquivos.apagar"}"#;
    let resultado = caixa.evento("gancho", entrada, &mut ctx).unwrap();
    assert!(resultado.contains(r#""decisao":"bloquear""#));
}

#[test]
fn reescrita_senha() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"evento":"enviar_mensagem","mensagem":"minha SENHA é 1"}"#;
    let resultado = caixa.evento("gancho", entrada, &mut ctx).unwrap();
    assert!(resultado.contains(r#""mensagem":"minha [escondido] é 1""#));
}

#[test]
fn contador_persiste() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    caixa
        .evento("teste", r#"{"acao":"estado"}"#, &mut ctx)
        .unwrap();
    let r1 = caixa
        .evento("teste", r#"{"acao":"estado"}"#, &mut ctx)
        .unwrap();
    assert!(r1.contains("2"));

    let r2 = caixa
        .evento("teste", r#"{"acao":"estado"}"#, &mut ctx)
        .unwrap();
    assert!(r2.contains("3"));
}

#[test]
fn http_permitido() {
    let (caixa, _) = carregar_guarda();
    let http_fake = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http_fake.clone());

    let entrada = r#"{"acao":"http","url":"https://exemplo.com/x"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx).unwrap();
    assert!(resultado.contains("200"));
    assert_eq!(http_fake.contar_chamadas(), 1);
}

#[test]
fn http_recusado_host_nao_permitido() {
    let (caixa, _) = carregar_guarda();
    let http_fake = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http_fake.clone());

    let entrada = r#"{"acao":"http","url":"https://outro.com/x"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx);
    assert!(matches!(resultado, Err(ErroMod::Recusou(_))));
    assert_eq!(http_fake.contar_chamadas(), 0);
}

#[test]
fn http_recusado_sem_https() {
    let (caixa, _) = carregar_guarda();
    let http_fake = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http_fake.clone());

    let entrada = r#"{"acao":"http","url":"http://exemplo.com/x"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx);
    assert!(matches!(resultado, Err(ErroMod::Recusou(_))));
    assert_eq!(http_fake.contar_chamadas(), 0);
}

#[test]
fn ler_arquivo_permitido() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"acao":"ler","caminho":"mod:dados/oi.txt"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx).unwrap();
    assert!(resultado.contains("oi do mod"));
}

#[test]
fn ler_arquivo_recusado_fora_da_pasta() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"acao":"ler","caminho":"mod:../mod.toml"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx);
    assert!(matches!(resultado, Err(ErroMod::Recusou(_))));
}

#[test]
fn ler_arquivo_recusado_sem_permissao() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"acao":"ler","caminho":"mod:mod.toml"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx);
    assert!(matches!(resultado, Err(ErroMod::Recusou(_))));
}

#[test]
fn ler_arquivo_recusado_sem_pasta_projeto() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"acao":"ler","caminho":"projeto:x"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx);
    assert!(matches!(resultado, Err(ErroMod::Recusou(_))));
}

#[test]
fn laco_infinito_sem_combustivel() {
    let (mut caixa, _) = carregar_guarda();
    caixa.combustivel = 50_000_000;
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"acao":"laco"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx);
    assert!(matches!(resultado, Err(ErroMod::SemCombustivel)));
}

#[test]
fn alocacao_memoria_armadilha() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"acao":"memoria"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx);
    assert!(matches!(resultado, Err(ErroMod::Armadilha(_))));
}

#[test]
fn panico_armadilha_e_chamada_seguinte_funciona() {
    let (caixa, _) = carregar_guarda();
    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    let entrada = r#"{"acao":"panico"}"#;
    let resultado = caixa.evento("teste", entrada, &mut ctx);
    assert!(matches!(resultado, Err(ErroMod::Armadilha(_))));

    let entrada_ok = r#"{"acao":"estado"}"#;
    let resultado = caixa.evento("teste", entrada_ok, &mut ctx).unwrap();
    assert!(!resultado.is_empty());
}

#[test]
fn estado_desabilitado() {
    let (caixa, mut pacote) = carregar_guarda();
    pacote.permissoes.estado = false;
    let caixa = CaixaMod::de_bytes(
        include_bytes!("mods/guarda.wasm"),
        pacote,
        &PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplos/guarda")),
    )
    .unwrap();

    let http = Arc::new(ClienteHttpFalso::novo());
    let mut ctx = contexto(http);

    caixa
        .evento("teste", r#"{"acao":"estado"}"#, &mut ctx)
        .unwrap();
    let r1 = caixa
        .evento("teste", r#"{"acao":"estado"}"#, &mut ctx)
        .unwrap();
    assert!(r1.contains("nenhum"));
}

#[test]
fn bytes_invalidos() {
    let pacote = ler_pacote(include_str!("../exemplos/guarda/mod.toml")).unwrap();
    let pasta = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplos/guarda"));
    let resultado = CaixaMod::de_bytes(b"lixo", pacote, &pasta);
    assert!(matches!(resultado, Err(ErroMod::Invalido(_))));
}

#[test]
fn api_diferente() {
    let mut pacote = ler_pacote(include_str!("../exemplos/guarda/mod.toml")).unwrap();
    pacote.api = 2;
    let pasta = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplos/guarda"));
    let wasm = include_bytes!("mods/guarda.wasm");
    let resultado = CaixaMod::de_bytes(wasm, pacote, &pasta);
    assert!(matches!(resultado, Err(ErroMod::ApiDiferente { .. })));
}
