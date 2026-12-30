//! Vários pedidos ao mesmo tempo num motor só. O motor fica numa linha de execução,
//! em [`rodar`], e cada pedido fala com ele por um [`Remoto`], que é um [`Gerador`] como
//! outro qualquer. A cada passada, a fila junta as palavras que os pedidos em andamento
//! querem escrever, e os pesos saem da RAM uma vez para todos.
//!
//! Ler um pedido ainda ocupa o motor até o fim; entre uma leitura e outra, quem já está
//! escrevendo avança uma palavra.

use crate::servidor::{ErroServidor, Gerador};
use serde_json::Value;
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// Sem pedido por este tempo, o motor está parado.
const PARADO: Duration = Duration::from_secs(600);
/// Quanto a passada espera por quem está escolhendo a próxima palavra. Uma passada leva
/// uns 200 ms; escolher a palavra, uns poucos.
const JUNTAR: Duration = Duration::from_millis(10);

/// O que o motor diz depois de ler ou de escrever.
#[derive(Default)]
pub(crate) struct Passo {
    logits: Vec<f32>,
    vaga: usize,
    reaproveitadas: usize,
    rascunho: (u64, u64),
}

type Resposta = Sender<Result<Passo, ErroServidor>>;
type Tarefa = Box<dyn FnOnce(&mut dyn Gerador) + Send>;

/// Recado de uma conexão ao motor.
pub(crate) enum Recado {
    Comecar(Option<String>, Vec<u32>, Resposta),
    Avancar(usize, u32, Resposta),
    /// Vaga, dono e nome da conversa.
    Terminar(usize, String, Option<String>, Resposta),
    /// O pedido desta vaga acabou.
    Soltar(usize),
    /// Dono e nome da conversa.
    Esquecer(String, Option<String>, Resposta),
    /// O que não depende de vaga.
    Outro(Tarefa),
    /// Uma conexão acabou.
    Fechou,
}

fn parou() -> ErroServidor {
    ErroServidor::Motor("o motor parou".into())
}

/// O motor visto por um pedido.
pub(crate) struct Remoto<'a> {
    canal: &'a Sender<Recado>,
    vaga: Option<usize>,
    reaproveitadas: usize,
    rascunho: (u64, u64),
}

impl<'a> Remoto<'a> {
    pub(crate) fn novo(canal: &'a Sender<Recado>) -> Self {
        Self {
            canal,
            vaga: None,
            reaproveitadas: 0,
            rascunho: (0, 0),
        }
    }

    fn pedir(&self, recado: impl FnOnce(Resposta) -> Recado) -> Result<Passo, ErroServidor> {
        let (envia, recebe) = mpsc::channel();
        self.canal.send(recado(envia)).map_err(|_| parou())?;
        recebe.recv().map_err(|_| parou())?
    }

    fn soltar_vaga(&mut self) {
        if let Some(vaga) = self.vaga.take() {
            let _ = self.canal.send(Recado::Soltar(vaga));
        }
    }
}

impl Drop for Remoto<'_> {
    fn drop(&mut self) {
        self.soltar_vaga();
    }
}

impl Gerador for Remoto<'_> {
    fn comecar(&mut self, dono: Option<&str>, tokens: &[u32]) -> Result<Vec<f32>, ErroServidor> {
        self.soltar_vaga();
        let (dono, tokens) = (dono.map(str::to_string), tokens.to_vec());
        let p = self.pedir(|r| Recado::Comecar(dono, tokens, r))?;
        self.vaga = Some(p.vaga);
        self.reaproveitadas = p.reaproveitadas;
        self.rascunho = p.rascunho;
        Ok(p.logits)
    }

    fn avancar(&mut self, token: u32) -> Result<Vec<f32>, ErroServidor> {
        let vaga = self.vaga.ok_or_else(parou)?;
        let p = self.pedir(|r| Recado::Avancar(vaga, token, r))?;
        self.rascunho = p.rascunho;
        Ok(p.logits)
    }

    fn terminar(&mut self, dono: &str, conversa: Option<&str>) {
        let Some(vaga) = self.vaga else {
            return;
        };
        let (dono, conversa) = (dono.to_string(), conversa.map(str::to_string));
        if let Ok(p) = self.pedir(|r| Recado::Terminar(vaga, dono, conversa, r)) {
            self.rascunho = p.rascunho;
        }
    }

    fn esquecer(&mut self, dono: &str, conversa: Option<&str>) -> Result<(), ErroServidor> {
        let (dono, conversa) = (dono.to_string(), conversa.map(str::to_string));
        self.pedir(|r| Recado::Esquecer(dono, conversa, r))
            .map(drop)
    }

    fn descansar(&mut self) {
        let _ = self.pedir(|r| {
            Recado::Outro(Box::new(move |g| {
                g.descansar();
                let _ = r.send(Ok(Passo::default()));
            }))
        });
    }

    fn conversas_no_ssd(&self) -> Value {
        let (envia, recebe) = mpsc::channel();
        let tarefa: Tarefa = Box::new(move |g| {
            let _ = envia.send(g.conversas_no_ssd());
        });
        let _ = self.canal.send(Recado::Outro(tarefa));
        recebe.recv().unwrap_or(Value::Null)
    }

    fn reaproveitadas(&self) -> usize {
        self.reaproveitadas
    }

    fn rascunho(&self) -> (u64, u64) {
        self.rascunho
    }
}

/// Uma vaga ocupada.
struct Vaga {
    dono: Option<String>,
    /// O dono mandou esquecer: o fim desta conversa não fica guardado.
    esquecida: bool,
}

struct Fila<'g> {
    gerador: &'g mut dyn Gerador,
    vagas: Vec<Option<Vaga>>,
    /// Pedidos que ainda não foram lidos, por ordem de chegada.
    esperando: VecDeque<(Option<String>, Vec<u32>, Resposta)>,
    /// Palavras para a próxima passada.
    prontas: Vec<(usize, u32, Resposta)>,
}

impl Fila<'_> {
    fn receber(&mut self, recado: Recado) {
        match recado {
            Recado::Comecar(dono, tokens, r) => self.esperando.push_back((dono, tokens, r)),
            Recado::Avancar(vaga, token, r) => self.prontas.push((vaga, token, r)),
            Recado::Terminar(vaga, dono, conversa, r) => {
                let esquecida = self.vagas[vaga].as_ref().is_none_or(|v| v.esquecida);
                self.gerador.trocar(vaga);
                if !esquecida {
                    self.gerador.terminar(&dono, conversa.as_deref());
                }
                let _ = r.send(Ok(self.passo(vaga, Vec::new())));
            }
            Recado::Soltar(vaga) => {
                self.gerador.trocar(vaga);
                self.gerador.soltar();
                self.vagas[vaga] = None;
            }
            Recado::Esquecer(dono, conversa, r) => {
                for v in self.vagas.iter_mut().flatten() {
                    v.esquecida |= v.dono.as_deref() == Some(dono.as_str());
                }
                let feito = self.gerador.esquecer(&dono, conversa.as_deref());
                let _ = r.send(feito.map(|()| Passo::default()));
            }
            Recado::Outro(tarefa) => tarefa(self.gerador),
            Recado::Fechou => {}
        }
    }

    /// Resposta sobre a conversa atual.
    fn passo(&self, vaga: usize, logits: Vec<f32>) -> Passo {
        Passo {
            logits,
            vaga,
            reaproveitadas: self.gerador.reaproveitadas(),
            rascunho: self.gerador.rascunho(),
        }
    }

    fn ocupadas(&self) -> usize {
        self.vagas.iter().flatten().count()
    }

    fn pode_ler(&self) -> bool {
        !self.esperando.is_empty() && self.ocupadas() < self.vagas.len()
    }

    /// Lê o pedido que espera há mais tempo, se houver vaga.
    fn ler_um(&mut self) {
        let Some(vaga) = self.vagas.iter().position(Option::is_none) else {
            return;
        };
        let Some((dono, tokens, r)) = self.esperando.pop_front() else {
            return;
        };
        self.gerador.trocar(vaga);
        let lido = self.gerador.comecar(dono.as_deref(), &tokens);
        let passo = lido.map(|logits| self.passo(vaga, logits));
        let deu_certo = passo.is_ok();
        // Quem desistiu no meio da leitura não vai soltar a vaga.
        if r.send(passo).is_ok() && deu_certo {
            self.vagas[vaga] = Some(Vaga {
                dono,
                esquecida: false,
            });
        } else {
            self.gerador.soltar();
        }
    }

    /// Escreve numa passada só as palavras prontas.
    fn escrever(&mut self) {
        let prontas = std::mem::take(&mut self.prontas);
        let pedidos: Vec<(usize, u32)> = prontas.iter().map(|&(v, t, _)| (v, t)).collect();
        match self.gerador.avancar_varias(&pedidos) {
            Ok(logits) => {
                for ((vaga, _, r), logits) in prontas.into_iter().zip(logits) {
                    self.gerador.trocar(vaga);
                    let _ = r.send(Ok(self.passo(vaga, logits)));
                }
            }
            Err(e) => {
                for (_, _, r) in prontas {
                    let _ = r.send(Err(e.clone()));
                }
            }
        }
    }
}

/// Atende os recados até a última conexão acabar e o canal fechar, chamando `fechou` a
/// cada conexão que acaba. Depois de [`PARADO`] sem pedido, o gerador descansa uma vez.
pub(crate) fn rodar(
    gerador: &mut dyn Gerador,
    recados: &Receiver<Recado>,
    mut fechou: impl FnMut(),
) {
    let vagas = gerador.vagas().max(1);
    let mut fila = Fila {
        gerador,
        vagas: std::iter::repeat_with(|| None).take(vagas).collect(),
        esperando: VecDeque::new(),
        prontas: Vec::new(),
    };
    let mut descansou = true;
    loop {
        // Desde quando há o que fazer, à espera de quem está escolhendo a palavra.
        let mut desde = None;
        loop {
            let ha_trabalho = !fila.prontas.is_empty() || fila.pode_ler();
            let espera = if !ha_trabalho {
                PARADO
            } else if fila.prontas.len() >= fila.ocupadas() {
                Duration::ZERO
            } else {
                JUNTAR.saturating_sub(desde.get_or_insert_with(Instant::now).elapsed())
            };
            match recados.recv_timeout(espera) {
                Ok(recado) => {
                    descansou = false;
                    let acabou = matches!(recado, Recado::Fechou);
                    fila.receber(recado);
                    if acabou {
                        fechou();
                    }
                }
                Err(RecvTimeoutError::Timeout) if ha_trabalho => break,
                Err(RecvTimeoutError::Timeout) => {
                    if !descansou && fila.ocupadas() == 0 {
                        fila.gerador.descansar();
                        descansou = true;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        if !fila.prontas.is_empty() {
            fila.escrever();
        }
        if fila.pode_ler() {
            fila.ler_um();
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Motor de mentira: a palavra seguinte é a soma das que a conversa já tem.
    struct Falso {
        vagas: Vec<Vec<u32>>,
        atual: usize,
        passadas: Vec<usize>,
        guardadas: Vec<String>,
    }

    impl Falso {
        fn novo(n: usize) -> Self {
            Self {
                vagas: vec![Vec::new(); n],
                atual: 0,
                passadas: Vec::new(),
                guardadas: Vec::new(),
            }
        }

        fn soma(&self) -> Vec<f32> {
            vec![self.vagas[self.atual].iter().sum::<u32>() as f32]
        }
    }

    impl Gerador for Falso {
        fn comecar(&mut self, _: Option<&str>, tokens: &[u32]) -> Result<Vec<f32>, ErroServidor> {
            assert!(self.vagas[self.atual].is_empty(), "vaga ocupada");
            if tokens.is_empty() {
                return Err(ErroServidor::Pedido("vazia".into()));
            }
            self.vagas[self.atual] = tokens.to_vec();
            Ok(self.soma())
        }
        fn avancar(&mut self, token: u32) -> Result<Vec<f32>, ErroServidor> {
            self.vagas[self.atual].push(token);
            Ok(self.soma())
        }
        fn terminar(&mut self, dono: &str, _: Option<&str>) {
            self.guardadas.push(dono.into());
        }
        fn esquecer(&mut self, _: &str, _: Option<&str>) -> Result<(), ErroServidor> {
            Ok(())
        }
        fn vagas(&self) -> usize {
            self.vagas.len()
        }
        fn trocar(&mut self, vaga: usize) {
            self.atual = vaga;
        }
        fn soltar(&mut self) {
            self.vagas[self.atual].clear();
        }
        fn avancar_varias(
            &mut self,
            pedidos: &[(usize, u32)],
        ) -> Result<Vec<Vec<f32>>, ErroServidor> {
            self.passadas.push(pedidos.len());
            pedidos
                .iter()
                .map(|&(vaga, token)| {
                    self.trocar(vaga);
                    self.avancar(token)
                })
                .collect()
        }
    }

    /// Roda a fila com `n` vagas enquanto `f` usa o canal.
    fn com_fila(n: usize, f: impl FnOnce(Sender<Recado>) + Send) -> Falso {
        let mut falso = Falso::novo(n);
        let (canal, recados) = mpsc::channel();
        std::thread::scope(|s| {
            s.spawn(move || f(canal));
            rodar(&mut falso, &recados, || {});
        });
        falso
    }

    #[test]
    fn mais_pedidos_que_vagas_e_cada_um_com_a_sua_conta() {
        let falso = com_fila(3, |canal| {
            std::thread::scope(|s| {
                for i in 1..=8u32 {
                    let canal = canal.clone();
                    s.spawn(move || {
                        let mut g = Remoto::novo(&canal);
                        let mut soma = i as f32;
                        assert_eq!(g.comecar(None, &[i]).unwrap(), [soma]);
                        for _ in 0..20 {
                            soma += i as f32;
                            assert_eq!(g.avancar(i).unwrap(), [soma]);
                        }
                    });
                }
            });
        });
        assert_eq!(falso.passadas.iter().sum::<usize>(), 8 * 20);
        assert!(falso.passadas.iter().all(|&n| n <= 3));
        assert!(falso.vagas.iter().all(Vec::is_empty), "vaga não solta");
    }

    #[test]
    fn quem_esta_escrevendo_ao_mesmo_tempo_divide_a_passada() {
        let falso = com_fila(2, |canal| {
            let (mut a, mut b) = (Remoto::novo(&canal), Remoto::novo(&canal));
            a.comecar(None, &[1]).unwrap();
            b.comecar(None, &[2]).unwrap();
            std::thread::scope(|s| {
                for g in [&mut a, &mut b] {
                    s.spawn(|| (0..50).for_each(|_| drop(g.avancar(1).unwrap())));
                }
            });
        });
        let juntas = falso.passadas.iter().filter(|&&n| n == 2).count();
        assert!(juntas > 25, "só {juntas} passadas com as duas");
    }

    #[test]
    fn esquecer_no_meio_da_resposta_nao_guarda_o_fim_dela() {
        let falso = com_fila(2, |canal| {
            let (mut ana, mut bia) = (Remoto::novo(&canal), Remoto::novo(&canal));
            ana.comecar(Some("ana"), &[1]).unwrap();
            bia.comecar(Some("bia"), &[1]).unwrap();
            Remoto::novo(&canal).esquecer("ana", None).unwrap();
            ana.terminar("ana", None);
            bia.terminar("bia", None);
        });
        assert_eq!(falso.guardadas, ["bia"]);
    }

    #[test]
    fn pedido_que_falha_devolve_a_vaga() {
        com_fila(1, |canal| {
            let mut g = Remoto::novo(&canal);
            assert!(g.comecar(None, &[]).is_err());
            assert!(g.avancar(1).is_err());
            assert_eq!(Remoto::novo(&canal).comecar(None, &[7]).unwrap(), [7.0]);
        });
    }
}
