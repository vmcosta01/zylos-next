//! Fichas de provedor: nome, língua, endereço, nome da chave (opcional), modelo padrão e
//! capacidades do modelo.
//!
//! As línguas e os nomes seguem o Hermes (`hermes_cli/providers.py`): `openai_chat`
//! é a língua da maioria; `anthropic_messages` é a do Claude. No Hermes, `openai`
//! sozinho é apelido do OpenRouter — por isso a ficha da OpenAI chama `openai-api`.
//!
//! Provedores locais (Ollama, LM Studio, vLLM, llama.cpp, Jan, LocalAI) não pedem chave:
//! a ficha fica sem `nome_chave` e o pedido vai sem `Authorization`. Um servidor em outro
//! computador da rede de casa (`http://192.168.0.10:11434/v1`) só é aceito com
//! `rede_interna = true` explícito, e o nome é conferido de novo na hora da conexão
//! ([`cliente_para`]): um nome "interno" que resolve para fora é recusado.

use std::collections::BTreeMap;

use std::net::{IpAddr, SocketAddr};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A "língua" que o provedor fala.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Lingua {
    /// `POST {endereco}/chat/completions`, chave em `Authorization: Bearer`.
    OpenaiChat,
    /// `POST {endereco}/messages`, chave em `x-api-key`.
    AnthropicMessages,
    /// "Assinatura como cérebro" (F27 27.13): o bot pensa por uma CLI de agente de código já
    /// logada na assinatura da pessoa (`endereco = "claude"` ou `"codex"`), sem chave de API.
    /// Desligado por padrão: só vale com `ZYLOS_ASSINATURA_COMO_CEREBRO=1`.
    AgenteCli,
    /// O bot pensa por um agente ACP (F27 27.26): `endereco` é o nome da ficha em
    /// `~/.zylos/agentes_acp.toml` (`claude`, `codex`, `gemini`...). Também desligado por padrão.
    AgenteAcp,
}

impl Lingua {
    /// Fala com um agente externo em vez de um servidor HTTP.
    pub fn e_agente(self) -> bool {
        matches!(self, Lingua::AgenteCli | Lingua::AgenteAcp)
    }
}

/// Variável que liga os cérebros por agente externo (desligados por padrão: os termos de uso
/// de cada assinatura precisam permitir esse uso automatizado).
pub const LIGAR_AGENTE_COMO_CEREBRO: &str = "ZYLOS_ASSINATURA_COMO_CEREBRO";

/// O nome de agente de uma ficha `agente_cli`/`agente_acp` (letras minúsculas, dígitos, - e _).
pub fn nome_de_agente_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 40
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Se o modelo entende chamada de ferramentas nativa (`tools` no pedido).
///
/// No TOML: `true`, `false` ou `"auto"`. Com `"auto"`, a primeira conversa com ferramentas
/// faz uma sondagem barata (uma ferramenta de eco) e o resultado fica guardado por modelo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SuporteFerramentas {
    Sim,
    Nao,
    #[default]
    Auto,
}

impl Serialize for SuporteFerramentas {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            SuporteFerramentas::Sim => s.serialize_bool(true),
            SuporteFerramentas::Nao => s.serialize_bool(false),
            SuporteFerramentas::Auto => s.serialize_str("auto"),
        }
    }
}

impl<'de> Deserialize<'de> for SuporteFerramentas {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Bruto {
            B(bool),
            S(String),
        }
        match Bruto::deserialize(d)? {
            Bruto::B(true) => Ok(SuporteFerramentas::Sim),
            Bruto::B(false) => Ok(SuporteFerramentas::Nao),
            Bruto::S(s) if s == "auto" => Ok(SuporteFerramentas::Auto),
            Bruto::S(s) => Err(serde::de::Error::custom(format!(
                "suporta_ferramentas = \"{s}\": use true, false ou \"auto\""
            ))),
        }
    }
}

/// Uma ficha de provedor. Guarda só o NOME da chave, nunca o valor.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Provedor {
    pub nome: String,
    pub lingua: Lingua,
    /// Endereço base, já com `/v1` (sem barra no fim).
    pub endereco: String,
    /// Nome da variável no arquivo de chaves do Hermes (ex.: `GROQ_API_KEY`).
    /// `None` = provedor sem chave (servidor local): o pedido vai sem `Authorization`.
    #[serde(default)]
    pub nome_chave: Option<String>,
    /// Modelo usado quando o bot não diz qual. `None` = o bot precisa dizer.
    #[serde(default)]
    pub modelo_padrao: Option<String>,
    /// Aceita `http://` para IP privado ou nome `.local`/`.lan` (outro computador da casa).
    /// O tráfego vai sem criptografia na rede: só com este opt-in explícito.
    #[serde(default)]
    pub rede_interna: bool,
    /// Chamada de ferramentas nativa: `true`, `false` ou `"auto"` (padrão: sondar).
    #[serde(default)]
    pub suporta_ferramentas: SuporteFerramentas,
    /// Aceita imagens? `false` = as imagens viram a palavra `[imagem]`. `None` = não se sabe
    /// (manda como está).
    #[serde(default)]
    pub suporta_visao: Option<bool>,
    /// Aceita `stream: true`? Com `Some(true)` numa ficha OpenAI, a conversa pede a resposta
    /// em stream e remonta os pedaços (evita o corte de ~100 s de proxies como o Cloudflare).
    #[serde(default)]
    pub suporta_streaming: Option<bool>,
    /// Devolve o raciocínio guardado ao provedor. Só com `true`: na medição da F80.8 o bot
    /// acertou menos com ele ligado. Se o modelo recusar, o pedido é refeito sem ele.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub devolve_raciocinio: Option<bool>,
    /// Tamanho da janela de contexto em tokens. Quando dito, o laço compacta antes de passar
    /// dele (em vez do padrão de 100 mil).
    #[serde(default)]
    pub janela_contexto: Option<u32>,
    /// Teto de saída (max_tokens) máximo que o provedor aceita. `None` = sem teto dito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_saida: Option<u32>,
    /// Quanto o modelo varia ao escolher as palavras, de 0 a 2 (304). `None` = o zylos não
    /// manda nada e vale o padrão do servidor. Com nível de raciocínio pedido, não vai.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperatura: Option<f32>,
    /// Quantos pedidos por minuto o provedor aceita (F61.7). Dito, o zylos espera do lado de
    /// cá em vez de levar 429.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pedidos_por_minuto: Option<u32>,
    /// Quantos tokens (entrada + saída pedida) por minuto o provedor aceita (F61.7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_por_minuto: Option<u32>,
    /// Numa ficha OpenAI, manda a chave em `x-api-key` em vez de `Authorization: Bearer`
    /// (a GhostCLI passou a recusar Bearer com 401 em 2026-12-16).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chave_em_x_api_key: bool,
}

impl Provedor {
    /// Os limites por minuto da ficha (F61.7).
    pub fn limites(&self) -> crate::ritmo::Limites {
        crate::ritmo::Limites {
            pedidos_por_minuto: self.pedidos_por_minuto,
            tokens_por_minuto: self.tokens_por_minuto,
        }
    }

    /// Ficha mínima (para as de fábrica e os testes): sem chave, sem modelo padrão,
    /// capacidades a sondar.
    pub fn novo(nome: &str, lingua: Lingua, endereco: &str, nome_chave: Option<&str>) -> Self {
        Provedor {
            nome: nome.into(),
            lingua,
            endereco: endereco.into(),
            nome_chave: nome_chave.map(str::to_string),
            modelo_padrao: None,
            rede_interna: false,
            suporta_ferramentas: SuporteFerramentas::Auto,
            suporta_visao: None,
            suporta_streaming: None,
            devolve_raciocinio: None,
            janela_contexto: None,
            max_saida: None,
            temperatura: None,
            pedidos_por_minuto: None,
            tokens_por_minuto: None,
            chave_em_x_api_key: false,
        }
    }

    fn em_stream(mut self) -> Self {
        self.suporta_streaming = Some(true);
        self
    }

    fn chave_x_api_key(mut self) -> Self {
        self.chave_em_x_api_key = true;
        self
    }

    fn nativo(mut self) -> Self {
        self.suporta_ferramentas = SuporteFerramentas::Sim;
        self
    }

    /// O endereço é `http://` fora desta máquina (tráfego sem criptografia na rede).
    pub fn sem_criptografia_na_rede(&self) -> bool {
        self.endereco.starts_with("http://") && !host_desta_maquina(&self.endereco)
    }

    /// Aviso para mostrar na tela e no CLI, quando há.
    pub fn aviso(&self) -> Option<String> {
        self.sem_criptografia_na_rede().then(|| {
            "tráfego sem criptografia na sua rede: quem estiver nela pode ler as conversas com este provedor".to_string()
        })
    }
}

/// As fichas de fábrica. Sem modelo padrão: nomes de modelo mudam com o tempo e não vamos
/// inventar um; cada bot diz o seu.
///
/// As nuvens com endpoint compatível com OpenAI (conferido em 2026-11 na documentação de cada
/// uma) e os servidores locais nas portas padrão. Os locais vêm sem chave; para um servidor
/// local com chave (`vllm serve --api-key`, LocalAI com `API_KEY`), crie uma ficha com o
/// mesmo nome no `provedores.toml`, que substitui a de fábrica.
pub fn de_fabrica() -> Vec<Provedor> {
    use Lingua::{AnthropicMessages as Anthropic, OpenaiChat as Openai};
    vec![
        Provedor::novo(
            "openai-api",
            Openai,
            "https://api.openai.com/v1",
            Some("OPENAI_API_KEY"),
        )
        .nativo(),
        Provedor {
            max_saida: Some(32_000),
            ..Provedor::novo(
                "anthropic",
                Anthropic,
                "https://api.anthropic.com/v1",
                Some("ANTHROPIC_API_KEY"),
            )
            .nativo()
        },
        // Servidores locais, sem chave.
        Provedor::novo("ollama", Openai, "http://localhost:11434/v1", None),
        Provedor::novo("lmstudio", Openai, "http://localhost:1234/v1", None),
        Provedor::novo("vllm", Openai, "http://localhost:8000/v1", None),
        Provedor::novo("llamacpp", Openai, "http://localhost:8080/v1", None),
        Provedor::novo("jan", Openai, "http://localhost:1337/v1", None),
        Provedor::novo("localai", Openai, "http://localhost:8080/v1", None),
        // Nuvens com endpoint compatível com OpenAI.
        Provedor::novo(
            "groq",
            Openai,
            "https://api.groq.com/openai/v1",
            Some("GROQ_API_KEY"),
        ),
        Provedor::novo(
            "together",
            Openai,
            "https://api.together.xyz/v1",
            Some("TOGETHER_API_KEY"),
        ),
        Provedor::novo(
            "mistral",
            Openai,
            "https://api.mistral.ai/v1",
            Some("MISTRAL_API_KEY"),
        ),
        Provedor::novo(
            "gemini",
            Openai,
            "https://generativelanguage.googleapis.com/v1beta/openai",
            Some("GEMINI_API_KEY"),
        ),
        Provedor::novo(
            "openrouter",
            Openai,
            "https://openrouter.ai/api/v1",
            Some("OPENROUTER_API_KEY"),
        ),
        // GhostCLI: compatível com OpenAI (e com Anthropic em /v1/messages). Conferido em
        // 2026-11-30: Hy4, DeepSeek V4.1 Flash, GLM-5.3 (e Flash) e MiMo-V2.6-Pro chamam
        // ferramentas de forma nativa.
        Provedor {
            // Resposta cortada: com o máximo dito, o laço pede de novo com teto maior (F80.9).
            max_saida: Some(32_000),
            ..Provedor::novo(
                "ghostcli",
                Openai,
                "https://ghostcli.cloud/v1",
                Some("GHOSTCLI_API_KEY"),
            )
            .nativo()
            // Desde 2026-12-16 a GhostCLI devolve 401 para `Authorization: Bearer` e 200 para a
            // mesma chave em `x-api-key` (nas duas rotas).
            .chave_x_api_key()
            // Atrás do Cloudflare: sem stream, resposta que passa de ~100 s volta 502 (medido em
            // 2026-12-09: 2 de 2 sem stream caíram aos 110 s; 2 de 2 com stream chegaram aos 142 s).
            .em_stream()
        },
    ]
}

/// Provedores que já vieram de fábrica e saíram do zylos.
const RETIRADOS: [&str; 1] = ["nvidia"];

/// O endereço é da API de modelos da NVIDIA, que saiu do zylos.
fn endereco_retirado(endereco: &str) -> bool {
    reqwest::Url::parse(endereco)
        .ok()
        .and_then(|u| u.host_str().map(str::to_ascii_lowercase))
        .is_some_and(|h| {
            let h = h.trim_end_matches('.');
            h == "nvidia.com" || h.ends_with(".nvidia.com")
        })
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ArquivoExtra {
    /// Modelo padrão global (`"provedor"` ou `"provedor/modelo"`): o que usam os bots com
    /// `provedor = "padrao"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    padrao: Option<String>,
    #[serde(default)]
    provedor: Vec<Provedor>,
    /// Limites de contexto aprendidos das recusas, por `"provedor/modelo"`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    janelas: BTreeMap<String, u32>,
}

/// Nome reservado: no `bot.toml`, `provedor = "padrao"` usa o modelo padrão global.
pub const PADRAO: &str = "padrao";

/// `extra_toml` com mais uma ficha no fim, validado como um todo. Recusa se o arquivo já tem
/// uma ficha com o mesmo nome (para trocar, edite o arquivo). Devolve o texto novo.
pub fn com_ficha_nova(extra_toml: Option<&str>, ficha: &Provedor) -> Result<String, String> {
    if endereco_retirado(&ficha.endereco) {
        return Err(format!(
            "ficha \"{}\": os modelos da NVIDIA saíram do zylos; use outro provedor",
            ficha.nome
        ));
    }
    let atual = extra_toml.unwrap_or("");
    let existentes: ArquivoExtra =
        toml::from_str(atual).map_err(|e| format!("provedores.toml inválido: {}", e.message()))?;
    if existentes.provedor.iter().any(|p| p.nome == ficha.nome) {
        return Err(format!(
            "o provedores.toml já tem a ficha \"{}\"; edite o arquivo para trocá-la",
            ficha.nome
        ));
    }
    let bloco = toml::to_string(&ArquivoExtra {
        padrao: None,
        provedor: vec![ficha.clone()],
        janelas: BTreeMap::new(),
    })
    .map_err(|e| format!("ficha não vira TOML: {e}"))?;
    let mut novo = atual.trim_end().to_string();
    if !novo.is_empty() {
        novo.push_str("\n\n");
    }
    if ficha.sem_criptografia_na_rede() {
        novo.push_str("# tráfego sem criptografia na sua rede (rede_interna = true)\n");
    }
    novo.push_str(&bloco);
    Catalogo::carregar(Some(&novo))?;
    Ok(novo)
}

/// O conjunto de fichas: as de fábrica + as do `provedores.toml` opcional.
#[derive(Debug, Clone)]
pub struct Catalogo {
    provedores: Vec<Provedor>,
    padrao: Option<String>,
    janelas: BTreeMap<String, u32>,
    /// Nomes que não valem mais: os [`RETIRADOS`] e as fichas do arquivo que apontam para eles.
    retirados: Vec<String>,
}

/// `extra_toml` com o modelo padrão trocado (`None` tira), validado como um todo. Só a
/// linha `padrao` muda: comentários e fichas ficam como estão.
pub fn com_padrao(extra_toml: Option<&str>, alvo: Option<&str>) -> Result<String, String> {
    let atual = extra_toml.unwrap_or("");
    let mut doc: toml_edit::DocumentMut = atual
        .parse()
        .map_err(|e: toml_edit::TomlError| format!("provedores.toml inválido: {}", e.message()))?;
    match alvo.map(str::trim).filter(|a| !a.is_empty()) {
        Some(a) => {
            // O toml_edit escreve as chaves soltas antes das tabelas `[[provedor]]`.
            doc.insert("padrao", toml_edit::value(a));
        }
        None => {
            doc.remove("padrao");
        }
    }
    let novo = doc.to_string();
    let cat = Catalogo::carregar(Some(&novo))?;
    if let Some(a) = alvo.map(str::trim).filter(|a| !a.is_empty()) {
        if let Some(p) = cat.retirado(PADRAO) {
            return Err(format!(
                "modelo padrão \"{a}\": o provedor \"{p}\" saiu do zylos; escolha outro"
            ));
        }
        cat.resolver(PADRAO, None)
            .ok_or_else(|| format!("modelo padrão \"{a}\": o provedor não existe"))?;
    }
    Ok(novo)
}

/// `extra_toml` com a janela aprendida de `provedor`/`modelo` guardada. `None` se já guarda
/// um valor menor ou igual (não sobe). Preserva comentários e o resto do arquivo.
pub fn com_janela(
    extra_toml: Option<&str>,
    provedor: &str,
    modelo: &str,
    limite: u32,
) -> Result<Option<String>, String> {
    if limite == 0 {
        return Err("janela precisa ser maior que zero".into());
    }
    let atual = extra_toml.unwrap_or("");
    let mut doc: toml_edit::DocumentMut = atual
        .parse()
        .map_err(|e: toml_edit::TomlError| format!("provedores.toml inválido: {}", e.message()))?;
    let chave = format!("{provedor}/{modelo}");
    let tabela = doc
        .entry("janelas")
        .or_insert(toml_edit::table())
        .as_table_mut()
        .ok_or("provedores.toml: [janelas] não é uma tabela")?;
    if let Some(ja) = tabela.get(&chave).and_then(|v| v.as_integer()) {
        if ja <= limite as i64 {
            return Ok(None);
        }
    }
    tabela.insert(&chave, toml_edit::value(limite as i64));
    let novo = doc.to_string();
    Catalogo::carregar(Some(&novo))?;
    Ok(Some(novo))
}

pub fn nome_simples(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn nome_de_chave(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// IP da rede interna: privado (10/8, 172.16/12, 192.168/16), CGNAT/Tailscale (100.64/10),
/// IPv6 local (`fe80::/10`, `fc00::/7`) ou esta máquina. Fica DE FORA o link-local IPv4
/// 169.254/16, onde moram os metadados das nuvens.
pub fn ip_interno(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            v.is_loopback() || v.is_private() || (o[0] == 100 && (64..128).contains(&o[1]))
        }
        IpAddr::V6(v) => {
            if let Some(v4) = v.to_ipv4_mapped() {
                return ip_interno(IpAddr::V4(v4));
            }
            let s = v.segments()[0];
            v.is_loopback() || (s & 0xffc0) == 0xfe80 || (s & 0xfe00) == 0xfc00
        }
    }
}

/// Nome que só faz sentido dentro de casa: `.local` (mDNS), `.lan`, `.home.arpa`,
/// `.internal` ou um nome sem ponto (`desktop-sala`).
fn nome_interno(host: &str) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    !h.is_empty()
        && (!h.contains('.')
            || [".local", ".lan", ".home.arpa", ".internal"]
                .iter()
                .any(|s| h.ends_with(s)))
}

fn host_desta_maquina(endereco: &str) -> bool {
    reqwest::Url::parse(endereco)
        .ok()
        .and_then(|u| {
            u.host().map(|h| match h {
                url::Host::Domain(d) => d.eq_ignore_ascii_case("localhost"),
                url::Host::Ipv4(v) => v.is_loopback(),
                url::Host::Ipv6(v) => v.is_loopback(),
            })
        })
        .unwrap_or_default()
}

/// Só `https://`; `http://` para esta máquina; e `http://` para a rede interna (IP privado ou
/// nome interno) quando a ficha diz `rede_interna = true`.
fn conferir_endereco(s: &str, rede_interna: bool) -> Result<(), String> {
    if let Some(resto) = s.strip_prefix("https://") {
        if resto.is_empty() {
            return Err("endereço https:// sem host".into());
        }
        let url = reqwest::Url::parse(s).map_err(|e| format!("endereço inválido: {e}"))?;
        if !url.username().is_empty() || url.password().is_some() {
            return Err("o endereço não pode levar usuário ou senha; use nome_chave".into());
        }
        if host_interno(&url) && !rede_interna && !host_desta_maquina(s) {
            return Err("https:// para outro computador da rede só com rede_interna = true na ficha (o nome é resolvido e conferido)".into());
        }
        return Ok(());
    }
    if !s.starts_with("http://") {
        return Err("endereço precisa começar com https:// (ou http:// para esta máquina ou para a rede interna)".into());
    }
    let url = reqwest::Url::parse(s).map_err(|e| format!("endereço inválido: {e}"))?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err("o endereço não pode levar usuário ou senha; use nome_chave".into());
    }
    let interno = match url.host() {
        None => return Err("endereço sem host".into()),
        Some(url::Host::Domain(d)) if d.eq_ignore_ascii_case("localhost") => return Ok(()),
        Some(url::Host::Ipv4(v)) if v.is_loopback() => return Ok(()),
        Some(url::Host::Ipv6(v)) if v.is_loopback() => return Ok(()),
        Some(url::Host::Ipv4(v)) => ip_interno(IpAddr::V4(v)),
        Some(url::Host::Ipv6(v)) => ip_interno(IpAddr::V6(v)),
        Some(url::Host::Domain(d)) => nome_interno(d),
    };
    match (interno, rede_interna) {
        (true, true) => Ok(()),
        (true, false) => Err("http:// para outro computador da rede só com rede_interna = true na ficha (o tráfego vai sem criptografia)".into()),
        (false, _) => Err("http:// só vale para esta máquina ou para a rede interna (IP privado, 100.64/10 do Tailscale, nome .local/.lan); fora dela use https://".into()),
    }
}

impl Catalogo {
    /// Fichas de fábrica + `extra_toml` (conteúdo de um `provedores.toml`, com tabelas
    /// `[[provedor]]`). Uma ficha do arquivo com o nome de uma de fábrica SUBSTITUI a de
    /// fábrica (ex.: um `ollama` em outro computador). Nome repetido dentro do arquivo,
    /// nome/endereço/chave inválidos → erro. Ficha que aponta para um provedor retirado não é
    /// carregada nem dá erro: só quem a usa recebe o aviso (ver [`Catalogo::retirado`]).
    pub fn carregar(extra_toml: Option<&str>) -> Result<Self, String> {
        let mut provedores = de_fabrica();
        let mut padrao = None;
        let mut janelas = BTreeMap::new();
        let mut retirados: Vec<String> = RETIRADOS.map(String::from).to_vec();
        if let Some(txt) = extra_toml {
            let extra: ArquivoExtra = toml::from_str(txt)
                .map_err(|e| format!("provedores.toml inválido: {}", e.message()))?;
            padrao = extra
                .padrao
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty());
            if let Some((chave, _)) = extra.janelas.iter().find(|(_, limite)| **limite == 0) {
                return Err(format!("janela \"{chave}\" precisa ser maior que zero"));
            }
            janelas = extra.janelas;
            for (i, p) in extra.provedor.iter().enumerate() {
                if extra.provedor[..i].iter().any(|q| q.nome == p.nome) {
                    return Err(format!("ficha \"{}\" aparece mais de uma vez", p.nome));
                }
            }
            for p in extra.provedor {
                retirados.retain(|n| *n != p.nome);
                if endereco_retirado(&p.endereco) {
                    // Sai também a de fábrica com este nome: o bot não pode ir, em silêncio,
                    // para outro provedor.
                    provedores.retain(|q| q.nome != p.nome);
                    retirados.push(p.nome);
                    continue;
                }
                match provedores.iter_mut().find(|q| q.nome == p.nome) {
                    Some(q) => *q = p,
                    None => provedores.push(p),
                }
            }
        }
        for (i, p) in provedores.iter_mut().enumerate() {
            if !nome_simples(&p.nome) {
                return Err(format!(
                    "ficha {}: nome \"{}\" inválido (use a-z, 0-9 e -)",
                    i + 1,
                    p.nome
                ));
            }
            if let Some(c) = &p.nome_chave {
                if !nome_de_chave(c) {
                    return Err(format!(
                        "ficha \"{}\": nome_chave \"{}\" inválido (use A-Z, 0-9 e _)",
                        p.nome, c
                    ));
                }
            }
            if p.pedidos_por_minuto == Some(0) || p.tokens_por_minuto == Some(0) {
                return Err(format!(
                    "ficha \"{}\": pedidos_por_minuto e tokens_por_minuto precisam ser maiores que zero (sem limite: apague a linha)",
                    p.nome
                ));
            }
            if p.temperatura.is_some_and(|t| !(0.0..=2.0).contains(&t)) {
                return Err(format!(
                    "ficha \"{}\": temperatura precisa ficar entre 0 e 2",
                    p.nome
                ));
            }
            if p.janela_contexto == Some(0) {
                return Err(format!(
                    "ficha \"{}\": janela_contexto precisa ser maior que zero",
                    p.nome
                ));
            }
            if p.max_saida == Some(0) {
                return Err(format!(
                    "ficha \"{}\": max_saida precisa ser maior que zero",
                    p.nome
                ));
            }
            if p.lingua.e_agente() {
                if !nome_de_agente_ok(&p.endereco) {
                    return Err(format!(
                        "ficha \"{}\": com lingua agente_cli/agente_acp, endereco é o nome do agente (ex.: \"claude\")",
                        p.nome
                    ));
                }
                continue;
            }
            let end = p.endereco.trim_end_matches('/').to_string();
            conferir_endereco(&end, p.rede_interna)
                .map_err(|m| format!("ficha \"{}\": {m}", p.nome))?;
            p.endereco = end;
        }
        if provedores.iter().any(|p| p.nome == PADRAO) {
            return Err(format!(
                "\"{PADRAO}\" é reservado para o modelo padrão; dê outro nome à ficha"
            ));
        }
        Ok(Self {
            provedores,
            padrao,
            janelas,
            retirados,
        })
    }

    /// O provedor de `nome` (com `"padrao"`, o do modelo padrão global), se ele saiu do zylos.
    pub fn retirado(&self, nome: &str) -> Option<&str> {
        let do_padrao = match nome {
            PADRAO => Some(crate::bots::separar_alvo(self.padrao.as_deref()?)?.0),
            _ => None,
        };
        let nome = do_padrao.as_deref().unwrap_or(nome);
        self.retirados
            .iter()
            .find(|n| *n == nome)
            .map(String::as_str)
    }

    pub fn achar(&self, nome: &str) -> Option<&Provedor> {
        self.provedores.iter().find(|p| p.nome == nome)
    }

    /// O modelo padrão global, como está no arquivo (`"provedor/modelo"`).
    pub fn padrao(&self) -> Option<&str> {
        self.padrao.as_deref()
    }

    /// A ficha com a janela de contexto já aprendida para `modelo`, se for menor que a dita.
    pub fn com_janela_aprendida(&self, ficha: &Provedor, modelo: &str) -> Provedor {
        let mut ficha = ficha.clone();
        let aprendida = self
            .janelas
            .get(&format!("{}/{}", ficha.nome, modelo))
            .copied()
            .filter(|&aprendida| aprendida > 0);
        let dita = ficha
            .janela_contexto
            .or_else(|| crate::ficha_modelo::do_provedor(&ficha, modelo).map(|f| f.janela));
        ficha.janela_contexto = dita.into_iter().chain(aprendida).min();
        ficha
    }

    /// A ficha e o modelo de `nome`. Com `nome = "padrao"`, os do modelo padrão global (o
    /// `modelo` do bot vence o do padrão, se houver). `None` = provedor que não existe ou
    /// padrão não escolhido.
    pub fn resolver(
        &self,
        nome: &str,
        modelo: Option<&str>,
    ) -> Option<(&Provedor, Option<String>)> {
        if nome == PADRAO {
            let (p, m) = crate::bots::separar_alvo(self.padrao.as_deref()?)?;
            if p == PADRAO {
                return None;
            }
            let ficha = self.achar(&p)?;
            return Some((ficha, modelo.map(str::to_string).or(m)));
        }
        Some((self.achar(nome)?, modelo.map(str::to_string)))
    }

    pub fn nomes(&self) -> Vec<&str> {
        self.provedores.iter().map(|p| p.nome.as_str()).collect()
    }
}

/// O host do endereço é um IP ou um nome da rede interna.
fn host_interno(url: &reqwest::Url) -> bool {
    match url.host() {
        Some(url::Host::Ipv4(v)) => ip_interno(IpAddr::V4(v)),
        Some(url::Host::Ipv6(v)) => ip_interno(IpAddr::V6(v)),
        Some(url::Host::Domain(d)) => nome_interno(d),
        None => false,
    }
}

/// O cliente HTTP para falar com `p`.
///
/// Para uma ficha `rede_interna` com NOME interno (não IP), resolve o nome agora, confere
/// que TODOS os IPs são da rede interna e prende a conexão nesses IPs (evita o nome que
/// resolve para fora e a troca de DNS entre a conferência e a conexão). Para a rede interna o
/// cliente vai sem proxy: um proxy corporativo não alcança a casa e veria a conversa.
/// Nos outros casos devolve o próprio `base` (barato: o `Client` é um `Arc`).
pub async fn cliente_para(base: &reqwest::Client, p: &Provedor) -> Result<reqwest::Client, String> {
    cliente_para_com(base, p, reqwest::redirect::Policy::default).await
}

async fn cliente_para_com(
    base: &reqwest::Client,
    p: &Provedor,
    redirecionar: fn() -> reqwest::redirect::Policy,
) -> Result<reqwest::Client, String> {
    if !p.rede_interna || p.lingua.e_agente() || host_desta_maquina(&p.endereco) {
        return Ok(base.clone());
    }
    let url = reqwest::Url::parse(&p.endereco).map_err(|e| format!("endereço inválido: {e}"))?;
    // A marca numa ficha https:// de fora não muda nada: segue o cliente comum.
    if url.scheme() == "https" && !host_interno(&url) {
        return Ok(base.clone());
    }
    let porta = url.port_or_known_default().unwrap_or(80);
    let construtor = reqwest::Client::builder()
        .no_proxy()
        .redirect(redirecionar());
    match url.host() {
        Some(url::Host::Domain(nome)) => {
            let enderecos: Vec<SocketAddr> = tokio::net::lookup_host((nome, porta))
                .await
                .map_err(|e| format!("o nome {nome} não resolveu: {e}"))?
                .collect();
            if enderecos.is_empty() {
                return Err(format!("o nome {nome} não resolveu para nenhum IP"));
            }
            if let Some(fora) = enderecos.iter().find(|a| !ip_interno(a.ip())) {
                return Err(format!(
                    "o nome {nome} resolveu para {}, que não é da rede interna; recusado",
                    fora.ip()
                ));
            }
            construtor
                .resolve_to_addrs(nome, &enderecos)
                .build()
                .map_err(|e| format!("cliente HTTP: {e}"))
        }
        _ => construtor.build().map_err(|e| format!("cliente HTTP: {e}")),
    }
}

/// 63.3 — Cliente que nunca segue redirecionamento (a chave iria junto para outro
/// endereço). Na rede interna, mantém o nome preso no IP conferido, como [`cliente_para`].
pub async fn cliente_sem_redirecionar(p: &Provedor) -> Result<reqwest::Client, String> {
    let base = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| format!("cliente HTTP: {e}"))?;
    cliente_para_com(&base, p, reqwest::redirect::Policy::none).await
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ficha(endereco: &str, extra: &str) -> String {
        format!("[[provedor]]\nnome = \"x\"\nlingua = \"openai_chat\"\nendereco = \"{endereco}\"\n{extra}")
    }

    #[test]
    fn de_fabrica_com_enderecos_completos() {
        let c = Catalogo::carregar(None).unwrap();
        assert_eq!(
            &c.nomes()[..5],
            &["openai-api", "anthropic", "ollama", "lmstudio", "vllm"]
        );
        assert_eq!(
            c.achar("openai-api").unwrap().endereco,
            "https://api.openai.com/v1"
        );
        assert_eq!(
            c.achar("anthropic").unwrap().endereco,
            "https://api.anthropic.com/v1"
        );
        assert_eq!(
            c.achar("anthropic").unwrap().lingua,
            Lingua::AnthropicMessages
        );
        assert!(
            c.achar("openai").is_none(),
            "openai sozinho é o OpenRouter no Hermes"
        );
        for local in ["ollama", "lmstudio", "vllm", "llamacpp", "jan", "localai"] {
            let p = c.achar(local).unwrap();
            assert!(p.nome_chave.is_none(), "{local} vem sem chave");
            assert!(p.endereco.starts_with("http://localhost:"), "{local}");
            assert!(p.aviso().is_none(), "localhost não tem aviso");
        }
        assert_eq!(
            c.achar("ollama").unwrap().endereco,
            "http://localhost:11434/v1"
        );
        assert_eq!(
            c.achar("lmstudio").unwrap().endereco,
            "http://localhost:1234/v1"
        );
        for nuvem in [
            "groq",
            "together",
            "mistral",
            "gemini",
            "openrouter",
            "ghostcli",
        ] {
            let p = c.achar(nuvem).unwrap();
            assert!(p.endereco.starts_with("https://"), "{nuvem}");
            assert!(p.nome_chave.is_some(), "{nuvem} pede chave");
        }
    }

    #[test]
    fn ghostcli_deixa_pedir_resposta_maior() {
        let fichas = de_fabrica();
        let g = fichas.iter().find(|p| p.nome == "ghostcli").unwrap();
        assert!(g.max_saida.is_some());
    }

    const NVIDIA: &str = "https://integrate.api.nvidia.com/v1";

    fn ficha_de(nome: &str, endereco: &str) -> String {
        format!("[[provedor]]\nnome = \"{nome}\"\nlingua = \"openai_chat\"\nendereco = \"{endereco}\"\n")
    }

    #[test]
    fn so_o_host_da_nvidia_e_retirado() {
        for sim in [
            NVIDIA,
            "https://NVIDIA.com./v1",
            "https://ai.api.nvidia.com",
        ] {
            assert!(endereco_retirado(sim), "{sim}");
        }
        for nao in [
            "https://nvidia.com.exemplo.com/v1",
            "https://minhanvidia.com/v1",
            "https://exemplo.com/nvidia.com",
            "http://localhost:8000/v1",
            "claude",
        ] {
            assert!(!endereco_retirado(nao), "{nao}");
        }
    }

    #[test]
    fn nvidia_saiu_e_so_quem_a_usa_e_avisado() {
        let c = Catalogo::carregar(None).unwrap();
        assert!(c.achar("nvidia").is_none());
        assert_eq!(c.retirado("nvidia"), Some("nvidia"));
        assert_eq!(c.retirado("anthropic"), None);
        assert_eq!(c.retirado(PADRAO), None, "sem padrão escolhido");

        // Arquivo antigo: o padrão, uma ficha própria e uma que trocava a de fábrica.
        let velho = format!(
            "padrao = \"nvidia/a/b\"\n{}{}{}",
            ficha_de("minha", NVIDIA),
            ficha_de("groq", NVIDIA),
            ficha_de("boa", "https://exemplo.com/v1"),
        );
        let c = Catalogo::carregar(Some(&velho)).unwrap();
        assert!(c.achar("boa").is_some() && c.achar("anthropic").is_some());
        for n in ["minha", "groq"] {
            assert!(c.achar(n).is_none(), "{n}");
            assert_eq!(c.retirado(n), Some(n));
        }
        assert_eq!(c.retirado(PADRAO), Some("nvidia"));
        assert!(
            com_padrao(Some(&velho), Some("anthropic/x")).is_ok(),
            "dá para sair do padrão antigo"
        );
    }

    #[test]
    fn ficha_local_chamada_nvidia_vale() {
        let c = Catalogo::carregar(Some(&ficha_de("nvidia", "http://localhost:8000/v1"))).unwrap();
        assert!(c.achar("nvidia").is_some());
        assert_eq!(c.retirado("nvidia"), None);
    }

    #[test]
    fn nao_grava_ficha_nem_padrao_da_nvidia() {
        let f = Provedor::novo("minha", Lingua::OpenaiChat, NVIDIA, None);
        assert!(com_ficha_nova(None, &f)
            .unwrap_err()
            .contains("saíram do zylos"));
        assert!(com_padrao(None, Some("nvidia/x"))
            .unwrap_err()
            .contains("saiu do zylos"));
    }

    #[test]
    fn extra_carrega_e_tira_barra_final() {
        let c = Catalogo::carregar(Some(
            "[[provedor]]\nnome = \"meu-router\"\nlingua = \"openai_chat\"\nendereco = \"https://openrouter.ai/api/v1/\"\nnome_chave = \"OPENROUTER_API_KEY\"\nmodelo_padrao = \"x/y\"\n",
        ))
        .unwrap();
        let p = c.achar("meu-router").unwrap();
        assert_eq!(p.endereco, "https://openrouter.ai/api/v1");
        assert_eq!(p.modelo_padrao.as_deref(), Some("x/y"));
    }

    #[test]
    fn extra_substitui_a_de_fabrica() {
        let c = Catalogo::carregar(Some(&format!(
            "{}\nnome = \"ollama\"\nlingua = \"openai_chat\"\nendereco = \"http://192.168.0.10:11434/v1\"\nrede_interna = true\n",
            "[[provedor]]"
        )))
        .unwrap();
        assert_eq!(c.nomes().iter().filter(|n| **n == "ollama").count(), 1);
        let p = c.achar("ollama").unwrap();
        assert_eq!(p.endereco, "http://192.168.0.10:11434/v1");
        assert!(p.aviso().unwrap().contains("sem criptografia"));
    }

    #[test]
    fn recusa_repetido_lingua_ruim_e_endereco_ruim() {
        let rep = "[[provedor]]\nnome = \"a\"\nlingua = \"openai_chat\"\nendereco = \"https://a\"\n[[provedor]]\nnome = \"a\"\nlingua = \"openai_chat\"\nendereco = \"https://b\"\n";
        assert!(Catalogo::carregar(Some(rep))
            .unwrap_err()
            .contains("mais de uma vez"));
        let lingua = "[[provedor]]\nnome = \"x\"\nlingua = \"klingon\"\nendereco = \"https://a\"\nnome_chave = \"A\"\n";
        assert!(Catalogo::carregar(Some(lingua)).is_err());
        let http = ficha("http://exemplo.com/v1", "nome_chave = \"A\"\n");
        assert!(Catalogo::carregar(Some(&http))
            .unwrap_err()
            .contains("https://"));
        let local = ficha("http://127.0.0.1:9/v1", "nome_chave = \"A\"\n");
        assert!(Catalogo::carregar(Some(&local)).is_ok());
        let campo = ficha("https://a", "nome_chave = \"A\"\nchave = \"sk-123\"\n");
        assert!(
            Catalogo::carregar(Some(&campo)).is_err(),
            "campo desconhecido (ex.: a chave em si) é recusado"
        );
        let senha = ficha("http://u:p@192.168.0.2/v1", "rede_interna = true\n");
        assert!(Catalogo::carregar(Some(&senha))
            .unwrap_err()
            .contains("usuário ou senha"));
    }

    #[test]
    fn chave_opcional() {
        let c = Catalogo::carregar(Some(&ficha("http://127.0.0.1:9/v1", ""))).unwrap();
        assert!(c.achar("x").unwrap().nome_chave.is_none());
        let ruim = ficha("https://a", "nome_chave = \"minuscula\"\n");
        assert!(Catalogo::carregar(Some(&ruim)).is_err());
    }

    #[test]
    fn rede_interna_so_com_opt_in() {
        for end in [
            "http://192.168.0.10:11434/v1",
            "http://10.0.0.5/v1",
            "http://172.20.1.1:8000/v1",
            "http://100.101.102.103:11434/v1",
            "http://[fe80::1]:11434/v1",
            "http://[fd12:3456::1]:11434/v1",
            "http://pc-da-sala.local:11434/v1",
            "http://servidor.lan/v1",
            "http://desktop:11434/v1",
        ] {
            let sem = ficha(end, "");
            let e = Catalogo::carregar(Some(&sem)).unwrap_err();
            assert!(e.contains("rede_interna = true"), "{end}: {e}");
            let com = ficha(end, "rede_interna = true\n");
            assert!(Catalogo::carregar(Some(&com)).is_ok(), "{end}");
        }
        for fora in [
            "http://8.8.8.8/v1",
            "http://169.254.169.254/v1",
            "http://exemplo.com/v1",
            "http://100.128.0.1/v1",
            "http://[2001:db8::1]/v1",
        ] {
            let com = ficha(fora, "rede_interna = true\n");
            assert!(
                Catalogo::carregar(Some(&com)).is_err(),
                "{fora} não é rede interna"
            );
        }
        // O https também pede o opt-in: sem ele, o IP do nome interno não seria conferido.
        for end in ["https://192.168.0.10/v1", "https://nas.local/v1"] {
            let e = Catalogo::carregar(Some(&ficha(end, ""))).unwrap_err();
            assert!(e.contains("rede_interna = true"), "{end}: {e}");
            assert!(Catalogo::carregar(Some(&ficha(end, "rede_interna = true\n"))).is_ok());
        }
        for livre in ["https://api.openai.com/v1", "https://localhost:8443/v1"] {
            assert!(
                Catalogo::carregar(Some(&ficha(livre, ""))).is_ok(),
                "{livre}"
            );
        }
        assert!(Catalogo::carregar(Some(&ficha("https://a:b@exemplo.com/v1", ""))).is_err());
    }

    #[test]
    fn capacidades_no_toml() {
        let c = Catalogo::carregar(Some(&ficha(
            "http://127.0.0.1:9/v1",
            "suporta_ferramentas = false\nsuporta_visao = true\njanela_contexto = 8192\n",
        )))
        .unwrap();
        let p = c.achar("x").unwrap();
        assert_eq!(p.suporta_ferramentas, SuporteFerramentas::Nao);
        assert_eq!(p.suporta_visao, Some(true));
        assert_eq!(p.janela_contexto, Some(8192));
        let auto = Catalogo::carregar(Some(&ficha(
            "http://127.0.0.1:9/v1",
            "suporta_ferramentas = \"auto\"\n",
        )))
        .unwrap();
        assert_eq!(
            auto.achar("x").unwrap().suporta_ferramentas,
            SuporteFerramentas::Auto
        );
        let ruim = ficha(
            "http://127.0.0.1:9/v1",
            "suporta_ferramentas = \"talvez\"\n",
        );
        assert!(Catalogo::carregar(Some(&ruim)).is_err());
        for (linha, vale) in [
            ("0.7", true),
            ("2.0", true),
            ("2.1", false),
            ("-0.1", false),
            ("nan", false),
        ] {
            let t = ficha("http://127.0.0.1:9/v1", &format!("temperatura = {linha}\n"));
            assert_eq!(Catalogo::carregar(Some(&t)).is_ok(), vale, "{linha}");
        }
        let zero = ficha("http://127.0.0.1:9/v1", "janela_contexto = 0\n");
        assert!(Catalogo::carregar(Some(&zero)).is_err());
        assert_eq!(
            serde_json::to_value(SuporteFerramentas::Auto).unwrap(),
            serde_json::json!("auto")
        );
        assert_eq!(
            serde_json::to_value(SuporteFerramentas::Nao).unwrap(),
            serde_json::json!(false)
        );
    }

    #[test]
    fn ips_internos() {
        let i = |s: &str| ip_interno(s.parse().unwrap());
        assert!(i("192.168.1.1") && i("10.1.2.3") && i("172.31.0.1") && i("100.64.0.1"));
        assert!(i("127.0.0.1") && i("::1") && i("fe80::1") && i("fc00::1") && i("fdff::1"));
        assert!(i("::ffff:192.168.0.1"));
        assert!(!i("169.254.169.254"), "metadados de nuvem ficam fora");
        assert!(!i("8.8.8.8") && !i("172.32.0.1") && !i("100.128.0.1") && !i("2001:db8::1"));
    }

    #[test]
    fn ficha_nova_vai_para_o_arquivo() {
        let mut f = Provedor::novo(
            "ollama-sala",
            Lingua::OpenaiChat,
            "http://192.168.0.10:11434/v1",
            None,
        );
        f.rede_interna = true;
        f.modelo_padrao = Some("llama3.2".into());
        let txt = com_ficha_nova(None, &f).unwrap();
        assert!(txt.contains("sem criptografia"), "{txt}");
        let c = Catalogo::carregar(Some(&txt)).unwrap();
        assert_eq!(c.achar("ollama-sala").unwrap(), &f);
        assert!(com_ficha_nova(Some(&txt), &f)
            .unwrap_err()
            .contains("já tem"));
        let mut ruim = f.clone();
        ruim.nome = "outra".into();
        ruim.rede_interna = false;
        assert!(com_ficha_nova(Some(&txt), &ruim)
            .unwrap_err()
            .contains("rede_interna"));
    }

    #[tokio::test]
    async fn nome_interno_que_resolve_para_fora_e_recusado() {
        // `localhost` sem ponto é desta máquina; usamos um nome de domínio que resolve para fora
        // se houver rede, ou falha ao resolver se não houver: nos dois casos, recusa.
        let mut p = Provedor::novo("x", Lingua::OpenaiChat, "http://dns.google:80/v1", None);
        p.rede_interna = true;
        let e = cliente_para(&reqwest::Client::new(), &p).await.unwrap_err();
        assert!(
            e.contains("não é da rede interna") || e.contains("não resolveu"),
            "{e}"
        );
        // IP literal interno: cliente sem proxy, sem resolver nada.
        let mut q = Provedor::novo("y", Lingua::OpenaiChat, "http://192.168.0.10:1/v1", None);
        q.rede_interna = true;
        assert!(cliente_para(&reqwest::Client::new(), &q).await.is_ok());
    }

    #[test]
    fn janela_aprendida_so_desce_e_preserva_o_arquivo() {
        let toml = com_janela(
            Some("# meu\npadrao = \"openrouter/a\"\n"),
            "groq",
            "m.1",
            8192,
        )
        .unwrap()
        .unwrap();
        assert!(
            toml.starts_with("# meu\npadrao = \"openrouter/a\"\n"),
            "{toml}"
        );
        assert_eq!(com_janela(Some(&toml), "groq", "m.1", 9000).unwrap(), None);
        let catalogo = Catalogo::carregar(Some(&toml)).unwrap();
        let ficha = catalogo.achar("groq").unwrap();
        let janela = |modelo| catalogo.com_janela_aprendida(ficha, modelo).janela_contexto;
        assert_eq!(janela("m.1"), Some(8192));
        assert_eq!(janela("outro"), None);
    }
}
