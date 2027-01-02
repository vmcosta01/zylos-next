//! F102: a vez do agente na reunião. Ele responde um chamado por vez, guarda os que chegam
//! enquanto pensa e cala quando alguém fala por cima ou pede. Aqui só se decide; quem avisa a
//! sala é [`crate::sala_api`].

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use tokio::task::AbortHandle;
use zylos_contrato::conversa_voz::{intencao, palavras, reacao, sem_eco, Intencao, Reacao};

/// Chamados guardados enquanto o agente responde outro; passando disso, sai o mais antigo.
const MAX_FILA: usize = 3;
/// Por quanto tempo depois de calar a fala do agente ainda pode voltar como eco: a transcrição
/// de quem falou por cima chega atrasada.
const ECO: Duration = Duration::from_secs(4);

/// Alguém chamou o agente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chamado {
    pub pessoa: String,
    pub nome: String,
    pub pergunta: String,
}

struct FalaDoAgente {
    numero: u64,
    texto: String,
    ate: Instant,
    /// A sala baixou o volume enquanto confere se alguém fala com ele.
    baixa: bool,
}

/// O que fazer com uma fala transcrita.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Ouviu {
    /// Eco da própria voz ou pedido de silêncio que já foi atendido.
    Ignora,
    /// Alguém falou por cima: cala para todos. `pediu_silencio`: era só isso, não é pergunta.
    Cala {
        pediu_silencio: bool,
    },
    /// Só um "aham": volta o volume.
    Volta,
    /// Desistiram da resposta que ele preparava.
    Desiste,
    Segue,
}

/// O que acontece quando uma resposta acaba.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Acabou {
    /// Outra já entrou no lugar dela.
    Trocada,
    Livre,
    Proximo(u64, Chamado),
}

#[derive(Default)]
pub(crate) struct Vez {
    numero: u64,
    respondendo: Option<(u64, String)>,
    parar: Option<AbortHandle>,
    fila: VecDeque<Chamado>,
    fala: Option<FalaDoAgente>,
}

impl Vez {
    pub fn pensando(&self) -> bool {
        self.respondendo.is_some()
    }

    fn nova(&mut self, pessoa: &str) -> u64 {
        self.numero += 1;
        self.respondendo = Some((self.numero, pessoa.to_string()));
        self.numero
    }

    /// Volta o número da resposta a começar; `None` se o chamado ficou na fila. Quem chama de
    /// novo enquanto é respondido está corrigindo: a resposta antiga para e a nova entra.
    pub fn chamar(&mut self, c: Chamado) -> Option<(u64, Chamado)> {
        match &self.respondendo {
            Some((_, pessoa)) if *pessoa != c.pessoa => {
                self.fila.retain(|f| f.pessoa != c.pessoa);
                if self.fila.len() == MAX_FILA {
                    self.fila.pop_front();
                }
                self.fila.push_back(c);
                None
            }
            _ => {
                if let Some(p) = self.parar.take() {
                    p.abort();
                }
                Some((self.nova(&c.pessoa), c))
            }
        }
    }

    /// A tarefa da resposta `numero` começou; se ela já foi trocada, para.
    pub fn comecou(&mut self, numero: u64, parar: AbortHandle) {
        if self.respondendo.as_ref().is_some_and(|r| r.0 == numero) {
            self.parar = Some(parar);
        } else {
            parar.abort();
        }
    }

    pub fn acabou(&mut self, numero: u64) -> Acabou {
        if self.respondendo.as_ref().is_none_or(|r| r.0 != numero) {
            return Acabou::Trocada;
        }
        self.respondendo = None;
        self.parar = None;
        match self.fila.pop_front() {
            Some(c) => Acabou::Proximo(self.nova(&c.pessoa), c),
            None => Acabou::Livre,
        }
    }

    /// Larga a resposta em andamento e a fila. Volta `true` se havia uma.
    pub fn desistir(&mut self) -> bool {
        if let Some(p) = self.parar.take() {
            p.abort();
        }
        self.fila.clear();
        self.respondendo.take().is_some()
    }

    /// A resposta foi para a sala e a voz dela dura `dura`.
    pub fn falou(&mut self, texto: &str, dura: Duration, agora: Instant) {
        self.numero += 1;
        self.fala = Some(FalaDoAgente {
            numero: self.numero,
            texto: texto.to_string(),
            ate: agora + dura,
            baixa: false,
        });
    }

    /// Quanto falta para a voz dele terminar.
    pub fn falta(&self, agora: Instant) -> Option<Duration> {
        let falta = self.fala.as_ref()?.ate.saturating_duration_since(agora);
        (!falta.is_zero()).then_some(falta)
    }

    /// Há voz na sala. Volta o número da fala do agente se é hora de baixar o volume dela.
    pub fn alguem_falou(&mut self, agora: Instant) -> Option<u64> {
        let f = self.fala.as_mut().filter(|f| f.ate > agora && !f.baixa)?;
        f.baixa = true;
        Some(f.numero)
    }

    /// Ninguém disse nada de útil: a fala `numero` volta ao volume normal?
    pub fn voltar(&mut self, numero: u64) -> bool {
        self.fala
            .as_mut()
            .filter(|f| f.numero == numero)
            .is_some_and(|f| std::mem::take(&mut f.baixa))
    }

    /// Alguém disse `texto`; `agente` é o nome pelo qual ele é chamado.
    pub fn ouviu(&mut self, texto: &str, agente: &str, agora: Instant) -> Ouviu {
        let falando = self.falta(agora).is_some();
        let dele = palavras(agente);
        let ditas = palavras(texto);
        let resto: Vec<String> = ditas
            .iter()
            .filter(|p| !dele.contains(p))
            .cloned()
            .collect();
        let chamou = resto.len() < ditas.len();
        let resto = resto.join(" ");
        if let Some(f) = self.fala.as_mut().filter(|f| agora < f.ate + ECO) {
            if falando {
                let reacao = reacao(&resto, &f.texto, true);
                if reacao != Reacao::Nada {
                    f.ate = agora;
                    let pediu_silencio = intencao(&resto) != Intencao::Fala;
                    if pediu_silencio {
                        self.desistir();
                    }
                    return Ouviu::Cala { pediu_silencio };
                }
                if std::mem::take(&mut f.baixa) {
                    return Ouviu::Volta;
                }
            }
            if sem_eco(texto, &f.texto).is_empty() {
                return Ouviu::Ignora;
            }
        }
        if chamou && intencao(&resto) != Intencao::Fala {
            return if self.desistir() {
                Ouviu::Desiste
            } else {
                Ouviu::Ignora
            };
        }
        Ouviu::Segue
    }
}

/// Quanto dura a voz: pelo cabeçalho, se é WAV; senão, pelo tamanho do texto.
pub(crate) fn duracao(audio: &[u8], texto: &str) -> Duration {
    const CABECALHO: usize = 44;
    const LETRAS_POR_SEGUNDO: f64 = 15.0;
    let por_segundo = audio
        .starts_with(b"RIFF")
        .then(|| audio.get(28..32)?.try_into().ok())
        .flatten()
        .map_or(0, u32::from_le_bytes);
    let segundos = if por_segundo > 0 {
        audio.len().saturating_sub(CABECALHO) as f64 / f64::from(por_segundo)
    } else {
        texto.chars().count() as f64 / LETRAS_POR_SEGUNDO
    };
    // Um cabeçalho estragado não pode prender a vez da sala.
    Duration::from_secs_f64(segundos.min(60.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DITO: &str = "O contrato termina na sexta e a multa é de dez por cento.";

    fn chamado(pessoa: &str, pergunta: &str) -> Chamado {
        Chamado {
            pessoa: pessoa.into(),
            nome: pessoa.to_uppercase(),
            pergunta: pergunta.into(),
        }
    }

    fn falando() -> (Vez, Instant) {
        let (mut v, agora) = (Vez::default(), Instant::now());
        v.falou(DITO, Duration::from_secs(5), agora);
        (v, agora)
    }

    #[test]
    fn segundo_chamado_espera_e_o_da_mesma_pessoa_corrige() {
        let mut v = Vez::default();
        let (um, _) = v.chamar(chamado("ana", "qual o prazo?")).unwrap();
        assert_eq!(v.chamar(chamado("bia", "e a multa?")), None);
        let (dois, _) = v.chamar(chamado("ana", "do outro contrato")).unwrap();
        assert_eq!(v.acabou(um), Acabou::Trocada);
        assert!(v.pensando());
        let Acabou::Proximo(tres, c) = v.acabou(dois) else {
            panic!("a fila devia andar");
        };
        assert_eq!(c.pessoa, "bia");
        assert_eq!(v.acabou(tres), Acabou::Livre);
        assert!(!v.pensando());
    }

    #[test]
    fn fila_cheia_larga_o_mais_antigo() {
        let mut v = Vez::default();
        let (n, _) = v.chamar(chamado("ana", "a")).unwrap();
        for p in ["b", "c", "d", "e"] {
            v.chamar(chamado(p, "x"));
        }
        assert!(matches!(v.acabou(n), Acabou::Proximo(_, c) if c.pessoa == "c"));
    }

    #[test]
    fn o_que_cala_o_agente_falando() {
        for (texto, esperado) in [
            (
                "Para.",
                Ouviu::Cala {
                    pediu_silencio: true,
                },
            ),
            (
                "Zylos, chega",
                Ouviu::Cala {
                    pediu_silencio: true,
                },
            ),
            (
                "É o outro contrato.",
                Ouviu::Cala {
                    pediu_silencio: false,
                },
            ),
            ("Aham.", Ouviu::Volta),
            ("o contrato termina na sexta", Ouviu::Volta),
        ] {
            let (mut v, agora) = falando();
            assert!(v.alguem_falou(agora).is_some());
            assert_eq!(v.alguem_falou(agora), None, "só avisa uma vez");
            assert_eq!(v.ouviu(texto, "zylos", agora), esperado, "{texto}");
            let calou = matches!(esperado, Ouviu::Cala { .. });
            assert_eq!(v.falta(agora).is_none(), calou, "{texto}");
        }
    }

    #[test]
    fn eco_atrasado_nao_vira_chamado() {
        let (mut v, agora) = falando();
        let depois = agora + Duration::from_secs(6);
        assert_eq!(
            v.ouviu("a multa é de dez por cento", "zylos", depois),
            Ouviu::Ignora
        );
        assert_eq!(v.ouviu("qual é o foro?", "zylos", depois), Ouviu::Segue);
    }

    #[test]
    fn desistir_pelo_nome_enquanto_ele_pensa() {
        let (mut v, agora) = (Vez::default(), Instant::now());
        v.chamar(chamado("ana", "qual o prazo?"));
        assert_eq!(v.ouviu("deixa pra lá", "zylos", agora), Ouviu::Segue);
        assert!(v.pensando());
        assert_eq!(
            v.ouviu("Zylos, deixa pra lá.", "zylos", agora),
            Ouviu::Desiste
        );
        assert!(!v.pensando());
        assert_eq!(v.ouviu("Zylos, para.", "zylos", agora), Ouviu::Ignora);
    }

    #[test]
    fn volume_volta_so_para_a_mesma_fala() {
        let (mut v, agora) = falando();
        let n = v.alguem_falou(agora).unwrap();
        v.falou("outra", Duration::from_secs(5), agora);
        assert!(!v.voltar(n));
        let n = v.alguem_falou(agora).unwrap();
        assert!(v.voltar(n));
        assert!(!v.voltar(n));
    }

    #[test]
    fn duracao_pelo_cabecalho_ou_pelo_texto() {
        let wav = crate::sala_escuta::wav(&[0i16; 32_000]);
        assert_eq!(duracao(&wav, ""), Duration::from_secs(2));
        assert_eq!(duracao(b"ID3", &"a".repeat(30)), Duration::from_secs(2));
    }
}
