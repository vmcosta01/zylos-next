//! Confere se um termo ainda está em algum canto do arquivo (F94.3): textos das páginas,
//! títulos, comentários, metadados, anexos e qualquer outro objeto.

use hayro::hayro_syntax::object::dict::Dict;
use hayro::hayro_syntax::object::{MaybeRef, Object};

use crate::achar::{chave, Corrente};
use crate::{e_imagem, sem_panico, Pdf};

/// Termo menor que isso aparece por acaso no meio de dados que não são texto.
const MENOR_EM_DADOS: usize = 5;
/// Objetos dentro de objetos, no máximo.
const FUNDO: usize = 64;

struct Procura {
    chaves: Vec<Vec<char>>,
    /// Cada termo como os bytes podem trazê-lo, em minúsculas.
    bytes: Vec<Vec<u8>>,
    achados: Vec<String>,
}

impl Pdf {
    /// Onde os termos ainda aparecem. Vazio quer dizer que o arquivo inteiro foi lido e nada
    /// sobrou; o que não deu para ler também entra na lista.
    pub fn sobras(&self, termos: &[&str]) -> Result<Vec<String>, String> {
        let mut p = Procura {
            chaves: termos.iter().map(|t| chave(t)).collect(),
            bytes: termos.iter().flat_map(|t| em_bytes(t)).collect(),
            achados: Vec::new(),
        };
        for i in 0..self.paginas() {
            if !self.pagina(i)?.achar(termos).is_empty() {
                p.achados.push(format!("texto da página {}", i + 1));
            }
        }
        sem_panico(|| {
            for objeto in self.0.objects() {
                p.objeto("", &objeto, 0);
            }
        })?;
        p.dados("bytes do arquivo", self.0.data().as_ref());
        p.achados.sort();
        p.achados.dedup();
        Ok(p.achados)
    }
}

impl Procura {
    fn objeto(&mut self, onde: &str, o: &Object<'_>, nivel: usize) {
        if nivel > FUNDO {
            self.achados
                .push(format!("{onde}: objetos demais por dentro"));
            return;
        }
        match o {
            Object::String(s) => self.texto(onde, &texto_do_pdf(s.as_bytes())),
            Object::Name(n) => self.texto(onde, &texto_do_pdf(n.as_ref())),
            Object::Dict(d) => self.dicionario(onde, d, nivel),
            Object::Array(a) => {
                for item in a.raw_iter() {
                    if let MaybeRef::NotRef(o) = item {
                        self.objeto(onde, &o, nivel + 1);
                    }
                }
            }
            Object::Stream(s) => {
                self.dicionario(onde, s.dict(), nivel);
                // Os pontos de uma imagem não são texto.
                if e_imagem(s) {
                    return;
                }
                match s.decoded() {
                    Ok(d) => self.dados("dados internos", &d),
                    Err(_) => self
                        .achados
                        .push("um bloco do arquivo que não consegui ler".to_string()),
                }
            }
            Object::Null(_) | Object::Boolean(_) | Object::Number(_) => {}
        }
    }

    fn dicionario(&mut self, onde: &str, d: &Dict<'_>, nivel: usize) {
        for (nome, valor) in d.entries() {
            self.texto("nome interno", &texto_do_pdf(nome.as_ref()));
            if let MaybeRef::NotRef(o) = valor {
                let dentro = format!("{onde}/{}", nome.as_str());
                self.objeto(&dentro, &o, nivel + 1);
            }
        }
    }

    fn texto(&mut self, onde: &str, texto: &str) {
        let corrente = Corrente::nova([texto]);
        if self.chaves.iter().any(|c| !corrente.onde(c).is_empty()) {
            self.achados.push(onde.to_string());
        }
    }

    fn dados(&mut self, onde: &str, dados: &[u8]) {
        let baixo = dados.to_ascii_lowercase();
        let tem = |b: &Vec<u8>| memchr::memmem::find(&baixo, b).is_some();
        if self.bytes.iter().any(tem) {
            self.achados.push(onde.to_string());
        }
    }
}

/// O termo em UTF-8, Latin-1 e UTF-16, nas duas ordens.
fn em_bytes(termo: &str) -> Vec<Vec<u8>> {
    let termo = termo.trim().to_lowercase();
    if termo.chars().count() < MENOR_EM_DADOS {
        return Vec::new();
    }
    let latin: Option<Vec<u8>> = termo
        .chars()
        .map(|c| u8::try_from(u32::from(c)).ok())
        .collect();
    // A busca não distingue maiúsculas só no ASCII.
    let mut formas = vec![
        termo.clone().into_bytes(),
        termo.encode_utf16().flat_map(u16::to_be_bytes).collect(),
        termo.encode_utf16().flat_map(u16::to_le_bytes).collect(),
    ];
    formas.extend(latin);
    formas
}

/// Os textos do PDF são UTF-16, UTF-8 com marca ou uma tabela parecida com o Latin-1.
fn texto_do_pdf(b: &[u8]) -> String {
    let par = |f: fn([u8; 2]) -> u16| {
        let u: Vec<u16> = b[2..].as_chunks().0.iter().map(|p| f(*p)).collect();
        String::from_utf16_lossy(&u)
    };
    match b {
        [0xfe, 0xff, ..] => par(u16::from_be_bytes),
        [0xff, 0xfe, ..] => par(u16::from_le_bytes),
        _ => match std::str::from_utf8(b) {
            Ok(s) => s.trim_start_matches('\u{feff}').to_string(),
            Err(_) => b.iter().map(|c| char::from(*c)).collect(),
        },
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn arquivo(extra: &str) -> Pdf {
        com_objeto(extra, "")
    }

    fn com_objeto(extra: &str, objeto: &str) -> Pdf {
        let desenho = "BT /F1 12 Tf 72 700 Td (nada aqui) Tj ET";
        let corpo = format!(
            "%PDF-1.4\n1 0 obj <</Type /Catalog /Pages 2 0 R {extra}>> endobj\n\
             2 0 obj <</Type /Pages /Kids [3 0 R] /Count 1>> endobj\n\
             3 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] /Contents 4 0 R \
             /Resources <</Font <</F1 5 0 R>>>>>> endobj\n\
             4 0 obj <</Length {}>> stream\n{desenho}\nendstream endobj\n\
             5 0 obj <</Type /Font /Subtype /Type1 /BaseFont /Helvetica>> endobj\n\
             {objeto}\n\
             trailer <</Root 1 0 R>>",
            desenho.len()
        );
        Pdf::abrir(corpo.into_bytes()).unwrap()
    }

    fn sobras(extra: &str) -> Vec<String> {
        arquivo(extra).sobras(&["José Quimera", "Ana"]).unwrap()
    }

    #[test]
    fn arquivo_limpo_nao_tem_sobra() {
        assert_eq!(sobras("/Lang (banana)"), Vec::<String>::new());
    }

    #[test]
    fn acha_o_nome_em_cada_forma_de_escrever() {
        assert_eq!(
            sobras("/PageLabels <</Nums [0 <</P (jose  quimera)>>]>>"),
            ["/PageLabels/Nums/P"]
        );
        // "José Quimera" em UTF-16, escrito em hexadecimal.
        let hexa: String = "José Quimera"
            .encode_utf16()
            .map(|u| format!("{u:04X}"))
            .collect();
        assert_eq!(sobras(&format!("/X [<</Y <FEFF{hexa}>>>]")), ["/X/Y"]);
        assert_eq!(sobras("/X (a Ana veio)"), ["/X"]);
        assert_eq!(sobras("/Jos#e9#20Quimera 1"), ["nome interno"]);
    }

    #[test]
    fn so_imagem_de_verdade_fica_sem_leitura() {
        // "Joana" em hexadecimal: só aparece para quem abre o bloco.
        let bloco = |chaves: &str| {
            let objeto = format!(
                "6 0 obj <</Width 5 {chaves} /Filter /AHx /Length 11>> stream\n\
                 4A6F616E61>\nendstream endobj"
            );
            com_objeto("", &objeto).sobras(&["Joana"]).unwrap()
        };
        assert_eq!(bloco(""), ["dados internos"]);
        assert_eq!(bloco("/Subtype /Image"), Vec::<String>::new());
    }

    #[test]
    fn texto_da_pagina_e_dados_soltos() {
        let p = arquivo("");
        assert_eq!(
            p.sobras(&["nada aqui"]).unwrap(),
            ["bytes do arquivo", "dados internos", "texto da página 1"]
        );
    }
}
