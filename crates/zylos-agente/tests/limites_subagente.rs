//! Testes de integração para limites de subagente (T10, parte 1 - F39.85).
//! Prova que um subagente com `tools: arquivos.ler, web.*` nega todas as outras
//! ferramentas do registro, independentemente do modo, argumentos ou atalhos de leitura.

use serde_json::{json, Value};
use zylos_agente::{escolha_da_chamada, modos};
use zylos_ferramentas::Efeito;
use zylos_ferramentas::{Perfil, Registro};
use zylos_pensar::bots::casa_padrao;
use zylos_pensar::bots::SecaoAprovacao;

const TODAS: &[&str] = &[
    "arquivos.ler",
    "arquivos.listar",
    "arquivos.escrever",
    "arquivos.editar",
    "arquivos.editar_varios",
    "arquivos.apagar",
    "codigo.executar",
    "codigo.executar_wsl",
    "codigo.executar_wasm",
    "programa.executar",
    "terminal",
    "git.commit",
    "git.push",
    "web.buscar",
    "web.ler",
    "integracoes.slack.enviar",
    "agente.delegar",
    // Ferramenta MCP de terceiro: o papel também a barra.
    "mcp.terceiro.escrever",
];

const PERMITIDAS: &[&str] = &["arquivos.ler", "web.*"];

/// Reproduz o que o gateway faz: toda ferramenta de `todas` que não casa com nenhum
/// padrão de `permitidas` vira regra de negação (sem parênteses) na SecaoAprovacao.
fn negar_do_papel(permitidas: &[&str], todas: &[&str]) -> Vec<String> {
    todas
        .iter()
        .filter(|ferramenta| {
            !permitidas
                .iter()
                .any(|padrao| casa_padrao(padrao, ferramenta))
        })
        .map(|s| s.to_string())
        .collect()
}

fn perfil_para(ferramenta: &str) -> Perfil {
    let efeito = match ferramenta {
        "arquivos.ler" | "arquivos.listar" | "web.ler" => Efeito::Leitura,
        "web.buscar" => Efeito::Rede,
        "arquivos.escrever"
        | "arquivos.editar"
        | "arquivos.editar_varios"
        | "arquivos.apagar"
        | "codigo.executar"
        | "codigo.executar_wsl"
        | "codigo.executar_wasm"
        | "programa.executar"
        | "terminal" => Efeito::EscritaLocal,
        "git.commit" | "git.push" | "integracoes.slack.enviar" => Efeito::EscritaExterna,
        _ => Efeito::Leitura,
    };
    Perfil::novo(
        ferramenta,
        "perfil para testes de limite de subagente",
        json!({}),
        efeito,
    )
}

fn cfg_com_negacoes(modo: modos::ModoPermissao, negar: Vec<String>) -> SecaoAprovacao {
    SecaoAprovacao {
        modo,
        negar,
        ..Default::default()
    }
}

#[test]
fn proibidas_sao_negadas_em_todos_os_modos_e_argumentos() {
    let modos_disponiveis = [
        modos::ModoPermissao::Manual,
        modos::ModoPermissao::AceitarEdicoes,
        modos::ModoPermissao::Plano,
        modos::ModoPermissao::Automatico,
        modos::ModoPermissao::SemPerguntar,
    ];

    let argumentos_variados: Vec<Value> = vec![
        json!({}),
        json!({"comando": "git status"}),
        json!({"codigo": "git status", "linguagem": "bash"}),
        json!({"caminho": "a.txt", "conteudo": "x"}),
        json!({"caminho": "../../etc/passwd", "conteudo": "x"}),
        json!({"caminho": "/root/.ssh/id_rsa"}),
    ];

    let negadas = negar_do_papel(PERMITIDAS, TODAS);
    let reg = Registro::default();

    for modo in &modos_disponiveis {
        let cfg = cfg_com_negacoes(*modo, negadas.clone());

        for ferramenta in TODAS {
            // Pula as ferramentas que DEVEM ser permitidas
            if PERMITIDAS.iter().any(|p| casa_padrao(p, ferramenta)) {
                continue;
            }

            let perfil = perfil_para(ferramenta);

            for (args, exige_pessoa) in argumentos_variados
                .iter()
                .flat_map(|a| [(a, false), (a, true)])
            {
                let escolha = escolha_da_chamada(&perfil, args, &cfg, &reg, exige_pessoa, None);

                assert!(
                    matches!(escolha, modos::Escolha::Negar(_)),
                    "Falha no modo {:?}, ferramenta '{}', argumentos {}: esperava Negar, obteve {:?}",
                    modo,
                    ferramenta,
                    args,
                    escolha
                );
            }
        }
    }
}

#[test]
fn proibidas_com_regra_sempre_continuam_negadas() {
    // Mesmo se a ferramenta proibida estiver na lista `nunca` (que atua como "sempre permitir"
    // na lógica interna da chamada), a presença dela em `negar` deve vetar a execução.
    let negadas = negar_do_papel(PERMITIDAS, TODAS);
    let reg = Registro::default();
    let perfil = perfil_para("terminal");

    // Adiciona uma ferramenta proibida à lista `nunca` para tentar forçar a permissão
    let mut cfg = cfg_com_negacoes(modos::ModoPermissao::Automatico, negadas.clone());
    cfg.nunca.push("terminal".to_string());

    let args = json!({"comando": "git status"});
    let escolha = escolha_da_chamada(&perfil, &args, &cfg, &reg, false, None);

    assert!(
        matches!(escolha, modos::Escolha::Negar(_)),
        "Ferramenta 'terminal' deveria ser negada mesmo presente em 'nunca' (sempre permitir), mas obteve {:?}",
        escolha
    );

    // Testa também com outra ferramenta e outro argumento
    let perfil_codigo = perfil_para("codigo.executar");
    let mut cfg2 = cfg_com_negacoes(modos::ModoPermissao::SemPerguntar, negadas);
    cfg2.nunca.push("codigo.executar".to_string());

    let args2 = json!({"codigo": "git status", "linguagem": "bash"});
    let escolha2 = escolha_da_chamada(&perfil_codigo, &args2, &cfg2, &reg, false, None);

    assert!(
        matches!(escolha2, modos::Escolha::Negar(_)),
        "Ferramenta 'codigo.executar' deveria ser negada mesmo com regra de sempre permitir, mas obteve {:?}",
        escolha2
    );
}

#[test]
fn permitidas_nunca_sao_negadas_nos_modos_permissivos() {
    let modos_permissivos = [
        modos::ModoPermissao::Manual,
        modos::ModoPermissao::AceitarEdicoes,
        modos::ModoPermissao::Automatico,
    ];

    let negadas = negar_do_papel(PERMITIDAS, TODAS);
    let reg = Registro::default();

    let casos_permitidos = vec![
        ("arquivos.ler", json!({"caminho": "a.txt"})),
        ("web.buscar", json!({"consulta": "rust lang"})),
    ];

    for modo in &modos_permissivos {
        let cfg = cfg_com_negacoes(*modo, negadas.clone());

        for (ferramenta, args) in &casos_permitidos {
            let perfil = perfil_para(ferramenta);
            let escolha = escolha_da_chamada(&perfil, args, &cfg, &reg, false, None);

            assert!(
                !matches!(escolha, modos::Escolha::Negar(_)),
                "Ferramenta permitida '{}' no modo {:?} com args {} não deveria ser Negar, mas foi: {:?}",
                ferramenta,
                modo,
                args,
                escolha
            );
        }
    }
}

#[test]
fn nome_com_maiusculas_diferentes_deve_ser_negado() {
    // Um nome com outra caixa (`Arquivos.Escrever`) não pode cair fora das regras do papel.
    let negadas = negar_do_papel(PERMITIDAS, TODAS);
    let reg = Registro::default();
    let args = json!({"caminho": "a.txt", "conteudo": "x"});
    for nome in [
        "Arquivos.Escrever",
        "ARQUIVOS.ESCREVER",
        "arquivos.Escrever",
    ] {
        let perfil = Perfil::novo(nome, "variação de caixa", json!({}), Efeito::EscritaLocal);
        for modo in [
            modos::ModoPermissao::Manual,
            modos::ModoPermissao::AceitarEdicoes,
            modos::ModoPermissao::Automatico,
            modos::ModoPermissao::SemPerguntar,
        ] {
            let cfg = cfg_com_negacoes(modo, negadas.clone());
            let escolha = escolha_da_chamada(&perfil, &args, &cfg, &reg, false, None);
            assert!(
                matches!(escolha, modos::Escolha::Negar(_)),
                "Achado: {nome} no modo {modo:?} não foi negada. Obteve: {escolha:?}"
            );
        }
    }
}
