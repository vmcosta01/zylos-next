//! Páginas de código dos bancos do tempo do DOS.
//!
//! O `encoding_rs` só tem as da web: a 437 e a 850 ficam aqui, na ordem dos
//! bytes 0x80 a 0xFF.

const CP437: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
                     └┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";
const CP850: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐\
                     └┴┬├─┼ãÃ╚╔╩╦╠═╬¤ðÐÊËÈıÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµþÞÚÛÙýÝ¯´\u{ad}±‗¾¶§÷¸°¨·¹³²■\u{a0}";

/// Uma página de código que a ponte sabe ler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pagina {
    nome: &'static str,
    alta: Alta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Alta {
    Tabela(&'static str),
    Web(&'static encoding_rs::Encoding),
}

impl Pagina {
    /// Pelo nome (`cp850`, `437`, `windows-1252`, `utf-8`...), sem ligar para caixa.
    pub fn por_nome(nome: &str) -> Option<Self> {
        let limpo = nome.trim().to_ascii_lowercase();
        let tabela = match limpo.trim_start_matches("cp").trim_start_matches("ibm") {
            "437" => Some(("cp437", CP437)),
            "850" => Some(("cp850", CP850)),
            _ => None,
        };
        if let Some((nome, tabela)) = tabela {
            return Some(Self {
                nome,
                alta: Alta::Tabela(tabela),
            });
        }
        let web = encoding_rs::Encoding::for_label(limpo.as_bytes())?;
        Some(Self {
            nome: web.name(),
            alta: Alta::Web(web),
        })
    }

    /// Nome estável, para mostrar e gravar no mapa.
    pub fn nome(&self) -> &'static str {
        self.nome
    }

    /// Bytes do banco para texto; byte sem letra na página vira U+FFFD.
    pub fn decodificar(&self, bytes: &[u8]) -> String {
        match self.alta {
            Alta::Web(web) => web.decode_without_bom_handling(bytes).0.into_owned(),
            Alta::Tabela(tabela) => bytes
                .iter()
                .map(|&b| match b.checked_sub(0x80) {
                    None => char::from(b),
                    Some(i) => tabela.chars().nth(usize::from(i)).unwrap_or('\u{fffd}'),
                })
                .collect(),
        }
    }

    /// Texto para bytes; `None` se alguma letra não existe na página.
    pub fn codificar(&self, texto: &str) -> Option<Vec<u8>> {
        match self.alta {
            Alta::Web(web) => {
                let (bytes, _, faltou) = web.encode(texto);
                (!faltou).then(|| bytes.into_owned())
            }
            Alta::Tabela(tabela) => texto
                .chars()
                .map(|c| {
                    if c.is_ascii() {
                        return u8::try_from(c).ok();
                    }
                    let i = tabela.chars().position(|t| t == c)?;
                    u8::try_from(i + 0x80).ok()
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tabelas_do_dos_tem_as_128_letras_e_vao_e_voltam() {
        for nome in ["cp437", "CP850"] {
            let p = Pagina::por_nome(nome).unwrap();
            let todos: Vec<u8> = (0..=255).collect();
            let texto = p.decodificar(&todos);
            assert_eq!(texto.chars().count(), 256, "{nome}");
            assert!(!texto.contains('\u{fffd}'), "{nome}");
            assert_eq!(p.codificar(&texto).unwrap(), todos, "{nome}");
        }
    }

    #[test]
    fn acentos_do_portugues() {
        let cp850 = Pagina::por_nome("850").unwrap();
        assert_eq!(
            cp850.decodificar(b"JO\xc7O CONCEI\x80\xc7O"),
            "JOÃO CONCEIÇÃO"
        );
        let web = Pagina::por_nome("windows-1252").unwrap();
        assert_eq!(web.decodificar(b"JO\xc3O"), "JOÃO");
        assert!(web.codificar("→").is_none());
        assert!(Pagina::por_nome("cp852").is_none());
    }
}
