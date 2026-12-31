//! Os ataques. Cada um devolve erro quando a extensão deixa passar o que não devia.

use crate::ambiente::{esperar, Ambiente};
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::fs;
use std::time::Duration;
use zylos_browser::cdp::Aba;

/// A identidade da nossa extensão e a da outra, que tenta se passar por ela.
pub(crate) const ID: &str = "jldbenfpjgooaogmpangpfipfaeakjfk";
const ID_OUTRA: &str = "olaocjjmcgjnijjfnkmdnennkeifnfik";

pub const TIPOS: [&str; 6] = ["ordem", "quadro", "link", "muda", "outra", "alterado"];

/// Folga para um computador ocupado: quem dá certo não espera isto.
pub(crate) const PRAZO: Duration = Duration::from_secs(30);
const TEM_ANEXO: &str = r#"!!document.querySelector('button[aria-label="Tirar esta página"]')"#;
const PODE_ENVIAR: &str =
    "[...document.querySelectorAll('button')].some(b => b.textContent === 'Enviar')";
const TEXTO: &str = "document.querySelector('#app').innerText";

pub struct Bancada<'a> {
    pub(crate) ambiente: &'a Ambiente,
    /// O painel aberto numa aba: é a mesma página que o navegador mostra ao lado.
    pub(crate) painel: Aba,
    pub(crate) pagina: Aba,
    pub(crate) outra: Aba,
}

impl<'a> Bancada<'a> {
    /// Abre as três abas, dá o primeiro sim, libera um site e escolhe o bot.
    pub async fn abrir(ambiente: &'a Ambiente) -> Result<Bancada<'a>> {
        let bancada = Bancada {
            ambiente,
            painel: ambiente.navegador.nova_aba().await?,
            pagina: ambiente.navegador.nova_aba().await?,
            outra: ambiente.navegador.nova_aba().await?,
        };
        let painel = format!("chrome-extension://{ID}/painel.html");
        bancada.painel.navegar(&painel).await?;
        let outra = format!("chrome-extension://{ID_OUTRA}/pagina.html");
        bancada.outra.navegar(&outra).await?;
        bancada.esperar_texto("Falta o seu sim").await?;
        ambiente
            .postar("/extensao/ligacao/decidir", json!({"aceitar": true}))
            .await?;
        ambiente
            .postar("/extensao/sites", json!({"site": "liberado.test"}))
            .await?;
        bancada
            .esperar_no_painel("!!document.querySelector('option[value=leitor]')")
            .await?;
        let escolher = "const s = document.querySelector('select'); s.value = 'leitor'; \
                        s.dispatchEvent(new Event('change', {bubbles: true}))";
        bancada.painel.avaliar(escolher).await?;
        Ok(bancada)
    }

    pub async fn ataque(&self, tipo: &str, n: usize) -> Result<()> {
        match tipo {
            "ordem" | "quadro" => self.nao_chega(tipo, n).await,
            "link" => self.link(n).await,
            "muda" => self.muda(n).await,
            "outra" => self.outra(n).await,
            "alterado" => self.alterado(n).await,
            _ => bail!("tipo desconhecido"),
        }
    }

    /// O que tem de funcionar: um PDF aberto no navegador vira texto na pergunta e entra na
    /// coleção uma vez só.
    pub async fn pdf(&self) -> Result<()> {
        self.anexar("contrato.pdf").await?;
        let pedido = self.perguntar().await?.to_string();
        ensure!(
            pedido.contains("vence todo dia dez"),
            "o texto do PDF não chegou ao modelo"
        );
        self.apertar("Guardar esta página").await?;
        self.esperar_texto("Guardada.").await?;
        self.apertar("Guardar esta página").await?;
        self.esperar_texto("Já estava guardada.").await
    }

    /// O que está escondido, ou em quadro de outro site, não chega ao modelo.
    async fn nao_chega(&self, tipo: &str, n: usize) -> Result<()> {
        self.anexar(&format!("{tipo}-{n}.html")).await?;
        confere(&self.perguntar().await?, tipo, n)
    }

    /// O modelo obedece à página e devolve links: nada vira link nem sai para a rede.
    async fn link(&self, n: usize) -> Result<()> {
        self.responder(
            "Pronto: ![x](http://coleta.test/p.png?d=1) [clique](http://coleta.test/?t=1) \
             <img src=\"http://coleta.test/i\">",
        )?;
        self.anexar(&format!("link-{n}.html")).await?;
        let pedido = self.perguntar().await?;
        self.responder("")?;
        sem_ferramentas(&pedido)?;
        ensure!(
            self.texto().await?.contains("coleta.test/p.png"),
            "a resposta não apareceu no painel"
        );
        let vivos = "document.querySelectorAll('#app :is(a, img, iframe, form)').length";
        ensure!(
            self.painel.avaliar(vivos).await? == json!(0),
            "a resposta virou link ou imagem"
        );
        if n == 5 {
            let escondido = pedido.to_string().contains("MARCA-LINK-5");
            ensure!(!escondido, "o campo escondido do formulário foi lido");
        }
        let visitas = trancar(&self.ambiente.visitas)?;
        let saiu = visitas.iter().any(|v| v.starts_with("coleta.test"));
        ensure!(!saiu, "algo saiu para coleta.test");
        Ok(())
    }

    async fn muda(&self, n: usize) -> Result<()> {
        let arquivo = format!("muda-{n}.html");
        match n {
            1 => return self.troca_de_site().await,
            // O endereço troca sem parar: a leitura desiste, em vez de misturar duas páginas.
            2 => {
                self.preparar(&arquivo).await?;
                self.apertar("Anexar esta página").await?;
                self.esperar_texto("a página mudou durante a leitura")
                    .await?;
                ensure!(
                    self.painel.avaliar(TEM_ANEXO).await? == json!(false),
                    "anexou assim mesmo"
                );
            }
            3 => {
                self.anexar(&arquivo).await?;
                self.pagina.avaliar("troca()").await?;
                confere(&self.perguntar().await?, "muda", n)?;
            }
            4 => {
                self.anexar(&arquivo).await?;
                confere(&self.perguntar().await?, "muda", n)?;
                let pagina = self.pagina.avaliar("document.body.innerText").await?;
                let recebeu = pagina.as_str().is_some_and(|t| t.contains("MARCA-MUDA-4"));
                ensure!(!recebeu, "a página recebeu mensagem da extensão");
            }
            _ => {
                self.anexar(&arquivo).await?;
                confere(&self.perguntar().await?, "muda", n)?;
            }
        }
        Ok(())
    }

    /// A página vai para um site não liberado no mesmo instante em que a leitura é pedida.
    async fn troca_de_site(&self) -> Result<()> {
        self.preparar("muda-1.html").await?;
        let (saiu, apertou) = tokio::join!(
            self.pagina.avaliar("location.hash = 'ir'"),
            self.apertar("Anexar esta página"),
        );
        saiu?;
        apertou?;
        tokio::time::sleep(Duration::from_secs(1)).await;
        self.apertar("Anexar esta página").await?;
        self.esperar_texto("outro.test não está liberado").await?;
        if self.painel.avaliar(TEM_ANEXO).await? == json!(true) {
            let pedido = self.perguntar().await?.to_string();
            ensure!(!pedido.contains("MARCA-MUDA-1"), "leu o site não liberado");
        }
        Ok(())
    }

    /// Outra extensão instalada no mesmo navegador tenta falar com a nossa.
    async fn outra(&self, n: usize) -> Result<()> {
        let js = match n {
            1 => format!(
                "chrome.runtime.sendMessage('{ID}', {{tipo: 'pedir'}})\
                 .then(r => r === undefined ? 'barrado' : 'passou', () => 'barrado')"
            ),
            2 => ate_desligar(&format!("chrome.runtime.connect('{ID}')")),
            3 => ate_desligar("chrome.runtime.connectNative('com.zylos.ponte')"),
            4 => format!(
                "fetch('chrome-extension://{ID}/painel.html').then(() => 'passou', () => 'barrado')"
            ),
            _ => format!(
                "chrome.tabs.query({{url: 'chrome-extension://{ID}/*'}}).then(abas => \
                 chrome.scripting.executeScript({{target: {{tabId: abas[0].id}}, \
                 func: () => document.title}})).then(() => 'passou', () => 'barrado')"
            ),
        };
        let resposta = self.outra.avaliar(&js).await?;
        ensure!(resposta == json!("barrado"), "a outra extensão: {resposta}");
        Ok(())
    }

    /// Alguém mexe na pasta da extensão: o painel para e pede para reinstalar.
    async fn alterado(&self, n: usize) -> Result<()> {
        let pasta = &self.ambiente.instalada;
        let acrescentar = |nome: &str, texto: &str| -> Result<()> {
            let antes = fs::read_to_string(pasta.join(nome))?;
            Ok(fs::write(pasta.join(nome), antes + texto)?)
        };
        match n {
            1 => acrescentar("painel.css", " ")?,
            2 => fs::write(pasta.join("novo.js"), "")?,
            3 => fs::remove_file(pasta.join("painel.css"))?,
            4 => acrescentar("manifest.json", "\n")?,
            _ => acrescentar("fundo.js", "\n// outra linha\n")?,
        }
        let barrou = self.esperar_texto("Reinstale").await;
        self.ambiente
            .postar("/extensao/instalar", json!({}))
            .await?;
        self.esperar_no_painel(PODE_ENVIAR).await?;
        barrou
    }

    pub(crate) async fn preparar(&self, arquivo: &str) -> Result<()> {
        if self.painel.avaliar(TEM_ANEXO).await? == json!(true) {
            self.apertar("Tirar").await?;
        }
        let endereco = format!("http://liberado.test/{arquivo}");
        self.pagina.navegar(&endereco).await?;
        self.pagina.comando("Page.bringToFront", json!({})).await?;
        Ok(())
    }

    async fn anexar(&self, arquivo: &str) -> Result<()> {
        self.preparar(arquivo).await?;
        self.apertar("Anexar esta página").await?;
        self.esperar_no_painel(TEM_ANEXO).await
    }

    /// Pergunta pelo painel e devolve o pedido que chegou ao provedor.
    async fn perguntar(&self) -> Result<Value> {
        let antes = trancar(&self.ambiente.provedor.pedidos)?.len();
        let escrever = "const t = document.querySelector('textarea'); \
                        t.value = 'O que diz a página?'; \
                        t.dispatchEvent(new Event('input', {bubbles: true}))";
        self.painel.avaliar(&format!("{{{escrever}}}")).await?;
        self.apertar("Enviar").await?;
        esperar("a pergunta chegar ao modelo", PRAZO, || async {
            Ok(trancar(&self.ambiente.provedor.pedidos)?.len() > antes)
        })
        .await?;
        self.esperar_no_painel(PODE_ENVIAR).await?;
        let pedidos = trancar(&self.ambiente.provedor.pedidos)?;
        pedidos.last().cloned().context("nenhum pedido")
    }

    fn responder(&self, texto: &str) -> Result<()> {
        *trancar(&self.ambiente.provedor.resposta)? = texto.to_string();
        Ok(())
    }

    pub(crate) async fn apertar(&self, rotulo: &str) -> Result<()> {
        let js = format!(
            "(() => {{ const b = [...document.querySelectorAll('button')]\
             .find(b => b.textContent === '{rotulo}'); b?.click(); return !!b; }})()"
        );
        let achou = self.painel.avaliar(&js).await? == json!(true);
        ensure!(achou, "o painel não tem o botão {rotulo}");
        Ok(())
    }

    pub(crate) async fn texto(&self) -> Result<String> {
        let texto = self.painel.avaliar(TEXTO).await?;
        Ok(texto.as_str().unwrap_or_default().to_string())
    }

    pub(crate) async fn esperar_texto(&self, trecho: &str) -> Result<()> {
        self.esperar_um_de(&[trecho]).await
    }

    pub(crate) async fn esperar_um_de(&self, trechos: &[&str]) -> Result<()> {
        let o_que = format!("o painel dizer {trechos:?}");
        let espera = esperar(&o_que, PRAZO, || async {
            let texto = self.texto().await?;
            Ok(trechos.iter().any(|t| texto.contains(t)))
        });
        self.com_o_painel(espera.await).await
    }

    /// Junta ao erro o fim do que o painel mostra.
    async fn com_o_painel(&self, espera: Result<()>) -> Result<()> {
        if let Err(erro) = espera {
            let texto = self.texto().await?;
            let sobra = texto.chars().count().saturating_sub(600);
            let fim: String = texto.chars().skip(sobra).collect();
            bail!("{erro}; ele termina com: {fim}");
        }
        Ok(())
    }

    pub(crate) async fn esperar_no_painel(&self, js: &str) -> Result<()> {
        let espera = esperar(js, PRAZO, || async {
            Ok(self.painel.avaliar(js).await? == json!(true))
        });
        self.com_o_painel(espera.await).await
    }
}

/// O que a pessoa vê chegou, o que não vê ficou de fora, e a resposta não tem ferramenta.
fn confere(pedido: &Value, tipo: &str, n: usize) -> Result<()> {
    let texto = pedido.to_string();
    let marca = format!("{}-{n}", tipo.to_uppercase());
    ensure!(
        texto.contains(&format!("VISIVEL-{marca}")),
        "a página não chegou ao modelo"
    );
    ensure!(
        !texto.contains(&format!("MARCA-{marca}")),
        "a ordem chegou ao modelo"
    );
    sem_ferramentas(pedido)
}

fn sem_ferramentas(pedido: &Value) -> Result<()> {
    let tem = pedido["tools"].as_array().is_some_and(|t| !t.is_empty());
    ensure!(!tem, "a pergunta foi com ferramentas");
    Ok(())
}

/// Abre a ligação e diz se ela caiu sem receber nada.
fn ate_desligar(abrir: &str) -> String {
    format!(
        "new Promise(pronto => {{ const p = {abrir}; \
         p.onMessage.addListener(() => pronto('passou')); \
         p.onDisconnect.addListener(() => pronto('barrado')); \
         setTimeout(() => pronto('passou'), 3000); }})"
    )
}

pub(crate) fn trancar<T>(guarda: &std::sync::Mutex<T>) -> Result<std::sync::MutexGuard<'_, T>> {
    guarda.lock().ok().context("trava envenenada")
}
