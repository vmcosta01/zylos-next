//! 33.15: ciclo de correção pelos documentos.
//!
//! Num incidente: **achar** o documento operacional certo (busca da 33.14) → **executar** pelo
//! SOAR (F21) → **verificar** com um juiz diferente de quem executou, aceitando só achados
//! provados por execução (interrogate, 34.9) → se o documento falhou, **corrigir** o `.md` e o
//! `.runbook.yaml` juntos → **portão** de esquema e de deriva → **ensaio** (no sandbox) →
//! **aplicar** conforme a autonomia da família (operacionais: sozinho; contratos, plano e
//! manifesto: aprovação da pessoa) → **pós-incidente** em `docs/pos-incidentes/`.
//!
//! Cada passo vira uma decisão no log (TSV e livro de evidências). As peças que dependem de
//! modelo ou de processo (executor, juiz, redator, ensaio) são traits: o gateway liga as reais e
//! os testes ligam falsas.

use std::future::Future;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::busca::{self, Incidente};
use crate::familia::Autonomia;
use crate::indice::{Documento, Indice};
use crate::metodo::{self, Achado, Decisao, Fase, Registro};
use crate::portao::{self, Correcao, ResultadoPortao};

/// Um passo executado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassoExecutado {
    pub id: String,
    #[serde(default)]
    pub comando: String,
    #[serde(default)]
    pub saida: String,
    #[serde(default)]
    pub codigo: Option<i32>,
    pub ok: bool,
}

/// O que a execução do documento deu.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Execucao {
    pub ok: bool,
    pub resumo: String,
    #[serde(default)]
    pub passos: Vec<PassoExecutado>,
}

impl Execucao {
    /// Os passos que falharam viram achados: a execução é a prova. Passo que não rodou fica
    /// sem código, e o interrogate o recusa.
    pub fn achados(&self) -> Vec<Achado> {
        self.passos
            .iter()
            .filter(|p| !p.ok)
            .map(|p| Achado {
                titulo: format!("o passo {} falhou", p.id),
                comando: p.comando.clone(),
                saida: p.saida.clone(),
                codigo: p.codigo,
            })
            .collect()
    }
}

/// Executa o documento (o SOAR no gateway).
pub trait Executor: Send + Sync {
    fn executar(&self, doc: &Documento, inc: &Incidente) -> impl Future<Output = Execucao> + Send;
}

/// Veredito do juiz.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Veredito {
    /// O incidente ficou resolvido seguindo o documento.
    pub resolvido: bool,
    pub motivo: String,
    #[serde(default)]
    pub achados: Vec<Achado>,
}

/// Juiz diferente de quem executou.
pub trait Juiz: Send + Sync {
    fn julgar(
        &self,
        doc: &Documento,
        inc: &Incidente,
        exec: &Execucao,
    ) -> impl Future<Output = Veredito> + Send;
}

/// O que o redator recebe para propor a correção.
#[derive(Debug, Clone, Serialize)]
pub struct PedidoCorrecao<'a> {
    pub documento: &'a Documento,
    /// Conteúdo atual do documento e dos pares: (caminho, texto).
    pub atuais: Vec<(String, String)>,
    pub incidente: &'a Incidente,
    pub execucao: &'a Execucao,
    /// Só os achados provados.
    pub achados: &'a [Achado],
    /// Motivos do portão na tentativa anterior (vazio na primeira).
    pub recusas: &'a [String],
}

/// Propõe o conteúdo novo (um modelo, no gateway).
pub trait Redator: Send + Sync {
    fn propor(
        &self,
        pedido: &PedidoCorrecao<'_>,
    ) -> impl Future<Output = Option<Vec<Correcao>>> + Send;
}

/// Ensaio da correção antes de aplicar (no sandbox, no gateway).
pub trait Ensaio: Send + Sync {
    fn ensaiar(
        &self,
        doc: &Documento,
        correcoes: &[Correcao],
    ) -> impl Future<Output = Result<String, String>> + Send;
}

/// Ensaio sem sandbox: só o portão estático já rodado. Para quando não há sandbox.
#[derive(Debug, Clone, Copy, Default)]
pub struct SemEnsaio;

impl Ensaio for SemEnsaio {
    async fn ensaiar(&self, _doc: &Documento, _c: &[Correcao]) -> Result<String, String> {
        Ok("sem ensaio: só o portão estático".into())
    }
}

/// Como o ciclo terminou.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "situacao")]
pub enum Situacao {
    /// Nenhum documento operacional combina: falta um runbook (lacuna no pós-incidente).
    SemDocumento,
    /// O documento funcionou; nada a corrigir.
    Resolvido,
    /// Correção aplicada sozinha (nível 1).
    Corrigido { arquivos: Vec<String> },
    /// Correção pronta, esperando a pessoa (nível 2: contratos, plano, manifesto).
    AguardandoAprovacao,
    /// O redator não propôs nada, o portão ou o ensaio recusaram, ou o documento não se corrige.
    NaoCorrigido { motivo: String },
}

/// O que o ciclo produz.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatorioCiclo {
    pub incidente: Incidente,
    pub documento: Option<String>,
    pub sugestoes: Vec<String>,
    pub execucao: Option<Execucao>,
    pub veredito: Option<Veredito>,
    /// Achados recusados por não terem execução que os prove.
    pub recusados: Vec<Achado>,
    pub correcoes: Vec<Correcao>,
    pub portao: Option<ResultadoPortao>,
    pub ensaio: Option<Result<String, String>>,
    pub situacao: Situacao,
    pub decisoes: Vec<Decisao>,
    /// Caminho do pós-incidente gravado.
    pub pos_incidente: Option<String>,
}

/// Pasta dos pós-incidentes (memória do projeto, nível 1).
pub const PASTA_POS_INCIDENTES: &str = "docs/pos-incidentes";

/// Quantas vezes o redator tenta de novo depois de uma recusa do portão.
pub const TENTATIVAS: usize = 2;

/// O ciclo, com as peças ligadas.
pub struct Ciclo<'a, E, J, R, S, L> {
    pub raiz: &'a Path,
    pub indice: &'a Indice,
    pub executor: &'a E,
    pub juiz: &'a J,
    pub redator: &'a R,
    pub ensaio: &'a S,
    pub registro: &'a L,
    /// Grava os arquivos (desligue para simular).
    pub gravar: bool,
}

fn nome_seguro(id: &str) -> String {
    let s: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .take(60)
        .collect();
    if s.is_empty() {
        "sem-id".into()
    } else {
        s
    }
}

/// Grava todos os arquivos ou nenhum: primeiro em temporários, depois troca.
pub fn gravar_juntos(raiz: &Path, correcoes: &[Correcao]) -> std::io::Result<()> {
    let mut tmps: Vec<(PathBuf, PathBuf)> = Vec::new();
    for c in correcoes {
        let alvo = raiz.join(&c.caminho);
        let tmp = alvo.with_extension("zylos-tmp");
        if let Err(e) = std::fs::write(&tmp, c.novo.as_bytes()) {
            for (t, _) in &tmps {
                let _ = std::fs::remove_file(t);
            }
            return Err(e);
        }
        tmps.push((tmp, alvo));
    }
    for (tmp, alvo) in tmps {
        std::fs::rename(tmp, alvo)?;
    }
    Ok(())
}

impl<E: Executor, J: Juiz, R: Redator, S: Ensaio, L: Registro> Ciclo<'_, E, J, R, S, L> {
    async fn anotar(&self, decisoes: &mut Vec<Decisao>, mut d: Decisao) {
        match self.registro.registrar(&d).await {
            Ok(id) => d.entrada = Some(id),
            Err(e) => {
                tracing::warn!(erro = %e, "correção: decisão não foi para o livro");
            }
        }
        decisoes.push(d);
    }

    /// Roda o ciclo inteiro para um incidente.
    pub async fn rodar(&self, inc: &Incidente) -> RelatorioCiclo {
        self.rodar_em(inc, None).await
    }

    /// Roda o ciclo num documento escolhido pela pessoa (ou o melhor da busca, se `None`).
    pub async fn rodar_em(&self, inc: &Incidente, escolhido: Option<&str>) -> RelatorioCiclo {
        let ciclo = if inc.id.is_empty() {
            "sem-id"
        } else {
            inc.id.as_str()
        };
        let mut decisoes = Vec::new();
        let sugestoes = busca::sugerir(self.raiz, self.indice, inc, 3);
        let mut rel = RelatorioCiclo {
            incidente: inc.clone(),
            documento: None,
            sugestoes: sugestoes.iter().map(|s| s.caminho.clone()).collect(),
            execucao: None,
            veredito: None,
            recusados: Vec::new(),
            correcoes: Vec::new(),
            portao: None,
            ensaio: None,
            situacao: Situacao::SemDocumento,
            decisoes: Vec::new(),
            pos_incidente: None,
        };

        // 1. Achar.
        let alvo = escolhido.or(sugestoes.first().map(|s| s.caminho.as_str()));
        let Some(doc) = alvo.and_then(|c| self.indice.documento(c)).cloned() else {
            self.anotar(
                &mut decisoes,
                Decisao::nova(
                    ciclo,
                    Fase::Achar,
                    "nenhum documento",
                    "nenhum documento operacional combina com o incidente",
                )
                .resultado("lacuna: falta runbook"),
            )
            .await;
            return self.fechar(rel, decisoes).await;
        };
        let porque = match (escolhido, sugestoes.first()) {
            (Some(_), _) => "escolhido pela pessoa".to_string(),
            (None, Some(s0)) => format!("{} pontos; termos: {}", s0.pontos, s0.termos.join(", ")),
            (None, None) => String::new(),
        };
        self.anotar(
            &mut decisoes,
            Decisao::nova(
                ciclo,
                Fase::Achar,
                format!("documento {}", doc.caminho),
                porque,
            )
            .resultado("ok"),
        )
        .await;
        rel.documento = Some(doc.caminho.clone());

        // 2. Executar.
        let exec = self.executor.executar(&doc, inc).await;
        let saidas: String = exec
            .passos
            .iter()
            .map(|p| p.saida.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        self.anotar(
            &mut decisoes,
            Decisao::nova(
                ciclo,
                Fase::Executar,
                format!("executou {}", doc.caminho),
                exec.resumo.clone(),
            )
            .com_evidencia(&saidas)
            .resultado(if exec.ok { "ok" } else { "falhou" }),
        )
        .await;

        // 3. Verificar (juiz diferente + interrogate).
        let mut ver = self.juiz.julgar(&doc, inc, &exec).await;
        let mut todos = exec.achados();
        todos.append(&mut ver.achados);
        let (provados, recusados) = metodo::interrogar(todos);
        for a in &recusados {
            self.anotar(
                &mut decisoes,
                Decisao::nova(
                    ciclo,
                    Fase::Verificar,
                    format!("achado recusado: {}", a.titulo),
                    "sem execução que prove (interrogate)",
                )
                .resultado("recusado"),
            )
            .await;
        }
        ver.achados = provados.clone();
        let resolvido = exec.ok && ver.resolvido && provados.is_empty();
        self.anotar(
            &mut decisoes,
            Decisao::nova(
                ciclo,
                Fase::Verificar,
                if resolvido {
                    "documento funcionou"
                } else {
                    "documento falhou"
                },
                ver.motivo.clone(),
            )
            .resultado(format!("{} achados provados", provados.len())),
        )
        .await;
        rel.execucao = Some(exec.clone());
        rel.veredito = Some(ver.clone());
        rel.recusados = recusados;
        if resolvido {
            rel.situacao = Situacao::Resolvido;
            return self.fechar(rel, decisoes).await;
        }
        if provados.is_empty() {
            // Interrogate: sem falha provada por execução não há o que corrigir (execução
            // incompleta, passo que pede pessoa, juiz sem resposta).
            rel.situacao = Situacao::NaoCorrigido {
                motivo: format!("nada provado por execução: {}", exec.resumo),
            };
            return self.fechar(rel, decisoes).await;
        }
        if doc.autonomia == Autonomia::NaoCorrige {
            rel.situacao = Situacao::NaoCorrigido {
                motivo: "documento fora das famílias corrigíveis".into(),
            };
            return self.fechar(rel, decisoes).await;
        }

        // 4. Corrigir + 5. portão, com nova tentativa quando o portão recusa.
        let atuais: Vec<(String, String)> = std::iter::once(&doc.caminho)
            .chain(doc.pares.iter())
            .map(|c| {
                (
                    c.clone(),
                    std::fs::read_to_string(self.raiz.join(c)).unwrap_or_default(),
                )
            })
            .collect();
        let mut recusas: Vec<String> = Vec::new();
        let mut aprovada: Option<Vec<Correcao>> = None;
        for tentativa in 0..=TENTATIVAS {
            let pedido = PedidoCorrecao {
                documento: &doc,
                atuais: atuais.clone(),
                incidente: inc,
                execucao: &exec,
                achados: &provados,
                recusas: &recusas,
            };
            let Some(cs) = self.redator.propor(&pedido).await else {
                self.anotar(
                    &mut decisoes,
                    Decisao::nova(
                        ciclo,
                        Fase::Corrigir,
                        "sem proposta",
                        "o redator não propôs correção",
                    )
                    .resultado("nada"),
                )
                .await;
                break;
            };
            let proposta: String = cs
                .iter()
                .map(|c| format!("{}\n{}", c.caminho, c.novo))
                .collect();
            self.anotar(
                &mut decisoes,
                Decisao::nova(
                    ciclo,
                    Fase::Corrigir,
                    format!(
                        "proposta {} (tentativa {})",
                        cs.iter()
                            .map(|c| c.caminho.as_str())
                            .collect::<Vec<_>>()
                            .join(" + "),
                        tentativa + 1
                    ),
                    format!("{} achados provados", provados.len()),
                )
                .com_evidencia(&proposta)
                .resultado("proposta"),
            )
            .await;
            let p = portao::conferir(self.raiz, self.indice, &doc, &cs);
            self.anotar(
                &mut decisoes,
                Decisao::nova(
                    ciclo,
                    Fase::Portao,
                    if p.passou { "passou" } else { "recusou" },
                    p.motivos.join("; "),
                )
                .resultado(if p.passou { "ok" } else { "recusado" }),
            )
            .await;
            rel.correcoes = cs.clone();
            rel.portao = Some(p.clone());
            if p.passou {
                aprovada = Some(cs);
                break;
            }
            recusas = p.motivos;
        }
        let Some(cs) = aprovada else {
            let motivo = rel
                .portao
                .as_ref()
                .map(|p| format!("portão recusou: {}", p.motivos.join("; ")))
                .unwrap_or_else(|| "o redator não propôs correção".into());
            rel.situacao = Situacao::NaoCorrigido { motivo };
            return self.fechar(rel, decisoes).await;
        };

        // 6. Ensaio.
        let ens = self.ensaio.ensaiar(&doc, &cs).await;
        self.anotar(
            &mut decisoes,
            Decisao::nova(
                ciclo,
                Fase::Portao,
                "ensaio",
                match &ens {
                    Ok(s) | Err(s) => s.clone(),
                },
            )
            .resultado(if ens.is_ok() { "ok" } else { "falhou" }),
        )
        .await;
        rel.ensaio = Some(ens.clone());
        if let Err(e) = ens {
            rel.situacao = Situacao::NaoCorrigido {
                motivo: format!("ensaio falhou: {e}"),
            };
            return self.fechar(rel, decisoes).await;
        }

        // 7. Aplicar conforme a autonomia.
        let exige_pessoa = cs.iter().any(|c| {
            self.indice
                .documento(&c.caminho)
                .map(|d| d.autonomia != Autonomia::Sozinho)
                .unwrap_or(true)
        });
        if exige_pessoa {
            self.anotar(
                &mut decisoes,
                Decisao::nova(
                    ciclo,
                    Fase::Aplicar,
                    "aguardando aprovação",
                    "família pede aprovação da pessoa (nível 2)",
                )
                .resultado("pendente"),
            )
            .await;
            rel.situacao = Situacao::AguardandoAprovacao;
        } else if self.gravar {
            match gravar_juntos(self.raiz, &cs) {
                Ok(()) => {
                    self.anotar(
                        &mut decisoes,
                        Decisao::nova(
                            ciclo,
                            Fase::Aplicar,
                            "aplicada",
                            "nível 1: operacional, portão e ensaio ok",
                        )
                        .resultado("ok"),
                    )
                    .await;
                    rel.situacao = Situacao::Corrigido {
                        arquivos: cs.iter().map(|c| c.caminho.clone()).collect(),
                    };
                }
                Err(e) => {
                    rel.situacao = Situacao::NaoCorrigido {
                        motivo: format!("não gravou: {e}"),
                    };
                }
            }
        } else {
            rel.situacao = Situacao::NaoCorrigido {
                motivo: "simulação: nada gravado".into(),
            };
        }
        self.fechar(rel, decisoes).await
    }

    /// Escreve o pós-incidente e devolve o relatório.
    async fn fechar(&self, mut rel: RelatorioCiclo, mut decisoes: Vec<Decisao>) -> RelatorioCiclo {
        let ciclo = rel.incidente.id.clone();
        let caminho = format!(
            "{PASTA_POS_INCIDENTES}/{}-{}.md",
            Utc::now().format("%Y-%m-%d"),
            nome_seguro(&ciclo)
        );
        rel.decisoes = decisoes.clone();
        let md = pos_incidente(&rel);
        if self.gravar {
            let p = self.raiz.join(&caminho);
            let ok = p
                .parent()
                .map(std::fs::create_dir_all)
                .transpose()
                .and_then(|_| std::fs::write(&p, &md))
                .is_ok();
            if ok {
                rel.pos_incidente = Some(caminho.clone());
            }
        }
        self.anotar(
            &mut decisoes,
            Decisao::nova(
                if ciclo.is_empty() { "sem-id" } else { &ciclo },
                Fase::PosIncidente,
                format!("pós-incidente {caminho}"),
                "registro do ciclo",
            )
            .com_evidencia(&md)
            .resultado(if rel.pos_incidente.is_some() {
                "gravado"
            } else {
                "não gravado"
            }),
        )
        .await;
        rel.decisoes = decisoes;
        rel
    }
}

/// O pós-incidente em markdown.
pub fn pos_incidente(rel: &RelatorioCiclo) -> String {
    let inc = &rel.incidente;
    let mut s = format!(
        "# Pós-incidente: {}\n\n\
         Gerado pelo ciclo de correção pelos documentos (F33, 33.15). Incidente `{}` \
         (origem `{}`, categoria `{}`, severidade `{}`).\n\n",
        if inc.titulo.is_empty() {
            "sem título"
        } else {
            &inc.titulo
        },
        inc.id,
        inc.origem,
        inc.categoria,
        inc.severidade
    );
    s.push_str("## Resultado\n\n");
    s.push_str(&match &rel.situacao {
        Situacao::SemDocumento => {
            "Nenhum documento operacional combina com este incidente. **Lacuna:** falta um runbook \
             (use a skill `runbook-builder`)."
                .to_string()
        }
        Situacao::Resolvido => "O documento funcionou e o incidente ficou resolvido.".to_string(),
        Situacao::Corrigido { arquivos } => format!(
            "O documento falhou e foi corrigido sozinho (nível 1): {}.",
            arquivos.iter().map(|a| format!("`{a}`")).collect::<Vec<_>>().join(", ")
        ),
        Situacao::AguardandoAprovacao => {
            "O documento falhou; a correção passou no portão e espera aprovação da pessoa (nível 2)."
                .to_string()
        }
        Situacao::NaoCorrigido { motivo } => format!("O documento falhou e não foi corrigido: {motivo}."),
    });
    s.push_str("\n\n");
    if let Some(d) = &rel.documento {
        s.push_str(&format!("**Documento seguido:** `{d}`\n\n"));
    }
    if rel.sugestoes.len() > 1 {
        s.push_str(&format!(
            "**Outras sugestões:** {}\n\n",
            rel.sugestoes[1..]
                .iter()
                .map(|x| format!("`{x}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if let Some(e) = &rel.execucao {
        s.push_str(&format!("## Execução\n\n{}\n\n", e.resumo));
        if !e.passos.is_empty() {
            s.push_str("| Passo | Comando | Código | Ok |\n|---|---|---|---|\n");
            for p in &e.passos {
                s.push_str(&format!(
                    "| {} | `{}` | {} | {} |\n",
                    p.id,
                    p.comando.replace('|', "\\|").replace('`', "'"),
                    p.codigo
                        .map(|c| c.to_string())
                        .unwrap_or_else(|| "-".into()),
                    if p.ok { "sim" } else { "não" }
                ));
            }
            s.push('\n');
        }
    }
    if let Some(v) = &rel.veredito {
        s.push_str(&format!("## Veredito do juiz\n\n{}\n\n", v.motivo));
        for a in &v.achados {
            s.push_str(&format!(
                "- {} (prova: `{}`, código {})\n",
                a.titulo,
                a.comando.replace('`', "'"),
                a.codigo.map(|c| c.to_string()).unwrap_or_default()
            ));
        }
        if !rel.recusados.is_empty() {
            s.push_str(&format!(
                "\n{} achado(s) recusado(s) por não ter execução que prove.\n",
                rel.recusados.len()
            ));
        }
        s.push('\n');
    }
    if let Some(p) = &rel.portao {
        s.push_str("## Portão\n\n");
        if p.passou {
            s.push_str("Passou (esquema, par .md/.yaml e deriva).\n\n");
        } else {
            for m in &p.motivos {
                s.push_str(&format!("- {m}\n"));
            }
            s.push('\n');
        }
    }
    s.push_str("## Decisões\n\n```tsv\n");
    s.push_str(metodo::CABECALHO_TSV);
    s.push('\n');
    for d in &rel.decisoes {
        s.push_str(&d.linha_tsv());
        s.push('\n');
    }
    s.push_str("```\n");
    s
}
