//! A cópia de um login pela extensão (F32.14), com cookies de mentira.

use std::fs;
use std::path::Path;

use anyhow::{ensure, Context, Result};
use serde_json::json;
use zylos_browser::cdp::{Navegador, OpcoesNavegador};

use crate::ataques::{trancar, Bancada};

const VALOR: &str = "valor-falso-3214";

impl Bancada<'_> {
    /// Só o login do site pedido no aplicativo chega ao bot, e o valor não fica em mais lugar
    /// nenhum.
    pub async fn login(&self) -> Result<()> {
        for site in ["outro.test", "liberado.test"] {
            let endereco = format!("http://{site}/ordem-1.html");
            self.pagina.navegar(&endereco).await?;
            let entrar = format!("document.cookie = 'sessao={VALOR}; path=/; max-age=3600'");
            self.pagina.avaliar(&entrar).await?;
        }
        let sem_pedido = self.texto().await?;
        ensure!(
            !sem_pedido.contains("Copiar login"),
            "ofereceu a cópia sem pedido"
        );

        let pedido = json!({ "bot": "leitor", "site": "liberado.test" });
        let logins = self.ambiente.postar("/navegador/logins/copia", pedido);
        let logins = logins.await?;
        let id = logins[0]["id"].as_str().context("o login não foi criado")?;
        self.esperar_texto("Copiar login").await?;
        // O navegador só aceita o pedido de permissão vindo de um clique da pessoa.
        let clique = "document.querySelector('[aria-label=\"Copiar login\"] button').click()";
        let clique = json!({ "expression": clique, "userGesture": true });
        self.painel.comando("Runtime.evaluate", clique).await?;
        self.esperar_texto("Login de liberado.test copiado para o bot leitor")
            .await?;
        self.esperar_no_painel("!document.querySelector('[aria-label=\"Copiar login\"]')")
            .await?;

        let dados = self.ambiente.dados();
        let do_login = dados.join("navegador-bots").join(id);
        let opcoes = OpcoesNavegador {
            perfil: Some(do_login.join("chrome")),
            ..Default::default()
        };
        let do_bot = Navegador::abrir(&opcoes).await?;
        let lidos = do_bot.nova_aba().await?;
        let lidos = lidos.comando("Network.getAllCookies", json!({})).await;
        do_bot.encerrar().await;
        let lidos = lidos?;
        let cookies = lidos["cookies"].as_array().context("sem cookies")?;
        ensure!(
            cookies.len() == 1
                && cookies[0]["domain"] == "liberado.test"
                && cookies[0]["value"] == VALOR,
            "o bot ficou com: {} cookies",
            cookies.len()
        );

        ensure!(!self.texto().await?.contains(VALOR), "o valor está na tela");
        let pedidos = trancar(&self.ambiente.provedor.pedidos)?;
        let ao_modelo = pedidos.iter().any(|p| p.to_string().contains(VALOR));
        ensure!(!ao_modelo, "o valor foi ao modelo");
        sem_o_valor(&dados, &do_login)
    }
}

/// Nenhum arquivo do zylos guarda o valor, fora a pasta deste login.
fn sem_o_valor(pasta: &Path, do_login: &Path) -> Result<()> {
    for item in fs::read_dir(pasta)? {
        let caminho = item?.path();
        if caminho == do_login {
            continue;
        }
        if caminho.is_dir() {
            sem_o_valor(&caminho, do_login)?;
        } else if caminho.is_file() {
            let bytes = fs::read(&caminho)?;
            let achou = bytes.windows(VALOR.len()).any(|t| t == VALOR.as_bytes());
            ensure!(!achou, "o valor está em {}", caminho.display());
        }
    }
    Ok(())
}
