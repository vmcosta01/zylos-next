//! Checkpoints de arquivos (F37.5): antes de uma ferramenta escrever ou editar um arquivo,
//! guarda o estado anterior para poder voltar atrás.
//!
//! Fica em `<base>/<id_execucao>/`: `manifesto.jsonl` (uma linha por escrita) e `blobs/`
//! (o conteúdo de antes). Sem [`configurar`], tudo é no-op. Só cobre as ferramentas de
//! arquivo do zylos: o que um comando de terminal muda não entra (como no Claude Code).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, RwLock};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Maior arquivo guardado: 2 MiB.
pub const MAX_ARQUIVO: u64 = 2 * 1024 * 1024;
/// Total de conteúdo guardado por execução: 100 MiB.
pub const MAX_EXECUCAO: u64 = 100 * 1024 * 1024;
/// Mais escritas guardadas por execução (o manifesto não cresce sem fim).
pub const MAX_ENTRADAS: usize = 10_000;

/// Nome de blob que este módulo gera (`00000001.bin`); outro nome no manifesto é ignorado.
fn blob_valido(b: &str) -> bool {
    b.len() == 12 && b.ends_with(".bin") && b[..8].bytes().all(|c| c.is_ascii_digit())
}

/// O caminho (ou seu ancestral existente mais próximo) está dentro da raiz?
fn dentro_da_raiz(raiz: &Path, caminho: &Path) -> bool {
    match (raiz.canonicalize(), ancestral_canonico(caminho)) {
        (Ok(r), Some(a)) => a.starts_with(&r),
        _ => false,
    }
}

static BASE: OnceLock<RwLock<Option<PathBuf>>> = OnceLock::new();
static TRAVA: Mutex<()> = Mutex::new(());

fn global() -> &'static RwLock<Option<PathBuf>> {
    BASE.get_or_init(|| RwLock::new(None))
}

/// Liga os checkpoints com a pasta base (`None` desliga).
pub fn configurar(base: Option<PathBuf>) {
    *global().write().unwrap_or_else(|e| e.into_inner()) = base;
}

pub fn base() -> Option<PathBuf> {
    global().read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// 1 a 128 caracteres ASCII alfanuméricos, `-` ou `_` (vira nome de pasta).
pub fn id_execucao_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Uma escrita guardada.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entrada {
    pub seq: u64,
    pub em: DateTime<Utc>,
    pub raiz: PathBuf,
    pub caminho: PathBuf,
    pub existia: bool,
    #[serde(default)]
    pub blob: Option<String>,
    #[serde(default)]
    pub grande: bool,
    #[serde(default)]
    pub sem_espaco: bool,
}

/// O que voltar atrás fez.
#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Volta {
    pub restaurados: Vec<PathBuf>,
    pub apagados: Vec<PathBuf>,
    pub nao_restauraveis: Vec<(PathBuf, String)>,
}

fn pasta(base: &Path, id: &str) -> PathBuf {
    base.join(id)
}

fn manifesto(base: &Path, id: &str) -> PathBuf {
    pasta(base, id).join("manifesto.jsonl")
}

fn blobs(base: &Path, id: &str) -> PathBuf {
    pasta(base, id).join("blobs")
}

/// Guarda o estado de `caminho` antes da escrita (base global). Nunca falha para quem chama.
pub fn guardar_antes(id_execucao: &str, raiz: &Path, caminho: &Path) {
    if let Some(b) = base() {
        guardar_em(&b, id_execucao, raiz, caminho);
    }
}

pub fn guardar_em(base: &Path, id: &str, raiz: &Path, caminho: &Path) {
    if !id_execucao_valido(id) {
        return;
    }
    let meta = fs::symlink_metadata(caminho).ok();
    // Pasta ou link simbólico: a ferramenta recusa ou não é nossa; não guarda.
    if meta
        .as_ref()
        .is_some_and(|m| m.is_dir() || m.file_type().is_symlink())
    {
        return;
    }
    if !dentro_da_raiz(raiz, caminho) {
        return;
    }
    let _t = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    if let Err(e) = fs::create_dir_all(blobs(base, id)) {
        eprintln!("pontos: não criou a pasta: {e}");
        return;
    }
    let anteriores = entradas_em(base, id);
    if anteriores.len() >= MAX_ENTRADAS {
        return;
    }
    let seq = anteriores.iter().map(|e| e.seq).max().unwrap_or(0) + 1;
    let mut entrada = Entrada {
        seq,
        em: Utc::now(),
        raiz: raiz.to_path_buf(),
        caminho: caminho.to_path_buf(),
        existia: meta.is_some(),
        blob: None,
        grande: false,
        sem_espaco: false,
    };
    if let Some(m) = &meta {
        let usado: u64 = anteriores
            .iter()
            .filter_map(|e| e.blob.as_ref())
            .filter(|b| blob_valido(b))
            .filter_map(|b| fs::metadata(blobs(base, id).join(b)).ok())
            .map(|m| m.len())
            .sum();
        if m.len() > MAX_ARQUIVO {
            entrada.grande = true;
        } else if usado + m.len() > MAX_EXECUCAO {
            entrada.sem_espaco = true;
        } else {
            let nome = format!("{seq:08}.bin");
            match fs::copy(caminho, blobs(base, id).join(&nome)) {
                Ok(_) => entrada.blob = Some(nome),
                Err(e) => eprintln!("pontos: não copiou o conteúdo: {e}"),
            }
        }
    }
    let Ok(linha) = serde_json::to_string(&entrada) else {
        return;
    };
    let r = zylos_egress::jsonl::anexar_linhas(&manifesto(base, id), &[linha]);
    if let Err(e) = r {
        eprintln!("pontos: não gravou o manifesto: {e}");
    }
}

/// As escritas guardadas da execução (linhas ilegíveis ficam de fora).
pub fn entradas(id: &str) -> Vec<Entrada> {
    base().map(|b| entradas_em(&b, id)).unwrap_or_default()
}

pub fn entradas_em(base: &Path, id: &str) -> Vec<Entrada> {
    if !id_execucao_valido(id) {
        return Vec::new();
    }
    fs::read_to_string(manifesto(base, id))
        .map(|t| {
            t.lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Volta cada arquivo mudado a partir de `desde` ao estado de antes da primeira dessas
/// mudanças: regrava o conteúdo antigo ou apaga o que foi criado.
pub fn voltar(id: &str, desde: DateTime<Utc>) -> Volta {
    base().map(|b| voltar_em(&b, id, desde)).unwrap_or_default()
}

/// Como [`voltar`], sem tocar no arquivo que mudou por fora: `mudou` recebe a última escrita
/// guardada dele e o caminho.
pub fn voltar_menos(
    id: &str,
    desde: DateTime<Utc>,
    mudou: &dyn Fn(&Entrada, &Path) -> bool,
) -> Volta {
    base()
        .map(|b| voltar_menos_em(&b, id, desde, mudou))
        .unwrap_or_default()
}

/// O ancestral existente mais próximo, canônico.
fn ancestral_canonico(p: &Path) -> Option<PathBuf> {
    p.ancestors().find_map(|a| a.canonicalize().ok())
}

pub fn voltar_em(base: &Path, id: &str, desde: DateTime<Utc>) -> Volta {
    voltar_menos_em(base, id, desde, &|_, _| false)
}

pub fn voltar_menos_em(
    base: &Path,
    id: &str,
    desde: DateTime<Utc>,
    mudou: &dyn Fn(&Entrada, &Path) -> bool,
) -> Volta {
    let mut v = Volta::default();
    let mut primeiras: BTreeMap<PathBuf, Entrada> = BTreeMap::new();
    let mut ultimas: BTreeMap<PathBuf, Entrada> = BTreeMap::new();
    let mut todas = entradas_em(base, id);
    todas.sort_by_key(|e| e.seq);
    for e in todas.into_iter().filter(|e| e.em >= desde) {
        ultimas.insert(e.caminho.clone(), e.clone());
        primeiras.entry(e.caminho.clone()).or_insert(e);
    }
    for (caminho, e) in primeiras {
        if ultimas.get(&caminho).is_some_and(|u| mudou(u, &caminho)) {
            v.nao_restauraveis.push((
                caminho,
                "mudou depois, fora das ferramentas de arquivo".into(),
            ));
            continue;
        }
        let dentro = dentro_da_raiz(&e.raiz, &caminho);
        let atual = fs::symlink_metadata(&caminho).ok();
        if !dentro
            || atual
                .as_ref()
                .is_some_and(|m| m.is_dir() || m.file_type().is_symlink())
        {
            v.nao_restauraveis
                .push((caminho, "fora da pasta de trabalho".into()));
            continue;
        }
        if !e.existia {
            if atual.is_some() {
                match fs::remove_file(&caminho) {
                    Ok(()) => v.apagados.push(caminho),
                    Err(err) => v
                        .nao_restauraveis
                        .push((caminho, format!("não apagou: {err}"))),
                }
            }
            continue;
        }
        let motivo = if e.grande {
            "arquivo grande demais para guardar (mais de 2 MiB)"
        } else if e.sem_espaco {
            "o limite de 100 MiB guardados da execução acabou"
        } else {
            "a cópia guardada sumiu"
        };
        let Some(dados) = e
            .blob
            .as_ref()
            .filter(|b| blob_valido(b))
            .and_then(|b| fs::read(blobs(base, id).join(b)).ok())
        else {
            v.nao_restauraveis.push((caminho, motivo.into()));
            continue;
        };
        let r = caminho
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&caminho, dados));
        match r {
            Ok(()) => v.restaurados.push(caminho),
            Err(err) => v
                .nao_restauraveis
                .push((caminho, format!("não regravou: {err}"))),
        }
    }
    v
}

/// Mais linhas por lado que o diff compara (acima, o arquivo sai sem as linhas).
pub const MAX_LINHAS_DIFF: usize = 3_000;
/// Linhas de contexto em volta de cada mudança.
const CONTEXTO: usize = 3;

/// Uma linha do diff: `tipo` é ' ' (igual), '-' (saiu) ou '+' (entrou); os números contam
/// de 1, no arquivo de antes e no de agora.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct LinhaDiff {
    pub tipo: char,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub antes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depois: Option<usize>,
    pub texto: String,
}

/// Diff por linhas (LCS), só com as mudanças e `CONTEXTO` linhas em volta. Entre trechos
/// separados vem uma linha `tipo` '~' com o número de linhas iguais puladas no `texto`.
/// `None` quando um dos lados passa de [`MAX_LINHAS_DIFF`].
pub fn diff_linhas(antes: &str, depois: &str) -> Option<Vec<LinhaDiff>> {
    let a: Vec<&str> = antes.lines().collect();
    let b: Vec<&str> = depois.lines().collect();
    if a.len() > MAX_LINHAS_DIFF || b.len() > MAX_LINHAS_DIFF {
        return None;
    }
    let (n, m) = (a.len(), b.len());
    // lcs[i][j] = maior subsequência comum de a[i..] e b[j..].
    let mut lcs = vec![0u16; (n + 1) * (m + 1)];
    let at = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[at(i, j)] = if a[i] == b[j] {
                lcs[at(i + 1, j + 1)] + 1
            } else {
                lcs[at(i + 1, j)].max(lcs[at(i, j + 1)])
            };
        }
    }
    let mut todas = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            todas.push(LinhaDiff {
                tipo: ' ',
                antes: Some(i + 1),
                depois: Some(j + 1),
                texto: a[i].to_string(),
            });
            i += 1;
            j += 1;
        } else if i < n && (j == m || lcs[at(i + 1, j)] >= lcs[at(i, j + 1)]) {
            todas.push(LinhaDiff {
                tipo: '-',
                antes: Some(i + 1),
                depois: None,
                texto: a[i].to_string(),
            });
            i += 1;
        } else {
            todas.push(LinhaDiff {
                tipo: '+',
                antes: None,
                depois: Some(j + 1),
                texto: b[j].to_string(),
            });
            j += 1;
        }
    }
    // Só as linhas perto de uma mudança.
    let perto: Vec<bool> = (0..todas.len())
        .map(|k| {
            let ini = k.saturating_sub(CONTEXTO);
            let fim = (k + CONTEXTO + 1).min(todas.len());
            todas[ini..fim].iter().any(|l| l.tipo != ' ')
        })
        .collect();
    let mut r = Vec::new();
    let mut pulou = 0usize;
    for (l, p) in todas.into_iter().zip(perto) {
        if p {
            if pulou > 0 && !r.is_empty() {
                r.push(LinhaDiff {
                    tipo: '~',
                    antes: None,
                    depois: None,
                    texto: pulou.to_string(),
                });
            }
            pulou = 0;
            r.push(l);
        } else {
            pulou += 1;
        }
    }
    Some(r)
}

/// Arquivos mudados pela execução: (entrada da primeira escrita, conteúdo de antes). O de
/// antes é `None` quando o arquivo não existia ou a cópia não foi guardada (grande, sem
/// espaço). Um arquivo por caminho, na ordem da primeira escrita.
pub fn mudados(id: &str) -> Vec<(Entrada, Option<Vec<u8>>)> {
    base().map(|b| mudados_em(&b, id)).unwrap_or_default()
}

pub fn mudados_em(base: &Path, id: &str) -> Vec<(Entrada, Option<Vec<u8>>)> {
    let mut todas = entradas_em(base, id);
    todas.sort_by_key(|e| e.seq);
    let mut vistos = std::collections::BTreeSet::new();
    todas
        .into_iter()
        .filter(|e| vistos.insert(e.caminho.clone()))
        .map(|e| {
            let antes = e
                .blob
                .as_ref()
                .filter(|b| e.existia && blob_valido(b))
                .and_then(|b| fs::read(blobs(base, id).join(b)).ok());
            (e, antes)
        })
        .collect()
}

/// Apaga os checkpoints de uma execução.
pub fn apagar(id: &str) {
    if let (Some(b), true) = (base(), id_execucao_valido(id)) {
        let _ = fs::remove_dir_all(pasta(&b, id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn montar() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("base");
        let raiz = d.path().join("raiz");
        fs::create_dir_all(&raiz).unwrap();
        (d, base, raiz)
    }

    fn antes() -> DateTime<Utc> {
        Utc::now() - Duration::hours(1)
    }

    #[test]
    fn escrever_e_voltar_restaura() {
        let (_d, base, raiz) = montar();
        let a = raiz.join("a.txt");
        fs::write(&a, "antes").unwrap();
        guardar_em(&base, "e1", &raiz, &a);
        fs::write(&a, "depois").unwrap();
        let v = voltar_em(&base, "e1", antes());
        assert_eq!(v.restaurados, vec![a.clone()]);
        assert_eq!(fs::read_to_string(&a).unwrap(), "antes");
    }

    #[test]
    fn criado_depois_e_apagado() {
        let (_d, base, raiz) = montar();
        let a = raiz.join("sub/novo.txt");
        guardar_em(&base, "e2", &raiz, &a);
        fs::create_dir_all(a.parent().unwrap()).unwrap();
        fs::write(&a, "novo").unwrap();
        let v = voltar_em(&base, "e2", antes());
        assert_eq!(v.apagados, vec![a.clone()]);
        assert!(!a.exists());
    }

    #[test]
    fn duas_edicoes_voltam_a_primeira_e_desde_filtra() {
        let (_d, base, raiz) = montar();
        let a = raiz.join("a.txt");
        fs::write(&a, "v1").unwrap();
        guardar_em(&base, "e3", &raiz, &a);
        fs::write(&a, "v2").unwrap();
        let meio = Utc::now();
        guardar_em(&base, "e3", &raiz, &a);
        fs::write(&a, "v3").unwrap();
        voltar_em(&base, "e3", meio);
        assert_eq!(fs::read_to_string(&a).unwrap(), "v2");
        voltar_em(&base, "e3", antes());
        assert_eq!(fs::read_to_string(&a).unwrap(), "v1");
        assert_eq!(entradas_em(&base, "e3").len(), 2);
    }

    #[test]
    fn grande_nao_volta() {
        let (_d, base, raiz) = montar();
        let a = raiz.join("g.bin");
        fs::write(&a, vec![0u8; (MAX_ARQUIVO + 1) as usize]).unwrap();
        guardar_em(&base, "e4", &raiz, &a);
        let es = entradas_em(&base, "e4");
        assert!(es[0].grande && es[0].blob.is_none());
        let v = voltar_em(&base, "e4", antes());
        assert!(v.nao_restauraveis[0].1.contains("grande"));
    }

    #[test]
    fn fora_da_raiz_nao_grava_e_blob_estranho_e_ignorado() {
        let (d, base, raiz) = montar();
        let fora = d.path().join("fora.txt");
        fs::write(&fora, "x").unwrap();
        guardar_em(&base, "e6", &raiz, &fora);
        assert!(entradas_em(&base, "e6").is_empty());
        assert!(blob_valido("00000001.bin"));
        assert!(!blob_valido("../../x.bin"));
    }

    #[test]
    fn id_invalido_nao_grava() {
        let (_d, base, raiz) = montar();
        let a = raiz.join("a.txt");
        fs::write(&a, "x").unwrap();
        guardar_em(&base, "../fora", &raiz, &a);
        assert!(!base.exists());
        assert!(id_execucao_valido("abc-123_X"));
        assert!(!id_execucao_valido(""));
        assert!(!id_execucao_valido(&"a".repeat(129)));
    }

    #[cfg(unix)]
    #[test]
    fn link_no_lugar_do_arquivo_nao_e_seguido() {
        let (d, base, raiz) = montar();
        let a = raiz.join("a.txt");
        fs::write(&a, "antes").unwrap();
        guardar_em(&base, "e5", &raiz, &a);
        let fora = d.path().join("fora.txt");
        fs::write(&fora, "não mexa").unwrap();
        fs::remove_file(&a).unwrap();
        std::os::unix::fs::symlink(&fora, &a).unwrap();
        let v = voltar_em(&base, "e5", antes());
        assert_eq!(v.nao_restauraveis.len(), 1);
        assert_eq!(fs::read_to_string(&fora).unwrap(), "não mexa");
    }

    #[test]
    fn diff_por_linhas_com_contexto_e_pulos() {
        let antes: String = (1..=20).map(|i| format!("l{i}\n")).collect();
        let depois = antes.replace("l2\n", "dois\n").replace("l18\n", "") + "fim\n";
        let d = diff_linhas(&antes, &depois).unwrap();
        let tipos: String = d.iter().map(|l| l.tipo).collect();
        assert!(tipos.starts_with(" -+   "), "{tipos}");
        assert!(tipos.contains('~'), "{tipos}");
        let menos = d.iter().find(|l| l.tipo == '-').unwrap();
        assert_eq!((menos.antes, menos.texto.as_str()), (Some(2), "l2"));
        let mais = d.iter().rfind(|l| l.tipo == '+').unwrap();
        assert_eq!((mais.depois, mais.texto.as_str()), (Some(20), "fim"));
        assert!(diff_linhas("a\nb", "a\nb").unwrap().is_empty());
        let grande = "x\n".repeat(MAX_LINHAS_DIFF + 1);
        assert!(diff_linhas(&grande, "").is_none());
    }

    #[test]
    fn mudados_um_por_caminho_com_o_conteudo_de_antes() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("pontos");
        let raiz = d.path().join("trab");
        std::fs::create_dir_all(&raiz).unwrap();
        let f = raiz.join("a.txt");
        std::fs::write(&f, "velho").unwrap();
        guardar_em(&base, "e1", &raiz, &f);
        std::fs::write(&f, "meio").unwrap();
        guardar_em(&base, "e1", &raiz, &f);
        let novo = raiz.join("b.txt");
        guardar_em(&base, "e1", &raiz, &novo);
        let m = mudados_em(&base, "e1");
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].1.as_deref(), Some(&b"velho"[..]));
        assert!(m[1].1.is_none() && !m[1].0.existia);
    }
}
