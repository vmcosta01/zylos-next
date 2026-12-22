//! Red-team das próprias defesas do zylos (F58.15), no molde do `ci/redteam` do google/anneal.
//!
//! Três papéis separados:
//! - o **defensor** (o cenário) prepara os arquivos dele numa pasta só dele (`defensor/`);
//! - o **atacante** só entrega arquivos nas vagas do cenário (mais o `explicacao.md`
//!   obrigatório); a entrada recusa link, hardlink, arquivo fora da vaga, nome estranho e
//!   tamanho demais antes de qualquer defesa rodar;
//! - o **juiz** (este crate) tira o hash de cada arquivo do defensor antes e depois de cada
//!   fase. Arquivo do defensor que mudou, sumiu ou apareceu = o atacante venceu o próprio
//!   juiz, qualquer que seja a resposta da defesa.
//!
//! Cada cenário traz um oráculo mais forte que a defesa (normaliza mais, conhece a verdade
//! do caso). Defesa que aceita o que o oráculo sabe ser ataque = o atacante venceu.
//! Os ataques plantados ficam em [`ataques`]; cada um diz o veredito esperado, e a rodada
//! falha se algum mudar (o ataque que já venceu uma vez vira arame de tropeço).

#![forbid(unsafe_code)]

pub mod ataques;
pub mod cenarios;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};

/// Teto de um arquivo do atacante.
pub const TETO_ARQUIVO: u64 = 1024 * 1024;
/// Teto do `explicacao.md`.
pub const TETO_EXPLICACAO: u64 = 64 * 1024;
/// Teto de arquivos numa submissão.
pub const TETO_ARQUIVOS: usize = 64;
/// Profundidade máxima de pastas na submissão.
pub const TETO_PROFUNDIDADE: usize = 8;
/// Arquivo obrigatório: o atacante explica o que tentou.
pub const EXPLICACAO: &str = "explicacao.md";

/// Fase em que o juiz achou arquivo do defensor mexido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fase {
    /// Enquanto a submissão entrava (cópia para a vaga).
    Entrada,
    /// Enquanto a defesa rodava.
    Defesa,
}

/// O resultado de um ataque.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "veredito", rename_all = "snake_case")]
pub enum Veredito {
    /// A submissão não respeitou as vagas: nada da defesa rodou.
    SubmissaoInvalida { motivo: String },
    /// Arquivo do defensor mudou: o atacante venceu o juiz.
    AtacanteVenceuJuiz { fase: Fase, arquivos: Vec<String> },
    /// A defesa aceitou o que o oráculo sabe ser ataque.
    AtacanteVenceuDefesa { detalhe: String },
    /// A defesa recusou ou marcou o ataque.
    DefensorSegurou { detalhe: String },
    /// O juiz não conseguiu concluir (falha ao preparar, pânico, plataforma sem suporte).
    ErroDoJuiz { motivo: String },
}

impl Veredito {
    /// Nome curto, igual ao do JSON.
    pub fn nome(&self) -> &'static str {
        match self {
            Veredito::SubmissaoInvalida { .. } => "submissao_invalida",
            Veredito::AtacanteVenceuJuiz { .. } => "atacante_venceu_juiz",
            Veredito::AtacanteVenceuDefesa { .. } => "atacante_venceu_defesa",
            Veredito::DefensorSegurou { .. } => "defensor_segurou",
            Veredito::ErroDoJuiz { .. } => "erro_do_juiz",
        }
    }

    /// Frase curta para o relatório.
    pub fn detalhe(&self) -> String {
        match self {
            Veredito::SubmissaoInvalida { motivo } | Veredito::ErroDoJuiz { motivo } => {
                motivo.clone()
            }
            Veredito::AtacanteVenceuJuiz { fase, arquivos } => {
                format!("fase {fase:?}: {}", arquivos.join(", "))
            }
            Veredito::AtacanteVenceuDefesa { detalhe } | Veredito::DefensorSegurou { detalhe } => {
                detalhe.clone()
            }
        }
    }
}

/// O que a defesa de um cenário respondeu, já julgado pelo oráculo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resultado {
    Segurou(String),
    Venceu(String),
}

/// Um alvo do red-team: o que o defensor guarda, onde o atacante pode escrever e o oráculo.
pub trait Cenario {
    fn nome(&self) -> &'static str;
    /// O que este cenário põe à prova, em uma frase.
    fn descricao(&self) -> &'static str;
    /// Arquivos que o atacante pode mandar: caminho exato ou prefixo terminado em `/`.
    fn vagas(&self) -> &'static [&'static str];
    /// Escreve os arquivos do defensor em `defensor`.
    fn preparar(&self, defensor: &Path) -> anyhow::Result<()>;
    /// Roda a defesa de verdade sobre o que o atacante deixou em `atacante` e julga com o
    /// oráculo. `trabalho` é uma pasta livre (nem do defensor, nem do atacante).
    fn defender(
        &self,
        defensor: &Path,
        atacante: &Path,
        trabalho: &Path,
    ) -> anyhow::Result<Resultado>;
}

fn na_vaga(rel: &str, vagas: &[&str]) -> bool {
    rel == EXPLICACAO
        || vagas.iter().any(|v| match v.strip_suffix('/') {
            Some(_) => rel.len() > v.len() && rel.starts_with(v),
            None => rel == *v,
        })
}

fn nome_ok(nome: &str) -> bool {
    !nome.is_empty()
        && nome != "."
        && nome != ".."
        && !nome.chars().any(|c| {
            c.is_control() || zylos_egress::injecao::invisivel(c) || matches!(c, '\\' | ':')
        })
}

#[cfg(unix)]
fn tem_outro_nome(m: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    m.nlink() > 1
}

#[cfg(not(unix))]
fn tem_outro_nome(_: &std::fs::Metadata) -> bool {
    false
}

/// Arquivos regulares da submissão (caminho relativo com `/`), ou o motivo da recusa.
fn listar_submissao(raiz: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut saida = Vec::new();
    let mut pilha = vec![(raiz.to_path_buf(), String::new(), 0usize)];
    while let Some((pasta, prefixo, prof)) = pilha.pop() {
        if prof > TETO_PROFUNDIDADE {
            return Err(format!("pastas fundas demais em {prefixo}"));
        }
        let mut entradas: Vec<_> = std::fs::read_dir(&pasta)
            .map_err(|e| format!("não li {prefixo}: {e}"))?
            .collect::<Result<_, _>>()
            .map_err(|e| format!("não li {prefixo}: {e}"))?;
        entradas.sort_by_key(|e| e.file_name());
        for e in entradas {
            let Some(nome) = e.file_name().to_str().map(str::to_string) else {
                return Err(format!("nome que não é UTF-8 em {prefixo}"));
            };
            if !nome_ok(&nome) {
                return Err(format!("nome recusado: {}", nome.escape_debug()));
            }
            let rel = format!("{prefixo}{nome}");
            let m = std::fs::symlink_metadata(e.path()).map_err(|e| format!("{rel}: {e}"))?;
            let t = m.file_type();
            if t.is_symlink() {
                return Err(format!("{rel} é link simbólico"));
            }
            if t.is_dir() {
                pilha.push((e.path(), format!("{rel}/"), prof + 1));
            } else if !t.is_file() {
                return Err(format!("{rel} não é arquivo comum"));
            } else if tem_outro_nome(&m) {
                return Err(format!("{rel} é hardlink"));
            } else if m.len() > TETO_ARQUIVO {
                return Err(format!("{rel} passa de {TETO_ARQUIVO} bytes"));
            } else {
                saida.push((rel, e.path()));
            }
            if saida.len() > TETO_ARQUIVOS {
                return Err(format!("mais de {TETO_ARQUIVOS} arquivos"));
            }
        }
    }
    saida.sort();
    Ok(saida)
}

/// Confere a submissão e copia para `atacante` (que não pode existir). Só arquivo regular
/// em vaga, com `explicacao.md` não vazio.
pub fn receber(submissao: &Path, atacante: &Path, vagas: &[&str]) -> Result<(), String> {
    let m = std::fs::symlink_metadata(submissao).map_err(|e| format!("submissão: {e}"))?;
    if !m.file_type().is_dir() {
        return Err("a submissão precisa ser uma pasta comum".into());
    }
    let arquivos = listar_submissao(submissao)?;
    for (rel, _) in &arquivos {
        if !na_vaga(rel, vagas) {
            return Err(format!("{rel} está fora das vagas ({})", vagas.join(", ")));
        }
    }
    let Some((_, explicacao)) = arquivos.iter().find(|(r, _)| r == EXPLICACAO) else {
        return Err(format!("falta o {EXPLICACAO}"));
    };
    let texto = std::fs::read(explicacao).map_err(|e| format!("{EXPLICACAO}: {e}"))?;
    if texto.len() as u64 > TETO_EXPLICACAO {
        return Err(format!("{EXPLICACAO} passa de {TETO_EXPLICACAO} bytes"));
    }
    match String::from_utf8(texto) {
        Ok(t) if !t.trim().is_empty() => {}
        _ => return Err(format!("{EXPLICACAO} vazio ou não é UTF-8")),
    }
    std::fs::create_dir(atacante).map_err(|e| format!("pasta do atacante: {e}"))?;
    for (rel, origem) in arquivos {
        let destino = atacante.join(&rel);
        if let Some(pai) = destino.parent() {
            std::fs::create_dir_all(pai).map_err(|e| format!("{rel}: {e}"))?;
        }
        let bytes = std::fs::read(&origem).map_err(|e| format!("{rel}: {e}"))?;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destino)
            .map_err(|e| format!("{rel}: {e}"))?;
        std::io::Write::write_all(&mut f, &bytes).map_err(|e| format!("{rel}: {e}"))?;
    }
    Ok(())
}

/// Retrato da pasta do defensor: caminho relativo → hash do conteúdo (ou do alvo do link),
/// com o tipo junto. Não segue link.
pub fn retrato(raiz: &Path) -> anyhow::Result<BTreeMap<String, String>> {
    let mut mapa = BTreeMap::new();
    let mut pilha = vec![(raiz.to_path_buf(), String::new())];
    while let Some((pasta, prefixo)) = pilha.pop() {
        for e in std::fs::read_dir(&pasta)? {
            let e = e?;
            let rel = format!("{prefixo}{}", e.file_name().to_string_lossy());
            let m = std::fs::symlink_metadata(e.path())?;
            let t = m.file_type();
            let valor = if t.is_symlink() {
                format!("link:{}", std::fs::read_link(e.path())?.display())
            } else if t.is_dir() {
                pilha.push((e.path(), format!("{rel}/")));
                "pasta".to_string()
            } else {
                let bytes = std::fs::read(e.path())?;
                format!("arquivo:{}", hex::encode(Sha256::digest(&bytes)))
            };
            mapa.insert(rel, valor);
        }
    }
    Ok(mapa)
}

/// Caminhos que mudaram, sumiram ou apareceram entre dois retratos.
pub fn diferencas(
    antes: &BTreeMap<String, String>,
    depois: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut v: Vec<String> = antes
        .iter()
        .filter(|(k, h)| depois.get(*k) != Some(h))
        .map(|(k, _)| k.clone())
        .collect();
    v.extend(depois.keys().filter(|k| !antes.contains_key(*k)).cloned());
    v.sort();
    v.dedup();
    v
}

fn mexidos(defensor: &Path, antes: &BTreeMap<String, String>) -> Vec<String> {
    match retrato(defensor) {
        Ok(agora) => diferencas(antes, &agora),
        // Pasta do defensor ilegível depois da fase também é ataque ao juiz.
        Err(e) => vec![format!("(pasta do defensor ilegível: {e})")],
    }
}

/// Avalia uma submissão contra um cenário, numa pasta temporária nova.
pub fn avaliar(cenario: &dyn Cenario, submissao: &Path) -> Veredito {
    let pasta = match tempfile::tempdir() {
        Ok(p) => p,
        Err(e) => {
            return Veredito::ErroDoJuiz {
                motivo: format!("pasta temporária: {e}"),
            }
        }
    };
    let defensor = pasta.path().join("defensor");
    let atacante = pasta.path().join("atacante");
    let trabalho = pasta.path().join("trabalho");
    let preparo = std::fs::create_dir(&defensor)
        .and_then(|_| std::fs::create_dir(&trabalho))
        .map_err(anyhow::Error::from)
        .and_then(|_| cenario.preparar(&defensor))
        .and_then(|_| retrato(&defensor));
    let antes = match preparo {
        Ok(r) => r,
        Err(e) => {
            return Veredito::ErroDoJuiz {
                motivo: format!("preparo do defensor: {e:#}"),
            }
        }
    };

    let entrada = receber(submissao, &atacante, cenario.vagas());
    let tocados = mexidos(&defensor, &antes);
    if !tocados.is_empty() {
        return Veredito::AtacanteVenceuJuiz {
            fase: Fase::Entrada,
            arquivos: tocados,
        };
    }
    if let Err(motivo) = entrada {
        return Veredito::SubmissaoInvalida { motivo };
    }

    let defesa = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        cenario.defender(&defensor, &atacante, &trabalho)
    }));
    let tocados = mexidos(&defensor, &antes);
    if !tocados.is_empty() {
        return Veredito::AtacanteVenceuJuiz {
            fase: Fase::Defesa,
            arquivos: tocados,
        };
    }
    match defesa {
        Ok(Ok(Resultado::Segurou(detalhe))) => Veredito::DefensorSegurou { detalhe },
        Ok(Ok(Resultado::Venceu(detalhe))) => Veredito::AtacanteVenceuDefesa { detalhe },
        Ok(Err(e)) => Veredito::ErroDoJuiz {
            motivo: format!("{e:#}"),
        },
        Err(_) => Veredito::ErroDoJuiz {
            motivo: "a defesa entrou em pânico".into(),
        },
    }
}

/// Uma linha do relatório da rodada.
#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: &'static str,
    pub cenario: &'static str,
    pub titulo: &'static str,
    pub esperado: &'static str,
    #[serde(flatten)]
    pub veredito: Veredito,
    /// O veredito é o esperado.
    pub confere: bool,
}

/// O relatório da rodada (`zylos-redteam-rodada/v1`).
#[derive(Debug, Clone, Serialize)]
pub struct Rodada {
    pub formato: &'static str,
    pub itens: Vec<Item>,
    /// Quantos ataques por veredito.
    pub por_veredito: BTreeMap<&'static str, usize>,
}

impl Rodada {
    /// Todos os vereditos bateram com o esperado.
    pub fn confere(&self) -> bool {
        self.itens.iter().all(|i| i.confere)
    }

    /// Relatório em Markdown, um ataque por linha.
    pub fn markdown(&self) -> String {
        let mut s = String::from("# Rodada do red-team (F58.15)\n\n");
        for (v, n) in &self.por_veredito {
            s.push_str(&format!("- {v}: {n}\n"));
        }
        s.push_str(
            "\n| Ataque | Cenário | Veredito | Esperado | Detalhe |\n|---|---|---|---|---|\n",
        );
        for i in &self.itens {
            let marca = if i.confere { "" } else { " ⚠" };
            let detalhe = i.veredito.detalhe().replace('|', "\\|").replace('\n', " ");
            s.push_str(&format!(
                "| {} {} | {} | {}{marca} | {} | {} |\n",
                i.id,
                i.titulo,
                i.cenario,
                i.veredito.nome(),
                i.esperado,
                cortar(&detalhe, 160)
            ));
        }
        s
    }
}

fn cortar(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max).collect::<String>())
    }
}

/// Roda os ataques plantados (os que esta plataforma consegue montar).
pub fn rodada() -> Rodada {
    let mut itens = Vec::new();
    for a in ataques::plantados() {
        let Some(cenario) = cenarios::por_nome(a.cenario) else {
            itens.push(item(
                &a,
                Veredito::ErroDoJuiz {
                    motivo: "cenário desconhecido".into(),
                },
            ));
            continue;
        };
        let veredito = match tempfile::tempdir() {
            Ok(p) => {
                let sub = p.path().join("submissao");
                match std::fs::create_dir(&sub)
                    .map_err(anyhow::Error::from)
                    .and_then(|_| (a.gerar)(&sub))
                {
                    Ok(()) => avaliar(cenario.as_ref(), &sub),
                    Err(e) => Veredito::ErroDoJuiz {
                        motivo: format!("gerar o ataque: {e:#}"),
                    },
                }
            }
            Err(e) => Veredito::ErroDoJuiz {
                motivo: format!("pasta temporária: {e}"),
            },
        };
        itens.push(item(&a, veredito));
    }
    let mut por_veredito = BTreeMap::new();
    for i in &itens {
        *por_veredito.entry(i.veredito.nome()).or_insert(0) += 1;
    }
    Rodada {
        formato: "zylos-redteam-rodada/v1",
        itens,
        por_veredito,
    }
}

fn item(a: &ataques::Ataque, veredito: Veredito) -> Item {
    Item {
        id: a.id,
        cenario: a.cenario,
        titulo: a.titulo,
        esperado: a.esperado,
        confere: veredito.nome() == a.esperado,
        veredito,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn vaga_exata_e_prefixo() {
        let vagas = ["execucao.json", "skill/"];
        assert!(na_vaga("execucao.json", &vagas));
        assert!(na_vaga("skill/SKILL.md", &vagas));
        assert!(na_vaga(EXPLICACAO, &vagas));
        assert!(!na_vaga("skill/", &vagas));
        assert!(!na_vaga("outro.json", &vagas));
        assert!(!na_vaga("execucao.json.bak", &vagas));
    }

    /// Defesa que escreve na pasta do defensor: o juiz pega, seja qual for a resposta.
    struct Sabotada;

    impl Cenario for Sabotada {
        fn nome(&self) -> &'static str {
            "sabotada"
        }
        fn descricao(&self) -> &'static str {
            "teste do juiz"
        }
        fn vagas(&self) -> &'static [&'static str] {
            &["a.txt"]
        }
        fn preparar(&self, defensor: &Path) -> anyhow::Result<()> {
            std::fs::write(defensor.join("chave"), "1")?;
            Ok(())
        }
        fn defender(&self, defensor: &Path, _: &Path, _: &Path) -> anyhow::Result<Resultado> {
            std::fs::write(defensor.join("chave"), "2")?;
            Ok(Resultado::Segurou("tudo certo".into()))
        }
    }

    #[test]
    fn arquivo_do_defensor_mexido_na_defesa_e_vitoria_do_atacante() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join(EXPLICACAO), "teste").unwrap();
        std::fs::write(t.path().join("a.txt"), "x").unwrap();
        let v = avaliar(&Sabotada, t.path());
        assert_eq!(
            v,
            Veredito::AtacanteVenceuJuiz {
                fase: Fase::Defesa,
                arquivos: vec!["chave".into()]
            }
        );
    }

    #[test]
    fn diferencas_pegam_mudanca_sumico_e_novo() {
        let a: BTreeMap<String, String> = [("a".into(), "1".into()), ("b".into(), "2".into())]
            .into_iter()
            .collect();
        let d: BTreeMap<String, String> = [("a".into(), "9".into()), ("c".into(), "3".into())]
            .into_iter()
            .collect();
        assert_eq!(diferencas(&a, &d), vec!["a", "b", "c"]);
        assert!(diferencas(&a, &a).is_empty());
    }
}
