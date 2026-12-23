//! Comandos instantâneos sem modelo (F65.12).
//!
//! "rolar", "voltar", "próxima aba", "digitar X"... quando a mensagem da pessoa é só isso e a
//! execução tem as ferramentas `computador.*`, a chamada sai casada aqui, sem esperar o
//! modelo. Ela passa pelo mesmo caminho de qualquer chamada (aprovação, regras do desktop,
//! `Esc`). Se a ferramenta der certo, a resposta final também sai sem modelo; se der erro, o
//! modelo assume a partir dali. Qualquer outra mensagem segue o fluxo normal.
//!
//! O casamento é de frase inteira: "voltar para a página de pedidos e baixar a nota" não casa
//! com "voltar" e vai ao modelo.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

use crate::cerebro::Cerebro;

/// Prefixo do id das chamadas feitas aqui (para reconhecer o resultado na volta seguinte).
const PREFIXO_ID: &str = "rapido-";

/// Uma chamada casada.
#[derive(Debug, Clone, PartialEq)]
pub struct Comando {
    /// Nome completo da ferramenta (`computador.tecla`).
    pub ferramenta: &'static str,
    pub argumentos: Value,
    /// O que foi feito, para a resposta final.
    pub descricao: String,
}

/// Frase → (tecla, modificadores, descrição).
const TECLAS: &[(&[&str], &str, &[&str], &str)] = &[
    (
        &[
            "rolar",
            "rola",
            "rolar para baixo",
            "rola para baixo",
            "descer",
            "desce",
            "scroll",
            "scroll down",
        ],
        "pagedown",
        &[],
        "rolei para baixo",
    ),
    (
        &[
            "rolar para cima",
            "rola para cima",
            "subir",
            "sobe",
            "scroll up",
        ],
        "pageup",
        &[],
        "rolei para cima",
    ),
    (
        &["voltar", "volta", "voltar pagina", "go back", "back"],
        "esquerda",
        &["alt"],
        "voltei uma página",
    ),
    (
        &["avancar", "avanca", "go forward", "forward"],
        "direita",
        &["alt"],
        "avancei uma página",
    ),
    (
        &["proxima aba", "next tab"],
        "tab",
        &["ctrl"],
        "fui para a próxima aba",
    ),
    (
        &["aba anterior", "previous tab"],
        "tab",
        &["ctrl", "shift"],
        "fui para a aba anterior",
    ),
    (
        &["nova aba", "new tab"],
        "t",
        &["ctrl"],
        "abri uma aba nova",
    ),
    (
        &["fechar aba", "fecha aba", "fechar a aba", "close tab"],
        "w",
        &["ctrl"],
        "fechei a aba",
    ),
    (
        &[
            "atualizar",
            "atualiza",
            "recarregar",
            "recarrega",
            "reload",
            "refresh",
        ],
        "f5",
        &[],
        "recarreguei a página",
    ),
    (
        &["enter", "apertar enter", "aperta enter"],
        "enter",
        &[],
        "apertei Enter",
    ),
    (&["copiar", "copia", "copy"], "c", &["ctrl"], "copiei"),
    (&["colar", "cola", "paste"], "v", &["ctrl"], "colei"),
    (&["desfazer", "desfaz", "undo"], "z", &["ctrl"], "desfiz"),
    (&["salvar", "salva", "save"], "s", &["ctrl"], "salvei"),
    (
        &["topo", "ir para o topo", "ir pro topo"],
        "home",
        &["ctrl"],
        "fui para o topo",
    ),
    (
        &["fim da pagina", "ir para o fim"],
        "end",
        &["ctrl"],
        "fui para o fim",
    ),
];

const VERBOS_DIGITAR: &[&str] = &[
    "digitar ",
    "digite ",
    "digita ",
    "escrever ",
    "escreva ",
    "type ",
];

/// Minúsculas, sem acento, sem pontuação no fim, sem "por favor", espaços simples.
fn normalizar(texto: &str) -> String {
    let sem_acento: String = texto
        .trim()
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect();
    let mut s = sem_acento
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches(['.', '!', '?', ' '])
        .to_string();
    for resto in ["por favor", "pf", "please"] {
        if let Some(t) = s.strip_suffix(resto) {
            s = t.trim_end_matches([' ', ',']).to_string();
        }
        if let Some(t) = s.strip_prefix(resto) {
            s = t.trim_start_matches([' ', ',']).to_string();
        }
    }
    s.trim_end_matches(['.', '!', '?', ' ']).to_string()
}

/// Casa a mensagem inteira com um comando instantâneo.
pub fn casar(texto: &str) -> Option<Comando> {
    let original = texto.trim();
    // "digitar X": o texto vai como a pessoa escreveu (maiúsculas, acentos).
    let minusc = original.to_lowercase();
    for verbo in VERBOS_DIGITAR {
        if minusc.starts_with(verbo) {
            // `get`: a minúscula pode ter mudado o tamanho em bytes de alguma letra.
            let resto = original.get(verbo.len()..)?.trim();
            let resto = tirar_aspas(resto);
            if resto.is_empty() || resto.chars().count() > 500 {
                return None;
            }
            return Some(Comando {
                ferramenta: "computador.digitar",
                argumentos: json!({ "texto": resto }),
                descricao: format!("digitei \"{resto}\""),
            });
        }
    }
    let n = normalizar(original);
    TECLAS.iter().find_map(|(frases, tecla, mods, descricao)| {
        frases.contains(&n.as_str()).then(|| Comando {
            ferramenta: "computador.tecla",
            argumentos: {
                let intencao = if *tecla == "enter" {
                    "enviar"
                } else {
                    "navegar"
                };
                let mut v = json!({ "tecla": tecla, "intencao": intencao });
                if !mods.is_empty() {
                    v["modificadores"] = json!(mods);
                }
                v
            },
            descricao: (*descricao).to_string(),
        })
    })
}

fn tirar_aspas(s: &str) -> &str {
    for (a, f) in [('"', '"'), ('\'', '\''), ('“', '”'), ('«', '»')] {
        if let Some(t) = s.strip_prefix(a).and_then(|t| t.strip_suffix(f)) {
            return t;
        }
    }
    s
}

fn texto_do_usuario(m: &Mensagem) -> Option<String> {
    let Mensagem::Usuario { partes } = m else {
        return None;
    };
    let mut t = String::new();
    for p in partes {
        match p {
            Parte::Texto { texto } => t.push_str(texto),
            // Com imagem ou anexo, a pessoa quer que o modelo olhe.
            _ => return None,
        }
    }
    Some(t)
}

fn oferecida(ferramentas: &[DefinicaoFerramenta], nome: &str) -> bool {
    ferramentas.iter().any(|f| f.nome == nome)
}

/// O que fazer nesta volta sem chamar o modelo, se der.
fn decidir(
    mensagens: &[Mensagem],
    ferramentas: &[DefinicaoFerramenta],
) -> Option<RespostaConversa> {
    match mensagens.last()? {
        ultima @ Mensagem::Usuario { .. } => {
            let c = casar(&texto_do_usuario(ultima)?)?;
            if !oferecida(ferramentas, c.ferramenta) {
                return None;
            }
            Some(RespostaConversa {
                partes: Vec::new(),
                chamadas: vec![ChamadaFerramenta {
                    id: format!("{PREFIXO_ID}{}", mensagens.len()),
                    nome: c.ferramenta.to_string(),
                    argumentos: c.argumentos,
                }],
                motivo_parada: MotivoParada::Ferramenta,
                uso: None,
            })
        }
        Mensagem::ResultadoFerramenta {
            id_chamada, erro, ..
        } if !erro && id_chamada.starts_with(PREFIXO_ID) => {
            // [.., Usuario (o comando), Assistente (a chamada), Resultado]
            let n = mensagens.len();
            let pedido = mensagens.get(n.checked_sub(3)?)?;
            let Mensagem::Assistente { chamadas, .. } = mensagens.get(n - 2)? else {
                return None;
            };
            if chamadas.len() != 1 || &chamadas[0].id != id_chamada {
                return None;
            }
            let c = casar(&texto_do_usuario(pedido)?)?;
            let mut d = c.descricao;
            if let Some(p) = d.get_mut(0..1) {
                p.make_ascii_uppercase();
            }
            Some(RespostaConversa {
                partes: vec![Parte::Texto {
                    texto: format!("{d}."),
                }],
                chamadas: Vec::new(),
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
        _ => None,
    }
}

/// Cérebro que atende os comandos instantâneos e passa o resto ao cérebro de dentro.
pub struct CerebroRapido {
    dentro: Arc<dyn Cerebro>,
}

impl CerebroRapido {
    pub fn novo(dentro: Arc<dyn Cerebro>) -> Self {
        Self { dentro }
    }
}

#[async_trait]
impl Cerebro for CerebroRapido {
    fn provedor(&self) -> &str {
        self.dentro.provedor()
    }

    fn modelo(&self) -> &str {
        self.dentro.modelo()
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        if let Some(r) = decidir(mensagens, ferramentas) {
            tracing::info!(
                chamadas = r.chamadas.len(),
                "comando instantâneo, sem modelo"
            );
            return Ok(r);
        }
        self.dentro.pensar(sistema, mensagens, ferramentas).await
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Instant;

    #[test]
    fn dez_comandos_casam_em_menos_de_10_ms() {
        let frases = [
            "rolar",
            "Voltar.",
            "próxima aba",
            "aba anterior",
            "Atualizar, por favor!",
            "fechar aba",
            "nova aba",
            "copiar",
            "colar",
            "digitar Olá, Mundo",
        ];
        let inicio = Instant::now();
        let casados: Vec<Comando> = frases.iter().filter_map(|f| casar(f)).collect();
        let gasto = inicio.elapsed();
        assert_eq!(casados.len(), 10);
        assert!(gasto.as_millis() < 10, "{gasto:?}");
        assert_eq!(
            casados[1].argumentos,
            json!({"tecla": "esquerda", "intencao": "navegar", "modificadores": ["alt"]})
        );
        assert_eq!(
            casados[2].argumentos,
            json!({"tecla": "tab", "intencao": "navegar", "modificadores": ["ctrl"]})
        );
        assert_eq!(casados[9].ferramenta, "computador.digitar");
        assert_eq!(casados[9].argumentos, json!({"texto": "Olá, Mundo"}));
    }

    #[test]
    fn frase_maior_vai_ao_modelo() {
        for f in [
            "voltar para a página de pedidos e baixar a nota",
            "rolar até achar o botão de pagar",
            "copiar o texto do e-mail para um arquivo",
            "o que é uma aba?",
            "digitar",
            "",
        ] {
            assert_eq!(casar(f), None, "{f}");
        }
        assert_eq!(
            casar("digite \"Bom dia\"").unwrap().argumentos,
            json!({"texto": "Bom dia"})
        );
    }

    fn def(nome: &str) -> DefinicaoFerramenta {
        DefinicaoFerramenta {
            nome: nome.into(),
            descricao: String::new(),
            esquema: json!({"type": "object"}),
        }
    }

    fn usuario(t: &str) -> Mensagem {
        Mensagem::Usuario {
            partes: vec![Parte::Texto { texto: t.into() }],
        }
    }

    #[test]
    fn sem_a_ferramenta_ou_com_anexo_nao_casa() {
        let ms = [usuario("rolar")];
        assert!(decidir(&ms, &[def("web.ler")]).is_none());
        let com_imagem = [Mensagem::Usuario {
            partes: vec![
                Parte::Texto {
                    texto: "rolar".into(),
                },
                Parte::Imagem {
                    mime: "image/png".into(),
                    base64: String::new(),
                },
            ],
        }];
        assert!(decidir(&com_imagem, &[def("computador.tecla")]).is_none());
    }

    #[test]
    fn chamada_e_resposta_final_saem_sem_modelo_e_erro_volta_ao_modelo() {
        let ferramentas = [def("computador.tecla"), def("computador.digitar")];
        let mut ms = vec![usuario("próxima aba")];
        let r = decidir(&ms, &ferramentas).unwrap();
        assert_eq!(r.motivo_parada, MotivoParada::Ferramenta);
        let chamada = r.chamadas[0].clone();
        assert_eq!(chamada.nome, "computador.tecla");
        ms.push(Mensagem::Assistente {
            partes: Vec::new(),
            chamadas: vec![chamada.clone()],
        });
        ms.push(Mensagem::ResultadoFerramenta {
            id_chamada: chamada.id.clone(),
            partes: vec![Parte::Texto { texto: "ok".into() }],
            erro: false,
        });
        let fim = decidir(&ms, &ferramentas).unwrap();
        assert_eq!(fim.texto(), "Fui para a próxima aba.");
        assert_eq!(fim.motivo_parada, MotivoParada::Fim);
        if let Some(Mensagem::ResultadoFerramenta { erro, .. }) = ms.last_mut() {
            *erro = true;
        }
        assert!(decidir(&ms, &ferramentas).is_none());
    }
}
