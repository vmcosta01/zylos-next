//! Testes de ponta a ponta do zylos-next.
//!
//! Cada cenário sobe o gateway de verdade (no próprio processo) com um provedor
//! falso e percorre a API HTTP como um cliente faria.
//!
//! Os 20 cenários antigos (E.2.1 a E.2.20) e o "benchmark final" foram removidos
//! no F13 do plano 100% (`docs/PLANO-100.md`): ficavam marcados `#[ignore]` e
//! chamavam rotas que não existem no gateway (`/api/v1/hitl/*`, `/api/v1/tasks`,
//! `/api/v1/sandbox/*/execute`...), ou seja, nunca testavam nada. O que eles
//! prometiam é coberto pelas fases do plano: aprovação (F15), sandbox (F17),
//! SOAR (F21), memória (F22) e durabilidade (F13.8, testes de caos).
//!
//! Rodar: `cargo test -p zylos-e2e`

#![forbid(unsafe_code)]

/// F12 — Jornadas pela API HTTP: ferramenta, aprovação ao vivo, recusa, cancelamento,
/// reserva, rastreio + documentos, gráfico, delegação, avaliação, fluxo e canal
#[cfg(test)]
mod jornadas;

/// O que as provas com modelo de verdade têm em comum (F104).
pub mod bancada;

/// F25.1l — Repositório de bugs semeados do benchmark do agente de código.
pub mod bugs;

/// F25.1d — Web local (Merovia) do benchmark de pesquisa profunda.
pub mod corpus_pesquisa;

/// F104 — As 20 perguntas com resposta conhecida da prova de pesquisa na web.
pub mod caminho_errado;
pub mod corpus_perguntas;

/// F25.1i — Tarefas e conferência do benchmark de regras do repositório.
pub mod regras_repo;

/// 104.5 — Tarefas em sequência no mesmo projeto.
pub mod sequencias;
