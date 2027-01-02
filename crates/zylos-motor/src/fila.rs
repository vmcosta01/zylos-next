//! Vários pedidos ao mesmo tempo num motor só. O motor fica numa linha de execução,
//! em `rodar`, e cada pedido fala com ele por um `Remoto`, que é um [`Gerador`] como
//! outro qualquer. A cada passada, a fila junta as palavras que os pedidos em andamento
//! querem escrever, e os pesos saem da RAM uma vez para todos.
//!
//! Os pedidos são lidos em partes, que se alternam com a escrita: enquanto há quem leia e
//! quem escreva, cada lado fica com metade do tempo.

use crate::leitura::BLOCO_PADRAO;
use crate::medidor::guardar;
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

/// Quanto uma parte da leitura pode levar quando outra conversa está escrevendo ou lendo:
/// quem escreve espera no máximo 1 s, com folga. Partes maiores rendem um pouco mais.
const ESPERA: Duration = Duration::from_millis(800);
/// Palavras por parte enquanto o ritmo desta máquina não foi medido.
const PARTE_INICIAL: usize = 8;
const PARTE_MINIMA: usize = 4;
/// Partes lembradas para saber o ritmo.
const AMOSTRAS: usize = 4;
/// Um pedido que começa com estas tantas palavras de outro do mesmo dono, que está sendo
/// lido, espera por ele para aproveitar o que ficar guardado.
const COMUNS: usize = 64;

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

    fn soltar_placa(&mut self) {
        let _ = self.pedir(|r| {
            Recado::Outro(Box::new(move |g| {
                g.soltar_placa();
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

/// Um pedido que o motor ainda não leu até o fim.
struct ALer {
    dono: Option<String>,
    tokens: Vec<u32>,
    resposta: Resposta,
    comecou: bool,
    /// O dono mandou esquecer antes de a leitura acabar.
    esquecido: bool,
}

impl ALer {
    /// Se vale mais esperar a leitura de `outro` do que ler as mesmas palavras.
    fn espera_por(&self, outro: &Self) -> bool {
        !self.comecou
            && outro.comecou
            && self.dono.is_some()
            && self.dono == outro.dono
            && self.tokens.len() > COMUNS
            && outro.tokens.starts_with(&self.tokens[..COMUNS])
    }
}

/// Uma vaga ocupada.
struct Vaga {
    dono: Option<String>,
    /// O dono mandou esquecer: o fim desta conversa não fica guardado.
    esquecida: bool,
}

/// O ritmo da leitura, medido nas últimas partes.
#[derive(Default)]
struct Ritmo {
    /// Segundos por palavra.
    amostras: VecDeque<f64>,
    /// Palavras pedidas na última parte medida.
    ultima: usize,
}

impl Ritmo {
    /// Um resto curto custa mais por palavra e não conta.
    fn anotar(&mut self, pedidas: usize, lidas: usize, tempo: Duration) {
        if lidas == 0 || lidas * 2 < pedidas {
            return;
        }
        let por_palavra = tempo.as_secs_f64() / lidas as f64;
        guardar(&mut self.amostras, por_palavra, AMOSTRAS);
        self.ultima = pedidas;
    }

    /// Quantas palavras cabem em [`ESPERA`] no pior ritmo recente, sem passar do dobro da
    /// última parte.
    fn parte(&self) -> usize {
        let Some(pior) = self.amostras.iter().copied().reduce(f64::max) else {
            return PARTE_INICIAL;
        };
        // Ritmo zero dá infinito, que vira o maior `usize`.
        let cabem = (ESPERA.as_secs_f64() / pior) as usize;
        cabem
            .min(self.ultima.saturating_mul(2))
            .clamp(PARTE_MINIMA, BLOCO_PADRAO)
    }
}

struct Fila<'g> {
    gerador: &'g mut dyn Gerador,
    vagas: Vec<Option<Vaga>>,
    /// Pedidos à espera de vaga, por ordem de chegada.
    esperando: VecDeque<ALer>,
    /// Vagas cujo pedido está sendo lido, na ordem da vez.
    lendo: VecDeque<(usize, ALer)>,
    /// Até quando a vez é de quem escreve.
    vez_da_escrita: Instant,
    /// Palavras para a próxima passada.
    prontas: Vec<(usize, u32, Resposta)>,
    ritmo: Ritmo,
}

impl Fila<'_> {
    fn receber(&mut self, recado: Recado) {
        match recado {
            Recado::Comecar(dono, tokens, resposta) => self.esperando.push_back(ALer {
                dono,
                tokens,
                resposta,
                comecou: false,
                esquecido: false,
            }),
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
                let lendo = self.lendo.iter_mut().map(|(_, p)| p);
                for p in lendo.chain(&mut self.esperando) {
                    if p.dono.as_deref() == Some(dono.as_str()) {
                        // Sem dono, a leitura não guarda nada no caminho.
                        p.dono = None;
                        p.esquecido = true;
                    }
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

    /// Quantas conversas já foram lidas e estão escrevendo.
    fn escrevendo(&self) -> usize {
        self.vagas.iter().flatten().count() - self.lendo.len()
    }

    /// Dá as vagas livres a quem espera há mais tempo.
    fn dar_vagas(&mut self) {
        for (i, vaga) in self.vagas.iter_mut().enumerate() {
            if vaga.is_none() {
                let Some(pedido) = self.esperando.pop_front() else {
                    return;
                };
                *vaga = Some(Vaga {
                    dono: pedido.dono.clone(),
                    esquecida: pedido.esquecido,
                });
                self.lendo.push_back((i, pedido));
            }
        }
    }

    /// Lê uma parte do pedido da vez.
    fn ler_um(&mut self) {
        let livre = |(_, p): &(usize, ALer)| !self.lendo.iter().any(|(_, o)| p.espera_por(o));
        let Some(da_vez) = self.lendo.iter().position(livre) else {
            return;
        };
        let sozinha = self.lendo.len() == 1 && self.escrevendo() == 0;
        let max = if sozinha {
            BLOCO_PADRAO
        } else {
            self.ritmo.parte()
        };
        let Some((vaga, mut pedido)) = self.lendo.remove(da_vez) else {
            return;
        };
        // A primeira parte pode trazer a conversa do SSD, que não é ritmo de leitura.
        let medir = pedido.comecou && !sozinha;
        pedido.comecou = true;
        let inicio = Instant::now();
        self.gerador.trocar(vaga);
        let lido = self
            .gerador
            .ler_parte(pedido.dono.as_deref(), &pedido.tokens, max);
        let tempo = inicio.elapsed();
        self.vez_da_escrita = Instant::now() + tempo;
        if medir && lido.is_ok() {
            self.ritmo.anotar(max, self.gerador.lidas_na_parte(), tempo);
        }
        let passo = match lido {
            Ok(None) => return self.lendo.push_back((vaga, pedido)),
            Ok(Some(logits)) => Ok(self.passo(vaga, logits)),
            Err(e) => {
                self.gerador.soltar();
                self.vagas[vaga] = None;
                Err(e)
            }
        };
        let _ = pedido.resposta.send(passo);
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
        lendo: VecDeque::new(),
        vez_da_escrita: Instant::now(),
        prontas: Vec::new(),
        ritmo: Ritmo::default(),
    };
    let mut descansou = true;
    loop {
        fila.dar_vagas();
        // Desde quando há o que fazer, à espera de quem está escolhendo a palavra.
        let mut desde = None;
        loop {
            let ha_trabalho = !fila.prontas.is_empty() || !fila.lendo.is_empty();
            let espera = if !ha_trabalho {
                PARADO
            } else if fila.prontas.len() >= fila.escrevendo() {
                Duration::ZERO
            } else {
                JUNTAR.saturating_sub(desde.get_or_insert_with(Instant::now).elapsed())
            };
            match recados.recv_timeout(espera) {
                Ok(recado) => {
                    descansou = false;
                    let acabou = matches!(recado, Recado::Fechou);
                    fila.receber(recado);
                    fila.dar_vagas();
                    if acabou {
                        fechou();
                    }
                }
                Err(RecvTimeoutError::Timeout) if ha_trabalho => break,
                Err(RecvTimeoutError::Timeout) => {
                    if !descansou && fila.escrevendo() == 0 {
                        fila.gerador.descansar();
                        descansou = true;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        let escreveu = !fila.prontas.is_empty();
        if escreveu {
            fila.escrever();
        }
        if !escreveu || Instant::now() >= fila.vez_da_escrita {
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
        /// Palavras lidas em cada parte, e zero em cada passada de escrita.
        ordem: Vec<usize>,
        /// A vaga de cada parte lida.
        vagas_lidas: Vec<usize>,
    }

    impl Falso {
        fn novo(n: usize) -> Self {
            Self {
                vagas: vec![Vec::new(); n],
                atual: 0,
                passadas: Vec::new(),
                guardadas: Vec::new(),
                ordem: Vec::new(),
                vagas_lidas: Vec::new(),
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
        fn ler_parte(
            &mut self,
            dono: Option<&str>,
            tokens: &[u32],
            max: usize,
        ) -> Result<Option<Vec<f32>>, ErroServidor> {
            if tokens.is_empty() {
                return self.comecar(dono, tokens).map(Some);
            }
            let lidas = self.vagas[self.atual].len();
            let ate = tokens.len().min(lidas + max);
            self.ordem.push(ate - lidas);
            self.vagas_lidas.push(self.atual);
            // Ler demora, para haver uma vez da escrita.
            std::thread::sleep(Duration::from_millis(2));
            self.vagas[self.atual].extend(&tokens[lidas..ate]);
            Ok((ate == tokens.len()).then(|| self.soma()))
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
        fn lidas_na_parte(&self) -> usize {
            self.ordem.last().copied().unwrap_or(0)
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
            self.ordem.push(0);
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
    fn esquecer_alcanca_o_pedido_que_ainda_espera_vaga() {
        let falso = com_fila(1, |canal| {
            let mut a = Remoto::novo(&canal);
            a.comecar(None, &[1]).unwrap();
            let (envia, recebe) = mpsc::channel();
            let pedido = Recado::Comecar(Some("ana".into()), vec![2], envia);
            canal.send(pedido).unwrap();
            Remoto::novo(&canal).esquecer("ana", None).unwrap();
            drop(a);
            let vaga = recebe.recv().unwrap().unwrap().vaga;
            let mut b = Remoto::novo(&canal);
            b.vaga = Some(vaga);
            b.terminar("ana", None);
        });
        assert!(falso.guardadas.is_empty());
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
    fn pedido_longo_nao_para_quem_escreve() {
        let falso = com_fila(2, |canal| {
            let mut a = Remoto::novo(&canal);
            a.comecar(None, &[1]).unwrap();
            std::thread::scope(|s| {
                let leitura = s.spawn(|| Remoto::novo(&canal).comecar(None, &[1; 2000]).unwrap());
                while !leitura.is_finished() {
                    a.avancar(1).unwrap();
                }
            });
        });
        let primeira = falso.ordem.iter().position(|&n| n > 1).unwrap();
        let ultima = falso.ordem.iter().rposition(|&n| n > 1).unwrap();
        // Quantas palavras cabem no meio depende da máquina; lida de uma vez, nenhuma.
        let escreveu = falso.ordem[primeira..ultima].contains(&0);
        assert!(escreveu, "a escrita parou durante a leitura");
    }

    #[test]
    fn comeco_igual_do_mesmo_dono_e_lido_um_de_cada_vez() {
        let ler = |donos: [&'static str; 2]| {
            com_fila(3, |canal| {
                // Segura o motor até os dois pedidos estarem na fila.
                let (solta, espera) = mpsc::channel::<()>();
                let parado = Recado::Outro(Box::new(move |_| espera.recv().unwrap()));
                canal.send(parado).unwrap();
                let (envia, recebe) = mpsc::channel();
                for (dono, fim) in donos.into_iter().zip([1, 2]) {
                    let mut tokens = vec![0; 100];
                    tokens.push(fim);
                    let dono = Some(dono.to_string());
                    let recado = Recado::Comecar(dono, tokens, envia.clone());
                    canal.send(recado).unwrap();
                }
                solta.send(()).unwrap();
                recebe.recv().unwrap().unwrap();
                recebe.recv().unwrap().unwrap();
            })
        };
        // Outro dono não aproveita nada, então os dois andam juntos.
        assert_eq!(ler(["ana", "bia"]).vagas_lidas[..4], [0, 1, 0, 1]);
        // O segundo só começa depois do primeiro.
        let vagas = ler(["ana", "ana"]).vagas_lidas;
        assert!(vagas.contains(&1) && vagas.is_sorted(), "{vagas:?}");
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

    /// A primeira parte pode trazer a conversa do SSD, e a de quem lê sozinho não faz
    /// ninguém esperar: nenhuma das duas diz o ritmo.
    #[test]
    fn so_mede_o_ritmo_de_parte_seguinte_com_outra_conversa() {
        let mut falso = Falso::novo(2);
        let (resposta, _fim) = std::sync::mpsc::channel();
        let pedido = |vaga| {
            let pedido = ALer {
                dono: None,
                tokens: (0..2000).map(|t| t + 5000 * vaga as u32).collect(),
                resposta: resposta.clone(),
                comecou: false,
                esquecido: false,
            };
            (vaga, pedido)
        };
        let vaga = || {
            Some(Vaga {
                dono: None,
                esquecida: false,
            })
        };
        let mut fila = Fila {
            gerador: &mut falso,
            vagas: vec![vaga(), None],
            esperando: VecDeque::new(),
            lendo: [pedido(0)].into(),
            vez_da_escrita: Instant::now(),
            prontas: Vec::new(),
            ritmo: Ritmo::default(),
        };
        let mut medidas = |outra: Option<(usize, ALer)>| {
            if outra.is_some() {
                fila.vagas[1] = vaga();
            }
            fila.lendo.extend(outra);
            fila.ler_um();
            fila.ritmo.amostras.len()
        };
        assert_eq!(medidas(None), 0, "sozinha");
        assert_eq!(medidas(None), 0, "sozinha");
        assert_eq!(medidas(Some(pedido(1))), 1, "a 0 já tinha começado");
        assert_eq!(medidas(None), 1, "a primeira parte da 1");
        assert_eq!(medidas(None), 2);
    }

    #[test]
    fn a_parte_cabe_na_espera_no_pior_ritmo_recente() {
        let ms = Duration::from_millis;
        let mut r = Ritmo::default();
        assert_eq!(r.parte(), PARTE_INICIAL);
        r.anotar(8, 8, ms(640));
        assert_eq!(r.parte(), 10);
        // Ficou lento: encolhe na hora, e a parte boa seguinte não apaga a ruim.
        r.anotar(10, 10, ms(1600));
        assert_eq!(r.parte(), 5);
        r.anotar(5, 5, ms(100));
        assert_eq!(r.parte(), 5);
        // O resto curto não conta.
        r.anotar(5, 2, ms(2000));
        assert_eq!(r.parte(), 5);
        // Ficou rápido de vez: cresce até o dobro por vez, com teto.
        for _ in 0..AMOSTRAS {
            r.anotar(20, 20, ms(20));
        }
        assert_eq!(r.parte(), 40);
        r.anotar(BLOCO_PADRAO, BLOCO_PADRAO, Duration::ZERO);
        assert_eq!(r.parte(), BLOCO_PADRAO);
        r.anotar(8, 8, ms(60_000));
        assert_eq!(r.parte(), PARTE_MINIMA);
    }
}
