//! F39.20: se uma parte do "cérebro" do bot falhar, só ela degrada: a conversa segue sem ela, e
//! a saúde do gateway e o `zylos-cli doutor` mostram qual parte caiu.

use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use zylos_ferramentas::ErroFerramenta;

use crate::Execucao;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Queda {
    pub modulo: String,
    pub motivo: String,
    pub desde: String,
    pub vezes: u32,
}

type Registro = BTreeMap<&'static str, Queda>;

static REGISTRO: Mutex<Registro> = Mutex::new(BTreeMap::new());

fn registro() -> MutexGuard<'static, Registro> {
    REGISTRO.lock().unwrap_or_else(|e| e.into_inner())
}

fn caminho(pasta: &Path) -> PathBuf {
    pasta.join("degradacao.json")
}

/// Grava a lista para o `zylos-cli doutor`, que roda em outro processo.
fn gravar(pasta: &Path, lista: &[Queda]) -> std::io::Result<()> {
    let temporario = pasta.join(format!("degradacao.{}.tmp", std::process::id()));
    std::fs::write(&temporario, serde_json::to_vec_pretty(lista)?)?;
    std::fs::rename(&temporario, caminho(pasta))
}

/// Só quando um módulo entra na lista ou sai dela: `vezes` no arquivo é a da entrada.
fn publicar() {
    // Uma gravação por vez, com a lista lida já na vez: a velha nunca cai por cima da nova.
    static VEZ: Mutex<()> = Mutex::new(());
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let pasta = zylos_pensar::casa_zylos(&|n| std::env::var(n).ok());
    if !pasta.is_dir() {
        return;
    }
    if let Err(erro) = gravar(&pasta, &quedas()) {
        tracing::warn!(%erro, "não gravou o que caiu no cérebro");
    }
}

/// `motivo` é um texto fixo de quem chama, nunca conteúdo da conversa.
pub fn caiu(modulo: &'static str, motivo: &str) {
    tracing::warn!(
        modulo,
        motivo,
        "parte do cérebro caiu; a execução segue sem ela"
    );
    let mut registro = registro();
    let nova = !registro.contains_key(modulo);
    let queda = registro.entry(modulo).or_insert_with(|| Queda {
        modulo: modulo.to_string(),
        motivo: String::new(),
        desde: chrono::Utc::now().to_rfc3339(),
        vezes: 0,
    });
    queda.motivo = motivo.to_string();
    queda.vezes += 1;
    drop(registro);
    if nova {
        publicar();
    }
}

pub fn voltou(modulo: &'static str) {
    let saiu = registro().remove(modulo).is_some();
    if saiu {
        publicar();
    }
}

/// Defeito 228: o resultado de uma gravação na memória. É um módulo à parte da busca
/// (`memoria`), que pode seguir no ar com a gravação parada. Recusa e argumento errado não
/// dizem nada sobre a memória.
pub(crate) fn gravou_na_memoria<T>(r: &Result<T, ErroFerramenta>) {
    gravou("gravacao_memoria", r);
}

fn gravou<T>(modulo: &'static str, r: &Result<T, ErroFerramenta>) {
    match r {
        Ok(_) => voltou(modulo),
        Err(ErroFerramenta::Falhou { .. }) => caiu(modulo, "a gravação falhou"),
        Err(ErroFerramenta::TempoEsgotado(_)) => caiu(modulo, "não gravou no prazo"),
        Err(_) => {}
    }
}

/// O que está fora agora, por ordem de nome.
pub fn quedas() -> Vec<Queda> {
    registro().values().cloned().collect()
}

/// Roda `f`; se entrar em pânico, só o módulo degrada e quem chama segue com `None`.
pub fn proteger<T>(modulo: &'static str, f: impl FnOnce() -> T) -> Option<T> {
    let valor = catch_unwind(AssertUnwindSafe(f)).ok();
    match valor {
        Some(_) => voltou(modulo),
        None => caiu(modulo, "falha interna"),
    }
    valor
}

/// [`proteger`] para quem muda o contexto da execução: num pânico, o contexto volta ao que era.
pub fn proteger_execucao<T>(
    modulo: &'static str,
    e: &mut Execucao,
    f: impl FnOnce(&mut Execucao) -> T,
) -> Option<T> {
    let antes = (
        e.mensagens.clone(),
        e.dobras.clone(),
        e.arquivo_contexto.clone(),
    );
    let valor = proteger(modulo, || f(e));
    if valor.is_none() {
        (e.mensagens, e.dobras, e.arquivo_contexto) = antes;
    }
    valor
}

/// O que o gateway gravou; arquivo ausente ou ilegível = nada caído.
pub fn gravadas(pasta: &Path) -> Vec<Queda> {
    let Ok(texto) = std::fs::read_to_string(caminho(pasta)) else {
        return Vec::new();
    };
    serde_json::from_str(&texto).unwrap_or_default()
}

/// Na subida do gateway: o que caiu num processo que já morreu não vale mais.
pub fn limpar(pasta: &Path) {
    let _ = std::fs::remove_file(caminho(pasta));
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_pensar::conversa::Mensagem;

    fn motivo_de(modulo: &str) -> Option<String> {
        quedas()
            .into_iter()
            .find(|q| q.modulo == modulo)
            .map(|q| q.motivo)
    }

    #[test]
    fn panico_num_modulo_degrada_so_ele_ate_voltar() {
        assert_eq!(proteger("teste-a", || -> u8 { panic!("x") }), None);
        assert_eq!(proteger("teste-b", || 42), Some(42));
        assert_eq!(motivo_de("teste-a").as_deref(), Some("falha interna"));
        assert_eq!(motivo_de("teste-b"), None);
        proteger("teste-a", || ());
        assert_eq!(motivo_de("teste-a"), None);
    }

    #[test]
    fn panico_no_meio_devolve_as_mensagens_de_antes() {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: "s".into(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.mensagens = vec![Mensagem::usuario("antes")];
        proteger_execucao("teste-c", &mut e, |e| {
            e.mensagens.clear();
            panic!("x");
        });
        assert_eq!(e.mensagens, vec![Mensagem::usuario("antes")]);
    }

    #[test]
    fn o_doutor_le_o_que_o_gateway_gravou() {
        let pasta = tempfile::tempdir().unwrap();
        assert!(gravadas(pasta.path()).is_empty());
        let lista = vec![Queda {
            modulo: "memoria".into(),
            motivo: "não respondeu no prazo".into(),
            desde: "2026-01-01T00:00:00+00:00".into(),
            vezes: 2,
        }];
        gravar(pasta.path(), &lista).unwrap();
        assert_eq!(gravadas(pasta.path()), lista);
        limpar(pasta.path());
        assert!(gravadas(pasta.path()).is_empty());
    }

    #[test]
    fn gravacao_que_falha_aparece_ate_a_proxima_que_da_certo() {
        const GRAVACAO: &str = "teste-gravacao";
        gravou::<()>(GRAVACAO, &Err(ErroFerramenta::Negada("não".into())));
        assert_eq!(motivo_de(GRAVACAO), None);
        gravou::<()>(
            GRAVACAO,
            &Err(ErroFerramenta::falhou("memória: disco cheio")),
        );
        assert_eq!(motivo_de(GRAVACAO).as_deref(), Some("a gravação falhou"));
        // Uma busca que deu certo não esconde a gravação parada.
        voltou("memoria");
        assert!(motivo_de(GRAVACAO).is_some());
        gravou(GRAVACAO, &Ok(()));
        assert_eq!(motivo_de(GRAVACAO), None);
    }
}
