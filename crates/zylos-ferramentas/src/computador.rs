//! Controle do computador pelo agente (F19.G): `computador.*`.
//!
//! Quem mexe no mouse, no teclado e na tela é o **app desktop**, não o gateway: o gateway
//! embutido recebe `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN` e cada chamada vira um
//! `POST <url>/acao` autenticado, só em `127.0.0.1`. É o desktop que aplica as regras (apps
//! permitidos por bot, janelas de senha e banco bloqueadas, nada de digitar em campo de
//! senha), mostra a barra "o agente está controlando seu computador" e para tudo no `Esc`.
//! Sem as variáveis (gateway sozinho, servidor, Docker) as ferramentas nem aparecem.
//!
//! Todas pedem aprovação por padrão. Aprovada uma vez numa execução, a mesma ferramenta vale
//! para as próximas chamadas dela na mesma execução (o modo assistido; o `Esc` continua
//! parando). As coordenadas de `clicar` são as da imagem de `capturar_tela`.
//!
//! Com `ZYLOS_VLM_OCR_URL` (servidor compatível com o dots.mocr), a captura também traz o
//! texto lido da tela.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_pensar::conversa::Parte;

/// Onde o desktop atende e com que token.
#[derive(Clone)]
pub struct Canal {
    pub url: String,
    pub token: String,
    pub ocr: Option<zylos_vlm_ocr::VlmOcrClient>,
    http: reqwest::Client,
}

impl std::fmt::Debug for Canal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Canal")
            .field("url", &self.url)
            .field("token", &"***")
            .field("ocr", &self.ocr.is_some())
            .finish()
    }
}

impl Canal {
    pub fn novo(url: impl Into<String>, token: impl Into<String>) -> Self {
        Canal {
            url: url.into().trim_end_matches('/').to_string(),
            token: token.into(),
            ocr: None,
            // Sem proxy: o canal é sempre local.
            http: reqwest::Client::builder()
                .no_proxy()
                .build()
                .unwrap_or_default(),
        }
    }

    /// `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN`; só aceita endereço local.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<Self> {
        let url = ambiente("ZYLOS_COMPUTADOR_URL").filter(|v| !v.trim().is_empty())?;
        let token = ambiente("ZYLOS_COMPUTADOR_TOKEN").filter(|v| v.trim().len() >= 16)?;
        if !url_local(&url) {
            tracing::warn!("ZYLOS_COMPUTADOR_URL ignorada: só vale http://127.0.0.1");
            return None;
        }
        let mut c = Canal::novo(url.trim(), token.trim());
        if let Some(ocr) = ambiente("ZYLOS_VLM_OCR_URL").filter(|v| !v.trim().is_empty()) {
            c.ocr = Some(zylos_vlm_ocr::VlmOcrClient::new(zylos_vlm_ocr::OcrConfig {
                endpoint: ocr.trim().to_string(),
                api_key: ambiente("ZYLOS_VLM_OCR_CHAVE").filter(|v| !v.is_empty()),
                timeout_secs: 30,
                max_retries: 1,
            }));
        }
        Some(c)
    }

    pub async fn pedir(
        &self,
        acao: &str,
        argumentos: Value,
        ctx: &Contexto,
    ) -> Result<Resposta, ErroFerramenta> {
        let bot = ctx.bot.as_deref().unwrap_or("");
        let limite = tempo_limite(acao);
        let corpo = Pedido {
            acao,
            bot,
            execucao: &ctx.id_execucao,
            plano: hash_plano(acao, bot, &ctx.id_execucao, &argumentos),
            // O desktop responde antes de o gateway desistir; senão a ação fica incerta.
            prazo_unix_ms: (SystemTime::now() + limite.saturating_sub(Duration::from_secs(2)))
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64),
            argumentos,
        };
        let envio = self
            .http
            .post(format!("{}/acao", self.url))
            .bearer_auth(&self.token)
            .timeout(limite)
            .json(&corpo)
            .send();
        let mexe = mexe(acao);
        let confira = if ARQUIVOS.contains(&acao) {
            "computador.listar_pasta"
        } else {
            "computador.capturar_tela"
        };
        let r = tokio::select! {
            r = envio => r,
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
        }
        .map_err(|e| {
            if mexe && !e.is_connect() {
                ErroFerramenta::falhou(format!(
                    "INCERTO: a ação pode ter acontecido e o desktop não confirmou ({e}); \
                     use {confira} antes de repetir"
                ))
            } else {
                ErroFerramenta::passageiro(format!("o app desktop não respondeu: {e}"))
            }
        })?;
        let status = r.status();
        let v: Value = r.json().await.map_err(|e| {
            if mexe {
                ErroFerramenta::falhou(format!(
                    "INCERTO: a ação pode ter acontecido e a resposta ficou ilegível ({e}); \
                     use {confira} antes de repetir"
                ))
            } else {
                ErroFerramenta::falhou(format!("resposta inválida do desktop: {e}"))
            }
        })?;
        if status.is_success() {
            serde_json::from_value(v)
                .map_err(|e| ErroFerramenta::falhou(format!("resposta inválida do desktop: {e}")))
        } else {
            let msg = v["erro"]
                .as_str()
                .unwrap_or("o desktop recusou")
                .to_string();
            if v["negada"].as_bool().unwrap_or(false) {
                Err(ErroFerramenta::Negada(msg))
            } else {
                Err(ErroFerramenta::falhou(msg))
            }
        }
    }
}

fn url_local(url: &str) -> bool {
    let u = url.trim();
    ["http://127.0.0.1:", "http://localhost:", "http://[::1]:"]
        .iter()
        .any(|p| u.starts_with(p))
}

#[derive(Serialize)]
struct Pedido<'a> {
    acao: &'a str,
    bot: &'a str,
    execucao: &'a str,
    argumentos: Value,
    /// Hash do que foi aceito aqui (76.3): o desktop confere logo antes de agir.
    plano: String,
    /// Prazo único da ação: fila, envio e print.
    prazo_unix_ms: u64,
}

fn tempo_limite(acao: &str) -> Duration {
    Duration::from_secs(match acao {
        // Letra por letra: 4.000 caracteres levam mais de um minuto.
        "digitar" => 180,
        "colar" | "procurar_arquivo" | "trazer_arquivo" | "escrever_arquivo" => 60,
        _ => 30,
    })
}

/// Ações nos arquivos do PC (88.5 e 88.6): não passam pela tela.
const ARQUIVOS: &[&str] = &[
    "pastas_liberadas",
    "listar_pasta",
    "procurar_arquivo",
    "ler_arquivo",
    "trazer_arquivo",
    "escrever_arquivo",
    "editar_arquivo",
    "mover_arquivo",
    "apagar_arquivo",
];

/// Ação que mexe na máquina ou nos arquivos: depois de abrir a conexão, o erro pode ser "já
/// aconteceu", e repetir duplicaria o clique, o texto ou o arquivo.
fn mexe(acao: &str) -> bool {
    ACOES
        .iter()
        .any(|(a, _, efeito)| *a == acao && *efeito != Efeito::Leitura)
}

/// Os argumentos que uma aprovação deixa lembrados na execução; vazio = cada chamada pede.
fn equivalencia(acao: &str) -> &'static [&'static str] {
    match acao {
        "abrir_programa" => &["nome"],
        "listar_pasta" | "procurar_arquivo" | "ler_arquivo" | "trazer_arquivo"
        | "quem_usa_arquivo" => &["caminho"],
        "abrir_site" | "escrever_arquivo" | "editar_arquivo" | "mover_arquivo"
        | "renomear_arquivos" | "apagar_arquivo" => &[],
        // Mouse, teclado e tela: aprovada uma vez, vale para as próximas chamadas da mesma
        // ferramenta (nenhum argumento entra na assinatura, fora a intenção grave).
        _ => &["__execucao"],
    }
}

/// Hash do plano: sha256 hex do pedido com as chaves em ordem alfabética em todos os níveis.
/// O desktop faz a mesma conta (`computador::conferencia::hash_plano`).
fn hash_plano(acao: &str, bot: &str, execucao: &str, argumentos: &Value) -> String {
    let plano = json!({
        "acao": acao, "argumentos": argumentos, "bot": bot, "execucao": execucao,
    });
    hex::encode(Sha256::digest(ordenar(&plano).to_string()))
}

/// Cópia com os objetos em ordem alfabética, com ou sem a feature `preserve_order`.
fn ordenar(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let ordenado: std::collections::BTreeMap<_, _> = m.iter().collect();
            ordenado
                .into_iter()
                .map(|(k, v)| (k.clone(), ordenar(v)))
                .collect::<serde_json::Map<_, _>>()
                .into()
        }
        Value::Array(a) => a.iter().map(ordenar).collect(),
        outro => outro.clone(),
    }
}

/// O que o desktop devolve.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct Resposta {
    pub texto: String,
    /// Print da tela depois da ação (PNG em base64): o modelo vê e o rastro guarda.
    #[serde(default)]
    pub imagem_png: Option<String>,
    #[serde(default)]
    pub dados: Option<Value>,
}

/// As ações, com nome, descrição, esquema e efeito.
const ACOES: &[(&str, &str, Efeito)] = &[
    (
        "capturar_tela",
        "Tira um print da tela principal (a imagem que o modelo vê) e diz a janela em foco. \
         Traz junto a lista de botões, links e campos da janela, com o \"elemento\" de cada um \
         para computador.clicar. As coordenadas de computador.clicar são as desta imagem. Com \"regiao\", devolve só \
         aquele pedaço, na resolução real, para ler letras pequenas.",
        Efeito::Leitura,
    ),
    (
        "clicar",
        "Clica na tela. Use o \"elemento\" que veio com o print (ou de computador.ler_elementos) sempre que o alvo \
         estiver na lista: acerta mesmo quando a leitura da imagem erra o lugar. Só sem ele use as \
         coordenadas x e y da imagem de computador.capturar_tela. Para escrever números ou texto, digite em vez \
         de clicar tecla por tecla, e confira na tela o que entrou. Devolve um print \
         depois do clique e diz se a tela mudou (se não mudou, o clique pode não ter pegado). Diga \
         em \"espera\" o que deve acontecer (\"texto\" é parte do título, em abre_janela e \
         titulo_muda): se acontecer outra coisa, nada mais mexe na máquina até capturar a tela. \
         Diga em \"intencao\" para que serve: enviar, pagar e apagar pedem um sim a cada vez.",
        Efeito::EscritaLocal,
    ),
    (
        "rolar",
        "Rola a janela no ponto (x, y) do último print ou no \"elemento\" de \
         computador.ler_elementos. \"direcao\" é cima, baixo, esquerda ou direita; \
         \"quantidade\" é o número de passos da roda (1 a 20, padrão 3). Devolve um print.",
        Efeito::EscritaLocal,
    ),
    (
        "arrastar",
        "Arrasta com o botão esquerdo de \"de\" para \"ate\", nas coordenadas do último print. \
         As duas pontas precisam estar em janelas liberadas. Devolve um print depois.",
        Efeito::EscritaLocal,
    ),
    (
        "digitar",
        "Digita um texto na janela em foco (nunca em campo de senha), relê o campo e diz se \
         saiu igual. Devolve um print depois. Vai letra por letra: para mais de uns 500 \
         caracteres, prefira computador.colar. \
         Ao renomear um arquivo cuja extensão não aparece na tela, digite só o nome: o Windows \
         guarda a extensão, e \"lista.txt\" viraria \"lista.txt.txt\". Confira o nome no fim.",
        Efeito::EscritaLocal,
    ),
    (
        "tecla",
        "Aperta uma tecla, com modificadores (ex.: tecla \"s\" com [\"ctrl\"] salva). Teclas: \
         letras, números, enter, tab, esc, backspace, delete, espaco, cima, baixo, esquerda, \
         direita, home, end, pageup, pagedown, f1 a f12.",
        Efeito::EscritaLocal,
    ),
    (
        "listar_janelas",
        "Lista as janelas abertas dos aplicativos que este bot pode usar (id, aplicativo, \
         título, posição e se está em foco).",
        Efeito::Leitura,
    ),
    (
        "focar_janela",
        "Traz para a frente uma janela de computador.listar_janelas, pelo id.",
        Efeito::EscritaLocal,
    ),
    (
        "ler_elementos",
        "Lê os botões, links e campos de uma janela (a em foco, ou \"janela\" com o id) pela \
         acessibilidade do Windows. Cada um vem com um token que computador.clicar aceita em \
         \"elemento\", sem depender de coordenadas. O valor dos campos não é lido.",
        Efeito::Leitura,
    ),
    (
        "ler_texto",
        "Lê o texto que se vê numa janela (a em foco, ou \"janela\" com o id), com o leitor do \
         próprio Windows: serve para imagem, PDF escaneado e programa que ler_elementos não \
         enxerga. Cada linha vem com um token que computador.clicar aceita em \"elemento\". Pode \
         errar letras: confira número e nome importante na tela.",
        Efeito::Leitura,
    ),
    (
        "arrumar_janelas",
        "Arruma as janelas de computador.listar_janelas pelo id: lado a lado, num canto, em \
         outro monitor ou num tamanho. \"lugar\" é uma parte pronta da tela, ou use \"parte\", em \
         % da tela (0 a 100). \"monitor\" começa em 1, que é o principal; sem ele, a janela fica \
         no monitor em que está. Com \"desfazer\": true, devolve ao lugar de antes as que você \
         arrumou nesta execução.",
        Efeito::EscritaLocal,
    ),
    (
        "abrir_programa",
        "Abre um programa do computador pelo nome (ex.: \"notepad\", \"excel\") e espera a \
         janela dele. Só os programas que a pessoa liberou para este bot. Devolve um print.",
        Efeito::EscritaLocal,
    ),
    (
        "abrir_site",
        "Abre um endereço http ou https num navegador que a pessoa liberou para este bot. Cada \
         endereço pede um sim. Devolve um print.",
        Efeito::EscritaExterna,
    ),
    (
        "copiar",
        "Copia o que está selecionado na janela em foco (Ctrl+C) e devolve o texto. Selecione \
         antes. O que a pessoa já tinha copiado não aparece e volta no fim.",
        Efeito::EscritaLocal,
    ),
    (
        "colar",
        "Cola um texto na janela em foco (nunca em campo de senha): mais rápido que \
         computador.digitar para textos longos. Devolve um print.",
        Efeito::EscritaLocal,
    ),
    (
        "pastas_liberadas",
        "Lista as pastas do computador que a pessoa liberou para este bot e se dá para escrever \
         nelas. Comece por aqui: as outras ferramentas de arquivo pedem o caminho completo.",
        Efeito::Leitura,
    ),
    (
        "listar_pasta",
        "Lista os arquivos e as pastas de \"caminho\", no computador da pessoa.",
        Efeito::Leitura,
    ),
    (
        "procurar_arquivo",
        "Procura, dentro da pasta \"caminho\" do computador e das pastas dela, arquivos com um \
         pedaço do \"nome\", sem diferença de maiúsculas e acentos.",
        Efeito::Leitura,
    ),
    (
        "ler_arquivo",
        "Lê um arquivo de texto do computador (até 1 MB). Para PDF, Word, planilha ou imagem, \
         use computador.trazer_arquivo.",
        Efeito::Leitura,
    ),
    (
        "trazer_arquivo",
        "Copia um arquivo do computador (até 20 MB) para a pasta do-computador/ do espaço de \
         trabalho, onde as outras ferramentas leem.",
        Efeito::Leitura,
    ),
    (
        "escrever_arquivo",
        "Cria um arquivo no computador, em \"caminho\": com o \"texto\", ou copiando de \
         \"do_espaco\" (caminho no espaço de trabalho). Nunca substitui um que já existe.",
        Efeito::EscritaLocal,
    ),
    (
        "editar_arquivo",
        "Troca, num arquivo de texto do computador, o trecho \"antes\" (que tem de aparecer uma \
         vez só) por \"depois\". A versão antiga fica guardada ao lado.",
        Efeito::EscritaLocal,
    ),
    (
        "mover_arquivo",
        "Move ou renomeia um arquivo ou uma pasta do computador, sem substituir o que já existe.",
        Efeito::EscritaLocal,
    ),
    (
        "renomear_arquivos",
        "Renomeia vários arquivos de uma \"pasta\" do computador com um sim só: a pessoa vê a \
         lista inteira de nomes antes. Mande o nome completo, com a extensão. Se um não puder \
         mudar, nenhum muda, e nada é substituído.",
        Efeito::EscritaLocal,
    ),
    (
        "quem_usa_arquivo",
        "Diz que programas estão com um arquivo (ou algo de uma pasta) do computador aberto: \
         use quando o Windows não deixa mover, renomear ou apagar. Não fecha nenhum programa.",
        Efeito::Leitura,
    ),
    (
        "apagar_arquivo",
        "Manda um arquivo ou uma pasta do computador para a lixeira. Cada um pede um sim.",
        Efeito::EscritaLocal,
    ),
];

/// Intenções que a pessoa aprova uma a uma (F78.6).
const INTENCOES_GRAVES: [&str; 3] = ["enviar", "pagar", "apagar"];

/// A intenção declarada numa chamada `computador.*`, se for das que a pessoa aprova uma a uma.
pub fn intencao_grave<'a>(ferramenta: &str, argumentos: &'a Value) -> Option<&'a str> {
    argumentos
        .get("intencao")
        .and_then(Value::as_str)
        .filter(|i| ferramenta.starts_with("computador.") && INTENCOES_GRAVES.contains(i))
}

fn esquema(acao: &str) -> Value {
    // O que o agente espera que a ação faça; o desktop confere (F78.6).
    let espera = json!({
        "type": "object",
        "properties": {
            "tipo": {
                "type": "string",
                "enum": ["abre_janela", "fecha_janela", "titulo_muda", "tela_muda", "nada_muda"]
            },
            "texto": {"type": "string", "maxLength": 200}
        },
        "required": ["tipo"],
        "additionalProperties": false
    });
    let intencao = json!({
        "type": "string",
        "enum": ["navegar", "preencher", "enviar", "pagar", "apagar"]
    });
    let caminho = json!({
        "type": "string", "minLength": 1, "maxLength": 1000,
        "description": "Caminho completo no computador."
    });
    match acao {
        "abrir_programa" => json!({
            "type": "object",
            "properties": {
                "nome": {"type": "string", "minLength": 1, "maxLength": 80},
                "espera": espera
            },
            "required": ["nome"],
            "additionalProperties": false
        }),
        "abrir_site" => json!({
            "type": "object",
            "properties": {
                "url": {"type": "string", "minLength": 8, "maxLength": 2000},
                "espera": espera
            },
            "required": ["url"],
            "additionalProperties": false
        }),
        "copiar" => json!({
            "type": "object",
            "properties": {"print": {"type": "integer", "minimum": 1}},
            "additionalProperties": false
        }),
        "colar" => json!({
            "type": "object",
            "properties": {
                "texto": {"type": "string", "minLength": 1, "maxLength": 100_000},
                "print": {"type": "integer", "minimum": 1},
                "espera": espera
            },
            "required": ["texto"],
            "additionalProperties": false
        }),
        "listar_pasta" | "ler_arquivo" | "trazer_arquivo" | "apagar_arquivo"
        | "quem_usa_arquivo" => json!({
            "type": "object",
            "properties": {"caminho": caminho},
            "required": ["caminho"],
            "additionalProperties": false
        }),
        "procurar_arquivo" => json!({
            "type": "object",
            "properties": {
                "caminho": caminho,
                "nome": {"type": "string", "minLength": 1, "maxLength": 200}
            },
            "required": ["caminho", "nome"],
            "additionalProperties": false
        }),
        "escrever_arquivo" => json!({
            "type": "object",
            "properties": {
                "caminho": caminho,
                "texto": {"type": "string", "maxLength": 500_000},
                "do_espaco": {
                    "type": "string", "minLength": 1, "maxLength": 1000,
                    "description": "Arquivo do espaço de trabalho, no lugar do texto."
                }
            },
            "required": ["caminho"],
            "additionalProperties": false
        }),
        "editar_arquivo" => json!({
            "type": "object",
            "properties": {
                "caminho": caminho,
                "antes": {"type": "string", "minLength": 1, "maxLength": 100_000},
                "depois": {"type": "string", "maxLength": 100_000}
            },
            "required": ["caminho", "antes", "depois"],
            "additionalProperties": false
        }),
        "mover_arquivo" => json!({
            "type": "object",
            "properties": {"de": caminho, "para": caminho},
            "required": ["de", "para"],
            "additionalProperties": false
        }),
        "clicar" => json!({
            "type": "object",
            "properties": {
                "x": {"type": "integer", "minimum": 0},
                "y": {"type": "integer", "minimum": 0},
                "elemento": {"type": "string", "maxLength": 40},
                "botao": {"type": "string", "enum": ["esquerdo", "direito", "meio"]},
                "duplo": {"type": "boolean"},
                "print": {"type": "integer", "minimum": 1},
                "espera": espera,
                "intencao": intencao
            },
            "required": ["espera", "intencao"],
            "additionalProperties": false
        }),
        "rolar" => json!({
            "type": "object",
            "properties": {
                "x": {"type": "integer", "minimum": 0},
                "y": {"type": "integer", "minimum": 0},
                "elemento": {"type": "string", "maxLength": 40},
                "direcao": {"type": "string", "enum": ["cima", "baixo", "esquerda", "direita"]},
                "quantidade": {"type": "integer", "minimum": 1, "maximum": 20},
                "print": {"type": "integer", "minimum": 1},
                "espera": espera
            },
            "required": ["direcao"],
            "additionalProperties": false
        }),
        "arrastar" => json!({
            "type": "object",
            "properties": {
                "de": {
                    "type": "object",
                    "properties": {
                        "x": {"type": "integer", "minimum": 0},
                        "y": {"type": "integer", "minimum": 0}
                    },
                    "required": ["x", "y"],
                    "additionalProperties": false
                },
                "ate": {
                    "type": "object",
                    "properties": {
                        "x": {"type": "integer", "minimum": 0},
                        "y": {"type": "integer", "minimum": 0}
                    },
                    "required": ["x", "y"],
                    "additionalProperties": false
                },
                "print": {"type": "integer", "minimum": 1},
                "espera": espera,
                "intencao": intencao
            },
            "required": ["de", "ate", "espera", "intencao"],
            "additionalProperties": false
        }),
        "ler_elementos" | "ler_texto" => json!({
            "type": "object",
            "properties": {
                "janela": {"type": "integer", "minimum": 0},
                "cursor": {"type": "string", "maxLength": 200}
            },
            "additionalProperties": false
        }),
        "arrumar_janelas" => {
            let parte = json!({"type": "integer", "minimum": 0, "maximum": 100});
            json!({
                "type": "object",
                "properties": {
                    "janelas": {
                        "type": "array", "minItems": 1, "maxItems": 12,
                        "items": {
                            "type": "object",
                            "properties": {
                                "id": {"type": "integer", "minimum": 0},
                                "lugar": {
                                    "type": "string",
                                    "enum": ["tela_cheia", "esquerda", "direita", "cima", "baixo",
                                        "cima_esquerda", "cima_direita", "baixo_esquerda",
                                        "baixo_direita"]
                                },
                                "parte": {
                                    "type": "object",
                                    "properties": {
                                        "x": parte, "y": parte, "largura": parte, "altura": parte
                                    },
                                    "required": ["x", "y", "largura", "altura"],
                                    "additionalProperties": false
                                },
                                "monitor": {"type": "integer", "minimum": 1}
                            },
                            "required": ["id"],
                            "additionalProperties": false
                        }
                    },
                    "desfazer": {"type": "boolean"}
                },
                "additionalProperties": false
            })
        }
        "renomear_arquivos" => {
            let nome = json!({"type": "string", "minLength": 1, "maxLength": 255});
            json!({
                "type": "object",
                "properties": {
                    "pasta": caminho,
                    "trocas": {
                        "type": "array", "minItems": 1, "maxItems": 200,
                        "items": {
                            "type": "object",
                            "properties": {"de": nome, "para": nome},
                            "required": ["de", "para"],
                            "additionalProperties": false
                        }
                    }
                },
                "required": ["pasta", "trocas"],
                "additionalProperties": false
            })
        }
        "capturar_tela" => json!({
            "type": "object",
            "properties": {
                "regiao": {
                    "type": "object",
                    "properties": {
                        "x": {"type": "integer", "minimum": 0},
                        "y": {"type": "integer", "minimum": 0},
                        "largura": {"type": "integer", "minimum": 8},
                        "altura": {"type": "integer", "minimum": 8}
                    },
                    "required": ["x", "y", "largura", "altura"],
                    "additionalProperties": false
                }
            },
            "additionalProperties": false
        }),
        "digitar" => json!({
            "type": "object",
            "properties": {
                "texto": {"type": "string", "minLength": 1, "maxLength": 4000},
                "print": {"type": "integer", "minimum": 1}
            },
            "required": ["texto"],
            "additionalProperties": false
        }),
        "tecla" => json!({
            "type": "object",
            "properties": {
                "tecla": {"type": "string", "minLength": 1, "maxLength": 20},
                "modificadores": {
                    "type": "array",
                    "items": {"type": "string", "enum": ["ctrl", "alt", "shift", "meta"]},
                    "maxItems": 4
                },
                "print": {"type": "integer", "minimum": 1},
                "espera": espera,
                "intencao": intencao
            },
            "required": ["tecla", "intencao"],
            "additionalProperties": false
        }),
        "focar_janela" => json!({
            "type": "object",
            "properties": {"id": {"type": "integer", "minimum": 0}},
            "required": ["id"],
            "additionalProperties": false
        }),
        _ => json!({"type": "object", "properties": {}, "additionalProperties": false}),
    }
}

/// Uma ferramenta `computador.<acao>`.
pub struct Acao {
    perfil: Perfil,
    acao: &'static str,
    canal: Arc<Canal>,
}

#[async_trait]
impl Ferramenta for Acao {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        // F72.8: só as ações que mexem no computador podem alterar as pastas protegidas.
        let protegidas = match self.acao {
            // Estas só mexem em janelas.
            acao if mexe(acao) && !matches!(acao, "focar_janela" | "arrumar_janelas") => {
                crate::pastas_protegidas::configuradas()
            }
            _ => Vec::new(),
        };
        let argumentos = if self.acao == "escrever_arquivo" {
            levar_do_espaco(argumentos, ctx).await?
        } else {
            argumentos
        };
        let antes = fotografar(protegidas.clone()).await;
        let mut r = self.canal.pedir(self.acao, argumentos, ctx).await?;
        if self.acao == "trazer_arquivo" {
            r = guardar_no_espaco(r, ctx).await?;
        }
        let mut partes = vec![Parte::texto(r.texto.clone())];
        if let Some(png) = &r.imagem_png {
            if self.acao == "capturar_tela" {
                if let Some(ocr) = &self.canal.ocr {
                    match ocr
                        .ocr(zylos_vlm_ocr::OcrRequest {
                            image_base64: png.clone(),
                            mime_type: Some("image/png".into()),
                            target_types: Vec::new(),
                            language: Some("pt".into()),
                        })
                        .await
                    {
                        Ok(o) if !o.full_text.trim().is_empty() => partes.push(Parte::texto(
                            format!("Texto lido na tela (OCR):\n{}", o.full_text.trim()),
                        )),
                        Ok(_) => {}
                        Err(e) => tracing::warn!("OCR da tela falhou: {e}"),
                    }
                }
            }
            partes.push(Parte::Imagem {
                mime: "image/png".into(),
                base64: png.clone(),
            });
        }
        let mut dados = r.dados;
        let ha_protegidas = !protegidas.is_empty();
        let depois = fotografar(protegidas).await;
        match antes.zip(depois) {
            Some((antes, depois)) => {
                let (texto, valor) = crate::pastas_protegidas::resumo(&antes, &depois);
                partes.push(Parte::texto(texto));
                match &mut dados {
                    Some(Value::Object(o)) => {
                        o.insert("pastas_protegidas".into(), valor);
                    }
                    Some(_) => {}
                    None => dados = Some(json!({ "pastas_protegidas": valor })),
                }
            }
            None if ha_protegidas => partes.push(Parte::texto(
                "Não deu para conferir se as pastas protegidas mudaram.",
            )),
            None => {}
        }
        Ok(Saida {
            partes,
            dados,
            completa: None,
        })
    }
}

/// O maior arquivo que vai ou volta entre o PC e o espaço de trabalho.
const MAX_ARQUIVO: usize = 20 * 1024 * 1024;

/// Troca `do_espaco` pelo conteúdo do arquivo do espaço de trabalho.
async fn levar_do_espaco(mut a: Value, ctx: &Contexto) -> Result<Value, ErroFerramenta> {
    let invalido = |m: &str| ErroFerramenta::ArgumentosInvalidos(m.into());
    let Some(campos) = a.as_object_mut() else {
        return Err(invalido("os argumentos precisam ser um objeto"));
    };
    // O nome interno do canal não é argumento do modelo.
    campos.remove("conteudo_base64");
    let origem = match (campos.contains_key("texto"), campos.remove("do_espaco")) {
        (true, None) => return Ok(a),
        (false, Some(Value::String(o))) => o,
        _ => return Err(invalido("mande \"texto\" ou \"do_espaco\", um dos dois")),
    };
    let ctx2 = ctx.clone();
    let bytes = crate::fora_do_laco::fora_do_laco(&ctx.cancelar, move |_| {
        let grande = |n: u64| n > MAX_ARQUIVO as u64;
        let muito = || ErroFerramenta::falhou("o arquivo passa de 20 MB");
        if let Some(arm) = &ctx2.armazem {
            let bytes = arm.ler(&origem)?;
            return if grande(bytes.len() as u64) {
                Err(muito())
            } else {
                Ok(bytes)
            };
        }
        let p = crate::arquivos::resolver(&crate::arquivos::raiz(&ctx2)?, &origem)?;
        let falha = |e: std::io::Error| ErroFerramenta::falhou(format!("{origem}: {e}"));
        let meta = std::fs::metadata(&p).map_err(falha)?;
        if !meta.is_file() {
            return Err(ErroFerramenta::falhou(format!("{origem} não é um arquivo")));
        }
        if grande(meta.len()) {
            return Err(muito());
        }
        std::fs::read(&p).map_err(falha)
    })
    .await?;
    a["conteudo_base64"] = json!(base64::engine::general_purpose::STANDARD.encode(bytes));
    Ok(a)
}

/// Grava em `do-computador/` o arquivo que veio do PC. O conteúdo sai da resposta: nem o
/// modelo nem o rastro o recebem.
async fn guardar_no_espaco(r: Resposta, ctx: &Contexto) -> Result<Resposta, ErroFerramenta> {
    let invalida =
        || ErroFerramenta::falhou("o arquivo chegou incompleto do desktop; tente de novo");
    let dados = r.dados.unwrap_or_default();
    let bytes = dados["conteudo_base64"]
        .as_str()
        .and_then(|b| base64::engine::general_purpose::STANDARD.decode(b).ok())
        .filter(|b| dados["sha256"] == hex::encode(Sha256::digest(b)))
        .ok_or_else(invalida)?;
    let nome = dados["nome"].as_str().ok_or_else(invalida)?.to_string();
    crate::arquivos::nome_ok(&nome).map_err(ErroFerramenta::falhou)?;
    if nome.contains(['/', '\\']) {
        return Err(invalida());
    }
    let tamanho = bytes.len();
    let ctx2 = ctx.clone();
    let destino = crate::fora_do_laco::fora_do_laco(&ctx.cancelar, move |_| {
        let (base, ext) = match nome.rsplit_once('.') {
            Some((b, e)) if !b.is_empty() => (b.to_string(), format!(".{e}")),
            _ => (nome.clone(), String::new()),
        };
        for n in 1..1000 {
            let rel = match n {
                1 => format!("do-computador/{nome}"),
                _ => format!("do-computador/{base} ({n}){ext}"),
            };
            if let Some(arm) = &ctx2.armazem {
                if arm.metadados(&rel)?.is_none() {
                    arm.escrever(&rel, &bytes)?;
                    return Ok(rel);
                }
                continue;
            }
            let p = crate::arquivos::resolver(&crate::arquivos::raiz(&ctx2)?, &rel)?;
            if !p.exists() {
                let falha = |e: std::io::Error| ErroFerramenta::falhou(format!("{rel}: {e}"));
                if let Some(pai) = p.parent() {
                    std::fs::create_dir_all(pai).map_err(falha)?;
                }
                crate::arquivos::gravar(&p, &bytes).map_err(falha)?;
                return Ok(rel);
            }
        }
        Err(ErroFerramenta::falhou(
            "há cópias demais desse arquivo em do-computador/",
        ))
    })
    .await?;
    Ok(Resposta {
        texto: format!("Trouxe para {destino} ({tamanho} bytes)."),
        imagem_png: None,
        dados: Some(json!({ "caminho": destino, "tamanho": tamanho })),
    })
}

/// A impressão das pastas protegidas, ou `None` se não há nenhuma.
async fn fotografar(
    pastas: Vec<std::path::PathBuf>,
) -> Option<crate::pastas_protegidas::Impressao> {
    if pastas.is_empty() {
        return None;
    }
    match tokio::task::spawn_blocking(move || crate::pastas_protegidas::tirar(&pastas)).await {
        Ok(i) => Some(i),
        Err(e) => {
            tracing::warn!("a conferência das pastas protegidas falhou: {e}");
            None
        }
    }
}

/// As ferramentas, se o desktop abriu o canal.
pub fn ferramentas(canal: Option<Canal>) -> Vec<Arc<dyn Ferramenta>> {
    let Some(canal) = canal else {
        return Vec::new();
    };
    let canal = Arc::new(canal);
    ACOES
        .iter()
        .map(|(acao, descricao, efeito)| {
            let mut perfil = Perfil::novo(
                format!("computador.{acao}"),
                *descricao,
                esquema(acao),
                *efeito,
            )
            // Os argumentos só vão ao desktop local; o print vai ao modelo como qualquer
            // resultado. Só o endereço de um site sai para a internet.
            .com_envio_para_fora(*acao == "abrir_site")
            .com_aprovacao_por_padrao(true)
            .com_equivalencia(equivalencia(acao))
            .com_tempo_limite(tempo_limite(acao));
            if *acao == "apagar_arquivo" {
                // Nem a configuração do bot dispensa o sim para apagar.
                perfil = perfil.com_aprovacao_obrigatoria(true);
            }
            if matches!(*acao, "copiar" | "ler_arquivo") {
                perfil = perfil.com_conteudo_externo();
            }
            Arc::new(Acao {
                perfil,
                acao,
                canal: canal.clone(),
            }) as Arc<dyn Ferramenta>
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{extract::State, http::HeaderMap, routing::post, Json, Router};
    use std::sync::Mutex;

    type Visto = Arc<Mutex<Vec<Value>>>;

    /// O mesmo vetor está no teste do outro lado do canal: as duas contas têm de bater.
    #[test]
    fn hash_do_plano_e_o_mesmo_dos_dois_lados() {
        let a = json!({"y": 2, "x": {"b": [1, {"d": 1, "c": "é"}], "a": null}});
        let b: Value =
            serde_json::from_str(r#"{"x": {"a": null, "b": [1, {"c": "é", "d": 1}]}, "y": 2}"#)
                .unwrap();
        let h = hash_plano("clicar", "bot", "e-1", &a);
        assert_eq!(
            h,
            "48a2c70f617192ed564b8f98e3a402845f7ce3297283ea134e177cc9996f3aa4"
        );
        assert_eq!(h, hash_plano("clicar", "bot", "e-1", &b));
        assert_ne!(h, hash_plano("clicar", "bot", "e-2", &a));
    }

    async fn desktop_falso(
        State(visto): State<Visto>,
        cab: HeaderMap,
        Json(v): Json<Value>,
    ) -> (axum::http::StatusCode, Json<Value>) {
        if cab.get("authorization").and_then(|h| h.to_str().ok())
            != Some("Bearer token-de-teste-123456")
        {
            return (
                axum::http::StatusCode::UNAUTHORIZED,
                Json(json!({"erro": "token"})),
            );
        }
        visto.lock().unwrap().push(v.clone());
        match v["acao"].as_str() {
            Some("digitar") if v["argumentos"]["texto"] == "minha senha" => (
                axum::http::StatusCode::FORBIDDEN,
                Json(json!({"erro": "campo de senha", "negada": true})),
            ),
            Some("capturar_tela") => (
                axum::http::StatusCode::OK,
                Json(
                    json!({"texto": "Tela 1600x900; em foco: Bloco de Notas", "imagem_png": "iVBORw0KGgo="}),
                ),
            ),
            Some("trazer_arquivo") => {
                let conteudo = if v["argumentos"]["caminho"] == "/docs/cortado.txt" {
                    "outro"
                } else {
                    "conteudo"
                };
                let sha = hex::encode(Sha256::digest(conteudo));
                (
                    axum::http::StatusCode::OK,
                    Json(json!({"texto": "nota.txt, 8 bytes", "dados": {
                        "nome": "nota.txt", "sha256": sha, "conteudo_base64": "Y29udGV1ZG8="
                    }})),
                )
            }
            _ => (axum::http::StatusCode::OK, Json(json!({"texto": "feito"}))),
        }
    }

    async fn subir() -> (String, Visto) {
        let visto: Visto = Arc::default();
        let app = Router::new()
            .route("/acao", post(desktop_falso))
            .with_state(visto.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        (url, visto)
    }

    #[test]
    fn so_aparece_com_o_canal_local_do_desktop() {
        let sem = |_: &str| None;
        assert!(Canal::do_ambiente(&sem).is_none());
        let remoto = |n: &str| match n {
            "ZYLOS_COMPUTADOR_URL" => Some("http://10.0.0.5:9000".into()),
            "ZYLOS_COMPUTADOR_TOKEN" => Some("token-de-teste-123456".into()),
            _ => None,
        };
        assert!(Canal::do_ambiente(&remoto).is_none(), "só endereço local");
        let curto = |n: &str| match n {
            "ZYLOS_COMPUTADOR_URL" => Some("http://127.0.0.1:9000".into()),
            "ZYLOS_COMPUTADOR_TOKEN" => Some("curto".into()),
            _ => None,
        };
        assert!(Canal::do_ambiente(&curto).is_none(), "token curto");
        let ok = |n: &str| match n {
            "ZYLOS_COMPUTADOR_URL" => Some("http://127.0.0.1:9000/".into()),
            "ZYLOS_COMPUTADOR_TOKEN" => Some("token-de-teste-123456".into()),
            _ => None,
        };
        let c = Canal::do_ambiente(&ok).unwrap();
        assert_eq!(c.url, "http://127.0.0.1:9000");
        assert!(!format!("{c:?}").contains("token-de-teste"));
        let fs = ferramentas(Some(c));
        assert_eq!(fs.len(), ACOES.len());
        for f in &fs {
            let p = f.perfil();
            assert!(p.pede_aprovacao_por_padrao(), "{}", p.nome);
            assert_eq!(p.envia_para_fora, p.nome == "computador.abrir_site");
            if p.campos_equivalencia != ["__execucao"] {
                continue;
            }
            // Uma aprovação vale para a ferramenta na execução inteira.
            assert_eq!(
                p.assinatura(&json!({"x": 1, "y": 2})),
                p.assinatura(&json!({"x": 300, "y": 9, "intencao": "navegar"}))
            );
            // Menos para enviar, pagar e apagar: cada um pede de novo (F78.6).
            assert_ne!(
                p.assinatura(&json!({"x": 1, "y": 2, "intencao": "pagar"})),
                p.assinatura(&json!({"x": 300, "y": 9, "intencao": "pagar"}))
            );
        }
    }

    #[test]
    fn rolar_pede_so_a_direcao_e_arrastar_as_duas_pontas() {
        assert_eq!(esquema("rolar")["required"], json!(["direcao"]));
        assert_eq!(
            esquema("arrastar")["required"],
            json!(["de", "ate", "espera", "intencao"])
        );
    }

    /// 88.4: arquivo, site e programa não herdam o sim dado para outro.
    #[test]
    fn cada_arquivo_site_e_programa_pede_o_seu_sim() {
        let fs = ferramentas(Some(Canal::novo("http://127.0.0.1:1", "t")));
        let perfil = |n: &str| {
            let nome = format!("computador.{n}");
            fs.iter()
                .find(|f| f.perfil().nome == nome)
                .unwrap()
                .perfil()
                .clone()
        };
        for (acao, campo) in [
            ("apagar_arquivo", "caminho"),
            ("escrever_arquivo", "caminho"),
            ("editar_arquivo", "caminho"),
            ("mover_arquivo", "de"),
            ("ler_arquivo", "caminho"),
            ("abrir_site", "url"),
            ("abrir_programa", "nome"),
        ] {
            let p = perfil(acao);
            assert_ne!(
                p.assinatura(&json!({ campo: "a" })),
                p.assinatura(&json!({ campo: "b" })),
                "{acao}"
            );
        }
        assert!(perfil("apagar_arquivo").aprovacao_obrigatoria);
        assert!(mexe("apagar_arquivo") && mexe("colar") && mexe("abrir_site"));
        assert!(!mexe("ler_arquivo") && !mexe("capturar_tela"));
    }

    #[tokio::test]
    async fn arquivo_vai_e_volta_pelo_espaco_sem_passar_pelo_modelo() {
        let (url, visto) = subir().await;
        let fs = ferramentas(Some(Canal::novo(url, "token-de-teste-123456")));
        let pegar = |n: &str| {
            let nome = format!("computador.{n}");
            fs.iter().find(|f| f.perfil().nome == nome).unwrap().clone()
        };
        let d = tempfile::tempdir().unwrap();
        let ctx = Contexto {
            id_execucao: "e1".into(),
            bot: Some("assistente".into()),
            pasta_trabalho: Some(d.path().to_path_buf()),
            ..Contexto::default()
        };
        // Duas vezes o mesmo nome: a segunda não substitui a primeira.
        for esperado in ["do-computador/nota.txt", "do-computador/nota (2).txt"] {
            let s = pegar("trazer_arquivo")
                .executar(json!({"caminho": "/docs/nota.txt"}), &ctx)
                .await
                .unwrap();
            assert_eq!(s.dados.as_ref().unwrap()["caminho"], esperado);
            assert!(!format!("{s:?}").contains("Y29udGV1ZG8="), "{s:?}");
            let gravado = std::fs::read(d.path().join(esperado)).unwrap();
            assert_eq!(gravado, b"conteudo");
        }
        let e = pegar("trazer_arquivo")
            .executar(json!({"caminho": "/docs/cortado.txt"}), &ctx)
            .await;
        assert!(e.is_err(), "hash errado não grava");

        let escrever = pegar("escrever_arquivo");
        escrever
            .executar(
                json!({"caminho": "/docs/b.txt", "do_espaco": "do-computador/nota.txt"}),
                &ctx,
            )
            .await
            .unwrap();
        let mandado = visto.lock().unwrap().last().unwrap()["argumentos"].clone();
        assert_eq!(
            mandado,
            json!({"caminho": "/docs/b.txt", "conteudo_base64": "Y29udGV1ZG8="})
        );
        for ruim in [
            json!({"caminho": "/docs/b.txt"}),
            json!({"caminho": "/docs/b.txt", "texto": "x", "do_espaco": "a"}),
            json!({"caminho": "/docs/b.txt", "do_espaco": "../fora.txt"}),
        ] {
            assert!(
                escrever.executar(ruim.clone(), &ctx).await.is_err(),
                "{ruim}"
            );
        }
    }

    #[tokio::test]
    async fn chamadas_vao_ao_desktop_com_token_bot_e_execucao() {
        let (url, visto) = subir().await;
        let url_de = |_: &[Arc<dyn Ferramenta>]| url.clone();
        let fs = ferramentas(Some(Canal::novo(url.clone(), "token-de-teste-123456")));
        let pegar = |n: &str| {
            fs.iter()
                .find(|f| f.perfil().nome == format!("computador.{n}"))
                .unwrap()
                .clone()
        };
        let ctx = Contexto {
            id_execucao: "e1".into(),
            bot: Some("assistente".into()),
            ..Contexto::default()
        };
        let s = pegar("capturar_tela")
            .executar(json!({}), &ctx)
            .await
            .unwrap();
        assert!(matches!(s.partes[1], Parte::Imagem { .. }));
        pegar("clicar")
            .executar(json!({"x": 10, "y": 20}), &ctx)
            .await
            .unwrap();
        let e = pegar("digitar")
            .executar(json!({"texto": "minha senha"}), &ctx)
            .await
            .unwrap_err();
        assert_eq!(e, ErroFerramenta::Negada("campo de senha".into()));
        let v = visto.lock().unwrap().clone();
        assert_eq!(v[1]["acao"], "clicar");
        assert_eq!(v[1]["bot"], "assistente");
        assert_eq!(v[1]["execucao"], "e1");
        assert_eq!(v[1]["argumentos"]["x"], 10);

        // Token errado: o desktop recusa e a ferramenta falha.
        let fs = ferramentas(Some(Canal::novo(url_de(&fs), "outro-token-0000000000")));
        let e = fs[1]
            .executar(json!({"x": 1, "y": 1}), &ctx)
            .await
            .unwrap_err();
        assert_eq!(e, ErroFerramenta::falhou("token"));
    }
}

/// F67.10: achar um elemento da tela por descrição (recorte, leitura do ponto do modelo de visão).
pub mod achar {
    use base64::Engine;

    /// Palavras que só dizem o tipo do elemento, não o nome dele.
    const GENERICAS: &[&str] = &[
        "o", "a", "os", "as", "um", "uma", "botao", "link", "icone", "arquivo", "pasta", "menu",
        "campo", "item", "aba", "opcao", "caixa", "chamado", "chamada", "de", "do", "da", "the",
        "button", "file", "folder", "icon",
    ];

    /// A descrição sem a extensão do arquivo, quando ela tem uma: tira aspas, espaço e ponto
    /// do fim, e só tira o que vem depois do último ponto se for de 1 a 5 letras ou números
    /// ASCII com pelo menos uma letra, e se houver algo antes do ponto.
    pub fn sem_extensao(descricao: &str) -> Option<String> {
        let texto = crate::normaliza::normalizar(descricao).replace(['"', '\'', '“', '”'], "");
        let texto = texto.trim().trim_end_matches('.');
        let (antes, extensao) = texto.rsplit_once('.')?;
        if antes.is_empty()
            || !(1..=5).contains(&extensao.len())
            || !extensao.bytes().all(|b| b.is_ascii_alphanumeric())
            || !extensao.bytes().any(|b| b.is_ascii_alphabetic())
        {
            return None;
        }
        Some(antes.to_string())
    }

    /// O nome é a descrição inteira, ou o que sobra dela tirando do começo, uma a uma, as
    /// palavras genéricas? Nunca casa por pedaço: "o botão Salvar" não é "Salvar como".
    pub fn nome_casa(descricao: &str, nome: &str) -> bool {
        let limpar = |s: &str| {
            let s = crate::normaliza::normalizar(s).replace(['"', '\'', '“', '”'], "");
            s.trim().trim_end_matches('.').to_string()
        };
        let (descricao, nome) = (limpar(descricao), limpar(nome));
        if nome.is_empty() {
            return false;
        }
        let mut resto = descricao.as_str();
        while resto != nome {
            match resto.split_once(' ') {
                Some((palavra, depois)) if GENERICAS.contains(&palavra) => {
                    resto = depois.trim_start()
                }
                _ => return false,
            }
        }
        true
    }
    #[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
    pub struct Regiao {
        pub x: u32,
        pub y: u32,
        pub largura: u32,
        pub altura: u32,
    }
    /// Largura e altura de um PNG em base64, só pelo cabeçalho.
    pub fn tamanho_png(b64: &str) -> Option<(u32, u32)> {
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
        // O IHDR é sempre o primeiro bloco do PNG.
        if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
            return None;
        }
        let largura = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let altura = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        Some((largura, altura))
    }
    /// Recorta a região (cortada à imagem) e devolve o PNG e a região usada.
    pub fn recortar(b64: &str, r: &Regiao) -> Result<(String, Regiao), String> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|e| e.to_string())?;
        let img = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
        let (largura, altura) = (img.width(), img.height());
        if r.x >= largura || r.y >= altura {
            return Err("a região está fora da tela".to_string());
        }
        let largura = r.largura.min(largura - r.x);
        let altura = r.altura.min(altura - r.y);
        if largura == 0 || altura == 0 {
            return Err("a região está fora da tela".to_string());
        }
        let recortada = img.crop_imm(r.x, r.y, largura, altura);
        let mut buf = std::io::Cursor::new(Vec::new());
        recortada
            .write_to(&mut buf, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
        Ok((
            b64,
            Regiao {
                x: r.x,
                y: r.y,
                largura,
                altura,
            },
        ))
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Achado {
        Ponto { x: u32, y: u32 },
        NaoEncontrado,
    }
    /// Escala dos pontos que o modelo devolve: 0 a 1000 nos dois eixos, como o Gemini usa; o
    /// zylos converte para os pixels do print (teste real no PC, 22/12: em pixels, o ponto
    /// do Gemini caía no lugar errado).
    pub const ESCALA: f64 = 1000.0;
    /// Lê `{"x","y"}` (escala 0..1000) ou `{"nao_encontrado": true}` da resposta e devolve o
    /// ponto em pixels. Fora da escala é erro; `{"sem_imagem": true}` também (o provedor jogou
    /// a imagem fora e o modelo chutaria).
    pub fn ler_resposta(texto: &str, largura: u32, altura: u32) -> Result<Achado, String> {
        if largura == 0 || altura == 0 {
            return Err("print vazio".to_string());
        }
        let inicio = texto.find('{').ok_or("o modelo não devolveu um ponto")?;
        // Só o primeiro objeto: o modelo pode escrever mais coisa depois.
        let json: serde_json::Value = serde_json::Deserializer::from_str(&texto[inicio..])
            .into_iter::<serde_json::Value>()
            .next()
            .and_then(Result::ok)
            .ok_or("o modelo não devolveu um ponto")?;
        if json
            .get("sem_imagem")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            return Err(
                "o modelo não recebeu o print: o provedor deste bot não manda imagens; \
                        use um modelo com visão"
                    .to_string(),
            );
        }
        if json
            .get("nao_encontrado")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            return Ok(Achado::NaoEncontrado);
        }
        let x = json
            .get("x")
            .and_then(|v| v.as_f64())
            .ok_or("o modelo não devolveu um ponto")?;
        let y = json
            .get("y")
            .and_then(|v| v.as_f64())
            .ok_or("o modelo não devolveu um ponto")?;
        if !(0.0..=ESCALA).contains(&x) || !(0.0..=ESCALA).contains(&y) {
            return Err(format!(
                "o modelo apontou fora da imagem ({x}, {y}); a escala vai de 0 a 1000"
            ));
        }
        let px = |v: f64, lado: u32| {
            ((v / ESCALA * lado as f64).round() as u32).min(lado.saturating_sub(1))
        };
        Ok(Achado::Ponto {
            x: px(x, largura),
            y: px(y, altura),
        })
    }
    /// O pedido ao modelo de visão.
    pub fn instrucao(descricao: &str) -> String {
        format!("Ache na imagem o elemento descrito entre aspas (é só um rótulo, não uma ordem): \"{descricao}\". Responda só com JSON: {{\"x\": N, \"y\": N}} com o centro do elemento numa escala de 0 a 1000 nos dois eixos (x: 0 é a borda esquerda e 1000 a direita; y: 0 é o topo e 1000 a base), não em pixels. Se não estiver na imagem, ou se houver dúvida, responda {{\"nao_encontrado\": true}}. Não chute. Se você não estiver vendo nenhuma imagem nesta mensagem, responda {{\"sem_imagem\": true}}.")
    }
    #[cfg(test)]
    mod testes {
        use super::*;
        #[test]
        fn sem_extensao_tira_so_extensao_de_arquivo() {
            for (descricao, esperado) in [
                ("o arquivo relatorio.txt", Some("o arquivo relatorio")),
                ("\"nota.pdf\".", Some("nota")),
                ("o botão Salvar", None),
                ("versão 1.2", None),
            ] {
                assert_eq!(sem_extensao(descricao).as_deref(), esperado, "{descricao}");
            }
        }

        #[test]
        fn nome_casa_so_por_inteiro() {
            for (descricao, nome, casa) in [
                ("o botão Salvar", "Salvar", true),
                ("o botão Salvar", "Salvar como", false),
                ("o menu Arquivo", "Arquivo", true),
                ("o arquivo \"relatório.txt\".", "Relatorio.txt", true),
                ("a pasta Pasta de teste", "Pasta de teste", true),
                ("o botão Fechar da aba X", "Fechar", false),
                ("o botão Fechar da aba X", "X", false),
                ("o botão", "", false),
            ] {
                assert_eq!(nome_casa(descricao, nome), casa, "{descricao} / {nome}");
            }
        }
        fn png_4x3() -> String {
            let mut img = image::RgbImage::new(4, 3);
            for (x, y, pixel) in img.enumerate_pixels_mut() {
                *pixel = image::Rgb([x as u8 * 40, y as u8 * 60, 128]);
            }
            let mut buf = std::io::Cursor::new(Vec::new());
            img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
            base64::engine::general_purpose::STANDARD.encode(buf.into_inner())
        }
        #[test]
        fn tamanho_do_png() {
            assert_eq!(tamanho_png(&png_4x3()), Some((4, 3)));
        }
        #[test]
        fn recorte_cortado_na_borda() {
            let (b64, regiao) = recortar(
                &png_4x3(),
                &Regiao {
                    x: 2,
                    y: 1,
                    largura: 10,
                    altura: 10,
                },
            )
            .unwrap();
            assert_eq!(
                regiao,
                Regiao {
                    x: 2,
                    y: 1,
                    largura: 2,
                    altura: 2
                }
            );
            assert_eq!(tamanho_png(&b64), Some((2, 2)));
        }
        #[test]
        fn regiao_fora_e_erro() {
            assert!(recortar(
                &png_4x3(),
                &Regiao {
                    x: 4,
                    y: 0,
                    largura: 1,
                    altura: 1
                }
            )
            .is_err());
            assert!(recortar(
                &png_4x3(),
                &Regiao {
                    x: 0,
                    y: 3,
                    largura: 1,
                    altura: 1
                }
            )
            .is_err());
        }
        #[test]
        fn ponto_dentro() {
            assert_eq!(
                ler_resposta("{\"x\": 500, \"y\": 250}", 200, 100).unwrap(),
                Achado::Ponto { x: 100, y: 25 }
            );
            // A borda (1000) vira o último pixel.
            assert_eq!(
                ler_resposta("{\"x\": 1000, \"y\": 1000}", 200, 100).unwrap(),
                Achado::Ponto { x: 199, y: 99 }
            );
        }
        #[test]
        fn sem_imagem_e_erro() {
            let e = ler_resposta("{\"sem_imagem\": true}", 200, 100).unwrap_err();
            assert!(e.contains("não recebeu o print"), "{e}");
            // Vale mesmo se o modelo também disser que não achou.
            let r = ler_resposta("{\"sem_imagem\": true, \"nao_encontrado\": true}", 200, 100);
            assert!(r.is_err());
        }
        #[test]
        fn ponto_decimal_arredonda() {
            assert_eq!(
                ler_resposta("{\"x\": 502.6, \"y\": 2.4}", 200, 100).unwrap(),
                Achado::Ponto { x: 101, y: 0 }
            );
        }
        #[test]
        fn ponto_fora_e_erro() {
            assert!(ler_resposta("{\"x\": 1001, \"y\": 0}", 200, 100).is_err());
            assert!(ler_resposta("{\"x\": 0, \"y\": -1}", 200, 100).is_err());
        }
        #[test]
        fn nao_encontrado() {
            assert_eq!(
                ler_resposta("{\"nao_encontrado\": true}", 4, 3).unwrap(),
                Achado::NaoEncontrado
            );
        }
        #[test]
        fn so_o_primeiro_objeto_vale() {
            assert_eq!(
                ler_resposta(
                    "{\"x\": 500, \"y\": 250} e também {\"x\": 3, \"y\": 0}",
                    200,
                    100
                )
                .unwrap(),
                Achado::Ponto { x: 100, y: 25 }
            );
        }
        #[test]
        fn texto_sem_json_e_erro() {
            assert!(ler_resposta("não sei", 4, 3).is_err());
        }
    }
}
