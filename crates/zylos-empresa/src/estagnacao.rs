//! Mensagem sem resposta: acha a última que espera resposta e decide quando cutucar.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::projeto::{Autor, Mensagem, RECEBI};

/// Tempo para a resposta sair sozinha antes de cutucar.
pub const CARENCIA_S: i64 = 120;
/// Entre dois cutucões pela mesma mensagem.
pub const INTERVALO_S: i64 = 600;
/// Depois disso, para (a pessoa já vê a mensagem sem resposta).
pub const MAX_CUTUCOES: u32 = 3;

/// Último cutucão por lugar (chat principal ou conversa).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cutucao {
    pub mensagem: u64,
    pub em: DateTime<Utc>,
    pub vezes: u32,
}

/// A última mensagem de um lugar que ninguém respondeu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemResposta {
    pub mensagem: u64,
    pub tarefa: Option<u64>,
    pub ha_s: i64,
}

/// Olha só as mensagens do lugar (`m.tarefa == tarefa`) e, da última para trás, ignora
/// `Autor::Sistema` e `Autor::Fora`. Devolve a última que espera resposta, se houver.
pub fn sem_resposta(
    chat: &[Mensagem],
    tarefa: Option<u64>,
    agora: DateTime<Utc>,
) -> Option<SemResposta> {
    for m in chat.iter().rev() {
        if m.tarefa != tarefa {
            continue;
        }
        match &m.autor {
            Autor::Sistema | Autor::Fora { .. } => continue,
            _ => {}
        }
        let em = DateTime::parse_from_rfc3339(&m.em)
            .ok()?
            .with_timezone(&Utc);
        let ha_s = (agora - em).num_seconds();
        if ha_s < 0 {
            return None;
        }
        let espera = match tarefa {
            None => matches!(m.autor, Autor::Pessoa { .. } | Autor::Conversa { .. }),
            Some(_) => matches!(m.autor, Autor::Pessoa { .. } | Autor::Coordenador),
        };
        if !espera {
            return None;
        }
        // Reação do destinatário que não seja RECEBI conta como respondida.
        let destinatario = match tarefa {
            None => Autor::Coordenador,
            Some(tarefa) => Autor::Conversa { tarefa },
        };
        let respondida = m
            .reacoes
            .iter()
            .any(|r| r.emoji != RECEBI && r.autor == destinatario);
        if respondida {
            return None;
        }
        return Some(SemResposta {
            mensagem: m.id,
            tarefa,
            ha_s,
        });
    }
    None
}

/// Decide se cutuca agora e devolve o novo registro, ou `None` para não cutucar.
pub fn cutucar(
    s: &SemResposta,
    ocupado: bool,
    ultimo: Option<&Cutucao>,
    agora: DateTime<Utc>,
) -> Option<Cutucao> {
    if ocupado || s.ha_s < CARENCIA_S {
        return None;
    }
    let Some(u) = ultimo.filter(|u| u.mensagem == s.mensagem) else {
        return Some(Cutucao {
            mensagem: s.mensagem,
            em: agora,
            vezes: 1,
        });
    };
    if u.vezes >= MAX_CUTUCOES || (agora - u.em).num_seconds() < INTERVALO_S {
        return None;
    }
    Some(Cutucao {
        mensagem: s.mensagem,
        em: agora,
        vezes: u.vezes + 1,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::projeto::{Autor, Mensagem, Reacao};

    fn agora() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-01-01T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    fn mensagem(id: u64, autor: Autor, em: &str, tarefa: Option<u64>) -> Mensagem {
        Mensagem {
            id,
            autor,
            texto: String::new(),
            em: em.into(),
            tarefa,
            cartao: None,
            reacoes: vec![],
            editada_em: None,
            anexos: vec![],
        }
    }

    fn pessoa(id: u64, em: &str, tarefa: Option<u64>) -> Mensagem {
        mensagem(id, Autor::Pessoa { nome: "Ana".into() }, em, tarefa)
    }

    #[test]
    fn pessoa_sem_resposta_119_nao_120_sim() {
        let chat = vec![pessoa(1, "2026-01-01T11:58:01Z", None)];
        let s = sem_resposta(&chat, None, agora()).unwrap();
        assert_eq!(cutucar(&s, false, None, agora()), None);
        let chat = vec![pessoa(1, "2026-01-01T11:58:00Z", None)];
        let s = sem_resposta(&chat, None, agora()).unwrap();
        assert_eq!(s.mensagem, 1);
        assert_eq!(s.ha_s, 120);
        assert_eq!(cutucar(&s, false, None, agora()).unwrap().vezes, 1);
    }

    #[test]
    fn resposta_do_coordenador_cala() {
        let chat = vec![
            pessoa(1, "2026-01-01T11:00:00Z", None),
            mensagem(2, Autor::Coordenador, "2026-01-01T11:01:00Z", None),
        ];
        assert_eq!(sem_resposta(&chat, None, agora()), None);
    }

    #[test]
    fn ocupado_cala() {
        let chat = vec![pessoa(1, "2026-01-01T11:00:00Z", None)];
        let s = sem_resposta(&chat, None, agora()).unwrap();
        assert_eq!(cutucar(&s, true, None, agora()), None);
    }

    #[test]
    fn intervalo_e_maximo() {
        let chat = vec![pessoa(1, "2026-01-01T11:00:00Z", None)];
        let s = sem_resposta(&chat, None, agora()).unwrap();
        let primeiro = cutucar(&s, false, None, agora()).unwrap();
        assert_eq!(cutucar(&s, false, Some(&primeiro), agora()), None);
        let depois = agora() + chrono::Duration::seconds(INTERVALO_S);
        let segundo = cutucar(&s, false, Some(&primeiro), depois).unwrap();
        assert_eq!(segundo.vezes, 2);
        let terceiro = cutucar(
            &s,
            false,
            Some(&segundo),
            depois + chrono::Duration::seconds(INTERVALO_S),
        )
        .unwrap();
        assert_eq!(terceiro.vezes, 3);
        assert_eq!(
            cutucar(
                &s,
                false,
                Some(&terceiro),
                depois + chrono::Duration::seconds(2 * INTERVALO_S)
            ),
            None
        );
    }

    #[test]
    fn mensagem_nova_recomeca() {
        let chat = vec![pessoa(2, "2026-01-01T11:00:00Z", None)];
        let s = sem_resposta(&chat, None, agora()).unwrap();
        let antigo = Cutucao {
            mensagem: 1,
            em: agora() - chrono::Duration::seconds(INTERVALO_S),
            vezes: 3,
        };
        assert_eq!(cutucar(&s, false, Some(&antigo), agora()).unwrap().vezes, 1);
    }

    #[test]
    fn reacao_do_destinatario_cala_mas_recebi_nao() {
        let mut m = pessoa(1, "2026-01-01T11:00:00Z", None);
        m.reacoes.push(Reacao {
            emoji: "👀".into(),
            autor: Autor::Coordenador,
        });
        assert!(sem_resposta(&[m.clone()], None, agora()).is_some());
        m.reacoes.push(Reacao {
            emoji: "👍".into(),
            autor: Autor::Coordenador,
        });
        assert_eq!(sem_resposta(&[m], None, agora()), None);
    }

    #[test]
    fn aviso_do_sistema_depois_nao_conta() {
        let chat = vec![
            pessoa(1, "2026-01-01T11:00:00Z", None),
            mensagem(2, Autor::Sistema, "2026-01-01T11:01:00Z", None),
        ];
        let s = sem_resposta(&chat, None, agora()).unwrap();
        assert_eq!(s.mensagem, 1);
    }
}
