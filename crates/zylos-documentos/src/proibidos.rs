//! F45.7: lista de termos proibidos (keep-out) conferida em textos. O repositório é público:
//! a lista do CI guarda só impressões SHA-256; a lista local pode ter o termo em claro.

use std::collections::{BTreeSet, HashMap};

use sha2::{Digest, Sha256};

/// A impressão não diz quantas palavras o termo tem: as conferidas param aqui. O termo em claro
/// pode ter qualquer tamanho.
const MAX_PALAVRAS: usize = 6;

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        outro => outro,
    }
}

/// Palavras em minúsculas, sem acento, separadas em tudo que não é letra nem dígito.
pub fn normalizar(t: &str) -> Vec<String> {
    let normalizado: String = t.to_lowercase().chars().map(sem_acento).collect();
    normalizado
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// `sha256:` + hex do SHA-256 das palavras normalizadas, separadas por espaço.
pub fn impressao(termo: &str) -> String {
    let juntas = normalizar(termo).join(" ");
    let hex: String = Sha256::digest(juntas.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

fn e_impressao(linha: &str) -> bool {
    linha
        .strip_prefix("sha256:")
        .is_some_and(|hex| hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

/// A lista: impressão → o termo em claro, quando ele veio em claro.
#[derive(Debug, Default)]
pub struct Lista {
    termos: HashMap<String, Option<String>>,
    /// Quantas palavras seguidas conferir.
    tamanhos: BTreeSet<usize>,
}

/// Um termo da lista achado numa linha do texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achado {
    /// Começa em 1.
    pub linha: usize,
    /// `None` quando o termo veio só pela impressão.
    pub termo: Option<String>,
    pub impressao: String,
}

impl Lista {
    /// Uma entrada por linha; vazias e começadas por `#` ficam de fora.
    pub fn ler(texto: &str) -> Lista {
        let mut lista = Lista::default();
        for linha in texto.lines().map(str::trim) {
            if linha.is_empty() || linha.starts_with('#') {
                continue;
            }
            if e_impressao(linha) {
                lista.termos.insert(linha.to_ascii_lowercase(), None);
                lista.tamanhos.extend(1..=MAX_PALAVRAS);
                continue;
            }
            let palavras = normalizar(linha).len();
            if palavras == 0 {
                continue;
            }
            lista.tamanhos.insert(palavras);
            lista
                .termos
                .insert(impressao(linha), Some(linha.to_string()));
        }
        lista
    }

    pub fn vazia(&self) -> bool {
        self.termos.is_empty()
    }

    /// Cada sequência de palavras seguidas de cada linha, comparada pela impressão.
    pub fn conferir(&self, texto: &str) -> Vec<Achado> {
        let mut achados = Vec::new();
        for (i, linha) in texto.lines().enumerate() {
            let palavras = normalizar(linha);
            let mut vistas = Vec::new();
            for inicio in 0..palavras.len() {
                for tamanho in &self.tamanhos {
                    let Some(trecho) = palavras.get(inicio..inicio + tamanho) else {
                        break;
                    };
                    let marca = impressao(&trecho.join(" "));
                    let Some(termo) = self.termos.get(&marca) else {
                        continue;
                    };
                    if vistas.contains(&marca) {
                        continue;
                    }
                    vistas.push(marca.clone());
                    achados.push(Achado {
                        linha: i + 1,
                        termo: termo.clone(),
                        impressao: marca,
                    });
                }
            }
        }
        achados
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn termo_em_claro_acha_com_acento_e_maiusculas_diferentes() {
        let lista = Lista::ler("José Silva\n");
        let achados = lista.conferir("primeira linha\nfalou com jose  SILVA ontem");
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].linha, 2);
        assert_eq!(achados[0].termo.as_deref(), Some("José Silva"));
    }

    #[test]
    fn impressao_acha_sem_o_termo_na_lista() {
        let lista = Lista::ler(&impressao("Projeto Ômega"));
        let achados = lista.conferir("o projeto omega começa amanhã");
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].termo, None);
    }

    #[test]
    fn palavra_parcial_nao_acha() {
        assert!(Lista::ler("ana").conferir("uma banana").is_empty());
    }

    #[test]
    fn comentario_e_linha_vazia_ficam_de_fora() {
        assert!(Lista::ler("# segredo\n\n   \n").vazia());
    }

    /// 293: a frase longa era descartada sem aviso, e a pessoa achava que ela valia.
    #[test]
    fn termo_longo_em_claro_tambem_vale() {
        let lista = Lista::ler("ana\num dois três quatro cinco seis sete\n");
        let achados = lista.conferir("a Ana\ndisse: Um, dois, tres, quatro cinco seis SETE oito");
        let linhas: Vec<usize> = achados.iter().map(|a| a.linha).collect();
        assert_eq!(linhas, [1, 2]);
        assert!(lista.conferir("um dois três quatro cinco seis").is_empty());
    }
}
