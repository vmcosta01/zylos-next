//! Anonimizar na origem o processo que corre em segredo (F66.11).
//!
//! O número de processo vira marca sempre (89.6): fora de segredo ele é público, mas diz ao
//! provedor quem é o cliente. O resto desta camada só liga em segredo de justiça.
//!
//! A máscara da 35.7 ([`crate::mascara`]) já esconde segredos, CPF, CNPJ e cartão. Num processo
//! em segredo de justiça isso não basta: o número do processo, os nomes das partes e o nome e a
//! OAB do advogado também identificam as pessoas. Quando o texto diz que
//! o processo corre em segredo ([`crate::sigilo::em_segredo`]), eles também viram marcas
//! (`[[PROCESSO_1]]`, `[[OAB_1]]`, `[[PARTE_1]]`) antes do provedor e desfaz na volta, só aqui.
//!
//! - Os nomes vêm da qualificação no próprio texto ("Autor: Fulano de Tal", "Advogado: ...") e
//!   da variável `ZYLOS_SIGILO_NOMES` (separados por `;`), para o que a heurística não pegar.
//! - A **barreira final** ([`Anonimizador::vazou`]) olha o texto que vai sair: se algum valor
//!   original reaparece (escrito de outro jeito, numa parte que não passou pela máscara), o
//!   envio é recusado.
//! - O registro ([`Anonimizador::registro`]) diz quantos valores de cada tipo saíram mascarados,
//!   nunca os valores.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

use regex::Regex;

use crate::{processo, sigilo};

fn re_oab() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)\bOAB\s*[/\-]?\s*[A-Z]{2}\s*(?:n[º°o.]*\s*)?\d[\d.]{2,9}(?:-?[A-Z]\b)?|\b\d[\d.]{2,9}\s*[/\-]?\s*OAB\s*[/\-]\s*[A-Z]{2}\b",
        )
        .ok()
    })
    .as_ref()
}

fn re_marca() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(concat!(
            // Fora de `[[ ]]`, só em maiúsculas: `processo_1` e `lista[parte_1]` são código.
            r"(?i)\[\[\s*(?P<t1>PROCESSO|OAB|PARTE)_(?P<n1>\d+)\s*\]\]",
            r"|\[\s*(?P<t2>(?-i:PROCESSO|OAB|PARTE))_(?P<n2>\d+)\s*\]",
            r"|\b(?P<t3>(?-i:PROCESSO|OAB|PARTE))_(?P<n3>\d+)\b"
        ))
        .ok()
    })
    .as_ref()
}

fn re_qualificacao() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:autora?|r[ée]u|r[ée]|requerente|requerid[oa]|exequente|executad[oa]|reclamante|reclamad[oa]|impetrante|impetrad[oa]|apelante|apelad[oa]|agravante|agravad[oa]|embargante|embargad[oa]|advogad[oa]|procurador[a]?|v[íi]tima|acusad[oa]|r[ée]u?s?|menor|genitora?|parte)[ \t]*(?:\([a-z]+\))?[ \t]*:[ \t]*((?-i:[A-ZÀ-Ý](?:[\p{L}']+|\.))(?:[ \t]+(?:(?i:d[aeo]s?|e)[ \t]+)?(?-i:[A-ZÀ-Ý](?:[\p{L}']+|\.))){1,6})",
        )
        .ok()
    })
    .as_ref()
}

/// Os nomes qualificados no texto ("Autor: Fulano de Tal" → "Fulano de Tal").
pub fn nomes_das_partes(texto: &str) -> Vec<String> {
    let Some(re) = re_qualificacao() else {
        return Vec::new();
    };
    let mut v: Vec<String> = re
        .captures_iter(texto)
        .filter_map(|c| {
            c.get(1)
                .map(|m| m.as_str().trim_end_matches('.').to_string())
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// A marca escrita do nosso jeito: `[ parte_01 ]` vira `[[PARTE_1]]`.
fn canonica(c: &regex::Captures<'_>) -> Option<String> {
    let tipo = c.name("t1").or(c.name("t2")).or(c.name("t3"))?;
    let n = c.name("n1").or(c.name("n2")).or(c.name("n3"))?;
    let n: u64 = n.as_str().parse().ok()?;
    Some(format!("[[{}_{n}]]", tipo.as_str().to_uppercase()))
}

/// A camada de anonimização de uma execução.
#[derive(Debug, Default)]
pub struct Anonimizador {
    ativo: bool,
    nomes: Vec<String>,
    de_valor: HashMap<String, String>,
    de_marca: HashMap<String, String>,
    contadores: BTreeMap<&'static str, u32>,
    /// Marcas que já estavam no texto da pessoa ("PROCESSO_1.pdf"): não são nossas.
    alheias: HashSet<String>,
}

impl Anonimizador {
    /// Ligado desde o começo, para o texto que sai mesmo sem falar em segredo.
    pub fn sempre() -> Self {
        let mut a = Self::novo();
        a.ativo = true;
        a
    }

    /// Desligado até ver um processo em segredo; já conhece os nomes de `ZYLOS_SIGILO_NOMES`.
    pub fn novo() -> Self {
        let nomes = std::env::var("ZYLOS_SIGILO_NOMES")
            .unwrap_or_default()
            .split(';')
            .map(str::trim)
            .filter(|n| n.chars().count() >= 3)
            .map(str::to_string)
            .collect();
        Self {
            nomes,
            ..Self::default()
        }
    }

    /// Liga quando o texto diz que o processo corre em segredo (e fica ligado até o fim da
    /// execução), e aprende os nomes qualificados nele. Devolve se está ligado.
    pub fn observar(&mut self, texto: &str) -> bool {
        if let Some(re) = re_marca() {
            for c in re.captures_iter(texto) {
                if let Some(marca) = canonica(&c).filter(|m| !self.de_marca.contains_key(m)) {
                    self.alheias.insert(marca);
                }
            }
        }
        if !self.ativo && sigilo::em_segredo(texto) {
            self.ativo = true;
        }
        if self.ativo {
            for n in nomes_das_partes(texto) {
                if !self.nomes.contains(&n) {
                    self.nomes.push(n);
                }
            }
        }
        self.ativo
    }

    pub fn ativo(&self) -> bool {
        self.ativo
    }

    /// Acrescenta um nome a esconder (ex.: as partes do banco do caso).
    pub fn com_nome(&mut self, nome: &str) {
        let n = nome.trim();
        if n.chars().count() >= 3 && !self.nomes.iter().any(|x| x == n) {
            self.nomes.push(n.to_string());
        }
    }

    fn marca(&mut self, tipo: &'static str, valor: &str) -> String {
        // O mesmo nome com outra caixa ganha a mesma marca.
        let chave = valor.to_lowercase();
        if let Some(m) = self.de_valor.get(&chave) {
            return m.clone();
        }
        let n = self.contadores.entry(tipo).or_insert(0);
        let marca = loop {
            *n += 1;
            let marca = format!("[[{tipo}_{n}]]");
            if !self.alheias.contains(&marca) {
                break marca;
            }
        };
        self.de_valor.insert(chave, marca.clone());
        self.de_marca.insert(marca.clone(), valor.to_string());
        marca
    }

    /// Onde estão os valores a esconder: (tipo, início, fim).
    fn trechos(&self, texto: &str) -> Vec<(&'static str, usize, usize)> {
        let mut t: Vec<(&'static str, usize, usize)> = sigilo::numeros_cnj(texto)
            .into_iter()
            .chain(processo::processos_cnj(texto))
            .map(|(i, f)| ("PROCESSO", i, f))
            .collect();
        if !self.ativo {
            return t;
        }
        if let Some(re) = re_oab() {
            t.extend(re.find_iter(texto).map(|m| ("OAB", m.start(), m.end())));
        }
        // Nomes mais longos primeiro, para "Fulano de Tal" não virar "[[PARTE]] de Tal".
        let mut nomes: Vec<&String> = self.nomes.iter().collect();
        nomes.sort_by_key(|n| std::cmp::Reverse(n.len()));
        for n in nomes {
            if let Ok(re) = Regex::new(&format!(r"(?i)\b{}\b", regex::escape(n))) {
                t.extend(re.find_iter(texto).map(|m| ("PARTE", m.start(), m.end())));
            }
        }
        t
    }

    /// Troca o número de processo por uma marca e, se ligado, também OAB e nomes das partes.
    pub fn mascarar(&mut self, texto: &str) -> String {
        let mut t = self.trechos(texto);
        if t.is_empty() {
            return texto.to_string();
        }
        t.sort_by(|a, b| a.1.cmp(&b.1).then(b.2.cmp(&a.2)));
        let mut out = String::with_capacity(texto.len());
        let mut pos = 0;
        for (tipo, i, f) in t {
            if i < pos {
                continue;
            }
            out.push_str(&texto[pos..i]);
            let m = self.marca(tipo, &texto[i..f]);
            out.push_str(&m);
            pos = f;
        }
        out.push_str(&texto[pos..]);
        out
    }

    /// [`Self::mascarar`] em todas as strings de um JSON.
    pub fn mascarar_json(&mut self, v: &serde_json::Value) -> serde_json::Value {
        use serde_json::Value;
        match v {
            Value::String(s) => Value::String(self.mascarar(s)),
            Value::Array(a) => Value::Array(a.iter().map(|x| self.mascarar_json(x)).collect()),
            Value::Object(o) => Value::Object(
                o.iter()
                    .map(|(k, x)| (self.mascarar(k), self.mascarar_json(x)))
                    .collect(),
            ),
            outro => outro.clone(),
        }
    }

    /// Desfaz as marcas na resposta, só aqui na máquina.
    pub fn desmascarar(&self, texto: &str) -> String {
        if self.de_marca.is_empty() {
            return texto.to_string();
        }
        let Some(re) = re_marca() else {
            let mut s = texto.to_string();
            for (marca, valor) in &self.de_marca {
                s = s.replace(marca, valor);
            }
            return s;
        };
        re.replace_all(texto, |c: &regex::Captures| {
            match canonica(c).and_then(|marca| self.de_marca.get(&marca)) {
                Some(valor) => valor.clone(),
                None => c[0].to_string(),
            }
        })
        .into_owned()
    }

    /// [`Self::desmascarar`] em todas as strings de um JSON.
    pub fn desmascarar_json(&self, v: &serde_json::Value) -> serde_json::Value {
        use serde_json::Value;
        match v {
            Value::String(s) => Value::String(self.desmascarar(s)),
            Value::Array(a) => Value::Array(a.iter().map(|x| self.desmascarar_json(x)).collect()),
            Value::Object(o) => Value::Object(
                o.iter()
                    .map(|(k, x)| (self.desmascarar(k), self.desmascarar_json(x)))
                    .collect(),
            ),
            outro => outro.clone(),
        }
    }

    /// A barreira final: o texto que vai sair ainda tem algum valor escondido (ou um número de
    /// processo, uma OAB ou um nome que não passou pela máscara)?
    pub fn vazou(&self, saindo: &str) -> bool {
        if !self.ativo {
            return false;
        }
        let baixo = saindo.to_lowercase();
        self.de_valor.keys().any(|v| baixo.contains(v.as_str())) || !self.trechos(saindo).is_empty()
    }

    /// Quantos valores de cada tipo saíram mascarados (nunca os valores).
    pub fn registro(&self) -> &BTreeMap<&'static str, u32> {
        &self.contadores
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desmascarar_respeita_fronteira_e_zeros() {
        let mut an = Anonimizador::novo();
        an.observar(AUTOS);
        let _ = an.mascarar(AUTOS);
        // zeros a esquerda normalizam para a marca canonica
        assert_eq!(an.desmascarar("[PARTE_01]"), "Maria Exemplo da Silva");
        // fronteira de palavra: PARTE_1 nao pode casar dentro de parte_1_nome
        assert_eq!(an.desmascarar("parte_1_nome"), "parte_1_nome");
        // colchetes descasados nunca sao consumidos: a marca troca, os colchetes ficam
        assert_eq!(an.desmascarar("PARTE_1]]"), "Maria Exemplo da Silva]]");
        // marca sem contraparte no registro permanece intacta
        assert_eq!(an.desmascarar("[[PARTE_10]]"), "[[PARTE_10]]");
    }

    #[test]
    fn desmascarar_pega_a_marca_escrita_de_jeito_errado() {
        let mut an = Anonimizador::novo();
        an.observar(AUTOS);
        let _mascarado = an.mascarar(AUTOS);
        let volta = an.desmascarar("[PARTE_1] e PARTE_1 e [[ parte_1 ]] e [[PARTE_99]]");
        assert_eq!(
            volta.matches("Maria Exemplo da Silva").count(),
            3,
            "{volta}"
        );
        assert!(volta.contains("[[PARTE_99]]"), "{volta}");
    }

    const AUTOS: &str = "Processo 0000000-00.2026.8.99.0000, em segredo de justiça.\n\
        Autora: Maria Exemplo da Silva\nRéu: João Teste\n\
        Advogada: Ana Fictícia, OAB/XX 12.345\n\
        A autora Maria Exemplo da Silva pede alimentos; JOÃO TESTE contesta.";

    #[test]
    fn so_liga_em_processo_que_corre_em_segredo() {
        let mut a = Anonimizador::default();
        assert!(!a.observar("Processo 0000000-00.2026.8.99.0000, contrato de compra."));
        // Sem segredo, só o número vira marca; as partes seguem.
        assert_eq!(
            a.mascarar("Processo 0000000-00.2026.8.99.0000. Autora: Maria Exemplo da Silva"),
            "Processo [[PROCESSO_1]]. Autora: Maria Exemplo da Silva"
        );
        assert!(a.observar(AUTOS));
        // Fica ligado até o fim da execução.
        assert!(a.observar("bom dia"));
    }

    #[test]
    fn esconde_processo_oab_e_partes_e_desfaz_na_volta() {
        let mut a = Anonimizador::default();
        a.observar(AUTOS);
        let saida = a.mascarar(AUTOS);
        for original in [
            "0000000-00.2026",
            "Maria Exemplo",
            "João Teste",
            "JOÃO TESTE",
            "12.345",
            "Ana Fictícia",
        ] {
            assert!(!saida.contains(original), "{original} vazou: {saida}");
        }
        assert!(saida.contains("[[PROCESSO_1]]") && saida.contains("[[OAB_1]]"));
        // O mesmo nome com outra caixa ganha a mesma marca.
        assert_eq!(saida.matches("[[PARTE_2]]").count(), 2, "{saida}");
        assert!(!a.vazou(&saida));
        let resposta = a.desmascarar("Intime-se [[PARTE_1]] pelo [[OAB_1]].");
        assert!(resposta.contains("OAB/XX 12.345"), "{resposta}");
        assert!(a.registro().get("PARTE").is_some_and(|n| *n >= 2));
    }

    #[test]
    fn barreira_final_pega_o_que_escapou() {
        let mut a = Anonimizador::default();
        a.observar(AUTOS);
        a.mascarar(AUTOS);
        assert!(a.vazou("o nome é maria exemplo da silva"));
        assert!(a.vazou("outro processo 1111111-11.2026.8.99.1111"));
        assert!(!a.vazou("Intime-se [[PARTE_1]]."));
        // Dois números separados por um só espaço: os dois são achados.
        assert_eq!(
            sigilo::numeros_cnj("0000000-00.2026.8.99.0000 1111111-11.2026.8.99.1111").len(),
            2
        );
    }

    #[test]
    fn marca_que_ja_era_do_texto_nao_e_trocada() {
        let mut a = Anonimizador::default();
        a.observar("abra PROCESSO_1.pdf do 0000000-00.2026.8.99.0000");
        let s = a.mascarar("abra PROCESSO_1.pdf do 0000000-00.2026.8.99.0000");
        assert_eq!(s, "abra PROCESSO_1.pdf do [[PROCESSO_2]]");
        assert_eq!(
            a.desmascarar("PROCESSO_1.pdf, x[processo_2] = [[PROCESSO_2]]"),
            "PROCESSO_1.pdf, x[processo_2] = 0000000-00.2026.8.99.0000"
        );
        // A marca que nós demos continua valendo se voltar no texto.
        a.observar("[[PROCESSO_2]]");
        assert!(a.desmascarar("[[PROCESSO_2]]").starts_with("0000000"));
    }

    #[test]
    fn numero_quebrado_na_linha_e_chave_de_json() {
        let mut a = Anonimizador::default();
        let t = "autos 0000000-00.\n2026.8.99.0000 fim";
        let s = a.mascarar(t);
        assert_eq!(s, "autos [[PROCESSO_1]] fim");
        assert_eq!(a.desmascarar(&s), t);
        let v = serde_json::json!({ "1111111-11.2026.8.99.1111": "ativo" });
        let s = a.mascarar_json(&v);
        assert_eq!(s, serde_json::json!({ "[[PROCESSO_2]]": "ativo" }));
        assert_eq!(a.desmascarar_json(&s), v);
    }

    #[test]
    fn nomes_da_qualificacao() {
        assert_eq!(
            nomes_das_partes(AUTOS),
            ["Ana Fictícia", "João Teste", "Maria Exemplo da Silva"]
        );
        assert!(nomes_das_partes("a parte: pediu vista").is_empty());
        // O ponto final não emenda o nome na qualificação seguinte; a inicial com ponto fica.
        assert_eq!(
            nomes_das_partes("Autora: Maria Silva. Advogada: Ana J. Souza"),
            ["Ana J. Souza", "Maria Silva"]
        );
    }
}
