//! Execução de código pelo agente (F17 do `docs/PLANO-100.md`).
//!
//! - `codigo.executar`: Python, JavaScript (Node) ou Bash no primeiro executor disponível da
//!   escada `ZYLOS_CODIGO_EXECUTORES` (padrão `docker,podman,nativo,wasm`). Sem Docker, o
//!   `nativo` (F17.10 a 17.12) isola o Python/Node instalados com as travas do sistema
//!   (AppContainer no Windows, Landlock + seccomp no Linux, Seatbelt no macOS); sem nada
//!   disso, o WASM roda Python e JavaScript sem instalar nada.
//! - `codigo.executar_wsl` (só no Windows): o mesmo na distro WSL `zylos-sandbox`, com
//!   pacotes nativos; isolamento mais fraco, por isso pede aprovação por padrão.
//! - `codigo.executar_wasm`: roda um módulo `.wasm` do espaço de trabalho (programa WASI ou
//!   função exportada), sem rede.
//!
//! Em todos: rede desligada, tempo e memória limitados, o espaço de trabalho é a pasta atual
//! (`/work` nos que montam; `ZYLOS_WORK` no nativo) e o que o código criar lá volta como
//! artefato (17.9).

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::sync::Semaphore;
use zylos_evidence_ledger::fatos::{self, Binario};
use zylos_sandbox::executor::{
    Disponibilidade, ErroExecucao, Escada, Executor, ItemDiagnostico, Linguagem, PedidoExecucao,
    ResultadoExecucao,
};
use zylos_sandbox::executor_conteiner::{ExecutorDocker, ExecutorPodman, Imagens};
use zylos_sandbox::executor_nativo::ExecutorNativo;
use zylos_sandbox::executor_wasm::{self, Entrada, ExecutorWasm, OpcoesWasm};
use zylos_sandbox::executor_wsl::ExecutorWsl;

use crate::arquivos::{conteudo_mudou, retrato, Retrato};
use crate::pacotes_comando::recusar_pacote_falso;
use crate::{arquivos, corte, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Executores conhecidos, na ordem padrão. `wsl` só entra se pedido (pede aprovação).
pub const EXECUTORES_PADRAO: &[&str] = &["docker", "podman", "nativo", "wasm"];
pub const EXECUTORES_CONHECIDOS: &[&str] = &["docker", "podman", "nativo", "wsl", "wasm"];

#[derive(Debug, Clone)]
pub struct OpcoesCodigo {
    pub imagens: Imagens,
    pub memoria_bytes: u64,
    pub max_simultaneos: usize,
    pub tempo_padrao_s: u64,
    pub tempo_maximo_s: u64,
    /// Ordem da escada (`ZYLOS_CODIGO_EXECUTORES`).
    pub executores: Vec<String>,
    pub wasm: OpcoesWasm,
    /// Sandbox nativo (`ZYLOS_NATIVO_PYTHON`, `ZYLOS_NATIVO_NODE`).
    pub nativo: ExecutorNativo,
    /// Espera antes de preparar os runtimes WASM ao subir (`ZYLOS_RUNTIMES_ATRASO_S`,
    /// padrão 60 s; 0 = na hora), para não disputar CPU com a abertura da interface.
    pub atraso_preparo: std::time::Duration,
    /// Pasta de dados do zylos (disco da distro WSL).
    pub casa: PathBuf,
    /// Tamanho máximo de um artefato devolvido na lista (o arquivo fica no espaço de qualquer
    /// jeito; acima disto ele só aparece marcado como grande).
    pub max_artefato_bytes: u64,
    /// Ambientes por conversa (34.23); `None` = cada execução roda do zero.
    pub ambientes: Option<Arc<zylos_sandbox::ambientes::Ambientes>>,
}

impl Default for OpcoesCodigo {
    fn default() -> Self {
        let casa = PathBuf::from(".zylos");
        OpcoesCodigo {
            imagens: Imagens::default(),
            memoria_bytes: 512 * 1024 * 1024,
            max_simultaneos: 2,
            tempo_padrao_s: 60,
            tempo_maximo_s: 300,
            executores: EXECUTORES_PADRAO.iter().map(|s| s.to_string()).collect(),
            wasm: OpcoesWasm::em(casa.join("runtimes")),
            nativo: ExecutorNativo::default(),
            atraso_preparo: std::time::Duration::from_secs(60),
            casa,
            max_artefato_bytes: 50 * 1024 * 1024,
            ambientes: None,
        }
    }
}

impl OpcoesCodigo {
    /// Lê do ambiente:
    /// - `ZYLOS_CODIGO_EXECUTORES` (`docker,podman,nativo,wasm`; acrescente `wsl` para usá-lo sem aprovação)
    /// - `ZYLOS_NATIVO_PYTHON`, `ZYLOS_NATIVO_NODE` (caminho do interpretador do `nativo`)
    /// - `ZYLOS_CODIGO_IMAGEM_PYTHON`, `_NODE`, `_BASH`
    /// - `ZYLOS_CODIGO_MEMORIA_MB`, `ZYLOS_CODIGO_MAX_ARTEFATO_MB`
    /// - `ZYLOS_RUNTIMES_DIR` (padrão `~/.zylos/runtimes`), `ZYLOS_RUNTIMES_DOWNLOAD=0`,
    ///   `ZYLOS_RUNTIME_PYTHON_URL`, `ZYLOS_RUNTIME_JS_URL` (espelhos; o hash não muda)
    /// - `ZYLOS_RUNTIMES_ATRASO_S` (espera antes de preparar os runtimes WASM; padrão 60 s)
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut o = Self::default();
        let var = |n: &str| ambiente(n).filter(|v| !v.trim().is_empty());
        if let Some(i) = var("ZYLOS_CODIGO_IMAGEM_PYTHON") {
            o.imagens.python = i;
        }
        if let Some(i) = var("ZYLOS_CODIGO_IMAGEM_NODE") {
            o.imagens.node = i;
        }
        if let Some(i) = var("ZYLOS_CODIGO_IMAGEM_BASH") {
            o.imagens.bash = i;
        }
        if let Some(mb) = var("ZYLOS_CODIGO_MEMORIA_MB").and_then(|v| v.trim().parse::<u64>().ok())
        {
            o.memoria_bytes = mb.max(16) * 1024 * 1024;
        }
        if let Some(mb) =
            var("ZYLOS_CODIGO_MAX_ARTEFATO_MB").and_then(|v| v.trim().parse::<u64>().ok())
        {
            o.max_artefato_bytes = mb * 1024 * 1024;
        }
        if let Some(lista) = var("ZYLOS_CODIGO_EXECUTORES") {
            let v: Vec<String> = lista
                .split([',', ' ', ';'])
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| EXECUTORES_CONHECIDOS.contains(&s.as_str()))
                .collect();
            if !v.is_empty() {
                o.executores = v;
            } else {
                tracing::warn!("ZYLOS_CODIGO_EXECUTORES={lista:?} não tem nenhum executor conhecido; usando o padrão");
            }
        }
        o.nativo = ExecutorNativo::do_ambiente(ambiente);
        o.casa = zylos_pensar::casa_zylos(ambiente);
        o.wasm = OpcoesWasm::em(
            var("ZYLOS_RUNTIMES_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| o.casa.join("runtimes")),
        );
        o.wasm.permitir_download = !matches!(
            var("ZYLOS_RUNTIMES_DOWNLOAD").as_deref().map(str::trim),
            Some("0" | "false" | "nao" | "não" | "off")
        );
        o.wasm.url_python = var("ZYLOS_RUNTIME_PYTHON_URL");
        o.wasm.url_quickjs = var("ZYLOS_RUNTIME_JS_URL");
        o.ambientes = zylos_sandbox::ambientes::Ambientes::ligados();
        if let Some(v) = var("ZYLOS_RUNTIMES_ATRASO_S") {
            match v.trim().parse::<u64>() {
                Ok(s) => o.atraso_preparo = std::time::Duration::from_secs(s),
                Err(_) => tracing::warn!(
                    "ZYLOS_RUNTIMES_ATRASO_S={v:?} não é um número de segundos; usando {} s",
                    o.atraso_preparo.as_secs()
                ),
            }
        }
        o
    }

    pub fn executor(&self, nome: &str) -> Option<Arc<dyn Executor>> {
        Some(match nome {
            "docker" => Arc::new(ExecutorDocker {
                imagens: self.imagens.clone(),
                ambientes: self.ambientes.clone(),
            }),
            "podman" => Arc::new(ExecutorPodman {
                imagens: self.imagens.clone(),
            }),
            "wsl" => Arc::new(ExecutorWsl::novo(self.casa.clone())),
            "nativo" => Arc::new(self.nativo.clone()),
            "wasm" => Arc::new(ExecutorWasm::novo(self.wasm.clone())),
            _ => return None,
        })
    }

    /// N1: se o WASM está na escada, começa a baixar e compilar os runtimes em segundo
    /// plano, para a primeira execução de Python não esperar minutos. Chame dentro do tokio.
    pub fn preparar_runtimes_em_segundo_plano(&self) {
        if self.executores.iter().any(|n| n == "wasm") {
            let wasm = self.wasm.clone();
            let atraso = self.atraso_preparo;
            if atraso.is_zero() {
                ExecutorWasm::novo(wasm).preparar_em_segundo_plano();
            } else {
                // Espera antes de baixar/compilar para não disputar CPU com a abertura.
                tokio::spawn(async move {
                    tokio::time::sleep(atraso).await;
                    ExecutorWasm::novo(wasm).preparar_em_segundo_plano();
                });
            }
        }
    }

    pub fn escada(&self) -> Escada {
        Escada::nova(
            self.executores
                .iter()
                .filter_map(|n| self.executor(n))
                .collect(),
        )
    }
}

/// Diagnóstico de todos os executores conhecidos (`zylos-cli doutor`, `GET /sistema/executores`).
pub async fn diagnostico(op: &OpcoesCodigo) -> Value {
    let mut itens: Vec<ItemDiagnostico> = Vec::new();
    for nome in EXECUTORES_CONHECIDOS {
        let Some(e) = op.executor(nome) else { continue };
        let ordem = op.executores.iter().position(|n| n == nome);
        let mut disp = e.verificar().await;
        if *nome == "wsl" && ordem.is_none() && disp.disponivel {
            disp.detalhe
                .push_str("; usado pela ferramenta codigo.executar_wsl, que pede aprovação");
        }
        itens.push(ItemDiagnostico {
            nome: nome.to_string(),
            ordem,
            disponibilidade: disp,
            capacidades: e.capacidades(),
        });
    }
    let na_escada = |l: Linguagem| {
        let mut v: Vec<&ItemDiagnostico> = itens
            .iter()
            .filter(|i| i.ordem.is_some())
            .filter(|i| i.disponibilidade.disponivel && i.capacidades.linguagens.contains(&l))
            .collect();
        v.sort_by_key(|i| i.ordem);
        v.first().map(|i| i.nome.clone())
    };
    let escolhidos = json!({
        "python": na_escada(Linguagem::Python),
        "javascript": na_escada(Linguagem::Javascript),
        "bash": na_escada(Linguagem::Bash),
    });
    let tem_nativo = itens.iter().any(|i| {
        i.disponibilidade.disponivel && i.capacidades.pacotes_nativos && i.ordem.is_some()
    });
    let recomendacao = if tem_nativo {
        "Tudo certo: há um executor com pacotes nativos (numpy, pandas) na escada.".to_string()
    } else {
        format!(
            "Só o modo leve (WASM) está ativo: Python com a biblioteca padrão e JavaScript. \
             Para pacotes nativos e Bash, {}.",
            executor_wasm::DICA_MAIS_QUE_WASM
        )
    };
    json!({
        "escada": op.executores,
        "executores": itens,
        "escolhido_por_linguagem": escolhidos,
        "runtimes_wasm": {
            "pasta": op.wasm.pasta_runtimes,
            "download_permitido": op.wasm.permitir_download,
            "python": executor_wasm::PYTHON,
            "javascript": executor_wasm::QUICKJS,
        },
        "recomendacao": recomendacao,
    })
}

// ------------------------------------------------------------ artefatos (17.9)

fn artefatos(antes: &Retrato, depois: &Retrato, max: u64) -> Vec<Value> {
    depois
        .iter()
        .filter(|(k, v)| antes.get(*k) != Some(v))
        .map(|(k, (bytes, _))| {
            let mut a = json!({"caminho": k, "bytes": bytes});
            if *bytes > max {
                a["grande_demais"] = json!(true);
            }
            a
        })
        .collect()
}

fn texto_resultado(r: &ResultadoExecucao, artefatos: &[Value]) -> String {
    let mut texto = format!(
        "executor: {}\ncódigo de saída: {}",
        r.executor, r.codigo_saida
    );
    if r.morto {
        texto.push_str(&format!(
            " (morto: {})",
            r.motivo_morte.as_deref().unwrap_or("passou do limite")
        ));
    }
    if !r.saida.is_empty() {
        texto.push_str(&format!("\n--- saída ---\n{}", r.saida));
    }
    if !r.erros.is_empty() {
        texto.push_str(&format!("\n--- erros ---\n{}", r.erros));
    }
    if !artefatos.is_empty() {
        texto.push_str("\n--- arquivos criados ou alterados ---\n");
        for a in artefatos {
            texto.push_str(&format!(
                "{} ({} bytes){}\n",
                a["caminho"].as_str().unwrap_or(""),
                a["bytes"],
                if a.get("grande_demais").is_some() {
                    " [maior que o limite de artefato]"
                } else {
                    ""
                }
            ));
        }
    }
    texto
}

/// Caracteres de stdout e stderr, somados, que vão para o modelo.
const MAX_MOSTRADO: usize = 20_000;
/// O mesmo para `testes.rodar_isolado`.
const MAX_TESTES: usize = 12_000;

/// F80.1: o resultado com o começo e o fim de cada fluxo; `None` se já cabe inteiro. O fluxo
/// que usa menos da metade do espaço cede a sobra ao outro, e o fim dos dois sempre aparece.
fn encurtado(r: &ResultadoExecucao, max: usize) -> Option<ResultadoExecucao> {
    if r.saida.chars().count() + r.erros.chars().count() <= max {
        return None;
    }
    // Diagnóstico repetido ocupa espaço sem dizer nada novo: junta antes de cortar.
    let juntar = |t: &str| crate::diagnosticos::juntar(t).unwrap_or_else(|| t.to_string());
    let (texto_saida, texto_erros) = (juntar(&r.saida), juntar(&r.erros));
    let (saida, erros) = (texto_saida.chars().count(), texto_erros.chars().count());
    let cortar = |t: &str, outro: usize| {
        corte::meio(t, max - outro.min(max / 2)).unwrap_or_else(|| t.to_string())
    };
    Some(ResultadoExecucao {
        saida: cortar(&texto_saida, erros),
        erros: cortar(&texto_erros, saida),
        ..r.clone()
    })
}

/// A resposta ao modelo: o resultado (encurtado, se for grande) e o `extra` da ferramenta.
fn saida_de(r: &ResultadoExecucao, artefatos: &[Value], extra: &str) -> Saida {
    let inteira = texto_resultado(r, artefatos) + extra;
    match encurtado(r, MAX_MOSTRADO) {
        Some(curto) => {
            Saida::texto(texto_resultado(&curto, artefatos) + extra).com_completa(inteira)
        }
        None => Saida::texto(inteira),
    }
}

/// B8 (rodada 2): código que sai com erro (exceção, `exit(1)`, morto por tempo ou memória)
/// volta como passo com erro, não como sucesso com o erro escondido no texto.
fn falhou(r: &ResultadoExecucao) -> bool {
    r.codigo_saida != 0 || r.morto
}

fn erro_ferramenta(e: ErroExecucao) -> ErroFerramenta {
    ErroFerramenta::falhou(e.to_string())
}

// ------------------------------------------------------------ rede pelo proxy (F56.12)

mod rede {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use zylos_egress::proxy_saida::{Config, ProxySaida};
    use zylos_egress::saida::{
        Acao, Caso, Desfecho, GerentePolitica, Log, Politica, Registro, Regra,
    };
    use zylos_sandbox::executor::RedeProxy;
    use zylos_sandbox::segredos::{Cofre, Segredo};

    use crate::{Contexto, ErroFerramenta};

    /// Proxy de uma execução: vive só enquanto o código roda.
    pub struct Saida {
        proxy: ProxySaida,
        ca: PathBuf,
        pub rede: RedeProxy,
    }

    /// Política da execução: cada host de `[http] hosts` com injeção (o proxy abre o HTTPS
    /// com o certificado dele, que é o único em que o sandbox confia), o resto negado.
    pub fn politica(hosts: &[String]) -> (Politica, Vec<Caso>) {
        let regras: Vec<Regra> = hosts
            .iter()
            .map(|h| Regra {
                host: h.trim().to_ascii_lowercase(),
                acao: Acao::Injetar,
            })
            .collect();
        let mut casos: Vec<Caso> = regras
            .iter()
            .map(|r| Caso {
                host: r
                    .host
                    .strip_prefix("*.")
                    .map_or(r.host.clone(), |d| format!("a.{d}")),
                esperado: Acao::Injetar,
            })
            .collect();
        casos.push(Caso {
            host: "fora-da-lista.invalid".into(),
            esperado: Acao::Negar,
        });
        (
            Politica {
                regras,
                padrao: Acao::Negar,
            },
            casos,
        )
    }

    impl Saida {
        pub async fn preparar(ctx: &Contexto, pasta: &Path) -> Result<Self, ErroFerramenta> {
            if ctx.http.hosts.is_empty() {
                return Err(ErroFerramenta::Negada(
                    "rede no código só para os hosts de `[http] hosts` do bot.toml, e a lista \
                     está vazia"
                        .into(),
                ));
            }
            let mut cofre = Cofre::novo();
            for nome in &ctx.http.segredos {
                let nome = nome.trim();
                if nome == "*" {
                    continue; // curinga não diz quais chaves pôr no ambiente
                }
                if let Some(v) = ctx.segredos.valor(nome) {
                    cofre.guardar(
                        Segredo {
                            nome: nome.to_string(),
                            hosts: ctx.http.hosts.clone(),
                        },
                        v,
                    );
                }
            }
            let marcadores = cofre.ambiente_do_sandbox();
            let (p, casos) = politica(&ctx.http.hosts);
            let gerente = GerentePolitica::nova(p, &casos).map_err(|e| {
                ErroFerramenta::falhou(format!("política de saída: {}", e.join("; ")))
            })?;
            let proxy = ProxySaida::iniciar(Config {
                politica: gerente,
                injetor: Arc::new(cofre),
                log: Log::novo(500),
                raizes_destino_pem: vec![],
                max_corpo: 32 * 1024 * 1024,
                max_resposta: 512 * 1024 * 1024,
            })
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("proxy de saída: {e}")))?;
            let ca = pasta
                .join(".zylos")
                .join(format!("proxy-ca-{}.pem", proxy.endereco().port()));
            let gravou = std::fs::create_dir_all(pasta.join(".zylos"))
                .and_then(|_| std::fs::write(&ca, proxy.pacote_ca_pem()));
            if let Err(e) = gravou {
                proxy.parar();
                return Err(ErroFerramenta::falhou(format!("certificado do proxy: {e}")));
            }
            let mut ambiente = proxy.ambiente(&ca);
            ambiente.extend(marcadores);
            let rede = RedeProxy {
                porta: proxy.endereco().port(),
                direta: false,
                ambiente,
            };
            Ok(Saida { proxy, ca, rede })
        }

        /// Para o proxy, apaga o certificado e devolve o log da execução.
        pub async fn encerrar(self) -> Vec<Registro> {
            let r = self.proxy.registros(500).await;
            self.proxy.parar();
            let _ = std::fs::remove_file(&self.ca);
            r
        }
    }

    /// Uma linha para o modelo: quantos pedidos, com chave, negados, avisos.
    pub fn resumo(regs: &[Registro]) -> String {
        if regs.is_empty() {
            return "\nrede: nenhum pedido.".into();
        }
        let conta = |d: Desfecho| regs.iter().filter(|r| r.desfecho == d).count();
        let mut s = format!(
            "\nrede: {} pedido(s); {} com chave, {} negado(s), {} com erro.",
            regs.len(),
            conta(Desfecho::Injetado),
            conta(Desfecho::Negado),
            conta(Desfecho::Erro)
        );
        let mut negados: Vec<&str> = regs
            .iter()
            .filter(|r| r.desfecho == Desfecho::Negado)
            .map(|r| r.host.as_str())
            .collect();
        negados.dedup();
        if !negados.is_empty() {
            s.push_str(&format!(" Fora de `[http] hosts`: {}.", negados.join(", ")));
        }
        s
    }
}

// ------------------------------------------------------------ codigo.executar / _wsl

pub struct Executar {
    perfil: Perfil,
    op: OpcoesCodigo,
    escada: Escada,
    vagas: Arc<Semaphore>,
}

fn esquema_codigo() -> Value {
    json!({
        "type": "object",
        "properties": {
            "linguagem": {"type": "string", "enum": ["python", "node", "javascript", "bash"]},
            "codigo": {"type": "string", "minLength": 1, "maxLength": 200000},
            "tempo_limite_s": {"type": "integer", "minimum": 1, "maximum": 300},
            "sessao": {"type": "string", "pattern": "^[A-Za-z0-9_-]{1,64}$"},
            "rede": {"type": "boolean"},
            "servico": {"type": "string", "maxLength": 20, "description": "Id de um serviço aberto com servico.iniciar: o código conecta em 127.0.0.1, só na porta dele."},
            "intencao": {"type": "string", "maxLength": 500, "description": "Opcional: o que você procura na saída. Saída grande traz junto os trechos que mais casam."}
        },
        "required": ["linguagem", "codigo"],
        "additionalProperties": false
    })
}

/// O que destruiria a pasta pessoal, o sistema ou credenciais não roda nem com aprovação.
pub fn recusar_catastrofico(
    linguagem: &str,
    codigo: &str,
    raiz: &Path,
) -> Result<(), ErroFerramenta> {
    let risco = zylos_risco_comando::avaliar_codigo(
        linguagem,
        codigo,
        &zylos_risco_comando::ContextoRisco::do_ambiente(Some(raiz.to_path_buf()))
            .com_pasta_extra("/work"),
    );
    if risco.nivel.negado_sempre() {
        return Err(ErroFerramenta::Negada(format!(
            "comando destruiria o que não tem volta (pasta pessoal, sistema ou credenciais) e \
             não roda nem com aprovação:\n{}",
            risco.explicacao().trim_end()
        )));
    }
    Ok(())
}

impl Executar {
    pub fn novo(op: OpcoesCodigo) -> Self {
        let escada = op.escada();
        let perfil = Perfil::novo(
            "codigo.executar",
            "Executa código Python, JavaScript (Node) ou Bash isolado e sem rede. A pasta atual \
             é o espaço de trabalho: leia e grave arquivos ali com caminhos relativos. Usa \
             Docker ou Podman quando existem; senão o Python/Node instalados no computador \
             dentro do sandbox do sistema (executor nativo, com pacotes como numpy); senão \
             WebAssembly (Python só com a biblioteca padrão, JavaScript sem os módulos do \
             Node, sem Bash). Devolve o executor usado, a saída, \
             o código de saída e os arquivos criados. Tudo que o código abrir em segundo \
             plano (nohup, &, Popen) morre quando a chamada termina: para um programa demorado, \
             espere por ele na mesma chamada com tempo_limite_s maior. Com sessao, as variáveis (que dão para \
             salvar) ficam entre chamadas da mesma sessão. No executor docker, o que for gravado \
             em ~ (a pasta pessoal) fica para as próximas respostas desta conversa. Com rede=true, o código alcança só \
             os hosts de `[http] hosts` do bot, por um proxy local: as chaves de `[http] \
             segredos` aparecem no ambiente como marcadores e viram a chave real só a caminho \
             desses hosts (sandbox nativo do Linux, macOS ou Windows). Mande um User-Agent próprio: alguns sites recusam o do urllib do Python.",
            esquema_codigo(),
            Efeito::EscritaLocal,
        )
        .com_tempo_limite(Duration::from_secs(op.tempo_maximo_s + 240))
        .com_evidencia();
        Self::com(perfil, op, escada)
    }

    // peça solta: usada pela bancada do Terminal-Bench (`tests/zylos-terminal-bench`)
    /// `codigo.executar` num executor que quem chama escolhe, sem a escada do computador: o
    /// contêiner de uma tarefa do Terminal-Bench já é o isolamento (F80.9).
    pub fn com_executor(op: OpcoesCodigo, executor: Arc<dyn Executor>) -> Self {
        let mut f = Self::novo(op);
        f.escada = Escada::nova(vec![executor]);
        f
    }

    /// `codigo.executar_wsl`: só a distro WSL, com aprovação humana por padrão.
    pub fn wsl(op: OpcoesCodigo) -> Self {
        let escada = Escada::nova(op.executor("wsl").into_iter().collect());
        let perfil = Perfil::novo(
            "codigo.executar_wsl",
            "Executa Python, Node ou Bash na distro WSL do zylos (Windows), com pacotes nativos \
             (pip/npm instalados na distro), sem rede e sem acesso aos discos do Windows além do \
             espaço de trabalho (/work). Use quando codigo.executar não tiver o que precisa. \
             Pede aprovação: o isolamento é mais fraco que o de um contêiner.",
            esquema_codigo(),
            Efeito::EscritaExterna,
        )
        .com_tempo_limite(Duration::from_secs(op.tempo_maximo_s + 120));
        Self::com(perfil, op, escada)
    }

    fn nativo(&self) -> Result<Arc<dyn Executor>, ErroFerramenta> {
        self.op
            .executor("nativo")
            .filter(|_| self.escada.nomes().contains(&"nativo"))
            .ok_or_else(|| {
                ErroFerramenta::Negada(
                    "rede no código só pelo executor nativo, que esta ferramenta não usa".into(),
                )
            })
    }

    fn com(perfil: Perfil, op: OpcoesCodigo, escada: Escada) -> Self {
        Executar {
            perfil: perfil.que_roda_codigo(),
            vagas: Arc::new(Semaphore::new(op.max_simultaneos.max(1))),
            escada,
            op,
        }
    }
}

#[async_trait]
impl Ferramenta for Executar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = arquivos::raiz(ctx)?;
        let nome_ling = a["linguagem"].as_str().unwrap_or("python");
        let linguagem = Linguagem::de_nome(nome_ling).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos(format!("linguagem desconhecida: {nome_ling}"))
        })?;
        let mut codigo = a["codigo"].as_str().unwrap_or_default().to_string();
        let sessao = a["sessao"].as_str();
        // 34.1: piso que vale em todo caminho (laço do agente, servidor MCP, code mode). O
        // catastrófico nunca roda; o "confirmar" é decidido antes, pela governança do laço.
        recusar_catastrofico(linguagem.nome(), &codigo, &raiz)?;
        recusar_pacote_falso(linguagem.nome(), &codigo, &raiz).await?;
        let tempo = a
            .get("tempo_limite_s")
            .and_then(Value::as_u64)
            .unwrap_or(self.op.tempo_padrao_s)
            .clamp(1, self.op.tempo_maximo_s);
        let executor = self
            .escada
            .escolher(linguagem)
            .await
            .map_err(erro_ferramenta)?;
        let _vaga = self
            .vagas
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ErroFerramenta::falhou("fila de execução fechada"))?;
        if let Some(id) = sessao {
            codigo = com_sessao(linguagem, &codigo, id)?;
        }
        // F56.12: com rede, só o executor nativo sabe prender a rede na porta do proxy.
        let com_rede = a["rede"].as_bool() == Some(true);
        let servico = a["servico"].as_str();
        if com_rede && servico.is_some() {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "use `rede` ou `servico`, não os dois".into(),
            ));
        }
        let porta = servico
            .map(|id| crate::servico::porta_do(ctx, id))
            .transpose()?;
        let executor = if com_rede || porta.is_some() {
            self.nativo()?
        } else {
            executor
        };
        let saida_rede = if com_rede {
            Some(rede::Saida::preparar(ctx, &raiz).await?)
        } else {
            None
        };
        let antes = retrato(&raiz);
        let pedido = PedidoExecucao {
            linguagem,
            codigo,
            pasta_trabalho: raiz.clone(),
            tempo_limite: Duration::from_secs(tempo),
            memoria_bytes: self.op.memoria_bytes,
            rede: saida_rede
                .as_ref()
                .map(|s| s.rede.clone())
                .or(porta.map(crate::servico::rede_do)),
        };
        // F65.2: código do bot conta no orçamento de processos pesados da máquina.
        let vaga = crate::fundo::vaga_pesada(format!("codigo.executar ({})", executor.nome()), ctx)
            .await?;
        // F39.59: o programa que vai rodar, para o livro dizer qual binário deu o resultado.
        let programa = match executor.programa_de(linguagem).await {
            Some(caminho) => identificar(linguagem.nome(), caminho.clone())
                .await
                .inspect_err(|e| tracing::warn!("o interpretador não pôde ser identificado: {e}"))
                .ok()
                .map(|b| (caminho, b)),
            None => None,
        };
        let inicio = std::time::Instant::now();
        let r = match chave_da_conversa(ctx) {
            Some(chave) => executor.executar_na_conversa(&pedido, &chave).await,
            None => executor.executar(&pedido).await,
        };
        let decorrido = inicio.elapsed().as_secs();
        drop(vaga);
        let registros = match saida_rede {
            Some(s) => Some(s.encerrar().await),
            None => None,
        };
        let r = r.map_err(|e| match (&e, &registros) {
            (ErroExecucao::Indisponivel { .. }, Some(_)) => ErroFerramenta::falhou(format!(
                "{e}; rede pelo proxy de saída só existe no sandbox nativo (Linux 6.7+, macOS, Windows)"
            )),
            _ => match &registros {
                // O log da rede explica muitas falhas (um 403 de host fora da lista).
                Some(regs) => ErroFerramenta::falhou(format!("{e}{}", rede::resumo(regs))),
                None => erro_ferramenta(e),
            },
        })?;
        if let Some((caminho, antes)) = &programa {
            let agora = identificar(linguagem.nome(), caminho.clone()).await;
            mesmo_binario(antes, &agora)?;
        }
        let depois = retrato(&raiz);
        let arts = artefatos(&antes, &depois, self.op.max_artefato_bytes);
        let resumo_rede = registros.as_deref().map(rede::resumo).unwrap_or_default();
        let dica = if r.morto && decorrido >= tempo {
            dica_de_tempo(tempo, self.op.tempo_maximo_s)
        } else {
            String::new()
        };
        let mut dados = json!({
            "rede": registros,
            "executor": r.executor,
            "codigo_saida": r.codigo_saida,
            "linguagem": linguagem.nome(),
            "artefatos": arts,
            "mudou_arquivos": conteudo_mudou(&antes, &depois),
            "morto": r.morto,
            "falhou": falhou(&r),
            "sessao": sessao,
        });
        if let Some((_, binario)) = programa {
            dados["evidencia"] = json!({ "binario": binario });
        }
        Ok(saida_de(&r, &arts, &format!("{resumo_rede}{dica}")).com_dados(dados))
    }
}

/// O que muda quando um arquivo é trocado: dispositivo, inode, tamanho, mtime e ctime (em
/// nanossegundos). O ctime entra porque nenhum programa consegue repor o valor antigo, e o
/// mtime sim.
type Carimbo = (u64, u64, u64, i128, i128);

#[cfg(unix)]
fn carimbo(m: &std::fs::Metadata) -> Option<Carimbo> {
    use std::os::unix::fs::MetadataExt;
    let ns = |s: i64, n: i64| i128::from(s) * 1_000_000_000 + i128::from(n);
    Some((
        m.dev(),
        m.ino(),
        m.size(),
        ns(m.mtime(), m.mtime_nsec()),
        ns(m.ctime(), m.ctime_nsec()),
    ))
}

/// Sem ctime confiável não há carimbo: o binário é lido de novo a cada vez.
#[cfg(not(unix))]
fn carimbo(_: &std::fs::Metadata) -> Option<Carimbo> {
    None
}

/// O último binário lido de cada caminho, para não reler o interpretador inteiro por chamada.
static BINARIOS: LazyLock<Mutex<HashMap<PathBuf, (Carimbo, Binario)>>> =
    LazyLock::new(Mutex::default);

/// O binário em `caminho`, com o sha256 do conteúdo.
async fn identificar(programa: &'static str, caminho: PathBuf) -> io::Result<Binario> {
    tokio::task::spawn_blocking(move || {
        let real = std::fs::canonicalize(&caminho)?;
        let antes = carimbo(&std::fs::metadata(&real)?);
        if let Some(c) = antes {
            let guardados = BINARIOS.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((_, b)) = guardados.get(&real).filter(|(g, _)| *g == c) {
                return Ok(b.clone());
            }
        }
        let texto = real
            .to_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "caminho fora do UTF-8"))?;
        let binario = Binario {
            programa: programa.into(),
            ..fatos::identificar(texto, "".as_ref(), Path::new(""))?
        };
        // Só guarda se o arquivo ficou parado enquanto era lido.
        if let Some(c) =
            antes.filter(|_| std::fs::metadata(&real).is_ok_and(|m| carimbo(&m) == antes))
        {
            BINARIOS
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(real, (c, binario.clone()));
        }
        Ok(binario)
    })
    .await
    .map_err(io::Error::other)?
}

/// Confere que o programa não foi trocado enquanto o código rodava: se foi, não se sabe qual
/// dos dois deu o resultado, e ele é descartado.
fn mesmo_binario(antes: &Binario, agora: &io::Result<Binario>) -> Result<(), ErroFerramenta> {
    let motivo = match agora {
        Ok(a) if a.sha256 == antes.sha256 => return Ok(()),
        Ok(_) => "mudou durante a execução".to_string(),
        Err(e) => format!("não pôde ser lido de novo ({e})"),
    };
    Err(ErroFerramenta::falhou(format!(
        "o programa que rodou o código ({}) {motivo}; o resultado foi descartado",
        antes.programa
    )))
}

fn dica_de_tempo(tempo: u64, maximo: u64) -> String {
    if tempo >= maximo {
        format!(
            "\nO tempo acabou, e {maximo} s é o máximo: divida o trabalho em partes que gravam \
             o andamento num arquivo."
        )
    } else {
        format!(
            "\nO tempo acabou. Se precisar de mais, repita com tempo_limite_s maior (máximo \
             {maximo}), sem segundo plano, que morre junto com a chamada; o que não couber, \
             divida em partes que gravam o andamento num arquivo."
        )
    }
}

/// Chave do ambiente por conversa (34.23): JSON da tupla (tenant, dono, bot, conversa), para
/// nenhum texto se confundir com outro. `None` sem conversa.
fn chave_da_conversa(ctx: &Contexto) -> Option<String> {
    let conversa = ctx.conversa.as_deref()?;
    serde_json::to_string(&(
        ctx.tenant.as_deref().unwrap_or(""),
        ctx.dono.as_deref().unwrap_or(""),
        ctx.bot.as_deref().unwrap_or(""),
        conversa,
    ))
    .ok()
}

/// F56.16 (ideia do agent-infra/sandbox): embrulha o código para guardar as variáveis entre
/// chamadas da mesma sessão em `sessoes-codigo/`, dentro da pasta pessoal da conversa
/// (`ZYLOS_CASA`) ou, sem ela, do `.zylos/` do espaço de trabalho (fica fora dos artefatos). Vale em
/// qualquer executor, porque o espaço de trabalho persiste: Python guarda com pickle (módulos
/// são reimportados; funções e o que não dá para salvar ficam de fora), JavaScript com JSON
/// (só no Node; sem `require`, roda sem sessão e avisa).
fn com_sessao(linguagem: Linguagem, codigo: &str, sessao: &str) -> Result<String, ErroFerramenta> {
    let valido = (1..=64).contains(&sessao.len())
        && sessao
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !valido {
        return Err(ErroFerramenta::ArgumentosInvalidos(
            "sessao inválida: use letras, números, _ ou - (até 64)".into(),
        ));
    }
    // Uma string JSON também é literal válido em Python e em JavaScript.
    let literal = serde_json::to_string(codigo)
        .map_err(|e| ErroFerramenta::falhou(format!("código ilegível: {e}")))?;
    match linguagem {
        Linguagem::Python => Ok(format!(
            r#"import os as _zo, pickle as _zp, importlib as _zi, types as _zt
_zc = _zo.environ.get("ZYLOS_CASA", ".zylos") + "/sessoes-codigo/{sessao}.pkl"
if _zo.path.exists(_zc):
    try:
        with open(_zc, "rb") as _zf:
            _zd = _zp.load(_zf)
        for _zk, _zn in _zd.pop("__zylos_modulos__", {{}}).items():
            globals()[_zk] = _zi.import_module(_zn)
        globals().update(_zd)
    except Exception as _ze:
        import sys as _zs
        print(f"aviso: a sessão não pôde ser recarregada ({{_ze}}); começando do zero", file=_zs.stderr)
try:
    exec(compile({literal}, "<celula>", "exec"), globals())
finally:
    _zd, _zm = {{}}, {{}}
    for _zk, _zv in list(globals().items()):
        if _zk.startswith("_"):
            continue
        if isinstance(_zv, _zt.ModuleType):
            _zm[_zk] = _zv.__name__
            continue
        # O que foi definido na própria célula (funções, classes e seus objetos) não volta.
        if "__main__" in (getattr(_zv, "__module__", None), type(_zv).__module__):
            continue
        try:
            _zp.dumps(_zv)
            _zd[_zk] = _zv
        except Exception:
            pass
    _zd["__zylos_modulos__"] = _zm
    _zo.makedirs(_zo.environ.get("ZYLOS_CASA", ".zylos") + "/sessoes-codigo", exist_ok=True)
    with open(_zc, "wb") as _zf:
        _zp.dump(_zd, _zf)
"#
        )),
        Linguagem::Javascript => Ok(format!(
            r#"if (typeof require !== "function") {{
  console.error("aviso: sessão só funciona no Node; rodando sem sessão");
  (0, eval)({literal});
}} else {{
  const _zfs = require("fs");
  const _zc = (process.env.ZYLOS_CASA || ".zylos") + "/sessoes-codigo/{sessao}.json";
  if (_zfs.existsSync(_zc)) Object.assign(globalThis, JSON.parse(_zfs.readFileSync(_zc, "utf8")));
  const _zantes = new Set(Object.keys(globalThis));
  const _zsalvas = new Set(_zfs.existsSync(_zc) ? Object.keys(JSON.parse(_zfs.readFileSync(_zc, "utf8"))) : []);
  try {{
    require("vm").runInThisContext({literal});
  }} finally {{
    const _zd = {{}};
    for (const k of Object.keys(globalThis)) {{
      if (_zantes.has(k) && !_zsalvas.has(k)) continue;
      try {{ JSON.stringify(globalThis[k]); _zd[k] = globalThis[k]; }} catch (e) {{}}
    }}
    _zfs.mkdirSync((process.env.ZYLOS_CASA || ".zylos") + "/sessoes-codigo", {{ recursive: true }});
    _zfs.writeFileSync(_zc, JSON.stringify(_zd));
  }}
}}
"#
        )),
        Linguagem::Bash => Err(ErroFerramenta::ArgumentosInvalidos(
            "sessao só vale para python e javascript".into(),
        )),
    }
}

// ------------------------------------------------------------ codigo.executar_wasm (17.5)

pub struct ExecutarWasm {
    perfil: Perfil,
    op: OpcoesCodigo,
}

impl ExecutarWasm {
    pub fn novo(op: OpcoesCodigo) -> Self {
        ExecutarWasm {
            perfil: Perfil::novo(
                "codigo.executar_wasm",
                "Roda um módulo WebAssembly (.wasm) do espaço de trabalho, isolado e sem rede. \
                 Sem `funcao`, roda como programa WASI (argv opcional; o espaço é /work). Com \
                 `funcao`, chama a função exportada com argumentos numéricos e devolve o retorno.",
                json!({
                    "type": "object",
                    "properties": {
                        "modulo": {"type": "string", "minLength": 1, "description": "caminho do .wasm relativo ao espaço"},
                        "funcao": {"type": "string", "minLength": 1},
                        "argumentos": {"type": "array", "items": {"type": "number"}, "maxItems": 32},
                        "argv": {"type": "array", "items": {"type": "string"}, "maxItems": 64},
                        "tempo_limite_s": {"type": "integer", "minimum": 1, "maximum": 300}
                    },
                    "required": ["modulo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .que_roda_codigo()
            .com_tempo_limite(Duration::from_secs(op.tempo_maximo_s + 60)),
            op,
        }
    }
}

#[async_trait]
impl Ferramenta for ExecutarWasm {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = arquivos::raiz(ctx)?;
        let rel = a["modulo"].as_str().unwrap_or_default();
        let caminho = arquivos::resolver(&raiz, rel)?;
        let bytes = tokio::fs::read(&caminho)
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("não li {rel}: {e}")))?;
        let tempo = a
            .get("tempo_limite_s")
            .and_then(Value::as_u64)
            .unwrap_or(self.op.tempo_padrao_s)
            .clamp(1, self.op.tempo_maximo_s);
        let entrada = match a.get("funcao").and_then(Value::as_str) {
            Some(f) => Entrada::Funcao {
                nome: f.to_string(),
                argumentos: a
                    .get("argumentos")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
            },
            None => {
                let mut argv = vec![rel.to_string()];
                if let Some(v) = a.get("argv").and_then(Value::as_array) {
                    argv.extend(v.iter().filter_map(Value::as_str).map(String::from));
                }
                Entrada::Programa { argv }
            }
        };
        let antes = retrato(&raiz);
        let s = executor_wasm::executar_bytes(
            bytes,
            entrada,
            raiz.clone(),
            Duration::from_secs(tempo),
            self.op.memoria_bytes,
        )
        .await
        .map_err(erro_ferramenta)?;
        let depois = retrato(&raiz);
        let arts = artefatos(&antes, &depois, self.op.max_artefato_bytes);
        let r = ResultadoExecucao {
            executor: "wasm".into(),
            codigo_saida: s.codigo_saida,
            saida: s.saida,
            erros: s.erros,
            morto: s.morto,
            motivo_morte: s.motivo_morte,
        };
        let retorno = if s.retorno.is_empty() {
            String::new()
        } else {
            format!("\n--- retorno ---\n{}", Value::from(s.retorno.clone()))
        };
        Ok(saida_de(&r, &arts, &retorno).com_dados(json!({
            "executor": "wasm",
            "codigo_saida": r.codigo_saida,
            "retorno": s.retorno,
            "artefatos": arts,
            "mudou_arquivos": conteudo_mudou(&antes, &depois),
            "morto": r.morto,
            "falhou": falhou(&r),
            "duracao_ms": s.duracao.as_millis() as u64,
        })))
    }
}

/// As ferramentas de código para registrar: `codigo.executar`, `codigo.executar_wasm` e, no
/// Windows, `codigo.executar_wsl` (quando `wsl` não está já na escada principal).
pub fn ferramentas(op: OpcoesCodigo) -> Vec<Arc<dyn Ferramenta>> {
    let mut v: Vec<Arc<dyn Ferramenta>> = vec![
        Arc::new(Executar::novo(op.clone())),
        Arc::new(ExecutarWasm::novo(op.clone())),
        Arc::new(TestesIsolados::novo(op.clone())),
        Arc::new(crate::codigo_comparado::Comparar::novo(op.clone())),
        Arc::new(crate::servico::Iniciar::novo(op.clone())),
    ];
    if cfg!(windows) && !op.executores.iter().any(|n| n == "wsl") {
        v.push(Arc::new(Executar::wsl(op)));
    }
    v
}

// ------------------------------------------------------------ testes.rodar_isolado (25.1l)

/// `testes.rodar_isolado`: os testes do projeto no sandbox do F17 (contêiner sem rede, o
/// espaço de trabalho em `/work`). Diferente de `testes.rodar`, o código do repositório não
/// roda nesta máquina, então não pede aprovação: serve ao laço "testa, corrige, testa".
pub struct TestesIsolados {
    perfil: Perfil,
    op: OpcoesCodigo,
    escada: Escada,
}

impl TestesIsolados {
    pub fn novo(op: OpcoesCodigo) -> Self {
        // Só executores que rodam Bash (o WASM não roda).
        let escada = op.escada();
        let perfil = Perfil::novo(
            "testes.rodar_isolado",
            "Roda os testes do projeto isolado (contêiner sem rede, o espaço de trabalho em \
             /work): pytest ou unittest, cargo, npm, go ou make, descoberto pelos arquivos. \
             Devolve se passaram e o começo e o fim da saída. Use depois de cada correção.",
            json!({
                "type": "object",
                "properties": {
                    "caminho": {"type": "string", "description": "Pasta do projeto. Padrão: raiz."},
                    "corredor": {"type": "string", "enum": ["auto", "cargo", "npm", "pytest", "go", "make"]},
                    "filtro": {"type": "string", "description": "Nome (ou parte) dos testes a rodar."},
                    "tempo_limite_s": {"type": "integer", "minimum": 10, "maximum": 1800}
                },
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        )
        .que_roda_codigo()
        .com_tempo_limite(Duration::from_secs(1800 + 240));
        TestesIsolados { perfil, op, escada }
    }
}

#[async_trait]
impl Ferramenta for TestesIsolados {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = arquivos::raiz(ctx)?;
        let rel = a["caminho"].as_str().unwrap_or("").trim_matches('/');
        let pasta = arquivos::resolver(&raiz, rel)?;
        let Some(cr) = crate::programador::corredor(&pasta, a["corredor"].as_str()) else {
            return Err(ErroFerramenta::falhou(crate::programador::SEM_CORREDOR));
        };
        let filtro = a["filtro"].as_str();
        if let Some(f) = filtro.filter(|f| !crate::programador::filtro_ok(f)) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "filtro {f:?} inválido"
            )));
        }
        let dentro = pasta
            .strip_prefix(&raiz)
            .unwrap_or(Path::new(""))
            .to_string_lossy()
            .replace('\\', "/");
        if dentro.contains('\'') {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "caminho com aspas simples".into(),
            ));
        }
        let script = format!(
            "cd '/work/{dentro}' && {} 2>&1",
            crate::programador::comando_shell(&cr, filtro)
        );
        let tempo = a["tempo_limite_s"].as_u64().unwrap_or(600).clamp(10, 1800);
        let executor = self
            .escada
            .escolher(Linguagem::Bash)
            .await
            .map_err(erro_ferramenta)?;
        let _vaga = crate::fundo::vaga_pesada(format!("testes ({})", executor.nome()), ctx).await?;
        let inicio = std::time::Instant::now();
        let r = executor
            .executar(&PedidoExecucao {
                linguagem: Linguagem::Bash,
                codigo: script,
                pasta_trabalho: raiz.clone(),
                tempo_limite: Duration::from_secs(tempo),
                memoria_bytes: self.op.memoria_bytes.max(1024 * 1024 * 1024),
                rede: None,
            })
            .await
            .map_err(erro_ferramenta)?;
        let passou = r.codigo_saida == 0 && !r.morto;
        let cabecalho = format!(
            "{} no {} ({}) em {:.1} s, código {}.{}{}",
            if passou { "Passou" } else { "Falhou" },
            r.executor,
            cr.nome,
            inicio.elapsed().as_secs_f64(),
            r.codigo_saida,
            r.motivo_morte
                .as_deref()
                .map(|m| format!(" Cortado: {m}."))
                .unwrap_or_default(),
            if r.morto && inicio.elapsed().as_secs() >= tempo {
                dica_de_tempo(tempo, 1800)
            } else {
                String::new()
            }
        );
        // Cada fluxo guarda o seu fim: avisos longos em stderr não escondem o teste que falhou.
        let com_cabecalho = |r: &ResultadoExecucao| {
            let quebra = if r.saida.is_empty() || r.saida.ends_with('\n') {
                ""
            } else {
                "\n"
            };
            let tudo = format!("{}{quebra}{}", r.saida, r.erros);
            format!("{cabecalho}\n{}", tudo.trim())
        };
        let saida = match encurtado(&r, MAX_TESTES) {
            Some(curto) => Saida::texto(com_cabecalho(&curto)).com_completa(com_cabecalho(&r)),
            None => Saida::texto(com_cabecalho(&r)),
        };
        Ok(saida.com_dados(json!({
            "passou": passou,
            "codigo": r.codigo_saida,
            "corredor": cr.nome,
            "executor": r.executor,
            "segundos": inicio.elapsed().as_secs_f64(),
        })))
    }
}

/// Docker responde? (compatibilidade com quem só quer saber do Docker.)
pub async fn docker_disponivel() -> bool {
    ExecutorDocker::default().disponivel().await
}

/// Disponibilidade de um executor pelo nome.
pub async fn verificar(op: &OpcoesCodigo, nome: &str) -> Option<Disponibilidade> {
    Some(op.executor(nome)?.verificar().await)
}

// ------------------------------------------------------------ code mode (F30)

/// [`crate::programa::Programas`] no executor WASM: JavaScript (QuickJS) e Python (CPython),
/// sem rede, com a ponte para as ferramentas.
#[derive(Debug, Clone)]
pub struct ProgramasWasm {
    pub wasm: OpcoesWasm,
    pub limites: zylos_sandbox::programa::LimitesPrograma,
    /// Pastas de skills para `programa.salvar` e `{ skill }`.
    pub skills: Vec<PathBuf>,
}

impl ProgramasWasm {
    pub fn novo(wasm: OpcoesWasm) -> Self {
        ProgramasWasm {
            wasm,
            limites: Default::default(),
            skills: Vec::new(),
        }
    }
}

struct PonteAtendente(Arc<dyn crate::programa::Atendente>);

#[async_trait]
impl zylos_sandbox::programa::Ponte for PonteAtendente {
    async fn chamar(&self, nome: &str, argumentos: Value) -> Result<Value, String> {
        self.0.chamar(nome, argumentos).await
    }
}

#[async_trait]
impl crate::programa::Programas for ProgramasWasm {
    fn linguagens(&self) -> Vec<&'static str> {
        vec!["javascript", "python"]
    }

    fn skills(&self) -> Vec<PathBuf> {
        self.skills.clone()
    }

    async fn executar(
        &self,
        linguagem: &str,
        codigo: &str,
        pasta_trabalho: PathBuf,
        atendente: Arc<dyn crate::programa::Atendente>,
    ) -> Result<crate::programa::RelatorioPrograma, String> {
        let l = match Linguagem::de_nome(linguagem) {
            Some(l @ (Linguagem::Javascript | Linguagem::Python)) => l,
            _ => {
                return Err(format!(
                    "linguagem {linguagem} não serve: use javascript ou python"
                ))
            }
        };
        std::fs::create_dir_all(&pasta_trabalho).map_err(|e| e.to_string())?;
        let r = zylos_sandbox::programa::executar_programa(
            &self.wasm,
            zylos_sandbox::programa::PedidoPrograma {
                linguagem: l,
                codigo: codigo.to_string(),
                pasta_trabalho,
                limites: self.limites.clone(),
            },
            Arc::new(PonteAtendente(atendente)),
        )
        .await
        .map_err(|e| e.to_string())?;
        Ok(crate::programa::RelatorioPrograma {
            valor: r.valor,
            saida: r.saida,
            saida_cortada: r.saida_cortada,
            erro: r.erro.map(|e| {
                let mut t = format!("{}: {}", e.nome, e.mensagem);
                if !e.pilha.trim().is_empty() && !e.pilha.contains(&e.mensagem) {
                    t.push('\n');
                    t.push_str(e.pilha.trim_end());
                } else if !e.pilha.trim().is_empty() {
                    t = e.pilha.trim_end().to_string();
                }
                t
            }),
            erros: r.erros,
            morto: if r.morto {
                Some(r.motivo_morte.unwrap_or_else(|| "morto".into()))
            } else {
                None
            },
            chamadas: r
                .chamadas
                .into_iter()
                .map(|c| crate::programa::ChamadaVista {
                    nome: c.nome,
                    ok: c.ok,
                    ms: c.ms,
                })
                .collect(),
            duracao_ms: r.duracao_ms,
            ferramentas_ms: r.ferramentas_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dica_de_tempo_abaixo_do_maximo() {
        assert_eq!(
 dica_de_tempo(30, 1800),
"\nO tempo acabou. Se precisar de mais, repita com tempo_limite_s maior (máximo 1800), sem segundo plano, que morre junto com a chamada; o que não couber, divida em partes que gravam o andamento num arquivo."
);
    }

    #[test]
    fn dica_de_tempo_no_maximo() {
        assert_eq!(
dica_de_tempo(1800, 1800),
"\nO tempo acabou, e 1800 s é o máximo: divida o trabalho em partes que gravam o andamento num arquivo."
 );
    }

    fn op_wasm(d: &Path) -> OpcoesCodigo {
        let pasta = std::env::var_os("ZYLOS_RUNTIMES_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/zylos-runtimes")
            });
        OpcoesCodigo {
            executores: vec!["wasm".into()],
            wasm: OpcoesWasm::em(pasta),
            casa: d.join("casa"),
            tempo_maximo_s: 30,
            ..Default::default()
        }
    }

    /// Com os runtimes já baixados e compilados: o preparo conta no tempo limite (N1) e
    /// leva minutos na primeira vez.
    async fn op_wasm_pronto(d: &Path) -> OpcoesCodigo {
        let op = op_wasm(d);
        ExecutorWasm::novo(op.wasm.clone())
            .preparar()
            .await
            .expect("runtimes wasm");
        op
    }

    /// F56.12: com rede, o código só vê o marcador; a chave real chega ao host liberado e o
    /// resto é negado e fica no log.
    #[tokio::test]
    async fn rede_pelo_proxy_so_o_marcador_no_sandbox() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let d = tempfile::tempdir().unwrap();
        let op = OpcoesCodigo {
            executores: vec!["nativo".into()],
            casa: d.path().join("casa"),
            tempo_maximo_s: 60,
            ..Default::default()
        };
        let disp = op.executor("nativo").unwrap().verificar().await;
        if !disp.disponivel {
            eprintln!("pulando: {disp:?}");
            return;
        }
        #[cfg(target_os = "linux")]
        if zylos_sandbox::executor_nativo::abi_landlock() < 4 {
            eprintln!("pulando: Landlock ABI < 4");
            return;
        }
        // Destino que devolve o cabeçalho Authorization que recebeu.
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        let visto = Arc::new(std::sync::Mutex::new(String::new()));
        let v = visto.clone();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                let mut b = vec![0u8; 8192];
                let n = s.read(&mut b).await.unwrap_or(0);
                let pedido = String::from_utf8_lossy(&b[..n]).to_string();
                let auth = pedido
                    .lines()
                    .find(|x| x.to_ascii_lowercase().starts_with("authorization:"))
                    .unwrap_or("")
                    .to_string();
                *v.lock().unwrap() = auth.clone();
                let corpo = format!("eco {auth}");
                let _ = s
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                            corpo.len()
                        )
                        .as_bytes(),
                    )
                    .await;
            }
        });
        std::fs::create_dir_all(d.path().join("e")).unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().join("e")),
            segredos: crate::http::Segredos::de_pares(&[("TOKEN_API", "valor-real-123456")]),
            http: crate::http::PoliticaHttp {
                hosts: vec!["127.0.0.1".into()],
                segredos: vec!["TOKEN_API".into()],
            },
            ..Default::default()
        };
        let codigo = format!(
            "import os, urllib.request\n\
             m = os.environ['TOKEN_API']\n\
             print('marcador', m.startswith('zylos-seg-'), 'valor-real' in m)\n\
             r = urllib.request.Request('http://127.0.0.1:{porta}/', headers={{'Authorization': 'Bearer ' + m}})\n\
             print(urllib.request.urlopen(r, timeout=10).read().decode())\n\
             try:\n    urllib.request.urlopen('http://outro.invalid/', timeout=10)\nexcept Exception as e:\n    print('negado', getattr(e, 'code', e))\n"
        );
        let f = Executar::novo(op);
        let s = f
            .executar(
                json!({"linguagem": "python", "codigo": codigo, "rede": true}),
                &ctx,
            )
            .await
            .unwrap();
        let t = texto(&s);
        assert!(t.contains("marcador True False"), "{t}");
        assert!(
            !t.contains("valor-real-123456"),
            "a chave voltou ao sandbox: {t}"
        );
        assert!(t.contains("negado 403"), "{t}");
        assert!(visto.lock().unwrap().contains("Bearer valor-real-123456"));
        let regs = s.dados.as_ref().unwrap()["rede"]
            .as_array()
            .unwrap()
            .clone();
        assert!(regs.iter().any(|r| r["desfecho"] == "injetado"));
        assert!(regs
            .iter()
            .any(|r| r["desfecho"] == "negado" && r["host"] == "outro.invalid"));
        assert!(
            t.contains("rede: 2 pedido(s); 1 com chave, 1 negado(s)"),
            "{t}"
        );
    }

    fn texto(s: &Saida) -> String {
        match &s.partes[0] {
            crate::Parte::Texto { texto } => texto.clone(),
            _ => String::new(),
        }
    }

    // ------------------------------------------------------------ F80.1: saída longa

    /// Executor que devolve sempre o mesmo resultado.
    struct Fixo {
        saida: String,
        erros: String,
    }

    #[async_trait]
    impl Executor for Fixo {
        fn nome(&self) -> &'static str {
            "fixo"
        }
        fn capacidades(&self) -> zylos_sandbox::executor::Capacidades {
            zylos_sandbox::executor::Capacidades {
                linguagens: vec![Linguagem::Python, Linguagem::Bash],
                pacotes_nativos: true,
                rede_possivel: false,
                isolamento: zylos_sandbox::executor::Isolamento::Forte,
                observacao: String::new(),
            }
        }
        async fn verificar(&self) -> Disponibilidade {
            Disponibilidade::sim("sempre")
        }
        async fn executar(&self, _: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
            Ok(ResultadoExecucao {
                executor: "fixo".into(),
                codigo_saida: 1,
                saida: self.saida.clone(),
                erros: self.erros.clone(),
                morto: false,
                motivo_morte: None,
            })
        }
    }

    /// Executor que diz qual programa roda e, se pedirem, o troca no meio da execução.
    #[cfg(unix)]
    struct ComPrograma {
        programa: PathBuf,
        troca: bool,
    }

    #[cfg(unix)]
    #[async_trait]
    impl Executor for ComPrograma {
        fn nome(&self) -> &'static str {
            "fixo"
        }
        fn capacidades(&self) -> zylos_sandbox::executor::Capacidades {
            fixo().capacidades()
        }
        async fn verificar(&self) -> Disponibilidade {
            Disponibilidade::sim("sempre")
        }
        async fn programa_de(&self, _: Linguagem) -> Option<PathBuf> {
            Some(self.programa.clone())
        }
        async fn executar(&self, p: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
            if self.troca {
                // Mesmo tamanho e mesma data de modificação: só o ctime denuncia.
                let data = std::fs::metadata(&self.programa)
                    .unwrap()
                    .modified()
                    .unwrap();
                std::fs::write(&self.programa, "programa B").unwrap();
                std::fs::File::options()
                    .write(true)
                    .open(&self.programa)
                    .unwrap()
                    .set_modified(data)
                    .unwrap();
            }
            fixo().executar(p).await
        }
    }

    #[cfg(unix)]
    fn fixo() -> Fixo {
        Fixo {
            saida: "oi".into(),
            erros: String::new(),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn o_programa_que_rodou_vai_para_o_livro_e_trocado_descarta_o_resultado() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let fora = tempfile::tempdir().unwrap();
        let programa = fora.path().join("python3");
        std::fs::write(&programa, "programa A").unwrap();
        std::fs::set_permissions(&programa, std::fs::Permissions::from_mode(0o755)).unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().to_path_buf()),
            ..Default::default()
        };
        let rodar = |troca| {
            let mut f = Executar::novo(op_wasm(d.path()));
            f.escada = Escada::nova(vec![Arc::new(ComPrograma {
                programa: programa.clone(),
                troca,
            })]);
            let ctx = &ctx;
            async move {
                f.executar(json!({"linguagem": "python", "codigo": "x"}), ctx)
                    .await
            }
        };
        let s = rodar(false).await.unwrap();
        let b = &s.dados.as_ref().unwrap()["evidencia"]["binario"];
        assert_eq!(b["programa"], "python");
        assert_eq!(b["bytes"], 10);
        assert_eq!(b["sha256"].as_str().unwrap().len(), 64);

        let e = rodar(true).await.unwrap_err().to_string();
        assert!(e.contains("mudou durante a execução"), "{e}");

        // Sem programa deste computador (contêiner, WASM), a chave não aparece.
        let s = rodar_fixo("codigo.executar", "oi", "").await;
        assert!(s.dados.unwrap().get("evidencia").is_none());
    }

    /// Registro de 65 mil caracteres com `ultima` na última linha.
    fn registro(ultima: &str) -> String {
        let mut t: String = (1..=4_100).map(|i| format!("passo {i:05}: ok\n")).collect();
        t.push_str(ultima);
        assert!(t.len() > 65_000);
        t
    }

    async fn rodar_fixo(ferramenta: &str, saida: &str, erros: &str) -> Saida {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("pyproject.toml"), "[project]\nname = \"x\"\n").unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().to_path_buf()),
            ..Default::default()
        };
        let escada = Escada::nova(vec![Arc::new(Fixo {
            saida: saida.into(),
            erros: erros.into(),
        })]);
        if ferramenta == "testes.rodar_isolado" {
            let mut f = TestesIsolados::novo(op_wasm(d.path()));
            f.escada = escada;
            f.executar(json!({}), &ctx).await.unwrap()
        } else {
            let mut f = Executar::novo(op_wasm(d.path()));
            f.escada = escada;
            f.executar(json!({"linguagem": "python", "codigo": "x"}), &ctx)
                .await
                .unwrap()
        }
    }

    #[tokio::test]
    async fn a_falha_na_ultima_linha_de_uma_saida_longa_aparece() {
        let r = registro("FALHA: esperado 5, veio 4");
        for (f, max) in [
            ("codigo.executar", 20_500),
            ("testes.rodar_isolado", 12_500),
        ] {
            let s = rodar_fixo(f, &r, "").await;
            let t = texto(&s);
            assert!(t.ends_with("FALHA: esperado 5, veio 4"), "{f}: {t}");
            assert!(t.contains("passo 00001: ok"), "{f}");
            assert!(
                t.contains(" linhas (") && t.contains("omitidas do meio"),
                "{f}"
            );
            assert!(t.chars().count() < max, "{f}");
            assert!(s.completa.unwrap().contains(&r), "{f}");
        }
    }

    #[tokio::test]
    async fn o_fim_da_saida_e_o_dos_erros_aparecem_juntos() {
        for (f, max) in [
            ("codigo.executar", 20_500),
            ("testes.rodar_isolado", 12_500),
        ] {
            let s = rodar_fixo(f, &registro("FIM-A"), &registro("FIM-B")).await;
            let t = texto(&s);
            assert!(t.contains("FIM-A\n") && t.contains("FIM-B"), "{f}");
            assert!(t.chars().count() < max, "{f}");
        }
        // Um fluxo curto fica inteiro e cede a sobra ao outro.
        let s = rodar_fixo("codigo.executar", "curta", &registro("FIM-B")).await;
        let t = texto(&s);
        assert!(t.contains("curta") && t.contains("FIM-B"));
        assert!(t.chars().count() > 19_000);
    }

    #[tokio::test]
    async fn saida_curta_vai_inteira() {
        let s = rodar_fixo("codigo.executar", "oi", "ai").await;
        assert_eq!(s.completa, None);
        assert_eq!(
            texto(&s),
            "executor: fixo\ncódigo de saída: 1\n--- saída ---\noi\n--- erros ---\nai"
        );
    }

    #[test]
    fn escada_do_ambiente() {
        let amb = |n: &str| match n {
            "ZYLOS_CODIGO_EXECUTORES" => Some("wasm, docker,foo".to_string()),
            "ZYLOS_RUNTIMES_DOWNLOAD" => Some("0".to_string()),
            "ZYLOS_RUNTIMES_ATRASO_S" => Some("5".to_string()),
            "HOME" => Some("/casa/v".to_string()),
            _ => None,
        };
        let o = OpcoesCodigo::do_ambiente(&amb);
        assert_eq!(o.executores, vec!["wasm", "docker"]);
        assert!(!o.wasm.permitir_download);
        assert_eq!(
            o.wasm.pasta_runtimes,
            PathBuf::from("/casa/v/.zylos/runtimes")
        );
        let padrao = OpcoesCodigo::do_ambiente(&|_| None);
        assert_eq!(padrao.executores, EXECUTORES_PADRAO);
        assert!(padrao.wasm.permitir_download);
        assert_eq!(o.atraso_preparo, Duration::from_secs(5));
        assert_eq!(padrao.atraso_preparo, Duration::from_secs(60));
    }

    #[test]
    fn ferramentas_registradas_e_efeitos() {
        let fs = ferramentas(OpcoesCodigo::default());
        let nomes: Vec<_> = fs.iter().map(|f| f.perfil().nome.clone()).collect();
        assert!(nomes.contains(&"codigo.executar".to_string()));
        assert!(nomes.contains(&"codigo.executar_wasm".to_string()));
        assert_eq!(
            nomes.contains(&"codigo.executar_wsl".to_string()),
            cfg!(windows)
        );
        let wsl = Executar::wsl(OpcoesCodigo::default());
        assert!(wsl.perfil().efeito.pede_aprovacao_por_padrao());
        assert!(!Executar::novo(OpcoesCodigo::default())
            .perfil()
            .efeito
            .pede_aprovacao_por_padrao());
    }

    /// O mesmo pedido pelo executor nativo (F17.10 a 17.12), quando ele existe nesta máquina
    /// (no CI dos três sistemas, com `ZYLOS_EXIGIR_NATIVO=1`, a falta vira falha).
    #[tokio::test(flavor = "multi_thread")]
    async fn media_com_python_no_nativo() {
        let d = tempfile::tempdir().unwrap();
        let op = OpcoesCodigo {
            executores: vec!["nativo".into()],
            casa: d.path().join("casa"),
            tempo_maximo_s: 60,
            ..Default::default()
        };
        let disp = op.executor("nativo").unwrap().verificar().await;
        if !disp.disponivel {
            assert_ne!(
                std::env::var("ZYLOS_EXIGIR_NATIVO").as_deref(),
                Ok("1"),
                "nativo indisponível: {disp:?}"
            );
            eprintln!("pulando: {disp:?}");
            return;
        }
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().join("e")),
            ..Default::default()
        };
        let f = Executar::novo(op);
        let s = f
            .executar(
                json!({"linguagem": "python", "codigo": "import statistics\nv=[4,8,15,16,23,42]\nm=statistics.mean(v)\nopen('media.txt','w').write(str(m))\nprint('média', m)"}),
                &ctx,
            )
            .await
            .unwrap();
        let t = texto(&s);
        assert!(t.contains("executor: nativo"), "{t}");
        assert!(t.contains("média 18"), "{t}");
        assert!(t.contains("media.txt (2 bytes)"), "{t}");
        assert!(!t.contains("tmp-"), "temporários não são artefatos: {t}");
    }

    /// 34.1: o catastrófico é negado na própria ferramenta, antes de escolher executor.
    #[tokio::test(flavor = "multi_thread")]
    async fn catastrofico_nunca_roda() {
        let d = tempfile::tempdir().unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().join("e")),
            ..Default::default()
        };
        let f = Executar::novo(op_wasm(d.path()));
        for (l, c) in [
            ("bash", "rm -rf ~"),
            ("bash", "sudo rm -rf / --no-preserve-root"),
            ("python", "import shutil\nshutil.rmtree('/etc')"),
            ("node", "require('fs').rmSync('/usr', {recursive: true})"),
        ] {
            let e = f
                .executar(json!({"linguagem": l, "codigo": c}), &ctx)
                .await
                .unwrap_err();
            assert!(matches!(e, ErroFerramenta::Negada(_)), "{c}: {e}");
        }
    }

    /// Ponta a ponta pela ferramenta, só com WASM: "média com Python" e o arquivo criado.
    #[tokio::test(flavor = "multi_thread")]
    async fn media_com_python_sem_docker() {
        let d = tempfile::tempdir().unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().join("e")),
            ..Default::default()
        };
        let f = Executar::novo(op_wasm_pronto(d.path()).await);
        let s = f
            .executar(
                json!({"linguagem": "python", "codigo": "import statistics\nv=[4,8,15,16,23,42]\nm=statistics.mean(v)\nopen('media.txt','w').write(str(m))\nprint('média', m)"}),
                &ctx,
            )
            .await
            .unwrap();
        let t = texto(&s);
        assert!(t.contains("executor: wasm"), "{t}");
        assert!(t.contains("código de saída: 0"), "{t}");
        assert!(t.contains("média 18"), "{t}");
        assert!(t.contains("media.txt (2 bytes)"), "{t}");
        assert_eq!(
            std::fs::read_to_string(d.path().join("e/media.txt")).unwrap(),
            "18"
        );
        let s = f
            .executar(
                json!({"linguagem": "node", "codigo": "console.log(6*7)"}),
                &ctx,
            )
            .await
            .unwrap();
        assert!(texto(&s).contains("42"), "{}", texto(&s));
        // Bash só com WASM: erro que diz o que fazer.
        let e = f
            .executar(json!({"linguagem": "bash", "codigo": "echo 1"}), &ctx)
            .await
            .unwrap_err()
            .to_string();
        assert!(e.contains("nenhum executor"), "{e}");
        assert!(e.contains("wasm: não roda bash"), "{e}");
    }

    /// B8 (rodada 2): exceção, `exit(1)` e `process.exit(3)` voltavam com `falhou` ausente,
    /// e o laço do agente marcava o passo como sucesso.
    #[tokio::test(flavor = "multi_thread")]
    async fn codigo_que_sai_com_erro_vira_passo_com_erro() {
        let d = tempfile::tempdir().unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().join("e")),
            ..Default::default()
        };
        let f = Executar::novo(op_wasm_pronto(d.path()).await);
        for (ling, codigo, saida) in [
            ("python", "raise ValueError('quebrou')", 1),
            ("python", "import sys\nsys.exit(1)", 1),
            ("javascript", "throw new Error('quebrou')", 1),
            ("javascript", "std.exit(3)", 3),
        ] {
            let s = f
                .executar(json!({"linguagem": ling, "codigo": codigo}), &ctx)
                .await
                .unwrap();
            let dados = s.dados.clone().unwrap();
            assert_eq!(
                dados["falhou"],
                json!(true),
                "{ling}: {codigo}: {}",
                texto(&s)
            );
            assert_eq!(dados["codigo_saida"], json!(saida), "{ling}: {}", texto(&s));
        }
        let s = f
            .executar(json!({"linguagem": "python", "codigo": "print(1)"}), &ctx)
            .await
            .unwrap();
        assert_eq!(s.dados.unwrap()["falhou"], json!(false));
    }

    /// Um módulo .wasm (em texto WAT) chamado por função e como programa WASI.
    #[tokio::test(flavor = "multi_thread")]
    async fn executar_wasm_funcao_e_programa() {
        let d = tempfile::tempdir().unwrap();
        let e = d.path().join("e");
        std::fs::create_dir_all(&e).unwrap();
        std::fs::write(
            e.join("soma.wat"),
            r#"(module (func (export "soma") (param i32 i32) (result i32) local.get 0 local.get 1 i32.add))"#,
        )
        .unwrap();
        std::fs::write(
            e.join("ola.wat"),
            r#"(module
                (import "wasi_snapshot_preview1" "fd_write" (func $w (param i32 i32 i32 i32) (result i32)))
                (memory (export "memory") 1)
                (data (i32.const 8) "ola wasm\n")
                (func (export "_start")
                  (i32.store (i32.const 0) (i32.const 8))
                  (i32.store (i32.const 4) (i32.const 9))
                  (drop (call $w (i32.const 1) (i32.const 0) (i32.const 1) (i32.const 20)))))"#,
        )
        .unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(e.clone()),
            ..Default::default()
        };
        let f = ExecutarWasm::novo(op_wasm(d.path()));
        let s = f
            .executar(
                json!({"modulo": "soma.wat", "funcao": "soma", "argumentos": [2, 40]}),
                &ctx,
            )
            .await
            .unwrap();
        assert_eq!(s.dados.as_ref().unwrap()["retorno"], json!([42]));
        let s = f
            .executar(json!({"modulo": "ola.wat"}), &ctx)
            .await
            .unwrap();
        assert!(texto(&s).contains("ola wasm"), "{}", texto(&s));
        let err = f
            .executar(json!({"modulo": "../fora.wasm"}), &ctx)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("sai do espaço"), "{err}");
    }

    #[tokio::test]
    async fn diagnostico_lista_todos_e_explica() {
        let d = tempfile::tempdir().unwrap();
        let v = diagnostico(&op_wasm(d.path())).await;
        let nomes: Vec<_> = v["executores"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["nome"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(nomes, EXECUTORES_CONHECIDOS);
        assert_eq!(v["escolhido_por_linguagem"]["python"], "wasm");
        assert!(v["escolhido_por_linguagem"]["bash"].is_null());
        for i in v["executores"].as_array().unwrap() {
            assert!(!i["detalhe"].as_str().unwrap().is_empty());
            if i["disponivel"] == false {
                assert!(i["como_resolver"].is_string(), "{i}");
            }
        }
        assert!(v["recomendacao"].as_str().unwrap().contains("modo leve"));
    }
    /// `testes.rodar_isolado`: falha com o bug, passa depois da correção, tudo no contêiner.
    /// Só com WASM, diz que precisa de um executor que rode Bash.
    #[tokio::test(flavor = "multi_thread")]
    async fn testes_isolados_no_conteiner() {
        let d = tempfile::tempdir().unwrap();
        let e = d.path().join("e");
        std::fs::create_dir_all(e.join("tests")).unwrap();
        std::fs::write(e.join("pyproject.toml"), "[project]\nname = \"x\"\n").unwrap();
        std::fs::write(e.join("soma.py"), "def soma(a, b):\n    return a - b\n").unwrap();
        std::fs::write(e.join("tests/__init__.py"), "").unwrap();
        std::fs::write(
            e.join("tests/test_soma.py"),
            "import unittest\nfrom soma import soma\n\nclass T(unittest.TestCase):\n    def test_soma(self):\n        self.assertEqual(soma(2, 3), 5)\n",
        )
        .unwrap();
        let ctx = Contexto {
            pasta_trabalho: Some(e.clone()),
            ..Default::default()
        };
        let so_wasm = TestesIsolados::novo(op_wasm(d.path()));
        let err = so_wasm
            .executar(json!({}), &ctx)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("bash"), "{err}");
        assert!(!so_wasm.perfil().efeito.pede_aprovacao_por_padrao());

        if !zylos_sandbox::testes::pode_usar_docker("testes_isolados_no_conteiner").await {
            return;
        }
        let f = TestesIsolados::novo(OpcoesCodigo {
            executores: vec!["docker".into()],
            casa: d.path().join("casa"),
            ..Default::default()
        });
        let s = f.executar(json!({}), &ctx).await.unwrap();
        let dados = s.dados.clone().unwrap();
        assert_eq!(dados["passou"], false, "{}", texto(&s));
        assert_eq!(dados["executor"], "docker");
        assert!(texto(&s).contains("test_soma"), "{}", texto(&s));
        std::fs::write(e.join("soma.py"), "def soma(a, b):\n    return a + b\n").unwrap();
        let s = f
            .executar(json!({"filtro": "test_soma"}), &ctx)
            .await
            .unwrap();
        assert_eq!(s.comuns().passou, Some(true));
    }

    // ------------------------------------------------------------ F56.16: sessão com estado

    fn rodar(programa: &str, flag: &str, codigo: &str, pasta: &Path) -> Option<String> {
        let saida = std::process::Command::new(programa)
            .args([flag, codigo])
            // Windows: a saída do Python sai em cp1252 sem isto.
            .env("PYTHONIOENCODING", "utf-8")
            .current_dir(pasta)
            .output()
            .ok()?;
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        Some(String::from_utf8_lossy(&saida.stdout).into_owned())
    }

    /// No Windows, `python3` pode ser só o atalho da Microsoft Store: abre, mas sai com erro.
    fn python_instalado() -> Option<&'static str> {
        ["python3", "python"].into_iter().find(|p| {
            std::process::Command::new(p)
                .arg("--version")
                .output()
                .is_ok_and(|s| s.status.success())
        })
    }

    #[test]
    fn chave_da_conversa_none_sem_conversa_e_distinta_por_tenant_dono_e_bot() {
        let mut ctx = Contexto::default();
        assert_eq!(chave_da_conversa(&ctx), None);
        ctx.conversa = Some("c1".to_string());
        ctx.tenant = Some("t1".to_string());
        ctx.dono = Some("d1".to_string());
        ctx.bot = Some("b1".to_string());
        let base = chave_da_conversa(&ctx).unwrap();
        for (campo, valor) in [("tenant", "t2"), ("dono", "d2"), ("bot", "b2")] {
            let mut outra = ctx.clone();
            match campo {
                "tenant" => outra.tenant = Some(valor.to_string()),
                "dono" => outra.dono = Some(valor.to_string()),
                _ => outra.bot = Some(valor.to_string()),
            }
            assert_ne!(chave_da_conversa(&outra).unwrap(), base, "{campo}");
        }
    }

    #[test]
    fn sessao_recusa_id_invalido_e_bash() {
        for id in ["", "com espaço", "../fora", &"x".repeat(65)] {
            let e = com_sessao(Linguagem::Python, "x = 1", id).unwrap_err();
            assert!(e.to_string().contains("sessao inválida"), "{id}: {e}");
        }
        let e = com_sessao(Linguagem::Bash, "echo 1", "s1").unwrap_err();
        assert!(e.to_string().contains("só vale para python e javascript"));
    }

    #[test]
    fn sessao_python_guarda_variaveis_e_modulos() {
        let d = tempfile::tempdir().unwrap();
        let um = com_sessao(Linguagem::Python, "x = 41\nimport math as m", "s1").unwrap();
        let Some(python) = python_instalado() else {
            return; // sem Python nesta máquina
        };
        rodar(python, "-c", &um, d.path()).unwrap();
        // Função e objeto de classe da célula não são guardados (não voltariam) e não quebram.
        let defs = "def f():\n    return 1\nclass C:\n    pass\nc = C()";
        let defs = com_sessao(Linguagem::Python, defs, "s1").unwrap();
        rodar(python, "-c", &defs, d.path()).unwrap();
        let dois = com_sessao(
            Linguagem::Python,
            "print(x + 1, m.floor(2.5), 'ação')",
            "s1",
        )
        .unwrap();
        let saida = rodar(python, "-c", &dois, d.path()).unwrap();
        assert_eq!(saida.trim(), "42 2 ação");
        // Outra sessão não enxerga as variáveis.
        let outra = com_sessao(Linguagem::Python, "print('x' in globals())", "s2").unwrap();
        assert_eq!(
            rodar(python, "-c", &outra, d.path()).unwrap().trim(),
            "False"
        );
    }

    #[test]
    fn sessao_node_guarda_variaveis() {
        let d = tempfile::tempdir().unwrap();
        let um = com_sessao(
            Linguagem::Javascript,
            "globalThis.y = 41; var z = 'ação'",
            "s1",
        )
        .unwrap();
        if rodar("node", "-e", &um, d.path()).is_none() {
            return; // sem node nesta máquina
        }
        let dois = com_sessao(Linguagem::Javascript, "y = y + 1; console.log(y, z)", "s1").unwrap();
        assert_eq!(
            rodar("node", "-e", &dois, d.path()).unwrap().trim(),
            "42 ação"
        );
        let tres = com_sessao(Linguagem::Javascript, "console.log(y)", "s1").unwrap();
        assert_eq!(rodar("node", "-e", &tres, d.path()).unwrap().trim(), "42");
    }
}
