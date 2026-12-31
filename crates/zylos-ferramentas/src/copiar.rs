//! `arquivos.copiar`: copia arquivo ou pasta sem nunca sobrescrever escondido.
//!
//! O motor prepara tudo numa pasta `.stage-<id>` ao lado do destino, confere o sha256
//! relendo o preparado e só então publica. Publicar é `hard_link` (falha se o destino
//! existe, sem corrida) ou, sem hard link, `create_new` + cópia + sync. Chamar de novo
//! com o mesmo id reconcilia: o que já está certo não é copiado de novo.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::arquivos::{nome_ok, raiz, resolver};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Máximo de arquivos numa transferência.
pub const MAX_ARQUIVOS: usize = 5_000;
/// Máximo de bytes numa transferência.
pub const MAX_BYTES_TOTAL: u64 = 2 * 1024 * 1024 * 1024;
/// Bloco de leitura para o sha256 (não carrega o arquivo inteiro na memória).
const BLOCO: usize = 64 * 1024;

/// Pastas cujo conteúdo roda sozinho (ver `piso_caminhos` no zylos-agente).
const PASTAS_VIGIADAS: [&str; 3] = [".git", ".github", ".husky"];

/// Um arquivo da transferência: caminho relativo à origem, tamanho e sha256.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub relativo: String,
    pub tamanho: u64,
    pub sha256: String,
}

/// O plano de uma transferência, em `.stage-<id>/registro.json`. O que já foi publicado não
/// é anotado: a retomada confere o sha256 do que está no destino, que não mente depois de
/// uma queda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Registro {
    origem: String,
    destino: String,
    itens: Vec<Item>,
    pastas_vazias: Vec<String>,
}

/// O que `transferir` devolve: o que foi feito e o número para retomar.
#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub id: String,
    pub arquivos: usize,
    pub bytes: u64,
    pub itens: Vec<Item>,
    /// `true` quando o destino já estava completo (nada foi copiado de novo).
    pub ja_estava: bool,
    /// Preparo que não deu para apagar no fim.
    pub aviso: Option<String>,
}

/// Número de transferência: `t-` + 16 hex.
pub fn novo_id() -> String {
    format!("t-{}", &uuid::Uuid::new_v4().simple().to_string()[..16])
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn io(e: std::io::Error) -> ErroFerramenta {
    ErroFerramenta::falhou(e.to_string())
}

/// `id` válido: `t-` + 16 hex (o que `novo_id` gera). Recusa o resto para o id não
/// virar um caminho com `..` ou separador.
fn id_ok(id: &str) -> Result<(), ErroFerramenta> {
    let hex = id.strip_prefix("t-").ok_or_else(|| {
        invalido(format!(
            "{id:?} não é um número de transferência (t- + 16 hex)"
        ))
    })?;
    if hex.len() == 16 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(invalido(format!(
            "{id:?} não é um número de transferência (t- + 16 hex)"
        )))
    }
}

/// `nome_ok` e fora do prefixo reservado ao preparo.
fn validar_nome(nome: &str) -> Result<(), ErroFerramenta> {
    nome_ok(nome).map_err(invalido)?;
    if nome.starts_with(".stage-") {
        return Err(invalido(format!(
            "{nome:?} começa com .stage-, reservado para preparo"
        )));
    }
    Ok(())
}

/// sha256 de um arquivo, lido em blocos. Devolve (tamanho, hex).
pub fn sha256_arquivo(p: &Path) -> Result<(u64, String), ErroFerramenta> {
    let mut f = File::open(p).map_err(io)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; BLOCO];
    let mut total = 0u64;
    loop {
        let n = f.read(&mut buf).map_err(io)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        h.update(&buf[..n]);
    }
    Ok((total, hex::encode(h.finalize())))
}

/// Conferência: relê o arquivo preparado e exige o mesmo sha256 e tamanho que o
/// calculado ao ler a origem. Pega arquivo que mudou durante a cópia.
pub fn conferir(preparado: &Path, esperado: &Item) -> Result<(), ErroFerramenta> {
    let (tamanho, sha) = sha256_arquivo(preparado)?;
    if tamanho != esperado.tamanho || sha != esperado.sha256 {
        return Err(ErroFerramenta::falhou(format!(
            "conferência falhou em {}: esperado {} bytes / {}, lido {} bytes / {}",
            esperado.relativo, esperado.tamanho, esperado.sha256, tamanho, sha
        )));
    }
    Ok(())
}

/// Copia `origem` para `preparado` calculando o sha256 ao ler. Devolve o item.
fn copiar_um(origem: &Path, preparado: &Path, relativo: &str) -> Result<Item, ErroFerramenta> {
    if let Some(pai) = preparado.parent() {
        fs::create_dir_all(pai).map_err(io)?;
    }
    let mut entrada = File::open(origem).map_err(io)?;
    let mut saida = File::create(preparado).map_err(io)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; BLOCO];
    let mut total = 0u64;
    loop {
        let n = entrada.read(&mut buf).map_err(io)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        h.update(&buf[..n]);
        saida.write_all(&buf[..n]).map_err(io)?;
    }
    saida.sync_all().map_err(io)?;
    Ok(Item {
        relativo: relativo.to_string(),
        tamanho: total,
        sha256: hex::encode(h.finalize()),
    })
}

/// Publica um arquivo preparado no destino sem nunca sobrescrever.
/// `hard_link` falha se o destino existe (Unix e Windows, sem corrida); se o sistema
/// de arquivos não aceita hard link, cai para `create_new` + cópia + sync, apagando
/// só o que ele mesmo criou se falhar no meio.
fn publicar(preparado: &Path, destino: &Path) -> Result<(), ErroFerramenta> {
    if let Some(pai) = destino.parent() {
        fs::create_dir_all(pai).map_err(io)?;
    }
    match fs::hard_link(preparado, destino) {
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Err(erro_de_destino(destino, e)),
        Err(_) => {
            let mut novo = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(destino)
                .map_err(|e| erro_de_destino(destino, e))?;
            let copia = File::open(preparado)
                .and_then(|mut f| std::io::copy(&mut f, &mut novo))
                .and_then(|_| novo.sync_all());
            if let Err(e) = copia {
                drop(novo);
                // Só apaga o que este `create_new` criou.
                let _ = fs::remove_file(destino);
                return Err(io(e));
            }
        }
    }
    fs::remove_file(preparado).map_err(io)
}

/// Arquivos (caminho, relativo) e pastas vazias (relativo).
type Conteudo = (Vec<(PathBuf, String)>, Vec<String>);

/// Percorre a origem sem seguir links. Recusa symlink com o nome dele, nome reservado
/// ou `.stage-` em qualquer nível.
/// Devolve (arquivos, pastas vazias): pastas vazias também são copiadas.
fn coletar(origem: &Path) -> Result<Conteudo, ErroFerramenta> {
    let mut itens: Vec<(PathBuf, String)> = Vec::new();
    let mut pastas_vazias: Vec<String> = Vec::new();
    let mut pilha: Vec<(PathBuf, String)> = vec![(origem.to_path_buf(), String::new())];
    while let Some((pasta, rel)) = pilha.pop() {
        let mut entradas: Vec<_> = fs::read_dir(&pasta)
            .map_err(|e| {
                ErroFerramenta::falhou(format!("não deu para ler {}: {e}", pasta.display()))
            })?
            .collect::<Result<_, _>>()
            .map_err(|e| {
                ErroFerramenta::falhou(format!("não deu para ler {}: {e}", pasta.display()))
            })?;
        entradas.sort_by_key(|e| e.file_name());
        let mut tem_filho = false;
        for entrada in entradas {
            let nome = entrada.file_name().to_string_lossy().into_owned();
            validar_nome(&nome)?;
            let caminho = entrada.path();
            let ft = entrada.file_type().map_err(io)?;
            let rel_item = if rel.is_empty() {
                nome.clone()
            } else {
                format!("{rel}/{nome}")
            };
            if ft.is_symlink() {
                return Err(ErroFerramenta::falhou(format!(
                    "atalho (symlink) dentro da origem: {rel_item}; atalhos não são seguidos"
                )));
            }
            if ft.is_dir() {
                tem_filho = true;
                pilha.push((caminho, rel_item));
            } else if ft.is_file() {
                tem_filho = true;
                itens.push((caminho, rel_item));
            } else {
                // Pular calado faria uma cópia incompleta passar por completa.
                return Err(ErroFerramenta::falhou(format!(
                    "{rel_item} não é arquivo nem pasta; não dá para copiar"
                )));
            }
        }
        if !tem_filho && !rel.is_empty() {
            pastas_vazias.push(rel);
        }
    }
    itens.sort_by(|a, b| a.1.cmp(&b.1));
    pastas_vazias.sort();
    Ok((itens, pastas_vazias))
}

fn gravar_registro(stage: &Path, reg: &Registro) -> Result<(), ErroFerramenta> {
    let texto =
        serde_json::to_string_pretty(reg).map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
    // Temporário + rename: o registro nunca fica pela metade.
    let tmp = stage.join("registro.json.tmp");
    fs::write(&tmp, texto).map_err(io)?;
    fs::rename(&tmp, stage.join("registro.json")).map_err(io)?;
    Ok(())
}

fn ler_registro(stage: &Path) -> Result<Registro, ErroFerramenta> {
    let texto = fs::read_to_string(stage.join("registro.json")).map_err(io)?;
    serde_json::from_str(&texto)
        .map_err(|e| ErroFerramenta::falhou(format!("registro inválido: {e}")))
}

/// Motor da cópia. `origem` e `destino` são caminhos já resolvidos dentro da raiz.
/// `cancelado` é conferido entre arquivos; depois de preparada, a cópia cancelada (ou que
/// falhou) deixa o preparo no lugar e o erro traz o número para continuar.
pub fn transferir(
    raiz: &Path,
    origem: &Path,
    destino: &Path,
    id: Option<&str>,
    cancelado: &dyn Fn() -> bool,
) -> Result<Resultado, ErroFerramenta> {
    let id = id.map_or_else(novo_id, str::to_string);
    id_ok(&id)?;
    if !origem.starts_with(raiz) || !destino.starts_with(raiz) {
        return Err(invalido("origem ou destino fora do espaço de trabalho"));
    }
    if destino.starts_with(origem) || origem.starts_with(destino) {
        return Err(invalido("origem e destino estão um dentro do outro"));
    }
    let tipo = fs::symlink_metadata(origem)
        .map_err(|e| invalido(format!("origem: {e}")))?
        .file_type();
    if !tipo.is_dir() && !tipo.is_file() {
        return Err(invalido(
            "a origem não é arquivo nem pasta (atalho não vale)",
        ));
    }
    let eh_pasta = tipo.is_dir();
    // Ao lado do destino: mesmo disco, então publicar é só dar o nome final.
    let ao_lado = destino.parent().unwrap_or(raiz);
    let stage = ao_lado.join(format!(".stage-{id}"));

    let mut comecou_agora = false;
    let reg = if stage.join("registro.json").exists() {
        let r = ler_registro(&stage)?;
        if r.origem != relativo_a(raiz, origem) || r.destino != relativo_a(raiz, destino) {
            return Err(invalido(format!(
                "o número {id} é da cópia de {} para {}",
                r.origem, r.destino
            )));
        }
        r
    } else {
        comecou_agora = true;
        // Sem registro nada foi publicado: resto de um preparo interrompido não serve.
        let _ = fs::remove_dir_all(&stage);
        preparar(raiz, origem, destino, eh_pasta, &stage, cancelado).inspect_err(|_| {
            let _ = fs::remove_dir_all(&stage);
        })?
    };
    let alvo_de = |i: &Item| match eh_pasta {
        true => destino.join(&i.relativo),
        false => destino.to_path_buf(),
    };

    let mut ja_estava = true;
    for i in &reg.itens {
        ja_estava = ja_estava && ja_publicado(&alvo_de(i), i)?;
    }
    if eh_pasta {
        ja_estava = ja_estava && destino.is_dir();
        match fs::create_dir(destino) {
            Ok(()) => {}
            // Na retomada (ou se já está tudo lá) a pasta é a desta cópia.
            Err(e) if e.kind() == ErrorKind::AlreadyExists && (!comecou_agora || ja_estava) => {}
            Err(e) => {
                if comecou_agora {
                    let _ = fs::remove_dir_all(&stage);
                }
                return Err(erro_de_destino(destino, e));
            }
        }
    }
    let continuar = |e: ErroFerramenta| {
        ErroFerramenta::falhou(format!(
            "{e}; para continuar de onde parou, chame de novo com transferencia \"{id}\""
        ))
    };
    for item in &reg.itens {
        if cancelado() {
            return Err(continuar(ErroFerramenta::falhou("cópia cancelada")));
        }
        publicar_item(origem, eh_pasta, &stage, item, &alvo_de(item)).map_err(continuar)?;
    }
    for rel in &reg.pastas_vazias {
        fs::create_dir_all(destino.join(rel)).map_err(|e| continuar(io(e)))?;
    }
    // Já está tudo publicado: preparo que sobra é aviso, não erro.
    let aviso = fs::remove_dir_all(&stage)
        .err()
        .map(|e| format!("não deu para apagar o preparo .stage-{id}: {e}"));
    Ok(Resultado {
        arquivos: reg.itens.len(),
        bytes: reg.itens.iter().map(|i| i.tamanho).sum(),
        id,
        ja_estava,
        aviso,
        itens: reg.itens,
    })
}

/// Copia tudo para o preparo, confere e grava o plano. Nada aparece no destino ainda.
fn preparar(
    raiz: &Path,
    origem: &Path,
    destino: &Path,
    eh_pasta: bool,
    stage: &Path,
    cancelado: &dyn Fn() -> bool,
) -> Result<Registro, ErroFerramenta> {
    let (pares, pastas_vazias) = if eh_pasta {
        coletar(origem)?
    } else {
        let nome = origem.file_name().unwrap_or_default().to_string_lossy();
        (vec![(origem.to_path_buf(), nome.into_owned())], Vec::new())
    };
    // O piso de caminhos do agente só vê o destino declarado: uma pasta não pode levar, por
    // dentro, o que ele recusaria arquivo por arquivo (ganchos do git, fluxos do CI).
    if eh_pasta {
        let destino = relativo_a(raiz, destino);
        if let Some((_, rel)) = pares.iter().find(|(_, rel)| {
            format!("{destino}/{rel}")
                .split('/')
                .any(|p| PASTAS_VIGIADAS.iter().any(|v| p.eq_ignore_ascii_case(v)))
        }) {
            return Err(invalido(format!(
                "{rel} fica numa pasta protegida; copie esse arquivo sozinho"
            )));
        }
    }
    if pares.len() > MAX_ARQUIVOS {
        return Err(invalido(format!(
            "{} arquivos, teto de {MAX_ARQUIVOS}",
            pares.len()
        )));
    }
    let mut total = 0u64;
    for (p, _) in &pares {
        total = total.saturating_add(fs::metadata(p).map_err(io)?.len());
    }
    if total > MAX_BYTES_TOTAL {
        return Err(invalido(format!(
            "{total} bytes, teto de {MAX_BYTES_TOTAL}"
        )));
    }
    fs::create_dir_all(stage).map_err(io)?;
    let mut itens = Vec::with_capacity(pares.len());
    for (p, rel) in &pares {
        if cancelado() {
            return Err(ErroFerramenta::falhou("cópia cancelada; nada foi copiado"));
        }
        let preparado = stage.join("dados").join(rel);
        let item = copiar_um(p, &preparado, rel)?;
        conferir(&preparado, &item)?;
        itens.push(item);
    }
    let reg = Registro {
        origem: relativo_a(raiz, origem),
        destino: relativo_a(raiz, destino),
        itens,
        pastas_vazias,
    };
    gravar_registro(stage, &reg)?;
    Ok(reg)
}

fn ja_publicado(alvo: &Path, item: &Item) -> Result<bool, ErroFerramenta> {
    // Atalho no lugar do arquivo nunca conta como publicado.
    match fs::symlink_metadata(alvo) {
        Ok(m) if m.is_file() && m.len() == item.tamanho => {
            Ok(sha256_arquivo(alvo)?.1 == item.sha256)
        }
        _ => Ok(false),
    }
}

fn publicar_item(
    origem: &Path,
    eh_pasta: bool,
    stage: &Path,
    item: &Item,
    alvo: &Path,
) -> Result<(), ErroFerramenta> {
    if ja_publicado(alvo, item)? {
        return Ok(());
    }
    let preparado = stage.join("dados").join(&item.relativo);
    if !preparado.exists() {
        let fonte = match eh_pasta {
            true => origem.join(&item.relativo),
            false => origem.to_path_buf(),
        };
        copiar_um(&fonte, &preparado, &item.relativo)?;
    }
    // Também pega origem ou preparo que mudou depois do plano.
    conferir(&preparado, item)?;
    publicar(&preparado, alvo)
}

fn erro_de_destino(destino: &Path, e: std::io::Error) -> ErroFerramenta {
    if e.kind() == ErrorKind::AlreadyExists {
        let nome = destino.file_name().unwrap_or_default().to_string_lossy();
        return ErroFerramenta::falhou(format!(
            "o destino já existe ({nome}); nada foi sobrescrito"
        ));
    }
    io(e)
}

fn relativo_a(raiz: &Path, p: &Path) -> String {
    p.strip_prefix(raiz)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

pub struct Copiar {
    perfil: Perfil,
}

impl Default for Copiar {
    fn default() -> Self {
        Copiar {
            perfil: Perfil::novo(
                "arquivos.copiar",
                "Copia um arquivo ou pasta do espaço de trabalho sem nunca sobrescrever: \
                prepara numa pasta .stage-<id>, confere o sha256 e publica só se o destino \
                ainda não existe. Chamar de novo com o mesmo `transferencia` retoma de onde parou.",
                json!({
                    "type": "object",
                    "properties": {
                        "origem": {"type": "string", "description": "Arquivo ou pasta, relativo ao espaço."},
                        "destino": {"type": "string", "description": "Arquivo ou pasta de destino, relativo ao espaço."},
                        "transferencia": {"type": "string", "description": "Número t-<16 hex> para retomar uma cópia interrompida."}
                    },
                    "required": ["origem", "destino"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .que_grava(&["destino"]),
        }
    }
}

#[async_trait]
impl Ferramenta for Copiar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let origem = a
            .get("origem")
            .and_then(Value::as_str)
            .ok_or_else(|| invalido("falta `origem`"))?;
        let destino = a
            .get("destino")
            .and_then(Value::as_str)
            .ok_or_else(|| invalido("falta `destino`"))?;
        let id = a
            .get("transferencia")
            .and_then(Value::as_str)
            .map(str::to_string);
        let raiz = raiz(ctx)?;
        let origem = resolver(&raiz, origem)?;
        let destino = resolver(&raiz, destino)?;
        // E/S bloqueante fora do runtime: roda em `spawn_blocking`.
        let token = ctx.cancelar.clone();
        let r = tokio::task::spawn_blocking(move || {
            transferir(&raiz, &origem, &destino, id.as_deref(), &move || {
                token.is_cancelled()
            })
        })
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("tarefa de cópia falhou: {e}")))?;
        let r = r?;
        let texto = format!(
            "{} {} arquivo(s), {} bytes, conferidos por sha256.",
            if r.ja_estava {
                "Já estava copiado:"
            } else {
                "Copiei"
            },
            r.arquivos,
            r.bytes
        );
        Ok(Saida::texto(texto).com_dados(json!({
            "transferencia": r.id,
            "arquivos": r.arquivos,
            "bytes": r.bytes,
            "ja_estava": r.ja_estava,
            "aviso": r.aviso,
            "sha256": r.itens.iter().map(|i| json!({"caminho": i.relativo, "sha256": i.sha256, "tamanho": i.tamanho})).collect::<Vec<_>>(),
        })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn raiz_tmp() -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let r = d.path().to_path_buf();
        (d, r)
    }

    /// Deixa passar `n` conferências e cancela na seguinte.
    fn cancelado_apos(n: usize) -> impl Fn() -> bool {
        let chamadas = AtomicUsize::new(0);
        move || chamadas.fetch_add(1, Ordering::SeqCst) >= n
    }

    #[test]
    fn destino_existente_nao_muda_e_da_erro() {
        let (_d, r) = raiz_tmp();
        fs::write(r.join("a.txt"), b"original").unwrap();
        fs::write(r.join("b.txt"), b"destino").unwrap();
        let e = transferir(&r, &r.join("a.txt"), &r.join("b.txt"), None, &|| false);
        assert!(e.is_err(), "deveria falhar: destino já existe");
        assert_eq!(fs::read(r.join("b.txt")).unwrap(), b"destino");
    }

    #[test]
    fn arquivo_unico_copia() {
        let (_d, r) = raiz_tmp();
        fs::write(r.join("a.txt"), b"conteudo").unwrap();
        let res = transferir(&r, &r.join("a.txt"), &r.join("b.txt"), None, &|| false).unwrap();
        assert_eq!(res.arquivos, 1);
        assert_eq!(fs::read(r.join("b.txt")).unwrap(), b"conteudo");
        assert_eq!(fs::read_dir(&r).unwrap().count(), 2, "sobrou o preparo");
        // De novo: já está certo, nada muda.
        let res = transferir(&r, &r.join("a.txt"), &r.join("b.txt"), None, &|| false).unwrap();
        assert!(res.ja_estava);
    }

    #[test]
    fn pasta_com_subpasta_vazia() {
        let (_d, r) = raiz_tmp();
        let src = r.join("src");
        fs::create_dir_all(src.join("vazia")).unwrap();
        fs::write(src.join("a.txt"), b"um").unwrap();
        let res = transferir(&r, &src, &r.join("dst"), None, &|| false).unwrap();
        assert_eq!(res.arquivos, 1);
        assert!(
            r.join("dst/vazia").is_dir(),
            "subpasta vazia deve ser copiada"
        );
        assert_eq!(fs::read(r.join("dst/a.txt")).unwrap(), b"um");
    }

    #[test]
    fn retomada_depois_de_publicar_metade() {
        let (_d, r) = raiz_tmp();
        let src = r.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("1.txt"), b"um").unwrap();
        fs::write(src.join("2.txt"), b"dois").unwrap();
        let id = "t-0000000000000001";
        // Dois arquivos preparados, um publicado, e o cancelamento chega.
        let e = transferir(&r, &src, &r.join("dst"), Some(id), &cancelado_apos(3));
        let msg = e.unwrap_err().to_string();
        assert!(
            msg.contains(id),
            "o erro traz o número para continuar: {msg}"
        );
        assert!(r.join("dst/1.txt").exists() && !r.join("dst/2.txt").exists());
        // Segunda chamada com o mesmo id: publica tudo.
        let res = transferir(&r, &src, &r.join("dst"), Some(id), &|| false).unwrap();
        assert_eq!(res.arquivos, 2);
        assert_eq!(fs::read(r.join("dst/1.txt")).unwrap(), b"um");
        assert_eq!(fs::read(r.join("dst/2.txt")).unwrap(), b"dois");
    }

    #[test]
    fn pasta_que_ja_existe_nao_e_misturada() {
        let (_d, r) = raiz_tmp();
        fs::create_dir_all(r.join("src")).unwrap();
        fs::create_dir_all(r.join("dst")).unwrap();
        fs::write(r.join("src/a.txt"), b"um").unwrap();
        fs::write(r.join("dst/meu.txt"), b"da pessoa").unwrap();
        assert!(transferir(&r, &r.join("src"), &r.join("dst"), None, &|| false).is_err());
        assert!(!r.join("dst/a.txt").exists());
        assert_eq!(fs::read_dir(&r).unwrap().count(), 2, "sobrou o preparo");
    }

    #[test]
    fn pasta_nao_leva_escondido_o_que_o_piso_protege() {
        let (_d, r) = raiz_tmp();
        fs::create_dir_all(r.join("src/workflows")).unwrap();
        fs::write(r.join("src/workflows/ci.yml"), b"x").unwrap();
        let e = transferir(&r, &r.join("src"), &r.join(".github"), None, &|| false);
        assert!(e.unwrap_err().to_string().contains("protegida"));
        assert!(!r.join(".github").exists());
    }

    #[test]
    fn conflito_na_retomada() {
        let (_d, r) = raiz_tmp();
        let src = r.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("a.txt"), b"certo").unwrap();
        let id = "t-0000000000000002";
        // Prepara e cancela antes de publicar.
        let e = transferir(&r, &src, &r.join("dst"), Some(id), &cancelado_apos(1));
        assert!(r.join(format!(".stage-{id}")).exists());
        assert!(e.is_err());
        // Alguém cria o destino com conteúdo diferente.
        fs::create_dir_all(r.join("dst")).unwrap();
        fs::write(r.join("dst/a.txt"), b"errado").unwrap();
        let e2 = transferir(&r, &src, &r.join("dst"), Some(id), &|| false);
        assert!(e2.is_err(), "conteúdo diferente deve ser conflito");
        assert_eq!(fs::read(r.join("dst/a.txt")).unwrap(), b"errado");
    }

    #[test]
    fn con_txt_e_stage_recusados() {
        let (_d, r) = raiz_tmp();
        let src = r.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("CON.txt"), b"x").unwrap();
        assert!(transferir(&r, &src, &r.join("dst"), None, &|| false).is_err());
        fs::remove_file(src.join("CON.txt")).unwrap();
        fs::write(src.join(".stage-x"), b"x").unwrap();
        assert!(transferir(&r, &src, &r.join("dst"), None, &|| false).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_recusado() {
        use std::os::unix::fs::symlink;
        let (_d, r) = raiz_tmp();
        let src = r.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("real.txt"), b"x").unwrap();
        symlink(src.join("real.txt"), src.join("atalho")).unwrap();
        let e = transferir(&r, &src, &r.join("dst"), None, &|| false);
        assert!(e.is_err());
        assert!(e.unwrap_err().to_string().contains("atalho"));
    }

    #[test]
    fn arquivo_que_muda_durante_a_copia_e_pego() {
        let (_d, r) = raiz_tmp();
        let p = r.join("a.txt");
        fs::write(&p, b"antes").unwrap();
        let item = Item {
            relativo: "a.txt".into(),
            tamanho: 5,
            sha256: "x".into(),
        };
        // Conferência com sha errado pega a mudança.
        assert!(conferir(&p, &item).is_err());
        let (tamanho, sha) = sha256_arquivo(&p).unwrap();
        let item = Item {
            relativo: "a.txt".into(),
            tamanho,
            sha256: sha,
        };
        assert!(conferir(&p, &item).is_ok());
    }

    #[test]
    fn id_invalido_recusado() {
        let (_d, r) = raiz_tmp();
        fs::write(r.join("a.txt"), b"x").unwrap();
        assert!(
            transferir(&r, &r.join("a.txt"), &r.join("b.txt"), Some("abc"), &|| {
                false
            })
            .is_err()
        );
    }
}
