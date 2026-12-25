//! F52.1/F52.7 ao vivo: o [`Aprendizado`] da F52 guardado por bot em `<pasta>/<bot>-<hash>.json`
//! (nome limpo mais 8 hex do SHA-256, para não colidir nem sair da pasta). Ao fim de cada
//! execução o laço chama [`aprender_e_guardar`]; com `ZYLOS_F52_FATOS=1` o começo da execução
//! lê o bloco de fatos com [`carregar`]. A escrita é atômica (`.tmp` + `rename`) e uma trava
//! serializa carregar → aprender → guardar no processo. Nada aqui derruba a execução: arquivo
//! ausente ou corrompido vira o padrão e erro ao guardar só avisa no log. Ideias do
//! TokenEconomizer (Microsoft, MIT); nada copiado.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use sha2::{Digest, Sha256};

use crate::f52_fatos::{Estado, Fatos};
use crate::f52_sombra::{Aprendizado, Passo52};
use crate::tipos::Execucao;

/// F39.62: o grafo bitemporal de fatos do bot, ao lado do aprendizado (`.grafo.db` no lugar
/// do `.json`).
pub fn caminho_grafo(pasta: &Path, bot: &str) -> PathBuf {
    caminho(pasta, bot).with_extension("grafo.db")
}

/// Espelha os fatos da F52 no grafo: ativos viram afirmações (repetir não duplica), aposentados
/// e esquecidos viram retratações. Assim dá para perguntar o que valia num instante passado.
/// Erro só avisa no log; `ZYLOS_F39_GRAFO=0` desliga.
fn espelhar(caminho: &Path, bot: &str, fatos: &Fatos, origem: Option<&str>) {
    if std::env::var("ZYLOS_F39_GRAFO").is_ok_and(|v| v == "0") {
        return;
    }
    let mut g = match zylos_fatos::grafo::Grafo::abrir(caminho) {
        Ok(g) => g,
        Err(erro) => {
            tracing::warn!(%erro, bot, "grafo de fatos não abriu");
            return;
        }
    };
    let agora = chrono::Utc::now();
    let retratar = fatos
        .itens
        .values()
        .filter(|f| f.estado == Estado::Aposentado)
        .map(|f| f.chave.as_str())
        .chain(fatos.esquecidos.iter().map(String::as_str));
    for chave in retratar {
        if let Err(erro) = g.retratar(bot, chave, agora) {
            tracing::warn!(%erro, bot, "grafo de fatos: não retratou");
        }
    }
    for f in fatos.itens.values().filter(|f| f.estado == Estado::Ativo) {
        if let Err(erro) = g.afirmar(bot, &f.chave, &f.texto, None, agora, origem) {
            tracing::warn!(%erro, bot, "grafo de fatos: não afirmou");
        }
    }
}

async fn espelhar_fora(pasta: &Path, bot: &str, fatos: &Fatos, origem: Option<String>) {
    let (caminho, bot, fatos) = (caminho_grafo(pasta, bot), bot.to_string(), fatos.clone());
    let _ =
        tokio::task::spawn_blocking(move || espelhar(&caminho, &bot, &fatos, origem.as_deref()))
            .await;
}

/// F39.62: os fatos do bot que valem agora ou, com `as_of`, os que valiam naquele instante.
/// Sem grafo ainda, vazio.
pub async fn historico(
    pasta: &Path,
    bot: &str,
    as_of: Option<chrono::DateTime<chrono::Utc>>,
) -> Vec<zylos_fatos::grafo::Fato> {
    let caminho = caminho_grafo(pasta, bot);
    if !caminho.exists() {
        return Vec::new();
    }
    let bot = bot.to_string();
    tokio::task::spawn_blocking(move || {
        let lidos = zylos_fatos::grafo::Grafo::abrir(&caminho).and_then(|g| match as_of {
            Some(quando) => g.em(quando, Some(&bot)),
            None => g.ativos(Some(&bot)),
        });
        lidos.unwrap_or_else(|erro| {
            tracing::warn!(%erro, %bot, "grafo de fatos ilegível");
            Vec::new()
        })
    })
    .await
    .unwrap_or_else(|erro| {
        tracing::warn!(%erro, "leitura do grafo de fatos falhou");
        Vec::new()
    })
}

fn trava() -> &'static tokio::sync::Mutex<()> {
    static TRAVA: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    TRAVA.get_or_init(|| tokio::sync::Mutex::new(()))
}

/// O arquivo do bot: até 80 caracteres de `[A-Za-z0-9_-]` (o resto vira `_`), `-` e 8 hex do
/// SHA-256 do nome original.
pub fn caminho(pasta: &Path, bot: &str) -> PathBuf {
    let limpo: String = bot
        .chars()
        .take(80)
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let hash = hex::encode(Sha256::digest(bot.as_bytes()));
    pasta.join(format!("{limpo}-{}.json", &hash[..8]))
}

/// O aprendizado do bot; arquivo ausente ou inválido devolve o padrão (nunca falha).
pub async fn carregar(pasta: &Path, bot: &str) -> Aprendizado {
    let arq = caminho(pasta, bot);
    let Ok(texto) = tokio::fs::read_to_string(&arq).await else {
        return Aprendizado::default();
    };
    serde_json::from_str(&texto).unwrap_or_else(|erro| {
        tracing::warn!(%erro, bot, "aprendizado da F52 inválido; recomeça do zero");
        Aprendizado::default()
    })
}

/// Grava o aprendizado do bot com troca atômica. Insiste quando o Windows recusa a troca porque
/// outro programa está com o arquivo aberto; sem isso a execução ficava sem o que aprendeu.
pub async fn guardar(pasta: &Path, bot: &str, a: &Aprendizado) -> io::Result<()> {
    tokio::fs::create_dir_all(pasta).await?;
    let arq = caminho(pasta, bot);
    let bytes = serde_json::to_vec(a).map_err(io::Error::other)?;
    tokio::task::spawn_blocking(move || {
        zylos_pensar::escrita_segura::gravar_atomico(&arq, &bytes, 5)
    })
    .await
    .map_err(io::Error::other)?
    .map_err(io::Error::other)
}

/// Aprende uma execução para o bot dela e guarda, uma por vez no processo.
/// `ofertadas`: as que o modelo viu; `existentes`: as do registro (52.3 conta uso e falta de
/// uso de cada uma).
pub async fn aprender_e_guardar(
    pasta: &Path,
    e: &Execucao,
    ofertadas: &[String],
    existentes: &[String],
) -> Passo52 {
    let _g = trava().lock().await;
    let mut ap = carregar(pasta, &e.bot).await;
    let nova = !ap.vistas.contains(&e.id);
    let p = ap.aprender(e);
    if nova && !ofertadas.is_empty() {
        let usadas = e
            .passos
            .iter()
            .filter(|p| p.tipo == crate::TipoPasso::Ferramenta)
            .filter_map(|p| p.detalhe["nome"].as_str().map(String::from))
            .collect();
        ap.uso.registrar(ofertadas, existentes, &usadas);
    }
    if let Err(erro) = guardar(pasta, &e.bot, &ap).await {
        tracing::warn!(%erro, bot = %e.bot, "não guardou o aprendizado da F52");
    }
    espelhar_fora(pasta, &e.bot, &ap.fatos, Some(e.id.clone())).await;
    p
}

/// Esquece um fato por id (a chave nunca é reaprendida). Devolve se achou.
pub async fn esquecer(pasta: &Path, bot: &str, id: &str) -> io::Result<bool> {
    let _g = trava().lock().await;
    let mut ap = carregar(pasta, bot).await;
    if !ap.fatos.esquecer(id) {
        return Ok(false);
    }
    ap.detectores.remove(id);
    guardar(pasta, bot, &ap).await?;
    espelhar_fora(pasta, bot, &ap.fatos, None).await;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::f52_fatos::Estado;
    use crate::f52_sombra::tests::tropeco;

    fn ativos(a: &Aprendizado) -> usize {
        a.fatos
            .itens
            .values()
            .filter(|f| f.estado == Estado::Ativo)
            .count()
    }

    #[tokio::test]
    async fn ida_e_volta() {
        let d = tempfile::tempdir().unwrap();
        aprender_e_guardar(d.path(), &tropeco("e0", 0), &[], &[]).await;
        aprender_e_guardar(d.path(), &tropeco("e1", 1), &[], &[]).await;
        let a = carregar(d.path(), "b").await;
        assert_eq!((a.execucoes, a.vistas.len(), ativos(&a)), (2, 2, 0));
        assert_eq!(a.fatos.itens.len(), 1);
    }

    #[tokio::test]
    async fn arquivo_corrompido_vira_padrao() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(caminho(d.path(), "b"), "{não é json").unwrap();
        assert_eq!(carregar(d.path(), "b").await, Aprendizado::default());
    }

    #[test]
    fn caminho_fica_na_pasta_e_nao_colide() {
        let pasta = Path::new("/base");
        let p1 = caminho(pasta, "bot/../x");
        let p2 = caminho(pasta, "bot_.._x");
        assert_eq!(p1.parent(), Some(pasta));
        assert_ne!(p1, p2, "nomes que limpam igual têm hash diferente");
        let nome = p1.file_name().and_then(|n| n.to_str()).unwrap_or("");
        assert!(
            nome.starts_with("bot____x-") && nome.ends_with(".json"),
            "{nome}"
        );
    }

    #[tokio::test]
    async fn tres_tropecos_ativam_e_repetir_nao_muda() {
        let d = tempfile::tempdir().unwrap();
        let es: Vec<_> = (0..3).map(|i| tropeco(&format!("e{i}"), i)).collect();
        for e in &es {
            aprender_e_guardar(d.path(), e, &[], &[]).await;
        }
        let antes = carregar(d.path(), "b").await;
        assert_eq!(ativos(&antes), 1);
        assert_eq!(
            aprender_e_guardar(d.path(), &es[0], &[], &[]).await,
            Passo52::default()
        );
        assert_eq!(carregar(d.path(), "b").await, antes);
    }

    #[tokio::test]
    async fn grafo_guarda_o_que_valia_antes_de_esquecer() {
        use crate::f52_fatos::Fato;
        let d = tempfile::tempdir().unwrap();
        let mut fatos = Fatos::default();
        fatos.itens.insert(
            "k1".into(),
            Fato {
                id: "k1".into(),
                chave: "k1".into(),
                texto: "testes com cargo nextest".into(),
                estado: Estado::Ativo,
                alto_risco: false,
                confirmacoes: 1.0,
                contradicoes: 0.0,
                arquivos: Default::default(),
                execucoes_apoio: Default::default(),
                pertinentes: 1,
                evitou: 0,
            },
        );
        espelhar_fora(d.path(), "b", &fatos, Some("e1".into())).await;
        let vivos = historico(d.path(), "b", None).await;
        assert_eq!(vivos.len(), 1);
        assert_eq!(vivos[0].origem.as_deref(), Some("e1"));
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        let antes_de_esquecer = chrono::Utc::now();
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        fatos.esquecer("k1");
        espelhar_fora(d.path(), "b", &fatos, None).await;
        assert!(historico(d.path(), "b", None).await.is_empty());
        assert_eq!(
            historico(d.path(), "b", Some(antes_de_esquecer))
                .await
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn esquecido_nao_volta() {
        let d = tempfile::tempdir().unwrap();
        for i in 0..3 {
            aprender_e_guardar(d.path(), &tropeco(&format!("e{i}"), i), &[], &[]).await;
        }
        let id = carregar(d.path(), "b")
            .await
            .fatos
            .itens
            .keys()
            .next()
            .cloned()
            .unwrap();
        assert!(esquecer(d.path(), "b", &id).await.unwrap());
        assert!(!esquecer(d.path(), "b", &id).await.unwrap());
        for i in 3..7 {
            aprender_e_guardar(d.path(), &tropeco(&format!("e{i}"), i), &[], &[]).await;
        }
        let a = carregar(d.path(), "b").await;
        assert!(a.fatos.itens.is_empty() && a.fatos.bloco().is_none());
        assert!(!a.detectores.contains_key(&id));
    }
}
