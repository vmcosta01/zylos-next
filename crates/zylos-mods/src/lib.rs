//! Crate de mods do zylos: lê e valida o `mod.toml` de cada mod.
//!
//! Um mod é uma pasta com um arquivo `mod.toml` e um componente wasm (`mod.wasm` por padrão).
//! O `mod.toml` declara:
//! - a versão da interface (`api`) que o mod espera do zylos;
//! - identidade (`nome`, `versao`, `autor`, `descricao`);
//! - permissões pedidas (`rede`, `ler`, `estado`, `tela`, `comandos`, `ferramentas`, `memoria_mb`);
//! - recursos extras levados junto (`skills`, `subagentes`, `mcp`, `temas`, `estilos`);
//! - ganchos em eventos do ciclo de vida (`gancho`).
//!
//! Este crate só trata do pacote. A execução do wasm e a caixa de areia ficam em outro lugar.

pub mod aprovacao;
pub mod caixa;
pub mod gerente;
pub mod pacote;

pub use aprovacao::{
    conferir_assinatura, conferir_tudo, Aprovacoes, Aprovado, ErroConfianca, Situacao,
};

pub use caixa::{CaixaMod, ClienteHttp, Contexto, ErroMod, EstadoMod, SemRede};

pub use gerente::{
    validar_pasta, Escopo, Gerente, GerenteCompartilhado, InfoMod, Opcoes, Relatorio,
};
pub use pacote::{ler_pacote, ler_pasta, ErroPacote, Pacote, Permissoes, API_ATUAL};
