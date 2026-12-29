//! O pedido a um serviço em que a pessoa tem conta (F93): a credencial só vai para o endereço do
//! serviço, e o que muda alguma coisa lá não se repete sozinho.

use tokio_util::sync::CancellationToken;

use crate::http::{
    cita_segredo, enviar, puxa_segredo, OpcoesHttp, Pedido, RegraSegredo, Resposta, Segredos,
};
use crate::{mcp_oauth, Contexto, ErroFerramenta};

const SEGREDO: &str = "CREDENCIAL_DO_SERVICO";

pub(crate) struct Conta<'a> {
    /// Como a pessoa chama o serviço, nas mensagens.
    pub nome: &'static str,
    /// O login da tela Integrações que renova a credencial; `None` se ela é uma chave do cofre.
    pub login: Option<&'static str>,
    pub credencial: String,
    /// O cabeçalho da credencial e o que vem antes dela: `("Authorization", "Bearer ")`.
    pub cabecalho: (&'static str, &'static str),
    pub rede: &'a OpcoesHttp,
    pub cancelar: &'a CancellationToken,
}

/// Segredo nenhum sai para outro endereço.
pub(crate) struct SoPara(pub url::Origin);

impl RegraSegredo for SoPara {
    fn pode(&self, _nome: &str, url: &url::Url) -> Result<(), String> {
        self.host_permitido(url)
    }

    fn host_permitido(&self, url: &url::Url) -> Result<(), String> {
        if url.origin() == self.0 {
            Ok(())
        } else {
            Err("endereço fora do serviço".into())
        }
    }
}

impl<'a> Conta<'a> {
    pub async fn do_login(
        login: &'static str,
        nome: &'static str,
        rede: &'a OpcoesHttp,
        cancelar: &'a CancellationToken,
    ) -> Result<Conta<'a>, ErroFerramenta> {
        let credencial = mcp_oauth::token_valido(login, &cliente()?)
            .await
            .ok_or_else(|| sem_login(nome))?;
        Ok(Conta {
            nome,
            login: Some(login),
            credencial,
            cabecalho: ("Authorization", "Bearer "),
            rede,
            cancelar,
        })
    }

    /// Um pedido que não muda nada no serviço. O 401 só volta quando a credencial é uma chave.
    pub async fn ler(&mut self, mut pedido: Pedido) -> Result<Resposta, ErroFerramenta> {
        if cita_segredo(&pedido.url)
            || pedido.consulta.iter().any(|(_, v)| cita_segredo(v))
            || pedido.corpo.as_ref().is_some_and(puxa_segredo)
        {
            return Err(ErroFerramenta::Negada(
                "o pedido cita um segredo do cofre, que sairia junto".into(),
            ));
        }
        let regra = SoPara(
            url::Url::parse(&pedido.url)
                .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("endereço: {e}")))?
                .origin(),
        );
        let (cabecalho, prefixo) = self.cabecalho;
        pedido.cabecalhos.push((
            cabecalho.into(),
            format!("{prefixo}{{{{cofre:{SEGREDO}}}}}"),
        ));
        let mut renovou = false;
        loop {
            let s = Segredos::de_pares(&[(SEGREDO, self.credencial.as_str())]);
            let r = tokio::select! {
                r = enviar(&pedido, self.rede, &s, &regra) => r?,
                _ = self.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
            };
            match (r.status, self.login) {
                (401, Some(login)) if !renovou => {
                    renovou = true;
                    self.credencial = mcp_oauth::renovar_agora(login, &cliente()?)
                        .await
                        .ok_or_else(|| sem_login(self.nome))?;
                }
                (401, Some(_)) => return Err(sem_login(self.nome)),
                (429 | 500.., _) => {
                    let motivo: String = r.corpo.chars().take(300).collect();
                    return Err(ErroFerramenta::passageiro(format!(
                        "{} está ocupado ou fora do ar (código {}): {motivo}",
                        self.nome, r.status
                    )));
                }
                _ => return Ok(r),
            }
        }
    }

    /// Um pedido que cria, muda ou envia.
    pub async fn mudar(&mut self, pedido: Pedido) -> Result<Resposta, ErroFerramenta> {
        match self.ler(pedido).await {
            // O pedido pode ter chegado: repetir sozinho faria duas vezes.
            Err(ErroFerramenta::Falhou {
                mensagem,
                repetivel: true,
            }) => Err(ErroFerramenta::falhou(format!(
                "{mensagem}. Pode ter sido feito mesmo assim: confira antes de repetir"
            ))),
            outro => outro,
        }
    }
}

/// A rede padrão, com folga: um JSON cortado no meio não se lê.
pub(crate) fn rede_do_servico() -> OpcoesHttp {
    const MAXIMO: usize = 8 * 1024 * 1024;
    OpcoesHttp {
        max_bytes: MAXIMO,
        max_caracteres: MAXIMO,
        ..Default::default()
    }
}

/// Uma chave que a pessoa guarda no cofre; `onde` diz onde ela consegue a chave.
pub(crate) fn chave(ctx: &Contexto, nome: &str, onde: &str) -> Result<String, ErroFerramenta> {
    ctx.segredos.valor(nome).ok_or_else(|| {
        ErroFerramenta::falhou(format!(
            "falta {nome} no cofre: {onde}. A pessoa guarda em Preferências → Cofre"
        ))
    })
}

fn sem_login(nome: &str) -> ErroFerramenta {
    ErroFerramenta::falhou(format!(
        "falta entrar na conta: conecte \"{nome}\" na tela Integrações"
    ))
}

/// O pedido de token leva o segredo do login: não segue redirecionamento.
fn cliente() -> Result<reqwest::Client, ErroFerramenta> {
    mcp_oauth::cliente_do_login().map_err(ErroFerramenta::falhou)
}
