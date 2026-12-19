//! F45.11: reorganizar pastas com segurança. Primeiro a proposta (o que move, que links mudam e
//! um hash que cobre o plano e o inventário do disco); a aplicação só vale com esse hash. Ela
//! copia (nunca move direto), confere sha256 de cada cópia, reescreve os links relativos, roda
//! a checagem de links e só então apaga as origens. Qualquer falha antes disso desfaz tudo.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const PASTAS_IGNORADAS: [&str; 3] = [".git", "target", "node_modules"];

/// O plano: `[[mover]] de = "a/x.md" para = "b/X.md"` (arquivo ou pasta inteira).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plano {
    #[serde(default)]
    pub mover: Vec<Mover>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mover {
    pub de: String,
    pub para: String,
}

impl Plano {
    pub fn ler(toml_texto: &str) -> Result<Plano, String> {
        toml::from_str(toml_texto).map_err(|e| format!("plano inválido: {e}"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub caminho: String,
    pub tamanho: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposta {
    /// (de, para) arquivo a arquivo, relativos à raiz.
    pub movimentos: Vec<(String, String)>,
    /// (arquivo como fica depois, link de antes, link novo).
    pub links_a_atualizar: Vec<(String, String, String)>,
    pub hash: String,
}

fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn relativo(raiz: &Path, p: &Path) -> String {
    p.strip_prefix(raiz)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn andar(raiz: &Path, pasta: &Path, saida: &mut Vec<Item>) -> std::io::Result<()> {
    for entrada in std::fs::read_dir(pasta)? {
        let caminho = entrada?.path();
        let nome = caminho
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if caminho.is_dir() {
            if !PASTAS_IGNORADAS.contains(&nome.as_str()) {
                andar(raiz, &caminho, saida)?;
            }
            continue;
        }
        let bytes = std::fs::read(&caminho)?;
        saida.push(Item {
            caminho: relativo(raiz, &caminho),
            tamanho: bytes.len() as u64,
            sha256: sha256(&bytes),
        });
    }
    Ok(())
}

/// Todos os arquivos da raiz, em ordem, com tamanho e sha256.
pub fn inventario(raiz: &Path) -> std::io::Result<Vec<Item>> {
    let mut itens = Vec::new();
    andar(raiz, raiz, &mut itens)?;
    itens.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(itens)
}

/// Resolve `.` e `..` de um caminho relativo à raiz, com `/`.
fn normalizar(caminho: &str) -> String {
    let mut partes: Vec<&str> = Vec::new();
    for parte in caminho.split('/') {
        match parte {
            "" | "." => {}
            ".." => {
                partes.pop();
            }
            outra => partes.push(outra),
        }
    }
    partes.join("/")
}

fn pasta_de(rel: &str) -> &str {
    rel.rsplit_once('/').map(|(p, _)| p).unwrap_or("")
}

/// O caminho de `alvo` visto da pasta `de`.
fn link_relativo(de: &str, alvo: &str) -> String {
    let de: Vec<&str> = de.split('/').filter(|p| !p.is_empty()).collect();
    let alvo: Vec<&str> = alvo.split('/').collect();
    let comum = de.iter().zip(&alvo).take_while(|(a, b)| a == b).count();
    let mut partes = vec![".."; de.len() - comum];
    partes.extend(&alvo[comum..]);
    partes.join("/")
}

/// Os movimentos arquivo a arquivo (pasta inteira vira um par por arquivo dentro dela).
fn movimentos(plano: &Plano, itens: &[Item]) -> Result<BTreeMap<String, String>, String> {
    let mut pares = BTreeMap::new();
    for m in &plano.mover {
        let (de, para) = (normalizar(&m.de), normalizar(&m.para));
        let prefixo = format!("{de}/");
        let mut achou = false;
        for item in itens {
            let destino = if item.caminho == de {
                para.clone()
            } else if let Some(resto) = item.caminho.strip_prefix(&prefixo) {
                format!("{para}/{resto}")
            } else {
                continue;
            };
            if pares.insert(item.caminho.clone(), destino).is_some() {
                return Err(format!(
                    "{} aparece em dois movimentos do plano",
                    item.caminho
                ));
            }
            achou = true;
        }
        if !achou {
            return Err(format!("{de} não existe"));
        }
    }
    Ok(pares)
}

/// Os links relativos de um markdown que precisam mudar depois dos movimentos.
fn links_que_mudam(
    rel_antes: &str,
    md: &str,
    pares: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    let novo = |r: &str| pares.get(r).cloned().unwrap_or_else(|| r.to_string());
    let rel_depois = novo(rel_antes);
    let mut mudam = Vec::new();
    for link in crate::links::destinos(md) {
        if crate::links::externo(&link) || link.starts_with('/') {
            continue;
        }
        let (caminho, sufixo) = match link.find(['#', '?']) {
            Some(i) => link.split_at(i),
            None => (link.as_str(), ""),
        };
        let alvo_antes = normalizar(&format!(
            "{}/{}",
            pasta_de(rel_antes),
            crate::links::decodificar(caminho)
        ));
        let alvo_depois = novo(&alvo_antes);
        let link_novo = format!(
            "{}{sufixo}",
            link_relativo(pasta_de(&rel_depois), &alvo_depois)
        );
        let mudou_algo = alvo_depois != alvo_antes || rel_depois != rel_antes;
        if mudou_algo && link_novo != link && !mudam.iter().any(|(de, _)| de == &link) {
            mudam.push((link, link_novo));
        }
    }
    mudam
}

/// Troca o destino `de` por `para` nos links inline (`](de`) e de referência (`]: de`), só
/// quando o destino termina ali (`a/x.md` não pega `a/x.md.bak`).
fn trocar_link(md: &str, de: &str, para: &str) -> String {
    let mut saida = String::with_capacity(md.len());
    let mut resto = md;
    loop {
        let achado = ["](", "]: "]
            .iter()
            .filter_map(|abre| resto.find(&format!("{abre}{de}")).map(|i| (i, abre.len())))
            .min();
        let Some((i, tamanho_abre)) = achado else {
            saida.push_str(resto);
            return saida;
        };
        let fim = i + tamanho_abre + de.len();
        let termina = resto[fim..]
            .chars()
            .next()
            .is_none_or(|c| matches!(c, ')' | '#' | '?' | ' ' | '"' | '>' | '\n' | '\r'));
        saida.push_str(&resto[..i + tamanho_abre]);
        saida.push_str(if termina { para } else { de });
        resto = &resto[fim..];
    }
}

fn hash_da_proposta(pares: &BTreeMap<String, String>, itens: &[Item]) -> String {
    let mut texto = String::new();
    for (de, para) in pares {
        texto.push_str(&format!("mover {de} -> {para}\n"));
    }
    for i in itens {
        texto.push_str(&format!("{} {} {}\n", i.caminho, i.tamanho, i.sha256));
    }
    sha256(texto.as_bytes())
}

/// O que o plano faria, sem tocar no disco.
pub fn propor(raiz: &Path, plano: &Plano) -> Result<Proposta, String> {
    let itens = inventario(raiz).map_err(|e| e.to_string())?;
    let pares = movimentos(plano, &itens)?;
    let mut links_a_atualizar = Vec::new();
    for item in itens.iter().filter(|i| i.caminho.ends_with(".md")) {
        let md = std::fs::read_to_string(raiz.join(&item.caminho)).unwrap_or_default();
        let depois = pares.get(&item.caminho).unwrap_or(&item.caminho);
        for (de, para) in links_que_mudam(&item.caminho, &md, &pares) {
            links_a_atualizar.push((depois.clone(), de, para));
        }
    }
    Ok(Proposta {
        movimentos: pares.iter().map(|(d, p)| (d.clone(), p.clone())).collect(),
        links_a_atualizar,
        hash: hash_da_proposta(&pares, &itens),
    })
}

/// Só a caixa das letras muda: no Windows e no macOS é o mesmo arquivo.
fn so_maiusculas(de: &str, para: &str) -> bool {
    de != para && de.to_lowercase() == para.to_lowercase()
}

pub fn aplicar(raiz: &Path, plano: &Plano, hash_aprovado: &str) -> Result<(), String> {
    aplicar_com(raiz, plano, hash_aprovado, &|de, para| {
        std::fs::copy(de, para).map(|_| ())
    })
}

/// O que já foi feito, para desfazer se algo falhar antes de apagar as origens.
#[derive(Default)]
struct Desfazer {
    copias: Vec<PathBuf>,
    textos_antigos: Vec<(PathBuf, String)>,
    renomeados: Vec<(PathBuf, PathBuf)>,
}

impl Desfazer {
    fn tudo(self) {
        // Os textos voltam antes dos nomes: o texto guardado é o do caminho já renomeado.
        for (caminho, texto) in self.textos_antigos {
            let _ = std::fs::write(caminho, texto);
        }
        for (de, para) in self.renomeados.into_iter().rev() {
            let _ = std::fs::rename(para, de);
        }
        for copia in self.copias {
            let _ = std::fs::remove_file(copia);
        }
    }
}

/// Como [`aplicar`], com a cópia trocável (para simular falha nos testes).
pub fn aplicar_com(
    raiz: &Path,
    plano: &Plano,
    hash_aprovado: &str,
    copiar: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), String> {
    let proposta = propor(raiz, plano)?;
    if proposta.hash != hash_aprovado {
        return Err(
            "o hash aprovado não bate: o plano ou os arquivos mudaram desde a proposta".into(),
        );
    }
    let mut desfazer = Desfazer::default();
    match executar(raiz, &proposta, copiar, &mut desfazer) {
        Ok(()) => {}
        Err(e) => {
            desfazer.tudo();
            return Err(e);
        }
    }
    for (de, para) in &proposta.movimentos {
        if !so_maiusculas(de, para) {
            std::fs::remove_file(raiz.join(de)).map_err(|e| format!("apagar {de}: {e}"))?;
        }
    }
    Ok(())
}

fn executar(
    raiz: &Path,
    proposta: &Proposta,
    copiar: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
    desfazer: &mut Desfazer,
) -> Result<(), String> {
    let pares: BTreeMap<String, String> = proposta.movimentos.iter().cloned().collect();
    // 1. Copia e confere cada cópia (troca só de maiúsculas é renomeada em dois passos).
    for (de, para) in &proposta.movimentos {
        let (origem, destino) = (raiz.join(de), raiz.join(para));
        if so_maiusculas(de, para) {
            let temporario = raiz.join(format!("{de}.reorganizar-tmp"));
            std::fs::rename(&origem, &temporario).map_err(|e| format!("renomear {de}: {e}"))?;
            desfazer
                .renomeados
                .push((origem.clone(), temporario.clone()));
            std::fs::rename(&temporario, &destino).map_err(|e| format!("renomear {de}: {e}"))?;
            desfazer.renomeados.push((temporario, destino));
            continue;
        }
        if destino.exists() {
            return Err(format!("{para} já existe"));
        }
        if let Some(pai) = destino.parent() {
            std::fs::create_dir_all(pai).map_err(|e| format!("criar {}: {e}", pai.display()))?;
        }
        copiar(&origem, &destino).map_err(|e| format!("copiar {de}: {e}"))?;
        desfazer.copias.push(destino.clone());
        let sha_origem = std::fs::read(&origem).map(|b| sha256(&b)).ok();
        let sha_copia = std::fs::read(&destino).map(|b| sha256(&b)).ok();
        if sha_origem.is_none() || sha_origem != sha_copia {
            return Err(format!("a cópia de {de} não confere"));
        }
    }
    // 2. Reescreve os links (nos arquivos já no lugar novo e nos que apontam para eles).
    for item in inventario(raiz).map_err(|e| e.to_string())? {
        let movido_de = pares
            .iter()
            .find(|(_, p)| **p == item.caminho)
            .map(|(d, _)| d.clone());
        let e_origem_que_vai_sair = pares.contains_key(&item.caminho) && movido_de.is_none();
        if !item.caminho.ends_with(".md") || e_origem_que_vai_sair {
            continue;
        }
        let caminho = raiz.join(&item.caminho);
        let md = std::fs::read_to_string(&caminho).map_err(|e| e.to_string())?;
        let rel_antes = movido_de.unwrap_or_else(|| item.caminho.clone());
        let mudam = links_que_mudam(&rel_antes, &md, &pares);
        if mudam.is_empty() {
            continue;
        }
        let mut novo = md.clone();
        for (de, para) in mudam {
            novo = trocar_link(&novo, &de, &para);
        }
        if !desfazer.copias.contains(&caminho) {
            desfazer.textos_antigos.push((caminho.clone(), md));
        }
        std::fs::write(&caminho, novo).map_err(|e| format!("reescrever {}: {e}", item.caminho))?;
    }
    // 3. Nenhum link pode ficar quebrado nem apontar para uma origem que vai sair.
    for item in inventario(raiz).map_err(|e| e.to_string())? {
        let sai = pares.contains_key(&item.caminho) && !pares.values().any(|p| *p == item.caminho);
        if sai || !item.caminho.ends_with(".md") {
            continue;
        }
        let md = std::fs::read_to_string(raiz.join(&item.caminho)).map_err(|e| e.to_string())?;
        for link in crate::links::destinos(&md) {
            let caminho = link.split(['#', '?']).next().unwrap_or("");
            let alvo = normalizar(&format!(
                "{}/{}",
                pasta_de(&item.caminho),
                crate::links::decodificar(caminho)
            ));
            let vai_sair = pares.contains_key(&alvo) && !pares.values().any(|p| *p == alvo);
            if !crate::links::externo(&link) && vai_sair {
                return Err(format!(
                    "{} ainda aponta para {alvo}, que vai sair",
                    item.caminho
                ));
            }
        }
    }
    let quebrados = crate::links::conferir(raiz).quebrados;
    if let Some(q) = quebrados.first() {
        return Err(format!(
            "link quebrado depois de reorganizar: {} -> {}",
            q.arquivo, q.destino
        ));
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn escrever(raiz: &Path, rel: &str, texto: &str) -> std::io::Result<()> {
        let p = raiz.join(rel);
        if let Some(pai) = p.parent() {
            std::fs::create_dir_all(pai)?;
        }
        std::fs::write(p, texto)
    }

    fn projeto() -> std::io::Result<tempfile::TempDir> {
        let d = tempfile::tempdir()?;
        escrever(
            d.path(),
            "a/x.md",
            "# X\n\nVeja [y](y.md) e [c](../c.md).\n",
        )?;
        escrever(d.path(), "a/y.md", "# Y sem links\n")?;
        escrever(d.path(), "c.md", "# C\n\n[x](a/x.md#topo)\n")?;
        Ok(d)
    }

    fn plano() -> Plano {
        Plano::ler("[[mover]]\nde = \"a\"\npara = \"b/novo\"\n").unwrap_or_default()
    }

    #[test]
    fn reorganiza_sem_perder_arquivo_nem_quebrar_link() -> Result<(), String> {
        let d = projeto().map_err(|e| e.to_string())?;
        let r = d.path();
        let sha_y = inventario(r).map_err(|e| e.to_string())?[1].sha256.clone();
        let proposta = propor(r, &plano())?;
        assert_eq!(
            proposta.links_a_atualizar,
            vec![
                (
                    "b/novo/x.md".to_string(),
                    "../c.md".to_string(),
                    "../../c.md".to_string()
                ),
                (
                    "c.md".to_string(),
                    "a/x.md#topo".to_string(),
                    "b/novo/x.md#topo".to_string()
                ),
            ]
        );
        aplicar(r, &plano(), &proposta.hash)?;
        let depois = inventario(r).map_err(|e| e.to_string())?;
        let caminhos: Vec<&str> = depois.iter().map(|i| i.caminho.as_str()).collect();
        assert_eq!(caminhos, vec!["b/novo/x.md", "b/novo/y.md", "c.md"]);
        assert_eq!(depois[1].sha256, sha_y);
        assert_eq!(crate::links::conferir(r).quebrados, vec![]);
        Ok(())
    }

    #[test]
    fn hash_errado_e_falha_na_copia_nao_mexem_em_nada() -> Result<(), String> {
        let d = projeto().map_err(|e| e.to_string())?;
        let r = d.path();
        let antes = inventario(r).map_err(|e| e.to_string())?;
        assert!(aplicar(r, &plano(), "outro-hash").is_err());
        assert_eq!(inventario(r).map_err(|e| e.to_string())?, antes);

        let hash = propor(r, &plano())?.hash;
        let falha_na_segunda = std::cell::Cell::new(0);
        let copiar = |de: &Path, para: &Path| {
            falha_na_segunda.set(falha_na_segunda.get() + 1);
            if falha_na_segunda.get() == 2 {
                return Err(std::io::Error::other("disco cheio"));
            }
            std::fs::copy(de, para).map(|_| ())
        };
        assert!(aplicar_com(r, &plano(), &hash, &copiar).is_err());
        assert_eq!(inventario(r).map_err(|e| e.to_string())?, antes);
        Ok(())
    }

    #[test]
    fn troca_link_so_quando_o_destino_termina_e_pega_referencia() {
        let md = "[a](a/x.md) [b](a/x.md.bak) [c](a/x.md#t)\n[r]: a/x.md\n";
        assert_eq!(
            trocar_link(md, "a/x.md", "b/x.md"),
            "[a](b/x.md) [b](a/x.md.bak) [c](b/x.md#t)\n[r]: b/x.md\n"
        );
    }

    #[test]
    fn plano_com_movimentos_sobrepostos_e_recusado() -> Result<(), String> {
        let d = projeto().map_err(|e| e.to_string())?;
        let plano = Plano::ler(
            "[[mover]]\nde = \"a\"\npara = \"b\"\n[[mover]]\nde = \"a/x.md\"\npara = \"c.md\"\n",
        )?;
        assert!(propor(d.path(), &plano).is_err());
        Ok(())
    }

    #[test]
    fn troca_so_de_maiusculas() -> Result<(), String> {
        let d = projeto().map_err(|e| e.to_string())?;
        let r = d.path();
        let plano = Plano::ler("[[mover]]\nde = \"a/x.md\"\npara = \"a/X.md\"\n")?;
        let proposta = propor(r, &plano)?;
        aplicar(r, &plano, &proposta.hash)?;
        let nomes: Vec<String> = inventario(r)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|i| i.caminho)
            .collect();
        assert_eq!(nomes, vec!["a/X.md", "a/y.md", "c.md"]);
        assert!(std::fs::read_to_string(r.join("c.md"))
            .map_err(|e| e.to_string())?
            .contains("](a/X.md#topo)"));
        Ok(())
    }
}
