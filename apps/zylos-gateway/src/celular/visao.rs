//! F38 38.4: o que sai para o celular é uma lista FECHADA de campos (`VisaoRemota`).
//!
//! As rotas devolvem o estado interno quase inteiro (por exemplo, `publica()` serializa a
//! `Execucao` toda e só tira alguns campos: lista de exclusão). Pela porta do celular, cada
//! rota tem a lista do que pode sair; campo novo no estado interno não sai até entrar aqui.
//! Rota sem lista devolve `{}`.
//!
//! O app do celular é o mesmo cockpit do PC, então as listas levam os campos de exibição
//! que o cockpit lê; ficam de fora o sistema, assinaturas, blocos cifrados, imagens em
//! base64, configuração (limites, aprovação, escolha de modelo), caminhos de disco
//! (worktree, instruções carregadas), tenant e dono.
//!
//! Campos de forma conhecida descem até a folha (`gasto.tokens_entrada`, `device.id`). Ficam
//! inteiros, de propósito, só os que são conteúdo para a pessoa ver: `argumentos` de uma
//! chamada (é o que ela aprova), `detalhe` de um passo, `motivos_aprovacao`,
//! `negadas_gancho` e `resposta_estruturada`.

use axum::http::Method;
use serde_json::{Map, Value};

/// Campos de uma execução completa (`GET /execucoes/:id`).
const EXECUCAO: &[&str] = &[
    "id",
    "bot",
    "estado",
    "motivo_fim",
    "pai_id",
    "tarefa",
    "resposta",
    "erro",
    "mensagens[].papel",
    "mensagens[].partes[].tipo",
    "mensagens[].partes[].texto",
    "mensagens[].partes[].mime",
    "mensagens[].chamadas[].id",
    "mensagens[].chamadas[].nome",
    "mensagens[].chamadas[].argumentos",
    "mensagens[].id_chamada",
    "mensagens[].erro",
    "passos[].numero",
    "passos[].tipo",
    "passos[].inicio",
    "passos[].fim",
    "passos[].custo_usd",
    "passos[].detalhe",
    "pendentes[].id",
    "pendentes[].nome",
    "pendentes[].argumentos",
    "motivos_aprovacao",
    "negadas_gancho",
    "plano[].id",
    "plano[].descricao",
    "plano[].estado",
    "origem.execucao_id",
    "origem.passo",
    "gasto.tokens_entrada",
    "gasto.tokens_saida",
    "gasto.tokens_cache_lido",
    "gasto.tokens_cache_escrito",
    "gasto.custo_usd",
    "gasto.chamadas_modelo",
    "gasto.chamadas_ferramenta",
    "gasto.segundos_ativos",
    "gasto.taxa_cache",
    "resposta_estruturada",
    "condicao_termino",
    "aguardando_subagente.execucao_id",
    "aguardando_subagente.bot",
    "aguardando_subagente.estado",
    "aguardando_subagente.pendentes",
    "criada_em",
    "atualizada_em",
];

/// Resumo de execução na lista (`resumo()` do `execucoes_api`).
const RESUMO_EXECUCAO: &[&str] = &[
    "id",
    "bot",
    "estado",
    "motivo_fim",
    "pai_id",
    "tarefa",
    "gasto.tokens_entrada",
    "gasto.tokens_saida",
    "gasto.tokens_cache_lido",
    "gasto.tokens_cache_escrito",
    "gasto.custo_usd",
    "gasto.chamadas_modelo",
    "gasto.chamadas_ferramenta",
    "gasto.segundos_ativos",
    "gasto.taxa_cache",
    "pendentes",
    "criada_em",
    "atualizada_em",
];

/// Um pedido de aprovação: o que a pessoa precisa ver para decidir.
const APROVACAO: &[&str] = &[
    "id",
    "bot_id",
    "tool_name",
    "action_category",
    "summary",
    "arguments_json",
    "status",
    "decision",
    "refuse_reason",
    "created_at",
    "decided_at",
    "expires_at",
    "execucao_id",
    "passo",
    "motivos_json",
    "nivel",
    "canal_origem",
    "decidido_por",
];

const THREAD: &[&str] = &[
    "id",
    "name",
    "bot_id",
    "position",
    "message_count",
    "last_message_at",
    "created_at",
    "space_id",
];

const MENSAGEM_THREAD: &[&str] = &["id", "thread_id", "role", "content", "created_at"];

const BOT: &[&str] = &[
    "nome",
    "nome_exibicao",
    "provedor",
    "modelo",
    "problema",
    "estado",
    "robo.forma",
    "robo.cor",
];

/// A lista de campos de uma rota do celular, com prefixo para listas dentro do corpo.
fn lista(metodo: &Method, caminho: &str) -> Option<(&'static str, &'static [&'static str])> {
    let r = caminho.strip_prefix("/api/v1/")?;
    let partes: Vec<&str> = r.split('/').collect();
    let get = metodo == Method::GET;
    let post = metodo == Method::POST;
    Some(match partes.as_slice() {
        ["health"] if get => ("", &["status", "active_streams", "version"]),
        ["bots"] if get => ("bots[]", BOT),
        ["bots", _, "perguntar"] if post => (
            "",
            &[
                "resposta",
                "bot",
                "provedor",
                "modelo",
                "duracao_ms",
                "tokens",
                "uso.entrada",
                "uso.saida",
            ],
        ),
        ["bots", _, "executar"] if post => {
            ("", &["execucao_id", "estado", "url", "eventos", "aviso"])
        }
        ["execucoes"] if get => ("execucoes[]", RESUMO_EXECUCAO),
        ["execucoes", _] if get => ("", EXECUCAO),
        ["execucoes", _, "cancelar" | "decidir" | "responder"] if post => {
            ("", &["aceita", "estado", "aprovado"])
        }
        ["aprovacoes"] if get => ("aprovacoes[]", APROVACAO),
        ["aprovacoes", _] if get => ("", APROVACAO),
        ["aprovacoes", _, "decidir"] if post => ("", APROVACAO),
        ["threads"] if get => ("threads[]", THREAD),
        ["threads"] | ["threads", _] => ("", THREAD),
        ["threads", _, "messages"] if get => ("messages[]", MENSAGEM_THREAD),
        ["threads", _, "messages"] if post => ("", MENSAGEM_THREAD),
        ["cerebro", "anotar"] if post => ("", &["frase"]),
        ["celular", "eu"] if get => (
            "",
            // O app trava o PIN e mostra o controle por estes campos: faltando aqui, ele lê `false`.
            &[
                "id",
                "nome",
                "estado",
                "conferencia",
                "papel",
                "pode",
                "travado",
                "controle_permitido",
                "fora.id",
                "fora.pontes",
                "fora.registrada",
            ],
        ),
        ["celular", "eu", "fora"] if post => ("", &["id", "pontes"]),
        ["celular", "tela"] if get => ("", &["permissao", "ocupada"]),
        ["celular", "tela", "abrir"] if post => ("", &["sessao", "modo", "segundos"]),
        ["celular", "tela", "acoes"] if post => ("", &["modo", "segundos"]),
        ["celular", "tela", "fechar"] if post => ("", &["fechada"]),
        ["celular", "tela", "copiado"] if get => ("", &["texto"]),
        ["celular", "tela", "copiado"] if post => ("", &["copiado"]),
        ["celular", "arquivos"] if get => (
            "",
            &[
                "escolhida",
                "pasta",
                "cortada",
                "itens[].nome",
                "itens[].pasta",
                "itens[].tamanho",
                "itens[].mudou_em",
            ],
        ),
        ["celular", "parear"] if post => (
            "",
            &[
                "device.id",
                "device.name",
                "device.platform",
                "device.paired_at",
                "device.last_seen",
                "device.estado",
                "device.papel",
                "device.conferencia",
                "token",
                "conferencia",
                "pendente_ate",
            ],
        ),
        _ => return None,
    })
}

/// O corpo que sai para o celular: só os campos da lista da rota. Rota sem lista dá `{}`;
/// erro com só `erro`/`error` passa como está.
pub fn visao_remota(metodo: &Method, caminho: &str, corpo: Value) -> Value {
    if eh_erro(&corpo) {
        return corpo;
    }
    let Some((prefixo, campos)) = lista(metodo, caminho) else {
        return Value::Object(Map::new());
    };
    let caminhos: Vec<String> = campos
        .iter()
        .map(|c| {
            if prefixo.is_empty() {
                (*c).to_string()
            } else {
                format!("{prefixo}.{c}")
            }
        })
        .collect();
    filtrar(&corpo, &caminhos)
}

/// Erro no formato do gateway: só `erro`/`error`, com texto.
fn eh_erro(corpo: &Value) -> bool {
    corpo.as_object().is_some_and(|o| {
        !o.is_empty()
            && o.iter()
                .all(|(k, v)| (k == "erro" || k == "error") && v.is_string())
    })
}

/// Árvore do que pode sair.
#[derive(Debug)]
enum No {
    /// O valor inteiro sai.
    Folha,
    /// Só as chaves listadas.
    Objeto(Vec<(String, No)>),
    /// Cada item da lista passa pelo nó de dentro.
    Lista(Box<No>),
}

impl No {
    fn objeto() -> No {
        No::Objeto(Vec::new())
    }

    fn filho(&mut self, chave: &str, novo: impl FnOnce() -> No) -> Option<&mut No> {
        let No::Objeto(filhos) = self else {
            return None;
        };
        let i = match filhos.iter().position(|(k, _)| k == chave) {
            Some(i) => i,
            None => {
                filhos.push((chave.to_string(), novo()));
                filhos.len() - 1
            }
        };
        filhos.get_mut(i).map(|(_, n)| n)
    }
}

/// Mantém só os caminhos listados (`a`, `a.b`, `a[].b`, `a[].b[].c`). Um caminho que termina
/// num nome leva o valor inteiro dali.
pub fn filtrar<S: AsRef<str>>(valor: &Value, caminhos: &[S]) -> Value {
    let mut raiz = No::objeto();
    for c in caminhos {
        let partes: Vec<&str> = c.as_ref().split('.').collect();
        let mut atual = &mut raiz;
        for (i, parte) in partes.iter().enumerate() {
            let ultima = i + 1 == partes.len();
            let (nome, lista) = match parte.strip_suffix("[]") {
                Some(n) => (n, true),
                None => (*parte, false),
            };
            let novo = || match (lista, ultima) {
                (true, true) => No::Lista(Box::new(No::Folha)),
                (true, false) => No::Lista(Box::new(No::objeto())),
                (false, true) => No::Folha,
                (false, false) => No::objeto(),
            };
            let Some(n) = atual.filho(nome, novo) else {
                break;
            };
            atual = match n {
                No::Lista(dentro) => dentro.as_mut(),
                outro => outro,
            };
        }
    }
    aplicar(valor, &raiz)
}

fn aplicar(valor: &Value, no: &No) -> Value {
    match (no, valor) {
        (No::Folha, v) => v.clone(),
        // Virar `{}` ou `[]` faria o app ler um valor que não existe.
        (_, Value::Null) => Value::Null,
        (No::Objeto(filhos), Value::Object(o)) => {
            let mut saida = Map::new();
            for (k, n) in filhos {
                if let Some(v) = o.get(k) {
                    saida.insert(k.clone(), aplicar(v, n));
                }
            }
            Value::Object(saida)
        }
        (No::Lista(dentro), Value::Array(itens)) => {
            Value::Array(itens.iter().map(|v| aplicar(v, dentro)).collect())
        }
        // Lista no lugar de objeto (ou o contrário): a forma não é a esperada, nada sai.
        (No::Objeto(_), _) => Value::Object(Map::new()),
        (No::Lista(_), _) => Value::Array(Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Serializa a visão e confere que nenhuma chave proibida saiu.
    fn ver(metodo: Method, caminho: &str, entrada: Value) -> String {
        let texto = visao_remota(&metodo, caminho, entrada).to_string();
        for proibido in [
            "segredo_interno",
            "sistema",
            "ultima_assinatura",
            "aprovadas",
            "worktree",
            "tenant",
            "dono",
            "limites",
            "aprovacao",
            "assinatura",
            "cifrado",
            "base64",
        ] {
            assert!(
                !texto.contains(&format!("\"{proibido}\"")),
                "{proibido} saiu em {metodo} {caminho}: {texto}"
            );
        }
        texto
    }

    #[test]
    fn campo_vazio_continua_vazio() {
        let eu = visao_remota(
            &Method::GET,
            "/api/v1/celular/eu",
            json!({ "id": "a", "fora": null }),
        );
        assert_eq!(eu["fora"], Value::Null);
        assert!(eu.as_object().is_some_and(|o| o.contains_key("fora")));
    }

    fn aprovacao() -> Value {
        json!({
            "id": "a1", "bot_id": "b", "tool_name": "shell", "action_category": "c",
            "summary": "s", "arguments_json": "{}", "status": "pending", "decision": null,
            "refuse_reason": null, "created_at": "c", "decided_at": null, "expires_at": null,
            "execucao_id": "e1", "passo": 1, "motivos_json": "[]", "nivel": "alto",
            "canal_origem": "co", "decidido_por": "local:dono", "segredo_interno": "x",
            "tenant": "t", "dono": "d", "hash_equivalencia": "h", "receipt_json": "r"
        })
    }

    #[test]
    fn cada_rota_tira_segredos_e_mantem_o_que_o_app_mostra() {
        // Sem estes três campos o app mostra "Conexão perdida" com o PC ligado.
        let saude = json!({"status": "ok", "active_streams": 0, "version": "1"});
        let mut inteira = saude.clone();
        inteira["segredo_interno"] = json!("x");
        assert_eq!(visao_remota(&Method::GET, "/api/v1/health", inteira), saude);

        let s = ver(
            Method::GET,
            "/api/v1/bots",
            json!({"bots": [{"nome": "b1", "nome_exibicao": "Bot", "provedor": "x",
                "modelo": "m", "problema": null, "estado": "ocioso",
                "robo": {"forma": "gota", "cor": "azul", "segredo_interno": "x"}, "segredo_interno": "x"}],
                "segredo_interno": "x"}),
        );
        assert!(s.contains("\"nome_exibicao\":\"Bot\""), "{s}");
        assert!(s.contains("\"forma\":\"gota\""), "{s}");

        let s = ver(
            Method::POST,
            "/api/v1/bots/b/perguntar",
            json!({"resposta": "oi", "bot": "b", "provedor": "p", "modelo": "m",
                "duracao_ms": 10, "tokens": 5, "uso": {"entrada": 1, "segredo_interno": "x"}, "segredo_interno": "x"}),
        );
        assert!(s.contains("\"uso\":{\"entrada\":1}"), "{s}");

        let s = ver(
            Method::POST,
            "/api/v1/bots/b/executar",
            json!({"execucao_id": "e1", "estado": "pendente", "url": "u", "eventos": "v",
                "segredo_interno": "x"}),
        );
        assert!(s.contains("\"execucao_id\":\"e1\""), "{s}");

        let s = ver(
            Method::GET,
            "/api/v1/execucoes",
            json!({"execucoes": [{"id": "e1", "bot": "b", "estado": "rodando", "tarefa": "t",
                "gasto": {"tokens_entrada": 3, "segredo_interno": "x"}, "pendentes": 0, "criada_em": "c",
                "segredo_interno": "x", "sistema": "s", "tenant": "t"}]}),
        );
        assert!(s.contains("\"gasto\":{\"tokens_entrada\":3}"), "{s}");

        let s = ver(
            Method::GET,
            "/api/v1/execucoes/e1",
            json!({
                "id": "e1", "bot": "b", "estado": "pausada", "tarefa": "t", "resposta": "r",
                "mensagens": [{
                    "papel": "assistente",
                    "partes": [
                        {"tipo": "texto", "texto": "oi", "segredo_interno": "x"},
                        {"tipo": "raciocinio", "texto": "pensei", "assinatura": "sig", "cifrado": "enc"},
                        {"tipo": "imagem", "mime": "image/png", "base64": "abc"}
                    ],
                    "chamadas": [{"id": "c1", "nome": "web.ler", "argumentos": {"url": "u"},
                        "segredo_interno": "x"}],
                    "segredo_interno": "x"
                }, {"papel": "resultado_ferramenta", "id_chamada": "c1", "erro": false, "partes": []}],
                "passos": [{"numero": 1, "tipo": "modelo", "inicio": "i", "detalhe": {"k": 1},
                    "segredo_interno": "x"}],
                "pendentes": [{"id": "p1", "nome": "shell", "argumentos": {}, "segredo_interno": "x"}],
                "motivos_aprovacao": {"p1": ["CPF"]}, "plano": [{"id": "1", "descricao": "d"}],
                "gasto": {"tokens_entrada": 1, "taxa_cache": 0.5},
                "aguardando_subagente": {"execucao_id": "f1", "segredo_interno": "x"},
                "sistema": "sys", "ultima_assinatura": "ua", "aprovadas": ["x"],
                "worktree": {"pasta": "/tmp"}, "tenant": "t1", "dono": "d", "limites": {},
                "aprovacao": {}, "instrucoes_carregadas": ["/home"], "escolha": {"modelo": "m"},
                "segredo_interno": "x"
            }),
        );
        for esperado in [
            "\"motivos_aprovacao\":{\"p1\":[\"CPF\"]}",
            "\"texto\":\"pensei\"",
            "\"mime\":\"image/png\"",
            "\"argumentos\":{\"url\":\"u\"}",
            "\"id_chamada\":\"c1\"",
            "\"taxa_cache\":0.5",
            "\"aguardando_subagente\":{\"execucao_id\":\"f1\"}",
            "\"detalhe\":{\"k\":1}",
        ] {
            assert!(s.contains(esperado), "falta {esperado}: {s}");
        }
        assert!(!s.contains("instrucoes_carregadas") && !s.contains("escolha"));

        let s = ver(
            Method::POST,
            "/api/v1/execucoes/e1/decidir",
            json!({"aprovado": true, "estado": "rodando", "segredo_interno": "x"}),
        );
        assert!(s.contains("\"aprovado\":true"), "{s}");

        let s = ver(
            Method::GET,
            "/api/v1/aprovacoes",
            json!({"aprovacoes": [aprovacao()]}),
        );
        assert!(s.contains("\"tool_name\":\"shell\""), "{s}");
        assert!(!s.contains("hash_equivalencia") && !s.contains("receipt_json"));
        let s = ver(Method::GET, "/api/v1/aprovacoes/a1", aprovacao());
        assert!(s.contains("\"summary\":\"s\""), "{s}");
        let s = ver(Method::POST, "/api/v1/aprovacoes/a1/decidir", aprovacao());
        assert!(s.contains("\"decidido_por\":\"local:dono\""), "{s}");

        let thread = json!({"id": "t1", "name": "n", "bot_id": "b", "position": 0,
            "message_count": 1, "last_message_at": "l", "created_at": "c", "space_id": "s",
            "segredo_interno": "x", "tenant": "t"});
        let s = ver(
            Method::GET,
            "/api/v1/threads",
            json!({"threads": [thread.clone()]}),
        );
        assert!(s.contains("\"message_count\":1"), "{s}");
        let s = ver(Method::POST, "/api/v1/threads", thread);
        assert!(s.contains("\"space_id\":\"s\""), "{s}");

        let msg = json!({"id": "m1", "thread_id": "t1", "role": "user", "content": "oi",
            "created_at": "c", "segredo_interno": "x"});
        let s = ver(
            Method::GET,
            "/api/v1/threads/t1/messages",
            json!({"messages": [msg.clone()]}),
        );
        assert!(s.contains("\"content\":\"oi\""), "{s}");
        let s = ver(Method::POST, "/api/v1/threads/t1/messages", msg);
        assert!(s.contains("\"role\":\"user\""), "{s}");

        let s = ver(
            Method::GET,
            "/api/v1/celular/eu",
            json!({"id": "dev-1", "nome": "Pixel", "estado": "ativo", "papel": "leitor",
                "pode": {"aprovar": false}, "travado": true, "controle_permitido": true,
                "fora": {"id": "aa", "pontes": ["https://p"], "registrada": true,
                    "segredo_interno": "x"},
                "segredo_interno": "x"}),
        );
        assert!(s.contains("\"pode\":{\"aprovar\":false}"), "{s}");
        assert!(s.contains("\"travado\":true"), "{s}");
        assert!(s.contains("\"controle_permitido\":true"), "{s}");
        assert!(s.contains("\"registrada\":true"), "{s}");

        let s = ver(
            Method::POST,
            "/api/v1/celular/eu/fora",
            json!({"id": "aa", "pontes": ["https://p"], "segredo_interno": "x"}),
        );
        assert!(s.contains("\"pontes\":[\"https://p\"]"), "{s}");

        let s = ver(
            Method::POST,
            "/api/v1/celular/parear",
            json!({"device": {"id": "dev-1", "estado": "pendente", "segredo_interno": "x"}, "token": "zyl_cel_x",
                "conferencia": "1234", "pendente_ate": 9, "segredo_interno": "x"}),
        );
        // Compara o valor, não o texto: a ordem das chaves depende do recurso
        // `preserve_order` do serde_json, que outro crate do workspace pode ligar.
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert_eq!(
            v["device"],
            json!({"estado": "pendente", "id": "dev-1"}),
            "{s}"
        );
    }

    #[test]
    fn rota_desconhecida_e_metodo_errado_dao_vazio() {
        let corpo = json!({"qualquer": "coisa"});
        assert_eq!(
            visao_remota(&Method::GET, "/api/v1/provedores", corpo.clone()),
            json!({})
        );
        assert_eq!(
            visao_remota(&Method::DELETE, "/api/v1/execucoes/e1", corpo.clone()),
            json!({})
        );
        assert_eq!(visao_remota(&Method::GET, "/fora/da/api", corpo), json!({}));
    }

    #[test]
    fn erro_passa_igual() {
        let erro = json!({"erro": "x", "error": "y"});
        assert_eq!(
            visao_remota(&Method::GET, "/api/v1/bots", erro.clone()),
            erro
        );
    }

    #[test]
    fn forma_inesperada_nao_vaza() {
        let lista = json!([{"id": "e1", "segredo_interno": "x"}]);
        assert_eq!(
            visao_remota(&Method::GET, "/api/v1/execucoes/e1", lista),
            json!({})
        );
        let objeto = json!({"bots": {"nome": "b1", "segredo_interno": "x"}});
        assert_eq!(
            visao_remota(&Method::GET, "/api/v1/bots", objeto),
            json!({"bots": []})
        );
    }
}
