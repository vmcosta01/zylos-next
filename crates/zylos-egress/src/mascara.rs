//! Máscara de dados sensíveis antes do provedor (F35.7).
//!
//! O texto que vai ao modelo passa por [`Mascara::mascarar`]: cada segredo, chave de API,
//! CPF, CNPJ, cartão ou IBAN vira uma marca como `[[CPF_1]]`. O mesmo valor ganha sempre a
//! mesma marca durante a execução, então o modelo consegue raciocinar ("use o CPF_1 no
//! formulário"). Na volta, [`Mascara::desmascarar`] troca as marcas pelos valores de
//! verdade, **só aqui na máquina**: o provedor nunca vê o valor.
//!
//! A tabela marca → valor vive só na memória do processo e nunca é serializada.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

use crate::varredura::{trechos_no_texto, Segredos, Tipo};

/// Tipos mascarados por padrão: segredos e documentos. E-mail e telefone ficam de fora
/// (o modelo costuma precisar deles para trabalhar), mas dá para incluir.
pub const TIPOS_PADRAO: [Tipo; 6] = [
    Tipo::Segredo,
    Tipo::ChaveApi,
    Tipo::Cpf,
    Tipo::Cnpj,
    Tipo::Cartao,
    Tipo::Iban,
];

/// Uma máscara por execução.
#[derive(Debug, Default)]
pub struct Mascara {
    tipos: BTreeSet<Tipo>,
    segredos: Segredos,
    de_valor: HashMap<String, String>,
    de_marca: HashMap<String, String>,
    contadores: BTreeMap<Tipo, u32>,
}

fn prefixo(t: Tipo) -> &'static str {
    match t {
        Tipo::Segredo => "SEGREDO",
        Tipo::ChaveApi => "CHAVE_API",
        Tipo::Cpf => "CPF",
        Tipo::Cnpj => "CNPJ",
        Tipo::Cartao => "CARTAO",
        Tipo::Email => "EMAIL",
        Tipo::Telefone => "TELEFONE",
        Tipo::Iban => "IBAN",
        Tipo::Senha => "SENHA",
    }
}

impl Mascara {
    /// Máscara com os [`TIPOS_PADRAO`] e estes segredos conhecidos (cofre, chaves).
    pub fn nova(segredos: Segredos) -> Self {
        Self::com_tipos(segredos, TIPOS_PADRAO)
    }

    pub fn com_tipos(segredos: Segredos, tipos: impl IntoIterator<Item = Tipo>) -> Self {
        Mascara {
            tipos: tipos.into_iter().collect(),
            segredos,
            ..Default::default()
        }
    }

    /// Quantos valores diferentes já foram mascarados.
    pub fn quantos(&self) -> usize {
        self.de_valor.len()
    }

    fn marca_para(&mut self, tipo: Tipo, valor: &str) -> String {
        if let Some(m) = self.de_valor.get(valor) {
            return m.clone();
        }
        let n = self.contadores.entry(tipo).or_insert(0);
        *n += 1;
        let marca = format!("[[{}_{}]]", prefixo(tipo), n);
        self.de_valor.insert(valor.to_string(), marca.clone());
        self.de_marca.insert(marca.clone(), valor.to_string());
        marca
    }

    /// Troca os trechos sensíveis por marcas.
    pub fn mascarar(&mut self, texto: &str) -> String {
        let mut trechos: Vec<(Tipo, usize, usize)> = trechos_no_texto(texto, &self.segredos)
            .into_iter()
            .filter(|(t, _, _)| self.tipos.contains(t))
            .collect();
        if trechos.is_empty() {
            return texto.to_string();
        }
        // Início crescente; no empate, o mais longo primeiro. Sobrepostos: fica o primeiro.
        trechos.sort_by(|a, b| a.1.cmp(&b.1).then(b.2.cmp(&a.2)));
        let mut saida = String::with_capacity(texto.len());
        let mut pos = 0;
        for (tipo, i, f) in trechos {
            if i < pos {
                continue;
            }
            saida.push_str(&texto[pos..i]);
            let marca = self.marca_para(tipo, &texto[i..f]);
            saida.push_str(&marca);
            pos = f;
        }
        saida.push_str(&texto[pos..]);
        saida
    }

    /// Troca as marcas conhecidas pelos valores. Marca desconhecida fica como está.
    pub fn desmascarar(&self, texto: &str) -> String {
        if self.de_marca.is_empty() || !texto.contains("[[") {
            return texto.to_string();
        }
        let mut saida = String::with_capacity(texto.len());
        let mut resto = texto;
        while let Some(i) = resto.find("[[") {
            saida.push_str(&resto[..i]);
            let depois = &resto[i..];
            match depois.find("]]") {
                Some(f) => {
                    let marca = &depois[..f + 2];
                    match self.de_marca.get(marca) {
                        Some(v) => saida.push_str(v),
                        None => saida.push_str(marca),
                    }
                    resto = &depois[f + 2..];
                }
                None => {
                    saida.push_str(depois);
                    resto = "";
                }
            }
        }
        saida.push_str(resto);
        saida
    }

    /// [`Self::mascarar`] em todas as strings de um JSON (chaves dos objetos incluídas).
    pub fn mascarar_json(&mut self, v: &Value) -> Value {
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

    /// [`Self::desmascarar`] em todas as strings de um JSON.
    pub fn desmascarar_json(&self, v: &Value) -> Value {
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
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mesma_marca_para_o_mesmo_valor_e_volta_igual() {
        let mut m = Mascara::nova(Segredos::novo());
        let t = "CPF 529.982.247-25 e de novo 529.982.247-25";
        let x = m.mascarar(t);
        assert_eq!(x, "CPF [[CPF_1]] e de novo [[CPF_1]]");
        assert_eq!(m.desmascarar(&x), t);
    }

    #[test]
    fn segredo_do_cofre_vira_marca() {
        let mut s = Segredos::novo();
        s.acrescentar("senha-do-banco-123");
        let mut m = Mascara::nova(s);
        let x = m.mascarar("use senha-do-banco-123 no login");
        assert_eq!(x, "use [[SEGREDO_1]] no login");
    }

    #[test]
    fn email_fica_por_padrao() {
        let mut m = Mascara::nova(Segredos::novo());
        assert_eq!(m.mascarar("fale com a@b.com"), "fale com a@b.com");
    }

    #[test]
    fn marca_desconhecida_e_colchetes_soltos_ficam() {
        let m = Mascara::nova(Segredos::novo());
        assert_eq!(
            m.desmascarar("[[CPF_9]] e [[ aberto"),
            "[[CPF_9]] e [[ aberto"
        );
    }
}
