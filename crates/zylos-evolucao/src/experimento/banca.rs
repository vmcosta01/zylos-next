//! A banca do experimento: guarda a cópia com o original e decide se cada mudança fica (F98).
//!
//! Nota com ruído: original e mudança ficam em duas pastas, cada uma compilada uma vez, e são
//! medidas em rodadas sorteadas. Nota exata: uma medida basta e não há segunda cópia.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zylos_medicao::prova::{ganho_da_rodada, menor_ganho_provavel, nao_piorou, Parecer, Resumo};
use zylos_medicao::resultado::Regua;

use super::alvo::{Alvo, Medicao};
use super::comparar::{comparar, Ate, Comparacao, Copias, Falha};
use super::git::Repositorio;
use super::laco::{decidir, Desfecho};
use super::medir::{medir, preparar, Medida};

/// A medição antes de qualquer mudança.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Base {
    /// A nota do original.
    pub nota: f64,
    /// Ruído da medição, em % (zero na nota exata).
    pub ruido_pct: f64,
    /// F98.5: o menor ganho que dá para provar com esse ruído, em %.
    pub menor_ganho_pct: f64,
}

/// O que a banca achou de uma mudança.
#[derive(Debug, Clone, PartialEq)]
pub struct Julgada {
    /// Nota da mudança, se houve.
    pub nota: Option<f64>,
    /// Fica ou sai.
    pub desfecho: Desfecho,
    /// Os números da prova (só na nota com ruído).
    pub prova: Option<Resumo>,
}

/// F98.4: a medida do fim, do zero, do vencedor contra o original da noite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Confirmacao {
    /// O ganho se repetiu.
    pub confirmada: bool,
    /// Ganho medido agora, em %.
    pub ganho_pct: f64,
    /// Os números da prova (só na nota com ruído).
    pub prova: Option<Resumo>,
    /// Em linguagem simples.
    pub motivo: String,
}

/// Quem mede e decide durante uma noite.
pub struct Banca<'a> {
    alvo: &'a Alvo,
    repo: &'a dyn Repositorio,
    raiz: &'a Path,
    copia: PathBuf,
    regua: Option<Regua>,
    semente: u64,
}

/// Uma medida que não deu nota, em texto.
fn resumo_medida(m: &Medida) -> String {
    match m {
        Medida::Nota { valor, .. } => format!("nota {valor}"),
        Medida::Quebrou { cauda, .. } => {
            format!("a medição quebrou ({})", cauda.replace(['\n', '\r'], " "))
        }
        Medida::Estourou { limite_s } => format!("a medição passou do tempo ({limite_s} s)"),
    }
}

fn desfecho_da_falha(f: Falha) -> Desfecho {
    match f {
        Falha::Mudanca(Medida::Estourou { .. }) => Desfecho::Estourou,
        Falha::Mudanca(_) => Desfecho::Quebrou,
        Falha::ResultadoMudou(motivo) => Desfecho::ResultadoMudou { motivo },
    }
}

impl<'a> Banca<'a> {
    /// `copia` é a pasta, fora do repositório, onde fica o original. `semente` sorteia a ordem.
    pub fn nova(
        alvo: &'a Alvo,
        repo: &'a dyn Repositorio,
        raiz: &'a Path,
        copia: PathBuf,
        semente: u64,
    ) -> Banca<'a> {
        Banca {
            alvo,
            repo,
            raiz,
            copia,
            regua: None,
            semente,
        }
    }

    /// Mede o original, aprende o resultado dele e acha o menor ganho que dá para provar.
    pub async fn abrir(&mut self) -> Result<Base, String> {
        for rel in self.alvo.gravados() {
            if self.repo.rastreado(rel)? {
                return Err(format!(
                    "{rel} é resultado do comando e está no git; cada medida o apagaria"
                ));
            }
        }
        let antes = |m: Medida| {
            format!(
                "a medição já falha antes de mudar qualquer coisa: {}",
                resumo_medida(&m)
            )
        };
        preparar(self.alvo, self.raiz).await.map_err(antes)?;
        if self.alvo.medicao == Medicao::Exata {
            let mut notas = Vec::new();
            let mut resultados = Vec::new();
            for _ in 0..2 {
                match medir(self.alvo, self.raiz).await {
                    Medida::Nota {
                        valor, resultado, ..
                    } => {
                        notas.push(valor);
                        resultados.push(resultado);
                    }
                    m => return Err(antes(m)),
                }
            }
            if notas[0] != notas[1] {
                return Err(format!(
                    "a medição é dita exata, mas deu {} e depois {}; use medicao = \"repetida\"",
                    notas[0], notas[1]
                ));
            }
            if self.alvo.confere_resultado() {
                let tolerancia = self.alvo.tolerancia_resultado;
                self.regua = Some(Regua::aprender(resultados, tolerancia)?);
            }
            return Ok(Base {
                nota: notas[0],
                ruido_pct: 0.0,
                menor_ganho_pct: 0.0,
            });
        }

        self.repo.criar_copia(&self.copia, &self.repo.sha()?)?;
        preparar(self.alvo, &self.copia).await.map_err(antes)?;
        // O mesmo código nas duas pastas não pode ter vencedor; uma vez pode ser sorte, duas não.
        let mut vez = 0;
        let c = loop {
            let c = match self.comparar(Ate::Calibrar).await? {
                Ok(c) => c,
                Err(Falha::Mudanca(m)) => return Err(antes(m)),
                Err(Falha::ResultadoMudou(m)) => return Err(m),
            };
            if !self.pasta_pesa(&c) {
                break c;
            }
            vez += 1;
            if vez == 2 {
                return Err(format!(
                    "o mesmo código dá notas diferentes em cada pasta ({:.1}%); a medição não \
                     serve para comparar",
                    c.resumo.ganho.abs() * 100.0
                ));
            }
        };
        let menor = menor_ganho_provavel(&c.rodadas, &self.alvo.regras(), self.semente)
            .ok_or_else(|| {
                format!(
                    "a medição varia {:.0}% sozinha: nem um ganho de 75% seria provado; deixe o \
                     comando mais longo ou a máquina mais livre",
                    c.resumo.ruido * 100.0
                )
            })?;
        Ok(Base {
            nota: c.nota_original,
            ruido_pct: c.resumo.ruido * 100.0,
            menor_ganho_pct: menor * 100.0,
        })
    }

    /// Na calibragem, uma das pastas ficou à frente em todas as rodadas, por mais do que o ganho
    /// mínimo.
    fn pasta_pesa(&self, c: &Comparacao) -> bool {
        let sentido = self.alvo.direcao.into();
        let ganhos = || c.rodadas.iter().map(|r| ganho_da_rodada(r, sentido));
        c.resumo.ganho.abs() >= self.alvo.regras().ganho_minimo
            && (ganhos().all(|g| g > 0.0) || ganhos().all(|g| g < 0.0))
    }

    async fn comparar(&mut self, ate: Ate) -> Result<Result<Comparacao, Falha>, String> {
        // Cada comparação sorteia a própria ordem.
        self.semente = self.semente.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let copias = Copias {
            original: &self.copia,
            mudanca: self.raiz,
        };
        comparar(self.alvo, copias, &mut self.regua, self.semente, ate).await
    }

    /// Uma medida da mudança com o resultado conferido (nota exata).
    async fn medir_uma(&self) -> Result<f64, Falha> {
        match medir(self.alvo, self.raiz).await {
            Medida::Nota {
                valor, resultado, ..
            } => match self.regua.as_ref().map(|r| r.conferir(&resultado)) {
                Some(Err(motivo)) => Err(Falha::ResultadoMudou(motivo)),
                _ => Ok(valor),
            },
            m => Err(Falha::Mudanca(m)),
        }
    }

    /// Julga a mudança que está na raiz contra a melhor versão até agora. `linhas` são as linhas
    /// a mais (negativo quando apaga código).
    pub async fn julgar(&mut self, melhor: f64, linhas: i64) -> Result<Julgada, String> {
        let sem_nota = |f: Falha| Julgada {
            nota: None,
            desfecho: desfecho_da_falha(f),
            prova: None,
        };
        if let Err(m) = preparar(self.alvo, self.raiz).await {
            return Ok(sem_nota(Falha::Mudanca(m)));
        }
        let custo = self.alvo.custo_por_linha_pct;
        if self.alvo.medicao == Medicao::Exata {
            return Ok(match self.medir_uma().await {
                Ok(v) => Julgada {
                    nota: Some(v),
                    desfecho: decidir(self.alvo.direcao, v, melhor, linhas, custo),
                    prova: None,
                },
                Err(f) => sem_nota(f),
            });
        }
        let ate = if linhas < 0 {
            Ate::DecidirSemDesistirCedo
        } else {
            Ate::Decidir
        };
        let c = match self.comparar(ate).await? {
            Ok(c) => c,
            Err(f) => return Ok(sem_nota(f)),
        };
        let ganho = c.resumo.ganho * 100.0;
        let exigido = linhas.max(0) as f64 * custo;
        let desfecho = match c.parecer {
            Parecer::Provada if ganho >= exigido => Desfecho::Mantida,
            Parecer::Provada => Desfecho::NaoCompensa {
                motivo: format!("ganho de {ganho:.2}% pede {exigido:.2}% com +{linhas} linhas"),
            },
            _ if linhas < 0 && nao_piorou(&c.resumo, &self.alvo.regras()) => Desfecho::Simplificada,
            Parecer::NaoProvada { motivo } => Desfecho::NaoProvada { motivo },
            Parecer::Continuar => return Err("a comparação parou sem decidir".into()),
        };
        Ok(Julgada {
            nota: Some(c.nota),
            desfecho,
            prova: Some(c.resumo),
        })
    }

    /// A mudança que está na raiz ficou: ela passa a ser o original das próximas.
    pub async fn adotar(&mut self) -> Result<(), String> {
        if self.alvo.medicao == Medicao::Exata {
            return Ok(());
        }
        self.repo.mover_copia(&self.copia, &self.repo.sha()?)?;
        self.preparar_copia().await
    }

    async fn preparar_copia(&self) -> Result<(), String> {
        preparar(self.alvo, &self.copia)
            .await
            .map_err(|m| format!("a cópia do original não compila: {}", resumo_medida(&m)))
    }

    /// F98.4: mede de novo, do zero, o que ficou contra o original da noite (`base`). Com
    /// `so_simplificou`, basta não ter piorado.
    pub async fn confirmar(
        &mut self,
        base: (&str, f64),
        melhor: f64,
        so_simplificou: bool,
    ) -> Result<Confirmacao, String> {
        let (sha, nota_base) = base;
        let falhou = |f: Falha| Confirmacao {
            confirmada: false,
            ganho_pct: 0.0,
            prova: None,
            motivo: match f {
                Falha::Mudanca(m) => resumo_medida(&m),
                Falha::ResultadoMudou(m) => format!("o resultado mudou: {m}"),
            },
        };
        if let Err(m) = preparar(self.alvo, self.raiz).await {
            return Ok(falhou(Falha::Mudanca(m)));
        }
        let (confirmada, ganho, prova) = if self.alvo.medicao == Medicao::Exata {
            match self.medir_uma().await {
                Ok(v) => {
                    let ganho = if nota_base == 0.0 {
                        0.0
                    } else {
                        (v - nota_base).abs() / nota_base.abs()
                    };
                    (v == melhor, ganho, None)
                }
                Err(f) => return Ok(falhou(f)),
            }
        } else {
            self.repo.mover_copia(&self.copia, sha)?;
            self.preparar_copia().await?;
            let ate = if so_simplificou {
                Ate::DecidirSemDesistirCedo
            } else {
                Ate::Decidir
            };
            match self.comparar(ate).await? {
                Ok(c) => {
                    let ok = c.parecer == Parecer::Provada
                        || (so_simplificou && nao_piorou(&c.resumo, &self.alvo.regras()));
                    (ok, c.resumo.ganho, Some(c.resumo))
                }
                Err(f) => return Ok(falhou(f)),
            }
        };
        Ok(Confirmacao {
            confirmada,
            ganho_pct: ganho * 100.0,
            prova,
            motivo: match (confirmada, so_simplificou) {
                (true, true) => "medido de novo, do zero: menos código e a mesma nota",
                (true, false) => "medido de novo, do zero: o ganho se repetiu",
                (false, _) => "medido de novo, do zero: o ganho não se repetiu",
            }
            .into(),
        })
    }

    /// Apaga a cópia do original.
    pub fn fechar(self) {
        if self.copia.exists() {
            if let Err(e) = self.repo.apagar_copia(&self.copia) {
                tracing::warn!("a cópia do original ficou em {}: {e}", self.copia.display());
            }
        }
    }
}
