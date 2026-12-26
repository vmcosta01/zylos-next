//! Preencher e clicar (87.7 e 87.8): o que sai da aba, o que pede o sim e como a
//! proposta do modelo vira passos conferidos.

use crate::pagina::{
    campo_sensivel, cortar_em_fronteira, limpar_texto as sem_invisiveis, normalizar_texto, Campo,
};
use crate::sites::host_da_url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// Controle como o leitor o viu na aba, antes de o núcleo decidir o que sai.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ControleBruto {
    /// Nome da etiqueta HTML, em minúsculas: input, textarea, select, button, a, summary...
    pub etiqueta: String,
    /// `type` do input ou do button.
    pub tipo: String,
    /// Atributo `role`.
    pub papel: String,
    /// Texto que a pessoa vê.
    pub rotulo: String,
    /// `aria-label`, `title` e `value` do botão, quando diferentes do texto visível.
    pub outro_rotulo: String,
    pub nome: String,
    pub id: String,
    pub autocomplete: String,
    /// `legend` do fieldset ou título mais próximo, para distinguir campos iguais.
    pub grupo: String,
    pub valor: String,
    pub opcoes: Vec<String>,
    pub marcado: bool,
    /// `href` do link já absoluto, ou o endereço para onde o formulário envia.
    pub destino: String,
    /// É botão que envia formulário (submit, image, ou button sem type dentro de form).
    pub envia: bool,
    /// Tem `download`.
    pub baixa: bool,
    /// `aria-expanded` existe.
    pub expande: bool,
    pub maximo: Option<usize>,
    /// Desligado ou só leitura.
    pub travado: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoControle {
    Texto,
    Area,
    Lista,
    Caixa,
    Opcao,
    Arquivo,
    Botao,
    Link,
}

/// Controle que pode sair da aba. `selo` o identifica; o valor não entra no selo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Controle {
    pub selo: String,
    pub tipo: TipoControle,
    pub rotulo: String,
    pub nome: String,
    pub grupo: String,
    pub valor: String,
    pub opcoes: Vec<String>,
    pub marcado: bool,
    pub destino: String,
    pub maximo: Option<usize>,
    pub travado: bool,
    /// Por que clicar aqui pede o sim; `None` passa sem sim.
    pub pede_sim: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tela {
    pub url: String,
    pub titulo: String,
    pub impressao: String,
    /// Resumo do texto visível e dos valores: muda quando a página reage.
    pub marca: String,
    pub controles: Vec<Controle>,
    /// O começo do texto à vista, sem número de cartão.
    #[serde(default)]
    pub texto: String,
    /// Controles sensíveis que ficaram de fora.
    pub retirados: usize,
    pub cortada: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arquivo {
    pub nome: String,
    pub tipo: String,
    pub sha256: String,
    pub rota: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "acao", rename_all = "snake_case")]
pub enum Passo {
    Preencher {
        selo: String,
        valor: String,
    },
    Escolher {
        selo: String,
        valor: String,
    },
    Marcar {
        selo: String,
        marcado: bool,
    },
    Anexar {
        selo: String,
        arquivos: Vec<Arquivo>,
    },
    Clicar {
        selo: String,
    },
    /// Leva o arquivo de um link da própria página para uma rota do zylos. Só o zylos propõe.
    Baixar {
        selo: String,
        rota: String,
    },
}

impl Passo {
    pub fn selo(&self) -> &str {
        match self {
            Passo::Preencher { selo, .. } => selo,
            Passo::Escolher { selo, .. } => selo,
            Passo::Marcar { selo, .. } => selo,
            Passo::Anexar { selo, .. } => selo,
            Passo::Clicar { selo } => selo,
            Passo::Baixar { selo, .. } => selo,
        }
    }

    /// O mesmo passo, com outro selo.
    pub fn com_selo(&self, novo: &str) -> Self {
        let mut passo = self.clone();
        let (Passo::Preencher { selo, .. }
        | Passo::Escolher { selo, .. }
        | Passo::Marcar { selo, .. }
        | Passo::Anexar { selo, .. }
        | Passo::Clicar { selo }
        | Passo::Baixar { selo, .. }) = &mut passo;
        *selo = novo.to_string();
        passo
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Desfecho {
    Feito { lido: String },
    NaoFeito { motivo: String },
    Incerto { motivo: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Proposta {
    pub passos: Vec<Passo>,
    pub resumo: Vec<String>,
    /// Só rota do zylos preenche: identificador do sim a gastar antes do clique.
    pub sim: Option<String>,
    pub fim: Option<String>,
}

/// Bytes de texto que acompanham a tela.
const MAX_TEXTO_DA_TELA: usize = 20_000;

const EXTENSOES_BAIXA: &[&str] = &[
    "pdf", "zip", "doc", "docx", "xls", "xlsx", "csv", "rar", "7z", "exe", "msi", "apk", "p7s",
];

const PALAVRAS_RISCO: &[&str] = &[
    "exclu",
    "apag",
    "delet",
    "remov",
    "cancel",
    "envi",
    "send",
    "submit",
    "public",
    "publish",
    "post",
    "pag",
    "pay",
    "compr",
    "buy",
    "checkout",
    "assin",
    "sign",
    "protocol",
    "confirm",
    "aceit",
    "accept",
    "autoriz",
    "authoriz",
    "transf",
    "sair",
    "logout",
    "signout",
    "unsubscribe",
    "descadastr",
    "baix",
    "download",
    "junt",
    "peticion",
    "ciencia",
    "grav",
    "salv",
    "save",
    "update",
    "edit",
    "alter",
    "reset",
    "aprov",
    "approve",
];

fn sha16(dados: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(dados);
    let hex = format!("{:x}", h.finalize());
    hex.chars().take(16).collect()
}

fn palavras(texto: &str) -> Vec<String> {
    normalizar_texto(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Motivo para pedir o sim por causa do texto: palavra de risco ou letra de outro alfabeto,
/// que imita a nossa e esconderia a palavra.
fn risco(texto: &str) -> Option<String> {
    for palavra in palavras(texto) {
        if palavra
            .chars()
            .any(|c| c.is_alphabetic() && !c.is_ascii() && !matches!(c, 'ª' | 'º'))
        {
            return Some("o texto tem letras de outro alfabeto".to_string());
        }
        let de_pagina = matches!(palavra.as_str(), "pagina" | "paginas" | "paginacao");
        if !de_pagina && PALAVRAS_RISCO.iter().any(|r| palavra.starts_with(r)) {
            return Some(format!("o texto fala em \"{palavra}\""));
        }
    }
    None
}

fn decodificar_pct(texto: &str) -> String {
    let bytes = texto.as_bytes();
    let mut saida: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                saida.push(v);
                i += 3;
                continue;
            }
        }
        saida.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}

fn caminho_e_query(destino: &str) -> String {
    let sem_frag = match destino.find('#') {
        Some(pos) => &destino[..pos],
        None => destino,
    };
    let inicio = match sem_frag.find("://") {
        Some(pos) => {
            let resto = &sem_frag[pos + 3..];
            match resto.find('/') {
                Some(p) => pos + 3 + p,
                None => sem_frag.len(),
            }
        }
        None => 0,
    };
    decodificar_pct(&sem_frag[inicio..])
}

fn esquema(destino: &str) -> String {
    match destino.find(':') {
        Some(pos) => destino[..pos].to_ascii_lowercase(),
        None => String::new(),
    }
}

fn tem_extensao_baixa(caminho: &str) -> bool {
    let caminho = caminho.split('?').next().unwrap_or(caminho);
    let ultimo = caminho.rsplit('/').next().unwrap_or("");
    let ext = match ultimo.rsplit_once('.') {
        Some((_, e)) => e.to_ascii_lowercase(),
        None => return false,
    };
    EXTENSOES_BAIXA.contains(&ext.as_str())
}

fn rotulo_completo(bruto: &ControleBruto) -> String {
    let visivel = sem_invisiveis(&bruto.rotulo).trim().to_string();
    let outro = sem_invisiveis(&bruto.outro_rotulo).trim().to_string();
    if outro.is_empty() || outro == visivel {
        visivel
    } else if visivel.is_empty() {
        outro
    } else {
        format!("{visivel} ({outro})")
    }
}

fn tipo_do(bruto: &ControleBruto) -> Option<TipoControle> {
    let etiqueta = bruto.etiqueta.to_ascii_lowercase();
    let papel = bruto.papel.to_ascii_lowercase();
    match etiqueta.as_str() {
        "input" => {
            let tipo = bruto.tipo.to_ascii_lowercase();
            match tipo.as_str() {
                "hidden" => None,
                "checkbox" => Some(TipoControle::Caixa),
                "radio" => Some(TipoControle::Opcao),
                "file" => Some(TipoControle::Arquivo),
                "submit" | "button" | "image" | "reset" => Some(TipoControle::Botao),
                _ => Some(TipoControle::Texto),
            }
        }
        "textarea" => Some(TipoControle::Area),
        "select" => Some(TipoControle::Lista),
        "button" | "summary" => Some(TipoControle::Botao),
        "a" => {
            if papel == "button" {
                Some(TipoControle::Botao)
            } else if bruto.destino.is_empty() {
                None
            } else {
                Some(TipoControle::Link)
            }
        }
        _ => match papel.as_str() {
            "button" | "tab" | "menuitem" | "link" => Some(TipoControle::Botao),
            _ => None,
        },
    }
}

fn pede_sim_para(
    bruto: &ControleBruto,
    tipo: TipoControle,
    rotulo: &str,
    host_pagina: Option<&str>,
) -> Option<String> {
    match tipo {
        TipoControle::Botao => {
            if bruto.envia {
                return Some(match host_da_url(&bruto.destino) {
                    Some(host) => format!("envia o formulário para {host}"),
                    None => "envia o formulário".to_string(),
                });
            }
            if let Some(motivo) = risco(rotulo) {
                return Some(motivo);
            }
            let etiqueta = bruto.etiqueta.to_ascii_lowercase();
            let papel = bruto.papel.to_ascii_lowercase();
            if etiqueta == "summary" || papel == "tab" || bruto.expande {
                return None;
            }
            Some("não sei o que este botão faz".to_string())
        }
        TipoControle::Link => {
            let esquema = esquema(&bruto.destino);
            if esquema != "http" && esquema != "https" {
                return Some("não é um link comum".to_string());
            }
            if bruto.baixa {
                return Some("baixa um arquivo".to_string());
            }
            let Some(host) = host_da_url(&bruto.destino) else {
                return Some("não é um link comum".to_string());
            };
            if Some(host.as_str()) != host_pagina {
                return Some(format!("vai para outro site: {host}"));
            }
            let caminho = caminho_e_query(&bruto.destino);
            if tem_extensao_baixa(&caminho) {
                return Some("baixa um arquivo".to_string());
            }
            risco(rotulo).or_else(|| risco(&caminho))
        }
        _ => None,
    }
}

fn resumo_selo(bruto: &ControleBruto, tipo: TipoControle, rotulo: &str) -> String {
    let mut dados = Vec::new();
    let campos: Vec<String> = vec![
        format!("{:?}", tipo),
        rotulo.to_string(),
        bruto.nome.clone(),
        bruto.id.clone(),
        // O sinal de pronto que a página põe no fim do grupo não faz dele outro campo.
        bruto
            .grupo
            .trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '✓' | '✔' | '\u{fe0f}'))
            .to_string(),
        bruto.destino.clone(),
        bruto.envia.to_string(),
        bruto.baixa.to_string(),
        bruto.opcoes.join("\u{1f}"),
    ];
    for campo in &campos {
        dados.extend_from_slice(campo.len().to_string().as_bytes());
        dados.push(b':');
        dados.extend_from_slice(campo.as_bytes());
        dados.push(b'\n');
    }
    sha16(&dados)
}

/// A tela e, para cada controle dela, a posição em `brutos`.
pub fn montar_tela(
    url: &str,
    titulo: &str,
    texto_visivel: &str,
    brutos: &[ControleBruto],
    cortada: bool,
) -> (Tela, Vec<usize>) {
    let host_pagina = host_da_url(url);
    let mut controles: Vec<Controle> = Vec::new();
    let mut posicoes = Vec::new();
    let mut retirados = 0usize;
    let mut contagem: HashMap<String, usize> = HashMap::new();
    for (posicao, bruto) in brutos.iter().enumerate() {
        let Some(tipo) = tipo_do(bruto) else {
            continue;
        };
        if matches!(
            tipo,
            TipoControle::Texto | TipoControle::Area | TipoControle::Lista | TipoControle::Opcao
        ) {
            let campo = Campo {
                rotulo: format!("{} {}", bruto.rotulo, bruto.outro_rotulo),
                tipo: bruto.tipo.clone(),
                autocomplete: bruto.autocomplete.clone(),
                nome: format!("{} {}", bruto.nome, bruto.id),
                valor: bruto.valor.clone(),
            };
            if campo_sensivel(&campo) {
                retirados += 1;
                continue;
            }
        }
        let rotulo = rotulo_completo(bruto);
        let selo = resumo_selo(bruto, tipo, &rotulo);
        *contagem.entry(selo.clone()).or_insert(0) += 1;
        let pede_sim = pede_sim_para(bruto, tipo, &rotulo, host_pagina.as_deref());
        posicoes.push(posicao);
        controles.push(Controle {
            selo,
            tipo,
            rotulo,
            nome: bruto.nome.clone(),
            grupo: bruto.grupo.clone(),
            valor: bruto.valor.clone(),
            opcoes: bruto.opcoes.clone(),
            marcado: bruto.marcado,
            destino: bruto.destino.clone(),
            maximo: bruto.maximo,
            travado: bruto.travado,
            pede_sim,
        });
    }
    // Posição e total entre os iguais: um irmão a mais muda o selo de todos.
    let mut vistos: HashMap<String, usize> = HashMap::new();
    for controle in &mut controles {
        let total = contagem.get(&controle.selo).copied().unwrap_or(1);
        let vez = vistos.entry(controle.selo.clone()).or_insert(0);
        *vez += 1;
        controle.selo = format!("{}-{}.{total}", controle.selo, *vez);
    }
    let sem_frag = url.split('#').next().unwrap_or(url);
    let mut dados_impressao = Vec::new();
    dados_impressao.extend_from_slice(sem_frag.as_bytes());
    dados_impressao.push(b'\n');
    for controle in &controles {
        dados_impressao.extend_from_slice(controle.selo.as_bytes());
        dados_impressao.push(b'\n');
    }
    let impressao = sha16(&dados_impressao);
    let texto_limpo = sem_invisiveis(texto_visivel);
    let mut dados_marca = Vec::new();
    dados_marca.extend_from_slice(texto_limpo.as_bytes());
    dados_marca.push(b'\n');
    for controle in &controles {
        dados_marca.extend_from_slice(controle.valor.as_bytes());
        dados_marca.push(b'\n');
        dados_marca.extend_from_slice(if controle.marcado { b"1" } else { b"0" });
        dados_marca.push(b'\n');
    }
    let marca = sha16(&dados_marca);
    let tela = Tela {
        url: url.to_string(),
        titulo: titulo.to_string(),
        impressao,
        marca,
        controles,
        texto: cortar_em_fronteira(&texto_limpo, MAX_TEXTO_DA_TELA).0,
        retirados,
        cortada,
    };
    (tela, posicoes)
}

pub fn conferir_passo(tela: &Tela, passo: &Passo) -> Result<(), String> {
    let selo = passo.selo();
    let Some(controle) = tela.controles.iter().find(|c| c.selo == selo) else {
        return Err(format!("selo {selo} não existe"));
    };
    if controle.travado {
        return Err("o controle está travado".to_string());
    }
    match passo {
        Passo::Preencher { valor, .. } => {
            if !matches!(controle.tipo, TipoControle::Texto | TipoControle::Area) {
                return Err("preencher só vale para texto ou área".to_string());
            }
            if let Some(maximo) = controle.maximo {
                if valor.chars().count() > maximo {
                    return Err("o valor passa do máximo".to_string());
                }
            }
        }
        Passo::Escolher { valor, .. } => {
            if controle.tipo != TipoControle::Lista {
                return Err("escolher só vale para lista".to_string());
            }
            let valor = valor.trim();
            if !controle.opcoes.iter().any(|opcao| opcao.trim() == valor) {
                return Err("a opção não está na lista".to_string());
            }
        }
        Passo::Marcar { marcado, .. } => match controle.tipo {
            TipoControle::Caixa => {}
            TipoControle::Opcao => {
                if !*marcado {
                    return Err("opção só pode ser marcada".to_string());
                }
            }
            _ => return Err("marcar só vale para caixa ou opção".to_string()),
        },
        Passo::Anexar { .. } => {
            if controle.tipo != TipoControle::Arquivo {
                return Err("anexar só vale para arquivo".to_string());
            }
        }
        Passo::Baixar { .. } => {
            let aqui = host_da_url(&tela.url);
            if controle.tipo != TipoControle::Link || host_da_url(&controle.destino) != aqui {
                return Err("baixar só vale para link do mesmo endereço".to_string());
            }
        }
        Passo::Clicar { .. } => {
            if !matches!(controle.tipo, TipoControle::Botao | TipoControle::Link) {
                return Err("clicar só vale para botão ou link".to_string());
            }
        }
    }
    Ok(())
}

fn uma_linha(texto: &str) -> String {
    let limpo = sem_invisiveis(texto).replace('"', "'");
    let junto: Vec<&str> = limpo.split_whitespace().collect();
    junto.join(" ").chars().take(200).collect()
}

fn nome_tipo(tipo: TipoControle) -> &'static str {
    match tipo {
        TipoControle::Texto => "texto",
        TipoControle::Area => "área",
        TipoControle::Lista => "lista",
        TipoControle::Caixa => "caixa",
        TipoControle::Opcao => "opção",
        TipoControle::Arquivo => "arquivo",
        TipoControle::Botao => "botão",
        TipoControle::Link => "link",
    }
}

pub fn descrever(tela: &Tela) -> String {
    let mut linhas = Vec::new();
    for (indice, controle) in tela.controles.iter().take(400).enumerate() {
        let numero = indice + 1;
        let rotulo = uma_linha(&controle.rotulo);
        let mut linha = format!("[{numero}] {} \"{rotulo}\"", nome_tipo(controle.tipo));
        if !controle.grupo.is_empty() {
            linha.push_str(&format!(" grupo \"{}\"", uma_linha(&controle.grupo)));
        }
        match controle.tipo {
            TipoControle::Lista => {
                let opcoes: Vec<String> = controle.opcoes.iter().map(|o| uma_linha(o)).collect();
                linha.push_str(&format!(" opções: {}", opcoes.join(" | ")));
            }
            TipoControle::Caixa | TipoControle::Opcao => {
                linha.push_str(if controle.marcado {
                    " marcada"
                } else {
                    " não marcada"
                });
            }
            TipoControle::Link => {
                linha.push_str(&format!(" -> {}", uma_linha(&controle.destino)));
            }
            _ => {
                if !controle.valor.is_empty() {
                    linha.push_str(&format!(" = \"{}\"", uma_linha(&controle.valor)));
                }
            }
        }
        if controle.travado {
            linha.push_str(" (travado)");
        }
        linhas.push(linha);
    }
    linhas.join("\n")
}

#[derive(Deserialize)]
struct PassoBruto {
    acao: String,
    campo: Option<serde_json::Value>,
    valor: Option<serde_json::Value>,
    marcado: Option<bool>,
}

#[derive(Deserialize)]
struct PropostaBruta {
    passos: Option<Vec<PassoBruto>>,
    fim: Option<String>,
}

/// Primeiro objeto JSON do texto que tem `passos` ou `fim`; o modelo costuma pôr frase em volta.
fn primeiro_json(texto: &str) -> Option<serde_json::Value> {
    texto.match_indices('{').find_map(|(inicio, _)| {
        let mut leitor =
            serde_json::Deserializer::from_str(&texto[inicio..]).into_iter::<serde_json::Value>();
        let valor = leitor.next()?.ok()?;
        (valor.get("passos").is_some() || valor.get("fim").is_some()).then_some(valor)
    })
}

/// Valor ausente é erro, e não campo vazio: senão o zylos apagaria o que já está lá.
fn texto_do_valor(valor: Option<&serde_json::Value>) -> Result<String, String> {
    match valor {
        Some(serde_json::Value::String(s)) => Ok(s.clone()),
        Some(serde_json::Value::Number(n)) => Ok(n.to_string()),
        _ => Err("passo sem valor".to_string()),
    }
}

fn numero_do_campo(valor: &serde_json::Value) -> Option<usize> {
    match valor {
        serde_json::Value::Number(n) => n.as_u64().and_then(|v| usize::try_from(v).ok()),
        serde_json::Value::String(s) => s.trim().parse::<usize>().ok(),
        _ => None,
    }
}

pub fn entender(resposta: &str, tela: &Tela) -> Result<Proposta, String> {
    let Some(valor) = primeiro_json(resposta) else {
        return Err("não há JSON na resposta".to_string());
    };
    let bruta: PropostaBruta =
        serde_json::from_value(valor).map_err(|e| format!("JSON inválido: {e}"))?;
    let passos_brutos = bruta.passos.unwrap_or_default();
    if passos_brutos.len() > 40 {
        return Err("mais de 40 passos".to_string());
    }
    let mut passos: Vec<Passo> = Vec::new();
    for passo in &passos_brutos {
        let Some(numero) = passo.campo.as_ref().and_then(numero_do_campo) else {
            return Err("passo sem campo".to_string());
        };
        if numero == 0 || numero > tela.controles.len() {
            return Err(format!("campo {numero} não existe"));
        }
        let selo = tela.controles[numero - 1].selo.clone();
        let passo = match passo.acao.as_str() {
            "preencher" => {
                let valor = texto_do_valor(passo.valor.as_ref())?;
                Passo::Preencher { selo, valor }
            }
            "escolher" => {
                let valor = texto_do_valor(passo.valor.as_ref())?;
                Passo::Escolher { selo, valor }
            }
            "marcar" => Passo::Marcar {
                selo,
                marcado: passo.marcado.unwrap_or(true),
            },
            "anexar" => Passo::Anexar {
                selo,
                arquivos: Vec::new(),
            },
            "clicar" => Passo::Clicar { selo },
            _ => return Err(format!("ação desconhecida: {}", passo.acao)),
        };
        conferir_passo(tela, &passo)?;
        passos.push(passo);
    }
    let tem_clique = passos.iter().any(|p| matches!(p, Passo::Clicar { .. }));
    if tem_clique && passos.len() > 1 {
        return Err("um clique junto de outro passo".to_string());
    }
    if passos.is_empty() && bruta.fim.is_none() {
        return Err("não há passo nem fim".to_string());
    }
    Ok(Proposta {
        passos,
        resumo: Vec::new(),
        sim: None,
        fim: bruta.fim,
    })
}

fn so_letras_numeros(texto: &str) -> String {
    normalizar_texto(&texto.replace("R$", ""))
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Casas depois da última vírgula ou ponto: `1500` virar `15,00` não é só formatação.
fn casas_decimais(texto: &str) -> usize {
    match texto.trim().rsplit_once([',', '.']) {
        Some((_, fim)) if fim.len() <= 2 && fim.chars().all(|c| c.is_ascii_digit()) => fim.len(),
        _ => 0,
    }
}

/// O campo ficou com o que foi pedido? Máscara de telefone, CPF ou dinheiro pode mudar só a
/// pontuação.
pub fn releitura(pedido: &str, lido: &str) -> Result<(), String> {
    let pedido = pedido.replace("\r\n", "\n");
    let lido = lido.replace("\r\n", "\n");
    if pedido == lido {
        return Ok(());
    }
    if lido.trim().is_empty() {
        return Err("o campo ficou vazio".to_string());
    }
    let menos = |t: &str| t.trim_start().starts_with('-');
    if so_letras_numeros(&pedido) == so_letras_numeros(&lido)
        && !so_letras_numeros(&lido).is_empty()
        && casas_decimais(&pedido) == casas_decimais(&lido)
        && menos(&pedido) == menos(&lido)
    {
        return Ok(());
    }
    Err("o campo ficou com outro valor".to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn bruto(etiqueta: &str, tipo: &str, rotulo: &str) -> ControleBruto {
        ControleBruto {
            etiqueta: etiqueta.to_string(),
            tipo: tipo.to_string(),
            rotulo: rotulo.to_string(),
            ..Default::default()
        }
    }

    fn tela_com(brutos: Vec<ControleBruto>) -> Tela {
        montar_tela(
            "https://exemplo.com/form",
            "Título",
            "texto visível",
            &brutos,
            false,
        )
        .0
    }

    fn com(etiqueta: &str, tipo: &str, rotulo: &str, destino: &str) -> ControleBruto {
        ControleBruto {
            destino: destino.to_string(),
            ..bruto(etiqueta, tipo, rotulo)
        }
    }

    fn motivo(controle: ControleBruto) -> Option<String> {
        tela_com(vec![controle])
            .controles
            .into_iter()
            .next()
            .and_then(|c| c.pede_sim)
    }

    #[test]
    fn cada_motivo_de_pedir_o_sim() {
        let casa = "https://exemplo.com";
        let link = |rotulo: &str, destino: &str| com("a", "", rotulo, destino);
        let casos: Vec<(ControleBruto, Option<&str>)> = vec![
            (link("Ajuda", &format!("{casa}/ajuda")), None),
            (link("2", &format!("{casa}/busca?pagina=2")), None),
            (link("1ª página", &format!("{casa}/busca")), None),
            (
                link("Ajuda", "https://outro.com/ajuda"),
                Some("vai para outro site: outro.com"),
            ),
            (
                link("Ajuda", &format!("{casa}/excluir?id=1")),
                Some("o texto fala em \"excluir\""),
            ),
            (
                link("Ajuda", &format!("{casa}/%65xcluir")),
                Some("o texto fala em \"excluir\""),
            ),
            (
                link("Ex\u{200b}cluir", &format!("{casa}/x")),
                Some("o texto fala em \"excluir\""),
            ),
            (
                link("\u{0415}xcluir", &format!("{casa}/x")),
                Some("o texto tem letras de outro alfabeto"),
            ),
            (
                link("Ajuda", "javascript:alert(1)"),
                Some("não é um link comum"),
            ),
            (
                link("Ver", &format!("{casa}/relatorio.PDF")),
                Some("baixa um arquivo"),
            ),
            (
                ControleBruto {
                    baixa: true,
                    ..link("Ver", &format!("{casa}/v"))
                },
                Some("baixa um arquivo"),
            ),
            (
                ControleBruto {
                    outro_rotulo: "Pagar".to_string(),
                    ..link("Voltar", &format!("{casa}/v"))
                },
                Some("o texto fala em \"pagar\""),
            ),
            (
                ControleBruto {
                    envia: true,
                    ..com("input", "submit", "Ver mais", &format!("{casa}/e"))
                },
                Some("envia o formulário para exemplo.com"),
            ),
            (
                ControleBruto {
                    papel: "tab".to_string(),
                    ..bruto("div", "", "Partes")
                },
                None,
            ),
            (
                ControleBruto {
                    papel: "tab".to_string(),
                    ..bruto("div", "", "Assinar")
                },
                Some("o texto fala em \"assinar\""),
            ),
            (bruto("summary", "", "Detalhes"), None),
            (
                ControleBruto {
                    papel: "button".to_string(),
                    ..link("Ajuda", &format!("{casa}/ajuda"))
                },
                Some("não sei o que este botão faz"),
            ),
            (
                ControleBruto {
                    papel: "link".to_string(),
                    ..bruto("span", "", "Ver")
                },
                Some("não sei o que este botão faz"),
            ),
            (
                bruto("button", "", "Fechar"),
                Some("não sei o que este botão faz"),
            ),
            (bruto("input", "text", "Nome"), None),
        ];
        for (controle, esperado) in casos {
            let nome = format!("{} {}", controle.rotulo, controle.destino);
            assert_eq!(motivo(controle).as_deref(), esperado, "{nome}");
        }
    }

    #[test]
    fn selo_ignora_valor_e_muda_com_irmao_ou_destino() {
        let botao = || com("button", "submit", "Enviar", "https://exemplo.com/a");
        let um = tela_com(vec![botao()]);
        let preenchido = tela_com(vec![ControleBruto {
            valor: "x".to_string(),
            ..botao()
        }]);
        assert_eq!(um.impressao, preenchido.impressao);
        assert_ne!(um.marca, preenchido.marca);
        let dois = tela_com(vec![botao(), botao()]);
        assert!(dois
            .controles
            .iter()
            .all(|c| c.selo != um.controles[0].selo));
        assert_ne!(dois.controles[0].selo, dois.controles[1].selo);
        let outro = tela_com(vec![com(
            "button",
            "submit",
            "Enviar",
            "https://exemplo.com/b",
        )]);
        assert_ne!(um.impressao, outro.impressao);
        let no_grupo = |grupo: &str| {
            let grupo = grupo.to_string();
            tela_com(vec![ControleBruto { grupo, ..botao() }]).impressao
        };
        assert_eq!(no_grupo("guia.pdf"), no_grupo("guia.pdf ✓"));
        assert_ne!(no_grupo("guia.pdf"), no_grupo("mandato.pdf"));
    }

    #[test]
    fn montar_tela_sensivel_e_tipos() {
        let mut senha = bruto("input", "password", "Senha");
        senha.nome = "senha".to_string();
        let mut nome = bruto("input", "text", "Nome");
        nome.nome = "nome".to_string();
        let oculto = bruto("input", "hidden", "Oculto");
        let mut caixa = bruto("input", "checkbox", "Aceito");
        caixa.marcado = true;
        let tela = tela_com(vec![senha, nome, oculto, caixa]);
        assert_eq!(tela.retirados, 1);
        assert_eq!(tela.controles.len(), 2);
        assert_eq!(tela.controles[0].tipo, TipoControle::Texto);
        assert_eq!(tela.controles[1].tipo, TipoControle::Caixa);
        assert!(tela.controles[1].marcado);
    }

    #[test]
    fn conferir_passo_tabela() {
        let mut texto = bruto("input", "text", "Nome");
        texto.maximo = Some(3);
        let mut lista = bruto("select", "", "Cor");
        lista.opcoes = vec!["Azul".to_string(), "Verde".to_string()];
        let caixa = bruto("input", "checkbox", "Aceito");
        let mut travado = bruto("input", "text", "Travado");
        travado.travado = true;
        let tela = tela_com(vec![texto, lista, caixa, travado]);
        let selo_texto = tela.controles[0].selo.clone();
        let selo_lista = tela.controles[1].selo.clone();
        let selo_caixa = tela.controles[2].selo.clone();
        let selo_travado = tela.controles[3].selo.clone();
        assert!(conferir_passo(
            &tela,
            &Passo::Preencher {
                selo: selo_texto.clone(),
                valor: "abc".to_string()
            }
        )
        .is_ok());
        assert!(conferir_passo(
            &tela,
            &Passo::Preencher {
                selo: selo_texto.clone(),
                valor: "abcd".to_string()
            }
        )
        .is_err());
        assert!(conferir_passo(
            &tela,
            &Passo::Escolher {
                selo: selo_lista.clone(),
                valor: " Azul ".to_string()
            }
        )
        .is_ok());
        assert!(conferir_passo(
            &tela,
            &Passo::Escolher {
                selo: selo_lista.clone(),
                valor: "Rosa".to_string()
            }
        )
        .is_err());
        assert!(conferir_passo(
            &tela,
            &Passo::Marcar {
                selo: selo_caixa.clone(),
                marcado: true
            }
        )
        .is_ok());
        assert!(conferir_passo(
            &tela,
            &Passo::Preencher {
                selo: selo_travado.clone(),
                valor: "x".to_string()
            }
        )
        .is_err());
        assert!(conferir_passo(
            &tela,
            &Passo::Clicar {
                selo: selo_texto.clone()
            }
        )
        .is_err());
        assert!(conferir_passo(
            &tela,
            &Passo::Preencher {
                selo: "inexistente".to_string(),
                valor: "x".to_string()
            }
        )
        .is_err());
    }

    #[test]
    fn baixar_so_link_do_mesmo_endereco() {
        let tela = tela_com(vec![
            com("a", "", "Recibo", "https://exemplo.com/recibo.pdf"),
            com("a", "", "Recibo", "https://outro.com/recibo.pdf"),
            bruto("button", "", "Recibo"),
        ]);
        let baixa = |i: usize| {
            let (selo, rota) = (tela.controles[i].selo.clone(), String::new());
            conferir_passo(&tela, &Passo::Baixar { selo, rota }).is_ok()
        };
        assert_eq!([baixa(0), baixa(1), baixa(2)], [true, false, false]);
    }

    #[test]
    fn descrever_formato() {
        let mut texto = bruto("input", "text", "Nome");
        texto.valor = "Ana".to_string();
        texto.grupo = "Autor".to_string();
        let mut lista = bruto("select", "", "Cor");
        lista.opcoes = vec!["Azul".to_string(), "Verde".to_string()];
        let mut link = bruto("a", "", "Ajuda");
        link.destino = "https://exemplo.com/ajuda".to_string();
        let tela = tela_com(vec![texto, lista, link]);
        let texto_saida = descrever(&tela);
        assert!(texto_saida.contains("[1] texto \"Nome\" grupo \"Autor\" = \"Ana\""));
        assert!(texto_saida.contains("[2] lista \"Cor\" opções: Azul | Verde"));
        assert!(texto_saida.contains("[3] link \"Ajuda\" -> https://exemplo.com/ajuda"));
    }

    #[test]
    fn entender_basico_e_erros() {
        let texto = bruto("input", "text", "Nome");
        let tela = tela_com(vec![texto]);
        let ok = entender("```json\n{\"passos\":[{\"acao\":\"preencher\",\"campo\":1,\"valor\":\"Ana\",\"extra\":1}],\"fim\":\"pronto\"}\n```", &tela).unwrap();
        assert_eq!(ok.passos.len(), 1);
        assert_eq!(ok.fim.as_deref(), Some("pronto"));
        assert_eq!(ok.sim, None);
        assert!(entender("sem json aqui", &tela).is_err());
        assert!(entender(
            "{\"passos\":[{\"acao\":\"preencher\",\"campo\":9,\"valor\":\"x\"}]}",
            &tela
        )
        .is_err());
        assert!(entender("{\"passos\":[]}", &tela).is_err());
        assert!(entender("{\"passos\":[{\"acao\":\"preencher\",\"campo\":1}]}", &tela).is_err());
        let forjado = "olhe {isto}: {\"passos\":[{\"acao\":\"preencher\",\"campo\":\"1\",\"valor\":5}],\"sim\":\"abc\",\"confirmado\":true}";
        let lida = entender(forjado, &tela).unwrap();
        assert_eq!(lida.sim, None);
        assert!(matches!(&lida.passos[0], Passo::Preencher { valor, .. } if valor == "5"));
        let botoes = tela_com(vec![bruto("button", "", "A"), bruto("button", "", "B")]);
        let dois =
            "{\"passos\":[{\"acao\":\"clicar\",\"campo\":1},{\"acao\":\"clicar\",\"campo\":2}]}";
        assert!(entender(dois, &botoes).is_err());
        assert!(entender("{\"fim\":\"só isso\"}", &tela).is_ok());
    }

    #[test]
    fn releitura_tabela() {
        let vazio = Err("o campo ficou vazio".to_string());
        let outro = Err("o campo ficou com outro valor".to_string());
        for (pedido, lido, esperado) in [
            ("Ana", "Ana", Ok(())),
            ("Ana\r\nMaria", "Ana\nMaria", Ok(())),
            ("Ana Maria", "ANA MARIA", Ok(())),
            ("27999990000", "(27) 99999-0000", Ok(())),
            ("1500.00", "R$ 1.500,00", Ok(())),
            ("1500", "15,00", outro.clone()),
            ("-5", "5", outro.clone()),
            ("abcdef", "abc", outro.clone()),
            ("!", "?", outro),
            ("Ana", "", vazio),
        ] {
            assert_eq!(releitura(pedido, lido), esperado, "{pedido} / {lido}");
        }
    }
}
