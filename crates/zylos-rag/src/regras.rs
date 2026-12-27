//! Regras de corte como dados (F74.10): níveis de delimitadores num TOML, do mais natural
//! (parágrafo) ao mais forçado (palavra). O padrão, em português, é `regras_pt_br.toml`.
//!
//! Nada se perde: as partes são fatias vizinhas do texto e, juntas, devolvem o original.
//! Ideia das `RecursiveRules` do feyninc/chonkie (MIT).

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Mede um texto: tokens ou caracteres.
pub type Medir<'a> = &'a dyn Fn(&str) -> usize;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regras {
    pub nome: String,
    /// Palavras (em minúsculas) cujo ponto não termina frase.
    #[serde(default)]
    pub abreviacoes: Vec<String>,
    #[serde(rename = "nivel", default)]
    pub niveis: Vec<Nivel>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nivel {
    pub nome: String,
    pub delimitadores: Vec<String>,
}

impl Regras {
    pub fn padrao() -> &'static Regras {
        static PADRAO: OnceLock<Regras> = OnceLock::new();
        PADRAO.get_or_init(|| {
            // O arquivo embutido é conferido em teste; a reserva existe para nunca derrubar.
            Self::de_toml(include_str!("regras_pt_br.toml")).unwrap_or_else(|_| Regras {
                nome: "reserva".into(),
                abreviacoes: vec![],
                niveis: vec![Nivel {
                    nome: "palavra".into(),
                    delimitadores: vec![" ".into()],
                }],
            })
        })
    }

    pub fn de_toml(t: &str) -> Result<Regras, String> {
        let r: Regras = toml::from_str(t).map_err(|e| format!("regras de corte: {e}"))?;
        if r.niveis.is_empty() {
            return Err("regras de corte: falta pelo menos um [[nivel]]".into());
        }
        for n in &r.niveis {
            if n.delimitadores.is_empty() || n.delimitadores.iter().any(String::is_empty) {
                return Err(format!(
                    "regras de corte: o nível {:?} tem delimitador vazio ou nenhum",
                    n.nome
                ));
            }
        }
        Ok(r)
    }

    /// Identidade do conteúdo (comentário no TOML não muda): vai na receita do corte.
    pub fn impressao(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        let h = format!("{:x}", Sha256::digest(json.as_bytes()));
        h.chars().take(8).collect()
    }

    /// Frases (níveis `paragrafo` e `frase`), cada uma com o seu delimitador no fim.
    pub fn frases<'a>(&self, texto: &'a str) -> Vec<&'a str> {
        let ds: Vec<&str> = self
            .niveis
            .iter()
            .filter(|n| n.nome == "paragrafo" || n.nome == "frase")
            .flat_map(|n| n.delimitadores.iter().map(String::as_str))
            .collect();
        self.dividir(texto, &ds)
    }

    /// Frases de um parágrafo quebrado em linhas: a quebra de linha só termina a frase depois do
    /// ponto.
    pub(crate) fn frases_corridas<'a>(&self, texto: &'a str) -> Vec<&'a str> {
        let fins = [". ", "! ", "? ", "… ", ".\n", "!\n", "?\n", "…\n", "\n\n"];
        self.dividir(texto, &fins)
    }

    /// Partes de até `max`, cortando no delimitador mais natural que resolver. Só um caractere
    /// sozinho pode medir mais que `max`.
    pub fn partir<'a>(&self, texto: &'a str, max: usize, medir: Medir) -> Vec<&'a str> {
        let mut out = Vec::new();
        self.descer(texto, 0, max.max(1), medir, &mut out);
        out
    }

    fn descer<'a>(
        &self,
        texto: &'a str,
        nivel: usize,
        max: usize,
        medir: Medir,
        out: &mut Vec<&'a str>,
    ) {
        if texto.is_empty() {
            return;
        }
        if medir(texto) <= max {
            out.push(texto);
            return;
        }
        for (n, regra) in self.niveis.iter().enumerate().skip(nivel) {
            let ds: Vec<&str> = regra.delimitadores.iter().map(String::as_str).collect();
            let partes = self.dividir(texto, &ds);
            if partes.len() > 1 {
                for g in juntar(texto, &partes, max, medir) {
                    self.descer(g, n + 1, max, medir, out);
                }
                return;
            }
        }
        // Sem delimitador: tantos caracteres quantos couberem.
        let mut resto = texto;
        while !resto.is_empty() {
            let fins: Vec<usize> = resto
                .char_indices()
                .map(|(i, c)| i + c.len_utf8())
                .take(max.saturating_mul(16))
                .collect();
            let cabem = fins.partition_point(|f| medir(&resto[..*f]) <= max);
            let fim = fins
                .get(cabem.saturating_sub(1))
                .copied()
                .unwrap_or(resto.len());
            out.push(&resto[..fim]);
            resto = &resto[fim..];
        }
    }

    /// Corta depois de cada delimitador (o mais longo em cada ponto), levando junto os espaços
    /// que vêm depois.
    fn dividir<'a>(&self, texto: &'a str, ds: &[&str]) -> Vec<&'a str> {
        let mut out = Vec::new();
        let (mut ini, mut i) = (0, 0);
        while let Some(c) = texto[i..].chars().next() {
            let d = ds
                .iter()
                .filter(|d| texto[i..].starts_with(**d))
                .max_by_key(|d| d.len());
            let Some(d) = d.filter(|d| !d.starts_with('.') || self.termina(&texto[ini..i])) else {
                i += c.len_utf8();
                continue;
            };
            i += d.len();
            i += texto[i..].len() - texto[i..].trim_start().len();
            out.push(&texto[ini..i]);
            ini = i;
        }
        if ini < texto.len() {
            out.push(&texto[ini..]);
        }
        out
    }

    /// O ponto que vem depois de `antes` termina a frase? Não termina depois de abreviação, de
    /// inicial ("J. Silva") nem de número no começo da linha ("1. Item").
    fn termina(&self, antes: &str) -> bool {
        // Só o fim interessa; olhar tudo a cada ponto ficaria lento numa linha gigante.
        let ini = antes.char_indices().rev().nth(200).map_or(0, |(i, _)| i);
        let antes = &antes[ini..];
        let linha = antes.rsplit('\n').next().unwrap_or(antes);
        let palavra = linha
            .rsplit(|c: char| c.is_whitespace() || matches!(c, '(' | '[' | '"' | '“'))
            .next()
            .unwrap_or(linha);
        let mut cs = palavra.chars();
        let inicial = cs.next().is_some_and(char::is_uppercase) && cs.next().is_none();
        let item = linha.trim_start() == palavra
            && palavra.chars().all(|c| c.is_ascii_digit() || c == '.');
        !inicial && !item && !self.abreviacoes.contains(&palavra.to_lowercase())
    }
}

/// Junta partes vizinhas de `texto` de forma gulosa, até `max`. Uma parte que sozinha passa de
/// `max` sai sozinha.
pub fn juntar<'a>(texto: &'a str, partes: &[&'a str], max: usize, medir: Medir) -> Vec<&'a str> {
    let medidas: Vec<usize> = partes.iter().map(|p| medir(p)).collect();
    let mut out = Vec::new();
    let (mut i, mut ini) = (0, 0);
    while i < partes.len() {
        let mut fim = i + 1;
        let mut soma = medidas[i];
        while fim < partes.len() && soma + medidas[fim] <= max {
            soma += medidas[fim];
            fim += 1;
        }
        // A soma das medidas erra por alguns tokens nas emendas: confere a fatia de verdade.
        loop {
            let tam: usize = partes[i..fim].iter().map(|p| p.len()).sum();
            let fatia = &texto[ini..ini + tam];
            if fim == i + 1 || medir(fatia) <= max {
                out.push(fatia);
                ini += tam;
                break;
            }
            fim -= 1;
        }
        i = fim;
    }
    out
}

/// Partes de até `max` cortadas em fim de linha (código); linha maior que `max` segue as regras.
pub fn partir_linhas<'a>(texto: &'a str, max: usize, medir: Medir) -> Vec<&'a str> {
    let linhas: Vec<&str> = texto.split_inclusive('\n').collect();
    juntar(texto, &linhas, max, medir)
        .into_iter()
        .flat_map(|g| Regras::padrao().partir(g, max, medir))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letras(t: &str) -> usize {
        t.chars().count()
    }

    #[test]
    fn nada_se_perde_e_o_limite_vale() {
        let r = Regras::padrao();
        assert_eq!(r.nome, "pt-BR");
        let t = "Ação é direito. 🎉 Olá!\n\nSegundo parágrafo; com pausa, e  espaços.\nÇaracteres"
            .repeat(9)
            + &"é".repeat(300);
        for max in [1, 7, 40, 5000] {
            let ps = r.partir(&t, max, &letras);
            assert_eq!(ps.concat(), t);
            assert!(ps.iter().all(|p| letras(p) <= max), "max {max}");
        }
        assert_eq!(r.frases(&t).concat(), t);
        assert_eq!(partir_linhas(&t, 30, &letras).concat(), t);
    }

    #[test]
    fn abreviacao_nao_termina_frase() {
        let f = Regras::padrao().frases(
            "Conforme o art. 5º da Lei (fls. 12), J. Silva pagou. O réu calou.\n1. Item um",
        );
        assert_eq!(
            f,
            [
                "Conforme o art. 5º da Lei (fls. 12), J. Silva pagou. ",
                "O réu calou.\n",
                "1. Item um"
            ]
        );
    }

    #[test]
    fn corta_no_nivel_mais_natural() {
        let t = "Uma frase aqui. Outra frase ali.\n\nNovo parágrafo.";
        assert_eq!(
            Regras::padrao().partir(t, 36, &letras),
            ["Uma frase aqui. Outra frase ali.\n\n", "Novo parágrafo."]
        );
    }

    #[test]
    fn toml_de_fora() {
        let base = "nome = \"x\"\n[[nivel]]\nnome = \"frase\"\ndelimitadores = [\". \"]\n";
        let r = Regras::de_toml(base).unwrap();
        let comentado = Regras::de_toml(&format!("# oi\n{base}")).unwrap();
        assert_eq!(r.impressao(), comentado.impressao());
        let outra = Regras::de_toml(&base.replace("\". \"", "\". \", \"! \"")).unwrap();
        assert_ne!(r.impressao(), outra.impressao());
        assert!(Regras::de_toml("nome = \"x\"").is_err());
        assert!(Regras::de_toml(&base.replace("\". \"", "\"\"")).is_err());
        assert!(Regras::de_toml(&format!("outro = 1\n{base}")).is_err());
    }
}
