//! Arquivos do PC (88.5 e 88.6): o bot lê, cria, edita, move e manda para a lixeira dentro das
//! pastas que a pessoa liberou para ele, ou em todo o disco no modo "computador inteiro".
//!
//! As regras olham sempre o caminho real (links já seguidos). Pastas do sistema, nomes que
//! começam com ponto, credenciais e nomes com palavra bloqueada (senha, banco) ficam de fora
//! mesmo liberados. Nada é sobrescrito nem apagado de vez, e o conteúdo nunca vai para log.

use std::ffi::OsString;
use std::io::Read;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::Digest;

use super::regras::{normalizar, palavra_bloqueada};
use super::{quem_usa, renomear, Recusa};

const MAX_LISTA: usize = 500;
const MAX_ACHADOS: usize = 200;
const MAX_VISTOS: usize = 100_000;
const MAX_TEXTO: u64 = 1024 * 1024;
/// O maior arquivo que vai ou volta entre o PC e o espaço de trabalho.
pub const MAX_ARQUIVO: u64 = 20 * 1024 * 1024;

const NAO_LIBERADA: &str =
    "essa pasta não está liberada para este bot (Preferências → Controle do computador)";

/// Uma pasta que a pessoa liberou para um bot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastaDoPc {
    pub caminho: PathBuf,
    /// `false` = só leitura.
    #[serde(default)]
    pub escrita: bool,
}

/// O que este bot alcança.
pub struct Alcance<'a> {
    pub pastas: &'a [PastaDoPc],
    /// Modo "computador inteiro": todo o disco local, com escrita.
    pub inteiro: bool,
    /// As mesmas palavras que bloqueiam títulos de janela.
    pub bloqueados: &'a [String],
}

/// Pastas do sistema na raiz de qualquer disco (sem acento, em minúsculas).
const DO_SISTEMA: &[&str] = if cfg!(windows) {
    &[
        "windows",
        "windows.old",
        "program files",
        "program files (x86)",
        "programdata",
        "documents and settings",
        "system volume information",
        "recovery",
        "boot",
        "efi",
        "pagefile.sys",
        "hiberfil.sys",
        "swapfile.sys",
        "bootmgr",
        "bootnxt",
        "ntldr",
    ]
} else {
    &[
        "etc", "usr", "bin", "sbin", "lib", "lib64", "boot", "proc", "sys", "dev", "var", "run",
        "root", "system", "library", "private",
    ]
};

const EXTENSOES_DE_CREDENCIAL: &[&str] = &[
    "kdbx", "kdb", "pem", "key", "pfx", "p12", "ppk", "ovpn", "rdp", "jks",
];
const ARQUIVOS_DE_CREDENCIAL: &[&str] = &[
    "id_rsa",
    "id_ed25519",
    "id_ecdsa",
    "credentials.json",
    "cookies",
    "login data",
    "ntuser.dat",
];

/// Extensões que rodam sozinhas com um duplo clique.
const EXECUTAVEIS: &[&str] = &[
    "exe",
    "com",
    "bat",
    "cmd",
    "ps1",
    "psm1",
    "vbs",
    "vbe",
    "js",
    "jse",
    "wsf",
    "wsh",
    "msi",
    "msp",
    "msc",
    "scr",
    "lnk",
    "url",
    "reg",
    "hta",
    "cpl",
    "dll",
    "pif",
    "jar",
    "inf",
    "scf",
    "chm",
    "appref-ms",
    "xll",
    "command",
    "desktop",
    "app",
];

fn minusculas(p: &Path) -> Vec<String> {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect()
}

/// `p` é `base` ou está dentro dela? No Windows, sem diferença de maiúsculas.
fn dentro_de(p: &Path, base: &Path) -> bool {
    if cfg!(windows) {
        minusculas(p).starts_with(&minusculas(base))
    } else {
        p.starts_with(base)
    }
}

/// Segue os links até o caminho real. No Windows tira o prefixo `\\?\` de disco local e recusa
/// o que sobrar com ele (rede, volume sem letra).
fn real(p: &Path) -> Result<PathBuf, Recusa> {
    let r = p
        .canonicalize()
        .map_err(|e| Recusa::falhou(format!("não deu para abrir o caminho: {e}")))?;
    if !cfg!(windows) {
        return Ok(r);
    }
    let t = r.to_string_lossy();
    let sem = t.strip_prefix(r"\\?\").unwrap_or(&t);
    if !sem.as_bytes().get(1).is_some_and(|c| *c == b':') {
        return Err(Recusa::negada("só pastas dos discos deste computador"));
    }
    Ok(PathBuf::from(sem))
}

/// A pasta temporária dos testes fica dentro de uma pasta do sistema em alguns computadores.
fn sem_o_temporario_dos_testes(p: &Path) -> &Path {
    #[cfg(test)]
    if let Some(t) = real(&std::env::temp_dir()).ok().filter(|t| dentro_de(p, t)) {
        let n = t.components().count();
        let mut resto = p.components();
        resto.by_ref().take(n).for_each(drop);
        return resto.as_path();
    }
    p
}

/// Por que este caminho real fica sempre de fora, se ficar.
fn proibido(p: &Path, bloqueados: &[String]) -> Option<String> {
    // Os bots, as chaves e a configuração do próprio Zylos.
    let do_zylos = [crate::pastas::casa(), crate::pastas::pasta_bots()];
    if do_zylos.into_iter().flatten().any(|z| {
        let z = real(&z).unwrap_or(z);
        dentro_de(p, &z)
    }) {
        return Some("é uma pasta do próprio Zylos".into());
    }
    let nomes = sem_o_temporario_dos_testes(p)
        .components()
        .filter_map(|c| match c {
            Component::Normal(n) => Some(n.to_string_lossy().into_owned()),
            _ => None,
        });
    for (i, nome) in nomes.enumerate() {
        let n = nome.to_lowercase();
        if (i == 0 && p.is_absolute() && DO_SISTEMA.contains(&n.as_str()))
            || n.starts_with('$')
            || (cfg!(windows) && n == "appdata")
            || (cfg!(target_os = "macos") && n == "library")
        {
            return Some(format!("\"{nome}\" é uma pasta do sistema"));
        }
        if n.starts_with('.') {
            return Some(format!(
                "\"{nome}\" começa com ponto (configuração ou chave)"
            ));
        }
        let extensao = n.rsplit_once('.').map_or("", |(_, e)| e);
        if EXTENSOES_DE_CREDENCIAL.contains(&extensao)
            || ARQUIVOS_DE_CREDENCIAL.contains(&n.as_str())
        {
            return Some(format!("\"{nome}\" é arquivo de credencial"));
        }
        let limpo = normalizar(&nome);
        if let Some(b) = palavra_bloqueada(&limpo, bloqueados) {
            return Some(format!("o nome \"{nome}\" tem a palavra bloqueada \"{b}\""));
        }
    }
    None
}

/// `con`, `nul`, `com1`... abrem dispositivos no Windows, com qualquer extensão.
fn reservado(nome: &str) -> bool {
    let base = nome.split('.').next().unwrap_or(nome).trim().to_lowercase();
    let porta = |p: &str| {
        base.strip_prefix(p)
            .is_some_and(|n| n.chars().count() == 1 && n != "0")
    };
    matches!(base.as_str(), "con" | "prn" | "aux" | "nul") || porta("com") || porta("lpt")
}

/// Confere o caminho pedido e devolve o real, que é o que se abre.
fn resolver(alcance: &Alcance, caminho: &str, escrita: bool) -> Result<PathBuf, Recusa> {
    let p = Path::new(caminho);
    if caminho.chars().any(char::is_control) || caminho.starts_with(r"\\") || !p.is_absolute() {
        return Err(Recusa::invalida(
            "use o caminho completo de um disco deste computador (ex.: o de computador.pastas_liberadas)",
        ));
    }
    for c in p.components() {
        match c {
            Component::ParentDir => {
                return Err(Recusa::invalida("o caminho não pode ter \"..\""));
            }
            Component::Normal(n) => {
                let n = n.to_string_lossy();
                if n.contains(':') || n.ends_with(['.', ' ']) || reservado(&n) {
                    return Err(Recusa::invalida(format!("nome não aceito: \"{n}\"")));
                }
            }
            _ => {}
        }
    }
    // Segue os links do pedaço que existe; o resto ainda vai ser criado. Um link quebrado
    // conta como existente, para ninguém criar através dele.
    let mut existe = p;
    let mut resto: Vec<OsString> = Vec::new();
    while existe.symlink_metadata().is_err() {
        let (Some(pai), Some(nome)) = (existe.parent(), existe.file_name()) else {
            return Err(Recusa::invalida("esse disco não existe"));
        };
        resto.push(nome.to_os_string());
        existe = pai;
    }
    let mut achado = real(existe)?;
    achado.extend(resto.into_iter().rev());

    if let Some(motivo) = proibido(&achado, alcance.bloqueados) {
        return Err(Recusa::negada(format!("fora do alcance do bot: {motivo}")));
    }
    if alcance.inteiro {
        return Ok(achado);
    }
    let da_pessoa: Vec<_> = alcance
        .pastas
        .iter()
        .filter(|l| real(&l.caminho).is_ok_and(|base| dentro_de(&achado, &base)))
        .collect();
    if da_pessoa.is_empty() {
        return Err(Recusa::negada(NAO_LIBERADA));
    }
    if escrita && !da_pessoa.iter().any(|l| l.escrita) {
        return Err(Recusa::negada(
            "essa pasta está liberada só para leitura para este bot",
        ));
    }
    Ok(achado)
}

fn que_existe(alcance: &Alcance, caminho: &str, escrita: bool) -> Result<PathBuf, Recusa> {
    let p = resolver(alcance, caminho, escrita)?;
    if p.exists() {
        Ok(p)
    } else {
        Err(Recusa::invalida("esse caminho não existe"))
    }
}

/// Um arquivo comum (nunca pasta, dispositivo nem fila) de até `max` bytes.
fn abrir_comum(p: &Path, max: u64) -> Result<Vec<u8>, Recusa> {
    let falha = |e: std::io::Error| Recusa::falhou(format!("não deu para ler o arquivo: {e}"));
    // Um cano (FIFO) travaria já ao abrir.
    if !p.is_file() {
        return Err(Recusa::invalida("isso não é um arquivo"));
    }
    // O limite vale para o que foi lido, não para um tamanho medido antes.
    let mut bytes = Vec::new();
    std::fs::File::open(p)
        .and_then(|f| f.take(max + 1).read_to_end(&mut bytes))
        .map_err(falha)?;
    if bytes.len() as u64 > max {
        return Err(Recusa::invalida(format!(
            "o arquivo passa do limite daqui, que é {max} bytes"
        )));
    }
    Ok(bytes)
}

fn recusar_executavel(p: &Path) -> Result<(), Recusa> {
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if EXECUTAVEIS.contains(&ext.as_str()) {
        return Err(Recusa::negada(format!(
            "o agente não cria nem muda arquivo .{ext}, que roda sozinho"
        )));
    }
    Ok(())
}

/// A raiz do disco, a pasta pessoal, as pastas dela (Documentos, Área de Trabalho) e as pastas
/// liberadas (ou o que as contém) não saem do lugar.
fn recusar_pasta_base(p: &Path, alcance: &Alcance) -> Result<(), Recusa> {
    let casa = dirs::home_dir().and_then(|h| real(&h).ok());
    let da_casa = casa.is_some_and(|h| {
        dentro_de(&h, p) || (p.is_dir() && p.parent().is_some_and(|pai| pai == h))
    });
    let liberada = alcance
        .pastas
        .iter()
        .any(|l| real(&l.caminho).is_ok_and(|base| dentro_de(&base, p)));
    if p.parent().is_none() || da_casa || liberada {
        return Err(Recusa::negada(
            "essa pasta é base do computador ou foi liberada pela pessoa: não pode ser movida nem apagada",
        ));
    }
    Ok(())
}

fn campo<'a>(a: &'a Value, nome: &str) -> Result<&'a str, Recusa> {
    a[nome]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| Recusa::invalida(format!("falta {nome}")))
}

fn nome_de(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn resposta(texto: impl Into<String>, dados: Value) -> Result<Value, Recusa> {
    Ok(json!({ "texto": texto.into(), "dados": dados }))
}

/// Atende uma ação de arquivo. `seguir` diz se a pessoa não parou e ainda há prazo.
pub fn atender(
    acao: &str,
    a: &Value,
    alcance: &Alcance,
    seguir: &dyn Fn() -> bool,
) -> Result<Value, Recusa> {
    match acao {
        "pastas_liberadas" => pastas_liberadas(alcance),
        "listar_pasta" => listar(&que_existe(alcance, campo(a, "caminho")?, false)?, alcance),
        "procurar_arquivo" => procurar(
            &que_existe(alcance, campo(a, "caminho")?, false)?,
            campo(a, "nome")?,
            alcance,
            seguir,
        ),
        "ler_arquivo" => {
            let p = que_existe(alcance, campo(a, "caminho")?, false)?;
            let texto = String::from_utf8(abrir_comum(&p, MAX_TEXTO)?).map_err(|_| {
                Recusa::invalida("não é um arquivo de texto: use computador.trazer_arquivo")
            })?;
            let tamanho = texto.len();
            resposta(texto, json!({ "caminho": p, "tamanho": tamanho }))
        }
        "trazer_arquivo" => {
            let p = que_existe(alcance, campo(a, "caminho")?, false)?;
            let bytes = abrir_comum(&p, MAX_ARQUIVO)?;
            let nome = nome_de(&p);
            resposta(
                format!("{nome}, {} bytes", bytes.len()),
                json!({
                    "nome": nome,
                    "sha256": format!("{:x}", sha2::Sha256::digest(&bytes)),
                    "conteudo_base64": base64::engine::general_purpose::STANDARD.encode(&bytes),
                }),
            )
        }
        "escrever_arquivo" => {
            let bytes = match (a["texto"].as_str(), a["conteudo_base64"].as_str()) {
                (Some(t), None) => t.as_bytes().to_vec(),
                (None, Some(b)) => base64::engine::general_purpose::STANDARD
                    .decode(b)
                    .map_err(|e| Recusa::invalida(format!("conteúdo inválido: {e}")))?,
                _ => return Err(Recusa::invalida("mande o texto ou o arquivo, um dos dois")),
            };
            escrever(&resolver(alcance, campo(a, "caminho")?, true)?, &bytes)
        }
        "editar_arquivo" => editar(
            &que_existe(alcance, campo(a, "caminho")?, true)?,
            campo(a, "antes")?,
            a["depois"]
                .as_str()
                .ok_or_else(|| Recusa::invalida("falta depois"))?,
        ),
        "mover_arquivo" => {
            let de = que_existe(alcance, campo(a, "de")?, true)?;
            let para = resolver(alcance, campo(a, "para")?, true)?;
            recusar_pasta_base(&de, alcance)?;
            recusar_executavel(&para)?;
            mover(&de, &para, alcance)
        }
        "renomear_arquivos" => renomear_varios(a, alcance, seguir),
        "quem_usa_arquivo" => quem_usa(&que_existe(alcance, campo(a, "caminho")?, false)?, alcance),
        "apagar_arquivo" => {
            let p = que_existe(alcance, campo(a, "caminho")?, true)?;
            recusar_pasta_base(&p, alcance)?;
            sistema::lixeira(&p)
                .map_err(|e| Recusa::falhou(format!("{e}{}", preso(&p, alcance))))?;
            if p.symlink_metadata().is_ok() {
                return Err(Recusa::falhou(
                    "o sistema não levou para a lixeira; nada foi apagado",
                ));
            }
            resposta(
                format!("\"{}\" foi para a lixeira.", nome_de(&p)),
                json!({ "caminho": p }),
            )
        }
        outra => Err(Recusa::invalida(format!("ação desconhecida: {outra}"))),
    }
}

fn pastas_liberadas(alcance: &Alcance) -> Result<Value, Recusa> {
    let mut pastas: Vec<PastaDoPc> = alcance.pastas.to_vec();
    if alcance.inteiro {
        let discos: Vec<PathBuf> = if cfg!(windows) {
            ('A'..='Z')
                .map(|l| PathBuf::from(format!("{l}:\\")))
                .filter(|p| p.exists())
                .collect()
        } else {
            vec![PathBuf::from("/")]
        };
        pastas.extend(
            dirs::home_dir()
                .into_iter()
                .chain(discos)
                .map(|caminho| PastaDoPc {
                    caminho,
                    escrita: true,
                }),
        );
    }
    let linhas: Vec<String> = pastas
        .iter()
        .map(|p| {
            let modo = if p.escrita {
                "ler e escrever"
            } else {
                "só ler"
            };
            format!("{} ({modo})", p.caminho.display())
        })
        .collect();
    let texto = if linhas.is_empty() {
        "Nenhuma pasta do computador liberada para este bot (Preferências → Controle do computador)."
            .to_string()
    } else if alcance.inteiro {
        format!(
            "Modo computador inteiro: qualquer pasta destes discos, menos as do sistema.\n{}",
            linhas.join("\n")
        )
    } else {
        linhas.join("\n")
    };
    resposta(
        texto,
        json!({ "pastas": pastas, "inteiro": alcance.inteiro }),
    )
}

fn listar(p: &Path, alcance: &Alcance) -> Result<Value, Recusa> {
    let leitura = std::fs::read_dir(p)
        .map_err(|e| Recusa::falhou(format!("não deu para listar a pasta: {e}")))?;
    let (mut itens, fora): (Vec<_>, Vec<_>) = leitura
        .filter_map(Result::ok)
        .partition(|e| proibido(&e.path(), alcance.bloqueados).is_none());
    itens.sort_by_key(std::fs::DirEntry::file_name);
    let total = itens.len();
    let mut linhas = Vec::new();
    let mut dados = Vec::new();
    for e in itens.into_iter().take(MAX_LISTA) {
        let Ok(meta) = e.metadata() else { continue };
        let nome = e.file_name().to_string_lossy().into_owned();
        let tipo = if meta.is_dir() {
            "pasta"
        } else if meta.is_file() {
            "arquivo"
        } else {
            "atalho"
        };
        let mudou = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        let data = chrono::DateTime::from_timestamp(i64::try_from(mudou).unwrap_or(0), 0)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        linhas.push(if meta.is_file() {
            format!("{nome} ({} bytes, {data})", meta.len())
        } else {
            format!("{nome} ({tipo}, {data})")
        });
        dados.push(
            json!({ "nome": nome, "tipo": tipo, "tamanho": meta.len(), "mudou_unix": mudou }),
        );
    }
    let mut texto = format!("{} tem {total} itens.\n{}", p.display(), linhas.join("\n"));
    if total > MAX_LISTA {
        texto.push_str(&format!("\nMostrei os primeiros {MAX_LISTA}."));
    }
    if !fora.is_empty() {
        texto.push_str(&format!("\n{} fora do alcance do bot.", fora.len()));
    }
    resposta(
        texto,
        json!({ "caminho": p, "itens": dados, "total": total, "fora_do_alcance": fora.len() }),
    )
}

fn procurar(
    base: &Path,
    nome: &str,
    alcance: &Alcance,
    seguir: &dyn Fn() -> bool,
) -> Result<Value, Recusa> {
    let alvo = normalizar(nome);
    let mut achados: Vec<PathBuf> = Vec::new();
    let mut vistos = 0;
    let mut fila = std::collections::VecDeque::from([base.to_path_buf()]);
    let mut completo = true;
    let mut fechadas = 0;
    'pastas: while let Some(pasta) = fila.pop_front() {
        let Ok(leitura) = std::fs::read_dir(&pasta) else {
            fechadas += 1;
            continue;
        };
        for e in leitura.filter_map(Result::ok) {
            if !seguir() {
                return Err(Recusa::negada("a busca parou no meio"));
            }
            vistos += 1;
            if vistos > MAX_VISTOS || achados.len() >= MAX_ACHADOS {
                completo = false;
                break 'pastas;
            }
            let p = e.path();
            // O tipo é o da própria entrada: link não é seguido.
            let Ok(tipo) = e.file_type() else { continue };
            if tipo.is_symlink() || proibido(&p, alcance.bloqueados).is_some() {
                continue;
            }
            if normalizar(&e.file_name().to_string_lossy()).contains(&alvo) {
                achados.push(p.clone());
            }
            if tipo.is_dir() {
                fila.push_back(p);
            }
        }
    }
    let mut texto = if achados.is_empty() {
        format!("Nada com \"{nome}\" em {}.", base.display())
    } else {
        achados
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    };
    if !completo {
        texto.push_str("\nA busca parou no limite: procure numa pasta mais funda.");
    }
    if fechadas > 0 {
        texto.push_str(&format!(
            "\nO sistema não deixou abrir {fechadas} pastas: o arquivo pode estar nelas."
        ));
    }
    resposta(
        texto,
        json!({ "achados": achados, "completo": completo && fechadas == 0 }),
    )
}

/// Grava num temporário ao lado de `p`; quem chama publica ou apaga.
fn temporario(p: &Path, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let tmp = p.with_file_name(format!("{}.{:08x}.tmp", nome_de(p), rand::random::<u32>()));
    let gravou = std::fs::File::create_new(&tmp).and_then(|mut f| {
        f.write_all(bytes)?;
        f.sync_all()
    });
    if let Err(e) = gravou {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(tmp)
}

fn escrever(p: &Path, bytes: &[u8]) -> Result<Value, Recusa> {
    recusar_executavel(p)?;
    if bytes.len() as u64 > MAX_ARQUIVO {
        return Err(Recusa::invalida("o conteúdo passa de 20 MB"));
    }
    let falha = |e: std::io::Error| Recusa::falhou(format!("não deu para gravar o arquivo: {e}"));
    let ja_existe = || {
        Recusa::invalida(format!(
            "já existe \"{}\" ali e nada é sobrescrito: escolha outro nome ou use computador.editar_arquivo",
            nome_de(p)
        ))
    };
    if p.symlink_metadata().is_ok() {
        return Err(ja_existe());
    }
    if let Some(pai) = p.parent() {
        std::fs::create_dir_all(pai).map_err(falha)?;
    }
    let tmp = temporario(p, bytes).map_err(falha)?;
    let publicou = sistema::mover(&tmp, p);
    if let Err(e) = publicou {
        let _ = std::fs::remove_file(&tmp);
        return Err(if e.kind() == std::io::ErrorKind::AlreadyExists {
            ja_existe()
        } else {
            falha(e)
        });
    }
    resposta(
        format!("Criei {} ({} bytes).", p.display(), bytes.len()),
        json!({ "caminho": p, "tamanho": bytes.len() }),
    )
}

fn editar(p: &Path, antes: &str, depois: &str) -> Result<Value, Recusa> {
    recusar_executavel(p)?;
    let falha = |e: std::io::Error| Recusa::falhou(format!("não deu para editar o arquivo: {e}"));
    let texto = String::from_utf8(abrir_comum(p, MAX_TEXTO)?)
        .map_err(|_| Recusa::invalida("não é um arquivo de texto"))?;
    let vezes = texto.matches(antes).count();
    if vezes != 1 {
        return Err(Recusa::invalida(format!(
            "o trecho \"antes\" aparece {vezes} vezes no arquivo; precisa aparecer uma só"
        )));
    }
    let agora = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let copia = p.with_file_name(format!("{}.antes-{agora}.bak", nome_de(p)));
    let mut guarda = std::fs::File::create_new(&copia).map_err(falha)?;
    guarda.write_all(texto.as_bytes()).map_err(falha)?;
    drop(guarda);
    let tmp = temporario(p, texto.replacen(antes, depois, 1).as_bytes()).map_err(falha)?;
    let trocou = std::fs::metadata(p)
        .and_then(|m| std::fs::set_permissions(&tmp, m.permissions()))
        .and_then(|()| std::fs::rename(&tmp, p));
    if let Err(e) = trocou {
        let _ = std::fs::remove_file(&tmp);
        return Err(falha(e));
    }
    resposta(
        format!(
            "Editei {}. A versão de antes ficou em \"{}\".",
            p.display(),
            nome_de(&copia)
        ),
        json!({ "caminho": p, "copia": copia }),
    )
}

/// Nomes dos programas que estão com o arquivo (ou algo da pasta) aberto.
fn programas_com(p: &Path, alcance: &Alcance) -> Result<(Vec<String>, bool), String> {
    let (mut arquivos, cortada) = quem_usa::arquivos_de(p);
    // Dentro da pasta pode haver o que o bot não vê.
    arquivos.retain(|a| proibido(a, alcance.bloqueados).is_none());
    let mut nomes = quem_usa::programas(&arquivos)?;
    for n in &mut nomes {
        // O gerenciador de senhas ou o app do banco não é dito pelo nome.
        if palavra_bloqueada(&normalizar(n), alcance.bloqueados).is_some() {
            *n = "um programa bloqueado".into();
        }
    }
    Ok((nomes, cortada))
}

/// O fim de uma recusa: quem está com o arquivo aberto, se o sistema disser (105.3).
fn preso(p: &Path, alcance: &Alcance) -> String {
    match programas_com(p, alcance) {
        Ok((nomes, _)) if !nomes.is_empty() => {
            format!(
                ". Está aberto em: {}. Peça à pessoa para fechar",
                nomes.join(", ")
            )
        }
        _ => String::new(),
    }
}

/// `computador.quem_usa_arquivo` (105.3).
fn quem_usa(p: &Path, alcance: &Alcance) -> Result<Value, Recusa> {
    let (nomes, cortada) = programas_com(p, alcance).map_err(Recusa::falhou)?;
    let mut texto = if nomes.is_empty() {
        format!("Nenhum programa está com \"{}\" aberto.", nome_de(p))
    } else {
        format!("\"{}\" está aberto em: {}.", nome_de(p), nomes.join(", "))
    };
    if cortada {
        texto.push_str(" A pasta tem arquivos demais: conferi só uma parte deles.");
    }
    resposta(texto, json!({ "programas": nomes, "completo": !cortada }))
}

/// `computador.renomear_arquivos` (105.4): todos, ou nenhum.
fn renomear_varios(
    a: &Value,
    alcance: &Alcance,
    seguir: &dyn Fn() -> bool,
) -> Result<Value, Recusa> {
    let pasta = que_existe(alcance, campo(a, "pasta")?, true)?;
    let trocas = a["trocas"]
        .as_array()
        .filter(|t| !t.is_empty() && t.len() <= renomear::MAX_TROCAS)
        .ok_or_else(|| Recusa::invalida(format!("mande de 1 a {} trocas", renomear::MAX_TROCAS)))?;
    // Cada caminho passa pelas mesmas regras de mover_arquivo.
    let na_pasta = |nome: &str| -> Result<String, Recusa> {
        if nome.contains(['/', '\\']) {
            return Err(Recusa::invalida(format!(
                "\"{nome}\" tem barra: mande só o nome, sem pasta"
            )));
        }
        Ok(pasta.join(nome).to_string_lossy().into_owned())
    };
    let mut pares = Vec::with_capacity(trocas.len());
    for t in trocas {
        let (de, para) = (campo(t, "de")?, campo(t, "para")?);
        let origem = que_existe(alcance, &na_pasta(de)?, true).map_err(|r| com_nome(r, de))?;
        recusar_pasta_base(&origem, alcance)?;
        // Conferido pelo caminho pedido, mas só o nome muda: um destino que já existe com
        // outras maiúsculas viria com o nome antigo.
        resolver(alcance, &na_pasta(para)?, true).map_err(|r| com_nome(r, para))?;
        let destino = pasta.join(para);
        recusar_executavel(&destino)?;
        pares.push((origem, destino));
    }
    renomear::aplicar(&pares, &sistema::mover, seguir).map_err(|f| {
        let fim = if f.desfeito {
            "; nenhum arquivo mudou de nome"
        } else {
            "; confira a pasta antes de repetir"
        };
        let aberto = f.preso.map_or_else(String::new, |p| preso(&p, alcance));
        Recusa::falhou(format!("{}{fim}{aberto}", f.erro))
    })?;
    let linhas: Vec<String> = pares
        .iter()
        .map(|(de, para)| format!("{} agora é {}", nome_de(de), nome_de(para)))
        .collect();
    resposta(
        format!(
            "Renomeei {} em {}:\n{}",
            pares.len(),
            pasta.display(),
            linhas.join("\n")
        ),
        json!({ "pasta": pasta, "renomeados": pares.len() }),
    )
}

fn com_nome(mut r: Recusa, nome: &str) -> Recusa {
    r.erro = format!("\"{nome}\": {}", r.erro);
    r
}

fn mover(de: &Path, para: &Path, alcance: &Alcance) -> Result<Value, Recusa> {
    if dentro_de(para, de) {
        return Err(Recusa::invalida(
            "não dá para mover uma pasta para dentro dela",
        ));
    }
    if let Some(pai) = para.parent() {
        std::fs::create_dir_all(pai)
            .map_err(|e| Recusa::falhou(format!("não deu para criar a pasta: {e}")))?;
    }
    sistema::mover(de, para).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => Recusa::invalida(format!(
            "já existe \"{}\" no destino e nada é sobrescrito: escolha outro nome",
            nome_de(para)
        )),
        std::io::ErrorKind::CrossesDevices => {
            Recusa::invalida("o destino fica em outro disco; mova dentro do mesmo disco")
        }
        _ => Recusa::falhou(format!("não deu para mover: {e}{}", preso(de, alcance))),
    })?;
    resposta(
        format!("Movi {} para {}.", de.display(), para.display()),
        json!({ "de": de, "para": para }),
    )
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "MoveFileExW e a Lixeira (IFileOperation) são APIs do Windows; cada bloco tem SAFETY"
)]
mod sistema {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    fn largo(p: &Path) -> Vec<u16> {
        p.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    /// Move sem sobrescrever e sem copiar entre discos.
    pub fn mover(de: &Path, para: &Path) -> std::io::Result<()> {
        use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
        let (de, para) = (largo(de), largo(para));
        // SAFETY: os dois textos terminam em zero e vivem até a chamada acabar.
        if unsafe { MoveFileExW(de.as_ptr(), para.as_ptr(), MOVEFILE_WRITE_THROUGH) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    /// Manda para a Lixeira. Se o Windows só puder apagar de vez, ele pergunta à pessoa
    /// (`FOF_WANTNUKEWARNING`), que é quem decide.
    pub fn lixeira(p: &Path) -> Result<(), String> {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        let caminho = largo(p);
        let (tx, rx) = channel();
        // Numa thread própria: o COM daqui é de uma thread só e a pergunta pode demorar.
        std::thread::spawn(move || {
            let _ = tx.send(lixeira_com(&caminho).map_err(|e| e.message()));
        });
        match rx.recv_timeout(std::time::Duration::from_secs(20)) {
            Ok(Ok(true)) => Ok(()),
            Ok(Ok(false)) => Err("o Windows não mandou para a lixeira; nada foi apagado".into()),
            Ok(Err(e)) => Err(format!("não deu para mandar para a lixeira: {e}")),
            Err(RecvTimeoutError::Timeout) => Err(
                "INCERTO: o Windows está esperando uma resposta da pessoa para apagar; confira a pasta antes de repetir".into(),
            ),
            Err(RecvTimeoutError::Disconnected) => Err("a lixeira do Windows falhou".into()),
        }
    }

    struct ComGuarda;
    impl Drop for ComGuarda {
        fn drop(&mut self) {
            // SAFETY: só existe depois de um CoInitializeEx que deu certo nesta thread.
            unsafe { windows::Win32::System::Com::CoUninitialize() };
        }
    }

    fn lixeira_com(caminho: &[u16]) -> windows::core::Result<bool> {
        use windows::core::PCWSTR;
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
        };
        use windows::Win32::UI::Shell::{
            FileOperation, IFileOperation, IShellItem, SHCreateItemFromParsingName,
            FOFX_EARLYFAILURE, FOFX_RECYCLEONDELETE, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT,
            FOF_WANTNUKEWARNING,
        };
        // SAFETY: a thread é nova e só nossa; a guarda desfaz a inicialização no fim.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        // Declarada antes dos objetos COM: eles são soltos antes do CoUninitialize.
        let _com = ComGuarda;
        // SAFETY: COM inicializado nesta thread; `caminho` termina em zero e vive até o fim.
        unsafe {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            op.SetOperationFlags(
                FOFX_RECYCLEONDELETE
                    | FOFX_EARLYFAILURE
                    | FOF_NOCONFIRMATION
                    | FOF_SILENT
                    | FOF_NOERRORUI
                    | FOF_WANTNUKEWARNING,
            )?;
            let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(caminho.as_ptr()), None)?;
            op.DeleteItem(&item, None)?;
            op.PerformOperations()?;
            Ok(!op.GetAnyOperationsAborted()?.as_bool())
        }
    }
}

#[cfg(not(windows))]
mod sistema {
    use std::path::Path;

    #[cfg(target_os = "linux")]
    #[allow(
        unsafe_code,
        reason = "renameat2 não existe na biblioteca padrão; o bloco tem SAFETY"
    )]
    pub fn mover(de: &Path, para: &Path) -> std::io::Result<()> {
        use std::os::unix::ffi::OsStrExt;
        let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes());
        let (de_c, para_c) = (c(de)?, c(para)?);
        // SAFETY: os dois textos terminam em zero e vivem até a chamada acabar.
        let r = unsafe {
            libc::renameat2(
                libc::AT_FDCWD,
                de_c.as_ptr(),
                libc::AT_FDCWD,
                para_c.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        };
        if r == 0 {
            return Ok(());
        }
        let e = std::io::Error::last_os_error();
        match e.raw_os_error() {
            // Sistema de arquivos sem a opção de não sobrescrever.
            Some(libc::EINVAL | libc::ENOSYS) => mover_conferindo(de, para),
            _ => Err(e),
        }
    }

    #[cfg(not(target_os = "linux"))]
    pub fn mover(de: &Path, para: &Path) -> std::io::Result<()> {
        mover_conferindo(de, para)
    }

    fn mover_conferindo(de: &Path, para: &Path) -> std::io::Result<()> {
        if para.symlink_metadata().is_ok() {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
        std::fs::rename(de, para)
    }

    #[cfg(target_os = "macos")]
    pub fn lixeira(p: &Path) -> Result<(), String> {
        let casa = dirs::home_dir().ok_or("não achei a pasta pessoal")?;
        let nome = super::nome_de(p);
        let lixeira = casa.join(".Trash");
        let destino = (1..1000)
            .map(|n| {
                if n == 1 {
                    lixeira.join(&nome)
                } else {
                    lixeira.join(format!("{nome} {n}"))
                }
            })
            .find(|d| d.symlink_metadata().is_err())
            .ok_or("a lixeira já tem muitos com esse nome")?;
        mover(p, &destino).map_err(|e| format!("não deu para mandar para a lixeira: {e}"))
    }

    #[cfg(not(target_os = "macos"))]
    pub fn lixeira(p: &Path) -> Result<(), String> {
        let status = std::process::Command::new("gio")
            .args(["trash", "--"])
            .arg(p)
            .status()
            .map_err(|e| format!("este sistema não tem lixeira (gio): {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err("o sistema não mandou para a lixeira; nada foi apagado".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uma pasta liberada e, ao lado, uma que não é.
    struct Cena {
        _dir: tempfile::TempDir,
        liberada: PathBuf,
        fora: PathBuf,
        pastas: Vec<PastaDoPc>,
        bloqueados: Vec<String>,
        inteiro: bool,
    }

    fn cena(escrita: bool) -> Cena {
        // O nome padrão do tempfile começa com ponto, que é sempre proibido.
        let dir = tempfile::Builder::new().prefix("zt").tempdir().unwrap();
        let base = real(dir.path()).unwrap();
        let (liberada, fora) = (base.join("liberada"), base.join("fora"));
        std::fs::create_dir(&liberada).unwrap();
        std::fs::create_dir(&fora).unwrap();
        std::fs::write(fora.join("nota.txt"), "x").unwrap();
        Cena {
            pastas: vec![PastaDoPc {
                caminho: liberada.clone(),
                escrita,
            }],
            liberada,
            fora,
            _dir: dir,
            bloqueados: vec!["senha".into(), "banco".into()],
            inteiro: false,
        }
    }

    impl Cena {
        fn agir(&self, acao: &str, args: Value) -> Result<Value, Recusa> {
            let alcance = Alcance {
                pastas: &self.pastas,
                inteiro: self.inteiro,
                bloqueados: &self.bloqueados,
            };
            atender(acao, &args, &alcance, &|| true)
        }
        fn ler(&self, p: &Path) -> Result<Value, Recusa> {
            self.agir("ler_arquivo", json!({ "caminho": p }))
        }
        fn escrever(&self, p: &Path) -> Result<Value, Recusa> {
            self.agir("escrever_arquivo", json!({ "caminho": p, "texto": "novo" }))
        }
    }

    #[test]
    fn so_dentro_da_pasta_liberada() {
        let c = cena(true);
        std::fs::write(c.liberada.join("a.txt"), "oi").unwrap();
        assert_eq!(c.ler(&c.liberada.join("a.txt")).unwrap()["texto"], "oi");
        let e = c.ler(&c.fora.join("nota.txt")).unwrap_err();
        assert!(e.negada && e.erro.contains("não está liberada"), "{e:?}");
        assert!(c
            .ler(&c.liberada.join("..").join("fora").join("nota.txt"))
            .is_err());
        assert!(c
            .agir("ler_arquivo", json!({ "caminho": "a.txt" }))
            .is_err());
        // "liberada-2" começa igual, mas é outra pasta.
        let vizinha = c.liberada.with_file_name("liberada-2");
        std::fs::create_dir(&vizinha).unwrap();
        assert!(c.escrever(&vizinha.join("a.txt")).is_err());
    }

    #[test]
    fn renomear_varios_vale_as_regras_de_mover() {
        let c = cena(true);
        for n in ["a.txt", "b.txt"] {
            std::fs::write(c.liberada.join(n), n).unwrap();
        }
        let pedir = |c: &Cena, pasta: &Path, trocas: Value| {
            c.agir(
                "renomear_arquivos",
                json!({ "pasta": pasta, "trocas": trocas }),
            )
        };
        let boa = json!({"de": "a.txt", "para": "1.txt"});
        for (ruim, motivo) in [
            (json!({"de": "b.txt", "para": "2.exe"}), "roda sozinho"),
            (json!({"de": "b.txt", "para": "../fora/2.txt"}), "barra"),
            (json!({"de": "b.txt", "para": ".."}), ".."),
            (json!({"de": "b.txt", "para": "senha.txt"}), "bloqueada"),
            (json!({"de": "nada.txt", "para": "2.txt"}), "não existe"),
            (json!({"de": "b.txt"}), "falta para"),
        ] {
            let e = pedir(&c, &c.liberada, json!([boa, ruim])).unwrap_err();
            assert!(e.erro.contains(motivo), "{e:?}");
            assert!(c.liberada.join("a.txt").exists());
        }
        assert!(pedir(&c, &c.fora, json!([{"de": "nota.txt", "para": "x.txt"}])).is_err());
        let so_leitura = cena(false);
        std::fs::write(so_leitura.liberada.join("a.txt"), "").unwrap();
        assert!(pedir(&so_leitura, &so_leitura.liberada, json!([boa])).is_err());
        // O nome que um deixa serve para o outro.
        let v = pedir(
            &c,
            &c.liberada,
            json!([boa, {"de": "b.txt", "para": "a.txt"}]),
        )
        .unwrap();
        assert!(
            v["texto"].as_str().unwrap().contains("a.txt agora é 1.txt"),
            "{v}"
        );
        assert_eq!(c.ler(&c.liberada.join("a.txt")).unwrap()["texto"], "b.txt");
    }

    #[test]
    fn quem_usa_so_responde_dentro_da_pasta_liberada() {
        let c = cena(false);
        let e = c
            .agir(
                "quem_usa_arquivo",
                json!({ "caminho": c.fora.join("nota.txt") }),
            )
            .unwrap_err();
        assert!(e.negada, "{e:?}");
    }

    #[cfg(windows)]
    #[test]
    fn arquivo_aberto_diz_por_quem_ao_mover() {
        use std::os::windows::fs::OpenOptionsExt;
        let c = cena(true);
        let p = c.liberada.join("a.txt");
        std::fs::write(&p, "x").unwrap();
        // Aberto sem dividir com ninguém.
        let preso = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&p)
            .unwrap();
        let mover = || {
            c.agir(
                "mover_arquivo",
                json!({ "de": p, "para": c.liberada.join("b.txt") }),
            )
        };
        let e = mover().unwrap_err();
        assert!(e.erro.contains("Está aberto em"), "{e:?}");
        drop(preso);
        mover().unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn link_para_fora_nao_abre_o_que_esta_fora() {
        let c = cena(true);
        let atalho = c.liberada.join("atalho");
        std::os::unix::fs::symlink(&c.fora, &atalho).unwrap();
        assert!(c.ler(&atalho.join("nota.txt")).unwrap_err().negada);
        assert!(c.escrever(&atalho.join("b.txt")).unwrap_err().negada);
        // Nem criar através de um link quebrado.
        let quebrado = c.liberada.join("quebrado");
        std::os::unix::fs::symlink(c.fora.join("ainda-nao"), &quebrado).unwrap();
        assert!(c.escrever(&quebrado).is_err());
        assert!(!c.fora.join("ainda-nao").exists());
    }

    #[test]
    fn pasta_so_leitura_recusa_toda_escrita() {
        let c = cena(false);
        let a = c.liberada.join("a.txt");
        std::fs::write(&a, "oi").unwrap();
        assert!(c.ler(&a).is_ok());
        assert!(c.escrever(&c.liberada.join("b.txt")).unwrap_err().negada);
        for (acao, args) in [
            (
                "editar_arquivo",
                json!({ "caminho": a, "antes": "oi", "depois": "x" }),
            ),
            (
                "mover_arquivo",
                json!({ "de": a, "para": c.liberada.join("c.txt") }),
            ),
            ("apagar_arquivo", json!({ "caminho": a })),
        ] {
            assert!(c.agir(acao, args).unwrap_err().negada, "{acao}");
        }
        assert_eq!(std::fs::read_to_string(&a).unwrap(), "oi");
    }

    #[test]
    fn credencial_ponto_e_nome_bloqueado_ficam_fora_mesmo_no_modo_inteiro() {
        let mut c = cena(true);
        for inteiro in [false, true] {
            c.inteiro = inteiro;
            for nome in [
                ".env",
                "minha_senha.txt",
                "Extrato Banco.pdf",
                "chave.PEM",
                "id_rsa",
            ] {
                let p = c.liberada.join(nome);
                std::fs::write(&p, "segredo").unwrap();
                assert!(c.ler(&p).unwrap_err().negada, "{nome}");
            }
            std::fs::create_dir_all(c.liberada.join(".ssh")).unwrap();
            assert!(c.escrever(&c.liberada.join(".ssh").join("config")).is_err());
            let v = c
                .agir("listar_pasta", json!({ "caminho": c.liberada }))
                .unwrap();
            assert_eq!(v["dados"]["fora_do_alcance"], 6);
            assert!(!v["texto"].as_str().unwrap().contains("senha"), "{v}");
        }
    }

    #[test]
    fn modo_inteiro_alcanca_o_disco_menos_o_sistema() {
        let mut c = cena(true);
        c.pastas.clear();
        assert!(c.ler(&c.fora.join("nota.txt")).is_err());
        c.inteiro = true;
        assert!(c.ler(&c.fora.join("nota.txt")).is_ok());
        let do_sistema = if cfg!(windows) {
            r"C:\Windows\win.ini"
        } else {
            "/etc/hosts"
        };
        assert!(c.ler(Path::new(do_sistema)).unwrap_err().negada);
    }

    #[test]
    fn nomes_que_enganam_o_windows_sao_recusados() {
        let c = cena(true);
        for nome in ["a.txt:oculto", "nul", "COM1.txt", "a.txt.", "a "] {
            assert!(c.escrever(&c.liberada.join(nome)).is_err(), "{nome}");
        }
        assert!(c
            .agir(
                "ler_arquivo",
                json!({ "caminho": r"\\servidor\pasta\a.txt" })
            )
            .is_err());
        assert!(!reservado("comum.txt") && !reservado("console"));
    }

    #[test]
    fn escrever_cria_pastas_e_nunca_sobrescreve() {
        let c = cena(true);
        let p = c.liberada.join("sub").join("a.txt");
        c.escrever(&p).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "novo");
        std::fs::write(&p, "da pessoa").unwrap();
        assert!(c.escrever(&p).unwrap_err().erro.contains("já existe"));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "da pessoa");
        // Nenhum temporário para trás.
        assert_eq!(std::fs::read_dir(p.parent().unwrap()).unwrap().count(), 1);
        assert!(c.escrever(&c.liberada.join("x.BAT")).unwrap_err().negada);
    }

    #[test]
    fn mover_nao_sobrescreve_nem_vira_programa_nem_tira_a_pasta_liberada() {
        let c = cena(true);
        let (a, b) = (c.liberada.join("a.txt"), c.liberada.join("b.txt"));
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        let mover =
            |de: &Path, para: &Path| c.agir("mover_arquivo", json!({ "de": de, "para": para }));
        assert!(mover(&a, &b).unwrap_err().erro.contains("já existe"));
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "b");
        assert!(mover(&a, &c.liberada.join("a.exe")).is_err());
        assert!(mover(&a, &c.fora.join("a.txt")).unwrap_err().negada);
        assert!(mover(&c.liberada, &c.liberada.join("x")).is_err());
        mover(&a, &c.liberada.join("sub").join("c.txt")).unwrap();
        assert!(!a.exists() && c.liberada.join("sub").join("c.txt").exists());
    }

    #[test]
    fn editar_guarda_a_versao_de_antes() {
        let c = cena(true);
        let p = c.liberada.join("a.txt");
        std::fs::write(&p, "um dois um").unwrap();
        let editar = |antes: &str| {
            c.agir(
                "editar_arquivo",
                json!({ "caminho": p, "antes": antes, "depois": "três" }),
            )
        };
        assert!(editar("um").unwrap_err().erro.contains("2 vezes"));
        assert!(editar("quatro").is_err());
        let v = editar("dois").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "um três um");
        let copia = v["dados"]["copia"].as_str().unwrap();
        assert_eq!(std::fs::read_to_string(copia).unwrap(), "um dois um");
    }

    #[test]
    fn trazer_devolve_o_arquivo_inteiro_com_o_hash() {
        let c = cena(false);
        let p = c.liberada.join("a.bin");
        std::fs::write(&p, [0u8, 159, 146, 150]).unwrap();
        assert!(c.ler(&p).unwrap_err().erro.contains("trazer_arquivo"));
        let v = c.agir("trazer_arquivo", json!({ "caminho": p })).unwrap();
        assert_eq!(v["dados"]["conteudo_base64"], "AJ+Slg==");
        assert_eq!(v["dados"]["sha256"].as_str().unwrap().len(), 64);
        assert!(!v["texto"].as_str().unwrap().contains("AJ+S"));
    }

    #[test]
    fn procurar_acha_sem_acento_e_para_quando_a_pessoa_para() {
        let c = cena(false);
        std::fs::create_dir_all(c.liberada.join("sub")).unwrap();
        std::fs::write(c.liberada.join("sub").join("Petição Final.docx"), "x").unwrap();
        let args = json!({ "caminho": c.liberada, "nome": "peticao" });
        let v = c.agir("procurar_arquivo", args.clone()).unwrap();
        assert_eq!(v["dados"]["achados"].as_array().unwrap().len(), 1);
        let alcance = Alcance {
            pastas: &c.pastas,
            inteiro: false,
            bloqueados: &[],
        };
        assert!(atender("procurar_arquivo", &args, &alcance, &|| false).is_err());
    }

    #[test]
    fn a_pasta_liberada_e_o_que_a_contem_nao_se_apagam() {
        let mut c = cena(true);
        let apagar = |c: &Cena, p: &Path| c.agir("apagar_arquivo", json!({ "caminho": p }));
        assert!(apagar(&c, &c.liberada).unwrap_err().negada);
        c.inteiro = true;
        assert!(apagar(&c, c.liberada.parent().unwrap()).unwrap_err().negada);
        if let Some(h) = dirs::home_dir().filter(|h| h.exists()) {
            assert!(apagar(&c, &h).is_err());
        }
        assert!(c.liberada.exists());
    }
}
