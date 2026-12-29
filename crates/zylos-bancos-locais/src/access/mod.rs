//! Access antigo (`.mdb`): Jet 3 (Access 97) e Jet 4 (2000 a 2003), sempre lido de uma cópia
//! (F73.10). O `.accdb` do Access 2007 em diante é reconhecido e recusado.

mod arquivo;
mod definicao;
mod valores;

use std::path::Path;

use crate::erro::{ClasseErro, ErroBanco, Resultado};
use crate::{BancoLocal, Coluna, Indice, Pagina, Tabela, Valor};
use arquivo::{malformado, u32_em, Arquivo};
use definicao::{Campo, Definicao, LOGICO};

const COPIAR_DE_NOVO: &str = "copie de novo com o programa fechado";
/// A definição do catálogo (`MSysObjects`) está sempre aqui.
const CATALOGO: u32 = 2;
const MAX_TABELAS: usize = 5000;
const LIGADA: &str = "tabela ligada a outro banco; aponte o arquivo onde ela mora";

struct Entrada {
    nome: String,
    /// Página da definição; `None` = a tabela mora em outro banco.
    pagina: Option<u32>,
}

/// Um banco `.mdb` inteiro.
pub struct Access {
    arquivo: Arquivo,
    tabelas: Vec<Entrada>,
}

/// Onde a leitura está: página, pela ordem no mapa da tabela, e registro nela.
type Lugar = (usize, u16);

impl Access {
    /// `codificacao` vale mais que a do arquivo, e só para o Access 97.
    pub fn abrir(caminho: &Path, teto: u64, codificacao: Option<&str>) -> Resultado<Self> {
        let arquivo = Arquivo::abrir(caminho, teto, codificacao)?;
        let mut tabelas = catalogo(&arquivo)?;
        tabelas.sort_by(|a, b| a.nome.cmp(&b.nome));
        Ok(Self { arquivo, tabelas })
    }

    fn entrada(&self, nome: &str) -> Resultado<&Entrada> {
        let procurado = nome.to_lowercase();
        let igual = |e: &&Entrada| e.nome.to_lowercase() == procurado;
        self.tabelas.iter().find(igual).ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::Selecao,
                format!("a tabela {nome} não existe no banco"),
                "veja a estrutura de novo",
            )
        })
    }

    fn definicao(&self, e: &Entrada) -> Resultado<(u32, Definicao)> {
        let pagina = e.pagina.ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::NaoSuportado,
                format!("{} é uma tabela ligada a outro banco", e.nome),
                "aponte o arquivo onde ela mora",
            )
        })?;
        Ok((pagina, definicao::ler(&self.arquivo, pagina)?))
    }

    /// Tabela com defeito aparece com o motivo, sem esconder as outras.
    fn descrever(&self, e: &Entrada) -> Tabela {
        let ilegivel = |motivo: String| Tabela {
            nome: e.nome.clone(),
            colunas: Vec::new(),
            linhas: None,
            ilegivel: Some(motivo),
        };
        if e.pagina.is_none() {
            return ilegivel(LIGADA.into());
        }
        let d = match self.definicao(e) {
            Ok((_, d)) => d,
            Err(erro) => return ilegivel(erro.to_string()),
        };
        let chave = d.indices.iter().find(|i| i.primario);
        let colunas = d.campos.iter().map(|c| {
            let na_chave = chave.and_then(|i| i.campos.iter().position(|n| *n == c.nome));
            Coluna {
                nome: c.nome.clone(),
                tipo: self.tipo(c),
                anulavel: c.tipo != LOGICO && na_chave.is_none(),
                chave: na_chave.and_then(|p| u32::try_from(p + 1).ok()),
            }
        });
        Tabela {
            nome: e.nome.clone(),
            colunas: colunas.collect(),
            linhas: Some(u64::from(d.linhas)),
            ilegivel: None,
        }
    }

    fn tipo(&self, c: &Campo) -> String {
        let nome = match c.tipo {
            LOGICO => "sim/não",
            0x02 => "byte",
            0x03 => "inteiro",
            0x04 => "inteiro longo",
            0x05 => "moeda",
            0x06 => "simples",
            0x07 => "duplo",
            0x08 => "data/hora",
            0x09 => return format!("binário({})", c.tamanho),
            0x0A => {
                let letras = c.tamanho / self.arquivo.versao().escolher(1, 2);
                return format!("texto({letras})");
            }
            0x0B => "objeto OLE",
            0x0C => "memorando",
            0x0F => "guid",
            definicao::DECIMAL => "decimal",
            outro => return format!("tipo 0x{outro:02x}"),
        };
        nome.into()
    }
}

/// Passa os registros da tabela a `usar`, a partir de um lugar, até ele devolver `false`.
/// Devolve onde parou; `None` = chegou ao fim.
fn percorrer(
    a: &Arquivo,
    pagina_da_tabela: u32,
    paginas: &[u32],
    inicio: Lugar,
    mut usar: impl FnMut(Vec<u8>) -> Resultado<bool>,
) -> Result<Option<Lugar>, (Lugar, ErroBanco)> {
    let mut primeiro = inicio.1;
    for (p, numero) in paginas.iter().enumerate().skip(inicio.0) {
        let erro = |i: u16| move |e: ErroBanco| ((p, i), e);
        let pagina = a.pagina(*numero).map_err(erro(primeiro))?;
        // O mapa também lista páginas de índice e de memo, e as que ficaram livres.
        if pagina[0] == 1 && u32_em(&pagina, 4).map_err(erro(primeiro))? == pagina_da_tabela {
            let total = a.quantos_registros(&pagina).map_err(erro(primeiro))?;
            for i in primeiro..total {
                let Some(registro) = a.registro(&pagina, i).map_err(erro(i))? else {
                    continue;
                };
                if !usar(registro).map_err(erro(i))? {
                    return Ok(Some((p, i)));
                }
            }
        }
        primeiro = 0;
    }
    Ok(None)
}

fn catalogo(a: &Arquivo) -> Resultado<Vec<Entrada>> {
    let d = definicao::ler(a, CATALOGO)?;
    let campo = |nome: &str| {
        d.campos
            .iter()
            .find(|c| c.nome == nome)
            .cloned()
            .ok_or_else(|| malformado(format!("o catálogo do banco não tem o campo {nome}")))
    };
    let campos = [
        campo("Name")?,
        campo("Id")?,
        campo("Type")?,
        campo("Flags")?,
    ];
    let mut tabelas = Vec::new();
    let mut ver = |registro: Vec<u8>| {
        let valores = valores::linha(a, &campos, &registro)?;
        let [Valor::Texto(nome), Valor::Inteiro(id), Valor::Inteiro(tipo), marcas] = &valores[..]
        else {
            return Ok(true);
        };
        let numero = |t: &str| t.parse::<i32>().unwrap_or_default() as u32;
        let marcas = match marcas {
            Valor::Inteiro(m) => numero(m),
            _ => 0,
        };
        // Tabelas do próprio Access.
        if marcas & 0x8000_0002 != 0 {
            return Ok(true);
        }
        let pagina = match tipo.as_str() {
            "1" => Some(numero(id) & 0x00FF_FFFF),
            "4" | "6" => None,
            _ => return Ok(true),
        };
        if tabelas.len() == MAX_TABELAS {
            return Err(malformado("o catálogo tem tabelas demais"));
        }
        tabelas.push(Entrada {
            nome: nome.clone(),
            pagina,
        });
        Ok(true)
    };
    percorrer(a, CATALOGO, &d.paginas, (0, 0), &mut ver).map_err(|(_, e)| e)?;
    Ok(tabelas)
}

impl BancoLocal for Access {
    fn tabelas(&self) -> Resultado<Vec<Tabela>> {
        Ok(self.tabelas.iter().map(|e| self.descrever(e)).collect())
    }

    fn tabela(&self, nome: &str) -> Resultado<Tabela> {
        Ok(self.descrever(self.entrada(nome)?))
    }

    fn indices(&self, tabela: &str) -> Resultado<Vec<Indice>> {
        let (_, d) = self.definicao(self.entrada(tabela)?)?;
        let outros = d.indices.into_iter().filter(|i| !i.primario);
        Ok(outros
            .map(|i| Indice {
                nome: i.nome,
                expressao: i.campos.join(", "),
                filtro: i.ignora_nulos.then(|| "ignora nulos".into()),
                unico: i.unico,
                garantido: i.unico,
            })
            .collect())
    }

    fn ler(&self, tabela: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina> {
        let (pagina, d) = self.definicao(self.entrada(tabela)?)?;
        let inicio = match depois {
            None => (0, 0),
            Some(depois) => self.lugar(depois, d.paginas.len())?,
        };
        let max = max.clamp(1, 1000);
        let mut linhas = Vec::new();
        let parada = percorrer(&self.arquivo, pagina, &d.paginas, inicio, |registro| {
            // Olha um adiante: só há continuação se há mais uma linha.
            if linhas.len() == max {
                return Ok(false);
            }
            linhas.push(valores::linha(&self.arquivo, &d.campos, &registro)?);
            Ok(true)
        });
        let continuacao = match parada {
            Ok(lugar) => lugar,
            // Entrega o que leu; a próxima página é que dá o erro.
            Err((lugar, _)) if !linhas.is_empty() => Some(lugar),
            Err((_, erro)) => return Err(erro),
        };
        Ok(Pagina {
            colunas: d.campos.into_iter().map(|c| c.nome).collect(),
            linhas,
            continuacao: continuacao.map(|(p, i)| format!("{}:{p}:{i}", self.impressao())),
        })
    }

    fn impressao(&self) -> &str {
        self.arquivo.impressao()
    }
}

impl Access {
    fn lugar(&self, depois: &str, paginas: usize) -> Resultado<Lugar> {
        let malformada = || {
            ErroBanco::novo(
                ClasseErro::Selecao,
                "continuação malformada",
                "recomece sem `depois`",
            )
        };
        let mut partes = depois.split(':');
        let impressao = partes.next();
        let p = partes.next().and_then(|p| p.parse().ok());
        let i = partes.next().and_then(|i| i.parse().ok());
        let (Some(p), Some(i), None) = (p, i, partes.next()) else {
            return Err(malformada());
        };
        if impressao != Some(self.impressao()) {
            return Err(ErroBanco::novo(
                ClasseErro::Mudou,
                "o arquivo mudou desde a página anterior",
                "recomece sem `depois`",
            ));
        }
        // Pular o mapa inteiro pareceria o fim da tabela.
        if p >= paginas {
            return Err(malformada());
        }
        Ok((p, i))
    }
}
