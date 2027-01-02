//! # zylos-evolucao — o zylos aprende sozinho (F33, trilha A)
//!
//! - [`conhecimento`]: repositório git em `~/.zylos/conhecimento/`, em camadas (bruto, wiki,
//!   memória, skills, arquivo); cada mudança é um commit e uma entrada no livro de evidências.
//! - [`autonomia`]: níveis 0 (observa), 1 (sozinho com resumo), 2 (pede) e o piso (nunca).
//! - [`orcamento`]: teto diário (US$ 0,30), por reserva; ao bater o teto a evolução para e avisa.
//! - [`curador`]: curador ocioso de skills com contadores `usos` e `vistas`; arquiva, nunca apaga.
//! - [`desvio`]: compara o plano com o código (F50.8): função citada que não existe, atalho
//!   (`todo!`, simulação) e leitura estrita do que o modelo apontar.
//! - [`revisor`] e [`memoria`]: revisores de memória e de skills depois de cada conversa e o
//!   trecho de memória que entra no começo da próxima.
//! - [`pesquisador`]: pauta do que o bot não soube e pesquisa na web quando ocioso (33.6).
//! - [`portao`]: portão 33.4 = laço da 34.18 (um módulo por vez, zero regressão no conhecido e no separado).
//! - [`minerador`]: falha real repetida vira caso hermético (34.2), conhecido ou separado (33.5).
//! - F36 (lições do harness2): [`seletor`] (36.1), [`isolamento`] (36.3), [`contabilidade`]
//!   (36.6); juiz que falha não pune o candidato (36.2, em [`portao`]); teto por laço (36.5,
//!   [`OrcamentoLaco`]).
//! - [`trilha_d`]: selo do conjunto separado (O6) e revisão isolada de teste editado (O2).
//! - [`resumo`]: resumo diário do que mudou sozinho.
//! - [`evolucao`]: a porta única ([`Evolucao::propor`]) que liga tudo isso.
//! - [`experimento`]: laço noturno de experimentos (F43.14/43.15): alvo medido por comando selado, uma tentativa por vez, mantém só o que melhora a nota.
//!
//! # Examples
//! ```no_run
//! # async fn exemplo() -> Result<(), zylos_evolucao::ErroEvolucao> {
//! use std::sync::Arc;
//! use zylos_evolucao::{Acao, Escrita, Evolucao, LivroEmMemoria, Mudanca, Origem, Pastas, Politica};
//! let ev = Evolucao::abrir(
//!     Pastas::na_casa(std::path::Path::new("/home/ana/.zylos")),
//!     Politica::default(),
//!     Arc::new(LivroEmMemoria::default()),
//! )?;
//! let d = ev
//!     .propor(
//!         Acao::MemoriaPropria,
//!         Mudanca {
//!             origem: Origem::automatica("revisor-memoria"),
//!             motivo: "Ana prefere respostas curtas".into(),
//!             acao: None,
//!             escritas: vec![Escrita::texto("memoria/preferencias.md", "- respostas curtas\n")],
//!         },
//!     )
//!     .await?;
//! # let _ = d;
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

pub mod aceitacao;
pub mod agregacao;
pub mod amostra_rastros;
pub mod anti_sorte;
mod arquivo;
pub mod autonomia;
pub mod cacador;
pub mod caderno;
pub mod casos_auto;
pub mod conhecimento;
pub mod contabilidade;
pub mod copia_segura;
pub mod cota;
pub mod curador;
pub mod decisor;
pub mod decisor_versoes;
pub mod desvio;
pub mod ensaios_da_falha;
mod erro;
pub mod estado_mantido;
pub mod evolucao;
pub mod experimento;
pub mod falhas;
pub mod faltou;
pub mod indice_padroes;
pub mod isolamento;
pub mod laco;
pub mod licoes;
pub mod linha_base;
pub mod lote_plateau;
pub mod manutencao_wiki;
pub mod melhorias;
pub mod memoria;
pub mod minerador;
pub mod modos;
pub mod motor;
pub mod nota_mudanca;
pub mod orcamento;
pub mod orquestrador;
pub mod patch_wiki;
pub mod pesquisador;
pub mod portao;
pub mod proponente;
pub mod propositor_leitor;
pub mod refletor;
pub mod regras_com_prova;
pub mod regras_vigor;
pub mod resumo;
pub mod retomada;
pub mod revisor;
pub mod seletor;
pub mod sessoes_externas;
pub mod superficie;
pub mod tipo_memoria;
pub mod trilha_d;
pub mod vetos;

pub use autonomia::{Acao, Decisao, Exigencia, Nivel, Politica};
pub use conhecimento::{Commit, Conhecimento, Conteudo, Escrita, MetaCommit, Mudanca, Origem};
pub use erro::{ErroEvolucao, Resultado};
pub use evolucao::{
    Desfecho, EstadoProposta, Evolucao, LivroEmMemoria, LivroEvolucao, Pastas, Proposta,
    RegistroEvolucao, TIPO_EVIDENCIA,
};
pub use motor::Motor;
pub use orcamento::{
    custo_usd, OrcamentoDiario, OrcamentoLaco, Reserva, Situacao, TETO_PADRAO_USD,
};
pub use resumo::ResumoDiario;
pub use revisor::{Conversa, Fala, Revisor, Sinal, Tarifa};
