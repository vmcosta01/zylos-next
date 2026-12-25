//! Regra escrita que ninguém confere não é seguida. Aqui a máquina confere, sem modelo, se o PR
//! aberto por um bot segue as regras do documento de conceitos. Só vale quando a base do PR tem o
//! documento ([`DOCUMENTO`]): projeto da pessoa sem ele não ganha regra que ela não escreveu.

use crate::modelo::{ArquivoMudado, StatusArquivo};

pub const DOCUMENTO: &str = "docs/CONCEITOS-DESENVOLVIMENTO-IA.md";

pub const PASTA_REGISTRO: &str = "docs/trackrecord.d/";

const TRACKRECORD_BASE: &str = "docs/deriva/trackrecord-base.txt";

/// Extensões de código que não é Rust.
const FORA_DO_RUST: &[&str] = &[
    ".py", ".js", ".jsx", ".ts", ".tsx", ".mjs", ".cjs", ".go", ".java", ".rb", ".php", ".kt",
    ".swift", ".cs", ".c", ".cpp", ".lua",
];

/// Pastas em que código de outra linguagem é exemplo ou material de teste, não o produto.
const PASTAS_ISENTAS: &[&str] = &[
    "docs", "tests", "fixtures", "testdata", "exemplos", "examples", "arquivo",
];

/// O que falta no PR do bot e segura a fila (vazio = em ordem).
pub fn faltas(corpo: &str, arquivos: &[ArquivoMudado]) -> Vec<String> {
    let caminhos: Vec<String> = arquivos.iter().map(|a| a.caminho.clone()).collect();
    let mut faltas = crate::olhar::conferir(corpo, &caminhos, true);
    if !arquivos.iter().any(e_registro) {
        faltas.push(format!(
            "falta o registro do que foi feito em `{PASTA_REGISTRO}`"
        ));
    }
    faltas
}

/// Registro novo: mexer no de outro PR não conta.
fn e_registro(a: &ArquivoMudado) -> bool {
    e_novo(a)
        && a.caminho.ends_with(".md")
        && a.caminho
            .strip_prefix(PASTA_REGISTRO)
            .is_some_and(|nome| !nome.eq_ignore_ascii_case("README.md"))
}

/// Motivos que pedem o sim da pessoa mesmo quando uma regra deixaria entrar.
pub fn motivos_para_o_sim(arquivos: &[ArquivoMudado]) -> Vec<String> {
    let mut motivos: Vec<String> = arquivos
        .iter()
        .filter(|a| e_codigo_novo_fora_do_rust(a))
        .map(|a| {
            format!(
                "`{}` é código novo fora do Rust, e a regra do projeto é tudo em Rust",
                a.caminho
            )
        })
        .collect();
    if arquivos
        .iter()
        .any(|a| a.caminho == TRACKRECORD_BASE && a.adicionadas > 0)
    {
        motivos.push(
            "acrescenta exceção à regra que só fecha fase com auditoria \
             (`docs/deriva/trackrecord-base.txt`)"
                .into(),
        );
    }
    motivos
}

fn e_novo(a: &ArquivoMudado) -> bool {
    matches!(
        a.status,
        StatusArquivo::Adicionado | StatusArquivo::Renomeado { .. }
    )
}

fn e_codigo_novo_fora_do_rust(a: &ArquivoMudado) -> bool {
    let nome = a.caminho.to_lowercase();
    e_novo(a)
        && FORA_DO_RUST.iter().any(|e| nome.ends_with(e))
        && !nome.split('/').any(|parte| PASTAS_ISENTAS.contains(&parte))
}

/// Algum commit saiu de uma execução de bot? O programa põe a linha `Execucao: <id>` em todos.
pub fn escrito_por_bot(mensagens: &str) -> bool {
    !valores_do_trailer(mensagens, "Execucao").is_empty()
}

/// Os modelos que escreveram o PR, lidos da linha `Modelo: <id>` das mensagens de commit (posta
/// pelo programa, não pelo bot). Sem repetição, na ordem em que aparecem.
pub fn modelos_dos_commits(mensagens: &str) -> Vec<String> {
    valores_do_trailer(mensagens, "Modelo")
}

/// As execuções que escreveram o PR, lidas da linha `Execucao: <id>` das mensagens de commit.
/// Sem repetição, na ordem em que aparecem.
pub fn execucoes_dos_commits(mensagens: &str) -> Vec<String> {
    valores_do_trailer(mensagens, "Execucao")
}

fn valores_do_trailer(mensagens: &str, chave: &str) -> Vec<String> {
    let mut valores: Vec<String> = Vec::new();
    for linha in mensagens.lines() {
        let Some((k, valor)) = linha.split_once(':') else {
            continue;
        };
        let valor = valor.trim();
        if k.eq_ignore_ascii_case(chave) && !valor.is_empty() && !valores.iter().any(|v| v == valor)
        {
            valores.push(valor.to_string());
        }
    }
    valores
}

const PEDE_SIM: &str = "<!-- zylos:pede-sim ";

/// A marca que o programa posta no corpo do PR para cada motivo que pede o sim da pessoa.
/// Uma linha por motivo, sem quebras de linha nem caracteres que quebram o comentário.
pub fn marcar_pede_sim(motivos: &[String]) -> String {
    motivos
        .iter()
        .map(|m| {
            let sem_marcas = m.replace(['<', '>'], " ").replace("--", " ");
            let limpo: Vec<&str> = sem_marcas.split_whitespace().collect();
            format!("{PEDE_SIM}{} -->", limpo.join(" "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Lê de volta os motivos marcados no corpo do PR, na ordem em que aparecem.
pub fn pede_sim_do_corpo(corpo: &str) -> Vec<String> {
    let mut motivos: Vec<String> = Vec::new();
    for linha in corpo.lines() {
        let Some((_, resto)) = linha.split_once(PEDE_SIM) else {
            continue;
        };
        let Some((motivo, _)) = resto.split_once(" -->") else {
            continue;
        };
        let motivo = motivo.trim();
        if !motivo.is_empty() && !motivos.iter().any(|m| m == motivo) {
            motivos.push(motivo.to_string());
        }
    }
    motivos
}

/// É o mesmo modelo? Compara sem o provedor antes da última `/`, sem o sufixo entre colchetes
/// (`[1m]`) e sem diferenciar maiúsculas.
pub fn mesmo_modelo(a: &str, b: &str) -> bool {
    nome_curto(a) == nome_curto(b)
}

fn nome_curto(modelo: &str) -> String {
    let nome = modelo.rsplit('/').next().unwrap_or(modelo);
    let nome = nome.split('[').next().unwrap_or(nome);
    nome.trim().to_lowercase()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn arquivo(caminho: &str, status: StatusArquivo) -> ArquivoMudado {
        ArquivoMudado {
            caminho: caminho.into(),
            adicionadas: 1,
            removidas: 0,
            status,
        }
    }

    #[test]
    fn trackrecord_base_com_adicionadas_pede_sim() {
        let arquivos = [arquivo(
            "docs/deriva/trackrecord-base.txt",
            StatusArquivo::Modificado,
        )];
        let mut a = arquivos[0].clone();
        a.adicionadas = 1;
        let motivos = motivos_para_o_sim(&[a]);
        assert_eq!(
            motivos,
            vec![
"acrescenta exceção à regra que só fecha fase com auditoria (`docs/deriva/trackrecord-base.txt`)"
.to_string()
]
        );
    }

    #[test]
    fn trackrecord_base_so_tirando_linhas_nao_pede_sim() {
        let mut a = arquivo(
            "docs/deriva/trackrecord-base.txt",
            StatusArquivo::Modificado,
        );
        a.adicionadas = 0;
        a.removidas = 3;
        assert!(motivos_para_o_sim(&[a]).is_empty());
    }

    #[test]
    fn trackrecord_base_com_outro_caminho_nao_pede_sim() {
        let mut a = arquivo("docs/deriva/outro.txt", StatusArquivo::Modificado);
        a.adicionadas = 1;
        assert!(motivos_para_o_sim(&[a]).is_empty());
    }

    #[test]
    fn execucoes_dos_commits_sem_repeticao_e_na_ordem() {
        let mensagens = "Execucao: e1\nExecucao: e2\nExecucao: e1\nExecucao: \nModelo: m1";
        assert_eq!(
            execucoes_dos_commits(mensagens),
            vec!["e1".to_string(), "e2".to_string()]
        );
    }

    #[test]
    fn execucoes_dos_commits_sem_trailer_e_vazio() {
        assert!(execucoes_dos_commits("sem trailer\n").is_empty());
    }

    #[test]
    fn escrito_por_bot_usa_o_trailer_de_execucao() {
        assert!(escrito_por_bot("Execucao: e1"));
        assert!(!escrito_por_bot("Modelo: m1"));
        assert!(!escrito_por_bot("Execucao: "));
    }

    #[test]
    fn marcar_e_ler_pede_sim_ida_e_volta() {
        let marcados = marcar_pede_sim(&["motivo um".into(), "com <tag> e -- traço".into()]);
        assert_eq!(
            pede_sim_do_corpo(&marcados),
            vec!["motivo um".to_string(), "com tag e traço".to_string()]
        );
    }

    #[test]
    fn marcar_pede_sim_tira_quebras_de_linha() {
        let marcados = marcar_pede_sim(&["linha um\nlinha dois".into()]);
        assert!(!marcados.contains('\n'));
        assert_eq!(
            pede_sim_do_corpo(&marcados),
            vec!["linha um linha dois".to_string()]
        );
    }

    #[test]
    fn pede_sim_do_corpo_sem_marca_e_vazio() {
        assert!(pede_sim_do_corpo("corpo comum\n<!-- outro -->").is_empty());
    }

    #[test]
    fn sem_registro_e_sem_bloco_da_as_duas_faltas() {
        let f = faltas("", &[arquivo("src/a.rs", StatusArquivo::Modificado)]);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(f[0].contains("precisa olhar"), "{f:?}");
        assert!(f[1].contains("docs/trackrecord.d/"), "{f:?}");
    }

    #[test]
    fn bloco_e_registro_deixam_em_ordem() {
        let corpo = crate::olhar::gerar(&["src/a.rs".to_string()]);
        let arquivos = [
            arquivo("src/a.rs", StatusArquivo::Modificado),
            arquivo("docs/trackrecord.d/7.md", StatusArquivo::Adicionado),
        ];
        assert_eq!(faltas(&corpo, &arquivos), Vec::<String>::new());
    }

    #[test]
    fn leia_me_da_pasta_e_registro_apagado_nao_contam() {
        let corpo = crate::olhar::gerar(&[]);
        let arquivos = [
            arquivo("docs/trackrecord.d/README.md", StatusArquivo::Modificado),
            arquivo("docs/trackrecord.d/7.md", StatusArquivo::Removido),
        ];
        assert_eq!(faltas(&corpo, &arquivos).len(), 1);
    }

    #[test]
    fn so_codigo_novo_do_produto_fora_do_rust_pede_o_sim() {
        let arquivos = [
            arquivo("crates/a/src/X.PY", StatusArquivo::Adicionado),
            arquivo("crates/a/tests/b.py", StatusArquivo::Adicionado),
            arquivo("crates/a/src/c.py", StatusArquivo::Modificado),
            arquivo("crates/a/src/d.rs", StatusArquivo::Adicionado),
        ];
        let motivos = motivos_para_o_sim(&arquivos);
        assert_eq!(motivos.len(), 1, "{motivos:?}");
        assert!(motivos[0].contains("X.PY"));
    }

    #[test]
    fn le_os_modelos_das_mensagens_sem_repetir() {
        let mensagens = "muda a\n\nExecucao: 1\nModelo: m/um\n\nmuda b\n\nmodelo: dois\nModelo: m/um\nModelo:\n";
        assert_eq!(modelos_dos_commits(mensagens), ["m/um", "dois"]);
    }

    #[test]
    fn mesmo_modelo_ignora_provedor_sufixo_e_maiusculas() {
        assert!(mesmo_modelo("z-ai/glm-5.3[1m]", "GLM-5.3"));
        assert!(!mesmo_modelo("claude-opus-5-6", "claude-sonnet-5-5"));
    }
}
