//! F18.4: backup e restauração da pasta de dados.
//!
//! O backup é um `.zip` com:
//! - cada banco (`*.db`) copiado com `VACUUM INTO` (cópia consistente com o gateway rodando);
//! - os outros arquivos da pasta (bots, fluxos, `cofre.senha`, configurações), menos o que é
//!   cache ou se baixa de novo (`modelos/`, `runtimes/`, `espacos/`, `backups/`, `atualizacao/`, logs, `-wal`
//!   e `-shm`), menos os logins dos bots (`navegador-bots/`) e menos a pasta temporária dos
//!   programas que os bots estão rodando (`.zylos/tmp-*`);
//! - em `fora-da-pasta/`, o que o zylos usa fora da pasta de dados ([`crate::backup_lugares`]):
//!   no app, os bots ficam em `.zylos`, na pasta do usuário, e voltam para lá;
//! - `manifesto.json`: formato, versão do zylos, data e o `user_version` de cada banco.
//!
//! O `.zip` leva o `cofre.senha` (sem ela o cofre não abre na restauração): guarde o backup
//! como se guarda a senha. Vão também os segredos dos gatilhos e qualquer chave que a pessoa tenha
//! escrito na pasta de um bot. As chaves dos provedores não vão: ficam no cofre do sistema ou no
//! `.env` do Hermes.
//!
//! Restaurar confere o manifesto, recusa backup de uma versão mais nova do zylos (downgrade
//! dos bancos), guarda a pasta atual ao lado (`<pasta>.antes-<data>`) e só então extrai.
//! Restaurar é com o gateway parado: `zylos-gateway dados restaurar <arquivo.zip>`.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::backup_lugares::Lugares;

/// Formato do manifesto.
pub const FORMATO: u32 = 1;
const MANIFESTO: &str = "manifesto.json";
/// Pasta do `.zip` com o que veio de fora da pasta de dados.
const FORA: &str = "fora-da-pasta";
const PASTAS_FORA: &[&str] = &[
    "modelos",
    "runtimes",
    "espacos",
    "backups",
    "logs",
    "tmp",
    // Pasta pessoal do código dos bots (34.23): pode ser refeita e pode ser grande.
    "ambientes",
    // F20.6: binários novos que o zylos-daemon vai instalar (centenas de MB, se baixam de novo).
    "atualizacao",
    // Arquivo que o zylos-daemon segura travado: no Windows nem dá para ler.
    "daemon.trava",
    // F32.14: sessões abertas de sites. O Chrome trava os arquivos em uso, e quem tivesse o
    // `.zip` entraria nos sites; depois de restaurar, a pessoa entra de novo.
    "navegador-bots",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Banco {
    pub nome: String,
    pub user_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Manifesto {
    pub formato: u32,
    pub versao_zylos: String,
    pub criado_em: String,
    pub bancos: Vec<Banco>,
    pub arquivos: usize,
    /// Peças de [`Lugares`] que vieram de fora da pasta de dados.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fora: Vec<String>,
}

/// O `-wal`, o `-shm` e o `-journal` já estão na cópia do banco.
fn lateral_de_banco(rel: &Path) -> bool {
    let s = rel.to_string_lossy();
    s.ends_with("-wal") || s.ends_with("-shm") || s.ends_with("-journal")
}

/// Casa descartável de um programa que um bot está rodando: some quando ele termina, e no
/// Windows os arquivos em uso nem abrem.
fn casa_de_execucao(rel: &Path) -> bool {
    let partes: Vec<_> = rel.iter().map(|c| c.to_string_lossy()).collect();
    partes
        .windows(2)
        .any(|p| p[0] == ".zylos" && p[1].starts_with("tmp-"))
}

/// O que nunca vai, na pasta de dados e nas peças de fora.
fn passageiro(rel: &Path) -> bool {
    lateral_de_banco(rel) || casa_de_execucao(rel)
}

/// Com o zylos ligado, um arquivo pode sumir entre a lista e a cópia: aí ele não existe mais e não
/// é falha. Erro em arquivo que continua lá ainda derruba a cópia.
fn sumiu(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
}

fn fora(rel: &Path) -> bool {
    passageiro(rel)
        || rel
            .components()
            .next()
            .is_some_and(|c| PASTAS_FORA.contains(&c.as_os_str().to_string_lossy().as_ref()))
}

fn arquivos(
    raiz: &Path,
    dir: &Path,
    fora: fn(&Path) -> bool,
    v: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        let p = e.path();
        let t = match e.file_type() {
            Ok(t) => t,
            Err(_) if sumiu(&p) => continue,
            Err(e) => return Err(e),
        };
        let rel = p.strip_prefix(raiz).unwrap_or(&p).to_path_buf();
        if t.is_symlink() || fora(&rel) {
            continue;
        }
        if t.is_dir() {
            match arquivos(raiz, &p, fora, v) {
                Err(_) if sumiu(&p) => {}
                r => r?,
            }
        } else if t.is_file() {
            v.push(rel);
        }
    }
    Ok(())
}

fn nome_zip(rel: &Path) -> String {
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Cada arquivo que entra na cópia: de onde vem e o nome no `.zip`.
type Entrada = (PathBuf, PathBuf);

fn da_pasta(pasta: &Path) -> Result<Vec<Entrada>, String> {
    let mut lista = Vec::new();
    arquivos(pasta, pasta, fora, &mut lista).map_err(|e| format!("{}: {e}", pasta.display()))?;
    lista.sort();
    Ok(lista.into_iter().map(|r| (pasta.join(&r), r)).collect())
}

/// Os arquivos de uma peça de fora; nenhum se ela não existe.
fn da_peca(nome: &str, lugar: &Path) -> Result<Vec<Entrada>, String> {
    let no_zip = Path::new(FORA).join(nome);
    if lugar.is_file() {
        return Ok(vec![(lugar.to_path_buf(), no_zip)]);
    }
    if !lugar.is_dir() {
        return Ok(Vec::new());
    }
    let mut lista = Vec::new();
    // `PASTAS_FORA` é da pasta de dados: aqui, um bot pode se chamar "modelos".
    arquivos(lugar, lugar, passageiro, &mut lista)
        .map_err(|e| format!("{}: {e}", lugar.display()))?;
    lista.sort();
    Ok(lista
        .into_iter()
        .map(|r| (lugar.join(&r), no_zip.join(r)))
        .collect())
}

/// Cria o arquivo da cópia. Ele leva senhas: só o dono lê.
fn criar_zip(destino: &Path) -> std::io::Result<std::fs::File> {
    let mut op = std::fs::OpenOptions::new();
    op.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut op, 0o600);
    op.open(destino)
}

/// `<pasta>/backups/zylos-<AAAAMMDD-HHMMSS>.zip`.
pub fn destino_padrao(pasta: &Path) -> PathBuf {
    let ts = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    pasta.join("backups").join(format!("zylos-{ts}.zip"))
}

/// Cria o backup de `pasta` em `destino` (um `.zip`). Escreve em `<destino>.parcial` na
/// mesma pasta e só renomeia no fim: um erro no meio não deixa um `.zip` quebrado com nome
/// válido, que contaria como cópia recente.
pub fn fazer(pasta: &Path, lugares: &Lugares, destino: &Path) -> Result<Manifesto, String> {
    let parcial = PathBuf::from(format!("{}.parcial", destino.display()));
    let m = match escrever(pasta, lugares, &parcial, destino) {
        Ok(m) => m,
        Err(e) => {
            let _ = std::fs::remove_file(&parcial);
            return Err(e);
        }
    };
    std::fs::rename(&parcial, destino).map_err(|e| format!("{}: {e}", destino.display()))?;
    Ok(m)
}

/// Copia o banco com o gateway rodando e devolve o `user_version` dele.
fn copiar_banco(origem: &Path, copia: &Path) -> rusqlite::Result<i64> {
    let c =
        rusqlite::Connection::open_with_flags(origem, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute("VACUUM INTO ?1", [copia.to_string_lossy()])?;
    Ok(c.query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap_or(0))
}

fn escrever(
    pasta: &Path,
    lugares: &Lugares,
    destino: &Path,
    destino_final: &Path,
) -> Result<Manifesto, String> {
    let (lista, pecas_de_fora) = listar(pasta, lugares)?;
    escrever_lista(&lista, pecas_de_fora, destino, destino_final)
}

/// O que entra na cópia e os nomes das peças de fora que existem.
fn listar(pasta: &Path, lugares: &Lugares) -> Result<(Vec<Entrada>, Vec<String>), String> {
    let mut lista = da_pasta(pasta)?;
    let mut pecas_de_fora = Vec::new();
    for (nome, lugar) in lugares.iter() {
        let da_peca = da_peca(nome, lugar)?;
        if !da_peca.is_empty() {
            pecas_de_fora.push(nome.to_string());
            lista.extend(da_peca);
        }
    }
    Ok((lista, pecas_de_fora))
}

fn escrever_lista(
    lista: &[Entrada],
    pecas_de_fora: Vec<String>,
    destino: &Path,
    destino_final: &Path,
) -> Result<Manifesto, String> {
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    if let Some(m) = destino.parent() {
        std::fs::create_dir_all(m).map_err(|e| e.to_string())?;
    }
    let f = criar_zip(destino).map_err(|e| format!("{}: {e}", destino.display()))?;
    let mut z = zip::ZipWriter::new(f);
    let op = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true);
    let mut bancos = Vec::new();
    let mut n = 0;
    for (i, (origem, rel)) in lista.iter().enumerate() {
        // O próprio destino pode estar dentro da pasta (backups/ fica fora, mas por garantia).
        if origem == destino_final || origem == destino {
            continue;
        }
        let eh_banco = rel.extension().is_some_and(|x| x == "db");
        let ler_de = if eh_banco {
            let copia = tmp.path().join(format!("b{i}.db"));
            match copiar_banco(origem, &copia) {
                Ok(user_version) => bancos.push(Banco {
                    nome: nome_zip(rel),
                    user_version,
                }),
                Err(_) if sumiu(origem) => continue,
                Err(e) => return Err(format!("{}: {e}", rel.display())),
            }
            copia
        } else {
            origem.clone()
        };
        let mut r = match std::fs::File::open(&ler_de) {
            Ok(r) => r,
            Err(_) if sumiu(&ler_de) && !eh_banco => continue,
            Err(e) => return Err(format!("{}: {e}", rel.display())),
        };
        z.start_file(nome_zip(rel), op).map_err(|e| e.to_string())?;
        std::io::copy(&mut r, &mut z).map_err(|e| e.to_string())?;
        n += 1;
    }
    let m = Manifesto {
        formato: FORMATO,
        versao_zylos: env!("CARGO_PKG_VERSION").into(),
        criado_em: chrono::Utc::now().to_rfc3339(),
        bancos,
        arquivos: n,
        fora: pecas_de_fora,
    };
    z.start_file(MANIFESTO, op).map_err(|e| e.to_string())?;
    z.write_all(&serde_json::to_vec_pretty(&m).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    z.finish().map_err(|e| e.to_string())?;
    Ok(m)
}

/// 63.18: pasta dos marcadores de verificação, dentro da pasta de dados.
pub fn pasta_marcadores(pasta: &Path) -> PathBuf {
    pasta.join("marcadores")
}

/// Nome da verificação do backup no marcador.
pub const VERIFICACAO_BACKUP: &str = "backup";

/// 63.18: faz o backup, confere que o `.zip` abre com o mesmo manifesto e grava o marcador
/// (verificou ok ou verificou e falhou). Sem marcador recente, a saúde detalhada avisa.
pub fn fazer_e_marcar(
    pasta: &Path,
    lugares: &Lugares,
    destino: &Path,
) -> Result<Manifesto, String> {
    let r = fazer(pasta, lugares, destino).and_then(|m| {
        let lido = manifesto(destino)?;
        if lido == m {
            Ok(m)
        } else {
            Err("o manifesto lido de volta do backup não bate com o gravado".into())
        }
    });
    let estado = zylos_sentinel::marcador::Estado::Verificou { ok: r.is_ok() };
    if let Err(e) =
        zylos_sentinel::marcador::gravar(&pasta_marcadores(pasta), VERIFICACAO_BACKUP, estado)
    {
        tracing::warn!("não gravei o marcador do backup: {e}");
    }
    r
}

/// `a.b.c[-x]` → (a, b, c); o que não for número conta 0.
fn versao(v: &str) -> (u64, u64, u64) {
    let base = v.split(['-', '+']).next().unwrap_or("");
    let mut p = base.split('.').map(|x| x.parse::<u64>().unwrap_or(0));
    (
        p.next().unwrap_or(0),
        p.next().unwrap_or(0),
        p.next().unwrap_or(0),
    )
}

/// Lê só o manifesto do backup.
pub fn manifesto(arquivo: &Path) -> Result<Manifesto, String> {
    let f = std::fs::File::open(arquivo).map_err(|e| format!("{}: {e}", arquivo.display()))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| format!("não é um backup do zylos: {e}"))?;
    let mut s = String::new();
    z.by_name(MANIFESTO)
        .map_err(|_| "backup sem manifesto.json".to_string())?
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| format!("manifesto inválido: {e}"))
}

fn com_conteudo(pasta: &Path) -> bool {
    std::fs::read_dir(pasta).is_ok_and(|mut d| d.next().is_some())
}

/// Para onde a pasta atual vai quando um backup toma o lugar dela.
fn nome_do_anterior(pasta: &Path) -> PathBuf {
    PathBuf::from(format!(
        "{}.antes-{}",
        pasta.display(),
        chrono::Utc::now().format("%Y%m%d-%H%M%S")
    ))
}

/// No Windows, renomear uma pasta com arquivo aberto dá 5 (acesso negado) ou 32 (violação de
/// compartilhamento), e o texto do sistema não diz o que fazer.
fn motivo_da_troca(windows: bool, e: &std::io::Error) -> String {
    let em_uso = windows && matches!(e.raw_os_error(), Some(5 | 32));
    if em_uso {
        format!(
            "a pasta de dados está em uso: feche o zylos e os programas que usam essa pasta e \
             tente de novo. Nada foi mudado ({e})"
        )
    } else {
        format!("guardar a pasta atual: {e}")
    }
}

/// Uma pasta ou um arquivo que a restauração pôs no lugar.
#[derive(Debug, PartialEq)]
pub struct Posto {
    pub lugar: PathBuf,
    /// Onde ficou o que estava ali.
    pub antes: Option<PathBuf>,
}

/// Põe cada `(novo, lugar)` no lugar e guarda ao lado o que estava lá. Se uma renomeação
/// falhar, todas voltam (F39.51).
fn trocar(pares: &[(PathBuf, PathBuf)]) -> Result<Vec<Posto>, String> {
    let mut troca = zylos_posse::troca::Troca::nova();
    let mut postos = Vec::new();
    for (novo, lugar) in pares {
        let antes = if lugar.is_file() || com_conteudo(lugar) {
            let a = nome_do_anterior(lugar);
            troca
                .mover(lugar, &a)
                .map_err(|e| motivo_da_troca(cfg!(windows), &e))?;
            Some(a)
        } else {
            let _ = std::fs::remove_dir(lugar);
            None
        };
        troca
            .mover(novo, lugar)
            .map_err(|e| format!("pôr {} no lugar: {e}", lugar.display()))?;
        postos.push(Posto {
            lugar: lugar.clone(),
            antes,
        });
    }
    troca.concluir();
    Ok(postos)
}

/// Pasta temporária ao lado de `lugar`, para a troca ser só uma renomeação.
fn ao_lado(lugar: &Path) -> Result<tempfile::TempDir, String> {
    let mae = lugar.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(mae).map_err(|e| format!("{}: {e}", mae.display()))?;
    tempfile::Builder::new()
        .prefix(".zylos-restaurando-")
        .tempdir_in(mae)
        .map_err(|e| format!("{}: {e}", mae.display()))
}

fn conferir_versao(m: &Manifesto) -> Result<(), String> {
    if m.formato > FORMATO {
        return Err(format!(
            "backup no formato {} (este zylos lê até o {FORMATO}); atualize o zylos",
            m.formato
        ));
    }
    if versao(&m.versao_zylos) > versao(env!("CARGO_PKG_VERSION")) {
        return Err(format!(
            "backup da versão {} do zylos, mais nova que esta ({}): restaurar voltaria os \
             bancos para trás; atualize o zylos primeiro",
            m.versao_zylos,
            env!("CARGO_PKG_VERSION")
        ));
    }
    Ok(())
}

/// Restaura `arquivo` em `pasta` e as peças de fora nos `lugares`; a peça que aqui fica dentro
/// da pasta de dados volta para dentro dela. O que havia em cada lugar vai para
/// `<lugar>.antes-<data>`. O primeiro [`Posto`] é a pasta de dados.
pub fn restaurar(
    arquivo: &Path,
    pasta: &Path,
    lugares: &Lugares,
) -> Result<(Manifesto, Vec<Posto>), String> {
    let m = manifesto(arquivo)?;
    conferir_versao(&m)?;
    let f = std::fs::File::open(arquivo).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    // Extrai ao lado e troca no fim: uma falha no meio não deixa nada pela metade.
    let nova = ao_lado(pasta)?;
    let mut de_fora = Vec::new();
    for nome in &m.fora {
        if let Some(lugar) = lugares.de_fora(nome) {
            de_fora.push((nome.as_str(), lugar, ao_lado(lugar)?));
        }
    }
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        let nome = e.name().map_err(|e| e.to_string())?.into_owned();
        if nome == MANIFESTO || e.is_dir() {
            continue;
        }
        let Some(rel) = e.enclosed_name() else {
            return Err(format!("caminho recusado no backup: {nome}"));
        };
        let alvo = if let Ok(resto) = rel.strip_prefix(FORA) {
            let base = de_fora
                .iter()
                .find(|(n, _, _)| resto.starts_with(n))
                .map_or(nova.path(), |(_, _, t)| t.path());
            base.join(resto)
        } else if m
            .fora
            .iter()
            .any(|n| rel.starts_with(n) && lugares.de_fora(n).is_none())
        {
            // Sobra antiga na pasta de dados: a peça em uso era a de fora, que toma este lugar.
            continue;
        } else {
            nova.path().join(rel)
        };
        if let Some(p) = alvo.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut w = std::fs::File::create(&alvo).map_err(|e| e.to_string())?;
        std::io::copy(&mut e, &mut w).map_err(|e| e.to_string())?;
    }
    let mut pares = vec![(nova.path().to_path_buf(), pasta.to_path_buf())];
    pares.extend(
        de_fora
            .iter()
            .map(|(n, lugar, t)| (t.path().join(n), lugar.to_path_buf())),
    );
    let postos = trocar(&pares)?;
    // A pasta saiu de onde estava: não há mais nada temporário para apagar.
    let _ = nova.keep();
    Ok((m, postos))
}

/// 63.11: backup agendado e espelho num segundo lugar que se recusa a encolher. A variável
/// `ZYLOS_BACKUP_A_CADA_HORAS` (1 a 720) manda por cima do ajuste guardado; sem ela, vale
/// `copia` (ligada por padrão). `ZYLOS_BACKUP_MANTER` (padrão 7) é quantos `.zip` ficam em
/// `<pasta>/backups`; com `ZYLOS_COPIA_SEGURA_DESTINO`, a pasta de backups é espelhada lá por
/// [`zylos_evolucao::copia_segura::espelhar`] (pasta de backups que encolheu ou voltou no
/// tempo não substitui a cópia boa).
#[derive(Debug, Clone, PartialEq)]
pub struct Agenda {
    pub horas: u64,
    pub manter: usize,
    pub espelho: Option<PathBuf>,
}

pub fn agenda(
    var: &dyn Fn(&str) -> Option<String>,
    copia: &crate::ajustes::Copia,
) -> Option<Agenda> {
    let horas = match var("ZYLOS_BACKUP_A_CADA_HORAS") {
        Some(bruto) if !bruto.trim().is_empty() => {
            // A variável manda: "0" ou inválida desliga.
            let Some(horas) = bruto
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|h| (1..=720).contains(h))
            else {
                if bruto.trim() != "0" {
                    // Definida mas inválida: avisa, senão a pessoa acha que há cópias.
                    tracing::warn!(
                        valor = %bruto,
                        "ZYLOS_BACKUP_A_CADA_HORAS inválida (use horas de 1 a 720); cópia agendada desligada"
                    );
                }
                return None;
            };
            horas
        }
        _ => {
            if !copia.ligada {
                return None;
            }
            copia.horas
        }
    };
    let manter = var("ZYLOS_BACKUP_MANTER")
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|n| *n >= 1)
        .unwrap_or(copia.manter);
    let espelho = var("ZYLOS_COPIA_SEGURA_DESTINO")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);
    Some(Agenda {
        horas,
        manter,
        espelho,
    })
}

/// Os `.zip` de backup automático (`zylos-AAAAMMDD-HHMMSS.zip`), do mais velho ao mais novo.
fn zips_de_backup(pasta_backups: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(pasta_backups)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_prefix("zylos-"))
                .and_then(|n| n.strip_suffix(".zip"))
                .is_some_and(|ts| {
                    chrono::NaiveDateTime::parse_from_str(ts, "%Y%m%d-%H%M%S").is_ok()
                })
        })
        .collect();
    v.sort();
    v
}

/// Uma volta da agenda: faz o backup se o último tem mais de `horas`, apaga os automáticos
/// mais velhos além de `manter` e espelha. Devolve o que fez, para o registro.
pub fn rodada(
    pasta: &Path,
    lugares: &Lugares,
    a: &Agenda,
    agora: chrono::DateTime<chrono::Utc>,
) -> Result<String, String> {
    let pasta_backups = pasta.join("backups");
    let ultimo = ultima_copia(&pasta_backups);
    // Relógio que voltou (zip "do futuro") não pode travar a agenda: aí faz a cópia.
    if ultimo.is_some_and(|u| {
        let d = agora - u;
        d >= chrono::Duration::zero() && d < chrono::Duration::hours(a.horas as i64)
    }) {
        return Ok("backup recente; nada a fazer".into());
    }
    let destino = pasta_backups.join(format!("zylos-{}.zip", agora.format("%Y%m%d-%H%M%S")));
    // Relógio que voltou para um segundo que já tem cópia: não sobrescreve a cópia.
    if destino.exists() {
        return Ok("backup recente; nada a fazer".into());
    }
    let m = fazer_e_marcar(pasta, lugares, &destino)?;
    let zips = zips_de_backup(&pasta_backups);
    let sobra = zips.len().saturating_sub(a.manter);
    for velho in &zips[..sobra] {
        if let Err(e) = std::fs::remove_file(velho) {
            tracing::warn!(arquivo = %velho.display(), %e, "não apaguei backup velho");
        }
    }
    let mut feito = format!(
        "backup feito: {} ({} arquivos); {sobra} antigo(s) apagado(s)",
        destino.display(),
        m.arquivos
    );
    if let Some(espelho) = &a.espelho {
        let t = zylos_evolucao::copia_segura::espelhar(
            &pasta_backups,
            espelho,
            zylos_evolucao::copia_segura::Limites::default(),
            false,
        )
        .map_err(|e| format!("{feito}; espelho recusado: {e}"))?;
        feito.push_str(&format!("; espelhado ({} arquivos)", t.arquivos));
    }
    Ok(feito)
}

/// A data do `.zip` mais novo de `pasta_backups`, ou `None` se não há cópia.
pub fn ultima_copia(pasta_backups: &Path) -> Option<chrono::DateTime<chrono::Utc>> {
    zips_de_backup(pasta_backups).last().and_then(|p| {
        let n = p.file_name()?.to_str()?;
        let ts = n.strip_prefix("zylos-")?.strip_suffix(".zip")?;
        chrono::NaiveDateTime::parse_from_str(ts, "%Y%m%d-%H%M%S")
            .ok()
            .map(|d| d.and_utc())
    })
}

/// Roda a agenda enquanto o gateway estiver de pé (confere a cada 10 minutos). Relê ambiente
/// e ajustes a cada volta; só começa 2 minutos depois de o gateway subir, para um gateway de
/// teste que vive pouco não copiar nada.
pub async fn manter_agendado(cancelar: tokio_util::sync::CancellationToken) {
    let pasta = zylos_pensar::casa_zylos(&|n| std::env::var(n).ok());
    tokio::select! {
        _ = cancelar.cancelled() => return,
        _ = tokio::time::sleep(std::time::Duration::from_secs(120)) => {}
    }
    loop {
        let ajustes = crate::ajustes::ler_ou_padrao();
        let a = agenda(&|n| std::env::var(n).ok(), &ajustes.copia);
        if let Some(a) = a {
            let p = pasta.clone();
            let volta = move || rodada(&p, &Lugares::do_ambiente(&p), &a, chrono::Utc::now());
            match tokio::task::spawn_blocking(volta).await {
                Ok(Ok(m)) => tracing::info!("{m}"),
                Ok(Err(e)) => tracing::warn!(erro = %e, "backup agendado falhou"),
                Err(e) => tracing::warn!(erro = %e, "backup agendado caiu"),
            }
        }
        tokio::select! {
            _ = cancelar.cancelled() => return,
            _ = tokio::time::sleep(std::time::Duration::from_secs(600)) => {}
        }
    }
}

/// Há um gateway respondendo na porta anunciada em `gateway.json`?
fn gateway_no_ar(pasta: &Path) -> bool {
    let porta = std::fs::read_to_string(pasta.join("gateway.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["porta"].as_u64())
        .and_then(|p| u16::try_from(p).ok());
    porta.is_some_and(|p| {
        std::net::TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], p)),
            std::time::Duration::from_millis(500),
        )
        .is_ok()
    })
}

/// `dados restaurar`: sem `sim`, só conta o que faria (F39.51).
fn restaurar_comando(
    pasta: &Path,
    lugares: &Lugares,
    arquivo: &Path,
    sim: bool,
) -> Result<String, String> {
    if !sim {
        let m = manifesto(arquivo)?;
        let de_fora = m.fora.iter().filter_map(|n| lugares.de_fora(n));
        let mut texto = format!(
            "trocaria o conteúdo de {} pelo do backup de {} (versão {})",
            pasta.display(),
            m.criado_em,
            m.versao_zylos
        );
        for lugar in std::iter::once(pasta).chain(de_fora) {
            if lugar != pasta {
                texto.push_str(&format!("\n  e também {}", lugar.display()));
            }
            if lugar.is_file() || com_conteudo(lugar) {
                texto.push_str(&format!(
                    "\n  o que está lá ficaria em {}",
                    nome_do_anterior(lugar).display()
                ));
            }
        }
        return Err(format!(
            "{texto}{}\nnada foi mudado; rode de novo com --sim",
            sem_os_bots(&m, lugares)
        ));
    }
    if gateway_no_ar(pasta) {
        return Err("o gateway está no ar; feche o zylos antes de restaurar".into());
    }
    let (m, postos) = restaurar(arquivo, pasta, lugares)?;
    let mut texto = format!("restaurado do backup da versão {}", m.versao_zylos);
    for p in &postos {
        texto.push_str(&format!("\n  {}", p.lugar.display()));
        if let Some(a) = &p.antes {
            texto.push_str(&format!("; o que estava lá ficou em {}", a.display()));
        }
    }
    texto.push_str(&sem_os_bots(&m, lugares));
    Ok(texto)
}

/// Cópia feita antes de o zylos levar os bots de fora da pasta de dados: quem restaura precisa
/// saber que eles não voltam dela.
fn sem_os_bots(m: &Manifesto, lugares: &Lugares) -> String {
    match lugares.de_fora("bots") {
        Some(lugar) if !m.fora.iter().any(|n| n == "bots") => format!(
            "\n  atenção: este backup não traz os bots de {}; eles ficam como estão",
            lugar.display()
        ),
        _ => String::new(),
    }
}

/// F18.4: `zylos-gateway dados backup [saida.zip]` e `zylos-gateway dados restaurar <arquivo.zip>`.
/// Devolve `None` se os argumentos não são deste comando (o gateway sobe normal), ou o código
/// de saída. Restaurar pede o gateway parado: a pasta antiga vira `<pasta>.antes-<data>`.
pub fn linha_de_comando(args: &[String]) -> Option<i32> {
    if args.first().map(String::as_str) != Some("dados") {
        return None;
    }
    let pasta = zylos_pensar::casa_zylos(&|n| std::env::var(n).ok());
    let lugares = Lugares::do_ambiente(&pasta);
    let r = match (args.get(1).map(String::as_str), args.get(2)) {
        (Some("backup"), saida) => {
            let destino = saida
                .map(PathBuf::from)
                .unwrap_or_else(|| destino_padrao(&pasta));
            fazer_e_marcar(&pasta, &lugares, &destino).map(|m| {
                format!(
                    "backup feito: {} ({} bancos, {} arquivos)",
                    destino.display(),
                    m.bancos.len(),
                    m.arquivos
                )
            })
        }
        (Some("restaurar"), Some(arq)) => restaurar_comando(
            &pasta,
            &lugares,
            Path::new(arq),
            args.get(3).map(String::as_str) == Some("--sim"),
        ),
        _ => Err(
            "uso: zylos-gateway dados backup [saida.zip] | dados restaurar <arquivo.zip> --sim"
                .into(),
        ),
    };
    Some(match r {
        Ok(msg) => {
            println!("{msg}");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn troca_que_falha_devolve_a_pasta_anterior() {
        let mae = tempfile::tempdir().unwrap();
        let pasta = mae.path().join(".zylos");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(pasta.join("marcador"), "original").unwrap();
        assert!(trocar(&[(mae.path().join("nao-existe"), pasta.clone())]).is_err());
        assert_eq!(
            std::fs::read_to_string(pasta.join("marcador")).unwrap(),
            "original"
        );
    }

    #[test]
    fn restaurar_sem_sim_nao_muda_nada() {
        let mae = tempfile::tempdir().unwrap();
        let (origem, pasta) = (mae.path().join("origem"), mae.path().join("atual"));
        for p in [&origem, &pasta] {
            std::fs::create_dir_all(p).unwrap();
        }
        pasta_com_dados(&origem);
        std::fs::write(pasta.join("marcador"), "original").unwrap();
        let zip = mae.path().join("b.zip");
        fazer(&origem, &Lugares::default(), &zip).unwrap();
        let recusa = restaurar_comando(&pasta, &Lugares::default(), &zip, false).unwrap_err();
        assert!(recusa.contains("rode de novo com --sim"), "{recusa}");
        assert_eq!(
            std::fs::read_to_string(pasta.join("marcador")).unwrap(),
            "original"
        );
        assert!(!pasta.join("metas.db").exists());
    }

    #[test]
    fn pasta_em_uso_diz_para_fechar_o_zylos() {
        let erro = std::io::Error::from_raw_os_error;
        for codigo in [5, 32] {
            let m = motivo_da_troca(true, &erro(codigo));
            assert!(
                m.contains("feche o zylos") && m.contains("tente de novo"),
                "{m}"
            );
        }
        assert!(!motivo_da_troca(true, &erro(2)).contains("feche o zylos"));
        assert!(!motivo_da_troca(false, &erro(5)).contains("feche o zylos"));
    }

    fn pasta_com_dados(d: &Path) {
        let c = rusqlite::Connection::open(d.join("metas.db")).unwrap();
        c.query_row("PRAGMA journal_mode=WAL", [], |_| Ok(()))
            .unwrap();
        c.execute_batch(
            "PRAGMA user_version = 3; CREATE TABLE t(x); INSERT INTO t VALUES ('lançar a 2.0');",
        )
        .unwrap();
        std::fs::create_dir_all(d.join("bots/analista")).unwrap();
        std::fs::write(d.join("bots/analista/bot.toml"), "provedor = \"x\"\n").unwrap();
        std::fs::create_dir_all(d.join("modelos")).unwrap();
        std::fs::write(d.join("modelos/grande.onnx"), vec![0u8; 1024]).unwrap();
        std::fs::create_dir_all(d.join("navegador-bots/x")).unwrap();
        std::fs::write(d.join("navegador-bots/x/Cookies"), "falso").unwrap();
        // A conexão fica aberta (com o -wal cheio) durante o backup, como no gateway.
        std::mem::forget(c);
    }

    #[test]
    fn backup_deixa_marcador_e_a_saude_so_aceita_o_recente() {
        let a = tempfile::tempdir().unwrap();
        pasta_com_dados(a.path());
        let agora = chrono::Utc::now();
        // Sem backup ainda: sem prova, alerta.
        let v = crate::saude::verificacoes(a.path(), agora);
        assert_eq!(v["backup"].reason, "marcador_ausente", "{v:?}");
        fazer_e_marcar(
            a.path(),
            &Lugares::default(),
            &a.path().join("backups/z.zip"),
        )
        .unwrap();
        let v = crate::saude::verificacoes(a.path(), agora + chrono::Duration::minutes(1));
        assert_eq!(v["backup"].reason, "verificou", "{v:?}");
        let velho = agora + chrono::Duration::days(crate::saude::BACKUP_IDADE_MAXIMA_DIAS + 1);
        let v = crate::saude::verificacoes(a.path(), velho);
        assert_eq!(v["backup"].reason, "verificacao_parou", "{v:?}");
        // Backup que falha deixa marcador de falha.
        // Destino dentro de um arquivo comum: falha em qualquer sistema (no Windows,
        // `/proc/...` vira `C:\proc\...` e pode ser criado).
        let arquivo = a.path().join("nao-e-pasta");
        std::fs::write(&arquivo, b"x").unwrap();
        assert!(fazer_e_marcar(a.path(), &Lugares::default(), &arquivo.join("z.zip")).is_err());
        let v = crate::saude::verificacoes(a.path(), agora + chrono::Duration::minutes(2));
        assert_eq!(v["backup"].reason, "verificacao_falhou", "{v:?}");
    }

    /// F89.11: as páginas, os textos anteriores e o índice da busca voltam da cópia.
    #[tokio::test]
    async fn o_caderno_entra_na_copia_de_seguranca() {
        use zylos_cerebro::cabecalho::Tipo;
        use zylos_cerebro::cofre::{Autor, Cerebro, Nova};

        let a = tempfile::tempdir().unwrap();
        let cadernos = crate::caderno_api::Cadernos::novo(a.path().join("cerebro"));
        let caderno = cadernos.do_tenant("local").unwrap();
        let nova = Nova {
            autor: Autor::Pessoa,
            tipo: Tipo::Nota,
            cliente: Some("Alfa"),
            caderno: "",
            titulo: "Prazo",
            corpo: "um",
        };
        let id = caderno.criar(&nova).unwrap().id;
        let pagina = caderno.gravar(&id, "dois", 1, Autor::Pessoa).unwrap();
        cadernos
            .busca("local")
            .unwrap()
            .atualizar_tudo()
            .await
            .unwrap();
        let zip = a.path().join("backups/z.zip");
        fazer(a.path(), &Lugares::default(), &zip).unwrap();

        let destino = a.path().join("voltou");
        restaurar(&zip, &destino, &Lugares::default()).unwrap();
        assert!(destino.join("cerebro/.zylos/busca.db").is_file());
        let voltou = Cerebro::abrir(&destino.join("cerebro")).unwrap();
        assert_eq!(voltou.ler(&id).unwrap().corpo, pagina.corpo);
        assert_eq!(voltou.versoes(&id).unwrap().len(), 2);
    }

    #[test]
    fn backup_e_restauracao_entre_duas_pastas() {
        let a = tempfile::tempdir().unwrap();
        pasta_com_dados(a.path());
        let zip = a.path().join("backups/zylos.zip");
        let m = fazer(a.path(), &Lugares::default(), &zip).unwrap();
        assert_eq!(m.formato, FORMATO);
        assert_eq!(
            m.bancos,
            vec![Banco {
                nome: "metas.db".into(),
                user_version: 3
            }]
        );
        assert_eq!(
            m.arquivos, 2,
            "banco e bot; modelos/, backups/ e os logins ficam fora"
        );
        assert_eq!(manifesto(&zip).unwrap(), m);

        let b = tempfile::tempdir().unwrap();
        let destino = b.path().join("dados");
        std::fs::create_dir_all(&destino).unwrap();
        std::fs::write(destino.join("velho.txt"), "x").unwrap();
        let (_, postos) = restaurar(&zip, &destino, &Lugares::default()).unwrap();
        let antes = postos[0]
            .antes
            .clone()
            .expect("a pasta anterior fica guardada");
        assert!(antes.join("velho.txt").is_file());
        assert!(!destino.join("velho.txt").exists());
        assert!(destino.join("bots/analista/bot.toml").is_file());
        assert!(!destino.join("modelos").exists());
        let c = rusqlite::Connection::open(destino.join("metas.db")).unwrap();
        let x: String = c.query_row("SELECT x FROM t", [], |r| r.get(0)).unwrap();
        assert_eq!(x, "lançar a 2.0");
        let uv: i64 = c
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(uv, 3);
    }

    /// O app do Windows numa pasta de teste: dados num lugar, `.zylos` noutro.
    fn app(raiz: &Path) -> (PathBuf, PathBuf, Lugares) {
        let (dados, usuario) = (raiz.join("Zylos"), raiz.join("usuario"));
        let lugares = Lugares::de(&dados, &|n| match n {
            "ZYLOS_DESKTOP_DADOS" => Some(dados.display().to_string()),
            "USERPROFILE" => Some(usuario.display().to_string()),
            _ => None,
        });
        (dados, usuario.join(".zylos"), lugares)
    }

    fn gravar(arquivo: PathBuf, texto: &str) {
        std::fs::create_dir_all(arquivo.parent().unwrap()).unwrap();
        std::fs::write(arquivo, texto).unwrap();
    }

    fn ler(arquivo: PathBuf) -> String {
        std::fs::read_to_string(arquivo).unwrap()
    }

    /// Cópia do app com dois bots, as fichas e uma sobra antiga de bots na pasta de dados.
    fn copia_do_app(raiz: &Path) -> PathBuf {
        let (dados, casa, lugares) = app(raiz);
        gravar(dados.join("desktop.json"), "{}");
        gravar(dados.join("bots/analista/bot.toml"), "sobra");
        gravar(casa.join("bots/analista/bot.toml"), "em uso");
        gravar(
            casa.join("bots/modelos/ALMA.md"),
            "nome igual ao de uma pasta de fora",
        );
        gravar(casa.join("provedores.toml"), "fichas");
        gravar(casa.join("gatilhos/segredo"), "falso");
        gravar(casa.join("aprovacao.chave"), "falsa");
        let zip = raiz.join("z.zip");
        let m = fazer(&dados, &lugares, &zip).unwrap();
        assert_eq!(m.fora, ["bots", "provedores.toml", "gatilhos"]);
        assert_eq!(m.arquivos, 6, "a chave de aprovação não vai");
        zip
    }

    #[test]
    fn os_bots_do_app_entram_na_copia_e_voltam_para_a_casa() {
        let a = tempfile::tempdir().unwrap();
        let zip = copia_do_app(a.path());
        let b = tempfile::tempdir().unwrap();
        let (dados, casa, lugares) = app(b.path());
        gravar(casa.join("bots/novo/bot.toml"), "só deste computador");
        gravar(casa.join("provedores.toml"), "antigas");

        let previa = restaurar_comando(&dados, &lugares, &zip, false).unwrap_err();
        assert!(
            previa.contains(&format!("{}", casa.join("bots").display())),
            "{previa}"
        );
        assert_eq!(ler(casa.join("provedores.toml")), "antigas");

        let (_, postos) = restaurar(&zip, &dados, &lugares).unwrap();
        assert!(dados.join("desktop.json").is_file());
        assert!(!dados.join(FORA).exists());
        assert_eq!(ler(casa.join("bots/analista/bot.toml")), "em uso");
        assert!(casa.join("bots/modelos/ALMA.md").is_file());
        assert_eq!(ler(casa.join("provedores.toml")), "fichas");
        assert_eq!(ler(casa.join("gatilhos/segredo")), "falso");
        let antes = |i: usize| postos[i].antes.clone().unwrap();
        assert!(antes(1).join("novo/bot.toml").is_file());
        assert_eq!(ler(antes(2)), "antigas");
        let sobras = std::fs::read_dir(&casa).unwrap().flatten();
        let sobras: Vec<_> = sobras
            .filter(|e| e.file_name().to_string_lossy().starts_with(".zylos-rest"))
            .collect();
        assert!(sobras.is_empty(), "{sobras:?}");
    }

    /// Ensaio noutra pasta, ou servidor: tudo volta dentro da pasta de dados.
    #[test]
    fn copia_do_app_restaurada_noutra_pasta_poe_os_bots_dentro_dela() {
        let a = tempfile::tempdir().unwrap();
        let zip = copia_do_app(a.path());
        let d = a.path().join("ensaio");
        let (_, postos) = restaurar(&zip, &d, &Lugares::default()).unwrap();
        assert_eq!(postos.len(), 1);
        assert_eq!(ler(d.join("bots/analista/bot.toml")), "em uso");
        assert_eq!(ler(d.join("provedores.toml")), "fichas");
        assert!(!d.join(FORA).exists());
    }

    #[test]
    fn troca_que_falha_no_meio_desfaz_as_anteriores() {
        let t = tempfile::tempdir().unwrap();
        let p = |n: &str| t.path().join(n);
        gravar(p("dados/a"), "atual");
        gravar(p("nova/a"), "restaurado");
        gravar(p("bots/b"), "atual");
        let pares = [(p("nova"), p("dados")), (p("nao-existe"), p("bots"))];
        assert!(trocar(&pares).is_err());
        assert_eq!(ler(p("dados/a")), "atual");
        assert_eq!(ler(p("nova/a")), "restaurado");
        assert_eq!(ler(p("bots/b")), "atual");
    }

    #[test]
    fn copia_antiga_avisa_que_os_bots_nao_vem() {
        let t = tempfile::tempdir().unwrap();
        let (dados, casa, lugares) = app(t.path());
        gravar(dados.join("desktop.json"), "{}");
        gravar(casa.join("bots/analista/bot.toml"), "atual");
        let zip = t.path().join("z.zip");
        fazer(&dados, &Lugares::default(), &zip).unwrap();
        let r = restaurar_comando(&dados, &lugares, &zip, true).unwrap();
        assert!(r.contains("não traz os bots"), "{r}");
        assert_eq!(ler(casa.join("bots/analista/bot.toml")), "atual");
    }

    #[cfg(unix)]
    #[test]
    fn so_o_dono_le_a_copia() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let zip = copia_do_app(t.path());
        let modo = std::fs::metadata(zip).unwrap().permissions().mode();
        assert_eq!(modo & 0o777, 0o600);
    }

    #[test]
    fn recusa_backup_de_versao_mais_nova() {
        let a = tempfile::tempdir().unwrap();
        pasta_com_dados(a.path());
        let zip = a.path().join("b.zip");
        fazer(a.path(), &Lugares::default(), &zip).unwrap();
        // Reescreve o manifesto com uma versão do futuro.
        let mut m = manifesto(&zip).unwrap();
        m.versao_zylos = "99.0.0".into();
        let novo = a.path().join("futuro.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&novo).unwrap());
        z.start_file(MANIFESTO, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(&serde_json::to_vec(&m).unwrap()).unwrap();
        z.finish().unwrap();
        let destino = a.path().join("restaurado");
        let e = restaurar(&novo, &destino, &Lugares::default()).unwrap_err();
        assert!(e.contains("mais nova"), "{e}");
        assert!(!destino.exists(), "nada mudou");
    }

    #[test]
    fn recusa_caminho_para_fora() {
        let a = tempfile::tempdir().unwrap();
        let zip = a.path().join("mau.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&zip).unwrap());
        let op = zip::write::SimpleFileOptions::default();
        z.start_file(MANIFESTO, op).unwrap();
        z.write_all(
            &serde_json::to_vec(&Manifesto {
                formato: 1,
                versao_zylos: "0.0.1".into(),
                criado_em: String::new(),
                bancos: vec![],
                arquivos: 1,
                fora: vec![],
            })
            .unwrap(),
        )
        .unwrap();
        z.start_file("../fora.txt", op).unwrap();
        z.write_all(b"x").unwrap();
        z.finish().unwrap();
        let e = restaurar(&zip, &a.path().join("d"), &Lugares::default()).unwrap_err();
        assert!(e.contains("recusado"), "{e}");
        assert!(!a.path().join("fora.txt").exists());
    }

    #[test]
    fn compara_versoes() {
        assert!(versao("1.10.0") > versao("1.9.9"));
        assert_eq!(versao("1.1.0-beta.1"), (1, 1, 0));
    }

    #[test]
    fn agenda_com_padrao_ligado() {
        let amb = |pares: &'static [(&'static str, &'static str)]| {
            move |n: &str| {
                pares
                    .iter()
                    .find(|(k, _)| *k == n)
                    .map(|(_, v)| v.to_string())
            }
        };
        let padrao = crate::ajustes::Copia {
            ligada: true,
            horas: 24,
            manter: 7,
        };
        let a = agenda(&amb(&[]), &padrao).unwrap();
        assert_eq!((a.horas, a.manter, a.espelho), (24, 7, None));
        // A variável vence o ajuste.
        let a = agenda(
            &amb(&[("ZYLOS_BACKUP_A_CADA_HORAS", "12")]),
            &crate::ajustes::Copia {
                ligada: false,
                horas: 24,
                manter: 3,
            },
        )
        .unwrap();
        assert_eq!((a.horas, a.manter), (12, 3));
        // "0" desliga, mesmo com o ajuste ligado.
        assert_eq!(
            agenda(&amb(&[("ZYLOS_BACKUP_A_CADA_HORAS", "0")]), &padrao),
            None
        );
        // Ajustes desligados, sem variável: desligado.
        assert_eq!(
            agenda(
                &amb(&[]),
                &crate::ajustes::Copia {
                    ligada: false,
                    horas: 24,
                    manter: 7,
                }
            ),
            None
        );
        // Variável vazia não manda: vale o ajuste.
        let a = agenda(
            &amb(&[("ZYLOS_BACKUP_A_CADA_HORAS", "  ")]),
            &crate::ajustes::Copia {
                ligada: true,
                horas: 48,
                manter: 2,
            },
        )
        .unwrap();
        assert_eq!((a.horas, a.manter), (48, 2));
    }

    #[test]
    fn falha_no_meio_nao_deixa_zip_nem_parcial() {
        let a = tempfile::tempdir().unwrap();
        std::fs::write(a.path().join("dado.txt"), "x").unwrap();
        std::fs::write(a.path().join("quebrado.db"), "isto nao e um banco sqlite").unwrap();
        let destino = a.path().join("saida.zip");
        let r = fazer(a.path(), &Lugares::default(), &destino);
        assert!(r.is_err());
        assert!(!destino.exists());
        assert!(!Path::new(&format!("{}.parcial", destino.display())).exists());
    }

    /// Um bot trabalhando durante a cópia agendada: a casa do programa fica de fora, e o que some
    /// entre a lista e a cópia não derruba o resto.
    #[test]
    fn arquivo_que_some_no_meio_nao_derruba_a_copia() {
        let a = tempfile::tempdir().unwrap();
        let p = a.path();
        let casa = p.join("bots/ana/.zylos/tmp-1a2b");
        std::fs::create_dir_all(&casa).unwrap();
        std::fs::write(casa.join("em-uso.txt"), "x").unwrap();
        for nome in ["fica.txt", "some.txt"] {
            std::fs::write(p.join(nome), nome).unwrap();
        }
        for nome in ["fica.db", "some.db"] {
            let c = rusqlite::Connection::open(p.join(nome)).unwrap();
            c.execute("CREATE TABLE t (x)", []).unwrap();
        }
        let (lista, _) = listar(p, &Lugares::default()).unwrap();
        assert!(!lista.iter().any(|(_, r)| casa_de_execucao(r)), "{lista:?}");
        std::fs::remove_file(p.join("some.txt")).unwrap();
        std::fs::remove_file(p.join("some.db")).unwrap();

        let zip = p.join("saida.zip");
        let m = escrever_lista(&lista, Vec::new(), &zip, &zip).unwrap();
        assert_eq!(m.arquivos, 2);
        assert_eq!(m.bancos.len(), 1);
        let z = zip::ZipArchive::new(std::fs::File::open(&zip).unwrap()).unwrap();
        let mut nomes: Vec<_> = z.file_names().map(|n| n.unwrap().into_owned()).collect();
        nomes.sort_unstable();
        assert_eq!(nomes, ["fica.db", "fica.txt", MANIFESTO]);

        // A pasta de dados que não existe continua sendo erro, e não uma cópia vazia.
        assert!(listar(&p.join("nao-existe"), &Lugares::default()).is_err());
    }

    #[test]
    fn rodada_faz_poda_e_espelha_e_nao_repete_cedo() {
        let a = tempfile::tempdir().unwrap();
        let fora = tempfile::tempdir().unwrap();
        std::fs::write(a.path().join("dado.txt"), "x").unwrap();
        let ag = Agenda {
            horas: 24,
            manter: 2,
            espelho: Some(fora.path().join("espelho")),
        };
        let t0 = chrono::Utc::now();
        for d in 0..3 {
            let r = rodada(
                a.path(),
                &Lugares::default(),
                &ag,
                t0 + chrono::Duration::days(d),
            )
            .unwrap();
            assert!(r.contains("backup feito"), "{r}");
        }
        assert_eq!(zips_de_backup(&a.path().join("backups")).len(), 2);
        let r = rodada(
            a.path(),
            &Lugares::default(),
            &ag,
            t0 + chrono::Duration::days(2) + chrono::Duration::hours(1),
        );
        assert_eq!(r.unwrap(), "backup recente; nada a fazer");
        // Relógio que voltou para antes do último zip: faz a cópia em vez de travar.
        let r = rodada(
            a.path(),
            &Lugares::default(),
            &ag,
            t0 + chrono::Duration::days(1) + chrono::Duration::minutes(30),
        )
        .unwrap();
        assert!(r.contains("backup feito"), "{r}");
        assert!(fora
            .path()
            .join("espelho")
            .join(".testemunha.json")
            .exists());
        // A pasta de backups some: o espelho recusa trocar a cópia boa.
        for z in zips_de_backup(&a.path().join("backups")) {
            std::fs::remove_file(z).unwrap();
        }
        std::fs::write(a.path().join("backups/zylos-20000101-000000.zip"), "").unwrap();
        let ag1 = Agenda { manter: 1, ..ag };
        let e = rodada(
            a.path(),
            &Lugares::default(),
            &ag1,
            t0 + chrono::Duration::days(9),
        )
        .unwrap_err();
        assert!(e.contains("espelho recusado"), "{e}");
    }
}
