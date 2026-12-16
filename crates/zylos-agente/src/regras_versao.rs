//! F60.7: regras do projeto com versão.
//!
//! O `ZYLOS.md` diz a versão das regras numa linha `Versão das regras: N`. Cada regra é uma
//! linha de lista (`- ` ou `* `); quem quiser que specs, planos e skills a citem dá a ela um id
//! no começo, entre colchetes: `- [R-segredos] Nunca grave chave no repositório.`
//!
//! `zylos instrucoes revisar` compara o `ZYLOS.md` com a última versão vista
//! (`.zylos/regras-vistas.json`) e diz o que entrou, mudou ou saiu e, para o que mudou ou saiu,
//! quais arquivos citam a regra (pelo id, ou pelo texto antigo inteiro) e precisam ser revistos.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Onde fica a última versão vista das regras.
pub const ARQUIVO_VISTAS: &str = ".zylos/regras-vistas.json";
/// Onde ficam specs, planos e skills que citam regras.
pub const PASTAS_QUE_CITAM: [&str; 4] = ["mudancas", "especificacoes", "skills", ".zylos/skills"];
/// Texto antigo mais curto que isto não serve para achar citação sem id.
const MIN_TEXTO_CITADO: usize = 20;
/// Arquivo maior que isto não é lido na busca de citações.
const MAX_ARQUIVO: u64 = 512 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regra {
    pub id: Option<String>,
    pub texto: String,
}

impl Regra {
    /// A chave que a identifica entre versões: o id, ou o texto quando não tem id.
    fn chave(&self) -> String {
        self.id.clone().unwrap_or_else(|| self.texto.clone())
    }
}

/// O que foi visto da última vez.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vistas {
    pub versao: Option<u32>,
    /// chave → texto da regra.
    pub regras: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    Nova,
    Mudou,
    Saiu,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mudanca {
    pub tipo: Tipo,
    pub id: Option<String>,
    pub antes: Option<String>,
    pub depois: Option<String>,
    /// `caminho:linha` relativos à raiz.
    pub citada_em: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Relatorio {
    pub versao_vista: Option<u32>,
    pub versao_atual: Option<u32>,
    pub mudancas: Vec<Mudanca>,
    /// As regras mudaram e o número da versão não subiu.
    pub versao_nao_subiu: bool,
}

/// O `ZYLOS.md` do projeto (`ZYLOS.md` ou `.zylos/ZYLOS.md`).
pub fn arquivo_de_regras(raiz: &Path) -> Option<PathBuf> {
    ["ZYLOS.md", ".zylos/ZYLOS.md"]
        .iter()
        .map(|n| raiz.join(n))
        .find(|p| p.is_file())
}

/// As linhas fora de blocos de código (entre cercas de três crases).
fn fora_de_codigo(texto: &str) -> impl Iterator<Item = &str> {
    let mut em_codigo = false;
    texto.lines().filter(move |l| {
        if l.trim().starts_with("```") {
            em_codigo = !em_codigo;
            return false;
        }
        !em_codigo
    })
}

/// O número da linha `Versão das regras: N` (com ou sem acento, maiúsculas à vontade), fora de
/// bloco de código e fora de lista (uma regra pode falar de versão).
pub fn versao(texto: &str) -> Option<u32> {
    fora_de_codigo(texto).find_map(|l| {
        let l = l.trim();
        if l.starts_with("- ") || l.starts_with("* ") {
            return None;
        }
        let l = l.trim_start_matches(['#', '*', '>', ' ']);
        let minusc = l.to_lowercase().replace('ã', "a");
        let resto = minusc.strip_prefix("versao das regras")?;
        let numero = resto
            .trim_start_matches([':', ' ', '*'])
            .trim_end_matches('*');
        let digitos: String = numero.chars().take_while(char::is_ascii_digit).collect();
        digitos.parse().ok()
    })
}

fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

/// As regras: linhas de lista, fora de blocos de código.
pub fn regras(texto: &str) -> Vec<Regra> {
    let mut v = Vec::new();
    for l in fora_de_codigo(texto) {
        let t = l.trim();
        let Some(item) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) else {
            continue;
        };
        if item.trim().is_empty() {
            continue;
        }
        let item = item.trim();
        let (id, texto) = match item
            .strip_prefix('[')
            .and_then(|r| r.split_once(']'))
            .filter(|(id, _)| id_valido(id))
        {
            Some((id, resto)) => (Some(id.to_string()), resto.trim().to_string()),
            None => (None, item.to_string()),
        };
        v.push(Regra { id, texto });
    }
    v
}

/// Ids (ou textos sem id) que aparecem mais de uma vez: só a última valeria na comparação.
pub fn repetidas(texto: &str) -> Vec<String> {
    let mut vistas = std::collections::BTreeSet::new();
    let mut repetidas = std::collections::BTreeSet::new();
    for r in regras(texto) {
        let chave = r.chave();
        if !vistas.insert(chave.clone()) {
            repetidas.insert(chave);
        }
    }
    repetidas.into_iter().collect()
}

/// As regras de agora no formato guardado.
pub fn vistas_de(texto: &str) -> Vistas {
    Vistas {
        versao: versao(texto),
        regras: regras(texto)
            .into_iter()
            .map(|r| (r.chave(), r.texto))
            .collect(),
    }
}

pub fn ler_vistas(raiz: &Path) -> std::io::Result<Option<Vistas>> {
    let p = raiz.join(ARQUIVO_VISTAS);
    if !p.is_file() {
        return Ok(None);
    }
    let texto = std::fs::read_to_string(&p)?;
    serde_json::from_str(&texto)
        .map(Some)
        .map_err(|e| std::io::Error::other(format!("{} ilegível: {e}", p.display())))
}

pub fn gravar_vistas(raiz: &Path, vistas: &Vistas) -> std::io::Result<()> {
    let p = raiz.join(ARQUIVO_VISTAS);
    if let Some(pasta) = p.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    let texto = serde_json::to_string_pretty(vistas).map_err(std::io::Error::other)?;
    std::fs::write(p, texto + "\n")
}

/// Compara as regras vistas com as de agora e procura quem cita o que mudou ou saiu.
pub fn comparar(raiz: &Path, vistas: &Vistas, agora: &Vistas) -> Relatorio {
    let mut mudancas = Vec::new();
    for (chave, antes) in &vistas.regras {
        let id = (chave != antes).then(|| chave.clone());
        let (tipo, depois) = match agora.regras.get(chave) {
            Some(d) if d == antes => continue,
            Some(d) => (Tipo::Mudou, Some(d.clone())),
            None => (Tipo::Saiu, None),
        };
        mudancas.push(Mudanca {
            citada_em: citacoes(raiz, id.as_deref(), antes),
            tipo,
            id,
            antes: Some(antes.clone()),
            depois,
        });
    }
    for (chave, depois) in &agora.regras {
        if !vistas.regras.contains_key(chave) {
            mudancas.push(Mudanca {
                tipo: Tipo::Nova,
                id: (chave != depois).then(|| chave.clone()),
                antes: None,
                depois: Some(depois.clone()),
                citada_em: Vec::new(),
            });
        }
    }
    let versao_nao_subiu = !mudancas.is_empty()
        && match (vistas.versao, agora.versao) {
            (Some(a), Some(b)) => b <= a,
            (_, None) => true,
            (None, Some(_)) => false,
        };
    Relatorio {
        versao_vista: vistas.versao,
        versao_atual: agora.versao,
        mudancas,
        versao_nao_subiu,
    }
}

/// `id` aparece como palavra inteira (letras, dígitos, `-` e `_` contam como parte dela; o
/// ponto não, para "siga R-teste." citar).
fn cita_id(linha: &str, id: &str) -> bool {
    let parte = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    linha.match_indices(id).any(|(i, _)| {
        let antes = linha[..i].chars().next_back();
        let depois = linha[i + id.len()..].chars().next();
        !antes.is_some_and(parte) && !depois.is_some_and(parte)
    })
}

/// Os `.md` de até [`MAX_ARQUIVO`] sob `pasta` (sem seguir links).
fn markdowns(pasta: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(itens) = std::fs::read_dir(pasta) else {
        return;
    };
    for item in itens.flatten() {
        let Ok(tipo) = item.file_type() else {
            continue;
        };
        let p = item.path();
        if tipo.is_dir() {
            markdowns(&p, saida);
        } else if tipo.is_file()
            && p.extension().is_some_and(|x| x == "md")
            && item.metadata().is_ok_and(|m| m.len() <= MAX_ARQUIVO)
        {
            saida.push(p);
        }
    }
}

/// Arquivos `.md` em [`PASTAS_QUE_CITAM`] que citam a regra: pelo id ou pelo texto antigo.
fn citacoes(raiz: &Path, id: Option<&str>, texto_antigo: &str) -> Vec<String> {
    let texto_ok = texto_antigo.chars().count() >= MIN_TEXTO_CITADO;
    if id.is_none() && !texto_ok {
        return Vec::new();
    }
    let mut achados = Vec::new();
    for pasta in PASTAS_QUE_CITAM {
        let mut arquivos = Vec::new();
        markdowns(&raiz.join(pasta), &mut arquivos);
        arquivos.sort();
        for arquivo in arquivos {
            let Ok(conteudo) = std::fs::read_to_string(&arquivo) else {
                continue;
            };
            let rel = arquivo.strip_prefix(raiz).unwrap_or(&arquivo);
            for (n, linha) in conteudo.lines().enumerate() {
                let cita = id.is_some_and(|id| cita_id(linha, id))
                    || (texto_ok && linha.contains(texto_antigo));
                if cita {
                    achados.push(format!(
                        "{}:{}",
                        rel.to_string_lossy().replace('\\', "/"),
                        n + 1
                    ));
                }
            }
        }
    }
    achados
}

#[cfg(test)]
mod testes {
    use super::*;

    const V1: &str = "# Regras\nVersão das regras: 1\n\n- [R-segredos] Nunca grave chave.\n\
- Responda em português claro e direto.\n```\n- não é regra\n```\n";

    #[test]
    fn le_versao_e_regras() {
        assert_eq!(versao(V1), Some(1));
        assert_eq!(versao("**Versao das regras:** 12"), Some(12));
        assert_eq!(versao("sem número"), None);
        let r = regras(V1);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].id.as_deref(), Some("R-segredos"));
        assert_eq!(r[0].texto, "Nunca grave chave.");
        assert_eq!(r[1].id, None);
        // Link no começo não é id.
        assert_eq!(regras("- [veja aqui](x.md) algo")[0].id, None);
        // Versão em bloco de código ou dentro de uma regra não conta.
        assert_eq!(
            versao("```\nVersão das regras: 9\n```\nVersão das regras: 2"),
            Some(2)
        );
        assert_eq!(versao("- Versão das regras: 5 só sobe com revisão"), None);
        assert_eq!(repetidas("- [A] um\n- [A] dois\n- [B] três"), vec!["A"]);
    }

    #[test]
    fn regra_mudada_aponta_quem_cita_e_versao_parada() {
        let d = tempfile::tempdir().unwrap();
        let raiz = d.path();
        std::fs::create_dir_all(raiz.join("skills/guardar")).unwrap();
        std::fs::write(
            raiz.join("skills/guardar/SKILL.md"),
            "x\nsiga R-segredos.\nR-segredos2 não conta\n",
        )
        .unwrap();
        std::fs::create_dir_all(raiz.join("mudancas/m1")).unwrap();
        std::fs::write(
            raiz.join("mudancas/m1/proposta.md"),
            "Regra: Responda em português claro e direto.\n",
        )
        .unwrap();

        let antes = vistas_de(V1);
        let v2 = "Versão das regras: 1\n- [R-segredos] Nunca grave chave nem token.\n- [R-novo] Teste antes.\n";
        let r = comparar(raiz, &antes, &vistas_de(v2));
        assert!(r.versao_nao_subiu);
        let mudou = r.mudancas.iter().find(|m| m.tipo == Tipo::Mudou).unwrap();
        assert_eq!(mudou.id.as_deref(), Some("R-segredos"));
        assert_eq!(mudou.citada_em, vec!["skills/guardar/SKILL.md:2"]);
        let saiu = r.mudancas.iter().find(|m| m.tipo == Tipo::Saiu).unwrap();
        assert_eq!(saiu.citada_em, vec!["mudancas/m1/proposta.md:1"]);
        let nova = r.mudancas.iter().find(|m| m.tipo == Tipo::Nova).unwrap();
        assert_eq!(nova.id.as_deref(), Some("R-novo"));

        let v3 = v2.replace("regras: 1", "regras: 2");
        assert!(!comparar(raiz, &antes, &vistas_de(&v3)).versao_nao_subiu);
        assert!(comparar(raiz, &antes, &antes).mudancas.is_empty());
    }

    #[test]
    fn vistas_vao_e_voltam_do_disco() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(ler_vistas(d.path()).unwrap(), None);
        let v = vistas_de(V1);
        gravar_vistas(d.path(), &v).unwrap();
        assert_eq!(ler_vistas(d.path()).unwrap(), Some(v));
        std::fs::write(d.path().join(ARQUIVO_VISTAS), "{").unwrap();
        assert!(ler_vistas(d.path()).is_err());
    }
}
