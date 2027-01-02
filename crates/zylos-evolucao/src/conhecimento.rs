//! 33.1 — Repositório de conhecimento versionado em git (`~/.zylos/conhecimento/`).
//!
//! Tudo que o zylos aprende sozinho mora aqui, em camadas (34.20):
//!
//! | Pasta | O que guarda |
//! |---|---|
//! | `bruto/` | rastro bruto das conversas (camada 1, sempre recuperável) |
//! | `wiki/` | resumos por tópico (camada 2) |
//! | `memoria/` | fatos e correções da pessoa, lidos no começo de cada conversa |
//! | `skills/` | skills promovidas (camada 3), uma pasta por skill com `SKILL.md` |
//! | `arquivo/` | o que o curador arquivou (nada é apagado) |
//!
//! Cada mudança é um commit com metadados (`zylos: {json}` no corpo), e só estas camadas são
//! graváveis: o conjunto `heldout` do portão fica fora daqui de propósito. Não existe
//! operação de apagar, fora o [`Conhecimento::esquecer`] que a pessoa pede; arquivar é mover para
//! `arquivo/`. Desfazer é `git revert`, de um
//! commit ou de tudo que mudou sozinho desde uma data ([`Conhecimento::desfazer_automaticas`]).
//!
//! As chamadas ao `git` são síncronas e rápidas (milissegundos); quem está num runtime
//! assíncrono deve chamá-las dentro de `spawn_blocking`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::erro::{ErroEvolucao, Resultado};

mod esquecer;
pub use esquecer::{Limpar, Trecho};

/// As camadas graváveis, na ordem em que aparecem no repositório.
pub const CAMADAS: &[&str] = &[
    "bruto", "wiki", "memoria", "skills", "caderno", "ensaios", "arquivo",
];

/// Quem fez a mudança.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Origem {
    /// A própria pessoa (pelo cockpit ou pela CLI).
    Pessoa,
    /// Um componente da evolução, sem pedido (revisor, curador, pesquisador...).
    Automatica { componente: String },
    /// Uma proposta automática que a pessoa aprovou.
    Aprovada {
        componente: String,
        aprovado_por: String,
    },
    /// Um `git revert` de outro commit.
    Desfazer { alvo: String },
}

impl Origem {
    /// Atalho para [`Origem::Automatica`].
    pub fn automatica(componente: impl Into<String>) -> Self {
        Self::Automatica {
            componente: componente.into(),
        }
    }

    /// Mudou sem a pessoa pedir nem aprovar.
    pub fn sozinha(&self) -> bool {
        matches!(self, Self::Automatica { .. })
    }
}

/// O que acontece com um arquivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Conteudo {
    /// Cria ou substitui o arquivo com este texto.
    Texto { texto: String },
    /// Acrescenta no fim (cria se não existe). Para o rastro bruto e logs.
    Acrescentar { texto: String },
    /// Move arquivo ou pasta (arquivar). Destino também tem de estar numa camada.
    Mover { para: String },
    /// Aplica patches de edição mínima sobre o texto atual do arquivo.
    Patch {
        patches: Vec<crate::patch_wiki::Patch>,
    },
}

/// Uma escrita num caminho relativo à raiz do conhecimento (`/` como separador).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Escrita {
    pub caminho: String,
    pub conteudo: Conteudo,
}

impl Escrita {
    /// Cria ou substitui `caminho` com `texto`.
    pub fn texto(caminho: impl Into<String>, texto: impl Into<String>) -> Self {
        Self {
            caminho: caminho.into(),
            conteudo: Conteudo::Texto {
                texto: texto.into(),
            },
        }
    }

    /// Acrescenta `texto` ao fim de `caminho`.
    pub fn acrescentar(caminho: impl Into<String>, texto: impl Into<String>) -> Self {
        Self {
            caminho: caminho.into(),
            conteudo: Conteudo::Acrescentar {
                texto: texto.into(),
            },
        }
    }

    /// Move `de` para `para`.
    pub fn mover(de: impl Into<String>, para: impl Into<String>) -> Self {
        Self {
            caminho: de.into(),
            conteudo: Conteudo::Mover { para: para.into() },
        }
    }

    /// Aplica `patches` de edição mínima sobre o texto atual de `caminho`.
    pub fn remendar(caminho: impl Into<String>, patches: Vec<crate::patch_wiki::Patch>) -> Self {
        Self {
            caminho: caminho.into(),
            conteudo: Conteudo::Patch { patches },
        }
    }
}

/// Um conjunto de escritas que vira um commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mudanca {
    pub origem: Origem,
    /// Uma linha: vira o título do commit.
    pub motivo: String,
    /// A ação de autonomia (ver [`crate::autonomia::Acao`]), em texto, para o resumo.
    pub acao: Option<String>,
    pub escritas: Vec<Escrita>,
}

/// Metadados gravados no corpo do commit, numa linha `zylos: {json}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetaCommit {
    pub origem: Origem,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acao: Option<String>,
}

/// Um commit do conhecimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Commit {
    pub id: String,
    pub quando: DateTime<Utc>,
    pub motivo: String,
    /// `None` em commits feitos fora do zylos (à mão, com `git`).
    pub meta: Option<MetaCommit>,
    /// Arquivos tocados.
    pub arquivos: Vec<String>,
}

/// O repositório de conhecimento.
#[derive(Debug, Clone)]
pub struct Conhecimento {
    raiz: PathBuf,
    /// Uma mudança por vez: o índice do git é um só, e duas juntas falham ou se misturam no commit.
    escrita: Arc<Mutex<()>>,
}

const PREFIXO_META: &str = "zylos: ";
const SEP_CAMPO: char = '\u{1f}';
const SEP_REGISTRO: char = '\u{1e}';

impl Conhecimento {
    /// Abre o repositório em `raiz`, criando pasta, `git init`, camadas e o primeiro commit
    /// se ainda não existem.
    pub fn abrir(raiz: impl Into<PathBuf>) -> Resultado<Self> {
        let raiz = raiz.into();
        std::fs::create_dir_all(&raiz).map_err(|e| ErroEvolucao::io(&raiz, e))?;
        let c = Self {
            raiz,
            escrita: Arc::default(),
        };
        if !c.raiz.join(".git").exists() {
            c.git(&["init", "-q"])?;
            // Sem conversão de fim de linha: o hash do conteúdo é o mesmo no Windows e no Linux.
            c.gravar_bruto(".gitattributes", "* -text\n")?;
            c.gravar_bruto(
                "LEIA-ME.md",
                "# Conhecimento do zylos\n\nGerado pela evolução (F33). Cada mudança é um commit; \
                 `zylos evolucao desfazer` volta atrás. Não apague arquivos à mão: arquive em `arquivo/`.\n",
            )?;
            for camada in CAMADAS {
                c.gravar_bruto(&format!("{camada}/.gitkeep"), "")?;
            }
            c.git(&["add", "-A"])?;
            let meta = MetaCommit {
                origem: Origem::automatica("inicio"),
                acao: None,
            };
            c.git(&[
                "commit",
                "-q",
                "-m",
                &mensagem("Início do conhecimento", &meta),
            ])?;
        }
        Ok(c)
    }

    /// A pasta do repositório.
    pub fn raiz(&self) -> &Path {
        &self.raiz
    }

    /// Lê um arquivo do conhecimento; `None` se não existe.
    pub fn ler(&self, caminho: &str) -> Resultado<Option<String>> {
        let rel = validar(caminho)?;
        let p = self.raiz.join(rel);
        match std::fs::read_to_string(&p) {
            Ok(t) => Ok(Some(t)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(ErroEvolucao::io(&p, e)),
        }
    }

    /// Caminhos (relativos, com `/`) dos arquivos de uma camada ou subpasta, em ordem.
    /// Ignora `.gitkeep`.
    pub fn listar(&self, pasta: &str) -> Resultado<Vec<String>> {
        let rel = validar(pasta)?;
        let base = self.raiz.join(&rel);
        let mut saida = Vec::new();
        let mut pilha = vec![base];
        while let Some(d) = pilha.pop() {
            let ler = match std::fs::read_dir(&d) {
                Ok(l) => l,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(ErroEvolucao::io(&d, e)),
            };
            for item in ler {
                let item = item.map_err(|e| ErroEvolucao::io(&d, e))?;
                let p = item.path();
                if p.is_dir() {
                    pilha.push(p);
                } else if p.file_name().is_some_and(|n| n != ".gitkeep") {
                    if let Ok(r) = p.strip_prefix(&self.raiz) {
                        saida.push(r.to_string_lossy().replace('\\', "/"));
                    }
                }
            }
        }
        saida.sort();
        Ok(saida)
    }

    /// Aplica as escritas e faz um commit. `Ok(None)` se nada mudou de fato.
    ///
    /// Valida todos os caminhos antes de escrever qualquer coisa.
    pub fn gravar(&self, m: &Mudanca) -> Resultado<Option<Commit>> {
        if m.escritas.is_empty() {
            return Err(ErroEvolucao::MudancaVazia);
        }
        for e in &m.escritas {
            validar(&e.caminho)?;
            if let Conteudo::Mover { para } = &e.conteudo {
                validar(para)?;
            }
        }
        let _vez = self.escrita.lock().unwrap_or_else(PoisonError::into_inner);
        // Os remendos saem antes de qualquer escrita: se um não casar, nada da mudança fica.
        let mut remendados: BTreeMap<&str, String> = BTreeMap::new();
        for e in &m.escritas {
            if let Conteudo::Patch { patches } = &e.conteudo {
                let atual = match remendados.remove(e.caminho.as_str()) {
                    Some(t) => t,
                    None => self.ler(&e.caminho)?.ok_or_else(|| {
                        ErroEvolucao::CaminhoProibido(format!(
                            "{} não existe para remendar",
                            e.caminho
                        ))
                    })?,
                };
                let novo = crate::patch_wiki::aplicar(&atual, patches)
                    .map_err(|x| ErroEvolucao::CaminhoProibido(format!("{}: {x}", e.caminho)))?;
                remendados.insert(&e.caminho, novo);
            }
        }
        let mut tocados = Vec::new();
        for e in &m.escritas {
            let rel = validar(&e.caminho)?;
            let p = self.raiz.join(&rel);
            match &e.conteudo {
                Conteudo::Texto { texto } => {
                    criar_pai(&p)?;
                    std::fs::write(&p, texto).map_err(|x| ErroEvolucao::io(&p, x))?;
                    tocados.push(e.caminho.clone());
                }
                Conteudo::Acrescentar { texto } => {
                    use std::io::Write;
                    criar_pai(&p)?;
                    let mut f = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&p)
                        .map_err(|x| ErroEvolucao::io(&p, x))?;
                    f.write_all(texto.as_bytes())
                        .map_err(|x| ErroEvolucao::io(&p, x))?;
                    tocados.push(e.caminho.clone());
                }
                Conteudo::Patch { .. } => {
                    if let Some(novo) = remendados.get(e.caminho.as_str()) {
                        std::fs::write(&p, novo).map_err(|x| ErroEvolucao::io(&p, x))?;
                        tocados.push(e.caminho.clone());
                    }
                }
                Conteudo::Mover { para } => {
                    let destino = self.raiz.join(validar(para)?);
                    if !p.exists() {
                        return Err(ErroEvolucao::CaminhoProibido(format!(
                            "{} não existe para mover",
                            e.caminho
                        )));
                    }
                    if destino.exists() {
                        return Err(ErroEvolucao::CaminhoProibido(format!(
                            "{para} já existe; nada é sobrescrito ao arquivar"
                        )));
                    }
                    criar_pai(&destino)?;
                    std::fs::rename(&p, &destino).map_err(|x| ErroEvolucao::io(&p, x))?;
                    tocados.push(e.caminho.clone());
                    tocados.push(para.clone());
                }
            }
        }
        let mut args = vec!["add", "-A", "--"];
        args.extend(tocados.iter().map(String::as_str));
        self.git(&args)?;
        if self.nada_para_commit()? {
            return Ok(None);
        }
        let meta = MetaCommit {
            origem: m.origem.clone(),
            acao: m.acao.clone(),
        };
        self.git(&["commit", "-q", "-m", &mensagem(&m.motivo, &meta)])?;
        let id = self.git(&["rev-parse", "HEAD"])?.trim().to_string();
        self.commit(&id).map(Some)
    }

    /// Um commit pelo id (completo ou abreviado).
    pub fn commit(&self, id: &str) -> Resultado<Commit> {
        validar_id(id)?;
        let hoje = self.id_de_hoje(id)?;
        let saida = self
            .git(&["show", "-s", "--format=%H%x1f%cI%x1f%B%x1e", &hoje, "--"])
            .map_err(|_| ErroEvolucao::CommitDesconhecido(id.to_string()))?;
        let mut c = analisar_log(&saida)
            .into_iter()
            .next()
            .ok_or_else(|| ErroEvolucao::CommitDesconhecido(id.to_string()))?;
        c.arquivos = self.arquivos_do_commit(&c.id)?;
        Ok(c)
    }

    /// Os últimos commits, do mais novo para o mais velho.
    pub fn historico(&self, limite: usize) -> Resultado<Vec<Commit>> {
        let n = format!("-n{}", limite.max(1));
        let saida = self.git(&["log", &n, "--format=%H%x1f%cI%x1f%B%x1e"])?;
        let mut v = analisar_log(&saida);
        for c in &mut v {
            c.arquivos = self.arquivos_do_commit(&c.id)?;
        }
        Ok(v)
    }

    /// Commits feitos a partir de `desde` (inclusive), do mais novo para o mais velho.
    pub fn desde(&self, desde: DateTime<Utc>) -> Resultado<Vec<Commit>> {
        let saida = self.git(&["log", "--format=%H%x1f%cI%x1f%B%x1e"])?;
        let mut v: Vec<Commit> = analisar_log(&saida)
            .into_iter()
            .filter(|c| c.quando >= desde)
            .collect();
        for c in &mut v {
            c.arquivos = self.arquivos_do_commit(&c.id)?;
        }
        Ok(v)
    }

    /// O diff de um commit, para o cartão de aprovação e o resumo.
    pub fn diff(&self, id: &str) -> Resultado<String> {
        validar_id(id)?;
        let hoje = self.id_de_hoje(id)?;
        self.git(&["show", "--format=", "--no-color", &hoje, "--"])
    }

    /// Volta atrás um commit (`git revert`). Devolve o commit novo.
    pub fn desfazer(&self, id: &str) -> Resultado<Commit> {
        let _vez = self.escrita.lock().unwrap_or_else(PoisonError::into_inner);
        let alvo = self.commit(id)?;
        if let Err(e) = self.git(&["revert", "--no-commit", &alvo.id]) {
            let _ = self.git(&["revert", "--abort"]);
            return Err(e);
        }
        if self.nada_para_commit()? {
            let _ = self.git(&["revert", "--abort"]);
            return Err(ErroEvolucao::Git {
                comando: format!("revert {}", alvo.id),
                saida: "o commit já foi desfeito".to_string(),
            });
        }
        let meta = MetaCommit {
            origem: Origem::Desfazer {
                alvo: alvo.id.clone(),
            },
            acao: None,
        };
        let titulo = format!("Desfaz: {}", alvo.motivo);
        self.git(&["commit", "-q", "-m", &mensagem(&titulo, &meta)])?;
        let novo = self.git(&["rev-parse", "HEAD"])?.trim().to_string();
        self.commit(&novo)
    }

    /// O comando único da aceitação: desfaz tudo que mudou sozinho desde `desde`, do mais
    /// novo para o mais velho, pulando o que já foi desfeito. Devolve os commits de desfazer.
    pub fn desfazer_automaticas(&self, desde: DateTime<Utc>) -> Resultado<Vec<Commit>> {
        let todos = self.desde(desde)?;
        let ja: HashSet<String> = todos
            .iter()
            .filter_map(|c| match c.meta.as_ref().map(|m| &m.origem) {
                Some(Origem::Desfazer { alvo }) => Some(self.id_de_hoje(alvo)),
                _ => None,
            })
            .collect::<Resultado<_>>()?;
        let mut feitos = Vec::new();
        for c in todos {
            let sozinha = c.meta.as_ref().is_some_and(|m| m.origem.sozinha());
            let inicio = matches!(
                c.meta.as_ref().map(|m| &m.origem),
                Some(Origem::Automatica { componente }) if componente == "inicio"
            );
            if sozinha && !inicio && !ja.contains(&c.id) {
                feitos.push(self.desfazer(&c.id)?);
            }
        }
        Ok(feitos)
    }

    fn arquivos_do_commit(&self, id: &str) -> Resultado<Vec<String>> {
        let s = self.git(&["show", "--format=", "--name-only", "--no-renames", id, "--"])?;
        Ok(s.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect())
    }

    fn nada_para_commit(&self) -> Resultado<bool> {
        Ok(self.git(&["status", "--porcelain"])?.trim().is_empty())
    }

    /// Registra um padrão no índice de padrões da wiki, gravando só se mudou.
    pub fn registrar_padrao(
        &self,
        p: &crate::indice_padroes::Padrao,
        origem: Origem,
    ) -> Resultado<Option<Commit>> {
        let atual = self
            .ler(crate::indice_padroes::CAMINHO)?
            .unwrap_or_default();
        let registro = crate::indice_padroes::registrar(&atual, p);
        if registro.indice == atual {
            return Ok(None);
        }
        let mudanca = Mudanca {
            origem,
            motivo: format!("Padrão registrado: {}", p.problema),
            acao: None,
            escritas: vec![Escrita::texto(
                crate::indice_padroes::CAMINHO,
                registro.indice,
            )],
        };
        self.gravar(&mudanca)
    }

    /// Escreve sem validar camada (só para os arquivos da raiz no `abrir`).
    fn gravar_bruto(&self, rel: &str, texto: &str) -> Resultado<()> {
        let p = self.raiz.join(rel);
        criar_pai(&p)?;
        std::fs::write(&p, texto).map_err(|e| ErroEvolucao::io(&p, e))
    }

    fn git(&self, args: &[&str]) -> Resultado<String> {
        saida_de(&mut self.comando(args), &args.join(" "))
    }

    fn comando(&self, args: &[&str]) -> Command {
        let mut git = Command::new("git");
        git.arg("-C")
            .arg(&self.raiz)
            .args([
                "-c",
                "user.name=zylos",
                "-c",
                "user.email=zylos@localhost",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.autocrlf=false",
                "-c",
                "core.quotepath=off",
                "-c",
                "init.defaultBranch=master",
            ])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0");
        git
    }
}

fn saida_de(git: &mut Command, comando: &str) -> Resultado<String> {
    let saida = git.output().map_err(|e| ErroEvolucao::Git {
        comando: comando.to_string(),
        saida: format!("não deu para rodar o git ({e}); instale o git para ligar a evolução"),
    })?;
    if !saida.status.success() {
        return Err(ErroEvolucao::Git {
            comando: comando.to_string(),
            saida: String::from_utf8_lossy(&saida.stderr).trim().to_string(),
        });
    }
    Ok(String::from_utf8_lossy(&saida.stdout).into_owned())
}

fn criar_pai(p: &Path) -> Resultado<()> {
    if let Some(pai) = p.parent() {
        std::fs::create_dir_all(pai).map_err(|e| ErroEvolucao::io(pai, e))?;
    }
    Ok(())
}

fn mensagem(motivo: &str, meta: &MetaCommit) -> String {
    let titulo: String = motivo
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(120)
        .collect();
    let titulo = if titulo.trim().is_empty() {
        "Mudança sem motivo".to_string()
    } else {
        titulo
    };
    let json = serde_json::to_string(meta).unwrap_or_else(|_| "{}".to_string());
    format!("{titulo}\n\n{PREFIXO_META}{json}\n")
}

fn analisar_log(saida: &str) -> Vec<Commit> {
    saida
        .split(SEP_REGISTRO)
        .filter_map(|reg| {
            let reg = reg.trim_start_matches(['\n', '\r']);
            if reg.trim().is_empty() {
                return None;
            }
            let mut partes = reg.splitn(3, SEP_CAMPO);
            let id = partes.next()?.trim().to_string();
            let quando = DateTime::parse_from_rfc3339(partes.next()?.trim())
                .ok()?
                .with_timezone(&Utc);
            let corpo = partes.next().unwrap_or("");
            let motivo = corpo.lines().next().unwrap_or("").trim().to_string();
            let meta = corpo
                .lines()
                .rev()
                .find_map(|l| l.trim().strip_prefix(PREFIXO_META))
                .and_then(|j| serde_json::from_str(j).ok());
            Some(Commit {
                id,
                quando,
                motivo,
                meta,
                arquivos: Vec::new(),
            })
        })
        .collect()
}

/// Valida um caminho relativo e devolve o caminho no sistema. Só aceita caminhos dentro
/// de uma das [`CAMADAS`], sem `..`, sem raiz absoluta e sem `.git`.
pub fn validar(caminho: &str) -> Resultado<PathBuf> {
    let proibido = || ErroEvolucao::CaminhoProibido(caminho.to_string());
    let normal = caminho.replace('\\', "/");
    if normal.is_empty() || normal.starts_with('/') || normal.contains(':') {
        return Err(proibido());
    }
    let partes: Vec<&str> = normal.split('/').filter(|p| !p.is_empty()).collect();
    let primeira = partes.first().ok_or_else(proibido)?;
    if !CAMADAS.contains(primeira) {
        return Err(proibido());
    }
    let mut p = PathBuf::new();
    for parte in &partes {
        if *parte == "." || *parte == ".." || parte.eq_ignore_ascii_case(".git") {
            return Err(proibido());
        }
        p.push(parte);
    }
    Ok(p)
}

fn validar_id(id: &str) -> Resultado<()> {
    if id.len() < 4 || id.len() > 64 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ErroEvolucao::CommitDesconhecido(id.to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn validar_aceita_camadas_e_recusa_fuga() {
        assert!(validar("memoria/fatos.md").is_ok());
        assert!(validar("skills/x/SKILL.md").is_ok());
        assert!(validar("wiki\\topico.md").is_ok());
        for ruim in [
            "",
            "/etc/passwd",
            "../fora",
            "memoria/../../fora",
            "heldout/casos.json",
            "C:/Windows",
            "skills/.git/config",
            "memoria/./x",
            "LEIA-ME.md",
        ] {
            assert!(validar(ruim).is_err(), "devia recusar {ruim}");
        }
    }

    #[test]
    fn patch_grava_os_tres_tipos() {
        let dir = tempfile::tempdir().expect("tempdir");
        let c = Conhecimento::abrir(dir.path().join("conhecimento")).expect("abrir");
        let base = Mudanca {
            origem: Origem::automatica("teste"),
            motivo: "base".into(),
            acao: None,
            escritas: vec![Escrita::texto("wiki/pagina.md", "linha um\nlinha dois\n")],
        };
        c.gravar(&base).expect("gravar base");
        let mudanca = Mudanca {
            origem: Origem::automatica("teste"),
            motivo: "remendar".into(),
            acao: None,
            escritas: vec![Escrita::remendar(
                "wiki/pagina.md",
                vec![
                    crate::patch_wiki::Patch::Replace {
                        alvo: "linha um".into(),
                        texto: "linha um corrigida".into(),
                    },
                    crate::patch_wiki::Patch::InsertAfter {
                        alvo: "linha dois".into(),
                        texto: "\nlinha inserida".into(),
                    },
                    crate::patch_wiki::Patch::Append {
                        texto: "linha final".into(),
                    },
                ],
            )],
        };
        c.gravar(&mudanca).expect("gravar patch");
        let texto = c.ler("wiki/pagina.md").expect("ler").expect("existe");
        assert_eq!(
            texto,
            "linha um corrigida\nlinha dois\nlinha inserida\nlinha final"
        );
    }

    #[test]
    fn mudancas_ao_mesmo_tempo_viram_um_commit_cada() {
        let dir = tempfile::tempdir().unwrap();
        let c = Conhecimento::abrir(dir.path().join("conhecimento")).unwrap();
        let antes = c.historico(100).unwrap().len();
        std::thread::scope(|s| {
            for i in 0..8 {
                let c = &c;
                s.spawn(move || {
                    let m = Mudanca {
                        origem: Origem::Pessoa,
                        motivo: format!("nota {i}"),
                        acao: None,
                        escritas: vec![Escrita::texto(format!("wiki/n{i}.md"), "oi\n")],
                    };
                    let feito = c.gravar(&m).unwrap().unwrap();
                    assert_eq!(feito.arquivos, [format!("wiki/n{i}.md")]);
                });
            }
        });
        assert_eq!(c.historico(100).unwrap().len(), antes + 8);
    }

    #[test]
    fn patch_inexato_rejeita_e_nao_grava_nada() {
        let dir = tempfile::tempdir().expect("tempdir");
        let c = Conhecimento::abrir(dir.path().join("conhecimento")).expect("abrir");
        let base = Mudanca {
            origem: Origem::automatica("teste"),
            motivo: "base".into(),
            acao: None,
            escritas: vec![Escrita::texto("wiki/pagina.md", "conteúdo original")],
        };
        c.gravar(&base).expect("gravar base");
        let antes = c.historico(10).expect("histórico").len();
        let mudanca = Mudanca {
            origem: Origem::automatica("teste"),
            motivo: "remendar".into(),
            acao: None,
            escritas: vec![
                Escrita::texto("wiki/outra.md", "não deve aparecer"),
                Escrita::remendar(
                    "wiki/pagina.md",
                    vec![crate::patch_wiki::Patch::Replace {
                        alvo: "trecho que não existe".into(),
                        texto: "novo".into(),
                    }],
                ),
            ],
        };
        assert!(c.gravar(&mudanca).is_err());
        assert_eq!(
            c.ler("wiki/pagina.md").expect("ler").expect("existe"),
            "conteúdo original"
        );
        assert!(c.ler("wiki/outra.md").expect("ler").is_none());
        assert_eq!(c.historico(10).expect("histórico").len(), antes);
    }

    #[test]
    fn registrar_padrao_duas_vezes_deixa_uma_linha() {
        let dir = tempfile::tempdir().expect("tempdir");
        let c = Conhecimento::abrir(dir.path().join("conhecimento")).expect("abrir");
        let padrao = crate::indice_padroes::Padrao {
            problema: "resumo errado".into(),
            causa: "falta de contexto".into(),
            correcao: "incluir contexto".into(),
            pagina: "wiki/experiencia/resumo.md".into(),
        };
        let primeiro = c
            .registrar_padrao(&padrao, Origem::automatica("teste"))
            .expect("primeiro");
        assert!(primeiro.is_some());
        let segundo = c
            .registrar_padrao(&padrao, Origem::automatica("teste"))
            .expect("segundo");
        assert!(segundo.is_none());
        let indice = c
            .ler(crate::indice_padroes::CAMINHO)
            .expect("ler")
            .expect("existe");
        assert_eq!(
            indice.lines().filter(|l| l.contains("PROBLEMA:")).count(),
            1
        );
    }

    #[test]
    fn mensagem_leva_meta_e_log_le_de_volta() {
        let meta = MetaCommit {
            origem: Origem::automatica("revisor-memoria"),
            acao: Some("memoria_propria".into()),
        };
        let m = mensagem("Lembra que a pessoa usa vírgula decimal", &meta);
        let log =
            format!("abc123{SEP_CAMPO}2026-12-02T12:00:00+00:00{SEP_CAMPO}{m}{SEP_REGISTRO}\n");
        let v = analisar_log(&log);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].meta.as_ref(), Some(&meta));
        assert_eq!(v[0].motivo, "Lembra que a pessoa usa vírgula decimal");
    }

    fn tudo_no_git(c: &Conhecimento) -> String {
        c.git(&["cat-file", "--batch-all-objects", "--batch"])
            .unwrap()
    }

    #[test]
    fn esquecer_tira_das_versoes_antigas_e_o_desfazer_continua_valendo() {
        let dir = tempfile::tempdir().unwrap();
        let c = Conhecimento::abrir(dir.path().join("conhecimento")).unwrap();
        let gravar = |motivo: &str, caminho: &str, texto: &str| {
            let m = Mudanca {
                origem: Origem::automatica("teste"),
                motivo: motivo.into(),
                acao: None,
                escritas: vec![Escrita::texto(caminho, texto)],
            };
            c.gravar(&m).unwrap().unwrap()
        };
        let um = gravar("Um", "wiki/a.md", "Zebulon paga.\nA luz vence dia 10.\n");
        let dois = gravar("Sobre o Zebulon", "wiki/a.md", "A luz vence dia 12.\n");
        let fica = gravar("Fica", "memoria/outro/m.md", "Zebulon é de outro.\n");
        let tres = gravar("Três", "wiki/b.md", "Nada.\n");
        let desfeito = c.desfazer(&tres.id).unwrap();
        assert!(tudo_no_git(&c).contains("Zebulon paga"));
        std::fs::write(c.raiz().join("wiki/mao.md"), "À mão.\n").unwrap();

        let limpar = |t: Trecho<'_>, texto: &str| {
            let olha = !matches!(t, Trecho::Arquivo(a) if a.starts_with("memoria/outro/"));
            let tem = olha && texto.contains("Zebulon");
            let linhas = texto.lines().filter(|l| !l.contains("Zebulon"));
            tem.then(|| linhas.map(|l| format!("{l}\n")).collect())
        };
        assert_eq!(c.esquecer(&limpar).unwrap(), 2);
        let tudo = tudo_no_git(&c);
        assert_eq!(tudo.matches("Zebulon").count(), 1, "só o do outro fica");
        assert!(tudo.contains("A luz vence dia 10."));
        assert_eq!(c.ler("wiki/mao.md").unwrap().unwrap(), "À mão.\n");
        assert!(c.ler("memoria/outro/m.md").unwrap().is_some());

        // O id antigo leva ao novo, inteiro ou abreviado, também depois da segunda vez.
        let novo = c.commit(&dois.id).unwrap();
        assert_ne!(novo.id, dois.id);
        assert_eq!(novo.motivo, "Motivo apagado a pedido");
        assert_eq!((novo.quando, novo.meta), (dois.quando, dois.meta));
        assert_eq!(c.esquecer(&limpar).unwrap(), 0);
        let dia_10 = |_: Trecho<'_>, t: &str| t.contains("dia 10").then(|| "Outra.\n".into());
        assert_eq!(c.esquecer(&dia_10).unwrap(), 1);
        assert_eq!(c.commit(&um.id[..10]).unwrap().motivo, "Um");
        assert_eq!(c.commit(&novo.id).unwrap().quando, dois.quando);
        assert!(c.diff(&um.id).unwrap().contains("Outra."));

        // O que já estava desfeito não é desfeito de novo.
        let desfeitos = c.desfazer_automaticas(um.quando).unwrap();
        assert_eq!(desfeitos.len(), 3);
        assert_eq!(c.commit(&desfeito.id).unwrap().motivo, "Desfaz: Três");
        assert!(c.commit(&fica.id).is_ok());
        assert_eq!(c.ler("wiki/a.md").unwrap(), None);
        assert!(!c.git(&["fsck"]).unwrap().contains("missing"));
    }
}
