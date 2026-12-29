//! Conferência da peça que saiu: medidas, malha fechada e pedaços soltos (F93.25).

use serde::Deserialize;

const MAX_CITADAS: usize = 8;

#[derive(Debug, Default, Deserialize)]
pub(super) struct Peca {
    pub nome: String,
    /// Partes da malha que não se ligam por nenhum ponto.
    pub pedacos: u64,
    /// Arestas sem exatamente duas faces: buraco, ou faces demais no mesmo lugar.
    pub abertas: u64,
    pub tamanho: [f64; 3],
    /// Negativo quando as faces apontam para dentro.
    pub volume: f64,
}

impl Peca {
    fn defeitos(&self) -> Vec<String> {
        let mut d = Vec::new();
        if self.abertas > 0 {
            d.push(format!("malha não fecha ({} arestas)", self.abertas));
        } else if self.volume < 0.0 {
            d.push("faces viradas para dentro".into());
        }
        if self.pedacos > 1 {
            d.push(format!("{} pedaços soltos", self.pedacos));
        }
        d
    }
}

/// O que o bot lê depois de exportar. Só informa: plano, tecido e cenário são abertos de
/// propósito, e quem sabe se a peça devia ser uma só é quem pediu.
pub(super) fn conferencia(pecas: &[Peca], modelo: Option<&str>) -> String {
    if pecas.is_empty() {
        return String::new();
    }
    let mut texto = format!("\nConferência do modelo, {} peça(s):", pecas.len());
    for p in pecas.iter().take(MAX_CITADAS) {
        let [x, y, z] = p.tamanho.map(numero);
        let defeitos = p.defeitos();
        let estado = match defeitos.is_empty() {
            true => "fechada e inteira".into(),
            false => defeitos.join(", "),
        };
        texto.push_str(&format!("\n- {}: {x} × {y} × {z}, {estado}", p.nome));
        if p.abertas == 0 {
            texto.push_str(&format!(", volume {}", numero(p.volume.abs())));
        }
    }
    if let Some(resto) = pecas.get(MAX_CITADAS..).filter(|r| !r.is_empty()) {
        let ruins = resto.iter().filter(|p| !p.defeitos().is_empty()).count();
        texto.push_str(&format!("\n- e mais {}, {ruins} com defeito", resto.len()));
    }
    if pecas.iter().any(|p| !p.defeitos().is_empty()) {
        texto.push_str(
            "\nSe era para ser uma peça só e maciça, conserte o roteiro e gere de novo com outro nome.",
        );
    }
    if modelo.is_some_and(|m| m.to_lowercase().ends_with(".stl")) {
        texto.push_str("\nO .stl não guarda a unidade: o fatiador lê cada 1 como 1 mm.");
    }
    texto
}

/// Quatro algarismos depois da vírgula bastam para medida; número miúdo não pode virar zero.
fn numero(v: f64) -> String {
    if v != 0.0 && v.abs() < 0.001 {
        return format!("{v:.2e}");
    }
    let texto = format!("{v:.4}");
    texto.trim_end_matches('0').trim_end_matches('.').into()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn peca(pedacos: u64, abertas: u64, volume: f64) -> Peca {
        Peca {
            nome: "Base".into(),
            pedacos,
            abertas,
            tamanho: [40.0, 20.5, 0.0004],
            volume,
        }
    }

    #[test]
    fn peca_boa_so_traz_as_medidas() {
        let t = conferencia(&[peca(1, 0, 12.0)], Some("a.glb"));
        assert!(
            t.ends_with("- Base: 40 × 20.5 × 4.00e-4, fechada e inteira, volume 12"),
            "{t}"
        );
        assert_eq!(conferencia(&[], Some("a.glb")), "");
    }

    #[test]
    fn defeito_e_dito_e_volume_de_malha_aberta_nao() {
        let t = conferencia(&[peca(2, 4, 12.0)], Some("a.STL"));
        assert!(
            t.contains("malha não fecha (4 arestas), 2 pedaços soltos"),
            "{t}"
        );
        assert!(!t.contains("volume"), "{t}");
        assert!(t.contains("uma peça só") && t.contains("1 mm"), "{t}");
        let t = conferencia(&[peca(1, 0, -3.0)], None);
        assert!(t.contains("viradas para dentro, volume 3"), "{t}");
    }

    #[test]
    fn lista_longa_e_resumida_sem_esconder_defeito() {
        let mut v: Vec<Peca> = (0..10).map(|_| peca(1, 0, 1.0)).collect();
        v[9].pedacos = 3;
        let t = conferencia(&v, None);
        assert!(t.contains("e mais 2, 1 com defeito"), "{t}");
        assert!(t.contains("uma peça só"), "{t}");
    }
}
