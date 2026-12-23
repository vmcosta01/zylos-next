//! Os testes nunca usam os dados do zylos instalado: `.cargo/config.toml` dá ao cargo uma
//! `ZYLOS_DADOS` própria. Sem ela, montar o gateway num teste abria os bancos e renovava os
//! acessos guardados em `~/.zylos`.

use std::path::PathBuf;

#[test]
fn os_testes_usam_uma_pasta_de_dados_propria() {
    let amb = |k: &str| std::env::var(k).ok();
    let instalado = zylos_pensar::casa_zylos(&|k| amb(k).filter(|_| k != "ZYLOS_DADOS"));
    let dados = PathBuf::from(amb("ZYLOS_DADOS").expect("rode os testes pelo cargo"));
    assert!(dados.is_absolute(), "{}", dados.display());
    assert!(!dados.starts_with(&instalado), "{}", dados.display());
    let tokens = zylos_ferramentas::mcp_oauth::pasta_tokens().expect("pasta dos acessos");
    assert!(!tokens.starts_with(&instalado), "{}", tokens.display());
}
