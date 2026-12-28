//! Cada tabela, figura e equação marcada por [`crate::marcar`] vira um pedaço só dela (34.7). O
//! resto do texto é cortado como sempre, e o pedaço leva a seção, a página e o texto em volta.

use serde::Serialize;

use crate::marcar::{EQUACAO, FIGURA, TABELA};
use crate::regras::{Medir, Regras};
use crate::tabela::partir_tabela;
use crate::{cauda, titulo, unidades, Pedaco};

/// Quanto do parágrafo de antes, e do de depois, entra no contexto do pedaço.
const EM_VOLTA: usize = 200;

/// O que há num pedaço.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Modalidade {
    #[default]
    Texto,
    Figura,
    Tabela,
    Equacao,
}

impl Modalidade {
    /// O nome guardado no índice.
    pub fn nome(self) -> &'static str {
        match self {
            Modalidade::Texto => "texto",
            Modalidade::Figura => "figura",
            Modalidade::Tabela => "tabela",
            Modalidade::Equacao => "equacao",
        }
    }

    /// Lê o nome de volta; nome desconhecido vira texto.
    pub fn de(nome: &str) -> Self {
        match nome {
            "figura" => Modalidade::Figura,
            "tabela" => Modalidade::Tabela,
            "equacao" => Modalidade::Equacao,
            _ => Modalidade::Texto,
        }
    }

    pub fn e_texto(&self) -> bool {
        *self == Modalidade::Texto
    }

    /// Como aparece na citação; texto corrido não precisa de rótulo.
    pub fn rotulo(self) -> Option<&'static str> {
        match self {
            Modalidade::Texto => None,
            Modalidade::Equacao => Some("equação"),
            outra => Some(outra.nome()),
        }
    }

    fn do_bloco(bloco: &str) -> Self {
        let marcas = [
            (FIGURA, Modalidade::Figura),
            (TABELA, Modalidade::Tabela),
            (EQUACAO, Modalidade::Equacao),
        ];
        let achada = marcas.into_iter().find(|(m, _)| bloco.starts_with(m));
        achada.map_or(Modalidade::Texto, |(_, m)| m)
    }
}

struct Bloco {
    modalidade: Modalidade,
    texto: String,
    secao: String,
    pagina: Option<usize>,
    /// Parágrafos comuns antes dele no documento, e o último deles.
    antes: usize,
    ancora: String,
    contexto: String,
}

/// O texto corrido, sem os blocos marcados, e os blocos.
pub struct Separado {
    pub prosa: String,
    blocos: Vec<Bloco>,
}

/// `None` quando não há bloco marcado: o texto segue o corte de sempre, sem mudança.
pub fn separar(texto: &str) -> Option<Separado> {
    if ![FIGURA, TABELA, EQUACAO].iter().any(|m| texto.contains(m)) {
        return None;
    }
    let texto = texto.replace("\r\n", "\n");
    let paginado = texto.contains('\x0c');
    let mut paginas = Vec::new();
    let mut blocos: Vec<Bloco> = Vec::new();
    let mut titulos: Vec<(usize, String)> = Vec::new();
    let (mut antes, mut ancora) = (0, String::new());
    for (i, pagina) in texto.split('\x0c').enumerate() {
        let partes = unidades(pagina);
        let modalidade = |j: usize| match &partes[j] {
            (_, true) => Modalidade::Texto,
            (b, false) => Modalidade::do_bloco(b),
        };
        let titulo_em = |j: usize| {
            let (b, codigo) = &partes[j];
            b.lines().next().filter(|_| !codigo).and_then(titulo)
        };
        let mut prosa: Vec<&str> = Vec::new();
        for (j, (b, _)) in partes.iter().enumerate() {
            let m = modalidade(j);
            if m.e_texto() {
                if let Some((nivel, t)) = titulo_em(j) {
                    titulos.retain(|(n, _)| *n < nivel);
                    titulos.push((nivel, t));
                } else {
                    ancora.clone_from(b);
                }
                antes += 1;
                prosa.push(b);
                continue;
            }
            // O parágrafo mais perto, sem passar de um título.
            let perto = |mut lado: Box<dyn Iterator<Item = usize>>| {
                let j = lado.find(|&k| modalidade(k).e_texto())?;
                titulo_em(j).is_none().then(|| partes[j].0.as_str())
            };
            let de_antes = perto(Box::new((0..j).rev())).map(|t| cauda(t, EM_VOLTA));
            let de_depois = perto(Box::new(j + 1..partes.len())).map(|t| comeco(t, EM_VOLTA));
            let em_volta: Vec<String> = [de_antes, de_depois].into_iter().flatten().collect();
            let nomes: Vec<&str> = titulos.iter().map(|t| t.1.as_str()).collect();
            blocos.push(Bloco {
                modalidade: m,
                texto: b.trim_end().to_string(),
                secao: nomes.join(" > "),
                pagina: paginado.then_some(i + 1),
                antes,
                ancora: ancora.clone(),
                contexto: em_volta.join("\n…\n"),
            });
        }
        paginas.push(prosa.join("\n\n"));
    }
    (!blocos.is_empty()).then(|| Separado {
        prosa: paginas.join("\x0c"),
        blocos,
    })
}

/// O começo de `t` com até `n` caracteres, sem partir palavra.
fn comeco(t: &str, n: usize) -> String {
    match t.char_indices().nth(n) {
        None => t.to_string(),
        Some((fim, _)) => {
            let fim = t[..fim].rfind(char::is_whitespace).unwrap_or(fim);
            t[..fim].trim_end().to_string()
        }
    }
}

impl Separado {
    /// Os pedaços do texto corrido com os dos blocos no meio, na ordem do documento.
    pub fn juntar(self, prosa: Vec<Pedaco>, tamanho: usize, medir: Medir) -> Vec<Pedaco> {
        let mut out = Vec::with_capacity(prosa.len() + self.blocos.len());
        let mut prosa = prosa.into_iter().peekable();
        let mut antes = 0;
        for b in self.blocos {
            if b.antes > antes {
                antes = b.antes;
                let n = quantos_antes(prosa.clone(), &b);
                out.extend(prosa.by_ref().take(n));
            }
            for texto in partir(&b, tamanho, medir) {
                out.push(Pedaco {
                    texto,
                    secao: b.secao.clone(),
                    pagina: b.pagina,
                    contexto: b.contexto.clone(),
                    modalidade: b.modalidade,
                    ..Default::default()
                });
            }
        }
        out.extend(prosa);
        for (i, p) in out.iter_mut().enumerate() {
            p.posicao = i;
        }
        out
    }
}

/// Quantos dos pedaços que faltam vêm antes do bloco: até o que tem o fim do último parágrafo
/// ou, se o corte o partiu, até o último da mesma seção e página.
fn quantos_antes(prosa: impl Iterator<Item = Pedaco>, b: &Bloco) -> usize {
    let junto = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let fim = junto(&cauda(&b.ancora, 40));
    let mut da_secao = 0;
    for (i, p) in prosa.enumerate() {
        if !fim.is_empty() && p.pagina <= b.pagina && junto(&p.texto).contains(&fim) {
            return i + 1;
        }
        if p.secao == b.secao && p.pagina == b.pagina {
            da_secao = i + 1;
        }
    }
    da_secao
}

/// O bloco em partes de até `tamanho`, cada uma com a marca e a legenda.
fn partir(b: &Bloco, tamanho: usize, medir: Medir) -> Vec<String> {
    if medir(&b.texto) <= tamanho {
        return vec![b.texto.clone()];
    }
    if b.modalidade == Modalidade::Tabela {
        return partir_tabela(&b.texto, tamanho, medir);
    }
    let regras = Regras::padrao();
    let topo = b.texto.lines().next().unwrap_or_default();
    let resto = b.texto[topo.len()..].trim();
    if resto.is_empty() || medir(topo) > tamanho / 2 {
        let partes = regras.partir(&b.texto, tamanho, medir);
        return partes.iter().map(|p| p.trim().to_string()).collect();
    }
    let espaco = tamanho.saturating_sub(medir(topo) + 1);
    let partes = regras.partir(resto, espaco, medir);
    let partes = partes.iter().map(|p| p.trim());
    partes
        .filter(|p| !p.is_empty())
        .map(|p| format!("{topo}\n{p}"))
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::corte::{Corte, Receita};
    use crate::Hash;

    async fn cortar(texto: &str) -> Vec<Pedaco> {
        let r = Receita::from(Corte::padrao());
        r.cortar("a.pdf", texto, &Hash::default()).await.unwrap()
    }

    const DOC: &str = "# Guia\n\nIntrodução da ação.\n\n[Tabela] Tabela 1: Prazos\n| A | B |\n|---|---|\n| 1 | 2 |\n\nDepois da tabela.\n\n## Contas\n\n[Equação] $$x = 1$$\n\nFim.";

    #[tokio::test]
    async fn cada_bloco_ganha_pedaco_com_secao_e_ordem() {
        let ps = cortar(DOC).await;
        let vistos: Vec<(&str, &str)> = ps
            .iter()
            .filter(|p| !p.modalidade.e_texto())
            .map(|p| (p.modalidade.nome(), p.secao.as_str()))
            .collect();
        assert_eq!(vistos, [("tabela", "Guia"), ("equacao", "Guia > Contas")]);
        assert!(ps.iter().enumerate().all(|(i, p)| p.posicao == i));
        let tabela = ps.iter().find(|p| p.modalidade == Modalidade::Tabela);
        let tabela = tabela.unwrap();
        assert!(tabela
            .texto
            .starts_with("[Tabela] Tabela 1: Prazos\n| A | B |"));
        assert_eq!(tabela.contexto, "Introdução da ação.\n…\nDepois da tabela.");
        // O texto corrido não repete a tabela.
        let prosa = ps.iter().filter(|p| p.modalidade.e_texto());
        assert!(prosa.clone().count() > 0);
        assert!(prosa.into_iter().all(|p| !p.texto.contains("| 1 |")));
    }

    #[tokio::test]
    async fn figura_fica_na_pagina_e_no_lugar_dela() {
        let ps = cortar(
            "Página um, com texto.\x0cAntes.\n\n[Figura] Figura 1: Planta\n\nDepois.\x0cTrês.",
        )
        .await;
        let i = ps.iter().position(|p| p.modalidade == Modalidade::Figura);
        let i = i.unwrap();
        assert_eq!(ps[i].pagina, Some(2));
        assert!(ps[..i].iter().all(|p| p.pagina <= Some(2)));
        assert!(ps[i + 1..].iter().any(|p| p.pagina == Some(3)));
    }

    #[test]
    fn tabela_grande_repete_a_legenda() {
        let linhas: String = (0..40).map(|i| format!("| item {i} | {i} |\n")).collect();
        let s = separar(&format!(
            "[Tabela] Tabela 2: Itens\n| Nome | N |\n|---|---|\n{linhas}"
        ));
        let ps = s.unwrap().juntar(vec![], 200, &|t| t.chars().count());
        assert!(ps.len() > 2);
        assert!(ps
            .iter()
            .all(|p| p.texto.contains("Tabela 2: Itens\n| Nome | N |")));
    }

    #[test]
    fn figura_com_muito_texto_repete_a_legenda() {
        let texto = "Texto lido na imagem: ação e reação. ".repeat(30);
        let s = separar(&format!("[Figura] Figura 3: Mapa\n{texto}")).unwrap();
        let ps = s.juntar(vec![], 200, &|t| t.chars().count());
        assert!(ps.len() > 2);
        for p in &ps {
            assert!(p.texto.starts_with("[Figura] Figura 3: Mapa\n"));
            assert!(p.texto.chars().count() <= 200);
        }
    }

    #[test]
    fn sem_bloco_marcado_nao_mexe() {
        assert!(separar("texto comum\n\noutro").is_none());
        assert!(separar("```\n[Figura] exemplo\n```\n\nTexto.").is_none());
        assert!(separar("A marca [Figura] no meio da frase.").is_none());
    }
}
