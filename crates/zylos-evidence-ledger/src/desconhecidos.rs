use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    Aberto,
    Investigando,
    Bloqueado,
    Contradito,
    Resolvido,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Desconhecido {
    pub id: String,
    pub versao: u32,
    pub pergunta: String,
    pub como_responder: String,
    pub estado: Estado,
    pub a_favor: Vec<String>,
    pub contra: Vec<String>,
    pub motivo: String,
    pub em: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mudanca {
    pub estado: Estado,
    pub a_favor: Vec<String>,
    pub contra: Vec<String>,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroDesconhecido {
    #[error("pergunta vazia")]
    PerguntaVazia,
    #[error("como_responder vazio")]
    ComoResponderVazio,
    #[error("id inexistente: {0}")]
    NaoExiste(String),
    #[error("versao vista {vista} diferente da atual {atual}")]
    VersaoVelha { vista: u32, atual: u32 },
    #[error("resolvido exige ao menos uma evidencia a favor")]
    ResolvidoSemEvidencia,
    #[error(
        "resolvido com evidencias dos dois lados exige motivo dizendo por que a contra nao vale"
    )]
    ResolvidoComContraSemMotivo,
    #[error("contradito exige evidencias dos dois lados")]
    ContraditoSemAmbosLados,
    #[error("bloqueado exige motivo")]
    BloqueadoSemMotivo,
    #[error("de resolvido so sai para aberto ou contradito")]
    SaidaDeResolvidoInvalida,
}

/// Lista versionada: só acrescenta. Cada mudança vira uma nova versão do mesmo id.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Lista {
    versoes: Vec<Desconhecido>,
}

impl Lista {
    /// Normaliza para o id: minúsculas e espaços únicos (espaços repetidos viram um só).
    fn normalizar(pergunta: &str) -> String {
        pergunta
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }

    fn id_de(pergunta: &str) -> String {
        let hex = hex::encode(Sha256::digest(Self::normalizar(pergunta).as_bytes()));
        format!("d-{}", &hex[..10])
    }

    /// Abre um desconhecido novo. A mesma pergunta já aberta devolve a atual sem criar
    /// versão; se estava resolvida, reabre com nova versão.
    pub fn abrir(
        &mut self,
        pergunta: &str,
        como_responder: &str,
        agora: DateTime<Utc>,
    ) -> Result<&Desconhecido, ErroDesconhecido> {
        if pergunta.trim().is_empty() {
            return Err(ErroDesconhecido::PerguntaVazia);
        }
        if como_responder.trim().is_empty() {
            return Err(ErroDesconhecido::ComoResponderVazio);
        }
        let id = Self::id_de(pergunta);
        let ultima = self.versoes.iter().rposition(|d| d.id == id);
        let i = match ultima {
            Some(i) if self.versoes[i].estado != Estado::Resolvido => i,
            // Nunca vista, ou resolvida e perguntada de novo: versão nova, sem perder o histórico.
            _ => {
                self.versoes.push(Desconhecido {
                    versao: ultima.map_or(1, |i| self.versoes[i].versao + 1),
                    id,
                    pergunta: pergunta.to_string(),
                    como_responder: como_responder.to_string(),
                    estado: Estado::Aberto,
                    a_favor: Vec::new(),
                    contra: Vec::new(),
                    motivo: String::new(),
                    em: agora,
                });
                self.versoes.len() - 1
            }
        };
        Ok(&self.versoes[i])
    }

    /// Aplica uma mudança como nova versão. As evidências somam às antigas, sem repetir.
    pub fn mudar(
        &mut self,
        id: &str,
        versao_vista: u32,
        m: Mudanca,
        agora: DateTime<Utc>,
    ) -> Result<&Desconhecido, ErroDesconhecido> {
        let Some(atual) = self.atual(id) else {
            return Err(ErroDesconhecido::NaoExiste(id.to_string()));
        };
        if versao_vista != atual.versao {
            return Err(ErroDesconhecido::VersaoVelha {
                vista: versao_vista,
                atual: atual.versao,
            });
        }
        // De Resolvido só sai para Aberto ou Contradito.
        if atual.estado == Estado::Resolvido
            && !matches!(m.estado, Estado::Aberto | Estado::Contradito)
        {
            return Err(ErroDesconhecido::SaidaDeResolvidoInvalida);
        }
        let mut a_favor = atual.a_favor.clone();
        for e in &m.a_favor {
            if !a_favor.contains(e) {
                a_favor.push(e.clone());
            }
        }
        let mut contra = atual.contra.clone();
        for e in &m.contra {
            if !contra.contains(e) {
                contra.push(e.clone());
            }
        }
        let tem_dois_lados = !a_favor.is_empty() && !contra.is_empty();
        let estado = if tem_dois_lados && matches!(m.estado, Estado::Aberto | Estado::Investigando)
        {
            // Evidência dos dois lados é contradição, não "aberto".
            Estado::Contradito
        } else {
            m.estado
        };
        match estado {
            Estado::Resolvido => {
                if a_favor.is_empty() {
                    return Err(ErroDesconhecido::ResolvidoSemEvidencia);
                }
                if !contra.is_empty() && m.motivo.trim().is_empty() {
                    return Err(ErroDesconhecido::ResolvidoComContraSemMotivo);
                }
            }
            Estado::Contradito => {
                if !tem_dois_lados {
                    return Err(ErroDesconhecido::ContraditoSemAmbosLados);
                }
            }
            Estado::Bloqueado => {
                if m.motivo.trim().is_empty() {
                    return Err(ErroDesconhecido::BloqueadoSemMotivo);
                }
            }
            Estado::Aberto | Estado::Investigando => {}
        }
        let versao = atual.versao + 1;
        self.versoes.push(Desconhecido {
            id: id.to_string(),
            versao,
            pergunta: atual.pergunta.clone(),
            como_responder: atual.como_responder.clone(),
            estado,
            a_favor,
            contra,
            motivo: m.motivo,
            em: agora,
        });
        Ok(&self.versoes[self.versoes.len() - 1])
    }

    pub fn atual(&self, id: &str) -> Option<&Desconhecido> {
        self.versoes.iter().rev().find(|d| d.id == id)
    }

    /// Última versão de cada id, na ordem de criação (ordem da primeira aparição).
    pub fn atuais(&self) -> Vec<&Desconhecido> {
        let mut vistos: Vec<&str> = Vec::new();
        let mut resultado = Vec::new();
        for d in self.versoes.iter().rev() {
            if !vistos.contains(&d.id.as_str()) {
                vistos.push(&d.id);
                resultado.push(d);
            }
        }
        resultado.reverse();
        resultado
    }

    /// Tudo que não é Resolvido, na ordem de criação.
    pub fn pendentes(&self) -> Vec<&Desconhecido> {
        self.atuais()
            .into_iter()
            .filter(|d| d.estado != Estado::Resolvido)
            .collect()
    }

    pub fn historico(&self, id: &str) -> Vec<&Desconhecido> {
        self.versoes.iter().filter(|d| d.id == id).collect()
    }

    /// UNKNOWNS.md em português: pendentes por estado e, no fim, os resolvidos em uma linha.
    pub fn markdown(&self, titulo: &str) -> String {
        let mut saida = format!("# {}\n", escape(titulo));
        let ordem = [
            (Estado::Aberto, "Aberto"),
            (Estado::Investigando, "Investigando"),
            (Estado::Bloqueado, "Bloqueado"),
            (Estado::Contradito, "Contradito"),
        ];
        for (estado, rotulo) in ordem {
            let do_estado: Vec<&Desconhecido> = self
                .pendentes()
                .into_iter()
                .filter(|d| d.estado == estado)
                .collect();
            if do_estado.is_empty() {
                continue;
            }
            saida.push_str(&format!("\n## {}\n", rotulo));
            for d in do_estado {
                saida.push_str(&format!("\n### {}\n", escape(&d.pergunta)));
                saida.push_str(&format!(
                    "- Como responder: {}\n",
                    escape(&d.como_responder)
                ));
                saida.push_str(&format!("- A favor: {}\n", lista(&d.a_favor)));
                saida.push_str(&format!("- Contra: {}\n", lista(&d.contra)));
                if !d.motivo.is_empty() {
                    saida.push_str(&format!("- Motivo: {}\n", escape(&d.motivo)));
                }
            }
        }
        let resolvidos: Vec<&Desconhecido> = self
            .atuais()
            .into_iter()
            .filter(|d| d.estado == Estado::Resolvido)
            .collect();
        if !resolvidos.is_empty() {
            saida.push_str("\n## Resolvidos\n");
            for d in resolvidos {
                saida.push_str(&format!("- {} ({})\n", escape(&d.pergunta), d.id));
            }
        }
        saida
    }
}

/// Numa linha só: uma quebra na pergunta viraria título ou item da lista.
fn escape(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "\\|")
}

fn lista(v: &[String]) -> String {
    if v.is_empty() {
        "—".to_string()
    } else {
        v.iter().map(|e| escape(e)).collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn agora() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
    }

    fn abrir(lista: &mut Lista, pergunta: &str) -> Desconhecido {
        lista
            .abrir(pergunta, "rodar o teste", agora())
            .unwrap()
            .clone()
    }

    #[test]
    fn abrir_cria_versao_um_e_id_estavel() {
        let mut l = Lista::default();
        let d = abrir(&mut l, " O que falta? ");
        assert_eq!(d.versao, 1);
        assert_eq!(d.estado, Estado::Aberto);
        assert!(d.id.starts_with("d-"));
        assert_eq!(d.id.len(), 12);
        // Mesma pergunta normalizada (minúsculas, espaços únicos) = mesmo id.
        let d2 = abrir(&mut l, "o que falta?");
        assert_eq!(d2.id, d.id);
        assert_eq!(l.historico(&d.id).len(), 1);
    }

    #[test]
    fn abrir_rejeita_vazios() {
        let mut l = Lista::default();
        assert!(matches!(
            l.abrir(" ", "x", agora()),
            Err(ErroDesconhecido::PerguntaVazia)
        ));
        assert!(matches!(
            l.abrir("pergunta", " ", agora()),
            Err(ErroDesconhecido::ComoResponderVazio)
        ));
    }

    #[test]
    fn abrir_mesma_pergunta_nao_cria_versao() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        let de_novo = l.abrir("pergunta?", "outra forma", agora()).unwrap();
        assert_eq!(de_novo.versao, 1);
        assert_eq!(de_novo.como_responder, "rodar o teste");
        assert_eq!(l.historico(&d.id).len(), 1);
    }

    #[test]
    fn mudar_versao_velha_e_inexistente() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        let m = Mudanca {
            estado: Estado::Investigando,
            a_favor: vec![],
            contra: vec![],
            motivo: String::new(),
        };
        assert!(matches!(
            l.mudar(&d.id, 99, m.clone(), agora()),
            Err(ErroDesconhecido::VersaoVelha { .. })
        ));
        assert!(matches!(
            l.mudar("d-inexistente", 1, m, agora()),
            Err(ErroDesconhecido::NaoExiste(_))
        ));
    }

    #[test]
    fn mudar_soma_evidencias_sem_repetir() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        l.mudar(
            &d.id,
            1,
            Mudanca {
                estado: Estado::Investigando,
                a_favor: vec!["fato:a".into()],
                contra: vec![],
                motivo: String::new(),
            },
            agora(),
        )
        .unwrap();
        let atual = l
            .mudar(
                &d.id,
                2,
                Mudanca {
                    estado: Estado::Investigando,
                    a_favor: vec!["fato:a".into(), "fato:b".into()],
                    contra: vec!["fato:c".into()],
                    motivo: String::new(),
                },
                agora(),
            )
            .unwrap();
        assert_eq!(atual.a_favor, vec!["fato:a", "fato:b"]);
        assert_eq!(atual.contra, vec!["fato:c"]);
        assert_eq!(atual.versao, 3);
    }

    #[test]
    fn resolvido_exige_evidencia_e_motivo_com_contra() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        assert!(matches!(
            l.mudar(
                &d.id,
                1,
                Mudanca {
                    estado: Estado::Resolvido,
                    a_favor: vec![],
                    contra: vec![],
                    motivo: String::new(),
                },
                agora(),
            ),
            Err(ErroDesconhecido::ResolvidoSemEvidencia)
        ));
        assert!(matches!(
            l.mudar(
                &d.id,
                1,
                Mudanca {
                    estado: Estado::Resolvido,
                    a_favor: vec!["fato:a".into()],
                    contra: vec!["fato:b".into()],
                    motivo: String::new(),
                },
                agora(),
            ),
            Err(ErroDesconhecido::ResolvidoComContraSemMotivo)
        ));
        let ok = l
            .mudar(
                &d.id,
                1,
                Mudanca {
                    estado: Estado::Resolvido,
                    a_favor: vec!["fato:a".into()],
                    contra: vec!["fato:b".into()],
                    motivo: "b é de outra versão".into(),
                },
                agora(),
            )
            .unwrap();
        assert_eq!(ok.estado, Estado::Resolvido);
    }

    #[test]
    fn contradito_exige_dois_lados_e_evidencia_dois_lados_forca_contradito() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        assert!(matches!(
            l.mudar(
                &d.id,
                1,
                Mudanca {
                    estado: Estado::Contradito,
                    a_favor: vec!["fato:a".into()],
                    contra: vec![],
                    motivo: String::new(),
                },
                agora(),
            ),
            Err(ErroDesconhecido::ContraditoSemAmbosLados)
        ));
        // Pediu Investigando, mas com evidência dos dois lados vira Contradito.
        let atual = l
            .mudar(
                &d.id,
                1,
                Mudanca {
                    estado: Estado::Investigando,
                    a_favor: vec!["fato:a".into()],
                    contra: vec!["fato:b".into()],
                    motivo: String::new(),
                },
                agora(),
            )
            .unwrap();
        assert_eq!(atual.estado, Estado::Contradito);
    }

    #[test]
    fn bloqueado_exige_motivo() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        assert!(matches!(
            l.mudar(
                &d.id,
                1,
                Mudanca {
                    estado: Estado::Bloqueado,
                    a_favor: vec![],
                    contra: vec![],
                    motivo: " ".into(),
                },
                agora(),
            ),
            Err(ErroDesconhecido::BloqueadoSemMotivo)
        ));
    }

    #[test]
    fn de_resolvido_so_sai_para_aberto_ou_contradito() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        l.mudar(
            &d.id,
            1,
            Mudanca {
                estado: Estado::Resolvido,
                a_favor: vec!["fato:a".into()],
                contra: vec![],
                motivo: String::new(),
            },
            agora(),
        )
        .unwrap();
        assert!(matches!(
            l.mudar(
                &d.id,
                2,
                Mudanca {
                    estado: Estado::Investigando,
                    a_favor: vec![],
                    contra: vec![],
                    motivo: String::new(),
                },
                agora(),
            ),
            Err(ErroDesconhecido::SaidaDeResolvidoInvalida)
        ));
        let reaberto = l
            .mudar(
                &d.id,
                2,
                Mudanca {
                    estado: Estado::Aberto,
                    a_favor: vec![],
                    contra: vec![],
                    motivo: String::new(),
                },
                agora(),
            )
            .unwrap();
        assert_eq!(reaberto.estado, Estado::Aberto);
    }

    #[test]
    fn abrir_resolvida_reabre_com_nova_versao() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        l.mudar(
            &d.id,
            1,
            Mudanca {
                estado: Estado::Resolvido,
                a_favor: vec!["fato:a".into()],
                contra: vec![],
                motivo: String::new(),
            },
            agora(),
        )
        .unwrap();
        let reaberto = l.abrir("pergunta?", "rodar o teste", agora()).unwrap();
        assert_eq!(reaberto.versao, 3);
        assert_eq!(reaberto.estado, Estado::Aberto);
        assert_eq!(l.historico(&d.id).len(), 3);
    }

    #[test]
    fn atuais_pendentes_e_historico() {
        let mut l = Lista::default();
        let a = abrir(&mut l, "pergunta a?");
        let b = abrir(&mut l, "pergunta b?");
        l.mudar(
            &a.id,
            1,
            Mudanca {
                estado: Estado::Resolvido,
                a_favor: vec!["fato:a".into()],
                contra: vec![],
                motivo: String::new(),
            },
            agora(),
        )
        .unwrap();
        assert_eq!(l.atuais().len(), 2);
        assert!(l.atuais().iter().any(|d| d.id == a.id));
        assert_eq!(l.pendentes().len(), 1);
        assert_eq!(l.pendentes()[0].id, b.id);
        assert_eq!(l.historico(&a.id).len(), 2);
        assert_eq!(l.atual(&a.id).unwrap().estado, Estado::Resolvido);
    }

    #[test]
    fn markdown_escapa_pipe_e_separa_pendentes_de_resolvidos() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta | com\n## pipe?");
        l.mudar(
            &d.id,
            1,
            Mudanca {
                estado: Estado::Bloqueado,
                a_favor: vec![],
                contra: vec![],
                motivo: "falta | acesso".into(),
            },
            agora(),
        )
        .unwrap();
        let md = l.markdown("Desconhecidos");
        assert!(md.contains("# Desconhecidos"));
        assert!(md.contains("### pergunta \\| com ## pipe?\n"));
        assert!(md.contains("falta \\| acesso"));
        assert!(md.contains("## Bloqueado"));
        assert!(!md.contains("## Resolvidos"));
    }

    #[test]
    fn abrir_de_novo_devolve_a_mesma_e_nao_a_ultima() {
        let mut l = Lista::default();
        let a = abrir(&mut l, "primeira?");
        abrir(&mut l, "segunda?");
        assert_eq!(abrir(&mut l, "primeira?"), a);
        assert_eq!(l.atuais().len(), 2);
    }

    #[test]
    fn markdown_resolvidos_em_uma_linha() {
        let mut l = Lista::default();
        let d = abrir(&mut l, "pergunta?");
        l.mudar(
            &d.id,
            1,
            Mudanca {
                estado: Estado::Resolvido,
                a_favor: vec!["fato:a".into()],
                contra: vec![],
                motivo: String::new(),
            },
            agora(),
        )
        .unwrap();
        let md = l.markdown("Desconhecidos");
        assert!(md.contains("## Resolvidos"));
        assert!(md.contains(&format!("- pergunta? ({})", d.id)));
    }
}
