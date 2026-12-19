//! Fontes de catálogo de mods (60.9).
//!
//! Cada fonte é um catálogo assinado (veja [`crate::catalogo`]) com prioridade e um
//! tipo: `confiavel` pode instalar; `comunitaria` só serve para descobrir, e instalar
//! dela pede um sim explícito de quem usa. As fontes ficam em `<casa>/mods-fontes.toml`:
//!
//! ```toml
//! [[fonte]]
//! nome = "oficial"
//! arquivo = "catalogos/oficial.json"   # relativo à casa, ou absoluto
//! prioridade = 10                       # maior vence quando dois catálogos têm o mesmo mod
//!
//! [[fonte]]
//! nome = "comunidade"
//! arquivo = "catalogos/comunidade.json"
//! tipo = "comunitaria"
//! ```
//!
//! Cada catálogo aceito é copiado para `<casa>/mods-cache/<nome>.json` (com a assinatura
//! ao lado). Quando o arquivo da fonte some (sem rede, pasta desmontada), o zylos lê a
//! cópia, e ela passa pela MESMA checagem do arquivo novo: assinatura, conteúdo e
//! proteção contra repetição. O registro dessa proteção é guardado por fonte, então uma
//! versão mais velha de um catálogo (nova ou do cache) é recusada depois que uma mais
//! nova foi aceita.

use crate::catalogo::{ler_indice, EntradaCatalogo, Indice, NOME_ASSINATURA};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use zylos_assinatura::{caminho_assinatura, verificar_arquivo, Confianca, Vistos};

/// Arquivo com a lista de fontes, dentro da casa.
pub const ARQUIVO_FONTES: &str = "mods-fontes.toml";
/// Pasta das cópias dos catálogos aceitos, dentro da casa.
pub const PASTA_CACHE: &str = "mods-cache";

/// Se a fonte pode instalar ou só mostrar o que existe.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoFonte {
    #[default]
    Confiavel,
    Comunitaria,
}

/// Uma fonte de catálogo.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fonte {
    pub nome: String,
    pub arquivo: PathBuf,
    #[serde(default)]
    pub prioridade: i64,
    #[serde(default)]
    pub tipo: TipoFonte,
}

impl Fonte {
    /// Comunitária só lista: instalar dela pede confirmação.
    pub fn pode_instalar(&self) -> bool {
        self.tipo == TipoFonte::Confiavel
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArquivoFontes {
    #[serde(default)]
    fonte: Vec<Fonte>,
}

fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome.len() <= 64
        && nome
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Lê `<casa>/mods-fontes.toml`. Sem o arquivo, não há fontes. Volta ordenado da maior
/// prioridade para a menor (empate: ordem do arquivo). Caminho relativo é relativo à casa.
pub fn ler_fontes(casa: &Path) -> Result<Vec<Fonte>, String> {
    let caminho = casa.join(ARQUIVO_FONTES);
    let texto = match std::fs::read_to_string(&caminho) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", caminho.display())),
    };
    let lido: ArquivoFontes =
        toml::from_str(&texto).map_err(|e| format!("{}: {e}", caminho.display()))?;
    let mut fontes = lido.fonte;
    let mut nomes = std::collections::HashSet::new();
    for f in &mut fontes {
        if !nome_valido(&f.nome) {
            return Err(format!(
                "nome de fonte inválido {:?}: use só letras minúsculas, números, - e _",
                f.nome
            ));
        }
        if !nomes.insert(f.nome.clone()) {
            return Err(format!("fonte repetida: {}", f.nome));
        }
        if f.arquivo.is_relative() {
            f.arquivo = casa.join(&f.arquivo);
        }
    }
    fontes.sort_by_key(|f| std::cmp::Reverse(f.prioridade));
    Ok(fontes)
}

/// Um catálogo lido de uma fonte.
#[derive(Debug, Clone)]
pub struct Lido {
    pub fonte: Fonte,
    pub indice: Indice,
    /// Veio da cópia guardada porque o arquivo da fonte não existe agora.
    pub do_cache: bool,
}

fn caminho_cache(casa: &Path, fonte: &Fonte) -> PathBuf {
    casa.join(PASTA_CACHE).join(format!("{}.json", fonte.nome))
}

fn gravar_atomico(destino: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tmp = destino.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, destino)
}

/// Lê o catálogo de uma fonte: o arquivo da fonte se existir (e guarda a cópia), senão a
/// cópia. Os dois caminhos passam pela mesma conferência. Se o arquivo existe mas não
/// passa, é erro: a cópia velha não esconde um catálogo adulterado.
pub fn abrir(casa: &Path, fonte: &Fonte, confianca: &Confianca) -> Result<Lido, String> {
    let cache = caminho_cache(casa, fonte);
    let (arquivo, do_cache) = if fonte.arquivo.exists() {
        (fonte.arquivo.as_path(), false)
    } else if cache.exists() {
        (cache.as_path(), true)
    } else {
        return Err(format!(
            "fonte {}: {} não existe e não há cópia guardada",
            fonte.nome,
            fonte.arquivo.display()
        ));
    };
    std::fs::create_dir_all(casa.join(PASTA_CACHE))
        .map_err(|e| format!("fonte {}: {e}", fonte.nome))?;
    let mut vistos = Vistos::do_arquivo(
        &casa
            .join(PASTA_CACHE)
            .join(format!("{}.vistos.json", fonte.nome)),
    );
    let bytes =
        verificar_arquivo(arquivo, NOME_ASSINATURA, confianca, &mut vistos).map_err(|e| {
            let origem = if do_cache { " (cópia guardada)" } else { "" };
            format!(
                "fonte {}{origem}: assinatura do catálogo inválida: {e}",
                fonte.nome
            )
        })?;
    let indice = ler_indice(&bytes).map_err(|e| format!("fonte {}: {e}", fonte.nome))?;
    if !do_cache {
        // Guarda exatamente os bytes conferidos, e a assinatura junto.
        let assinatura = std::fs::read(caminho_assinatura(arquivo))
            .map_err(|e| format!("fonte {}: {e}", fonte.nome))?;
        gravar_atomico(&caminho_assinatura(&cache), &assinatura)
            .and_then(|_| gravar_atomico(&cache, &bytes))
            .map_err(|e| format!("fonte {}: não consegui guardar a cópia: {e}", fonte.nome))?;
    }
    Ok(Lido {
        fonte: fonte.clone(),
        indice,
        do_cache,
    })
}

/// O mod `nome` na fonte de maior prioridade que o tem (`lidos` em ordem de prioridade).
pub fn escolher<'a>(lidos: &'a [Lido], nome: &str) -> Option<(&'a Fonte, &'a EntradaCatalogo)> {
    lidos.iter().find_map(|l| {
        l.indice
            .mods
            .iter()
            .find(|e| e.nome == nome)
            .map(|e| (&l.fonte, e))
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_assinatura::{assinar_arquivo, Chave};

    fn indice(nome_mod: &str) -> String {
        serde_json::json!({
            "versao": 1,
            "mods": [{
                "nome": nome_mod,
                "versao": 1,
                "permissoes": crate::pacote::Permissoes::default(),
                "arquivos": [{
                    "caminho": "mod.toml",
                    "url": "https://exemplo.test/mod.toml",
                    "sha256": "0".repeat(64)
                }]
            }]
        })
        .to_string()
    }

    fn catalogo(casa: &Path, arquivo: &str, nome_mod: &str, versao: u64, chave: &Chave) {
        let p = casa.join(arquivo);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, indice(nome_mod)).unwrap();
        assinar_arquivo(&p, NOME_ASSINATURA, versao, chave).unwrap();
    }

    fn fontes_toml(casa: &Path, texto: &str) {
        std::fs::write(casa.join(ARQUIVO_FONTES), texto).unwrap();
    }

    #[test]
    fn sem_arquivo_nao_ha_fontes_e_ordem_e_por_prioridade() {
        let t = tempfile::tempdir().unwrap();
        assert!(ler_fontes(t.path()).unwrap().is_empty());
        fontes_toml(
            t.path(),
            "[[fonte]]\nnome = \"comunidade\"\narquivo = \"c.json\"\ntipo = \"comunitaria\"\n\
             [[fonte]]\nnome = \"oficial\"\narquivo = \"o.json\"\nprioridade = 10\n",
        );
        let f = ler_fontes(t.path()).unwrap();
        assert_eq!(f[0].nome, "oficial");
        assert!(f[0].pode_instalar());
        assert!(!f[1].pode_instalar());
        assert_eq!(f[1].arquivo, t.path().join("c.json"));
    }

    #[test]
    fn campo_desconhecido_nome_ruim_ou_repetido_recusam() {
        let t = tempfile::tempdir().unwrap();
        fontes_toml(
            t.path(),
            "[[fonte]]\nnome = \"a\"\narquivo = \"a\"\ninstala = true\n",
        );
        assert!(ler_fontes(t.path()).is_err());
        fontes_toml(t.path(), "[[fonte]]\nnome = \"../a\"\narquivo = \"a\"\n");
        assert!(ler_fontes(t.path()).is_err());
        fontes_toml(
            t.path(),
            "[[fonte]]\nnome = \"a\"\narquivo = \"a\"\n[[fonte]]\nnome = \"a\"\narquivo = \"b\"\n",
        );
        assert!(ler_fontes(t.path()).unwrap_err().contains("repetida"));
    }

    #[test]
    fn cache_passa_pela_mesma_checagem() {
        let t = tempfile::tempdir().unwrap();
        let casa = t.path();
        let k = Chave::gerar();
        let conf = Confianca::nova([k.publica_hex()]);
        catalogo(casa, "o.json", "resumo", 2, &k);
        let fonte = Fonte {
            nome: "oficial".into(),
            arquivo: casa.join("o.json"),
            prioridade: 0,
            tipo: TipoFonte::Confiavel,
        };
        let lido = abrir(casa, &fonte, &conf).unwrap();
        assert!(!lido.do_cache);

        // A fonte sumiu: usa a cópia, conferida.
        std::fs::remove_file(casa.join("o.json")).unwrap();
        let lido = abrir(casa, &fonte, &conf).unwrap();
        assert!(lido.do_cache);
        assert_eq!(lido.indice.mods[0].nome, "resumo");

        // Cópia adulterada é recusada, como um arquivo novo adulterado.
        let cache = casa.join(PASTA_CACHE).join("oficial.json");
        std::fs::write(&cache, indice("outro")).unwrap();
        let erro = abrir(casa, &fonte, &conf).unwrap_err();
        assert!(erro.contains("cópia guardada"), "{erro}");

        // Chave desconhecida também é recusada no cache.
        let outra = Confianca::nova([Chave::gerar().publica_hex()]);
        assert!(abrir(casa, &fonte, &outra).is_err());
    }

    #[test]
    fn versao_mais_velha_e_recusada_depois_da_nova() {
        let t = tempfile::tempdir().unwrap();
        let casa = t.path();
        let k = Chave::gerar();
        let conf = Confianca::nova([k.publica_hex()]);
        let fonte = Fonte {
            nome: "oficial".into(),
            arquivo: casa.join("o.json"),
            prioridade: 0,
            tipo: TipoFonte::Confiavel,
        };
        catalogo(casa, "o.json", "resumo", 3, &k);
        abrir(casa, &fonte, &conf).unwrap();
        catalogo(casa, "o.json", "resumo", 2, &k);
        let erro = abrir(casa, &fonte, &conf).unwrap_err();
        assert!(erro.contains("anterior"), "{erro}");
    }

    #[test]
    fn arquivo_adulterado_nao_cai_para_o_cache() {
        let t = tempfile::tempdir().unwrap();
        let casa = t.path();
        let k = Chave::gerar();
        let conf = Confianca::nova([k.publica_hex()]);
        let fonte = Fonte {
            nome: "oficial".into(),
            arquivo: casa.join("o.json"),
            prioridade: 0,
            tipo: TipoFonte::Confiavel,
        };
        catalogo(casa, "o.json", "resumo", 1, &k);
        abrir(casa, &fonte, &conf).unwrap();
        std::fs::write(casa.join("o.json"), indice("outro")).unwrap();
        assert!(abrir(casa, &fonte, &conf).is_err());
    }

    #[test]
    fn escolher_pega_a_fonte_de_maior_prioridade() {
        let mut idx: Indice = serde_json::from_str(&indice("resumo")).unwrap();
        let lido = |nome: &str, tipo, i: Indice| Lido {
            fonte: Fonte {
                nome: nome.into(),
                arquivo: PathBuf::from("x"),
                prioridade: 0,
                tipo,
            },
            indice: i,
            do_cache: false,
        };
        let lidos = vec![
            lido("comunidade", TipoFonte::Comunitaria, idx.clone()),
            lido("oficial", TipoFonte::Confiavel, idx.clone()),
        ];
        assert_eq!(escolher(&lidos, "resumo").unwrap().0.nome, "comunidade");
        idx.mods.clear();
        assert!(escolher(&[lido("oficial", TipoFonte::Confiavel, idx)], "resumo").is_none());
    }
}
