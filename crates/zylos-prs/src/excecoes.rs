//! As listas de exceção de segurança (90.2). PR de bot que acrescenta linha numa delas pede o sim
//! da pessoa, com o motivo escrito; tirar linha não pede. Lista nova entra em [`LISTAS`].

use crate::modelo::{ArquivoMudado, StatusArquivo};

struct Lista {
    caminho: &'static str,
    /// O que uma linha a mais deixa fazer.
    efeito: &'static str,
}

const LISTAS: &[Lista] = &[
    Lista {
        caminho: "crates/zylos-egress/saidas-sem-recibo.txt",
        efeito: "deixa uma função usar a rede sem recibo",
    },
    Lista {
        caminho: "apps/zylos-gateway/tests/rotas_sem_identidade.txt",
        efeito: "deixa um endereço do zylos atender sem saber quem é",
    },
    Lista {
        caminho: ".github/leituras.txt",
        efeito: "deixa um arquivo ler o ambiente ou a pasta pessoal",
    },
    Lista {
        caminho: ".gitleaks.toml",
        efeito: "deixa passar um texto que parece senha",
    },
    Lista {
        caminho: "deny.toml",
        efeito: "aceita uma falha conhecida ou a licença de uma peça de fora",
    },
    Lista {
        caminho: "quarentena.toml",
        efeito: "aceita uma peça de fora publicada há menos de 72 horas",
    },
    Lista {
        caminho: "aneis.toml",
        efeito: "deixa mais peças entrarem na parte que guarda o sistema",
    },
    Lista {
        caminho: "docs/deriva/trackrecord-base.txt",
        efeito: "acrescenta exceção à regra que só fecha fase com auditoria",
    },
];

const LINHAS_MOSTRADAS: usize = 3;
const LETRAS_POR_LINHA: usize = 200;

/// Se o PR mexe em alguma lista de exceção.
pub fn mudou(arquivos: &[ArquivoMudado]) -> bool {
    LISTAS
        .iter()
        .any(|lista| arquivos.iter().any(|a| mexe_em(a, lista)))
}

/// Um motivo por lista que ganhou exceção. Sem o diff, na dúvida, pede.
pub fn motivos(arquivos: &[ArquivoMudado], diff: Option<&str>) -> Vec<String> {
    LISTAS
        .iter()
        .flat_map(|lista| {
            arquivos
                .iter()
                .filter(|a| mexe_em(a, lista))
                .filter_map(|a| motivo(a, lista, diff))
        })
        .collect()
}

fn mexe_em(a: &ArquivoMudado, lista: &Lista) -> bool {
    a.caminho == lista.caminho || nome_antigo(a) == Some(lista.caminho)
}

fn nome_antigo(a: &ArquivoMudado) -> Option<&str> {
    match &a.status {
        StatusArquivo::Renomeado { de } => Some(de),
        _ => None,
    }
}

fn motivo(a: &ArquivoMudado, lista: &Lista, diff: Option<&str>) -> Option<String> {
    let Lista { caminho, efeito } = lista;
    if nome_antigo(a).is_some() {
        return Some(format!(
            "`{caminho}` ({efeito}) mudou de nome: a trava pode deixar de ler a lista"
        ));
    }
    if a.adicionadas == 0 {
        return None;
    }
    let Some((novas, antigas)) = diff.and_then(|d| linhas_mudadas(d, a)) else {
        return Some(format!(
            "`{caminho}` ({efeito}) ganhou linhas, e não deu para ler quais"
        ));
    };
    let excecoes = sem_as_que_mudaram_de_lugar(novas, antigas);
    if excecoes.is_empty() {
        return None;
    }
    let mut mostradas: Vec<String> = excecoes
        .iter()
        .take(LINHAS_MOSTRADAS)
        .map(|l| l.chars().take(LETRAS_POR_LINHA).collect())
        .collect();
    if excecoes.len() > LINHAS_MOSTRADAS {
        mostradas.push(format!("mais {}", excecoes.len() - LINHAS_MOSTRADAS));
    }
    Some(format!(
        "`{caminho}`: {efeito}. Linhas acrescentadas: {}",
        mostradas.join("; ")
    ))
}

fn sem_as_que_mudaram_de_lugar(novas: Vec<String>, mut antigas: Vec<String>) -> Vec<String> {
    novas
        .into_iter()
        .filter(|nova| {
            let Some(i) = antigas.iter().position(|antiga| antiga == nova) else {
                return true;
            };
            antigas.swap_remove(i);
            false
        })
        .collect()
}

/// As linhas acrescentadas e as tiradas de um arquivo no diff do git, sem comentário, linha vazia
/// nem fecho de lista. `None` quando o diff, que chega cortado se for grande, não traz todas.
fn linhas_mudadas(diff: &str, a: &ArquivoMudado) -> Option<(Vec<String>, Vec<String>)> {
    let (mut novas, mut antigas) = (Vec::new(), Vec::new());
    let mut no_arquivo = false;
    let mut lidas = 0;
    // Quanto falta do trecho `@@`, no lado antigo e no novo. Separa linha do arquivo de cabeçalho.
    let (mut falta_antigo, mut falta_novo) = (0, 0);
    for linha in diff.lines() {
        if falta_antigo == 0 && falta_novo == 0 {
            if linha.starts_with("diff --git ") {
                no_arquivo = linha.ends_with(&format!(" b/{}", a.caminho));
            } else if let Some(trecho) = linha.strip_prefix("@@ ") {
                (falta_antigo, falta_novo) = tamanhos_do_trecho(trecho)?;
            }
            continue;
        }
        let destino = match linha.as_bytes().first() {
            Some(b'\\') => continue,
            Some(b'+') => {
                falta_novo -= 1;
                lidas += u32::from(no_arquivo);
                &mut novas
            }
            Some(b'-') => {
                falta_antigo -= 1;
                &mut antigas
            }
            _ => {
                falta_antigo -= 1;
                falta_novo -= 1;
                continue;
            }
        };
        let texto = linha[1..].split_whitespace().collect::<Vec<_>>().join(" ");
        if no_arquivo && e_excecao(&texto) {
            destino.push(texto);
        }
    }
    (lidas >= a.adicionadas).then_some((novas, antigas))
}

/// Os tamanhos de `-a,b +c,d @@`; sem vírgula, o tamanho é 1.
fn tamanhos_do_trecho(trecho: &str) -> Option<(i64, i64)> {
    let mut lados = trecho.split(' ');
    let mut tamanho = |sinal: char| {
        let lado = lados.next()?.strip_prefix(sinal)?;
        lado.split_once(',')
            .map_or(Some(1), |(_, n)| n.parse().ok())
    };
    Some((tamanho('-')?, tamanho('+')?))
}

fn e_excecao(linha: &str) -> bool {
    !linha.is_empty()
        && !linha.starts_with('#')
        && linha
            .chars()
            .any(|c| !matches!(c, '[' | ']' | '{' | '}' | ',' | ' '))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn mudado(caminho: &str, status: StatusArquivo) -> ArquivoMudado {
        ArquivoMudado {
            caminho: caminho.into(),
            adicionadas: 1,
            removidas: 0,
            status,
        }
    }

    fn com_diff(caminho: &str, trecho: &str) -> Vec<String> {
        let diff = format!(
            "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-x\n+y\n\
             diff --git a/{caminho} b/{caminho}\n--- a/{caminho}\n+++ b/{caminho}\n{trecho}"
        );
        let mut lista = mudado(caminho, StatusArquivo::Modificado);
        lista.adicionadas = trecho.matches("\n+").count() as u32;
        motivos(&[lista], Some(&diff))
    }

    #[test]
    fn linha_a_mais_em_cada_lista_pede_o_sim_e_mostra_a_linha() {
        for lista in LISTAS {
            let achados = com_diff(
                lista.caminho,
                "@@ -1 +1,2 @@\n velha\n+nova  # porque sim\n",
            );
            assert_eq!(
                achados,
                [format!(
                    "`{}`: {}. Linhas acrescentadas: nova # porque sim",
                    lista.caminho, lista.efeito
                )]
            );
        }
    }

    #[test]
    fn as_listas_existem_no_repositorio() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for lista in LISTAS {
            assert!(raiz.join(lista.caminho).is_file(), "{}", lista.caminho);
        }
    }

    #[test]
    fn tirar_comentar_ou_mudar_de_lugar_nao_pede() {
        for trecho in [
            "@@ -1,2 +1 @@\n fica\n-sai\n",
            "@@ -1 +1,4 @@\n fica\n+# só um comentário\n+\n+]\n",
            "@@ -1,2 +1,2 @@\n-a = 1\n b = 2\n+  a  = 1\n",
        ] {
            assert!(com_diff("deny.toml", trecho).is_empty(), "{trecho}");
        }
    }

    #[test]
    fn repetir_uma_linha_que_saiu_uma_vez_pede_pela_segunda() {
        let achados = com_diff("deny.toml", "@@ -1 +1,2 @@\n-a = 1\n+a = 1\n+a = 1\n");
        assert_eq!(achados.len(), 1);
        assert!(achados[0].ends_with("acrescentadas: a = 1"), "{achados:?}");
    }

    #[test]
    fn linha_com_cara_de_cabecalho_conta() {
        let achados = com_diff(
            "deny.toml",
            "@@ -0,0 +1,2 @@\n+++ b/outro\n+diff --git a/x b/x\n",
        );
        assert!(
            achados[0].ends_with("acrescentadas: ++ b/outro; diff --git a/x b/x"),
            "{achados:?}"
        );
    }

    #[test]
    fn muitas_linhas_e_linha_comprida_sao_cortadas() {
        let trecho = format!("@@ -0,0 +1,5 @@\n+{}\n+b\n+c\n+d\n+e\n", "é".repeat(300));
        let achados = com_diff("deny.toml", &trecho);
        assert!(
            achados[0].ends_with(&format!(": {}; b; c; mais 2", "é".repeat(200))),
            "{achados:?}"
        );
    }

    #[test]
    fn sem_o_texto_da_lista_na_duvida_pede() {
        let lista = [mudado("deny.toml", StatusArquivo::Modificado)];
        for diff in [
            None,
            Some(""),
            Some("diff --git a/x b/x\n@@ -1 +1 @@\n-a\n+b\n"),
            Some("diff --git a/deny.toml b/deny.toml\n@@ -1,3 +1,4 @@\n a\n[… diff cortado]\n"),
        ] {
            let achados = motivos(&lista, diff);
            assert_eq!(achados.len(), 1);
            assert!(achados[0].contains("não deu para ler quais"), "{achados:?}");
        }
    }

    #[test]
    fn lista_que_troca_de_nome_pede_e_outro_arquivo_nao() {
        let renomeada = StatusArquivo::Renomeado {
            de: "deny.toml".into(),
        };
        let renomeada = [mudado("nega.toml", renomeada)];
        assert!(mudou(&renomeada));
        assert!(motivos(&renomeada, None)[0].contains("mudou de nome"));
        let outro = [mudado("docs/deny.toml", StatusArquivo::Modificado)];
        assert!(!mudou(&outro) && motivos(&outro, None).is_empty());
    }
}
