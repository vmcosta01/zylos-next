//! O núcleo pelo transporte stdio: versões, ferramentas, progresso, elicitation,
//! cancelamento, recursos e prompts, com um backend falso.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Map, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use zylos_mcp_servidor::*;

struct Falso;

#[async_trait]
impl Backend for Falso {
    fn info(&self) -> InfoServidor {
        InfoServidor {
            nome: "falso".into(),
            titulo: Some("Falso".into()),
            versao: "0".into(),
            instrucoes: Some("teste".into()),
        }
    }
    fn tem_recursos(&self) -> bool {
        true
    }
    fn tem_prompts(&self) -> bool {
        true
    }
    async fn ferramentas(&self, _: &Ctx) -> Result<Vec<Ferramenta>, ErroMcp> {
        let mut f = Ferramenta::nova("eco", "devolve", json!({"type": "object"}));
        f.dicas = Some(Dicas {
            read_only_hint: true,
            ..Default::default()
        });
        f.esquema_saida = Some(json!({"type": "object"}));
        Ok(vec![
            f,
            Ferramenta::nova("perigosa", "pede aprovação", json!({"type": "object"})),
        ])
    }
    async fn chamar(&self, ctx: &Ctx, nome: &str, args: Value) -> Result<Resultado, ErroMcp> {
        match nome {
            "eco" => Ok(Resultado {
                conteudo: vec![Conteudo::Texto(args.to_string())],
                estruturado: Some(json!({"eco": args})),
                erro: false,
            }),
            "perigosa" => {
                ctx.progresso("aguardando aprovação");
                match ctx
                    .perguntar_aprovacao("aprovar?", Duration::from_secs(5))
                    .await
                {
                    Some(true) => Ok(Resultado::texto("feito")),
                    Some(false) => Ok(Resultado::falha("recusada")),
                    None => Ok(Resultado::falha("sem resposta")),
                }
            }
            "lenta" => {
                ctx.cancelar.cancelled().await;
                Ok(Resultado::falha("cancelada"))
            }
            _ => Err(ErroMcp::params(format!("ferramenta desconhecida: {nome}"))),
        }
    }
    async fn recursos(&self, _: &Ctx) -> Result<Vec<Recurso>, ErroMcp> {
        Ok(vec![Recurso {
            uri: "zylos://x".into(),
            name: "x".into(),
            description: None,
            mime_type: Some("text/plain".into()),
        }])
    }
    async fn ler_recurso(&self, _: &Ctx, uri: &str) -> Result<Vec<ConteudoRecurso>, ErroMcp> {
        if uri == "zylos://x" {
            Ok(vec![ConteudoRecurso {
                uri: uri.into(),
                mime_type: None,
                text: "conteúdo".into(),
            }])
        } else {
            Err(ErroMcp::recurso_inexistente(uri))
        }
    }
    async fn prompts(&self, _: &Ctx) -> Result<Vec<Prompt>, ErroMcp> {
        Ok(vec![Prompt {
            name: "p".into(),
            description: None,
            arguments: vec![],
        }])
    }
    async fn prompt(
        &self,
        _: &Ctx,
        _: &str,
        args: &Map<String, Value>,
    ) -> Result<PromptObtido, ErroMcp> {
        Ok(PromptObtido {
            descricao: None,
            mensagens: vec![MensagemPrompt {
                papel: "user".into(),
                texto: format!("oi {}", args.get("x").and_then(Value::as_str).unwrap_or("")),
            }],
        })
    }
}

struct Cliente {
    escrever: tokio::io::DuplexStream,
    ler: tokio::io::Lines<BufReader<tokio::io::DuplexStream>>,
}

impl Cliente {
    fn novo() -> Cliente {
        Cliente::com(Arc::new(Falso))
    }
    fn com(b: Arc<dyn Backend>) -> Cliente {
        let (cli_esc, srv_ler) = tokio::io::duplex(1 << 16);
        let (srv_esc, cli_ler) = tokio::io::duplex(1 << 16);
        tokio::spawn(stdio::servir(b, srv_ler, srv_esc));
        Cliente {
            escrever: cli_esc,
            ler: BufReader::new(cli_ler).lines(),
        }
    }
    async fn mandar(&mut self, v: Value) {
        self.escrever
            .write_all(format!("{v}\n").as_bytes())
            .await
            .unwrap();
    }
    async fn proxima(&mut self) -> Value {
        let l = tokio::time::timeout(Duration::from_secs(5), self.ler.next_line())
            .await
            .expect("sem resposta")
            .unwrap()
            .unwrap();
        serde_json::from_str(&l).unwrap()
    }
    async fn iniciar(&mut self, versao: &str, caps: Value) -> Value {
        self.mandar(json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{
            "protocolVersion": versao, "capabilities": caps, "clientInfo": {"name": "teste", "version": "1"}}}))
            .await;
        let r = self.proxima().await;
        self.mandar(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
            .await;
        r
    }
}

#[tokio::test]
async fn compatibilidade_com_as_quatro_versoes() {
    for v in VERSOES {
        let mut c = Cliente::novo();
        let r = c.iniciar(v, json!({})).await;
        assert_eq!(r["result"]["protocolVersion"], v);
        assert_eq!(r["result"]["serverInfo"]["name"], "falso");
        assert!(r["result"]["capabilities"]["tools"].is_object());
        c.mandar(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}))
            .await;
        let l = c.proxima().await;
        let eco = &l["result"]["tools"][0];
        assert_eq!(eco["name"], "eco");
        assert_eq!(
            eco.get("annotations").is_some(),
            desde(v, "2025-03-26"),
            "{v}"
        );
        assert_eq!(
            eco.get("outputSchema").is_some(),
            desde(v, "2025-06-18"),
            "{v}"
        );
        c.mandar(json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"eco","arguments":{"a":1}}}))
            .await;
        let r = c.proxima().await;
        assert_eq!(r["result"]["isError"], false);
        assert_eq!(
            r["result"].get("structuredContent").is_some(),
            desde(v, "2025-06-18")
        );
        assert!(!r["result"]["content"].as_array().unwrap().is_empty());
    }
    // Versão desconhecida recebe a mais nova.
    let mut c = Cliente::novo();
    let r = c.iniciar("2030-01-01", json!({})).await;
    assert_eq!(r["result"]["protocolVersion"], VERSAO_ATUAL);
}

#[tokio::test]
async fn erros_de_protocolo() {
    let mut c = Cliente::novo();
    c.iniciar(VERSAO_ATUAL, json!({})).await;
    c.escrever.write_all(b"{nao json\n").await.unwrap();
    assert_eq!(c.proxima().await["error"]["code"], codigo::PARSE);
    c.mandar(json!({"jsonrpc":"2.0","id":3,"method":"nada"}))
        .await;
    let e = c.proxima().await;
    assert_eq!(e["error"]["code"], codigo::METODO_INEXISTENTE);
    // F60.12: o mesmo código fixo que o HTTP do gateway devolve num 404.
    assert_eq!(e["error"]["data"]["codigo"], "nao_encontrado");
    assert_eq!(e["error"]["data"]["tentar_de_novo"], false);
    assert_eq!(e["error"]["data"]["versao_contrato"], 1);
    c.mandar(json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"x"}}))
        .await;
    assert_eq!(c.proxima().await["error"]["code"], codigo::PARAMS_INVALIDOS);
    c.mandar(json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"eco","arguments":[1]}}))
        .await;
    assert_eq!(c.proxima().await["error"]["code"], codigo::PARAMS_INVALIDOS);
    c.mandar(
        json!({"jsonrpc":"2.0","id":6,"method":"resources/read","params":{"uri":"zylos://y"}}),
    )
    .await;
    assert_eq!(
        c.proxima().await["error"]["code"],
        codigo::RECURSO_INEXISTENTE
    );
    // Lote: duas respostas.
    c.mandar(
        json!([{"jsonrpc":"2.0","id":7,"method":"ping"},{"jsonrpc":"2.0","id":8,"method":"ping"}]),
    )
    .await;
    let mut ids = vec![
        c.proxima().await["id"].clone(),
        c.proxima().await["id"].clone(),
    ];
    ids.sort_by_key(|v| v.as_i64());
    assert_eq!(ids, vec![json!(7), json!(8)]);
}

#[tokio::test]
async fn progresso_e_elicitation_aprovam_e_recusam() {
    for (aceitar, esperado) in [(true, false), (false, true)] {
        let mut c = Cliente::novo();
        c.iniciar("2025-06-18", json!({"elicitation": {}})).await;
        c.mandar(json!({"jsonrpc":"2.0","id":"a","method":"tools/call",
            "params":{"name":"perigosa","arguments":{},"_meta":{"progressToken":"t1"}}}))
            .await;
        let p = c.proxima().await;
        assert_eq!(p["method"], "notifications/progress");
        assert_eq!(p["params"]["progressToken"], "t1");
        assert_eq!(p["params"]["message"], "aguardando aprovação");
        let pedido = c.proxima().await;
        assert_eq!(pedido["method"], "elicitation/create");
        assert_eq!(
            pedido["params"]["requestedSchema"]["required"][0],
            "aprovar"
        );
        // Um ping no meio não fica preso atrás da chamada.
        c.mandar(json!({"jsonrpc":"2.0","id":"p","method":"ping"}))
            .await;
        assert_eq!(c.proxima().await["id"], "p");
        let resposta = if aceitar {
            json!({"action": "accept", "content": {"aprovar": true}})
        } else {
            json!({"action": "decline"})
        };
        c.mandar(json!({"jsonrpc":"2.0","id": pedido["id"], "result": resposta}))
            .await;
        let r = c.proxima().await;
        assert_eq!(r["id"], "a");
        assert_eq!(r["result"]["isError"], esperado);
    }
}

#[tokio::test]
async fn sem_capacidade_nao_pergunta() {
    let mut c = Cliente::novo();
    c.iniciar("2025-06-18", json!({})).await;
    c.mandar(json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"perigosa"}}))
        .await;
    // Sem progressToken não há progresso; sem elicitation não há pergunta.
    let r = c.proxima().await;
    assert_eq!(r["id"], 1);
    assert_eq!(r["result"]["content"][0]["text"], "sem resposta");
}

#[tokio::test]
async fn cancelamento_pelo_cliente() {
    let mut c = Cliente::novo();
    c.iniciar(VERSAO_ATUAL, json!({})).await;
    c.mandar(json!({"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"lenta"}}))
        .await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    c.mandar(json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":9}}))
        .await;
    let r = c.proxima().await;
    assert_eq!(r["id"], 9);
    assert_eq!(r["result"]["content"][0]["text"], "cancelada");
}

#[tokio::test]
async fn recursos_e_prompts() {
    let mut c = Cliente::novo();
    let r = c.iniciar(VERSAO_ATUAL, json!({})).await;
    assert!(r["result"]["capabilities"]["resources"].is_object());
    assert!(r["result"]["capabilities"]["prompts"].is_object());
    c.mandar(json!({"jsonrpc":"2.0","id":1,"method":"resources/list"}))
        .await;
    assert_eq!(
        c.proxima().await["result"]["resources"][0]["mimeType"],
        "text/plain"
    );
    c.mandar(
        json!({"jsonrpc":"2.0","id":2,"method":"resources/read","params":{"uri":"zylos://x"}}),
    )
    .await;
    assert_eq!(
        c.proxima().await["result"]["contents"][0]["text"],
        "conteúdo"
    );
    c.mandar(json!({"jsonrpc":"2.0","id":3,"method":"resources/templates/list"}))
        .await;
    assert!(c.proxima().await["result"]["resourceTemplates"].is_array());
    c.mandar(json!({"jsonrpc":"2.0","id":4,"method":"prompts/list"}))
        .await;
    assert_eq!(c.proxima().await["result"]["prompts"][0]["name"], "p");
    c.mandar(json!({"jsonrpc":"2.0","id":5,"method":"prompts/get","params":{"name":"p","arguments":{"x":"zé"}}}))
        .await;
    let r = c.proxima().await;
    assert_eq!(r["result"]["messages"][0]["content"]["text"], "oi zé");
}

/// F61.16: sem o motor, o servidor sobe, lista a ferramenta de estado e cada chamada diz o
/// motivo e o que fazer, em vez de a conexão cair.
#[tokio::test]
async fn sem_o_motor_responde_indisponivel_e_o_que_fazer() {
    let mut c = Cliente::com(Arc::new(indisponivel::Indisponivel {
        motivo: "o banco de dados está travado por outro processo".into(),
        como_resolver: "feche o outro zylos aberto".into(),
    }));
    let r = c.iniciar("2025-06-18", json!({})).await;
    assert!(r["result"]["instructions"]
        .as_str()
        .unwrap()
        .contains("feche o outro zylos"));
    c.mandar(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}))
        .await;
    let l = c.proxima().await;
    assert_eq!(l["result"]["tools"][0]["name"], indisponivel::NOME, "{l}");
    for nome in [indisponivel::NOME, "zylos.bots.executar"] {
        c.mandar(json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name": nome, "arguments": {}}}))
            .await;
        let r = c.proxima().await;
        assert_eq!(r["result"]["isError"], true, "{r}");
        let t = r["result"]["content"][0]["text"].as_str().unwrap();
        assert!(t.contains("travado") && t.contains("Faça: feche"), "{t}");
    }
    c.mandar(json!({"jsonrpc":"2.0","id":3,"method":"ping"}))
        .await;
    assert!(c.proxima().await["result"].is_object());
}
