//! # zylos-egress
//!
//! Verificador de egress — detecta PII, secrets e dados sensíveis
//! antes de enviar mensagens para destinos externos.
//!
//! ## Propósito
//! Prevenir vazamento de dados sensíveis (emails, telefones, CPF/CNPJ,
//! cartões de crédito, API keys, passwords) verificando texto no frontend
//! antes do envio e no backend como segunda linha de defesa.
//!
//! ## Arquitetura
//! - `schema`: tipos de dados (SensitiveCategory, SensitiveFinding, EgressCheckResult, EgressRule)
//! - `checker`: engine de detecção com patterns built-in + regras customizáveis
//! - `cerca`: cerca o conteúdo não confiável com marcador aleatório por chamada (F32.1)
//! - `saida`, `mitm`, `proxy_saida`: proxy de saída que troca marcador por chave só nos hosts
//!   que a política manda injetar, com log por versão da política (F56.12)
//! - `sistema`: regras que dependem do sistema operacional, com o sistema como parâmetro (F59.8)
//! - `tela`: limpa texto de modelo/ferramenta para a tela (ANSI, controles, bidi; F58.5)
//! - `varredura`: varre os argumentos JSON de uma chamada de ferramenta (usado pelo laço do agente)
//! - `sigilo`: número de processo (CNJ) e menção a segredo de justiça, com a política de avisar ou
//!   bloquear antes de o texto sair da máquina (F64.3)
//!
//! ## API Endpoints
//! | Method | Path | Description |
//! |--------|------|-------------|
//! | POST | /api/v1/egress/check | Verifica texto e retorna findings + versão redigida |
//! | GET | /api/v1/egress/rules | Lista regras customizadas |
//! | POST | /api/v1/egress/rules | Cria regra customizada |
//! | DELETE | /api/v1/egress/rules/:id | Remove regra |
//!
//! ## Related Documents
//! - Playbook: [pb-egress-rules-management.md](../../playbooks/pb-egress-rules-management.md)
//! - Runbook: [rb-zylos-egress.md](../../runbooks/rb-zylos-egress.md)
//! - POP: [pop-egress-false-positive.md](../../playbooks/pop-egress-false-positive.md)
//! - SOAR: [soar-egress-block-response.md](../../docs/soar/soar-egress-block-response.md)

#![forbid(unsafe_code)]

pub mod abrir_seguro;
pub mod ambiente_filho;
pub mod anonimizar;
pub mod cerca;
pub mod checker;
pub mod injecao;
pub mod jsonl;
pub mod mascara;
pub mod mitm;
pub mod negacao;
pub mod pessoal;
pub mod processo;
pub mod programa_fixo;
pub mod proxy_saida;
pub mod publicar;
pub mod recibo;
pub mod redator_fluxo;
pub mod relatorio;
pub mod reservado;
pub mod saida;
pub mod schema;
pub mod sigilo;
pub mod sistema;
pub mod tela;
pub mod varredura;

pub use checker::EgressChecker;
pub use schema::*;
