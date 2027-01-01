//! Presença das políticas: um campo que some não pode virar silêncio.
//!
//! `campos` diz quais campos obrigatórios estão no arquivo; `conferir` compara
//! com o registro em `<casa>/presenca-politicas.json` e recusa campo que sumiu;
//! `aceitar` regrava o registro com o que o arquivo tem agora.
//! Além dos campos, cada item de `aprovacao.negar`/`aprovacao.sempre` e cada
//! regra `negar` da política vira um campo próprio, para item que some ser
//! recusado mesmo com a lista ou a regra ainda presente.
//! O mesmo vale para as regras `perguntar` e para o modo de aprovação, que tem um campo por
//! degrau de rigor. Permissão (`aprovacao.nunca`, regra `permitir`) é o contrário: pode sair
//! calada, mas não pode aparecer calada num arquivo já visto.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;

use crate::permissoes::ModoPermissao;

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
    /// Uma permissão nova apareceu num arquivo já visto.
    Afrouxou {
        arquivo: String,
        campos: Vec<String>,
    },
    /// O registro não pôde ser gravado.
    Gravacao { erro: String },
}

/// Frase simples para um campo, para a pessoa ler na tela.
pub fn legivel(campo: &str) -> String {
    if let Some(x) = campo.strip_prefix("aprovacao.nunca:") {
        return format!("{x} passa a rodar sem perguntar");
    }
    if let Some(x) = campo.strip_prefix("regra.permitir:") {
        return format!("{x} passa a ser permitida pela política");
    }
    if let Some(x) = campo.strip_prefix("aprovacao.negar:") {
        return format!("{x} deixou de ser proibida");
    }
    if let Some(x) = campo.strip_prefix("regra.negar:") {
        return format!("{x} deixou de ser proibida");
    }
    if let Some(x) = campo.strip_prefix("aprovacao.sempre:") {
        return format!("{x} deixou de pedir o seu sim");
    }
    if let Some(x) = campo.strip_prefix("regra.perguntar:") {
        return format!("{x} deixou de pedir o seu sim");
    }
    if campo.starts_with("aprovacao.modo>=") {
        return "o modo de aprovação ficou mais solto".to_string();
    }
    format!("a proteção `{campo}` sumiu")
}

/// Os campos para a pessoa ler; os degraus do modo viram uma frase só.
fn legiveis(campos: &[String]) -> String {
    let (modo, mut resto): (Vec<_>, Vec<_>) = campos
        .iter()
        .map(String::as_str)
        .partition(|c| c.starts_with("aprovacao.modo>="));
    if !modo.is_empty() {
        resto.push("o modo de aprovação ficou mais solto");
    }
    resto.join(", ")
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
                "{arquivo}: proteção que existia sumiu: {}. Se foi você quem mudou, rode `zylos-cli politicas aceitar` (com `--bot NOME`, se for de um bot) para aceitar o novo estado",
                legiveis(campos)
            ),
            ErroPresenca::Afrouxou { arquivo, campos } => write!(
                f,
                "{arquivo}: apareceu permissão nova: {}. Se foi você quem mudou, rode `zylos-cli politicas aceitar` (com `--bot NOME`, se for de um bot) para aceitar o novo estado",
                legiveis(campos)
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

/// Marca, no registro, de que as permissões deste arquivo já foram vistas uma vez. Registro
/// de versão antiga não a tem: as permissões de então entram sem erro.
const PERMISSOES_VISTAS: &str = "permissoes.vistas";

/// Quanto o modo de aprovação segura, do mais solto (0) ao mais rígido.
fn rigor(modo: ModoPermissao) -> u8 {
    match modo {
        ModoPermissao::Automatico => 0,
        outro => outro.restricao() + 1,
    }
}

/// O campo é uma permissão (o que roda sem perguntar)?
fn eh_permissao(campo: &str) -> bool {
    campo.starts_with("aprovacao.nunca:") || campo.starts_with("regra.permitir:")
}

/// Os textos de uma lista da tabela.
fn textos<'a>(tabela: Option<&'a toml::Value>, chave: &str) -> Vec<&'a str> {
    tabela
        .and_then(|t| t.get(chave))
        .and_then(|v| v.as_array())
        .map(|itens| itens.iter().filter_map(|i| i.as_str()).collect())
        .unwrap_or_default()
}

/// Quais campos conferidos estão no texto, conforme o tipo: os que não podem sumir e as
/// permissões, que não podem aparecer caladas.
pub fn campos(texto: &str, tipo: Tipo) -> Result<BTreeSet<String>, String> {
    let valor: toml::Value = toml::from_str(texto).map_err(|e| format!("TOML inválido: {e}"))?;
    let mut saida = BTreeSet::new();
    match tipo {
        Tipo::Politica => {
            for r in valor
                .get("regra")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
            {
                saida.insert("regra".to_string());
                let efeito = r
                    .get("efeito")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_lowercase();
                if !matches!(efeito.as_str(), "negar" | "perguntar" | "permitir") {
                    continue;
                }
                if efeito == "negar" {
                    saida.insert("regra.negar".to_string());
                }
                if let Some(ferramenta) = r.get("ferramenta").and_then(|v| v.as_str()) {
                    saida.insert(format!("regra.{efeito}:{ferramenta}"));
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
            for chave in ["negar", "sempre", "nunca"] {
                for texto in textos(aprovacao, chave) {
                    saida.insert(format!("aprovacao.{chave}:{texto}"));
                }
            }
            // Um campo por degrau: modo mais solto perde degraus e cai no "sumiu".
            let modo = aprovacao
                .and_then(|a| a.get("modo"))
                .and_then(|m| m.as_str())
                .and_then(ModoPermissao::parse)
                .unwrap_or_default();
            for n in 1..=rigor(modo) {
                saida.insert(format!("aprovacao.modo>={n}"));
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

/// O que mudou entre o registro e o arquivo: campos que sumiram e permissões novas.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Mudancas {
    pub sumiram: Vec<String>,
    pub novas: Vec<String>,
}

/// Compara os campos registrados com os atuais, sem tocar no registro.
fn comparar(registrados: &BTreeSet<String>, atuais: &BTreeSet<String>) -> Mudancas {
    let segue = |campo: &String| {
        campo == PERMISSOES_VISTAS
            || eh_permissao(campo) // tirar permissão só aperta
            || atuais.contains(campo)
            || campo
                .strip_prefix("regra.perguntar:")
                .is_some_and(|f| atuais.contains(&format!("regra.negar:{f}")))
    };
    let sumiram: Vec<String> = registrados.iter().filter(|c| !segue(c)).cloned().collect();
    let novas = if registrados.contains(PERMISSOES_VISTAS) {
        atuais
            .difference(registrados)
            .filter(|c| eh_permissao(c))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    Mudancas { sumiram, novas }
}

/// Confere o arquivo contra o registro: campo registrado que sumiu é erro, e permissão nova
/// num arquivo já visto também. O resto que for novo entra no registro. Nunca tira campo do
/// registro sozinho.
pub fn conferir(registro: &Path, arquivo: &Path, tipo: Tipo) -> Result<(), ErroPresenca> {
    let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    let atuais = ler_campos(arquivo, tipo)?;
    let mut mapa = ler_registro(registro)?;
    let chave = arquivo.display().to_string();
    let registrados = mapa.get(&chave).cloned().unwrap_or_default();
    let mudancas = comparar(&registrados, &atuais);
    if !mudancas.sumiram.is_empty() {
        return Err(ErroPresenca::Sumiu {
            arquivo: chave,
            campos: mudancas.sumiram,
        });
    }
    if !mudancas.novas.is_empty() {
        return Err(ErroPresenca::Afrouxou {
            arquivo: chave,
            campos: mudancas.novas,
        });
    }
    let mut novo = registrados.clone();
    novo.extend(atuais);
    if arquivo.exists() {
        novo.insert(PERMISSOES_VISTAS.to_string());
    }
    if novo != registrados {
        mapa.insert(chave, novo);
        gravar_registro(registro, &mapa)?;
    }
    Ok(())
}

/// Compara o texto dado com o registro, sem gravar nada.
pub fn mudancas(
    registro: &Path,
    texto: &str,
    arquivo: &Path,
    tipo: Tipo,
) -> Result<Mudancas, ErroPresenca> {
    let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    let atuais = campos(texto, tipo).map_err(|erro| ErroPresenca::Leitura {
        arquivo: arquivo.display().to_string(),
        erro,
    })?;
    let mapa = ler_registro(registro)?;
    let chave = arquivo.display().to_string();
    let registrados = mapa.get(&chave).cloned().unwrap_or_default();
    Ok(comparar(&registrados, &atuais))
}

/// Grava no registro os campos do texto dado. `None` é arquivo ausente: nenhum campo.
pub fn aceitar_texto(
    registro: &Path,
    arquivo: &Path,
    texto: Option<&str>,
    tipo: Tipo,
) -> Result<(), ErroPresenca> {
    let _trava = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    let mut atuais = match texto {
        Some(texto) => campos(texto, tipo).map_err(|erro| ErroPresenca::Leitura {
            arquivo: arquivo.display().to_string(),
            erro,
        })?,
        None => BTreeSet::new(),
    };
    if texto.is_some() {
        atuais.insert(PERMISSOES_VISTAS.to_string());
    }
    let mut mapa = ler_registro(registro)?;
    let chave = arquivo.display().to_string();
    if mapa.get(&chave).cloned().unwrap_or_default() != atuais {
        mapa.insert(chave, atuais);
        gravar_registro(registro, &mapa)?;
    }
    Ok(())
}

/// Regrava o registro com os campos do arquivo como estão agora.
pub fn aceitar(registro: &Path, arquivo: &Path, tipo: Tipo) -> Result<(), ErroPresenca> {
    let texto = match std::fs::read_to_string(arquivo) {
        Ok(texto) => Some(texto),
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => None,
        Err(erro) => {
            return Err(ErroPresenca::Leitura {
                arquivo: arquivo.display().to_string(),
                erro: erro.to_string(),
            })
        }
    };
    aceitar_texto(registro, arquivo, texto.as_deref(), tipo)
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
    fn afrouxar_e_recusado_e_apertar_passa() {
        let regra =
            |efeito: &str| format!("[[regra]]\nferramenta = \"x\"\nefeito = \"{efeito}\"\n");
        let modo = |m: &str| format!("[aprovacao]\nmodo = \"{m}\"\n");
        let nunca = |l: &str| format!("[aprovacao]\nnunca = [{l}]\n");
        // (tipo, antes, depois, trecho do erro ou vazio se passa)
        let casos = [
            (
                Tipo::Politica,
                regra("perguntar"),
                regra("permitir"),
                "regra.perguntar:x",
            ),
            (Tipo::Politica, regra("perguntar"), regra("negar"), ""),
            (
                Tipo::Politica,
                "# nada\n".into(),
                regra("permitir"),
                "permissão nova: regra.permitir:x",
            ),
            (Tipo::Politica, regra("permitir"), regra("perguntar"), ""),
            (
                Tipo::Bot,
                modo("manual"),
                modo("aceitar_edicoes"),
                "o modo de aprovação ficou mais solto",
            ),
            (
                Tipo::Bot,
                "[aprovacao]\n".into(),
                modo("automatico"),
                "o modo de aprovação ficou mais solto",
            ),
            (
                Tipo::Bot,
                modo("Plan"),
                modo("manual"),
                "o modo de aprovação ficou mais solto",
            ),
            (Tipo::Bot, modo("automatico"), modo("plano"), ""),
            (
                Tipo::Bot,
                nunca(""),
                nunca("\"x\""),
                "permissão nova: aprovacao.nunca:x",
            ),
            (Tipo::Bot, nunca("\"x\""), nunca(""), ""),
        ];
        for (tipo, antes, depois, trecho) in casos {
            let pasta = pasta_temporaria();
            let registro = pasta.join(ARQUIVO);
            let arquivo = pasta.join("a.toml");
            escrever(&arquivo, &antes);
            conferir(&registro, &arquivo, tipo).unwrap();
            escrever(&arquivo, &depois);
            let r = conferir(&registro, &arquivo, tipo);
            if trecho.is_empty() {
                assert!(r.is_ok(), "{antes} -> {depois}: {r:?}");
            } else {
                let e = r.expect_err(&format!("{antes} -> {depois}")).to_string();
                assert!(e.contains(trecho), "{e}");
                aceitar(&registro, &arquivo, tipo).unwrap();
            }
            conferir(&registro, &arquivo, tipo).unwrap();
            std::fs::remove_dir_all(&pasta).unwrap();
        }
    }

    #[test]
    fn registro_antigo_recebe_as_permissoes_sem_erro() {
        let pasta = pasta_temporaria();
        let registro = pasta.join(ARQUIVO);
        let arquivo = pasta.join("bot.toml");
        escrever(&arquivo, "[aprovacao]\nnunca = [\"x\"]\n");
        let antigo = serde_json::json!({ arquivo.display().to_string(): ["aprovacao"] });
        escrever(&registro, &antigo.to_string());
        conferir(&registro, &arquivo, Tipo::Bot).unwrap();
        escrever(&arquivo, "[aprovacao]\nnunca = [\"x\", \"y\"]\n");
        assert!(conferir(&registro, &arquivo, Tipo::Bot).is_err());
        std::fs::remove_dir_all(&pasta).unwrap();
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
