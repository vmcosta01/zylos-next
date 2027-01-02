//! Máscara de dados sensíveis antes do provedor (F35.7).
//!
//! O texto que vai ao modelo passa por [`Mascara::mascarar`]: cada segredo, chave de API,
//! CPF, CNPJ, cartão ou IBAN vira uma marca como `[[CPF_1]]`. O mesmo valor ganha sempre a
//! mesma marca durante a execução, então o modelo consegue raciocinar ("use o CPF_1 no
//! formulário"). Na volta, [`Mascara::desmascarar`] troca as marcas pelos valores de
//! verdade, **só aqui na máquina**: o provedor nunca vê o valor.
//!
//! A tabela marca → valor vive só na memória do processo e nunca é serializada.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::LazyLock;

use regex::Regex;

use serde_json::Value;

use crate::pessoal::{etiquetas, Categoria};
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

/// 63.9: pedaço de CPF ou CNPJ no fim do texto, do jeito que sobra quando alguém corta o
/// texto antes de mascarar (`529.982.2…`). O dígito verificador não dá para conferir, então
/// a forma tem de ser bem de documento: três grupos com ponto, barra do CNPJ, ou 9-10 e 12-13
/// dígitos seguidos. Uma reticência de corte depois do pedaço é aceita.
///
/// A forma pontuada com barra do CNPJ aceita dígito ou letra MAIÚSCULA nas 12 primeiras
/// posições (CNPJ com letras); minúscula não, para não confundir com o fim de um endereço
/// de site (`veja ab.abc.com/foto`).
static PEDACO_NO_FIM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:^|[^\d.\-/])((?:\d{3}\.\d{3}\.\d{1,3}(?:-\d{0,2})?)|(?:[0-9A-Z]{2}\.[0-9A-Z]{3}\.[0-9A-Z]{3}/[0-9A-Z]{0,4}(?:-\d{0,2})?)|\d{12,13}|\d{9,10})(?:…|\.\.\.)?$",
    )
    .unwrap()
});

/// Uma máscara por execução.
#[derive(Debug, Default)]
pub struct Mascara {
    tipos: BTreeSet<Tipo>,
    segredos: Segredos,
    de_valor: HashMap<String, String>,
    de_marca: HashMap<String, String>,
    contadores: BTreeMap<Tipo, u32>,
    /// Dados pessoais aprendidos das etiquetas: valor em minúsculas e a marca dele.
    pessoais: HashMap<String, String>,
    contadores_pessoais: BTreeMap<Categoria, u32>,
    /// Os que também são procurados fora das etiquetas, pelo [`comeco`].
    pessoais_no_texto: HashMap<String, Vec<String>>,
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
        self.de_marca.len()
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

    /// Marca de um valor pessoal. O mesmo valor em outra caixa ganha a mesma marca e volta
    /// escrito como da primeira vez.
    fn marca_pessoal(&mut self, categoria: Categoria, valor: &str) -> String {
        let chave = valor.to_lowercase();
        if let Some(m) = self.pessoais.get(&chave) {
            return m.clone();
        }
        let n = self.contadores_pessoais.entry(categoria).or_insert(0);
        *n += 1;
        let marca = format!("[[{}_{}]]", categoria.prefixo(), n);
        self.de_marca.insert(marca.clone(), valor.to_string());
        // Valor curto apareceria em todo canto: "Ana" ou "12345" só saem na etiqueta.
        let letras = chave.chars().count();
        if letras >= 6 || (letras >= 4 && !chave.chars().all(|c| c.is_ascii_digit())) {
            self.pessoais_no_texto
                .entry(comeco(&chave))
                .or_default()
                .push(chave.clone());
        }
        self.pessoais.insert(chave, marca.clone());
        marca
    }

    /// Aprende os dados pessoais etiquetados no texto, sem trocar nada.
    pub fn aprender(&mut self, texto: &str) {
        for (_, categoria, valor) in etiquetas(texto) {
            self.marca_pessoal(categoria, valor);
        }
    }

    /// Troca as etiquetas e as outras ocorrências (palavra inteira, qualquer caixa) dos
    /// valores já aprendidos.
    fn mascarar_pessoais<'a>(&mut self, texto: &'a str) -> Cow<'a, str> {
        self.aprender(texto);
        if self.pessoais.is_empty() {
            return Cow::Borrowed(texto);
        }
        let mut saida = String::with_capacity(texto.len());
        let mut pos = 0;
        for (r, categoria, valor) in etiquetas(texto) {
            self.trocar_soltos(&texto[pos..r.start], &mut saida);
            saida.push_str(&self.marca_pessoal(categoria, valor));
            pos = r.end;
        }
        self.trocar_soltos(&texto[pos..], &mut saida);
        Cow::Owned(saida)
    }

    fn trocar_soltos(&self, texto: &str, saida: &mut String) {
        let mut resto = texto;
        let mut anterior = ' ';
        while let Some(c) = resto.chars().next() {
            let achado = (!anterior.is_alphanumeric() || !c.is_alphanumeric())
                .then(|| self.pessoais_no_texto.get(&comeco(resto)))
                .flatten()
                .and_then(|valores| {
                    valores
                        .iter()
                        .filter_map(|v| Some((tamanho_igual(resto, v)?, v)))
                        .max_by_key(|(n, _)| *n)
                })
                .and_then(|(n, v)| Some((n, self.pessoais.get(v)?)));
            let n = match achado {
                Some((n, marca)) => {
                    saida.push_str(marca);
                    n
                }
                None => {
                    saida.push(c);
                    c.len_utf8()
                }
            };
            anterior = resto[..n].chars().next_back().unwrap_or(' ');
            resto = &resto[n..];
        }
    }

    /// Troca os trechos sensíveis por marcas.
    pub fn mascarar(&mut self, texto: &str) -> String {
        let texto = self.mascarar_pessoais(texto);
        let texto = texto.as_ref();
        let mut trechos: Vec<(Tipo, usize, usize)> = trechos_no_texto(texto, &self.segredos)
            .into_iter()
            .filter(|(t, _, _)| self.tipos.contains(t))
            .collect();
        // 63.9: o texto pode ter sido cortado antes de chegar aqui, partindo um documento.
        if let Some(m) = PEDACO_NO_FIM.captures(texto).and_then(|c| c.get(1)) {
            // Pela forma: CNPJ pontuado sempre tem barra; CPF pontuado nunca. Só o número
            // sem pontuação é decidido pelo tamanho (12-13 dígitos não cabem num CPF).
            let pedaco = m.as_str();
            let tipo = if pedaco.contains('/') || (!pedaco.contains('.') && pedaco.len() >= 12) {
                Tipo::Cnpj
            } else {
                Tipo::Cpf
            };
            let coberto = trechos
                .iter()
                .any(|(_, i, f)| *i < m.end() && m.start() < *f);
            if self.tipos.contains(&tipo) && !coberto {
                trechos.push((tipo, m.start(), m.end()));
            }
        }
        if trechos.is_empty() {
            return texto.to_string();
        }
        // Início crescente; no empate, o mais longo primeiro. Sobrepostos: junta num só,
        // do menor início ao maior fim, para a cauda do segundo não sair em claro.
        trechos.sort_by(|a, b| a.1.cmp(&b.1).then(b.2.cmp(&a.2)));
        let mut unidos: Vec<(Tipo, usize, usize)> = Vec::new();
        for trecho in trechos {
            if let Some(ultimo) = unidos.last_mut() {
                if trecho.1 < ultimo.2 {
                    // Sobreposto: estende o fim, mantém o tipo do primeiro.
                    ultimo.2 = ultimo.2.max(trecho.2);
                    continue;
                }
            }
            unidos.push(trecho);
        }
        let mut saida = String::with_capacity(texto.len());
        let mut pos = 0;
        for (tipo, i, f) in unidos {
            saida.push_str(&texto[pos..i]);
            let marca = self.marca_para(tipo, &texto[i..f]);
            saida.push_str(&marca);
            pos = f;
        }
        saida.push_str(&texto[pos..]);
        saida
    }

    /// O texto traz, em claro, algum valor que esta máscara já escondeu?
    pub fn vazou(&self, texto: &str) -> bool {
        let baixo = texto.to_lowercase();
        self.de_marca
            .values()
            .any(|v| baixo.contains(&v.to_lowercase()))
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
                    // A marca começa no último `[[`: em `[valor]` o colchete do texto encosta
                    // nela (`[[[SEGREDO_1]]]`).
                    let j = depois[..f].rfind("[[").unwrap_or(0);
                    saida.push_str(&depois[..j]);
                    let marca = &depois[j..f + 2];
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

    /// Aprende as etiquetas de todas as strings de um JSON (chaves incluídas).
    pub fn aprender_json(&mut self, v: &Value) {
        match v {
            Value::String(s) => self.aprender(s),
            Value::Array(a) => a.iter().for_each(|x| self.aprender_json(x)),
            Value::Object(o) => o.iter().for_each(|(k, x)| {
                self.aprender(k);
                self.aprender_json(x);
            }),
            _ => {}
        }
    }

    /// [`Self::mascarar`] em todas as strings de um JSON (chaves dos objetos incluídas).
    /// Quem tem etiquetas espalhadas chama [`Self::aprender_json`] antes.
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

/// As 3 primeiras letras em minúsculas: o índice dos valores pessoais.
fn comeco(texto: &str) -> String {
    texto
        .chars()
        .take(3)
        .flat_map(char::to_lowercase)
        .take(3)
        .collect()
}

/// Bytes de `texto` que são `valor` (já em minúsculas), se terminar em fim de palavra.
fn tamanho_igual(texto: &str, valor: &str) -> Option<usize> {
    let mut esperado = valor.chars();
    let mut letras = texto.char_indices();
    let mut ultima = ' ';
    while !esperado.as_str().is_empty() {
        let (_, c) = letras.next()?;
        for m in c.to_lowercase() {
            if esperado.next() != Some(m) {
                return None;
            }
        }
        ultima = c;
    }
    let resto = letras.as_str();
    let meio_de_palavra =
        ultima.is_alphanumeric() && resto.chars().next().is_some_and(char::is_alphanumeric);
    (!meio_de_palavra).then(|| texto.len() - resto.len())
}

#[cfg(test)]
mod testes_pessoais {
    use super::*;
    use crate::pessoal::etiquetar;

    fn nova() -> Mascara {
        Mascara::nova(Segredos::novo())
    }

    #[test]
    fn etiqueta_vira_marca_e_volta_sem_etiqueta() {
        let mut m = nova();
        let texto = etiquetar(Categoria::Nome, "Maria Souza");
        let mascarado = m.mascarar(&texto);
        assert_eq!(mascarado, "[[NOME_1]]");
        assert_eq!(m.desmascarar(&mascarado), "Maria Souza");
    }

    #[test]
    fn nome_solto_ao_lado_da_etiqueta_tambem_sai() {
        let mut m = nova();
        let texto = "Olá, Maria Souza! Ficha: [[pessoal:nome|Maria Souza]], tel \
                     [[pessoal:telefone|(27) 9999-0000]]. MARIA SOUZA: (27) 9999-0000.";
        assert_eq!(
            m.mascarar(texto),
            "Olá, [[NOME_1]]! Ficha: [[NOME_1]], tel [[TEL_1]]. [[NOME_1]]: [[TEL_1]]."
        );
    }

    #[test]
    fn so_palavra_inteira_e_com_acento() {
        let mut m = nova();
        m.aprender("[[pessoal:nome|João Ávila]] [[pessoal:nome|João Ávila Neto]]");
        assert_eq!(m.mascarar("JOÃO ÁVILA neto e ção"), "[[NOME_2]] e ção");
        assert_eq!(
            m.mascarar("xJoão Ávila, João Ávilar"),
            "xJoão Ávila, João Ávilar"
        );
    }

    #[test]
    fn etiqueta_cortada_ao_meio_nao_vaza() {
        let mut m = nova();
        let t = m.mascarar("a [[pessoal:nome|Maria Sou\n[cortado] [[pessoal:nome|Rui Barbosa]]");
        assert_eq!(t, "a [[NOME_1]]\n[cortado] [[NOME_2]]");
    }

    #[test]
    fn nome_curto_so_na_etiqueta() {
        let mut m = nova();
        let _ = m.mascarar(&etiquetar(Categoria::Nome, "Ana"));
        assert_eq!(m.mascarar("Ana foi ao mercado"), "Ana foi ao mercado");
        assert_eq!(m.mascarar(&etiquetar(Categoria::Nome, "Ana")), "[[NOME_1]]");
    }

    #[test]
    fn valor_com_fechamento() {
        let mut m = nova();
        let texto = etiquetar(Categoria::Nome, "Maria ]] Souza");
        let mascarado = m.mascarar(&texto);
        assert_eq!(mascarado, "[[NOME_1]]");
        assert_eq!(m.desmascarar(&mascarado), "Maria ] ] Souza");
    }

    #[test]
    fn mesma_marca_em_outra_caixa() {
        let mut m = nova();
        let _ = m.mascarar(&etiquetar(Categoria::Nome, "Maria Souza"));
        assert_eq!(m.mascarar("maria souza"), "[[NOME_1]]");
        assert_eq!(m.mascarar("MARIA SOUZA"), "[[NOME_1]]");
        assert_eq!(m.desmascarar("[[NOME_1]]"), "Maria Souza");
    }

    #[test]
    fn texto_sem_etiqueta_nao_muda() {
        let mut m = nova();
        assert_eq!(m.mascarar("texto comum"), "texto comum");
    }

    #[test]
    fn aprender_so_aprende() {
        let mut m = nova();
        m.aprender(&etiquetar(Categoria::Nome, "Maria Souza"));
        assert_eq!(m.mascarar("Maria Souza"), "[[NOME_1]]");
    }

    #[test]
    fn digitos_curto_nao_entra_na_varredura() {
        let mut m = nova();
        let _ = m.mascarar(&etiquetar(Categoria::Documento, "12345"));
        assert_eq!(m.mascarar("12345"), "12345");
        assert_eq!(
            m.mascarar(&etiquetar(Categoria::Documento, "12345")),
            "[[DOCUMENTO_1]]"
        );
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn colchete_encostado_na_marca_nao_atrapalha_a_volta() {
        let mut segredos = Segredos::novo();
        segredos.acrescentar("chave-bem-comprida");
        let mut m = Mascara::nova(segredos);
        for t in [
            "[chave-bem-comprida]",
            "[[chave-bem-comprida]]",
            "[[ x [chave-bem-comprida",
        ] {
            let mascarado = m.mascarar(t);
            assert!(!mascarado.contains("chave"), "{mascarado}");
            assert_eq!(m.desmascarar(&mascarado), t);
        }
    }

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
    fn segredos_sobrepostos_viram_uma_marca_so() {
        let mut s = Segredos::novo();
        s.acrescentar("ABCDEFGHIJ");
        s.acrescentar("HIJKLMNOP");
        let mut m = Mascara::nova(s);
        let x = m.mascarar("a ABCDEFGHIJKLMNOP b");
        assert_eq!(x, "a [[SEGREDO_1]] b");
        assert_eq!(m.desmascarar(&x), "a ABCDEFGHIJKLMNOP b");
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

    /// 91.2: o CNPJ novo, com letras, não vai em claro ao modelo.
    #[test]
    fn cnpj_com_letras_e_mascarado() {
        let mut m = Mascara::nova(Segredos::novo());
        for cnpj in [
            "12.ABC.345/01DE-35",
            "12.abc.345/01de-35",
            "12ABC34501DE35",
            "12abc34501de35",
        ] {
            let texto = format!("ré Alfa Ltda., CNPJ {cnpj}, citada");
            let saida = m.mascarar(&texto);
            assert!(
                !saida.contains(cnpj) && saida.contains("[[CNPJ_"),
                "{saida}"
            );
            assert_eq!(m.desmascarar(&saida), texto);
        }
        assert_eq!(m.mascarar("empresa 12.ABC.345/01"), "empresa [[CNPJ_5]]");
        for normal in ["pedido 12ABC34501DE36", "veja ab.abc.com/foto"] {
            assert_eq!(m.mascarar(normal), normal);
        }
    }

    /// 63.9: texto cortado no meio de um CPF não deixa o pedaço sair; a volta é byte a byte.
    #[test]
    fn pedaco_de_documento_no_fim_do_texto_cortado_e_mascarado() {
        let mut m = Mascara::nova(Segredos::novo());
        for cortado in [
            "cliente 529.982.24",
            "cliente 529.982.247-2…",
            "cnpj 11.222.333/00",
            "cpf 5299822472",
            "id 1122233300018",
        ] {
            let saida = m.mascarar(cortado);
            assert!(saida.contains("[["), "{cortado} -> {saida}");
            assert!(!saida.contains("982") && !saida.contains("222"), "{saida}");
            assert_eq!(m.desmascarar(&saida), cortado, "volta byte a byte");
        }
        // Número comum no fim e no meio fica como está.
        for normal in ["custa R$ 1.500", "ano 2026", "529.982.24 no meio do texto"] {
            assert_eq!(m.mascarar(normal), normal);
        }
        // Classificado pela forma: só a máscara de CPF ligada ainda pega o CPF cortado com dígito.
        let mut so_cpf = Mascara::com_tipos(Segredos::novo(), [Tipo::Cpf]);
        let s = so_cpf.mascarar("cliente 529.982.247-2");
        assert!(s.contains("[[") && !s.contains("982"), "{s}");
    }

    #[test]
    fn volta_byte_a_byte_com_acentos_e_documentos() {
        let mut m = Mascara::nova(Segredos::novo());
        let t = "Ação: CPF 529.982.247-25, ção — CNPJ 11.222.333/0001-81 ✓ fim";
        let s = m.mascarar(t);
        assert!(!s.contains("529.982") && !s.contains("11.222"), "{s}");
        assert_eq!(m.desmascarar(&s).as_bytes(), t.as_bytes());
    }
}
