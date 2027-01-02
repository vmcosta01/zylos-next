//! `POST /api/v1/projetos` (31.13): cria um projeto pelo formulário, com nome, objetivo e equipe,
//! sem escrever o `empresa.toml`. Instala os bots que faltam com o modelo padrão da instalação.

use std::path::{Path, PathBuf};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use zylos_contrato::projetos::nome_de_projeto;
use zylos_empresa::personas::{self, Persona};
use zylos_empresa::{Cargo, Empresa};

use crate::empresas_api::{erro, gravar_empresa, invalida, resposta_erro, sem_permissao};
use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// A persona que coordena quando a pessoa não escolhe ninguém.
const COORDENADOR_PADRAO: &str = "gerente-projetos";
/// O id do cargo de quem coordena.
const CARGO_COORDENADOR: &str = "coordenador";

#[derive(Deserialize)]
pub(crate) struct PedidoProjeto {
    titulo: String,
    objetivo: String,
    /// Um bot instalado ou uma persona; sem ele, [`COORDENADOR_PADRAO`].
    #[serde(default)]
    coordenador: Option<String>,
    /// Bots instalados ou personas que fazem o trabalho.
    #[serde(default)]
    equipe: Vec<String>,
    #[serde(default)]
    orcamento_mensal_usd: Option<f64>,
    #[serde(default)]
    instrucoes: String,
    #[serde(default)]
    pastas: Vec<PathBuf>,
    #[serde(default)]
    fuso: Option<String>,
}

pub(crate) async fn post_projeto(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<PedidoProjeto>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("criar projetos");
    }
    let pasta_bots = &st.cfg.pasta_bots;
    // Tudo é conferido antes de instalar o primeiro bot.
    let (e, faltam) = match montar(p, pasta_bots) {
        Ok(v) => v,
        Err(problemas) => return invalida(problemas),
    };
    if st.areas.empresas.do_tenant(&quem.tenant).existe(&e.nome) {
        return resposta_erro(erro(
            StatusCode::CONFLICT,
            "empresa-existe",
            format!(
                "já existe um projeto chamado {}; escolha outro nome",
                e.nome
            ),
        ));
    }
    if !faltam.is_empty() && !quem.administra_a_instalacao() {
        return sem_permissao("instalar bots na instalação");
    }
    for persona in &faltam {
        if let Err(m) = personas::instalar(persona, pasta_bots, persona.id, "padrao", "") {
            return resposta_erro(erro(StatusCode::UNPROCESSABLE_ENTITY, "instalacao", m));
        }
        crate::prova::comecar(pasta_bots, persona.id);
    }
    let nome = e.nome.clone();
    let r = gravar_empresa(&st, &quem, e, true).await;
    if r.status() != StatusCode::CREATED {
        return r;
    }
    let bots_criados: Vec<&str> = faltam.iter().map(|p| p.id).collect();
    (
        StatusCode::CREATED,
        Json(json!({"nome": nome, "bots_criados": bots_criados})),
    )
        .into_response()
}

/// Um cargo do projeto, com a persona a instalar quando o bot ainda não existe.
fn cargo_de(id: &str, pasta_bots: &Path) -> Result<(Cargo, Option<&'static Persona>), String> {
    let desconhecido = || format!("não conheço o bot {id}");
    // O id vira pasta: confere antes de montar o caminho.
    if !zylos_fluxos::id_valido(id) {
        return Err(desconhecido());
    }
    let instalado = pasta_bots.join(id).join("bot.toml").exists();
    let persona = personas::buscar(id);
    if !instalado && persona.is_none() {
        return Err(desconhecido());
    }
    let cargo = Cargo {
        id: id.to_string(),
        titulo: persona.map_or(id, |p| p.titulo).to_string(),
        bot: id.to_string(),
        chefe: Some(CARGO_COORDENADOR.to_string()),
        descricao: persona.map_or("", |p| p.resumo).to_string(),
        pulso: None,
        orcamento_mensal_usd: None,
    };
    Ok((cargo, persona.filter(|_| !instalado)))
}

/// O projeto pedido e as personas a instalar, ou todos os problemas de uma vez.
fn montar(
    p: PedidoProjeto,
    pasta_bots: &Path,
) -> Result<(Empresa, Vec<&'static Persona>), Vec<String>> {
    let mut problemas = Vec::new();
    let nome = nome_de_projeto(&p.titulo);
    if nome.is_empty() {
        problemas.push("dê um nome ao projeto".to_string());
    }
    if p.objetivo.trim().is_empty() {
        problemas.push("diga o objetivo do projeto".to_string());
    }
    for pasta in &p.pastas {
        if !pasta.is_absolute() || !pasta.is_dir() {
            problemas.push(format!("a pasta {} não existe", pasta.display()));
        }
    }

    let mut ids = vec![p
        .coordenador
        .unwrap_or_else(|| COORDENADOR_PADRAO.to_string())];
    for id in p.equipe {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let mut cargos = Vec::new();
    let mut faltam = Vec::new();
    for id in &ids {
        match cargo_de(id, pasta_bots) {
            Ok((cargo, persona)) => {
                cargos.push(cargo);
                faltam.extend(persona);
            }
            Err(m) => problemas.push(m),
        }
    }
    if !problemas.is_empty() {
        return Err(problemas);
    }
    if let Some(primeiro) = cargos.first_mut() {
        primeiro.id = CARGO_COORDENADOR.to_string();
        primeiro.titulo = "Coordenador".to_string();
        primeiro.chefe = None;
    }
    for c in cargos.iter_mut().skip(1) {
        if c.id == CARGO_COORDENADOR {
            c.id = format!("{CARGO_COORDENADOR}-2");
        }
    }

    let e = Empresa {
        nome,
        titulo: p.titulo.trim().to_string(),
        missao: p.objetivo.trim().to_string(),
        orcamento_mensal_usd: p.orcamento_mensal_usd,
        cargos,
        instrucoes: p.instrucoes.trim().to_string(),
        pastas: p.pastas,
        sem_worktree: false,
        revisao: None,
        modelos: Default::default(),
        fuso: p.fuso,
    };
    let problemas = e.validar();
    if problemas.is_empty() {
        Ok((e, faltam))
    } else {
        Err(problemas)
    }
}
