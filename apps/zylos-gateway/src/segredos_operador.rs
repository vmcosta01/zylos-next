//! Os valores que o egress nunca deixa sair (F14.3): chaves e tokens do operador.
//!
//! Entram as variáveis de ambiente e as linhas do `.env` do Hermes cujo nome termina em
//! `_KEY`, `_TOKEN`, `_SECRET`, `_PASSWORD` ou `_PASS` (as chaves dos provedores, o token do
//! GitHub, dos canais, do MCP...). Só o hash fica na memória do detector.

use std::path::Path;

use zylos_egress::varredura::Segredos;

const SUFIXOS: [&str; 5] = ["_KEY", "_TOKEN", "_SECRET", "_PASSWORD", "_PASS"];

fn e_segredo(nome: &str) -> bool {
    let n = nome.trim().to_ascii_uppercase();
    SUFIXOS.iter().any(|s| n.ends_with(s))
}

/// Junta os segredos do ambiente (`vars`) e do arquivo `.env` em `arquivo_env`.
pub fn coletar(
    vars: impl IntoIterator<Item = (String, String)>,
    arquivo_env: Option<&Path>,
) -> Segredos {
    let mut s = Segredos::novo();
    for (k, v) in vars {
        if e_segredo(&k) {
            s.acrescentar_nomeado(&k, &v);
        }
    }
    if let Some(conteudo) = arquivo_env.and_then(|a| zylos_pensar::texto::ler(a, None).ok()) {
        let nomes: Vec<String> = conteudo
            .lines()
            .filter_map(|l| {
                let l = l.trim();
                let l = l.strip_prefix("export ").unwrap_or(l);
                l.split_once('=').map(|(k, _)| k.trim().to_string())
            })
            .filter(|k| !k.starts_with('#') && e_segredo(k))
            .collect();
        for n in nomes {
            if let Some(v) = zylos_pensar::chaves::procurar_no_env(&conteudo, &n) {
                s.acrescentar_nomeado(&n, &v);
            }
        }
    }
    s
}

/// Os segredos deste processo: ambiente + `.env` do Hermes da configuração.
pub fn do_processo(cfg: &zylos_pensar::Config) -> Segredos {
    // O acesso da fila de PRs já saiu do ambiente, mas também não pode sair pela rede.
    let da_fila = crate::prs_api::acesso_proprio()
        .map(|t| (zylos_prs::arquivo::VAR_ACESSO_PROPRIO.into(), t.into()));
    let s = coletar(std::env::vars().chain(da_fila), Some(&cfg.arquivo_chaves));
    tracing::info!(
        segredos = s.len(),
        "egress: segredos do operador carregados (só hash)"
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junta_ambiente_e_env_sem_pegar_o_que_nao_e_segredo() {
        let d = tempfile::tempdir().unwrap();
        let env = d.path().join(".env");
        std::fs::write(
            &env,
            "# chaves\nexport OPENAI_API_KEY=\"sk-do-arquivo-123456\"\nNOME=nao-e-segredo-123\nCURTO_TOKEN=abc\n",
        )
        .unwrap();
        let s = coletar(
            [
                (
                    "ZYLOS_GITHUB_TOKEN".to_string(),
                    "token-do-ambiente-123".to_string(),
                ),
                (
                    "PATH".to_string(),
                    "/usr/bin:/bin:/usr/local/bin".to_string(),
                ),
            ],
            Some(&env),
        );
        assert_eq!(s.len(), 2);
        assert!(s.contido_em("vai: sk-do-arquivo-123456"));
        assert!(s.contido_em("token-do-ambiente-123"));
        assert!(!s.contido_em("nao-e-segredo-123"));
        assert!(!s.contido_em("/usr/bin:/bin:/usr/local/bin"));
    }
}
