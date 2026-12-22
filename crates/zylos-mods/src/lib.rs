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

#![forbid(unsafe_code)]

pub mod aprovacao;
pub mod caixa;
pub mod catalogo;
pub mod criar;
pub mod fontes;
pub mod gerente;
pub mod pacote;
pub mod recursos;
pub mod tela;

pub use aprovacao::{
    conferir_assinatura, conferir_tudo, Aprovacoes, Aprovado, ErroConfianca, Situacao,
};

pub use caixa::{
    conferir_cabecalhos, CaixaMod, ClienteHttp, Contexto, ErroMod, EstadoMod, SemRede,
};

pub use gerente::{
    desligados, gravar_desligados, nativo_ligado, nativos, validar_pasta, ComandoInfo, Escopo,
    EstiloMod, FerramentaInfo, Gerente, GerenteCompartilhado, GerenteFixo, InfoMod, Nativo, Opcoes,
    Relatorio, StatusMod, TelaMod, TemaMod, ARQUIVO_DESLIGADOS, NATIVOS,
};
pub use pacote::{
    ler_pacote, ler_pasta, ComandoMod, ErroPacote, FerramentaMod, Pacote, Permissoes, API_ATUAL,
};
