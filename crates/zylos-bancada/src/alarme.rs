#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Passo {
    pub escolhido: u32,
    pub top: Vec<(u32, f32)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Execucao {
    pub passos: Vec<Passo>,
    pub palavras_por_segundo: f64,
    pub memoria_pico_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Limites {
    pub logit_max: f32,
    pub kl_inicio: f64,
    pub kl_media: f64,
    pub comum_min: f64,
    pub separa_antes_de: usize,
    pub queda_velocidade: f64,
    pub memoria_extra_bytes: u64,
    pub repeticao_n: usize,
    pub repeticao_vezes: usize,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            logit_max: 8.0,
            kl_inicio: 0.01,
            kl_media: 0.1,
            comum_min: 0.80,
            separa_antes_de: 8,
            queda_velocidade: 0.07,
            memoria_extra_bytes: 256 * 1024 * 1024,
            repeticao_n: 4,
            repeticao_vezes: 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Veredito {
    Passou,
    Aviso(Vec<String>),
    Reprovado(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relatorio {
    pub logit_max: f32,
    pub kl_inicio: f64,
    pub kl_media: f64,
    pub comum: f64,
    pub separou_em: Option<usize>,
    pub repeticao: bool,
    pub queda_velocidade: f64,
    pub memoria_extra_bytes: i64,
    pub veredito: Veredito,
}

fn menor_logit(top: &[(u32, f32)]) -> f32 {
    top.iter().map(|(_, l)| *l).fold(f32::INFINITY, f32::min)
}

fn kl_passo(antes: &Passo, depois: &Passo) -> f64 {
    let mut uniao: Vec<u32> = Vec::new();
    for (t, _) in &antes.top {
        if !uniao.contains(t) {
            uniao.push(*t);
        }
    }
    for (t, _) in &depois.top {
        if !uniao.contains(t) {
            uniao.push(*t);
        }
    }
    let min_a = menor_logit(&antes.top);
    let min_d = menor_logit(&depois.top);
    let mut la: Vec<f64> = Vec::with_capacity(uniao.len());
    let mut ld: Vec<f64> = Vec::with_capacity(uniao.len());
    for t in &uniao {
        la.push(
            antes
                .top
                .iter()
                .find(|(x, _)| x == t)
                .map(|(_, l)| *l as f64)
                .unwrap_or(min_a as f64 - 1.0),
        );
        ld.push(
            depois
                .top
                .iter()
                .find(|(x, _)| x == t)
                .map(|(_, l)| *l as f64)
                .unwrap_or(min_d as f64 - 1.0),
        );
    }
    let ma = la.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let md = ld.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sa: f64 = la.iter().map(|l| (l - ma).exp()).sum();
    let sd: f64 = ld.iter().map(|l| (l - md).exp()).sum();
    let mut kl = 0.0;
    for (a, d) in la.iter().zip(ld.iter()) {
        let pa = (a - ma).exp() / sa;
        let pd = (d - md).exp() / sd;
        if pa > 0.0 {
            kl += pa * (pa / pd).ln();
        }
    }
    kl
}

fn tem_repeticao(passos: &[Passo], n: usize, vezes: usize) -> bool {
    if n == 0 || vezes == 0 || passos.len() < n * vezes {
        return false;
    }
    let escolhidos: Vec<u32> = passos.iter().map(|p| p.escolhido).collect();
    let mut inicio = 0;
    while inicio + n * vezes <= escolhidos.len() {
        let bloco = &escolhidos[inicio..inicio + n];
        let mut ok = true;
        for v in 1..vezes {
            if escolhidos[inicio + v * n..inicio + (v + 1) * n] != *bloco {
                ok = false;
                break;
            }
        }
        if ok {
            return true;
        }
        inicio += 1;
    }
    false
}

pub(crate) fn conferir_custo(
    queda_velocidade: f64,
    memoria_extra_bytes: i64,
    lim: &Limites,
    motivos: &mut Vec<String>,
    avisos: &mut Vec<String>,
) {
    if queda_velocidade > lim.queda_velocidade {
        motivos.push(format!(
            "queda_velocidade {:.2} > limite {:.2}",
            queda_velocidade, lim.queda_velocidade
        ));
    }
    if memoria_extra_bytes > lim.memoria_extra_bytes as i64 {
        motivos.push(format!(
            "memória extra {} > limite {}",
            memoria_extra_bytes, lim.memoria_extra_bytes
        ));
    }
    if queda_velocidade > lim.queda_velocidade / 2.0 {
        avisos.push(format!(
            "queda_velocidade {:.2} acima da metade do limite {:.2}",
            queda_velocidade, lim.queda_velocidade
        ));
    }
    if memoria_extra_bytes > lim.memoria_extra_bytes as i64 / 2 {
        avisos.push(format!(
            "memória extra {} acima da metade do limite {}",
            memoria_extra_bytes, lim.memoria_extra_bytes
        ));
    }
}

pub fn comparar(antes: &Execucao, depois: &Execucao, lim: &Limites) -> Relatorio {
    if antes.passos.is_empty() || depois.passos.is_empty() {
        return Relatorio {
            logit_max: 0.0,
            kl_inicio: 0.0,
            kl_media: 0.0,
            comum: 0.0,
            separou_em: None,
            repeticao: false,
            queda_velocidade: 0.0,
            memoria_extra_bytes: 0,
            veredito: Veredito::Reprovado(vec!["execução sem passos".to_string()]),
        };
    }

    let mut separou_em: Option<usize> = None;
    let mut logit_max: f32 = 0.0;
    let mut kl_soma = 0.0;
    let mut comum_soma = 0.0;
    let mut comparados = 0usize;
    let mut motivos: Vec<String> = Vec::new();

    for i in 0..antes.passos.len().min(depois.passos.len()) {
        let a = &antes.passos[i];
        let d = &depois.passos[i];
        if a.top
            .iter()
            .chain(d.top.iter())
            .any(|(_, l)| !l.is_finite())
        {
            motivos.push(format!("número inválido (NaN ou infinito) no passo {i}"));
            separou_em = Some(i);
            break;
        }
        let kl = kl_passo(a, d);
        kl_soma += kl;
        let mut comum = 0usize;
        for (t, la) in &a.top {
            if let Some((_, ld)) = d.top.iter().find(|(x, _)| x == t) {
                comum += 1;
                let dif = (*la - *ld).abs();
                if dif > logit_max {
                    logit_max = dif;
                }
            }
        }
        let denominador = if a.top.len() < 32 { a.top.len() } else { 32 };
        if denominador > 0 {
            comum_soma += comum as f64 / denominador as f64;
        }
        comparados += 1;
        if a.escolhido != d.escolhido {
            separou_em = Some(i);
            break;
        }
    }
    if separou_em.is_none() && antes.passos.len() != depois.passos.len() {
        separou_em = Some(antes.passos.len().min(depois.passos.len()));
    }

    let kl_inicio = if comparados > 0 {
        kl_passo(&antes.passos[0], &depois.passos[0])
    } else {
        0.0
    };
    let kl_media = if comparados > 0 {
        kl_soma / comparados as f64
    } else {
        0.0
    };
    let comum = if comparados > 0 {
        comum_soma / comparados as f64
    } else {
        0.0
    };

    let repeticao = tem_repeticao(&depois.passos, lim.repeticao_n, lim.repeticao_vezes)
        && !tem_repeticao(&antes.passos, lim.repeticao_n, lim.repeticao_vezes);

    let queda_velocidade = if antes.palavras_por_segundo <= 0.0 {
        0.0
    } else {
        1.0 - depois.palavras_por_segundo / antes.palavras_por_segundo
    };
    let memoria_extra_bytes = depois.memoria_pico_bytes as i64 - antes.memoria_pico_bytes as i64;

    if logit_max > lim.logit_max {
        motivos.push(format!(
            "logit_max {:.2} > limite {:.2}",
            logit_max, lim.logit_max
        ));
    }
    if kl_inicio > lim.kl_inicio {
        motivos.push(format!(
            "kl_inicio {:.4} > limite {:.4}",
            kl_inicio, lim.kl_inicio
        ));
    }
    if kl_media > lim.kl_media {
        motivos.push(format!(
            "kl_media {:.4} > limite {:.4}",
            kl_media, lim.kl_media
        ));
    }
    if comum < lim.comum_min {
        motivos.push(format!("comum {:.2} < limite {:.2}", comum, lim.comum_min));
    }
    if let Some(s) = separou_em {
        if s < lim.separa_antes_de {
            motivos.push(format!("separou em {} < limite {}", s, lim.separa_antes_de));
        }
    }
    if repeticao {
        motivos.push("repetição detectada no depois".to_string());
    }
    let mut avisos: Vec<String> = Vec::new();
    if logit_max > lim.logit_max / 2.0 {
        avisos.push(format!(
            "logit_max {:.2} acima da metade do limite {:.2}",
            logit_max, lim.logit_max
        ));
    }
    if kl_inicio > lim.kl_inicio / 2.0 {
        avisos.push(format!(
            "kl_inicio {:.4} acima da metade do limite {:.4}",
            kl_inicio, lim.kl_inicio
        ));
    }
    if kl_media > lim.kl_media / 2.0 {
        avisos.push(format!(
            "kl_media {:.4} acima da metade do limite {:.4}",
            kl_media, lim.kl_media
        ));
    }
    if comum < 1.0 - (1.0 - lim.comum_min) / 2.0 {
        avisos.push(format!(
            "comum {:.2} abaixo da metade do limite {:.2}",
            comum, lim.comum_min
        ));
    }
    if let Some(s) = separou_em {
        if s >= lim.separa_antes_de {
            avisos.push(format!("separou em {}", s));
        }
    }
    if repeticao {
        avisos.push("repetição detectada no depois".to_string());
    }
    conferir_custo(
        queda_velocidade,
        memoria_extra_bytes,
        lim,
        &mut motivos,
        &mut avisos,
    );

    let veredito = if !motivos.is_empty() {
        Veredito::Reprovado(motivos)
    } else if avisos.is_empty() {
        Veredito::Passou
    } else {
        Veredito::Aviso(avisos)
    };

    Relatorio {
        logit_max,
        kl_inicio,
        kl_media,
        comum,
        separou_em,
        repeticao,
        queda_velocidade,
        memoria_extra_bytes,
        veredito,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "teste")]

    use super::*;

    fn execucao(escolhidos: &[u32], wps: f64, memoria: u64) -> Execucao {
        let passos = escolhidos
            .iter()
            .enumerate()
            .map(|(i, &escolhido)| {
                let top: Vec<(u32, f32)> = (0..32u32)
                    .map(|t| (t, 10.0 - (t as f32 * 0.1) + (i as f32 * 0.001)))
                    .collect();
                Passo { escolhido, top }
            })
            .collect();
        Execucao {
            passos,
            palavras_por_segundo: wps,
            memoria_pico_bytes: memoria,
        }
    }

    fn execucao_com_deslocamento(
        escolhidos: &[u32],
        wps: f64,
        memoria: u64,
        desloc: f32,
    ) -> Execucao {
        let mut e = execucao(escolhidos, wps, memoria);
        for p in &mut e.passos {
            for (_, l) in &mut p.top {
                *l += desloc;
            }
        }
        e
    }

    #[test]
    fn identicas_passam() {
        let escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        let depois = execucao(&escolhidos, 100.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert_eq!(r.veredito, Veredito::Passou);
    }

    #[test]
    fn deslocamento_constante_passou() {
        let escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        let depois = execucao_com_deslocamento(&escolhidos, 100.0, 1024 * 1024, 0.5);
        let r = comparar(&antes, &depois, &Limites::default());
        assert_eq!(r.veredito, Veredito::Passou);
        assert!(r.logit_max < 4.0);
        assert!(r.kl_media.abs() < 1e-9);
    }

    #[test]
    fn escolhido_diferente_no_passo_3_reprovado() {
        let mut escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        escolhidos[3] = 99;
        let depois = execucao(&escolhidos, 100.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Reprovado(_)));
        assert_eq!(r.separou_em, Some(3));
    }

    #[test]
    fn escolhido_diferente_no_passo_10_aviso() {
        let mut escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        escolhidos[10] = 99;
        let depois = execucao(&escolhidos, 100.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Aviso(_)));
        assert_eq!(r.separou_em, Some(10));
    }

    #[test]
    fn repeticao_plantada_reprovado() {
        let antes_escolhidos: Vec<u32> = (0..20).map(|i| i % 32).collect();
        let mut depois_escolhidos: Vec<u32> = (0..8).map(|i| i % 32).collect();
        for _ in 0..3 {
            depois_escolhidos.extend_from_slice(&[1, 2, 3, 4]);
        }
        let antes = execucao(&antes_escolhidos, 100.0, 1024 * 1024);
        let depois = execucao(&depois_escolhidos, 100.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Reprovado(_)));
        assert!(r.repeticao);
    }

    #[test]
    fn velocidade_10_por_cento_menor_reprovado() {
        let escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        let depois = execucao(&escolhidos, 90.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Reprovado(_)));
    }

    #[test]
    fn velocidade_4_por_cento_menor_aviso() {
        let escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        let depois = execucao(&escolhidos, 96.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Aviso(_)));
    }

    #[test]
    fn memoria_300_mib_maior_reprovado() {
        let escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        let depois = execucao(&escolhidos, 100.0, 1024 * 1024 + 300 * 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Reprovado(_)));
    }

    #[test]
    fn logit_nan_reprovado() {
        let escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        let mut depois = execucao(&escolhidos, 100.0, 1024 * 1024);
        depois.passos[2].top[0].1 = f32::NAN;
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Reprovado(_)));
        assert_eq!(r.separou_em, Some(2));
    }

    #[test]
    fn tamanhos_diferentes_reprovado() {
        let escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        let depois = execucao(&escolhidos[..6], 100.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Reprovado(_)));
        assert_eq!(r.separou_em, Some(6));
    }

    #[test]
    fn tamanhos_diferentes_depois_do_limite_aviso() {
        let escolhidos: Vec<u32> = (0..12).map(|i| i % 32).collect();
        let antes = execucao(&escolhidos, 100.0, 1024 * 1024);
        let depois = execucao(&escolhidos[..10], 100.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Aviso(_)));
        assert_eq!(r.separou_em, Some(10));
    }

    #[test]
    fn execucao_vazia_reprovado() {
        let antes = execucao(&[], 100.0, 1024 * 1024);
        let depois = execucao(&[1, 2, 3], 100.0, 1024 * 1024);
        let r = comparar(&antes, &depois, &Limites::default());
        assert!(matches!(r.veredito, Veredito::Reprovado(_)));
    }
}
