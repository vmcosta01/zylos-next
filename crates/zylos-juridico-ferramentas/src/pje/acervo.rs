//! Os documentos do processo no índice dos autos (F85.2): cada um entra uma vez, com o texto por
//! página. Em `<pasta do processo>/<grau>g/`: `processo.json` (a última capa), `indice.json`, o
//! arquivo de cada documento e o `<id>.paginas.json` dele.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_juridico::cnj::Numero;
use zylos_juridico::cobertura::{data_ordenavel, por_ler, sem_leitura, PecaAutos, IMAGEM_SEM_OCR};
use zylos_juridico::{indice_autos, mni};

use super::cliente::{self, Credencial, Endereco};
use super::estado::{gravar, gravar_json, ler_json, numero20, Estado};

/// Pedidos de documento por chamada: o resto fica para a próxima.
const PEDIDOS_POR_VEZ: usize = 20;

/// Quanto de cada leitura do processo vai para as páginas em imagem; o resto fica para a próxima.
const LEITURA: Duration = Duration::from_secs(480);

const SEM_CONTEUDO: &str = "o tribunal não devolveu o conteúdo";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entrada {
    pub id: String,
    pub descricao: Option<String>,
    pub data: Option<String>,
    pub arquivo: String,
    pub sha256: String,
    pub paginas: usize,
    pub sem_texto: usize,
    /// Só o PDF tem página de verdade.
    pub paginado: bool,
    /// Outros ids do tribunal com o mesmo conteúdo.
    #[serde(default)]
    pub iguais: Vec<String>,
    /// As páginas em imagem já passaram pelo OCR; falso no que foi guardado antes dele (F114.3).
    #[serde(default)]
    pub imagens_lidas: bool,
}

impl Entrada {
    fn tem(&self, id: &str) -> bool {
        self.id == id || self.iguais.iter().any(|i| i == id)
    }

    /// PDF que o leitor não abriu.
    pub fn sem_paginas(&self) -> bool {
        self.paginado && self.paginas == 0
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Indice {
    entradas: Vec<Entrada>,
    /// Ids que voltaram sem conteúdo: ficam para o fim da fila.
    #[serde(default)]
    vazios: Vec<String>,
}

impl Indice {
    fn tem(&self, id: &str) -> bool {
        self.entradas.iter().any(|e| e.tem(id))
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Novidades {
    /// Os que entraram agora: id e descrição.
    pub entraram: Vec<(String, Option<String>)>,
    pub ja_tinha: usize,
    pub pulados: Vec<(String, &'static str)>,
    pub faltam: usize,
    /// PDF guardado que ainda está sem página nenhuma.
    pub sem_paginas: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achado {
    pub documento: String,
    pub descricao: Option<String>,
    pub pagina: usize,
    /// A marca da página que veio do OCR; vazia nas outras.
    pub da_imagem: &'static str,
    pub linha: usize,
    pub texto: String,
    pub paginado: bool,
}

/// O que está guardado de um grau do processo.
pub struct Guardado {
    pub grau: u8,
    pub processo: mni::Processo,
    pub entradas: Vec<Entrada>,
    /// Quando o processo foi lido: a data de modificação de `processo.json`.
    pub lido_em: chrono::DateTime<chrono::Utc>,
}

impl Guardado {
    /// A peça guardada com esse id, ou a que tem o mesmo conteúdo.
    pub fn entrada(&self, id: &str) -> Option<&Entrada> {
        self.entradas.iter().find(|e| e.tem(id))
    }
}

fn pasta_do_grau(estado: &Estado, numero20: &str, grau: u8) -> PathBuf {
    estado.pasta_do_processo(numero20).join(format!("{grau}g"))
}

/// O id vira nome de arquivo.
fn id_valido(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Lê a capa e baixa os documentos que ainda não estão no índice.
pub async fn atualizar(
    estado: &Estado,
    endereco: &Endereco,
    credencial: &Credencial,
    grau: u8,
    numero: &Numero,
) -> Result<(mni::Processo, Novidades)> {
    let n20 = numero20(numero);
    let vez = estado.vez().await?;
    let consultar = |id| cliente::consultar(&vez, estado, endereco, credencial, grau, numero, id);
    let processo = consultar(None).await?;
    let pasta = pasta_do_grau(estado, &n20, grau);
    let capa = pasta.join("processo.json");
    let liberado = estado.liberado(&n20)?;
    if processo.sigiloso() && !liberado {
        // O que foi guardado quando ainda era público passa a valer como sigiloso.
        if let Some(mut antiga) = ler_json::<mni::Processo>(&capa)? {
            antiga.nivel_sigilo = processo.nivel_sigilo;
            gravar_json(&capa, &antiga)?;
        }
        let motivo = if processo.nivel_sigilo.is_some() {
            "este processo corre em segredo de justiça"
        } else {
            "o tribunal não informou se este processo é sigiloso"
        };
        bail!("{motivo}: a pessoa precisa liberar a leitura na aba Tokens e cofre. Nada foi guardado nem mostrado");
    }
    gravar_json(&capa, &processo)?;

    let caminho_do_indice = pasta.join("indice.json");
    let mut indice: Indice = ler_json(&caminho_do_indice)?.unwrap_or_default();
    let prazo = Instant::now() + LEITURA;
    if reler(&pasta, &mut indice, prazo).await? {
        gravar_json(&caminho_do_indice, &indice)?;
    }
    let mut novidades = Novidades::default();
    let mut fila = Vec::new();
    for d in &processo.documentos {
        if indice.tem(&d.id) {
            novidades.ja_tinha += 1;
        } else if mni::pode_ser_intimacao(d) {
            novidades
                .pulados
                .push((d.id.clone(), "pode ser intimação: abra no PJe"));
        } else if d.sigiloso() && !liberado {
            novidades.pulados.push((d.id.clone(), "sigiloso"));
        } else if !id_valido(&d.id) {
            novidades
                .pulados
                .push((d.id.clone(), "identificador inválido"));
        } else {
            fila.push(d);
        }
    }
    // Quem já voltou vazio não pode ocupar a vez dos outros.
    fila.sort_by_key(|d| indice.vazios.contains(&d.id));
    novidades.faltam = fila.len().saturating_sub(PEDIDOS_POR_VEZ);
    for d in fila.into_iter().take(PEDIDOS_POR_VEZ) {
        let baixado = async {
            // A liberação pode ter sido revogada no meio da leitura.
            if (processo.sigiloso() || d.sigiloso()) && !estado.liberado(&n20)? {
                bail!("a liberação deste processo foi revogada durante a leitura");
            }
            let resposta = consultar(Some(&d.id)).await?;
            let conteudo = resposta
                .documentos
                .into_iter()
                .find(|x| x.id == d.id)
                .and_then(|x| x.conteudo);
            guardar(&pasta, &mut indice, d, conteudo, prazo).await
        }
        .await
        .with_context(|| {
            format!(
                "parei no documento {}; {} já entraram e ficaram guardados",
                d.id,
                novidades.entraram.len()
            )
        })?;
        gravar_json(&caminho_do_indice, &indice)?;
        match baixado {
            Guardou::Novo => novidades.entraram.push((d.id.clone(), d.descricao.clone())),
            Guardou::Repetido => novidades.ja_tinha += 1,
            Guardou::Vazio => novidades.pulados.push((d.id.clone(), SEM_CONTEUDO)),
        }
    }
    novidades.sem_paginas = indice.entradas.iter().filter(|e| e.sem_paginas()).count();
    Ok((processo, novidades))
}

enum Guardou {
    Novo,
    Repetido,
    Vazio,
}

/// Grava os arquivos do documento e o põe no índice em memória.
async fn guardar(
    pasta: &Path,
    indice: &mut Indice,
    d: &mni::Documento,
    conteudo: Option<Vec<u8>>,
    prazo: Instant,
) -> Result<Guardou> {
    let Some(conteudo) = conteudo else {
        if !indice.vazios.contains(&d.id) {
            indice.vazios.push(d.id.clone());
        }
        return Ok(Guardou::Vazio);
    };
    indice.vazios.retain(|v| *v != d.id);
    let sha256 = format!("{:x}", Sha256::digest(&conteudo));
    if let Some(igual) = indice.entradas.iter_mut().find(|e| e.sha256 == sha256) {
        igual.iguais.push(d.id.clone());
        return Ok(Guardou::Repetido);
    }
    let tipo = d.mimetype.as_deref().unwrap_or("").to_ascii_lowercase();
    let paginado = conteudo.starts_with(b"%PDF");
    let extensao = match tipo.as_str() {
        _ if paginado => "pdf",
        t if t.starts_with("text/html") => "html",
        t if t.starts_with("text/plain") => "txt",
        _ => "bin",
    };
    let arquivo = format!("{}.{extensao}", d.id);
    let caminho = pasta.join(&arquivo);
    gravar(&caminho, &conteudo)?;
    let paginas = match extensao {
        "pdf" => paginas_do_pdf(caminho, prazo).await?,
        "html" => vec![super::html::texto(&String::from_utf8_lossy(&conteudo))],
        "txt" => vec![String::from_utf8_lossy(&conteudo).into_owned()],
        _ => Vec::new(),
    };
    gravar_json(&pasta.join(format!("{}.paginas.json", d.id)), &paginas)?;
    indice.entradas.push(Entrada {
        id: d.id.clone(),
        descricao: d.descricao.clone(),
        data: d.data.clone(),
        arquivo,
        sha256,
        paginas: paginas.len(),
        sem_texto: sem_texto(&paginas),
        paginado,
        iguais: Vec::new(),
        imagens_lidas: imagens_lidas(&paginas),
    });
    Ok(Guardou::Novo)
}

/// PDF que o leitor não abre fica sem página nenhuma, e o índice mostra isso.
async fn paginas_do_pdf(caminho: PathBuf, prazo: Instant) -> Result<Vec<String>> {
    let ler = move || {
        let tempo = prazo.saturating_duration_since(Instant::now());
        crate::pdf::paginas_lidas(&caminho, tempo)
    };
    Ok(tokio::task::spawn_blocking(ler).await?.unwrap_or_default())
}

/// Tenta de novo, do arquivo guardado, o PDF que ficou sem página (o leitor de antes podia
/// não abri-lo) ou com página em imagem por ler. Diz se algum mudou.
async fn reler(pasta: &Path, indice: &mut Indice, prazo: Instant) -> Result<bool> {
    let mut mudou = false;
    for e in &mut indice.entradas {
        if !e.paginado || (e.imagens_lidas && !e.sem_paginas()) || Instant::now() >= prazo {
            continue;
        }
        let paginas = paginas_do_pdf(pasta.join(&e.arquivo), prazo).await?;
        if paginas.is_empty() {
            continue;
        }
        gravar_json(&pasta.join(format!("{}.paginas.json", e.id)), &paginas)?;
        e.paginas = paginas.len();
        e.sem_texto = sem_texto(&paginas);
        e.imagens_lidas = imagens_lidas(&paginas);
        mudou = true;
    }
    Ok(mudou)
}

fn sem_texto(paginas: &[String]) -> usize {
    paginas.iter().filter(|p| sem_leitura(p)).count()
}

/// Falso quando pedir de novo pode ler mais: faltou tempo, ou faltava o tesseract.
fn imagens_lidas(paginas: &[String]) -> bool {
    let falta = |p: &String| por_ler(p) || p.lines().any(|l| l == IMAGEM_SEM_OCR);
    !paginas.iter().any(falta)
}

pub fn guardado(estado: &Estado, numero20: &str) -> Result<Vec<Guardado>> {
    let mut v = Vec::new();
    for grau in [1, 2] {
        let pasta = pasta_do_grau(estado, numero20, grau);
        if let Some(processo) = ler_json(&pasta.join("processo.json"))? {
            let indice: Indice = ler_json(&pasta.join("indice.json"))?.unwrap_or_default();
            let lido_em = fs::metadata(pasta.join("processo.json"))
                .and_then(|m| m.modified())
                .map(chrono::DateTime::<chrono::Utc>::from)
                .context("não consegui saber quando o processo foi lido")?;
            v.push(Guardado {
                grau,
                processo,
                entradas: indice.entradas,
                lido_em,
            });
        }
    }
    Ok(v)
}

/// Os documentos do grau como peças: os guardados, com o texto, e os que o tribunal lista e não
/// estão aqui, com o motivo.
pub fn pecas(estado: &Estado, numero20: &str, g: &Guardado) -> Result<Vec<PecaAutos>> {
    let pasta = pasta_do_grau(estado, numero20, g.grau);
    let com_grau = |id: &str| format!("{}g-{id}", g.grau);
    let mut v = Vec::new();
    for e in &g.entradas {
        v.push(PecaAutos {
            id: com_grau(&e.id),
            titulo: e.descricao.clone(),
            data: e.data.as_deref().and_then(data_ordenavel),
            pagina_inicio: 1,
            paginado: e.paginado,
            paginas: ler_json(&pasta.join(format!("{}.paginas.json", e.id)))?.unwrap_or_default(),
            falta: None,
            iguais: e.iguais.iter().map(|i| com_grau(i)).collect(),
        });
    }
    for d in &g.processo.documentos {
        let id = com_grau(&d.id);
        if v.iter().any(|p| p.tem_id(&id)) {
            continue;
        }
        let motivo = if mni::pode_ser_intimacao(d) {
            "não baixada: pode ser intimação, abra no PJe"
        } else if d.sigiloso() {
            "não baixada: documento sigiloso"
        } else {
            "ainda não baixada do PJe"
        };
        v.push(PecaAutos {
            id,
            titulo: d.descricao.clone(),
            data: d.data.as_deref().and_then(data_ordenavel),
            falta: Some(motivo.into()),
            ..Default::default()
        });
    }
    Ok(v)
}

/// O texto de cada página da peça, e onde está o arquivo original.
pub fn abrir(
    estado: &Estado,
    numero20: &str,
    grau: u8,
    e: &Entrada,
) -> Result<(Vec<String>, PathBuf)> {
    let pasta = pasta_do_grau(estado, numero20, grau);
    let paginas = ler_json(&pasta.join(format!("{}.paginas.json", e.id)))?.unwrap_or_default();
    Ok((paginas, pasta.join(&e.arquivo)))
}

pub fn achar(estado: &Estado, numero20: &str, g: &Guardado, trecho: &str) -> Result<Vec<Achado>> {
    let pasta = pasta_do_grau(estado, numero20, g.grau);
    let mut achados = Vec::new();
    for e in &g.entradas {
        let paginas: Vec<String> =
            ler_json(&pasta.join(format!("{}.paginas.json", e.id)))?.unwrap_or_default();
        achados.extend(
            indice_autos::achar(&[], &paginas, trecho)
                .into_iter()
                .map(|l| Achado {
                    documento: format!("{}g-{}", g.grau, e.id),
                    descricao: e.descricao.clone(),
                    pagina: l.pagina,
                    linha: l.linha,
                    da_imagem: crate::caso::da_imagem(&paginas, l.pagina),
                    texto: l.texto,
                    paginado: e.paginado,
                }),
        );
    }
    Ok(achados)
}
