//! Portão mecânico antes de protocolar (F66.10): pedido certo, valor da causa, impugnação específica e remissão de fls.

static RES: std::sync::OnceLock<Vec<Option<regex::Regex>>> = std::sync::OnceLock::new();

fn re(i: usize) -> Option<&'static regex::Regex> {
    let v = RES.get_or_init(|| {
            [
            r"(?im)^\s*(?:[IVX]+\s*[-–.]\s*)?(?:dos?\s+)?pedidos?\b",
            r"(?i)o que (?:mais )?de direito|demais comina[çc][õo]es|tudo o mais que",
            r"(?i)valor da causa.{0,40}?R\$\s?\d",
            r"(?i)nega (?:todos os|integralmente os) fatos|impugna(?:-se)? genericamente|contesta(?:-se)? por negação geral",
            r"(?i)fls?\.\s*(\d+)(?:\s*[–-]\s*(\d+))?",
          ].iter().map(|p| regex::Regex::new(p).ok()).collect()
    });
    v.get(i).and_then(|o| o.as_ref())
}

/// Problemas mecânicos da peça antes de protocolar, em frases. Vazio = pode protocolar.
pub fn portao(peca: &str, paginas_dos_autos: Option<u32>) -> Vec<String> {
    let mut out = Vec::new();
    let g = |i: usize| -> Vec<String> {
        match re(i) {
            Some(r) => r
                .captures_iter(peca)
                .filter_map(|c| c.get(0).map(|m| m.as_str().to_owned()))
                .collect(),
            None => Vec::new(),
        }
    };
    if g(0).is_empty() {
        out.push("sem seção de pedidos".to_owned());
    }
    for t in g(1) {
        out.push(format!("pedido genérico: {t}"));
    }
    if g(2).is_empty() {
        out.push("sem valor da causa em reais".to_owned());
    }
    // "contestacao" sem acento também (texto colado de outro lugar).
    let minusc = peca.to_lowercase();
    if minusc.contains("contestação") || minusc.contains("contestacao") {
        for t in g(3) {
            out.push(format!(
                "negativa geral: {t} (impugnação deve ser específica)"
            ));
        }
    }
    if let Some(n) = paginas_dos_autos {
        if let Some(r) = re(4) {
            for c in r.captures_iter(peca) {
                let fim = c
                    .get(2)
                    .or_else(|| c.get(1))
                    .and_then(|m| m.as_str().parse::<u32>().ok());
                if let Some(x) = fim {
                    if x == 0 || x > n {
                        out.push(format!("fls. {x} fora dos autos ({n} páginas)"));
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn peca_completa_nao_gera_avisos() {
        let saida = portao(
            "DOS PEDIDOS\nCondenação do réu.\nValor da causa: R$ 1.000,00. Ver fls. 3.",
            Some(10),
        );
        assert!(saida.is_empty(), "esperado vazio, veio {saida:?}");
    }

    #[test]
    fn sem_pedidos_e_sem_valor_devolve_dois_avisos() {
        let saida = portao("Texto qualquer.", None);
        assert_eq!(saida.len(), 2, "esperado 2 avisos, veio {saida:?}");
        assert!(
            saida.iter().any(|f| f.contains("sem seção de pedidos")),
            "faltou seção: {saida:?}"
        );
        assert!(
            saida
                .iter()
                .any(|f| f.contains("sem valor da causa em reais")),
            "faltou valor: {saida:?}"
        );
    }

    #[test]
    fn pedido_generico_e_apontado() {
        let saida = portao(
            "DOS PEDIDOS\nRequer o que de direito.\nValor da causa: R$ 1.000,00.",
            Some(10),
        );
        assert!(
            saida.iter().any(|f| f.starts_with("pedido genérico")),
            "esperado genérico: {saida:?}"
        );
    }

    #[test]
    fn negativa_geral_em_contestacao_e_apontada() {
        let saida = portao(
            "CONTESTAÇÃO\nO réu nega todos os fatos.\nValor da causa: R$ 500,00.",
            Some(10),
        );
        assert!(
            saida.iter().any(|f| f.starts_with("negativa geral")),
            "esperado negativa geral: {saida:?}"
        );
    }

    #[test]
    fn fls_fora_do_autos_e_apontada() {
        let saida = portao(
            "DOS PEDIDOS\nCondenação do réu.\nValor da causa: R$ 1.000,00. Ver fls. 12.",
            Some(10),
        );
        assert!(
            saida.iter().any(|f| f.contains("fls. 12 fora dos autos")),
            "esperado fls fora dos autos: {saida:?}"
        );
    }
}
