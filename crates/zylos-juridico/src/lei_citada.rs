//! O texto dos artigos citados num pedido, para o bot ler antes de escrever (F107.2).
//!
//! Sem o texto à vista, os modelos erram o que o artigo diz mesmo acertando o número dele. O que o
//! acervo não tem sai dito, para o bot não completar de memória.

use crate::dispositivo::{parte_citada, texto_vigente, Parte};
use crate::extrair::{extrair_citacoes, Tipo};
use crate::verificar::{verificar, Acervo, Item, Veredito};

/// Artigo maior que isto vai só com a parte citada, ou cortado.
const MAX_ARTIGO: usize = 5_000;
/// O que todos os artigos somam, no máximo.
const MAX_TOTAL: usize = 20_000;

/// Uma citação do pedido e o que o acervo tem dela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lei {
    pub citacao: String,
    pub texto: Option<String>,
    /// Por que não há texto, ou o que conferir nele.
    pub aviso: Option<String>,
}

/// O pedido cita artigo ou súmula?
pub fn cita(texto: &str) -> bool {
    extrair_citacoes(texto)
        .iter()
        .any(|c| c.tipo != Tipo::Generica)
}

/// O texto do artigo como vale hoje. O artigo longo demais vai só com a parte citada.
pub fn texto_do_artigo(item: &Item, acervo: &Acervo) -> Option<String> {
    let bruto = acervo.texto(item)?;
    let inteiro = texto_vigente(bruto);
    if inteiro.chars().count() <= MAX_ARTIGO {
        return Some(inteiro);
    }
    let c = &item.citacao;
    let citado = c.dispositivo.as_deref().unwrap_or(&c.texto);
    let texto = match parte_citada(citado, c.norma.as_deref().unwrap_or_default(), bruto) {
        Parte::Texto { inteiro, .. } => inteiro,
        _ => inteiro,
    };
    if texto.chars().count() <= MAX_ARTIGO {
        return Some(texto);
    }
    let comeco: String = texto.chars().take(MAX_ARTIGO).collect();
    Some(format!("{comeco}… [cortado: o artigo continua]"))
}

/// O que o acervo diz de cada artigo e súmula do texto, sem repetir.
pub fn leis(texto: &str, acervo: &Acervo) -> Vec<Lei> {
    let mut saida: Vec<Lei> = Vec::new();
    for item in verificar(texto, acervo).itens {
        if item.citacao.tipo == Tipo::Generica {
            continue;
        }
        let (resumo, aviso) = match &item.veredito {
            Veredito::Confirmada { trecho } => (Some(trecho.clone()), None),
            Veredito::Inexistente { motivo }
            | Veredito::ForaDoCorpus { motivo }
            | Veredito::ForaDaVigencia { motivo, .. } => (None, Some(motivo.clone())),
        };
        let lei = Lei {
            citacao: item.citacao.texto.clone(),
            // A súmula não tem artigo: vale o enunciado que a conferência achou.
            texto: texto_do_artigo(&item, acervo).or(resumo),
            aviso,
        };
        let repetida = |l: &Lei| match &lei.texto {
            Some(t) => l.texto.as_ref() == Some(t) && l.aviso == lei.aviso,
            None => l.citacao == lei.citacao,
        };
        if !saida.iter().any(repetida) {
            saida.push(lei);
        }
    }
    saida
}

/// O bloco que o bot lê antes de escrever. `None` quando não há citação.
pub fn bloco(leis: &[Lei]) -> Option<String> {
    if leis.is_empty() {
        return None;
    }
    let mut com_texto = String::new();
    let mut sem_texto = String::new();
    let mut total = 0;
    for lei in leis {
        let aviso = lei.aviso.as_deref();
        match &lei.texto {
            Some(t) if total + t.chars().count() <= MAX_TOTAL => {
                total += t.chars().count();
                com_texto.push_str(&format!("\n[{}]\n{}\n", lei.citacao, t.trim()));
                if let Some(a) = aviso {
                    com_texto.push_str(&format!("(atenção: {a})\n"));
                }
            }
            Some(_) => sem_texto.push_str(&format!(
                "- {}: não coube aqui; peça em `juridico.lei`\n",
                lei.citacao
            )),
            None => sem_texto.push_str(&format!(
                "- {}: {}\n",
                lei.citacao,
                aviso.unwrap_or("o acervo não tem o texto")
            )),
        }
    }
    let mut saida = String::new();
    if !com_texto.is_empty() {
        saida.push_str(
            "Texto da lei, do acervo local. Escreva o que cada artigo diz a partir daqui, não de \
             memória, e confira o inciso e o parágrafo antes de citar.\n",
        );
        saida.push_str(&com_texto);
    }
    if !sem_texto.is_empty() {
        if !saida.is_empty() {
            saida.push('\n');
        }
        saida.push_str(&format!(
            "SEM O TEXTO da lei. Não afirme de memória o que estes dizem e avise a pessoa, na \
             resposta, de que precisam ser conferidos na fonte:\n{sem_texto}"
        ));
    }
    Some(saida)
}

/// O aviso para quando não há acervo nenhum.
pub fn bloco_sem_acervo(texto: &str) -> Option<String> {
    let mut leis: Vec<Lei> = Vec::new();
    for c in extrair_citacoes(texto) {
        if c.tipo != Tipo::Generica && !leis.iter().any(|l| l.citacao == c.texto) {
            leis.push(Lei {
                citacao: c.texto,
                texto: None,
                aviso: Some("o acervo de leis não está instalado ou não abriu".into()),
            });
        }
    }
    bloco(&leis)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn acervo() -> Acervo {
        let grande = format!(
            "Art. 5º Todos são iguais: I - homens e mulheres; {} X - é inviolável a intimidade;",
            "II - ninguém será obrigado; ".repeat(400)
        );
        Acervo::de_memoria(vec![
            (
                "codigo-processo-civil",
                vec![
                    ("341", "Art. 341. Incumbe ao réu manifestar-se precisamente sobre as alegações de fato."),
                    ("1022", "Art. 1.022. Cabem embargos: I - esclarecer obscuridade; II - suprir omissão;"),
                ],
            ),
            ("constituicao-federal", vec![("5", grande.as_str())]),
        ])
    }

    #[test]
    fn o_bloco_traz_o_texto_uma_vez_so() {
        let l = leis(
            "Use o art. 341 do CPC e, de novo, o art. 341 do CPC.",
            &acervo(),
        );
        assert_eq!(l.len(), 1, "{l:?}");
        let b = bloco(&l).unwrap();
        assert!(b.contains("manifestar-se precisamente"), "{b}");
        assert!(!b.contains("SEM O TEXTO"), "{b}");
    }

    #[test]
    fn o_que_o_acervo_nao_tem_sai_dito() {
        let b = bloco(&leis(
            "Art. 341 do CPC e art. 12 da Lei 99.999/2020.",
            &acervo(),
        ))
        .unwrap();
        let (antes, depois) = b.split_once("SEM O TEXTO").unwrap();
        assert!(antes.contains("341") && depois.contains("99.999"), "{b}");
    }

    #[test]
    fn artigo_longo_nao_estoura_o_limite() {
        let l = leis("art. 5º, X, da Constituição Federal", &acervo());
        let t = l[0].texto.as_ref().unwrap();
        assert!(t.chars().count() < MAX_ARTIGO + 100, "{}", t.len());
    }

    #[test]
    fn o_que_nao_cabe_vai_para_a_lista() {
        let lei = |n: usize| Lei {
            citacao: format!("art. {n}"),
            texto: Some("a".repeat(MAX_ARTIGO)),
            aviso: None,
        };
        let b = bloco(&(1..=5).map(lei).collect::<Vec<_>>()).unwrap();
        assert!(b.contains("- art. 5: não coube"), "{}", b.len());
    }

    #[test]
    fn sem_citacao_nao_ha_bloco() {
        assert!(!cita("Escreva um recado para a Marta."));
        assert_eq!(bloco(&leis("Escreva um recado.", &acervo())), None);
        assert_eq!(bloco_sem_acervo("Escreva um recado."), None);
        assert!(bloco_sem_acervo("art. 341 do CPC")
            .unwrap()
            .contains("SEM O TEXTO"));
    }
}
