//! A tela em texto corrido, para os canais que não desenham (Telegram, WhatsApp, e-mail).

use crate::catalogo::biblioteca;
use crate::sessao::Sessao;
use crate::texto::{pedacos, Pedaco};
use crate::tipos::{Componente, Valor};
use crate::valor::para_texto;

const AVISO: &str = "(Os botões, os filtros e os dados ao vivo desta tela só funcionam no app.)";

/// A resposta com cada tela trocada pelo texto dela. Sem tela, volta igual.
pub fn em_texto(resposta: &str) -> String {
    let pedacos = pedacos(resposta).into_iter().map(|p| match p {
        Pedaco::Prosa(t) => t,
        Pedaco::Tela(programa, _) => tela(&programa),
    });
    pedacos.collect()
}

fn tela(programa: &str) -> String {
    let mut sessao = Sessao::nova(biblioteca());
    let ao_vivo = !sessao.texto(programa, true).is_empty();
    let mut e = Escritor {
        linhas: Vec::new(),
        so_no_app: ao_vivo,
    };
    if let Some(raiz) = sessao.tela().raiz {
        e.peca(&raiz);
    }
    if e.so_no_app {
        e.linhas.push(AVISO.into());
    }
    e.linhas.join("\n") + "\n"
}

struct Escritor {
    linhas: Vec<String>,
    /// A tela tem algo que o texto não mostra.
    so_no_app: bool,
}

impl Escritor {
    fn peca(&mut self, c: &Componente) {
        let texto = |n: &str| c.prop(n).map(para_texto).unwrap_or_default();
        match c.tipo.as_str() {
            "Texto" => self.linhas.push(texto("texto")),
            "Etiqueta" => self.linhas.push(format!("[{}]", texto("texto"))),
            "Numero" => {
                let detalhe = c.prop("detalhe").map(|d| format!(" ({})", para_texto(d)));
                let detalhe = detalhe.unwrap_or_default();
                self.linhas
                    .push(format!("{}: {}{detalhe}", texto("rotulo"), texto("valor")));
            }
            "Tabela" => {
                let colunas = pecas(c.prop("colunas"));
                let titulos = colunas.iter().map(|c| c.prop("titulo"));
                let dados: Vec<&[Valor]> = colunas.iter().map(|c| lista(c.prop("dados"))).collect();
                self.linha_de_tabela(titulos);
                self.linhas_de(&dados);
            }
            "Grafico" => {
                self.linhas.extend(c.prop("titulo").map(para_texto));
                let series = pecas(c.prop("series"));
                let mut dados = vec![lista(c.prop("rotulos"))];
                dados.extend(series.iter().map(|s| lista(s.prop("valores"))));
                if series.len() > 1 {
                    let vazio = Valor::texto("");
                    let nomes = series.iter().map(|s| s.prop("nome"));
                    self.linha_de_tabela(std::iter::once(Some(&vazio)).chain(nomes));
                }
                self.linhas_de(&dados);
            }
            "Botao" | "Campo" | "Escolha" | "Formulario" => self.so_no_app = true,
            _ => {
                self.linhas.extend(c.prop("titulo").map(para_texto));
                for filho in pecas(c.prop("itens")) {
                    self.peca(filho);
                }
            }
        }
    }

    fn linhas_de(&mut self, colunas: &[&[Valor]]) {
        for i in 0..colunas.iter().map(|c| c.len()).max().unwrap_or(0) {
            self.linha_de_tabela(colunas.iter().map(|c| c.get(i)));
        }
    }

    fn linha_de_tabela<'a>(&mut self, casas: impl Iterator<Item = Option<&'a Valor>>) {
        let casas = casas.map(|v| v.map(para_texto).unwrap_or_default());
        self.linhas.push(casas.collect::<Vec<_>>().join(" | "));
    }
}

fn lista(v: Option<&Valor>) -> &[Valor] {
    match v {
        Some(Valor::Lista(l)) => l,
        _ => &[],
    }
}

fn pecas(v: Option<&Valor>) -> Vec<&Componente> {
    let pecas = lista(v).iter().filter_map(|v| match v {
        Valor::Componente(c) => Some(c),
        _ => None,
    });
    pecas.collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_tela_vira_texto_e_avisa_do_que_ficou_no_app() {
        let r = "Segue:\n```openui\nroot = Tela([Numero(\"Total\", 3, \"hoje\"), t, Botao(\"Ver\")], \"Resumo\")\nt = Tabela([Coluna(\"A\", [1, 2]), Coluna(\"B\", [\"x\"])])\n```\nAté logo.";
        let certo =
            format!("Segue:\nResumo\nTotal: 3 (hoje)\nA | B\n1 | x\n2 | \n{AVISO}\nAté logo.");
        assert_eq!(em_texto(r), certo);
        assert_eq!(
            em_texto("```rust\nfn a() {}\n```"),
            "```rust\nfn a() {}\n```"
        );
    }
}
