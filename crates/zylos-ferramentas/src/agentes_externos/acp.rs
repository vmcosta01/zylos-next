//! Agentes ACP como agentes externos (27.11, 27.16, 27.25): um adaptador genérico, sem
//! código por produto. Cada ficha de `~/.zylos/agentes_acp.toml` (ou de fábrica: Claude
//! Code, Codex, Gemini CLI, Hermes Agent, Antigravity pelos adaptadores ACP) vira uma opção de `codigo.delegar_acp`.
//!
//! O zylos é o cliente: abre o agente na pasta da tarefa (a cópia `git worktree` quando há
//! edição, ou uma cópia descartável em só leitura: nem todo agente pergunta antes de gravar) e atende o que ele pede dentro dessa pasta: arquivos (`fs/*`, escrita só com
//! permissão de edição) e comandos (`terminal/*`, só com `edicao_com_comandos`). Cada
//! `session/request_permission` do agente é decidido pelas permissões que a pessoa aprovou
//! na chamada de `codigo.delegar_acp` (o pedido de aprovação mostra tarefa, pasta e
//! permissões): leitura e busca passam; edição só com `edicao`; comandos só com
//! `edicao_com_comandos`. Cada decisão entra nos passos do resultado.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use zylos_acp::cliente::{AnfitriaoPasta, ClienteAcp, Decisor, Recebido};
use zylos_acp::fichas::FichaAgente;
use zylos_acp::MotivoFim;

use super::{
    versao, AgenteExterno, Disponibilidade, EventoAgente, PedidoAgente, Permissoes, ResultadoAgente,
};

pub struct AgenteAcp {
    ficha: FichaAgente,
    titulo: String,
}

impl AgenteAcp {
    pub fn novo(ficha: FichaAgente) -> Self {
        let titulo = ficha
            .titulo
            .clone()
            .unwrap_or_else(|| format!("{} (ACP)", ficha.nome));
        AgenteAcp { ficha, titulo }
    }
}

/// O `npm` da mesma instalação do `npx` da ficha (`npx.cmd` → `npm.cmd`).
fn npm_ao_lado(npx: &str) -> String {
    let caminho = Path::new(npx);
    let nome = caminho
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(npx)
        .replacen("npx", "npm", 1);
    caminho.with_file_name(nome).to_string_lossy().into_owned()
}

/// Quanto tempo o agente tem para responder ao `initialize` e abrir a sessão.
const TEMPO_ABERTURA: std::time::Duration = std::time::Duration::from_secs(120);

/// A permissão aprovada decide o pedido do agente pelo `kind` da ferramenta, e nada que
/// aponte para fora da pasta passa (nem leitura).
pub struct PorPermissoes {
    pub permissoes: Permissoes,
    /// A pasta da tarefa, canônica.
    pub raiz: PathBuf,
}

/// Todos os `locations[].path` do pedido ficam dentro de `raiz`?
pub fn locais_dentro(raiz: &Path, tool_call: &Value) -> bool {
    tool_call["locations"]
        .as_array()
        .into_iter()
        .flatten()
        .all(|l| match l["path"].as_str() {
            Some(c) => zylos_acp::cliente::dentro_de(raiz, c).is_ok(),
            None => true,
        })
}

pub fn permitido(p: Permissoes, raiz: &Path, tool_call: &Value) -> bool {
    if !locais_dentro(raiz, tool_call) {
        return false;
    }
    match tool_call["kind"].as_str().unwrap_or("other") {
        "read" | "search" | "think" | "fetch" => true,
        "edit" | "delete" | "move" => p.edita(),
        // `execute`, `switch_mode` e o resto.
        _ => p == Permissoes::EdicaoComComandos,
    }
}

impl AgenteAcp {
    async fn sessao(cliente: &ClienteAcp, pedido: &PedidoAgente) -> Result<String, String> {
        match &pedido.retomar {
            Some(id) if cliente.carrega_sessoes() => {
                cliente
                    .carregar_sessao(id, &pedido.pasta, vec![])
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(id.clone())
            }
            _ => Ok(cliente
                .nova_sessao(&pedido.pasta, vec![])
                .await
                .map_err(|e| e.to_string())?
                .0),
        }
    }
}

#[async_trait]
impl Decisor for PorPermissoes {
    async fn decidir(&self, _sessao: &str, tool_call: &Value) -> Option<bool> {
        Some(permitido(self.permissoes, &self.raiz, tool_call))
    }
}

fn texto_do_conteudo(c: &Value) -> String {
    c.as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| match b["type"].as_str() {
            Some("content") => b["content"]["text"].as_str().map(str::to_string),
            Some("diff") => Some(format!("diff em {}", b["path"].as_str().unwrap_or("?"))),
            Some("terminal") => Some(format!(
                "terminal {}",
                b["terminalId"].as_str().unwrap_or("?")
            )),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Um `session/update` (ou outro recebido) → evento do zylos. Os pedaços de texto não
/// viram passos: vão somando na resposta.
pub fn traduzir(r: &Recebido, resposta: &mut String) -> Vec<EventoAgente> {
    match r {
        Recebido::Atualizacao { update: u, .. } => match u["sessionUpdate"].as_str() {
            Some("agent_message_chunk") => {
                if let Some(t) = u["content"]["text"].as_str() {
                    resposta.push_str(t);
                }
                Vec::new()
            }
            Some("agent_thought_chunk") => vec![EventoAgente::Pensamento {
                texto: u["content"]["text"].as_str().unwrap_or("").to_string(),
            }],
            Some("tool_call") => vec![EventoAgente::Ferramenta {
                id: u["toolCallId"].as_str().unwrap_or("").to_string(),
                nome: u["title"].as_str().unwrap_or("ferramenta").to_string(),
                entrada: json!({"tipo": u["kind"], "entrada": u["rawInput"], "locais": u["locations"]}),
            }],
            Some("tool_call_update")
                if matches!(u["status"].as_str(), Some("completed") | Some("failed")) =>
            {
                vec![EventoAgente::ResultadoFerramenta {
                    id: u["toolCallId"].as_str().unwrap_or("").to_string(),
                    saida: texto_do_conteudo(&u["content"]),
                    erro: u["status"] == "failed",
                }]
            }
            Some("plan") => vec![EventoAgente::Ferramenta {
                id: String::new(),
                nome: "plano".into(),
                entrada: u["entries"].clone(),
            }],
            _ => Vec::new(),
        },
        Recebido::Permissao {
            tool_call,
            permitida,
        } => vec![EventoAgente::ResultadoFerramenta {
            id: tool_call["toolCallId"].as_str().unwrap_or("").to_string(),
            saida: format!(
                "permissão para \"{}\": {}",
                tool_call["title"].as_str().unwrap_or("?"),
                match permitida {
                    Some(true) => "permitida",
                    Some(false) => "recusada pelas permissões aprovadas",
                    None => "cancelada",
                }
            ),
            erro: *permitida != Some(true),
        }],
        Recebido::Comando { comando } => vec![EventoAgente::Ferramenta {
            id: String::new(),
            nome: "terminal".into(),
            entrada: json!({"comando": comando}),
        }],
        // A escrita que o zylos fez a pedido dele entra no relato (F39.68).
        Recebido::Arquivo {
            caminho,
            escrita: true,
        } => vec![EventoAgente::Ferramenta {
            id: String::new(),
            nome: "escrever arquivo".into(),
            entrada: json!({"tipo": "edit", "locais": [{"path": caminho}]}),
        }],
        Recebido::Arquivo { .. } => Vec::new(),
    }
}

#[async_trait]
impl AgenteExterno for AgenteAcp {
    fn nome(&self) -> &str {
        &self.ficha.nome
    }

    fn titulo(&self) -> &str {
        &self.titulo
    }

    fn le_numa_copia(&self) -> bool {
        true
    }

    async fn disponivel(&self) -> Disponibilidade {
        let f = &self.ficha;
        let achado = match f.pacote_npx() {
            // O `npx` existir não diz se o adaptador está na máquina: abre o node com ele.
            Some((pacote, false)) => {
                let args = ["--no", "--package", pacote, "--", "node", "--version"];
                let mut achou = versao(&f.comando, &args).await;
                if achou.is_err() {
                    // Com `--package` o npx não olha a pasta global, onde o `npm install -g` põe o
                    // adaptador; sem ele, como na ficha, olha (291).
                    let npm = npm_ao_lado(&f.comando);
                    let global = ["ls", "-g", "--depth=0", pacote];
                    if let Ok(v) = versao(&npm, &global).await {
                        achou = Ok(v);
                    }
                }
                match achou {
                    Ok(_) => Ok((None, "adaptador instalado".to_string())),
                    Err(e) => Err((
                        format!(
                            "o adaptador {pacote} não está instalado, e o zylos não baixa \
                             programa da internet sozinho ({e})"
                        ),
                        format!("rode `npm install -g {pacote}` se quiser usar este agente"),
                    )),
                }
            }
            pacote => match versao(&f.comando, &["--version"]).await {
                Ok(v) => Ok((
                    Some(v),
                    match pacote {
                        Some((p, _)) => {
                            format!("esta ficha baixa {p} da internet na primeira tarefa")
                        }
                        None => "comando encontrado".to_string(),
                    },
                )),
                Err(e) => Err((
                    format!("{} não encontrado ({e})", f.comando),
                    format!(
                        "instale {} ou ajuste a ficha \"{}\" em ~/.zylos/agentes_acp.toml",
                        f.comando, f.nome
                    ),
                )),
            },
        };
        let instalado = achado.is_ok();
        let (versao, detalhe, como_resolver) = match achado {
            Ok((v, d)) => (v, d, None),
            Err((d, como)) => (None, d, Some(como)),
        };
        Disponibilidade {
            nome: format!("acp:{}", f.nome),
            programa: format!("{} {}", f.comando, f.args.join(" ")),
            instalado,
            versao,
            // O login é do agente; só aparece na primeira sessão.
            logado: None,
            detalhe,
            como_resolver,
        }
    }

    async fn executar(
        &self,
        pedido: &PedidoAgente,
        eventos: mpsc::UnboundedSender<EventoAgente>,
        cancelar: CancellationToken,
    ) -> Result<ResultadoAgente, String> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let anfitriao = AnfitriaoPasta::novo(
            &pedido.pasta,
            pedido.permissoes.edita(),
            pedido.permissoes == Permissoes::EdicaoComComandos,
            Arc::new(PorPermissoes {
                permissoes: pedido.permissoes,
                raiz: pedido
                    .pasta
                    .canonicalize()
                    .map_err(|e| format!("pasta {}: {e}", pedido.pasta.display()))?,
            }),
            tx,
        )?;
        let resultado = Arc::new(Mutex::new((ResultadoAgente::default(), String::new())));
        let r2 = resultado.clone();
        let leitor = tokio::spawn(async move {
            while let Some(rec) = rx.recv().await {
                let mut g = r2.lock().expect("resultado");
                let (res, resposta) = &mut *g;
                for ev in traduzir(&rec, resposta) {
                    res.juntar(&ev);
                    let _ = eventos.send(ev);
                }
            }
        });

        let trabalho = async {
            // Abrir o agente e a sessão também respeita o tempo e o cancelamento: um agente
            // que nunca responde ao `initialize` não pode prender a ferramenta (o processo
            // morre junto com o cliente, que é solto aqui).
            let preparo = async {
                let cliente = ClienteAcp::abrir(&self.ficha, &pedido.pasta, Arc::new(anfitriao))
                    .await
                    .map_err(|e| e.to_string())?;
                let sessao = Self::sessao(&cliente, pedido).await?;
                Ok::<_, String>((cliente, sessao))
            };
            let limite = pedido.orcamento_tempo.min(TEMPO_ABERTURA);
            let (cliente, sessao) = tokio::select! {
                r = tokio::time::timeout(limite, preparo) => match r {
                    Ok(r) => r?,
                    Err(_) => return Err(format!(
                        "o agente {} não abriu a sessão em {} s", self.ficha.nome, limite.as_secs()
                    )),
                },
                _ = cancelar.cancelled() => return Err("cancelada".to_string()),
            };
            if let Ok(mut g) = resultado.lock() {
                g.0.juntar(&EventoAgente::Inicio {
                    sessao: Some(sessao.clone()),
                    modelo: None,
                });
            }
            let turno = cliente.prompt(
                &sessao,
                vec![json!({"type": "text", "text": pedido.tarefa})],
            );
            let fim = tokio::select! {
                r = tokio::time::timeout(pedido.orcamento_tempo, turno) => match r {
                    Ok(r) => r.map_err(|e| e.to_string()),
                    Err(_) => {
                        cliente.cancelar(&sessao);
                        Err(format!("o agente passou do tempo de {} min", pedido.orcamento_tempo.as_secs() / 60))
                    }
                },
                _ = cancelar.cancelled() => {
                    cliente.cancelar(&sessao);
                    Err("cancelada".to_string())
                }
            };
            cliente.fechar().await;
            fim
        };
        let fim = trabalho.await;
        // O anfitrião foi junto com o cliente: o canal fecha e o leitor termina.
        let _ = tokio::time::timeout(std::time::Duration::from_secs(5), leitor).await;
        let (mut res, resposta) = resultado
            .lock()
            .map(|g| g.clone())
            .map_err(|_| "resultado perdido".to_string())?;
        let motivo = fim?;
        if !resposta.trim().is_empty() {
            res.resposta = resposta;
        }
        if motivo != MotivoFim::Fim {
            res.erro = Some(format!("o turno terminou com {}", motivo.como_texto()));
        }
        Ok(res)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npm_da_mesma_pasta() {
        assert_eq!(npm_ao_lado("npx"), "npm");
        assert_eq!(npm_ao_lado("npx.cmd"), "npm.cmd");
        let esperado = Path::new("/opt/npx/bin").join("npm");
        assert_eq!(npm_ao_lado("/opt/npx/bin/npx"), esperado.to_string_lossy());
    }

    /// 291: o adaptador posto com `npm install -g` é achado, e o que falta continua faltando.
    #[cfg(unix)]
    #[tokio::test]
    async fn adaptador_global_conta_como_instalado() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let programa = |nome: &str, corpo: &str| {
            let p = d.path().join(nome);
            std::fs::write(&p, format!("#!/bin/sh\n{corpo}\n")).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            p.to_string_lossy().into_owned()
        };
        let npx = programa("npx", "exit 1");
        programa(
            "npm",
            "echo /lib; [ \"$1 $2 $3 $4\" = 'ls -g --depth=0 @x/ad@1.0.0' ]",
        );
        for (pacote, instalado) in [("@x/ad@1.0.0", true), ("@x/ad@2.0.0", false)] {
            let ficha = FichaAgente {
                comando: npx.clone(),
                args: vec!["--no".into(), pacote.into()],
                ..zylos_acp::fichas::de_fabrica().remove(0)
            };
            // "Text file busy": outro teste pode estar abrindo um processo bem nessa hora.
            let d = AgenteAcp::novo(ficha).disponivel().await;
            assert_eq!(d.instalado, instalado, "{pacote}: {d:?}");
        }
    }

    #[test]
    fn permissoes_por_tipo() {
        let pasta = tempfile::tempdir().unwrap();
        let raiz = pasta.path().canonicalize().unwrap();
        let r = raiz.as_path();
        let k = |t: &str| json!({"kind": t});
        assert!(permitido(Permissoes::SoLeitura, r, &k("read")));
        assert!(!permitido(Permissoes::SoLeitura, r, &k("edit")));
        assert!(permitido(Permissoes::Edicao, r, &k("edit")));
        assert!(!permitido(Permissoes::Edicao, r, &k("execute")));
        assert!(permitido(Permissoes::EdicaoComComandos, r, &k("execute")));
        assert!(!permitido(Permissoes::Edicao, r, &json!({})));
        // Ler fora da pasta não passa, mesmo sendo `read`.
        let ler = |c: &str| json!({"kind": "read", "locations": [{"path": c}]});
        assert!(!permitido(Permissoes::SoLeitura, r, &ler("/etc/passwd")));
        let dentro = raiz.join("a.txt");
        assert!(permitido(
            Permissoes::SoLeitura,
            r,
            &ler(&dentro.to_string_lossy())
        ));
        let fuga = raiz.join("../x");
        assert!(!permitido(
            Permissoes::EdicaoComComandos,
            r,
            &ler(&fuga.to_string_lossy())
        ));
    }

    #[test]
    fn pedacos_de_texto_somam_e_ferramentas_viram_passos() {
        let mut r = String::new();
        let up = |u: Value| Recebido::Atualizacao {
            sessao: "s".into(),
            update: u,
        };
        assert!(traduzir(
            &up(json!({"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "Olá, "}})),
            &mut r
        )
        .is_empty());
        traduzir(
            &up(
                json!({"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "mundo"}}),
            ),
            &mut r,
        );
        assert_eq!(r, "Olá, mundo");
        let e = traduzir(
            &up(
                json!({"sessionUpdate": "tool_call", "toolCallId": "t", "title": "Ler", "kind": "read"}),
            ),
            &mut r,
        );
        assert!(matches!(&e[0], EventoAgente::Ferramenta { nome, .. } if nome == "Ler"));
        let e = traduzir(
            &up(
                json!({"sessionUpdate": "tool_call_update", "toolCallId": "t", "status": "failed",
                       "content": [{"type": "content", "content": {"type": "text", "text": "x"}}]}),
            ),
            &mut r,
        );
        assert!(
            matches!(&e[0], EventoAgente::ResultadoFerramenta { erro: true, saida, .. } if saida == "x")
        );
    }
}
