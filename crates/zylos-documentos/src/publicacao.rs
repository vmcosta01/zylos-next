//! Publicação de documentos e skills (F39.107 e F39.108): só entra no ar o que passou na
//! conferência, e publicar o mesmo conteúdo duas vezes não cria versão nova.
//!
//! O destino guarda `versoes/<N>/` (cópias assinadas, as [`VERSOES_GUARDADAS`] últimas) e
//! `atual.json`, que diz qual versão vale. Item reprovado que já estava no ar continua lá com o
//! conteúdo antigo até ser corrigido.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::links::{decodificar, destinos, externo};

const VERSOES_GUARDADAS: u64 = 5;

/// Item no ar: caminho relativo à origem, com `/`, e o resumo do conteúdo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemPublicado {
    pub item: String,
    pub digest: String,
    /// A versão em que este conteúdo entrou no ar.
    pub da_versao: u64,
}

/// Item que não passou na conferência e espera correção.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemAguardando {
    pub item: String,
    pub motivos: Vec<String>,
    pub desde: DateTime<Utc>,
    /// Uma versão anterior dele continua publicada.
    pub segue_no_ar: bool,
}

/// O que está em `atual.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Estado {
    pub versao: u64,
    pub publicados: Vec<ItemPublicado>,
    pub aguardando: Vec<ItemAguardando>,
}

#[derive(Debug)]
pub enum Resultado {
    /// O conteúdo no ar já era este (a lista de quem aguarda pode ter mudado).
    NadaAPublicar(Estado),
    Publicada(Estado),
}

/// Um documento `.md` ou uma skill (pasta com `SKILL.md`), com os arquivos que o formam.
struct Item {
    /// Caminho relativo de cada arquivo ao item (vazio no documento) e o conteúdo.
    arquivos: BTreeMap<String, Vec<u8>>,
    motivos: Vec<String>,
}

impl Item {
    fn skill(&self) -> bool {
        self.arquivos.contains_key("SKILL.md")
    }

    /// O markdown que tem os links: o `SKILL.md` ou o próprio documento.
    fn texto(&self) -> Option<&str> {
        let principal = if self.skill() { "SKILL.md" } else { "" };
        std::str::from_utf8(self.arquivos.get(principal)?).ok()
    }

    fn digest(&self) -> String {
        let mut h = Sha256::new();
        for (nome, bytes) in &self.arquivos {
            h.update((nome.len() as u64).to_le_bytes());
            h.update(nome);
            h.update((bytes.len() as u64).to_le_bytes());
            h.update(bytes);
        }
        hex::encode(h.finalize())
    }
}

fn erro(acao: &str, caminho: &Path, e: impl std::fmt::Display) -> String {
    format!("não consegui {acao} {}: {e}", caminho.display())
}

fn relativo(base: &Path, caminho: &Path) -> String {
    let rel = caminho.strip_prefix(base).unwrap_or(caminho);
    rel.to_string_lossy().replace('\\', "/")
}

/// Arquivos de `raiz`, sem os ocultos. `parar` diz em que pasta não entrar (ela vem na lista).
/// Link simbólico também vem na lista, sem ser seguido.
fn varrer(raiz: &Path, parar: &dyn Fn(&Path) -> bool) -> Result<Vec<PathBuf>, String> {
    let mut achados = Vec::new();
    let mut pilha = vec![raiz.to_path_buf()];
    while let Some(pasta) = pilha.pop() {
        for entrada in fs::read_dir(&pasta).map_err(|e| erro("ler", &pasta, e))? {
            let entrada = entrada.map_err(|e| erro("ler", &pasta, e))?;
            if entrada.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let caminho = entrada.path();
            let tipo = entrada.file_type().map_err(|e| erro("ler", &caminho, e))?;
            if tipo.is_dir() && !parar(&caminho) {
                pilha.push(caminho);
            } else {
                achados.push(caminho);
            }
        }
    }
    Ok(achados)
}

/// Lê um item. Link simbólico não é seguido: vira motivo para esperar.
fn ler_item(caminho: &Path) -> Result<Item, String> {
    let arquivos = if caminho.is_dir() && !caminho.is_symlink() {
        varrer(caminho, &|_| false)?
    } else {
        vec![caminho.to_path_buf()]
    };
    let mut item = Item {
        arquivos: BTreeMap::new(),
        motivos: Vec::new(),
    };
    for a in arquivos {
        let nome = relativo(caminho, &a);
        if a.is_symlink() {
            item.motivos.push(format!("link simbólico: {nome}"));
            continue;
        }
        let bytes = fs::read(&a).map_err(|e| erro("ler", &a, e))?;
        item.arquivos.insert(nome, bytes);
    }
    Ok(item)
}

/// Os itens da origem, já com os motivos que não dependem dos outros.
fn itens_da(
    origem: &Path,
    conferir_skill: &dyn Fn(&str) -> Vec<String>,
) -> Result<BTreeMap<String, Item>, String> {
    let skill = |p: &Path| p.join("SKILL.md").exists();
    let mut itens = BTreeMap::new();
    for caminho in varrer(origem, &skill)? {
        let documento = caminho
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"));
        if !documento && !skill(&caminho) {
            continue;
        }
        let mut item = ler_item(&caminho)?;
        if item.motivos.is_empty() {
            let motivos = match item.texto() {
                None => vec!["o texto não é UTF-8".to_string()],
                Some(t) if t.trim().is_empty() => vec!["está vazio".to_string()],
                Some(t) if item.skill() => conferir_skill(t),
                Some(_) => Vec::new(),
            };
            item.motivos = motivos;
        }
        itens.insert(relativo(origem, &caminho), item);
    }
    Ok(itens)
}

/// O caminho, relativo à origem, para onde aponta um link do item. `None`: sai da origem.
fn resolver(rel: &str, skill: bool, destino: &str) -> Option<String> {
    let alvo = decodificar(destino.split(['#', '?']).next()?);
    let base = match (skill, alvo.starts_with('/')) {
        (_, true) => "",
        (true, _) => rel,
        (false, _) => rel.rsplit_once('/').map_or("", |(pasta, _)| pasta),
    };
    let mut partes: Vec<&str> = Vec::new();
    for parte in base.split('/').chain(alvo.split('/')) {
        match parte {
            "" | "." => {}
            ".." => {
                partes.pop()?;
            }
            _ => partes.push(parte),
        }
    }
    Some(partes.join("/"))
}

/// Links do item para o que não vai estar no ar.
fn links_quebrados(rel: &str, item: &Item, no_ar: &BTreeSet<String>) -> Vec<String> {
    destinos(item.texto().unwrap_or_default())
        .into_iter()
        .filter(|d| !externo(d) && !d.starts_with('#'))
        .filter(|d| !resolver(rel, item.skill(), d).is_some_and(|alvo| no_ar.contains(&alvo)))
        .map(|d| format!("aponta para o que não está publicado: {d}"))
        .collect()
}

/// Lê o estado do destino; `None` = nunca houve publicação.
pub fn estado(destino: &Path) -> Result<Option<Estado>, String> {
    let atual = destino.join("atual.json");
    let texto = match fs::read_to_string(&atual) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(erro("ler", &atual, e)),
    };
    let estado = serde_json::from_str(&texto).map_err(|e| erro("entender", &atual, e))?;
    Ok(Some(estado))
}

fn gravar_estado(destino: &Path, estado: &Estado) -> Result<(), String> {
    let atual = destino.join("atual.json");
    let ao_lado = destino.join("atual.json.novo");
    let texto = serde_json::to_string_pretty(estado).map_err(|e| erro("montar", &atual, e))?;
    fs::create_dir_all(destino).map_err(|e| erro("criar", destino, e))?;
    fs::write(&ao_lado, texto).map_err(|e| erro("gravar", &ao_lado, e))?;
    fs::rename(&ao_lado, &atual).map_err(|e| erro("gravar", &atual, e))
}

fn pasta_da_versao(destino: &Path, versao: u64) -> PathBuf {
    destino.join("versoes").join(versao.to_string())
}

/// Publica a origem no destino. `conferir_skill` devolve os motivos para barrar um `SKILL.md`;
/// `assinar` assina a pasta da versão antes de ela valer.
pub fn publicar(
    origem: &Path,
    destino: &Path,
    conferir_skill: &dyn Fn(&str) -> Vec<String>,
    assinar: &dyn Fn(&Path, u64) -> Result<(), String>,
    agora: DateTime<Utc>,
) -> Result<Resultado, String> {
    let anterior = estado(destino)?.unwrap_or_default();
    let mut itens = itens_da(origem, conferir_skill)?;
    let antigos: BTreeMap<&str, &ItemPublicado> = anterior
        .publicados
        .iter()
        .map(|p| (p.item.as_str(), p))
        .collect();

    // Segurar um item pode quebrar o link de outro: repete até parar de mudar.
    loop {
        let no_ar: BTreeSet<String> = itens
            .iter()
            .filter(|(rel, i)| i.motivos.is_empty() || antigos.contains_key(rel.as_str()))
            .flat_map(|(rel, i)| {
                let dentro = i.arquivos.keys().map(move |a| format!("{rel}/{a}"));
                dentro.chain([rel.clone()])
            })
            .collect();
        let mut mudou = false;
        for (rel, item) in itens.iter_mut().filter(|(_, i)| i.motivos.is_empty()) {
            item.motivos = links_quebrados(rel, item, &no_ar);
            mudou |= !item.motivos.is_empty();
        }
        if !mudou {
            break;
        }
    }

    let versao = anterior.versao + 1;
    let mut publicados = Vec::new();
    let mut aguardando = Vec::new();
    for (rel, item) in &mut itens {
        let antigo = antigos.get(rel.as_str()).copied();
        if !item.motivos.is_empty() {
            let desde = anterior.aguardando.iter().find(|a| a.item == *rel);
            aguardando.push(ItemAguardando {
                item: rel.clone(),
                motivos: std::mem::take(&mut item.motivos),
                desde: desde.map_or(agora, |a| a.desde),
                segue_no_ar: antigo.is_some(),
            });
            let Some(antigo) = antigo else { continue };
            *item = ler_item(&pasta_da_versao(destino, anterior.versao).join(rel))?;
            publicados.push(antigo.clone());
            continue;
        }
        let digest = item.digest();
        publicados.push(match antigo {
            Some(a) if a.digest == digest => a.clone(),
            _ => ItemPublicado {
                item: rel.clone(),
                digest,
                da_versao: versao,
            },
        });
    }

    if publicados == anterior.publicados {
        let novo = Estado {
            aguardando,
            ..anterior.clone()
        };
        if novo != anterior {
            gravar_estado(destino, &novo)?;
        }
        return Ok(Resultado::NadaAPublicar(novo));
    }

    let montagem = destino.join("versoes").join(".montando");
    limpar(&montagem)?;
    for p in &publicados {
        for (nome, bytes) in &itens[&p.item].arquivos {
            let para = montagem.join(&p.item).join(nome);
            // No documento o nome é vazio, e `join("")` deixaria uma barra no fim.
            let para = if nome.is_empty() {
                montagem.join(&p.item)
            } else {
                para
            };
            let pai = para.parent().unwrap_or(&montagem);
            fs::create_dir_all(pai).map_err(|e| erro("criar", pai, e))?;
            fs::write(&para, bytes).map_err(|e| erro("gravar", &para, e))?;
        }
    }
    fs::create_dir_all(&montagem).map_err(|e| erro("criar", &montagem, e))?;
    if let Err(e) = assinar(&montagem, versao) {
        limpar(&montagem)?;
        return Err(e);
    }
    // Uma queda antes de `atual.json` pode ter deixado esta versão montada: ela nunca valeu.
    let final_ = pasta_da_versao(destino, versao);
    limpar(&final_)?;
    fs::rename(&montagem, &final_).map_err(|e| erro("gravar", &final_, e))?;

    let novo = Estado {
        versao,
        publicados,
        aguardando,
    };
    gravar_estado(destino, &novo)?;
    if let Some(velha) = versao.checked_sub(VERSOES_GUARDADAS) {
        if let Err(motivo) = limpar(&pasta_da_versao(destino, velha)) {
            tracing::warn!(%motivo, "versão antiga ficou no disco");
        }
    }
    Ok(Resultado::Publicada(novo))
}

fn limpar(pasta: &Path) -> Result<(), String> {
    match fs::remove_dir_all(pasta) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(erro("apagar", pasta, e)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    struct Cena {
        _tmp: tempfile::TempDir,
        origem: PathBuf,
        destino: PathBuf,
    }

    impl Cena {
        fn nova(arquivos: &[(&str, &str)]) -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let c = Self {
                origem: tmp.path().join("origem"),
                destino: tmp.path().join("destino"),
                _tmp: tmp,
            };
            for (nome, texto) in arquivos {
                c.escrever(nome, texto);
            }
            c
        }

        fn escrever(&self, nome: &str, texto: &str) {
            let p = self.origem.join(nome);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, texto).unwrap();
        }

        fn publicar_em(&self, segundos: i64) -> Result<Resultado, String> {
            let barrar_ruim = |md: &str| match md.contains("ruim") {
                true => vec!["skill ruim".to_string()],
                false => Vec::new(),
            };
            let agora = DateTime::from_timestamp(segundos, 0).unwrap();
            publicar(
                &self.origem,
                &self.destino,
                &barrar_ruim,
                &|_, _| Ok(()),
                agora,
            )
        }

        /// (publicou versão nova?, estado)
        fn publicar(&self) -> (bool, Estado) {
            match self.publicar_em(0).unwrap() {
                Resultado::Publicada(e) => (true, e),
                Resultado::NadaAPublicar(e) => (false, e),
            }
        }

        fn no_ar(&self, versao: u64, nome: &str) -> Option<String> {
            fs::read_to_string(pasta_da_versao(&self.destino, versao).join(nome)).ok()
        }
    }

    fn esperando(e: &Estado) -> Vec<(&str, bool)> {
        e.aguardando
            .iter()
            .map(|a| (a.item.as_str(), a.segue_no_ar))
            .collect()
    }

    #[test]
    fn reprovado_segue_no_ar_com_o_texto_antigo_ate_ser_corrigido() {
        let c = Cena::nova(&[("a.md", "bom"), ("b.md", "um")]);
        assert_eq!(c.publicar().1.versao, 1);
        c.escrever("a.md", "[x](sumiu.md)");
        c.escrever("b.md", "dois");
        let (nova, e) = c.publicar();
        assert!(nova);
        assert_eq!(esperando(&e), [("a.md", true)]);
        assert_eq!(c.no_ar(2, "a.md").as_deref(), Some("bom"));
        assert_eq!(c.no_ar(2, "b.md").as_deref(), Some("dois"));
        let versoes: Vec<u64> = e.publicados.iter().map(|p| p.da_versao).collect();
        assert_eq!(versoes, [1, 2]);

        c.escrever("a.md", "[x](b.md#fim)");
        let (nova, e) = c.publicar();
        assert!(nova && e.aguardando.is_empty());
        assert_eq!(c.no_ar(3, "a.md").as_deref(), Some("[x](b.md#fim)"));
    }

    #[test]
    fn publicar_igual_nao_cria_versao_e_guarda_desde_quando_espera() {
        let c = Cena::nova(&[("a.md", "bom"), ("vazio.md", " ")]);
        c.publicar_em(100).unwrap();
        let Resultado::NadaAPublicar(e) = c.publicar_em(200).unwrap() else {
            panic!("não devia criar versão");
        };
        assert_eq!(e.versao, 1);
        assert_eq!(e.aguardando[0].desde.timestamp(), 100);
        assert!(c.no_ar(2, "a.md").is_none());
        fs::remove_file(c.origem.join("vazio.md")).unwrap();
        assert!(!c.publicar().0);
        assert!(estado(&c.destino).unwrap().unwrap().aguardando.is_empty());
    }

    #[test]
    fn quem_aponta_para_reprovado_novo_tambem_espera() {
        let c = Cena::nova(&[
            ("a.md", "[b](sub/b.md)"),
            (
                "sub/b.md",
                "[s](../s/SKILL.md) [fora](https://exemplo.org) [aqui](#x)",
            ),
            ("s/SKILL.md", "ruim"),
            ("solto.md", "ok"),
        ]);
        let (_, e) = c.publicar();
        let nomes = ["a.md", "s", "sub/b.md"];
        assert_eq!(esperando(&e), nomes.map(|n| (n, false)));
        assert_eq!(e.publicados.len(), 1);
        c.escrever("s/SKILL.md", "boa [guia](extra/guia.txt)");
        c.escrever("s/extra/guia.txt", "guia");
        let (_, e) = c.publicar();
        assert!(e.aguardando.is_empty(), "{e:?}");
        assert_eq!(c.no_ar(2, "s/extra/guia.txt").as_deref(), Some("guia"));
    }

    #[test]
    fn falha_ao_assinar_deixa_a_versao_anterior_valendo() {
        let c = Cena::nova(&[("a.md", "um")]);
        c.publicar();
        c.escrever("a.md", "dois");
        let falhar = |_: &Path, _: u64| Err("sem chave".to_string());
        let r = publicar(&c.origem, &c.destino, &|_| vec![], &falhar, Utc::now());
        assert_eq!(r.unwrap_err(), "sem chave");
        assert_eq!(estado(&c.destino).unwrap().unwrap().versao, 1);
        assert_eq!(fs::read_dir(c.destino.join("versoes")).unwrap().count(), 1);
    }

    #[test]
    fn guarda_so_as_ultimas_versoes_e_tira_do_ar_o_que_foi_apagado() {
        let c = Cena::nova(&[("some.md", "x")]);
        c.publicar();
        fs::remove_file(c.origem.join("some.md")).unwrap();
        for i in 2..=7 {
            c.escrever("a.md", &i.to_string());
            assert_eq!(c.publicar().1.versao, i);
        }
        assert!(c.no_ar(2, "a.md").is_none());
        assert!(c.no_ar(3, "a.md").is_some());
        assert!(c.no_ar(7, "some.md").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_nao_leva_arquivo_de_fora() {
        let c = Cena::nova(&[("s/SKILL.md", "boa"), ("a.md", "ok")]);
        std::os::unix::fs::symlink("/etc/hostname", c.origem.join("s/segredo.txt")).unwrap();
        std::os::unix::fs::symlink("/etc/hostname", c.origem.join("b.md")).unwrap();
        let (_, e) = c.publicar();
        assert_eq!(esperando(&e), [("b.md", false), ("s", false)]);
    }
}
