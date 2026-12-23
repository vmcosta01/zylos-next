//! 33.15, lote 2: as peças reais do ciclo de correção, sem depender do gateway.
//!
//! - [`ExecutorRunbook`]: segue o `.runbook.yaml` do documento passo a passo (pré-condições,
//!   passos pelo grafo `on_success`/`on_failure`, validações). Cada comando passa antes pelo
//!   classificador de risco (34.1): só o que roda direto (`seguro` ou `baixo`) roda; o resto,
//!   e todo passo com `human_approval_required`, para a execução sem inventar falha.
//! - [`JuizModelo`] e [`RedatorModelo`]: o juiz e o redator por modelo. O juiz só pode apontar
//!   achados que um passo executado prova (o comando tem de ser o de um passo, e a saída e o
//!   código vêm da execução, nunca do modelo).
//! - [`EnsaioRunbook`]: roda o runbook corrigido de novo; só passa se tudo que rodou deu certo.
//!
//! Quem roda o comando ([`Comando`]) e quem responde ([`Modelo`]) são traits: o gateway liga o
//! sandbox (`codigo.executar`) e o modelo do bot, dentro do teto diário da evolução.

use std::collections::HashMap;
use std::future::Future;
use std::path::Path;

use serde::Deserialize;
use serde_json::json;

use crate::busca::Incidente;
use crate::correcao::{
    Ensaio, Execucao, Executor, Juiz, PassoExecutado, PedidoCorrecao, Redator, Veredito,
};
use crate::familia::Tipo;
use crate::indice::Documento;
use crate::metodo::Achado;
use crate::portao::Correcao;
use crate::runbook::{Passo, RunbookSpec, Verificacao};

/// Roda um comando de shell num lugar isolado e devolve o passo.
pub trait Comando: Send + Sync {
    fn rodar(
        &self,
        id: &str,
        comando: &str,
        tempo_s: u64,
    ) -> impl Future<Output = PassoExecutado> + Send;
}

/// Responde a um pedido em texto (um modelo).
pub trait Modelo: Send + Sync {
    fn completar(
        &self,
        sistema: &str,
        texto: &str,
    ) -> impl Future<Output = Result<String, String>> + Send;
}

/// Tempo de um passo sem `timeout_seconds`.
pub const TEMPO_PADRAO_S: u64 = 60;
/// Teto de passos numa execução (o grafo pode ter laço).
pub const MAX_PASSOS: usize = 40;

/// O `.runbook.yaml` de um documento: ele mesmo ou o par.
pub fn yaml_do_documento(doc: &Documento) -> Option<String> {
    let y = if doc.tipo == Tipo::RunbookYaml {
        doc.caminho.clone()
    } else {
        doc.pares
            .iter()
            .find(|p| p.ends_with(".runbook.yaml"))
            .cloned()?
    };
    caminho_dentro(&y).then_some(y)
}

/// Caminho relativo que não sai da raiz (`Path::join` com absoluto descartaria a raiz).
pub fn caminho_dentro(rel: &str) -> bool {
    let p = Path::new(rel);
    !p.is_absolute()
        && p.components().all(|c| {
            matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
}

/// O que um passo espera: `exit_code:N` (o padrão é 0).
fn codigo_esperado(expected: Option<&str>) -> i32 {
    expected
        .and_then(|e| {
            e.split('|')
                .find_map(|p| p.trim().strip_prefix("exit_code:"))
        })
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or(0)
}

/// Por que o comando não chegou a rodar (passo sem código de saída).
fn nao_rodou(p: &PassoExecutado) -> String {
    format!("o comando não rodou: {}", corte(p.saida.trim(), 300))
}

/// Pode rodar sem uma pessoa?
fn risco_ok(comando: &str) -> Result<(), String> {
    let a = zylos_risco_comando::avaliar(
        comando,
        &zylos_risco_comando::ContextoRisco::do_ambiente(None),
    );
    if a.nivel.roda_direto() {
        Ok(())
    } else {
        Err(format!(
            "o comando pede confirmação (risco {}): {}",
            a.nivel.nome(),
            a.explicacao().trim_end()
        ))
    }
}

/// Executor real: segue o runbook YAML.
pub struct ExecutorRunbook<'a, C> {
    pub raiz: &'a Path,
    pub comando: &'a C,
}

/// Para onde ir depois de um passo.
enum Proximo {
    Passo(usize),
    Fim,
    Parar(String),
}

impl<C: Comando> ExecutorRunbook<'_, C> {
    async fn verificar(
        &self,
        tipo: &str,
        i: usize,
        v: &Verificacao,
        passos: &mut Vec<PassoExecutado>,
    ) -> Result<bool, String> {
        risco_ok(&v.command)?;
        let mut p = self
            .comando
            .rodar(&format!("{tipo}{}", i + 1), &v.command, TEMPO_PADRAO_S)
            .await;
        let esperado = codigo_esperado(v.expected.as_deref());
        p.ok = p.codigo == Some(esperado);
        let resultado = match p.codigo {
            Some(_) => Ok(p.ok),
            None => Err(nao_rodou(&p)),
        };
        passos.push(p);
        resultado
    }

    fn destino(
        &self,
        alvo: Option<&str>,
        atual: usize,
        ids: &HashMap<&str, usize>,
        ok: bool,
    ) -> Proximo {
        match alvo {
            None if ok => Proximo::Passo(atual + 1),
            None => Proximo::Parar("passo falhou sem on_failure".into()),
            Some("continue" | "warn") => Proximo::Passo(atual + 1),
            Some("done") => Proximo::Fim,
            Some(a @ ("abort" | "rollback" | "escalate")) => {
                Proximo::Parar(format!("o runbook manda {a}"))
            }
            Some(id) => match ids.get(id) {
                Some(&j) => Proximo::Passo(j),
                None if ok => Proximo::Passo(atual + 1),
                None => Proximo::Parar(format!("o runbook manda {id}")),
            },
        }
    }

    /// Roda o texto de um runbook YAML.
    pub async fn executar_texto(&self, texto: &str) -> Execucao {
        let spec: RunbookSpec = match serde_yaml::from_str(texto) {
            Ok(s) => s,
            Err(e) => {
                return Execucao {
                    ok: false,
                    resumo: format!("o runbook YAML não carrega: {e}"),
                    passos: Vec::new(),
                }
            }
        };
        let mut passos = Vec::new();
        let mut parou: Option<String> = None;
        let mut falhou = false;
        for (i, v) in spec.preconditions.iter().enumerate() {
            match self.verificar("pre", i, v, &mut passos).await {
                Ok(true) => {}
                Ok(false) => {
                    falhou = true;
                    parou = Some(format!("a pré-condição \"{}\" falhou", v.check));
                    break;
                }
                Err(e) => {
                    parou = Some(format!("pré-condição \"{}\": {e}", v.check));
                    break;
                }
            }
        }
        if parou.is_none() {
            let ids: HashMap<&str, usize> = spec
                .steps
                .iter()
                .enumerate()
                .map(|(i, p)| (p.id.as_str(), i))
                .collect();
            let mut atual = 0usize;
            let mut contados = 0usize;
            while atual < spec.steps.len() {
                contados += 1;
                if contados > MAX_PASSOS {
                    parou = Some(format!("mais de {MAX_PASSOS} passos: laço no runbook"));
                    break;
                }
                let p: &Passo = &spec.steps[atual];
                if p.human_approval_required {
                    parou = Some(format!("o passo {} pede uma pessoa", p.id));
                    break;
                }
                let Some(cmd) = p.command.as_deref().filter(|c| !c.trim().is_empty()) else {
                    // notify, log, wait: nada a executar aqui.
                    match self.destino(p.on_success.as_deref(), atual, &ids, true) {
                        Proximo::Passo(j) => atual = j,
                        Proximo::Fim => break,
                        Proximo::Parar(m) => {
                            parou = Some(m);
                            break;
                        }
                    }
                    continue;
                };
                if let Err(e) = risco_ok(cmd) {
                    parou = Some(format!("passo {}: {e}", p.id));
                    break;
                }
                let tentativas = p
                    .retry
                    .as_ref()
                    .map(|r| r.max_attempts.clamp(1, 5))
                    .unwrap_or(1);
                let tempo = p
                    .timeout_seconds
                    .map(u64::from)
                    .unwrap_or(TEMPO_PADRAO_S)
                    .clamp(1, 300);
                let mut ex = PassoExecutado::default();
                for _ in 0..tentativas {
                    ex = self.comando.rodar(&p.id, cmd, tempo).await;
                    ex.ok = ex.codigo == Some(0);
                    if ex.ok {
                        break;
                    }
                }
                if ex.codigo.is_none() {
                    // Falha do ambiente, não do passo: `on_failure` não vale.
                    parou = Some(format!("passo {}: {}", p.id, nao_rodou(&ex)));
                    passos.push(ex);
                    break;
                }
                let ok = ex.ok;
                passos.push(ex);
                let alvo = if ok { &p.on_success } else { &p.on_failure };
                if !ok && !matches!(alvo.as_deref(), Some("continue" | "warn")) {
                    falhou = true;
                }
                match self.destino(alvo.as_deref(), atual, &ids, ok) {
                    Proximo::Passo(j) => atual = j,
                    Proximo::Fim => break,
                    Proximo::Parar(m) => {
                        parou = Some(m);
                        break;
                    }
                }
            }
        }
        if parou.is_none() && !falhou {
            for (i, v) in spec.validation.iter().enumerate() {
                match self.verificar("validacao", i, v, &mut passos).await {
                    Ok(true) => {}
                    Ok(false) => {
                        falhou = true;
                        parou = Some(format!("a validação \"{}\" falhou", v.check));
                        break;
                    }
                    Err(e) => {
                        parou = Some(format!("validação \"{}\": {e}", v.check));
                        break;
                    }
                }
            }
        }
        let rodados = passos.iter().filter(|p| p.codigo.is_some()).count();
        let erros = passos
            .iter()
            .filter(|p| !p.ok && p.codigo.is_some())
            .count();
        let ok = parou.is_none() && !falhou && erros == 0;
        let resumo = match &parou {
            None if ok => format!("{rodados} comandos, todos ok"),
            None => format!("{rodados} comandos, {erros} falharam"),
            Some(m) => format!("{rodados} comandos, {erros} falharam; parou: {m}"),
        };
        Execucao { ok, resumo, passos }
    }
}

impl<C: Comando> Executor for ExecutorRunbook<'_, C> {
    async fn executar(&self, doc: &Documento, _inc: &Incidente) -> Execucao {
        let Some(y) = yaml_do_documento(doc) else {
            return Execucao {
                ok: false,
                resumo: "o documento não tem runbook YAML: nada executável".into(),
                passos: Vec::new(),
            };
        };
        match std::fs::read_to_string(self.raiz.join(&y)) {
            Ok(t) => self.executar_texto(&t).await,
            Err(e) => Execucao {
                ok: false,
                resumo: format!("{y} não abriu: {e}"),
                passos: Vec::new(),
            },
        }
    }
}

/// Tira o primeiro objeto JSON de uma resposta (com ou sem cerca de código).
pub fn json_da_resposta<T: for<'de> Deserialize<'de>>(texto: &str) -> Option<T> {
    let ini = texto.find('{')?;
    let fim = texto.rfind('}')?;
    if fim <= ini {
        return None;
    }
    serde_json::from_str(&texto[ini..=fim]).ok()
}

fn corte(s: &str, n: usize) -> &str {
    if s.len() <= n {
        return s;
    }
    let mut i = n;
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    &s[..i]
}

fn passos_em_texto(exec: &Execucao) -> String {
    exec.passos
        .iter()
        .map(|p| {
            format!(
                "- passo {} ({}), código {:?}\n  comando: {}\n  saída: {}",
                p.id,
                if p.ok { "ok" } else { "falhou" },
                p.codigo,
                p.comando,
                corte(&p.saida, 1500)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// O que o juiz pede ao modelo.
pub const SISTEMA_JUIZ: &str = "Você é o juiz de uma execução de runbook do zylos. Outro \
processo executou o runbook; você não executou nada. Diga se o incidente ficou resolvido \
seguindo o documento e quais falhas vêm do DOCUMENTO (comando errado, caminho que não existe, \
passo que falta), não do ambiente. Só aponte achado de um passo que aparece na execução, \
copiando o comando exato. Responda só com JSON: {\"resolvido\": bool, \"motivo\": \"...\", \
\"achados\": [{\"titulo\": \"...\", \"comando\": \"...\"}]}.";

#[derive(Deserialize, Default)]
struct RespostaJuiz {
    #[serde(default)]
    resolvido: bool,
    #[serde(default)]
    motivo: String,
    #[serde(default)]
    achados: Vec<AchadoJuiz>,
}

#[derive(Deserialize)]
struct AchadoJuiz {
    #[serde(default)]
    titulo: String,
    #[serde(default)]
    comando: String,
}

/// Juiz por modelo.
pub struct JuizModelo<'a, M> {
    pub modelo: &'a M,
    pub raiz: &'a Path,
}

impl<M: Modelo> Juiz for JuizModelo<'_, M> {
    async fn julgar(&self, doc: &Documento, inc: &Incidente, exec: &Execucao) -> Veredito {
        let lido = if caminho_dentro(&doc.caminho) {
            std::fs::read_to_string(self.raiz.join(&doc.caminho)).map_err(|e| e.to_string())
        } else {
            Err("caminho fora da raiz".to_string())
        };
        let conteudo = match lido {
            Ok(t) => t,
            Err(e) => {
                return Veredito {
                    resolvido: false,
                    motivo: format!("o documento {} não abriu: {e}", doc.caminho),
                    achados: Vec::new(),
                }
            }
        };
        let texto = format!(
            "Incidente: {}\n{}\n\nDocumento {}:\n{}\n\nExecução: {}\n{}",
            inc.titulo,
            corte(&inc.descricao, 2000),
            doc.caminho,
            corte(&conteudo, 12000),
            exec.resumo,
            passos_em_texto(exec)
        );
        let r = match self.modelo.completar(SISTEMA_JUIZ, &texto).await {
            Ok(t) => t,
            Err(e) => {
                return Veredito {
                    resolvido: false,
                    motivo: format!("juiz sem resposta: {e}"),
                    achados: Vec::new(),
                }
            }
        };
        let Some(r) = json_da_resposta::<RespostaJuiz>(&r) else {
            return Veredito {
                resolvido: false,
                motivo: "juiz respondeu fora do formato".into(),
                achados: Vec::new(),
            };
        };
        // Interrogate: o achado vale só se o comando é de um passo executado; saída e código
        // vêm da execução. Achado sem passo fica sem código e é recusado depois.
        let achados = r
            .achados
            .into_iter()
            .map(|a| {
                // O mesmo comando pode estar numa pré-condição que passou e num passo que
                // falhou: a prova é o passo que falhou, quando houver.
                let mesmos = || {
                    exec.passos
                        .iter()
                        .filter(|p| p.comando.trim() == a.comando.trim())
                };
                match mesmos().find(|p| !p.ok).or_else(|| mesmos().next()) {
                    Some(p) => Achado {
                        titulo: a.titulo,
                        comando: p.comando.clone(),
                        saida: p.saida.clone(),
                        codigo: p.codigo,
                    },
                    None => Achado {
                        titulo: a.titulo,
                        comando: a.comando,
                        saida: String::new(),
                        codigo: None,
                    },
                }
            })
            .collect();
        Veredito {
            resolvido: r.resolvido,
            motivo: r.motivo,
            achados,
        }
    }
}

/// O que o redator pede ao modelo.
pub const SISTEMA_REDATOR: &str = "Você corrige documentos operacionais do zylos (runbooks). \
Recebe o documento, o par dele, a execução e os achados PROVADOS. Mude só o necessário para o \
documento funcionar: o .md e o .runbook.yaml juntos quando os dois existem, mesmo título, mesmo \
formato do YAML. Não invente caminhos, pacotes ou binários. Se a falha é do ambiente e não do \
documento, responda {\"correcoes\": []}. Responda só com JSON: {\"correcoes\": [{\"caminho\": \
\"...\", \"novo\": \"conteúdo inteiro do arquivo\"}]}.";

#[derive(Deserialize, Default)]
struct RespostaRedator {
    #[serde(default)]
    correcoes: Vec<Correcao>,
}

/// Redator por modelo.
pub struct RedatorModelo<'a, M> {
    pub modelo: &'a M,
}

impl<M: Modelo> Redator for RedatorModelo<'_, M> {
    async fn propor(&self, p: &PedidoCorrecao<'_>) -> Option<Vec<Correcao>> {
        let texto = json!({
            "incidente": p.incidente,
            "documento": p.documento.caminho,
            "arquivos": p.atuais.iter().map(|(c, t)| json!({"caminho": c, "conteudo": t})).collect::<Vec<_>>(),
            "execucao": {"resumo": p.execucao.resumo, "passos": passos_em_texto(p.execucao)},
            "achados_provados": p.achados,
            "recusas_da_tentativa_anterior": p.recusas,
        })
        .to_string();
        let r = self.modelo.completar(SISTEMA_REDATOR, &texto).await.ok()?;
        let r: RespostaRedator = json_da_resposta(&r)?;
        let cs: Vec<Correcao> = r
            .correcoes
            .into_iter()
            .filter(|c| !c.caminho.trim().is_empty() && !c.novo.trim().is_empty())
            .collect();
        (!cs.is_empty()).then_some(cs)
    }
}

/// Ensaio: roda o runbook corrigido de novo.
pub struct EnsaioRunbook<'a, C> {
    pub raiz: &'a Path,
    pub comando: &'a C,
}

impl<C: Comando> Ensaio for EnsaioRunbook<'_, C> {
    async fn ensaiar(&self, doc: &Documento, correcoes: &[Correcao]) -> Result<String, String> {
        let Some(y) = yaml_do_documento(doc) else {
            return Ok("sem runbook YAML: o ensaio é só o portão estático".into());
        };
        let texto = match correcoes.iter().find(|c| c.caminho == y) {
            Some(c) => c.novo.clone(),
            None => std::fs::read_to_string(self.raiz.join(&y)).map_err(|e| e.to_string())?,
        };
        let ex = ExecutorRunbook {
            raiz: self.raiz,
            comando: self.comando,
        }
        .executar_texto(&texto)
        .await;
        if ex.ok {
            Ok(format!("ensaio do runbook corrigido: {}", ex.resumo))
        } else {
            Err(format!("o runbook corrigido ainda falha: {}", ex.resumo))
        }
    }
}
