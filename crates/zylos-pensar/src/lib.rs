//! zylos-pensar — o zylos pensa sozinho.
//!
//! Um bot é uma pasta com `bot.toml` (provedor + modelo) e `ALMA.md`
//! (personalidade). Na hora de pensar, o zylos acha a ficha do provedor, lê a
//! chave no arquivo de chaves do Hermes e fala a língua do provedor.
//! Provedor local (Ollama, LM Studio...) pode vir sem chave.

#![forbid(unsafe_code)]

pub mod bots;
pub mod cache;
pub mod chaves;
pub mod ciclo_local;
pub mod config_inteira;
pub mod conversa;
mod corpo;
pub mod descoberta;
pub mod donos;
pub mod escrita_segura;
pub mod espera;
pub mod falhas;
pub mod hardware;
pub mod limites;
pub mod linguas;
pub mod memoria_prompt;
pub mod permissoes;
pub mod politicas;
pub mod precos;
pub mod prova_vida;
pub mod provedores;
pub mod raciocinio;
mod redirecionamento;
pub mod ritmo;
pub mod rodizio;
pub mod sigilo;
pub mod sse;
pub mod texto;

/// O cliente HTTP que [`perguntar`] recebe, para quem chama sem depender do reqwest direto.
pub use reqwest;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::chaves::ErroChave;
use crate::linguas::ErroProvedor;
use crate::provedores::{Catalogo, Lingua, Provedor};

/// Tempo-limite padrão de uma chamada ao provedor.
pub const TEMPO_LIMITE_PADRAO: Duration = Duration::from_secs(120);
/// Tamanho máximo de uma pergunta.
pub const LIMITE_PERGUNTA: usize = 32 * 1024;

/// O cliente HTTP para falar com provedores: não segue redirecionamento sozinho.
///
/// O `reqwest` padrão seguiria qualquer 3xx e, ao trocar de host, tiraria a chave do pedido
/// (o 307 regional da GhostCLI viraria 401). Aqui o único salto aceito é o da GhostCLI,
/// feito por `redirecionamento::enviar` com a chave e o recibo de saída. Sem recaída para
/// `Client::new()` se o construtor falhar: esse cliente seguiria redirecionamentos.
pub fn cliente_provedor() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
}

/// A pasta de dados do zylos (F18.1): `ZYLOS_DADOS` quando definida (o app desktop e o
/// serviço apontam para a pasta deles), senão `%USERPROFILE%\.zylos` (ou `$HOME/.zylos`;
/// sem nenhum dos dois, `.zylos`). Todos os bancos e pastas do gateway ficam aqui.
pub fn casa_zylos(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    if let Some(d) = ambiente("ZYLOS_DADOS").filter(|s| !s.trim().is_empty()) {
        return PathBuf::from(d);
    }
    ambiente("USERPROFILE")
        .or_else(|| ambiente("HOME"))
        .filter(|s| !s.trim().is_empty())
        .map(|c| PathBuf::from(c).join(".zylos"))
        .unwrap_or_else(|| PathBuf::from(".zylos"))
}

/// Onde ficam as coisas.
#[derive(Debug, Clone)]
pub struct Config {
    /// Pasta com uma subpasta por bot.
    pub pasta_bots: PathBuf,
    /// Arquivo de chaves do Hermes (`.env`).
    pub arquivo_chaves: PathBuf,
    /// `provedores.toml` opcional com fichas extras.
    pub provedores_extra: Option<PathBuf>,
    pub tempo_limite: Duration,
}

impl Config {
    /// A partir de um leitor de ambiente:
    /// - bots: `ZYLOS_BOTS_DIR`, senão `%USERPROFILE%\.zylos\bots`;
    /// - fichas extras: `ZYLOS_PROVEDORES`, senão `%USERPROFILE%\.zylos\provedores.toml`;
    /// - chaves: `<pasta do Hermes>\.env`;
    /// - tempo-limite: `ZYLOS_PENSAR_TEMPO_LIMITE_S` (1..=600), senão 120 s.
    pub fn de(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let casa_zylos = casa_zylos(ambiente);
        let pasta_bots = ambiente("ZYLOS_BOTS_DIR")
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| casa_zylos.join("bots"));
        let provedores_extra = Some(
            ambiente("ZYLOS_PROVEDORES")
                .filter(|s| !s.trim().is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| casa_zylos.join("provedores.toml")),
        );
        let arquivo_chaves = chaves::pasta_hermes(ambiente)
            .unwrap_or_else(|| PathBuf::from("hermes"))
            .join(".env");
        let tempo_limite = ambiente("ZYLOS_PENSAR_TEMPO_LIMITE_S")
            .and_then(|s| s.trim().parse::<u64>().ok())
            .filter(|s| (1..=600).contains(s))
            .map(Duration::from_secs)
            .unwrap_or(TEMPO_LIMITE_PADRAO);
        Self {
            pasta_bots,
            arquivo_chaves,
            provedores_extra,
            tempo_limite,
        }
    }

    /// Do ambiente do processo.
    pub fn do_ambiente() -> Self {
        Self::de(&|n| std::env::var(n).ok())
    }
}

/// Resposta de um bot.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Resposta {
    pub resposta: String,
    pub bot: String,
    pub provedor: String,
    pub modelo: String,
    pub duracao_ms: u64,
    /// Tokens (entrada + saída) que o provedor informou; `None` se não informou.
    pub tokens: Option<u64>,
    /// Entrada e saída separadas, quando o provedor informou as duas (base do custo em dinheiro).
    pub uso: Option<linguas::Uso>,
}

/// Tudo o que pode dar errado. Nenhuma variante carrega o valor de uma chave.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroPensar {
    #[error("nome de bot inválido: use só letras minúsculas, números e -")]
    NomeInvalido,
    #[error("a pergunta está vazia")]
    PerguntaVazia,
    #[error("a pergunta passa do limite de {LIMITE_PERGUNTA} bytes")]
    PerguntaGrande,
    #[error("bot \"{0}\" não existe na pasta dos bots")]
    BotInexistente(String),
    #[error("bot \"{bot}\" mal configurado: {motivo}")]
    BotMalFeito { bot: String, motivo: String },
    #[error("fichas de provedor com problema: {0}")]
    Catalogo(String),
    #[error("o bot usa o provedor \"{provedor}\", que não existe; os que existem: {existentes}")]
    ProvedorDesconhecido {
        provedor: String,
        existentes: String,
    },
    #[error("o provedor \"{provedor}\" não existe; os que existem: {existentes}")]
    ProvedorNaoExiste {
        provedor: String,
        existentes: String,
    },
    #[error("o provedor \"{provedor}\" saiu do zylos, que não usa mais os modelos da NVIDIA; escolha outro provedor e modelo para este bot (bot.toml) ou nas Preferências → Modelo padrão. Os que existem: {existentes}")]
    ProvedorRetirado {
        provedor: String,
        existentes: String,
    },
    #[error("o bot não diz o modelo e o provedor \"{0}\" não tem modelo padrão; ponha modelo = \"...\" no bot.toml")]
    SemModelo(String),
    #[error("o bot usa o modelo padrão, mas nenhum foi escolhido (Preferências → Modelo padrão, ou padrao = \"provedor/modelo\" no provedores.toml)")]
    SemModeloPadrao,
    #[error("{nome} não está no arquivo de chaves do Hermes ({arquivo}). Pode estar no auth.json ou num perfil do Hermes, que esta versão não lê.")]
    ChaveFaltando { nome: String, arquivo: String },
    #[error("a chave {nome} não pode ser usada: {motivo}")]
    ChaveInvalida { nome: String, motivo: String },
    #[error("o provedor recusou (HTTP {status}): {trecho}")]
    ProvedorRecusou { status: u16, trecho: String },
    #[error("o provedor não respondeu em {0} s")]
    TempoEsgotado(u64),
    #[error("falha de rede ao falar com o provedor: {0}")]
    Rede(String),
    #[error("resposta inesperada do provedor: {0}")]
    RespostaEstranha(String),
}

/// Fichas de fábrica + `provedores.toml` (se existir).
fn carregar_catalogo(cfg: &Config) -> Result<Catalogo, ErroPensar> {
    let extra = match &cfg.provedores_extra {
        Some(p) => match texto::ler(p, Some(256 * 1024)) {
            Ok(t) => Some(t),
            Err(texto::ErroTexto::Inexistente) => None,
            Err(e) => return Err(ErroPensar::Catalogo(format!("provedores.toml: {e}"))),
        },
        None => None,
    };
    Catalogo::carregar(extra.as_deref()).map_err(ErroPensar::Catalogo)
}

/// Nomes dos provedores de nuvem com chave achada (no `.env` do Hermes ou no ambiente). Para a
/// saúde detalhada (F18.8): só os nomes, nunca as chaves.
pub fn provedores_com_chave(
    cfg: &Config,
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let Ok(c) = carregar_catalogo(cfg) else {
        return vec![];
    };
    c.nomes()
        .into_iter()
        .filter_map(|n| c.achar(n))
        .filter(|p| {
            p.nome_chave
                .as_deref()
                .is_some_and(|k| chaves::ler_chave(&cfg.arquivo_chaves, k, ambiente).is_ok())
        })
        .map(|p| p.nome.clone())
        .collect()
}

/// Recusa, dizendo o que fazer, um provedor que saiu do zylos.
fn conferir_retirado(catalogo: &Catalogo, nome: &str) -> Result<(), ErroPensar> {
    match catalogo.retirado(nome) {
        Some(p) => Err(ErroPensar::ProvedorRetirado {
            provedor: p.to_string(),
            existentes: catalogo.nomes().join(", "),
        }),
        None => Ok(()),
    }
}

/// A ficha e o modelo de `nome` (com `"padrao"`, os do modelo padrão global): o modelo dado
/// vence o do padrão, que vence o da ficha.
fn resolver<'a>(
    catalogo: &'a Catalogo,
    nome: &str,
    modelo: Option<&str>,
) -> Result<(&'a Provedor, String), ErroPensar> {
    conferir_retirado(catalogo, nome)?;
    let (provedor, modelo) = match catalogo.resolver(nome, modelo) {
        Some(r) => r,
        None if nome == provedores::PADRAO => return Err(ErroPensar::SemModeloPadrao),
        None => {
            return Err(ErroPensar::ProvedorDesconhecido {
                provedor: nome.to_string(),
                existentes: catalogo.nomes().join(", "),
            })
        }
    };
    let modelo = modelo
        .or_else(|| provedor.modelo_padrao.clone())
        // Agente externo sem modelo: vale o padrão do próprio agente.
        .or_else(|| provedor.lingua.e_agente().then(|| "padrao".to_string()))
        .ok_or_else(|| ErroPensar::SemModelo(provedor.nome.clone()))?;
    Ok((provedor, modelo))
}

/// O `provedor/modelo` que o bot usa com este modelo do provedor dele (`None` = o padrão), sem
/// precisar da chave.
pub fn alvo_do_bot(
    cfg: &Config,
    bot: &bots::Bot,
    modelo: Option<&str>,
) -> Result<String, ErroPensar> {
    let catalogo = carregar_catalogo(cfg)?;
    let (provedor, modelo) = resolver(&catalogo, &bot.provedor, modelo)?;
    Ok(format!("{}/{modelo}", provedor.nome))
}

/// Fichas `agente_cli`/`agente_acp` só valem com `ZYLOS_ASSINATURA_COMO_CEREBRO=1` (F27 27.13).
fn conferir_agente_ligado(
    bot: &str,
    provedor: &Provedor,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Result<(), ErroPensar> {
    if !provedor.lingua.e_agente()
        || ambiente(provedores::LIGAR_AGENTE_COMO_CEREBRO).as_deref() == Some("1")
    {
        return Ok(());
    }
    Err(ErroPensar::BotMalFeito {
        bot: bot.to_string(),
        motivo: format!(
            "o provedor \"{}\" usa um agente externo como cérebro (assinatura), que vem \
             desligado: confira se os termos da sua assinatura permitem uso automatizado e \
             ligue com {}=1",
            provedor.nome,
            provedores::LIGAR_AGENTE_COMO_CEREBRO
        ),
    })
}

/// O modelo padrão global (`"provedor/modelo"`), se escolhido.
pub fn modelo_padrao(cfg: &Config) -> Result<Option<String>, ErroPensar> {
    Ok(carregar_catalogo(cfg)?.padrao().map(str::to_string))
}

/// Troca o modelo padrão global no `provedores.toml` (`None` tira). O provedor precisa
/// existir; o arquivo é validado inteiro e trocado de uma vez.
pub fn definir_modelo_padrao(cfg: &Config, alvo: Option<&str>) -> Result<(), ErroPensar> {
    let caminho = caminho_extra(cfg)?;
    let atual = ler_extra(&caminho)?;
    let novo = provedores::com_padrao(atual.as_deref(), alvo).map_err(ErroPensar::Catalogo)?;
    gravar_extra(&caminho, &novo)
}

fn caminho_extra(cfg: &Config) -> Result<std::path::PathBuf, ErroPensar> {
    cfg.provedores_extra
        .clone()
        .ok_or_else(|| ErroPensar::Catalogo("sem caminho para o provedores.toml".into()))
}

fn ler_extra(caminho: &std::path::Path) -> Result<Option<String>, ErroPensar> {
    match texto::ler(caminho, Some(256 * 1024)) {
        Ok(t) => Ok(Some(t)),
        Err(texto::ErroTexto::Inexistente) => Ok(None),
        Err(e) => Err(ErroPensar::Catalogo(format!("provedores.toml: {e}"))),
    }
}

fn gravar_extra(caminho: &std::path::Path, novo: &str) -> Result<(), ErroPensar> {
    if let Some(pai) = caminho.parent() {
        std::fs::create_dir_all(pai)
            .map_err(|e| ErroPensar::Catalogo(format!("pasta do provedores.toml: {e}")))?;
    }
    let tmp = caminho.with_extension("toml.novo");
    std::fs::write(&tmp, novo)
        .and_then(|_| std::fs::rename(&tmp, caminho))
        .map_err(|e| ErroPensar::Catalogo(format!("gravar provedores.toml: {e}")))
}

/// A chave do provedor, pronta para uso (ou o motivo de não poder ser usada). Ficha sem
/// `nome_chave` (servidor local) → [`chaves::Segredo::nenhum`], e o pedido vai sem cabeçalho.
fn chave_do_provedor(
    cfg: &Config,
    provedor: &Provedor,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    cofre: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Result<chaves::Segredo, ErroPensar> {
    let Some(nome_chave) = provedor.nome_chave.as_deref() else {
        return Ok(chaves::Segredo::nenhum());
    };
    let chave = ler_chave_por_nome(cfg, nome_chave, ambiente, cofre)?;
    if provedor.lingua == Lingua::AnthropicMessages && chave.expor().starts_with("sk-ant-oat") {
        return Err(ErroPensar::ChaveInvalida {
            nome: nome_chave.to_string(),
            motivo: "é um token de assinatura do Claude, não uma chave de API; assinatura fica para outra fatia".into(),
        });
    }
    Ok(chave)
}

/// Lê uma chave pelo nome: cofre do tenant, depois arquivo de chaves, depois ambiente.
fn ler_chave_por_nome(
    cfg: &Config,
    nome_chave: &str,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    cofre: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Result<chaves::Segredo, ErroPensar> {
    let do_cofre = cofre(nome_chave)
        .map(|v| chaves::Segredo::de_fora(&v))
        .filter(|s| !s.vazio());
    match do_cofre {
        Some(s) if s.expor().contains("${") => {
            return Err(ErroPensar::ChaveInvalida {
                nome: nome_chave.to_string(),
                motivo: "o valor usa ${...}, e o zylos não expande variáveis".into(),
            })
        }
        Some(s) => Ok(s),
        None => chaves::ler_chave(&cfg.arquivo_chaves, nome_chave, &|n| ambiente(n)),
    }
    .map_err(|e| match e {
        ErroChave::Faltando { nome } => ErroPensar::ChaveFaltando {
            nome,
            arquivo: cfg.arquivo_chaves.display().to_string(),
        },
        ErroChave::ComExpansao { nome } => ErroPensar::ChaveInvalida {
            nome,
            motivo: "o valor usa ${...}, e o zylos não expande variáveis".into(),
        },
        ErroChave::ArquivoIlegivel { motivo } => ErroPensar::ChaveInvalida {
            nome: nome_chave.to_string(),
            motivo: format!("arquivo de chaves ilegível: {motivo}"),
        },
    })
}

/// As reservas `{nome}_2` .. `{nome}_9` do provedor (F56.9), na ordem: só as achadas, sem
/// repetir a principal nem entre si.
fn chaves_reserva(
    cfg: &Config,
    provedor: &Provedor,
    principal: &chaves::Segredo,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    cofre: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Vec<chaves::Segredo> {
    let Some(nome_chave) = provedor.nome_chave.as_deref() else {
        return Vec::new();
    };
    let mut reservas: Vec<chaves::Segredo> = Vec::new();
    for i in 2..=rodizio::MAX_CHAVES {
        let nome = rodizio::nome_extra(nome_chave, i);
        let Ok(chave) = ler_chave_por_nome(cfg, &nome, ambiente, cofre) else {
            continue;
        };
        if !chave.vazio() && chave != *principal && !reservas.contains(&chave) {
            reservas.push(chave);
        }
    }
    reservas
}

/// Um provedor como aparece na lista: a ficha + se a chave está pronta para uso.
/// Nunca traz o valor da chave.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct InfoProvedor {
    pub nome: String,
    pub lingua: Lingua,
    pub endereco: String,
    /// `None` = provedor sem chave (servidor local).
    pub nome_chave: Option<String>,
    pub modelo_padrao: Option<String>,
    pub chave_pronta: bool,
    /// Por que a chave não está pronta (sem o valor), quando não está.
    pub problema_da_chave: Option<String>,
    pub rede_interna: bool,
    /// "tráfego sem criptografia na sua rede", quando o endereço é `http://` fora desta máquina.
    pub aviso: Option<String>,
    pub suporta_ferramentas: provedores::SuporteFerramentas,
    pub suporta_visao: Option<bool>,
    pub suporta_streaming: Option<bool>,
    pub janela_contexto: Option<u32>,
}

/// Todos os provedores, com o estado da chave de cada um. Não chama ninguém na rede.
pub fn listar_provedores(
    cfg: &Config,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Result<Vec<InfoProvedor>, ErroPensar> {
    let catalogo = carregar_catalogo(cfg)?;
    Ok(catalogo
        .nomes()
        .into_iter()
        .filter_map(|n| catalogo.achar(n))
        .map(|p| {
            let estado = chave_do_provedor(cfg, p, ambiente, &|_| None);
            InfoProvedor {
                nome: p.nome.clone(),
                lingua: p.lingua,
                endereco: p.endereco.clone(),
                nome_chave: p.nome_chave.clone(),
                modelo_padrao: p.modelo_padrao.clone(),
                chave_pronta: estado.is_ok(),
                problema_da_chave: estado.err().map(|e| e.to_string()),
                rede_interna: p.rede_interna,
                aviso: p.aviso(),
                suporta_ferramentas: p.suporta_ferramentas,
                suporta_visao: p.suporta_visao,
                suporta_streaming: p.suporta_streaming,
                janela_contexto: p.janela_contexto,
            }
        })
        .collect())
}

/// Guarda a janela de contexto aprendida de `provedor`/`modelo` no `provedores.toml`.
pub fn guardar_janela(
    cfg: &Config,
    provedor: &str,
    modelo: &str,
    limite: u32,
) -> Result<(), ErroPensar> {
    let caminho = caminho_extra(cfg)?;
    let atual = ler_extra(&caminho)?;
    let Some(novo) = provedores::com_janela(atual.as_deref(), provedor, modelo, limite)
        .map_err(ErroPensar::Catalogo)?
    else {
        return Ok(());
    };
    gravar_extra(&caminho, &novo)
}

/// Grava mais uma ficha no `provedores.toml` (o assistente de provedores locais). Valida o
/// arquivo inteiro antes de gravar; grava num temporário e troca, para não deixar o arquivo
/// pela metade.
pub fn adicionar_ficha(cfg: &Config, ficha: &Provedor) -> Result<(), ErroPensar> {
    let caminho = caminho_extra(cfg)?;
    let atual = ler_extra(&caminho)?;
    let novo = provedores::com_ficha_nova(atual.as_deref(), ficha).map_err(ErroPensar::Catalogo)?;
    gravar_extra(&caminho, &novo)
}

/// Modelos que o provedor `nome_provedor` oferece, perguntando a ele.
pub async fn listar_modelos(
    cfg: &Config,
    cliente: &reqwest::Client,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    nome_provedor: &str,
) -> Result<Vec<String>, ErroPensar> {
    let catalogo = carregar_catalogo(cfg)?;
    conferir_retirado(&catalogo, nome_provedor)?;
    let provedor = catalogo
        .achar(nome_provedor)
        .ok_or_else(|| ErroPensar::ProvedorNaoExiste {
            provedor: nome_provedor.to_string(),
            existentes: catalogo.nomes().join(", "),
        })?;
    let chave = chave_do_provedor(cfg, provedor, ambiente, &|_| None)?;
    linguas::listar_modelos(cliente, provedor, &chave, cfg.tempo_limite)
        .await
        .map_err(erro_do_provedor)
}

/// Resultado de [`testar_chave`] (F56.14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TesteChave {
    /// Nenhum provedor usa esta chave: não há o que testar.
    SemProvedor,
    /// O provedor aceitou a chave.
    Aceita { provedor: String },
    /// O provedor recusou a chave (HTTP 401 ou 403): não guarde.
    Recusada {
        provedor: String,
        status: u16,
        trecho: String,
    },
    /// Não deu para conferir (rede, prazo, provedor sem lista de modelos). A chave pode
    /// estar certa; quem chama decide.
    NaoConferida { provedor: String, motivo: String },
}

/// Testa uma chave antes de guardá-la (F56.14): pede a lista de modelos, que não gasta
/// nada, ao primeiro provedor cuja ficha usa `nome_chave`, com `valor` no lugar da chave.
/// A chave nunca aparece no resultado (o trecho da resposta sai sem ela).
pub async fn testar_chave(
    cfg: &Config,
    cliente: &reqwest::Client,
    nome_chave: &str,
    valor: &str,
) -> Result<TesteChave, ErroPensar> {
    let catalogo = carregar_catalogo(cfg)?;
    let Some(provedor) = catalogo
        .nomes()
        .into_iter()
        .filter_map(|n| catalogo.achar(n))
        .find(|p| p.nome_chave.as_deref() == Some(nome_chave))
    else {
        return Ok(TesteChave::SemProvedor);
    };
    let nome = provedor.nome.clone();
    let valor = valor.to_string();
    let so_esta = move |n: &str| (n == nome_chave).then(|| valor.clone());
    let chave = match chave_do_provedor(cfg, provedor, &|_| None, &so_esta) {
        Ok(c) => c,
        Err(ErroPensar::ChaveInvalida { motivo, .. }) => {
            return Ok(TesteChave::Recusada {
                provedor: nome,
                status: 0,
                trecho: motivo,
            })
        }
        Err(e) => return Err(e),
    };
    Ok(
        match linguas::listar_modelos(cliente, provedor, &chave, cfg.tempo_limite).await {
            Ok(_) => TesteChave::Aceita { provedor: nome },
            Err(ErroProvedor::Recusou { status, trecho, .. }) if matches!(status, 401 | 403) => {
                TesteChave::Recusada {
                    provedor: nome,
                    status,
                    trecho,
                }
            }
            Err(e) => TesteChave::NaoConferida {
                provedor: nome,
                motivo: erro_do_provedor(e).to_string(),
            },
        },
    )
}

/// Erro do provedor na forma que o resto do zylos mostra.
pub fn erro_do_provedor(e: ErroProvedor) -> ErroPensar {
    match e {
        ErroProvedor::TempoEsgotado { segundos } => ErroPensar::TempoEsgotado(segundos),
        ErroProvedor::Recusou { status, trecho, .. } => {
            ErroPensar::ProvedorRecusou { status, trecho }
        }
        ErroProvedor::Rede { motivo } => ErroPensar::Rede(motivo),
        ErroProvedor::RespostaEstranha { motivo } => ErroPensar::RespostaEstranha(motivo),
    }
}

/// Faz `pergunta` ao bot `nome_bot`.
pub async fn perguntar(
    cfg: &Config,
    cliente: &reqwest::Client,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    nome_bot: &str,
    pergunta: &str,
) -> Result<Resposta, ErroPensar> {
    if !bots::nome_valido(nome_bot) {
        return Err(ErroPensar::NomeInvalido);
    }
    if pergunta.trim().is_empty() {
        return Err(ErroPensar::PerguntaVazia);
    }
    if pergunta.len() > LIMITE_PERGUNTA {
        return Err(ErroPensar::PerguntaGrande);
    }
    let bot = bots::carregar(&cfg.pasta_bots, nome_bot).map_err(|e| match e {
        bots::ErroBot::NomeInvalido => ErroPensar::NomeInvalido,
        bots::ErroBot::Inexistente => ErroPensar::BotInexistente(nome_bot.to_string()),
        bots::ErroBot::MalFeito(m) => ErroPensar::BotMalFeito {
            bot: nome_bot.to_string(),
            motivo: m,
        },
    })?;

    let catalogo = carregar_catalogo(cfg)?;
    let (provedor, modelo) = resolver(&catalogo, &bot.provedor, bot.modelo.as_deref())?;

    let chave = chave_do_provedor(cfg, provedor, ambiente, &|_| None)?;

    let inicio = Instant::now();
    let (texto, tokens, uso) = linguas::perguntar(
        cliente,
        linguas::Pedido {
            provedor,
            modelo: &modelo,
            alma: &bot.alma,
            pergunta,
            chave: &chave,
            tempo_limite: cfg.tempo_limite,
        },
    )
    .await
    .map_err(erro_do_provedor)?;
    Ok(Resposta {
        resposta: texto,
        bot: bot.nome,
        provedor: provedor.nome.clone(),
        modelo,
        duracao_ms: inicio.elapsed().as_millis() as u64,
        tokens,
        uso,
    })
}

/// Um bot pronto para conversar: ficha do provedor, modelo e chave já resolvidos.
/// O `Debug` não mostra a chave. `chaves_extra` traz as reservas `{nome}_2` .. `{nome}_9`
/// na ordem, só as que foram achadas.
#[derive(Debug, Clone)]
pub struct BotPronto {
    pub bot: bots::Bot,
    pub provedor: Provedor,
    pub modelo: String,
    pub chave: chaves::Segredo,
    pub chaves_extra: Vec<chaves::Segredo>,
    pub tempo_limite: Duration,
}

/// Carrega o bot `nome_bot` e resolve provedor, modelo e chave (base do laço de agente).
pub fn preparar(
    cfg: &Config,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    nome_bot: &str,
) -> Result<BotPronto, ErroPensar> {
    preparar_com_cofre(cfg, ambiente, &|_| None, nome_bot)
}

/// Como [`preparar`], mas a chave do provedor vem primeiro de `cofre` (o cofre do tenant de
/// quem pediu, F16 16.5); sem ela lá, vale a da instalação (arquivo de chaves e ambiente).
pub fn preparar_com_cofre(
    cfg: &Config,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    cofre: &(dyn Fn(&str) -> Option<String> + Sync),
    nome_bot: &str,
) -> Result<BotPronto, ErroPensar> {
    if !bots::nome_valido(nome_bot) {
        return Err(ErroPensar::NomeInvalido);
    }
    let bot = bots::carregar(&cfg.pasta_bots, nome_bot).map_err(|e| match e {
        bots::ErroBot::NomeInvalido => ErroPensar::NomeInvalido,
        bots::ErroBot::Inexistente => ErroPensar::BotInexistente(nome_bot.to_string()),
        bots::ErroBot::MalFeito(m) => ErroPensar::BotMalFeito {
            bot: nome_bot.to_string(),
            motivo: m,
        },
    })?;
    let catalogo = carregar_catalogo(cfg)?;
    let (provedor, modelo) = resolver(&catalogo, &bot.provedor, bot.modelo.as_deref())?;
    let provedor = catalogo.com_janela_aprendida(provedor, &modelo);
    conferir_agente_ligado(&bot.nome, &provedor, ambiente)?;
    sigilo::conferir(&bot, &provedor)?;
    let chave = chave_do_provedor(cfg, &provedor, ambiente, cofre)?;
    let chaves_extra = chaves_reserva(cfg, &provedor, &chave, ambiente, cofre);
    Ok(BotPronto {
        bot,
        provedor,
        modelo,
        chave,
        chaves_extra,
        tempo_limite: cfg.tempo_limite,
    })
}

/// O mesmo bot com outro provedor e modelo (`"provedor"` ou `"provedor/modelo"`), para a
/// reserva e o modelo de resumo de `[modelos]`.
pub fn preparar_alvo(
    cfg: &Config,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    base: &BotPronto,
    alvo: &str,
) -> Result<BotPronto, ErroPensar> {
    preparar_alvo_com_cofre(cfg, ambiente, &|_| None, base, alvo)
}

/// [`preparar_alvo`] com a chave vindo primeiro de `cofre` (ver [`preparar_com_cofre`]).
pub fn preparar_alvo_com_cofre(
    cfg: &Config,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    cofre: &(dyn Fn(&str) -> Option<String> + Sync),
    base: &BotPronto,
    alvo: &str,
) -> Result<BotPronto, ErroPensar> {
    let (nome, modelo) = bots::separar_alvo(alvo).ok_or_else(|| ErroPensar::BotMalFeito {
        bot: base.bot.nome.clone(),
        motivo: format!("alvo de modelo vazio: {alvo:?}"),
    })?;
    let catalogo = carregar_catalogo(cfg)?;
    let (provedor, modelo) = resolver(&catalogo, &nome, modelo.as_deref())?;
    let provedor = catalogo.com_janela_aprendida(provedor, &modelo);
    conferir_agente_ligado(&base.bot.nome, &provedor, ambiente)?;
    sigilo::conferir(&base.bot, &provedor)?;
    let chave = chave_do_provedor(cfg, &provedor, ambiente, cofre)?;
    let chaves_extra = chaves_reserva(cfg, &provedor, &chave, ambiente, cofre);
    Ok(BotPronto {
        bot: base.bot.clone(),
        provedor,
        modelo,
        chave,
        chaves_extra,
        tempo_limite: base.tempo_limite,
    })
}
