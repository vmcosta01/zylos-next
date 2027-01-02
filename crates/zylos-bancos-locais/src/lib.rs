//! Bancos locais lidos com segurança (F73.7 a F73.10): SQLite, dBase/FoxPro, Access antigo e
//! servidores.
//!
//! Regras de todos os leitores: nada é gravado no banco do programa, arquivo é lido numa cópia
//! privada ([`copia`]), toda leitura tem teto, e o que não dá para afirmar vira erro com tipo e
//! remédio ([`erro::ErroBanco`]), nunca um valor inventado.

pub mod access;
pub mod copia;
pub mod dbf;
pub mod dialeto;
pub mod erro;
mod indices_dbf;
pub mod paginas;
pub mod servidores;
pub mod sqlite;

use serde::{Deserialize, Serialize};

pub use erro::{ClasseErro, ErroBanco, Resultado};

/// Um valor lido. Número grande e decimal vão como texto para não perder dígito no JSON.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "valor", rename_all = "snake_case")]
pub enum Valor {
    Nulo,
    /// Inteiro de 64 bits em texto decimal.
    Inteiro(String),
    /// Decimal ou ponto flutuante, em texto.
    Decimal(String),
    Texto(String),
    /// `AAAA-MM-DD` ou `AAAA-MM-DDTHH:MM:SS`.
    Data(String),
    Logico(bool),
    /// Começo do conteúdo em hexadecimal e o tamanho de verdade em bytes.
    Binario {
        hex: String,
        bytes: u64,
    },
}

impl Valor {
    /// O valor como a pessoa o veria (nulo é vazio).
    pub fn texto(&self) -> String {
        match self {
            Valor::Nulo => String::new(),
            Valor::Inteiro(s) | Valor::Decimal(s) | Valor::Texto(s) | Valor::Data(s) => s.clone(),
            Valor::Logico(b) => if *b { "sim" } else { "não" }.to_string(),
            Valor::Binario { hex, bytes } => format!("0x{hex} ({bytes} bytes)"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coluna {
    pub nome: String,
    /// O tipo como o banco o declara.
    pub tipo: String,
    pub anulavel: bool,
    /// Posição na chave primária (1 = primeira); `None` = fora da chave.
    pub chave: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tabela {
    pub nome: String,
    pub colunas: Vec<Coluna>,
    /// `None` = não contado (nunca "zero" por falta de informação).
    pub linhas: Option<u64>,
    /// Por que esta tabela não pode ser lida (visão, tabela virtual), se for o caso.
    pub ilegivel: Option<String>,
}

impl Tabela {
    /// Colunas da chave primária, na ordem dela.
    pub fn chave(&self) -> Vec<&str> {
        let mut c: Vec<_> = self.colunas.iter().filter(|c| c.chave.is_some()).collect();
        c.sort_by_key(|c| c.chave);
        c.into_iter().map(|c| c.nome.as_str()).collect()
    }
}

/// Um índice do programa: pista de qual coluna ele usa para achar um registro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Indice {
    pub nome: String,
    pub expressao: String,
    pub filtro: Option<String>,
    /// Mostra só o primeiro de cada valor, mas não impede repetidos.
    pub unico: bool,
    /// O banco recusa valor repetido.
    pub garantido: bool,
}

/// Uma página de linhas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pagina {
    pub colunas: Vec<String>,
    pub linhas: Vec<Vec<Valor>>,
    /// Passe em `depois` para a próxima página; `None` = acabou.
    pub continuacao: Option<String>,
}

/// Um banco em arquivo, já copiado e pronto para ler.
pub trait BancoLocal: Send {
    fn tabelas(&self) -> Resultado<Vec<Tabela>>;
    /// Uma tabela só. Quem guarda cada tabela num arquivo não precisa abrir as outras.
    fn tabela(&self, nome: &str) -> Resultado<Tabela> {
        self.tabelas()?
            .into_iter()
            .find(|t| t.nome == nome)
            .ok_or_else(|| {
                ErroBanco::novo(
                    ClasseErro::Selecao,
                    format!("a tabela {nome} não existe no banco"),
                    "veja a estrutura de novo",
                )
            })
    }
    /// Índices que o leitor conhece, além da chave que já está em [`Tabela`].
    fn indices(&self, _tabela: &str) -> Resultado<Vec<Indice>> {
        Ok(Vec::new())
    }
    /// Lê até `max` linhas de uma tabela, na ordem física ou da chave. `depois` é a
    /// `continuacao` da página anterior; se os arquivos mudaram desde então, erro `Mudou`.
    fn ler(&self, tabela: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina>;
    /// SHA-256 do que foi copiado: muda quando o banco muda.
    fn impressao(&self) -> &str;
    /// A impressão sai do conteúdo inteiro? Com `false` (servidor, pasta de dBase), a mesma
    /// impressão não prova que as linhas são as mesmas: quem compara tem de olhar as linhas.
    fn impressao_cobre_o_conteudo(&self) -> bool {
        true
    }
}
