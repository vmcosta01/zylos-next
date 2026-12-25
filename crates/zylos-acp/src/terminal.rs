//! Receita do terminal de agente (F59.5, parte da 32.13): ler a saída de um terminal em
//! pedaços sem estragar texto nem perder as marcas de integração do shell.
//!
//! - [`DecodificadorUtf8`]: um caractere cortado entre duas leituras ("ç" = 2 bytes) não vira
//!   "�"; a cauda incompleta espera o próximo pedaço.
//! - [`LeitorDeMarcas`]: tira da saída as marcas OSC 633 (integração de shell do VS Code) e
//!   OSC 133 (FinalTerm) e as devolve à parte, com a posição em bytes desde o início do
//!   histórico. Sobrevive a marca cortada entre leituras; marca maior que [`LIMITE_MARCA`] é
//!   descartada (não cresce sem fim). A linha de comando (`633;E`) só é confiável quando
//!   traz o código secreto gerado na abertura do terminal: qualquer programa pode imprimir a
//!   marca, só o shell integrado conhece o código. Outras sequências OSC passam intactas.
//!
//! Ideias (não código) de rokartur/rscode (Apache-2.0): `terminal/shell_integration.rs` e
//! `terminal.rs::decode`.

/// Tamanho máximo do conteúdo de uma marca OSC: acima disso ela é descartada inteira.
pub const LIMITE_MARCA: usize = 10 * 1024 * 1024;

/// Decodifica UTF-8 que chega em pedaços, guardando a cauda incompleta para o próximo.
#[derive(Debug, Default)]
pub struct DecodificadorUtf8 {
    cauda: Vec<u8>,
}

impl DecodificadorUtf8 {
    /// Texto do pedaço (mais a cauda anterior). Bytes inválidos viram "�"; um caractere
    /// incompleto no fim espera o próximo pedaço.
    pub fn decodificar(&mut self, pedaco: &[u8]) -> String {
        let mut bytes = std::mem::take(&mut self.cauda);
        bytes.extend_from_slice(pedaco);
        let mut texto = String::with_capacity(bytes.len());
        let mut resto = &bytes[..];
        loop {
            match std::str::from_utf8(resto) {
                Ok(s) => {
                    texto.push_str(s);
                    break;
                }
                Err(e) => {
                    let (bom, depois) = resto.split_at(e.valid_up_to());
                    texto.push_str(&String::from_utf8_lossy(bom));
                    match e.error_len() {
                        // Incompleto no fim: guarda para o próximo pedaço.
                        None => {
                            self.cauda = depois.to_vec();
                            break;
                        }
                        Some(n) => {
                            texto.push('\u{FFFD}');
                            resto = &depois[n..];
                        }
                    }
                }
            }
        }
        texto
    }

    /// Fim do fluxo: a cauda que sobrou não vai mais se completar e vira "�".
    pub fn terminar(&mut self) -> String {
        if self.cauda.is_empty() {
            String::new()
        } else {
            self.cauda.clear();
            "\u{FFFD}".into()
        }
    }
}

/// O que a marca diz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TipoMarca {
    /// `A`: começou o prompt.
    InicioPrompt,
    /// `B`: acabou o prompt, começa o que a pessoa digita.
    FimPrompt,
    /// `C`: o comando começou a rodar.
    InicioComando,
    /// `D[;código]`: o comando terminou.
    FimComando { codigo: Option<i32> },
    /// `633;E;linha[;código secreto]`: a linha de comando que vai rodar.
    LinhaDeComando { texto: String, confiavel: bool },
    /// `633;P;Chave=Valor` (por exemplo `Cwd=/pasta`).
    Propriedade { chave: String, valor: String },
}

/// Uma marca e onde ela apareceu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marca {
    pub tipo: TipoMarca,
    /// Bytes de saída desde o início do histórico, sem contar as marcas (as outras
    /// sequências de escape, como cores, contam: elas continuam na saída).
    pub posicao: u64,
}

/// O que uma leitura devolve: o texto sem as marcas e as marcas encontradas.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Leitura {
    pub texto: String,
    pub marcas: Vec<Marca>,
}

#[derive(Debug, Default)]
enum Estado {
    #[default]
    Normal,
    /// Viu ESC fora de uma OSC.
    Esc,
    /// Dentro de `ESC ]`, juntando o conteúdo.
    Osc,
    /// Viu ESC dentro da OSC: `\` fecha.
    OscEsc,
    /// A OSC passou do limite: joga fora até o terminador.
    Descartando,
    DescartandoEsc,
}

/// Lê a saída do terminal em pedaços e separa as marcas de integração do shell.
#[derive(Debug)]
pub struct LeitorDeMarcas {
    codigo: String,
    estado: Estado,
    osc: Vec<u8>,
    posicao: u64,
    utf8: DecodificadorUtf8,
}

impl LeitorDeMarcas {
    /// `codigo` é o segredo gerado na abertura do terminal e passado ao script de integração
    /// do shell (vazio = nenhuma linha de comando é confiável).
    pub fn novo(codigo: impl Into<String>) -> Self {
        Self {
            codigo: codigo.into(),
            estado: Estado::Normal,
            osc: Vec::new(),
            posicao: 0,
            utf8: DecodificadorUtf8::default(),
        }
    }

    /// Bytes de saída visível desde o início.
    pub fn posicao(&self) -> u64 {
        self.posicao
    }

    /// Lê mais um pedaço da saída.
    pub fn ler(&mut self, pedaco: &[u8]) -> Leitura {
        let mut visivel = Vec::with_capacity(pedaco.len());
        let mut marcas = Vec::new();
        for &b in pedaco {
            match self.estado {
                Estado::Normal if b == 0x1b => self.estado = Estado::Esc,
                Estado::Normal => visivel.push(b),
                Estado::Esc if b == b']' => {
                    self.osc.clear();
                    self.estado = Estado::Osc;
                }
                Estado::Esc => {
                    visivel.extend_from_slice(&[0x1b, b]);
                    self.estado = if b == 0x1b {
                        visivel.pop();
                        Estado::Esc
                    } else {
                        Estado::Normal
                    };
                }
                Estado::Osc | Estado::OscEsc if self.osc.len() > LIMITE_MARCA => {
                    self.osc = Vec::new();
                    self.estado = Estado::Descartando;
                }
                Estado::Osc if b == 0x07 => {
                    self.fechar_osc(&[0x07], &mut visivel, &mut marcas);
                }
                Estado::Osc if b == 0x1b => self.estado = Estado::OscEsc,
                Estado::Osc => self.osc.push(b),
                Estado::OscEsc if b == b'\\' => {
                    self.fechar_osc(b"\x1b\\", &mut visivel, &mut marcas);
                }
                Estado::OscEsc => {
                    self.osc.extend_from_slice(&[0x1b, b]);
                    self.estado = Estado::Osc;
                }
                Estado::Descartando if b == 0x07 => self.estado = Estado::Normal,
                Estado::Descartando if b == 0x1b => self.estado = Estado::DescartandoEsc,
                Estado::Descartando => {}
                Estado::DescartandoEsc => {
                    self.estado = if b == b'\\' {
                        Estado::Normal
                    } else {
                        Estado::Descartando
                    };
                }
            }
        }
        self.posicao += visivel.len() as u64;
        Leitura {
            texto: self.utf8.decodificar(&visivel),
            marcas,
        }
    }

    /// Fim do fluxo: devolve o que sobrou da cauda UTF-8.
    pub fn terminar(&mut self) -> String {
        self.utf8.terminar()
    }

    fn fechar_osc(&mut self, terminador: &[u8], visivel: &mut Vec<u8>, marcas: &mut Vec<Marca>) {
        self.estado = Estado::Normal;
        let osc = std::mem::take(&mut self.osc);
        match self.interpretar(&osc) {
            // A marca fica na posição da saída que veio antes dela.
            Some(tipo) => marcas.push(Marca {
                tipo,
                posicao: self.posicao + visivel.len() as u64,
            }),
            // Não é nossa (título da janela, link...): volta para a saída como veio.
            None => {
                visivel.extend_from_slice(b"\x1b]");
                visivel.extend_from_slice(&osc);
                visivel.extend_from_slice(terminador);
            }
        }
    }

    fn interpretar(&self, osc: &[u8]) -> Option<TipoMarca> {
        let texto = String::from_utf8_lossy(osc);
        let (familia, resto) = texto.split_once(';')?;
        if familia != "633" && familia != "133" {
            return None;
        }
        let mut partes = resto.split(';');
        let tipo = match partes.next()? {
            "A" => TipoMarca::InicioPrompt,
            "B" => TipoMarca::FimPrompt,
            "C" => TipoMarca::InicioComando,
            "D" => TipoMarca::FimComando {
                codigo: partes.next().and_then(|c| c.trim().parse().ok()),
            },
            "E" if familia == "633" => {
                let linha = desescapar(partes.next().unwrap_or_default());
                let codigo = partes.next();
                TipoMarca::LinhaDeComando {
                    texto: linha,
                    confiavel: !self.codigo.is_empty() && codigo == Some(self.codigo.as_str()),
                }
            }
            "P" if familia == "633" => {
                // Script do próprio zylos: a pasta vem sem escape (`C:\xdados` não é o byte 0xda).
                if let Some(pasta) = resto.strip_prefix("P;PastaCrua=") {
                    return Some(TipoMarca::Propriedade {
                        chave: "PastaCrua".into(),
                        valor: pasta.into(),
                    });
                }
                let (chave, valor) = partes.next()?.split_once('=')?;
                TipoMarca::Propriedade {
                    chave: chave.into(),
                    valor: desescapar(valor),
                }
            }
            _ => return None,
        };
        Some(tipo)
    }
}

/// `\\` vira `\` e `\xHH` vira o byte HH (é assim que o shell escapa `;` e quebras de linha).
fn desescapar(s: &str) -> String {
    let b = s.as_bytes();
    let mut saida = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && b.get(i + 1) == Some(&b'\\') {
            saida.push(b'\\');
            i += 2;
        } else if b[i] == b'\\' && b.get(i + 1) == Some(&b'x') {
            let hex = b
                .get(i + 2..i + 4)
                .filter(|h| h.iter().all(u8::is_ascii_hexdigit))
                .and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
            match hex {
                Some(v) => {
                    saida.push(v);
                    i += 4;
                }
                None => {
                    saida.push(b[i]);
                    i += 1;
                }
            }
        } else {
            saida.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&saida).into_owned()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ce_cedilha_cortado_nao_vira_substituto() {
        let bytes = "ação".as_bytes();
        let mut d = DecodificadorUtf8::default();
        let a = d.decodificar(&bytes[..2]); // "a" + metade do "ç"
        let b = d.decodificar(&bytes[2..]);
        assert_eq!(format!("{a}{b}"), "ação");
        assert!(!a.contains('\u{FFFD}'));
        assert_eq!(d.terminar(), "");
    }

    #[test]
    fn byte_invalido_vira_substituto_e_o_resto_segue() {
        let mut d = DecodificadorUtf8::default();
        assert_eq!(d.decodificar(b"a\xffb"), "a\u{FFFD}b");
        assert_eq!(d.decodificar(b"\xc3"), "");
        assert_eq!(d.terminar(), "\u{FFFD}");
    }

    #[test]
    fn marca_cortada_em_duas_leituras() {
        let mut l = LeitorDeMarcas::novo("segredo");
        let a = l.ler(b"$ ls\x1b]633;E;ls -la;seg");
        let b = l.ler(b"redo\x07\x1b]633;C\x07arquivo\n\x1b]133;D;2\x1b\\");
        assert_eq!(a.texto, "$ ls");
        assert!(a.marcas.is_empty());
        assert_eq!(b.texto, "arquivo\n");
        assert_eq!(
            b.marcas,
            vec![
                Marca {
                    tipo: TipoMarca::LinhaDeComando {
                        texto: "ls -la".into(),
                        confiavel: true
                    },
                    posicao: 4
                },
                Marca {
                    tipo: TipoMarca::InicioComando,
                    posicao: 4
                },
                Marca {
                    tipo: TipoMarca::FimComando { codigo: Some(2) },
                    posicao: 12
                },
            ]
        );
        assert_eq!(l.posicao(), 12);
    }

    #[test]
    fn marca_sem_o_codigo_nao_e_confiavel() {
        let mut l = LeitorDeMarcas::novo("segredo");
        for falsa in [
            &b"\x1b]633;E;rm -rf /\x07"[..],
            b"\x1b]633;E;rm -rf /;errado\x07",
        ] {
            let r = l.ler(falsa);
            assert!(matches!(
                &r.marcas[0].tipo,
                TipoMarca::LinhaDeComando {
                    confiavel: false,
                    ..
                }
            ));
        }
        // Sem código na abertura, nada é confiável, nem com código vazio na marca.
        let mut vazio = LeitorDeMarcas::novo("");
        let r = vazio.ler(b"\x1b]633;E;ls;\x07");
        assert!(matches!(
            &r.marcas[0].tipo,
            TipoMarca::LinhaDeComando {
                confiavel: false,
                ..
            }
        ));
    }

    #[test]
    fn escape_da_linha_de_comando_e_propriedade() {
        let mut l = LeitorDeMarcas::novo("k");
        let r = l.ler(b"\x1b]633;E;echo a\\x3bb \\\\ c;k\x07\x1b]633;P;Cwd=/tmp/x\x07");
        assert_eq!(
            r.marcas[0].tipo,
            TipoMarca::LinhaDeComando {
                texto: "echo a;b \\ c".into(),
                confiavel: true
            }
        );
        assert_eq!(
            r.marcas[1].tipo,
            TipoMarca::Propriedade {
                chave: "Cwd".into(),
                valor: "/tmp/x".into()
            }
        );
    }

    #[test]
    fn escape_hex_so_com_dois_digitos() {
        assert_eq!(desescapar(r"a\x+1b"), r"a\x+1b");
        assert_eq!(desescapar(r"a\x3"), r"a\x3");
        assert_eq!(desescapar(r"\x41ç"), "Aç");
    }

    #[test]
    fn outras_sequencias_passam_intactas() {
        let mut l = LeitorDeMarcas::novo("k");
        let entrada = b"\x1b]0;titulo\x07\x1b[31mvermelho\x1b[0m";
        let r = l.ler(entrada);
        assert_eq!(r.texto.as_bytes(), entrada);
        assert!(r.marcas.is_empty());
    }

    #[test]
    fn marca_gigante_e_descartada_e_o_texto_segue() {
        let mut l = LeitorDeMarcas::novo("k");
        l.ler(b"\x1b]633;E;");
        let bloco = vec![b'x'; 1024 * 1024];
        for _ in 0..11 {
            assert!(l.ler(&bloco).texto.is_empty());
        }
        let r = l.ler(b"fim\x07depois");
        assert_eq!(r.texto, "depois");
        assert!(r.marcas.is_empty());
    }

    #[test]
    fn pasta_crua_preserva_x_e_ponto_e_virgula() {
        let mut l = LeitorDeMarcas::novo("");
        let leitura = l.ler(b"\x1b]633;P;PastaCrua=C:\\xdados;a\x07");
        assert_eq!(
            leitura.marcas,
            vec![Marca {
                tipo: TipoMarca::Propriedade {
                    chave: "PastaCrua".into(),
                    valor: "C:\\xdados;a".into(),
                },
                posicao: 0,
            }]
        );
    }
}
