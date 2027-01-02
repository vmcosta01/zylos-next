//! Rotinas jurídicas do zylos (F64).
//!
//! - [`djen`]: o monitor do Diário de Justiça Eletrônico (lógica pura; a consulta fica no
//!   `zylos djen`); [`prazo_teor`], [`prazo_escrito`] e [`ordem_teor`]: o prazo escrito na
//!   intimação, o prazo da lei para o que ela pede e as contas possíveis.
//! - [`protocolo`]: a conferência antes de protocolar, conforme o tipo da peça.
//! - [`ato`]: o arco do ato judicial (portão do magistrado, cobertura das teses, ancoragem,
//!   citações e voz) e o manifesto do que falta; [`voz`]: marcas de texto de máquina.
//! - [`banca`]: a banca de processos fictícios com gabarito, que mede as respostas de um modelo.
//! - [`exner`]: do grafo de argumentos ao .docx, com o certificado do que foi provado.
//! - [`audiencia`]: a transcrição de audiência com o whisper.cpp local (marca o que revisar).
//! - [`caso`]: o caso como grafo (declarações, contradições, quem sabia de quê e desde quando).
//! - [`autos`]: separa os autos do PJe e do eproc em peças e classifica as remissões internas.
//! - [`cobertura`] e [`roteiro_leitura`]: que peças a resposta usou, leu ou deixou de ler, e a
//!   ordem de leitura dos autos.
//! - [`mni`]: a consulta de processo do PJe pelo serviço oficial (o envelope e a leitura).
//! - [`honorarios`]: contratos de honorários, horas, faturas e pagamentos, em centavos.
//! - [`prova`]: prova da leitura (normalização, tokens críticos, recortes) e sinais de revisão
//!   nos bytes do PDF.
//! - A conferência de citações: dado um texto (peça, minuta, resposta de modelo),
//!   acha cada citação de lei ou súmula e confere contra um acervo local de normas em JSONL.
//!
//! - ✅ **confirmada**: o artigo existe no acervo. Só isso: não prova que a frase ao redor diz o
//!   que o artigo diz. Isso é com [`frase_fiel`], por outro modelo; [`lei_citada`] dá o texto
//!   do artigo a quem vai escrever.
//! - 🔴 **inexistente**: a norma está no acervo, completa, e o artigo não existe nela.
//! - ⚠️ **fora do corpus**: não dá para afirmar nem negar. Na dúvida, é sempre ⚠️.
//!
//! Tudo é determinístico: sem modelo, sem rede. O acervo é só lido, nunca escrito.
//!
//! # Examples
//!
//! ```
//! use zylos_juridico::{Acervo, verificar};
//!
//! let acervo = Acervo::de_memoria(vec![("codigo-civil", vec![("186", "Aquele que, por ação...")])]);
//! let r = verificar("Nos termos do art. 186 do Código Civil.", &acervo);
//! assert_eq!(r.confirmadas, 1);
//! ```

pub mod acervo_ctresb;
pub mod apoio;
pub mod ato;
pub use zylos_gravacao::transcricao as audiencia;
pub mod autos;
pub mod aviso_cliente;
pub mod banca;
pub mod calendario;
pub mod calendario_tribunal;
pub mod caso;
pub mod cnj;
pub mod cobertura;
pub mod comportamento;
pub mod conferencia_pje;
pub mod conflito;
pub mod contraditorio;
pub mod contrato_assinado;
pub mod datajud;
pub mod dispositivo;
pub mod divisao;
pub mod djen;
pub mod djen_parte;
pub mod estrategia;
pub mod exner;
pub mod extrair;
pub mod feriados_municipais;
pub mod feriados_tjes;
pub mod fichas;
pub mod frase_fiel;
pub mod frentes;
pub mod guarda;
pub mod hashes;
pub mod honorarios;
pub mod impacto;
pub mod importar;
pub mod indice;
pub mod indice_autos;
pub mod lei_citada;
pub mod limites_pje;
pub mod mapa_autos;
pub mod mni;
pub mod movimentacoes;
pub mod nfse;
pub mod normas;
pub mod normas_levantadas;
pub mod ordem_teor;
pub mod painel_dia;
pub mod pasta_protocolo;
pub mod prazo_escrito;
pub mod prazo_teor;
pub mod prescricao;
pub mod prescricao_regras;
pub mod prosa;
pub mod protocolo;
pub mod prova;
pub mod publicidade;
pub mod recibo_pje;
pub mod roteiro_leitura;
pub mod roteiro_pje;
pub mod tabela_autos;
pub mod tabela_html;
pub mod tela_pje;
pub mod tjes;
pub mod vencidas;
pub mod verificar;
pub mod vigencia;
pub mod voz;

pub use extrair::{extrair_citacoes, mencoes_nao_classificadas, Citacao, Tipo};
pub use verificar::{relatorio_texto, verificar, Acervo, ErroAcervo, Relatorio, Veredito};
