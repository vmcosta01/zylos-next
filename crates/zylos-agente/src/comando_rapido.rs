//! Comandos instantâneos sem modelo (F65.12).
//!
//! "rolar", "voltar", "próxima aba", "digitar X"... quando a mensagem da pessoa é só isso e a
//! execução tem as ferramentas `computador.*` ou `mobile.*`, a chamada sai casada aqui, sem
//! esperar o modelo. Ela passa pelo mesmo caminho de qualquer chamada (aprovação, regras do
//! desktop, `Esc`). Se a ferramenta der certo, a resposta final também sai sem modelo; se der
//! erro, o modelo assume a partir dali. Qualquer outra mensagem segue o fluxo normal.
//!
//! O casamento é de frase inteira: "voltar para a página de pedidos e baixar a nota" não casa
//! com "voltar" e vai ao modelo. O alvo sai do sufixo ("no celular", "no computador") ou das
//! ferramentas oferecidas; sem sufixo e com as duas famílias, vale o computador, como antes.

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

/// Alvo de um comando instantâneo: o computador ou o celular.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Alvo {
    Computador,
    Celular,
}

// Frases que valem no computador e no celular.
const DESCER: &[&str] = &[
    "rolar",
    "rola",
    "rolar para baixo",
    "rola para baixo",
    "descer",
    "desce",
    "scroll",
    "scroll down",
];
const SUBIR: &[&str] = &[
    "rolar para cima",
    "rola para cima",
    "subir",
    "sobe",
    "scroll up",
];
const VOLTAR: &[&str] = &["voltar", "volta", "voltar pagina", "go back", "back"];
const ENTER: &[&str] = &["enter", "apertar enter", "aperta enter"];

/// Frase → (tecla, modificadores, descrição).
const TECLAS: &[(&[&str], &str, &[&str], &str)] = &[
    (DESCER, "pagedown", &[], "rolei para baixo"),
    (SUBIR, "pageup", &[], "rolei para cima"),
    (VOLTAR, "esquerda", &["alt"], "voltei uma página"),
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
    (ENTER, "enter", &[], "apertei Enter"),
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

/// Sufixos que forçam o alvo; o sufixo sai da frase antes de casar.
const SUFIXOS_ALVO: &[(&str, Alvo)] = &[
    (" no celular", Alvo::Celular),
    (" no telefone", Alvo::Celular),
    (" no computador", Alvo::Computador),
    (" no pc", Alvo::Computador),
];

/// Frases do celular que casam com `mobile.deslizar` (direção, descrição).
const DESLIZAR: &[(&[&str], &str, &str)] = &[
    (DESCER, "cima", "rolei para baixo"),
    (SUBIR, "baixo", "rolei para cima"),
    (
        &[
            "deslizar para a esquerda",
            "deslizar para esquerda",
            "desliza para a esquerda",
            "desliza para esquerda",
        ],
        "esquerda",
        "deslizei para a esquerda",
    ),
    (
        &[
            "deslizar para a direita",
            "deslizar para direita",
            "desliza para a direita",
            "desliza para direita",
        ],
        "direita",
        "deslizei para a direita",
    ),
    (
        &[
            "painel rapido",
            "abrir painel rapido",
            "abre o painel rapido",
            "abrir o painel rapido",
        ],
        "painel_rapido",
        "abri o painel rápido",
    ),
];

/// Frases do celular que casam com `mobile.tecla` (tecla, descrição).
const TECLAS_CELULAR: &[(&[&str], &str, &str)] = &[
    (VOLTAR, "voltar", "voltei"),
    (
        &[
            "inicio",
            "tela inicial",
            "ir para o inicio",
            "home",
            "ir para a tela inicial",
        ],
        "inicio",
        "fui para a tela inicial",
    ),
    (
        &["recentes", "apps recentes", "aplicativos recentes"],
        "recentes",
        "abri os apps recentes",
    ),
    (ENTER, "enter", "apertei Enter"),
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

/// Casa a mensagem inteira com um comando instantâneo do computador.
pub fn casar(texto: &str) -> Option<Comando> {
    casar_como(texto, Alvo::Computador)
}

/// Casa a mensagem inteira com um comando instantâneo do alvo dado.
fn casar_como(texto: &str, alvo: Alvo) -> Option<Comando> {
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
                ferramenta: match alvo {
                    Alvo::Computador => "computador.digitar",
                    Alvo::Celular => "mobile.digitar",
                },
                argumentos: match alvo {
                    Alvo::Computador => json!({ "texto": resto }),
                    // `mobile.digitar` só aceita ASCII e devolve erro; o fluxo já passa ao modelo.
                    Alvo::Celular => json!({ "valor": resto }),
                },
                descricao: format!("digitei \"{resto}\""),
            });
        }
    }
    let n = normalizar(original);
    match alvo {
        Alvo::Computador => TECLAS.iter().find_map(|(frases, tecla, mods, descricao)| {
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
        }),
        Alvo::Celular => {
            if let Some((_, direcao, descricao)) = DESLIZAR
                .iter()
                .find(|(frases, _, _)| frases.contains(&n.as_str()))
            {
                return Some(Comando {
                    ferramenta: "mobile.deslizar",
                    argumentos: json!({ "direcao": direcao }),
                    descricao: (*descricao).to_string(),
                });
            }
            TECLAS_CELULAR
                .iter()
                .find_map(|(frases, tecla, descricao)| {
                    frases.contains(&n.as_str()).then(|| Comando {
                        ferramenta: "mobile.tecla",
                        argumentos: json!({ "tecla": tecla }),
                        descricao: (*descricao).to_string(),
                    })
                })
        }
    }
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

/// Tira o sufixo de alvo da frase normalizada; devolve a frase sem ele e o alvo.
fn tirar_sufixo_alvo(n: &str) -> (&str, Option<Alvo>) {
    for (sufixo, alvo) in SUFIXOS_ALVO {
        if let Some(t) = n.strip_suffix(sufixo) {
            return (t.trim_end(), Some(*alvo));
        }
    }
    (n, None)
}

/// Separa a frase do alvo dito nela. "digitar X no celular" não casa: não dá para saber se o
/// fim faz parte do texto.
fn separar_alvo(texto: &str) -> Option<(String, Option<Alvo>)> {
    let n = normalizar(texto);
    let (frase, alvo) = tirar_sufixo_alvo(&n);
    if alvo.is_none() {
        return Some((texto.to_string(), None));
    }
    if VERBOS_DIGITAR.iter().any(|v| n.starts_with(v)) {
        return None;
    }
    Some((frase.to_string(), alvo))
}

/// Casa a mensagem com um comando cuja ferramenta foi oferecida. Sem alvo dito, o computador
/// vem primeiro.
fn casar_alvo(texto: &str, ferramentas: &[DefinicaoFerramenta]) -> Option<Comando> {
    let (frase, dito) = separar_alvo(texto)?;
    [Alvo::Computador, Alvo::Celular]
        .into_iter()
        .filter(|a| dito.is_none_or(|d| d == *a))
        .filter_map(|a| casar_como(&frase, a))
        .find(|c| oferecida(ferramentas, c.ferramenta))
}

/// O que fazer nesta volta sem chamar o modelo, se der.
fn decidir(
    mensagens: &[Mensagem],
    ferramentas: &[DefinicaoFerramenta],
) -> Option<RespostaConversa> {
    match mensagens.last()? {
        ultima @ Mensagem::Usuario { .. } => {
            let c = casar_alvo(&texto_do_usuario(ultima)?, ferramentas)?;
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
            // Refaça a escolha pela ferramenta da chamada, não por nova adivinhação.
            let alvo = if chamadas[0].nome.starts_with("mobile.") {
                Alvo::Celular
            } else {
                Alvo::Computador
            };
            let (frase, _) = separar_alvo(&texto_do_usuario(pedido)?)?;
            let mut c = casar_como(&frase, alvo)?;
            if alvo == Alvo::Celular {
                c.descricao.push_str(" no celular");
            }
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

    fn local(&self) -> bool {
        self.dentro.local()
    }

    fn aumentar_saida(&self) -> bool {
        self.dentro.aumentar_saida()
    }

    fn trocar_modelo(&self) -> bool {
        self.dentro.trocar_modelo()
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
    fn dez_comandos_do_celular_casam_em_menos_de_10_ms() {
        let frases = [
            (
                "rolar no celular",
                "mobile.deslizar",
                json!({"direcao": "cima"}),
            ),
            (
                "rolar para cima no celular",
                "mobile.deslizar",
                json!({"direcao": "baixo"}),
            ),
            (
                "voltar no celular",
                "mobile.tecla",
                json!({"tecla": "voltar"}),
            ),
            (
                "inicio no celular",
                "mobile.tecla",
                json!({"tecla": "inicio"}),
            ),
            (
                "recentes no celular",
                "mobile.tecla",
                json!({"tecla": "recentes"}),
            ),
            (
                "enter no celular",
                "mobile.tecla",
                json!({"tecla": "enter"}),
            ),
            (
                "painel rapido no celular",
                "mobile.deslizar",
                json!({"direcao": "painel_rapido"}),
            ),
            (
                "deslizar para a esquerda no celular",
                "mobile.deslizar",
                json!({"direcao": "esquerda"}),
            ),
            (
                "deslizar para a direita no celular",
                "mobile.deslizar",
                json!({"direcao": "direita"}),
            ),
            ("digitar oi", "mobile.digitar", json!({"valor": "oi"})),
        ];
        let ferramentas = [
            def("mobile.deslizar"),
            def("mobile.tecla"),
            def("mobile.digitar"),
        ];
        let inicio = Instant::now();
        let casados: Vec<Comando> = frases
            .iter()
            .filter_map(|(f, _, _)| casar_alvo(f, &ferramentas))
            .collect();
        let gasto = inicio.elapsed();
        assert_eq!(casados.len(), 10);
        assert!(gasto.as_millis() < 10, "{gasto:?}");
        for (c, (_, ferramenta, argumentos)) in casados.iter().zip(frases.iter()) {
            assert_eq!(c.ferramenta, *ferramenta);
            assert_eq!(&c.argumentos, argumentos);
        }
    }

    #[test]
    fn frase_maior_do_celular_vai_ao_modelo() {
        let ferramentas = [
            def("mobile.deslizar"),
            def("mobile.tecla"),
            def("mobile.digitar"),
        ];
        assert!(casar_alvo("voltar no celular para a conversa da Ana", &ferramentas).is_none());
        assert!(casar_alvo("apagar no celular", &ferramentas).is_none());
        // Não dá para saber se "no celular" faz parte do texto.
        assert!(casar_alvo("digitar oi no celular", &ferramentas).is_none());
    }

    #[test]
    fn com_as_duas_familias_sem_sufixo_vai_ao_computador_e_com_sufixo_ao_celular() {
        let ferramentas = [
            def("computador.tecla"),
            def("computador.digitar"),
            def("mobile.deslizar"),
            def("mobile.tecla"),
            def("mobile.digitar"),
        ];
        let pc = decidir(&[usuario("rolar")], &ferramentas).unwrap();
        assert_eq!(pc.chamadas[0].nome, "computador.tecla");
        let cel = decidir(&[usuario("rolar no celular")], &ferramentas).unwrap();
        assert_eq!(cel.chamadas[0].nome, "mobile.deslizar");
        assert_eq!(cel.chamadas[0].argumentos, json!({"direcao": "cima"}));
        let so_celular = [
            def("mobile.tecla"),
            def("mobile.deslizar"),
            def("mobile.digitar"),
        ];
        assert!(decidir(&[usuario("próxima aba")], &so_celular).is_none());
        assert!(decidir(&[usuario("digitar oi no celular")], &so_celular).is_none());
    }

    #[test]
    fn resposta_final_do_celular_correta_e_erro_volta_ao_modelo() {
        let ferramentas = [
            def("mobile.deslizar"),
            def("mobile.tecla"),
            def("mobile.digitar"),
        ];
        let mut ms = vec![usuario("voltar no celular")];
        let r = decidir(&ms, &ferramentas).unwrap();
        assert_eq!(r.chamadas[0].nome, "mobile.tecla");
        let chamada = r.chamadas[0].clone();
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
        assert_eq!(fim.texto(), "Voltei no celular.");
        assert_eq!(fim.motivo_parada, MotivoParada::Fim);
        if let Some(Mensagem::ResultadoFerramenta { erro, .. }) = ms.last_mut() {
            *erro = true;
        }
        assert!(decidir(&ms, &ferramentas).is_none());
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
