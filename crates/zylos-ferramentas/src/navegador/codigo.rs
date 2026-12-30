//! `navegador.preencher_codigo` (F79.14): o código de verificação que um site mandou por
//! e-mail vai do e-mail ao campo da página sem passar pelo modelo.
//!
//! - Só procura no servidor do `mcp.toml` com `codigos = true` (a pessoa autorizou), em
//!   mensagem dos últimos [`RECENTE_MIN`] minutos e de remetente do mesmo site da página.
//! - Antes de preencher, a pessoa vê o site e o remetente e diz sim. Sem ninguém para
//!   perguntar, não preenche. Nenhum modo de aprovação dispensa a pergunta.
//! - O modelo recebe só "preenchido" ou o motivo de não ter preenchido. O código fica só na
//!   memória do processo, para ser escondido do que as outras ferramentas leem da página.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use url::Url;

use super::{falha, Sessoes};
use crate::mcp::{
    caminho_do_ambiente, perguntador, ArquivoMcp, ClienteMcp, PedidoElicitacao, Perguntador,
    RespostaElicitacao, TEMPO_PERGUNTA,
};
use crate::{Contexto, ErroFerramenta, Saida};

/// Idade máxima do e-mail com o código.
const RECENTE_MIN: i64 = 10;
/// Quanto o servidor de e-mail pode demorar em cada chamada.
const PRAZO: Duration = Duration::from_secs(30);
/// Resposta única para "não há o que preencher".
const NAO_ACHEI: &str = "Não achei um código recente deste site no e-mail autorizado.";

/// Um e-mail, só o que a busca usa. Sem `Debug`: o texto tem o código.
pub(super) struct Email {
    pub remetente: String,
    pub em: DateTime<Utc>,
    pub texto: String,
}

/// De onde vêm os e-mails de um domínio.
#[async_trait]
pub(super) trait Correio: Send + Sync {
    /// Os e-mails recentes de remetentes de `dominio`, do mais novo para o mais velho.
    async fn recentes(&self, dominio: &str) -> Result<Vec<Email>, String>;
}

/// O servidor de e-mail do `mcp.toml` com `codigos = true` (o `gmail` do preset do Google).
pub(super) struct CorreioMcp;

#[async_trait]
impl Correio for CorreioMcp {
    async fn recentes(&self, dominio: &str) -> Result<Vec<Email>, String> {
        let caminho = caminho_do_ambiente(&|k| std::env::var(k).ok());
        let cfg = ArquivoMcp::ler(&caminho)
            .map_err(|_| "não li o mcp.toml")?
            .servidores
            .into_iter()
            .find(|s| s.ligado && s.codigos)
            .ok_or(
                "a pessoa não autorizou nenhum e-mail para códigos de verificação \
                 (codigos = true no servidor de e-mail do mcp.toml)",
            )?;
        // O erro do servidor não é repassado: poderia trazer pedaço do e-mail.
        let sem_resposta = || "o e-mail autorizado não respondeu".to_string();
        let c = tokio::time::timeout(PRAZO, ClienteMcp::conectar(&cfg))
            .await
            .map_err(|_| sem_resposta())?
            .map_err(|_| sem_resposta())?;
        let achados = pedir(
            &c,
            "search_threads",
            json!({"query": format!("from:{dominio} newer_than:1d"), "pageSize": 5, "view": "THREAD_VIEW_IDS_ONLY"}),
        )
        .await
        .ok_or_else(sem_resposta)?;
        let mut v = Vec::new();
        for t in achados["threads"].as_array().into_iter().flatten() {
            let Some(id) = t["id"].as_str() else { continue };
            if let Some(conversa) = pedir(&c, "get_thread", json!({"threadId": id})).await {
                v.extend(emails_de(&conversa));
            }
        }
        v.sort_by_key(|e| std::cmp::Reverse(e.em));
        Ok(v)
    }
}

/// Chama uma leitura do servidor de e-mail. `None` = falhou ou não veio JSON.
async fn pedir(c: &ClienteMcp, ferramenta: &str, args: Value) -> Option<Value> {
    let s = tokio::time::timeout(PRAZO, c.chamar(ferramenta, args))
        .await
        .ok()?
        .ok()?;
    s.json()
}

#[cfg(test)]
fn texto_de(s: &Saida) -> String {
    s.partes
        .iter()
        .filter_map(|p| match p {
            zylos_pensar::conversa::Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect()
}

/// As mensagens de um `get_thread`.
fn emails_de(conversa: &Value) -> Vec<Email> {
    conversa["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let campo = |c: &str| m[c].as_str().unwrap_or_default();
            Some(Email {
                remetente: endereco(campo("sender"))?,
                em: DateTime::parse_from_rfc3339(campo("date")).ok()?.into(),
                texto: format!("{}\n{}", campo("subject"), campo("plaintextBody")),
            })
        })
        .collect()
}

/// O endereço de `Nome <a@b>` ou `a@b`, em minúsculas. O nome não conta: qualquer um escreve
/// "Banco X" nele.
fn endereco(remetente: &str) -> Option<String> {
    let e = match remetente.rsplit_once('<') {
        Some((_, r)) => r.split('>').next()?,
        None => remetente,
    };
    let e = e.trim().to_ascii_lowercase();
    let (nome, dominio) = e.split_once('@')?;
    let limpo = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || ".-_+=".contains(c))
    };
    (limpo(nome) && limpo(dominio)).then_some(e)
}

/// O domínio dono da página: o host sem o prefixo de entrada (`login.`, `www.`...). Outro
/// subdomínio não é tirado: em `alguem.hospedagem.com` a página é de quem hospeda, não da
/// hospedagem. `None` quando sobra só um sufixo público.
fn dominio_da_pagina(host: &str) -> Option<String> {
    const ENTRADAS: [&str; 16] = [
        "www", "login", "logon", "signin", "auth", "id", "sso", "account", "accounts", "conta",
        "contas", "secure", "app", "entrar", "acesso", "my",
    ];
    let mut d = host.trim_end_matches('.').to_ascii_lowercase();
    while let Some((primeiro, resto)) = d.split_once('.') {
        if !ENTRADAS.contains(&primeiro) || !dominio_proprio(resto) {
            break;
        }
        d = resto.to_string();
    }
    dominio_proprio(&d).then_some(d)
}

/// Não é um sufixo público (`com`, `com.br`, `co.uk`). Na dúvida, diz que é: recusa.
fn dominio_proprio(d: &str) -> bool {
    let partes: Vec<&str> = d.split('.').collect();
    match partes.as_slice() {
        [.., segundo, ultimo] if ultimo.len() == 2 && segundo.len() <= 4 => partes.len() >= 3,
        p => p.len() >= 2 && p.iter().all(|x| !x.is_empty()),
    }
}

/// O remetente é do domínio da página ou de um subdomínio dele.
fn mesmo_site(dominio: &str, remetente: &str) -> bool {
    let de = remetente.rsplit_once('@').map_or("", |(_, d)| d);
    de == dominio
        || de
            .strip_suffix(dominio)
            .is_some_and(|resto| resto.ends_with('.'))
}

/// O código de verificação do texto: de 4 a 8 números (`123 456`, `123-456` e `G-123456`
/// também) perto de uma palavra que diz o que ele é. Dois códigos diferentes igualmente perto
/// = `None`, para não preencher o errado.
fn codigo_em(texto: &str) -> Option<String> {
    const PALAVRAS: [&str; 9] = [
        "codigo", "código", "code", "verifica", "otp", "pin", "token", "senha", "passcode",
    ];
    /// Até quantos caracteres da palavra o código pode estar.
    const PERTO: usize = 120;
    let cs: Vec<char> = texto.chars().flat_map(char::to_lowercase).collect();
    let palavras: Vec<usize> = (0..cs.len())
        .filter(|&i| i == 0 || !cs[i - 1].is_alphanumeric())
        .filter(|&i| {
            PALAVRAS.iter().any(|p| {
                p.chars()
                    .enumerate()
                    .all(|(j, c)| cs.get(i + j) == Some(&c))
            })
        })
        .collect();
    let mut melhor: Option<(usize, String)> = None;
    let mut empate = false;
    let mut i = 0;
    while i < cs.len() {
        if !cs[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let inicio = i;
        let mut digitos = String::new();
        while let Some(&c) = cs.get(i) {
            let separa = (c == ' ' || c == '-')
                && digitos.len() == 3
                && cs[i + 1..]
                    .iter()
                    .take_while(|c| c.is_ascii_digit())
                    .count()
                    == 3;
            if c.is_ascii_digit() {
                digitos.push(c);
            } else if !separa {
                break;
            }
            i += 1;
        }
        // Pedaço de telefone, data, valor, link ou palavra não é código.
        let antes = inicio.checked_sub(1).map(|j| cs[j]);
        let prefixo = antes == Some('-') && inicio >= 2 && cs[inicio - 2] == 'g';
        let solto = |c: Option<char>| {
            c.is_none_or(|c| c.is_whitespace() || ":.,;!?()[]<>\"'*_|".contains(c))
        };
        let depois = cs.get(i).copied();
        let decimal = matches!(depois, Some('.' | ',' | ':'))
            && cs.get(i + 1).is_some_and(char::is_ascii_digit)
            || matches!(antes, Some('.' | ',' | ':'))
                && inicio >= 2
                && cs[inicio - 2].is_ascii_digit();
        if !(4..=8).contains(&digitos.len()) || decimal || !solto(depois) {
            continue;
        }
        if !prefixo && !solto(antes) {
            continue;
        }
        let Some(longe) = palavras
            .iter()
            .map(|&p| p.abs_diff(inicio))
            .min()
            .filter(|d| *d <= PERTO)
        else {
            continue;
        };
        match &melhor {
            Some((_, c)) if *c == digitos => {}
            Some((d, _)) if *d < longe => {}
            Some((d, _)) if *d == longe => empate = true,
            _ => {
                empate = false;
                melhor = Some((longe, digitos));
            }
        }
    }
    melhor.filter(|_| !empate).map(|(_, c)| c)
}

/// Troca os códigos por uma marca, também com espaço, quebra de linha ou traço entre os números.
pub(super) fn esconder(texto: &str, codigos: &[String]) -> String {
    let separa = |c: char| c.is_whitespace() || c == '-';
    let mut t = texto.to_string();
    for codigo in codigos {
        let mut saida = String::with_capacity(t.len());
        let mut resto = t.as_str();
        while let Some(c) = resto.chars().next() {
            // Quanto do começo de `resto` é o código.
            let mut sobra = resto;
            let achou = codigo.chars().enumerate().all(|(i, d)| {
                if i > 0 {
                    sobra = sobra.trim_start_matches(separa);
                }
                match sobra.strip_prefix(d) {
                    Some(r) => {
                        sobra = r;
                        true
                    }
                    None => false,
                }
            });
            if achou {
                saida.push_str("[código]");
                resto = sobra;
            } else {
                saida.push(c);
                resto = &resto[c.len_utf8()..];
            }
        }
        t = saida;
    }
    t
}

/// O mesmo em todos os textos de um JSON.
pub(super) fn esconder_json(v: &mut Value, codigos: &[String]) {
    match v {
        Value::String(s) => *s = esconder(s, codigos),
        Value::Array(l) => l.iter_mut().for_each(|x| esconder_json(x, codigos)),
        Value::Object(o) => o.values_mut().for_each(|x| esconder_json(x, codigos)),
        _ => {}
    }
}

/// A página aberta: o endereço para mostrar e o domínio dono dela. `local` (só nos testes)
/// aceita página desta máquina, que não tem https.
fn site(url: &str, local: bool) -> Result<(String, String), ErroFerramenta> {
    let nao = |m: &str| Err(ErroFerramenta::Negada(m.to_string()));
    let Ok(u) = Url::parse(url) else {
        return nao("a página não tem endereço");
    };
    let Some(host) = u.host_str() else {
        return nao("a página não tem endereço");
    };
    if u.scheme() != "https" && !(local && host == "127.0.0.1") {
        return nao("só preencho código em página https");
    }
    match dominio_da_pagina(host) {
        Some(d) => Ok((host.to_string(), d)),
        None => nao("não sei de quem é o endereço da página"),
    }
}

/// O e-mail autorizado é da pessoa da instalação: outro tenant não procura nele.
fn da_instalacao(tenant: Option<&str>) -> bool {
    tenant.is_none_or(|t| {
        t == "local" || std::env::var("ZYLOS_TENANT_INSTALACAO").is_ok_and(|i| i.trim() == t)
    })
}

impl Sessoes {
    pub(super) async fn preencher_codigo(
        &self,
        id: &str,
        a: &Value,
        ctx: &Contexto,
    ) -> Result<Saida, ErroFerramenta> {
        if !da_instalacao(ctx.tenant.as_deref()) {
            return Err(ErroFerramenta::Negada(
                "o e-mail autorizado é só da pessoa da instalação".into(),
            ));
        }
        let Some(p) = perguntador() else {
            return Err(ErroFerramenta::Negada(
                "não há como perguntar à pessoa; sem o sim dela o código não é preenchido".into(),
            ));
        };
        self.preencher_codigo_com(id, a, ctx, &CorreioMcp, p.as_ref())
            .await
    }

    pub(super) async fn preencher_codigo_com(
        &self,
        id: &str,
        a: &Value,
        ctx: &Contexto,
        correio: &dyn Correio,
        pessoa: &dyn Perguntador,
    ) -> Result<Saida, ErroFerramenta> {
        let aba = self.aba_existente(id).await?;
        let local = self.web.permitir_privados;
        let (host, dominio) = site(&aba.url().await.map_err(falha)?, local)?;
        // O campo existe antes de incomodar a pessoa.
        self.elemento(id, &aba, a).await?;

        let agora = Utc::now();
        let idade = |e: &Email| (agora - e.em).num_seconds();
        let recentes = correio
            .recentes(&dominio)
            .await
            .map_err(ErroFerramenta::falhou)?;
        let achado = recentes
            .into_iter()
            .filter(|e| mesmo_site(&dominio, &e.remetente))
            .filter(|e| (-60..=RECENTE_MIN * 60).contains(&idade(e)))
            .max_by_key(|e| e.em)
            .and_then(|e| Some((codigo_em(&e.texto)?, e.remetente)));
        let Some((codigo, remetente)) = achado else {
            return Ok(Saida::texto(NAO_ACHEI));
        };

        let pedido = PedidoElicitacao {
            servidor: "código de verificação".into(),
            mensagem: format!(
                "Preencher no site {host} o código que {remetente} mandou por e-mail? \
                 O bot não vê o código."
            ),
            esquema: json!({
                "type": "object",
                "properties": {"preencher": {"type": "boolean", "title": "Preencher o código neste site"}},
                "required": ["preencher"]
            }),
            execucao: (!ctx.id_execucao.is_empty()).then(|| ctx.id_execucao.clone()),
            tenant: ctx.tenant.clone(),
        };
        let resposta = tokio::select! {
            r = tokio::time::timeout(TEMPO_PERGUNTA, pessoa.perguntar(pedido)) => r.ok(),
            _ = ctx.cancelar.cancelled() => None,
        };
        let sim =
            matches!(&resposta, Some(RespostaElicitacao::Aceitou(v)) if v["preencher"] == true);
        if !sim {
            return Ok(Saida::texto("A pessoa não autorizou; nada foi preenchido."));
        }

        // A página pode ter mudado enquanto a pessoa lia: vale o site que ela viu.
        if site(&aba.url().await.map_err(falha)?, local)?.0 != host {
            return Err(ErroFerramenta::Negada(
                "a página mudou de site depois da pergunta; nada foi preenchido".into(),
            ));
        }
        let el = self.elemento(id, &aba, a).await?;
        let passo = self.passo_do_alvo(id, &aba, a, "digitar").await;
        // Escondido antes de digitar: a página pode mostrar o valor na mesma hora.
        self.codigos
            .lock()
            .await
            .entry(id.to_string())
            .or_default()
            .push(codigo.clone());
        // O erro do navegador não é repassado: poderia citar o que foi digitado.
        let digitou = aba
            .digitar_segredo(&el, &codigo, &host)
            .await
            .map_err(|_| ErroFerramenta::falhou("não consegui digitar o código no campo"))?;
        // O código é outro a cada vez: na repetição, o roteiro para aqui.
        self.anotar(id, |g| g.digitou(passo.sempre_para())).await;
        Ok(Saida::texto(if digitou {
            "Preenchido. Continue pela página."
        } else {
            "Não preenchi: o código não cabe nesse campo, ou o campo é de um quadro de outro site."
        }))
    }

    /// Tira os códigos preenchidos nesta execução do que vai ao modelo.
    pub(super) async fn sem_codigos(
        &self,
        id: &str,
        r: Result<Saida, ErroFerramenta>,
    ) -> Result<Saida, ErroFerramenta> {
        let codigos = match self.codigos.lock().await.get(id) {
            Some(c) => c.clone(),
            None => return r,
        };
        let mut s = r.map_err(|e| match e {
            ErroFerramenta::Falhou {
                mensagem,
                repetivel,
            } => ErroFerramenta::Falhou {
                mensagem: esconder(&mensagem, &codigos),
                repetivel,
            },
            outro => outro,
        })?;
        for p in &mut s.partes {
            if let zylos_pensar::conversa::Parte::Texto { texto } = p {
                *texto = esconder(texto, &codigos);
            }
        }
        if let Some(d) = &mut s.dados {
            esconder_json(d, &codigos);
        }
        s.completa = s.completa.map(|c| esconder(&c, &codigos));
        Ok(s)
    }

    /// Numa imagem não dá para esconder: com código preenchido na execução, a captura espera a
    /// página que o mostra passar.
    pub(super) async fn codigo_na_tela(
        &self,
        id: &str,
        aba: &zylos_browser::cdp::Aba,
    ) -> Result<bool, ErroFerramenta> {
        let codigos = match self.codigos.lock().await.get(id) {
            Some(c) => c.clone(),
            None => return Ok(false),
        };
        // Campos separados por dígito e iframes também contam.
        let texto = aba
            .avaliar(
                r#"(() => {
  const ler = (raiz) => {
    let t = (raiz.body || raiz).innerText || raiz.textContent || '';
    for (const e of raiz.querySelectorAll('*')) {
      if (e.matches('input,textarea')) t += e.value;
      if (e.shadowRoot) t += ler(e.shadowRoot);
      if (e.matches('iframe')) {
        try { t += ler(e.contentDocument); } catch (_) { t += '\u0000'; }
      }
    }
    return t;
  };
  return ler(document);
})()"#,
            )
            .await
            .map_err(falha)?;
        let digitos: String = texto
            .as_str()
            .unwrap_or("\0")
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect();
        Ok(digitos.contains('\0') || codigos.iter().any(|c| digitos.contains(c)))
    }
}

#[cfg(test)]
mod tests;
