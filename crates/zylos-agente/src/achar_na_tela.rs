//! F67.10: `computador.achar`, achar um elemento da tela pela descrição ("o botão Salvar").
//!
//! Procura primeiro pelo nome na lista de elementos da janela (207): um só resultado é o alvo.
//! Senão, olha o print do app desktop: recorta a região quando pedida, pergunta o ponto ao
//! modelo de visão do próprio bot e confere que caiu dentro da imagem. Sem achar, diz que não achou
//! em vez de chutar. Não clica: devolve o ponto para `computador.clicar`, que continua com
//! as regras e a aprovação do desktop.

use std::sync::Arc;

use serde_json::{json, Value};
use zylos_ferramentas::computador::{achar, Canal};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_pensar::conversa::{Mensagem, Parte};

use crate::{Cerebro, Precificador};

/// Nome da ferramenta.
pub const ACHAR: &str = "computador.achar";

pub struct AcharNaTela {
    perfil: Perfil,
    canal: Canal,
    cerebro: Arc<dyn Cerebro>,
    precificador: Option<Arc<dyn Precificador>>,
}

impl AcharNaTela {
    /// `precificador` põe o custo da consulta em `dados` (entra na conta da execução).
    pub fn novo(
        canal: Canal,
        cerebro: Arc<dyn Cerebro>,
        precificador: Option<Arc<dyn Precificador>>,
    ) -> Self {
        let esquema = json!({
            "type": "object",
            "properties": {
                "descricao": {"type": "string", "minLength": 1, "maxLength": 500},
                "regiao": {
                    "type": "object",
                    "properties": {
                        "x": {"type": "integer", "minimum": 0},
                        "y": {"type": "integer", "minimum": 0},
                        "largura": {"type": "integer", "minimum": 1},
                        "altura": {"type": "integer", "minimum": 1}
                    },
                    "required": ["x", "y", "largura", "altura"],
                    "additionalProperties": false
                }
            },
            "required": ["descricao"],
            "additionalProperties": false
        });
        AcharNaTela {
            perfil: Perfil::novo(
                ACHAR,
                "Acha um elemento da tela pela descrição (ex.: \"o botão Salvar\") e devolve o \
                 \"elemento\" ou o ponto para computador.clicar. Procura primeiro pelo nome na lista de elementos \
                 da janela; só sem um resultado único tira o ponto do print pelo modelo de visão \
                 e confere que caiu dentro da tela. Se não achar, diz que não achou em vez de chutar. `regiao` (opcional, em pixels \
                 do print) limita a busca a um pedaço da tela.",
                esquema,
                Efeito::Leitura,
            )
            // Como computador.capturar_tela: pede aprovação, e uma aprovação vale para a
            // execução inteira.
            .com_aprovacao_por_padrao(true)
            .com_equivalencia(&["__execucao"])
            .com_tempo_limite(std::time::Duration::from_secs(120)),
            canal,
            cerebro,
            precificador,
        }
    }
}

impl AcharNaTela {
    /// O elemento da janela em foco com o nome da descrição, quando é um só. Nenhum, mais de um
    /// ou qualquer erro devolve `None`, e quem procura é o modelo de visão.
    async fn na_lista(&self, descricao: &str, ctx: &Contexto) -> Option<Value> {
        let mut pedido = json!({});
        let mut achados = Vec::new();
        // O Windows costuma esconder a extensão: "relatorio.txt" aparece como "relatorio".
        let curta = achar::sem_extensao(descricao);
        let mut sem_extensao = Vec::new();
        // O desktop guarda até 512 elementos, 60 por página.
        for _ in 0..9 {
            let resposta = self.canal.pedir("ler_elementos", pedido, ctx).await.ok()?;
            let dados = resposta.dados?;
            for e in dados["elementos"].as_array()? {
                if !e["token"].is_string() || e["habilitado"] == false {
                    continue;
                }
                let nome = e["nome"].as_str().unwrap_or("");
                if achar::nome_casa(descricao, nome) {
                    achados.push(e.clone());
                } else if curta.as_deref().is_some_and(|c| achar::nome_casa(c, nome)) {
                    sem_extensao.push(e.clone());
                }
            }
            if !dados["cursor"].is_string() {
                break;
            }
            pedido = json!({"cursor": dados["cursor"]});
        }
        // O nome inteiro decide; sem a extensão, só quando ele não acha nada.
        if achados.is_empty() {
            achados = sem_extensao;
        }
        match achados.len() {
            1 => achados.pop(),
            _ => None,
        }
    }
}

#[async_trait::async_trait]
impl Ferramenta for AcharNaTela {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let descricao = a["descricao"].as_str().unwrap_or("").trim();
        if descricao.is_empty() {
            return Err(ErroFerramenta::falhou("descreva o que achar"));
        }
        let regiao = match a.get("regiao").filter(|v| !v.is_null()) {
            Some(v) => Some(
                serde_json::from_value::<achar::Regiao>(v.clone())
                    .map_err(|_| ErroFerramenta::falhou("regiao inválida"))?,
            ),
            None => None,
        };
        let resposta = self.canal.pedir("capturar_tela", json!({}), ctx).await?;
        let print = resposta.dados.as_ref().and_then(|d| d["print"].as_u64());
        if let Some(e) = self.na_lista(descricao, ctx).await {
            let p = print
                .map(|n| format!(" e \"print\": {n}"))
                .unwrap_or_default();
            return Ok(Saida::texto(format!(
                "Achei \"{descricao}\" na lista da janela: {} \"{}\". Para clicar, use \
                 computador.clicar com \"elemento\": {}{p}.",
                e["papel"].as_str().unwrap_or("elemento"),
                e["nome"].as_str().unwrap_or(""),
                e["token"]
            ))
            .com_dados(json!({"achado": true, "elemento": e["token"], "print": print})));
        }
        let b64 = resposta
            .imagem_png
            .ok_or_else(|| ErroFerramenta::falhou("o desktop não devolveu o print"))?;
        // Com região, o modelo vê só o recorte; o ponto volta somado ao canto dele.
        let (imagem, dx, dy) = match regiao {
            Some(r) => {
                let (recorte, usada) = achar::recortar(&b64, &r).map_err(ErroFerramenta::falhou)?;
                (recorte, usada.x, usada.y)
            }
            None => (b64, 0, 0),
        };
        let (largura, altura) =
            achar::tamanho_png(&imagem).ok_or_else(|| ErroFerramenta::falhou("print inválido"))?;
        let msgs = [Mensagem::Usuario {
            partes: vec![
                Parte::Imagem {
                    mime: "image/png".into(),
                    base64: imagem,
                },
                Parte::texto(achar::instrucao(descricao)),
            ],
        }];
        let r = tokio::select! {
            biased;
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
            r = self.cerebro.pensar("", &msgs, &[]) => r,
        }
        .map_err(|e| ErroFerramenta::falhou(format!("modelo de visão: {e:?}")))?;
        let achado =
            achar::ler_resposta(&r.texto(), largura, altura).map_err(ErroFerramenta::falhou)?;
        let custo = r.uso.as_ref().and_then(|u| {
            self.precificador
                .as_ref()
                .and_then(|p| p.custo_usd(self.cerebro.provedor(), self.cerebro.modelo(), u))
        });
        let uso = r.uso.unwrap_or_default();
        match achado {
            achar::Achado::NaoEncontrado => Ok(Saida::texto(format!(
                "Não encontrei \"{descricao}\" na tela. Nada foi clicado."
            ))
            .com_dados(json!({"achado": false, "print": print, "uso": uso, "custo_usd": custo}))),
            achar::Achado::Ponto { x, y } => {
                let (x, y) = (x + dx, y + dy);
                let p = print
                    .map(|n| format!(" e \"print\": {n}"))
                    .unwrap_or_default();
                Ok(Saida::texto(format!(
                    "Achei \"{descricao}\" em ({x}, {y}). Para clicar, use computador.clicar \
                     com x={x} e y={y}{p}."
                ))
                .com_dados(json!({"achado": true, "x": x, "y": y, "print": print, "uso": uso, "custo_usd": custo})))
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use async_trait::async_trait;
    use axum::{routing::post, Json, Router};
    use base64::Engine;
    use std::sync::Mutex;
    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, RespostaConversa};
    use zylos_pensar::linguas::ErroProvedor;

    /// Print de 200x100 em PNG base64.
    fn print() -> String {
        let img = image::RgbImage::new(200, 100);
        let mut buf = std::io::Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
        base64::engine::general_purpose::STANDARD.encode(buf.into_inner())
    }

    /// Desktop falso: uma página de elementos por item de `paginas`.
    async fn desktop(paginas: Vec<Value>) -> String {
        let png = print();
        let app = Router::new().route(
            "/acao",
            post(move |Json(v): Json<Value>| {
                let png = png.clone();
                let paginas = paginas.clone();
                async move {
                    if v["acao"] == "ler_elementos" {
                        let n: usize = v["argumentos"]["cursor"]
                            .as_str()
                            .map_or(0, |c| c.parse().unwrap());
                        let cursor = (n + 1 < paginas.len()).then(|| (n + 1).to_string());
                        return Json(json!({
                            "texto": "Elementos",
                            "dados": {"elementos": paginas.get(n).unwrap_or(&json!([])), "cursor": cursor}
                        }));
                    }
                    assert_eq!(v["acao"], "capturar_tela");
                    Json(json!({"texto": "Tela", "imagem_png": png, "dados": {"print": 7}}))
                }
            }),
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        url
    }

    /// Modelo de visão falso: responde o texto combinado e guarda o tamanho da imagem que viu.
    struct Visao {
        resposta: String,
        visto: Mutex<Option<(u32, u32)>>,
    }

    #[async_trait]
    impl Cerebro for Visao {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "visao"
        }
        async fn pensar(
            &self,
            _: &str,
            msgs: &[Mensagem],
            _: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            if let Some(Mensagem::Usuario { partes }) = msgs.first() {
                for p in partes {
                    if let Parte::Imagem { base64, .. } = p {
                        *self.visto.lock().unwrap() = achar::tamanho_png(base64);
                    }
                }
            }
            Ok(RespostaConversa {
                partes: vec![Parte::texto(self.resposta.clone())],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
    }

    async fn achar_com(
        resposta: &str,
        a: Value,
    ) -> (Result<Saida, ErroFerramenta>, Option<(u32, u32)>) {
        achar_entre(vec![], resposta, a).await
    }

    async fn achar_entre(
        paginas: Vec<Value>,
        resposta: &str,
        a: Value,
    ) -> (Result<Saida, ErroFerramenta>, Option<(u32, u32)>) {
        let canal = Canal::novo(desktop(paginas).await, "token-de-teste-0123456789");
        let visao = Arc::new(Visao {
            resposta: resposta.into(),
            visto: Mutex::new(None),
        });
        let f = AcharNaTela::novo(canal, visao.clone(), None);
        let r = f.executar(a, &Contexto::default()).await;
        let visto = *visao.visto.lock().unwrap();
        (r, visto)
    }

    #[tokio::test]
    async fn cinco_telas_com_modelo_falso_acertam() {
        let casos = [
            ("o botão Salvar", r#"{"x": 50, "y": 200}"#, None, (10, 20)),
            (
                "o menu Arquivo",
                r#"Aqui: {"x": 997, "y": 0}"#,
                None,
                (199, 0),
            ),
            (
                "o campo de busca",
                r#"{"x": 100, "y": 125}"#,
                Some(json!({"x": 100, "y": 50, "largura": 50, "altura": 40})),
                (105, 55),
            ),
            ("o ícone da lixeira", r#"{"x": 0, "y": 990}"#, None, (0, 99)),
            (
                "o link Sair",
                r#"{"x": 100, "y": 100}"#,
                Some(json!({"x": 190, "y": 90, "largura": 500, "altura": 500})),
                (191, 91),
            ),
        ];
        for (descricao, resposta, regiao, (x, y)) in casos {
            let mut a = json!({"descricao": descricao});
            if let Some(r) = regiao.clone() {
                a["regiao"] = r;
            }
            let (r, _) = achar_com(resposta, a).await;
            let s = r.unwrap();
            let d = s.dados.clone().unwrap();
            assert_eq!(
                (d["x"].as_u64(), d["y"].as_u64()),
                (Some(x as u64), Some(y as u64)),
                "{descricao}"
            );
            assert_eq!(d["print"], 7);
        }
    }

    #[tokio::test]
    async fn nome_unico_na_lista_dispensa_a_visao() {
        let item = |token: &str, nome: &str| json!({"token": token, "papel": "item", "nome": nome, "habilitado": true});
        let a = json!({"descricao": "o arquivo relatorio.txt"});
        let paginas = vec![
            json!([item("e-1", "Arquivo")]),
            json!([item("e-2", "relatorio.txt")]),
        ];
        let (r, visto) = achar_entre(paginas, "", a.clone()).await;
        let s = r.unwrap();
        let texto = format!("{:?}", s.partes);
        assert!(texto.contains("Achei") && texto.contains("e-2"), "{texto}");
        assert_eq!(s.dados.unwrap()["elemento"], "e-2");
        assert_eq!(visto, None);
        // Dois iguais: quem escolhe é a visão.
        let dois = vec![json!([
            item("e-1", "relatorio.txt"),
            item("e-2", "relatorio.txt")
        ])];
        let (r, visto) = achar_entre(dois, r#"{"x": 50, "y": 200}"#, a.clone()).await;
        assert_eq!(r.unwrap().dados.unwrap()["x"], 10);
        assert!(visto.is_some());
        // Sem extensão na lista: o nome sem a extensão acha o item, sem visão.
        let sem = vec![json!([item("e-3", "relatorio")])];
        let (r, visto) = achar_entre(sem, "", a.clone()).await;
        assert_eq!(r.unwrap().dados.unwrap()["elemento"], "e-3");
        assert_eq!(visto, None);
        // Dois sem extensão: quem escolhe é a visão.
        let dois_sem = vec![json!([item("e-4", "relatorio"), item("e-5", "relatorio")])];
        let (r, visto) = achar_entre(dois_sem, r#"{"x": 50, "y": 200}"#, a).await;
        assert_eq!(r.unwrap().dados.unwrap()["x"], 10);
        assert!(visto.is_some());
    }

    #[tokio::test]
    async fn o_modelo_ve_so_o_recorte() {
        let a =
            json!({"descricao": "x", "regiao": {"x": 190, "y": 90, "largura": 500, "altura": 500}});
        let (_, visto) = achar_com(r#"{"x": 100, "y": 100}"#, a).await;
        assert_eq!(visto, Some((10, 10)));
    }

    #[tokio::test]
    async fn ponto_fora_da_tela_vira_erro() {
        let (r, _) = achar_com(
            r#"{"x": 1001, "y": 10}"#,
            json!({"descricao": "o botão OK"}),
        )
        .await;
        assert!(r.is_err());
        // Fora do recorte também, mesmo que caísse dentro da tela inteira.
        let a = json!({"descricao": "o botão OK", "regiao": {"x": 0, "y": 0, "largura": 20, "altura": 20}});
        let (r, _) = achar_com(r#"{"x": 1500, "y": 250}"#, a).await;
        assert!(r.is_err());
    }

    #[test]
    fn pede_aprovacao_como_o_print() {
        let canal = Canal::novo("http://127.0.0.1:9", "token-de-teste-0123456789");
        let visao = Arc::new(Visao {
            resposta: String::new(),
            visto: Mutex::new(None),
        });
        assert!(AcharNaTela::novo(canal, visao, None)
            .perfil()
            .pede_aprovacao_por_padrao());
    }

    #[tokio::test]
    async fn sem_achar_nao_chuta() {
        let (r, _) = achar_com(
            r#"{"nao_encontrado": true}"#,
            json!({"descricao": "o botão Z"}),
        )
        .await;
        let s = r.unwrap();
        assert_eq!(s.dados.unwrap()["achado"], false);
    }
}
