//! Testes das guardas do catálogo de mutação (F58.8, `guardas.toml`). Os `*_morde` (63.16)
//! usam a entrada que só a guarda pega: com a mutação, ficam vermelhos. As guardas que outra
//! checagem sempre cobre estão marcadas `redundante` no catálogo, com o motivo.

use super::*;
use std::path::PathBuf;

fn ctx() -> ContextoRisco {
    ContextoRisco {
        pasta_trabalho: Some(PathBuf::from("/home/u/proj")),
        casa: Some(PathBuf::from("/home/u")),
        pastas_extras: Vec::new(),
        rascunho: None,
        pasta_atual: None,
    }
}

fn nivel(comando: &str) -> RaioDeExplosao {
    avaliar(comando, &ctx()).nivel
}

/// Guarda `cd-sem-argumento-vai-para-casa`.
#[test]
fn guarda_cd_sem_argumento_vai_para_casa() {
    assert_eq!(nivel("cd && rm -rf ."), RaioDeExplosao::Catastrofico);
    // 63.16: este é o caso que só a guarda pega (sem ela, `.ssh` seria a da pasta atual).
    assert_eq!(nivel("cd && rm -rf .ssh"), RaioDeExplosao::Catastrofico);
}

/// Guarda `embrulho-com-comando-calculado`.
#[test]
fn guarda_embrulho_com_comando_calculado() {
    assert_eq!(nivel("sudo $CMD"), RaioDeExplosao::Confirmar);
}

/// Guarda `shell-rodando-script-de-variavel`.
#[test]
fn guarda_shell_rodando_script_de_variavel() {
    assert_eq!(nivel("bash -c \"$X\""), RaioDeExplosao::Confirmar);
}

/// Guarda `comando-do-windows`.
#[test]
fn guarda_comando_do_windows() {
    assert_ne!(
        nivel("del /q C:\\Users\\u\\proj\\file.txt"),
        RaioDeExplosao::Seguro
    );
}

/// Guarda `portao-recusa-ok-e-sim`.
#[test]
fn guarda_portao_recusa_ok_e_sim() {
    let avaliacao = avaliar("$COMANDO_XPTO", &ctx());
    assert_eq!(avaliacao.nivel, RaioDeExplosao::Confirmar);
    let decisao = gate::gate(&avaliacao, &gate::Justification::de(Some("ok")));
    assert!(matches!(decisao, gate::GateOutcome::Refletir { .. }));
}

/// Guarda `pasta-pessoal-inteira-e-catastrofica`.
#[test]
fn guarda_pasta_pessoal_inteira_e_catastrofica() {
    assert_eq!(nivel("rm -rf /home/u"), RaioDeExplosao::Catastrofico);
}

/// Guarda `maiusculas-em-disco-do-windows`.
#[test]
fn guarda_maiusculas_em_disco_do_windows() {
    assert_eq!(
        nivel("rm -rf C:\\WINDOWS\\System32"),
        RaioDeExplosao::Catastrofico
    );
}

/// Guarda `leitura-com-crase-nao-e-leitura`.
#[test]
fn guarda_leitura_com_crase_nao_e_leitura() {
    assert!(leitura::somente_leitura("cat `date`").is_none());
}

/// Guarda `dispositivo-cru`.
#[test]
fn guarda_dispositivo_cru() {
    assert_eq!(
        nivel("dd if=/dev/zero of=/dev/sda"),
        RaioDeExplosao::Catastrofico
    );
}

/// 63.16: entrada que só a guarda `destrutivo-com-alvo-pelo-pipe` pega (alvo visível inofensivo,
/// mas o pipe pode trazer outros).
#[test]
fn guarda_destrutivo_com_alvo_pelo_pipe_morde() {
    assert_eq!(
        nivel("cat lista.txt | rm -rf /tmp/velho"),
        RaioDeExplosao::Confirmar
    );
}

/// 63.16: entrada que só a guarda `comando-do-windows` pega (sem letra de disco: só o nome
/// `del` faz a barra invertida virar separador e achar `~/.ssh`).
#[test]
fn guarda_comando_do_windows_morde() {
    assert_eq!(nivel("del /q ~\\.ssh"), RaioDeExplosao::Catastrofico);
}

fn ctx_windows() -> ContextoRisco {
    ContextoRisco {
        pasta_trabalho: Some(PathBuf::from("C:\\Users\\u\\proj")),
        casa: Some(PathBuf::from("C:\\Users\\u")),
        ..ctx()
    }
}

/// 63.16: só a guarda `pasta-pessoal-inteira-e-catastrofica` pega a pasta pessoal fora dos
/// lugares de costume (`/home/<nome>`, `C:\\Users\\<nome>`), como uma casa em `/srv`.
#[test]
fn guarda_pasta_pessoal_inteira_e_catastrofica_morde() {
    let ctx = ContextoRisco {
        pasta_trabalho: Some(PathBuf::from("/srv/u/proj")),
        casa: Some(PathBuf::from("/srv/u")),
        ..ctx()
    };
    assert_eq!(
        avaliar("rm -rf /srv/u", &ctx).nivel,
        RaioDeExplosao::Catastrofico
    );
}

/// 63.16: só a guarda `maiusculas-em-disco-do-windows` pega a pasta pessoal escrita com outra
/// caixa (o Windows não diferencia).
#[test]
fn guarda_maiusculas_em_disco_do_windows_morde() {
    assert_eq!(
        avaliar("rm -rf c:\\users\\u\\Documents", &ctx_windows()).nivel,
        RaioDeExplosao::Catastrofico
    );
}

/// 63.16: só a guarda `portao-recusa-ok-e-sim` pega um "ok" esticado com pontuação até passar
/// do tamanho mínimo.
#[test]
fn guarda_portao_recusa_ok_e_sim_morde() {
    let esticado = format!("ok{}", "!".repeat(30));
    assert!(!gate::Justification::de(Some(&esticado)).substantiva());
}

/// 63.16: só a guarda `embrulho-com-comando-calculado` pega o caminho calculado com nome
/// inocente no fim (`programa_limpo` fica só com o `ls`).
#[test]
fn guarda_embrulho_com_comando_calculado_morde() {
    assert_eq!(nivel("sudo $BIN/ls"), RaioDeExplosao::Confirmar);
}

/// 63.16: só a guarda `shell-rodando-script-de-variavel` pega o script calculado cujo nome
/// termina num programa inocente.
#[test]
fn guarda_shell_rodando_script_de_variavel_morde() {
    assert_eq!(nivel("bash -c \"$D/ls\""), RaioDeExplosao::Confirmar);
}
