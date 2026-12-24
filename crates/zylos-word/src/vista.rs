//! O documento limpo: como fica com todas as alterações aceitas ou todas recusadas (F83.1).

use crate::leitura::{Bloco, Documento, Marca, Paragrafo, Pedaco};

/// Qual das duas leituras de um documento com alterações marcadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Versao {
    Aceita,
    Recusada,
}

/// Um parágrafo (ou uma linha de tabela) sem marcas.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Linha {
    pub numero: Option<String>,
    pub texto: String,
}

impl std::fmt::Display for Linha {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.numero {
            Some(n) => write!(f, "{n} {}", self.texto),
            None => f.write_str(&self.texto),
        }
    }
}

/// As linhas não vazias do documento na versão pedida. Comentários e notas ficam de fora.
pub fn linhas(d: &Documento, versao: Versao) -> Vec<Linha> {
    let mut saida = Vec::new();
    // Parágrafo cujo fim some nesta versão: o texto dele continua no parágrafo seguinte.
    let mut pendente = Linha::default();
    for bloco in &d.blocos {
        match bloco {
            Bloco::Paragrafo(p) => {
                let mut linha = std::mem::take(&mut pendente);
                linha.texto.push_str(&texto(p, versao));
                if !existe(&p.fim, versao) {
                    pendente = linha;
                    continue;
                }
                linha.numero = numero(p, versao);
                guardar(linha, &mut saida);
            }
            Bloco::Linha { celulas, marca } if existe(marca, versao) => {
                let celulas: Vec<String> = celulas.iter().map(|c| celula(c, versao)).collect();
                if celulas.iter().any(|c| !c.is_empty()) {
                    let texto = celulas.join(" | ");
                    saida.push(Linha {
                        numero: None,
                        texto,
                    });
                }
            }
            Bloco::Linha { .. } => {}
        }
    }
    guardar(pendente, &mut saida);
    saida
}

fn guardar(mut linha: Linha, saida: &mut Vec<Linha>) {
    linha.texto = linha.texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if !linha.texto.is_empty() {
        saida.push(linha);
    }
}

fn existe(m: &Marca, versao: Versao) -> bool {
    match versao {
        Versao::Aceita => m.excluido.is_none(),
        Versao::Recusada => m.incluido.is_none(),
    }
}

fn numero(p: &Paragrafo, versao: Versao) -> Option<String> {
    match versao {
        Versao::Aceita => p.numero.clone(),
        Versao::Recusada => p.numero_antes.clone(),
    }
}

fn texto(p: &Paragrafo, versao: Versao) -> String {
    p.pedacos
        .iter()
        .filter_map(|pedaco| match pedaco {
            Pedaco::Texto { texto, marca } if existe(marca, versao) => Some(texto.as_str()),
            _ => None,
        })
        .collect()
}

fn celula(paragrafos: &[Paragrafo], versao: Versao) -> String {
    let textos: Vec<String> = paragrafos
        .iter()
        .map(|p| {
            let t = texto(p, versao);
            t.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .filter(|t| !t.is_empty())
        .collect();
    textos.join(" / ")
}
