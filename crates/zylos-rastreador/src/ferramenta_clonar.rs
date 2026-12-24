//! `web.clonar`: o agente copia um site da própria pessoa, abre a prévia no computador e
//! compara a cópia com o original (F39.98 a F39.102).

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::previa::{conferir_http, registrar_servidor};
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

use crate::clonar::{BaixadorWeb, Declaracao, PedidoClone, Relatorio, AVISO};
use crate::clone_fotos::FotografoNavegador;
use crate::clone_igual::{igualar, texto};
use crate::clone_pasta::{clonar_em, conferir, nome_do_site};
use crate::clone_previa::ServidorClone;

/// Máximo de arquivos (imagens, estilos, fontes) baixados por clone.
pub const MAX_RECURSOS: usize = 200;

pub struct Clonar {
    perfil: Perfil,
    op: OpcoesWeb,
    sessoes: Arc<Sessoes>,
}

impl Clonar {
    pub fn novo(op: OpcoesWeb, sessoes: Arc<Sessoes>) -> Self {
        let descricao = format!(
            "Copia uma página de um site da própria pessoa para o espaço de trabalho, abre a \
             prévia no computador e compara com o original, ajustando até 3 vezes. {AVISO} \
             Preencha 'declaracao' só com o que a pessoa disse nesta conversa; se ela não \
             disse, pergunte antes."
        );
        Clonar {
            perfil: Perfil::novo(
                "web.clonar",
                &descricao,
                json!({
                    "type": "object",
                    "properties": {
                        "url": {"type": "string", "format": "uri"},
                        "declaracao": {
                            "type": "string",
                            "enum": ["sou_dono", "tenho_permissao"],
                            "description": "O que a pessoa declarou: o site é dela, ou ela tem permissão do dono."
                        },
                        "pasta": {"type": "string", "description": "Pasta do clone, nova ou vazia. Padrão: clone/<site>."},
                        "manter_marcas": {"type": "boolean", "description": "Mantém logo, ícone e fontes. Só para o dono do site. Padrão: false."},
                        "comparar": {"type": "boolean", "description": "Compara com o original e ajusta. Padrão: true."}
                    },
                    "required": ["url", "declaracao"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_aprovacao_obrigatoria(true)
            .que_grava(&["pasta"])
            .com_conteudo_externo()
            .com_tempo_limite(Duration::from_secs(900)),
            op,
            sessoes,
        }
    }
}

/// O que o clone copiou, em português simples.
pub fn resumo(r: &Relatorio) -> String {
    let mut s = format!("{} arquivo(s) copiado(s).\n", r.recursos_baixados);
    if !r.marcas.is_empty() {
        s += &format!("{} marca(s) trocada(s) ou retirada(s):\n", r.marcas.len());
        for m in r.marcas.iter().take(10) {
            s += &format!("- {}: {}\n", m.tipo, m.motivo);
        }
    }
    if !r.recursos_falhos.is_empty() {
        s += &format!(
            "{} arquivo(s) não vieram e continuam apontando para o site original:\n",
            r.recursos_falhos.len()
        );
        for u in r.recursos_falhos.iter().take(10) {
            s += &format!("- {u}\n");
        }
    }
    s
}

#[async_trait]
impl Ferramenta for Clonar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let url = a["url"].as_str().unwrap_or_default();
        let declaracao = serde_json::from_value::<Declaracao>(a["declaracao"].clone())
            .map_err(|_| ErroFerramenta::ArgumentosInvalidos(AVISO.into()))?;
        let pasta = match a["pasta"].as_str().map(str::trim) {
            Some(p) if !p.is_empty() => p.replace('\\', "/"),
            _ => format!("clone/{}", nome_do_site(url)),
        };
        if pasta
            .split('/')
            .any(|c| c.starts_with('.') && !matches!(c, "." | ".."))
        {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "pasta que começa com ponto é reservada; escolha outra".into(),
            ));
        }
        let raiz = zylos_ferramentas::arquivos::raiz(ctx)?;
        let destino = zylos_ferramentas::arquivos::resolver(&raiz, &pasta)?;
        conferir(&destino).map_err(ErroFerramenta::ArgumentosInvalidos)?;

        let pedido = PedidoClone {
            url: url.to_string(),
            declaracao: Some(declaracao),
            manter_marcas: a["manter_marcas"].as_bool().unwrap_or(false),
            max_recursos: MAX_RECURSOS,
        };
        let baixador = BaixadorWeb {
            op: self.op.clone(),
        };
        ctx.avisar(format!("copiando {url}"));
        let relatorio = tokio::select! {
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::falhou("execução cancelada")),
            r = clonar_em(&pedido, &destino, &baixador) => r.map_err(ErroFerramenta::falhou)?,
        };

        let servidor = ServidorClone::abrir(&destino)
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("não abri a prévia: {e}")))?;
        let previa = servidor.url();
        let conferencia = conferir_http(previa).await;
        let na_lista =
            registrar_servidor(ctx, &pasta, previa, conferencia, servidor.parar_quando());

        let mut igualdade = None;
        let comparacao = if a["comparar"].as_bool().unwrap_or(true) {
            let fotos = FotografoNavegador(self.sessoes.clone());
            let avisar = |t: String| ctx.avisar(t);
            match igualar(
                &pedido,
                &destino,
                previa,
                &fotos,
                &baixador,
                &ctx.cancelar,
                &avisar,
            )
            .await
            {
                Ok(i) => {
                    let t = texto(&i);
                    igualdade = Some(i);
                    t
                }
                Err(e) => format!("Não comparei com o original: {e}. O clone está na pasta.\n"),
            }
        } else {
            String::new()
        };
        let fechar = if na_lista {
            "previa.fechar fecha"
        } else {
            "a prévia do app desta pasta continua aberta à parte; esta fecha sozinha em 4 horas"
        };
        Ok(Saida::texto(format!(
            "Clone de {url} em {pasta}/. Prévia neste computador: {previa} ({fechar}).\n{}{comparacao}",
            resumo(&relatorio)
        ))
        .com_dados(json!({
            "pasta": pasta,
            "previa": previa,
            "clone": relatorio,
            "igualdade": igualdade,
        })))
    }
}
