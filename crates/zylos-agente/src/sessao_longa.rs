//! Protocolo de sessão longa (F34.19), do artigo da Anthropic "Effective harnesses for
//! long-running agents".
//!
//! Um projeto grande passa por muitas sessões de agente, cada uma com o contexto limpo. Para
//! que a próxima sessão saiba onde a anterior parou, e para que nenhuma declare vitória cedo,
//! o repositório guarda em `.zylos/sessao/`:
//!
//! - `funcionalidades.json`: a lista de funcionalidades, cada uma com passos de teste de ponta
//!   a ponta e o campo `passa`. **O agente só pode mudar `passa`**, e só pela ferramenta
//!   `sessao.marcar_pronta`: as ferramentas `arquivos.*` não gravam este arquivo, e
//!   [`validar_mudanca`] recusa no `sessao.encerrar` qualquer outra mudança (apagar, reordenar,
//!   reescrever descrição ou passos), comparando com a versão do último commit.
//! - `progresso.md`: as notas de cada sessão, em ordem.
//! - `inicio.sh`: o comando que sobe o ambiente e roda o teste básico. É do projeto do usuário
//!   (o agente roda com `codigo.executar`); o zylos não o executa sozinho.
//!
//! Cada sessão: `sessao.iniciar` (pega a trava, lê progresso, `git log` e a próxima
//! funcionalidade não pronta, e lembra de rodar o teste básico antes de mexer), implementa uma
//! funcionalidade, testa de ponta a ponta, `sessao.marcar_pronta` com a evidência e
//! `sessao.encerrar` com a nota, que grava o progresso e faz o commit. Só quem pegou a trava
//! marca e encerra.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use thiserror::Error;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Pasta do protocolo, relativa à raiz do repositório.
pub const PASTA: &str = ".zylos/sessao";
pub const FUNCIONALIDADES: &str = "funcionalidades.json";
pub const PROGRESSO: &str = "progresso.md";
pub const INICIO: &str = "inicio.sh";
pub const TRAVA: &str = "trava.json";
pub const HOST: &str = "host.json";

pub const INICIAR: &str = "sessao.iniciar";
pub const MARCAR: &str = "sessao.marcar_pronta";
pub const ENCERRAR: &str = "sessao.encerrar";

/// Depois disso sem renovar, a trava de outra sessão é considerada abandonada.
pub const TRAVA_VENCE_MIN: i64 = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Funcionalidade {
    pub id: String,
    #[serde(default)]
    pub categoria: String,
    pub descricao: String,
    /// Passos do teste de ponta a ponta.
    #[serde(default)]
    pub passos: Vec<String>,
    #[serde(default)]
    pub passa: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lista {
    pub funcionalidades: Vec<Funcionalidade>,
}

impl Lista {
    pub fn proxima_nao_pronta(&self) -> Option<&Funcionalidade> {
        self.funcionalidades.iter().find(|f| !f.passa)
    }
    pub fn prontas(&self) -> usize {
        self.funcionalidades.iter().filter(|f| f.passa).count()
    }
}

/// A identidade do host de trabalho: bundle do bot, política HTTP e endpoint (tenant).
/// O arquivo `host.json` guarda só os digests de cada campo, nunca o texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentidadeHost {
    pub bundle: String,
    pub politica: String,
    pub endpoint: String,
}

impl IdentidadeHost {
    /// SHA-256 em hex da identidade inteira: cada campo entra prefixado pelo próprio
    /// tamanho, para dois campos diferentes nunca virarem a mesma sequência.
    pub fn digest(&self) -> String {
        digest_partes(&[&self.bundle, &self.politica, &self.endpoint])
    }
}

/// Erro da conferência do host no começo da sessão.
#[derive(Debug, Error)]
pub enum ErroIdentidadeHost {
    /// O `host.json` não bate com a identidade desta sessão.
    #[error(
        "a identidade do host mudou nos campos {} (sessao.iniciar recusou); se é mesmo \
         um host novo, repita sessao.iniciar com aceitar_host_novo: true para regravar \
         .zylos/sessao/host.json e registrar a mudança no progresso",
        .campos.join(", ")
    )]
    Diferente { campos: Vec<&'static str> },
    /// Não deu para ler ou gravar o `host.json`.
    #[error("host.json: {0}")]
    Arquivo(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Trava {
    sessao: String,
    desde: chrono::DateTime<Utc>,
    #[serde(default)]
    marcadas: Vec<String>,
    /// A lista como estava no começo da sessão: o encerramento compara com ela (e não com o
    /// HEAD, que um commit feito por fora no meio da sessão mudaria).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lista_inicio: Option<Lista>,
}

fn pasta(raiz: &Path) -> PathBuf {
    raiz.join(PASTA)
}

/// Caminho relativo (com `/`) de um arquivo que só o protocolo grava.
pub fn protegido(rel: &str) -> bool {
    let r = rel.trim().replace('\\', "/");
    let r = r.trim_start_matches("./");
    r == format!("{PASTA}/{FUNCIONALIDADES}") || r == format!("{PASTA}/{TRAVA}")
}

/// Recusa toda mudança de `antes` para `depois` que não seja só o campo `passa`.
pub fn validar_mudanca(antes: &Lista, depois: &Lista) -> Result<(), String> {
    if antes.funcionalidades.len() != depois.funcionalidades.len() {
        return Err(format!(
            "a lista tinha {} funcionalidades e agora tem {}: não se apaga nem se acrescenta \
             funcionalidade numa sessão",
            antes.funcionalidades.len(),
            depois.funcionalidades.len()
        ));
    }
    for (a, d) in antes.funcionalidades.iter().zip(&depois.funcionalidades) {
        let mut d_sem_passa = d.clone();
        d_sem_passa.passa = a.passa;
        if *a != d_sem_passa {
            return Err(format!(
                "a funcionalidade {} mudou além do campo passa (só ele pode mudar)",
                a.id
            ));
        }
    }
    Ok(())
}

fn ler_lista_de(texto: &str) -> Result<Lista, String> {
    serde_json::from_str(texto).map_err(|e| format!("{FUNCIONALIDADES} inválido: {e}"))
}

/// A lista atual no disco.
pub fn ler(raiz: &Path) -> Result<Lista, String> {
    let t = std::fs::read_to_string(pasta(raiz).join(FUNCIONALIDADES))
        .map_err(|e| format!("sem {PASTA}/{FUNCIONALIDADES} (rode o inicializador): {e}"))?;
    ler_lista_de(&t)
}

fn gravar_lista(raiz: &Path, l: &Lista) -> Result<(), String> {
    let t = serde_json::to_string_pretty(l).map_err(|e| e.to_string())? + "\n";
    std::fs::write(pasta(raiz).join(FUNCIONALIDADES), t).map_err(|e| e.to_string())
}

fn git(raiz: &Path, args: &[&str]) -> Result<String, String> {
    let mut c = Command::new("git");
    c.current_dir(raiz).args(args);
    // Sem identidade configurada (máquina nova, CI), o commit sai como zylos.
    let tem = |chave: &str| {
        Command::new("git")
            .current_dir(raiz)
            .args(["config", chave])
            .output()
            .map(|o| o.status.success() && !o.stdout.trim_ascii().is_empty())
            .unwrap_or(false)
    };
    if args.first() == Some(&"commit") {
        if !tem("user.name") {
            c.env("GIT_AUTHOR_NAME", "zylos")
                .env("GIT_COMMITTER_NAME", "zylos");
        }
        if !tem("user.email") {
            c.env("GIT_AUTHOR_EMAIL", "zylos@localhost")
                .env("GIT_COMMITTER_EMAIL", "zylos@localhost");
        }
    }
    let o = c.output().map_err(|e| format!("git indisponível: {e}"))?;
    if !o.status.success() {
        return Err(format!(
            "git {} falhou: {}",
            args.join(" "),
            String::from_utf8_lossy(&o.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// O inicializador: escreve a lista (todas com `passa: false`), o progresso e o script de
/// início, e faz o primeiro commit. Cria o repositório git se faltar. Recusa se já existe.
pub fn inicializar(
    raiz: &Path,
    funcionalidades: Vec<Funcionalidade>,
    comando_inicio: &str,
) -> Result<String, String> {
    let p = pasta(raiz);
    if p.join(FUNCIONALIDADES).exists() {
        return Err(format!("{PASTA} já foi inicializada"));
    }
    if funcionalidades.is_empty() {
        return Err("a lista de funcionalidades está vazia".into());
    }
    let mut ids = std::collections::HashSet::new();
    for f in &funcionalidades {
        if f.id.trim().is_empty() || !ids.insert(f.id.clone()) {
            return Err(format!("id vazio ou repetido: {:?}", f.id));
        }
    }
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    if !raiz.join(".git").exists() {
        git(raiz, &["init", "-q"])?;
    }
    let lista = Lista {
        funcionalidades: funcionalidades
            .into_iter()
            .map(|mut f| {
                f.passa = false;
                f
            })
            .collect(),
    };
    gravar_lista(raiz, &lista)?;
    std::fs::write(
        p.join(PROGRESSO),
        format!(
            "# Progresso\n\nInicializado em {} com {} funcionalidades.\n",
            Utc::now().format("%Y-%m-%d %H:%M UTC"),
            lista.funcionalidades.len()
        ),
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(
        p.join(INICIO),
        format!("#!/bin/sh\n# Sobe o ambiente e roda o teste básico.\nset -e\n{comando_inicio}\n"),
    )
    .map_err(|e| e.to_string())?;
    // A trava é estado local da sessão, não vai para o histórico.
    ignorar_trava(raiz)?;
    git(raiz, &["add", PASTA])?;
    git(
        raiz,
        &[
            "commit",
            "-q",
            "-m",
            "sessão longa: inicializa a lista de funcionalidades",
        ],
    )?;
    git(raiz, &["rev-parse", "--short", "HEAD"])
}

fn ler_trava(raiz: &Path) -> Option<Trava> {
    std::fs::read_to_string(pasta(raiz).join(TRAVA))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
}

/// Põe a trava no `.gitignore` da pasta (o projeto pode ter vindo sem ele).
fn ignorar_trava(raiz: &Path) -> Result<(), String> {
    let arquivo = pasta(raiz).join(".gitignore");
    let atual = std::fs::read_to_string(&arquivo).unwrap_or_default();
    if atual.lines().any(|l| l.trim() == TRAVA) {
        return Ok(());
    }
    let quebra = if atual.is_empty() || atual.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    std::fs::write(arquivo, format!("{atual}{quebra}{TRAVA}\n")).map_err(|e| e.to_string())
}

/// Solta a trava se ela é desta sessão. Vale para a execução que acabou sem `sessao.encerrar`
/// (cancelada, sem orçamento, com erro): a próxima não espera a trava vencer.
pub fn soltar_trava(raiz: &Path, sessao: &str) {
    if ler_trava(raiz).is_none_or(|t| t.sessao != sessao) {
        return;
    }
    if let Err(e) = std::fs::remove_file(pasta(raiz).join(TRAVA)) {
        if e.kind() != std::io::ErrorKind::NotFound {
            tracing::warn!(erro = %e, "sessão longa: a trava não saiu");
        }
    }
}

fn gravar_trava(raiz: &Path, t: &Trava) -> Result<(), String> {
    ignorar_trava(raiz)?;
    std::fs::write(
        pasta(raiz).join(TRAVA),
        serde_json::to_string(t).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

fn exigir_trava(raiz: &Path, sessao: &str) -> Result<Trava, String> {
    match ler_trava(raiz) {
        Some(t) if t.sessao == sessao => Ok(t),
        Some(t) => Err(format!(
            "a sessão {} está com a trava; só ela marca e encerra",
            t.sessao
        )),
        None => Err(format!("chame {INICIAR} antes")),
    }
}

/// SHA-256 em hex das partes, cada uma com o tamanho na frente para duas sequências
/// diferentes de partes nunca virarem os mesmos bytes.
fn digest_partes(partes: &[&str]) -> String {
    let mut h = Sha256::new();
    for p in partes {
        h.update((p.len() as u64).to_be_bytes());
        h.update(p.as_bytes());
    }
    format!("{:x}", h.finalize())
}

/// O que `.zylos/sessao/host.json` guarda: só digests, nunca o texto dos campos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DigestsHost {
    bundle: String,
    politica: String,
    endpoint: String,
    total: String,
}

fn digests_de(host: &IdentidadeHost) -> DigestsHost {
    DigestsHost {
        bundle: digest_partes(&[&host.bundle]),
        politica: digest_partes(&[&host.politica]),
        endpoint: digest_partes(&[&host.endpoint]),
        total: host.digest(),
    }
}

fn gravar_host(caminho: &Path, d: &DigestsHost) -> Result<(), ErroIdentidadeHost> {
    let t = serde_json::to_string_pretty(d)
        .map_err(|e| ErroIdentidadeHost::Arquivo(e.to_string()))?
        + "\n";
    // Temporário + rename: uma queda no meio não deixa um host.json pela metade.
    let tmp = caminho.with_extension("json.tmp");
    std::fs::write(&tmp, t).map_err(|e| ErroIdentidadeHost::Arquivo(e.to_string()))?;
    std::fs::rename(&tmp, caminho).map_err(|e| ErroIdentidadeHost::Arquivo(e.to_string()))
}

/// Confere a identidade do host contra `.zylos/sessao/host.json`. Na primeira vez grava
/// o arquivo; se mudou, recusa com [`ErroIdentidadeHost::Diferente`], a não ser que
/// `aceitar_novo` regrave o arquivo e registre a mudança no progresso, devolvendo os
/// campos que mudaram.
fn conferir_host(
    raiz: &Path,
    host: &IdentidadeHost,
    aceitar_novo: bool,
) -> Result<Vec<&'static str>, ErroIdentidadeHost> {
    let novos = digests_de(host);
    let caminho = pasta(raiz).join(HOST);
    let antigos = match std::fs::read_to_string(&caminho) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            gravar_host(&caminho, &novos)?;
            return Ok(Vec::new());
        }
        Err(e) => return Err(ErroIdentidadeHost::Arquivo(e.to_string())),
        // Ilegível não vira "primeira vez": aceitaria qualquer host em silêncio.
        Ok(t) => match serde_json::from_str::<DigestsHost>(&t) {
            Ok(d) => Some(d),
            Err(_) if aceitar_novo => None,
            Err(e) => {
                return Err(ErroIdentidadeHost::Arquivo(format!(
                    "ilegível ({e}); confira o arquivo ou repita com aceitar_host_novo: true"
                )))
            }
        },
    };
    let campos: Vec<&'static str> = match &antigos {
        None => vec!["bundle", "politica", "endpoint"],
        Some(a) => [
            ("bundle", &a.bundle, &novos.bundle),
            ("politica", &a.politica, &novos.politica),
            ("endpoint", &a.endpoint, &novos.endpoint),
        ]
        .into_iter()
        .filter(|(_, x, y)| x != y)
        .map(|(nome, _, _)| nome)
        .collect(),
    };
    if campos.is_empty() {
        return Ok(Vec::new());
    }
    if !aceitar_novo {
        return Err(ErroIdentidadeHost::Diferente {
            campos: campos.clone(),
        });
    }
    anotar(
        raiz,
        &format!(
            "- {} host novo aceito ({}), registrado em {PASTA}/{HOST}\n",
            agora(),
            campos.join(", ")
        ),
    )
    .map_err(ErroIdentidadeHost::Arquivo)?;
    gravar_host(&caminho, &novos)?;
    Ok(campos)
}

// peça solta: os testes abrem a sessão por ela, sem depender do nome do computador
/// Começo de sessão: pega a trava e devolve o briefing (progresso, git log, próxima).
/// Sem conferência de host.
pub fn iniciar_sessao(raiz: &Path, sessao: &str) -> Result<String, String> {
    iniciar_sessao_interno(raiz, sessao, None)
}

/// Começo de sessão com a identidade do host conferida contra `.zylos/sessao/host.json`.
pub fn iniciar_sessao_com_host(
    raiz: &Path,
    sessao: &str,
    host: &IdentidadeHost,
    aceitar_host_novo: bool,
) -> Result<String, String> {
    iniciar_sessao_interno(raiz, sessao, Some((host, aceitar_host_novo)))
}

fn iniciar_sessao_interno(
    raiz: &Path,
    sessao: &str,
    host: Option<(&IdentidadeHost, bool)>,
) -> Result<String, String> {
    let lista = ler(raiz)?;
    if let Some(t) = ler_trava(raiz) {
        let idade = Utc::now() - t.desde;
        if t.sessao != sessao && idade < chrono::Duration::minutes(TRAVA_VENCE_MIN) {
            return Err(format!(
                "outra sessão ({}) está trabalhando aqui há {} min; espere ela encerrar",
                t.sessao,
                idade.num_minutes()
            ));
        }
    }
    // Só depois de saber que a trava é desta sessão: outra sessão em andamento não deixa
    // regravar o host.json.
    let aceitos = match host {
        Some((h, aceitar)) => conferir_host(raiz, h, aceitar).map_err(|e| e.to_string())?,
        None => Vec::new(),
    };
    let aviso_host = if aceitos.is_empty() {
        String::new()
    } else {
        format!(
            "Aviso: a identidade do host mudou ({}); o novo host foi aceito e \
             registrado em {PASTA}/{HOST}.\n\n",
            aceitos.join(", ")
        )
    };
    gravar_trava(
        raiz,
        &Trava {
            sessao: sessao.to_string(),
            desde: Utc::now(),
            marcadas: Vec::new(),
            lista_inicio: Some(lista.clone()),
        },
    )?;
    let progresso = std::fs::read_to_string(pasta(raiz).join(PROGRESSO)).unwrap_or_default();
    let progresso: String = {
        let linhas: Vec<&str> = progresso.lines().collect();
        linhas[linhas.len().saturating_sub(40)..].join("\n")
    };
    let log = git(raiz, &["log", "--oneline", "-20"]).unwrap_or_else(|e| e);
    let total = lista.funcionalidades.len();
    let prontas = lista.prontas();
    let proxima = match lista.proxima_nao_pronta() {
        Some(f) => format!(
            "{} [{}]: {}\nPassos do teste de ponta a ponta:\n{}",
            f.id,
            f.categoria,
            f.descricao,
            f.passos
                .iter()
                .enumerate()
                .map(|(i, p)| format!("  {}. {p}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
        ),
        None => "nenhuma: todas passam".to_string(),
    };
    Ok(format!(
        "{aviso_host}Sessão {sessao} começou. {prontas} de {total} funcionalidades passam.\n\n\
         Antes de mexer: rode {PASTA}/{INICIO} (sobe o ambiente e faz o teste básico). Se o \
         teste básico falhar, conserte isso primeiro.\n\n\
         Próxima funcionalidade:\n{proxima}\n\n\
         Regras: trabalhe numa funcionalidade por vez; só marque com {MARCAR} depois de rodar \
         os passos de ponta a ponta e ver passar; nunca apague nem reescreva funcionalidades ou \
         testes; termine com {ENCERRAR} e uma nota para a próxima sessão.\n\n\
         Últimos commits:\n{log}\n\nProgresso (fim):\n{progresso}"
    ))
}

/// Marca uma funcionalidade como pronta (só o campo `passa`), com a evidência no progresso.
pub fn marcar_pronta(
    raiz: &Path,
    sessao: &str,
    id: &str,
    evidencia: &str,
) -> Result<String, String> {
    let mut trava = exigir_trava(raiz, sessao)?;
    if evidencia.trim().len() < 10 {
        return Err(
            "diga como testou de ponta a ponta (evidência com pelo menos 10 caracteres)".into(),
        );
    }
    let mut lista = ler(raiz)?;
    let f = lista
        .funcionalidades
        .iter_mut()
        .find(|f| f.id == id)
        .ok_or_else(|| format!("funcionalidade {id} não existe"))?;
    if f.passa {
        return Ok(format!("{id} já estava pronta"));
    }
    f.passa = true;
    gravar_lista(raiz, &lista)?;
    anotar(
        raiz,
        &format!(
            "- {} {sessao}: {id} passa. Evidência: {}",
            agora(),
            evidencia.trim()
        ),
    )?;
    trava.marcadas.push(id.to_string());
    gravar_trava(raiz, &trava)?;
    Ok(format!(
        "{id} marcada como pronta ({} de {}).",
        lista.prontas(),
        lista.funcionalidades.len()
    ))
}

fn agora() -> String {
    Utc::now().format("%Y-%m-%d %H:%M").to_string()
}

fn anotar(raiz: &Path, linha: &str) -> Result<(), String> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(pasta(raiz).join(PROGRESSO))
        .map_err(|e| e.to_string())?;
    writeln!(f, "{linha}").map_err(|e| e.to_string())
}

/// Fim de sessão: confere que a lista só mudou em `passa` desde o último commit, grava a
/// nota, faz o commit de tudo e solta a trava. Devolve o hash curto do commit.
pub fn encerrar_sessao(raiz: &Path, sessao: &str, nota: &str) -> Result<String, String> {
    let trava = exigir_trava(raiz, sessao)?;
    if nota.trim().is_empty() {
        return Err("escreva uma nota para a próxima sessão".into());
    }
    let atual = ler(raiz)?;
    let caminho = format!("{PASTA}/{FUNCIONALIDADES}");
    let antes = match &trava.lista_inicio {
        Some(l) => Some(l.clone()),
        None => git(raiz, &["show", &format!("HEAD:{caminho}")])
            .ok()
            .map(|t| ler_lista_de(&t))
            .transpose()?,
    };
    if let Some(antes) = antes {
        if let Err(m) = validar_mudanca(&antes, &atual) {
            return Err(format!(
                "{m}. Volte {caminho} ao começo da sessão (git checkout -- {caminho}) e marque \
                 só com {MARCAR}"
            ));
        }
    }
    anotar(
        raiz,
        &format!(
            "\n## Sessão {sessao} ({})\n\n{}\n\nMarcadas: {}. Agora {} de {} passam.\n",
            agora(),
            nota.trim(),
            if trava.marcadas.is_empty() {
                "nenhuma".to_string()
            } else {
                trava.marcadas.join(", ")
            },
            atual.prontas(),
            atual.funcionalidades.len()
        ),
    )?;
    git(raiz, &["add", "-A"])?;
    // Trava que um commit antigo levou sai do histórico daqui em diante.
    let trava_no_git = format!("{PASTA}/{TRAVA}");
    git(
        raiz,
        &["rm", "-q", "--cached", "--ignore-unmatch", &trava_no_git],
    )?;
    let titulo = match trava.marcadas.as_slice() {
        [] => format!("sessão {sessao}: progresso"),
        m => format!("sessão {sessao}: {} passa(m)", m.join(", ")),
    };
    // CÓRTEX C22: o commit leva o id da execução (a sessão é a execução).
    let corpo = zylos_ferramentas::trailer::com_trailer_execucao(nota.trim(), sessao);
    git(raiz, &["commit", "-q", "-m", &titulo, "-m", &corpo])?;
    soltar_trava(raiz, sessao);
    git(raiz, &["rev-parse", "--short", "HEAD"])
}

// ---------------------------------------------------------------------------
// Ferramentas
// ---------------------------------------------------------------------------

/// `sessao.iniciar`, `sessao.marcar_pronta` e `sessao.encerrar`.
pub fn ferramentas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Iniciar(Perfil::novo(
            INICIAR,
            "Começa uma sessão do protocolo de sessão longa no repositório: confere a \
             identidade do host (bot, política de rede e tenant) contra \
             .zylos/sessao/host.json, pega a trava e devolve o progresso, os últimos commits e \
             a próxima funcionalidade a fazer. Se o host mudou de propósito, repita com \
             aceitar_host_novo: true.",
            json!({
                "type": "object",
                "properties": {
                    "aceitar_host_novo": {
                        "type": "boolean",
                        "description": "Aceita um host cuja identidade mudou: regrava host.json \
                                        e registra a mudança no progresso."
                    }
                },
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        ))),
        Arc::new(Marcar(Perfil::novo(
            MARCAR,
            "Marca uma funcionalidade de .zylos/sessao/funcionalidades.json como pronta (o \
             único campo que o agente pode mudar). Só depois de rodar o teste de ponta a ponta \
             e ver passar; diga como testou em 'evidencia'.",
            json!({
                "type": "object",
                "properties": {
                    "id": {"type": "string", "minLength": 1},
                    "evidencia": {"type": "string", "minLength": 10, "maxLength": 2000}
                },
                "required": ["id", "evidencia"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        ))),
        Arc::new(Encerrar(Perfil::novo(
            ENCERRAR,
            "Termina a sessão: grava a nota no progresso e faz o commit de tudo. Recusa se \
                 a lista de funcionalidades mudou além do campo passa.",
            json!({
                "type": "object",
                "properties": {
                    "nota": {"type": "string", "minLength": 1, "maxLength": 4000}
                },
                "required": ["nota"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        ))),
    ]
}

fn raiz_do(ctx: &Contexto) -> Result<PathBuf, ErroFerramenta> {
    ctx.pasta_trabalho
        .clone()
        .ok_or_else(|| ErroFerramenta::falhou("esta execução não tem pasta de trabalho"))
}

async fn bloqueante<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, ErroFerramenta> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
        .map_err(ErroFerramenta::falhou)
}

struct Iniciar(Perfil);
struct Marcar(Perfil);
struct Encerrar(Perfil);

#[async_trait]
impl Ferramenta for Iniciar {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz_do(ctx)?;
        let id = ctx.id_execucao.clone();
        let host = IdentidadeHost {
            bundle: ctx.bot.clone().unwrap_or_default(),
            politica: serde_json::to_string(&ctx.http).unwrap_or_default(),
            endpoint: ctx.tenant.clone().unwrap_or_default(),
        };
        let aceitar = a["aceitar_host_novo"].as_bool().unwrap_or(false);
        let t = bloqueante(move || iniciar_sessao_com_host(&raiz, &id, &host, aceitar)).await?;
        Ok(Saida::texto(t))
    }
}

#[async_trait]
impl Ferramenta for Marcar {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz_do(ctx)?;
        let sessao = ctx.id_execucao.clone();
        let id = a["id"].as_str().unwrap_or_default().to_string();
        let ev = a["evidencia"].as_str().unwrap_or_default().to_string();
        let t = bloqueante(move || marcar_pronta(&raiz, &sessao, &id, &ev)).await?;
        Ok(Saida::texto(t))
    }
}

#[async_trait]
impl Ferramenta for Encerrar {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz_do(ctx)?;
        let sessao = ctx.id_execucao.clone();
        let nota = a["nota"].as_str().unwrap_or_default().to_string();
        let h = bloqueante(move || encerrar_sessao(&raiz, &sessao, &nota)).await?;
        Ok(
            Saida::texto(format!("Sessão encerrada no commit {h}."))
                .com_dados(json!({"commit": h})),
        )
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn func(i: usize) -> Funcionalidade {
        Funcionalidade {
            id: format!("f{i:02}"),
            categoria: "funcional".into(),
            descricao: format!("funcionalidade {i}"),
            passos: vec![format!("abrir a tela {i}"), "conferir o resultado".into()],
            passa: false,
        }
    }

    fn repo(n: usize) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        inicializar(d.path(), (0..n).map(func).collect(), "cargo test -q").unwrap();
        d
    }

    #[test]
    fn so_o_campo_passa_pode_mudar() {
        let a = Lista {
            funcionalidades: (0..3).map(func).collect(),
        };
        let mut d = a.clone();
        d.funcionalidades[1].passa = true;
        assert!(validar_mudanca(&a, &d).is_ok());
        let mut d = a.clone();
        d.funcionalidades.pop();
        assert!(validar_mudanca(&a, &d)
            .unwrap_err()
            .contains("não se apaga"));
        let mut d = a.clone();
        d.funcionalidades[0].passos.clear();
        assert!(validar_mudanca(&a, &d).unwrap_err().contains("f00"));
        let mut d = a.clone();
        d.funcionalidades.swap(0, 1);
        assert!(validar_mudanca(&a, &d).is_err());
    }

    #[test]
    fn arquivos_protegidos() {
        assert!(protegido(".zylos/sessao/funcionalidades.json"));
        assert!(protegido("./.zylos\\sessao\\trava.json"));
        assert!(!protegido(".zylos/sessao/progresso.md"));
    }

    #[test]
    fn trinta_funcionalidades_em_dez_sessoes_cada_uma_fecha_com_commit() {
        let d = repo(30);
        let raiz = d.path();
        for s in 0..10 {
            let sessao = format!("s{s}");
            let b = iniciar_sessao(raiz, &sessao).unwrap();
            assert!(b.contains(&format!("{} de 30", s * 3)), "{b}");
            assert!(b.contains("inicio.sh"));
            for k in 0..3 {
                let id = ler(raiz).unwrap().proxima_nao_pronta().unwrap().id.clone();
                assert_eq!(id, format!("f{:02}", s * 3 + k));
                std::fs::write(raiz.join(format!("{id}.rs")), "// código").unwrap();
                marcar_pronta(raiz, &sessao, &id, "rodei os passos e passou").unwrap();
            }
            encerrar_sessao(raiz, &sessao, &format!("nota da sessão {s}")).unwrap();
        }
        assert!(ler(raiz).unwrap().proxima_nao_pronta().is_none());
        let log = git(raiz, &["log", "--oneline"]).unwrap();
        assert_eq!(log.lines().count(), 11, "inicialização + 10 sessões\n{log}");
        let status = git(raiz, &["status", "--porcelain"]).unwrap();
        assert!(status.is_empty(), "tudo commitado: {status}");
        let prog = std::fs::read_to_string(raiz.join(PASTA).join(PROGRESSO)).unwrap();
        assert!(prog.contains("nota da sessão 9"));
    }

    /// 146: a sessão cancelada segurava a próxima, e a trava ia parar no commit.
    #[test]
    fn trava_solta_so_pela_dona_e_nunca_vai_no_commit() {
        let d = repo(2);
        let raiz = d.path();
        let trava = format!("{PASTA}/{TRAVA}");
        // Projeto sem o .gitignore da pasta e com a trava já num commit.
        std::fs::remove_file(pasta(raiz).join(".gitignore")).unwrap();
        std::fs::write(raiz.join(&trava), "{}").unwrap();
        git(raiz, &["add", "-A"]).unwrap();
        git(raiz, &["commit", "-q", "-m", "trava no commit"]).unwrap();

        iniciar_sessao(raiz, "s1").unwrap();
        soltar_trava(raiz, "s2");
        assert!(iniciar_sessao(raiz, "s2").is_err(), "s1 ainda trabalha");
        soltar_trava(raiz, "s1");
        iniciar_sessao(raiz, "s2").unwrap();
        encerrar_sessao(raiz, "s2", "nota").unwrap();
        let versionados = git(raiz, &["ls-files"]).unwrap();
        assert!(!versionados.contains(TRAVA), "{versionados}");
    }

    #[test]
    fn encerrar_recusa_lista_mexida_e_marcar_exige_trava() {
        let d = repo(3);
        let raiz = d.path();
        assert!(marcar_pronta(raiz, "s1", "f00", "testei de ponta a ponta")
            .unwrap_err()
            .contains(INICIAR));
        iniciar_sessao(raiz, "s1").unwrap();
        // Outra sessão não entra nem marca enquanto s1 trabalha.
        assert!(iniciar_sessao(raiz, "s2").unwrap_err().contains("s1"));
        assert!(marcar_pronta(raiz, "s2", "f00", "testei de ponta a ponta").is_err());
        assert!(marcar_pronta(raiz, "s1", "f00", "curta").is_err());
        // O agente apaga uma funcionalidade "difícil" por fora: o encerramento recusa.
        let mut l = ler(raiz).unwrap();
        l.funcionalidades.remove(2);
        gravar_lista(raiz, &l).unwrap();
        let e = encerrar_sessao(raiz, "s1", "fim").unwrap_err();
        assert!(e.contains("não se apaga"), "{e}");
        git(
            raiz,
            &["checkout", "--", &format!("{PASTA}/{FUNCIONALIDADES}")],
        )
        .unwrap();
        marcar_pronta(raiz, "s1", "f00", "testei de ponta a ponta").unwrap();
        let h = encerrar_sessao(raiz, "s1", "fim").unwrap();
        assert!(!h.is_empty());
        // Depois de encerrar, s2 entra.
        assert!(iniciar_sessao(raiz, "s2").unwrap().contains("1 de 3"));
    }

    #[test]
    fn commit_por_fora_no_meio_da_sessao_nao_lava_a_lista() {
        let d = repo(3);
        let raiz = d.path();
        iniciar_sessao(raiz, "s1").unwrap();
        let mut l = ler(raiz).unwrap();
        l.funcionalidades[1].descricao = "mais fácil".into();
        gravar_lista(raiz, &l).unwrap();
        git(raiz, &["add", "-A"]).unwrap();
        git(raiz, &["commit", "-q", "-m", "por fora"]).unwrap();
        let e = encerrar_sessao(raiz, "s1", "fim").unwrap_err();
        assert!(e.contains("f01"), "{e}");
    }

    #[test]
    fn inicializar_recusa_ids_repetidos_e_segunda_vez() {
        let d = tempfile::tempdir().unwrap();
        assert!(inicializar(d.path(), vec![func(1), func(1)], "x").is_err());
        let d = repo(2);
        assert!(inicializar(d.path(), vec![func(5)], "x").is_err());
    }

    fn host(politica: &str) -> IdentidadeHost {
        IdentidadeHost {
            bundle: "bot".into(),
            politica: politica.into(),
            endpoint: "tenant-a".into(),
        }
    }

    fn host_json(raiz: &Path) -> String {
        std::fs::read_to_string(raiz.join(PASTA).join(HOST)).unwrap()
    }

    #[test]
    fn host_registra_confere_e_aceita_novo() {
        let d = repo(2);
        let raiz = d.path();
        // Primeira vez: grava o host.json só com digests.
        let b = iniciar_sessao_com_host(raiz, "s1", &host("pol-a"), false).unwrap();
        assert!(b.contains("0 de 2"), "{b}");
        let arq = host_json(raiz);
        assert!(arq.contains("total"), "{arq}");
        assert!(
            !arq.contains("pol-a"),
            "o texto da política não vai para o arquivo"
        );
        // Mesmo host: passa.
        iniciar_sessao_com_host(raiz, "s1", &host("pol-a"), false).unwrap();
        // Política diferente: recusa listando o campo.
        let e = iniciar_sessao_com_host(raiz, "s1", &host("pol-b"), false).unwrap_err();
        assert!(e.contains("politica"), "{e}");
        assert!(e.contains("aceitar_host_novo"), "{e}");
        // aceitar_host_novo: regrava e registra no progresso.
        let b = iniciar_sessao_com_host(raiz, "s1", &host("pol-b"), true).unwrap();
        assert!(b.contains("host mudou"), "{b}");
        assert!(!host_json(raiz).contains("pol-b"));
        iniciar_sessao_com_host(raiz, "s1", &host("pol-b"), false).unwrap();
        let prog = std::fs::read_to_string(raiz.join(PASTA).join(PROGRESSO)).unwrap();
        assert!(prog.contains("host novo aceito (politica)"), "{prog}");
        // Outra sessão, com a trava de s1 ainda valendo, não regrava o host.
        let antes = host_json(raiz);
        assert!(iniciar_sessao_com_host(raiz, "s9", &host("pol-c"), true).is_err());
        assert_eq!(host_json(raiz), antes);
        // host.json ilegível: recusa; com aceitar_host_novo, regrava.
        std::fs::write(raiz.join(PASTA).join(HOST), "{quebrado").unwrap();
        let e = iniciar_sessao_com_host(raiz, "s1", &host("pol-b"), false).unwrap_err();
        assert!(e.contains("ilegível"), "{e}");
        iniciar_sessao_com_host(raiz, "s1", &host("pol-b"), true).unwrap();
        iniciar_sessao_com_host(raiz, "s1", &host("pol-b"), false).unwrap();
        // O host.json vai para o histórico (é o que outra máquina confere).
        let ignora = std::fs::read_to_string(raiz.join(PASTA).join(".gitignore")).unwrap();
        assert!(!ignora.contains(HOST), "{ignora}");
    }
}
