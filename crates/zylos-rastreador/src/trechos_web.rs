//! 104.9: a busca que já traz o texto. `web.buscar` lê as primeiras páginas e junta a cada
//! resultado os parágrafos que falam da pergunta; `web.ler` aceita `pergunta` e devolve só os
//! parágrafos dela quando a página é longa. Entra só no bot que liga `[pesquisa] trechos`.

use std::time::Duration;

use async_trait::async_trait;
use futures::future::join_all;
use serde_json::{json, Value};
use zylos_ferramentas::web::{resultados_da_busca, texto_dos_resultados};
use zylos_ferramentas::{Contexto, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::conversa::Parte;

use crate::ajuste::ajustado;

const BUSCAR: &str = "web.buscar";
const LER: &str = "web.ler";
/// Quantas páginas a busca lê.
const PAGINAS: usize = 3;
/// A página que demora mais que isto fica só com o resumo do buscador.
const TEMPO_POR_PAGINA: Duration = Duration::from_secs(12);
const TRECHO_DA_BUSCA: usize = 1_500;
const TRECHO_DA_LEITURA: usize = 6_000;

/// Troca `web.buscar` e `web.ler` pelas versões com trecho. Sem as duas, nada muda: a busca só
/// lê páginas em nome de um bot que poderia lê-las.
pub fn com_trechos(ferramentas: Registro) -> Registro {
    let base = ferramentas.filtrar(|n| n == BUSCAR || n == LER);
    let (Some(buscar), Some(ler)) = (base.perfil(BUSCAR), base.perfil(LER)) else {
        return ferramentas;
    };
    let mut buscar = buscar.clone();
    buscar.descricao = "Busca na web e devolve título, URL, resumo e, das primeiras páginas, os \
                        trechos que falam da consulta. Escreva a consulta com as palavras do que \
                        quer saber. Use web.ler quando o trecho não bastar e cite as fontes."
        .into();
    buscar.tempo_limite += TEMPO_POR_PAGINA;
    let mut ler = ler.clone();
    ler.esquema["properties"]["pergunta"] = json!({
        "type": "string", "minLength": 1, "maxLength": 400,
        "description": "O que você quer saber da página: se ela for longa, vêm só os trechos disto."
    });
    let mut novas = ferramentas.filtrar(|n| n != BUSCAR && n != LER);
    let trocou = novas
        .registrar(BuscarComTrechos {
            perfil: buscar,
            base: base.clone(),
        })
        .and_then(|()| novas.registrar(LerComPergunta { perfil: ler, base }));
    match trocou {
        Ok(()) => novas,
        Err(erro) => {
            tracing::error!(%erro, "a busca com trechos não entrou");
            ferramentas
        }
    }
}

struct BuscarComTrechos {
    perfil: Perfil,
    base: Registro,
}

#[async_trait]
impl Ferramenta for BuscarComTrechos {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let consulta = a["consulta"].as_str().unwrap_or_default().to_string();
        let s = self.base.chamar(BUSCAR, a, ctx).await?;
        let mut itens = resultados_da_busca(&s);
        let trechos = join_all(itens.iter().take(PAGINAS).map(|x| async {
            let ler = self.base.chamar(LER, json!({ "url": x.url }), ctx);
            let pagina = tokio::time::timeout(TEMPO_POR_PAGINA, ler)
                .await
                .ok()?
                .ok()?;
            let texto = texto_de(&pagina);
            let (_, corpo) = separar_cabecalho(&texto);
            let sem_links = corpo.rsplit_once("\n\nLinks:\n").map_or(corpo, |(c, _)| c);
            let trecho = cortar(
                &ajustado(sem_links, &consulta, TRECHO_DA_BUSCA),
                TRECHO_DA_BUSCA,
            );
            (!trecho.is_empty()).then_some(trecho)
        }))
        .await;
        if trechos.iter().all(Option::is_none) {
            return Ok(s);
        }
        for (x, trecho) in itens.iter_mut().zip(trechos) {
            if let Some(t) = trecho {
                x.snippet = format!("{}\n   Trechos da página:\n{t}\n", x.snippet);
            }
        }
        Ok(Saida::texto(texto_dos_resultados(&itens)).com_dados(json!({ "resultados": itens })))
    }
}

struct LerComPergunta {
    perfil: Perfil,
    base: Registro,
}

#[async_trait]
impl Ferramenta for LerComPergunta {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, mut a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pergunta = a.as_object_mut().and_then(|o| o.remove("pergunta"));
        let mut s = self.base.chamar(LER, a, ctx).await?;
        let texto = texto_de(&s);
        let Some(pergunta) = pergunta.as_ref().and_then(Value::as_str) else {
            return Ok(s);
        };
        if texto.len() <= TRECHO_DA_LEITURA {
            return Ok(s);
        }
        let (cabecalho, corpo) = separar_cabecalho(&texto);
        let trechos = so_links_citados(&ajustado(corpo, pergunta, TRECHO_DA_LEITURA));
        // Nada fala da pergunta: a página inteira, para o modelo ver com os próprios olhos.
        if trechos.is_empty() {
            return Ok(s);
        }
        s.partes = vec![Parte::texto(format!(
            "{cabecalho}[só os trechos que falam da pergunta; sem `pergunta` vem a página inteira]\n\n{}",
            cortar(&trechos, 2 * TRECHO_DA_LEITURA)
        ))];
        Ok(s)
    }
}

fn texto_de(s: &Saida) -> String {
    s.partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect()
}

/// O título, a fonte e os avisos que `web.ler` põe antes do texto da página.
fn separar_cabecalho(texto: &str) -> (&str, &str) {
    let fim = texto
        .find("Fonte: ")
        .and_then(|i| Some(i + texto[i..].find("\n\n")? + 2));
    texto.split_at(fim.unwrap_or(0))
}

/// Parágrafo maior que o teto entra sozinho em [`ajustado`]: aqui ele é cortado.
fn cortar(t: &str, max: usize) -> String {
    if t.len() <= max {
        return t.to_string();
    }
    let mut fim = max;
    while !t.is_char_boundary(fim) {
        fim -= 1;
    }
    format!("{}…", &t[..fim])
}

/// Da lista do fim, só os links que os trechos citam.
fn so_links_citados(t: &str) -> String {
    let Some((corpo, links)) = t.split_once("\n\nLinks:\n") else {
        return t.to_string();
    };
    let citados: Vec<&str> = links
        .lines()
        .filter(|l| l.split_once(' ').is_some_and(|(n, _)| corpo.contains(n)))
        .collect();
    format!("{corpo}\n\nLinks:\n{}", citados.join("\n"))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::{Arc, Mutex};
    use zylos_ferramentas::Efeito;

    /// A web de mentira: a busca acha quatro páginas; a 2 não abre e a 3 não fala do assunto.
    struct Web(Perfil, Arc<Mutex<Vec<String>>>);

    #[async_trait]
    impl Ferramenta for Web {
        fn perfil(&self) -> &Perfil {
            &self.0
        }
        async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
            if self.0.nome == BUSCAR {
                let r: Vec<Value> = (1..=4)
                    .map(|n| {
                        json!({"title": format!("T{n}"), "url": format!("https://p.example/{n}"),
                               "snippet": format!("resumo {n}"), "provider": "p", "score": 1.0})
                    })
                    .collect();
                return Ok(Saida::texto("lista").com_dados(json!({ "resultados": r })));
            }
            assert!(
                a.get("pergunta").is_none(),
                "a leitura de verdade não conhece o campo"
            );
            let url = a["url"].as_str().unwrap_or_default().to_string();
            self.1.lock().unwrap().push(url.clone());
            let miolo = match url.as_str() {
                "https://p.example/2" => return Err(ErroFerramenta::falhou("HTTP 500")),
                "https://p.example/3" => "Receita de bolo de fubá.".to_string(),
                _ => format!(
                    "{}\n\nA ponte tem 3.300 metros de extensão [2].\n\nLinks:\n\
                     [1] https://l.example/a\n[2] https://l.example/b\n",
                    "Texto sobre outro tema qualquer.\n\n"
                        .repeat(300)
                        .trim_end()
                ),
            };
            Ok(Saida::texto(format!("# Ponte\n\nFonte: {url}\n\n{miolo}"))
                .com_dados(json!({ "url": url })))
        }
    }

    fn web(nomes: &[&str]) -> (Registro, Arc<Mutex<Vec<String>>>) {
        let lidas = Arc::new(Mutex::new(Vec::new()));
        let mut r = Registro::novo();
        for n in nomes {
            let esquema = json!({"type": "object", "properties": {"url": {"type": "string"}}});
            let p = Perfil::novo(*n, "", esquema, Efeito::Rede);
            r.registrar(Web(p, lidas.clone())).unwrap();
        }
        (r, lidas)
    }

    async fn chamar(r: &Registro, nome: &str, a: Value) -> Saida {
        r.chamar(nome, a, &Contexto::default()).await.unwrap()
    }

    #[tokio::test]
    async fn busca_traz_o_trecho_da_pergunta() {
        let (r, lidas) = web(&[BUSCAR, LER]);
        let r = com_trechos(r);
        let s = chamar(&r, BUSCAR, json!({"consulta": "extensão da ponte"})).await;
        let t = texto_de(&s);
        assert!(
            t.starts_with(
                "1. T1\n   https://p.example/1\n   resumo 1\n   Trechos da página:\n\
                 A ponte tem 3.300 metros de extensão [2].\n"
            ),
            "{t}"
        );
        assert_eq!(t.matches("Trechos da página").count(), 1, "{t}");
        assert!(t.contains("resumo 2") && t.contains("resumo 3") && t.contains("resumo 4"));
        assert!(!t.contains("outro tema") && !t.contains("Links:"));
        assert_eq!(lidas.lock().unwrap().len(), 3, "a quarta página não é lida");
        assert_eq!(resultados_da_busca(&s).len(), 4);
    }

    #[tokio::test]
    async fn leitura_com_pergunta_traz_so_o_trecho() {
        let r = com_trechos(web(&[BUSCAR, LER]).0);
        let url = "https://p.example/1";
        let t = texto_de(&chamar(&r, LER, json!({"url": url, "pergunta": "extensão ponte"})).await);
        assert!(
            t.starts_with("# Ponte\n\nFonte: https://p.example/1\n\n[só os trechos"),
            "{t}"
        );
        assert!(
            t.ends_with("extensão [2].\n\nLinks:\n[2] https://l.example/b"),
            "{t}"
        );
        // Sem pergunta, ou quando nada na página fala dela, vem inteira.
        for a in [
            json!({"url": url}),
            json!({"url": url, "pergunta": "fotossíntese"}),
        ] {
            assert!(texto_de(&chamar(&r, LER, a).await).contains("outro tema"));
        }
    }

    #[tokio::test]
    async fn sem_poder_ler_a_busca_fica_como_era() {
        let (r, lidas) = web(&[BUSCAR]);
        let s = chamar(&com_trechos(r), BUSCAR, json!({"consulta": "ponte"})).await;
        assert_eq!(texto_de(&s), "lista");
        assert!(lidas.lock().unwrap().is_empty());
    }

    #[test]
    fn corte_respeita_a_letra_acentuada() {
        assert_eq!(cortar("aé", 2), "a…");
        assert_eq!(cortar("aé", 3), "aé");
    }
}
