//! O tipo de quem recebe uma chamada (F92.5): `x.abrir()` é do `Cofre` quando o código diz que
//! `x` é um `Cofre`. A leitura do arquivo anota o tipo como está escrito ([`Tipagem`]); aqui ele
//! vira o tipo certo entre os de mesmo nome do repositório. Na dúvida, a resposta é `None`: quem
//! chama trata a ligação como possível, nunca como certa.

use std::collections::HashMap;

use crate::resolver::{crate_de, CRATES_DE_FORA};
use crate::{SimboloNodo, TipoSimbolo};

/// Um tipo como o código o deixa claro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TipoEscrito {
    Nome {
        /// `Cofre` ou `crate::cofre::Cofre`.
        caminho: String,
        /// `Guarda<Cofre>`: um tipo de fora assim pode repassar a chamada ao de dentro.
        com_argumentos: bool,
    },
    /// O campo de um tipo.
    Campo(Box<TipoEscrito>, String),
    /// O que devolve uma função do tipo: `Cofre::novo()`.
    Retorno(Box<TipoEscrito>, String),
}

/// O que um arquivo diz sobre tipos.
#[derive(Debug, Default)]
pub(crate) struct Tipagem {
    /// Posição do uso no arquivo → tipo de quem recebe a chamada.
    pub receptores: HashMap<usize, TipoEscrito>,
    /// (struct, campo, tipo).
    pub campos: Vec<(String, String, TipoEscrito)>,
    /// (tipo, função, o que devolve).
    pub retornos: Vec<(String, String, TipoEscrito)>,
    /// Nome importado → caminho do `use`.
    pub importados: HashMap<String, String>,
}

/// De quem é a chamada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dono<'a> {
    DoRepositorio {
        nome: &'a str,
        pasta: &'a str,
    },
    /// Tipo de uma biblioteca, com o nome dele quando nenhum tipo do repositório o repete.
    DeFora {
        nome: Option<&'a str>,
    },
}

/// (tipo, campo ou função) → onde está escrito e com que tipo.
type Partes<'a> = HashMap<(&'a str, &'a str), Vec<(&'a str, &'a TipoEscrito)>>;

/// Tipos que o Rust põe em todo arquivo, e os recipientes comuns: eles nunca repassam a chamada
/// de um método ao que guardam.
const DA_BIBLIOTECA_PADRAO: &[&str] = &[
    "BTreeMap", "BTreeSet", "HashMap", "HashSet", "Mutex", "Option", "Result", "RwLock", "String",
    "Vec", "VecDeque",
];

/// Tudo o que o repositório diz sobre tipos.
#[derive(Default)]
pub(crate) struct Tipos<'a> {
    /// Nome → arquivos que definem um tipo com ele.
    definidos: HashMap<&'a str, Vec<&'a str>>,
    campos: Partes<'a>,
    retornos: Partes<'a>,
    importados: HashMap<&'a str, &'a HashMap<String, String>>,
    /// Nome do crate no código (`zylos_rag`) → pasta dele.
    crates: HashMap<String, &'a str>,
}

impl<'a> Tipos<'a> {
    pub fn novo(simbolos: &'a [SimboloNodo], tipagens: &'a [(&'a str, Tipagem)]) -> Self {
        let mut t = Self::default();
        for s in simbolos {
            let define = matches!(
                s.tipo,
                TipoSimbolo::Struct | TipoSimbolo::Enum | TipoSimbolo::Trait | TipoSimbolo::Tipo
            );
            if define && s.dono.is_none() {
                t.definidos.entry(&s.nome).or_default().push(&s.arquivo);
            }
        }
        for arquivos in t.definidos.values_mut() {
            arquivos.dedup();
        }
        for (arquivo, tipagem) in tipagens {
            for (partes, lista) in [
                (&mut t.campos, &tipagem.campos),
                (&mut t.retornos, &tipagem.retornos),
            ] {
                for (dono, nome, tipo) in lista {
                    let lugar = partes.entry((dono.as_str(), nome.as_str())).or_default();
                    lugar.push((*arquivo, tipo));
                }
            }
            t.importados.insert(*arquivo, &tipagem.importados);
            let pasta = crate_de(arquivo);
            let nome = pasta.rsplit('/').next().unwrap_or(pasta);
            t.crates.insert(nome.replace('-', "_"), pasta);
        }
        t
    }

    /// De quem é o tipo escrito em `arquivo`. `None` quando a leitura não garante.
    pub fn dono(&self, tipo: &'a TipoEscrito, arquivo: &'a str) -> Option<Dono<'a>> {
        match tipo {
            TipoEscrito::Nome {
                caminho,
                com_argumentos,
            } => self.pelo_nome(caminho, *com_argumentos, arquivo),
            TipoEscrito::Campo(de, campo) => {
                let dono = self.dono(de, arquivo)?;
                let (tipo, onde) = unico(&self.campos, dono, campo)?;
                self.dono(tipo, onde)
            }
            TipoEscrito::Retorno(de, funcao) => {
                let dono = self.dono(de, arquivo)?;
                if let Some((tipo, onde)) = unico(&self.retornos, dono, funcao) {
                    return self.dono(tipo, onde);
                }
                // `Default` e `From` devolvem sempre o próprio tipo; nos de fora, `new` também.
                let devolve_o_proprio = match dono {
                    _ if matches!(funcao.as_str(), "default" | "from") => true,
                    Dono::DeFora { .. } => matches!(funcao.as_str(), "new" | "with_capacity"),
                    Dono::DoRepositorio { .. } => false,
                };
                devolve_o_proprio.then_some(dono)
            }
        }
    }

    fn pelo_nome(
        &self,
        escrito: &'a str,
        com_argumentos: bool,
        arquivo: &'a str,
    ) -> Option<Dono<'a>> {
        let (primeiro, resto) = escrito.split_once("::").unwrap_or((escrito, ""));
        let importado = self.importados.get(arquivo).and_then(|i| i.get(primeiro));
        // `use a::b;` e depois `b::T`: o caminho começa pelo do `use`.
        let inicio = importado.map_or(primeiro, String::as_str);
        let nome = match resto.is_empty() {
            true => inicio.rsplit("::").next()?,
            false => resto.rsplit("::").next()?,
        };
        let definidos = self.definidos.get(nome).map_or(&[][..], Vec::as_slice);
        let aqui = definidos.contains(&arquivo);
        let do_repositorio = |onde: &'a str| Dono::DoRepositorio {
            nome,
            pasta: crate_de(onde),
        };
        let de_fora = Dono::DeFora {
            nome: definidos.is_empty().then_some(nome),
        };
        if importado.is_none() && resto.is_empty() {
            let no_crate = definidos
                .iter()
                .filter(|a| crate_de(a) == crate_de(arquivo));
            if aqui {
                return (no_crate.count() == 1).then(|| do_repositorio(arquivo));
            }
            return match definidos {
                [] => DA_BIBLIOTECA_PADRAO.contains(&nome).then_some(de_fora),
                // Veio num `use super::*`.
                [um] if crate_de(um) == crate_de(arquivo) => Some(do_repositorio(um)),
                _ => None,
            };
        }
        // Importado e também definido aqui (num `mod` de testes, por exemplo): são dois.
        if aqui && importado.is_some() {
            return None;
        }
        let raiz = inicio.split("::").next()?;
        if CRATES_DE_FORA.contains(&raiz) {
            let repassa = com_argumentos && !DA_BIBLIOTECA_PADRAO.contains(&nome);
            return (!repassa).then_some(de_fora);
        }
        let pasta = match raiz {
            "crate" | "self" | "super" => crate_de(arquivo),
            _ => self.crates.get(raiz).copied()?,
        };
        let no_crate: Vec<&str> = definidos
            .iter()
            .copied()
            .filter(|a| crate_de(a) == pasta)
            .collect();
        // Dois tipos iguais no mesmo crate: os métodos de um se confundiriam com os do outro.
        match no_crate[..] {
            [um] => Some(do_repositorio(um)),
            _ => None,
        }
    }
}

/// A parte `nome` do tipo, quando só há uma.
fn unico<'a>(
    partes: &Partes<'a>,
    dono: Dono<'a>,
    nome: &'a str,
) -> Option<(&'a TipoEscrito, &'a str)> {
    let Dono::DoRepositorio { nome: tipo, pasta } = dono else {
        return None;
    };
    let mut no_crate = partes
        .get(&(tipo, nome))?
        .iter()
        .filter(|(arquivo, _)| crate_de(arquivo) == pasta);
    match (no_crate.next(), no_crate.next()) {
        (Some((arquivo, tipo)), None) => Some((tipo, arquivo)),
        _ => None,
    }
}
