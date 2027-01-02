//! Rascunho para quem gera uma palavra por vez, como o servidor (68.8).
//!
//! A cada palavra `t` dada pelo amostrador, o rascunho propõe as seguintes
//! (pela camada MTP ou pela repetição do próprio texto, item 78.12 do
//! plano), e uma passada em lote ([`lote::passo_lote_com`]) lê `t` e as
//! propostas de uma vez. Os logits de cada posição ficam guardados: se o
//! amostrador escolher em seguida a palavra proposta, os logits dela já
//! estão prontos e nenhuma conta é feita. Na primeira palavra diferente,
//! [`lote::aceitar`] deixa o estado só com as palavras confirmadas. Os logits
//! devolvidos são sempre os da passada exata, para qualquer amostrador.
//!
//! O cache da camada MTP começa vazio a cada conversa (a leitura do pedido
//! não passa por ela): as propostas das primeiras palavras saem piores, mas
//! nunca mudam o resultado.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::especular::{maior, passo_mtp_com, EstadoMtpMotor, PesosMtpMotor};
use crate::leitura;
use crate::lote::{self, Desfazer};
use crate::medidor::Medidor;
use crate::passada::ErroPassada;
use crate::rascunho::BuscaNgrama;
use crate::tronco::{EstadoMotor, ModeloMotor, SaidaMotor};

/// Passada em lote ainda aberta: as propostas que o amostrador pode confirmar.
struct Aberto {
    desfazer: Desfazer,
    /// Palavras do lote já confirmadas (a primeira, dada, conta).
    confirmadas: usize,
    /// Propostas feitas neste lote.
    propostas: usize,
    /// O que este lote já custou: a passada e cada confirmação.
    tempo: Duration,
    /// Propostas ainda não confirmadas, com a saída do tronco de cada uma.
    pendentes: VecDeque<(u32, SaidaMotor)>,
}

/// De onde saem as propostas do rascunho.
enum Fonte {
    Mtp(Box<FonteMtp>),
    Repeticao(FonteRepeticao),
}

/// Propostas pela camada MTP.
struct FonteMtp {
    pesos: PesosMtpMotor,
    mtp: EstadoMtpMotor,
    k: usize,
    /// Fluxos do tronco na última posição confirmada.
    h_ant: Option<Vec<f32>>,
}

/// Propostas pela repetição do próprio texto.
struct FonteRepeticao {
    busca: BuscaNgrama,
    medidor: Medidor,
}

/// Rascunho sobre o estado de um gerador. Veja o módulo.
pub struct Adiante {
    fonte: Fonte,
    aberto: Option<Aberto>,
    propostas: u64,
    aceitas: u64,
}

impl Adiante {
    /// Rascunho de até `k` palavras por passada (`k = 0` só usa o lote de uma).
    pub fn novo(pesos: PesosMtpMotor, k: usize) -> Self {
        let mtp = EstadoMtpMotor::novo(&pesos);
        Self {
            fonte: Fonte::Mtp(Box::new(FonteMtp {
                pesos,
                mtp,
                k,
                h_ant: None,
            })),
            aberto: None,
            propostas: 0,
            aceitas: 0,
        }
    }

    /// Rascunho pela repetição do próprio texto: a busca propõe o que já
    /// apareceu antes, e o medidor escolhe quantas conferir, ou nenhuma.
    pub fn por_repeticao(busca: BuscaNgrama, medidor: Medidor) -> Self {
        Self {
            fonte: Fonte::Repeticao(FonteRepeticao { busca, medidor }),
            aberto: None,
            propostas: 0,
            aceitas: 0,
        }
    }

    /// Conversa nova: o gerador acabou de ler o pedido. `h_ultimo` são os
    /// fluxos do tronco na última palavra lida, quando o gerador os tiver; sem
    /// eles, a primeira palavra gerada sai sem rascunho. O estado do tronco
    /// deve estar fechado (veja [`Self::fechar`]).
    pub fn comecar(&mut self, h_ultimo: Option<Vec<f32>>) {
        match &mut self.fonte {
            Fonte::Mtp(f) => {
                f.mtp.zerar();
                f.h_ant = h_ultimo;
            }
            Fonte::Repeticao(f) => f.medidor.comecar(),
        }
        self.aberto = None;
        self.propostas = 0;
        self.aceitas = 0;
    }

    /// Propostas feitas e aceitas desde [`Self::comecar`].
    pub fn contas(&self) -> (u64, u64) {
        (self.propostas, self.aceitas)
    }

    // peça solta: os testes do rascunho conferem quantos palpites estão abertos
    /// Propostas lidas e ainda não confirmadas, na ordem.
    pub fn propostas_abertas(&self) -> Vec<u32> {
        self.aberto
            .as_ref()
            .map(|a| a.pendentes.iter().map(|(t, _)| *t).collect())
            .unwrap_or_default()
    }

    /// Deixa `e` só com as palavras confirmadas, sem propostas lidas a mais.
    /// Chame antes de guardar ou fotografar o estado.
    pub fn fechar(&mut self, m: &ModeloMotor, e: &mut EstadoMotor) -> Result<(), ErroPassada> {
        if let Some(a) = self.aberto.take() {
            lote::aceitar(m, e, a.desfazer, a.confirmadas)?;
        }
        Ok(())
    }

    /// [`Self::fechar`], somando ao custo do lote o tempo desde `inicio`.
    fn fechar_medindo(
        &mut self,
        m: &ModeloMotor,
        e: &mut EstadoMotor,
        inicio: Instant,
    ) -> Result<(), ErroPassada> {
        let lote = self.aberto.as_ref().map(|a| (a.propostas, a.tempo));
        self.fechar(m, e)?;
        if let (Fonte::Repeticao(f), Some((propostas, tempo))) = (&mut self.fonte, lote) {
            f.medidor.anotar_tempo(propostas, tempo + inicio.elapsed());
        }
        Ok(())
    }

    /// `tokens` já tem a palavra nova no fim, na posição `tokens.len() - 1`;
    /// devolve os logits da seguinte. `ple(tokens, pos)` dá a entrada PLE da
    /// palavra `pos` de `tokens` (que pode ter propostas no fim). As contas se dividem entre
    /// até `tarefas` linhas de execução.
    pub fn avancar<F, E>(
        &mut self,
        m: &ModeloMotor,
        e: &mut EstadoMotor,
        tokens: &[u32],
        tarefas: usize,
        ple: F,
    ) -> Result<Vec<f32>, E>
    where
        F: Fn(&[u32], usize) -> Result<Option<Vec<f32>>, E>,
        E: From<ErroPassada>,
    {
        let (&token, _) = tokens.split_last().ok_or(ErroPassada::Tamanho {
            esperado: 1,
            recebido: 0,
        })?;
        let pos = tokens.len() - 1;
        let inicio = Instant::now();
        if let Fonte::Repeticao(f) = &mut self.fonte {
            f.medidor.seguir(token);
        }
        // A palavra era a proposta seguinte: a conta já foi feita.
        if let Some(a) = self.aberto.as_mut() {
            if a.pendentes.front().is_some_and(|(t, _)| *t == token) {
                let (_, saida) = a.pendentes.pop_front().ok_or(ErroPassada::Tamanho {
                    esperado: 1,
                    recebido: 0,
                })?;
                a.confirmadas += 1;
                self.aceitas += 1;
                // A posição anterior agora é certa: refaz a entrada MTP dela
                // com os fluxos verdadeiros.
                if let Fonte::Mtp(f) = &mut self.fonte {
                    if let Some(h) = &f.h_ant {
                        passo_mtp_com(
                            m,
                            &f.pesos,
                            &mut f.mtp,
                            token as usize,
                            h,
                            pos - 1,
                            false,
                            tarefas,
                        )?;
                    }
                    f.h_ant = Some(saida.h_nextn);
                }
                if a.pendentes.is_empty() {
                    self.fechar_medindo(m, e, inicio)?;
                } else {
                    a.tempo += inicio.elapsed();
                }
                return Ok(saida.logits);
            }
        }
        // Palavra nova: volta o estado ao confirmado e lê de novo.
        self.fechar_medindo(m, e, inicio)?;
        let mut lote_tokens: Vec<u32> = vec![token];
        match &mut self.fonte {
            Fonte::Mtp(f) => {
                if let (Some(h), true) = (f.h_ant.clone(), f.k > 0 && pos > 0) {
                    // Entrada exata da posição anterior, depois as propostas
                    // encadeadas, que saem do cache logo em seguida.
                    let base = f.mtp.posicoes();
                    let (mut tok, mut h) = (token as usize, h);
                    for j in 0..f.k {
                        let s = passo_mtp_com(
                            m,
                            &f.pesos,
                            &mut f.mtp,
                            tok,
                            &h,
                            pos - 1 + j,
                            true,
                            tarefas,
                        )?;
                        tok = maior(s.logits.as_deref().unwrap_or_default());
                        lote_tokens.push(u32::try_from(tok).unwrap_or(u32::MAX));
                        h = s.h_nextn;
                    }
                    f.mtp.cortar(base + 1);
                    self.propostas += f.k as u64;
                }
            }
            Fonte::Repeticao(f) => {
                let mut propostas = f.busca.propor(tokens);
                if f.medidor.precisa_de_sombra() {
                    f.medidor.abrir_sombra(&propostas);
                }
                propostas.truncate(f.medidor.quantas(propostas.len()));
                self.propostas += propostas.len() as u64;
                lote_tokens.extend(propostas);
            }
        }
        let inicio = Instant::now();
        if lote_tokens.len() == 1 {
            // Sem propostas, nada a desfazer: a escrita comum não copia o estado a cada
            // palavra e deixa o GDN na placa.
            let emb = ple(tokens, pos)?;
            let fim = leitura::escrever(m, e, token as usize, pos, emb.as_deref(), tarefas)?;
            match &mut self.fonte {
                Fonte::Mtp(f) => f.h_ant = Some(fim.h_nextn),
                Fonte::Repeticao(f) => f.medidor.anotar_tempo(0, inicio.elapsed()),
            }
            return Ok(fim.logits);
        }
        let mut com_propostas = tokens.to_vec();
        com_propostas.extend_from_slice(&lote_tokens[1..]);
        let embs: Vec<Option<Vec<f32>>> = (pos..com_propostas.len())
            .map(|p| ple(&com_propostas, p))
            .collect::<Result<_, _>>()?;
        let refs: Vec<Option<&[f32]>> = embs.iter().map(Option::as_deref).collect();
        let indices: Vec<usize> = lote_tokens.iter().map(|&t| t as usize).collect();
        let (saidas, desfazer) = lote::passo_lote_com(m, e, &indices, pos, &refs, tarefas)?;
        let mut saidas = saidas.into_iter();
        let primeira = saidas.next().ok_or(ErroPassada::Tamanho {
            esperado: 1,
            recebido: 0,
        })?;
        let pendentes: VecDeque<(u32, SaidaMotor)> =
            lote_tokens[1..].iter().copied().zip(saidas).collect();
        if let Fonte::Mtp(f) = &mut self.fonte {
            f.h_ant = Some(primeira.h_nextn);
        }
        self.aberto = Some(Aberto {
            desfazer,
            confirmadas: 1,
            propostas: pendentes.len(),
            pendentes,
            tempo: inicio.elapsed(),
        });
        Ok(primeira.logits)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::especular::testes::mtp;
    use crate::tronco::testes::{do_gabarito, miniatura_teste, ple_emb_fixo, quantizar};
    use crate::tronco::{passo, EstadoMotor};

    fn bits(v: &[f32]) -> Vec<u32> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    /// Escolhe a proposta seguinte às vezes (acerta o rascunho), outra
    /// palavra às vezes (erra) e a maior no resto.
    fn amostrar(logits: &[f32], i: usize, propostas: &[u32]) -> u32 {
        let g = maior(logits);
        match (i % 3, propostas.first()) {
            (0, Some(&p)) => p,
            (2, _) => ((g + 7) % logits.len()) as u32,
            _ => g as u32,
        }
    }

    #[test]
    fn da_os_mesmos_logits_que_sem_rascunho_para_qualquer_escolha() {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let m = do_gabarito(&g);
        let ple = ple_emb_fixo();
        let ple_de = |_: &[u32], _: usize| Ok::<_, ErroPassada>(Some(ple.clone()));
        for k in [0usize, 1, 3] {
            let prompt = [3u32, 17, 5];
            // Referência: uma palavra por vez.
            let mut e_ref = EstadoMotor::novo(&m);
            let mut ultimo = Vec::new();
            for (pos, &t) in prompt.iter().enumerate() {
                ultimo = passo(&m, &mut e_ref, t as usize, pos, Some(&ple))
                    .unwrap()
                    .logits;
            }
            // Com rascunho: lê o pedido igual e gera pelo Adiante.
            let mut e = EstadoMotor::novo(&m);
            let mut h = Vec::new();
            for (pos, &t) in prompt.iter().enumerate() {
                h = passo(&m, &mut e, t as usize, pos, Some(&ple))
                    .unwrap()
                    .h_nextn;
            }
            let mut ad = Adiante::novo(mtp(&m), k);
            ad.comecar(Some(h));
            let (mut tokens, mut ultimo_ad) = (prompt.to_vec(), ultimo.clone());
            for i in 0..10 {
                let abertas = ad.propostas_abertas();
                let t = amostrar(&ultimo, i, &abertas);
                assert_eq!(t, amostrar(&ultimo_ad, i, &abertas));
                let pos = tokens.len();
                tokens.push(t);
                ultimo = passo(&m, &mut e_ref, t as usize, pos, Some(&ple))
                    .unwrap()
                    .logits;
                ultimo_ad = ad.avancar(&m, &mut e, &tokens, 1 + i % 4, ple_de).unwrap();
                assert_eq!(bits(&ultimo), bits(&ultimo_ad), "k = {k}, palavra {i}");
            }
            ad.fechar(&m, &mut e).unwrap();
            for (a, b) in e.kv.iter().zip(e_ref.kv.iter()) {
                match (a, b) {
                    (Some(a), Some(b)) => assert_eq!(a.posicoes(), b.posicoes(), "k = {k}"),
                    (None, None) => {}
                    _ => panic!("camadas diferentes"),
                }
            }
            let (propostas, aceitas) = ad.contas();
            assert!(aceitas <= propostas);
            if k > 0 {
                assert!(aceitas > 0, "k = {k}: nenhuma proposta foi usada");
            }
        }
    }

    #[test]
    fn repeticao_da_os_mesmos_logits_e_acerta_texto_repetido() {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let m = do_gabarito(&g);
        let ple = ple_emb_fixo();
        let ple_de = |_: &[u32], _: usize| Ok::<_, ErroPassada>(Some(ple.clone()));
        for k in [1usize, 4] {
            let prompt = [3u32, 17, 5, 3, 17, 5, 3, 17];
            // Referência: uma palavra por vez.
            let mut e_ref = EstadoMotor::novo(&m);
            let mut ultimo = Vec::new();
            for (pos, &t) in prompt.iter().enumerate() {
                ultimo = passo(&m, &mut e_ref, t as usize, pos, Some(&ple))
                    .unwrap()
                    .logits;
            }
            // Com rascunho: lê o pedido igual e gera pelo Adiante.
            let mut e = EstadoMotor::novo(&m);
            for (pos, &t) in prompt.iter().enumerate() {
                passo(&m, &mut e, t as usize, pos, Some(&ple)).unwrap();
            }
            let mut ad = Adiante::por_repeticao(
                BuscaNgrama::nova(1, 3, k).unwrap(),
                Medidor::que_compensa(4),
            );
            let (mut tokens, mut ultimo_ad) = (prompt.to_vec(), ultimo.clone());
            for i in 0..10 {
                let abertas = ad.propostas_abertas();
                let t = amostrar(&ultimo, i, &abertas);
                assert_eq!(t, amostrar(&ultimo_ad, i, &abertas));
                let pos = tokens.len();
                tokens.push(t);
                ultimo = passo(&m, &mut e_ref, t as usize, pos, Some(&ple))
                    .unwrap()
                    .logits;
                ultimo_ad = ad.avancar(&m, &mut e, &tokens, 1 + i % 4, ple_de).unwrap();
                assert_eq!(bits(&ultimo), bits(&ultimo_ad), "k = {k}, palavra {i}");
            }
            ad.fechar(&m, &mut e).unwrap();
            for (a, b) in e.kv.iter().zip(e_ref.kv.iter()) {
                match (a, b) {
                    (Some(a), Some(b)) => assert_eq!(a.posicoes(), b.posicoes(), "k = {k}"),
                    (None, None) => {}
                    _ => panic!("camadas diferentes"),
                }
            }
            let (propostas, aceitas) = ad.contas();
            assert!(aceitas > 0 && aceitas <= propostas, "k = {k}");
        }
    }

    #[test]
    fn repeticao_desliga_quando_erra() {
        let mut g = miniatura_teste();
        quantizar(&mut g);
        let m = do_gabarito(&g);
        let ple = ple_emb_fixo();
        let ple_de = |_: &[u32], _: usize| Ok::<_, ErroPassada>(Some(ple.clone()));
        let mut e = EstadoMotor::novo(&m);
        let mut ad = Adiante::por_repeticao(
            BuscaNgrama::nova(1, 3, 4).unwrap(),
            Medidor::que_compensa(4),
        );
        let mut tokens = vec![3u32, 17, 5, 3, 17, 5, 3, 17];
        for (pos, &t) in tokens.iter().enumerate() {
            passo(&m, &mut e, t as usize, pos, Some(&ple)).unwrap();
        }
        for i in 0..40 {
            let abertas = ad.propostas_abertas();
            let t = match abertas.first() {
                Some(&p) => (p + 1) % 32,
                None => (i % 3) as u32,
            };
            tokens.push(t);
            ad.avancar(&m, &mut e, &tokens, 1, ple_de).unwrap();
        }
        let (propostas, _) = ad.contas();
        assert!(propostas < 40, "propostas = {propostas}");
    }
}
