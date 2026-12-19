//! Testes das guardas que a 1ª rodada de mutação do F58.8 (`guardas.toml`) achou "mortas".
//! Fixam o comportamento esperado de cada uma. Só `leitura-com-crase-nao-e-leitura` passou a
//! ser pega; nas outras, a rodada seguinte mostrou que outra checagem cobre o mesmo caso (a
//! guarda é redundante para estas entradas) e elas continuam na lista do relatório noturno até
//! alguém achar a entrada que só ela pega. Rascunho do GPTAstra (GhostCLI), conferido.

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
