//! Item 70.3: janelas com recibo de omissão.
//!
//! Divide a evidência em janelas que cabem no teto de caracteres, sempre
//! com a tarefa no começo e o desfecho no fim, e registra o que foi lido,
//! omitido e cortado para que o juiz saiba o que não viu.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{Evidencia, PassoEvidencia};

/// Números de passo, inclusive, de um trecho contínuo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Faixa {
    /// Primeiro passo da faixa.
    pub de: u32,
    /// Último passo da faixa.
    pub ate: u32,
}

/// Quantos caracteres do texto de um passo foram cortados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Corte {
    /// Número do passo cortado.
    pub passo: u32,
    /// Quantos caracteres foram removidos do texto do passo.
    pub caracteres: usize,
}

/// O que uma janela ou a execução inteira mostrou ao juiz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recibo {
    /// Sha256 hex dos hashes dos passos unidos por '\n'.
    pub fonte: String,
    /// Quantos passos a evidência tem.
    pub total_passos: usize,
    /// Faixas de passos lidas.
    pub lidos: Vec<Faixa>,
    /// Faixas de passos não lidas.
    pub omitidos: Vec<Faixa>,
    /// Cortes feitos em passos.
    pub cortes: Vec<Corte>,
    /// Nada omitido e nada cortado.
    pub completa: bool,
}

/// Uma janela de texto pronta para o juiz, com o recibo do que ela cobre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Janela {
    /// Índice da janela, começando em 0.
    pub indice: usize,
    /// Quantas janelas foram geradas.
    pub total: usize,
    /// O texto da janela.
    pub texto: String,
    /// O recibo desta janela.
    pub recibo: Recibo,
}

/// Teto mínimo de caracteres por janela.
const TETO_MINIMO: usize = 2000;

/// Caracteres reservados para a marca de corte.
const MARCA: usize = 40;

/// Sha256 hex dos hashes dos passos unidos por '\n'.
pub fn fonte(ev: &Evidencia) -> String {
    let unidos = ev
        .passos
        .iter()
        .map(|p| p.hash.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let mut h = Sha256::new();
    h.update(unidos.as_bytes());
    hex::encode(h.finalize())
}

/// Divide a evidência em janelas de até `max_caracteres` caracteres. Toda janela repete a tarefa
/// e o desfecho, para o juiz não julgar um pedaço sem saber o que foi pedido.
pub fn cortar(ev: &Evidencia, max_caracteres: usize) -> Vec<Janela> {
    let teto = max_caracteres.max(TETO_MINIMO);
    let cabeca = format!("Tarefa: {}\n", encurtar(&ev.tarefa, teto / 5).0);
    let rodape = rodape(ev, teto / 10);
    let espaco = teto.saturating_sub(tamanho(&cabeca) + tamanho(&rodape));

    let mut grupos: Vec<Grupo> = vec![Grupo::default()];
    let mut usado = 0;
    for passo in &ev.passos {
        let (bloco, cortados) = bloco(passo, espaco);
        let n = tamanho(&bloco);
        if usado > 0 && usado + n > espaco {
            grupos.push(Grupo::default());
            usado = 0;
        }
        usado += n;
        let Some(grupo) = grupos.last_mut() else {
            continue;
        };
        grupo.texto.push_str(&bloco);
        grupo.passos.push(passo.numero);
        if cortados > 0 {
            grupo.cortes.push(Corte {
                passo: passo.numero,
                caracteres: cortados,
            });
        }
    }

    let total = grupos.len();
    grupos
        .into_iter()
        .enumerate()
        .map(|(indice, g)| Janela {
            indice,
            total,
            texto: format!("{cabeca}{}{rodape}", g.texto),
            recibo: recibo(ev, |n| g.passos.contains(&n), g.cortes.clone()),
        })
        .collect()
}

/// Junta os recibos das janelas que deram certo no recibo da execução inteira.
pub fn juntar(ev: &Evidencia, lidas: &[&Recibo]) -> Recibo {
    let mut cortes: Vec<Corte> = Vec::new();
    for c in lidas.iter().flat_map(|r| &r.cortes) {
        if !cortes.contains(c) {
            cortes.push(c.clone());
        }
    }
    let lido = |n: u32| {
        lidas
            .iter()
            .flat_map(|r| &r.lidos)
            .any(|f| (f.de..=f.ate).contains(&n))
    };
    recibo(ev, lido, cortes)
}

/// Os passos de uma janela em construção.
#[derive(Default)]
struct Grupo {
    texto: String,
    passos: Vec<u32>,
    cortes: Vec<Corte>,
}

fn recibo(ev: &Evidencia, lido: impl Fn(u32) -> bool, cortes: Vec<Corte>) -> Recibo {
    let (lidos, omitidos): (Vec<u32>, Vec<u32>) =
        ev.passos.iter().map(|p| p.numero).partition(|n| lido(*n));
    Recibo {
        fonte: fonte(ev),
        total_passos: ev.passos.len(),
        completa: omitidos.is_empty() && cortes.is_empty(),
        lidos: faixas(&lidos),
        omitidos: faixas(&omitidos),
        cortes,
    }
}

/// Junta números vizinhos em faixas.
fn faixas(numeros: &[u32]) -> Vec<Faixa> {
    let mut v: Vec<Faixa> = Vec::new();
    for &n in numeros {
        match v.last_mut() {
            Some(f) if f.ate + 1 == n => f.ate = n,
            _ => v.push(Faixa { de: n, ate: n }),
        }
    }
    v
}

/// Como a execução terminou, no fim de cada janela.
fn rodape(ev: &Evidencia, limite: usize) -> String {
    let Some(d) = &ev.desfecho else {
        return String::new();
    };
    let motivo = d.motivo_fim.map(em_snake).unwrap_or_default();
    let mut s = format!("Desfecho: estado {}, motivo {motivo}\n", em_snake(d.estado));
    for (nome, texto) in [("Resposta final", &d.resposta), ("Erro", &d.erro)] {
        if !texto.is_empty() {
            s.push_str(&format!("{nome}: {}\n", encurtar(texto, limite).0));
        }
    }
    s
}

/// O texto de um passo em até `espaco` caracteres e quantos caracteres ficaram de fora.
fn bloco(p: &PassoEvidencia, espaco: usize) -> (String, usize) {
    let tipo = em_snake(p.tipo);
    if !p.citavel {
        let n = p.numero;
        return (
            format!("[passo {n} | {tipo} | sem conteúdo, não serve de prova]\n"),
            0,
        );
    }
    let o_que = match &p.ferramenta {
        Some(f) => format!("ferramenta {f}"),
        None => tipo,
    };
    let erro = if p.erro { " | erro" } else { "" };
    let cabecalho = format!("[passo {} | hash {} | {o_que}{erro}]\n", p.numero, p.hash);
    let conteudo: String = [&p.argumentos, &p.texto]
        .iter()
        .filter(|t| !t.is_empty())
        .map(|t| format!("{t}\n"))
        .collect();
    let (texto, cortados) = encurtar(&conteudo, espaco.saturating_sub(tamanho(&cabecalho)));
    (format!("{cabecalho}{texto}"), cortados)
}

/// O texto em até `limite` caracteres, com o meio trocado por uma marca, e quantos saíram.
fn encurtar(texto: &str, limite: usize) -> (String, usize) {
    let total = tamanho(texto);
    if total <= limite {
        return (texto.to_string(), 0);
    }
    let metade = limite.saturating_sub(MARCA) / 2;
    let cortados = total - 2 * metade;
    let inicio: String = texto.chars().take(metade).collect();
    let fim: String = texto.chars().skip(total - metade).collect();
    (
        format!("{inicio}[... {cortados} caracteres cortados]{fim}"),
        cortados,
    )
}

fn tamanho(texto: &str) -> usize {
    texto.chars().count()
}

/// O nome que o enum tem no JSON ("aguardando_aprovacao").
fn em_snake(v: impl Serialize) -> String {
    match serde_json::to_value(v) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::julgamento::{Desfecho, Escopo, PassoEvidencia};
    use crate::{EstadoExecucao, MotivoFim, TipoPasso};

    fn passo(numero: u32, texto: &str) -> PassoEvidencia {
        PassoEvidencia {
            numero,
            tipo: TipoPasso::Pensamento,
            citavel: true,
            ferramenta: None,
            argumentos: String::new(),
            texto: texto.to_string(),
            erro: false,
            hash: format!("hash{numero}"),
        }
    }

    fn evidencia(passos: Vec<PassoEvidencia>, desfecho: Option<Desfecho>) -> Evidencia {
        Evidencia {
            escopo: Escopo::ComResultado,
            tarefa: "some 2 e 2".to_string(),
            passos,
            desfecho,
        }
    }

    fn desfecho() -> Desfecho {
        Desfecho {
            estado: EstadoExecucao::Concluida,
            motivo_fim: Some(MotivoFim::Resposta),
            resposta: "4".to_string(),
            erro: String::new(),
        }
    }

    #[test]
    fn curta_e_uma_janela_completa() {
        let ev = evidencia(vec![passo(1, "pensei")], Some(desfecho()));
        let janelas = cortar(&ev, 2000);
        assert_eq!(janelas.len(), 1);
        assert_eq!(janelas[0].indice, 0);
        assert_eq!(janelas[0].total, 1);
        assert!(janelas[0].texto.contains("some 2 e 2"));
        assert!(janelas[0].texto.contains("Resposta final: 4"));
        assert!(janelas[0].recibo.completa);
        assert_eq!(janelas[0].recibo.lidos, vec![Faixa { de: 1, ate: 1 }]);
        assert!(janelas[0].recibo.omitidos.is_empty());
        assert!(janelas[0].recibo.cortes.is_empty());
    }

    #[test]
    fn longa_tem_tarefa_e_resposta_em_todas_e_juntar_completa() {
        let passos: Vec<_> = (1..=30).map(|n| passo(n, &"x".repeat(300))).collect();
        let ev = evidencia(passos, Some(desfecho()));
        let janelas = cortar(&ev, 2000);
        assert!(janelas.len() > 1);
        for j in &janelas {
            assert!(j.texto.contains("some 2 e 2"));
            assert!(j.texto.contains("Resposta final: 4"));
            assert!(j.texto.chars().count() <= 2000);
        }
        let recibos: Vec<&Recibo> = janelas.iter().map(|j| &j.recibo).collect();
        let r = juntar(&ev, &recibos);
        assert!(r.completa);
        assert_eq!(r.lidos, vec![Faixa { de: 1, ate: 30 }]);
        assert!(r.omitidos.is_empty());
    }

    #[test]
    fn sem_janela_do_meio_juntar_omite_exatamente_ela() {
        let passos: Vec<_> = (1..=12).map(|n| passo(n, &"y".repeat(400))).collect();
        let ev = evidencia(passos, Some(desfecho()));
        let janelas = cortar(&ev, 2000);
        assert!(janelas.len() >= 3);
        let meio = janelas.len() / 2;
        let recibos: Vec<&Recibo> = janelas
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != meio)
            .map(|(_, j)| &j.recibo)
            .collect();
        let r = juntar(&ev, &recibos);
        assert!(!r.completa);
        assert_eq!(
            r.omitidos,
            vec![janelas[meio]
                .recibo
                .lidos
                .clone()
                .into_iter()
                .next()
                .unwrap()]
        );
    }

    #[test]
    fn passo_gigante_com_acentos_e_cortado() {
        let texto = "áéíóú çãõ".repeat(400);
        let ev = evidencia(vec![passo(1, &texto)], Some(desfecho()));
        let janelas = cortar(&ev, 2000);
        assert_eq!(janelas.len(), 1);
        assert!(janelas[0].texto.chars().count() <= 2000);
        assert_eq!(janelas[0].recibo.cortes.len(), 1);
        assert_eq!(janelas[0].recibo.cortes[0].passo, 1);
        let cortados = janelas[0].recibo.cortes[0].caracteres;
        assert!(janelas[0]
            .texto
            .contains(&format!("[... {cortados} caracteres cortados]")));
        assert!(!janelas[0].recibo.completa);
    }
}
