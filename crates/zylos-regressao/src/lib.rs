//! Falha real vira teste de regressão hermético (item 34.2 do `docs/PLANO-100.md`).
//!
//! Ideia do Tracely (MIT): uma execução que deu errado é gravada com tudo o que veio de fora
//! (as respostas do modelo, as saídas das ferramentas e as decisões das pessoas) e vira um
//! **caso**. Repetir o caso roda o código de verdade do zylos (o laço do agente, a validação de
//! esquema, a governança, a aprovação, a compactação) contra essas gravações, sem chave, sem
//! rede e sem gastar nada. Um **contrato** diz o que o caso tem de cumprir; o caso só é aceito
//! se falha no código velho e passa na correção (*fail-to-pass*).
//!
//! Diferenças do Tracely, de propósito: o `gate` de lá manda os casos para o servidor e os
//! juízes de qualidade gastam modelo; aqui o replay e o contrato rodam no mesmo processo e o
//! contrato só tem checagens estruturais (nenhum juiz por modelo).
//!
//! - [`Caso`]: o arquivo JSON (`regressao/casos/*.json`).
//! - [`repetir()`]: roda o caso e devolve a execução.
//! - [`avaliar_contrato`]: função pura, execução → veredito.
//! - [`promover`]: monta um caso a partir de uma execução gravada.
//! - [`assinatura_da_falha`] e [`agrupar`]: falhas iguais viram um grupo com contagem.

#![forbid(unsafe_code)]

mod cartao;
mod caso;
mod contrato;
mod repetir;

pub use cartao::{conferir_cartao, Cartao, Poda};
pub use caso::{
    caso_de_execucao, Caso, DecisaoGravada, FerramentaGravada, Origem, PedidoGravado,
    RespostaGravada, SaidaGravada,
};
pub use contrato::{avaliar_contrato, Contrato, DetalheExigido, Veredito};
pub use repetir::{repetir, rodar_caso, Resultado, CONTROLE_ACUSADO};

use sha2::{Digest, Sha256};
use zylos_agente::{EstadoExecucao, Execucao, TipoPasso};
use zylos_pensar::conversa::{Mensagem, Parte};

/// Tira do texto o que muda de uma execução para outra (números, ids, caminhos temporários),
/// para falhas iguais terem a mesma assinatura.
pub fn mascarar(texto: &str) -> String {
    use std::sync::OnceLock;
    static RES: OnceLock<Vec<(regex::Regex, &'static str)>> = OnceLock::new();
    let res = RES.get_or_init(|| {
        [
            (
                r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}",
                "<id>",
            ),
            (r"\b[0-9a-f]{12,}\b", "<hex>"),
            (
                r"(/tmp|/var/folders|C:\\Users\\[^\\]+\\AppData\\Local\\Temp)[^\s'\x22]*",
                "<tmp>",
            ),
            (r"\d+(\.\d+)?", "<n>"),
        ]
        .into_iter()
        .map(|(r, s)| (regex::Regex::new(r).unwrap(), s))
        .collect()
    });
    let mut t = texto.trim().to_string();
    for (r, s) in res {
        t = r.replace_all(&t, *s).into_owned();
    }
    let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
    t.chars().take(300).collect()
}

fn texto(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            Parte::Imagem { .. } | Parte::Raciocinio { .. } | Parte::Bloco { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Os erros que as ferramentas devolveram ao modelo, mascarados, na ordem.
pub fn erros_de_ferramenta(e: &Execucao) -> impl Iterator<Item = String> + '_ {
    e.mensagens.iter().filter_map(|m| match m {
        Mensagem::ResultadoFerramenta {
            partes, erro: true, ..
        } => Some(mascarar(&texto(partes))),
        _ => None,
    })
}

/// O erro (da execução ou, sem ele, o da primeira ferramenta que falhou) e as ferramentas que
/// deram erro. `None` se a execução não falhou.
fn falha(e: &Execucao) -> Option<(String, Vec<String>)> {
    let ferramentas_com_erro: Vec<String> = e
        .passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Ferramenta && p.detalhe["erro"] == true)
        .map(|p| p.detalhe["nome"].as_str().unwrap_or("?").to_string())
        .collect();
    let falhou = e.estado == EstadoExecucao::Falhou || e.erro.is_some();
    if !falhou && ferramentas_com_erro.is_empty() {
        return None;
    }
    let erro = e.erro.clone().or_else(|| {
        e.mensagens.iter().find_map(|m| match m {
            Mensagem::ResultadoFerramenta {
                partes, erro: true, ..
            } => Some(texto(partes)),
            _ => None,
        })
    });
    Some((erro.unwrap_or_default(), ferramentas_com_erro))
}

/// Assinatura de uma execução que falhou: como terminou, o erro e as ferramentas que deram erro,
/// tudo mascarado, em sha256 (16 hex). `None` se a execução não falhou.
pub fn assinatura_da_falha(e: &Execucao) -> Option<String> {
    let (erro, ferramentas_com_erro) = falha(e)?;
    let mut h = Sha256::new();
    h.update(format!("{:?}|{:?}|", e.estado, e.motivo_fim));
    h.update(mascarar(&erro));
    h.update("|");
    h.update(ferramentas_com_erro.join(","));
    let d = h.finalize();
    Some(d.iter().take(8).map(|b| format!("{b:02x}")).collect())
}

/// Um grupo de falhas iguais ("31 execuções quebradas viram um item com contagem").
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Grupo {
    pub assinatura: String,
    pub quantidade: usize,
    /// Até 5 execuções de exemplo.
    pub exemplos: Vec<String>,
    /// Resumo legível: como terminou e o erro mascarado.
    pub resumo: String,
}

/// `Falhou/Erro: [arquivos.ler] arquivo não encontrado: <caminho>` (texto mascarado e curto).
fn resumo_da_falha(e: &Execucao) -> String {
    let (erro, ferramentas) = falha(e).unwrap_or_default();
    let erro = mascarar(&erro);
    let erro: String = erro.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut erro: String = erro.chars().take(200).collect();
    if erro.is_empty() {
        erro = "sem texto de erro".into();
    }
    let onde = if ferramentas.is_empty() {
        String::new()
    } else {
        let mut f = ferramentas.clone();
        f.dedup();
        format!("[{}] ", f.join(", "))
    };
    format!("{:?}/{:?}: {onde}{erro}", e.estado, e.motivo_fim)
}

/// Agrupa as execuções que falharam pela assinatura, das mais comuns para as menos.
pub fn agrupar<'a>(execucoes: impl IntoIterator<Item = &'a Execucao>) -> Vec<Grupo> {
    let mut grupos: std::collections::BTreeMap<String, Grupo> = Default::default();
    for e in execucoes {
        let Some(a) = assinatura_da_falha(e) else {
            continue;
        };
        let g = grupos.entry(a.clone()).or_insert_with(|| Grupo {
            assinatura: a,
            quantidade: 0,
            exemplos: Vec::new(),
            resumo: resumo_da_falha(e),
        });
        g.quantidade += 1;
        if g.exemplos.len() < 5 {
            g.exemplos.push(e.id.clone());
        }
    }
    let mut v: Vec<Grupo> = grupos.into_values().collect();
    v.sort_by(|a, b| {
        b.quantidade
            .cmp(&a.quantidade)
            .then(a.assinatura.cmp(&b.assinatura))
    });
    v
}

/// Monta o caso de uma execução e confere o *fail-to-pass*: o caso tem de falhar no código de
/// agora (senão não é regressão de nada). Devolve o caso com `falhou_antes` preenchido.
pub async fn promover(
    e: &Execucao,
    id: &str,
    titulo: &str,
    contrato: Contrato,
    perfis: &zylos_ferramentas::Registro,
) -> Result<Caso, String> {
    let mut caso = caso_de_execucao(e, id, titulo, contrato, perfis);
    let r = rodar_caso(&caso).await;
    if r.veredito.passou {
        return Err(format!(
            "o caso {id} já passa no código de agora: não reproduz a falha. Ajuste o contrato \
             para dizer o que estava errado."
        ));
    }
    caso.falhou_antes = r.veredito.falhas;
    caso.origem.assinatura_falha = assinatura_da_falha(e);
    Ok(caso)
}

/// Lê todos os casos (`*.json`) de uma pasta, em ordem de nome.
pub fn carregar_casos(pasta: &std::path::Path) -> Result<Vec<(std::path::PathBuf, Caso)>, String> {
    let mut arquivos: Vec<_> = std::fs::read_dir(pasta)
        .map_err(|e| format!("não li {}: {e}", pasta.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    arquivos.sort();
    arquivos
        .into_iter()
        .map(|p| {
            let t = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let c: Caso = serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
            Ok((p, c))
        })
        .collect()
}

/// A pasta dos casos do repositório (`regressao/casos`), a partir deste crate.
pub fn pasta_padrao() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../regressao/casos")
}

#[cfg(test)]
mod testes;
