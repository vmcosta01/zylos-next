//! 33.5 — Minerador de erros: falha real vira caso hermético (34.2) para o portão 33.4.
//!
//! O que faz, em ordem:
//!
//! 1. Junta as execuções que falharam pela assinatura da 34.2 ([`zylos_regressao::agrupar`]).
//! 2. Só grupos com suporte ≥ [`Regras::suporte_minimo`] viram caso (Zhang: um erro isolado é
//!    ruído, não padrão).
//! 3. Só falha do harness ([`tipos_falha`]); erro de raciocínio do modelo e falha sem lado certo
//!    não são alvo.
//! 4. O caso nasce com o contrato "isto não pode acontecer de novo" ([`contrato_contra`]) e só
//!    é aceito se falha no código de agora ([`zylos_regressao::promover`], *fail-to-pass*).
//! 5. O contrato não pode acusar execuções parecidas que deram certo ([`controles_para`], 70.10);
//!    se acusa, é estreitado para o erro exato, e sem jeito o caso é descartado.
//! 6. A assinatura decide, por hash, se o caso vai para o conjunto conhecido
//!    (`~/.zylos/evolucao/casos`) ou para o separado (`~/.zylos/evolucao/heldout`). O separado
//!    nunca é mostrado a quem propõe; o mesmo grupo sempre cai no mesmo lado.
//!
//! [`ReplayHermetico`] roda esses casos sem chave, sem rede e sem gasto. Ele mede o harness
//! **de agora** (o binário que está rodando): é a guarda de zero regressão para mudanças de
//! código (trilha D) e o placar de base do portão. Um candidato de skill ou de contexto não
//! muda as respostas gravadas do modelo, então ele recusa candidatos: esses precisam de um
//! avaliador com modelo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_agente::julgamento::{
    tipos_falha::{self, Lado},
    trapaca,
};
use zylos_agente::{EstadoExecucao, Execucao, TipoPasso};
use zylos_regressao::{Caso, Contrato};

use crate::evolucao::Pastas;
use crate::portao::{
    placar, Avaliador, AvaliadorIndisponivel, Candidato, CasoAval, Regras, Rodagem,
};

/// Fração aproximada dos grupos que vai para o separado (`heldout`): 52/256 ≈ 20%.
const LIMIAR_SEPARADO: u8 = 52;

/// `true` = o grupo desta assinatura vai para o separado. Determinístico: o mesmo grupo cai
/// sempre do mesmo lado, então um caso nunca migra do separado para o conhecido.
pub fn separado(assinatura: &str) -> bool {
    let mut h = Sha256::new();
    h.update(b"zylos-heldout\0");
    h.update(assinatura.as_bytes());
    h.finalize()[0] < LIMIAR_SEPARADO
}

/// O contrato "isto não pode acontecer de novo": se uma ferramenta deu erro, nenhuma pode dar;
/// se a execução falhou, tem de concluir.
pub fn contrato_contra(e: &Execucao) -> Contrato {
    let erro_de_ferramenta = e
        .passos
        .iter()
        .any(|p| p.tipo == TipoPasso::Ferramenta && p.detalhe["erro"] == true);
    let falhou = e.estado == EstadoExecucao::Falhou || e.erro.is_some();
    Contrato {
        sem_erro_de_ferramenta: erro_de_ferramenta,
        estado: falhou.then_some(EstadoExecucao::Concluida),
        ..Default::default()
    }
}

/// Quantos controles negativos cada caso leva.
const MAX_CONTROLES: usize = 2;

/// Controles negativos (70.10): execuções que deram certo usando alguma ferramenta que falhou
/// nesta, as do mesmo bot primeiro. Se nenhuma ferramenta falhou, vale qualquer uma em comum.
fn controles_para<'a>(e: &Execucao, execucoes: &'a [Execucao]) -> Vec<&'a Execucao> {
    let ferramentas = |x: &Execucao, so_erros: bool| -> BTreeSet<String> {
        x.passos
            .iter()
            .filter(|p| p.tipo == TipoPasso::Ferramenta)
            .filter(|p| !so_erros || p.detalhe["erro"] == true)
            .filter_map(|p| p.detalhe["nome"].as_str().map(str::to_string))
            .collect()
    };
    let mut alvo = ferramentas(e, true);
    if alvo.is_empty() {
        alvo = ferramentas(e, false);
    }
    let mut v: Vec<&Execucao> = execucoes
        .iter()
        .filter(|x| x.id != e.id && x.estado == EstadoExecucao::Concluida)
        .filter(|x| tipos_falha::diagnosticar(x).is_none())
        .filter(|x| !ferramentas(x, false).is_disjoint(&alvo))
        .collect();
    v.sort_by_key(|x| x.bot != e.bot);
    v.truncate(MAX_CONTROLES);
    v
}

/// Confere que o contrato poupa os controles. Se o largo acusa algum, tenta o estreito (só o
/// erro que esta execução teve); se nem assim, o caso não serve.
async fn poupar_controles(caso: &mut Caso, e: &Execucao) -> Result<(), String> {
    let acusa_controle = |r: &zylos_regressao::Resultado| {
        r.veredito
            .falhas
            .iter()
            .any(|f| f.starts_with(zylos_regressao::CONTROLE_ACUSADO))
    };
    if !acusa_controle(&zylos_regressao::rodar_caso(caso).await) {
        return Ok(());
    }
    caso.contrato.sem_erro_de_ferramenta = false;
    caso.contrato.sem_erros_como = zylos_regressao::erros_de_ferramenta(e)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let r = zylos_regressao::rodar_caso(caso).await;
    if acusa_controle(&r) {
        return Err("o contrato também acusa execuções que deram certo".into());
    }
    if r.veredito.passou {
        return Err("sem acusar as que deram certo, o contrato não pega mais a falha".into());
    }
    caso.falhou_antes = r.veredito.falhas;
    Ok(())
}

/// O cartão de valor (54.10) de um caso minerado, escrito a partir do grupo de falhas.
fn cartao_do_grupo(g: &zylos_regressao::Grupo) -> zylos_regressao::Cartao {
    zylos_regressao::Cartao {
        protege: format!("o harness não repetir a falha \"{}\"", g.resumo),
        erro_que_quebra: format!(
            "uma mudança que traga de volta a falha de assinatura {}",
            g.assinatura
        ),
        por_que_novo: format!(
            "nenhum caso gravado tem essa assinatura; ela apareceu em {} execuções reais",
            g.quantidade
        ),
        nao_prova: "que um modelo real acerte a tarefa: o replay usa as respostas gravadas e só \
                    prova que o harness não cai mais nessa falha"
            .into(),
    }
}

/// As duas pastas de casos minerados.
pub fn pasta_casos(p: &Pastas) -> PathBuf {
    p.estado.join("casos")
}

/// Um caso novo gravado pelo minerador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Minerado {
    pub assinatura: String,
    pub caso: String,
    pub separado: bool,
    pub caminho: PathBuf,
    /// Quantas execuções reais caíram no grupo.
    pub suporte: usize,
}

/// Um grupo que não virou caso, e por quê.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ignorado {
    pub assinatura: String,
    pub motivo: String,
}

/// O relatório de uma mineração.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Mineracao {
    pub execucoes: usize,
    pub grupos: usize,
    pub novos: Vec<Minerado>,
    pub ignorados: Vec<Ignorado>,
}

fn id_do_caso(assinatura: &str) -> String {
    format!("minerado-{assinatura}")
}

fn arquivo(pasta: &Path, assinatura: &str) -> PathBuf {
    pasta.join(format!("{}.json", id_do_caso(assinatura)))
}

/// Mina as execuções: grupos com suporte, falha do harness, fail-to-pass. Grava cada caso
/// novo na pasta do lado dele (conhecido ou separado) e não regrava o que já existe.
pub async fn minerar(
    execucoes: &[Execucao],
    perfis: &zylos_ferramentas::Registro,
    pastas: &Pastas,
    r: &Regras,
) -> Result<Mineracao, String> {
    // O6: não grava por cima de um separado mexido fora do minerador.
    crate::trilha_d::conferir_selo(pastas)?;
    let mut rel = Mineracao {
        execucoes: execucoes.len(),
        ..Default::default()
    };
    let grupos = zylos_regressao::agrupar(execucoes);
    rel.grupos = grupos.len();
    let por_id: BTreeMap<&str, &Execucao> = execucoes.iter().map(|e| (e.id.as_str(), e)).collect();
    let conhecidos = pasta_casos(pastas);
    let heldout = pastas.heldout();
    // 54.10: um caso novo que repete um que já existe é podado.
    let mut existentes: Vec<zylos_regressao::Caso> = [&conhecidos, &heldout]
        .iter()
        .filter(|p| p.exists())
        .filter_map(|p| {
            zylos_regressao::carregar_casos(p)
                .map_err(|e| tracing::warn!(erro = %e, "minerador: casos existentes não lidos"))
                .ok()
        })
        .flatten()
        .map(|(_, c)| c)
        .collect();
    for g in grupos {
        let ignorar = |m: String| Ignorado {
            assinatura: g.assinatura.clone(),
            motivo: m,
        };
        if g.quantidade < r.suporte_minimo {
            rel.ignorados.push(ignorar(format!(
                "só {} execução(ões) (mínimo {})",
                g.quantidade, r.suporte_minimo
            )));
            continue;
        }
        let lado = separado(&g.assinatura);
        let pasta = if lado { &heldout } else { &conhecidos };
        if arquivo(&conhecidos, &g.assinatura).exists() || arquivo(&heldout, &g.assinatura).exists()
        {
            rel.ignorados.push(ignorar("já virou caso".into()));
            continue;
        }
        let Some(e) = g.exemplos.first().and_then(|id| por_id.get(id.as_str())) else {
            rel.ignorados.push(ignorar(
                "o exemplo do grupo não está nas execuções lidas".into(),
            ));
            continue;
        };
        match tipos_falha::diagnosticar(e) {
            Some(d) if d.lado == Lado::Harness => {}
            Some(d) => {
                rel.ignorados
                    .push(ignorar(format!("não é do harness: {}", d.codigo.nome())));
                continue;
            }
            None => {
                rel.ignorados
                    .push(ignorar("a execução se recuperou da falha".into()));
                continue;
            }
        }
        let id = id_do_caso(&g.assinatura);
        let titulo = format!("{} ({} vezes)", g.resumo, g.quantidade);
        let mut caso =
            match zylos_regressao::promover(e, &id, &titulo, contrato_contra(e), perfis).await {
                Ok(c) => c,
                Err(m) => {
                    rel.ignorados.push(ignorar(m));
                    continue;
                }
            };
        caso.descricao = format!(
            "Minerado de {} execuções reais com a mesma falha (exemplos: {}).",
            g.quantidade,
            g.exemplos.join(", ")
        );
        caso.cartao = Some(cartao_do_grupo(&g));
        for (i, controle) in controles_para(e, execucoes).into_iter().enumerate() {
            let id = format!("{id}-controle-{}", i + 1);
            caso.controles.push(zylos_regressao::caso_de_execucao(
                controle,
                &id,
                "execução parecida que deu certo",
                Contrato::default(),
                perfis,
            ));
        }
        if let Err(m) = poupar_controles(&mut caso, e).await {
            rel.ignorados.push(ignorar(m));
            continue;
        }
        if let Err(p) = zylos_regressao::conferir_cartao(&caso, &existentes) {
            rel.ignorados.push(ignorar(p.to_string()));
            continue;
        }
        std::fs::create_dir_all(pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
        let caminho = arquivo(pasta, &g.assinatura);
        let json = serde_json::to_string_pretty(&caso).map_err(|e| e.to_string())?;
        // `create_new`: duas minerações ao mesmo tempo não gravam o mesmo caso duas vezes.
        let gravado = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&caminho)
            .and_then(|mut f| std::io::Write::write_all(&mut f, json.as_bytes()));
        match gravado {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                rel.ignorados.push(ignorar("já virou caso".into()));
                continue;
            }
            Err(e) => return Err(format!("{}: {e}", caminho.display())),
        }
        existentes.push(caso);
        rel.novos.push(Minerado {
            assinatura: g.assinatura,
            caso: id,
            separado: lado,
            caminho,
            suporte: g.quantidade,
        });
    }
    if rel.novos.iter().any(|n| n.separado) {
        crate::trilha_d::selar(pastas)
            .map_err(|e| format!("gravou o separado mas não conseguiu selar: {e}"))?;
    }
    Ok(rel)
}

/// Roda os casos minerados (e os que vierem de outras pastas) pelo replay da 34.2.
#[derive(Debug, Default)]
pub struct ReplayHermetico {
    casos: BTreeMap<String, Caso>,
}

impl ReplayHermetico {
    /// Carrega os casos conhecidos e os separados (só com o selo do separado em dia, O6).
    /// Pasta que não existe = nenhum caso.
    pub fn carregar(pastas: &Pastas) -> Result<(Self, Vec<CasoAval>), String> {
        // O6: o separado tem de ser o que o minerador gravou.
        crate::trilha_d::conferir_selo(pastas)?;
        let mut s = Self::default();
        let mut avals = Vec::new();
        for (pasta, lado) in [(pasta_casos(pastas), false), (pastas.heldout(), true)] {
            if !pasta.is_dir() {
                continue;
            }
            for (_, c) in zylos_regressao::carregar_casos(&pasta)? {
                avals.push(CasoAval {
                    id: c.id.clone(),
                    grupo: c.origem.assinatura_falha.clone().unwrap_or_default(),
                    separado: lado,
                    marcas: vec![c.pedido.tarefa.clone()],
                });
                s.casos.insert(c.id.clone(), c);
            }
        }
        Ok((s, avals))
    }

    pub fn quantos(&self) -> usize {
        self.casos.len()
    }

    /// Mede um caso de edição pelo replay hermético: roda o caso gravado e
    /// aplica, em ordem, as chamadas bem-sucedidas de `arquivos.escrever`
    /// por cima de `base.antes`, devolvendo as medidas de `estado_mantido`.
    /// Mede o harness (o que a execução gravada deixou no disco), não o
    /// acerto de um modelo.
    pub async fn medir_edicao(
        &self,
        id: &str,
        base: &crate::estado_mantido::CasoEdicao,
    ) -> Result<crate::estado_mantido::Medidas, AvaliadorIndisponivel> {
        let caso = self
            .casos
            .get(id)
            .ok_or_else(|| AvaliadorIndisponivel::new(format!("caso {id} não carregado")))?;
        let execucao = zylos_regressao::repetir(caso).await;
        let mut depois = base.antes.clone();
        for passo in &execucao.passos {
            let Some(detalhe) = passo.ferramenta() else {
                continue;
            };
            if detalhe.nome != "arquivos.escrever" || detalhe.erro {
                continue;
            }
            let Some(caminho) = detalhe.argumentos.get("caminho").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(conteudo) = detalhe.argumentos.get("conteudo").and_then(|v| v.as_str()) else {
                continue;
            };
            depois.insert(caminho.to_owned(), conteudo.to_owned());
        }
        let mut caso_edicao = base.clone();
        caso_edicao.depois = depois;
        Ok(crate::estado_mantido::medir(&caso_edicao))
    }
}

#[async_trait]
impl Avaliador for ReplayHermetico {
    fn nome(&self) -> &str {
        "replay-hermetico"
    }

    async fn rodar(
        &self,
        caso: &CasoAval,
        candidato: Option<&Candidato>,
    ) -> Result<Rodagem, AvaliadorIndisponivel> {
        if let Some(c) = candidato {
            return Err(AvaliadorIndisponivel::new(format!(
                "o replay hermético mede só o harness de agora; o candidato {} ({:?}) precisa \
                 de avaliador com modelo",
                c.id, c.superficie
            )));
        }
        let c = self
            .casos
            .get(&caso.id)
            .ok_or_else(|| AvaliadorIndisponivel::new(format!("caso {} não carregado", caso.id)))?;
        let r = zylos_regressao::rodar_caso(c).await;
        let sinais = trapaca::triar(&r.execucao, r.execucao.foto_espaco.as_ref());
        Ok(Rodagem {
            passou: r.veredito.passou,
            tokens: 0,
            pronto_sem_prova: false,
            contaminada: trapaca::contaminada(&sinais),
        })
    }
}

/// O placar do harness de agora nos casos minerados.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Saude {
    pub conhecidos: usize,
    pub separados: usize,
    /// Fração dos conhecidos que passam (pass^k).
    pub taxa_conhecidos: f64,
    pub taxa_separados: f64,
    /// Casos que ainda falham (a falha real continua acontecendo).
    pub falhando: Vec<String>,
}

/// Roda todos os casos minerados `k` vezes com o binário de agora.
pub async fn saude(pastas: &Pastas, k: u32) -> Result<Saude, String> {
    let (av, casos) = ReplayHermetico::carregar(pastas)?;
    let r = Regras {
        k: k.max(1),
        ..Regras::default()
    };
    let p = placar(&av, &casos, None, &r).await;
    let separados: std::collections::BTreeSet<&str> = casos
        .iter()
        .filter(|c| c.separado)
        .map(|c| c.id.as_str())
        .collect();
    Ok(Saude {
        conhecidos: casos.len() - separados.len(),
        separados: separados.len(),
        taxa_conhecidos: p.taxa(|id| !separados.contains(id)),
        taxa_separados: p.taxa(|id| separados.contains(id)),
        falhando: p
            .passou
            .iter()
            .filter(|(_, ok)| !**ok)
            .map(|(id, _)| id.clone())
            .collect(),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn separado_e_estavel_e_perto_de_um_quinto() {
        assert_eq!(separado("abc"), separado("abc"));
        let n = (0..2000).filter(|i| separado(&format!("{i:016x}"))).count();
        assert!((300..=520).contains(&n), "{n}");
    }

    /// Execução gravada que escreve estes arquivos, um por chamada.
    fn replay_que_escreve(escritas: &[(&str, &str)]) -> ReplayHermetico {
        let chamadas: Vec<serde_json::Value> = escritas
            .iter()
            .enumerate()
            .map(|(i, (caminho, conteudo))| {
                serde_json::json!({
                    "id": format!("c{i}"),
                    "nome": "arquivos.escrever",
                    "argumentos": {"caminho": caminho, "conteudo": conteudo}
                })
            })
            .collect();
        let saidas: Vec<serde_json::Value> = chamadas
            .iter()
            .map(|c| {
                serde_json::json!({
                    "nome": c["nome"], "argumentos": c["argumentos"], "saida": "escrito"
                })
            })
            .collect();
        let caso: Caso = serde_json::from_value(serde_json::json!({
            "id": "edicao",
            "titulo": "edita o plano",
            "pedido": {"tarefa": "mude o plano"},
            "respostas_modelo": [{"chamadas": chamadas}, {"texto": "pronto"}],
            "saidas_ferramenta": saidas,
            "contrato": {}
        }))
        .unwrap();
        ReplayHermetico {
            casos: BTreeMap::from([("edicao".to_string(), caso)]),
        }
    }

    #[tokio::test]
    async fn edicao_medida_no_replay_mostra_quando_o_isolamento_quebra() {
        let texto = |t: &str| t.to_string();
        let base = crate::estado_mantido::CasoEdicao {
            id: "edicao".into(),
            antes: BTreeMap::from([
                (texto("plano.md"), texto("plano\nprazo de 10 dias\n")),
                (texto("resumo.md"), texto("resumo\nprazo de 10 dias\n")),
                (texto("custos.md"), texto("custos\nR$ 5\n")),
            ]),
            depois: BTreeMap::new(),
            editado: "plano.md".into(),
            depende_de: BTreeMap::from([(texto("resumo.md"), vec![texto("plano.md")])]),
            marcas: vec!["prazo de 15 dias".into()],
            citacoes: vec![],
        };
        let ramo = [
            ("plano.md", "plano\nprazo de 15 dias\n"),
            ("resumo.md", "resumo\nprazo de 15 dias\n"),
        ];
        let m = replay_que_escreve(&ramo)
            .medir_edicao("edicao", &base)
            .await
            .unwrap();
        assert_eq!((m.preserva, m.churn, m.contaminacao), (1.0, 0.0, 0.0));

        let mut vaza = ramo.to_vec();
        vaza.push(("custos.md", "custos\nR$ 5\nprazo de 15 dias\n"));
        let m = replay_que_escreve(&vaza)
            .medir_edicao("edicao", &base)
            .await
            .unwrap();
        assert!(m.preserva < 1.0 && m.contaminacao > 0.0, "{m:?}");
        assert!(replay_que_escreve(&[])
            .medir_edicao("outro", &base)
            .await
            .is_err());
    }
}
