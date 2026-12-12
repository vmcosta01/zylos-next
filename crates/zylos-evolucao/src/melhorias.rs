//! Trilha D, PR 3 (D.7 a D.10): a lista de melhorias e as travas antes de o zylos abrir um PR
//! com uma mudança no próprio código.
//!
//! - **D.8, lista de melhorias.** [`Backlog`] em `estado/trilha-d/melhorias.json`, alimentada
//!   pelo caçador ([`Backlog::alimentar_do_cacador`]), pelo minerador e pela pauta. Ordem por dor.
//! - **Limites aprovados (02/12).** [`pode_abrir`]: no máximo 3 PRs da trilha abertos, só 1 deles
//!   com função grande, US$ 2 por dia, e nunca cofre, permissões, aprovações ou tetos de gasto
//!   ([`caminho_proibido`]).
//! - **D.10, função grande.** Começa como uma ideia de 3 linhas ([`Ideia`]) que o Victor aprova
//!   antes de construir.
//! - **D.9, tela nova.** PR que mexe em tela precisa das 8 capturas ([`capturas_faltando`]).
//! - **D.7 (O5).** Sai de rascunho só com 3 revisões limpas de pelo menos 2 famílias de modelo,
//!   todas no commit atual ([`pode_sair_de_rascunho`]).

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::Digest;

use crate::evolucao::Pastas;

/// Teto de gasto por dia da trilha D, em dólares (aprovado em 02/12).
pub const TETO_DIA_USD: f64 = 2.0;
/// PRs da trilha abertos ao mesmo tempo.
pub const MAX_PRS_ABERTOS: usize = 3;
/// Dos abertos, quantos podem ser função grande.
pub const MAX_GRANDES: usize = 1;
/// Revisões limpas para sair de rascunho (O5).
pub const REVISOES_LIMPAS: usize = 3;
/// Famílias de modelo diferentes entre essas revisões (O5).
pub const FAMILIAS_MINIMAS: usize = 2;

/// Melhoria pequena para consertar o teste instável `nome`, que a fila de PRs viu falhar e
/// passar na segunda tentativa `vezes` vezes (54.12). O `id` é estável por nome de teste (16
/// primeiros hexadecimais do sha256 de `instavel:<nome>`), então o mesmo teste não entra duas
/// vezes. Dor `40 + 10 × vezes`, no máximo 90. O arquivo do PR é uma nota em
/// `docs/instaveis/<12 primeiros do id>.md` que diz qual teste é, quantas vezes falhou e pede
/// para achar a causa (não para tirar o teste nem repetir até passar).
pub fn de_teste_instavel(nome: &str, vezes: u32, agora: DateTime<Utc>) -> Melhoria {
    let nome = nome.trim();
    // hexadecimal é ASCII: cortar por byte é seguro.
    let mut id = hex::encode(sha2::Sha256::digest(format!("instavel:{nome}").as_bytes()));
    id.truncate(16);
    let curto = id[..12].to_string();
    let nota = format!(
        "# Teste instável: `{nome}`\n\n\
         A fila de PRs viu este teste falhar e passar na segunda tentativa {vezes} vezes.\n\n\
         O que fazer: achar a causa (tempo, ordem, porta, arquivo compartilhado, relógio) e \
         corrigir o teste ou o código. Não vale apagar, ignorar nem repetir o teste até passar.\n"
    );
    Melhoria {
        id,
        fonte: Fonte::FilaDePrs,
        titulo: format!("Consertar o teste instável {nome}"),
        descricao: format!(
            "o teste {nome} falhou e passou na segunda tentativa {vezes} vezes na fila de PRs"
        ),
        dor: 10u32.saturating_mul(vezes).saturating_add(40).min(90),
        tamanho: Tamanho::Pequena,
        ideia: None,
        situacao: Situacao::Aberta,
        criada: agora,
        arquivos: vec![(format!("docs/instaveis/{curto}.md"), nota)],
    }
}

/// Arquivo da lista.
pub fn caminho_do_backlog(p: &Pastas) -> PathBuf {
    p.estado.join("trilha-d").join("melhorias.json")
}

/// De onde veio a melhoria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fonte {
    Cacador,
    Minerador,
    Pauta,
    Pessoa,
    /// A fila de PRs (54.12): o teste que mais falhou e passou na segunda tentativa.
    FilaDePrs,
}

/// Tamanho da mudança.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tamanho {
    /// Correção ou ajuste de tela: vai direto para PR.
    Pequena,
    /// Função nova grande: precisa da ideia aprovada antes.
    Grande,
}

/// Em que pé está a melhoria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Situacao {
    /// Na fila, esperando a vez.
    Aberta,
    /// Grande, esperando o Victor aprovar a ideia.
    EsperaIdeia,
    /// PR aberto com este número.
    EmPr { numero: u64 },
    /// Entrou no master.
    Feita,
    /// Descartada, com o motivo.
    Descartada { motivo: String },
}

/// A ideia de 3 linhas de uma função grande (D.10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ideia {
    pub o_que: String,
    pub por_que: String,
    pub custo: String,
    /// `true` só depois do "sim" do Victor.
    #[serde(default)]
    pub aprovada: bool,
}

impl Ideia {
    /// Cada campo não vazio, de uma linha só (sem `\n`), com no máximo 200 caracteres.
    pub fn validar(&self) -> Result<(), String> {
        for (nome, valor) in [
            ("o quê", &self.o_que),
            ("por quê", &self.por_que),
            ("custo", &self.custo),
        ] {
            if valor.is_empty() {
                return Err(format!("{nome}: vazio"));
            }
            if valor.contains('\n') {
                return Err(format!("{nome}: mais de uma linha"));
            }
            if valor.chars().count() > 200 {
                return Err(format!("{nome}: mais de 200 caracteres"));
            }
        }
        Ok(())
    }

    /// As 3 linhas, como vão para o Victor: "O quê: ...\nPor quê: ...\nCusto: ...".
    pub fn texto(&self) -> String {
        format!(
            "O quê: {}\nPor quê: {}\nCusto: {}",
            self.o_que, self.por_que, self.custo
        )
    }
}

/// Uma melhoria da lista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Melhoria {
    /// Identificador estável: o hash do achado do caçador, ou o da origem.
    pub id: String,
    pub fonte: Fonte,
    pub titulo: String,
    /// O que está errado ou falta, em palavras simples.
    pub descricao: String,
    /// Quanto dói (0 a 100): falhas reais repetidas valem mais.
    pub dor: u32,
    pub tamanho: Tamanho,
    #[serde(default)]
    pub ideia: Option<Ideia>,
    pub situacao: Situacao,
    pub criada: DateTime<Utc>,
    /// Arquivos que a mudança deve criar (caminho relativo à raiz, conteúdo).
    #[serde(default)]
    pub arquivos: Vec<(String, String)>,
}

/// A lista.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Backlog {
    pub itens: Vec<Melhoria>,
}

impl Backlog {
    /// Lê do disco; sem arquivo = lista vazia.
    pub fn ler(p: &Pastas) -> Result<Self, String> {
        let c = caminho_do_backlog(p);
        match std::fs::read_to_string(&c) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| format!("{}: {e}", c.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", c.display())),
        }
    }

    /// Grava no disco (arquivo temporário e troca, para não deixar meio arquivo).
    pub fn gravar(&self, p: &Pastas) -> Result<(), String> {
        let c = caminho_do_backlog(p);
        if let Some(d) = c.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        let tmp = c.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, json).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &c).map_err(|e| format!("{}: {e}", c.display()))
    }

    /// Acrescenta se o `id` ainda não está na lista (em qualquer situação). Melhoria grande
    /// entra como `EsperaIdeia`, a não ser que a ideia já venha aprovada. Devolve `true` se
    /// entrou.
    pub fn adicionar(&mut self, mut m: Melhoria) -> bool {
        if self.itens.iter().any(|j| j.id == m.id) {
            return false;
        }
        let aprovada = m.ideia.as_ref().is_some_and(|i| i.aprovada);
        if m.tamanho == Tamanho::Grande && !aprovada && m.situacao == Situacao::Aberta {
            m.situacao = Situacao::EsperaIdeia;
        }
        self.itens.push(m);
        true
    }

    /// As abertas (prontas para virar PR), da maior dor para a menor; empate: a mais antiga
    /// primeiro, depois o `id`.
    pub fn proximas(&self) -> Vec<&Melhoria> {
        let mut v: Vec<&Melhoria> = self
            .itens
            .iter()
            .filter(|m| m.situacao == Situacao::Aberta)
            .collect();
        v.sort_by(|a, b| {
            b.dor
                .cmp(&a.dor)
                .then(a.criada.cmp(&b.criada))
                .then(a.id.cmp(&b.id))
        });
        v
    }

    /// Lê as propostas do caçador (`estado/cacador/propostas/<hash>/achado.json`, um
    /// `AchadoJulgado`) e acrescenta cada uma como melhoria pequena da fonte `Cacador`, com
    /// dor 60, o teste como arquivo novo em `<crate>/tests/cacador_<8 primeiros do hash>.rs` e
    /// título `Falha em <arquivo>:<linha>`. Devolve quantas entraram. Proposta ilegível é
    /// pulada.
    pub fn alimentar_do_cacador(&mut self, p: &Pastas, agora: DateTime<Utc>) -> usize {
        let propostas = crate::cacador::pasta_do_cacador(p).join("propostas");
        let entradas = match std::fs::read_dir(&propostas) {
            Ok(e) => e,
            Err(_) => return 0,
        };
        let mut entraram = 0;
        for entrada in entradas.flatten() {
            if !entrada.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let caminho = entrada.path().join("achado.json");
            let texto = match std::fs::read_to_string(&caminho) {
                Ok(t) => t,
                Err(_) => continue,
            };
            let julgado: crate::cacador::AchadoJulgado = match serde_json::from_str(&texto) {
                Ok(j) => j,
                Err(_) => continue,
            };
            if julgado.veredito != Some(crate::cacador::Veredito::Confirma) {
                continue;
            }
            // O hash vira nome de pasta e de arquivo: só hexadecimal, como o caçador grava.
            if julgado.hash.is_empty() || !julgado.hash.chars().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            let hash = julgado.hash.clone();
            let fim = 8.min(hash.len());
            let nome_teste = format!(
                "{}/tests/cacador_{}.rs",
                julgado.achado.crate_,
                &hash[..fim]
            );
            let m = Melhoria {
                id: hash,
                fonte: Fonte::Cacador,
                titulo: format!(
                    "Falha em {}:{}",
                    julgado.achado.arquivo, julgado.achado.linha
                ),
                descricao: julgado.achado.descricao,
                dor: 60,
                tamanho: Tamanho::Pequena,
                ideia: None,
                situacao: Situacao::Aberta,
                criada: agora,
                arquivos: vec![(nome_teste, julgado.achado.teste)],
            };
            if self.adicionar(m) {
                entraram += 1;
            }
        }
        entraram
    }

    /// Muda a situação da melhoria `id`. `false` se não existe.
    pub fn marcar(&mut self, id: &str, s: Situacao) -> bool {
        match self.itens.iter_mut().find(|m| m.id == id) {
            Some(m) => {
                m.situacao = s;
                true
            }
            None => false,
        }
    }
}

impl Backlog {
    /// Os PRs da trilha que o backlog acha que estão abertos (`Situacao::EmPr`), com `grande`
    /// = tamanho Grande.
    pub fn prs_abertos(&self) -> Vec<PrAberto> {
        self.itens
            .iter()
            .filter_map(|m| match &m.situacao {
                Situacao::EmPr { numero } => Some(PrAberto {
                    numero: *numero,
                    grande: m.tamanho == Tamanho::Grande,
                }),
                _ => None,
            })
            .collect()
    }

    /// Marca como `Feita` cada item `EmPr { numero }` cujo número não está em `abertos_na_forja`
    /// (o PR foi fechado ou entrou). Devolve quantos mudaram.
    pub fn fechar_os_que_sairam(&mut self, abertos_na_forja: &[u64]) -> usize {
        let mut n = 0;
        for m in &mut self.itens {
            if let Situacao::EmPr { numero } = m.situacao {
                if !abertos_na_forja.contains(&numero) {
                    m.situacao = Situacao::Feita;
                    n += 1;
                }
            }
        }
        n
    }

    /// A primeira de `proximas()` para a qual `pode_abrir(m, &self.prs_abertos(), gasto_hoje_usd,
    /// custo_estimado_usd)` é Ok. `None` se nenhuma.
    pub fn escolher(&self, gasto_hoje_usd: f64, custo_estimado_usd: f64) -> Option<&Melhoria> {
        let abertos = self.prs_abertos();
        self.proximas()
            .into_iter()
            .find(|m| pode_abrir(m, &abertos, gasto_hoje_usd, custo_estimado_usd).is_ok())
    }
}

/// Nome do ramo do PR: `zylos/melhoria-<até 12 primeiros caracteres do id, só [a-z0-9-]>`.
pub fn ramo_da_melhoria(m: &Melhoria) -> String {
    let limpo: String =
        m.id.to_lowercase()
            .chars()
            .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
            .take(12)
            .collect();
    if limpo.is_empty() {
        // Id sem nenhum caractere aceito: um resumo dele, para o ramo nunca sair vazio.
        let resumo = hex::encode(sha2::Sha256::digest(m.id.as_bytes()));
        return format!("zylos/melhoria-{}", &resumo[..12]);
    }
    format!("zylos/melhoria-{limpo}")
}

/// Título do PR: `trilha D: <titulo>` com no máximo 72 caracteres (corta em limite de char e
/// põe `…` no fim quando corta).
pub fn titulo_do_pr(m: &Melhoria) -> String {
    const PREFIXO: &str = "trilha D: ";
    let limite = 72 - PREFIXO.chars().count();
    if m.titulo.chars().count() <= limite {
        format!("{PREFIXO}{}", m.titulo)
    } else {
        let cortado: String = m.titulo.chars().take(limite - 1).collect();
        format!("{PREFIXO}{cortado}…")
    }
}

/// `Some(motivo)` se o caminho é de algo que a trilha D nunca toca: cofre (`zylos-vault`),
/// permissões e aprovações (`zylos-approval`, `zylos-auth`, `permiss`, `aprovac`), tetos de
/// gasto (`orcamento`, `teto`, `limite_gasto`), workflows do CI (`.github/`) e o selo do
/// separado (`heldout`). Compara em minúsculas e com `/`.
pub fn caminho_proibido(caminho: &str) -> Option<String> {
    let normalizado = caminho.replace('\\', "/").to_lowercase();
    let proibidos: [(&str, &str); 10] = [
        ("zylos-vault", "mexe no cofre"),
        ("zylos-approval", "mexe em permissões e aprovações"),
        ("zylos-auth", "mexe em permissões e aprovações"),
        ("permiss", "mexe em permissões e aprovações"),
        ("aprovac", "mexe em permissões e aprovações"),
        ("orcamento", "mexe no teto de gasto"),
        ("teto", "mexe no teto de gasto"),
        ("limite_gasto", "mexe no teto de gasto"),
        (".github/", "mexe nos workflows do CI"),
        ("heldout", "mexe no selo do separado"),
    ];
    for (marca, motivo) in proibidos {
        if normalizado.contains(marca) {
            return Some(motivo.to_string());
        }
    }
    None
}

/// Um PR da trilha D que está aberto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrAberto {
    pub numero: u64,
    pub grande: bool,
}

/// Pode abrir um PR para `m`? Confere, nesta ordem: situação `Aberta`; melhoria grande com
/// ideia aprovada; nenhum arquivo em [`caminho_proibido`]; menos de [`MAX_PRS_ABERTOS`]
/// abertos; se grande, menos de [`MAX_GRANDES`] grandes abertos; `gasto_hoje_usd +
/// custo_estimado_usd <= TETO_DIA_USD`. `Err` diz o primeiro motivo, em português simples.
pub fn pode_abrir(
    m: &Melhoria,
    abertos: &[PrAberto],
    gasto_hoje_usd: f64,
    custo_estimado_usd: f64,
) -> Result<(), String> {
    if m.situacao != Situacao::Aberta {
        return Err("a melhoria não está aberta".to_string());
    }
    if m.tamanho == Tamanho::Grande && !m.ideia.as_ref().map(|i| i.aprovada).unwrap_or(false) {
        return Err("função grande sem a ideia aprovada pelo Victor".to_string());
    }
    for (caminho, _) in &m.arquivos {
        if let Some(motivo) = caminho_proibido(caminho) {
            return Err(format!("mexe em {}: {}", caminho, motivo));
        }
    }
    if abertos.len() >= MAX_PRS_ABERTOS {
        return Err(format!("já há {} PRs da trilha abertos", MAX_PRS_ABERTOS));
    }
    if m.tamanho == Tamanho::Grande && abertos.iter().filter(|p| p.grande).count() >= MAX_GRANDES {
        return Err("já há uma função grande aberta".to_string());
    }
    // Folga de um milionésimo: 1.1 + 0.9 dá 2.0000000000000004 em f64.
    if gasto_hoje_usd + custo_estimado_usd > TETO_DIA_USD + 1e-6 {
        return Err(format!("passaria do teto de US$ {} do dia", TETO_DIA_USD));
    }
    Ok(())
}

/// `true` se o caminho é de tela: `apps/zylos-cockpit/`, `apps/zylos-desktop/` (menos
/// `src-tauri/src/`), arquivos `.css`, `.html` ou de `estilos/`/`temas/`.
pub fn e_tela(caminho: &str) -> bool {
    let c = caminho.replace('\\', "/").to_lowercase();
    if c.starts_with("apps/zylos-cockpit/") {
        return true;
    }
    if c.starts_with("apps/zylos-desktop/") && !c.contains("src-tauri/src/") {
        return true;
    }
    if c.ends_with(".css") || c.ends_with(".html") {
        return true;
    }
    c.split('/').any(|p| p == "estilos" || p == "temas")
}

/// Os 8 nomes de captura exigidos (D.9): `{antes,depois}-{computador,celular}-{claro,escuro}.png`.
pub fn capturas_exigidas() -> Vec<String> {
    let mut v = vec![];
    for quando in ["antes", "depois"] {
        for onde in ["computador", "celular"] {
            for tema in ["claro", "escuro"] {
                v.push(format!("{quando}-{onde}-{tema}.png"));
            }
        }
    }
    v
}

/// D.9: se algum caminho do diff é de tela, devolve as capturas de [`capturas_exigidas`] que
/// não estão em `pasta` como arquivo não vazio. Sem tela no diff = lista vazia.
pub fn capturas_faltando(caminhos: &[String], pasta: &Path) -> Vec<String> {
    if !caminhos.iter().any(|c| e_tela(c)) {
        return vec![];
    }
    let mut faltando = vec![];
    for nome in capturas_exigidas() {
        let arquivo = pasta.join(&nome);
        let ok = match std::fs::metadata(&arquivo) {
            Ok(m) => m.is_file() && m.len() > 0,
            Err(_) => false,
        };
        if !ok {
            faltando.push(nome);
        }
    }
    faltando
}

/// Uma revisão de um PR da trilha (O5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revisao {
    /// Commit revisado.
    pub sha: String,
    /// Id do modelo (a família sai de [`crate::cacador::familia_do_modelo`]).
    pub modelo: String,
    /// `true` = nenhum problema apontado.
    pub limpa: bool,
}

/// O5: pode sair de rascunho no commit `sha_atual`? Só contam revisões desse commit (código
/// mudou = zera). Precisa de pelo menos [`REVISOES_LIMPAS`] limpas, de pelo menos
/// [`FAMILIAS_MINIMAS`] famílias diferentes, e nenhuma revisão desse commit com problema.
/// O mesmo modelo revisando duas vezes conta uma vez só. `Err` diz o que falta.
pub fn pode_sair_de_rascunho(revisoes: &[Revisao], sha_atual: &str) -> Result<(), String> {
    let neste_commit: Vec<&Revisao> = revisoes.iter().filter(|r| r.sha == sha_atual).collect();
    if let Some(r) = neste_commit.iter().find(|r| !r.limpa) {
        return Err(format!(
            "a revisão de {} apontou problema neste commit",
            r.modelo
        ));
    }
    let mut modelos_limpos: Vec<&str> = neste_commit
        .iter()
        .filter(|r| r.limpa)
        .map(|r| r.modelo.as_str())
        .collect();
    modelos_limpos.sort();
    modelos_limpos.dedup();
    let mut familias: Vec<String> = modelos_limpos
        .iter()
        .map(|m| crate::cacador::familia_do_modelo(m))
        .collect();
    familias.sort();
    familias.dedup();
    let faltam_revisoes = REVISOES_LIMPAS.saturating_sub(modelos_limpos.len());
    let faltam_familias = FAMILIAS_MINIMAS.saturating_sub(familias.len());
    if faltam_revisoes > 0 && faltam_familias > 0 {
        Err(format!(
            "faltam {} revisão(ões) limpa(s) e {} família(s) de modelo",
            faltam_revisoes, faltam_familias
        ))
    } else if faltam_revisoes > 0 {
        Err(format!("faltam {} revisão(ões) limpa(s)", faltam_revisoes))
    } else if faltam_familias > 0 {
        Err(format!("faltam {} família(s) de modelo", faltam_familias))
    } else {
        Ok(())
    }
}

/// Corpo do PR em português simples, para o Victor (que não programa): o que estava errado,
/// o que muda para ele, de onde veio, e as travas: "Revisão: à parte" ou "Revisão: normal"
/// conforme `revisao_isolada`, as capturas que faltam (se houver) e a lista de revisões que o
/// PR ainda precisa (O5). Termina com a linha `Melhoria: <id>`.
pub fn corpo_do_pr(m: &Melhoria, revisao_isolada: bool, capturas_que_faltam: &[String]) -> String {
    let mut linhas: Vec<String> = vec![
        format!("## {}", m.titulo),
        format!("**O que estava errado:** {}", m.descricao),
        format!(
            "**De onde veio:** {}",
            match m.fonte {
                Fonte::Cacador => "o caçador de falhas",
                Fonte::Minerador => "o minerador de erros",
                Fonte::Pauta => "a pauta do que o zylos não soube",
                Fonte::Pessoa => "um pedido seu",
                Fonte::FilaDePrs => "a fila de PRs (um teste instável)",
            }
        ),
    ];
    linhas.push(match m.tamanho {
        Tamanho::Pequena => {
            "**O que muda para você:** uma correção pequena; nada muda no seu uso além de o erro sumir".to_string()
        }
        Tamanho::Grande => match m.ideia.as_ref() {
            Some(i) => format!("**O que muda para você:** {}", i.o_que),
            None => "**O que muda para você:** uma função nova grande".to_string(),
        },
    });
    linhas.push(if revisao_isolada {
        "Revisão: à parte, porque mexe em teste que já existia".to_string()
    } else {
        "Revisão: normal".to_string()
    });
    if !capturas_que_faltam.is_empty() {
        linhas.push(format!(
            "Faltam as capturas: {}",
            capturas_que_faltam.join(", ")
        ));
    }
    linhas.push(format!(
        "Sai de rascunho só com {} revisões limpas de pelo menos {} famílias de modelo.",
        REVISOES_LIMPAS, FAMILIAS_MINIMAS
    ));
    linhas.push(format!("Melhoria: {}", m.id));
    linhas.join("\n")
}

#[cfg(test)]
mod testes_t4 {
    use super::*;

    #[test]
    fn cockpit_e_tela_mesmo_com_rs() {
        assert!(e_tela("apps/zylos-cockpit/src/x.rs"));
    }

    #[test]
    fn tauri_src_nao_e_tela() {
        assert!(!e_tela("apps/zylos-desktop/src-tauri/src/main.rs"));
    }

    #[test]
    fn desktop_html_e_tela() {
        assert!(e_tela("apps/zylos-desktop/index.html"));
    }

    #[test]
    fn estilos_e_tela() {
        assert!(e_tela("crates/x/estilos/base.toml"));
    }

    #[test]
    fn lib_rs_nao_e_tela() {
        assert!(!e_tela("crates/x/src/lib.rs"));
    }

    #[test]
    fn barra_invertida_normalizada() {
        assert!(e_tela("apps\\zylos-cockpit\\src\\x.rs"));
        assert!(!e_tela("apps\\zylos-desktop\\src-tauri\\src\\main.rs"));
    }

    #[test]
    fn sem_tela_no_diff_devolve_vazio() {
        let dir = tempfile::tempdir().expect("pasta temporária");
        let v = capturas_faltando(&["crates/x/src/lib.rs".to_string()], dir.path());
        assert!(v.is_empty());
    }

    #[test]
    fn com_tela_e_pasta_vazia_devolve_oito() {
        let dir = tempfile::tempdir().expect("pasta temporária");
        let v = capturas_faltando(&["apps/zylos-desktop/index.html".to_string()], dir.path());
        assert_eq!(v.len(), 8);
        assert_eq!(v, capturas_exigidas());
    }

    #[test]
    fn oito_arquivos_mas_um_vazio_devolve_um() {
        let dir = tempfile::tempdir().expect("pasta temporária");
        let exigidas = capturas_exigidas();
        for (i, nome) in exigidas.iter().enumerate() {
            let caminho = dir.path().join(nome);
            if i == 3 {
                std::fs::write(&caminho, b"").expect("escrever vazio");
            } else {
                std::fs::write(&caminho, b"png").expect("escrever captura");
            }
        }
        let v = capturas_faltando(&["apps/zylos-desktop/index.html".to_string()], dir.path());
        assert_eq!(v, vec![exigidas[3].clone()]);
    }

    #[test]
    fn pasta_inexistente_devolve_oito() {
        let v = capturas_faltando(
            &["apps/zylos-desktop/index.html".to_string()],
            Path::new("/nao/existe/capturas"),
        );
        assert_eq!(v.len(), 8);
    }
}

#[cfg(test)]
mod testes_t5 {
    use super::*;

    fn melhoria_exemplo() -> Melhoria {
        Melhoria {
            id: "abc123".to_string(),
            fonte: Fonte::Cacador,
            titulo: "Erro na lista de contas".to_string(),
            descricao: "A lista travava quando havia uma conta sem nome.".to_string(),
            dor: 60,
            tamanho: Tamanho::Pequena,
            ideia: None,
            situacao: Situacao::Aberta,
            criada: chrono::Utc::now(),
            arquivos: vec![],
        }
    }

    fn revisao(sha: &str, modelo: &str, limpa: bool) -> Revisao {
        Revisao {
            sha: sha.to_string(),
            modelo: modelo.to_string(),
            limpa,
        }
    }

    #[test]
    fn tres_limpas_de_duas_familias_passam() -> Result<(), String> {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "claude-opus-5-5", true),
            revisao(sha, "gpt-6-astra", true),
            revisao(sha, "z-ai/glm-5.3", true),
        ];
        pode_sair_de_rascunho(&revisoes, sha)
    }

    #[test]
    fn tres_limpas_de_uma_familia_falham() {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "claude-opus-5-5", true),
            revisao(sha, "claude-sonnet-5-5", true),
            revisao(sha, "claude-fable-5.2", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(r.is_err(), "deveria falhar com uma família só");
    }

    #[test]
    fn revisoes_de_outro_sha_nao_contam() {
        let revisoes = vec![
            revisao("outro", "modelo-a", true),
            revisao("outro", "modelo-b", true),
            revisao("outro", "modelo-c", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, "atual");
        assert!(r.is_err(), "revisões de outro sha não deveriam contar");
    }

    #[test]
    fn revisao_com_problema_falha() {
        let sha = "abc";
        let revisoes = vec![revisao(sha, "modelo-a", false)];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(
            r.unwrap_err().contains("apontou problema neste commit"),
            "mensagem esperada com o motivo do problema"
        );
    }

    #[test]
    fn mesmo_modelo_tres_vezes_conta_um() {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "modelo-a", true),
            revisao(sha, "modelo-a", true),
            revisao(sha, "modelo-a", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(r.is_err(), "o mesmo modelo repetido conta uma vez só");
    }

    #[test]
    fn corpo_do_pr_pequeno_sem_capturas() {
        let m = melhoria_exemplo();
        let corpo = corpo_do_pr(&m, false, &[]);
        assert!(corpo.contains("## Erro na lista de contas"), "título");
        assert!(
            corpo.contains("**De onde veio:** o caçador de falhas"),
            "fonte"
        );
        assert!(corpo.contains("Revisão: normal"), "linha de revisão normal");
        assert!(
            !corpo.contains("Faltam as capturas"),
            "sem capturas faltando"
        );
        assert!(
            corpo
                .lines()
                .last()
                .map(|l| l == "Melhoria: abc123")
                .unwrap_or(false),
            "última linha deve ser Melhoria: abc123"
        );
    }

    #[test]
    fn corpo_do_pr_com_revisao_isolada_e_capturas() {
        let mut m = melhoria_exemplo();
        m.tamanho = Tamanho::Grande;
        m.ideia = Some(Ideia {
            o_que: "deixa a lista carregar rápido".to_string(),
            por_que: "hoje ela trava".to_string(),
            custo: "2 dias".to_string(),
            aprovada: true,
        });
        let faltam = vec![
            "antes-celular-claro.png".to_string(),
            "depois-celular-escuro.png".to_string(),
        ];
        let corpo = corpo_do_pr(&m, true, &faltam);
        assert!(
            corpo.contains("Revisão: à parte, porque mexe em teste que já existia"),
            "linha de revisão à parte"
        );
        assert!(
            corpo
                .contains("Faltam as capturas: antes-celular-claro.png, depois-celular-escuro.png"),
            "capturas faltando"
        );
        assert!(
            corpo.contains("**O que muda para você:** deixa a lista carregar rápido"),
            "linha o_que para grande"
        );
        assert!(
            corpo
                .lines()
                .last()
                .map(|l| l == "Melhoria: abc123")
                .unwrap_or(false),
            "termina com Melhoria: id"
        );
    }
}

#[cfg(test)]
mod testes_t2 {
    use super::*;

    fn ideia_valida() -> Ideia {
        Ideia {
            o_que: "Nova função de busca".into(),
            por_que: "Facilita achar melhorias".into(),
            custo: "Cerca de dois dólares".into(),
            aprovada: false,
        }
    }

    #[test]
    fn ideia_valida_passa() -> Result<(), String> {
        ideia_valida().validar()
    }

    #[test]
    fn campo_vazio_falha() -> Result<(), String> {
        let casos = [
            (
                "o quê",
                Ideia {
                    o_que: String::new(),
                    ..ideia_valida()
                },
            ),
            (
                "por quê",
                Ideia {
                    por_que: String::new(),
                    ..ideia_valida()
                },
            ),
            (
                "custo",
                Ideia {
                    custo: String::new(),
                    ..ideia_valida()
                },
            ),
        ];
        for (campo, i) in casos {
            let e = i.validar().expect_err("campo vazio devia falhar");
            assert!(e.contains(campo) && e.contains("vazio"), "{}", e);
        }
        Ok(())
    }

    #[test]
    fn com_quebra_de_linha_falha() -> Result<(), String> {
        let mut i = ideia_valida();
        i.o_que = "duas\nlinhas".into();
        let e = i.validar().expect_err("quebra de linha devia falhar");
        assert!(
            e.contains("o quê") && e.contains("mais de uma linha"),
            "{}",
            e
        );
        Ok(())
    }

    #[test]
    fn com_201_caracteres_falha() -> Result<(), String> {
        let mut i = ideia_valida();
        i.custo = "a".repeat(201);
        let e = i.validar().expect_err("201 caracteres devia falhar");
        assert!(
            e.contains("custo") && e.contains("mais de 200 caracteres"),
            "{}",
            e
        );
        Ok(())
    }

    #[test]
    fn com_200_caracteres_passa() -> Result<(), String> {
        let mut i = ideia_valida();
        i.custo = "a".repeat(200);
        i.validar()
    }

    #[test]
    fn texto_tem_as_tres_linhas_na_ordem() {
        let t = ideia_valida().texto();
        let linhas: Vec<&str> = t.split('\n').collect();
        assert_eq!(linhas.len(), 3);
        assert_eq!(linhas[0], "O quê: Nova função de busca");
        assert_eq!(linhas[1], "Por quê: Facilita achar melhorias");
        assert_eq!(linhas[2], "Custo: Cerca de dois dólares");
    }
}

#[cfg(test)]
mod testes_t1 {
    use super::*;
    use crate::cacador::{Achado, AchadoJulgado, Veredito};

    fn pastas() -> (tempfile::TempDir, Pastas) {
        let casa = tempfile::tempdir().expect("tempdir");
        let p = Pastas::na_casa(casa.path());
        (casa, p)
    }

    fn melhoria(id: &str, dor: u32, tamanho: Tamanho, aprovada: bool) -> Melhoria {
        Melhoria {
            id: id.to_string(),
            fonte: Fonte::Pauta,
            titulo: format!("título {id}"),
            descricao: "descrição".to_string(),
            dor,
            tamanho,
            ideia: if tamanho == Tamanho::Grande {
                Some(Ideia {
                    o_que: "o quê".to_string(),
                    por_que: "por quê".to_string(),
                    custo: "custo".to_string(),
                    aprovada,
                })
            } else {
                None
            },
            situacao: Situacao::Aberta,
            criada: Utc::now(),
            arquivos: vec![],
        }
    }

    #[test]
    fn adicionar_repetido_devolve_false() {
        let mut b = Backlog::default();
        assert!(b.adicionar(melhoria("a", 10, Tamanho::Pequena, false)));
        assert!(!b.adicionar(melhoria("a", 20, Tamanho::Pequena, false)));
        assert_eq!(b.itens.len(), 1);
    }

    #[test]
    fn grande_sem_ideia_vira_espera_ideia() {
        let mut b = Backlog::default();
        let mut m = melhoria("g1", 50, Tamanho::Grande, false);
        m.situacao = Situacao::Aberta;
        assert!(b.adicionar(m));
        assert_eq!(b.itens[0].situacao, Situacao::EsperaIdeia);
    }

    #[test]
    fn grande_com_ideia_aprovada_fica_aberta() {
        let mut b = Backlog::default();
        let mut m = melhoria("g2", 50, Tamanho::Grande, true);
        m.situacao = Situacao::Aberta;
        assert!(b.adicionar(m));
        assert_eq!(b.itens[0].situacao, Situacao::Aberta);
    }

    #[test]
    fn proximas_ordena_por_dor_e_idade() {
        let velha = Utc::now() - chrono::Duration::hours(2);
        let nova = Utc::now();
        let mut b = Backlog::default();
        let mut m1 = melhoria("a", 30, Tamanho::Pequena, false);
        m1.criada = nova;
        let mut m2 = melhoria("b", 70, Tamanho::Pequena, false);
        m2.criada = velha;
        let mut m3 = melhoria("c", 70, Tamanho::Pequena, false);
        m3.criada = nova;
        let mut m4 = melhoria("d", 90, Tamanho::Pequena, false);
        m4.situacao = Situacao::EmPr { numero: 1 };
        b.adicionar(m1);
        b.adicionar(m2);
        b.adicionar(m3);
        b.adicionar(m4);
        let ordem: Vec<&str> = b.proximas().iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ordem, vec!["b", "c", "a"]);
    }

    fn proposta(hash: &str, veredito: Option<Veredito>) -> AchadoJulgado {
        AchadoJulgado {
            hash: hash.to_string(),
            achado: Achado {
                crate_: "crates/zylos-x".to_string(),
                arquivo: "src/lib.rs".to_string(),
                linha: 42,
                descricao: "coisa errada".to_string(),
                teste: "fn teste() {}".to_string(),
                afirmacoes: vec![],
            },
            veredito,
        }
    }

    #[test]
    fn alimentar_pega_só_confirmadas_e_nao_repete() -> Result<(), String> {
        let (_casa, p) = pastas();
        let base = crate::cacador::pasta_do_cacador(&p).join("propostas");
        for (nome, j) in [
            ("aaaaaaaa", Some(Veredito::Confirma)),
            ("bbbbbbbb", Some(Veredito::Confirma)),
            ("cccccccc", Some(Veredito::Refuta)),
            ("dddddddd", None),
        ] {
            let d = base.join(nome);
            std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            std::fs::write(
                d.join("achado.json"),
                serde_json::to_string(&proposta(nome, j)).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        }
        let d = base.join("eeeeeeee");
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        std::fs::write(d.join("achado.json"), "isto não é json").map_err(|e| e.to_string())?;

        let mut b = Backlog::default();
        let agora = Utc::now();
        assert_eq!(b.alimentar_do_cacador(&p, agora), 2);
        assert_eq!(b.alimentar_do_cacador(&p, agora), 0);
        for m in &b.itens {
            assert_eq!(m.fonte, Fonte::Cacador);
            assert_eq!(m.dor, 60);
            assert_eq!(m.tamanho, Tamanho::Pequena);
            assert_eq!(m.situacao, Situacao::Aberta);
            assert_eq!(m.titulo, "Falha em src/lib.rs:42");
            let esperado = format!(
                "crates/zylos-x/tests/cacador_{}.rs",
                &m.id[..8.min(m.id.len())]
            );
            assert_eq!(m.arquivos.len(), 1);
            assert_eq!(m.arquivos[0].0, esperado);
            assert_eq!(m.arquivos[0].1, "fn teste() {}");
        }
        Ok(())
    }
}

#[cfg(test)]
mod testes_t3 {
    use super::*;

    fn melhoria(tamanho: Tamanho, aprovada: bool, arquivos: Vec<(String, String)>) -> Melhoria {
        Melhoria {
            id: "t3-teste".to_string(),
            fonte: Fonte::Pessoa,
            titulo: "teste".to_string(),
            descricao: "teste".to_string(),
            dor: 10,
            tamanho,
            ideia: Some(Ideia {
                o_que: "algo".to_string(),
                por_que: "porque sim".to_string(),
                custo: "US$ 0,10".to_string(),
                aprovada,
            }),
            situacao: Situacao::Aberta,
            criada: Utc::now(),
            arquivos,
        }
    }

    #[test]
    fn cada_motivo_proibido() -> Result<(), String> {
        assert_eq!(
            caminho_proibido("crates/zylos-vault/src/lib.rs"),
            Some("mexe no cofre".to_string())
        );
        assert_eq!(
            caminho_proibido("crates/zylos-approval/src/lib.rs"),
            Some("mexe em permissões e aprovações".to_string())
        );
        assert_eq!(
            caminho_proibido("crates/zylos-auth/src/lib.rs"),
            Some("mexe em permissões e aprovações".to_string())
        );
        assert_eq!(
            caminho_proibido("crates/zylos-permissao/src/lib.rs"),
            Some("mexe em permissões e aprovações".to_string())
        );
        assert_eq!(
            caminho_proibido("crates/zylos-aprovacao/src/lib.rs"),
            Some("mexe em permissões e aprovações".to_string())
        );
        assert_eq!(
            caminho_proibido("crates/zylos-orcamento/src/lib.rs"),
            Some("mexe no teto de gasto".to_string())
        );
        assert_eq!(
            caminho_proibido("crates/zylos-teto/src/lib.rs"),
            Some("mexe no teto de gasto".to_string())
        );
        assert_eq!(
            caminho_proibido("crates/zylos-limite_gasto/src/lib.rs"),
            Some("mexe no teto de gasto".to_string())
        );
        assert_eq!(
            caminho_proibido(".github/workflows/ci.yml"),
            Some("mexe nos workflows do CI".to_string())
        );
        assert_eq!(
            caminho_proibido("heldout/selo.txt"),
            Some("mexe no selo do separado".to_string())
        );
        Ok(())
    }

    #[test]
    fn caminho_com_barra_invertida_e_maiusculas_e_proibido() -> Result<(), String> {
        assert_eq!(
            caminho_proibido("Crates\\Zylos-Vault\\src\\lib.rs"),
            Some("mexe no cofre".to_string())
        );
        Ok(())
    }

    #[test]
    fn caminho_comum_liberado() -> Result<(), String> {
        assert_eq!(caminho_proibido("crates/zylos-agente/src/lib.rs"), None);
        Ok(())
    }

    #[test]
    fn motivo_melhoria_nao_aberta() -> Result<(), String> {
        let mut m = melhoria(Tamanho::Pequena, false, vec![]);
        m.situacao = Situacao::EsperaIdeia;
        assert_eq!(
            pode_abrir(&m, &[], 0.0, 0.10).err(),
            Some("a melhoria não está aberta".to_string())
        );
        Ok(())
    }

    #[test]
    fn motivo_grande_sem_ideia_aprovada() -> Result<(), String> {
        let m = melhoria(Tamanho::Grande, false, vec![]);
        assert_eq!(
            pode_abrir(&m, &[], 0.0, 0.10).err(),
            Some("função grande sem a ideia aprovada pelo Victor".to_string())
        );
        Ok(())
    }

    #[test]
    fn motivo_mexe_em_caminho_proibido() -> Result<(), String> {
        let m = melhoria(
            Tamanho::Pequena,
            false,
            vec![("crates/zylos-vault/src/lib.rs".to_string(), String::new())],
        );
        assert_eq!(
            pode_abrir(&m, &[], 0.0, 0.10).err(),
            Some("mexe em crates/zylos-vault/src/lib.rs: mexe no cofre".to_string())
        );
        Ok(())
    }

    #[test]
    fn motivo_ja_tres_prs_abertos() -> Result<(), String> {
        let m = melhoria(Tamanho::Pequena, false, vec![]);
        let abertos = vec![
            PrAberto {
                numero: 1,
                grande: false,
            },
            PrAberto {
                numero: 2,
                grande: false,
            },
            PrAberto {
                numero: 3,
                grande: false,
            },
        ];
        assert_eq!(
            pode_abrir(&m, &abertos, 0.0, 0.10).err(),
            Some("já há 3 PRs da trilha abertos".to_string())
        );
        Ok(())
    }

    #[test]
    fn motivo_ja_ha_grande_aberta() -> Result<(), String> {
        let m = melhoria(Tamanho::Grande, true, vec![]);
        let abertos = vec![PrAberto {
            numero: 1,
            grande: true,
        }];
        assert_eq!(
            pode_abrir(&m, &abertos, 0.0, 0.10).err(),
            Some("já há uma função grande aberta".to_string())
        );
        Ok(())
    }

    #[test]
    fn motivo_passaria_do_teto() -> Result<(), String> {
        let m = melhoria(Tamanho::Pequena, false, vec![]);
        assert_eq!(
            pode_abrir(&m, &[], 1.99, 0.02).err(),
            Some("passaria do teto de US$ 2 do dia".to_string())
        );
        Ok(())
    }

    #[test]
    fn gasto_exatamente_no_teto_passa() -> Result<(), String> {
        let m = melhoria(Tamanho::Pequena, false, vec![]);
        assert_eq!(pode_abrir(&m, &[], 1.0, TETO_DIA_USD - 1.0), Ok(()));
        assert_eq!(pode_abrir(&m, &[], 0.0, TETO_DIA_USD), Ok(()));
        Ok(())
    }

    #[test]
    fn pequena_com_uma_grande_aberta_passa() -> Result<(), String> {
        let m = melhoria(Tamanho::Pequena, false, vec![]);
        let abertos = vec![PrAberto {
            numero: 1,
            grande: true,
        }];
        assert_eq!(pode_abrir(&m, &abertos, 0.0, 0.10), Ok(()));
        Ok(())
    }
}

#[cfg(test)]
mod testes_t7 {
    use super::*;

    use chrono::Utc;

    fn melhoria(id: &str, titulo: &str, tamanho: Tamanho, situacao: Situacao) -> Melhoria {
        Melhoria {
            id: id.to_string(),
            fonte: Fonte::Pauta,
            titulo: titulo.to_string(),
            descricao: String::new(),
            dor: 10,
            tamanho,
            ideia: None,
            situacao,
            criada: Utc::now(),
            arquivos: Vec::new(),
        }
    }

    #[test]
    fn prs_abertos_lista_so_em_pr_e_marca_grande() {
        let mut b = Backlog::default();
        b.itens.push(melhoria(
            "a",
            "pequena aberta",
            Tamanho::Pequena,
            Situacao::EmPr { numero: 11 },
        ));
        b.itens.push(melhoria(
            "b",
            "grande aberta",
            Tamanho::Grande,
            Situacao::EmPr { numero: 22 },
        ));
        b.itens
            .push(melhoria("c", "na fila", Tamanho::Pequena, Situacao::Aberta));
        b.itens
            .push(melhoria("d", "feita", Tamanho::Pequena, Situacao::Feita));
        let prs = b.prs_abertos();
        assert_eq!(prs.len(), 2);
        assert_eq!(
            prs[0],
            PrAberto {
                numero: 11,
                grande: false
            }
        );
        assert_eq!(
            prs[1],
            PrAberto {
                numero: 22,
                grande: true
            }
        );
    }

    #[test]
    fn fechar_os_que_sairam_muda_sos_ausentes() {
        let mut b = Backlog::default();
        b.itens.push(melhoria(
            "a",
            "um",
            Tamanho::Pequena,
            Situacao::EmPr { numero: 1 },
        ));
        b.itens.push(melhoria(
            "b",
            "dois",
            Tamanho::Pequena,
            Situacao::EmPr { numero: 2 },
        ));
        b.itens
            .push(melhoria("c", "tres", Tamanho::Pequena, Situacao::Aberta));
        let n = b.fechar_os_que_sairam(&[1]);
        assert_eq!(n, 1);
        assert_eq!(b.itens[0].situacao, Situacao::EmPr { numero: 1 });
        assert_eq!(b.itens[1].situacao, Situacao::Feita);
        assert_eq!(b.itens[2].situacao, Situacao::Aberta);
    }

    #[test]
    fn ramo_da_melhoria_limpa_e_limita() {
        let m = melhoria(
            "ABC_def/123456789xyz",
            "t",
            Tamanho::Pequena,
            Situacao::Aberta,
        );
        let ramo = ramo_da_melhoria(&m);
        assert_eq!(ramo, "zylos/melhoria-abcdef123456");
    }

    #[test]
    fn titulo_longo_corta_com_ellipsis() {
        let titulo = "correção do cálculo do índice de atenção nas telas de revisão pendente hoje"
            .to_string();
        let m = melhoria("x", &titulo, Tamanho::Pequena, Situacao::Aberta);
        assert!(titulo.chars().count() > 62);
        let t = titulo_do_pr(&m);
        assert!(t.chars().count() <= 72);
        assert!(t.starts_with("trilha D: "));
        assert!(t.ends_with('…'));
    }
}

#[cfg(test)]
mod testes_revisao_ra {
    use super::*;

    fn pequena() -> Melhoria {
        Melhoria {
            id: "学习".into(),
            fonte: Fonte::Pessoa,
            titulo: "t".into(),
            descricao: "d".into(),
            dor: 1,
            tamanho: Tamanho::Pequena,
            ideia: None,
            situacao: Situacao::Aberta,
            criada: Utc::now(),
            arquivos: vec![],
        }
    }

    #[test]
    fn soma_que_da_o_teto_por_arredondamento_passa() {
        assert_eq!(pode_abrir(&pequena(), &[], 1.1, 0.9), Ok(()));
        assert!(pode_abrir(&pequena(), &[], 1.1, 0.91).is_err());
    }

    #[test]
    fn id_sem_caractere_aceito_vira_resumo() {
        let r = ramo_da_melhoria(&pequena());
        assert_eq!(r.len(), "zylos/melhoria-".len() + 12, "{r}");
        assert!(r["zylos/melhoria-".len()..]
            .chars()
            .all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn hash_que_nao_e_hexadecimal_fica_de_fora() -> Result<(), String> {
        let casa = tempfile::tempdir().map_err(|e| e.to_string())?;
        let p = Pastas::na_casa(casa.path());
        let d = crate::cacador::pasta_do_cacador(&p)
            .join("propostas")
            .join("x");
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let j = crate::cacador::AchadoJulgado {
            hash: "éé/../x".into(),
            achado: crate::cacador::Achado {
                crate_: "crates/zylos-x".into(),
                arquivo: "src/lib.rs".into(),
                linha: 1,
                descricao: "d".into(),
                teste: "fn t() {}".into(),
                afirmacoes: vec![],
            },
            veredito: Some(crate::cacador::Veredito::Confirma),
        };
        let texto = serde_json::to_string(&j).map_err(|e| e.to_string())?;
        std::fs::write(d.join("achado.json"), texto).map_err(|e| e.to_string())?;
        let mut b = Backlog::default();
        assert_eq!(b.alimentar_do_cacador(&p, Utc::now()), 0);
        Ok(())
    }
}

#[cfg(test)]
mod testes_instavel {
    use super::*;

    #[test]
    fn teste_instavel_vira_melhoria_pequena_com_id_estavel() {
        let agora = Utc::now();
        let a = de_teste_instavel("fila::tests::trem", 3, agora);
        let b = de_teste_instavel(" fila::tests::trem ", 9, agora);
        assert_eq!(a.id, b.id);
        assert_eq!(a.id.len(), 16);
        assert_eq!(a.fonte, Fonte::FilaDePrs);
        assert_eq!(a.tamanho, Tamanho::Pequena);
        assert_eq!(a.situacao, Situacao::Aberta);
        assert_eq!(a.dor, 70);
        assert_eq!(b.dor, 90);
        assert_eq!(a.arquivos.len(), 1);
        assert!(a.arquivos[0].0.starts_with("docs/instaveis/"));
        assert!(caminho_proibido(&a.arquivos[0].0).is_none());
        assert!(a.arquivos[0].1.contains("`fila::tests::trem`"));
        assert!(a.arquivos[0].1.contains("3 vezes"));
        let mut lista = Backlog::default();
        assert!(lista.adicionar(a));
        assert!(!lista.adicionar(b));
        assert!(corpo_do_pr(&lista.itens[0], false, &[]).contains("teste instável"));
        assert_ne!(de_teste_instavel("outro", 2, agora).id, lista.itens[0].id);
    }
}
