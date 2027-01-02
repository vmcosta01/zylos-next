//! Planejador "cabe / não cabe": mede o modelo antes de baixar ou carregar.
//!
//! Fórmulas inspiradas no llmfit (licença MIT, de AlexsJones).
//! Regra do projeto: a GPU fica desligada por padrão, então tudo roda na RAM.

use serde::{Deserialize, Serialize};

/// Um modelo local, do jeito que o planejador precisa medir.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modelo {
    pub nome: String,
    pub parametros_totais_b: f64,
    pub parametros_ativos_b: f64,
    pub bits_por_peso: f64,
    pub camadas: u32,
    pub cabecas_kv: u32,
    pub dimensao_cabeca: u32,
    /// `None` = KV em todas as camadas; `Some(n)` = híbrido, só em n.
    pub camadas_com_kv: Option<u32>,
    /// Bilhões de parâmetros de especialistas que o motor deixa no disco e lê só quando
    /// escolhidos (o motor próprio do Qwen4 faz isso). Eles não contam na RAM; conta só
    /// o cache deles, em `cache_especialistas_gb`. Zero: tudo na RAM.
    #[serde(default)]
    pub especialistas_no_disco_b: f64,
    /// RAM do cache dos especialistas que ficam no disco.
    #[serde(default)]
    pub cache_especialistas_gb: f64,
}

/// A máquina onde o modelo iria rodar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Maquina {
    pub ram_total_gb: f64,
    pub ram_livre_gb: f64,
    pub banda_ram_gb_s: f64,
    pub vram_gb: f64,
    pub gpu_ligada: bool,
}

/// O uso pedido: tamanho do contexto e precisão do KV cache.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pedido {
    pub contexto_tokens: u32,
    pub bits_kv: f64,
}

/// Veredito do planejador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Veredito {
    Cabe,
    Aperta,
    NaoCabe,
}

/// Conta final do planejador.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plano {
    /// Pesos que ficam na RAM (com o cache dos especialistas do disco).
    pub pesos_gb: f64,
    /// Pesos que ficam no disco e não contam na RAM.
    #[serde(default)]
    pub no_disco_gb: f64,
    pub kv_gb: f64,
    pub folga_gb: f64,
    pub total_gb: f64,
    pub teto_tok_s: f64,
    pub veredito: Veredito,
    pub motivo: String,
}

/// Folga reservada para sistema operacional e buffers.
const FOLGA_GB: f64 = 1.5;
/// Fração da memória disponível que aceitamos sem "apertar".
const LIMITE_SEGORO: f64 = 0.85;

/// Memória de fato utilizável: RAM livre e, só se a GPU estiver ligada, a VRAM.
fn disponivel(maq: &Maquina) -> f64 {
    let vram = if maq.gpu_ligada { maq.vram_gb } else { 0.0 };
    (maq.ram_livre_gb.min(maq.ram_total_gb) + vram).max(0.0)
}

/// Camadas que realmente guardam KV cache.
fn camadas_de_kv(m: &Modelo) -> u32 {
    m.camadas_com_kv.unwrap_or(m.camadas).min(m.camadas)
}

/// GB lidos por token gerado (bilhões de parâmetros × bytes por peso): só os pesos ATIVOS (MoE lê os ativos uma vez).
fn bytes_ativos_por_token(m: &Modelo) -> f64 {
    m.parametros_ativos_b * m.bits_por_peso / 8.0
}

/// Planeja antes de baixar ou carregar: cabe, aperta ou não cabe.
pub fn planejar(m: &Modelo, maq: &Maquina, p: &Pedido) -> Plano {
    let no_disco_b = m.especialistas_no_disco_b.clamp(0.0, m.parametros_totais_b);
    let no_disco_gb = no_disco_b * m.bits_por_peso / 8.0;
    let cache_gb = if no_disco_b > 0.0 {
        m.cache_especialistas_gb.clamp(0.0, no_disco_gb)
    } else {
        0.0
    };
    let pesos_gb = (m.parametros_totais_b - no_disco_b) * m.bits_por_peso / 8.0 + cache_gb;
    let kv_gb = 2.0
        * camadas_de_kv(m) as f64
        * m.cabecas_kv as f64
        * m.dimensao_cabeca as f64
        * p.contexto_tokens as f64
        * p.bits_kv
        / 8.0
        / 1e9;
    let folga_gb = FOLGA_GB;
    let total_gb = pesos_gb + kv_gb + folga_gb;

    let disp = disponivel(maq);
    let teto = bytes_ativos_por_token(m);
    let teto_tok_s = if teto > 0.0 {
        maq.banda_ram_gb_s / teto
    } else {
        0.0
    };

    let veredito = if total_gb <= LIMITE_SEGORO * disp {
        Veredito::Cabe
    } else if total_gb <= disp {
        Veredito::Aperta
    } else {
        Veredito::NaoCabe
    };

    let motivo = match veredito {
        Veredito::Cabe => format!(
            "Cabe: {:.1} GB de {:.1} GB disponíveis, sobrando {:.1} GB.",
            total_gb,
            disp,
            disp - total_gb
        ),
        Veredito::Aperta => format!(
            "Aperta: pede {:.1} GB e há {:.1} GB; passa da margem de segurança.",
            total_gb, disp
        ),
        Veredito::NaoCabe => format!(
            "Não cabe: pede {:.1} GB, mas há só {:.1} GB.",
            total_gb, disp
        ),
    };

    Plano {
        pesos_gb,
        no_disco_gb,
        kv_gb,
        folga_gb,
        total_gb,
        teto_tok_s,
        veredito,
        motivo,
    }
}

/// Maior precisão de `opcoes` em que o modelo cabe com folga de segurança.
pub fn bits_que_cabem(m: &Modelo, maq: &Maquina, p: &Pedido, opcoes: &[f64]) -> Option<f64> {
    opcoes
        .iter()
        .copied()
        .filter(|b| {
            planejar(
                &Modelo {
                    bits_por_peso: *b,
                    ..m.clone()
                },
                maq,
                p,
            )
            .veredito
                == Veredito::Cabe
        })
        .fold(None, |melhor, b| Some(b.max(melhor.unwrap_or(b))))
}
#[cfg(test)]
mod testes {
    use super::*;

    fn modelo(bits: f64, camadas_kv: Option<u32>) -> Modelo {
        Modelo {
            nome: "zebra-35b".to_string(),
            parametros_totais_b: 35.0,
            parametros_ativos_b: 3.0,
            bits_por_peso: bits,
            camadas: 48,
            cabecas_kv: 8,
            dimensao_cabeca: 128,
            camadas_com_kv: camadas_kv,
            especialistas_no_disco_b: 0.0,
            cache_especialistas_gb: 0.0,
        }
    }

    fn maquina(ram_livre_gb: f64, vram_gb: f64, gpu_ligada: bool) -> Maquina {
        Maquina {
            ram_total_gb: 32.0,
            ram_livre_gb,
            banda_ram_gb_s: 40.0,
            vram_gb,
            gpu_ligada,
        }
    }

    fn pedido() -> Pedido {
        Pedido {
            contexto_tokens: 4096,
            bits_kv: 8.0,
        }
    }

    fn quase(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn testa_4_5_bits_com_26_gb_livres() {
        let p = planejar(&modelo(4.5, None), &maquina(26.0, 0.0, false), &pedido());
        assert!(quase(p.pesos_gb, 35.0 * 4.5 / 8.0));
        assert!(quase(p.kv_gb, 2.0 * 48.0 * 8.0 * 128.0 * 4096.0 / 1e9));
        assert!(quase(p.folga_gb, 1.5));
        assert!(quase(p.total_gb, p.pesos_gb + p.kv_gb + 1.5));
        assert_eq!(p.veredito, Veredito::Cabe);
        assert!(p.motivo.starts_with("Cabe:"));
    }

    #[test]
    fn teto_usa_ativos_e_melhora_com_menos_bits() {
        let m = maquina(26.0, 0.0, false);
        let a = planejar(&modelo(4.5, None), &m, &pedido());
        let b = planejar(&modelo(2.5, None), &m, &pedido());
        assert!(a.teto_tok_s > 0.0);
        assert!(quase(a.teto_tok_s, 40.0 / (3.0 * 4.5 / 8.0)));
        assert!(quase(b.pesos_gb, 35.0 * 2.5 / 8.0));
        assert!(b.teto_tok_s > a.teto_tok_s);
        assert_eq!(b.veredito, Veredito::Cabe);
    }

    #[test]
    fn camadas_com_kv_nao_passam_do_total() {
        let m = maquina(26.0, 0.0, false);
        let cheio = planejar(&modelo(4.5, None), &m, &pedido());
        let exagero = planejar(&modelo(4.5, Some(500)), &m, &pedido());
        assert!(quase(cheio.kv_gb, exagero.kv_gb));
    }

    #[test]
    fn especialistas_no_disco_contam_so_o_cache() {
        // Defeito 360: o Qwen4 no motor próprio roda com 18,7 GB livres, porque os
        // especialistas ficam no disco; o planejador dizia que não cabia.
        let m = Modelo {
            especialistas_no_disco_b: 32.0,
            cache_especialistas_gb: 4.0,
            ..modelo(4.5, Some(12))
        };
        let p = planejar(&m, &maquina(18.7, 0.0, false), &pedido());
        assert!(quase(p.no_disco_gb, 32.0 * 4.5 / 8.0));
        assert!(quase(p.pesos_gb, 3.0 * 4.5 / 8.0 + 4.0));
        assert_eq!(p.veredito, Veredito::Cabe);
        let tudo_na_ram = planejar(
            &modelo(4.5, Some(12)),
            &maquina(18.7, 0.0, false),
            &pedido(),
        );
        assert_eq!(tudo_na_ram.veredito, Veredito::NaoCabe);
        // O cache não passa do que está no disco, e o disco não passa do total.
        let exagero = Modelo {
            especialistas_no_disco_b: 99.0,
            cache_especialistas_gb: 99.0,
            ..modelo(4.5, None)
        };
        let q = planejar(&exagero, &maquina(26.0, 0.0, false), &pedido());
        assert!(quase(q.pesos_gb, 35.0 * 4.5 / 8.0));
    }

    #[test]
    fn testa_16_gb_livres_nao_cabe() {
        let p = planejar(&modelo(4.5, None), &maquina(16.0, 0.0, false), &pedido());
        assert_eq!(p.veredito, Veredito::NaoCabe);
        assert!(p.motivo.starts_with("Não cabe:"));
    }

    #[test]
    fn gpu_desligada_ignora_vram() {
        let p = planejar(&modelo(4.5, None), &maquina(4.0, 24.0, false), &pedido());
        assert_eq!(p.veredito, Veredito::NaoCabe);
        let q = planejar(&modelo(4.5, None), &maquina(4.0, 24.0, true), &pedido());
        assert_eq!(q.veredito, Veredito::Cabe);
    }

    #[test]
    fn kv_hibrido_fica_menor() {
        let m = maquina(26.0, 0.0, false);
        let cheio = planejar(&modelo(4.5, None), &m, &pedido());
        let hibrido = planejar(&modelo(4.5, Some(24)), &m, &pedido());
        assert!(hibrido.kv_gb < cheio.kv_gb);
        assert!(quase(hibrido.kv_gb, 0.5 * cheio.kv_gb));
    }

    #[test]
    fn bits_que_cabem_escolhe_o_maior() {
        let opcoes = [8.0, 4.5, 2.5, 1.5];
        let r = bits_que_cabem(
            &modelo(4.5, None),
            &maquina(16.0, 0.0, false),
            &pedido(),
            &opcoes,
        );
        assert_eq!(r, Some(2.5));
    }

    #[test]
    fn bits_que_cabem_da_none_quando_nada_cabe() {
        let r = bits_que_cabem(
            &modelo(4.5, None),
            &maquina(16.0, 0.0, false),
            &pedido(),
            &[8.0, 6.0],
        );
        assert_eq!(r, None);
    }
}
