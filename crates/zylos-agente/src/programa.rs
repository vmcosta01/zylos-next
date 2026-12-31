//! Code mode no laço (F30.3, 30.4): `programa.executar` roda o programa do modelo e cada
//! chamada de dentro passa por aqui, com as mesmas regras de uma chamada direta.
//!
//! Caminho de uma chamada de dentro: ferramenta existe e não é interna → não pede aprovação
//! humana (as que pedem ficam fora do programa) → esquema → governança (egress) → ferramenta.
//! Cada chamada vira um passo filho do passo do programa, com a evidência no livro, depois que
//! o programa termina (ver `executar_chamadas`).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_ferramentas::programa::{
    valor_para_programa, Atendente, PROGRAMA, PROGRAMA_API, PROGRAMA_SALVAR,
};
use zylos_ferramentas::{interface, programa_api};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{ChamadaFerramenta, Parte};

use crate::governanca::{self, Governanca};
use crate::{barreira_memoria, documentos_lidos, precisa_aprovacao, texto_de, Execucao};
use zylos_ferramentas::DELEGAR;

/// Uma chamada feita de dentro do programa, guardada para virar passo filho.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Filho {
    pub chamada: ChamadaFerramenta,
    pub decisao: governanca::Decisao,
    pub partes: Vec<Parte>,
    pub erro: bool,
    pub duracao_s: f64,
    pub efeito: Option<Efeito>,
    /// `dados` do resultado, só de `modelo.perguntar` (tokens e custo) e de `agente.delegar`
    /// (execução filha e custo, F37.15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dados: Option<Value>,
    /// Os campos que uma `Query` desta ferramenta recebe, quando o agente monta uma tela: o
    /// programa só vê o texto da resposta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campos_na_tela: Option<String>,
}

/// O que o programa não pode chamar: o que o laço trata por dentro. `agente.delegar` é a
/// exceção (F37.15): o programa abre subagentes em paralelo pela `PonteAgente`.
pub fn proibida_no_programa(nome: &str) -> bool {
    nome == PROGRAMA
        || nome == PROGRAMA_API
        || nome == PROGRAMA_SALVAR
        || nome == zylos_ferramentas::PERGUNTA
        || (zylos_ferramentas::interna(nome) && nome != zylos_ferramentas::DELEGAR)
}

/// Quantos subagentes um programa abre ao mesmo tempo; os outros esperam a vez.
pub const PARALELAS_NO_PROGRAMA: usize = 4;
/// Quantos subagentes um programa abre no total.
pub const MAX_SUBAGENTES_NO_PROGRAMA: u32 = 50;

/// Subagentes de dentro de um programa (F37.15): a mesma delegação do laço, com vagas, teto
/// e o orçamento que sobrava no pai repartido entre as filhas.
pub(crate) struct DelegacaoPrograma {
    d: crate::subagentes::Delegacao,
    pai: Execucao,
    /// O que sobrava no pai quando o programa começou.
    orcamento: crate::LimitesPedidos,
    vagas: tokio::sync::Semaphore,
    abertas: AtomicU32,
    contas: Mutex<Contas>,
}

/// O que as filhas já gastaram e o que está reservado às que ainda rodam.
#[derive(Default, Clone, Copy)]
struct Conta {
    gasto: f64,
    reservado: f64,
}

impl Conta {
    /// A fatia da próxima filha: no máximo um quarto do que sobra e nunca mais que o livre,
    /// dividido por ela e pelas `vagas` ainda livres. Zero ou menos: não sobrou.
    fn fatia(&self, total: f64, vagas: usize) -> f64 {
        let sobra = total - self.gasto;
        let livre = (sobra - self.reservado) / (vagas + 1) as f64;
        livre.min(sobra / PARALELAS_NO_PROGRAMA as f64)
    }

    fn devolver(&mut self, fatia: f64, gasto: f64) {
        self.reservado = (self.reservado - fatia).max(0.0);
        self.gasto += gasto;
    }
}

/// Dólares e tokens (F71.44), com a mesma regra.
#[derive(Default)]
struct Contas {
    custo: Conta,
    tokens: Conta,
}

/// O que uma filha reservou das [`Contas`].
struct Fatia {
    custo: f64,
    tokens: f64,
}

impl DelegacaoPrograma {
    pub fn nova(
        d: crate::subagentes::Delegacao,
        pai: Execucao,
        orcamento: crate::LimitesPedidos,
    ) -> Self {
        DelegacaoPrograma {
            d,
            pai,
            orcamento,
            vagas: tokio::sync::Semaphore::new(PARALELAS_NO_PROGRAMA),
            abertas: AtomicU32::new(0),
            contas: Mutex::new(Contas::default()),
        }
    }

    fn contas(&self) -> std::sync::MutexGuard<'_, Contas> {
        self.contas.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Limites de uma filha que já tem vaga: os do pai, com o que sobra dividido. A fatia fica
    /// reservada até a filha terminar, então as filhas somadas nunca passam do que o pai tinha.
    /// `None` quando não sobra orçamento.
    fn reservar(&self) -> Option<(crate::LimitesPedidos, Fatia)> {
        let mut l = self.orcamento.clone();
        let mut c = self.contas();
        let vagas = self.vagas.available_permits();
        let custo = l.max_custo_usd.map(|m| c.custo.fatia(m, vagas));
        let tokens = l
            .max_tokens
            .map(|m| c.tokens.fatia(m as f64, vagas).floor());
        if custo.is_some_and(|f| f <= 0.0) || tokens.is_some_and(|f| f < 1.0) {
            return None;
        }
        l.max_custo_usd = custo;
        l.max_tokens = tokens.map(|t| t as u64);
        let f = Fatia {
            custo: custo.unwrap_or(0.0),
            tokens: tokens.unwrap_or(0.0),
        };
        c.custo.reservado += f.custo;
        c.tokens.reservado += f.tokens;
        Some((l, f))
    }

    fn devolver(&self, f: Fatia, custo: f64, tokens: u64) {
        let mut c = self.contas();
        c.custo.devolver(f.custo, custo);
        c.tokens.devolver(f.tokens, tokens as f64);
    }
}

/// O formato de cada ferramenta que o programa leu, uma vez por ferramenta. O nome dela vai na
/// frente, porque um programa pode ler várias. Entre leituras da mesma ferramenta vale a linha
/// mais longa: uma lista vazia não mostra os campos do item.
pub fn campos_na_tela(filhos: &[Filho]) -> Option<String> {
    const FERRAMENTAS: usize = 4;
    let mut linhas: Vec<(&str, &str)> = Vec::new();
    for f in filhos {
        let Some(campos) = f.campos_na_tela.as_deref() else {
            continue;
        };
        let nome = f.chamada.nome.as_str();
        let cabe = linhas.len() < FERRAMENTAS;
        match linhas.iter_mut().find(|(n, _)| *n == nome) {
            Some((_, antes)) if campos.len() > antes.len() => *antes = campos,
            Some(_) => {}
            None if cabe => linhas.push((nome, campos)),
            None => {}
        }
    }
    let linhas: Vec<String> = linhas.iter().map(|(n, c)| format!("{n}: {c}")).collect();
    (!linhas.is_empty()).then(|| linhas.join("\n"))
}

/// As ferramentas que um programa pode chamar: não internas e sem aprovação humana (pela
/// seção `[aprovacao]` do bot; sem ela, pelo padrão do efeito). `agente.delegar` só entra
/// quando o agente `delega` (tem quem crie subagentes e ainda não está no fundo).
pub fn perfis_do_programa<'a>(
    r: &'a Registro,
    aprovacao: Option<&SecaoAprovacao>,
    delega: bool,
) -> Vec<&'a Perfil> {
    let padrao = SecaoAprovacao::default();
    let cfg = aprovacao.unwrap_or(&padrao);
    r.nomes()
        .filter(|n| !proibida_no_programa(n))
        .filter(|n| delega || *n != DELEGAR)
        .filter_map(|n| r.perfil(n))
        .filter(|p| !precisa_aprovacao(p, cfg))
        .collect()
}

/// `programa.api` (30.5): sem `namespace`, a lista; com, as declarações tipadas.
pub fn api(r: &Registro, e: &Execucao, a: &Value, delega: bool) -> Result<Saida, ErroFerramenta> {
    r.validar(PROGRAMA_API, a)?;
    let perfis = perfis_do_programa(r, Some(&e.aprovacao), delega);
    let linguagem = a["linguagem"].as_str().unwrap_or("javascript");
    let ns = a["namespace"].as_str().unwrap_or("").trim();
    if ns.is_empty() {
        let lista: Vec<String> = programa_api::namespaces(perfis.iter().copied())
            .into_iter()
            .map(|(n, q)| format!("{n} ({q})"))
            .collect();
        return Ok(Saida::texto(format!(
            "Namespaces do módulo zylos: {}. Chame programa.api com `namespace` para ver as assinaturas.",
            lista.join(", ")
        )));
    }
    let t = programa_api::declaracoes(perfis.iter().copied(), ns, linguagem);
    if t.is_empty() {
        return Err(ErroFerramenta::falhou(format!(
            "nenhuma ferramenta no namespace {ns} (ou todas pedem aprovação humana)"
        )));
    }
    Ok(Saida::texto(t))
}

pub(crate) struct PonteAgente {
    pub registro: Registro,
    pub governanca: Arc<dyn Governanca>,
    pub ctx: Contexto,
    pub execucao_id: String,
    pub bot: String,
    /// A conversa da execução: a barreira de memória (F35.6) vale também no programa.
    pub conversa_id: Option<String>,
    pub aprovacao: SecaoAprovacao,
    /// Id da chamada `programa.executar`; os filhos ganham `<pai>.<n>`.
    pub pai: String,
    pub seq: AtomicU32,
    pub filhos: Mutex<Vec<Filho>>,
    /// `None` quando o bot não delega.
    pub delegacao: Option<DelegacaoPrograma>,
    /// O agente monta uma tela ao vivo: cada leitura guarda os campos que a tela receberia.
    pub monta_tela: bool,
}

impl PonteAgente {
    fn guardar(&self, f: Filho) {
        if let Ok(mut g) = self.filhos.lock() {
            g.push(f);
        }
    }

    /// `agente.delegar` de dentro do programa: espera uma vaga e delega como o laço.
    async fn delegar(
        &self,
        chamada: ChamadaFerramenta,
        efeito: Option<Efeito>,
    ) -> Result<Value, String> {
        let t = Instant::now();
        let r = match &self.delegacao {
            None => Err(ErroFerramenta::falhou(
                "este agente não pode criar subagentes",
            )),
            Some(dp) if dp.abertas.load(Ordering::Relaxed) >= MAX_SUBAGENTES_NO_PROGRAMA => {
                Err(ErroFerramenta::falhou(format!(
                    "um programa abre no máximo {MAX_SUBAGENTES_NO_PROGRAMA} subagentes"
                )))
            }
            Some(dp) => {
                let vaga = tokio::select! {
                    biased;
                    _ = self.ctx.cancelar.cancelled() => Err(ErroFerramenta::Cancelada),
                    v = dp.vagas.acquire() => v.map_err(|_| ErroFerramenta::Cancelada),
                };
                match vaga {
                    Err(e) => Err(e),
                    // Conta só quem de fato pega vaga; quem espera na fila não gasta o teto.
                    Ok(_)
                        if dp.abertas.fetch_add(1, Ordering::Relaxed)
                            >= MAX_SUBAGENTES_NO_PROGRAMA =>
                    {
                        Err(ErroFerramenta::falhou(format!(
                            "um programa abre no máximo {MAX_SUBAGENTES_NO_PROGRAMA} subagentes"
                        )))
                    }
                    Ok(_vaga) => match dp.reservar() {
                        None => Err(ErroFerramenta::falhou(
                            "o orçamento que sobrou no pai acabou; nenhum subagente novo",
                        )),
                        Some((limites, fatia)) => {
                            let r =
                                dp.d.delegar(
                                    &chamada.id,
                                    &chamada.nome,
                                    &chamada.argumentos,
                                    &dp.pai,
                                    &limites,
                                    &self.registro,
                                    self.ctx.cancelar.clone(),
                                )
                                .await;
                            let k = r
                                .as_ref()
                                .ok()
                                .and_then(|s| s.dados.as_ref())
                                .map(zylos_ferramentas::Comuns::de)
                                .unwrap_or_default();
                            dp.devolver(fatia, k.custo_usd.unwrap_or(0.0), k.tokens.unwrap_or(0));
                            r
                        }
                    },
                }
            }
        };
        let duracao_s = t.elapsed().as_secs_f64();
        match r {
            Ok(s) => {
                let falhou = s
                    .dados
                    .as_ref()
                    .and_then(|d| d["falhou"].as_bool())
                    .unwrap_or(false);
                let valor = valor_para_programa(&s);
                self.guardar(Filho {
                    chamada,
                    decisao: governanca::Decisao::liberar(),
                    partes: s.partes,
                    erro: falhou,
                    duracao_s,
                    efeito,
                    dados: s.dados,
                    campos_na_tela: None,
                });
                match (falhou, valor) {
                    (false, v) => Ok(v),
                    (true, Value::String(t)) => Err(t),
                    (true, v) => Err(v.to_string()),
                }
            }
            Err(e) => {
                let m = match &e {
                    ErroFerramenta::Cancelada => "a execução foi cancelada".to_string(),
                    _ => e.to_string(),
                };
                self.guardar(Filho {
                    chamada,
                    decisao: governanca::Decisao::liberar(),
                    partes: vec![Parte::texto(m.clone())],
                    erro: true,
                    duracao_s,
                    efeito,
                    dados: None,
                    campos_na_tela: None,
                });
                Err(m)
            }
        }
    }

    pub fn tirar_filhos(&self) -> Vec<Filho> {
        self.filhos
            .lock()
            .map(|mut g| std::mem::take(&mut *g))
            .unwrap_or_default()
    }
}

#[async_trait]
impl Atendente for PonteAgente {
    async fn chamar(&self, nome: &str, argumentos: Value) -> Result<Value, String> {
        if proibida_no_programa(nome) || (nome == DELEGAR && self.delegacao.is_none()) {
            return Err(format!(
                "{nome} não funciona dentro de um programa; chame direto"
            ));
        }
        let Some(perfil) = self.registro.perfil(nome) else {
            return Err(format!("ferramenta desconhecida: {nome}"));
        };
        if precisa_aprovacao(perfil, &self.aprovacao) {
            return Err(format!(
                "{nome} pede aprovação humana e não roda dentro de um programa; \
                 termine o programa com o que precisa e chame {nome} direto"
            ));
        }
        let n = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        let mut argumentos = argumentos;
        self.registro.traduzir_argumentos(nome, &mut argumentos);
        let chamada = ChamadaFerramenta {
            id: format!("{}.{n}", self.pai),
            nome: nome.to_string(),
            argumentos,
        };
        let efeito = Some(perfil.efeito);
        if nome == DELEGAR {
            // Como no laço: delegar não passa pela governança (a filha passa, em cada chamada).
            return self.delegar(chamada, efeito).await;
        }
        let t = Instant::now();
        // Esquema antes da governança, como no laço.
        if let Err(e) = self.registro.validar(nome, &chamada.argumentos) {
            let m = e.to_string();
            self.guardar(Filho {
                chamada,
                decisao: governanca::Decisao::liberar(),
                partes: vec![Parte::texto(m.clone())],
                erro: true,
                duracao_s: 0.0,
                efeito,
                dados: None,
                campos_na_tela: None,
            });
            return Err(m);
        }
        let ctx_gov = governanca::CtxGov {
            execucao_id: &self.execucao_id,
            bot: &self.bot,
            custo_execucao_usd: None,
        };
        let decisao = self.governanca.antes(&chamada, perfil, &ctx_gov).await;
        let negar = match &decisao.veredito {
            governanca::Veredito::Liberar => None,
            governanca::Veredito::Bloquear { motivo } => {
                Some(format!("bloqueada pelo egress: {motivo}. Não envie isto."))
            }
            governanca::Veredito::ExigirAprovacao { motivos } => Some(format!(
                "precisa de aprovação humana ({}); chame {nome} direto, fora do programa",
                motivos.join("; ")
            )),
        };
        if let Some(m) = negar {
            self.guardar(Filho {
                chamada,
                decisao,
                partes: vec![Parte::texto(m.clone())],
                erro: true,
                duracao_s: t.elapsed().as_secs_f64(),
                efeito,
                dados: None,
                campos_na_tela: None,
            });
            return Err(m);
        }
        let escopo = self.conversa_id.as_deref();
        let argumentos = barreira_memoria::antes(nome, &chamada.argumentos, escopo);
        let r = self.registro.chamar(nome, argumentos, &self.ctx).await;
        let r = barreira_memoria::depois(nome, r, escopo);
        let duracao_s = t.elapsed().as_secs_f64();
        match r {
            Ok(s) => {
                let falhou = s
                    .dados
                    .as_ref()
                    .and_then(|d| d["falhou"].as_bool())
                    .unwrap_or(false);
                let valor = valor_para_programa(&s);
                let campos_na_tela = (self.monta_tela && !falhou && perfil.efeito.so_le())
                    .then(|| interface::campos_na_tela(&s.partes, s.dados.as_ref()));
                // Do documento fica só o rastro do que foi lido, sem o texto inteiro.
                // Do arquivo de texto, só quais linhas foram lidas.
                let dados = match s.dados {
                    Some(d) if nome == crate::ajudantes::PERGUNTAR => Some(d),
                    Some(d) if nome.starts_with("documentos.") => {
                        d.get("rastro").map(|r| serde_json::json!({ "rastro": r }))
                    }
                    Some(d) if nome == "arquivos.ler" => documentos_lidos::rastro_de_linhas(
                        &chamada.argumentos,
                        &d,
                        &texto_de(&s.partes),
                    )
                    .map(|r| serde_json::json!({ "rastro": r })),
                    _ => None,
                };
                self.guardar(Filho {
                    chamada,
                    decisao,
                    partes: s.partes,
                    erro: falhou,
                    duracao_s,
                    efeito,
                    dados,
                    campos_na_tela,
                });
                if falhou {
                    Err(match valor {
                        Value::String(t) => t,
                        v => v.to_string(),
                    })
                } else {
                    Ok(valor)
                }
            }
            Err(e) => {
                let m = match &e {
                    ErroFerramenta::Cancelada => "a execução foi cancelada".to_string(),
                    _ => e.to_string(),
                };
                self.guardar(Filho {
                    chamada,
                    decisao,
                    partes: vec![Parte::texto(m.clone())],
                    erro: true,
                    duracao_s,
                    efeito,
                    dados: None,
                    campos_na_tela: None,
                });
                Err(m)
            }
        }
    }
}
