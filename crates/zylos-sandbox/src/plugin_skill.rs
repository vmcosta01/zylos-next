//! Plugins de skill em `wasm32-wasip2` (F33.10, trilha B do assimilador).
//!
//! O porte de uma skill de fora vira um componente WebAssembly com o mundo `zylos:skill/skill`
//! (`wit/skill.wit`). Cada chamada roda numa `Store` nova, com WASI sem pastas, sem rede e sem
//! variáveis de ambiente, combustível e memória limitados. Os únicos efeitos possíveis passam
//! pelo [`HostSkill`] que quem chama fornece: é ali que o assimilador grava HTTP e e-mail e
//! devolve as mesmas respostas que o original recebeu.

use wasmtime::component::{Component, HasSelf, Linker, ResourceTable};
use wasmtime::{Config, Engine, Store, StoreLimits, StoreLimitsBuilder};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

wasmtime::component::bindgen!({
    path: "wit/skill.wit",
    world: "skill",
});

use zylos::skill::host::{Host, RespostaHttp};

/// Combustível por chamada (aprox. instruções). Uma skill comum gasta muito menos.
pub const COMBUSTIVEL_PADRAO: u64 = 2_000_000_000;
/// Memória máxima de uma chamada.
pub const MEMORIA_PADRAO: usize = 128 * 1024 * 1024;

/// O mundo que o plugin enxerga. Precisa ser dono de si (a `Store` exige `'static`).
pub trait HostSkill: Send {
    fn http(&mut self, metodo: &str, url: &str, corpo: &str) -> (u16, String);
    fn email(&mut self, de: &str, para: &[String], dados: &str);
    fn log(&mut self, _mensagem: &str) {}
}

#[derive(Debug, thiserror::Error)]
pub enum ErroPlugin {
    #[error("o arquivo não é um componente wasm32-wasip2 válido: {0}")]
    Invalido(String),
    #[error("o plugin não exporta o mundo zylos:skill/skill: {0}")]
    MundoErrado(String),
    #[error("o plugin parou: {0}")]
    Armadilha(String),
}

struct Estado {
    wasi: WasiCtx,
    tabela: ResourceTable,
    limites: StoreLimits,
    host: Box<dyn HostSkill>,
}

impl WasiView for Estado {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.tabela,
        }
    }
}

impl Host for Estado {
    fn http(&mut self, metodo: String, url: String, corpo: String) -> RespostaHttp {
        let (status, corpo) = self.host.http(&metodo, &url, &corpo);
        RespostaHttp { status, corpo }
    }
    fn email(&mut self, de: String, para: Vec<String>, dados: String) {
        self.host.email(&de, &para, &dados);
    }
    fn log(&mut self, mensagem: String) {
        self.host.log(&mensagem);
    }
}

/// Um plugin compilado, pronto para ser chamado muitas vezes.
pub struct PluginSkill {
    engine: Engine,
    componente: Component,
    linker: Linker<Estado>,
    pub combustivel: u64,
    pub memoria: usize,
}

impl PluginSkill {
    pub fn carregar(bytes: &[u8]) -> Result<Self, ErroPlugin> {
        let mut cfg = Config::new();
        cfg.wasm_component_model(true).consume_fuel(true);
        let engine = Engine::new(&cfg).map_err(|e| ErroPlugin::Invalido(e.to_string()))?;
        let componente =
            Component::new(&engine, bytes).map_err(|e| ErroPlugin::Invalido(e.to_string()))?;
        let mut linker = Linker::<Estado>::new(&engine);
        wasmtime_wasi::p2::add_to_linker_sync(&mut linker)
            .map_err(|e| ErroPlugin::Invalido(e.to_string()))?;
        Skill::add_to_linker::<Estado, HasSelf<Estado>>(&mut linker, |s| s)
            .map_err(|e| ErroPlugin::Invalido(e.to_string()))?;
        // Confere o mundo já na carga, não na primeira chamada.
        linker
            .instantiate_pre(&componente)
            .and_then(SkillPre::new)
            .map_err(|e| ErroPlugin::MundoErrado(e.to_string()))?;
        Ok(PluginSkill {
            engine,
            componente,
            linker,
            combustivel: COMBUSTIVEL_PADRAO,
            memoria: MEMORIA_PADRAO,
        })
    }

    /// Chama `chamar(entrada)`. Devolve o resultado da skill (`Ok(json)` ou
    /// `Err((tipo, mensagem))`) e o host de volta, com o que ele gravou.
    #[allow(clippy::type_complexity, reason = "devolve junto o resultado e o host")]
    pub fn chamar(
        &self,
        entrada: &str,
        host: Box<dyn HostSkill>,
    ) -> (
        Result<Result<String, (String, String)>, ErroPlugin>,
        Box<dyn HostSkill>,
    ) {
        // WASI vazio: sem pastas, sem env, sem rede, sem stdin.
        let wasi = WasiCtxBuilder::new()
            .allow_tcp(false)
            .allow_udp(false)
            .allow_ip_name_lookup(false)
            .build();
        let limites = StoreLimitsBuilder::new()
            .memory_size(self.memoria)
            .instances(4)
            .build();
        let mut store = Store::new(
            &self.engine,
            Estado {
                wasi,
                tabela: ResourceTable::new(),
                limites,
                host,
            },
        );
        store.limiter(|s| &mut s.limites);
        let r = (|| {
            store
                .set_fuel(self.combustivel)
                .map_err(|e| ErroPlugin::Armadilha(e.to_string()))?;
            let skill = Skill::instantiate(&mut store, &self.componente, &self.linker)
                .map_err(|e| ErroPlugin::MundoErrado(e.to_string()))?;
            skill
                .call_chamar(&mut store, entrada)
                .map(|r| r.map_err(|e| (e.tipo, e.mensagem)))
                .map_err(|e| ErroPlugin::Armadilha(format!("{e:#}")))
        })();
        (r, store.into_data().host)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recusa_bytes_que_nao_sao_componente() {
        assert!(matches!(
            PluginSkill::carregar(b"nada"),
            Err(ErroPlugin::Invalido(_))
        ));
    }
}
