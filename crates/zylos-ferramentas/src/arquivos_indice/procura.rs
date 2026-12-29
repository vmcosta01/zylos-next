//! O que a pessoa procura: como um nome casa e em que ordem os achados aparecem.

/// Pastas que os programas enchem sozinhos: o que está nelas vai para o fim da lista.
const PASTAS_RUIDOSAS: [&str; 5] = [".git", "node_modules", "target", ".venv", "__pycache__"];

pub(super) fn ruidosa(pasta: &str) -> bool {
    PASTAS_RUIDOSAS.contains(&pasta)
}

/// Minúsculas e sem acento, para "peticao" achar "Petição".
pub(super) fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outra => outra,
        })
        .collect()
}

#[derive(Debug)]
pub(crate) struct Procura {
    /// Já normalizado, sem espaços sobrando.
    texto: String,
    curinga: bool,
}

/// Quanto o nome se parece com o procurado; o menor vem primeiro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Semelhanca {
    /// O nome inteiro, com ou sem a extensão.
    Igual,
    Comeca,
    Contem,
}

impl Procura {
    /// `None` quando o texto não tem nada além de espaços e asteriscos.
    pub(crate) fn nova(texto: &str) -> Option<Self> {
        if texto.chars().all(|c| c.is_whitespace() || c == '*') {
            return None;
        }
        let curinga = texto.contains(['*', '?']);
        let texto = normalizar(texto);
        let texto = if curinga {
            texto.trim().to_owned()
        } else {
            texto.split_whitespace().collect::<Vec<_>>().join(" ")
        };
        (!texto.is_empty()).then_some(Self { texto, curinga })
    }

    /// `nome` é o nome como está no disco.
    pub(crate) fn casa(&self, nome: &str) -> bool {
        self.casa_normalizado(&normalizar(nome))
    }

    pub(super) fn casa_normalizado(&self, nome: &str) -> bool {
        if self.curinga {
            casa_curinga(&self.texto, nome)
        } else {
            self.texto.split(' ').all(|palavra| nome.contains(palavra))
        }
    }

    /// O maior trecho que todo nome que casa tem de conter; vazio em curingas como "?*".
    #[cfg(any(windows, test))]
    pub(super) fn maior_trecho(&self) -> &str {
        let separadores: &[char] = if self.curinga { &['*', '?'] } else { &[' '] };
        self.texto
            .split(separadores)
            .max_by_key(|trecho| trecho.len())
            .unwrap_or_default()
    }

    /// Todo nome que contém `maior_trecho` casa: não há mais nada a conferir.
    #[cfg(any(windows, test))]
    pub(super) fn basta_o_trecho(&self) -> bool {
        !self.curinga && !self.texto.contains(' ')
    }

    pub(super) fn semelhanca(&self, nome_normalizado: &str) -> Semelhanca {
        match nome_normalizado.strip_prefix(self.texto.as_str()) {
            None => Semelhanca::Contem,
            Some("") => Semelhanca::Igual,
            Some(resto) if resto.starts_with('.') && !resto[1..].contains('.') => Semelhanca::Igual,
            Some(_) => Semelhanca::Comeca,
        }
    }
}

/// `*` vale qualquer sequência e `?` um caractere; o nome tem de casar inteiro. Quando não casa,
/// volta só ao último `*`, que engole mais um caractere: não explode com muitos asteriscos.
fn casa_curinga(padrao: &str, nome: &str) -> bool {
    let mut padrao = padrao.chars();
    let mut nome = nome.chars();
    let mut volta = None;
    loop {
        match (padrao.next(), nome.clone().next()) {
            (None, None) => return true,
            (Some('*'), _) => volta = Some((padrao.clone(), nome.clone())),
            (Some(p), Some(n)) if p == '?' || p == n => {
                nome.next();
            }
            _ => {
                let Some((depois_do_asterisco, resto)) = &mut volta else {
                    return false;
                };
                if resto.next().is_none() {
                    return false;
                }
                padrao = depois_do_asterisco.clone();
                nome = resto.clone();
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Achado {
    /// Relativo à pasta da busca, com `/`.
    pub(crate) caminho: String,
    pub(crate) pasta: bool,
}

/// Os melhores na frente: fora das pastas ruidosas, nome mais parecido, mais perto da base.
pub(crate) fn ordenar(achados: &mut [Achado], procura: &Procura) {
    achados.sort_by_cached_key(|achado| {
        let nome = achado.caminho.rsplit('/').next().unwrap_or_default();
        (
            achado.caminho.split('/').any(ruidosa),
            procura.semelhanca(&normalizar(nome)),
            achado.caminho.matches('/').count(),
            achado.caminho.clone(),
        )
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    fn casa(texto: &str, nome: &str) -> bool {
        Procura::nova(texto).unwrap().casa(nome)
    }

    #[test]
    fn acento_maiuscula_e_ordem_das_palavras_nao_importam() {
        assert!(casa("peticao", "Petição Inicial.docx"));
        assert!(casa("PETIÇÃO", "peticao.txt"));
        assert!(casa("acao", "ac\u{0327}a\u{0303}o.txt"));
        assert!(casa("contrato silva", "Silva - contrato social.docx"));
        assert!(!casa("contrato souza", "Silva - contrato social.docx"));
    }

    #[test]
    fn curinga_casa_o_nome_inteiro() {
        assert!(casa("*.pdf", "Contrato.PDF"));
        assert!(!casa("*.pdf", "contrato.pdf.bak"));
        assert!(!casa("contrato*", "meu contrato.pdf"));
        assert!(casa("a?a*.txt", "ação final.txt"));
        assert!(!casa("a??", "ab"));
        assert!(!casa(&"a*".repeat(100), &"b".repeat(255)));
    }

    #[test]
    fn so_espaco_e_asterisco_nao_e_procura() {
        assert!(Procura::nova(" * ").is_none());
        assert!(Procura::nova("").is_none());
        assert!(Procura::nova("?").is_some());
    }

    #[test]
    fn os_melhores_vem_primeiro() {
        let ordem = [
            "a/alvo.txt",
            "alvo antigo.txt",
            "meu alvo.txt",
            "a/meu alvo.txt",
            "b/meu alvo.txt",
            "node_modules/alvo",
        ];
        let mut achados: Vec<Achado> = ordem
            .iter()
            .rev()
            .map(|caminho| Achado {
                caminho: (*caminho).to_owned(),
                pasta: false,
            })
            .collect();
        ordenar(&mut achados, &Procura::nova("alvo").unwrap());
        let caminhos: Vec<&str> = achados.iter().map(|a| a.caminho.as_str()).collect();
        assert_eq!(caminhos, ordem);
    }
}
