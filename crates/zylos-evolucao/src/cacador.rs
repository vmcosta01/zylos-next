//! Trilha D, PR 2: o caçador noturno de falhas (D.3 a D.6, requisitos O1, O3, O4 e O7 do córtex).
//!
//! Toda noite um modelo (o caçador) lê um crate que tem testes e aponta falhas, cada uma com
//! um teste que a mostra. Um modelo de **outra família** (o juiz) confere cada achado. Regras:
//!
//! - **O1.** Juiz e caçador da mesma família: a caçada nem começa ([`ConfigCacada::validar`]).
//!   O juiz responde numa linha só, `VEREDITO-ACHADO: CONFIRMA <hash>` ou
//!   `VEREDITO-ACHADO: REFUTA <hash>`, presa ao hash do achado ([`ler_veredito`]). Achado mal
//!   formado cai sozinho, sem derrubar os outros ([`ler_achados`]). Só crates com testes
//!   ([`crates_com_testes`]). Noite sem caçada fica gravada como falha, com o motivo.
//! - **O3.** A mesma assinatura de erro duas vezes para a caçada ([`Repeticoes`]).
//! - **O4.** O relatório lista o que não rodou e por quê ([`NaoRodou`]), não só "deu certo".
//! - **O7.** O que o caçador afirma ("o arquivo existe", "a linha diz isso", "compila") é
//!   conferido no disco e com `cargo check` antes de gastar o juiz ([`conferir_afirmacoes`]).
//!
//! Achado confirmado vira uma proposta de PR rascunho em `estado/cacador/propostas/<hash>/`
//! (teste novo + explicação). Quem abre o PR é a trilha D (PR 3); aqui só se grava a proposta.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_agente::Cerebro;
use zylos_pensar::conversa::Mensagem;

use crate::evolucao::Pastas;

/// Pasta dos relatórios e propostas do caçador.
pub fn pasta_do_cacador(p: &Pastas) -> PathBuf {
    p.estado.join("cacador")
}

/// Família de um modelo, pelo id (`claude-sonnet-5-5` → `anthropic`, `z-ai/glm-5.3[1m]` →
/// `glm`). Id desconhecido devolve o próprio id sem prefixo de dono, em minúsculas.
pub fn familia_do_modelo(id: &str) -> String {
    todo!("T1: {id}")
}

/// Configuração de uma noite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigCacada {
    pub modelo_cacador: String,
    pub modelo_juiz: String,
    /// Quantos crates caçar por noite (os mais antigos sem caçada primeiro).
    pub crates_por_noite: usize,
    /// Quantos achados no máximo por crate vão ao juiz.
    pub achados_por_crate: usize,
}

impl Default for ConfigCacada {
    fn default() -> Self {
        Self {
            modelo_cacador: "claude-sonnet-5-5".into(),
            modelo_juiz: "gpt-6-astra".into(),
            crates_por_noite: 3,
            achados_por_crate: 5,
        }
    }
}

impl ConfigCacada {
    /// O1: recusa juiz da mesma família do caçador, e zeros em `crates_por_noite` ou
    /// `achados_por_crate`.
    pub fn validar(&self) -> Result<(), String> {
        todo!("T1")
    }
}

/// Crates da raiz do repositório (`crates/*` e `apps/*`) que têm testes: pasta `tests/` com
/// algum `.rs`, ou `#[test]`/`#[tokio::test]` em algum `.rs` de `src/`. Devolve caminhos
/// relativos (`crates/zylos-evolucao`), em ordem.
pub fn crates_com_testes(raiz: &Path) -> Vec<String> {
    todo!("T5: {}", raiz.display())
}

/// Uma coisa que o caçador afirma e que dá para conferir sem modelo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Afirmacao {
    /// O arquivo (relativo à raiz) existe.
    ArquivoExiste { arquivo: String },
    /// A linha `linha` (a partir de 1) do arquivo contém `trecho`.
    LinhaContem {
        arquivo: String,
        linha: usize,
        trecho: String,
    },
    /// O crate compila (`cargo check -p <crate>`).
    Compila { crate_: String },
}

/// Um achado do caçador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Achado {
    /// Caminho do crate (`crates/zylos-x`).
    pub crate_: String,
    pub arquivo: String,
    pub linha: usize,
    /// O que está errado, em uma ou duas frases.
    pub descricao: String,
    /// Um teste Rust novo que falha hoje e passa com a correção.
    pub teste: String,
    #[serde(default)]
    pub afirmacoes: Vec<Afirmacao>,
}

impl Achado {
    /// sha256 (hex, 64 caracteres) de crate, arquivo, linha, descrição e teste, separados por
    /// byte zero. As afirmações não entram.
    pub fn hash(&self) -> String {
        todo!("T3")
    }
}

/// Por que um item da resposta do caçador foi descartado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Descartado {
    /// Posição do item na lista (a partir de 0).
    pub posicao: usize,
    pub motivo: String,
}

/// Lê a resposta do caçador: uma lista JSON de achados, talvez dentro de um bloco ```json.
/// Cada item mal formado (JSON que não vira [`Achado`], campo de texto vazio, linha 0, crate
/// diferente de `crate_esperado`, arquivo fora do crate, teste sem `#[test]`) cai sozinho em
/// `Descartado`; os bons seguem. Resposta sem lista nenhuma = `Err`.
pub fn ler_achados(
    texto: &str,
    crate_esperado: &str,
) -> Result<(Vec<Achado>, Vec<Descartado>), String> {
    todo!("T3: {texto} {crate_esperado}")
}

/// O veredito do juiz sobre um achado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Veredito {
    Confirma,
    Refuta,
}

/// Lê o veredito: tem de haver **exatamente uma** linha que, sem espaços nas pontas, seja
/// `VEREDITO-ACHADO: CONFIRMA <hash>` ou `VEREDITO-ACHADO: REFUTA <hash>`, com `<hash>` igual
/// a `hash_esperado`. Zero linhas, duas ou mais, palavra diferente ou hash de outro achado =
/// `Err` com o motivo (o achado conta como sem veredito, nunca como confirmado).
pub fn ler_veredito(texto: &str, hash_esperado: &str) -> Result<Veredito, String> {
    todo!("T2: {texto} {hash_esperado}")
}

/// Quem roda `cargo check`. No teste, um falso.
pub trait Checador: Send + Sync {
    /// `Ok(())` se compila; `Err(saída)` se não.
    fn cargo_check(&self, raiz: &Path, crate_: &str) -> Result<(), String>;
}

/// O checador de verdade: `cargo check -p <nome do pacote> --quiet` na raiz.
pub struct CargoDeVerdade;

impl Checador for CargoDeVerdade {
    fn cargo_check(&self, raiz: &Path, crate_: &str) -> Result<(), String> {
        todo!("T4: {} {crate_}", raiz.display())
    }
}

/// O7: confere as afirmações do achado no disco e com o checador. Também confere sempre que
/// `achado.arquivo` existe e tem pelo menos `achado.linha` linhas. Caminho com `..` ou
/// absoluto é recusado. Devolve a primeira afirmação falsa como `Err`.
pub fn conferir_afirmacoes(
    raiz: &Path,
    achado: &Achado,
    checador: &dyn Checador,
) -> Result<(), String> {
    todo!(
        "T4: {} {achado:?} {}",
        raiz.display(),
        checador as *const _ as *const () as usize
    )
}

/// O3: guarda as assinaturas de erro da noite. A segunda vez da mesma assinatura manda parar.
#[derive(Debug, Default, Clone)]
pub struct Repeticoes {
    vistas: BTreeMap<String, u32>,
}

impl Repeticoes {
    /// Normaliza a mensagem (minúsculas, dígitos viram `#`, espaços juntados) e conta.
    /// Devolve `true` se a caçada deve parar (segunda vez da mesma assinatura).
    pub fn registrar(&mut self, erro: &str) -> bool {
        todo!("T5: {erro} {:?}", self.vistas)
    }
}

/// Uma etapa que não rodou (O4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NaoRodou {
    /// `crate:<caminho>`, `juiz:<hash>`, `check:<crate>` etc.
    pub etapa: String,
    pub motivo: String,
}

/// Um achado e o que aconteceu com ele.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AchadoJulgado {
    pub hash: String,
    pub achado: Achado,
    /// `None` = sem veredito (juiz falhou ou respondeu fora do formato).
    pub veredito: Option<Veredito>,
}

/// O relatório de uma noite, gravado em `estado/cacador/<dia>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelatorioCacada {
    pub dia: NaiveDate,
    /// `false` = a noite não caçou; `motivo` diz por quê.
    pub cacou: bool,
    pub motivo: Option<String>,
    pub modelo_cacador: String,
    pub modelo_juiz: String,
    pub crates: Vec<String>,
    pub julgados: Vec<AchadoJulgado>,
    pub descartados: Vec<NaoRodou>,
    pub nao_rodou: Vec<NaoRodou>,
    /// A caçada parou por erro repetido (O3).
    pub parou_por_repeticao: bool,
}

impl RelatorioCacada {
    /// Relatório de noite sem caçada.
    pub fn sem_cacada(dia: NaiveDate, cfg: &ConfigCacada, motivo: impl Into<String>) -> Self {
        Self {
            dia,
            cacou: false,
            motivo: Some(motivo.into()),
            modelo_cacador: cfg.modelo_cacador.clone(),
            modelo_juiz: cfg.modelo_juiz.clone(),
            crates: vec![],
            julgados: vec![],
            descartados: vec![],
            nao_rodou: vec![],
            parou_por_repeticao: false,
        }
    }

    pub fn confirmados(&self) -> impl Iterator<Item = &AchadoJulgado> {
        self.julgados
            .iter()
            .filter(|j| j.veredito == Some(Veredito::Confirma))
    }

    /// Uma linha para o resumo diário. Noite sem caçada começa com "FALHA:".
    pub fn linha_de_resumo(&self) -> String {
        todo!("T5")
    }
}

/// Grava o relatório em `estado/cacador/<dia>.json`.
pub fn gravar_relatorio(p: &Pastas, r: &RelatorioCacada) -> Result<PathBuf, String> {
    let pasta = pasta_do_cacador(p);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    let c = pasta.join(format!("{}.json", r.dia));
    let json = serde_json::to_string_pretty(r).map_err(|e| e.to_string())?;
    std::fs::write(&c, json).map_err(|e| format!("{}: {e}", c.display()))?;
    Ok(c)
}

/// Lê o relatório do dia; `None` se não há.
pub fn ler_relatorio(p: &Pastas, dia: NaiveDate) -> Option<RelatorioCacada> {
    let c = pasta_do_cacador(p).join(format!("{dia}.json"));
    serde_json::from_str(&std::fs::read_to_string(c).ok()?).ok()
}

/// Situação de uma noite para o resumo: sem relatório também é falha ("o caçador não rodou").
pub fn situacao_da_noite(p: &Pastas, dia: NaiveDate) -> String {
    match ler_relatorio(p, dia) {
        Some(r) => r.linha_de_resumo(),
        None => format!("FALHA: o caçador não rodou na noite de {dia} (nenhum relatório)"),
    }
}

/// Grava a proposta de PR de um achado confirmado em `estado/cacador/propostas/<hash>/`:
/// `achado.json` e `teste.rs`. Devolve a pasta.
pub fn gravar_proposta(p: &Pastas, j: &AchadoJulgado) -> Result<PathBuf, String> {
    let pasta = pasta_do_cacador(p).join("propostas").join(&j.hash);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    let json = serde_json::to_string_pretty(j).map_err(|e| e.to_string())?;
    std::fs::write(pasta.join("achado.json"), json).map_err(|e| e.to_string())?;
    std::fs::write(pasta.join("teste.rs"), &j.achado.teste).map_err(|e| e.to_string())?;
    Ok(pasta)
}

/// Instrução de sistema do caçador.
pub const SISTEMA_CACADOR: &str = "Você caça falhas reais em código Rust. Leia o crate abaixo e \
devolva SÓ uma lista JSON de achados. Cada achado: {\"crate_\": caminho do crate, \"arquivo\": \
caminho relativo à raiz do repositório, \"linha\": número, \"descricao\": o erro em uma ou duas \
frases, \"teste\": um teste Rust novo com #[test] que falha hoje e passa com a correção, \
\"afirmacoes\": [{\"tipo\":\"arquivo_existe\",\"arquivo\":...} | {\"tipo\":\"linha_contem\",\
\"arquivo\":...,\"linha\":n,\"trecho\":...} | {\"tipo\":\"compila\",\"crate_\":...}]}. \
Nada de estilo, nomes ou opinião: só comportamento errado que um teste mostra. Sem achado, \
devolva [].";

/// Instrução de sistema do juiz.
pub const SISTEMA_JUIZ: &str = "Você confere um achado de falha em código Rust. Leia o trecho e o \
teste. Pense o quanto precisar, mas termine com UMA linha exatamente assim: \
`VEREDITO-ACHADO: CONFIRMA <hash>` se o teste falha hoje por causa do erro descrito e o erro é \
real, ou `VEREDITO-ACHADO: REFUTA <hash>` se não. Use o hash dado. Nenhuma outra linha pode \
começar com VEREDITO-ACHADO.";

/// Texto que vai ao caçador: o código do crate (arquivos `.rs` de `src/`, com caminho e
/// número de linha), cortado em `limite` bytes.
pub fn texto_do_crate(raiz: &Path, crate_: &str, limite: usize) -> Result<String, String> {
    todo!("T6: {} {crate_} {limite}", raiz.display())
}

/// Texto que vai ao juiz: hash, achado em JSON e as 40 linhas em volta de `achado.linha`.
pub fn texto_para_juiz(raiz: &Path, hash: &str, achado: &Achado) -> Result<String, String> {
    todo!("T6: {} {hash} {achado:?}", raiz.display())
}

/// Uma noite de caçada. Nunca devolve erro: tudo vira relatório (gravado pelo chamador).
///
/// 1. `cfg.validar()`; falhou = `sem_cacada`.
/// 2. `crates_com_testes(raiz)`; nenhum = `sem_cacada`. Pega os `crates_por_noite` primeiros
///    de `ordem` (o chamador ordena pelos menos caçados).
/// 3. Para cada crate: `texto_do_crate` → caçador → `ler_achados`. Erro do modelo ou do texto
///    vai para `nao_rodou` e para [`Repeticoes`]; repetição = para tudo.
/// 4. Para cada achado (até `achados_por_crate`): `conferir_afirmacoes`; falsa = descartado
///    com motivo. Verdadeira = juiz → `ler_veredito`; erro = `veredito: None` e `nao_rodou`.
/// 5. `cacou = true` se pelo menos um crate foi lido pelo caçador sem erro.
pub async fn cacar(
    dia: NaiveDate,
    cfg: &ConfigCacada,
    raiz: &Path,
    ordem: &[String],
    cacador: &dyn Cerebro,
    juiz: &dyn Cerebro,
    checador: &dyn Checador,
) -> RelatorioCacada {
    let _ = (
        dia,
        cfg,
        raiz,
        ordem,
        cacador,
        juiz,
        checador,
        Mensagem::usuario(String::new()),
    );
    let _ = Sha256::new();
    todo!("T6")
}
