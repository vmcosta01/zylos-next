//! F49.4: sala de espera e sinalização da sala de reunião (lógica pura).
//!
//! Quem entra pelo convite do dono já entra aprovado; qualquer outro convite deixa a pessoa
//! na sala de espera até um dono aprovar. Oferta, resposta e candidatos ICE só circulam
//! entre participantes aprovados, e todo SDP passa por [`exigir_dtls_srtp`](crate::sala::exigir_dtls_srtp): quem espera
//! não recebe mídia de ninguém. Sem I/O: o gateway entrega os [`Envios`](crate::salas::Envios) pelos WebSockets.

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

/// F78.10: por quanto tempo quem caiu volta sem o convite e sem nova aprovação.
pub const PRAZO_VOLTA_S: i64 = 120;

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
    /// F49.5: o dono pede para gravar; todos os outros na chamada precisam aceitar.
    PedirGravacao,
    /// Resposta ao pedido de gravação.
    ResponderGravacao {
        /// Aceita ser gravado?
        aceito: bool,
    },
    /// O dono desiste da gravação (ou a encerra).
    PararGravacao,
    /// F49.7: só o dono liga ou desliga o agente que ouve e transcreve.
    Escuta {
        /// `true` liga; `false` desliga.
        ligada: bool,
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
        /// Seu papel (o dono vê os botões de aprovar e de gravar).
        papel: Papel,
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
    /// Alguém pediu para gravar; responda com `responder_gravacao`.
    PedidoDeGravacao {
        /// Nome de quem pediu.
        por: String,
    },
    /// (Para quem pediu) ainda falta o aceite destas pessoas.
    GravacaoAguardando {
        /// Nomes de quem ainda não respondeu.
        faltam: Vec<String>,
    },
    /// Todos na chamada aceitaram: pode gravar.
    GravacaoLiberada,
    /// Alguém não aceitou: não grava.
    GravacaoNegada {
        /// Quem não aceitou.
        motivo: String,
    },
    /// A gravação liberada voltou a esperar um aceite (alguém entrou na chamada).
    GravacaoPausada {
        /// Quem falta.
        motivo: String,
    },
    /// O dono parou a gravação.
    GravacaoParada,
    /// O agente do dono passou a ouvir (`true`) ou parou (`false`). Todos veem.
    Escuta {
        /// Se o agente está ouvindo.
        ligada: bool,
    },
}

/// Avisos a entregar: (id do destinatário, aviso).
pub type Envios = Vec<(String, Aviso)>;

/// Resposta a um pedido de gravação, guardada enquanto a sala existe (prova para a LGPD).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Consentimento {
    /// Id de quem respondeu.
    pub id: String,
    /// Nome de quem respondeu.
    pub nome: String,
    /// Aceitou?
    pub aceito: bool,
    /// Quando.
    pub em: DateTime<Utc>,
}

/// Situação da gravação na sala.
#[derive(Debug, Clone, PartialEq)]
enum Gravacao {
    /// Ninguém pediu, o dono parou, ou alguém recusou (`negada_por`).
    Parada { negada_por: Option<String> },
    /// Pedida por `por`; falta a resposta de `pendentes` (ids).
    Pedida { por: String, pendentes: Vec<String> },
    /// Todos na chamada aceitaram.
    Liberada { por: String },
}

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
    /// F78.10: o passe de volta não existe, já foi usado ou venceu.
    #[error("não dá mais para voltar sozinho: entre de novo pelo link")]
    PasseVencido,
    /// Pedido fora dos limites.
    #[error("pedido inválido: {0}")]
    Invalido(String),
}

/// F78.10: o direito de quem já foi aprovado voltar depois de uma queda. Vale uma vez.
#[derive(Debug)]
struct Volta {
    /// SHA-256 do passe (o passe em si só existe no navegador da pessoa).
    hash: String,
    id: String,
    nome: String,
    papel: Papel,
    /// Vence nesta hora; `None` enquanto a pessoa ainda está na sala.
    ate: Option<DateTime<Utc>>,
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
    gravacao: Gravacao,
    consentimentos: Vec<Consentimento>,
    /// O agente está ouvindo (decisão só do dono).
    escuta: bool,
    /// F49.9: sala de reunião marcada; não some quando esvazia (só no fim, pela agenda).
    marcada: bool,
    voltas: Vec<Volta>,
}

impl Sala {
    /// Ninguém dentro nem com direito a voltar.
    fn acabou(&self, agora: DateTime<Utc>) -> bool {
        let volta = |v: &Volta| v.ate.is_none_or(|ate| ate > agora);
        self.participantes.is_empty() && !self.marcada && !self.voltas.iter().any(volta)
    }

    /// Avisos de que `id` entrou na chamada: a todos os outros e a ele mesmo.
    fn chegou(&self, id: &str, nome: &str, papel: Papel) -> Envios {
        let entrou = Aviso::Entrou {
            id: id.to_string(),
            nome: nome.to_string(),
        };
        let mut envios = self.aos_aprovados(id, &entrou);
        let aprovado = Aviso::Aprovado {
            voce: id.to_string(),
            papel,
            participantes: self.aprovados(),
        };
        envios.push((id.to_string(), aprovado));
        if papel == Papel::Dono {
            for p in self.participantes.iter().filter(|p| !p.aprovado) {
                let na_espera = Aviso::NaEspera {
                    id: p.id.clone(),
                    nome: p.nome.clone(),
                };
                envios.push((id.to_string(), na_espera));
            }
        }
        envios
    }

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

    fn nome(&self, id: &str) -> String {
        self.participante(id)
            .map(|p| p.nome.clone())
            .unwrap_or_default()
    }

    fn nomes(&self, ids: &[String]) -> Vec<String> {
        ids.iter().map(|id| self.nome(id)).collect()
    }

    fn consentir(&mut self, id: &str, aceito: bool) {
        self.consentimentos.push(Consentimento {
            id: id.to_string(),
            nome: self.nome(id),
            aceito,
            em: Utc::now(),
        });
    }

    /// `aviso` para todos os aprovados.
    fn a_todos(&self, aviso: &Aviso) -> Envios {
        self.aos_aprovados("", aviso)
    }

    /// Depois que `pendentes` mudou: libera se ninguém falta, senão conta a quem pediu.
    fn conferir_gravacao(&mut self) -> Envios {
        let Gravacao::Pedida { por, pendentes } = &self.gravacao else {
            return Envios::new();
        };
        if pendentes.is_empty() {
            self.gravacao = Gravacao::Liberada { por: por.clone() };
            return self.a_todos(&Aviso::GravacaoLiberada);
        }
        let faltam = self.nomes(pendentes);
        vec![(por.clone(), Aviso::GravacaoAguardando { faltam })]
    }

    /// Alguém acabou de ser aprovado: com gravação pedida ou liberada, ele precisa aceitar.
    fn novo_na_gravacao(&mut self, id: &str) -> Envios {
        let (por, mut pendentes, estava_liberada) = match &self.gravacao {
            Gravacao::Parada { .. } => return Envios::new(),
            Gravacao::Pedida { por, pendentes } => (por.clone(), pendentes.clone(), false),
            Gravacao::Liberada { por } => (por.clone(), Vec::new(), true),
        };
        pendentes.push(id.to_string());
        let mut envios = Envios::new();
        if estava_liberada {
            let motivo = format!("{} entrou e ainda não aceitou", self.nome(id));
            envios.extend(self.a_todos(&Aviso::GravacaoPausada { motivo }));
        }
        let pedido = Aviso::PedidoDeGravacao {
            por: self.nome(&por),
        };
        envios.push((id.to_string(), pedido));
        self.gravacao = Gravacao::Pedida { por, pendentes };
        envios.extend(self.conferir_gravacao());
        envios
    }

    fn pedir_gravacao(&mut self, quem: &str) -> Result<Envios, ErroSala> {
        self.exigir_dono(quem)?;
        if !matches!(self.gravacao, Gravacao::Parada { .. }) {
            return Err(ErroSala::Invalido("a gravação já foi pedida".into()));
        }
        self.consentir(quem, true);
        let pendentes: Vec<String> = self
            .participantes
            .iter()
            .filter(|p| p.aprovado && p.id != quem)
            .map(|p| p.id.clone())
            .collect();
        let pedido = Aviso::PedidoDeGravacao {
            por: self.nome(quem),
        };
        let mut envios: Envios = pendentes
            .iter()
            .map(|id| (id.clone(), pedido.clone()))
            .collect();
        self.gravacao = Gravacao::Pedida {
            por: quem.to_string(),
            pendentes,
        };
        envios.extend(self.conferir_gravacao());
        Ok(envios)
    }

    fn responder_gravacao(&mut self, quem: &str, aceito: bool) -> Result<Envios, ErroSala> {
        let Gravacao::Pedida { pendentes, .. } = &mut self.gravacao else {
            return Err(ErroSala::Invalido("não há pedido de gravação".into()));
        };
        let Some(pos) = pendentes.iter().position(|p| p == quem) else {
            return Err(ErroSala::Invalido(
                "o pedido de gravação não espera você".into(),
            ));
        };
        pendentes.remove(pos);
        self.consentir(quem, aceito);
        if aceito {
            return Ok(self.conferir_gravacao());
        }
        let nome = self.nome(quem);
        let motivo = format!("{nome} não aceitou a gravação");
        self.gravacao = Gravacao::Parada {
            negada_por: Some(nome),
        };
        Ok(self.a_todos(&Aviso::GravacaoNegada { motivo }))
    }

    fn parar_gravacao(&mut self, quem: &str) -> Result<Envios, ErroSala> {
        self.exigir_dono(quem)?;
        if matches!(self.gravacao, Gravacao::Parada { .. }) {
            return Ok(Envios::new());
        }
        self.gravacao = Gravacao::Parada { negada_por: None };
        Ok(self.a_todos(&Aviso::GravacaoParada))
    }

    /// `quem` saiu: não precisa mais do aceite dele.
    /// Se quem saiu foi quem pediu, a gravação para: ninguém mais poderia encerrá-la.
    fn saiu_da_gravacao(&mut self, quem: &str) -> Envios {
        match &mut self.gravacao {
            Gravacao::Pedida { por, .. } | Gravacao::Liberada { por } if por == quem => {
                self.gravacao = Gravacao::Parada { negada_por: None };
                self.a_todos(&Aviso::GravacaoParada)
            }
            Gravacao::Pedida { pendentes, .. } => {
                pendentes.retain(|p| p != quem);
                self.conferir_gravacao()
            }
            _ => Envios::new(),
        }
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
            gravacao: Gravacao::Parada { negada_por: None },
            consentimentos: Vec::new(),
            escuta: false,
            marcada: false,
            voltas: Vec::new(),
        };
        // Salas que só esperavam a volta de quem caiu e o prazo passou.
        self.salas
            .retain(|_, s| s.voltas.is_empty() || !s.acabou(agora));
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
            envios.extend(sala.chegou(&id, &nome, Papel::Dono));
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
                let p = &sala.participantes[pos];
                let mut envios = sala.chegou(&id, &p.nome, p.papel);
                sala.participantes[pos].aprovado = true;
                envios.extend(sala.novo_na_gravacao(&id));
                Ok(envios)
            }
            Pedido::Recusar { id } => {
                sala.exigir_dono(quem)?;
                let mut envios = retirar(sala, &id)?;
                sala.voltas.retain(|v| v.id != id);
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
            Pedido::PedirGravacao => sala.pedir_gravacao(quem),
            Pedido::ResponderGravacao { aceito } => sala.responder_gravacao(quem, aceito),
            Pedido::PararGravacao => sala.parar_gravacao(quem),
            Pedido::Escuta { ligada } => {
                sala.exigir_dono(quem)?;
                if sala.escuta == ligada {
                    return Ok(Envios::new());
                }
                sala.escuta = ligada;
                Ok(sala.a_todos(&Aviso::Escuta { ligada }))
            }
        }
    }

    /// Tira `quem` da sala (fechou a página). Apaga a sala quando ela fica vazia.
    pub fn sair(&mut self, sala_id: &str, quem: &str) -> Envios {
        let Some(sala) = self.salas.get_mut(sala_id) else {
            return Envios::new();
        };
        let envios = retirar(sala, quem).unwrap_or_default();
        let agora = Utc::now();
        sala.voltas.retain(|v| v.ate.is_none_or(|ate| ate > agora));
        if let Some(v) = sala.voltas.iter_mut().find(|v| v.id == quem) {
            v.ate
                .get_or_insert(agora + Duration::seconds(PRAZO_VOLTA_S));
        }
        if sala.acabou(agora) {
            self.salas.remove(sala_id);
        }
        envios
    }

    /// F78.10: passe para `quem`, já aprovado, voltar se a conexão cair.
    pub fn passe_de_volta(&mut self, sala: &str, quem: &str) -> Option<String> {
        let sala = self.salas.get_mut(sala)?;
        let p = sala.participante(quem).ok().filter(|p| p.aprovado)?;
        let passe = novo_id();
        let volta = Volta {
            hash: hash_token(&passe),
            id: p.id.clone(),
            nome: p.nome.clone(),
            papel: p.papel,
            ate: None,
        };
        sala.voltas.retain(|v| v.id != quem);
        sala.voltas.push(volta);
        Some(passe)
    }

    /// F78.10: quem caiu volta direto para a chamada, com o mesmo nome e papel e um id novo.
    /// Se o servidor ainda não tinha percebido a queda, a entrada antiga sai agora.
    /// Devolve `(id novo, id antigo, avisos)`.
    pub fn voltar(
        &mut self,
        sala: &str,
        passe: &str,
        agora: DateTime<Utc>,
    ) -> Result<(String, String, Envios), ErroSala> {
        let sala = self.salas.get_mut(sala).ok_or(ErroSala::SalaInexistente)?;
        let hash = hash_token(passe);
        let pos = sala
            .voltas
            .iter()
            .position(|v| v.hash == hash && v.ate.is_none_or(|ate| ate > agora))
            .ok_or(ErroSala::PasseVencido)?;
        let volta = sala.voltas.remove(pos);
        let mut envios = retirar(sala, &volta.id).unwrap_or_default();
        let id = novo_id();
        envios.extend(sala.chegou(&id, &volta.nome, volta.papel));
        sala.participantes.push(Participante {
            id: id.clone(),
            nome: volta.nome,
            papel: volta.papel,
            aprovado: true,
        });
        envios.extend(sala.novo_na_gravacao(&id));
        Ok((id, volta.id, envios))
    }

    /// Os aprovados da sala.
    pub fn participantes(&self, sala: &str) -> Vec<Resumo> {
        self.salas
            .get(sala)
            .map(Sala::aprovados)
            .unwrap_or_default()
    }

    /// Respostas aos pedidos de gravação da sala, em ordem (prova do consentimento).
    pub fn consentimentos(&self, sala: &str) -> Vec<Consentimento> {
        self.salas
            .get(sala)
            .map(|s| s.consentimentos.clone())
            .unwrap_or_default()
    }

    /// F49.5: pode gravar? Só quando todos na chamada aceitaram; senão, o motivo.
    pub fn pode_gravar(&self, sala: &str) -> Result<(), String> {
        let sala = self.salas.get(sala).ok_or("sala inexistente")?;
        match &sala.gravacao {
            Gravacao::Liberada { .. } => Ok(()),
            Gravacao::Pedida { pendentes, .. } => Err(format!(
                "falta o aceite de: {}",
                sala.nomes(pendentes).join(", ")
            )),
            Gravacao::Parada {
                negada_por: Some(nome),
            } => Err(format!("{nome} não aceitou a gravação")),
            Gravacao::Parada { negada_por: None } => Err("ninguém pediu para gravar".into()),
        }
    }

    /// F49.7: o agente do dono está ouvindo esta sala.
    pub fn escutando(&self, sala: &str) -> bool {
        self.salas.get(sala).is_some_and(|s| s.escuta)
    }

    /// `quem` está na chamada (aprovado) desta sala.
    pub fn aprovado(&self, sala: &str, quem: &str) -> bool {
        self.salas
            .get(sala)
            .is_some_and(|s| s.participantes.iter().any(|p| p.id == quem && p.aprovado))
    }

    /// A sala existe e é do tenant.
    pub fn existe(&self, sala: &str, tenant: &str) -> bool {
        self.salas.get(sala).is_some_and(|s| s.tenant == tenant)
    }

    /// Tenant da sala (para a auditoria do prazo de guarda, F49.13).
    pub fn tenant_de(&self, sala: &str) -> Option<String> {
        self.salas.get(sala).map(|s| s.tenant.clone())
    }

    /// F49.9: cria a sala de uma reunião marcada com os convites dela (só os hashes). Se a
    /// sala já existe, só põe os convites que faltam: chamar de novo não zera os usos.
    pub fn restaurar(&mut self, r: &crate::reunioes::ReuniaoMarcada) {
        let ate = r.convites_ate();
        let sala = self.salas.entry(r.id.clone()).or_insert_with(|| Sala {
            id: r.id.clone(),
            tenant: r.tenant.clone(),
            dono: r.dono.clone(),
            convites: Convites::default(),
            hash_convite_dono: r.hash_convite_dono.clone(),
            participantes: Vec::new(),
            gravacao: Gravacao::Parada { negada_por: None },
            consentimentos: Vec::new(),
            escuta: false,
            marcada: true,
            voltas: Vec::new(),
        });
        if sala.tenant != r.tenant || sala.dono != r.dono {
            return;
        }
        sala.marcada = true;
        sala.convites
            .registrar_hash(&r.id, &r.hash_convite_dono, USOS_CONVITE_DONO, ate);
        for c in &r.convidados {
            sala.convites.registrar_hash(
                &r.id,
                &c.hash_convite,
                crate::reunioes::USOS_CONVITE_CONVIDADO,
                ate,
            );
        }
    }

    /// F49.9: a reunião marcada acabou (ou foi desmarcada): a sala vira uma sala comum,
    /// que some quando esvazia. Fecha já se não tem ninguém. `true` se fechou.
    pub fn desmarcar(&mut self, sala: &str) -> bool {
        let Some(s) = self.salas.get_mut(sala) else {
            return false;
        };
        s.marcada = false;
        if s.acabou(Utc::now()) {
            self.salas.remove(sala);
            return true;
        }
        false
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
    let mut envios = sala.aos_aprovados(
        quem,
        &Aviso::Saiu {
            id: quem.to_string(),
        },
    );
    envios.extend(sala.saiu_da_gravacao(quem));
    // Sem o dono, ninguém mais poderia desligar o agente: ele para.
    if saiu.papel == Papel::Dono && sala.escuta {
        sala.escuta = false;
        envios.extend(sala.a_todos(&Aviso::Escuta { ligada: false }));
    }
    Ok(envios)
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
            papel: Papel::Dono,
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
            papel: Papel::Convidado,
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

    fn aprovar(salas: &mut Salas, sala: &str, dono: &str, conv: &str) -> String {
        let pedido = Pedido::Aprovar { id: conv.into() };
        salas.decidir(sala, dono, pedido).unwrap();
        salas.passe_de_volta(sala, conv).unwrap()
    }

    #[test]
    fn quem_caiu_volta_uma_vez_sem_nova_aprovacao() {
        let (mut salas, sala, dono, conv) = dono_e_convidado();
        assert_eq!(salas.passe_de_volta(&sala, &conv), None, "ainda na espera");
        let passe = aprovar(&mut salas, &sala, &dono, &conv);
        salas.sair(&sala, &conv);
        let (novo, antigo, envios) = salas.voltar(&sala, &passe, Utc::now()).unwrap();
        assert_eq!(antigo, conv);
        assert!(salas.aprovado(&sala, &novo));
        let entrou = Aviso::Entrou {
            id: novo.clone(),
            nome: "Cliente".into(),
        };
        assert_eq!(envios[0], (dono, entrou));
        let de_novo = salas.voltar(&sala, &passe, Utc::now());
        assert_eq!(de_novo.unwrap_err(), ErroSala::PasseVencido);
    }

    #[test]
    fn volta_antes_de_o_servidor_notar_a_queda_tira_a_entrada_antiga() {
        let (mut salas, sala, dono, conv) = dono_e_convidado();
        let passe = aprovar(&mut salas, &sala, &dono, &conv);
        let (novo, _, envios) = salas.voltar(&sala, &passe, Utc::now()).unwrap();
        assert_eq!(envios[0], (dono, Aviso::Saiu { id: conv.clone() }));
        assert_eq!(salas.participantes(&sala).len(), 2);
        // A conexão antiga termina depois: não mexe em quem voltou.
        assert!(salas.sair(&sala, &conv).is_empty());
        assert!(salas.aprovado(&sala, &novo));
    }

    #[test]
    fn passe_vence_e_nao_vale_para_quem_foi_recusado() {
        let (mut salas, sala, dono, conv) = dono_e_convidado();
        let passe = aprovar(&mut salas, &sala, &dono, &conv);
        salas.sair(&sala, &conv);
        let tarde = Utc::now() + Duration::seconds(PRAZO_VOLTA_S + 1);
        let venceu = salas.voltar(&sala, &passe, tarde);
        assert_eq!(venceu.unwrap_err(), ErroSala::PasseVencido);

        let (mut salas, sala, dono, conv) = dono_e_convidado();
        let passe = aprovar(&mut salas, &sala, &dono, &conv);
        salas
            .decidir(&sala, &dono, Pedido::Recusar { id: conv.clone() })
            .unwrap();
        salas.sair(&sala, &conv);
        let recusado = salas.voltar(&sala, &passe, Utc::now());
        assert_eq!(recusado.unwrap_err(), ErroSala::PasseVencido);
    }

    #[test]
    fn sala_vazia_espera_a_volta_e_some_depois_do_prazo() {
        let mut salas = Salas::default();
        let (sala, link) = salas.criar("t1", "dono", Utc::now()).unwrap();
        let (dono, _) = salas
            .entrar(&sala, &link, "Dono", "o1", Utc::now())
            .unwrap();
        salas.passe_de_volta(&sala, &dono).unwrap();
        salas.sair(&sala, &dono);
        assert!(salas.existe(&sala, "t1"));
        let depois = Utc::now() + Duration::seconds(PRAZO_VOLTA_S + 1);
        salas.criar("t1", "dono", depois).unwrap();
        assert!(!salas.existe(&sala, "t1"));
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

    /// Dono, convidado aprovado e um 2º convidado na espera: (salas, sala, dono, c1, c2).
    fn tres() -> (Salas, String, String, String, String) {
        let (mut salas, sala, dono, c1) = dono_e_convidado();
        salas
            .decidir(&sala, &dono, Pedido::Aprovar { id: c1.clone() })
            .unwrap();
        let convite = salas
            .convidar(&sala, "t1", "dono", 1, Duration::hours(1), t0())
            .unwrap();
        let (c2, _) = salas.entrar(&sala, &convite, "Bia", "o3", t0()).unwrap();
        (salas, sala, dono, c1, c2)
    }

    fn para(envios: &Envios, id: &str) -> Vec<Aviso> {
        envios
            .iter()
            .filter(|(d, _)| d == id)
            .map(|(_, a)| a.clone())
            .collect()
    }

    #[test]
    fn todos_aceitam_e_a_gravacao_e_liberada() {
        let (mut salas, sala, dono, c1, c2) = tres();
        assert_eq!(
            salas.pode_gravar(&sala),
            Err("ninguém pediu para gravar".into())
        );
        let envios = salas.decidir(&sala, &dono, Pedido::PedirGravacao).unwrap();
        assert_eq!(
            para(&envios, &c1),
            vec![Aviso::PedidoDeGravacao { por: "Dono".into() }]
        );
        assert!(para(&envios, &c2).is_empty(), "quem espera não participa");
        assert_eq!(
            para(&envios, &dono),
            vec![Aviso::GravacaoAguardando {
                faltam: vec!["Cliente".into()]
            }]
        );
        assert_eq!(
            salas.pode_gravar(&sala),
            Err("falta o aceite de: Cliente".into())
        );

        let envios = salas
            .decidir(&sala, &c1, Pedido::ResponderGravacao { aceito: true })
            .unwrap();
        assert_eq!(para(&envios, &dono), vec![Aviso::GravacaoLiberada]);
        assert_eq!(para(&envios, &c1), vec![Aviso::GravacaoLiberada]);
        assert_eq!(salas.pode_gravar(&sala), Ok(()));
        let registro = salas.consentimentos(&sala);
        let quem: Vec<_> = registro
            .iter()
            .map(|c| (c.nome.as_str(), c.aceito))
            .collect();
        assert_eq!(quem, vec![("Dono", true), ("Cliente", true)]);

        // Responder de novo não vale.
        assert!(salas
            .decidir(&sala, &c1, Pedido::ResponderGravacao { aceito: false })
            .is_err());
        let envios = salas.decidir(&sala, &dono, Pedido::PararGravacao).unwrap();
        assert_eq!(para(&envios, &c1), vec![Aviso::GravacaoParada]);
        assert_eq!(
            salas.pode_gravar(&sala),
            Err("ninguém pediu para gravar".into())
        );
    }

    #[test]
    fn so_aprovado_conta_como_na_chamada() {
        let (salas, sala, dono, conv) = dono_e_convidado();
        assert!(salas.aprovado(&sala, &dono));
        assert!(!salas.aprovado(&sala, &conv), "na espera");
        assert!(!salas.aprovado(&sala, "outro"));
        assert!(!salas.aprovado("sem-sala", &dono));
    }

    #[test]
    fn so_o_dono_liga_o_agente_e_todos_sabem() {
        let (mut salas, sala, dono, c1, _) = tres();
        assert!(!salas.escutando(&sala));
        assert!(salas
            .decidir(&sala, &c1, Pedido::Escuta { ligada: true })
            .is_err());
        let envios = salas
            .decidir(&sala, &dono, Pedido::Escuta { ligada: true })
            .unwrap();
        assert!(salas.escutando(&sala), "não depende do aceite dos outros");
        assert_eq!(para(&envios, &c1), vec![Aviso::Escuta { ligada: true }]);
        assert_eq!(para(&envios, &dono), vec![Aviso::Escuta { ligada: true }]);
        let envios = salas.sair(&sala, &dono);
        assert!(!salas.escutando(&sala), "sem o dono, o agente para");
        assert!(para(&envios, &c1).contains(&Aviso::Escuta { ligada: false }));
    }

    #[test]
    fn quem_pediu_sai_e_a_gravacao_para() {
        let (mut salas, sala, dono, c1, _) = tres();
        salas.decidir(&sala, &dono, Pedido::PedirGravacao).unwrap();
        salas
            .decidir(&sala, &c1, Pedido::ResponderGravacao { aceito: true })
            .unwrap();
        assert_eq!(salas.pode_gravar(&sala), Ok(()));
        let envios = salas.sair(&sala, &dono);
        assert!(para(&envios, &c1).contains(&Aviso::GravacaoParada));
        assert_eq!(
            salas.pode_gravar(&sala),
            Err("ninguém pediu para gravar".into())
        );
    }

    #[test]
    fn uma_recusa_impede_e_diz_quem() {
        let (mut salas, sala, dono, c1, _) = tres();
        salas.decidir(&sala, &dono, Pedido::PedirGravacao).unwrap();
        let envios = salas
            .decidir(&sala, &c1, Pedido::ResponderGravacao { aceito: false })
            .unwrap();
        let negada = Aviso::GravacaoNegada {
            motivo: "Cliente não aceitou a gravação".into(),
        };
        assert_eq!(para(&envios, &dono), vec![negada.clone()]);
        assert_eq!(para(&envios, &c1), vec![negada]);
        assert_eq!(
            salas.pode_gravar(&sala),
            Err("Cliente não aceitou a gravação".into())
        );
        assert!(!salas.consentimentos(&sala)[1].aceito);
        // O dono pode pedir de novo.
        assert!(salas.decidir(&sala, &dono, Pedido::PedirGravacao).is_ok());
    }

    #[test]
    fn so_o_dono_pede_e_nao_pede_duas_vezes() {
        let (mut salas, sala, dono, c1, c2) = tres();
        assert_eq!(
            salas.decidir(&sala, &c1, Pedido::PedirGravacao),
            Err(ErroSala::NaoEDono)
        );
        assert_eq!(
            salas.decidir(&sala, &c1, Pedido::PararGravacao),
            Err(ErroSala::NaoEDono)
        );
        salas.decidir(&sala, &dono, Pedido::PedirGravacao).unwrap();
        assert!(salas.decidir(&sala, &dono, Pedido::PedirGravacao).is_err());
        // Quem está na espera não responde.
        assert!(salas
            .decidir(&sala, &c2, Pedido::ResponderGravacao { aceito: true })
            .is_err());
    }

    #[test]
    fn quem_entra_depois_pausa_ate_aceitar() {
        let (mut salas, sala, dono, c1, c2) = tres();
        salas.decidir(&sala, &dono, Pedido::PedirGravacao).unwrap();
        salas
            .decidir(&sala, &c1, Pedido::ResponderGravacao { aceito: true })
            .unwrap();
        assert_eq!(salas.pode_gravar(&sala), Ok(()));

        let envios = salas
            .decidir(&sala, &dono, Pedido::Aprovar { id: c2.clone() })
            .unwrap();
        let pausada = Aviso::GravacaoPausada {
            motivo: "Bia entrou e ainda não aceitou".into(),
        };
        assert!(para(&envios, &c1).contains(&pausada));
        assert!(para(&envios, &c2).contains(&Aviso::PedidoDeGravacao { por: "Dono".into() }));
        assert_eq!(
            salas.pode_gravar(&sala),
            Err("falta o aceite de: Bia".into())
        );

        let envios = salas
            .decidir(&sala, &c2, Pedido::ResponderGravacao { aceito: true })
            .unwrap();
        assert_eq!(para(&envios, &c1), vec![Aviso::GravacaoLiberada]);
        assert_eq!(salas.pode_gravar(&sala), Ok(()));
    }

    #[test]
    fn pendente_que_sai_libera() {
        let (mut salas, sala, dono, c1, _) = tres();
        salas.decidir(&sala, &dono, Pedido::PedirGravacao).unwrap();
        let envios = salas.sair(&sala, &c1);
        assert!(para(&envios, &dono).contains(&Aviso::GravacaoLiberada));
        assert_eq!(salas.pode_gravar(&sala), Ok(()));
    }

    #[test]
    fn sozinho_na_chamada_libera_na_hora() {
        let (mut salas, sala, dono, _c1) = dono_e_convidado();
        let envios = salas.decidir(&sala, &dono, Pedido::PedirGravacao).unwrap();
        assert_eq!(para(&envios, &dono), vec![Aviso::GravacaoLiberada]);
        assert_eq!(salas.pode_gravar(&sala), Ok(()));
    }

    #[test]
    fn reuniao_marcada_vira_sala_com_os_convites_e_sobrevive_a_restaurar_de_novo() {
        use crate::reunioes::{Agenda, NovaReuniao};
        let agora = Utc::now();
        let inicio = (agora + Duration::hours(2))
            .format("%Y-%m-%dT%H:%M")
            .to_string();
        let mut agenda = Agenda::default();
        let (r, tokens) = agenda
            .marcar(
                "abc123",
                "t",
                "victor",
                NovaReuniao {
                    titulo: "x".into(),
                    inicio,
                    fuso: "UTC".into(),
                    duracao_min: 30,
                    pauta: vec![],
                    convidados: vec!["Ana".into()],
                    projeto: None,
                    bots: vec![],
                    lembretes_min: None,
                },
                agora,
            )
            .unwrap();
        let mut salas = Salas::default();
        salas.restaurar(&r);
        let (dono, _) = salas
            .entrar("abc123", &tokens.dono, "Victor", "o1", agora)
            .unwrap();
        assert!(salas.aprovado("abc123", &dono));
        let (ana, _) = salas
            .entrar("abc123", &tokens.convidados[0].1, "Ana", "o2", agora)
            .unwrap();
        assert!(!salas.aprovado("abc123", &ana));
        // Refazer não derruba quem está dentro.
        salas.restaurar(&r);
        assert!(salas.aprovado("abc123", &dono));
        assert!(!salas.desmarcar("abc123"));
        salas.restaurar(&r);
        salas.sair("abc123", &dono);
        salas.sair("abc123", &ana);
        // Sala marcada não some quando esvazia: o dono pode voltar.
        assert!(salas.existe("abc123", "t"));
        assert!(salas.desmarcar("abc123"));
        assert!(!salas.existe("abc123", "t"));
    }
}
