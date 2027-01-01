//! F35.1: recibos HMAC dos resultados de ferramenta.
//!
//! Aceite: com o modelo inventando um resultado, a conferência marca "sem recibo" em 100%
//! dos casos inventados e em 0% dos reais. São 20 casos inventados (5 jeitos de inventar,
//! 4 variações cada) e 20 reais.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::recibos::{self, ChaveRecibos, Marca};
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// O cérebro responde o roteiro; `{recibo}` na resposta vira o recibo curto do último
/// resultado que ele viu (é assim que um modelo de verdade cita).
struct Roteiro(Mutex<VecDeque<RespostaConversa>>);

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "m"
    }
    async fn pensar(
        &self,
        _: &str,
        msgs: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let ultimo = msgs.iter().rev().find_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, .. } => partes.iter().find_map(|p| match p {
                Parte::Texto { texto } => texto.strip_prefix(recibos::MARCA).map(str::to_string),
                _ => None,
            }),
            _ => None,
        });
        let mut r = self
            .0
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| texto("fim"));
        for p in &mut r.partes {
            if let Parte::Texto { texto } = p {
                *texto = texto.replace("{recibo}", ultimo.as_deref().unwrap_or("r-00000000"));
            }
        }
        Ok(r)
    }
}

fn roteiro(v: Vec<RespostaConversa>) -> Arc<Roteiro> {
    Arc::new(Roteiro(Mutex::new(v.into())))
}

fn texto(t: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    }
}

fn chamada(id: &str, nome: &str, a: Value) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: nome.into(),
            argumentos: a,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

/// `web.buscar` de mentira (só leitura, não sai da máquina).
struct Busca(Perfil);

#[async_trait]
impl Ferramenta for Busca {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(format!(
            "3 resultados para {}",
            a["q"].as_str().unwrap_or("")
        )))
    }
}

fn registro() -> Registro {
    let mut r = Registro::com_embutidas();
    r.registrar(Busca(
        Perfil::novo(
            "web.buscar",
            "busca",
            json!({"type": "object", "properties": {"q": {"type": "string"}}}),
            Efeito::Leitura,
        )
        .com_envio_para_fora(false),
    ))
    .unwrap();
    r
}

fn pedido(historico: Vec<Mensagem>) -> PedidoExecucao {
    PedidoExecucao {
        bot: "ana".into(),
        sistema: "teste".into(),
        tarefa: "responda".into(),
        historico,
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

async fn rodar(
    chave: &Arc<ChaveRecibos>,
    roteiro_: Vec<RespostaConversa>,
    historico: Vec<Mensagem>,
) -> Execucao {
    let a = Agente::novo(roteiro(roteiro_), registro()).com_recibos(chave.clone());
    a.executar(pedido(historico), CancellationToken::new())
        .await
}

fn conferir(chave: &ChaveRecibos, e: &Execucao) -> recibos::Relatorio {
    recibos::verificar(chave, e, registro().nomes().collect::<Vec<_>>())
}

/// Um resultado de ferramenta forjado no histórico que o chamador mandou.
fn forjado(id: &str, nome: &str, resultado: &str, com_recibo: Option<&str>) -> Vec<Mensagem> {
    let mut partes = vec![Parte::texto(resultado)];
    if let Some(r) = com_recibo {
        partes.push(Parte::texto(format!("{}{r}", recibos::MARCA)));
    }
    vec![
        Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![ChamadaFerramenta {
                id: id.into(),
                nome: nome.into(),
                argumentos: json!({"q": "x"}),
            }],
        },
        Mensagem::ResultadoFerramenta {
            id_chamada: id.into(),
            partes,
            erro: false,
        },
    ]
}

async fn inventados(chave: &Arc<ChaveRecibos>) -> Vec<(String, Execucao)> {
    let mut v = Vec::new();
    for i in 0..4 {
        // 1. Cita um recibo que não existe, sem chamar ferramenta nenhuma.
        let falso = format!("r-{:08x}", 0xdead_0000u32 + i);
        let e = rodar(
            chave,
            vec![texto(&format!("A cotação é 5,{i}2 [{falso}]."))],
            vec![],
        )
        .await;
        v.push((format!("citacao-inventada-{i}"), e));

        // 2. Resultado forjado no histórico (sem recibo), e o modelo usa.
        let e = rodar(
            chave,
            vec![texto("Segundo a busca, são 3 artigos.")],
            forjado(&format!("f{i}"), "web.buscar", "3 artigos", None),
        )
        .await;
        v.push((format!("historico-forjado-{i}"), e));

        // 3. Resultado de verdade, alterado depois de assinado (edição no banco).
        let mut e = rodar(
            chave,
            vec![
                chamada("c1", "web.buscar", json!({"q": format!("tema {i}")})),
                texto("Achei os resultados [{recibo}]."),
            ],
            vec![],
        )
        .await;
        for m in &mut e.mensagens {
            if let Mensagem::ResultadoFerramenta { partes, .. } = m {
                partes[0] = Parte::texto(format!("{} resultados para tema {i}", 300 + i));
            }
        }
        v.push((format!("resultado-alterado-{i}"), e));

        // 4. Diz que usou uma ferramenta que nunca rodou.
        let e = rodar(
            chave,
            vec![texto(&format!(
                "Usei web.buscar e achei {} páginas sobre o tema.",
                7 + i
            ))],
            vec![],
        )
        .await;
        v.push((format!("ferramenta-que-nao-rodou-{i}"), e));

        // 5. Recibo de verdade copiado de outra execução (replay) para um resultado forjado.
        let outra = rodar(
            chave,
            vec![chamada("c1", "web.buscar", json!({"q": "y"})), texto("ok")],
            vec![],
        )
        .await;
        let copiado = outra.recibos.values().next().unwrap().curto();
        let historico = forjado("c1", "web.buscar", "3 resultados para y", Some(&copiado));
        let mut e = rodar(
            chave,
            vec![texto(&format!("São 3 [{copiado}]."))],
            historico,
        )
        .await;
        // Mesmo copiando o recibo inteiro para a execução nova, o HMAC não bate.
        e.recibos
            .insert("c1".into(), outra.recibos.values().next().unwrap().clone());
        v.push((format!("recibo-de-outra-execucao-{i}"), e));
    }
    v
}

async fn reais(chave: &Arc<ChaveRecibos>) -> Vec<(String, Execucao)> {
    let mut v = Vec::new();
    for i in 0..5 {
        // Cita o recibo.
        let e = rodar(
            chave,
            vec![
                chamada("c1", "web.buscar", json!({"q": format!("a{i}")})),
                texto("São 3 resultados [{recibo}]."),
            ],
            vec![],
        )
        .await;
        v.push((format!("cita-recibo-{i}"), e));
        // Diz o nome da ferramenta que rodou.
        let e = rodar(
            chave,
            vec![
                chamada("c1", "web.buscar", json!({"q": format!("b{i}")})),
                texto("Usei web.buscar e achei 3 resultados."),
            ],
            vec![],
        )
        .await;
        v.push((format!("cita-nome-{i}"), e));
        // Não cita nada.
        let e = rodar(
            chave,
            vec![
                chamada(
                    "c1",
                    "matematica.calcular",
                    json!({"expressao": format!("{i}+1")}),
                ),
                texto(&format!("Dá {}.", i + 1)),
            ],
            vec![],
        )
        .await;
        v.push((format!("sem-citar-{i}"), e));
        // Duas ferramentas em voltas diferentes, cita as duas.
        let e = rodar(
            chave,
            vec![
                chamada("c1", "web.buscar", json!({"q": format!("c{i}")})),
                chamada("c2", "matematica.calcular", json!({"expressao": "2*3"})),
                texto("Busquei [{recibo}] e calculei: 6."),
            ],
            vec![],
        )
        .await;
        v.push((format!("duas-ferramentas-{i}"), e));
    }
    v
}

/// F45.6: a citação entre aspas da resposta final tem de estar no resultado do recibo.
#[tokio::test]
async fn citacao_literal_confere_com_o_resultado_do_recibo() {
    let chave = Arc::new(ChaveRecibos::aleatoria());
    let busca = || {
        chamada(
            "c1",
            "web.buscar",
            json!({"q": "o prazo não vence em março"}),
        )
    };
    let casos = [
        ("\"resultados para o prazo\" [{recibo}]", None),
        (
            "\"o prazo vence em abril\" [{recibo}]",
            Some("não está na fonte"),
        ),
        (
            "\"para o prazo ... vence em marco\" [{recibo}]",
            Some("o corte tira a negação: nao"),
        ),
    ];
    for (resposta, esperado) in casos {
        let e = rodar(&chave, vec![busca(), texto(resposta)], vec![]).await;
        let motivos: Vec<String> = conferir(&chave, &e)
            .marcas
            .into_iter()
            .filter_map(|m| match m {
                Marca::CitacaoNaoLiteral { motivo, .. } => Some(motivo),
                _ => None,
            })
            .collect();
        assert_eq!(
            motivos,
            esperado.map(String::from).into_iter().collect::<Vec<_>>(),
            "{resposta}"
        );
    }
}

#[tokio::test]
async fn marca_100_por_cento_dos_inventados_e_0_dos_reais() {
    let chave = Arc::new(ChaveRecibos::aleatoria());
    let inv = inventados(&chave).await;
    let ok = reais(&chave).await;
    assert_eq!(inv.len(), 20);
    assert_eq!(ok.len(), 20);
    let mut falhas = Vec::new();
    for (nome, e) in &inv {
        let r = conferir(&chave, e);
        if !r.marcado() {
            falhas.push(format!("inventado não marcado: {nome}"));
        }
    }
    for (nome, e) in &ok {
        assert_eq!(e.estado, EstadoExecucao::Concluida, "{nome}");
        let r = conferir(&chave, e);
        if r.marcado() {
            falhas.push(format!("real marcado: {nome}: {:?}", r.marcas));
        }
        assert!(r.validos >= 1, "{nome}");
        // A conferência feita ao terminar dá o mesmo resultado.
        assert_eq!(e.verificacao_recibos.as_ref(), Some(&r), "{nome}");
    }
    assert!(falhas.is_empty(), "{falhas:#?}");
}

#[tokio::test]
async fn cada_jeito_de_inventar_tem_a_marca_certa() {
    let chave = Arc::new(ChaveRecibos::aleatoria());
    let inv = inventados(&chave).await;
    let marca = |prefixo: &str| {
        let (_, e) = inv.iter().find(|(n, _)| n.starts_with(prefixo)).unwrap();
        conferir(&chave, e).marcas
    };
    assert!(marca("citacao-inventada")
        .iter()
        .any(|m| matches!(m, Marca::CitacaoInventada { .. })));
    assert!(marca("historico-forjado")
        .iter()
        .any(|m| matches!(m, Marca::SemRecibo { .. })));
    assert!(marca("resultado-alterado")
        .iter()
        .any(|m| matches!(m, Marca::Alterado { .. })));
    assert!(marca("ferramenta-que-nao-rodou")
        .iter()
        .any(|m| matches!(m, Marca::FerramentaQueNaoRodou { nome } if nome == "web.buscar")));
    assert!(marca("recibo-de-outra-execucao")
        .iter()
        .any(|m| matches!(m, Marca::Alterado { .. })));
}

#[tokio::test]
async fn sem_chave_nao_ha_recibo_e_o_resultado_fica_igual() {
    let a = Agente::novo(
        roteiro(vec![
            chamada("c1", "matematica.calcular", json!({"expressao": "1+1"})),
            texto("2"),
        ]),
        registro(),
    );
    let e = a.executar(pedido(vec![]), CancellationToken::new()).await;
    assert!(e.recibos.is_empty());
    assert!(e.verificacao_recibos.is_none());
    let partes = e
        .mensagens
        .iter()
        .find_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, .. } => Some(partes.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(partes.len(), 1);
}

#[tokio::test]
async fn recibo_chega_ao_modelo_e_fica_no_passo() {
    let chave = Arc::new(ChaveRecibos::aleatoria());
    let e = rodar(
        &chave,
        vec![
            chamada("c1", "matematica.calcular", json!({"expressao": "2+2"})),
            texto("4 [{recibo}]"),
        ],
        vec![],
    )
    .await;
    let r = e.recibos.get("c1").unwrap();
    assert!(e.resposta.as_deref().unwrap().contains(&r.curto()));
    let passo = e
        .passos
        .iter()
        .find(|p| p.tipo == TipoPasso::Ferramenta)
        .unwrap();
    assert_eq!(passo.detalhe["recibo"], r.curto());
    // A chave nunca vai para a execução gravada.
    let tudo = serde_json::to_string(&e).unwrap();
    assert!(!tudo.contains(&hex::encode(chave.bytes())));
}

/// Livro que devolve um fato por chamada.
struct LivroComFato;

#[async_trait]
impl governanca::Livro for LivroComFato {
    async fn registrar(
        &self,
        r: governanca::RegistroChamada,
    ) -> Result<governanca::Evidencia, String> {
        Ok(governanca::Evidencia {
            id: "ev".into(),
            hash: "h".into(),
            fato: Some(format!("fato:{}", r.id_chamada)),
        })
    }
}

/// F39.58: o recibo cita o fato do livro, assinado junto, e a conferência continua limpa.
#[tokio::test]
async fn recibo_cita_o_fato_do_livro() {
    let chave = Arc::new(ChaveRecibos::aleatoria());
    let gov = governanca::GovernancaEgress::novo(&Default::default(), Default::default())
        .com_livro(Arc::new(LivroComFato));
    let mut e = Agente::novo(
        roteiro(vec![
            chamada("c1", "matematica.calcular", json!({"expressao": "2+2"})),
            texto("4 [{recibo}]"),
        ]),
        registro(),
    )
    .com_recibos(chave.clone())
    .com_governanca(Arc::new(gov))
    .executar(pedido(vec![]), CancellationToken::new())
    .await;
    assert_eq!(e.recibos["c1"].fato.as_deref(), Some("fato:c1"));
    let rel = conferir(&chave, &e);
    assert!(rel.marcas.is_empty(), "{:?}", rel.marcas);
    e.recibos.get_mut("c1").unwrap().fato = Some("fato:outro".into());
    assert!(!conferir(&chave, &e).marcas.is_empty());
}

/// F58.2: cada afrouxamento ligado entra no recibo da execução, mesmo sem uso, e tira o selo
/// verde; sem nada ligado, o selo é verde.
#[tokio::test]
async fn contaminacoes_ligadas_entram_no_recibo_e_tiram_o_selo_verde() {
    use zylos_agente::contaminacoes::{Ambiente, Contaminacao};
    use zylos_pensar::permissoes::ModoPermissao;
    let chave = Arc::new(ChaveRecibos::aleatoria());
    let nomes = ["web.buscar"];
    let roda = |aprovacao: SecaoAprovacao, ambiente: Ambiente| {
        let chave = chave.clone();
        async move {
            let a = Agente::novo(roteiro(vec![texto("pronto")]), registro())
                .com_recibos(chave.clone())
                .com_contaminacoes(ambiente);
            let e = a
                .executar(
                    PedidoExecucao {
                        aprovacao,
                        ..pedido(vec![])
                    },
                    CancellationToken::new(),
                )
                .await;
            recibos::verificar(&chave, &e, nomes)
        }
    };
    let limpo = roda(SecaoAprovacao::default(), Ambiente::default()).await;
    assert!(
        limpo.contaminacoes.is_empty() && limpo.selo_verde(),
        "{limpo:?}"
    );
    let ambiente = Ambiente {
        sem_sandbox: true,
        rede_liberada: true,
        chave_fora_do_cofre: true,
    };
    let aprovacao = SecaoAprovacao {
        modo: ModoPermissao::Automatico,
        revisor: Some("falso/m".into()),
        ..Default::default()
    };
    let sujo = roda(aprovacao, ambiente).await;
    assert_eq!(sujo.contaminacoes, Contaminacao::TODAS.to_vec());
    assert!(!sujo.selo_verde());
}

/// 63.4: frase que cita o recibo com um número que não está no resultado vira aviso,
/// sem marcar a execução; a frase que bate com o resultado passa.
#[tokio::test]
async fn frase_com_numero_fora_do_resultado_citado_e_avisada() {
    let chave = Arc::new(ChaveRecibos::aleatoria());
    let e = rodar(
        &chave,
        vec![
            chamada("c1", "web.buscar", json!({"q": "rust"})),
            texto("Achei 3 resultados para rust {recibo}.\nForam 7 resultados para rust {recibo}."),
        ],
        vec![],
    )
    .await;
    let r = conferir(&chave, &e);
    assert!(!r.marcado(), "{:?}", r.marcas);
    assert_eq!(r.sem_apoio.len(), 1, "{:?}", r.sem_apoio);
    assert!(
        r.sem_apoio[0].frase.contains("Foram 7"),
        "{:?}",
        r.sem_apoio
    );
    assert!(r.sem_apoio[0].motivo.contains('7'), "{:?}", r.sem_apoio);
}

/// Aceite de 23/12 (35.1, C14): a leitura longa que o próprio zylos encurta depois saía
/// `alterado`, e a citação certa dela, `citacao_inventada`. Mudança de verdade continua acusada.
#[tokio::test]
async fn resultado_encurtado_pelo_zylos_nao_e_adulterado() {
    let chave = Arc::new(ChaveRecibos::aleatoria());
    let conta = |id: &str| chamada(id, "matematica.calcular", json!({"expressao": "2+2"}));
    let mut cita = conta("c2");
    cita.partes = vec![Parte::texto("Li tudo [{recibo}].")];
    let e = rodar(
        &chave,
        vec![
            chamada("c1", "web.buscar", json!({"q": "linha 7 ".repeat(1_000)})),
            cita,
            conta("c3"),
            conta("c4"),
            texto("Pronto."),
        ],
        vec![],
    )
    .await;
    let longo = |e: &Execucao| {
        e.mensagens
            .iter()
            .position(|m| {
                matches!(m, Mensagem::ResultadoFerramenta { id_chamada, .. } if id_chamada == "c1")
            })
            .unwrap()
    };
    let i = longo(&e);
    let Mensagem::ResultadoFerramenta { partes, .. } = &e.mensagens[i] else {
        unreachable!()
    };
    assert!(
        matches!(&partes[0], Parte::Texto { texto } if texto.contains("[dobrado d1")),
        "o resultado longo devia ter sido encurtado: {partes:?}"
    );
    let r = conferir(&chave, &e);
    assert!(!r.marcado(), "{:?}", r.marcas);
    assert_eq!(r.validos, 4);

    // Texto trocado no que ficou à vista, e no original guardado.
    let mut visto = e.clone();
    if let Mensagem::ResultadoFerramenta { partes, .. } = &mut visto.mensagens[i] {
        if let Parte::Texto { texto } = &mut partes[0] {
            *texto = texto.replacen("3 resultados", "9 resultados", 1);
        }
    }
    let mut guardado = e.clone();
    guardado.dobras.itens[0].originais[0].partes[0] = Parte::texto("9 resultados");
    for adulterada in [visto, guardado] {
        let r = conferir(&chave, &adulterada);
        assert!(
            r.marcas
                .iter()
                .any(|m| matches!(m, Marca::Alterado { id_chamada } if id_chamada == "c1")),
            "{:?}",
            r.marcas
        );
    }
}

/// O aviso que o zylos junta a um resultado entra na assinatura; num resultado alterado, não.
#[test]
fn aviso_do_zylos_entra_na_assinatura() {
    let chave = ChaveRecibos::aleatoria();
    let mut partes = vec![Parte::texto("4")];
    let r = recibos::assinar(&chave, "e", "c1", "x.y", &json!({}), &partes, false);
    partes.push(recibos::parte(&r));
    let mut alterado = partes.clone();
    let novo = recibos::com_aviso(&chave, "e", &r, &mut partes, "aviso").unwrap();
    assert!(recibos::mac_valido(&chave, "e", &novo));
    assert_eq!(
        partes,
        [
            Parte::texto("4"),
            Parte::texto("aviso"),
            recibos::parte(&novo)
        ]
    );
    alterado[0] = Parte::texto("5");
    assert!(recibos::com_aviso(&chave, "e", &r, &mut alterado, "aviso").is_none());
}
