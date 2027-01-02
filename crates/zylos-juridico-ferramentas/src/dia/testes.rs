use super::*;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zylos_juridico::cnj::digito;

const TEOR: &str = "Manifeste-se o autor no prazo de 15 (quinze) dias.";

fn agora() -> DateTime<FixedOffset> {
    Local::now().fixed_offset()
}

fn config() -> Config {
    Config {
        oab: "123456".into(),
        uf: "ES".into(),
        sufixos: Vec::new(),
    }
}

/// Uma publicação de hoje, de um processo fictício com dígito válido.
fn publicacao(id: u32) -> Value {
    let (sequencial, origem) = (format!("{id:07}"), "0001");
    let dv = digito(&sequencial, "2026", 8, "08", origem).unwrap();
    json!({
        "id": id,
        "hash": format!("codigo{id}"),
        "data_disponibilizacao": Local::now().date_naive().to_string(),
        "siglaTribunal": "TJSP",
        "tipoComunicacao": "Intimação",
        "tipoDocumento": "Despacho",
        "nomeOrgao": "1ª Vara Cível de Exemplo",
        "nomeClasse": "Procedimento Comum Cível",
        "texto": TEOR,
        "numero_processo": format!("{sequencial}{dv}2026808{origem}"),
    })
}

fn corpo(itens: &[Value]) -> (u16, String) {
    let v = json!({ "count": itens.len(), "items": itens });
    (200, v.to_string())
}

/// A resposta do Diário com esses itens, para `servidor_que`.
fn ok(itens: &[Value]) -> (u16, &'static str, String) {
    let (status, texto) = corpo(itens);
    (status, "", texto)
}

/// Responde cada pedido com o próximo da lista; a lista acabou, 500.
async fn servidor(respostas: Vec<(u16, String)>) -> Api {
    let mut respostas = respostas.into_iter();
    servidor_que(move |pedido| {
        // A OAB com final ("123456-A") não traz nada e não gasta a lista.
        if pedido.contains("numeroOab=123456") && !pedido.contains("numeroOab=123456&") {
            return ok(&[]);
        }
        let (status, corpo) = respostas.next().unwrap_or((500, String::new()));
        (status, "", corpo)
    })
    .await
}

/// Responde conforme a primeira linha do pedido: status, cabeçalhos a mais (com `\r\n`) e corpo.
async fn servidor_que(
    mut responder: impl FnMut(&str) -> (u16, &'static str, String) + Send + 'static,
) -> Api {
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/comunicacao", ouvinte.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut fluxo, _)) = ouvinte.accept().await {
            let mut pedido = Vec::new();
            while !pedido.ends_with(b"\r\n\r\n") {
                match fluxo.read_u8().await {
                    Ok(b) => pedido.push(b),
                    Err(_) => break,
                }
            }
            let pedido = String::from_utf8_lossy(&pedido);
            let (status, cabecalhos, corpo) = responder(pedido.lines().next().unwrap_or(""));
            let texto = format!(
                "HTTP/1.1 {status} X\r\n{cabecalhos}Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                corpo.len()
            );
            fluxo.write_all(texto.as_bytes()).await.unwrap();
        }
    });
    Api::simulada(&url, 2).unwrap()
}

/// O painel do tenant "a" já com as publicações dadas.
async fn com_publicacoes(casa: &Path, itens: &[Value]) -> Dia {
    let dia = Dia::novo(casa, "a");
    let api = servidor(vec![corpo(itens)]).await;
    assert!(dia.atualizar(&api, Some(config())).await.unwrap());
    dia
}

fn log(dia: &Dia) -> Vec<Value> {
    std::fs::read_to_string(dia.pasta.join("acoes.log.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn data(texto: &str) -> NaiveDate {
    texto.parse().unwrap()
}

#[tokio::test]
async fn a_mesma_publicacao_nao_entra_duas_vezes_nem_apaga_o_que_a_pessoa_fez() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[publicacao(1)]).await;
    let id = dia.painel(agora(), Some(&config())).unwrap().sugeridos[0]
        .item
        .id
        .clone();
    let vencimento = data("2030-01-10");
    assert!(dia.agir(&id, Acao::Conferir { vencimento }, "ana").unwrap());
    let api = servidor(vec![corpo(&[publicacao(1)])]).await;
    dia.atualizar(&api, Some(config())).await.unwrap();
    let dados = guarda::ler(&dia.pasta).unwrap();
    assert_eq!(dados.registros.len(), 1);
    assert_eq!(
        dados.registros[0].conferido.as_ref().unwrap().vencimento,
        vencimento
    );
    assert!(dados.registros[0].visto);
}

#[tokio::test]
async fn falha_do_diario_guarda_a_hora_da_ultima_boa() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[]).await;
    let p = dia.painel(agora(), Some(&config())).unwrap();
    assert!(p.nada_a_fazer);
    let boa = p.fontes[0].ultima_boa;
    assert!(boa.is_some());
    let api = servidor(Vec::new()).await;
    dia.atualizar(&api, Some(config())).await.unwrap();
    let p = dia.painel(agora(), Some(&config())).unwrap();
    assert!(!p.nada_a_fazer);
    assert!(!p.fontes[0].respondeu);
    assert_eq!(p.fontes[0].ultima_boa, boa);
    assert!(p.fontes[0].situacao.starts_with("não consultada: "));
}

#[tokio::test]
async fn trocar_a_oab_nao_herda_a_consulta_da_outra() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[]).await;
    let nova = Config {
        oab: "654321".into(),
        ..config()
    };
    let p = dia.painel(agora(), Some(&nova)).unwrap();
    assert!(!p.nada_a_fazer);
    assert_eq!(p.fontes[0].ultima_boa, None);
    assert!(dia.painel(agora(), Some(&config())).unwrap().nada_a_fazer);
}

#[tokio::test]
async fn publicacao_com_final_na_oab_aparece_uma_vez() {
    let api = servidor_que(|pedido| {
        if pedido.contains("numeroOab=123456%2FA&") {
            ok(&[publicacao(2)])
        } else if pedido.contains("numeroOab=123456&") || pedido.contains("numeroOab=123456-O&") {
            ok(&[publicacao(1)])
        } else {
            ok(&[])
        }
    })
    .await;
    let hoje = Local::now().date_naive();
    let c = djen::consultar(&api, &[], "123456", "ES", hoje, hoje)
        .await
        .unwrap();
    assert_eq!(c.itens.len(), 2);
    assert_eq!(c.so_com_final, [("/A".to_string(), 1)]);
}

#[tokio::test]
async fn consulta_boa_sem_os_finais_de_hoje_nao_vale() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[]).await;
    guarda::mudar(&dia.pasta, |d| {
        d.fontes.djen_finais.clear();
        Ok(())
    })
    .unwrap();
    let p = dia.painel(agora(), Some(&config())).unwrap();
    assert!(!p.nada_a_fazer);
    assert_eq!(p.fontes[0].ultima_boa, None);
}

#[test]
fn sem_oab_nao_diz_que_nao_ha_nada() {
    let casa = tempfile::tempdir().unwrap();
    let p = Dia::novo(casa.path(), "a").painel(agora(), None).unwrap();
    assert_eq!(p.fontes.len(), 1);
    assert_eq!(p.fontes[0].situacao, "não configurada");
    assert!(!p.nada_a_fazer);
}

#[tokio::test]
async fn so_a_pessoa_passa_de_sugerido_para_conferido_e_fica_registrado() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[publicacao(1)]).await;
    let p = dia.painel(agora(), Some(&config())).unwrap();
    assert!(p.conferidos.is_empty());
    assert!(p.sugeridos[0].item.sugestao.contas[0].base.contains("218"));
    let id = p.sugeridos[0].item.id.clone();
    let vencimento = data("2030-01-10");
    let passos = [
        (Acao::Conferir { vencimento }, [1, 0, 0]),
        (Acao::Desfazer, [0, 1, 0]),
        (Acao::Concluir, [0, 0, 1]),
        (Acao::Reabrir, [0, 1, 0]),
    ];
    for (acao, esperado) in passos {
        assert!(dia.agir(&id, acao, "ana").unwrap());
        let p = dia.painel(agora(), Some(&config())).unwrap();
        let veio = [p.conferidos.len(), p.sugeridos.len(), p.concluidos.len()];
        assert_eq!(veio, esperado, "{acao:?}");
    }
    let log = log(&dia);
    let acoes: Vec<&str> = log.iter().map(|l| l["acao"].as_str().unwrap()).collect();
    assert_eq!(acoes, ["conferir", "desfazer", "concluir", "reabrir"]);
    assert_eq!(log[0]["quem"], "ana");
    assert_eq!(log[0]["vencimento"], "2030-01-10");
    assert!(!dia.agir("não existe", Acao::Visto, "ana").unwrap());
}

#[test]
fn config_errada_e_recusada_e_a_certa_volta_limpa() {
    let casa = tempfile::tempdir().unwrap();
    let dia = Dia::novo(casa.path(), "a");
    for (oab, uf) in [("", "ES"), ("12A", "ES"), ("123456789", "ES"), ("123", "E")] {
        let c = Config {
            oab: oab.into(),
            uf: uf.into(),
            sufixos: Vec::new(),
        };
        assert!(dia.gravar_config(&c).is_err(), "{oab} {uf}");
    }
    assert_eq!(dia.config().unwrap(), None);
    let c = Config {
        oab: " 123 ".into(),
        uf: "es".into(),
        sufixos: vec![" A ".into(), " ".into()],
    };
    let limpa = dia.gravar_config(&c).unwrap();
    assert_eq!((limpa.oab.as_str(), limpa.uf.as_str()), ("123", "ES"));
    assert_eq!(limpa.sufixos, ["A"]);
    assert_eq!(dia.config().unwrap(), Some(limpa));
}

#[tokio::test]
async fn uma_atualizacao_por_vez() {
    let casa = tempfile::tempdir().unwrap();
    let dia = Dia::novo(casa.path(), "a");
    estado::criar_pasta(&dia.pasta).unwrap();
    let trava = guarda::abrir_trava(&dia.pasta.join("atualizacao.lock")).unwrap();
    trava.lock().unwrap();
    let api = servidor(Vec::new()).await;
    assert!(dia.atualizando());
    assert!(!dia.atualizar(&api, Some(config())).await.unwrap());
    drop(trava);
    assert!(!dia.atualizando());
    assert!(dia.atualizar(&api, None).await.unwrap());
}

#[tokio::test]
async fn um_tenant_nao_ve_o_outro() {
    let casa = tempfile::tempdir().unwrap();
    com_publicacoes(casa.path(), &[publicacao(1)]).await;
    let p = Dia::novo(casa.path(), "b")
        .painel(agora(), Some(&config()))
        .unwrap();
    assert!(p.sugeridos.is_empty() && p.chegou.is_empty());
}

#[tokio::test]
async fn publicacao_cancelada_perde_a_sugestao_e_avisa() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[publicacao(1)]).await;
    let mut cancelada = publicacao(1);
    cancelada["ativo"] = json!(false);
    let api = servidor(vec![corpo(&[cancelada])]).await;
    dia.atualizar(&api, Some(config())).await.unwrap();
    let p = dia.painel(agora(), Some(&config())).unwrap();
    assert!(p.sugeridos.is_empty());
    assert_eq!(p.chegou[0].motivo, "o tribunal cancelou esta publicação");
    assert!(p.chegou[0].item.sugestao.contas.is_empty());
}

#[tokio::test]
async fn acoes_ao_mesmo_tempo_nao_se_perdem() {
    let casa = tempfile::tempdir().unwrap();
    let itens: Vec<Value> = (1..=8).map(publicacao).collect();
    let dia = com_publicacoes(casa.path(), &itens).await;
    let ids: Vec<String> = guarda::ler(&dia.pasta)
        .unwrap()
        .registros
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(ids.len(), 8);
    std::thread::scope(|s| {
        for id in &ids {
            s.spawn(|| dia.agir(id, Acao::Visto, "ana").unwrap());
        }
    });
    let dados = guarda::ler(&dia.pasta).unwrap();
    assert!(dados.registros.iter().all(|r| r.visto));
    assert_eq!(log(&dia).len(), 8);
}

#[tokio::test]
async fn certidao_guardada_uma_vez_sai_do_disco() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[publicacao(1)]).await;
    let id = dia.painel(agora(), Some(&config())).unwrap().sugeridos[0]
        .item
        .id
        .clone();
    assert_eq!(dia.certidao(&id).unwrap(), None);
    let api = servidor(vec![(200, "%PDF-1.4 exemplo".into())]).await;
    let primeira = dia.guardar_certidao(&api, &id).await.unwrap().unwrap();
    let segunda = dia.guardar_certidao(&api, &id).await.unwrap().unwrap();
    assert_eq!(primeira, segunda);
    let pdf = std::fs::read(dia.certidao(&id).unwrap().unwrap()).unwrap();
    assert_eq!(pdf, b"%PDF-1.4 exemplo");
    assert!(
        dia.painel(agora(), Some(&config())).unwrap().sugeridos[0]
            .item
            .tem_certidao
    );
    assert!(dia
        .guardar_certidao(&api, "não existe")
        .await
        .unwrap()
        .is_none());
}

#[test]
fn pje_velho_so_conta_para_parado_e_a_baixa_tira_da_lista() {
    let casa = tempfile::tempdir().unwrap();
    let dia = Dia::novo(casa.path(), "a");
    let hoje = Local::now().date_naive();
    let ha = |dias| (hoje - chrono::Duration::days(dias)).to_string();
    let lido = |id: u32, movimentos: Value| {
        let processo = json!({
            "numero": publicacao(id)["numero_processo"],
            "partes": [],
            "documentos": [],
            "movimentos": movimentos,
        });
        Lido {
            processo: serde_json::from_value(processo).unwrap(),
            grau: 1,
            lido_em: Utc::now(),
        }
    };
    let mov = |dias, nome: &str| json!({"data": ha(dias), "codigo": null, "descricao": nome});
    let lidos = [
        lido(1, json!([mov(60, "Conclusos para decisão")])),
        lido(2, json!([mov(70, "Arquivado Definitivamente")])),
        lido(
            3,
            json!([
                mov(3, "Julgado procedente o pedido"),
                mov(50, "Juntada de certidão")
            ]),
        ),
    ];
    for _ in 0..2 {
        guarda::mudar(&dia.pasta, |d| {
            entrada::incorporar_pje(d, &lidos, Utc::now(), hoje, &dia.calendario());
            Ok(())
        })
        .unwrap();
    }
    let p = dia.painel(agora(), Some(&config())).unwrap();
    assert_eq!(p.parados.len(), 1);
    assert_eq!(p.parados[0].motivo, "sem movimentação conhecida há 60 dias");
    assert_eq!(p.sugeridos.len(), 1);
    assert_eq!(p.sugeridos[0].item.titulo, "Julgado procedente o pedido");
    let processo = p.parados[0].processo.processo.clone();
    assert!(dia.ignorar(&processo, true, "ana").unwrap());
    assert!(dia
        .painel(agora(), Some(&config()))
        .unwrap()
        .parados
        .is_empty());
}

#[tokio::test]
async fn prazo_conferido_e_aberto_nao_sai_do_arquivo_por_idade() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[publicacao(1), publicacao(2)]).await;
    let velho = Local::now().date_naive() - chrono::Duration::days(200);
    guarda::mudar(&dia.pasta, |dados| {
        for r in &mut dados.registros {
            r.data = velho;
        }
        Ok(())
    })
    .unwrap();
    let ids: Vec<String> = guarda::ler(&dia.pasta)
        .unwrap()
        .registros
        .into_iter()
        .map(|r| r.id)
        .collect();
    let vencimento = data("2030-01-10");
    dia.agir(&ids[0], Acao::Conferir { vencimento }, "ana")
        .unwrap();
    dia.agir(&ids[1], Acao::Visto, "ana").unwrap();
    let ficaram = guarda::ler(&dia.pasta).unwrap().registros;
    assert_eq!(ficaram.len(), 1);
    assert_eq!(ficaram[0].id, ids[0]);
}

#[tokio::test]
async fn publicacao_antiga_sem_prazo_nao_entra() {
    let casa = tempfile::tempdir().unwrap();
    let antiga = |id, texto: &str| {
        let mut p = publicacao(id);
        let data = Local::now().date_naive() - chrono::Duration::days(40);
        p["data_disponibilizacao"] = json!(data.to_string());
        p["texto"] = json!(texto);
        p
    };
    let itens = [
        antiga(1, "Manifeste-se o autor no prazo de 60 (sessenta) dias."),
        antiga(2, "Ciência às partes."),
    ];
    let dia = com_publicacoes(casa.path(), &itens).await;
    let p = dia.painel(agora(), Some(&config())).unwrap();
    assert_eq!(p.sugeridos.len(), 1);
    assert!(p.chegou.is_empty());
    let c = config();
    let oab = format!("{} {}", c.uf, c.oab);
    assert_eq!(p.sugeridos[0].item.oab.as_deref(), Some(oab.as_str()));
}

/// A publicação 1 outra vez no Diário, com outro id, `dias` atrás.
fn outra_vez(id: u32, dias: i64) -> Value {
    let mut p = publicacao(1);
    p["id"] = json!(id);
    p["hash"] = json!(format!("codigo{id}"));
    let data = Local::now().date_naive() - chrono::Duration::days(dias);
    p["data_disponibilizacao"] = json!(data.to_string());
    p
}

/// Os itens com prazo ou sem leitura, por id.
fn abertos(dia: &Dia) -> std::collections::BTreeMap<String, Item> {
    let p = dia.painel(agora(), Some(&config())).unwrap();
    let linhas = p.sugeridos.into_iter().chain(p.chegou);
    linhas.map(|l| (l.item.id.clone(), l.item)).collect()
}

#[tokio::test]
async fn o_mesmo_texto_em_outro_dia_liga_as_duas_com_os_dois_prazos() {
    let casa = tempfile::tempdir().unwrap();
    let mut antiga = outra_vez(2, 7);
    antiga["texto"] = json!("<p>MANIFESTE-SE   o autor no<br>prazo de 15 (quinze) dias.</p>");
    let dia = com_publicacoes(casa.path(), &[publicacao(1), antiga]).await;
    let itens = abertos(&dia);
    assert_eq!(itens.len(), 2);
    for (id, outro) in [("id:1", "id:2"), ("id:2", "id:1")] {
        let [r] = &itens[id].republicacoes[..] else {
            panic!("esperava uma republicação em {id}");
        };
        assert_eq!((r.id.as_str(), r.data), (outro, itens[outro].data));
        assert_eq!(
            r.vencimento,
            Some(itens[outro].sugestao.contas[0].vencimento)
        );
    }
    assert!(itens["id:2"].data < itens["id:1"].data);
}

#[tokio::test]
async fn outro_texto_ou_outro_processo_nao_liga() {
    let casa = tempfile::tempdir().unwrap();
    let mut outro_texto = outra_vez(2, 7);
    outro_texto["texto"] = json!("Manifeste-se o autor no prazo de 10 (dez) dias.");
    let mut outro_processo = outra_vez(3, 7);
    outro_processo["numero_processo"] = publicacao(3)["numero_processo"].clone();
    let dia = com_publicacoes(casa.path(), &[publicacao(1), outro_texto, outro_processo]).await;
    let itens = abertos(&dia);
    assert_eq!(itens.len(), 3);
    assert!(itens.values().all(|i| i.republicacoes.is_empty()));
}

#[tokio::test]
async fn copias_do_mesmo_dia_continuam_uma_linha() {
    let casa = tempfile::tempdir().unwrap();
    let mut copia = outra_vez(2, 0);
    let texto = copia["texto"].as_str().unwrap().replacen(' ', "<br> ", 1);
    copia["texto"] = json!(texto);
    let dia = com_publicacoes(casa.path(), &[publicacao(1), copia]).await;
    let itens = abertos(&dia);
    assert_eq!(itens.len(), 1);
    assert!(itens["id:1"].republicacoes.is_empty());
}

#[tokio::test]
async fn concluir_uma_republicacao_nao_conclui_a_outra() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[publicacao(1), outra_vez(2, 7)]).await;
    assert!(dia.agir("id:1", Acao::Concluir, "ana").unwrap());
    let itens = abertos(&dia);
    assert_eq!(itens.len(), 1);
    assert_eq!(itens["id:2"].republicacoes[0].id, "id:1");
}

#[tokio::test]
async fn republicacao_cancelada_aparece_sem_vencimento() {
    let casa = tempfile::tempdir().unwrap();
    let mut cancelada = outra_vez(2, 7);
    cancelada["ativo"] = json!(false);
    let dia = com_publicacoes(casa.path(), &[publicacao(1), cancelada]).await;
    let r = &abertos(&dia)["id:1"].republicacoes[0];
    assert_eq!(
        (r.id.as_str(), r.cancelada, r.vencimento),
        ("id:2", true, None)
    );
}

#[tokio::test]
async fn publicacao_por_numero_do_processo_tem_via_propria() {
    let casa = tempfile::tempdir().unwrap();
    let dia = Dia::novo(casa.path(), "a");
    let api = servidor_que(|pedido| {
        if pedido.contains("numeroOab") {
            ok(&[publicacao(1)])
        } else {
            let mut outra = outra_vez(2, 0);
            outra["texto"] = json!("Manifeste-se o autor no prazo de 10 (dez) dias.");
            ok(&[publicacao(1), outra])
        }
    })
    .await;
    assert!(dia.atualizar(&api, Some(config())).await.unwrap());
    let itens = abertos(&dia);
    assert_eq!(itens.len(), 2);
    assert_eq!(itens["id:1"].vias, ["OAB ES 123456", "número do processo"]);
    assert_eq!(itens["id:2"].vias, ["número do processo"]);
}

#[tokio::test]
async fn processo_com_consulta_falhada_aparece_como_nao_consultado() {
    let casa = tempfile::tempdir().unwrap();
    let dia = Dia::novo(casa.path(), "a");
    let api = servidor_que(|pedido| {
        if pedido.contains("numeroOab") {
            ok(&[publicacao(1), publicacao(2)])
        } else if pedido.contains(publicacao(2)["numero_processo"].as_str().unwrap()) {
            (500, "", String::new())
        } else {
            ok(&[])
        }
    })
    .await;
    assert!(dia.atualizar(&api, Some(config())).await.unwrap());
    let painel = dia.painel(agora(), Some(&config())).unwrap();
    assert_eq!(painel.nao_consultados.len(), 1);
    let [nao] = &painel.nao_consultados[..] else {
        panic!("esperava um não consultado");
    };
    let numero: String = nao.processo.chars().filter(char::is_ascii_digit).collect();
    assert_eq!(numero, publicacao(2)["numero_processo"]);
    assert!(nao.motivo.contains("500"));
    assert_eq!(nao.ultima_boa, None);
    let fonte = painel
        .fontes
        .iter()
        .find(|f| f.nome == "DJEN por processo")
        .unwrap();
    assert!(!fonte.respondeu);
    assert!(!painel.nada_a_fazer);
    let api = servidor_que(|_| ok(&[])).await;
    assert!(dia.atualizar(&api, Some(config())).await.unwrap());
    assert!(dia
        .painel(agora(), Some(&config()))
        .unwrap()
        .nao_consultados
        .is_empty());
}

#[tokio::test]
async fn limite_429_com_retry_after_espera_e_tenta_de_novo() {
    let casa = tempfile::tempdir().unwrap();
    let dia = Dia::novo(casa.path(), "a");
    let tentativas = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let tentativas2 = std::sync::Arc::clone(&tentativas);
    let api = servidor_que(move |pedido| {
        if pedido.contains("numeroOab") {
            ok(&[publicacao(1)])
        } else if tentativas2.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            (429, "Retry-After: 1\r\n", String::new())
        } else {
            ok(&[])
        }
    })
    .await;
    let comeco = std::time::Instant::now();
    assert!(dia.atualizar(&api, Some(config())).await.unwrap());
    assert!(comeco.elapsed() >= std::time::Duration::from_secs(1));
    assert!(dia
        .painel(agora(), Some(&config()))
        .unwrap()
        .nao_consultados
        .is_empty());
}

#[tokio::test]
async fn limite_429_com_retry_after_grande_nao_espera_e_marca_os_dois() {
    let casa = tempfile::tempdir().unwrap();
    let dia = Dia::novo(casa.path(), "a");
    let pedidos = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let pedidos2 = std::sync::Arc::clone(&pedidos);
    let api = servidor_que(move |pedido| {
        if pedido.contains("numeroOab") {
            ok(&[publicacao(1), publicacao(2)])
        } else {
            pedidos2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            (429, "Retry-After: 900\r\n", String::new())
        }
    })
    .await;
    assert!(dia.atualizar(&api, Some(config())).await.unwrap());
    let painel = dia.painel(agora(), Some(&config())).unwrap();
    assert_eq!(painel.nao_consultados.len(), 2);
    for nao in &painel.nao_consultados {
        assert!(nao.motivo.contains("429"));
        assert!(nao.motivo.contains("900"));
    }
    assert_eq!(pedidos.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[tokio::test]
async fn conferir_sobrevive_a_publicacao_pelo_numero() {
    let casa = tempfile::tempdir().unwrap();
    let dia = Dia::novo(casa.path(), "a");
    let api = servidor_que(|_| ok(&[publicacao(1)])).await;
    assert!(dia.atualizar(&api, Some(config())).await.unwrap());
    let vencimento = abertos(&dia)["id:1"].sugestao.contas[0].vencimento;
    assert!(dia
        .agir("id:1", Acao::Conferir { vencimento }, "ana")
        .unwrap());
    assert!(dia.atualizar(&api, Some(config())).await.unwrap());
    let p = dia.painel(agora(), Some(&config())).unwrap();
    let item = &p.conferidos[0].item;
    assert_eq!(item.vias.len(), 2);
    assert_eq!(
        item.conferido.as_ref().map(|c| c.vencimento),
        Some(vencimento)
    );
}

#[tokio::test]
async fn aviso_municipal_nao_muda_o_vencimento() {
    let casa = tempfile::tempdir().unwrap();
    let dia = com_publicacoes(casa.path(), &[publicacao(1)]).await;
    // Vira do TJES só no disco: a consulta iria buscar o calendário na rede.
    guarda::mudar(&dia.pasta, |dados| {
        dados.registros[0].tribunal = "TJES".into();
        dados.registros[0].orgao = "1ª Vara Cível de Vila Velha".into();
        Ok(())
    })
    .unwrap();
    let sugestao = || {
        let p = dia.painel(agora(), Some(&config())).unwrap();
        p.sugeridos[0].item.sugestao.clone()
    };
    let sem = sugestao();
    assert!(sem.avisos.iter().any(|a| a.contains("não consultada")));
    let vencimento = sem.contas[0].vencimento;
    let lista = calendario_tjes::ListaMunicipal {
        lida_em: Some(Utc::now()),
        erro: None,
        itens: vec![zylos_juridico::feriados_municipais::Municipal {
            comarca: "VILA VELHA".into(),
            inicio: vencimento,
            fim: vencimento,
            motivo: "Festa de exemplo".into(),
        }],
    };
    estado::gravar_json(&dia.pasta.join("municipais-tjes.json"), &lista).unwrap();
    let com = sugestao();
    assert_eq!(com.contas, sem.contas);
    assert!(com.avisos.iter().any(|a| a.contains("Festa de exemplo")));
    assert!(!com.avisos.iter().any(|a| a.contains("não consultada")));
}

#[tokio::test]
async fn instalacao_nova_mostra_prazo_vencido_ha_pouco() {
    let casa = tempfile::tempdir().unwrap();
    let ha = |id, dias, texto: &str| {
        let mut p = publicacao(id);
        let data = Local::now().date_naive() - chrono::Duration::days(dias);
        p["data_disponibilizacao"] = json!(data.to_string());
        p["texto"] = json!(texto);
        p
    };
    let itens = [
        ha(1, 31, "Manifeste-se o autor em 15 (quinze) dias corridos."),
        ha(2, 74, "Manifeste-se o autor em 5 (cinco) dias corridos."),
    ];
    let dia = com_publicacoes(casa.path(), &itens).await;
    let p = dia.painel(agora(), Some(&config())).unwrap();
    assert!(p.sugeridos.is_empty());
    assert_eq!(p.vencidos.len(), 1);
    assert!(p.vencidos[0]
        .motivo
        .contains("confira se o ato já foi cumprido"));
    assert!(!p.nada_a_fazer);
}

const SENTENCA: &str =
    "Autor: Fulano Exemplo da Silva. Ante o exposto, JULGO PROCEDENTE o pedido e \
condeno a ré a pagar R$ 1.234,56.";
const FIEL: &str =
    "Olá, [nome do cliente]. Saiu a sentença do seu processo: o juiz mandou a outra \
parte pagar R$ 1.234,56.";

fn sentenca(id: u32) -> Value {
    let mut p = publicacao(id);
    p["tipoDocumento"] = json!("Sentença");
    p["texto"] = json!(SENTENCA);
    p
}

fn hoje() -> NaiveDate {
    Local::now().date_naive()
}

/// O id do único item do painel e o que `preparar_aviso` diz dele.
async fn preparo_de(casa: &Path, item: Value) -> (Dia, String, Preparo) {
    let dia = com_publicacoes(casa, &[item]).await;
    let id = guarda::ler(&dia.pasta).unwrap().registros[0].id.clone();
    let preparo = dia.preparar_aviso(&id, hoje()).unwrap();
    (dia, id, preparo)
}

fn pedido(preparo: Preparo) -> Pedido {
    match preparo {
        Preparo::Escrever(p) => *p,
        Preparo::Recusado(m) => panic!("recusou: {m}"),
        Preparo::Pronto(_) => panic!("já havia rascunho"),
        Preparo::SemItem => panic!("não achou o item"),
    }
}

fn motivo(preparo: Preparo) -> String {
    match preparo {
        Preparo::Recusado(m) => m,
        _ => panic!("não recusou"),
    }
}

#[tokio::test]
async fn o_aviso_vai_ao_modelo_sem_nome_nem_processo() {
    let casa = tempfile::tempdir().unwrap();
    let mut item = sentenca(1);
    let processo = item["numero_processo"].as_str().unwrap().to_string();
    let formatado = zylos_juridico::cnj::ler(&processo).unwrap().formatado();
    item["texto"] = json!(format!("Processo {formatado}. {SENTENCA}"));
    let (_, _, preparo) = preparo_de(casa.path(), item).await;
    let mensagem = pedido(preparo).mensagem;
    assert!(!mensagem.contains("Fulano"), "{mensagem}");
    assert!(!mensagem.contains(&formatado), "{mensagem}");
    assert!(mensagem.contains("R$ 1.234,56"), "{mensagem}");
}

#[tokio::test]
async fn o_aviso_conferido_fica_guardado_e_nao_se_escreve_outro() {
    let casa = tempfile::tempdir().unwrap();
    let (dia, id, preparo) = preparo_de(casa.path(), sentenca(1)).await;
    let pedido = pedido(preparo);

    let inventado = FIEL.replace("1.234,56", "1.243,56");
    let problemas = dia.guardar_aviso(&pedido, &inventado, "ana").unwrap();
    assert!(problemas.unwrap_err()[0].contains("1.243,56"));
    assert!(abertos(&dia)[&id].aviso.is_none());

    let guardado = dia.guardar_aviso(&pedido, FIEL, "ana").unwrap().unwrap();
    assert_eq!(guardado.texto, FIEL);
    assert_eq!(abertos(&dia)[&id].aviso, Some(guardado.clone()));
    // O segundo pedido, feito antes de o primeiro ficar pronto, não troca o rascunho.
    let outro = FIEL.replace("Saiu", "Já saiu");
    let depois = dia.guardar_aviso(&pedido, &outro, "bia").unwrap().unwrap();
    assert_eq!(depois, guardado);
    let Preparo::Pronto(pronto) = dia.preparar_aviso(&id, hoje()).unwrap() else {
        panic!("quis escrever de novo");
    };
    assert_eq!(pronto, guardado);
}

#[tokio::test]
async fn a_republicacao_mostra_o_mesmo_aviso_e_outra_sentenca_nao() {
    let casa = tempfile::tempdir().unwrap();
    let ontem = (hoje() - chrono::Duration::days(1)).to_string();
    let primeira = sentenca(1);
    let com_mesmo_processo = |id: u32, data: &str, texto: &str| {
        let mut p = sentenca(id);
        p["numero_processo"] = primeira["numero_processo"].clone();
        p["data_disponibilizacao"] = json!(data);
        p["texto"] = json!(texto);
        p
    };
    let republicada = com_mesmo_processo(2, &ontem, SENTENCA);
    let outra = com_mesmo_processo(3, &hoje().to_string(), "JULGO EXTINTO o processo.");
    let dia = com_publicacoes(casa.path(), &[primeira.clone(), republicada, outra]).await;
    let registros = guarda::ler(&dia.pasta).unwrap().registros;
    let id = |n: u64| {
        registros
            .iter()
            .find(|r| r.id_djen == Some(n))
            .unwrap()
            .id
            .clone()
    };
    let p = pedido(dia.preparar_aviso(&id(1), hoje()).unwrap());
    let aviso = dia.guardar_aviso(&p, FIEL, "ana").unwrap().unwrap();
    assert!(matches!(
        dia.preparar_aviso(&id(2), hoje()).unwrap(),
        Preparo::Pronto(a) if a == aviso
    ));
    assert!(matches!(
        dia.preparar_aviso(&id(3), hoje()).unwrap(),
        Preparo::Escrever(_)
    ));
}

#[tokio::test]
async fn sigiloso_rotina_e_antigo_nao_ganham_aviso() {
    let casa = tempfile::tempdir().unwrap();
    let mut sigiloso = sentenca(1);
    sigiloso["texto"] = json!(format!("SEGREDO DE JUSTIÇA. {SENTENCA}"));
    let (_, _, preparo) = preparo_de(&casa.path().join("a"), sigiloso).await;
    assert!(motivo(preparo).contains("segredo"));

    let (dia, id, preparo) = preparo_de(&casa.path().join("b"), publicacao(1)).await;
    assert!(motivo(preparo).contains("rotina"));
    assert!(!abertos(&dia)[&id].pode_aviso);

    let mut antiga = sentenca(1);
    let data = hoje() - chrono::Duration::days(aviso_cliente::RECENTE_DIAS + 1);
    antiga["data_disponibilizacao"] = json!(data.to_string());
    let (dia, id, preparo) = preparo_de(&casa.path().join("c"), antiga).await;
    assert!(motivo(preparo).contains("mais de"));
    assert!(!abertos(&dia)[&id].pode_aviso);
}
