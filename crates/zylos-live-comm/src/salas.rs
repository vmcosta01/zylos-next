//! F49.4: sala de espera e sinalização da sala de reunião (lógica pura).
//!
//! Quem entra pelo convite do dono já entra aprovado; qualquer outro convite deixa a pessoa
//! na sala de espera até um dono aprovar. Oferta, resposta e candidatos ICE só circulam
//! entre participantes aprovados, e todo SDP passa por [`exigir_dtls_srtp`]: quem espera
//! não recebe mídia de ninguém. Sem I/O: o gateway entrega os [`Envios`] pelos WebSockets.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::sala::{exigir_dtls_srtp, Convites, ErroConvite, ErroSdp};

/// Participantes por sala na malha P2P (sem SFU ainda; o SFU vem na 49.6).
pub const MAX_PARTICIPANTES: usize = 8;

/// Tamanho máximo do nome de exibição, em caracteres.
pub const MAX_NOME: usize = 60;

/// Usos do link do dono (entrar de novo depois de recarregar a página).
pub const USOS_CONVITE_DONO: u32 = 20;

const MAX_CANDIDATO_BYTES: usize = 2048;

/// Papel do participante na sala.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    /// Quem criou a sala: aprova e recusa quem espera.
    Dono,
    /// Quem entrou por um convite e precisa ser aprovado.
    Convidado,
}

/// Participante da sala, aprovado ou ainda na espera.
#[derive(Debug, Clone)]
pub struct Participante {
    /// Id do participante nesta sala.
    pub id: String,
    /// Nome de exibição, já limpo.
    pub nome: String,
    /// Papel na sala.
    pub papel: Papel,
    /// `false` enquanto está na sala de espera (não recebe sinalização nem mídia).
    pub aprovado: bool,
}

/// Mensagem do cliente depois de entrar (a entrada com convite é tratada pelo gateway).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Pedido {
    /// Oferta SDP para outro participante.
    Oferta {
        /// Destinatário.
        para: String,
        /// SDP da oferta.
        sdp: String,
    },
    /// Resposta SDP para outro participante.
    Resposta {
        /// Destinatário.
        para: String,
        /// SDP da resposta.
        sdp: String,
    },
    /// Candidato ICE para outro participante.
    Candidato {
        /// Destinatário.
        para: String,
        /// Linha do candidato.
        candidato: String,
    },
    /// O dono aprova quem está na espera.
    Aprovar {
        /// Quem aprovar.
        id: String,
    },
    /// O dono recusa (tira da sala) quem está na espera ou na chamada.
    Recusar {
        /// Quem recusar.
        id: String,
    },
}

/// Participante como os outros o veem.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Resumo {
    /// Id do participante.
    pub id: String,
    /// Nome de exibição.
    pub nome: String,
    /// Papel na sala.
    pub papel: Papel,
}

/// Mensagem do servidor para um participante.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Aviso {
    /// Você está na sala de espera.
    Espera,
    /// Você foi aprovado; `participantes` são os outros aprovados.
    Aprovado {
        /// Seu id na sala.
        voce: String,
        /// Os outros aprovados.
        participantes: Vec<Resumo>,
    },
    /// O dono recusou você.
    Recusado,
    /// (Para donos) alguém chegou na sala de espera.
    NaEspera {
        /// Id de quem espera.
        id: String,
        /// Nome de quem espera.
        nome: String,
    },
    /// Alguém aprovado entrou na chamada.
    Entrou {
        /// Id de quem entrou.
        id: String,
        /// Nome de quem entrou.
        nome: String,
    },
    /// Alguém saiu da chamada.
    Saiu {
        /// Id de quem saiu.
        id: String,
    },
    /// Oferta SDP de outro participante.
    Oferta {
        /// Quem mandou.
        de: String,
        /// SDP da oferta.
        sdp: String,
    },
    /// Resposta SDP de outro participante.
    Resposta {
        /// Quem mandou.
        de: String,
        /// SDP da resposta.
        sdp: String,
    },
    /// Candidato ICE de outro participante.
    Candidato {
        /// Quem mandou.
        de: String,
        /// Linha do candidato.
        candidato: String,
    },
}

/// Avisos a entregar: (id do destinatário, aviso).
pub type Envios = Vec<(String, Aviso)>;

/// Por que um pedido à sala foi recusado.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroSala {
    /// A sala não existe (ou é de outro tenant: a resposta é a mesma).
    #[error("sala inexistente")]
    SalaInexistente,
    /// Convite recusado.
    #[error(transparent)]
    Convite(#[from] ErroConvite),
    /// SDP sem DTLS-SRTP.
    #[error(transparent)]
    Sdp(#[from] ErroSdp),
    /// A sala já tem o máximo de participantes.
    #[error("sala lotada (máximo {MAX_PARTICIPANTES} pessoas)")]
    Lotada,
    /// Só o dono pode aprovar ou recusar.
    #[error("só o dono da sala pode fazer isso")]
    NaoEDono,
    /// O participante não está na sala.
    #[error("participante inexistente")]
    ParticipanteInexistente,
    /// Quem manda ou quem recebe ainda não foi aprovado.
    #[error("participante ainda não aprovado pelo dono")]
    NaoAprovado,
    /// Nome vazio.
    #[error("nome inválido: informe como quer ser chamado")]
    NomeInvalido,
    /// Pedido fora dos limites.
    #[error("pedido inválido: {0}")]
    Invalido(String),
}

/// Uma sala: convites, quem está nela e quem a criou.
#[derive(Debug)]
pub struct Sala {
    /// Id da sala (vai no link).
    pub id: String,
    /// Tenant dono da sala.
    pub tenant: String,
    /// Quem criou a sala (identidade do gateway).
    pub dono: String,
    convites: Convites,
    hash_convite_dono: String,
    participantes: Vec<Participante>,
}

impl Sala {
    fn aprovados(&self) -> Vec<Resumo> {
        self.participantes
            .iter()
            .filter(|p| p.aprovado)
            .map(|p| Resumo {
                id: p.id.clone(),
                nome: p.nome.clone(),
                papel: p.papel,
            })
            .collect()
    }

    fn participante(&self, id: &str) -> Result<&Participante, ErroSala> {
        self.participantes
            .iter()
            .find(|p| p.id == id)
            .ok_or(ErroSala::ParticipanteInexistente)
    }

    fn exigir_dono(&self, quem: &str) -> Result<(), ErroSala> {
        match self.participante(quem)?.papel {
            Papel::Dono => Ok(()),
            Papel::Convidado => Err(ErroSala::NaoEDono),
        }
    }

    /// `quem` e `para` existem e estão aprovados.
    fn exigir_aprovados(&self, quem: &str, para: &str) -> Result<(), ErroSala> {
        for id in [quem, para] {
            if !self.participante(id)?.aprovado {
                return Err(ErroSala::NaoAprovado);
            }
        }
        Ok(())
    }

    /// `aviso` para cada aprovado, menos `exceto`.
    fn aos_aprovados(&self, exceto: &str, aviso: &Aviso) -> Envios {
        self.participantes
            .iter()
            .filter(|p| p.aprovado && p.id != exceto)
            .map(|p| (p.id.clone(), aviso.clone()))
            .collect()
    }
}

/// Todas as salas abertas.
#[derive(Debug, Default)]
pub struct Salas {
    salas: HashMap<String, Sala>,
}

fn novo_id() -> String {
    let mut bytes = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.to_ascii_lowercase().as_bytes()))
}

fn limpar_nome(nome: &str) -> Result<String, ErroSala> {
    let sem_controle: String = nome.chars().filter(|c| !c.is_control()).collect();
    let limpo: String = sem_controle.trim().chars().take(MAX_NOME).collect();
    if limpo.is_empty() {
        return Err(ErroSala::NomeInvalido);
    }
    Ok(limpo)
}

impl Salas {
    /// Cria uma sala e devolve `(id da sala, convite do dono)`. O link do dono vale
    /// [`USOS_CONVITE_DONO`] entradas por 1 dia.
    pub fn criar(
        &mut self,
        tenant: &str,
        dono: &str,
        agora: DateTime<Utc>,
    ) -> Result<(String, String), ErroSala> {
        let id = novo_id();
        let mut convites = Convites::default();
        let token = convites.emitir(&id, USOS_CONVITE_DONO, Duration::days(1), agora)?;
        let sala = Sala {
            id: id.clone(),
            tenant: tenant.to_string(),
            dono: dono.to_string(),
            convites,
            hash_convite_dono: hash_token(&token),
            participantes: Vec::new(),
        };
        self.salas.insert(id.clone(), sala);
        Ok((id, token))
    }

    /// Emite um convite de convidado. Só quem criou a sala convida; sala de outro tenant
    /// (ou de outra pessoa) responde como inexistente, para não dizer que existe.
    pub fn convidar(
        &mut self,
        sala: &str,
        tenant: &str,
        dono: &str,
        usos: u32,
        validade: Duration,
        agora: DateTime<Utc>,
    ) -> Result<String, ErroSala> {
        let sala = self
            .salas
            .get_mut(sala)
            .filter(|s| s.tenant == tenant && s.dono == dono)
            .ok_or(ErroSala::SalaInexistente)?;
        Ok(sala.convites.emitir(&sala.id, usos, validade, agora)?)
    }

    /// Entra com um convite e devolve `(id do participante, avisos)`. O convite do dono
    /// entra aprovado; os outros ficam na espera e os donos são avisados.
    pub fn entrar(
        &mut self,
        sala: &str,
        convite: &str,
        nome: &str,
        origem: &str,
        agora: DateTime<Utc>,
    ) -> Result<(String, Envios), ErroSala> {
        let nome = limpar_nome(nome)?;
        let sala = self.salas.get_mut(sala).ok_or(ErroSala::SalaInexistente)?;
        // Quem espera não tranca o dono fora da própria sala: o limite vale para convidados.
        let do_dono = hash_token(convite) == sala.hash_convite_dono;
        if !do_dono && sala.participantes.len() >= MAX_PARTICIPANTES {
            return Err(ErroSala::Lotada);
        }
        sala.convites.resgatar(convite, origem, agora)?;
        let id = novo_id();
        let mut envios = Envios::new();
        if do_dono {
            envios.extend(sala.aos_aprovados(
                &id,
                &Aviso::Entrou {
                    id: id.clone(),
                    nome: nome.clone(),
                },
            ));
            let aprovado = Aviso::Aprovado {
                voce: id.clone(),
                participantes: sala.aprovados(),
            };
            envios.push((id.clone(), aprovado));
            for p in sala.participantes.iter().filter(|p| !p.aprovado) {
                let na_espera = Aviso::NaEspera {
                    id: p.id.clone(),
                    nome: p.nome.clone(),
                };
                envios.push((id.clone(), na_espera));
            }
            sala.participantes.push(Participante {
                id: id.clone(),
                nome,
                papel: Papel::Dono,
                aprovado: true,
            });
        } else {
            let na_espera = Aviso::NaEspera {
                id: id.clone(),
                nome: nome.clone(),
            };
            for p in sala.participantes.iter() {
                if p.aprovado && p.papel == Papel::Dono {
                    envios.push((p.id.clone(), na_espera.clone()));
                }
            }
            envios.push((id.clone(), Aviso::Espera));
            sala.participantes.push(Participante {
                id: id.clone(),
                nome,
                papel: Papel::Convidado,
                aprovado: false,
            });
        }
        Ok((id, envios))
    }

    /// Trata um pedido de quem já está na sala: aprovar, recusar ou sinalizar.
    pub fn decidir(&mut self, sala: &str, quem: &str, pedido: Pedido) -> Result<Envios, ErroSala> {
        let sala = self.salas.get_mut(sala).ok_or(ErroSala::SalaInexistente)?;
        let de = quem.to_string();
        match pedido {
            Pedido::Aprovar { id } => {
                sala.exigir_dono(quem)?;
                let pos = sala
                    .participantes
                    .iter()
                    .position(|p| p.id == id)
                    .ok_or(ErroSala::ParticipanteInexistente)?;
                if sala.participantes[pos].aprovado {
                    return Ok(Envios::new());
                }
                let entrou = Aviso::Entrou {
                    id: id.clone(),
                    nome: sala.participantes[pos].nome.clone(),
                };
                let mut envios = sala.aos_aprovados(&id, &entrou);
                let aprovado = Aviso::Aprovado {
                    voce: id.clone(),
                    participantes: sala.aprovados(),
                };
                envios.push((id, aprovado));
                sala.participantes[pos].aprovado = true;
                Ok(envios)
            }
            Pedido::Recusar { id } => {
                sala.exigir_dono(quem)?;
                let mut envios = retirar(sala, &id)?;
                envios.push((id, Aviso::Recusado));
                Ok(envios)
            }
            Pedido::Oferta { para, sdp } => {
                sala.exigir_aprovados(quem, &para)?;
                exigir_dtls_srtp(&sdp)?;
                Ok(vec![(para, Aviso::Oferta { de, sdp })])
            }
            Pedido::Resposta { para, sdp } => {
                sala.exigir_aprovados(quem, &para)?;
                exigir_dtls_srtp(&sdp)?;
                Ok(vec![(para, Aviso::Resposta { de, sdp })])
            }
            Pedido::Candidato { para, candidato } => {
                sala.exigir_aprovados(quem, &para)?;
                if candidato.len() > MAX_CANDIDATO_BYTES {
                    let msg = format!("candidato ICE maior que {MAX_CANDIDATO_BYTES} bytes");
                    return Err(ErroSala::Invalido(msg));
                }
                Ok(vec![(para, Aviso::Candidato { de, candidato })])
            }
        }
    }

    /// Tira `quem` da sala (fechou a página). Apaga a sala quando ela fica vazia.
    pub fn sair(&mut self, sala_id: &str, quem: &str) -> Envios {
        let Some(sala) = self.salas.get_mut(sala_id) else {
            return Envios::new();
        };
        let envios = retirar(sala, quem).unwrap_or_default();
        if sala.participantes.is_empty() {
            self.salas.remove(sala_id);
        }
        envios
    }

    /// Os aprovados da sala.
    pub fn participantes(&self, sala: &str) -> Vec<Resumo> {
        self.salas
            .get(sala)
            .map(Sala::aprovados)
            .unwrap_or_default()
    }

    /// A sala existe e é do tenant.
    pub fn existe(&self, sala: &str, tenant: &str) -> bool {
        self.salas.get(sala).is_some_and(|s| s.tenant == tenant)
    }
}

/// Remove `quem` e avisa os aprovados que ficaram, se ele estava na chamada.
fn retirar(sala: &mut Sala, quem: &str) -> Result<Envios, ErroSala> {
    let pos = sala
        .participantes
        .iter()
        .position(|p| p.id == quem)
        .ok_or(ErroSala::ParticipanteInexistente)?;
    let saiu = sala.participantes.remove(pos);
    if !saiu.aprovado {
        return Ok(Envios::new());
    }
    Ok(sala.aos_aprovados(
        quem,
        &Aviso::Saiu {
            id: quem.to_string(),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    const SDP: &str = "v=0\r\na=fingerprint:sha-256 AA:BB\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\n";

    fn t0() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 16, 12, 0, 0).unwrap()
    }

    /// Sala com o dono dentro e um convidado na espera: (salas, sala, dono, convidado).
    fn dono_e_convidado() -> (Salas, String, String, String) {
        let mut salas = Salas::default();
        let (sala, link_dono) = salas.criar("t1", "dono", t0()).unwrap();
        let (dono, _) = salas.entrar(&sala, &link_dono, "Dono", "o1", t0()).unwrap();
        let convite = salas
            .convidar(&sala, "t1", "dono", 1, Duration::hours(1), t0())
            .unwrap();
        let (conv, _) = salas
            .entrar(&sala, &convite, "Cliente", "o2", t0())
            .unwrap();
        (salas, sala, dono, conv)
    }

    fn oferta(para: &str, sdp: &str) -> Pedido {
        Pedido::Oferta {
            para: para.into(),
            sdp: sdp.into(),
        }
    }

    #[test]
    fn convidado_so_sinaliza_depois_de_aprovado() {
        let mut salas = Salas::default();
        let (sala, link_dono) = salas.criar("t1", "dono", t0()).unwrap();
        let (dono, envios) = salas.entrar(&sala, &link_dono, "Dono", "o1", t0()).unwrap();
        let vazio = Aviso::Aprovado {
            voce: dono.clone(),
            participantes: vec![],
        };
        assert_eq!(envios, vec![(dono.clone(), vazio)]);
        let convite = salas
            .convidar(&sala, "t1", "dono", 1, Duration::hours(1), t0())
            .unwrap();
        let (conv, envios) = salas
            .entrar(&sala, &convite, "Cliente", "o2", t0())
            .unwrap();
        let na_espera = Aviso::NaEspera {
            id: conv.clone(),
            nome: "Cliente".into(),
        };
        assert_eq!(
            envios,
            vec![(dono.clone(), na_espera), (conv.clone(), Aviso::Espera)]
        );

        let antes = salas.decidir(&sala, &conv, oferta(&dono, SDP));
        assert_eq!(antes, Err(ErroSala::NaoAprovado));
        let para_quem_espera = salas.decidir(&sala, &dono, oferta(&conv, SDP));
        assert_eq!(para_quem_espera, Err(ErroSala::NaoAprovado));

        let envios = salas
            .decidir(&sala, &dono, Pedido::Aprovar { id: conv.clone() })
            .unwrap();
        let entrou = Aviso::Entrou {
            id: conv.clone(),
            nome: "Cliente".into(),
        };
        let aprovado = Aviso::Aprovado {
            voce: conv.clone(),
            participantes: vec![Resumo {
                id: dono.clone(),
                nome: "Dono".into(),
                papel: Papel::Dono,
            }],
        };
        assert_eq!(
            envios,
            vec![(dono.clone(), entrou), (conv.clone(), aprovado)]
        );

        let envios = salas.decidir(&sala, &conv, oferta(&dono, SDP)).unwrap();
        let chegou = Aviso::Oferta {
            de: conv,
            sdp: SDP.into(),
        };
        assert_eq!(envios, vec![(dono, chegou)]);
    }

    #[test]
    fn so_o_dono_aprova_e_recusa() {
        let (mut salas, sala, dono, conv) = dono_e_convidado();
        let pedido = Pedido::Aprovar { id: conv.clone() };
        assert_eq!(salas.decidir(&sala, &conv, pedido), Err(ErroSala::NaoEDono));
        let envios = salas
            .decidir(&sala, &dono, Pedido::Recusar { id: conv.clone() })
            .unwrap();
        assert_eq!(envios, vec![(conv.clone(), Aviso::Recusado)]);
        let depois = salas.decidir(&sala, &dono, oferta(&conv, SDP));
        assert_eq!(depois, Err(ErroSala::ParticipanteInexistente));
    }

    #[test]
    fn sdp_sem_dtls_entre_aprovados_e_recusado() {
        let (mut salas, sala, dono, conv) = dono_e_convidado();
        salas
            .decidir(&sala, &dono, Pedido::Aprovar { id: conv.clone() })
            .unwrap();
        let sem_fp = "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\n";
        let r = salas.decidir(&sala, &conv, oferta(&dono, sem_fp));
        assert_eq!(r, Err(ErroSala::Sdp(ErroSdp::SemFingerprint)));
    }

    #[test]
    fn outro_tenant_nao_ve_a_sala() {
        let (mut salas, sala, _, _) = dono_e_convidado();
        let r = salas.convidar(&sala, "t2", "dono", 1, Duration::hours(1), t0());
        assert_eq!(r, Err(ErroSala::SalaInexistente));
        let r = salas.convidar(&sala, "t1", "outra-pessoa", 1, Duration::hours(1), t0());
        assert_eq!(r, Err(ErroSala::SalaInexistente), "só quem criou convida");
        assert!(!salas.existe(&sala, "t2"));
        assert!(salas.existe(&sala, "t1"));
    }

    #[test]
    fn convidados_lotam_a_sala_mas_o_dono_ainda_entra() {
        let mut salas = Salas::default();
        let (sala, link_dono) = salas.criar("t1", "dono", t0()).unwrap();
        let convite = salas
            .convidar(&sala, "t1", "dono", 20, Duration::hours(1), t0())
            .unwrap();
        for i in 0..MAX_PARTICIPANTES {
            salas
                .entrar(&sala, &convite, "P", &format!("o{i}"), t0())
                .unwrap();
        }
        let r = salas.entrar(&sala, &convite, "P", "ox", t0());
        assert_eq!(r, Err(ErroSala::Lotada));
        salas.entrar(&sala, &link_dono, "Dono", "o1", t0()).unwrap();
    }

    #[test]
    fn sair_avisa_e_sala_vazia_some() {
        let (mut salas, sala, dono, conv) = dono_e_convidado();
        salas
            .decidir(&sala, &dono, Pedido::Aprovar { id: conv.clone() })
            .unwrap();
        let saiu = Aviso::Saiu { id: conv.clone() };
        assert_eq!(salas.sair(&sala, &conv), vec![(dono.clone(), saiu)]);
        assert!(salas.sair(&sala, &dono).is_empty());
        assert!(!salas.existe(&sala, "t1"));
    }

    #[test]
    fn nome_vazio_recusado_e_longo_cortado() {
        let mut salas = Salas::default();
        let (sala, link) = salas.criar("t1", "dono", t0()).unwrap();
        let r = salas.entrar(&sala, &link, " \n\t ", "o", t0());
        assert_eq!(r, Err(ErroSala::NomeInvalido));
        salas
            .entrar(&sala, &link, &"a".repeat(MAX_NOME + 10), "o", t0())
            .unwrap();
        assert_eq!(salas.participantes(&sala)[0].nome.chars().count(), MAX_NOME);
    }

    #[test]
    fn dono_que_recarrega_ve_quem_espera() {
        let mut salas = Salas::default();
        let (sala, link_dono) = salas.criar("t1", "dono", t0()).unwrap();
        let convite = salas
            .convidar(&sala, "t1", "dono", 1, Duration::hours(1), t0())
            .unwrap();
        let (conv, _) = salas
            .entrar(&sala, &convite, "Cliente", "o2", t0())
            .unwrap();
        let (dono, envios) = salas.entrar(&sala, &link_dono, "Dono", "o1", t0()).unwrap();
        let na_espera = Aviso::NaEspera {
            id: conv,
            nome: "Cliente".into(),
        };
        assert!(envios.contains(&(dono, na_espera)), "{envios:?}");
    }

    #[test]
    fn json_do_protocolo() {
        let p: Pedido = serde_json::from_str(r#"{"tipo":"aprovar","id":"x"}"#).unwrap();
        assert_eq!(p, Pedido::Aprovar { id: "x".into() });
        let espera = serde_json::to_string(&Aviso::Espera).unwrap();
        assert_eq!(espera, r#"{"tipo":"espera"}"#);
    }
}
