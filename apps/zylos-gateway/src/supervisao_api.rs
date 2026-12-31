//! Supervisão humana (Preferências): com ou sem, na instalação inteira e por bot, e os passos
//! graves que a pessoa liberou. Guardada em `supervisao.json`; sem arquivo, com supervisão.

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde_json::json;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::permissoes::ModoPermissao;
use zylos_pensar::supervisao::{PassoGrave, Supervisao};

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/supervisao", get(get_supervisao).put(put_supervisao))
}

fn erro(status: StatusCode, mensagem: &str) -> Response {
    (status, Json(json!({ "error": mensagem }))).into_response()
}

/// Lê `supervisao.json`; arquivo ausente é o padrão (com supervisão).
pub fn ler() -> Result<Supervisao, String> {
    let arquivo = crate::dados::caminho("supervisao.json");
    let texto = match std::fs::read_to_string(&arquivo) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Supervisao::default()),
        Err(e) => return Err(format!("não li supervisao.json: {e}")),
    };
    serde_json::from_str(&texto).map_err(|e| format!("supervisao.json mal feito: {e}"))
}

/// Lê, e se o arquivo estiver ruim, volta ao padrão com supervisão.
pub fn ler_ou_com_supervisao() -> Supervisao {
    match ler() {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("supervisao.json ruim ({e}); usando o padrão com supervisão");
            Supervisao::default()
        }
    }
}

/// Grava a supervisão, de uma vez só.
pub fn gravar(s: &Supervisao) -> Result<(), String> {
    let arquivo = crate::dados::caminho("supervisao.json");
    if let Some(pasta) = arquivo.parent() {
        std::fs::create_dir_all(pasta).map_err(|e| format!("não criei a pasta: {e}"))?;
    }
    let texto = serde_json::to_vec_pretty(s).map_err(|e| e.to_string())?;
    zylos_pensar::escrita_segura::gravar_atomico(&arquivo, &texto, 3)
        .map_err(|e| format!("não gravei supervisao.json: {e}"))
}

/// Nomes das pastas de bots que têm `bot.toml`, em ordem.
fn nomes_dos_bots(pasta: &std::path::Path) -> Vec<String> {
    let mut nomes: Vec<String> = match std::fs::read_dir(pasta) {
        Ok(entradas) => entradas
            .filter_map(Result::ok)
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
            .filter(|e| e.path().join("bot.toml").is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect(),
        Err(_) => Vec::new(),
    };
    nomes.sort();
    nomes
}

fn mostrar(st: &ExecucoesState, s: &Supervisao) -> Response {
    Json(json!({
        "supervisao": s,
        "passos": PassoGrave::TODOS.iter().map(|p| json!({
            "chave": p.as_str(),
            "rotulo": p.rotulo(),
            "descricao": p.descricao(),
        })).collect::<Vec<_>>(),
        "bots": nomes_dos_bots(&st.cfg.pasta_bots),
    }))
    .into_response()
}

async fn get_supervisao(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(StatusCode::FORBIDDEN, "só o administrador da instalação");
    }
    match ler() {
        Ok(s) => mostrar(&st, &s),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, &e),
    }
}

async fn put_supervisao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(mut nova): Json<Supervisao>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(StatusCode::FORBIDDEN, "só o administrador da instalação");
    }
    let conhecidos = nomes_dos_bots(&st.cfg.pasta_bots);
    let antes = ler_ou_com_supervisao();
    // Bot apagado depois da escolha sai do arquivo; nome que nunca existiu é erro.
    nova.bots
        .retain(|b, _| conhecidos.contains(b) || !antes.bots.contains_key(b));
    if let Some(bot) = nova.bots.keys().find(|b| !conhecidos.contains(b)) {
        return erro(StatusCode::BAD_REQUEST, &format!("bot desconhecido: {bot}"));
    }
    if let Err(e) = gravar(&nova) {
        return erro(StatusCode::INTERNAL_SERVER_ERROR, &e);
    }
    tracing::info!(
        dono = %quem.dono,
        antes = ?antes,
        depois = ?nova,
        "supervisão atualizada"
    );
    mostrar(&st, &nova)
}

/// Aplica a escolha da pessoa à aprovação de uma execução. A tela é a única que desliga a
/// supervisão: o `modo` e os `liberados` escritos no `bot.toml` não a afrouxam. Só vale para
/// quem administra a instalação; os outros ficam com supervisão.
pub fn aplicar(s: &Supervisao, bot: &str, quem: &Identidade, a: &mut SecaoAprovacao) {
    a.liberados.clear();
    if a.modo == ModoPermissao::SemSupervisao {
        a.modo = ModoPermissao::AceitarEdicoes;
    }
    if !quem.administra_a_instalacao() {
        return;
    }
    let escolha = s.do_bot(bot);
    a.liberados = escolha.liberados.clone();
    // Plano e sem perguntar são mais do que "com supervisão": só a escolha do próprio bot os troca.
    let troca = s.bots.contains_key(bot)
        || !matches!(a.modo, ModoPermissao::Plano | ModoPermissao::SemPerguntar);
    if !escolha.supervisao && troca {
        a.modo = ModoPermissao::SemSupervisao;
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_pensar::supervisao::Escolha;

    fn escolha(supervisao: bool, liberados: Vec<PassoGrave>) -> Escolha {
        Escolha {
            supervisao,
            liberados,
        }
    }

    fn aprovacao(modo: ModoPermissao) -> SecaoAprovacao {
        SecaoAprovacao {
            modo,
            ..Default::default()
        }
    }

    #[test]
    fn sem_supervisao_do_bot_vence() {
        let mut s = Supervisao::default();
        s.bots
            .insert("bot1".into(), escolha(false, vec![PassoGrave::Enviar]));
        let mut a = aprovacao(ModoPermissao::Manual);
        aplicar(&s, "bot1", &Identidade::local(), &mut a);
        assert_eq!(a.modo, ModoPermissao::SemSupervisao);
        assert_eq!(a.liberados, vec![PassoGrave::Enviar]);
    }

    #[test]
    fn geral_troca_modos_intermediarios() {
        let s = Supervisao {
            geral: escolha(false, vec![]),
            ..Default::default()
        };
        for modo in [
            ModoPermissao::AceitarEdicoes,
            ModoPermissao::Manual,
            ModoPermissao::Automatico,
        ] {
            let mut a = aprovacao(modo);
            aplicar(&s, "bot1", &Identidade::local(), &mut a);
            assert_eq!(a.modo, ModoPermissao::SemSupervisao);
        }
    }

    #[test]
    fn geral_nao_toca_plano_nem_sem_perguntar() {
        let s = Supervisao {
            geral: escolha(false, vec![]),
            ..Default::default()
        };
        for modo in [ModoPermissao::Plano, ModoPermissao::SemPerguntar] {
            let mut a = aprovacao(modo);
            aplicar(&s, "bot1", &Identidade::local(), &mut a);
            assert_eq!(a.modo, modo);
        }
    }

    #[test]
    fn com_supervisao_vence_o_bot_toml() {
        let mut s = Supervisao::default();
        s.bots
            .insert("bot1".into(), escolha(true, vec![PassoGrave::Pagar]));
        let mut a = aprovacao(ModoPermissao::SemSupervisao);
        aplicar(&s, "bot1", &Identidade::local(), &mut a);
        assert_eq!(a.modo, ModoPermissao::AceitarEdicoes);
        assert_eq!(a.liberados, vec![PassoGrave::Pagar]);
    }

    #[test]
    fn quem_nao_administra_limpa_liberados() {
        let s = Supervisao {
            geral: escolha(false, vec![PassoGrave::Enviar]),
            ..Default::default()
        };
        let mut a = aprovacao(ModoPermissao::Manual);
        a.liberados = vec![PassoGrave::Enviar];
        let quem = Identidade {
            tenant: "local".into(),
            dono: "local:alguem".into(),
            papeis: vec![crate::identidade::Papel::Leitor],
        };
        aplicar(&s, "bot1", &quem, &mut a);
        assert!(a.liberados.is_empty());
        assert_eq!(a.modo, ModoPermissao::Manual);
    }
}
