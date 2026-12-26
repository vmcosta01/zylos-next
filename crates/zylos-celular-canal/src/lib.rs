//! Protocolo do canal do celular: um objeto JSON por mensagem de texto do WebSocket.
//!
//! O gateway, as ferramentas `mobile.*` e o app falam só estes tipos.
//! `VERSAO` é a versão do protocolo; `BATIMENTO_S` é o intervalo de cada lado.

use serde::{Deserialize, Serialize};

pub const VERSAO: u32 = 1;
pub const BATIMENTO_S: u64 = 5; // cada lado manda; 2 perdidos = queda (<= 15 s)
pub const MAX_MENSAGEM: usize = 16 * 1024 * 1024;

/// Ação pedida pelo PC ao celular. `Digitar` carrega texto sensível: o `Debug`
/// dele mostra só o número de caracteres.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Acao {
    Tela,
    Tocar {
        x: i32,
        y: i32,
    },
    Digitar {
        texto: String,
    },
    LimparCampo,
    Tecla {
        codigo: u32,
    },
    Deslizar {
        de: [i32; 2],
        para: [i32; 2],
        ms: u32,
    },
    Tamanho,
    AbrirApp {
        pacote: String,
    },
    AbrirUrl {
        url: String,
    },
    PararApp {
        pacote: String,
    },
    Captura,
}

impl Acao {
    /// Só leitura: não muda nada no celular, então não pede aprovação.
    pub fn so_leitura(&self) -> bool {
        matches!(self, Acao::Tela | Acao::Tamanho | Acao::Captura)
    }

    /// Recusa cedo o que o celular não aceita, antes de gastar o canal.
    pub fn validar(&self) -> Result<(), String> {
        match self {
            Acao::Tela | Acao::LimparCampo | Acao::Tamanho | Acao::Captura => Ok(()),
            Acao::Tocar { x, y } => {
                checar_coordenada(*x)?;
                checar_coordenada(*y)?;
                Ok(())
            }
            Acao::Digitar { texto } => {
                if texto.chars().count() > 5_000 {
                    return Err("texto com mais de 5000 caracteres".to_string());
                }
                Ok(())
            }
            Acao::Tecla { codigo } => {
                if *codigo > 400 {
                    return Err(format!("código de tecla {codigo} acima de 400"));
                }
                Ok(())
            }
            Acao::Deslizar { de, para, ms } => {
                for coordenada in de.iter().chain(para.iter()) {
                    checar_coordenada(*coordenada)?;
                }
                if !(1..=10_000).contains(ms) {
                    return Err(format!("duração {ms} ms fora de 1..=10000"));
                }
                Ok(())
            }
            Acao::AbrirApp { pacote } | Acao::PararApp { pacote } => checar_pacote(pacote),
            Acao::AbrirUrl { url } => checar_url(url),
        }
    }
}

fn checar_coordenada(valor: i32) -> Result<(), String> {
    if (0..=20_000).contains(&valor) {
        Ok(())
    } else {
        Err(format!("coordenada {valor} fora de 0..=20000"))
    }
}

fn checar_pacote(pacote: &str) -> Result<(), String> {
    let valido = (1..=200).contains(&pacote.len())
        && !pacote.starts_with('.')
        && pacote.contains('.')
        && pacote
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_');
    if valido {
        Ok(())
    } else {
        Err(format!("pacote inválido: {pacote}"))
    }
}

fn checar_url(url: &str) -> Result<(), String> {
    if url.chars().count() > 2_000 {
        return Err("url com mais de 2000 caracteres".to_string());
    }
    let esquema = url.split_once(':').map(|(esquema, _)| esquema);
    let Some(esquema) = esquema else {
        return Err(format!("url sem esquema: {url}"));
    };
    let valido = !esquema.is_empty()
        && esquema
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase())
        && esquema
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '+' | '-' | '.'))
        && !matches!(
            esquema.to_ascii_lowercase().as_str(),
            "file" | "content" | "javascript" | "intent" | "data"
        );
    if valido {
        Ok(())
    } else {
        Err(format!("esquema de url não permitido: {esquema}"))
    }
}

impl std::fmt::Debug for Acao {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Digitar pode ser senha: nunca imprime o texto, só quantos caracteres.
        match self {
            Acao::Digitar { texto } => f
                .debug_struct("Digitar")
                .field("texto", &format!("<{} caracteres>", texto.chars().count()))
                .finish(),
            Acao::Tocar { x, y } => f.debug_struct("Tocar").field("x", x).field("y", y).finish(),
            Acao::Deslizar { de, para, ms } => f
                .debug_struct("Deslizar")
                .field("de", de)
                .field("para", para)
                .field("ms", ms)
                .finish(),
            Acao::Tecla { codigo } => f.debug_struct("Tecla").field("codigo", codigo).finish(),
            Acao::AbrirApp { pacote } => {
                f.debug_struct("AbrirApp").field("pacote", pacote).finish()
            }
            Acao::AbrirUrl { url } => f.debug_struct("AbrirUrl").field("url", url).finish(),
            Acao::PararApp { pacote } => {
                f.debug_struct("PararApp").field("pacote", pacote).finish()
            }
            Acao::Tela => f.debug_tuple("Tela").finish(),
            Acao::LimparCampo => f.debug_tuple("LimparCampo").finish(),
            Acao::Tamanho => f.debug_tuple("Tamanho").finish(),
            Acao::Captura => f.debug_tuple("Captura").finish(),
        }
    }
}

/// Mensagem do PC para o celular.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "msg", rename_all = "snake_case")]
pub enum DoPc {
    Bemvindo {
        versao: u32,
    },
    Acao {
        id: String,
        prazo_ms: u64,
        acao: Acao,
    },
    Batimento,
    Erro {
        codigo: String,
        mensagem: String,
    },
}

/// Mensagem do celular para o PC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "msg", rename_all = "snake_case")]
pub enum DoCelular {
    Hello {
        versao: u32,
        capacidades: Vec<String>,
        controle: bool,
    },
    Resultado {
        id: String,
        desfecho: Desfecho,
    },
    Situacao {
        controle: bool,
    },
    Batimento,
}

/// Resultado de uma ação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "fim", rename_all = "snake_case")]
pub enum Desfecho {
    Feito { dados: serde_json::Value },
    Recusado { motivo: Motivo, detalhe: String },
    Falhou { erro: String },
}

/// Por que uma ação foi recusada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Motivo {
    ControleDesligado,
    Parado,
    AppProibido,
    SobreposicaoDesconhecida,
    ServicoDesligado,
    SemCapacidade,
    PrazoVencido,
}

impl Motivo {
    /// Frase curta em português para a pessoa ler.
    pub fn frase(self) -> &'static str {
        match self {
            Motivo::ControleDesligado => "O controle remoto está desligado.",
            Motivo::Parado => "O celular está parado.",
            Motivo::AppProibido => "Este app está proibido.",
            Motivo::SobreposicaoDesconhecida => "Não sei qual janela está por cima.",
            Motivo::ServicoDesligado => "O serviço do celular está desligado.",
            Motivo::SemCapacidade => "O celular não tem essa capacidade.",
            Motivo::PrazoVencido => "O prazo da ação venceu.",
        }
    }
}

/// Nó da árvore de tela (dados de `Tela`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct No {
    #[serde(default)]
    pub texto: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub classe: String,
    #[serde(default)]
    pub pacote: String,
    #[serde(default)]
    pub clicavel: bool,
    #[serde(default = "padrao_ativo")]
    pub ativo: bool,
    #[serde(default)]
    pub marcado: bool,
    #[serde(default)]
    pub senha: bool,
    #[serde(default)]
    pub focado: bool,
    /// Obrigatório: limites do nó em pixels, `[esquerda, topo, direita, base]`.
    pub limites: [i32; 4],
}

fn padrao_ativo() -> bool {
    true
}

/// Retrato da tela (dados de `Tela`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Retrato {
    pub nos: Vec<No>,
    pub largura: i32,
    pub altura: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degradado: Option<String>,
}

/// Imagem capturada (dados de `Captura`). O `Debug` mostra só o tamanho.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Imagem {
    pub png_base64: String,
}

impl std::fmt::Debug for Imagem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Imagem")
            .field(
                "png_base64",
                &format!("<{} caracteres>", self.png_base64.len()),
            )
            .finish()
    }
}

/// Medida da tela (dados de `Tamanho`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Medida {
    pub largura: i32,
    pub altura: i32,
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn ida_e_volta<T>(valor: &T)
    where
        T: Serialize + for<'de> Deserialize<'de> + PartialEq + std::fmt::Debug,
    {
        let texto = serde_json::to_string(valor).expect("serializa");
        let de_volta: T = serde_json::from_str(&texto).expect("desserializa");
        assert_eq!(&de_volta, valor);
    }

    #[test]
    fn ida_e_volta_de_todas_as_mensagens() {
        ida_e_volta(&DoPc::Bemvindo { versao: VERSAO });
        ida_e_volta(&DoPc::Acao {
            id: "1".to_string(),
            prazo_ms: 5_000,
            acao: Acao::Tocar { x: 10, y: 20 },
        });
        ida_e_volta(&DoPc::Batimento);
        ida_e_volta(&DoPc::Erro {
            codigo: "x".to_string(),
            mensagem: "falhou".to_string(),
        });
        ida_e_volta(&DoCelular::Hello {
            versao: VERSAO,
            capacidades: vec!["tela".to_string()],
            controle: true,
        });
        ida_e_volta(&DoCelular::Resultado {
            id: "1".to_string(),
            desfecho: Desfecho::Feito {
                dados: json!({ "ok": true }),
            },
        });
        ida_e_volta(&DoCelular::Situacao { controle: false });
        ida_e_volta(&DoCelular::Batimento);
        ida_e_volta(&Desfecho::Recusado {
            motivo: Motivo::AppProibido,
            detalhe: "proibido".to_string(),
        });
        ida_e_volta(&Desfecho::Falhou {
            erro: "boom".to_string(),
        });
        ida_e_volta(&Acao::Digitar {
            texto: "segredo".to_string(),
        });
        ida_e_volta(&Acao::Deslizar {
            de: [0, 0],
            para: [10, 10],
            ms: 100,
        });
        ida_e_volta(&Acao::AbrirApp {
            pacote: "com.exemplo.app".to_string(),
        });
        ida_e_volta(&Acao::AbrirUrl {
            url: "https://exemplo.com".to_string(),
        });
        ida_e_volta(&Acao::PararApp {
            pacote: "com.exemplo.app".to_string(),
        });
        ida_e_volta(&Acao::Tecla { codigo: 66 });
        ida_e_volta(&Acao::Tela);
        ida_e_volta(&Acao::LimparCampo);
        ida_e_volta(&Acao::Tamanho);
        ida_e_volta(&Acao::Captura);
        ida_e_volta(&Medida {
            largura: 1080,
            altura: 2400,
        });
        ida_e_volta(&Imagem {
            png_base64: "iVBORw==".to_string(),
        });
    }

    #[test]
    fn json_literal_de_acao_com_tocar() {
        let mensagem = DoPc::Acao {
            id: "42".to_string(),
            prazo_ms: 10_000,
            acao: Acao::Tocar { x: 100, y: 200 },
        };
        let texto = serde_json::to_string(&mensagem).expect("serializa");
        assert_eq!(
            texto,
            r#"{"msg":"acao","id":"42","prazo_ms":10000,"acao":{"tipo":"tocar","x":100,"y":200}}"#
        );
    }

    #[test]
    fn no_sem_campos_opcionais_usa_padrao() {
        let no: No = serde_json::from_str(r#"{"limites":[1,2,3,4]}"#).expect("desserializa");
        assert_eq!(no.texto, "");
        assert_eq!(no.id, "");
        assert_eq!(no.descricao, "");
        assert_eq!(no.classe, "");
        assert_eq!(no.pacote, "");
        assert!(!no.clicavel);
        assert!(no.ativo, "ativo ausente vale true");
        assert!(!no.marcado);
        assert!(!no.senha);
        assert!(!no.focado);
        assert_eq!(no.limites, [1, 2, 3, 4]);
    }

    #[test]
    fn no_sem_limites_nao_desserializa() {
        assert!(serde_json::from_str::<No>(r#"{"texto":"oi"}"#).is_err());
    }

    #[test]
    fn retrato_sem_degradado_omite_o_campo() {
        let retrato = Retrato {
            nos: vec![],
            largura: 1080,
            altura: 2400,
            degradado: None,
        };
        let texto = serde_json::to_string(&retrato).expect("serializa");
        assert_eq!(texto, r#"{"nos":[],"largura":1080,"altura":2400}"#);
        ida_e_volta(&retrato);
    }

    #[test]
    fn retrato_com_degradado_serializa() {
        let retrato = Retrato {
            nos: vec![],
            largura: 1,
            altura: 1,
            degradado: Some("sem acessibilidade".to_string()),
        };
        let texto = serde_json::to_string(&retrato).expect("serializa");
        assert!(texto.contains(r#""degradado":"sem acessibilidade""#));
        ida_e_volta(&retrato);
    }

    #[test]
    fn debug_de_digitar_nao_mostra_o_texto() {
        let texto = format!(
            "{:?}",
            Acao::Digitar {
                texto: "senha-super-secreta".to_string(),
            }
        );
        assert!(!texto.contains("senha-super-secreta"));
        assert!(texto.contains("19"));
    }

    #[test]
    fn debug_de_imagem_mostra_so_o_tamanho() {
        let texto = format!(
            "{:?}",
            Imagem {
                png_base64: "iVBORw0KGgo=".to_string()
            }
        );
        assert!(!texto.contains("iVBORw0KGgo="));
        assert!(texto.contains("12"));
    }

    #[test]
    fn so_leitura_so_tela_tamanho_e_captura() {
        assert!(Acao::Tela.so_leitura());
        assert!(Acao::Tamanho.so_leitura());
        assert!(Acao::Captura.so_leitura());
        assert!(!Acao::Tocar { x: 0, y: 0 }.so_leitura());
        assert!(!Acao::Digitar {
            texto: "x".to_string()
        }
        .so_leitura());
        assert!(!Acao::LimparCampo.so_leitura());
        assert!(!Acao::Tecla { codigo: 1 }.so_leitura());
        assert!(!Acao::Deslizar {
            de: [0, 0],
            para: [1, 1],
            ms: 1
        }
        .so_leitura());
        assert!(!Acao::AbrirApp {
            pacote: "com.exemplo".to_string()
        }
        .so_leitura());
        assert!(!Acao::AbrirUrl {
            url: "https://exemplo.com".to_string()
        }
        .so_leitura());
        assert!(!Acao::PararApp {
            pacote: "com.exemplo".to_string()
        }
        .so_leitura());
    }

    #[test]
    fn validar_aceita_os_limites() {
        assert!(Acao::Tocar { x: 0, y: 20_000 }.validar().is_ok());
        assert!(Acao::Deslizar {
            de: [0, 0],
            para: [20_000, 20_000],
            ms: 1
        }
        .validar()
        .is_ok());
        assert!(Acao::Deslizar {
            de: [0, 0],
            para: [1, 1],
            ms: 10_000
        }
        .validar()
        .is_ok());
        assert!(Acao::Digitar {
            texto: "a".repeat(5_000)
        }
        .validar()
        .is_ok());
        assert!(Acao::Tecla { codigo: 400 }.validar().is_ok());
        assert!(Acao::AbrirApp {
            pacote: "com.exemplo.app".to_string()
        }
        .validar()
        .is_ok());
        assert!(Acao::AbrirUrl {
            url: "https://exemplo.com".to_string()
        }
        .validar()
        .is_ok());
        assert!(Acao::AbrirUrl {
            url: "http://exemplo.com".to_string()
        }
        .validar()
        .is_ok());
        assert!(Acao::AbrirUrl {
            url: "ftp://exemplo.com".to_string()
        }
        .validar()
        .is_ok());
    }

    #[test]
    fn validar_recusa_coordenadas_fora_do_intervalo() {
        assert!(Acao::Tocar { x: -1, y: 0 }.validar().is_err());
        assert!(Acao::Tocar { x: 0, y: 20_001 }.validar().is_err());
        assert!(Acao::Deslizar {
            de: [0, -1],
            para: [0, 0],
            ms: 1
        }
        .validar()
        .is_err());
        assert!(Acao::Deslizar {
            de: [0, 0],
            para: [20_001, 0],
            ms: 1
        }
        .validar()
        .is_err());
    }

    #[test]
    fn validar_recusa_duracao_fora_do_intervalo() {
        assert!(Acao::Deslizar {
            de: [0, 0],
            para: [1, 1],
            ms: 0
        }
        .validar()
        .is_err());
        assert!(Acao::Deslizar {
            de: [0, 0],
            para: [1, 1],
            ms: 10_001
        }
        .validar()
        .is_err());
    }

    #[test]
    fn validar_recusa_texto_longo() {
        assert!(Acao::Digitar {
            texto: "a".repeat(5_001)
        }
        .validar()
        .is_err());
    }

    #[test]
    fn validar_recusa_codigo_acima_de_400() {
        assert!(Acao::Tecla { codigo: 401 }.validar().is_err());
    }

    #[test]
    fn validar_recusa_pacotes_invalidos() {
        for pacote in [
            "",
            "sem_ponto",
            ".com.exemplo",
            "com.exemplo ",
            "com/exemplo",
            "com.exemplo-",
            "com.exemplo!",
        ] {
            assert!(
                Acao::AbrirApp {
                    pacote: pacote.to_string()
                }
                .validar()
                .is_err(),
                "pacote {pacote:?} deveria ser recusado"
            );
            assert!(
                Acao::PararApp {
                    pacote: pacote.to_string()
                }
                .validar()
                .is_err(),
                "pacote {pacote:?} deveria ser recusado"
            );
        }
        assert!(Acao::AbrirApp {
            pacote: "a".repeat(201)
        }
        .validar()
        .is_err());
    }

    #[test]
    fn validar_recusa_urls_invalidas() {
        for url in [
            "",
            "exemplo.com",
            "file:///etc/passwd",
            "content://midia/1",
            "javascript:alert(1)",
            "intent://abrir",
            "data:text/plain,oi",
            "FILE:///etc/passwd",
            "JavaScript:alert(1)",
            "1http://exemplo.com",
            "http//exemplo.com",
        ] {
            assert!(
                Acao::AbrirUrl {
                    url: url.to_string()
                }
                .validar()
                .is_err(),
                "url {url:?} deveria ser recusada"
            );
        }
        assert!(Acao::AbrirUrl {
            url: format!("https://exemplo.com/{}", "a".repeat(2_000))
        }
        .validar()
        .is_err());
    }

    #[test]
    fn validar_aceita_outros_esquemas() {
        for url in ["ftp://exemplo.com", "tel:+5511999999999", "a+b-c.d://x"] {
            assert!(
                Acao::AbrirUrl {
                    url: url.to_string()
                }
                .validar()
                .is_ok(),
                "url {url:?} deveria ser aceita"
            );
        }
    }

    #[test]
    fn frase_de_cada_motivo() {
        for motivo in [
            Motivo::ControleDesligado,
            Motivo::Parado,
            Motivo::AppProibido,
            Motivo::SobreposicaoDesconhecida,
            Motivo::ServicoDesligado,
            Motivo::SemCapacidade,
            Motivo::PrazoVencido,
        ] {
            assert!(!motivo.frase().is_empty());
        }
        assert_eq!(
            Motivo::ControleDesligado.frase(),
            "O controle remoto está desligado."
        );
    }
}
