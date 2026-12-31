//! Revisão conjunta de um lote: dois PRs verdes sozinhos podem quebrar juntos, porque
//! mexeram no mesmo arquivo. Antes do teste do lote, os arquivos tocados por 2 ou mais PRs
//! passam por uma revisão de dois modelos (autor e auditor), como a revisão de um PR só.

use crate::achados::{self, Achado, Gravidade};
use crate::estado::Estado;
use crate::modelo::{ArquivoMudado, Pr};
use crate::revisao::{self, PedidoRevisao, Revisor};
use std::collections::BTreeMap;

/// Um PR do lote, com os arquivos que ele mexe e o diff dele.
#[derive(Debug, Clone)]
pub struct PrDoLote {
    pub pr: Pr,
    pub arquivos: Vec<ArquivoMudado>,
    pub diff: String,
}

/// Caminho → números dos PRs que o tocam, na ordem do lote, só os com 2 ou mais.
/// Fora: os que `carimbo` cobre (a lista que o chamador passa) e `Cargo.lock`.
pub fn compartilhados(lote: &[PrDoLote], carimbo: &[String]) -> BTreeMap<String, Vec<u64>> {
    let mut mapa: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for item in lote {
        for arquivo in &item.arquivos {
            let caminho = &arquivo.caminho;
            if caminho == "Cargo.lock" || crate::carimbo::arquivo_de_carimbo(caminho, carimbo) {
                continue;
            }
            let lista = mapa.entry(caminho.clone()).or_default();
            if !lista.contains(&item.pr.numero) {
                lista.push(item.pr.numero);
            }
        }
    }
    mapa.into_iter()
        .filter(|(_, numeros)| numeros.len() >= 2)
        .collect()
}

/// O pedaço do diff daquele arquivo: de `diff --git a/<caminho> b/<caminho>` até o próximo
/// `diff --git` em começo de linha. Vazio se o arquivo não aparece no diff.
fn diff_de<'a>(diff: &'a str, caminho: &str) -> &'a str {
    let cabecalho = format!("diff --git a/{caminho} b/{caminho}");
    let mut inicio = None;
    let mut posicao = 0;
    for linha in diff.split_inclusive('\n') {
        if linha.starts_with("diff --git ") {
            if let Some(i) = inicio {
                return &diff[i..posicao];
            }
            if linha.trim_end() == cabecalho {
                inicio = Some(posicao);
            }
        }
        posicao += linha.len();
    }
    inicio.map_or("", |i| &diff[i..])
}

/// Monta o pedido de revisão do lote: número 0, título com os PRs, sha `n:sha` juntos por
/// vírgula, diff com um `# PR #n` por PR e o pedaço de cada arquivo compartilhado, cortado em
/// `revisao::TETO_DIFF`. `arquivos` só os compartilhados.
pub fn montar_pedido(
    lote: &[PrDoLote],
    compartilhados: &BTreeMap<String, Vec<u64>>,
    base: &str,
    conteudos: Vec<(String, String)>,
) -> PedidoRevisao {
    let titulo = format!(
        "Lote: {}. Procure só o que quebra quando estes PRs entram JUNTOS; defeito de um PR sozinho já foi revisado.",
        lote.iter()
            .map(|i| format!("#{} «{}»", i.pr.numero, i.pr.titulo))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let sha = lote
        .iter()
        .map(|i| format!("{}:{}", i.pr.numero, i.pr.sha))
        .collect::<Vec<_>>()
        .join(",");
    let mut diff = String::new();
    let mut arquivos: Vec<ArquivoMudado> = Vec::new();
    for (caminho, numeros) in compartilhados {
        for item in lote.iter().filter(|i| numeros.contains(&i.pr.numero)) {
            diff.push_str(&format!("# PR #{}\n", item.pr.numero));
            diff.push_str(diff_de(&item.diff, caminho));
            diff.push('\n');
        }
        let mut mudado = lote.iter().flat_map(|i| &i.arquivos);
        arquivos.extend(mudado.find(|a| &a.caminho == caminho).cloned());
    }
    diff.truncate(diff.floor_char_boundary(revisao::TETO_DIFF));
    PedidoRevisao {
        proibidos: String::new(),
        numero: 0,
        titulo,
        sha,
        base: base.to_string(),
        merge_base: String::new(),
        arvore: String::new(),
        arquivos,
        diff,
        abertos: Vec::new(),
        instrucoes: Vec::new(),
        conteudos,
    }
}

/// Resultado da revisão conjunta do lote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoLote {
    SemDefeito,
    Defeitos(Vec<Achado>),
    NaoRevisado(String),
}

/// Revisa o lote com os papéis Autor e Auditor (a função `avaliar_papeis` de `revisao.rs`, que já
/// confere família e orçamento). Junta com `achados::sintetizar` e confere com
/// `achados::ancorar`: fica só o que impede (Maior ou Bloqueador), tem arquivo compartilhado e
/// evidência não vazia encontrada. Os dois papéis pulados → `NaoRevisado`; um só revisou → vale
/// o que ele achou.
pub async fn revisar(
    rev: &dyn Revisor,
    pedido: &PedidoRevisao,
    estado: &mut Estado,
    teto_dia_usd: f64,
    hoje: &str,
) -> ResultadoLote {
    let (autor, auditor) = revisao::avaliar_papeis(rev, pedido, estado, teto_dia_usd, hoje).await;
    let mut por_revisor: Vec<(String, Vec<Achado>)> = Vec::new();
    let mut pulados = 0;
    for parecer in [autor, auditor] {
        match parecer.veredito {
            revisao::Veredito::Reprova { achados, .. } => {
                por_revisor.push((parecer.modelo.clone(), achados))
            }
            revisao::Veredito::Aprova => por_revisor.push((parecer.modelo.clone(), Vec::new())),
            revisao::Veredito::Pulado { motivo } => {
                pulados += 1;
                if pulados == 2 {
                    return ResultadoLote::NaoRevisado(motivo_para_texto(motivo));
                }
            }
        }
    }
    let sintetizados = achados::sintetizar(&por_revisor);
    let compartilhados: Vec<String> = pedido.arquivos.iter().map(|a| a.caminho.clone()).collect();
    let conteudos = pedido.conteudos.clone();
    let (mantidos, _) = achados::ancorar(sintetizados, &compartilhados, &pedido.diff, &|caminho| {
        let textos: Vec<&str> = conteudos
            .iter()
            .filter(|(c, _)| c == caminho)
            .map(|(_, t)| t.as_str())
            .collect();
        if textos.is_empty() {
            None
        } else {
            Some(textos.join("\n"))
        }
    });
    let defeitos: Vec<Achado> = mantidos
        .into_iter()
        .filter(|a| {
            a.gravidade >= Gravidade::Maior
                && a.arquivo
                    .as_deref()
                    .is_some_and(|c| compartilhados.contains(&c.to_string()))
                && !a.evidencia.trim().is_empty()
        })
        .collect();
    if defeitos.is_empty() {
        ResultadoLote::SemDefeito
    } else {
        ResultadoLote::Defeitos(defeitos)
    }
}

fn motivo_para_texto(motivo: revisao::MotivoPulo) -> String {
    match motivo {
        revisao::MotivoPulo::Orcamento {
            teto_usd_centavos,
            gasto_usd_centavos,
        } => format!(
            "orçamento do dia esgotado (gasto {} de {} centavos)",
            gasto_usd_centavos, teto_usd_centavos
        ),
        revisao::MotivoPulo::SemRevisor => "sem revisor".to_string(),
        revisao::MotivoPulo::Erro { detalhe } => detalhe,
        revisao::MotivoPulo::NaoRevisado { motivo } => motivo,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::Pr;

    fn pr(numero: u64, sha: &str) -> Pr {
        Pr {
            numero,
            titulo: format!("t{numero}"),
            ramo: format!("r{numero}"),
            base: "master".into(),
            sha: sha.into(),
            autor: "dono".into(),
            rascunho: false,
            de_fork: false,
            criado_em: String::new(),
        }
    }

    fn mudado(caminho: &str) -> ArquivoMudado {
        ArquivoMudado {
            caminho: caminho.to_string(),
            adicionadas: 1,
            removidas: 1,
            status: crate::modelo::StatusArquivo::Modificado,
        }
    }

    fn item(numero: u64, arquivos: &[&str], diff: &str) -> PrDoLote {
        PrDoLote {
            pr: pr(numero, &format!("s{numero}")),
            arquivos: arquivos.iter().map(|s| mudado(s)).collect(),
            diff: diff.to_string(),
        }
    }

    #[test]
    fn compartilhados_so_os_de_dois_ou_mais() {
        let lote = vec![
            item(1, &["src/a.rs", "src/b.rs", "Cargo.lock"], ""),
            item(2, &["src/a.rs", "src/c.rs"], ""),
            item(3, &["src/a.rs"], ""),
        ];
        let mapa = compartilhados(&lote, &[]);
        assert_eq!(mapa.get("src/a.rs"), Some(&vec![1, 2, 3]));
        assert!(!mapa.contains_key("src/b.rs"));
        assert!(!mapa.contains_key("Cargo.lock"));
    }

    #[test]
    fn compartilhados_fora_os_de_carimbo() {
        let lote = vec![
            item(1, &["CHANGELOG.md", "src/a.rs"], ""),
            item(2, &["CHANGELOG.md", "src/a.rs"], ""),
        ];
        let mapa = compartilhados(&lote, &["CHANGELOG.md".to_string()]);
        assert!(!mapa.contains_key("CHANGELOG.md"));
        assert_eq!(mapa.get("src/a.rs"), Some(&vec![1, 2]));
    }

    #[test]
    fn compartilhados_fora_pasta_de_carimbo() {
        let lote = vec![
            item(1, &["docs/trackrecord.d/1.md", "src/a.rs"], ""),
            item(2, &["docs/trackrecord.d/2.md", "src/a.rs"], ""),
        ];
        let mapa = compartilhados(&lote, &["docs/trackrecord.d/".to_string()]);
        assert!(!mapa.contains_key("docs/trackrecord.d/1.md"));
        assert!(!mapa.contains_key("docs/trackrecord.d/2.md"));
        assert_eq!(mapa.get("src/a.rs"), Some(&vec![1, 2]));
    }

    #[test]
    fn diff_de_corta_no_proximo_arquivo() {
        let diff = "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-old\n+new\ndiff --git a/src/b.rs b/src/b.rs\n--- a/src/b.rs\n+++ b/src/b.rs\n@@ -1 +1 @@\n-x\n+y\n";
        assert_eq!(
            diff_de(diff, "src/a.rs"),
            "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-old\n+new\n"
        );
        assert_eq!(diff_de(diff, "src/inexistente.rs"), "");
    }

    #[test]
    fn diff_de_ignora_diff_no_meio_da_linha() {
        let diff = "diff --git a/src/a.rs b/src/a.rs\n@@ -1 +1 @@\n+let s = \"diff --git a/src/b.rs b/src/b.rs\";\n+ok\n";
        assert_eq!(
            diff_de(diff, "src/a.rs"),
            "diff --git a/src/a.rs b/src/a.rs\n@@ -1 +1 @@\n+let s = \"diff --git a/src/b.rs b/src/b.rs\";\n+ok\n"
        );
    }

    #[test]
    fn montar_pedido_titulo_e_sha() {
        let lote = vec![
            item(
                1,
                &["src/a.rs"],
                "diff --git a/src/a.rs b/src/a.rs\n@@ -1 +1 @@\n+um\n",
            ),
            item(
                2,
                &["src/a.rs"],
                "diff --git a/src/a.rs b/src/a.rs\n@@ -1 +1 @@\n+dois\n",
            ),
        ];
        let mapa = compartilhados(&lote, &[]);
        let pedido = montar_pedido(&lote, &mapa, "master", vec![]);
        assert_eq!(pedido.numero, 0);
        assert_eq!(
            pedido.titulo,
            "Lote: #1 «t1», #2 «t2». Procure só o que quebra quando estes PRs entram JUNTOS; defeito de um PR sozinho já foi revisado."
        );
        assert_eq!(pedido.sha, "1:s1,2:s2");
        assert!(pedido.diff.contains("# PR #1"));
        assert!(pedido.diff.contains("# PR #2"));
        assert_eq!(pedido.arquivos.len(), 1);
        assert_eq!(pedido.arquivos[0].caminho, "src/a.rs");
    }
}
