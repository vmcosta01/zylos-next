//! Motor de inferência próprio do nosso Qwen4-35B-A3B (Fase 3 do plano
//! `docs/motor-local/plano-qwen4-conselho-2026-12-23.md`; tarefas em
//! `docs/motor-local/f81-fase3-tarefas.md`).
//! - [`gguf`]: leitor de GGUF v3 por posição no arquivo, sem carregar os tensores.
//! - [`armario`]: arquivo de especialistas com manifesto, SHA-256 e gravação segura (68.4 + 81.8).
//! - [`passada`]: matrizes em Q4_K e a passada em 4 bits conferida contra o gabarito (tarefa 7).

#![deny(unsafe_code)]

pub mod acelerador;
pub mod adiante;
pub mod adivinho;
pub mod armario;
pub mod atencao;
pub mod blocos;
pub mod cache;
pub mod carregador;
pub mod conta_rapida;
pub mod conversas;
pub mod cronometro;
mod desgaste;
mod equipe;
pub mod especular;
pub mod feixe;
pub mod fila;
pub mod foto;
pub mod fusao_ple;
pub mod gdn;
pub mod gguf;
pub mod guarda;
pub mod hiperconexoes;
pub mod http;
pub mod indexador;
pub mod lamq;
pub mod leitura;
pub mod linear;
pub mod lote;
pub mod mapa;
pub mod medidor;
pub mod memoria_livre;
pub mod moe;
pub mod montagem;
pub mod paginas;
pub mod paralelo;
pub mod passada;
pub mod perfil;
pub mod placa;
#[cfg(feature = "cuda")]
pub mod placa_cuda;
#[cfg(target_arch = "x86_64")]
mod prebusca;
pub mod prefixo;
pub mod produto;
pub mod produto_bf16;
pub mod produto_k;
pub mod produto_k2;
pub mod quant;
pub mod rascunho;
pub mod rodizio;
pub mod servidor;
pub mod sob_demanda;
pub mod tabela_ple;
pub mod tokenizador;
pub mod trava;
pub mod tronco;
mod unicode_letras;
pub mod varias;
pub mod vigia;
