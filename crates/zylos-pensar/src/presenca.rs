//! Presença das políticas: um campo que some não pode virar silêncio.
//!
//! `campos` diz quais campos obrigatórios estão no arquivo; `conferir` compara
//! com o registro em `<casa>/presenca-politicas.json` e recusa campo que sumiu;
//! `aceitar` regrava o registro com o que o arquivo tem agora.
//! Além dos campos, cada item de `aprovacao.negar`/`aprovacao.sempre` e cada
//! regra `negar` da política vira um campo próprio, para item que some ser
//! recusado mesmo com a lista ou a regra ainda presente.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;

/// O tipo de arquivo cuja presença é conferida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    /// Um `politicas.toml` de camada.
    Politica,
    /// O `bot.toml` de um bot.
    Bot,
}

/// Erro de presença.
#[derive(Debug)]
pub enum ErroPresenca {
    /// O arquivo não pôde ser lido.
    Leitura { arquivo: String, erro: String },
    /// O registro não pôde ser lido ou não é um mapa caminho → campos.
    Registro { erro: String },
    /// Um campo registrado sumiu do arquivo.
    Sumiu {
        arquivo: String,
        campos: Vec<String>,
    },
    /// O registro não pôde ser gravado.
    Gravacao { erro: String },
}

impl std::fmt::Display for ErroPresenca {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErroPresenca::Leitura { arquivo, erro } => {
                write!(f, "não li {arquivo}: {erro}")
            }
            ErroPresenca::Registro { erro } => write!(f, "registro de presença ilegível: {erro}"),
            ErroPresenca::Sumiu { arquivo, campos } => write!(
                f,
                "{arquivo}: campo(s) sumiram: {}. Rode `zylos-cli politicas aceitar` (com `--bot NOME`, se for de um bot) para aceitar o novo estado",
                campos.join(", ")
            ),
            ErroPresenca::Gravacao { erro } => {
                write!(f, "não gravei o registro de presença: {erro}")
            }
        }
    }
}

impl std::error::Error for ErroPresenca {}

/// Nome do registro dentro da casa do zylos.
pub const ARQUIVO: &str = "presenca-politicas.json";

/// Trava de processo: ler e gravar o registro é uma operação só.
static TRAVA: Mutex<()> = Mutex::new(());

/// Quais campos obrigatórios estão no texto, conforme o tipo.
pub fn campos(texto: &str, tipo: Tipo) -> Result<BTreeSet<String>, String> {
    let valor: toml::Value = toml::from_str(texto).map_err(|e| format!("TOML inválido: {e}"))?;
    let mut saida = BTreeSet::new();
    match tipo {
        Tipo::Politica => {
            let regras = valor
                .get("regra")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            if !regras.is_empty() {
                saida.insert("regra".to_string());
            }
            for r in &regras {
                if r.get("efeito")
                    .and_then(|v| v.as_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("negar"))
                {
                    saida.insert("regra.negar".to_string());
                    if let Some(ferramenta) = r.get("ferramenta").and_then(|v| v.as_str()) {
                        saida.insert(format!("regra.negar:{ferramenta}"));
                    }
                }
            }
        }
        Tipo::Bot => {
            let aprovacao = valor.get("aprovacao");
            if aprovacao.is_some() {
                saida.insert("aprovacao".to_string());
            }
            for chave in ["negar", "sempre", "modo", "prazo_minutos"] {
                if aprovacao.is_some_and(|a| a.get(chave).is_some()) {
                    saida.insert(format!("aprovacao.{chave}"));
                }
            }
            for chave in ["negar", "sempre"] {
                if let Some(itens) = aprovacao
                    .and_then(|a| a.get(chave))
                    .and_then(|v| v.as_array())
                {
                    for item in itens {
                        if let Some(texto) = item.as_str() {
                            saida.insert(format!("aprovacao.{chave}:{texto}"));
                        }
                    }
                }
            }
        }
    }
    Ok(saida)
}

/// Lê o arquivo; ausente é nenhum campo.
fn ler_campos(arquivo: &Path, tipo: Tipo) -> Result<BTreeSet<String>, ErroPresenca> {
    match std::fs::read_to_string(arquivo) {
        Ok(texto) => campos(&texto, tipo).map_err(|erro| ErroPresenca::Leitura {
            arquivo: arquivo.display().to_string(),
            erro,
        }),
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(erro) => Err(ErroPresenca::Leitura {
            arquivo: arquivo.display().to_string(),
            erro: erro.to_string(),
        }),
    }
}

/// O registro: mapa caminho → campos presentes.
type Registro = std::collections::BTreeMap<String, BTreeSet<String>>;

fn ler_registro(registro: &Path) -> Result<Registro, ErroPresenca> {
    match std::fs::read_to_string(registro) {
        Ok(texto) => serde_json::from_str(&texto).map_err(|erro| ErroPresenca::Registro {
            erro: erro.to_string(),
        }),
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(Registro::new()),
        Err(erro) => Err(ErroPresenca::Registro {
            erro: erro.to_string(),
        }),
    }
}

fn gravar_registro(registro: &Path, mapa: &Registro) -> Result<(), ErroPresenca> {
    let texto = serde_json::to_string_pretty(mapa).map_err(|erro| ErroPresenca::Gravacao {
        erro: erro.to_string(),
    })?;
    crate::escrita_segura::gravar_atomico(registro, texto.as_bytes(), 3).map_err(|erro| {
        ErroPresenca::Gravacao {
            erro: erro.to_string(),
        }
    })
}

/// Confere o arquivo contra o registro: campo registrado que sumiu é erro;
/// campo novo entra no registro. Nunca tira campo do registro sozinho.
pub fn conferir(registro: &Path, arquivo: &Path, tipo: Tipo) -> Result<(), ErroPresenca> {
    let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    let atuais = ler_campos(arquivo, tipo)?;
    let mut mapa = ler_registro(registro)?;
    let chave = arquivo.display().to_string();
    let registrados = mapa.get(&chave).cloned().unwrap_or_default();
    let sumiram: Vec<String> = registrados.difference(&atuais).cloned().collect();
    if !sumiram.is_empty() {
        return Err(ErroPresenca::Sumiu {
            arquivo: chave,
            campos: sumiram,
        });
    }
    let novo = registrados.union(&atuais).cloned().collect::<BTreeSet<_>>();
    if novo != registrados {
        mapa.insert(chave, novo);
        gravar_registro(registro, &mapa)?;
    }
    Ok(())
}

/// Regrava o registro com os campos do arquivo como estão agora.
pub fn aceitar(registro: &Path, arquivo: &Path, tipo: Tipo) -> Result<(), ErroPresenca> {
    let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    let atuais = ler_campos(arquivo, tipo)?;
    let mut mapa = ler_registro(registro)?;
    let chave = arquivo.display().to_string();
    if mapa.get(&chave) != Some(&atuais) {
        mapa.insert(chave, atuais);
        gravar_registro(registro, &mapa)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    static CONTADOR: AtomicU32 = AtomicU32::new(0);

    fn pasta_temporaria() -> PathBuf {
        let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
        let pasta =
            std::env::temp_dir().join(format!("zylos-presenca-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    fn escrever(caminho: &Path, texto: &str) {
        std::fs::write(caminho, texto).unwrap();
    }

    #[test]
    fn apagar_arquivo_registrado_e_recusado() {
        let pasta = pasta_temporaria();
        let registro = pasta.join("presenca-politicas.json");
        let arquivo = pasta.join("politicas.toml");
        escrever(
            &arquivo,
            "[[regra]]\nferramenta = \"x\"\nefeito = \"negar\"\n",
        );
        conferir(&registro, &arquivo, Tipo::Politica).unwrap();
        std::fs::remove_file(&arquivo).unwrap();
        let erro = conferir(&registro, &arquivo, Tipo::Politica).unwrap_err();
        assert!(matches!(erro, ErroPresenca::Sumiu { .. }));
        assert!(erro.to_string().contains("zylos-cli politicas aceitar"));
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn tirar_negar_do_bot_e_recusado_e_aceitar_libera() {
        let pasta = pasta_temporaria();
        let registro = pasta.join("presenca-politicas.json");
        let arquivo = pasta.join("bot.toml");
        escrever(&arquivo, "[aprovacao]\nnegar = [\"x\"]\n");
        conferir(&registro, &arquivo, Tipo::Bot).unwrap();
        escrever(&arquivo, "[aprovacao]\n");
        assert!(matches!(
            conferir(&registro, &arquivo, Tipo::Bot),
            Err(ErroPresenca::Sumiu { .. })
        ));
        aceitar(&registro, &arquivo, Tipo::Bot).unwrap();
        conferir(&registro, &arquivo, Tipo::Bot).unwrap();
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn tirar_item_de_negar_e_recusado() {
        let pasta = pasta_temporaria();
        let registro = pasta.join("presenca-politicas.json");
        let arquivo = pasta.join("bot.toml");
        escrever(&arquivo, "[aprovacao]\nnegar = [\"x\"]\n");
        conferir(&registro, &arquivo, Tipo::Bot).unwrap();
        escrever(&arquivo, "[aprovacao]\nnegar = []\n");
        let erro = conferir(&registro, &arquivo, Tipo::Bot).unwrap_err();
        assert!(matches!(erro, ErroPresenca::Sumiu { .. }));
        assert!(erro.to_string().contains("aprovacao.negar:x"));
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn tirar_um_item_de_negar_e_recusado() {
        let pasta = pasta_temporaria();
        let registro = pasta.join("presenca-politicas.json");
        let arquivo = pasta.join("bot.toml");
        escrever(&arquivo, "[aprovacao]\nnegar = [\"x\", \"y\"]\n");
        conferir(&registro, &arquivo, Tipo::Bot).unwrap();
        escrever(&arquivo, "[aprovacao]\nnegar = [\"x\"]\n");
        let erro = conferir(&registro, &arquivo, Tipo::Bot).unwrap_err();
        assert!(matches!(erro, ErroPresenca::Sumiu { .. }));
        assert!(erro.to_string().contains("aprovacao.negar:y"));
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn tirar_uma_regra_negar_e_recusado_e_aceitar_libera() {
        let pasta = pasta_temporaria();
        let registro = pasta.join("presenca-politicas.json");
        let arquivo = pasta.join("politicas.toml");
        escrever(
 &arquivo,
 "[[regra]]\nferramenta = \"a\"\nefeito = \"negar\"\n[[regra]]\nferramenta = \"b\"\nefeito = \"negar\"\n",
 );
        conferir(&registro, &arquivo, Tipo::Politica).unwrap();
        escrever(
            &arquivo,
            "[[regra]]\nferramenta = \"a\"\nefeito = \"negar\"\n",
        );
        let erro = conferir(&registro, &arquivo, Tipo::Politica).unwrap_err();
        assert!(matches!(erro, ErroPresenca::Sumiu { .. }));
        assert!(erro.to_string().contains("regra.negar:b"));
        aceitar(&registro, &arquivo, Tipo::Politica).unwrap();
        conferir(&registro, &arquivo, Tipo::Politica).unwrap();
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn campo_novo_entra_no_registro() {
        let pasta = pasta_temporaria();
        let registro = pasta.join("presenca-politicas.json");
        let arquivo = pasta.join("bot.toml");
        escrever(&arquivo, "[aprovacao]\nnegar = []\n");
        conferir(&registro, &arquivo, Tipo::Bot).unwrap();
        escrever(&arquivo, "[aprovacao]\nnegar = []\nmodo = \"sempre\"\n");
        conferir(&registro, &arquivo, Tipo::Bot).unwrap();
        let mapa: Registro =
            serde_json::from_str(&std::fs::read_to_string(&registro).unwrap()).unwrap();
        let campos = mapa.get(&arquivo.display().to_string()).unwrap();
        assert!(campos.contains("aprovacao.modo"));
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn registro_estragado_e_erro() {
        let pasta = pasta_temporaria();
        let registro = pasta.join("presenca-politicas.json");
        let arquivo = pasta.join("bot.toml");
        escrever(&registro, "não é json");
        escrever(&arquivo, "[aprovacao]\n");
        assert!(matches!(
            conferir(&registro, &arquivo, Tipo::Bot),
            Err(ErroPresenca::Registro { .. })
        ));
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn arquivo_que_nunca_existiu_passa() {
        let pasta = pasta_temporaria();
        let registro = pasta.join("presenca-politicas.json");
        let arquivo = pasta.join("politicas.toml");
        conferir(&registro, &arquivo, Tipo::Politica).unwrap();
        assert!(!registro.exists());
        std::fs::remove_dir_all(&pasta).unwrap();
    }
}
