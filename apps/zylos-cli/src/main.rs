//! zylos-cli — Command-line interface for Zylos-Next administration.
//!
//! Provides subcommands for managing agents, tasks, configuration, and logs
//! via the zylos-gateway REST API.
//!
//! # Quick Start
//!
//! ```bash
//! zylos-cli status
//! zylos-cli bot executar meu-bot "Resuma as notícias de hoje"
//! zylos-cli task status <execucao_id>
//! zylos-cli logs --tail 50
//! ```
//!
//! Com `ZYLOS_AUTH_SECRET` no gateway, passe o token com `--token` ou `ZYLOS_TOKEN`, ou guarde
//! um token pessoal com `zylos-cli login` (fica em `~/.zylos/cli.toml`).

#![forbid(unsafe_code)]

mod acp;
mod acp_editor;
mod aprovacoes;
mod ato;
mod audiencia;
mod autoinicio;
mod automatizar;
mod autos;
mod avaliar;
mod banca_juridica;
mod canais;
mod caso;
mod citacoes;
mod clonar;
mod contexto;
mod contrato;
mod correcoes;
mod decisor;
mod decisor_exemplos;
mod decisor_noite;
mod desinstalar;
mod djen_parte;
mod documentos;
mod doutor;
mod ensinar;
mod entrevistar;
mod evidencias;
mod evolucao;
mod execucao;
mod executar;
mod exner;
mod experimento;
mod exportar;
mod fala;
mod furtivo;
mod ganchos;
mod github_acao;
mod honorarios;
mod http;
mod instrucoes;
mod login;
mod lote;
mod mcp;
mod mcp_inscrever;
mod mcp_login;
mod medir_juiz;
mod mobile;
mod mods;
mod nfse;
mod ninhada;
mod pacote;
mod peca;
mod pergunta;
mod politicas;
mod ponte;
mod portao;
mod prescricao;
mod problema;
mod provas_juridicas;
mod prs;
mod rag;
mod rastrear;
mod resumo;
mod rotina;
mod rotina_mod;
mod sem_tela;
mod servico;
mod sessao;
mod skills;
mod spec;
mod sustenta;
mod telas;
mod versao;
mod voz;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use http::Falar;
use serde_json::Value;
use tracing_subscriber::EnvFilter;
use zylos_juridico_ferramentas::{djen, jurisprudencia, processo};

/// Zylos-Next CLI — manage agents, tasks, and system health from the terminal.
#[derive(Parser)]
#[command(name = "zylos", version, about = "Zylos-Next CLI")]
struct Cli {
    /// Gateway URL (overrides ZYLOS_GATEWAY_URL)
    /// Sem este valor, usa o gateway anunciado pelo serviço em ~/.zylos/gateway.json, senão
    /// http://localhost:3000.
    #[arg(long, alias = "gateway", global = true, env = "ZYLOS_GATEWAY_URL")]
    gateway_url: Option<String>,

    /// Output format: json or table
    #[arg(long, global = true, default_value = "table")]
    format: String,

    /// Token do gateway (o access_token de /api/v1/auth/login), quando ele tem ZYLOS_AUTH_SECRET
    #[arg(long, global = true, env = "ZYLOS_TOKEN", hide_env_values = true)]
    token: Option<String>,

    /// Modo sem tela (F37.20): dá este pedido ao bot e imprime o resultado, sem perguntar
    /// nada. `-` lê o pedido da entrada padrão. Códigos de saída: 0 concluiu, 1 falhou,
    /// 2 espera uma pessoa, 3 bateu num limite, 4 cancelada, 5 erro de uso ou de conexão.
    #[arg(short = 'p', long = "pedido")]
    pedido: Option<String>,
    /// Bot do modo sem tela (ou ZYLOS_BOT)
    #[arg(long)]
    bot: Option<String>,
    /// Saída do modo sem tela: texto (só a resposta), json ou fluxo (uma linha JSON por evento)
    #[arg(long, value_enum, default_value = "texto")]
    saida: sem_tela::Saida,
    /// Arquivo com o esquema JSON da resposta final (vem em `resposta_estruturada`)
    #[arg(long)]
    esquema: Option<std::path::PathBuf>,
    /// Teto de gasto em dólares
    #[arg(long)]
    max_usd: Option<f64>,
    /// Teto de passos (chamadas ao modelo)
    #[arg(long)]
    max_passos: Option<u32>,
    /// Teto de tempo, em segundos
    #[arg(long)]
    max_segundos: Option<u64>,
    /// Modo de permissão (manual, aceitar_edicoes, plano, automatico, sem_perguntar, sem_supervisao)
    #[arg(long)]
    modo: Option<String>,
    /// Modelo só para este pedido (`provedor/modelo`)
    #[arg(long)]
    modelo: Option<String>,
    /// Condição de término (como `/objetivo`)
    #[arg(long)]
    objetivo: Option<String>,
    /// Modo rápido/prioridade do provedor (Anthropic e OpenAI): custa mais por token.
    /// `--rapido false` desliga o padrão do bot
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    rapido: Option<bool>,
    /// Começa com o resumo desta execução ou conversa sua que já terminou
    #[arg(long, value_name = "ID")]
    a_partir_de: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Check gateway and subsystem health
    Status,
    /// Guarda um token pessoal (lido da entrada padrão) em ~/.zylos/cli.toml
    Login,
    /// Apaga o token guardado pelo login
    Logout,
    /// Sessões portáteis: listar, renomear, exportar, importar e link zylos://
    Sessao {
        #[command(subcommand)]
        action: sessao::SessaoAcao,
    },
    /// Avaliações e correções feitas no chat: exportar para ensinar o nosso modelo
    Correcoes {
        #[command(subcommand)]
        action: correcoes::CorrecoesAcao,
    },
    /// Telegram e links de aprovação: vincular a conta do canal a você
    Canais {
        #[command(subcommand)]
        action: canais::CanaisAcao,
    },
    /// Aprovações assinadas com a chave deste computador (F39.48)
    Aprovacoes {
        #[command(subcommand)]
        action: aprovacoes::AprovacoesAcao,
    },
    /// Manage agents
    Agent {
        #[command(subcommand)]
        action: AgentAction,
    },
    /// Manage tasks
    Task {
        #[command(subcommand)]
        action: TaskAction,
    },
    /// Show or validate configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// O zylos como serviço do sistema: instalar, remover, iniciar, parar, estado
    Servico {
        #[command(subcommand)]
        action: servico::ServicoAcao,
    },
    /// Manage SOAR playbooks and events
    Soar {
        #[command(subcommand)]
        action: SoarAction,
    },
    /// Instruções de projeto (ZYLOS.md, AGENTS.md, CLAUDE.md e .zylos/regras)
    Instrucoes {
        #[command(subcommand)]
        action: instrucoes::InstrucoesAcao,
    },
    /// Perguntar a um bot (o zylos pensa sozinho)
    Bot {
        #[command(subcommand)]
        action: BotAction,
    },
    /// Provedores de IA: quais existem, se a chave está pronta, quais modelos oferecem
    Provedores {
        #[command(subcommand)]
        action: ProvedoresAction,
    },
    /// Datasets e experimentos A/B de bots
    Eval {
        #[command(subcommand)]
        action: avaliar::EvalAcao,
    },
    /// Rastreia um site e grava as páginas em Markdown (roda nesta máquina)
    Crawl(rastrear::ArgsCrawl),
    /// Domínios em que a leitura de páginas usa o modo furtivo (desligado por padrão)
    Furtivo {
        #[command(subcommand)]
        action: furtivo::FurtivoAcao,
    },
    /// Copia um site seu, abre a prévia e compara com o original (roda nesta máquina)
    Clonar(clonar::ArgsClonar),
    /// Roda fluxos de teste YAML num Android pelo adb (sem modelo)
    Mobile(mobile::ArgsMobile),
    /// Rotina por demonstração: grave um fluxo no navegador e repita sem ninguém
    Rotina {
        #[command(subcommand)]
        action: rotina::RotinaAcao,
    },
    /// Quanto as execuções do agente gastaram
    Custo {
        /// Janela, em dias (7d, 30d)
        #[arg(long, default_value = "7d")]
        desde: String,
        #[arg(long)]
        bot: Option<String>,
    },
    /// Livro de evidências: listar, verificar a cadeia nesta máquina, exportar
    Evidencias {
        #[command(subcommand)]
        action: evidencias::EvidenciasAcao,
    },
    /// O que o zylos aprendeu sozinho: resumo, histórico, propostas, desfazer
    #[command(alias = "evoluir")]
    Evolucao {
        #[command(subcommand)]
        action: evolucao::EvolucaoAcao,
    },
    /// Especificação com mudanças revisáveis (56.7): nova, validar, aprovar, conferir, arquivar
    Spec {
        #[command(subcommand)]
        action: spec::SpecAcao,
    },
    /// Exporta as skills para outro agente de código (60.6): claude-code, codex, copilot, gemini
    Exportar(exportar::ExportarArgs),
    /// "Meu mês" (47.7): execuções, conversas, pico, temas, custo por bot e 2 sugestões
    Resumo {
        /// Período: 1, 3, 6 ou 12 meses
        #[arg(long, default_value_t = 1, value_parser = resumo::meses)]
        meses: u32,
    },
    /// Divisor de lote sem conflito (47.3): em que ondas rodar tarefas em paralelo
    Lote {
        #[command(subcommand)]
        action: lote::LoteAcao,
    },
    /// Mapa do que automatizar (47.2): as 4 perguntas e a ordem por ganho
    Automatizar {
        #[command(subcommand)]
        action: automatizar::AutomatizarAcao,
    },
    /// Entrevista de tarefa (47.1): 8 perguntas, uma por vez, viram um rascunho de skill
    Entrevistar {
        /// Nome da skill (minúsculas, números, - e _)
        nome: String,
        /// Uma linha dizendo quando usar a skill
        #[arg(long, default_value = "Tarefa explicada numa entrevista")]
        descricao: String,
        /// Pasta onde o rascunho fica (fora do catálogo de skills)
        #[arg(long, default_value = "skills-rascunho")]
        pasta: std::path::PathBuf,
    },
    /// Ensinar uma tarefa gravando a tela (65.17): gravar, microfones, roteiro, cortar, guia
    Ensinar {
        #[command(subcommand)]
        action: ensinar::EnsinarAcao,
    },
    /// Fila de merge dos PRs do próprio zylos (37.1): rodar, sim, estado
    Prs {
        #[command(subcommand)]
        action: prs::PrsAcao,
    },
    /// Levar commits de um repositório a outro num pacote conferido (46.8): exportar, importar
    Pacote {
        #[command(subcommand)]
        action: pacote::PacoteAcao,
    },
    /// O zylos dentro do GitHub Actions: responde a `@zylos` e ao CI vermelho (34.5)
    Github {
        #[command(subcommand)]
        action: github_acao::GithubAcao,
    },
    /// Rastros das execuções do agente
    Rastros {
        #[command(subcommand)]
        action: avaliar::RastrosAcao,
    },
    /// Modelos locais (embeddings e reordenador da busca por significado)
    Modelos {
        #[command(subcommand)]
        action: ModelosAcao,
    },
    /// Fala para texto nesta máquina: baixa o modelo e transcreve um áudio
    Fala {
        #[command(subcommand)]
        action: fala::FalaAcao,
    },
    /// A voz do zylos: texto em português vira áudio nesta máquina
    Voz {
        #[command(subcommand)]
        action: voz::VozAcao,
    },
    /// Acorda um computador da rede local (Wake-on-LAN): um nome de `ZYLOS_ACORDAR` ou um MAC
    Acordar {
        /// Nome em `ZYLOS_ACORDAR` (`nome=MAC[@broadcast[:porta]]`) ou o MAC direto
        alvo: String,
        /// Endereço de broadcast da rede (padrão: o de `ZYLOS_ACORDAR`, ou 255.255.255.255)
        #[arg(long)]
        broadcast: Option<std::net::Ipv4Addr>,
        /// Porta UDP (padrão: a de `ZYLOS_ACORDAR`, ou 9)
        #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
        porta: Option<u16>,
    },
    /// Diagnóstico desta máquina: executores de código, agentes de código externos e a
    /// integridade dos bancos do zylos
    Doutor {
        /// Cura os bancos com defeito (copia, refaz índices e troca, guardando o original) e
        /// guarda os `-wal`/`-shm` sem banco numa pasta `orfao-<data>`. Feche o zylos antes.
        #[arg(long, conflicts_with = "economia")]
        curar: bool,
        /// Bytes produzidos e enviados por ferramenta (44.7) de uma execução do banco local
        #[arg(long, value_name = "EXECUCAO")]
        economia: Option<String>,
        /// Caminho alternativo para o banco de execuções (só com --economia)
        #[arg(long, requires = "economia")]
        banco: Option<std::path::PathBuf>,
        /// Prova de vida de cada bot (63.3): uma pergunta real com palavra-senha ao modelo
        /// do bot. Gasta uma pergunta curta por bot.
        #[arg(long, conflicts_with = "economia")]
        provar: bool,
    },
    /// Tira o zylos desta máquina (57.4): desliga o daemon depois da resposta em curso, tira só
    /// as entradas do zylos das configs de outros programas e, com --apagar-dados, apaga a
    /// pasta de dados se ela for provadamente do zylos. Sem --sim só mostra o plano.
    Desinstalar {
        /// Aplica o plano (sem isto, nada muda)
        #[arg(long)]
        sim: bool,
        /// Apaga também a pasta de dados (nunca a apontada por ZYLOS_DADOS)
        #[arg(long)]
        apagar_dados: bool,
        /// Apaga a pasta de dados de verdade, sem guardar uma cópia renomeada
        #[arg(long)]
        sem_copia: bool,
    },
    /// Saídas guardadas das execuções (`<<ccr:CHAVE>>`), inteiras e em ordem
    Contexto {
        #[command(subcommand)]
        acao: contexto::ContextoAcao,
    },
    /// Relatório de problema pronto para colar numa issue, sem caminho, usuário, chave nem
    /// dado pessoal (nada é enviado: só mostra)
    Problema {
        /// O subcomando que falhou (só o nome, como `doutor --curar`)
        #[arg(long)]
        comando: String,
        /// A mensagem de erro: o texto, um arquivo com ela ou `-` para ler da entrada
        #[arg(long)]
        erro: String,
        /// Um passo que levou ao erro (pode repetir)
        #[arg(long = "passo")]
        passos: Vec<String>,
        /// Grava o relatório também neste arquivo
        #[arg(long)]
        saida: Option<String>,
    },
    /// Agente ACP (Agent Client Protocol) por stdio: um bot do zylos dentro do Zed, JetBrains,
    /// Neovim ou Emacs. Configure o editor para abrir `zylos-cli acp --bot <nome>`
    Acp {
        /// O bot que responde no editor
        #[arg(long, env = "ZYLOS_ACP_BOT", default_value = "assistente")]
        bot: String,
    },
    /// Confere as citações de lei de um texto contra o acervo local (sem rede, sem modelo)
    Citacoes(citacoes::ArgsCitacoes),
    /// Pontes para programas sem API: autorizar, achar os dados, provar, ler e gravar
    Ponte(ponte::ArgsPonte),
    /// Lê, compara, revisa e monta contratos em Word (.docx), sem rede e sem modelo
    Contrato(contrato::ArgsContrato),
    /// Acompanha um processo pelo DataJud: movimentações novas e alertas
    Processo(processo::ArgsProcesso),
    /// Busca decisões do TJES com o inteiro teor, por palavra, processo ou período
    Jurisprudencia(jurisprudencia::ArgsJurisprudencia),
    /// Compara uma foto de tela com a referência, zona por zona
    CompararTelas(telas::ArgsCompararTelas),
    /// Provas de comportamento jurídico (exige/proíbe) sobre respostas de um modelo
    ProvasJuridicas(provas_juridicas::ArgsProvasJuridicas),
    /// Mede respostas de um modelo em processos fictícios com gabarito
    BancaJuridica(banca_juridica::ArgsBancaJuridica),
    /// Calcula prescrição e decadência do Código Civil a partir de um arquivo de fatos
    Prescricao(prescricao::ArgsPrescricao),
    /// Confere se a decisão citada sustenta a tese, com um segundo modelo e trecho literal
    Sustenta(sustenta::ArgsSustenta),
    /// Busca no DJEN por nome de parte ou empresa (com finalidade e registro)
    DjenParte(djen_parte::ArgsDjenParte),
    /// NFS-e nacional de honorários: emite e cancela, sempre com a sua confirmação no terminal
    Nfse(nfse::ArgsNfse),
    /// Contratos de honorários, horas, faturas e pagamentos do escritório
    Honorarios(honorarios::ArgsHonorarios),
    /// Transcreve uma audiência com o whisper.cpp, só no processador e só nesta máquina
    Audiencia(audiencia::ArgsAudiencia),
    /// Do grafo de argumentos à peça em .docx, com o certificado do que foi provado
    Exner(exner::ArgsExner),
    /// A peça antes e depois: ficha de cada tipo, estratégia, frentes do caso e documento novo (F82)
    Peca(peca::ArgsPeca),
    /// O arco do ato judicial: questões, teses, decisão do magistrado, seções e o manifesto
    Ato(ato::ArgsAto),
    /// O caso como grafo: declarações, contradições, quem sabia de quê e desde quando
    Caso(caso::ArgsCaso),
    /// Separa o PDF de um processo em peças, classifica as remissões e lê os sinais do PDF
    Autos(autos::ArgsAutos),
    /// Consulta o Diário de Justiça Eletrônico pela OAB e avisa as comunicações novas
    Djen(djen::ArgsDjen),
    /// Portão de regressão: repete os casos gravados (sem chave, sem rede, sem custo)
    Portao(portao::ArgsPortao),
    /// Decisor em sombra (F77): portão e exportação
    Decisor(decisor::ArgsDecisor),
    /// Busca nos documentos: ver os pedaços e refazer coleções (sem gateway)
    Rag(rag::ArgsRag),

    /// Documentos em markdown: links e entradas de contrato quebrados (sem gateway)
    Documentos(documentos::ArgsDocumentos),
    /// Ganchos: regras que rodam antes e depois das ações do agente (listar, aprovar, remover)
    Ganchos(ganchos::ArgsGanchos),
    /// Políticas em camadas (`politicas.toml`): confere os arquivos e os exemplos
    Politicas(politicas::ArgsPoliticas),
    /// Execuções do agente: descrever ou listar direto do banco local (sem gateway)
    Execucao {
        #[command(subcommand)]
        acao: execucao::ExecucaoAcao,
    },
    /// Skills: grava e confere o skills.lock (impressão digital de cada skill instalada)
    Skills(skills::ArgsSkills),
    /// Mods: extensões em wasm isoladas, com permissões aprovadas por você (listar, validar, aprovar, assinar, modo seguro)
    Mods(mods::ArgsMods),
    /// Prepara executores de código (runtimes WASM, distro WSL)
    Sandbox {
        #[command(subcommand)]
        action: doutor::SandboxAcao,
    },
    /// O zylos como servidor MCP por stdio (Claude Code, Cursor, VS Code, Codex, Zed);
    /// `mcp login|logout <servidor>` faz o login OAuth num servidor MCP remoto (37.16)
    Mcp(mcp::ArgsMcp),
    /// Acompanha os eventos do gateway ao vivo (o mesmo fluxo do cockpit)
    Logs {
        /// Para depois de N eventos (0 = até Ctrl+C)
        #[arg(long, default_value = "20")]
        tail: usize,
    },
}

#[derive(Subcommand)]
enum ModelosAcao {
    /// Baixa os modelos da busca (~875 MB) para ~/.zylos/modelos (ou ZYLOS_MODELOS_DIR),
    /// conferindo o SHA-256 de cada arquivo. São o multilingual-e5-large e o reordenador
    /// jina-reranker-v2; ZYLOS_MODELO_EMBEDDINGS=e5-small troca o primeiro por um de ~135 MB
    Baixar,
    /// Mostra se o modelo local está instalado e qual embedder o gateway vai usar
    Estado,
}

#[derive(Subcommand)]
enum AgentAction {
    /// Lista os agentes registrados no orquestrador
    List,
    /// Mostra um agente do orquestrador pelo id
    Inspect { id: String },
}

#[derive(Subcommand)]
enum TaskAction {
    /// Envia um DAG (YAML/JSON) para /api/v1/orchestrate
    Submit { spec_path: String },
    /// Estado de uma execução do agente (id de `bot executar`)
    Status { id: String },
    /// Cancela uma execução do agente
    Cancel { id: String },
}

#[derive(Subcommand)]
enum SoarAction {
    /// List available SOAR playbooks
    ListPlaybooks,
    /// Submit a SOAR event from a JSON/YAML file
    SubmitEvent { event_path: String },
}

#[derive(Subcommand)]
enum BotAction {
    /// Faz uma pergunta ao bot e imprime a resposta (sem ferramentas)
    Perguntar { nome: String, pergunta: String },
    /// Dá uma tarefa ao bot: ele usa as ferramentas, e a CLI acompanha e pergunta quando ele
    /// pedir aprovação ou fizer uma pergunta
    Executar {
        nome: String,
        tarefa: String,
        /// Só inicia e imprime o id, sem acompanhar
        #[arg(long)]
        sem_esperar: bool,
        /// Modo de permissão: manual, aceitar_edicoes, plano, automatico, sem_perguntar ou sem_supervisao
        /// (para testes automáticos). Sem ele, vale o do bot.toml.
        #[arg(long)]
        modo: Option<String>,
    },
    /// Troca o modo de permissão de uma execução parada esperando aprovação ou resposta
    Modo { execucao: String, modo: String },
    /// Aprova ou recusa o que uma execução está esperando
    Decidir {
        execucao: String,
        /// Recusa em vez de aprovar
        #[arg(long)]
        recusar: bool,
        #[arg(long)]
        motivo: Option<String>,
    },
    /// Responde a pergunta que uma execução fez (humano.perguntar)
    Responder { execucao: String, resposta: String },
}

#[derive(Subcommand)]
enum ProvedoresAction {
    /// Lista os provedores e se a chave de cada um está pronta
    Listar,
    /// Lista os modelos que o provedor oferece (pergunta a ele)
    Modelos { nome: String },
    /// Procura Ollama, LM Studio, vLLM, llama.cpp, LocalAI e Jan nesta máquina (e na rede local
    /// com --rede) e, com --adicionar, grava no provedores.toml as fichas que ainda não existem
    Descobrir {
        /// Varrer também a rede local (o /24 desta máquina)
        #[arg(long)]
        rede: bool,
        /// Gravar as fichas achadas que ainda não estão cadastradas
        #[arg(long)]
        adicionar: bool,
    },
}

/// O gateway espera o provedor por até 120 s; a CLI espera um pouco mais, para
/// receber o 504 explicado em vez de cortar antes.
const TEMPO_BOT: std::time::Duration = std::time::Duration::from_secs(130);

#[derive(Subcommand)]
enum ConfigAction {
    /// O modelo, o raciocínio e o modo rápido em uso por bot, e de onde veio cada valor
    Show {
        /// Só este bot
        #[arg(long, conflicts_with = "conversa")]
        bot: Option<String>,
        /// Como fica nas conversas deste projeto (com --conversa, numa só)
        #[arg(long)]
        projeto: Option<String>,
        /// O número da conversa no projeto
        #[arg(long, requires = "projeto")]
        conversa: Option<u64>,
        /// Como fica neste canal: telegram ou telegram:123
        #[arg(long, conflicts_with = "projeto")]
        canal: Option<String>,
    },
    /// Grava o modelo e o raciocínio padrão de um canal, de um projeto ou de todos (só admin).
    /// Sem --modelo e sem --raciocinio, tira o padrão
    Padrao {
        /// telegram (o canal todo) ou telegram:123 (uma conversa)
        #[arg(long, conflicts_with = "projeto")]
        canal: Option<String>,
        /// O projeto; sem --canal e sem --projeto, vale para todos os bots sem modelo próprio
        #[arg(long)]
        projeto: Option<String>,
        /// provedor/modelo
        #[arg(long)]
        modelo: Option<String>,
        /// baixo, medio, alto, muito_alto ou maximo
        #[arg(long)]
        raciocinio: Option<String>,
    },
    /// Validate a config file without applying it
    Validate { path: String },
}

/// `zylos acordar`: resolve o nome em `ZYLOS_ACORDAR` (ou usa o MAC direto) e manda o pacote.
async fn acordar(
    alvo: &str,
    broadcast: Option<std::net::Ipv4Addr>,
    porta: Option<u16>,
) -> anyhow::Result<String> {
    use zylos_ferramentas::acordar;
    // Uma lista com erro não impede o MAC direto; para um nome, o erro da lista aparece.
    let lista = match acordar::alvos_do_ambiente() {
        Ok(l) => l,
        Err(_) if acordar::mac(alvo).is_ok() => Vec::new(),
        Err(e) => return Err(e.into()),
    };
    let mut a = match lista.into_iter().find(|a| a.nome == alvo) {
        Some(a) => a,
        None => acordar::Alvo {
            nome: alvo.to_string(),
            mac: acordar::mac(alvo).map_err(|_| {
                anyhow::anyhow!("\"{alvo}\" não está em ZYLOS_ACORDAR e não é um MAC")
            })?,
            broadcast: std::net::Ipv4Addr::BROADCAST,
            porta: acordar::PORTA,
        },
    };
    if let Some(b) = broadcast {
        a.broadcast = b;
    }
    if let Some(p) = porta {
        a.porta = p;
    }
    acordar::enviar(&a).await?;
    Ok(format!(
        "Pacote de acordar enviado para {} ({}:{}). O computador leva de 10 a 60 segundos para ligar.",
        a.nome, a.broadcast, a.porta
    ))
}

/// Verdadeiro quando o comando precisa de um gateway ativo. Comandos locais,
/// de autenticação ou de diagnóstico não disparam o autoinício.
fn precisa_gateway(c: &Commands) -> bool {
    !matches!(
        c,
        Commands::Login
            | Commands::Logout
            | Commands::Doutor { .. }
            | Commands::Acordar { .. }
            | Commands::Problema { .. }
            | Commands::Desinstalar { .. }
            | Commands::Sandbox { .. }
            | Commands::Ganchos(_)
            | Commands::Politicas(_)
 | Commands::Portao(_)
 | Commands::Decisor(_)
            | Commands::Citacoes(_)
            | Commands::Contrato(_)
 | Commands::Processo(_)
            | Commands::Jurisprudencia(_)
            | Commands::ProvasJuridicas(_)
            | Commands::CompararTelas(_)
            | Commands::BancaJuridica(_)
            | Commands::Prescricao(_)
            | Commands::Sustenta(_)
  | Commands::DjenParte(_)
            | Commands::Nfse(_)
            | Commands::Honorarios(_)
            | Commands::Audiencia(_)
            | Commands::Fala { .. }
            | Commands::Ensinar { .. }
            | Commands::Exner(_)
            | Commands::Peca(_)
            | Commands::Ato(_)
            | Commands::Caso(_)
            | Commands::Autos(_)
            | Commands::Djen(_)
            | Commands::Documentos(_)
            | Commands::Rag(_)
            | Commands::Servico { .. }
            | Commands::Crawl(_)
            | Commands::Furtivo { .. }
            | Commands::Clonar(_)
            | Commands::Mobile(_)
            | Commands::Execucao { .. }
            | Commands::Spec { .. }
            | Commands::Exportar(_)
            | Commands::Skills(_)
            | Commands::Eval {
                action: avaliar::EvalAcao::Recuperacao
            }
            // `mcp` com ação só mexe em arquivos e no próprio conector; sem ação, é o servidor.
            | Commands::Mcp(mcp::ArgsMcp { acao: Some(_), .. })
            | Commands::Entrevistar { .. }
            | Commands::Automatizar {
                action: automatizar::AutomatizarAcao::Perguntas
                    | automatizar::AutomatizarAcao::Mapa { .. },
            }
            // F60.7/F60.8: ver, revisar e a pilha das regras do projeto só leem a pasta.
            | Commands::Instrucoes {
                action: instrucoes::InstrucoesAcao::Ver { .. }
                    | instrucoes::InstrucoesAcao::Revisar { .. }
                    | instrucoes::InstrucoesAcao::Pilha { .. }
            }
            | Commands::Lote { .. }
            // F56.5: linha de base e conferência do candidato rodam só no repositório local.
            | Commands::Evolucao {
                action: evolucao::EvolucaoAcao::LinhaBase { .. }
                    | evolucao::EvolucaoAcao::Sessoes { .. }
                    | evolucao::EvolucaoAcao::Candidato { .. }
                    | evolucao::EvolucaoAcao::Revisao { .. }
                    | evolucao::EvolucaoAcao::Provar { .. }
                    | evolucao::EvolucaoAcao::Experimento(_)
            }
    )
}

/// Pilha da linha principal. O `main` em debug junta todos os comandos num futuro só e o
/// clap monta a árvore inteira de subcomandos: já passava de 768 KB, perto do 1 MB que o
/// Windows dá à linha principal (o ACP fechava na hora no CI). Roda numa linha com folga.
const PILHA_PRINCIPAL: usize = 16 * 1024 * 1024;

/// Mostra o resultado de uma rotina jurídica e sai com o código dela.
fn sair_com(r: zylos_juridico_ferramentas::Resultado) -> ! {
    use std::io::Write;
    print!("{}", r.texto);
    let _ = std::io::stdout().flush();
    std::process::exit(r.codigo)
}

fn main() -> Result<()> {
    std::thread::Builder::new()
        .name("zylos-cli".into())
        .stack_size(PILHA_PRINCIPAL)
        .spawn(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()?
                .block_on(principal())
        })?
        .join()
        .map_err(|_| anyhow::anyhow!("a linha principal do zylos-cli entrou em pânico"))?
}

async fn principal() -> Result<()> {
    // Log só no stderr: o stdout é da saída dos comandos e, no `acp`, do protocolo.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn,html5ever=error".into()),
        )
        // Log no stderr: no `mcp` a saída padrão é só do protocolo.
        .with_writer(std::io::stderr)
        .init();

    let mut cli = Cli::parse();
    // F54.3: os recibos da linha de comando vão para o mesmo livro do gateway.
    let casa = zylos_pensar::casa_zylos(&|k| std::env::var(k).ok());
    zylos_egress::recibo::instalar_no_primeiro_envio(casa.join(zylos_egress::recibo::ARQUIVO));
    let url_explicita = cli.gateway_url.is_some()
        || std::env::var("ZYLOS_GATEWAY_URL")
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);
    let mut gateway_url = servico::resolver_gateway(cli.gateway_url.take());
    http::definir_token(cli.token.clone().or_else(login::token_guardado));
    let client = http::cliente(std::time::Duration::from_secs(30))?;

    if let Some(ref cmd) = cli.command {
        if precisa_gateway(cmd) {
            match autoinicio::garantir_gateway(&autoinicio::Opcoes::do_ambiente(
                gateway_url.clone(),
                url_explicita,
            ))
            .await
            {
                Ok(autoinicio::Desfecho::JaDePe(_)) => {}
                Ok(autoinicio::Desfecho::Iniciado(u)) => {
                    eprintln!("gateway iniciado automaticamente em {u}");
                    // O serviço anuncia uma porta nova: o comando segue por ela (149).
                    gateway_url = u;
                }
                Ok(autoinicio::Desfecho::Desligado(_)) => {}
                Err(e) => {
                    eprintln!("autoinício do gateway falhou: {e:#}");
                }
            }
        }
    }

    let Some(command) = cli.command else {
        let Some(pedido) = cli.pedido else {
            use clap::CommandFactory;
            Cli::command().print_help()?;
            std::process::exit(sem_tela::ERRO_USO);
        };
        let o = sem_tela::Opcoes {
            pedido,
            bot: cli.bot,
            esquema: cli.esquema,
            max_usd: cli.max_usd,
            max_passos: cli.max_passos,
            max_segundos: cli.max_segundos,
            modo: cli.modo,
            modelo: cli.modelo,
            objetivo: cli.objetivo,
            rapido: cli.rapido,
            a_partir_de: cli.a_partir_de,
            texto_pronto: false,
        };
        std::process::exit(sem_tela::rodar(&gateway_url, o, cli.saida).await);
    };
    match command {
        Commands::Servico { action } => servico::rodar(&action)?,
        Commands::Status => cmd_status(&client, &gateway_url).await?,
        Commands::Ponte(a) => ponte::rodar(a, &gateway_url).await?,
        Commands::Portao(a) => portao::rodar(a, &gateway_url, cli.format == "json").await?,
        Commands::Decisor(a) => decisor::rodar(a, cli.format == "json").await?,
        Commands::Contrato(a) => contrato::rodar(a)?,
        Commands::Citacoes(a) => std::process::exit(citacoes::rodar(a, cli.format == "json")?),
        Commands::Processo(a) => sair_com(processo::acompanhar(a).await?),
        Commands::Prescricao(a) => prescricao::rodar(a, cli.format == "json")?,
        Commands::Sustenta(a) => {
            std::process::exit(sustenta::rodar(a, cli.format == "json").await?)
        }
        Commands::BancaJuridica(a) => banca_juridica::rodar(a)?,
        Commands::CompararTelas(a) => std::process::exit(telas::rodar(a)?),
        Commands::ProvasJuridicas(a) => {
            std::process::exit(provas_juridicas::rodar(a, cli.format == "json")?)
        }
        Commands::Honorarios(a) => std::process::exit(honorarios::rodar(a)?),
        Commands::Nfse(a) => std::process::exit(nfse::rodar(a).await?),
        Commands::Jurisprudencia(a) => {
            sair_com(jurisprudencia::buscar(a, cli.format == "json").await?)
        }
        Commands::DjenParte(a) => {
            std::process::exit(djen_parte::rodar(a, cli.format == "json").await?)
        }
        Commands::Audiencia(a) => audiencia::rodar(a, &|n| std::env::var(n).ok())?,
        Commands::Fala { action } => {
            fala::rodar(cli.format == "json", action, &|n| std::env::var(n).ok()).await?
        }
        Commands::Voz { action } => {
            voz::rodar(cli.format == "json", action, &|n| std::env::var(n).ok()).await?
        }
        Commands::Ensinar { action } => ensinar::rodar(action, &|n| std::env::var(n).ok())?,
        Commands::Exner(a) => std::process::exit(exner::rodar(a, cli.format == "json")?),
        Commands::Peca(a) => std::process::exit(peca::rodar(a, cli.format == "json")?),
        Commands::Ato(a) => std::process::exit(ato::rodar(a, cli.format == "json")?),
        Commands::Caso(a) => std::process::exit(caso::rodar(a, cli.format == "json")?),
        Commands::Autos(a) => std::process::exit(autos::rodar(a, cli.format == "json")?),
        Commands::Djen(a) => sair_com(djen::varrer(a).await?),
        Commands::Rag(a) => rag::rodar(a, cli.format == "json").await?,
        Commands::Documentos(a) => documentos::rodar(a, cli.format == "json")?,
        Commands::Login => login::login(&gateway_url).await?,
        Commands::Ganchos(a) => ganchos::rodar(a)?,
        Commands::Politicas(a) => politicas::rodar(a)?,
        Commands::Mods(a) => mods::rodar(a)?,
        Commands::Skills(a) => skills::rodar(a)?,
        Commands::Logout => login::logout()?,
        Commands::Canais { action } => canais::rodar(&client, &gateway_url, action).await?,
        Commands::Aprovacoes { action } => aprovacoes::rodar(&client, &gateway_url, action).await?,
        Commands::Sessao { action } => sessao::rodar(&client, &gateway_url, action).await?,
        Commands::Correcoes { action } => correcoes::rodar(&client, &gateway_url, action).await?,
        Commands::Agent { action } => match action {
            AgentAction::List => cmd_agent_list(&client, &gateway_url).await?,
            AgentAction::Inspect { id } => cmd_agent_inspect(&client, &gateway_url, &id).await?,
        },
        Commands::Task { action } => match action {
            TaskAction::Submit { spec_path } => {
                cmd_task_submit(&client, &gateway_url, &spec_path).await?
            }
            TaskAction::Status { id } => cmd_task_status(&client, &gateway_url, &id).await?,
            TaskAction::Cancel { id } => cmd_task_cancel(&client, &gateway_url, &id).await?,
        },
        Commands::Config { action } => match action {
            ConfigAction::Show {
                bot,
                projeto,
                conversa,
                canal,
            } => {
                let formatar = if cli.format == "json" {
                    |v: &Value| v.to_string()
                } else {
                    texto_da_configuracao
                };
                let caminho = caminho_da_configuracao(bot, projeto, conversa, canal);
                cmd_provedores(&gateway_url, &caminho, formatar).await?
            }
            ConfigAction::Padrao {
                canal,
                projeto,
                modelo,
                raciocinio,
            } => {
                let (camada, nome) = match (canal, projeto) {
                    (Some(c), _) => ("canal", c),
                    (None, Some(p)) => ("projeto", p),
                    (None, None) => ("padrao", String::new()),
                };
                let corpo = serde_json::json!({
                    "camada": camada,
                    "nome": nome,
                    "modelo": modelo,
                    "raciocinio": raciocinio,
                });
                let url = format!("{}/api/v1/configuracao", gateway_url.trim_end_matches('/'));
                let pedido = http::cliente(TEMPO_BOT)?.put(url).json(&corpo);
                mostrar_resposta(pedido, |_| "Padrão gravado.".into()).await?
            }
            ConfigAction::Validate { path } => cmd_config_validate(&path)?,
        },
        Commands::Soar { action } => match action {
            SoarAction::ListPlaybooks => cmd_soar_list_playbooks(&client, &gateway_url).await?,
            SoarAction::SubmitEvent { event_path } => {
                cmd_soar_submit_event(&client, &gateway_url, &event_path).await?
            }
        },
        Commands::Instrucoes { action } => {
            instrucoes::rodar(&gateway_url, action, cli.format == "json").await?
        }
        Commands::Bot { action } => match action {
            BotAction::Perguntar { nome, pergunta } => {
                cmd_bot_perguntar(&gateway_url, &nome, &pergunta).await?
            }
            BotAction::Executar {
                nome,
                tarefa,
                sem_esperar,
                modo,
            } => {
                executar::executar(
                    &gateway_url,
                    &nome,
                    &tarefa,
                    sem_esperar,
                    cli.format == "json",
                    modo.as_deref(),
                )
                .await?
            }
            BotAction::Modo { execucao, modo } => {
                executar::trocar_modo(&gateway_url, &execucao, &modo).await?
            }
            BotAction::Decidir {
                execucao,
                recusar,
                motivo,
            } => executar::decidir(&gateway_url, &execucao, !recusar, motivo).await?,
            BotAction::Responder { execucao, resposta } => {
                executar::responder(&gateway_url, &execucao, &resposta).await?
            }
        },
        Commands::Provedores { action } => {
            let (caminho, formatar): (String, fn(&Value) -> String) = match action {
                ProvedoresAction::Listar => ("provedores".into(), texto_dos_provedores),
                ProvedoresAction::Modelos { nome } => {
                    (format!("provedores/{nome}/modelos"), texto_dos_modelos)
                }
                ProvedoresAction::Descobrir { rede, adicionar } => {
                    return cmd_descobrir(&gateway_url, rede, adicionar).await;
                }
            };
            cmd_provedores(&gateway_url, &caminho, formatar).await?
        }
        Commands::Eval { action } => {
            avaliar::eval(&gateway_url, cli.format == "json", action).await?
        }
        Commands::Mcp(mcp::ArgsMcp {
            acao: Some(acao), ..
        }) => mcp_login::rodar(acao).await?,
        Commands::Mcp(a) => {
            let explicito = std::env::var("ZYLOS_GATEWAY_URL").is_ok_and(|v| !v.trim().is_empty())
                || std::env::args().any(|a| {
                    a == "--gateway"
                        || a.starts_with("--gateway=")
                        || a.starts_with("--gateway-url")
                });
            let token = cli.token.clone().or_else(login::token_guardado);
            mcp::mcp(a, &gateway_url, explicito, token).await?
        }
        Commands::Clonar(a) => clonar::executar(cli.format == "json", a).await?,
        Commands::Crawl(a) => rastrear::crawl(cli.format == "json", a).await?,
        Commands::Furtivo { action } => furtivo::rodar(cli.format == "json", action)?,
        Commands::Mobile(a) => mobile::mobile(cli.format == "json", a).await?,
        Commands::Rotina { action } => rotina::rotina(action).await?,
        Commands::Modelos { action } => {
            let amb = |k: &str| std::env::var(k).ok();
            match action {
                ModelosAcao::Baixar => {
                    let ps = zylos_rag::baixar_modelo_local(&amb)
                        .await
                        .map_err(anyhow::Error::msg)?;
                    for p in ps {
                        println!("Modelo pronto em {}", p.display());
                    }
                    println!("O gateway passa a usá-lo na próxima vez que subir (coleções antigas são refeitas sozinhas).");
                }
                ModelosAcao::Estado => {
                    let (l, r) = zylos_rag::modelos_locais(&amb);
                    let emb = zylos_rag::do_ambiente(&amb);
                    let reord_em_uso = zylos_rag::reordenador_do_ambiente(&amb).map(|r| r.nome());
                    let v = serde_json::json!({
                        "modelo_local": l.especificacao().nome,
                        "pasta": l.pasta(),
                        "instalado": l.presente(),
                        "em_uso": emb.nome(),
                        "reordenador": r.as_ref().map(|r| serde_json::json!({
                            "nome": r.especificacao().nome,
                            "pasta": r.pasta(),
                            "instalado": r.presente(),
                        })),
                        "reordenador_em_uso": reord_em_uso,
                    });
                    if cli.format == "json" {
                        println!("{v:#}");
                    } else {
                        println!(
                            "Modelo local {}: {} ({})\nEmbeddings em uso: {}",
                            l.especificacao().nome,
                            if l.presente() {
                                "instalado"
                            } else {
                                "não instalado — rode `zylos-cli modelos baixar`"
                            },
                            l.pasta().display(),
                            emb.nome()
                        );
                        if let Some(r) = &r {
                            println!(
                                "Reordenador {}: {} ({})\nReordenador em uso: {}",
                                r.especificacao().nome,
                                if r.presente() {
                                    "instalado"
                                } else {
                                    "não instalado — rode `zylos-cli modelos baixar`"
                                },
                                r.pasta().display(),
                                reord_em_uso.as_deref().unwrap_or("nenhum")
                            );
                        } else {
                            println!("Reordenador: desligado (ZYLOS_REORDENADOR)");
                        }
                    }
                }
            }
        }
        Commands::Custo { desde, bot } => {
            avaliar::custo(&gateway_url, cli.format == "json", &desde, bot).await?
        }
        Commands::Evidencias { action } => {
            evidencias::evidencias(&gateway_url, cli.format == "json", action).await?
        }
        Commands::Evolucao { action } => {
            evolucao::evolucao(&gateway_url, cli.format == "json", action).await?
        }
        Commands::Prs { action } => prs::rodar(action, cli.format == "json").await?,
        Commands::Pacote { action } => pacote::rodar(action, cli.format == "json")?,
        Commands::Github { action } => github_acao::rodar(&gateway_url, action).await?,
        Commands::Spec { action } => spec::rodar(action, cli.format == "json")?,
        Commands::Exportar(args) => exportar::rodar(args, cli.format == "json")?,
        Commands::Resumo { meses } => {
            resumo::rodar(&gateway_url, cli.format == "json", meses).await?
        }
        Commands::Lote { action } => lote::rodar(action, cli.format == "json")?,
        Commands::Automatizar { action } => {
            automatizar::rodar(&gateway_url, action, cli.format == "json").await?
        }
        Commands::Entrevistar {
            nome,
            descricao,
            pasta,
        } => entrevistar::rodar(&nome, &descricao, &pasta)?,
        Commands::Rastros { action } => {
            avaliar::rastros(&gateway_url, cli.format == "json", action).await?
        }
        Commands::Acordar {
            alvo,
            broadcast,
            porta,
        } => {
            let msg = acordar(&alvo, broadcast, porta).await?;
            if cli.format == "json" {
                println!("{}", serde_json::json!({"enviado": true, "alvo": alvo}));
            } else {
                println!("{msg}");
            }
        }
        Commands::Doutor {
            curar,
            economia,
            banco,
            provar,
        } => {
            doutor::doutor(
                cli.format == "json",
                curar,
                economia.as_deref(),
                banco.as_deref(),
                provar,
            )
            .await?
        }
        Commands::Desinstalar {
            sim,
            apagar_dados,
            sem_copia,
        } => desinstalar::desinstalar(sim, apagar_dados, sem_copia, cli.format == "json").await?,
        Commands::Contexto { acao } => contexto::rodar(&gateway_url, acao).await?,
        Commands::Problema {
            comando,
            erro,
            passos,
            saida,
        } => problema::rodar(
            &comando,
            &erro,
            &passos,
            saida.as_deref(),
            cli.format == "json",
        )?,
        Commands::Acp { bot } => acp::acp(&gateway_url, &bot).await?,
        Commands::Sandbox { action } => doutor::sandbox(action).await?,
        Commands::Execucao { acao } => execucao::rodar(acao, cli.format == "json")?,
        Commands::Logs { tail } => cmd_logs(&client, &gateway_url, tail).await?,
    }

    Ok(())
}

#[cfg(test)]
mod testes_gateway {
    use super::*;

    #[test]
    fn comandos_locais_nao_precisam_de_gateway() {
        assert!(!precisa_gateway(&Commands::Login));
        assert!(!precisa_gateway(&Commands::Logout));
        assert!(!precisa_gateway(&Commands::Doutor {
            curar: false,
            economia: None,
            banco: None,
            provar: false
        }));
        assert!(!precisa_gateway(&Commands::Sandbox {
            action: doutor::SandboxAcao::BaixarRuntimes
        }));
        assert!(!precisa_gateway(&Commands::Ganchos(ganchos::ArgsGanchos {
            acao: None,
            bot: None,
            projeto: None,
            json: false,
        })));
        assert!(!precisa_gateway(&Commands::Execucao {
            acao: execucao::ExecucaoAcao::Listar {
                limite: 10,
                banco: None
            }
        }));
    }

    #[test]
    fn mcp_so_liga_o_gateway_quando_e_o_servidor() {
        let comando = |args: &[&str]| Cli::parse_from(args).command.expect("comando");
        for acao in [
            &["zylos", "mcp", "verificar", "x"][..],
            &["zylos", "mcp", "pacotes"],
            &["zylos", "mcp", "listar"],
            &["zylos", "mcp", "login", "x"],
            &["zylos", "mcp", "logout", "x"],
        ] {
            assert!(!precisa_gateway(&comando(acao)), "{acao:?}");
        }
        assert!(precisa_gateway(&comando(&["zylos", "mcp"])));
    }

    #[test]
    fn eval_recuperacao_dispensa_o_gateway() {
        let comando = |acao| {
            let c = Cli::parse_from(["zylos", "eval", acao]).command;
            c.expect("comando")
        };
        assert!(!precisa_gateway(&comando("recuperacao")));
        assert!(precisa_gateway(&comando("datasets")));
    }

    #[test]
    fn comandos_remotos_precisam_de_gateway() {
        assert!(precisa_gateway(&Commands::Status));
        assert!(precisa_gateway(&Commands::Bot {
            action: BotAction::Perguntar {
                nome: "x".into(),
                pergunta: "y".into()
            }
        }));
        assert!(precisa_gateway(&Commands::Logs { tail: 20 }));
    }
}

async fn cmd_provedores(base: &str, caminho: &str, formatar: fn(&Value) -> String) -> Result<()> {
    let client = http::cliente(TEMPO_BOT)?;
    let url = format!("{}/api/v1/{}", base.trim_end_matches('/'), caminho);
    mostrar_resposta(client.get(&url), formatar).await
}

/// Manda o pedido ao gateway e mostra a resposta, ou o motivo da recusa.
async fn mostrar_resposta(
    pedido: reqwest::RequestBuilder,
    formatar: fn(&Value) -> String,
) -> Result<()> {
    let resp = pedido.falar().await?;
    let ok = resp.status().is_success();
    let txt = resp.text().await.context("resposta do gateway ilegível")?;
    match serde_json::from_str::<Value>(&txt) {
        Ok(v) if ok => println!("{}", formatar(&v)),
        _ => {
            eprintln!("{}", texto_do_bot(false, &txt).unwrap_err());
            std::process::exit(1);
        }
    }
    Ok(())
}

/// O assistente de provedores locais: procura, mostra e (com `adicionar`) grava as fichas.
/// Grava o recibo de saída antes de enviar dados da pessoa.
/// Retorna `Ok(())` se liberou, ou erro formatado se bloqueou.
fn recibo_egress(url: &str, corpo: &[u8], chave: &str) -> std::result::Result<(), String> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    let destino = Destino::de_url(TipoDestino::Web, url);
    let consentimento = Consentimento::Configuracao {
        chave: chave.into(),
    };
    recibo::registrar(&destino, corpo, consentimento)
        .map(|_| ())
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))
}

async fn cmd_descobrir(base: &str, rede: bool, adicionar: bool) -> Result<()> {
    let client = http::cliente(TEMPO_BOT)?;
    let base = base.trim_end_matches('/');
    let resp = client
        .get(format!("{base}/api/v1/provedores/descobrir?rede={rede}"))
        .falar()
        .await?;
    let ok = resp.status().is_success();
    let txt = resp.text().await.context("resposta do gateway ilegível")?;
    let v: Value = match serde_json::from_str(&txt) {
        Ok(v) if ok => v,
        _ => {
            eprintln!("{}", texto_do_bot(false, &txt).unwrap_err());
            std::process::exit(1);
        }
    };
    println!("{}", texto_dos_achados(&v));
    if let Some(maquina) = v["maquina"].as_str().filter(|m| !m.trim().is_empty()) {
        println!("\n{maquina}");
    }
    if !adicionar {
        return Ok(());
    }
    for a in v["achados"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        if a["ja_cadastrado"] == true {
            continue;
        }
        let url_provedor = format!("{base}/api/v1/provedores");
        let bytes_ficha = serde_json::to_vec(&a["ficha"]).context("falha ao serializar ficha")?;
        recibo_egress(&url_provedor, &bytes_ficha, "provedor:descobrir")
            .map_err(anyhow::Error::msg)?;
        let r = client
            .post(&url_provedor)
            .header("content-type", "application/json")
            .body(bytes_ficha)
            .falar()
            .await?;
        let nome = a["ficha"]["nome"].as_str().unwrap_or("?");
        if r.status().is_success() {
            println!("ficha {nome} gravada no provedores.toml");
        } else {
            let t = r.text().await.unwrap_or_default();
            eprintln!(
                "ficha {nome} não gravada: {}",
                texto_do_bot(false, &t).unwrap_err()
            );
        }
    }
    Ok(())
}

/// Uma linha por servidor achado: tipo, endereço, modelos e se já está cadastrado.
fn texto_dos_achados(v: &Value) -> String {
    let achados = v["achados"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if achados.is_empty() {
        return if v["rede"] == true {
            "nenhum servidor de modelo achado nesta máquina nem na rede local".into()
        } else {
            "nenhum servidor de modelo achado nesta máquina (use --rede para procurar na rede local)".into()
        };
    }
    let mut linhas = Vec::new();
    for a in achados {
        let modelos: Vec<&str> = a["modelos"]
            .as_array()
            .map(|m| m.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let estado = if a["ja_cadastrado"] == true {
            "já cadastrado".to_string()
        } else {
            format!(
                "ficha sugerida: {}",
                a["ficha"]["nome"].as_str().unwrap_or("?")
            )
        };
        linhas.push(format!(
            "{:<9} {:<34} {} modelo(s): {}  [{}]",
            a["tipo"].as_str().unwrap_or("?"),
            a["endereco"].as_str().unwrap_or("?"),
            modelos.len(),
            modelos.join(", "),
            estado
        ));
        if let Some(aviso) = a["aviso"].as_str() {
            linhas.push(format!("          aviso: {aviso}"));
        }
    }
    linhas.join("\n")
}

/// Uma linha por provedor: nome, língua, chave pronta ou o problema.
fn texto_dos_provedores(v: &Value) -> String {
    let mut linhas = Vec::new();
    for p in v["provedores"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        let estado = if p["chave_pronta"] == true && p.get("nome_chave") == Some(&Value::Null) {
            "sem chave (local)".to_string()
        } else if p["chave_pronta"] == true {
            "chave pronta".to_string()
        } else {
            format!(
                "sem chave: {}",
                p["problema_da_chave"].as_str().unwrap_or("?")
            )
        };
        linhas.push(format!(
            "{:<12} {:<20} {}",
            p["nome"].as_str().unwrap_or("?"),
            p["lingua"].as_str().unwrap_or("?"),
            estado
        ));
        if let Some(aviso) = p["aviso"].as_str() {
            linhas.push(format!("             aviso: {aviso}"));
        }
    }
    linhas.join("\n")
}

/// Um modelo por linha, com o total no fim.
fn texto_dos_modelos(v: &Value) -> String {
    let ms: Vec<&str> = v["modelos"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    format!(
        "{}\n({} modelos em {})",
        ms.join("\n"),
        ms.len(),
        v["provedor"].as_str().unwrap_or("?")
    )
}

async fn cmd_bot_perguntar(base: &str, nome: &str, pergunta: &str) -> Result<()> {
    let client = http::cliente(TEMPO_BOT)?;
    let url = format!(
        "{}/api/v1/bots/{}/perguntar",
        base.trim_end_matches('/'),
        nome
    );
    let corpo = serde_json::json!({ "pergunta": pergunta });
    let bytes = serde_json::to_vec(&corpo).context("falha ao serializar pergunta")?;
    recibo_egress(&url, &bytes, &format!("canal:bot:{nome}")).map_err(anyhow::Error::msg)?;
    let resp = client
        .post(&url)
        .header("content-type", "application/json")
        .body(bytes)
        .falar()
        .await?;
    let ok = resp.status().is_success();
    let txt = resp.text().await.context("resposta do gateway ilegível")?;
    match texto_do_bot(ok, &txt) {
        Ok(s) => println!("{s}"),
        Err(s) => {
            eprintln!("{s}");
            std::process::exit(1);
        }
    }
    Ok(())
}

/// Sucesso → o texto da resposta; erro → o `detail` do gateway (ou o texto cru).
fn texto_do_bot(ok: bool, txt: &str) -> std::result::Result<String, String> {
    let v: Option<Value> = serde_json::from_str(txt).ok();
    if ok {
        match v.as_ref().and_then(|v| v["resposta"].as_str()) {
            Some(r) => Ok(r.to_string()),
            None => Err(format!("resposta inesperada do gateway: {txt}")),
        }
    } else {
        Err(v
            .as_ref()
            .and_then(|v| v["detail"].as_str())
            .map(str::to_string)
            .unwrap_or_else(|| txt.trim().to_string()))
    }
}

// ---------------------------------------------------------------------------
// Command implementations
// ---------------------------------------------------------------------------

async fn cmd_status(client: &reqwest::Client, base: &str) -> Result<()> {
    let resp = client.get(format!("{base}/gateway/health")).falar().await?;

    if !resp.status().is_success() {
        println!("Gateway unhealthy: HTTP {}", resp.status());
        std::process::exit(1);
    }

    let body: Value = resp
        .json()
        .await
        .context("Invalid JSON from /gateway/health")?;
    print_json_or_table(&body, "gateway_health");

    // Phase 2 subsystems
    if let Ok(resp) = client
        .get(format!("{base}/api/v1/phase2/status"))
        .send()
        .await
    {
        if resp.status().is_success() {
            let subs: Value = resp.json().await.unwrap_or_default();
            print_json_or_table(&subs, "subsystems");
        }
    }

    Ok(())
}

async fn cmd_agent_list(client: &reqwest::Client, base: &str) -> Result<()> {
    let resp = client.get(format!("{base}/api/v1/agents")).falar().await?;
    if resp.status().is_success() {
        let body: Value = resp.json().await?;
        print_json_or_table(&body, "agents");
        Ok(())
    } else {
        anyhow::bail!("lista de agentes indisponível: HTTP {}", resp.status())
    }
}

async fn cmd_agent_inspect(client: &reqwest::Client, base: &str, id: &str) -> Result<()> {
    let resp = client.get(format!("{base}/api/v1/agents")).falar().await?;
    if !resp.status().is_success() {
        anyhow::bail!("lista de agentes indisponível: HTTP {}", resp.status());
    }
    let body: Value = resp.json().await?;
    match agente_por_id(&body, id) {
        Some(a) => {
            print_json_or_table(a, "agent_detail");
            Ok(())
        }
        None => anyhow::bail!("nenhum agente com id {id}"),
    }
}

/// Acha o agente na resposta de `GET /agents` (lista pura ou `{agents: [...]}`).
fn agente_por_id<'a>(body: &'a Value, id: &str) -> Option<&'a Value> {
    let lista = body
        .as_array()
        .or_else(|| body["agents"].as_array())
        .or_else(|| body["agentes"].as_array())?;
    lista
        .iter()
        .find(|a| a["id"].as_str() == Some(id) || a["name"].as_str() == Some(id))
}

async fn cmd_task_submit(client: &reqwest::Client, base: &str, spec_path: &str) -> Result<()> {
    let content = std::fs::read_to_string(spec_path)
        .with_context(|| format!("Cannot read spec file: {spec_path}"))?;

    let payload: Value = serde_json::from_str(&content)
        .or_else(|_| serde_yaml::from_str(&content))
        .context("Spec must be valid JSON or YAML")?;

    // A pergunta acontece sempre: mesmo que a spec já traga allow_partial, o
    // primeiro envio vai sem ele.
    let payload = sem_parte_valida(&payload);
    let resp = enviar_dag(client, base, &payload).await?;

    // O gateway recusa (422) um DAG com etapas que não podem rodar, sem executar
    // nada, e diz o que poderia rodar. Aqui a pessoa decide: só com "s" a parte
    // válida é reenviada; qualquer outra resposta (ou nenhuma) não executa nada.
    if resp.status() == reqwest::StatusCode::UNPROCESSABLE_ENTITY {
        let texto = resp.text().await.unwrap_or_default();
        let corpo: Value = serde_json::from_str(&texto).unwrap_or(Value::Null);
        if let Some((resumo, ha_parte_valida)) = resumo_dag_invalido(&corpo) {
            println!("{resumo}");
            // Sem tela (F60.14) vale o padrão da pergunta: não.
            if ha_parte_valida && pergunta::ha_tela() {
                print!("Executar só a parte válida? (s/N) ");
                std::io::Write::flush(&mut std::io::stdout()).ok();
                let mut linha = String::new();
                std::io::stdin().read_line(&mut linha).ok();
                if resposta_e_sim(&linha) {
                    let resp = enviar_dag(client, base, &com_parte_valida(&payload)).await?;
                    return handle_response(resp, "task submitted (parte válida)").await;
                }
            } else if ha_parte_valida {
                println!(
                    "Sem tela: não perguntei se roda só a parte válida (a resposta padrão é não)."
                );
            }
            println!("Nada foi executado.");
        } else {
            // outro 422 (ex.: spec com campo faltando): mostra o texto do gateway
            eprintln!("Error (422 Unprocessable Entity): {texto}");
        }
        std::process::exit(1);
    }

    handle_response(resp, "task submitted").await
}

async fn enviar_dag(
    client: &reqwest::Client,
    base: &str,
    payload: &Value,
) -> Result<reqwest::Response> {
    let url = format!("{base}/api/v1/orchestrate");
    let bytes = serde_json::to_vec(payload).context("falha ao serializar DAG")?;
    recibo_egress(&url, &bytes, "orquestracao:dag").map_err(anyhow::Error::msg)?;
    client
        .post(&url)
        .header("content-type", "application/json")
        .body(bytes)
        .falar()
        .await
}

/// Texto para a pessoa quando o gateway recusou o DAG por etapas inválidas, e se
/// há alguma etapa que poderia rodar. `None` se a resposta não é esse diagnóstico.
fn resumo_dag_invalido(corpo: &Value) -> Option<(String, bool)> {
    let fora = corpo.get("fora")?.as_array()?;
    let executaveis = corpo.get("executaveis")?.as_array()?;
    let mut texto = String::from("O pedido tem etapas que não podem rodar (nada foi executado):\n");
    for f in fora {
        let id = f.get("node_id").and_then(Value::as_str).unwrap_or("?");
        let motivo = f
            .get("motivo")
            .and_then(Value::as_str)
            .unwrap_or("motivo não informado");
        texto.push_str(&format!("  - {id}: {motivo}\n"));
    }
    let nomes: Vec<&str> = executaveis.iter().filter_map(Value::as_str).collect();
    if nomes.is_empty() {
        texto.push_str("Nenhuma etapa poderia rodar.");
    } else {
        texto.push_str(&format!(
            "Poderiam rodar, nesta ordem: {}",
            nomes.join(", ")
        ));
    }
    Some((texto, !nomes.is_empty()))
}

use pergunta::resposta_e_sim;

/// O mesmo pedido sem a marcação de parte válida.
fn sem_parte_valida(payload: &Value) -> Value {
    let mut p = payload.clone();
    if let Some(obj) = p.as_object_mut() {
        obj.remove("allow_partial");
    }
    p
}

/// O mesmo pedido, marcado para executar só a parte válida.
fn com_parte_valida(payload: &Value) -> Value {
    let mut p = payload.clone();
    if let Some(obj) = p.as_object_mut() {
        obj.insert("allow_partial".into(), Value::Bool(true));
    }
    p
}

async fn cmd_task_status(client: &reqwest::Client, base: &str, id: &str) -> Result<()> {
    let resp = client
        .get(format!("{base}/api/v1/execucoes/{id}"))
        .falar()
        .await?;
    if resp.status().is_success() {
        let body: Value = resp.json().await?;
        print_json_or_table(&executar::resumo_da_execucao(&body), "task_status");
        Ok(())
    } else {
        anyhow::bail!("execução {id} não encontrada: HTTP {}", resp.status())
    }
}

async fn cmd_task_cancel(client: &reqwest::Client, base: &str, id: &str) -> Result<()> {
    let resp = client
        .post(format!("{base}/api/v1/execucoes/{id}/cancelar"))
        .falar()
        .await?;
    handle_response(resp, "execução cancelada").await
}

fn caminho_da_configuracao(
    bot: Option<String>,
    projeto: Option<String>,
    conversa: Option<u64>,
    canal: Option<String>,
) -> String {
    let filtros = [
        ("bot", bot),
        ("projeto", projeto),
        ("conversa", conversa.map(|c| c.to_string())),
        ("canal", canal),
    ];
    let filtros = filtros.iter().filter_map(|(k, v)| Some((k, v.as_ref()?)));
    // Só para codificar os valores: o endereço é trocado pelo do gateway.
    let url = reqwest::Url::parse_with_params("http://zylos/", filtros);
    let consulta = url.ok().and_then(|u| u.query().map(str::to_string));
    format!("configuracao?{}", consulta.unwrap_or_default())
}

/// A resposta de `GET /api/v1/configuracao`: um bloco por bot.
fn texto_da_configuracao(v: &Value) -> String {
    let bots = v["bots"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if bots.is_empty() {
        return "Nenhum bot instalado.".into();
    }
    bots.iter()
        .map(|b| {
            let nome = b["nome"].as_str().unwrap_or("?");
            let corpo = match b["problema"].as_str() {
                Some(p) => format!("problema: {p}"),
                None => b["texto"].as_str().unwrap_or("?").to_string(),
            };
            format!("{nome}\n  {}", corpo.replace('\n', "\n  "))
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn cmd_config_validate(path: &str) -> Result<()> {
    let content =
        std::fs::read_to_string(path).with_context(|| format!("Cannot read config: {path}"))?;

    if let Ok(val) = toml::from_str::<Value>(&content) {
        if val.is_object() || val.is_array() {
            println!("Valid TOML configuration");
            return Ok(());
        }
    }
    if let Ok(val) = serde_json::from_str::<Value>(&content) {
        if val.is_object() || val.is_array() {
            println!("Valid JSON configuration");
            return Ok(());
        }
    }
    if let Ok(val) = serde_yaml::from_str::<Value>(&content) {
        if val.is_object() || val.is_array() {
            println!("Valid YAML configuration");
            return Ok(());
        }
    }
    anyhow::bail!("File is not valid TOML, JSON, or YAML configuration");
}

async fn cmd_soar_list_playbooks(client: &reqwest::Client, base: &str) -> Result<()> {
    let resp = client
        .get(format!("{base}/api/v1/soar/playbooks"))
        .falar()
        .await?;

    if resp.status().is_success() {
        let body: Value = resp.json().await?;
        print_json_or_table(&body, "soar_playbooks");
    } else {
        println!("SOAR playbooks unavailable: HTTP {}", resp.status());
    }
    Ok(())
}

async fn cmd_soar_submit_event(
    client: &reqwest::Client,
    base: &str,
    event_path: &str,
) -> Result<()> {
    let content = std::fs::read_to_string(event_path)
        .with_context(|| format!("Cannot read event file: {event_path}"))?;

    let payload: Value = serde_json::from_str(&content)
        .or_else(|_| serde_yaml::from_str(&content))
        .context("Event must be valid JSON or YAML")?;

    let url = format!("{base}/api/v1/soar/events");
    let bytes = serde_json::to_vec(&payload).context("falha ao serializar evento SOAR")?;
    recibo_egress(&url, &bytes, "integracao:soar:evento").map_err(anyhow::Error::msg)?;
    let resp = client
        .post(&url)
        .header("content-type", "application/json")
        .body(bytes)
        .falar()
        .await?;

    handle_response(resp, "soar event submitted").await
}

async fn cmd_logs(_client: &reqwest::Client, base: &str, tail: usize) -> Result<()> {
    // Sem tempo-limite: o fluxo fica aberto enquanto houver eventos.
    let client = http::cliente(std::time::Duration::from_secs(60 * 60 * 24))?;
    let mut resp = client
        .get(format!("{base}/api/v1/events"))
        .header("accept", "text/event-stream")
        .falar()
        .await?;
    if !resp.status().is_success() {
        anyhow::bail!("fluxo de eventos indisponível: HTTP {}", resp.status());
    }
    let mut leitor = executar::LeitorSse::default();
    let mut vistos = 0usize;
    loop {
        let pedaco = match resp.chunk().await {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(e) => {
                eprintln!("o fluxo de eventos caiu: {e}");
                break;
            }
        };
        for dado in leitor.empurrar(&pedaco) {
            println!("{dado}");
            vistos += 1;
            if tail > 0 && vistos >= tail {
                return Ok(());
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

async fn handle_response(resp: reqwest::Response, success_msg: &str) -> Result<()> {
    if resp.status().is_success() {
        let body: Value = resp.json().await.unwrap_or(Value::Null);
        if body.is_null() {
            println!("{success_msg}");
        } else {
            print_json_or_table(&body, success_msg);
        }
    } else {
        let status = resp.status();
        let codigo = resp
            .headers()
            .get(zylos_contrato::erros::CABECALHO_CODIGO)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let text = resp.text().await.unwrap_or_default();
        eprintln!(
            "{}",
            explicar_erro(status.as_u16(), codigo.as_deref(), &text)
        );
        std::process::exit(1);
    }
    Ok(())
}

/// F60.12: a linha de erro do CLI com o código fixo do contrato e se dá para tentar de novo.
/// Usa o código que o gateway mandou; gateway antigo, sem ele, cai no código do status.
fn explicar_erro(status: u16, codigo: Option<&str>, texto: &str) -> String {
    use zylos_contrato::erros::Codigo;
    let c = codigo
        .and_then(Codigo::do_nome)
        .unwrap_or_else(|| Codigo::do_status_http(status));
    let tentar = if c.tentar_de_novo() {
        "pode tentar de novo"
    } else {
        "não adianta repetir igual"
    };
    format!("Error ({status}) [{}; {tentar}]: {texto}", c.nome())
}

fn print_json_or_table(value: &Value, label: &str) {
    match serde_json::to_string_pretty(value) {
        Ok(json) => println!("{json}"),
        Err(_) => println!("{label}: {value:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Aceite de 23/12 (F39.39): o comando só mostrava nome, situação e versão do serviço.
    #[test]
    fn config_show_diz_de_onde_veio_cada_valor() {
        assert_eq!(
            caminho_da_configuracao(None, None, None, None),
            "configuracao?"
        );
        assert_eq!(
            caminho_da_configuracao(None, Some("a&b".into()), Some(3), None),
            "configuracao?projeto=a%26b&conversa=3"
        );
        let v = serde_json::json!({"bots": [
            {"nome": "ana", "texto": "modelo: p/m — do bot (bot.toml) (por bot ana)\nrápido: (nenhum definido)"},
            {"nome": "bia", "problema": "bot.toml ilegível"}
        ]});
        assert_eq!(
            texto_da_configuracao(&v),
            "ana\n  modelo: p/m — do bot (bot.toml) (por bot ana)\n  rápido: (nenhum definido)\n\nbia\n  problema: bot.toml ilegível"
        );
    }

    #[test]
    fn erro_mostra_codigo_fixo_e_se_da_para_repetir() {
        let l = explicar_erro(429, None, "devagar");
        assert_eq!(
            l,
            "Error (429) [limite_de_uso; pode tentar de novo]: devagar"
        );
        let l = explicar_erro(400, Some("conflito"), "x");
        assert!(l.contains("[conflito; não adianta repetir igual]"), "{l}");
    }

    #[test]
    fn resumo_lista_o_que_fica_fora_e_o_que_poderia_rodar() {
        let corpo = serde_json::json!({
            "executaveis": ["a", "b"],
            "fora": [{"node_id": "x", "motivo": "depende de etapa inexistente: nao-existe"}]
        });
        let (texto, ha_parte) = resumo_dag_invalido(&corpo).unwrap();
        assert!(ha_parte);
        assert!(
            texto.contains("x: depende de etapa inexistente: nao-existe"),
            "{texto}"
        );
        assert!(texto.contains("nesta ordem: a, b"), "{texto}");
    }

    #[test]
    fn resumo_sem_nada_executavel_nao_oferece_parte_valida() {
        let corpo =
            serde_json::json!({"executaveis": [], "fora": [{"node_id": "x", "motivo": "ciclo"}]});
        let (texto, ha_parte) = resumo_dag_invalido(&corpo).unwrap();
        assert!(!ha_parte);
        assert!(texto.contains("Nenhuma etapa poderia rodar"));
    }

    #[test]
    fn resposta_que_nao_e_o_diagnostico_nao_vira_resumo() {
        assert!(resumo_dag_invalido(&serde_json::json!({"error": "outro"})).is_none());
        assert!(resumo_dag_invalido(&Value::Null).is_none());
    }

    #[test]
    fn so_sim_explicito_confirma() {
        for s in ["s", "S", "sim", " Sim \n", "y", "yes"] {
            assert!(resposta_e_sim(s), "devia confirmar: {s:?}");
        }
        for n in ["", "\n", "n", "nao", "não", "talvez", "ss"] {
            assert!(!resposta_e_sim(n), "nao devia confirmar: {n:?}");
        }
    }

    #[test]
    fn primeiro_envio_nunca_leva_a_marcacao_da_spec() {
        let spec = serde_json::json!({"label": "x", "nodes": [1], "allow_partial": true});
        let p = sem_parte_valida(&spec);
        assert!(p.get("allow_partial").is_none());
        assert_eq!(p["label"], "x");
        assert_eq!(p["nodes"], spec["nodes"]);
    }

    #[test]
    fn erro_422_em_texto_puro_nao_vira_diagnostico() {
        // o axum responde texto puro para JSON malformado; não pode virar "null"
        let texto = "Failed to deserialize the JSON body: missing field `action`";
        let corpo: Value = serde_json::from_str(texto).unwrap_or(Value::Null);
        assert!(resumo_dag_invalido(&corpo).is_none());
    }

    #[test]
    fn parte_valida_marca_o_pedido_sem_mudar_o_resto() {
        let p = serde_json::json!({"label": "x", "nodes": [1]});
        let q = com_parte_valida(&p);
        assert_eq!(q["allow_partial"], true);
        assert_eq!(q["label"], "x");
        assert_eq!(q["nodes"], p["nodes"]);
    }

    #[test]
    fn cli_parses_status() {
        let cli = Cli::try_parse_from(["zylos", "status"]).unwrap();
        assert!(matches!(cli.command.unwrap(), Commands::Status));
    }

    #[test]
    fn cli_sem_tela() {
        let cli = Cli::try_parse_from([
            "zylos",
            "-p",
            "rode os testes",
            "--bot",
            "dev",
            "--saida",
            "json",
            "--max-usd",
            "0.5",
        ])
        .unwrap();
        assert!(cli.command.is_none());
        assert_eq!(cli.pedido.as_deref(), Some("rode os testes"));
        assert_eq!(cli.saida, sem_tela::Saida::Json);
        assert_eq!(cli.max_usd, Some(0.5));
        // As opções do modo sem tela não pegam as de mesmo nome dos subcomandos.
        let cli = Cli::try_parse_from([
            "zylos", "bot", "executar", "dev", "tarefa", "--modo", "plano",
        ])
        .unwrap();
        assert!(cli.modo.is_none());
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Bot { action: BotAction::Executar { modo: Some(m), .. } } if m == "plano"
        ));
    }

    #[test]
    fn cli_parses_bot_perguntar() {
        let cli = Cli::try_parse_from(["zylos", "bot", "perguntar", "vigia", "tudo bem?"]).unwrap();
        if let Commands::Bot {
            action: BotAction::Perguntar { nome, pergunta },
        } = cli.command.unwrap()
        {
            assert_eq!(nome, "vigia");
            assert_eq!(pergunta, "tudo bem?");
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn cli_parses_provedores() {
        let cli = Cli::try_parse_from(["zylos", "provedores", "listar"]).unwrap();
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Provedores {
                action: ProvedoresAction::Listar
            }
        ));
        let cli = Cli::try_parse_from(["zylos", "provedores", "modelos", "groq"]).unwrap();
        assert!(
            matches!(cli.command.unwrap(), Commands::Provedores { action: ProvedoresAction::Modelos { nome } } if nome == "groq")
        );
    }

    #[test]
    fn texto_de_provedores_e_modelos() {
        let v = serde_json::json!({"provedores": [
            {"nome": "groq", "lingua": "openai_chat", "chave_pronta": true},
            {"nome": "openai-api", "lingua": "openai_chat", "chave_pronta": false, "problema_da_chave": "OPENAI_API_KEY não está"}
        ]});
        let t = texto_dos_provedores(&v);
        assert!(t.lines().next().unwrap().contains("chave pronta"));
        assert!(t
            .lines()
            .nth(1)
            .unwrap()
            .contains("sem chave: OPENAI_API_KEY não está"));
        let m = texto_dos_modelos(&serde_json::json!({"provedor": "groq", "modelos": ["a", "b"]}));
        assert_eq!(m, "a\nb\n(2 modelos em groq)");
    }

    #[test]
    fn texto_de_provedor_local_e_achados() {
        let v = serde_json::json!({"provedores": [
            {"nome": "sala", "lingua": "openai_chat", "chave_pronta": true, "nome_chave": null,
             "aviso": "tráfego sem criptografia na sua rede"}
        ]});
        let t = texto_dos_provedores(&v);
        assert!(
            t.contains("sem chave (local)") && t.contains("aviso: tráfego"),
            "{t}"
        );
        let a = serde_json::json!({"rede": true, "achados": [
            {"tipo": "ollama", "endereco": "http://192.168.0.10:11434/v1", "modelos": ["llama3.2"],
             "ja_cadastrado": false, "ficha": {"nome": "ollama-192-168-0-10"}, "aviso": "sem criptografia"}
        ]});
        let t = texto_dos_achados(&a);
        assert!(
            t.contains("ollama-192-168-0-10") && t.contains("llama3.2") && t.contains("aviso"),
            "{t}"
        );
        assert!(
            texto_dos_achados(&serde_json::json!({"rede": false, "achados": []}))
                .contains("--rede")
        );
        let cli =
            Cli::try_parse_from(["zylos", "provedores", "descobrir", "--rede", "--adicionar"])
                .unwrap();
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Provedores {
                action: ProvedoresAction::Descobrir {
                    rede: true,
                    adicionar: true
                }
            }
        ));
    }

    #[test]
    fn bot_espera_mais_que_o_gateway() {
        assert!(
            TEMPO_BOT.as_secs() > 120,
            "a CLI não pode cortar antes do 504 do gateway"
        );
    }

    #[test]
    fn texto_do_bot_sucesso_e_erros() {
        assert_eq!(
            texto_do_bot(true, r#"{"resposta":"olá","bot":"v"}"#),
            Ok("olá".to_string())
        );
        assert!(texto_do_bot(true, "{}").is_err());
        assert_eq!(
            texto_do_bot(
                false,
                r#"{"status":424,"detail":"GROQ_API_KEY não está no arquivo"}"#
            ),
            Err("GROQ_API_KEY não está no arquivo".to_string())
        );
        assert_eq!(
            texto_do_bot(false, "Failed to parse the request body\n"),
            Err("Failed to parse the request body".to_string())
        );
    }

    #[test]
    fn cli_parses_agent_list() {
        let cli = Cli::try_parse_from(["zylos", "agent", "list"]).unwrap();
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Agent {
                action: AgentAction::List
            }
        ));
    }

    #[test]
    fn cli_parses_task_submit() {
        let cli = Cli::try_parse_from(["zylos", "task", "submit", "spec.yaml"]).unwrap();
        if let Commands::Task {
            action: TaskAction::Submit { spec_path },
        } = cli.command.unwrap()
        {
            assert_eq!(spec_path, "spec.yaml");
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn cli_parses_bot_executar_decidir_responder_e_token() {
        let cli = Cli::try_parse_from([
            "zylos",
            "--token",
            "t1",
            "bot",
            "executar",
            "calc",
            "conta",
            "--sem-esperar",
        ])
        .unwrap();
        assert_eq!(cli.token.as_deref(), Some("t1"));
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Bot {
                action: BotAction::Executar {
                    sem_esperar: true,
                    ..
                }
            }
        ));
        let cli = Cli::try_parse_from([
            "zylos",
            "bot",
            "decidir",
            "e1",
            "--recusar",
            "--motivo",
            "não",
        ])
        .unwrap();
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Bot {
                action: BotAction::Decidir { recusar: true, .. }
            }
        ));
        let cli = Cli::try_parse_from(["zylos", "bot", "responder", "e1", "azul"]).unwrap();
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Bot {
                action: BotAction::Responder { .. }
            }
        ));
        // Comandos sem rota no gateway saíram.
        assert!(Cli::try_parse_from(["zylos", "agent", "start", "x"]).is_err());
    }

    #[test]
    fn agente_por_id_acha_em_lista_ou_objeto() {
        let lista = serde_json::json!([{"id": "a1", "name": "x"}, {"id": "a2"}]);
        assert_eq!(agente_por_id(&lista, "a2").unwrap()["id"], "a2");
        assert_eq!(agente_por_id(&lista, "x").unwrap()["id"], "a1");
        let obj = serde_json::json!({"agents": [{"id": "b"}]});
        assert!(agente_por_id(&obj, "b").is_some());
        assert!(agente_por_id(&obj, "c").is_none());
    }

    #[test]
    fn cli_parses_logs_tail() {
        let cli = Cli::try_parse_from(["zylos", "logs", "--tail", "100"]).unwrap();
        if let Commands::Logs { tail } = cli.command.unwrap() {
            assert_eq!(tail, 100);
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn cli_default_gateway() {
        // Sem --gateway-url fica vazio e o endereço vem do gateway.json do serviço (F20.7),
        // senão de http://localhost:3000 (ver servico::resolver_gateway).
        if std::env::var_os("ZYLOS_GATEWAY_URL").is_none() {
            let cli = Cli::try_parse_from(["zylos", "status"]).unwrap();
            assert_eq!(cli.gateway_url, None);
        }
    }

    #[test]
    fn cli_servico_estado_json() {
        let cli = Cli::try_parse_from(["zylos", "servico", "estado", "--json"]).unwrap();
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Servico {
                action: servico::ServicoAcao::Estado { json: true }
            }
        ));
    }

    #[test]
    fn cli_custom_gateway() {
        let cli =
            Cli::try_parse_from(["zylos", "--gateway-url", "http://gw:8080", "status"]).unwrap();
        assert_eq!(cli.gateway_url.as_deref(), Some("http://gw:8080"));
    }

    #[test]
    fn config_validate_valid_json() {
        let tmp = std::env::temp_dir().join("zylos_cli_test.json");
        std::fs::write(&tmp, r#"{"key": "value"}"#).unwrap();
        assert!(cmd_config_validate(tmp.to_str().unwrap()).is_ok());
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn cli_parses_soar_list() {
        let cli = Cli::try_parse_from(["zylos", "soar", "list-playbooks"]).unwrap();
        assert!(matches!(
            cli.command.unwrap(),
            Commands::Soar {
                action: SoarAction::ListPlaybooks
            }
        ));
    }

    /// Defeito 247: a ajuda falava do modelo leve, de 135 MB, e o comando baixava seis vezes mais.
    #[test]
    fn ajuda_de_modelos_baixar_diz_o_tamanho_certo() {
        use zylos_rag::embeddings_onnx::{E5_LARGE, E5_SMALL, JINA_V2};
        let padrao = [
            E5_LARGE.onnx,
            E5_LARGE.tokenizador,
            JINA_V2.onnx,
            JINA_V2.tokenizador,
        ];
        let leve = [E5_SMALL.onnx, E5_SMALL.tokenizador];
        let mut cli = <Cli as clap::CommandFactory>::command();
        let baixar = cli
            .find_subcommand_mut("modelos")
            .and_then(|m| m.find_subcommand_mut("baixar"))
            .unwrap();
        let ajuda = baixar.render_long_help().to_string();
        for arquivos in [&padrao[..], &leve[..]] {
            let bytes: u64 = arquivos.iter().map(|a| a.bytes).sum();
            let tamanho = format!("~{} MB", bytes / 1_000_000);
            assert!(ajuda.contains(&tamanho), "{tamanho}: {ajuda}");
        }
    }

    #[test]
    fn cli_parses_soar_submit() {
        let cli = Cli::try_parse_from(["zylos", "soar", "submit-event", "event.json"]).unwrap();
        if let Commands::Soar {
            action: SoarAction::SubmitEvent { event_path },
        } = cli.command.unwrap()
        {
            assert_eq!(event_path, "event.json");
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn config_validate_invalid() {
        let tmp = std::env::temp_dir().join("zylos_cli_bad.txt");
        std::fs::write(&tmp, "not valid anything {{{").unwrap();
        assert!(cmd_config_validate(tmp.to_str().unwrap()).is_err());
        let _ = std::fs::remove_file(&tmp);
    }
}
