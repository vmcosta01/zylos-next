//! Enxuga os trechos achados (F39.27): só as frases que respondem à consulta vão ao modelo.
//! Quem dá nota a cada frase é o modelo pequeno que já roda no computador (o reordenador da
//! busca). Nunca reescreve, só tira frases inteiras; o que sai vira `[…]`. Desligado de fábrica.

use serde::Serialize;

use crate::regras::Regras;
use crate::{Embeddings, Reordenar};

/// Quem dá nota a cada frase: o reordenador ou os vetores do índice.
pub enum Juiz<'a> {
    Reordenador(&'a dyn Reordenar),
    Vetores(&'a dyn Embeddings),
}

/// Quanto vale cada sinal além da nota do juiz, que vai de 0 a 1. Escolhidos por
/// `enxugar_contra_o_texto_inteiro` em metade das perguntas e conferidos na outra metade.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pesos {
    /// Vir do primeiro trecho achado; o segundo ganha metade, o terceiro um terço.
    pub trecho: f32,
    /// Fração da nota que passa para a frase vizinha: a resposta às vezes continua nela.
    pub vizinha: f32,
    /// O juiz lê a frase junto com o título dela.
    pub titulo: bool,
}

impl Default for Pesos {
    fn default() -> Self {
        Self {
            trecho: 0.3,
            vizinha: 0.35,
            titulo: true,
        }
    }
}

/// Os trechos enxugados, na ordem em que vieram.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Enxugado {
    /// Um texto por trecho de entrada; vazio = nada dele ficou.
    pub textos: Vec<String>,
    /// Caracteres antes e depois.
    pub antes: usize,
    pub depois: usize,
}

impl Enxugado {
    /// Fração do tamanho que ficou.
    pub fn fator(&self) -> f64 {
        self.depois as f64 / self.antes.max(1) as f64
    }
}

/// O menor pedaço que entra ou sai: uma frase, uma linha de tabela, um título ou um bloco de
/// código inteiro.
struct Unidade<'a> {
    trecho: usize,
    texto: &'a str,
    /// A unidade que dá sentido a esta e vai junto: o título, ou o cabeçalho da tabela.
    acima: Option<usize>,
}

/// Fim do bloco que começa em `texto`, com as linhas em branco que vêm depois: o bloco de código,
/// a linha de título ou de tabela, ou o texto corrido até um item de lista ou outro bloco.
fn fim_do_bloco(texto: &str) -> usize {
    let mut linhas = texto.split_inclusive('\n').peekable();
    let primeira = linhas.next().unwrap_or(texto);
    let mut fim = primeira.len();
    let inicio = primeira.trim_start();
    let especial = |t: &str| t.starts_with(['#', '|']) || t.starts_with("```");
    if inicio.starts_with("```") {
        for l in linhas.by_ref() {
            fim += l.len();
            if l.trim_start().starts_with("```") {
                break;
            }
        }
    } else if !especial(inicio) {
        while let Some(l) = linhas.next_if(|l| !especial(l.trim_start()) && !item(l.trim_start())) {
            fim += l.len();
        }
    }
    while let Some(l) = linhas.next_if(|l| l.trim().is_empty()) {
        fim += l.len();
    }
    fim
}

/// A linha começa um item de lista (`- `, `* `, `+ `, `1. `, `2) `)?
fn item(linha: &str) -> bool {
    let sem_numero = linha.trim_start_matches(|c: char| c.is_ascii_digit());
    ["- ", "* ", "+ "].iter().any(|m| linha.starts_with(m))
        || (sem_numero.len() < linha.len()
            && (sem_numero.starts_with(". ") || sem_numero.starts_with(") ")))
}

/// Divide o trecho sem perder um caractere: as unidades juntas são o trecho.
fn dividir<'a>(trecho: usize, texto: &'a str, regras: &Regras, out: &mut Vec<Unidade<'a>>) {
    let (mut titulo, mut tabela) = (None, None);
    let mut resto = texto;
    while !resto.is_empty() {
        let (bloco, depois) = resto.split_at(fim_do_bloco(resto));
        resto = depois;
        let inicio = bloco.trim_start();
        let e_tabela = inicio.starts_with('|');
        if !e_tabela {
            tabela = None;
        }
        let nova = |texto, acima| Unidade {
            trecho,
            texto,
            acima,
        };
        if inicio.starts_with('#') {
            out.push(nova(bloco, None));
            titulo = Some(out.len() - 1);
        } else if e_tabela {
            let regua = inicio.trim_end().chars().all(|c| "|-: ".contains(c));
            out.push(nova(bloco, tabela.or(titulo)));
            // O cabeçalho vai até a linha `|---|`.
            if tabela.is_none() || regua {
                tabela = Some(out.len() - 1);
            }
            if bloco.ends_with("\n\n") {
                tabela = None;
            }
        } else if inicio.starts_with("```") {
            out.push(nova(bloco, titulo));
        } else {
            out.extend(
                regras
                    .frases_corridas(bloco)
                    .into_iter()
                    .map(|f| nova(f, titulo)),
            );
        }
    }
}

/// Os `trechos` vêm do mais ao menos relevante. Guarda as frases que mais respondem à consulta, até `fracao` do tamanho total. A melhor
/// sempre fica, mesmo se sozinha passar disso.
pub async fn enxugar(
    consulta: &str,
    trechos: &[String],
    fracao: f64,
    juiz: Juiz<'_>,
    pesos: Pesos,
) -> Result<Enxugado, String> {
    let antes: usize = trechos.iter().map(|t| t.chars().count()).sum();
    if fracao >= 1.0 {
        return Ok(Enxugado {
            textos: trechos.to_vec(),
            antes,
            depois: antes,
        });
    }
    let regras = Regras::padrao();
    let mut unidades = Vec::new();
    for (i, t) in trechos.iter().enumerate() {
        dividir(i, t, regras, &mut unidades);
    }
    let notas = com_vizinhas(
        &unidades,
        &notas(consulta, &unidades, juiz, pesos).await?,
        pesos.vizinha,
    );

    let mut ordem: Vec<usize> = (0..unidades.len()).collect();
    ordem.sort_by(|&a, &b| notas[b].total_cmp(&notas[a]));
    let teto = (fracao * antes as f64) as usize;
    let mut fica = vec![false; unidades.len()];
    let mut depois = 0;
    for i in ordem {
        // A frase leva junto o que lhe dá sentido.
        let novas: Vec<usize> = std::iter::successors(Some(i), |&i| unidades[i].acima)
            .filter(|&i| !fica[i])
            .collect();
        let custo: usize = novas
            .iter()
            .map(|&i| unidades[i].texto.chars().count())
            .sum();
        if depois == 0 || depois + custo <= teto {
            novas.iter().for_each(|&i| fica[i] = true);
            depois += custo;
        }
    }

    let mut textos = vec![String::new(); trechos.len()];
    let mut buraco = false;
    let mut anterior = None;
    for (u, fica) in unidades.iter().zip(fica) {
        if anterior.replace(u.trecho) != Some(u.trecho) {
            buraco = false;
        }
        if !fica {
            buraco = true;
            continue;
        }
        let t = &mut textos[u.trecho];
        if std::mem::take(&mut buraco) {
            t.push_str(if u.texto.starts_with('|') {
                "[…]\n"
            } else {
                "[…] "
            });
        }
        t.push_str(u.texto);
    }
    Ok(Enxugado {
        depois: textos.iter().map(|t| t.chars().count()).sum(),
        textos,
        antes,
    })
}

/// A nota do juiz, de 0 a 1 entre a pior e a melhor frase, mais até 0,3 pelas palavras da
/// consulta que aparecem nela (nome próprio e número, que o juiz às vezes não vê), mais o peso
/// do trecho de onde ela veio.
async fn notas(
    consulta: &str,
    unidades: &[Unidade<'_>],
    juiz: Juiz<'_>,
    pesos: Pesos,
) -> Result<Vec<f32>, String> {
    let textos: Vec<String> = unidades
        .iter()
        .map(|u| match u.acima.filter(|_| pesos.titulo) {
            Some(i) => format!("{}{}", unidades[i].texto, u.texto),
            None => u.texto.to_string(),
        })
        .collect();
    let brutas = match juiz {
        Juiz::Reordenador(r) => r.notas(consulta, &textos).await?,
        Juiz::Vetores(e) => {
            let q = e.vetores_consulta(&[consulta.to_string()]).await?;
            let q = q.first().ok_or("sem vetor da consulta")?;
            let vs = e.vetores(&textos).await?;
            vs.iter().map(|v| crate::cosseno(q, v)).collect()
        }
    };
    if brutas.len() != textos.len() {
        return Err(format!(
            "{} notas para {} frases",
            brutas.len(),
            textos.len()
        ));
    }
    let menor = brutas.iter().copied().fold(f32::INFINITY, f32::min);
    let maior = brutas.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let faixa = (maior - menor).max(f32::EPSILON);
    let pedidas = crate::palavras(consulta);
    Ok(brutas
        .iter()
        .zip(unidades)
        .map(|(n, u)| {
            let tem = crate::palavras(u.texto);
            let achadas = pedidas.iter().filter(|p| tem.contains(p)).count();
            (n - menor) / faixa
                + 0.3 * achadas as f32 / pedidas.len().max(1) as f32
                + pesos.trecho / (u.trecho + 1) as f32
        })
        .collect())
}

/// A vizinha de uma frase muito boa sobe um pouco: a resposta às vezes continua na seguinte.
fn com_vizinhas(unidades: &[Unidade<'_>], notas: &[f32], peso: f32) -> Vec<f32> {
    let vizinha = |i: usize, j: Option<usize>| {
        j.filter(|&j| {
            unidades
                .get(j)
                .is_some_and(|u| u.trecho == unidades[i].trecho)
        })
        .map_or(0.0, |j| peso * notas[j])
    };
    (0..notas.len())
        .map(|i| {
            notas[i]
                .max(vizinha(i, i.checked_sub(1)))
                .max(vizinha(i, Some(i + 1)))
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use async_trait::async_trait;

    /// Reordenador falso: nota 1.0 se a unidade tem a palavra, 0.0 senão.
    struct Falso;
    #[async_trait]
    impl Reordenar for Falso {
        fn nome(&self) -> String {
            "falso".into()
        }
        async fn notas(&self, _consulta: &str, textos: &[String]) -> Result<Vec<f32>, String> {
            Ok(textos
                .iter()
                .map(|t| if t.contains("resposta") { 1.0 } else { 0.0 })
                .collect())
        }
    }

    /// Reordenador que sempre falha: prova que a fração 1 nem chama o juiz.
    struct Falha;
    #[async_trait]
    impl Reordenar for Falha {
        fn nome(&self) -> String {
            "falha".into()
        }
        async fn notas(&self, _consulta: &str, _textos: &[String]) -> Result<Vec<f32>, String> {
            Err("não deveria ser chamado".into())
        }
    }

    #[tokio::test]
    async fn cabe_na_fracao_e_mantem_a_frase_que_responde() {
        let trechos = vec![
            "Enchimento sem sentido aqui. A resposta é quarenta e dois. Mais enchimento sem sentido.".to_string(),
        ];
        let r = enxugar(
            "qual é a resposta?",
            &trechos,
            0.5,
            Juiz::Reordenador(&Falso),
            Pesos::default(),
        )
        .await;
        let r = r.expect("enxugar");
        assert!(r.textos.len() == 1);
        assert!(r.textos[0].contains("A resposta é quarenta e dois."));
        assert!(!r.textos[0].contains("Mais enchimento"));
        assert!(r.fator() <= 0.5);
    }

    #[tokio::test]
    async fn nada_e_inventado_e_a_ordem_e_a_original() {
        let trechos = vec![
            "Primeira frase sobre o tema. Segunda frase sobre o tema. Terceira frase sobre o tema."
                .to_string(),
        ];
        let r = enxugar(
            "tema",
            &trechos,
            0.5,
            Juiz::Reordenador(&Falso),
            Pesos::default(),
        )
        .await;
        let r = r.expect("enxugar");
        for pedaco in r.textos[0].split(" […] ") {
            assert!(
                trechos[0].contains(pedaco.trim()),
                "pedaço inventado: {pedaco}"
            );
        }
        let posicoes: Vec<usize> = r.textos[0]
            .split(" […] ")
            .filter_map(|p| trechos[0].find(p.trim()))
            .collect();
        assert!(posicoes.windows(2).all(|w| w[0] < w[1]));
    }

    #[tokio::test]
    async fn fracao_um_devolve_igual_sem_chamar_o_juiz() {
        let trechos = vec!["Texto qualquer.".to_string()];
        let r = enxugar(
            "consulta",
            &trechos,
            1.0,
            Juiz::Reordenador(&Falha),
            Pesos::default(),
        )
        .await;
        let r = r.expect("enxugar");
        assert_eq!(r.textos, trechos);
        assert_eq!(r.fator(), 1.0);
    }

    /// Linha de tabela sem o cabeçalho e trecho sem o título não dizem do que falam.
    #[tokio::test]
    async fn tabela_leva_o_cabecalho_e_o_titulo_e_frase_quebrada_em_linhas_vai_inteira() {
        let trechos = vec![
            "# Prazos\n\n| ato | dias |\n|---|---|\n| recurso | 15 |\n| resposta | 10 |\n\nUma frase longa\nque segue na outra linha.\n".to_string(),
            "A resposta vem\nem duas linhas. O resto não importa aqui, é só para encher o trecho.\n".to_string(),
        ];
        let r = enxugar(
            "resposta",
            &trechos,
            0.45,
            Juiz::Reordenador(&Falso),
            Pesos::default(),
        )
        .await
        .unwrap();
        assert_eq!(
            r.textos,
            [
                "# Prazos\n\n| ato | dias |\n|---|---|\n[…]\n| resposta | 10 |\n\n",
                "A resposta vem\nem duas linhas. "
            ]
        );
    }
}
