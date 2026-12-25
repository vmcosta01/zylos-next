//! `web.clonar`: o agente copia um site da própria pessoa, abre a prévia no computador e
//! compara a cópia com o original (F39.98 a F39.103).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::previa::{conferir_http, registrar_servidor};
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{
    Contexto, DeclaracaoPessoa, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida,
};

use crate::clonar::{BaixadorWeb, Declaracao, PedidoClone, Relatorio, AVISO};
use crate::clone_cache::{BaixadorComCache, CacheClone, FotografoComCache};
use crate::clone_fotos::FotografoNavegador;
use crate::clone_igual::{igualar, texto};
use crate::clone_pasta::{clonar_em, conferir, nome_do_site};
use crate::clone_previa::ServidorClone;
use crate::ferramenta::dono_do_contexto;

/// Máximo de arquivos (imagens, estilos, fontes) baixados por clone.
pub const MAX_RECURSOS: usize = 200;

pub struct Clonar {
    perfil: Perfil,
    op: OpcoesWeb,
    sessoes: Arc<Sessoes>,
    pasta_cache: PathBuf,
}

impl Clonar {
    /// `pasta_cache`: onde fica a cópia do original ([`crate::clone_cache::pasta_do_ambiente`]).
    pub fn novo(op: OpcoesWeb, sessoes: Arc<Sessoes>, pasta_cache: PathBuf) -> Self {
        let descricao = format!(
            "Copia uma página de um site da própria pessoa para o espaço de trabalho, abre a \
             prévia no computador e compara com o original, ajustando até 3 vezes. {AVISO} \
             Quem confirma é a pessoa: depois da aprovação, o zylos pergunta a ela de quem é o \
             site e se o logo e as fontes ficam. Não responda por ela."
        );
        Clonar {
            perfil: Perfil::novo(
                "web.clonar",
                &descricao,
                json!({
                    "type": "object",
                    "properties": {
                        "url": {"type": "string", "format": "uri"},
                        "pasta": {"type": "string", "description": "Pasta do clone, nova ou vazia. Padrão: clone/<site>."},
                        "comparar": {"type": "boolean", "description": "Compara com o original e ajusta. Padrão: true."},
                        "atualizar": {"type": "boolean", "description": "Carrega o site de novo em vez de usar a cópia do original guardada por 2 dias. Use quando o site mudou. Padrão: false."}
                    },
                    "required": ["url"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_aprovacao_obrigatoria(true)
            .com_declaracao(pergunta())
            .com_evidencia()
            .que_grava(&["pasta"])
            .com_conteudo_externo()
            .com_tempo_limite(Duration::from_secs(900)),
            op,
            sessoes,
            pasta_cache,
        }
    }
}

const SOU_DONO: &str = "sou_dono";
const SOU_DONO_COM_MARCAS: &str = "sou_dono_com_marcas";
const TENHO_PERMISSAO: &str = "tenho_permissao";

fn pergunta() -> DeclaracaoPessoa {
    let opcao = |v: &str, r: &str| (v.to_string(), r.to_string());
    DeclaracaoPessoa {
        pergunta: "De quem é o site {url}? Clonar copia textos, imagens e o visual dele, e só \
                   pode ser feito em site seu ou com permissão escrita do dono."
            .into(),
        opcoes: vec![
            opcao(SOU_DONO, "O site é meu"),
            opcao(
                SOU_DONO_COM_MARCAS,
                "O site é meu; copie também logo e fontes",
            ),
            opcao(TENHO_PERMISSAO, "Tenho permissão escrita do dono"),
        ],
        recusa: "Nenhuma das duas: não copie".into(),
    }
}

/// O que a pessoa declarou, e se as marcas ficam. O modelo não tem como preencher isto.
fn declarado(ctx: &Contexto) -> Result<(Declaracao, bool), ErroFerramenta> {
    match ctx.declaracao.as_deref() {
        Some(SOU_DONO) => Ok((Declaracao::SouDono, false)),
        Some(SOU_DONO_COM_MARCAS) => Ok((Declaracao::SouDono, true)),
        Some(TENHO_PERMISSAO) => Ok((Declaracao::TenhoPermissao, false)),
        _ => Err(ErroFerramenta::falhou(format!(
            "{AVISO} Só a pessoa declara isso, numa conversa com o bot ou no comando `zylos-cli \
             clonar`."
        ))),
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
        let (declaracao, manter_marcas) = declarado(ctx)?;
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
            manter_marcas,
            max_recursos: MAX_RECURSOS,
        };
        // Refazer o clone não carrega o original de novo (F39.103).
        let cache = CacheClone::abrir(
            self.pasta_cache.clone(),
            &dono_do_contexto(ctx),
            a["atualizar"].as_bool().unwrap_or(false),
        );
        let web = BaixadorWeb {
            op: self.op.clone(),
        };
        let baixador = BaixadorComCache {
            cache: &cache,
            dentro: &web,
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
            let navegador = FotografoNavegador(self.sessoes.clone());
            let fotos = FotografoComCache {
                cache: &cache,
                dentro: &navegador,
            };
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
        // O arquivo baixado e as marcas trocadas (F39.101): prova do que foi copiado e de quem
        // declarou poder.
        let evidencia = json!({
            "url": relatorio.url,
            "declaracao": relatorio.declaracao,
            "manteve_marcas": manter_marcas,
            "sha256_original": relatorio.sha256_original,
            "marcas_trocadas": relatorio.marcas,
        });
        Ok(Saida::texto(format!(
            "Clone de {url} em {pasta}/. Prévia neste computador: {previa} ({fechar}).\n{}{comparacao}{}",
            resumo(&relatorio),
            cache.aviso().unwrap_or_default()
        ))
        .com_dados(json!({
            "pasta": pasta,
            "previa": previa,
            "clone": relatorio,
            "igualdade": igualdade,
            "evidencia": evidencia,
        })))
    }
}
