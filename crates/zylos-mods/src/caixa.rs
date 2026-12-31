use std::path::{Path, PathBuf};
use std::sync::Arc;

use wasmtime::component::{Component, HasSelf, Linker};
use wasmtime::{Config, Engine, Store, StoreLimits, StoreLimitsBuilder};
use zylos_egress::recibo;

wasmtime::component::bindgen!({
    path: "wit/mod.wit",
    world: "zylos-mod",
});

use zylos::mods::host::{Host, RespostaHttp};

pub const COMBUSTIVEL_PADRAO: u64 = 500_000_000;
pub const MEMORIA_PADRAO_MB: u32 = 64;
pub const MAX_ARQUIVO: usize = 1024 * 1024;
pub const MAX_CHAVE: usize = 128;
pub const MAX_VALOR: usize = 64 * 1024;
pub const MAX_ESTADO: usize = 1024 * 1024;
pub const MAX_LOGS: usize = 200;
pub const MAX_CABECALHOS: usize = 20;

/// Quem faz o HTTP de verdade (o gateway passa uma implementação; testes passam uma falsa).
pub trait ClienteHttp: Send + Sync {
    fn pedir(&self, metodo: &str, url: &str, corpo: &str) -> Result<(u16, String), String>;

    /// Como `pedir`, com cabeçalhos. Quem não implementa só atende pedidos sem cabeçalho.
    fn pedir_com(
        &self,
        metodo: &str,
        url: &str,
        cabecalhos: &[(String, String)],
        corpo: &str,
    ) -> Result<(u16, String), String> {
        if !cabecalhos.is_empty() {
            return Err("este cliente não manda cabeçalhos".to_string());
        }
        self.pedir(metodo, url, corpo)
    }
}

/// Sem rede (padrão): sempre Err("este zylos não liberou rede para mods").
pub struct SemRede;

impl ClienteHttp for SemRede {
    fn pedir(&self, _metodo: &str, _url: &str, _corpo: &str) -> Result<(u16, String), String> {
        Err("este zylos não liberou rede para mods".to_string())
    }
}

/// Rede de verdade: usa o runtime tokio de quem criou (o gateway) a partir da thread de
/// `spawn_blocking` onde o mod roda (`Handle::block_on` é permitido ali). Não segue
/// redirecionamento (um site liberado não pode mandar o mod para outro) e espera até 10 s.
pub struct RedeReal {
    runtime: tokio::runtime::Handle,
    cliente: reqwest::Client,
}

impl RedeReal {
    /// Chame de dentro do runtime tokio.
    pub fn novo() -> Result<Self, String> {
        let runtime = tokio::runtime::Handle::try_current().map_err(|e| e.to_string())?;
        let cliente = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self { runtime, cliente })
    }
}

impl ClienteHttp for RedeReal {
    fn pedir(&self, metodo: &str, url: &str, corpo: &str) -> Result<(u16, String), String> {
        self.pedir_com(metodo, url, &[], corpo)
    }

    fn pedir_com(
        &self,
        metodo: &str,
        url: &str,
        cabecalhos: &[(String, String)],
        corpo: &str,
    ) -> Result<(u16, String), String> {
        let m = reqwest::Method::from_bytes(metodo.as_bytes()).map_err(|e| e.to_string())?;
        recibo::registrar(
            &recibo::Destino::de_url(recibo::TipoDestino::Conector, url),
            format!("{url}\n{corpo}").as_bytes(),
            recibo::Consentimento::Configuracao {
                chave: "mods:rede".into(),
            },
        )
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
        let mut req = self.cliente.request(m, url);
        for (nome, valor) in cabecalhos {
            req = req.header(nome, valor);
        }
        if !corpo.is_empty() {
            req = req.body(corpo.to_string());
        }
        self.runtime.block_on(async move {
            let resp = req.send().await.map_err(|e| e.to_string())?;
            let status = resp.status().as_u16();
            let texto = resp.text().await.map_err(|e| e.to_string())?;
            Ok((status, texto))
        })
    }
}

/// O que dura entre chamadas de um mod (o gerente guarda e salva em disco).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EstadoMod(pub std::collections::BTreeMap<String, String>);

pub struct Contexto {
    pub pasta_projeto: Option<PathBuf>,
    pub estado: EstadoMod,
    pub http: Arc<dyn ClienteHttp>,
    pub logs: Vec<String>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroMod {
    #[error("o arquivo não é um componente wasm válido: {0}")]
    Invalido(String),
    #[error("o mod não segue o mundo zylos:mods/zylos-mod: {0}")]
    MundoErrado(String),
    #[error("o mod diz usar a interface {no_wasm}, o mod.toml diz {no_pacote}")]
    ApiDiferente { no_wasm: u32, no_pacote: u32 },
    #[error("o mod passou do limite de processamento")]
    SemCombustivel,
    #[error("o mod parou com erro: {0}")]
    Armadilha(String),
    #[error("o mod recusou: {0}")]
    Recusou(String),
    #[error("erro de leitura: {0}")]
    Leitura(String),
}

struct EstadoStore {
    limites: StoreLimits,
    pacote: crate::pacote::Pacote,
    pasta_mod: PathBuf,
    ctx: Contexto,
}

impl EstadoStore {
    /// Checagens de `http` e `http_cabecalhos`; devolve o método em maiúsculas.
    fn conferir_http(&self, metodo: &str, url: &str, corpo: &str) -> Result<String, String> {
        let m = metodo.to_uppercase();
        if !matches!(m.as_str(), "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
            return Err(format!("método http não permitido: {}", metodo));
        }
        if !url.starts_with("https://") {
            return Err("a url precisa começar com https://".to_string());
        }
        let parsed = reqwest::Url::parse(url).map_err(|e| e.to_string())?;
        if parsed.username() != "" || parsed.password().is_some() {
            return Err("url com usuário ou senha não é permitida".to_string());
        }
        if let Some(porta) = parsed.port() {
            if porta != 443 {
                return Err("porta diferente de 443 não é permitida".to_string());
            }
        }
        let host = parsed
            .host_str()
            .ok_or_else(|| "url sem host".to_string())?;
        if !crate::pacote::host_permitido(&self.pacote.permissoes.rede, host) {
            return Err(format!("o mod não tem permissão de rede para {}", host));
        }
        if corpo.len() > MAX_ARQUIVO {
            return Err("corpo da requisição maior que 1 MiB".to_string());
        }
        Ok(m)
    }
}

/// Resposta cortada em `MAX_ARQUIVO`, numa fronteira de caractere (fatiar no meio de um
/// UTF-8 dá pânico).
fn resposta(status: u16, mut corpo: String) -> RespostaHttp {
    if corpo.len() > MAX_ARQUIVO {
        let mut fim = MAX_ARQUIVO;
        while !corpo.is_char_boundary(fim) {
            fim -= 1;
        }
        corpo.truncate(fim);
    }
    RespostaHttp { status, corpo }
}

/// Recusa cabeçalhos de credencial, de controle da conexão, mal formados ou em excesso.
pub fn conferir_cabecalhos(cabecalhos: &[(String, String)]) -> Result<(), String> {
    if cabecalhos.len() > MAX_CABECALHOS {
        return Err(format!(
            "mais de {MAX_CABECALHOS} cabeçalhos não é permitido"
        ));
    }
    let mut vistos: Vec<String> = Vec::with_capacity(cabecalhos.len());
    for (nome, valor) in cabecalhos {
        let nome_ok = !nome.is_empty()
            && nome.len() <= 64
            && nome.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !nome_ok {
            return Err(format!("cabeçalho com nome inválido: {nome}"));
        }
        // Só ASCII visível, espaço e tab: nada de CR/LF nem outros bytes de controle.
        let valor_ok =
            valor.len() <= 1024 && valor.chars().all(|c| c == '\t' || (' '..='~').contains(&c));
        if !valor_ok {
            return Err(format!("cabeçalho com valor inválido: {nome}"));
        }
        let minusculo = nome.to_lowercase();
        let proibido = matches!(
            minusculo.as_str(),
            "cookie"
                | "cookie2"
                | "set-cookie"
                | "host"
                | "content-length"
                | "transfer-encoding"
                | "connection"
                | "te"
                | "upgrade"
                | "expect"
                | "forwarded"
                | "via"
        ) || minusculo.starts_with("proxy-")
            || minusculo.starts_with("x-forwarded-")
            || minusculo == "x-real-ip"
            // Credenciais com nomes variados (Authorization, X-Auth-Token, Api-Key, X-Goog-Api-Key...).
            || ["auth", "token", "secret", "api-key", "apikey", "session"]
                .iter()
                .any(|t| minusculo.contains(t));
        if proibido {
            return Err(format!("o mod não pode mandar o cabeçalho {nome}"));
        }
        if vistos.contains(&minusculo) {
            return Err(format!("cabeçalho repetido: {nome}"));
        }
        vistos.push(minusculo);
    }
    Ok(())
}

impl Host for EstadoStore {
    fn http(&mut self, metodo: String, url: String, corpo: String) -> Result<RespostaHttp, String> {
        let m = self.conferir_http(&metodo, &url, &corpo)?;
        let (status, corpo) = self.ctx.http.pedir(&m, &url, &corpo)?;
        Ok(resposta(status, corpo))
    }

    fn http_cabecalhos(
        &mut self,
        metodo: String,
        url: String,
        cabecalhos: Vec<(String, String)>,
        corpo: String,
    ) -> Result<RespostaHttp, String> {
        let m = self.conferir_http(&metodo, &url, &corpo)?;
        conferir_cabecalhos(&cabecalhos)?;
        let (status, corpo) = self.ctx.http.pedir_com(&m, &url, &cabecalhos, &corpo)?;
        Ok(resposta(status, corpo))
    }

    fn ler_arquivo(&mut self, caminho: String) -> Result<String, String> {
        let (prefixo, relativo) = if let Some(resto) = caminho.strip_prefix("projeto:") {
            ("projeto", resto)
        } else if let Some(resto) = caminho.strip_prefix("mod:") {
            ("mod", resto)
        } else {
            return Err("caminho precisa começar com projeto: ou mod:".to_string());
        };

        if relativo.contains("..")
            || relativo.starts_with('/')
            || relativo.starts_with('\\')
            || relativo.contains(':')
        {
            return Err("caminho relativo inválido".to_string());
        }

        let base = if prefixo == "projeto" {
            match &self.ctx.pasta_projeto {
                Some(p) => p.clone(),
                None => return Err("pasta do projeto não configurada".to_string()),
            }
        } else {
            self.pasta_mod.clone()
        };

        let mut permitido = false;
        let mut pasta_liberada = base.clone();
        for perm in &self.pacote.permissoes.ler {
            if let Some(perm_relativo) = perm.strip_prefix(&format!("{}:", prefixo)) {
                if relativo == perm_relativo || relativo.starts_with(&format!("{}/", perm_relativo))
                {
                    permitido = true;
                    pasta_liberada = base.join(perm_relativo);
                    break;
                }
            }
        }

        if !permitido {
            return Err(format!(
                "o mod não tem permissão de leitura para {}",
                caminho
            ));
        }

        let arquivo = base.join(relativo);

        let arq_canon = arquivo.canonicalize().map_err(|e| e.to_string())?;
        let pasta_canon = pasta_liberada.canonicalize().map_err(|e| e.to_string())?;

        if !arq_canon.starts_with(&pasta_canon) {
            return Err("caminho resolve para fora da pasta permitida".to_string());
        }

        // Lê no máximo MAX_ARQUIVO + 1 bytes (o arquivo pode crescer entre conferir e ler).
        use std::io::Read;
        let f = std::fs::File::open(&arq_canon).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        f.take(MAX_ARQUIVO as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > MAX_ARQUIVO {
            return Err("arquivo maior que o limite permitido".to_string());
        }
        String::from_utf8(bytes).map_err(|_| "arquivo não é utf-8 válido".to_string())
    }

    fn estado_ler(&mut self, chave: String) -> Option<String> {
        if !self.pacote.permissoes.estado {
            return None;
        }
        if chave.len() > MAX_CHAVE {
            return None;
        }
        self.ctx.estado.0.get(&chave).cloned()
    }

    fn estado_gravar(&mut self, chave: String, valor: String) -> Result<(), String> {
        if !self.pacote.permissoes.estado {
            return Err("o mod não tem permissão de guardar estado".to_string());
        }
        if chave.len() > MAX_CHAVE {
            return Err("chave maior que o limite permitido".to_string());
        }
        if valor.len() > MAX_VALOR {
            return Err("valor maior que o limite permitido".to_string());
        }

        let tamanho_atual: usize = self
            .ctx
            .estado
            .0
            .iter()
            .filter(|(k, _)| k.as_str() != chave)
            .map(|(k, v)| k.len() + v.len())
            .sum();

        if tamanho_atual + chave.len() + valor.len() > MAX_ESTADO {
            return Err("estado total passaria do limite permitido".to_string());
        }

        self.ctx.estado.0.insert(chave, valor);
        Ok(())
    }

    fn log(&mut self, mensagem: String) {
        if self.ctx.logs.len() >= MAX_LOGS {
            return;
        }
        let cortada: String = mensagem.chars().take(500).collect();
        self.ctx.logs.push(cortada);
    }
}

pub struct CaixaMod {
    engine: Engine,
    componente: Component,
    linker: Linker<EstadoStore>,
    pacote: crate::pacote::Pacote,
    pasta: PathBuf,
    pub combustivel: u64,
}

impl CaixaMod {
    /// Lê `pasta/<pacote.wasm>` e chama `de_bytes`.
    pub fn carregar(pasta: &Path, pacote: crate::pacote::Pacote) -> Result<Self, ErroMod> {
        let caminho = pasta.join(&pacote.wasm);
        let bytes = std::fs::read(&caminho)
            .map_err(|e| ErroMod::Leitura(format!("{}: {}", caminho.display(), e)))?;
        Self::de_bytes(&bytes, pacote, pasta)
    }

    /// Compila, confere o mundo (instantiate_pre) e chama `versao_api` uma vez numa Store descartável.
    pub fn de_bytes(
        bytes: &[u8],
        pacote: crate::pacote::Pacote,
        pasta: &Path,
    ) -> Result<Self, ErroMod> {
        let mut cfg = Config::new();
        cfg.wasm_component_model(true).consume_fuel(true);
        let engine = Engine::new(&cfg).map_err(|e| ErroMod::Invalido(e.to_string()))?;
        let componente =
            Component::new(&engine, bytes).map_err(|e| ErroMod::Invalido(e.to_string()))?;

        let mut linker = Linker::<EstadoStore>::new(&engine);
        ZylosMod::add_to_linker::<EstadoStore, HasSelf<EstadoStore>>(&mut linker, |s| s)
            .map_err(|e| ErroMod::MundoErrado(e.to_string()))?;

        // Confere o mundo já na carga, não na primeira chamada.
        linker
            .instantiate_pre(&componente)
            .and_then(ZylosModPre::new)
            .map_err(|e| ErroMod::MundoErrado(e.to_string()))?;

        let caixa = Self {
            engine,
            componente,
            linker,
            pacote,
            pasta: pasta.to_path_buf(),
            combustivel: COMBUSTIVEL_PADRAO,
        };

        // Verifica versão da API numa store descartável.
        let ctx_temp = Contexto {
            pasta_projeto: None,
            estado: EstadoMod::default(),
            http: Arc::new(SemRede),
            logs: Vec::new(),
        };
        let limites = StoreLimitsBuilder::new()
            .memory_size(MEMORIA_PADRAO_MB as usize * 1024 * 1024)
            .instances(4)
            .build();
        let mut store = Store::new(
            &caixa.engine,
            EstadoStore {
                limites,
                pacote: caixa.pacote.clone(),
                pasta_mod: caixa.pasta.clone(),
                ctx: ctx_temp,
            },
        );
        store.limiter(|s| &mut s.limites);
        store
            .set_fuel(caixa.combustivel)
            .map_err(|e| ErroMod::Armadilha(e.to_string()))?;

        let inst = ZylosMod::instantiate(&mut store, &caixa.componente, &caixa.linker)
            .map_err(|e| ErroMod::MundoErrado(e.to_string()))?;
        let versao = inst
            .call_versao_api(&mut store)
            .map_err(|e| ErroMod::Armadilha(format!("{e:#}")))?;

        if versao != caixa.pacote.api {
            return Err(ErroMod::ApiDiferente {
                no_wasm: versao,
                no_pacote: caixa.pacote.api,
            });
        }

        Ok(caixa)
    }

    pub fn pacote(&self) -> &crate::pacote::Pacote {
        &self.pacote
    }

    /// Uma chamada isolada. Memória máxima = `pacote.permissoes.memoria_mb` ou MEMORIA_PADRAO_MB.
    pub fn evento(&self, tipo: &str, entrada: &str, ctx: &mut Contexto) -> Result<String, ErroMod> {
        let mem_mb = self
            .pacote
            .permissoes
            .memoria_mb
            .unwrap_or(MEMORIA_PADRAO_MB);
        let limites = StoreLimitsBuilder::new()
            .memory_size(mem_mb as usize * 1024 * 1024)
            .instances(4)
            .build();

        // Move o contexto para dentro da store.
        let ctx_movido = Contexto {
            pasta_projeto: ctx.pasta_projeto.take(),
            estado: std::mem::take(&mut ctx.estado),
            http: Arc::clone(&ctx.http),
            logs: std::mem::take(&mut ctx.logs),
        };

        let mut store = Store::new(
            &self.engine,
            EstadoStore {
                limites,
                pacote: self.pacote.clone(),
                pasta_mod: self.pasta.clone(),
                ctx: ctx_movido,
            },
        );
        store.limiter(|s| &mut s.limites);

        let resultado = (|| {
            store
                .set_fuel(self.combustivel)
                .map_err(|e| ErroMod::Armadilha(e.to_string()))?;
            let inst = ZylosMod::instantiate(&mut store, &self.componente, &self.linker)
                .map_err(|e| ErroMod::MundoErrado(e.to_string()))?;
            let res = inst.call_evento(&mut store, tipo, entrada);
            match res {
                Ok(Ok(s)) => Ok(s),
                Ok(Err(e)) => Err(ErroMod::Recusou(e)),
                Err(e) => {
                    if e.downcast_ref::<wasmtime::Trap>() == Some(&wasmtime::Trap::OutOfFuel) {
                        Err(ErroMod::SemCombustivel)
                    } else {
                        let msg = format!("{e:#}");
                        if msg.contains("all fuel consumed") || msg.contains("out of fuel") {
                            Err(ErroMod::SemCombustivel)
                        } else {
                            Err(ErroMod::Armadilha(msg))
                        }
                    }
                }
            }
        })();
        // Devolve o contexto ao chamador, inclusive quando der erro.
        let dados = store.into_data();
        ctx.pasta_projeto = dados.ctx.pasta_projeto;
        ctx.estado = dados.ctx.estado;
        ctx.logs = dados.ctx.logs;

        resultado
    }
}

#[cfg(test)]
mod testes_cabecalhos {
    use super::conferir_cabecalhos;

    fn um(nome: &str, valor: &str) -> Vec<(String, String)> {
        vec![(nome.to_string(), valor.to_string())]
    }

    #[test]
    fn aceita_cabecalhos_comuns() {
        let mut cab = um("Content-Type", "application/json");
        cab.extend(um("Accept", "text/plain"));
        assert_eq!(conferir_cabecalhos(&cab), Ok(()));
    }

    #[test]
    fn recusa_credenciais_e_mal_formados() {
        for (nome, valor) in [
            ("Authorization", "Bearer x"),
            ("PROXY-Authorization", "x"),
            ("cookie", "a=b"),
            ("Host", "outro.site"),
            ("Transfer-Encoding", "chunked"),
            ("Nome Ruim", "x"),
            ("X-Teste", "linha1\nlinha2"),
            ("X-Teste", "nulo\u{0}"),
            ("X-Teste", "acentuação"),
            ("X-Auth-Token", "x"),
            ("Api-Key", "x"),
            ("X-Goog-Api-Key", "x"),
            ("X-Forwarded-For", "10.0.0.1"),
            ("Set-Cookie", "a=b"),
        ] {
            assert!(conferir_cabecalhos(&um(nome, valor)).is_err(), "{nome}");
        }
        let muitos: Vec<(String, String)> = (0..21)
            .map(|i| (format!("X-Cab-{i}"), "v".to_string()))
            .collect();
        assert!(conferir_cabecalhos(&muitos).is_err());
        let mut repetido = um("Content-Type", "a");
        repetido.extend(um("content-type", "b"));
        assert!(conferir_cabecalhos(&repetido).is_err());
    }
}
