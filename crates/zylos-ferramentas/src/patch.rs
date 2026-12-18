//! `arquivos.aplicar_patch` (F46.4): muda vários arquivos de uma vez, tudo ou nada.
//!
//! Formato do `apply_patch` do openworker (MIT, `harness/runtime/src/coding/patch.rs`), o
//! mesmo que modelos de código já sabem escrever:
//!
//! ```text
//! *** Begin Patch
//! *** Add File: novo/c.txt
//! +linha 1
//! *** Delete File: velho.txt
//! *** Update File: src/a.rs
//! *** Move to: src/b.rs
//! @@ fn soma
//!  contexto
//! -linha tirada
//! +linha posta
//! *** End of File
//! *** End Patch
//! ```
//!
//! Duas fases: primeiro tudo em memória (nada toca o disco se um trecho não bater); depois
//! grava em ordem, com `pontos::guardar_antes` antes de cada escrita. Se uma escrita falhar no
//! meio, as anteriores são desfeitas e a área de trabalho volta a ser a de antes.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use thiserror::Error;

use crate::armazem::Armazem;
use crate::arquivos::{raiz, resolver};
use crate::pontos::guardar_antes;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Um trecho de mudança dentro de um `Update File`.
///
/// `antes` = linhas de contexto e `-`, em ordem; `depois` = linhas de contexto e `+`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trecho {
    pub dica: Option<String>,
    pub antes: Vec<String>,
    pub depois: Vec<String>,
    pub fim_do_arquivo: bool,
}

/// Uma operação pedida pelo patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operacao {
    Criar {
        caminho: String,
        conteudo: String,
    },
    Apagar {
        caminho: String,
    },
    Mudar {
        caminho: String,
        mover_para: Option<String>,
        trechos: Vec<Trecho>,
    },
}

impl Operacao {
    pub fn caminho(&self) -> &str {
        match self {
            Operacao::Criar { caminho, .. }
            | Operacao::Apagar { caminho }
            | Operacao::Mudar { caminho, .. } => caminho,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErroPatch {
    #[error("linha {linha}: {motivo}")]
    Formato { linha: usize, motivo: String },
    #[error("{caminho}: o trecho {numero} não bate com o arquivo{dica}")]
    TrechoNaoAchado {
        caminho: String,
        numero: usize,
        dica: String,
    },
}

fn formato(linha: usize, motivo: impl Into<String>) -> ErroPatch {
    ErroPatch::Formato {
        linha,
        motivo: motivo.into(),
    }
}

/// A operação que está sendo lida.
enum Aberta {
    Criar {
        caminho: String,
        linhas: Vec<String>,
    },
    Mudar {
        caminho: String,
        mover_para: Option<String>,
        trechos: Vec<Trecho>,
        linha: usize,
    },
}

fn trecho_vazio(dica: Option<String>) -> Trecho {
    Trecho {
        dica,
        antes: Vec::new(),
        depois: Vec::new(),
        fim_do_arquivo: false,
    }
}

/// Lê o texto do patch e devolve as operações, sem tocar em arquivo nenhum.
pub fn analisar(texto: &str) -> Result<Vec<Operacao>, ErroPatch> {
    // `lines()` já tira o `\r` de `\r\n`.
    let linhas: Vec<&str> = texto.lines().collect();
    let primeira = linhas
        .iter()
        .position(|l| !l.trim().is_empty())
        .ok_or_else(|| formato(1, "patch vazio"))?;
    if linhas[primeira].trim() != "*** Begin Patch" {
        return Err(formato(
            primeira + 1,
            "o patch deve começar com *** Begin Patch",
        ));
    }
    let ultima = linhas
        .iter()
        .rposition(|l| !l.trim().is_empty())
        .unwrap_or(primeira);
    if ultima == primeira || linhas[ultima].trim() != "*** End Patch" {
        return Err(formato(
            ultima + 1,
            "o patch deve terminar com *** End Patch",
        ));
    }

    let mut ops: Vec<Operacao> = Vec::new();
    let mut vistos: BTreeSet<String> = BTreeSet::new();
    let mut aberta: Option<Aberta> = None;
    let mut registrar = |caminho: &str, linha: usize| -> Result<(), ErroPatch> {
        if vistos.insert(caminho.to_string()) {
            Ok(())
        } else {
            Err(formato(linha, format!("caminho repetido: {caminho}")))
        }
    };

    for (idx, &bruta) in linhas.iter().enumerate().take(ultima).skip(primeira + 1) {
        let numero = idx + 1;
        let marca = bruta.trim();

        if marca == "*** End of File" {
            match &mut aberta {
                Some(Aberta::Mudar { trechos, .. }) if !trechos.is_empty() => {
                    if let Some(t) = trechos.last_mut() {
                        t.fim_do_arquivo = true;
                    }
                }
                _ => return Err(formato(numero, "*** End of File fora de um trecho")),
            }
            continue;
        }
        if let Some(resto) = marca.strip_prefix("*** Move to:") {
            match &mut aberta {
                Some(Aberta::Mudar {
                    mover_para: m @ None,
                    trechos,
                    ..
                }) if trechos.is_empty() => {
                    let destino = validar_caminho(resto, numero)?;
                    registrar(&destino, numero)?;
                    *m = Some(destino);
                }
                _ => {
                    return Err(formato(
                        numero,
                        "*** Move to deve vir logo depois de um *** Update File",
                    ))
                }
            }
            continue;
        }
        let cabecalho = [
            ("*** Add File:", 0),
            ("*** Delete File:", 1),
            ("*** Update File:", 2),
        ]
        .into_iter()
        .find_map(|(p, tipo)| marca.strip_prefix(p).map(|r| (r, tipo)));
        if let Some((resto, tipo)) = cabecalho {
            fechar(&mut ops, aberta.take())?;
            let caminho = validar_caminho(resto, numero)?;
            registrar(&caminho, numero)?;
            match tipo {
                0 => {
                    aberta = Some(Aberta::Criar {
                        caminho,
                        linhas: Vec::new(),
                    })
                }
                1 => ops.push(Operacao::Apagar { caminho }),
                _ => {
                    aberta = Some(Aberta::Mudar {
                        caminho,
                        mover_para: None,
                        trechos: Vec::new(),
                        linha: numero,
                    })
                }
            }
            continue;
        }
        if marca.starts_with("*** ") {
            return Err(formato(numero, format!("marcação desconhecida: {marca}")));
        }

        match &mut aberta {
            Some(Aberta::Criar { linhas, .. }) => match bruta.strip_prefix('+') {
                Some(resto) => linhas.push(resto.to_string()),
                None => {
                    return Err(formato(
                        numero,
                        "linha de *** Add File deve começar com '+'",
                    ))
                }
            },
            Some(Aberta::Mudar { trechos, .. }) => {
                if let Some(resto) = bruta.strip_prefix("@@") {
                    let dica = resto.trim();
                    trechos.push(trecho_vazio((!dica.is_empty()).then(|| dica.to_string())));
                    continue;
                }
                if trechos.is_empty() {
                    // O primeiro trecho pode vir sem `@@`.
                    trechos.push(trecho_vazio(None));
                }
                let Some(t) = trechos.last_mut() else {
                    continue;
                };
                if t.fim_do_arquivo {
                    return Err(formato(numero, "linha depois de *** End of File"));
                }
                let mut letras = bruta.chars();
                match letras.next() {
                    // Linha vazia dentro do trecho: contexto vazio.
                    None => {
                        t.antes.push(String::new());
                        t.depois.push(String::new());
                    }
                    Some(' ') => {
                        t.antes.push(letras.as_str().to_string());
                        t.depois.push(letras.as_str().to_string());
                    }
                    Some('-') => t.antes.push(letras.as_str().to_string()),
                    Some('+') => t.depois.push(letras.as_str().to_string()),
                    Some(_) => {
                        return Err(formato(
                            numero,
                            "linha de trecho deve começar com ' ', '-' ou '+'",
                        ))
                    }
                }
            }
            None if marca.is_empty() => {}
            None => return Err(formato(numero, "linha fora de uma operação")),
        }
    }
    fechar(&mut ops, aberta.take())?;
    Ok(ops)
}

/// Fecha a operação aberta e põe na lista.
fn fechar(ops: &mut Vec<Operacao>, aberta: Option<Aberta>) -> Result<(), ErroPatch> {
    match aberta {
        None => {}
        Some(Aberta::Criar { caminho, linhas }) => {
            let mut conteudo = linhas.join("\n");
            conteudo.push('\n');
            ops.push(Operacao::Criar { caminho, conteudo });
        }
        Some(Aberta::Mudar {
            caminho,
            mover_para,
            trechos,
            linha,
        }) => {
            if trechos.is_empty() && mover_para.is_none() {
                return Err(formato(linha, "*** Update File sem trechos e sem Move to"));
            }
            ops.push(Operacao::Mudar {
                caminho,
                mover_para,
                trechos,
            });
        }
    }
    Ok(())
}

/// Recusa cedo caminho vazio, absoluto ou com `..` (o `resolver` confere o resto).
fn validar_caminho(caminho: &str, linha: usize) -> Result<String, ErroPatch> {
    let caminho = caminho.trim();
    if caminho.is_empty() {
        return Err(formato(linha, "caminho vazio"));
    }
    let b = caminho.as_bytes();
    if b[0] == b'/' || b[0] == b'\\' || (b.len() >= 2 && b[1] == b':') {
        return Err(formato(
            linha,
            format!("caminho absoluto não é aceito: {caminho}"),
        ));
    }
    if caminho.split(['/', '\\']).any(|p| p == "..") {
        return Err(formato(linha, format!("caminho com '..': {caminho}")));
    }
    Ok(caminho.to_string())
}

/// Onde a sequência `antes` aparece em `linhas[de..ate]` (`ate` = último início possível).
fn procurar(linhas: &[String], antes: &[String], de: usize, ate: usize) -> Option<usize> {
    let comparadores: [fn(&str, &str) -> bool; 3] = [
        |a, b| a == b,
        |a, b| a.trim_end() == b.trim_end(),
        |a, b| a.trim() == b.trim(),
    ];
    comparadores.iter().find_map(|igual| {
        (de..=ate).find(|&j| {
            antes
                .iter()
                .enumerate()
                .all(|(k, b)| igual(&linhas[j + k], b))
        })
    })
}

/// Aplica os trechos em ordem sobre o texto original e devolve o novo texto.
pub fn aplicar_trechos(
    caminho: &str,
    original: &str,
    trechos: &[Trecho],
) -> Result<String, ErroPatch> {
    let termina_com_nl = original.ends_with('\n');
    let corpo = original.strip_suffix('\n').unwrap_or(original);
    let mut linhas: Vec<String> = if original.is_empty() {
        Vec::new()
    } else {
        corpo.split('\n').map(str::to_string).collect()
    };
    let mut pos = 0usize;
    for (i, t) in trechos.iter().enumerate() {
        let nao_achou = || ErroPatch::TrechoNaoAchado {
            caminho: caminho.to_string(),
            numero: i + 1,
            dica: t
                .dica
                .as_ref()
                .map(|d| format!(" (perto de \"{d}\")"))
                .unwrap_or_default(),
        };
        let mut inicio = pos.min(linhas.len());
        let mut linha_dica = None;
        if let Some(d) = &t.dica {
            if let Some(j) = (inicio..linhas.len()).find(|&j| linhas[j].contains(d.as_str())) {
                inicio = j;
                linha_dica = Some(j);
            }
        }
        let n = t.antes.len();
        let onde = if n == 0 {
            // Só `+`: entra logo depois da dica ou no fim do arquivo.
            match linha_dica {
                Some(j) if !t.fim_do_arquivo => j + 1,
                _ => linhas.len(),
            }
        } else {
            if n > linhas.len() {
                return Err(nao_achou());
            }
            let ultimo = linhas.len() - n;
            let de = if t.fim_do_arquivo { ultimo } else { inicio };
            if de > ultimo {
                return Err(nao_achou());
            }
            // A dica só adianta a busca: se o trecho não está depois dela, procura desde o fim
            // do trecho anterior.
            procurar(&linhas, &t.antes, de, ultimo)
                .or_else(|| {
                    (!t.fim_do_arquivo && pos < de)
                        .then(|| procurar(&linhas, &t.antes, pos, ultimo))
                        .flatten()
                })
                .ok_or_else(nao_achou)?
        };
        linhas.splice(onde..onde + n, t.depois.iter().cloned());
        pos = onde + t.depois.len();
    }
    let mut texto = linhas.join("\n");
    if termina_com_nl || (original.is_empty() && !texto.is_empty()) {
        texto.push('\n');
    }
    Ok(texto)
}

/// Os caminhos que um patch toca (Add, Delete, Update e Move), mesmo que o patch esteja
/// malformado: é o que a checagem de pastas protegidas confere antes de aprovar.
pub fn caminhos_do_patch(texto: &str) -> Vec<String> {
    const MARCAS: [&str; 4] = [
        "*** Add File:",
        "*** Delete File:",
        "*** Update File:",
        "*** Move to:",
    ];
    let achados: BTreeSet<String> = texto
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            MARCAS.iter().find_map(|m| l.strip_prefix(m))
        })
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(str::to_string)
        .collect();
    achados.into_iter().collect()
}

/// Onde o patch grava: disco (com foto antes) ou armazém.
trait Area {
    /// `None` = não existe. Arquivo que não é UTF-8 é erro.
    fn ler(&self, rel: &str) -> Result<Option<String>, String>;
    fn gravar(&self, rel: &str, texto: &str) -> Result<(), String>;
    fn apagar(&self, rel: &str) -> Result<(), String>;
}

struct Disco {
    raiz: PathBuf,
    id_execucao: String,
}

impl Disco {
    fn caminho(&self, rel: &str) -> Result<PathBuf, String> {
        let p = resolver(&self.raiz, rel).map_err(|e| e.to_string())?;
        if p.is_dir() {
            return Err(format!("{rel} é uma pasta"));
        }
        Ok(p)
    }
}

impl Area for Disco {
    fn ler(&self, rel: &str) -> Result<Option<String>, String> {
        let p = self.caminho(rel)?;
        if !p.exists() {
            return Ok(None);
        }
        let bytes = std::fs::read(&p).map_err(|e| format!("não deu para ler {rel}: {e}"))?;
        String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| format!("{rel} não é texto (UTF-8)"))
    }

    fn gravar(&self, rel: &str, texto: &str) -> Result<(), String> {
        let p = self.caminho(rel)?;
        guardar_antes(&self.id_execucao, &self.raiz, &p);
        if let Some(pai) = p.parent() {
            std::fs::create_dir_all(pai)
                .map_err(|e| format!("não deu para criar a pasta de {rel}: {e}"))?;
        }
        std::fs::write(&p, texto).map_err(|e| format!("não deu para gravar {rel}: {e}"))
    }

    fn apagar(&self, rel: &str) -> Result<(), String> {
        let p = self.caminho(rel)?;
        if !p.exists() {
            return Ok(());
        }
        guardar_antes(&self.id_execucao, &self.raiz, &p);
        std::fs::remove_file(&p).map_err(|e| format!("não deu para apagar {rel}: {e}"))
    }
}

struct NoArmazem(Arc<dyn Armazem>);

impl Area for NoArmazem {
    fn ler(&self, rel: &str) -> Result<Option<String>, String> {
        if self.0.metadados(rel).map_err(|e| e.to_string())?.is_none() {
            return Ok(None);
        }
        let bytes = self
            .0
            .ler(rel)
            .map_err(|e| format!("não deu para ler {rel}: {e}"))?;
        String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| format!("{rel} não é texto (UTF-8)"))
    }

    fn gravar(&self, rel: &str, texto: &str) -> Result<(), String> {
        self.0
            .escrever(rel, texto.as_bytes())
            .map_err(|e| format!("não deu para gravar {rel}: {e}"))
    }

    fn apagar(&self, rel: &str) -> Result<(), String> {
        self.0
            .apagar(rel)
            .map(|_| ())
            .map_err(|e| format!("não deu para apagar {rel}: {e}"))
    }
}

/// O que o patch fez.
#[derive(Debug, Default, serde::Serialize)]
pub struct Resumo {
    pub criados: Vec<String>,
    pub mudados: Vec<String>,
    pub apagados: Vec<String>,
    pub movidos: Vec<(String, String)>,
}

/// Uma escrita da fase 2: `None` apaga.
type Escrita = (String, Option<String>);
/// O conteúdo de antes de cada arquivo tocado (`None` = não existia).
type Originais = HashMap<String, Option<String>>;

/// Fase 1: só memória. Devolve as escritas em ordem, o original de cada arquivo tocado e
/// o resumo.
fn planejar(
    area: &dyn Area,
    ops: &[Operacao],
) -> Result<(Vec<Escrita>, Originais, Resumo), String> {
    let mut originais = Originais::new();
    let mut escritas: Vec<Escrita> = Vec::new();
    let mut resumo = Resumo::default();
    let mut ler = |rel: &str| -> Result<Option<String>, String> {
        let atual = area.ler(rel)?;
        originais.insert(rel.to_string(), atual.clone());
        Ok(atual)
    };
    for op in ops {
        match op {
            Operacao::Criar { caminho, conteudo } => {
                if ler(caminho)?.is_some() {
                    return Err(format!("{caminho} já existe"));
                }
                escritas.push((caminho.clone(), Some(conteudo.clone())));
                resumo.criados.push(caminho.clone());
            }
            Operacao::Apagar { caminho } => {
                if ler(caminho)?.is_none() {
                    return Err(format!("{caminho} não existe"));
                }
                escritas.push((caminho.clone(), None));
                resumo.apagados.push(caminho.clone());
            }
            Operacao::Mudar {
                caminho,
                mover_para,
                trechos,
            } => {
                let original = ler(caminho)?.ok_or_else(|| format!("{caminho} não existe"))?;
                let novo =
                    aplicar_trechos(caminho, &original, trechos).map_err(|e| e.to_string())?;
                match mover_para {
                    Some(destino) => {
                        if ler(destino)?.is_some() {
                            return Err(format!("{destino} já existe"));
                        }
                        escritas.push((destino.clone(), Some(novo)));
                        escritas.push((caminho.clone(), None));
                        resumo.movidos.push((caminho.clone(), destino.clone()));
                    }
                    None => {
                        escritas.push((caminho.clone(), Some(novo)));
                        resumo.mudados.push(caminho.clone());
                    }
                }
            }
        }
    }
    Ok((escritas, originais, resumo))
}

/// Aplica tudo ou nada. `falhar_na_escrita` força a escrita de índice `n` a falhar (testes).
fn aplicar_em(
    area: &dyn Area,
    ops: &[Operacao],
    falhar_na_escrita: Option<usize>,
) -> Result<Resumo, String> {
    let (escritas, originais, resumo) =
        planejar(area, ops).map_err(|m| format!("nada foi alterado: {m}"))?;
    for (i, (rel, conteudo)) in escritas.iter().enumerate() {
        let r = if falhar_na_escrita == Some(i) {
            Err("falha simulada".to_string())
        } else {
            match conteudo {
                Some(t) => area.gravar(rel, t),
                None => area.apagar(rel),
            }
        };
        let Err(erro) = r else { continue };
        // Desfaz da última para a primeira, inclusive a que falhou (pode ter gravado em parte).
        let mut nao_voltaram: Vec<&str> = Vec::new();
        for (r, _) in escritas[..=i].iter().rev() {
            let volta = match originais.get(r).cloned().flatten() {
                Some(t) => area.gravar(r, &t),
                None => area.apagar(r),
            };
            if volta.is_err() {
                nao_voltaram.push(r);
            }
        }
        return Err(if nao_voltaram.is_empty() {
            format!("não deu para gravar {rel}: {erro}; tudo foi desfeito")
        } else {
            format!(
                "não deu para gravar {rel}: {erro}; desfeito, menos: {}",
                nao_voltaram.join(", ")
            )
        });
    }
    Ok(resumo)
}

/// Analisa e aplica um patch direto no disco.
pub fn aplicar(raiz: &Path, id_execucao: &str, texto: &str) -> Result<Resumo, String> {
    let ops = analisar(texto).map_err(|e| e.to_string())?;
    // `resolver` quer a raiz canônica (no Windows a pasta temporária vem com nome curto).
    let raiz = raiz
        .canonicalize()
        .map_err(|e| format!("pasta de trabalho inacessível: {e}"))?;
    let area = Disco {
        raiz,
        id_execucao: id_execucao.to_string(),
    };
    aplicar_em(&area, &ops, None)
}

/// A ferramenta `arquivos.aplicar_patch`.
pub struct AplicarPatch {
    perfil: Perfil,
}

impl Default for AplicarPatch {
    fn default() -> Self {
        AplicarPatch {
            perfil: Perfil::novo(
                "arquivos.aplicar_patch",
    "Muda vários arquivos de uma vez no formato `*** Begin Patch` ... `*** End Patch` \
     (`*** Add File:`, `*** Delete File:`, `*** Update File:` com trechos `@@` e linhas \
     ' '/'-'/'+', `*** Move to:`). Tudo ou nada: se um trecho não bater ou uma escrita falhar, \
     nenhum arquivo muda.",
                json!({
        "type": "object",
        "properties": {
            "patch": {
                "type": "string",
                "minLength": 1,
                "maxLength": 2_000_000,
                "description": "O patch inteiro, de `*** Begin Patch` até `*** End Patch`."
            }
        },
        "required": ["patch"],
        "additionalProperties": false
    }),
                Efeito::EscritaLocal,
            )
            .que_grava(&["patch"]),
        }
    }
}

#[async_trait]
impl Ferramenta for AplicarPatch {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let patch = a["patch"]
            .as_str()
            .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta 'patch'".into()))?;
        let ops =
            analisar(patch).map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        let resumo = match &ctx.armazem {
            Some(arm) => aplicar_em(&NoArmazem(arm.clone()), &ops, None),
            None => {
                let area = Disco {
                    raiz: raiz(ctx)?,
                    id_execucao: ctx.id_execucao.clone(),
                };
                aplicar_em(&area, &ops, None)
            }
        }
        .map_err(ErroFerramenta::falhou)?;
        let texto = format!(
            "Patch aplicado: {} criado(s), {} mudado(s), {} apagado(s), {} movido(s).",
            resumo.criados.len(),
            resumo.mudados.len(),
            resumo.apagados.len(),
            resumo.movidos.len()
        );
        let dados = serde_json::to_value(&resumo).unwrap_or(Value::Null);
        Ok(Saida::texto(texto).com_dados(dados))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const EXEMPLO: &str = "*** Begin Patch\n*** Add File: novo/c.txt\n+linha 1\n+linha 2\n*** Delete File: velho.txt\n*** Update File: src/a.rs\n*** Move to: src/b.rs\n@@ fn soma\n contexto\n-linha tirada\n+linha posta\n contexto\n@@\n-outra\n+troca\n*** End of File\n*** End Patch\n";

    fn t(dica: Option<&str>, antes: &[&str], depois: &[&str], fim: bool) -> Trecho {
        Trecho {
            dica: dica.map(str::to_string),
            antes: antes.iter().map(|s| s.to_string()).collect(),
            depois: depois.iter().map(|s| s.to_string()).collect(),
            fim_do_arquivo: fim,
        }
    }

    fn linha_do_erro(texto: &str) -> usize {
        match analisar(texto) {
            Err(ErroPatch::Formato { linha, .. }) => linha,
            outro => panic!("esperava erro de formato: {outro:?}"),
        }
    }

    #[test]
    fn analisa_o_exemplo() {
        let ops = analisar(EXEMPLO).unwrap();
        assert_eq!(ops.len(), 3);
        assert_eq!(
            ops[0],
            Operacao::Criar {
                caminho: "novo/c.txt".into(),
                conteudo: "linha 1\nlinha 2\n".into()
            }
        );
        assert_eq!(ops[1].caminho(), "velho.txt");
        let Operacao::Mudar {
            mover_para,
            trechos,
            ..
        } = &ops[2]
        else {
            panic!("esperava Mudar");
        };
        assert_eq!(mover_para.as_deref(), Some("src/b.rs"));
        assert_eq!(trechos.len(), 2);
        assert_eq!(trechos[0].dica.as_deref(), Some("fn soma"));
        assert_eq!(trechos[0].antes, ["contexto", "linha tirada", "contexto"]);
        assert_eq!(trechos[0].depois, ["contexto", "linha posta", "contexto"]);
        assert!(!trechos[0].fim_do_arquivo && trechos[1].fim_do_arquivo);
        // `\r\n` dá o mesmo resultado.
        assert_eq!(analisar(&EXEMPLO.replace('\n', "\r\n")).unwrap(), ops);
    }

    #[test]
    fn erros_de_formato_com_linha() {
        assert_eq!(linha_do_erro("oi\n*** End Patch\n"), 1);
        assert_eq!(linha_do_erro("*** Begin Patch\n*** Delete File: a\n"), 2);
        assert_eq!(
            linha_do_erro("*** Begin Patch\n*** Delete File: ../a\n*** End Patch"),
            2
        );
        assert_eq!(
            linha_do_erro("*** Begin Patch\n*** Delete File: /etc/a\n*** End Patch"),
            2
        );
        assert_eq!(
            linha_do_erro("*** Begin Patch\n*** Delete File: C:\\a\n*** End Patch"),
            2
        );
        assert_eq!(
            linha_do_erro("*** Begin Patch\n*** Update File: a\n*** Delete File: b\n*** End Patch"),
            2
        );
        assert_eq!(
            linha_do_erro("*** Begin Patch\n*** Delete File: a\n*** Delete File: a\n*** End Patch"),
            3
        );
        assert_eq!(
            linha_do_erro("*** Begin Patch\n*** Add File: a\nsem mais\n*** End Patch"),
            3
        );
    }

    #[test]
    fn primeiro_trecho_sem_arroba_e_linha_vazia() {
        let ops =
            analisar("*** Begin Patch\n*** Update File: a\n x\n\n-y\n+z\n*** End Patch").unwrap();
        let Operacao::Mudar { trechos, .. } = &ops[0] else {
            panic!()
        };
        assert_eq!(trechos[0].antes, ["x", "", "y"]);
        assert_eq!(trechos[0].depois, ["x", "", "z"]);
    }

    #[test]
    fn aplica_com_folga_de_espacos() {
        let r = aplicar_trechos("x", "a\nb   \nc\n", &[t(None, &["b"], &["B"], false)]).unwrap();
        assert_eq!(r, "a\nB\nc\n");
        let r = aplicar_trechos("x", "a\n  b\n", &[t(None, &["b"], &["B"], false)]).unwrap();
        assert_eq!(r, "a\nB\n");
    }

    #[test]
    fn trecho_que_falta_diz_o_numero() {
        let e = aplicar_trechos(
            "x",
            "a\nb\n",
            &[
                t(None, &["a"], &["A"], false),
                t(Some("q"), &["zzz"], &["Z"], false),
            ],
        )
        .unwrap_err();
        assert_eq!(
            e,
            ErroPatch::TrechoNaoAchado {
                caminho: "x".into(),
                numero: 2,
                dica: " (perto de \"q\")".into()
            }
        );
    }

    #[test]
    fn trechos_em_sequencia_e_sem_nl_final() {
        let r = aplicar_trechos(
            "x",
            "a\nb\nc\nd",
            &[
                t(None, &["a"], &["A"], false),
                t(None, &["c"], &["C1", "C2"], false),
            ],
        )
        .unwrap();
        assert_eq!(r, "A\nb\nC1\nC2\nd");
    }

    #[test]
    fn fim_do_arquivo_dica_e_so_mais() {
        let original = "x\ny\nx\n";
        let r = aplicar_trechos("f", original, &[t(None, &["x"], &["X"], true)]).unwrap();
        assert_eq!(r, "x\ny\nX\n");
        let r = aplicar_trechos("f", original, &[t(Some("y"), &["x"], &["X"], false)]).unwrap();
        assert_eq!(r, "x\ny\nX\n");
        let r = aplicar_trechos("f", original, &[t(None, &[], &["fim"], false)]).unwrap();
        assert_eq!(r, "x\ny\nx\nfim\n");
        let r = aplicar_trechos("f", original, &[t(Some("y"), &[], &["meio"], false)]).unwrap();
        assert_eq!(r, "x\ny\nmeio\nx\n");
        // Dica que fica depois do trecho não impede de achar.
        let r = aplicar_trechos("f", "a\nb\n", &[t(Some("b"), &["a"], &["A"], false)]).unwrap();
        assert_eq!(r, "A\nb\n");
        assert!(aplicar_trechos("f", "a\n", &[t(None, &["a", "b"], &[], false)]).is_err());
    }

    #[test]
    fn caminhos_mesmo_de_patch_quebrado() {
        let texto = "*** Begin Patch\n*** Add File: a.txt\n*** Update File: b.txt\n*** Move to: c.txt\n  *** Delete File: d.txt\n";
        assert_eq!(
            caminhos_do_patch(texto),
            ["a.txt", "b.txt", "c.txt", "d.txt"]
        );
        // A checagem de pastas protegidas vê os caminhos de dentro do patch.
        let perfil = AplicarPatch::default().perfil().clone();
        assert_eq!(
            perfil.capacidades.caminhos(&json!({ "patch": texto })),
            ["a.txt", "b.txt", "c.txt", "d.txt"]
        );
    }

    fn base(n: usize) -> String {
        format!("linha a {n}\nlinha b {n}\nlinha c {n}\n")
    }

    fn pasta_com_dez() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for n in 0..10 {
            std::fs::write(d.path().join(format!("f{n}.txt")), base(n)).unwrap();
        }
        d
    }

    fn disco(d: &Path) -> Disco {
        Disco {
            raiz: d.canonicalize().unwrap(),
            id_execucao: "t".into(),
        }
    }

    /// Nome e conteúdo de tudo o que há na pasta (arquivos e pastas).
    fn retrato(d: &Path) -> Vec<(String, Option<String>)> {
        let mut v: Vec<_> = walk(d, d);
        v.sort();
        v
    }

    fn walk(raiz: &Path, d: &Path) -> Vec<(String, Option<String>)> {
        let mut v = Vec::new();
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            let rel = p.strip_prefix(raiz).unwrap().display().to_string();
            if p.is_dir() {
                v.push((rel, None));
                v.extend(walk(raiz, &p));
            } else {
                v.push((rel, Some(std::fs::read_to_string(&p).unwrap())));
            }
        }
        v
    }

    #[test]
    fn dez_trechos_falha_no_quinto_volta_tudo() {
        let d = pasta_com_dez();
        let antes = retrato(d.path());
        let mut patch = String::from("*** Begin Patch\n");
        for n in 0..10 {
            patch.push_str(&format!(
                "*** Update File: f{n}.txt\n@@\n-linha b {n}\n+linha b trocada {n}\n"
            ));
        }
        patch.push_str("*** End Patch\n");
        let ops = analisar(&patch).unwrap();
        let e = aplicar_em(&disco(d.path()), &ops, Some(4)).unwrap_err();
        assert!(e.contains("tudo foi desfeito"), "{e}");
        assert_eq!(retrato(d.path()), antes);
    }

    #[test]
    fn falha_no_fim_desfaz_criado_e_movido() {
        let d = pasta_com_dez();
        let antes = retrato(d.path());
        let patch = "*** Begin Patch\n*** Update File: f0.txt\n-linha b 0\n+B\n*** Add File: novo/n.txt\n+oi\n*** Update File: f2.txt\n*** Move to: f2b.txt\n-linha b 2\n+B\n*** Update File: f3.txt\n-linha b 3\n+B\n*** End Patch\n";
        let ops = analisar(patch).unwrap();
        // Escritas: f0, novo/n.txt, f2b, apaga f2, f3 (índice 4).
        aplicar_em(&disco(d.path()), &ops, Some(4)).unwrap_err();
        let depois = retrato(d.path());
        // A pasta `novo` criada para o arquivo pode ficar, vazia; os arquivos voltam todos.
        let so_arquivos = |v: Vec<(String, Option<String>)>| {
            v.into_iter().filter(|x| x.1.is_some()).collect::<Vec<_>>()
        };
        assert_eq!(so_arquivos(depois), so_arquivos(antes));
    }

    #[test]
    fn patch_bom_cria_muda_apaga_move() {
        let d = pasta_com_dez();
        let patch = "*** Begin Patch\n*** Add File: novo.txt\n+oi\n*** Update File: f0.txt\n@@\n-linha b 0\n+linha b trocada\n*** Delete File: f9.txt\n*** Update File: f1.txt\n*** Move to: f1_novo.txt\n@@\n-linha b 1\n+linha b movida\n*** End Patch\n";
        let r = aplicar(d.path(), "t", patch).unwrap();
        assert_eq!(r.criados, ["novo.txt"]);
        assert_eq!(r.mudados, ["f0.txt"]);
        assert_eq!(r.apagados, ["f9.txt"]);
        assert_eq!(
            r.movidos,
            [("f1.txt".to_string(), "f1_novo.txt".to_string())]
        );
        let ler = |r: &str| std::fs::read_to_string(d.path().join(r)).unwrap();
        assert_eq!(ler("f0.txt"), "linha a 0\nlinha b trocada\nlinha c 0\n");
        assert_eq!(ler("novo.txt"), "oi\n");
        assert_eq!(ler("f1_novo.txt"), "linha a 1\nlinha b movida\nlinha c 1\n");
        assert!(!d.path().join("f9.txt").exists() && !d.path().join("f1.txt").exists());
    }

    #[test]
    fn nada_muda_quando_a_fase_um_falha() {
        let d = pasta_com_dez();
        let antes = retrato(d.path());
        for patch in [
            // Trecho do 3º arquivo não bate.
            "*** Begin Patch\n*** Update File: f0.txt\n-linha b 0\n+x\n*** Update File: f1.txt\n-linha b 1\n+x\n*** Update File: f2.txt\n-nada disso\n+x\n*** End Patch",
            // Criar o que já existe, apagar o que não existe, mover para cima de outro.
            "*** Begin Patch\n*** Add File: f0.txt\n+x\n*** End Patch",
            "*** Begin Patch\n*** Delete File: nao.txt\n*** End Patch",
            "*** Begin Patch\n*** Update File: f0.txt\n*** Move to: f1.txt\n*** End Patch",
        ] {
            let ops = analisar(patch).unwrap();
            let e = aplicar_em(&disco(d.path()), &ops, None).unwrap_err();
            assert!(e.starts_with("nada foi alterado"), "{e}");
        }
        assert_eq!(retrato(d.path()), antes);
    }

    #[tokio::test]
    async fn ferramenta_aplica_e_recusa_caminho_de_fora() {
        let d = tempfile::tempdir().unwrap();
        let ctx = Contexto {
            id_execucao: "t".into(),
            pasta_trabalho: Some(d.path().to_path_buf()),
            ..Default::default()
        };
        let f = AplicarPatch::default();
        let s = f
            .executar(
                json!({"patch": "*** Begin Patch\n*** Add File: a.txt\n+ola\n*** End Patch\n"}),
                &ctx,
            )
            .await
            .unwrap();
        assert_eq!(s.dados.unwrap()["criados"][0], "a.txt");
        assert_eq!(
            std::fs::read_to_string(d.path().join("a.txt")).unwrap(),
            "ola\n"
        );
        let fora =
            json!({"patch": "*** Begin Patch\n*** Add File: ../fora.txt\n+x\n*** End Patch"});
        assert!(f.executar(fora, &ctx).await.is_err());
        assert!(!d.path().parent().unwrap().join("fora.txt").exists());
    }
}
