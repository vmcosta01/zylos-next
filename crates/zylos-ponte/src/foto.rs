//! Foto de banco e arquivos antes/depois de uma ação, e o diff entre duas fotos.
//!
//! Regra: nada inventado. O que não dá para afirmar é indeciso, nunca "igual".

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_bancos_locais::{BancoLocal, Resultado, Tabela, Valor};

/// Teto de linhas por tabela, de linhas no total, de arquivos e de bytes para hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limites {
    pub linhas_por_tabela: usize,
    pub linhas_total: usize,
    pub arquivos: usize,
    pub bytes_para_hash: u64,
}

impl Default for Limites {
    fn default() -> Self {
        Self {
            linhas_por_tabela: 20_000,
            linhas_total: 200_000,
            arquivos: 20_000,
            bytes_para_hash: 32 * 1024 * 1024,
        }
    }
}

/// Uma tabela fotografada: colunas, chave primária, linhas lidas e se foi truncada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FotoTabela {
    pub colunas: Vec<String>,
    pub chave: Vec<String>,
    pub linhas: Vec<Vec<Valor>>,
    pub truncada: bool,
}

/// O banco inteiro: impressão (sha256 do arquivo copiado) e as tabelas lidas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FotoBanco {
    pub impressao: String,
    /// A impressão é do conteúdo inteiro; foto antiga, sem o campo, não conta com isso.
    #[serde(default)]
    pub impressao_do_conteudo: bool,
    pub tabelas: BTreeMap<String, FotoTabela>,
    /// Tabela → motivo de não ter sido lida.
    pub ilegiveis: BTreeMap<String, String>,
}

/// Um arquivo visto: tamanho, mtime em ms e sha256 (só se coube no teto de bytes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArquivoVisto {
    pub tamanho: u64,
    pub modificado_ms: i64,
    pub sha256: Option<String>,
}

/// Os arquivos fotografados: o que foi visto e quais pastas foram lidas até o fim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FotoArquivos {
    pub arquivos: BTreeMap<String, ArquivoVisto>,
    /// Pastas lidas até o fim; `""` = raiz. Pasta em aberto não entra.
    pub pastas_listadas: BTreeSet<String>,
    /// Pastas que existiam mas não foram lidas até o fim.
    #[serde(default)]
    pub pastas_em_aberto: BTreeSet<String>,
    pub completo: bool,
}

/// Uma foto: instante, banco (se houver) e arquivos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Foto {
    pub em: chrono::DateTime<chrono::Utc>,
    pub banco: Option<FotoBanco>,
    pub arquivos: FotoArquivos,
}

/// Uma mudança de linha, casada pela chave primária ou pela linha inteira.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum MudancaLinha {
    Criada {
        chave: String,
        valores: BTreeMap<String, Valor>,
    },
    Apagada {
        chave: String,
        valores: BTreeMap<String, Valor>,
    },
    Alterada {
        chave: String,
        campos: BTreeMap<String, (Valor, Valor)>,
    },
}

/// Uma mudança de arquivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum MudancaArquivo {
    Criado { caminho: String },
    Apagado { caminho: String },
    Alterado { caminho: String },
    NaoConfirmado { caminho: String, motivo: String },
}

/// O diff de uma tabela: mudanças e se a comparação foi sem chave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffTabela {
    pub mudancas: Vec<MudancaLinha>,
    pub sem_chave: bool,
}

/// O diff entre duas fotos: tabelas que mudaram, indecisas e arquivos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diff {
    pub tabelas: BTreeMap<String, DiffTabela>,
    /// Tabela → por que não dá para afirmar.
    pub indecisas: BTreeMap<String, String>,
    pub arquivos: Vec<MudancaArquivo>,
    /// Quantas tabelas comparadas não mudaram.
    pub sem_mudanca: usize,
}

impl Diff {
    /// Verdade quando nada mudou e nada ficou indeciso.
    pub fn vazio(&self) -> bool {
        self.tabelas.is_empty() && self.indecisas.is_empty() && self.arquivos.is_empty()
    }
}

/// Fotografa o banco paginando com `ler(tabela, continuacao, 1000)`.
///
/// Passou do teto da tabela ou do total: `truncada: true` com as linhas lidas até ali.
/// `ilegivel` ou erro numa tabela: entra em `ilegivel`, sem parar as outras.
/// Erro `Mudou` em qualquer leitura: propaga, pois a foto não é confiável.
pub fn fotografar_banco(b: &dyn BancoLocal, l: &Limites) -> Resultado<FotoBanco> {
    let tabelas = b.tabelas()?;
    let mut foto = FotoBanco {
        impressao: b.impressao().to_string(),
        impressao_do_conteudo: b.impressao_cobre_o_conteudo(),
        tabelas: BTreeMap::new(),
        ilegiveis: BTreeMap::new(),
    };
    let mut total = 0usize;
    for t in &tabelas {
        if let Some(motivo) = &t.ilegivel {
            foto.ilegiveis.insert(t.nome.clone(), motivo.clone());
            continue;
        }
        match fotografar_tabela(b, t, l, &mut total) {
            Ok(ft) => {
                foto.tabelas.insert(t.nome.clone(), ft);
            }
            Err(e) => {
                // Erro Mudou invalida a foto inteira; os demais só tornam a tabela ilegível.
                if e.classe == zylos_bancos_locais::ClasseErro::Mudou {
                    return Err(e);
                }
                foto.ilegiveis.insert(t.nome.clone(), e.mensagem);
            }
        }
    }
    Ok(foto)
}

fn fotografar_tabela(
    b: &dyn BancoLocal,
    t: &Tabela,
    l: &Limites,
    total: &mut usize,
) -> Resultado<FotoTabela> {
    let mut linhas: Vec<Vec<Valor>> = Vec::new();
    let mut continuacao: Option<String> = None;
    let mut truncada = false;
    loop {
        let pagina = b.ler(&t.nome, continuacao.as_deref(), 1000)?;
        // A página pode trazer mais do que o teto permite: corta e marca truncada.
        let teto_tabela = l.linhas_por_tabela.saturating_sub(linhas.len());
        let teto_total = l.linhas_total.saturating_sub(*total);
        let teto = teto_tabela.min(teto_total);
        let lidas = pagina.linhas.len().min(teto);
        if pagina.linhas.len() > teto {
            linhas.extend(pagina.linhas.into_iter().take(teto));
            *total += lidas;
            truncada = true;
            break;
        }
        linhas.extend(pagina.linhas);
        *total += lidas;
        if pagina.continuacao.is_none() {
            break;
        }
        if linhas.len() >= l.linhas_por_tabela || *total >= l.linhas_total {
            truncada = true;
            break;
        }
        continuacao = pagina.continuacao;
    }
    Ok(FotoTabela {
        colunas: t.colunas.iter().map(|c| c.nome.clone()).collect(),
        chave: t.chave().into_iter().map(String::from).collect(),
        linhas,
        truncada,
    })
}

/// Fotografa os arquivos sob `raiz`, sem seguir link, com teto de arquivos.
///
/// `pastas_listadas` só recebe a pasta lida até o fim. Limite estourado:
/// `completo = false` e as pastas em aberto não entram.
pub fn fotografar_arquivos(raiz: &Path, l: &Limites) -> std::io::Result<FotoArquivos> {
    let mut foto = FotoArquivos {
        arquivos: BTreeMap::new(),
        pastas_listadas: BTreeSet::new(),
        pastas_em_aberto: BTreeSet::new(),
        completo: true,
    };
    let mut pilha: Vec<PathBuf> = vec![raiz.to_path_buf()];
    while let Some(pasta) = pilha.pop() {
        let mut entradas: Vec<PathBuf> = Vec::new();
        let mut leitura_ok = true;
        match fs::read_dir(&pasta) {
            Ok(rd) => {
                for entrada in rd {
                    match entrada {
                        Ok(e) => entradas.push(e.path()),
                        Err(_) => leitura_ok = false,
                    }
                }
            }
            Err(_) => leitura_ok = false,
        }
        entradas.sort();
        let mut subpastas: Vec<PathBuf> = Vec::new();
        for caminho in entradas {
            let meta = match fs::symlink_metadata(&caminho) {
                Ok(m) => m,
                Err(_) => {
                    leitura_ok = false;
                    continue;
                }
            };
            if meta.file_type().is_symlink() {
                continue; // sem seguir link
            }
            if meta.is_dir() {
                subpastas.push(caminho);
            } else if meta.is_file() {
                if foto.arquivos.len() >= l.arquivos {
                    foto.completo = false;
                    leitura_ok = false;
                    break;
                }
                let rel = caminho
                    .strip_prefix(raiz)
                    .unwrap_or(&caminho)
                    .to_string_lossy()
                    .replace('\\', "/");
                let modificado_ms = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(-1);
                let sha256 = if meta.len() <= l.bytes_para_hash {
                    hash_arquivo(&caminho).ok()
                } else {
                    None
                };
                foto.arquivos.insert(
                    rel,
                    ArquivoVisto {
                        tamanho: meta.len(),
                        modificado_ms,
                        sha256,
                    },
                );
            }
        }
        let rel = if pasta == raiz {
            String::new()
        } else {
            pasta
                .strip_prefix(raiz)
                .unwrap_or(&pasta)
                .to_string_lossy()
                .replace('\\', "/")
        };
        if leitura_ok {
            foto.pastas_listadas.insert(rel);
        } else {
            foto.completo = false;
            foto.pastas_em_aberto.insert(rel);
        }
        // Empilha ao contrário para processar em ordem crescente.
        for sub in subpastas.into_iter().rev() {
            pilha.push(sub);
        }
    }
    Ok(foto)
}

fn hash_arquivo(caminho: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut arq = fs::File::open(caminho)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = arq.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Compara duas fotos. O que não dá para afirmar vira indeciso, nunca "igual".
pub fn comparar(antes: &Foto, depois: &Foto) -> Diff {
    let mut diff = Diff {
        tabelas: BTreeMap::new(),
        indecisas: BTreeMap::new(),
        arquivos: Vec::new(),
        sem_mudanca: 0,
    };
    comparar_bancos(&mut diff, &antes.banco, &depois.banco);
    comparar_arquivos(&mut diff, &antes.arquivos, &depois.arquivos);
    diff
}

fn comparar_bancos(diff: &mut Diff, antes: &Option<FotoBanco>, depois: &Option<FotoBanco>) {
    match (antes, depois) {
        (None, None) => {}
        (Some(a), Some(d)) => {
            if a.impressao_do_conteudo && d.impressao_do_conteudo && a.impressao == d.impressao {
                // Arquivo idêntico: nada mudou, nem nas truncadas/ilegíveis.
                return;
            }
            let mut nomes: BTreeSet<&str> = BTreeSet::new();
            nomes.extend(a.tabelas.keys().map(String::as_str));
            nomes.extend(a.ilegiveis.keys().map(String::as_str));
            nomes.extend(d.tabelas.keys().map(String::as_str));
            nomes.extend(d.ilegiveis.keys().map(String::as_str));
            for nome in nomes {
                comparar_tabela(diff, nome, a, d);
            }
        }
        (Some(a), None) => {
            for nome in a.tabelas.keys().chain(a.ilegiveis.keys()) {
                diff.indecisas
                    .insert(nome.clone(), "banco só na foto anterior".to_string());
            }
        }
        (None, Some(d)) => {
            for nome in d.tabelas.keys().chain(d.ilegiveis.keys()) {
                diff.indecisas
                    .insert(nome.clone(), "banco só na foto nova".to_string());
            }
        }
    }
}

fn comparar_tabela(diff: &mut Diff, nome: &str, antes: &FotoBanco, depois: &FotoBanco) {
    let a = antes.tabelas.get(nome);
    let d = depois.tabelas.get(nome);
    let a_ilegivel = antes.ilegiveis.get(nome);
    let d_ilegivel = depois.ilegiveis.get(nome);
    match (a, d) {
        (Some(a), Some(d)) => {
            if a.colunas != d.colunas {
                diff.indecisas
                    .insert(nome.to_string(), "a estrutura mudou".to_string());
                return;
            }
            if a.truncada || d.truncada {
                // Mesmo conteúdo lido também é indeciso: o resto não foi visto.
                diff.indecisas.insert(
                    nome.to_string(),
                    "tabela truncada: o resto não foi visto".to_string(),
                );
                return;
            }
            let dt = diff_tabela(a, d);
            if dt.mudancas.is_empty() {
                diff.sem_mudanca += 1;
            } else {
                diff.tabelas.insert(nome.to_string(), dt);
            }
        }
        (Some(a), None) => {
            if let Some(motivo) = d_ilegivel {
                diff.indecisas.insert(nome.to_string(), motivo.clone());
            } else {
                // Tabela apagada: todas as linhas contam como apagadas.
                let dt = diff_tabela_apagada(a);
                diff.tabelas.insert(nome.to_string(), dt);
            }
        }
        (None, Some(d)) => {
            if let Some(motivo) = a_ilegivel {
                diff.indecisas.insert(nome.to_string(), motivo.clone());
            } else {
                let dt = diff_tabela_criada(d);
                diff.tabelas.insert(nome.to_string(), dt);
            }
        }
        (None, None) => {
            // Ilegível nos dois lados: indecisa com o motivo da foto nova.
            if let Some(motivo) = d_ilegivel.or(a_ilegivel) {
                diff.indecisas.insert(nome.to_string(), motivo.clone());
            }
        }
    }
}

fn diff_tabela(a: &FotoTabela, d: &FotoTabela) -> DiffTabela {
    if a.chave.is_empty() || d.chave.is_empty() || a.chave != d.chave {
        return diff_sem_chave(a, d);
    }
    // Chave primária: casa pela chave, mas só se ela for única nos dois lados.
    let mut antes_por_chave: HashMap<String, &Vec<Valor>> = HashMap::new();
    let mut chave_repetida = false;
    for linha in &a.linhas {
        let k = chave_da_linha(&a.chave, &a.colunas, linha);
        if antes_por_chave.insert(k, linha).is_some() {
            chave_repetida = true;
        }
    }
    let mut depois_por_chave: HashMap<String, &Vec<Valor>> = HashMap::new();
    for linha in &d.linhas {
        let k = chave_da_linha(&d.chave, &d.colunas, linha);
        if depois_por_chave.insert(k, linha).is_some() {
            chave_repetida = true;
        }
    }
    if chave_repetida {
        return diff_sem_chave(a, d);
    }
    let mut mudancas = Vec::new();
    for (k, linha) in &antes_por_chave {
        match depois_por_chave.get(k) {
            None => mudancas.push(MudancaLinha::Apagada {
                chave: k.clone(),
                valores: linha_para_valores(&a.colunas, linha),
            }),
            Some(depois_linha) => {
                let campos: BTreeMap<String, (Valor, Valor)> = a
                    .colunas
                    .iter()
                    .zip(linha.iter())
                    .zip(depois_linha.iter())
                    .filter(|((_, v1), v2)| v1 != v2)
                    .map(|((col, v1), v2)| (col.clone(), (v1.clone(), v2.clone())))
                    .collect();
                if !campos.is_empty() {
                    mudancas.push(MudancaLinha::Alterada {
                        chave: k.clone(),
                        campos,
                    });
                }
            }
        }
    }
    for (k, linha) in &depois_por_chave {
        if !antes_por_chave.contains_key(k) {
            mudancas.push(MudancaLinha::Criada {
                chave: k.clone(),
                valores: linha_para_valores(&d.colunas, linha),
            });
        }
    }
    // Ordem estável: por chave, depois por tipo.
    mudancas.sort_by(|x, y| {
        chave_de(x)
            .cmp(chave_de(y))
            .then_with(|| tipo_de(x).cmp(&tipo_de(y)))
    });
    DiffTabela {
        mudancas,
        sem_chave: false,
    }
}

/// Sem chave (ou chave repetida): multiconjunto de linhas inteiras + ocorrência.
fn diff_sem_chave(a: &FotoTabela, d: &FotoTabela) -> DiffTabela {
    let mut antes: HashMap<String, Vec<&Vec<Valor>>> = HashMap::new();
    for linha in &a.linhas {
        antes
            .entry(assinatura_linha(linha))
            .or_default()
            .push(linha);
    }
    let mut depois: HashMap<String, Vec<&Vec<Valor>>> = HashMap::new();
    for linha in &d.linhas {
        depois
            .entry(assinatura_linha(linha))
            .or_default()
            .push(linha);
    }
    let mut mudancas = Vec::new();
    let mut assinaturas: Vec<&String> = antes.keys().chain(depois.keys()).collect();
    assinaturas.sort();
    assinaturas.dedup();
    for assinatura in assinaturas {
        let antes = antes.get(assinatura).map_or(&[][..], Vec::as_slice);
        let depois = depois.get(assinatura).map_or(&[][..], Vec::as_slice);
        let chave = |i: usize| format!("{}#{}", &assinatura[..12.min(assinatura.len())], i + 1);
        for (i, linha) in antes.iter().enumerate().skip(depois.len()) {
            mudancas.push(MudancaLinha::Apagada {
                chave: chave(i),
                valores: linha_para_valores(&a.colunas, linha),
            });
        }
        for (i, linha) in depois.iter().enumerate().skip(antes.len()) {
            mudancas.push(MudancaLinha::Criada {
                chave: chave(i),
                valores: linha_para_valores(&d.colunas, linha),
            });
        }
    }
    DiffTabela {
        mudancas,
        sem_chave: true,
    }
}

fn diff_tabela_apagada(a: &FotoTabela) -> DiffTabela {
    let mut mudancas = Vec::new();
    for linha in &a.linhas {
        mudancas.push(MudancaLinha::Apagada {
            chave: chave_da_linha(&a.chave, &a.colunas, linha),
            valores: linha_para_valores(&a.colunas, linha),
        });
    }
    DiffTabela {
        mudancas,
        sem_chave: a.chave.is_empty(),
    }
}

fn diff_tabela_criada(d: &FotoTabela) -> DiffTabela {
    let mut mudancas = Vec::new();
    for linha in &d.linhas {
        mudancas.push(MudancaLinha::Criada {
            chave: chave_da_linha(&d.chave, &d.colunas, linha),
            valores: linha_para_valores(&d.colunas, linha),
        });
    }
    DiffTabela {
        mudancas,
        sem_chave: d.chave.is_empty(),
    }
}

/// Chave = JSON compacto dos textos dos valores da chave, na ordem da chave.
fn chave_da_linha(chave: &[String], colunas: &[String], linha: &[Valor]) -> String {
    let textos: Vec<String> = chave
        .iter()
        .filter_map(|nome| {
            let pos = colunas.iter().position(|c| c == nome)?;
            linha.get(pos).map(|v| v.texto())
        })
        .collect();
    serde_json::to_string(&textos).unwrap_or_else(|_| format!("{:?}", textos))
}

/// Assinatura da linha inteira: sha256 dos textos dos valores, em ordem.
fn assinatura_linha(linha: &[Valor]) -> String {
    let mut hasher = Sha256::new();
    for v in linha {
        hasher.update(v.texto().as_bytes());
        hasher.update(b"\0");
    }
    format!("{:x}", hasher.finalize())
}

fn linha_para_valores(colunas: &[String], linha: &[Valor]) -> BTreeMap<String, Valor> {
    colunas
        .iter()
        .zip(linha.iter())
        .map(|(c, v)| (c.clone(), v.clone()))
        .collect()
}

fn chave_de(m: &MudancaLinha) -> &str {
    match m {
        MudancaLinha::Criada { chave, .. }
        | MudancaLinha::Apagada { chave, .. }
        | MudancaLinha::Alterada { chave, .. } => chave,
    }
}

fn tipo_de(m: &MudancaLinha) -> u8 {
    match m {
        MudancaLinha::Apagada { .. } => 0,
        MudancaLinha::Alterada { .. } => 1,
        MudancaLinha::Criada { .. } => 2,
    }
}

fn comparar_arquivos(diff: &mut Diff, antes: &FotoArquivos, depois: &FotoArquivos) {
    let mut caminhos: BTreeSet<&str> = BTreeSet::new();
    caminhos.extend(antes.arquivos.keys().map(String::as_str));
    caminhos.extend(depois.arquivos.keys().map(String::as_str));
    for caminho in caminhos {
        match (antes.arquivos.get(caminho), depois.arquivos.get(caminho)) {
            (None, Some(_)) => {
                if ausencia_provada(caminho, antes) {
                    diff.arquivos.push(MudancaArquivo::Criado {
                        caminho: caminho.to_string(),
                    });
                } else {
                    diff.arquivos.push(MudancaArquivo::NaoConfirmado {
                        caminho: caminho.to_string(),
                        motivo: "pasta-pai não listada no antes".to_string(),
                    });
                }
            }
            (Some(_), None) => {
                if ausencia_provada(caminho, depois) {
                    diff.arquivos.push(MudancaArquivo::Apagado {
                        caminho: caminho.to_string(),
                    });
                } else {
                    diff.arquivos.push(MudancaArquivo::NaoConfirmado {
                        caminho: caminho.to_string(),
                        motivo: "pasta-pai não listada no depois".to_string(),
                    });
                }
            }
            (Some(a), Some(d)) => {
                if a.sha256.is_some() && d.sha256.is_some() {
                    if a.sha256 != d.sha256 {
                        diff.arquivos.push(MudancaArquivo::Alterado {
                            caminho: caminho.to_string(),
                        });
                    }
                // Mesmo sha com data diferente não é mudança.
                } else if a.tamanho != d.tamanho {
                    diff.arquivos.push(MudancaArquivo::Alterado {
                        caminho: caminho.to_string(),
                    });
                } else if a.modificado_ms != d.modificado_ms {
                    diff.arquivos.push(MudancaArquivo::NaoConfirmado {
                        caminho: caminho.to_string(),
                        motivo: "só a data mudou, sem hash dos dois lados".to_string(),
                    });
                }
            }
            (None, None) => {}
        }
    }
}

/// O arquivo não está na foto: dá para afirmar que ele não existia?
///
/// Sobe até a primeira pasta que a foto conhece. Lida até o fim: a ausência
/// está provada. Em aberto: não está.
fn ausencia_provada(caminho: &str, foto: &FotoArquivos) -> bool {
    let mut atual = caminho.rsplit_once('/').map_or("", |(pai, _)| pai);
    loop {
        if foto.pastas_em_aberto.contains(atual) {
            return false;
        }
        if foto.pastas_listadas.contains(atual) {
            return true;
        }
        if atual.is_empty() {
            return false;
        }
        atual = atual.rsplit_once('/').map_or("", |(pai, _)| pai);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use zylos_bancos_locais::{ClasseErro, ErroBanco, Pagina, Tabela};

    fn v(s: &str) -> Valor {
        Valor::Texto(s.to_string())
    }

    fn tabela(nome: &str, colunas: &[(&str, Option<u32>)]) -> Tabela {
        Tabela {
            nome: nome.to_string(),
            colunas: colunas
                .iter()
                .map(|(n, k)| zylos_bancos_locais::Coluna {
                    nome: n.to_string(),
                    tipo: "texto".to_string(),
                    anulavel: true,
                    chave: *k,
                })
                .collect(),
            linhas: None,
            ilegivel: None,
        }
    }

    /// Banco falso: tabelas fixas, paginação por offset, impressão fixa.
    struct BancoFalso {
        tabelas: Vec<Tabela>,
        dados: BTreeMap<String, Vec<Vec<Valor>>>,
        impressao: String,
        cobre: bool,
        mudado: Mutex<bool>,
    }

    impl BancoFalso {
        fn novo(
            tabelas: Vec<Tabela>,
            dados: BTreeMap<String, Vec<Vec<Valor>>>,
            impressao: &str,
        ) -> Self {
            Self {
                tabelas,
                dados,
                impressao: impressao.to_string(),
                cobre: true,
                mudado: Mutex::new(false),
            }
        }
    }

    impl BancoLocal for BancoFalso {
        fn tabelas(&self) -> Resultado<Vec<Tabela>> {
            Ok(self.tabelas.clone())
        }

        fn ler(&self, tabela: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina> {
            if *self.mudado.lock().unwrap() {
                return Err(ErroBanco {
                    classe: ClasseErro::Mudou,
                    mensagem: "banco mudou".to_string(),
                    remedio: "refaça a foto".to_string(),
                });
            }
            let linhas = self.dados.get(tabela).cloned().unwrap_or_default();
            let inicio: usize = depois.and_then(|s| s.parse().ok()).unwrap_or(0);
            let fim = (inicio + max).min(linhas.len());
            let pagina = Pagina {
                colunas: vec!["id".to_string(), "nome".to_string()],
                linhas: linhas[inicio..fim].to_vec(),
                continuacao: if fim < linhas.len() {
                    Some(fim.to_string())
                } else {
                    None
                },
            };
            Ok(pagina)
        }

        fn impressao(&self) -> &str {
            &self.impressao
        }

        fn impressao_cobre_o_conteudo(&self) -> bool {
            self.cobre
        }
    }

    fn foto_banco(b: &BancoFalso, l: &Limites) -> FotoBanco {
        fotografar_banco(b, l).unwrap()
    }

    fn foto_de(b: &BancoFalso, l: &Limites) -> Foto {
        Foto {
            em: chrono::Utc::now(),
            banco: Some(foto_banco(b, l)),
            arquivos: FotoArquivos {
                pastas_em_aberto: BTreeSet::new(),
                arquivos: BTreeMap::new(),
                pastas_listadas: BTreeSet::new(),
                completo: true,
            },
        }
    }

    fn limites() -> Limites {
        Limites::default()
    }

    #[test]
    fn linha_criada_alterada_e_apagada_pela_chave() {
        let t = tabela("clientes", &[("id", Some(1)), ("nome", None)]);
        let antes = BancoFalso::novo(
            vec![t.clone()],
            BTreeMap::from([(
                "clientes".to_string(),
                vec![vec![v("1"), v("ana")], vec![v("2"), v("bia")]],
            )]),
            "aaa",
        );
        let depois = BancoFalso::novo(
            vec![t],
            BTreeMap::from([(
                "clientes".to_string(),
                vec![vec![v("1"), v("ana maria")], vec![v("3"), v("caio")]],
            )]),
            "bbb",
        );
        let d = comparar(&foto_de(&antes, &limites()), &foto_de(&depois, &limites()));
        let dt = d.tabelas.get("clientes").unwrap();
        assert!(!dt.sem_chave);
        assert_eq!(dt.mudancas.len(), 3);
        assert!(
            matches!(&dt.mudancas[1], MudancaLinha::Apagada { chave,.. } if chave == r#"["2"]"#)
        );
        assert!(
            matches!(&dt.mudancas[0], MudancaLinha::Alterada { chave, campos } if chave == r#"["1"]"# && campos.contains_key("nome"))
        );
        assert!(
            matches!(&dt.mudancas[2], MudancaLinha::Criada { chave,.. } if chave == r#"["3"]"#)
        );
        assert!(d.indecisas.is_empty());
    }

    #[test]
    fn sem_chave_com_duplicadas_conta_ocorrencias() {
        let t = tabela("logs", &[("msg", None)]);
        let antes = BancoFalso::novo(
            vec![t.clone()],
            BTreeMap::from([(
                "logs".to_string(),
                vec![vec![v("x")], vec![v("x")], vec![v("x")]],
            )]),
            "aaa",
        );
        let depois = BancoFalso::novo(
            vec![t],
            BTreeMap::from([("logs".to_string(), vec![vec![v("x")], vec![v("x")]])]),
            "bbb",
        );
        let d = comparar(&foto_de(&antes, &limites()), &foto_de(&depois, &limites()));
        let dt = d.tabelas.get("logs").unwrap();
        assert!(dt.sem_chave);
        assert_eq!(dt.mudancas.len(), 1);
        assert!(
            matches!(&dt.mudancas[0], MudancaLinha::Apagada { chave,.. } if chave.ends_with("#3"))
        );
    }

    #[test]
    fn chave_repetida_cai_para_sem_chave() {
        let t = tabela("dup", &[("id", Some(1)), ("nome", None)]);
        let antes = BancoFalso::novo(
            vec![t.clone()],
            BTreeMap::from([(
                "dup".to_string(),
                vec![vec![v("1"), v("ana")], vec![v("1"), v("bia")]],
            )]),
            "aaa",
        );
        let depois = BancoFalso::novo(
            vec![t],
            BTreeMap::from([("dup".to_string(), vec![vec![v("1"), v("ana")]])]),
            "bbb",
        );
        let d = comparar(&foto_de(&antes, &limites()), &foto_de(&depois, &limites()));
        let dt = d.tabelas.get("dup").unwrap();
        assert!(dt.sem_chave);
        assert_eq!(dt.mudancas.len(), 1);
        assert!(matches!(&dt.mudancas[0], MudancaLinha::Apagada { .. }));
    }

    #[test]
    fn truncada_e_indecisa() {
        let t = tabela("grande", &[("id", Some(1))]);
        let linhas: Vec<Vec<Valor>> = (0..5).map(|i| vec![v(&i.to_string())]).collect();
        let antes = BancoFalso::novo(
            vec![t.clone()],
            BTreeMap::from([("grande".to_string(), linhas.clone())]),
            "aaa",
        );
        let depois = BancoFalso::novo(
            vec![t],
            BTreeMap::from([("grande".to_string(), linhas)]),
            "bbb",
        );
        let mut l = limites();
        l.linhas_por_tabela = 2;
        let d = comparar(&foto_de(&antes, &l), &foto_de(&depois, &l));
        assert!(d.tabelas.is_empty());
        assert!(d.indecisas.contains_key("grande"));
    }

    #[test]
    fn tabela_ilegivel_e_indecisa() {
        let mut t = tabela("visao", &[("id", Some(1))]);
        t.ilegivel = Some("visão não é tabela".to_string());
        let antes = BancoFalso::novo(vec![t.clone()], BTreeMap::new(), "aaa");
        let depois = BancoFalso::novo(vec![t], BTreeMap::new(), "bbb");
        let d = comparar(&foto_de(&antes, &limites()), &foto_de(&depois, &limites()));
        assert!(d.indecisas.contains_key("visao"));
        assert!(d.tabelas.is_empty());
    }

    #[test]
    fn estrutura_mudou_e_indecisa() {
        let antes = BancoFalso::novo(
            vec![tabela("t", &[("id", Some(1))])],
            BTreeMap::from([("t".to_string(), vec![vec![v("1")]])]),
            "aaa",
        );
        let depois = BancoFalso::novo(
            vec![tabela("t", &[("id", Some(1)), ("extra", None)])],
            BTreeMap::from([("t".to_string(), vec![vec![v("1"), v("x")]])]),
            "bbb",
        );
        let d = comparar(&foto_de(&antes, &limites()), &foto_de(&depois, &limites()));
        assert_eq!(
            d.indecisas.get("t").map(String::as_str),
            Some("a estrutura mudou")
        );
    }

    #[test]
    fn mesma_impressao_nada_mudou() {
        let t = tabela("t", &[("id", Some(1))]);
        let dados = BTreeMap::from([("t".to_string(), vec![vec![v("1")]])]);
        let antes = BancoFalso::novo(vec![t.clone()], dados.clone(), "mesma");
        let depois = BancoFalso::novo(vec![t], dados, "mesma");
        let d = comparar(&foto_de(&antes, &limites()), &foto_de(&depois, &limites()));
        assert!(d.vazio());
        assert_eq!(d.sem_mudanca, 0);
    }

    /// Servidor: a impressão é só da estrutura, e a linha alterada precisa aparecer.
    #[test]
    fn mesma_impressao_sem_cobrir_o_conteudo_compara_as_linhas() {
        let t = tabela("t", &[("id", Some(1)), ("nome", None)]);
        let foto = |nome: &str| {
            let dados = BTreeMap::from([("t".to_string(), vec![vec![v("1"), v(nome)]])]);
            let mut b = BancoFalso::novo(vec![t.clone()], dados, "mesma");
            b.cobre = false;
            foto_de(&b, &limites())
        };
        let d = comparar(&foto("Ana"), &foto("Bia"));
        assert_eq!(d.tabelas["t"].mudancas.len(), 1);
        let d = comparar(&foto("Ana"), &foto("Ana"));
        assert!(d.vazio());
        assert_eq!(d.sem_mudanca, 1);
    }

    #[test]
    fn arquivo_novo_em_pasta_nao_listada_e_nao_confirmado() {
        let mut antes = FotoArquivos {
            pastas_em_aberto: BTreeSet::from(["sub".to_string()]),
            arquivos: BTreeMap::new(),
            pastas_listadas: BTreeSet::from(["".to_string()]),
            completo: true,
        };
        let mut depois = FotoArquivos {
            pastas_em_aberto: BTreeSet::new(),
            arquivos: BTreeMap::new(),
            pastas_listadas: BTreeSet::from(["".to_string(), "sub".to_string()]),
            completo: true,
        };
        depois.arquivos.insert(
            "sub/novo.txt".to_string(),
            ArquivoVisto {
                tamanho: 3,
                modificado_ms: 1,
                sha256: Some("abc".to_string()),
            },
        );
        let d = comparar(
            &Foto {
                em: chrono::Utc::now(),
                banco: None,
                arquivos: antes.clone(),
            },
            &Foto {
                em: chrono::Utc::now(),
                banco: None,
                arquivos: depois,
            },
        );
        assert_eq!(d.arquivos.len(), 1);
        assert!(matches!(
            &d.arquivos[0],
            MudancaArquivo::NaoConfirmado { .. }
        ));
        // Com a pasta listada no antes, vira Criado.
        antes.pastas_em_aberto.clear();
        antes.pastas_listadas.insert("sub".to_string());
        let mut depois2 = FotoArquivos {
            pastas_em_aberto: BTreeSet::new(),
            arquivos: BTreeMap::new(),
            pastas_listadas: BTreeSet::from(["".to_string(), "sub".to_string()]),
            completo: true,
        };
        depois2.arquivos.insert(
            "sub/novo.txt".to_string(),
            ArquivoVisto {
                tamanho: 3,
                modificado_ms: 1,
                sha256: Some("abc".to_string()),
            },
        );
        let d2 = comparar(
            &Foto {
                em: chrono::Utc::now(),
                banco: None,
                arquivos: antes,
            },
            &Foto {
                em: chrono::Utc::now(),
                banco: None,
                arquivos: depois2,
            },
        );
        assert!(matches!(&d2.arquivos[0], MudancaArquivo::Criado { .. }));
    }

    #[test]
    fn so_data_mudou_e_nao_confirmado() {
        let mut antes = FotoArquivos {
            pastas_em_aberto: BTreeSet::new(),
            arquivos: BTreeMap::new(),
            pastas_listadas: BTreeSet::from(["".to_string()]),
            completo: true,
        };
        let mut depois = FotoArquivos {
            pastas_em_aberto: BTreeSet::new(),
            arquivos: BTreeMap::new(),
            pastas_listadas: BTreeSet::from(["".to_string()]),
            completo: true,
        };
        antes.arquivos.insert(
            "a.txt".to_string(),
            ArquivoVisto {
                tamanho: 5,
                modificado_ms: 1,
                sha256: None,
            },
        );
        depois.arquivos.insert(
            "a.txt".to_string(),
            ArquivoVisto {
                tamanho: 5,
                modificado_ms: 2,
                sha256: None,
            },
        );
        let d = comparar(
            &Foto {
                em: chrono::Utc::now(),
                banco: None,
                arquivos: antes,
            },
            &Foto {
                em: chrono::Utc::now(),
                banco: None,
                arquivos: depois,
            },
        );
        assert!(matches!(
            &d.arquivos[0],
            MudancaArquivo::NaoConfirmado { .. }
        ));
    }

    #[test]
    fn mesmo_sha_com_data_diferente_nao_e_mudanca() {
        let mut antes = FotoArquivos {
            pastas_em_aberto: BTreeSet::new(),
            arquivos: BTreeMap::new(),
            pastas_listadas: BTreeSet::from(["".to_string()]),
            completo: true,
        };
        let mut depois = FotoArquivos {
            pastas_em_aberto: BTreeSet::new(),
            arquivos: BTreeMap::new(),
            pastas_listadas: BTreeSet::from(["".to_string()]),
            completo: true,
        };
        antes.arquivos.insert(
            "a.txt".to_string(),
            ArquivoVisto {
                tamanho: 5,
                modificado_ms: 1,
                sha256: Some("h".to_string()),
            },
        );
        depois.arquivos.insert(
            "a.txt".to_string(),
            ArquivoVisto {
                tamanho: 5,
                modificado_ms: 9,
                sha256: Some("h".to_string()),
            },
        );
        let d = comparar(
            &Foto {
                em: chrono::Utc::now(),
                banco: None,
                arquivos: antes,
            },
            &Foto {
                em: chrono::Utc::now(),
                banco: None,
                arquivos: depois,
            },
        );
        assert!(d.arquivos.is_empty());
    }
}
