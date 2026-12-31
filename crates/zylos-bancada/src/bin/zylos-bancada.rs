//! Comando de linha da bancada: medir, comparar e planejar, e as travas do treino (F84).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use zylos_bancada::alarme::Limites;
use zylos_bancada::alarme_lote;
use zylos_bancada::aprendizado::{
    julgar_aprendizado, ler_vereditos, para_o_juiz, prova_das_correcoes,
};
use zylos_bancada::aula;
use zylos_bancada::autos::Autos;
use zylos_bancada::boletim::{Boletim, Versao, LIMITE_DE_QUEDA};
use zylos_bancada::captura::{capturar, Captura, Pedido};
use zylos_bancada::conversa_qwen4::Trecho;
use zylos_bancada::corpus::{ler_corpus, Tarefa};
use zylos_bancada::correcoes::{aulas_em_jsonl, ler_respostas, Caderno, Plano, Resposta};
use zylos_bancada::freio::{impressao_do_treino, Decisao, Freio, Receita};
use zylos_bancada::margem::{julgar_ganho, medir_margem, Margem};
use zylos_bancada::medicao::{Alvo, Ligacao, Medida};
use zylos_bancada::prova::{corrigir, impressao_do_corpus, Condicoes, Correcao};
use zylos_bancada::rascunho::{self, Variacao};
use zylos_bancada::relatorio::resumir;
use zylos_bancada::segredo;
use zylos_bancada::troca::Vitrine;

#[derive(Parser)]
#[command(name = "zylos-bancada", version, about = "Bancada de medição do zylos")]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Mede alvos contra o corpus e grava cada medida em JSONL
    Medir(ArgsMedir),
    /// Resume um arquivo JSONL em markdown
    Resumir {
        #[arg(long)]
        entrada: PathBuf,
    },
    /// Compara dois arquivos JSONL
    Comparar {
        #[arg(long)]
        a: PathBuf,
        #[arg(long)]
        b: PathBuf,
    },
    /// Mede quanto o servidor relê na 2ª pergunta da conversa (cenários A a E)
    SegundaPergunta(ArgsSegunda),
    /// Planeja camadas e cabeças de KV a partir de JSON
    Planejar {
        #[arg(long)]
        modelo_json: PathBuf,
        #[arg(long)]
        maquina_json: PathBuf,
        #[arg(long)]
        contexto: u32,
        #[arg(long, default_value_t = 16.0)]
        bits_kv: f64,
    },
    /// Inventa autos longos, cheios de números, para conferir a memória da conversa (68.9)
    Autos {
        #[arg(long, default_value_t = 2026)]
        semente: u64,
        /// Cada evento tem uns 80 tokens
        #[arg(long)]
        eventos: usize,
        /// Perguntas de cada tipo: valor, data, processo e transcrição
        #[arg(long, default_value_t = 10)]
        perguntas: usize,
        /// Só os autos, para o llama-perplexity
        #[arg(long)]
        texto: PathBuf,
        /// Corpus para `medir` e `capturar`
        #[arg(long)]
        corpus: PathBuf,
    },
    /// Confere os exemplos de treino e recusa o lote ruim (84.1)
    ConferirAula {
        /// Exemplos em JSONL: messages, text ou prompt/chosen/rejected
        #[arg(long)]
        aulas: PathBuf,
        /// Corpus da prova: nenhuma pergunta dele pode estar na aula
        #[arg(long)]
        prova: PathBuf,
        /// tokenizer.json do modelo
        #[arg(long)]
        tokenizador: PathBuf,
        /// Tamanho máximo de um exemplo no treino
        #[arg(long)]
        limite_tokens: usize,
    },
    /// Compara uma versão com a melhor nota de cada matéria e a registra se passar (84.2)
    Boletim {
        #[arg(long)]
        arquivo: PathBuf,
        #[arg(long)]
        rotulo: String,
        #[arg(long)]
        medidas: PathBuf,
        #[arg(long, default_value_t = LIMITE_DE_QUEDA)]
        limite: f64,
        #[command(flatten)]
        condicoes: ArgsCondicoes,
    },
    /// Mede quanto a nota varia repetindo a prova no mesmo modelo (84.3)
    Margem {
        /// Um arquivo por repetição, cada um medido com outra --semente
        #[arg(long = "repeticao", required = true)]
        repeticoes: Vec<PathBuf>,
        #[arg(long)]
        saida: PathBuf,
        #[command(flatten)]
        condicoes: ArgsCondicoes,
    },
    /// Diz se o ganho de uma versão é maior que a margem de erro (84.3)
    Ganho {
        #[arg(long)]
        margem: PathBuf,
        #[arg(long)]
        medidas: PathBuf,
        #[command(flatten)]
        condicoes: ArgsCondicoes,
    },
    /// Transforma correções em aula, com uma parte guardada para prova (84.4)
    #[command(subcommand)]
    Correcoes(ComandoCorrecoes),
    /// Descobre se o treino decorou frases que só apareceram uma vez (84.5)
    #[command(subcommand)]
    Segredo(ComandoSegredo),
    /// Segura o treino que falha sempre do mesmo jeito (84.6)
    #[command(subcommand)]
    Freio(ComandoFreio),
    /// Mostra e troca a versão do modelo que está valendo (84.6)
    #[command(subcommand)]
    Versao(ComandoVersao),
    /// Guarda as respostas do modelo palavra por palavra e confere se cada conversa começa limpa (81.2, 81.3)
    Capturar(ArgsCapturar),
    /// Compara duas capturas: diz se a mudança no motor piorou o modelo (81.2)
    Alarme {
        #[arg(long)]
        antes: PathBuf,
        #[arg(long)]
        depois: PathBuf,
    },
    /// Rascunho rápido: se piorou e se vale ligá-lo (81.5)
    #[command(subcommand)]
    Rascunho(ComandoRascunho),
}

#[derive(clap::Args)]
struct ArgsCapturar {
    #[arg(long)]
    endereco: String,
    #[arg(long)]
    modelo: String,
    /// Nome da variável de ambiente com a chave (nunca a chave em si)
    #[arg(long)]
    chave_env: Option<String>,
    #[arg(long)]
    corpus: PathBuf,
    /// Nome desta versão do motor ou do modelo
    #[arg(long)]
    rotulo: String,
    #[arg(long, default_value = "0")]
    enchimentos: String,
    /// Repetições sem a lista de palavras prováveis, que medem a velocidade
    #[arg(long, default_value_t = 3)]
    rodadas: u32,
    #[arg(long, default_value_t = 128)]
    max_palavras: u32,
    #[arg(long)]
    limite: Option<usize>,
    /// Deixa o servidor reaproveitar o começo da conversa, como no uso de verdade
    #[arg(long)]
    com_cache: bool,
    /// Número do processo do servidor, para medir a memória
    #[arg(long)]
    pid: Option<u32>,
    #[arg(long)]
    saida: PathBuf,
}

#[derive(Subcommand)]
enum ComandoRascunho {
    /// Mede a variação normal entre capturas de versões equivalentes
    Variacao {
        #[arg(long = "captura", required = true)]
        capturas: Vec<PathBuf>,
        #[arg(long)]
        saida: PathBuf,
    },
    /// Diz se a fração aproveitada caiu mais que a variação normal
    Conferir {
        #[arg(long)]
        antes: PathBuf,
        #[arg(long)]
        depois: PathBuf,
        /// Arquivo gravado por `rascunho variacao`
        #[arg(long)]
        variacao: Option<PathBuf>,
    },
    /// Diz se vale ligar o rascunho, pela velocidade, em cada tamanho de contexto
    Ligar {
        #[arg(long)]
        sem: PathBuf,
        #[arg(long)]
        com: PathBuf,
    },
}

#[derive(Subcommand)]
enum ComandoCorrecoes {
    /// Abre a rodada (ou repete a que está aberta) e grava as aulas e a prova dela
    Planejar {
        #[command(flatten)]
        rodada: ArgsRodada,
        /// Onde gravar as aulas, em JSONL
        #[arg(long)]
        aulas: PathBuf,
        /// Onde gravar a prova, um corpus para o comando `medir`
        #[arg(long)]
        prova: PathBuf,
    },
    /// Diz se a versão nova aprendeu a ideia das correções ou só decorou
    Julgar {
        #[command(flatten)]
        medidas: ArgsMedidas,
        /// JSONL com o que o juiz disse de cada resposta: `{"id": "...", "acertou": true}`
        #[arg(long)]
        vereditos: Option<PathBuf>,
    },
    /// Junta as respostas das duas versões, sem dizer qual é qual, para outro modelo julgar
    ParaOJuiz {
        #[command(flatten)]
        medidas: ArgsMedidas,
        #[arg(long)]
        saida: PathBuf,
    },
    /// Encerra a rodada depois de decidir se a versão nova fica
    Fechar {
        #[arg(long)]
        caderno: PathBuf,
        #[arg(long, value_enum)]
        versao: Destino,
    },
}

#[derive(Clone, Copy, PartialEq, clap::ValueEnum)]
enum Destino {
    /// As aulas da rodada contam como aprendidas
    Aprovada,
    /// As aulas voltam na próxima rodada
    Recusada,
}

#[derive(clap::Args)]
struct ArgsRodada {
    /// Respostas do modelo com as correções das pessoas, em JSONL
    #[arg(long)]
    respostas: PathBuf,
    /// Memória das rodadas: o que já foi guardado e aprendido
    #[arg(long)]
    caderno: PathBuf,
}

impl ArgsRodada {
    fn abrir(&self) -> Result<(Vec<Resposta>, Caderno), String> {
        let respostas = ler_respostas(&ler_arquivo(&self.respostas)?)?;
        Ok((respostas, Caderno::abrir(&self.caderno)?))
    }
}

#[derive(clap::Args)]
struct ArgsMedidas {
    #[command(flatten)]
    rodada: ArgsRodada,
    /// Medidas do modelo de antes do treino, na prova da rodada
    #[arg(long)]
    antes: PathBuf,
    /// Medidas do modelo treinado, na mesma prova
    #[arg(long)]
    depois: PathBuf,
}

struct RodadaMedida {
    respostas: Vec<Resposta>,
    plano: Plano,
    antes: Vec<Medida>,
    depois: Vec<Medida>,
}

impl ArgsMedidas {
    fn abrir(&self) -> Result<RodadaMedida, String> {
        let (respostas, caderno) = self.rodada.abrir()?;
        let aberta = caderno
            .aberta
            .ok_or("não há rodada aberta: rode `correcoes planejar` antes")?;
        let ler = |caminho: &Path| ler_medidas(&ler_arquivo(caminho)?);
        Ok(RodadaMedida {
            respostas,
            plano: aberta.plano,
            antes: ler(&self.antes)?,
            depois: ler(&self.depois)?,
        })
    }
}

#[derive(Subcommand)]
enum ComandoSegredo {
    /// Espalha frases inventadas entre as aulas, antes do treino
    Espalhar {
        #[arg(long)]
        semente: u64,
        #[arg(long, default_value_t = 16)]
        plantadas: usize,
        /// Frases do mesmo tipo que ficam fora do treino, para comparar
        #[arg(long, default_value_t = 1000)]
        de_fora: usize,
        #[arg(long)]
        aulas: PathBuf,
        /// Aulas com as frases espalhadas
        #[arg(long)]
        saida: PathBuf,
        #[arg(long)]
        gabarito: PathBuf,
        /// Frases cuja perda o modelo treinado vai medir
        #[arg(long)]
        perguntas: PathBuf,
    },
    /// Recusa a versão que decorou as frases
    Conferir {
        #[arg(long)]
        gabarito: PathBuf,
        /// Uma linha {"id": "p1", "perda": 3.2} por frase
        #[arg(long)]
        perdas: PathBuf,
    },
}

#[derive(Subcommand)]
enum ComandoFreio {
    /// Diz se este treino pode começar agora
    Consultar(ArgsTreino),
    /// Anota que este treino falhou
    Falhou {
        #[command(flatten)]
        treino: ArgsTreino,
        #[arg(long)]
        motivo: String,
    },
    /// Anota que este treino terminou bem
    DeuCerto(ArgsTreino),
    /// Libera na mão um treino parado
    Soltar {
        #[arg(long)]
        estado: PathBuf,
    },
}

#[derive(clap::Args)]
struct ArgsTreino {
    /// Arquivo com a última falha
    #[arg(long)]
    estado: PathBuf,
    #[arg(long)]
    modelo_base: String,
    #[arg(long)]
    metodo: String,
    /// Ajustes do treino, num texto só
    #[arg(long)]
    ajustes: String,
    #[arg(long, required = true)]
    dados: Vec<PathBuf>,
}

impl ArgsTreino {
    fn abrir(&self) -> Result<(String, Freio), String> {
        let receita = Receita {
            modelo_base: self.modelo_base.clone(),
            metodo: self.metodo.clone(),
            ajustes: self.ajustes.clone(),
        };
        let dados: Vec<&Path> = self.dados.iter().map(PathBuf::as_path).collect();
        Ok((
            impressao_do_treino(&receita, &dados)?,
            Freio::abrir(&self.estado)?,
        ))
    }
}

#[derive(Subcommand)]
enum ComandoVersao {
    /// Mostra a versão que está valendo e conserta uma troca interrompida
    Mostrar {
        #[arg(long)]
        pasta: PathBuf,
    },
    /// Põe uma versão nova para valer
    Promover {
        #[arg(long)]
        pasta: PathBuf,
        #[arg(long)]
        rotulo: String,
    },
    /// Volta para a versão que valia antes
    Voltar {
        #[arg(long)]
        pasta: PathBuf,
    },
}

/// Como o modelo foi carregado na medição; notas de condições diferentes não se comparam.
#[derive(clap::Args)]
struct ArgsCondicoes {
    #[arg(long)]
    corpus: PathBuf,
    /// Precisão das contas, por exemplo bf16
    #[arg(long)]
    precisao: String,
    /// Compressão dos pesos, por exemplo Q4_K_M ou nenhuma
    #[arg(long)]
    compressao: String,
    /// Modo de pensar: off, low, high ou xhigh
    #[arg(long)]
    pensar: String,
}

impl ArgsCondicoes {
    fn ler_corpus(&self) -> Result<Vec<Tarefa>, String> {
        ler_corpus(&ler_arquivo(&self.corpus)?)
    }

    fn montar(&self, corpus: &[Tarefa], temperatura: f64) -> Result<Condicoes, String> {
        Ok(Condicoes {
            precisao: self.precisao.clone(),
            compressao: self.compressao.clone(),
            pensar: self.pensar.clone(),
            temperatura,
            prova: impressao_do_corpus(corpus)?,
        })
    }

    /// Nota de um arquivo de medidas e as condições em que ela foi tirada.
    fn corrigir(&self, medidas: &Path) -> Result<(Correcao, Condicoes), String> {
        let corpus = self.ler_corpus()?;
        let correcao = corrigir_arquivo(medidas, &corpus)?;
        let condicoes = self.montar(&corpus, correcao.temperatura)?;
        Ok((correcao, condicoes))
    }
}

fn ler_arquivo(caminho: &Path) -> Result<String, String> {
    std::fs::read_to_string(caminho)
        .map_err(|e| format!("não li o arquivo {}: {e}", caminho.display()))
}

fn corrigir_arquivo(medidas: &Path, corpus: &[Tarefa]) -> Result<Correcao, String> {
    corrigir(&ler_medidas(&ler_arquivo(medidas)?)?, corpus)
        .map_err(|e| format!("{}: {e}", medidas.display()))
}

/// Converte texto JSONL (uma Medida por linha) em lista.
fn ler_medidas(texto: &str) -> Result<Vec<Medida>, String> {
    let mut medidas = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let medida: Medida =
            serde_json::from_str(linha).map_err(|e| format!("linha {}: {e}", n + 1))?;
        medidas.push(medida);
    }
    Ok(medidas)
}

/// Converte "0, 2000, 8000" em lista de números; aceita lista vazia como erro.
fn lista_usize(texto: &str) -> Result<Vec<usize>, String> {
    let mut saida = Vec::new();
    for parte in texto.split(',') {
        let parte = parte.trim();
        if parte.is_empty() {
            continue;
        }
        let n: usize = parte
            .parse()
            .map_err(|_| format!("número inválido: {parte}"))?;
        saida.push(n);
    }
    if saida.is_empty() {
        return Err("lista vazia".to_string());
    }
    Ok(saida)
}

#[derive(clap::Args)]
struct ArgsMedir {
    #[arg(long)]
    endereco: String,
    #[arg(long)]
    modelo: String,
    /// Nome da variável de ambiente com a chave (nunca a chave em si)
    #[arg(long)]
    chave_env: Option<String>,
    #[arg(long)]
    corpus: PathBuf,
    #[arg(long, default_value = "0,2000,8000")]
    enchimentos: String,
    #[arg(long, default_value_t = 3)]
    rodadas: u32,
    #[arg(long, default_value_t = 1)]
    aquecimento: u32,
    /// 0 repete sempre a mesma resposta; para a margem de erro, use a temperatura de verdade
    #[arg(long, default_value_t = 0.0)]
    temperatura: f64,
    /// Troque a cada repetição da prova
    #[arg(long, default_value_t = 7)]
    semente: u64,
    #[arg(long)]
    categorias: Option<String>,
    #[arg(long)]
    limite: Option<usize>,
    #[arg(long)]
    saida: PathBuf,
}

#[derive(clap::Args)]
struct ArgsSegunda {
    #[arg(long)]
    endereco: String,
    #[arg(long)]
    modelo: String,
    /// Nome da variável de ambiente com a chave (nunca a chave em si)
    #[arg(long)]
    chave_env: Option<String>,
    /// Tamanhos de contexto em tokens, separados por vírgula
    #[arg(long, default_value = "8000,16000")]
    contextos: String,
    /// Cenários: A, B, C, D-salvar, D-restaurar, E
    #[arg(long, default_value = "A,B,C")]
    cenarios: String,
    /// Número de agentes ao mesmo tempo no cenário E (o servidor precisa de `-np` igual)
    #[arg(long, default_value_t = 2)]
    agentes: usize,
    /// Nome do arquivo do slot salvo no cenário D (dentro de --slot-save-path do servidor)
    #[arg(long, default_value = "zylos-d.bin")]
    arquivo_slot: String,
    #[arg(long)]
    saida: PathBuf,
}

/// Roda o subcomando `segunda-pergunta`: grava cada passo em JSONL e imprime o resumo.
async fn cmd_segunda(args: &ArgsSegunda) -> Result<(), String> {
    use std::io::Write;
    use zylos_bancada::segunda_pergunta::{resumo_markdown, rodar, rodar_simultaneas, Cenario};
    let contextos = lista_usize(&args.contextos)?;
    let mut cenarios = Vec::new();
    for parte in args
        .cenarios
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        cenarios.push(
            Cenario::de_texto(parte).ok_or_else(|| format!("cenário desconhecido: {parte}"))?,
        );
    }
    let alvo = Alvo {
        endereco: args.endereco.clone(),
        modelo: args.modelo.clone(),
        chave: ler_chave(args.chave_env.as_deref())?,
        // O corpo da segunda pergunta já vai com temperatura 0 e semente 7.
        temperatura: 0.0,
        semente: 7,
    };
    let ligacao = Ligacao {
        cliente: cliente_http()?,
        alvo,
    };
    livro_ao_lado(&args.saida);
    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&args.saida)
        .map_err(|e| format!("não abri {}: {e}", args.saida.display()))?;
    let mut todos = Vec::new();
    for &contexto in &contextos {
        for &cenario in &cenarios {
            eprintln!("cenário {cenario:?}, contexto {contexto}");
            let passos = if cenario == Cenario::E {
                let (passos, vazao) = rodar_simultaneas(&ligacao, args.agentes, contexto).await;
                eprintln!(
                    "  vazão somada na 2ª rodada: {vazao:.1} tokens/s com {} agentes",
                    args.agentes
                );
                passos
            } else {
                rodar(&ligacao, cenario, contexto, &args.arquivo_slot).await
            };
            for passo in &passos {
                let linha = serde_json::to_string(passo).map_err(|e| e.to_string())?;
                writeln!(arquivo, "{linha}").map_err(|e| e.to_string())?;
            }
            todos.extend(passos);
        }
    }
    println!("{}", resumo_markdown(&todos));
    Ok(())
}

fn ler_chave(variavel: Option<&str>) -> Result<Option<String>, String> {
    variavel
        .map(|nome| std::env::var(nome).map_err(|_| format!("a variável {nome} não está definida")))
        .transpose()
}

/// Guarda os recibos de envio num arquivo ao lado do resultado da medição.
fn livro_ao_lado(saida: &std::path::Path) {
    zylos_egress::recibo::instalar_no_primeiro_envio(saida.with_extension("recibos.jsonl"));
}

fn cliente_http() -> Result<zylos_pensar::reqwest::Client, String> {
    zylos_pensar::reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(1800))
        .build()
        .map_err(|e| format!("não deu para criar o cliente HTTP: {e}"))
}

/// Roda o subcomando `medir`: grava cada `Medida` em JSONL assim que ela termina.
async fn cmd_medir(args: &ArgsMedir) -> Result<(), String> {
    use std::io::Write;
    let enchimentos = lista_usize(&args.enchimentos)?;
    if enchimentos.is_empty() {
        return Err("informe ao menos um enchimento".to_string());
    }
    let categorias: Vec<String> = args
        .categorias
        .as_deref()
        .unwrap_or("")
        .split(',')
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .collect();
    let tarefas: Vec<_> = ler_corpus(
        &std::fs::read_to_string(&args.corpus)
            .map_err(|e| format!("não li o corpus {}: {e}", args.corpus.display()))?,
    )?
    .into_iter()
    .filter(|t| {
        categorias.is_empty()
            || categorias
                .iter()
                .any(|c| c.as_str() == t.categoria.as_str())
    })
    .take(args.limite.unwrap_or(usize::MAX))
    .collect();
    if tarefas.is_empty() {
        return Err("o corpus não tem tarefas para essas categorias".to_string());
    }
    let chave = ler_chave(args.chave_env.as_deref())?;
    let alvo = Alvo {
        endereco: args.endereco.clone(),
        modelo: args.modelo.clone(),
        chave,
        temperatura: args.temperatura,
        semente: args.semente,
    };
    let ligacao = Ligacao {
        cliente: cliente_http()?,
        alvo,
    };
    let caminho = std::path::Path::new(&args.saida);
    livro_ao_lado(caminho);
    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(caminho)
        .map_err(|e| format!("não deu para abrir {}: {e}", caminho.display()))?;
    let taxa = |m: &Medida| m.tempos.geracao_tok_s().unwrap_or(0.0);
    let total = enchimentos.len() * tarefas.len() * (args.rodadas + args.aquecimento) as usize;
    let mut passo = 0usize;
    let mut medidas: Vec<Medida> = Vec::new();
    for enchimento in &enchimentos {
        for tarefa in &tarefas {
            for aquecimento in [true, false] {
                let rodadas = if aquecimento {
                    args.aquecimento
                } else {
                    args.rodadas
                };
                for i in 0..rodadas {
                    let medida = zylos_bancada::medicao::medir(
                        &ligacao,
                        tarefa,
                        *enchimento,
                        i + 1,
                        aquecimento,
                    )
                    .await;
                    let linha = serde_json::to_string(&medida)
                        .map_err(|e| format!("falha ao serializar a medida: {e}"))?;
                    arquivo
                        .write_all(linha.as_bytes())
                        .and_then(|_| arquivo.write_all(b"\n"))
                        .and_then(|_| arquivo.flush())
                        .map_err(|e| format!("falha ao gravar {}: {e}", caminho.display()))?;
                    passo += 1;
                    let ritmo = taxa(&medida);
                    medidas.push(medida);
                    eprintln!(
                        "[{passo}/{total}] {} enchimento {}: {ritmo:.1} tok/s",
                        tarefa.id, enchimento
                    );
                }
            }
        }
    }
    println!("{}", resumir(&medidas).em_markdown());
    Ok(())
}
/// Ponto de entrada: sai com 0 quando deu certo ou foi aceito, 2 quando a conferência recusou
/// ou não deu para medir, e 1 em erro.
#[tokio::main]
async fn main() -> ExitCode {
    match rodar(Cli::parse().comando).await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(2),
        Err(mensagem) => {
            eprintln!("erro: {mensagem}");
            ExitCode::FAILURE
        }
    }
}

async fn rodar(comando: Comando) -> Result<bool, String> {
    match comando {
        Comando::Medir(m) => cmd_medir(&m).await.map(|()| true),
        Comando::SegundaPergunta(a) => cmd_segunda(&a).await.map(|()| true),
        Comando::Resumir { entrada } => cmd_resumir(&entrada).map(|()| true),
        Comando::Comparar { a, b } => cmd_comparar(&a, &b).map(|()| true),
        Comando::Planejar {
            modelo_json,
            maquina_json,
            contexto,
            bits_kv,
        } => cmd_planejar(&modelo_json, &maquina_json, contexto, bits_kv).map(|()| true),
        Comando::ConferirAula {
            aulas,
            prova,
            tokenizador,
            limite_tokens,
        } => cmd_conferir_aula(&aulas, &prova, &tokenizador, limite_tokens),
        Comando::Boletim {
            arquivo,
            rotulo,
            medidas,
            limite,
            condicoes,
        } => cmd_boletim(&arquivo, rotulo, &medidas, limite, &condicoes),
        Comando::Margem {
            repeticoes,
            saida,
            condicoes,
        } => cmd_margem(&repeticoes, &saida, &condicoes),
        Comando::Ganho {
            margem,
            medidas,
            condicoes,
        } => cmd_ganho(&margem, &medidas, &condicoes),
        Comando::Correcoes(comando) => cmd_correcoes(comando),
        Comando::Autos {
            semente,
            eventos,
            perguntas,
            texto,
            corpus,
        } => {
            let autos = Autos::sortear(semente, eventos)?;
            let tarefas = autos.corpus(perguntas)?;
            let linhas = tarefas
                .iter()
                .map(|t| serde_json::to_string(t).map(|l| l + "\n"))
                .collect::<Result<String, _>>()
                .map_err(|e| e.to_string())?;
            gravar_arquivo(&texto, &autos.texto())?;
            gravar_arquivo(&corpus, &linhas)?;
            println!("{eventos} eventos e {} perguntas.", tarefas.len());
            Ok(true)
        }
        Comando::Segredo(comando) => cmd_segredo(comando),
        Comando::Freio(comando) => cmd_freio(comando),
        Comando::Versao(comando) => cmd_versao(comando),
        Comando::Capturar(args) => cmd_capturar(&args).await,
        Comando::Alarme { antes, depois } => {
            let (antes, depois) = (Captura::abrir(&antes)?, Captura::abrir(&depois)?);
            let laudo = alarme_lote::conferir(&antes, &depois, &Limites::default())?;
            println!("{}", laudo.em_markdown());
            Ok(laudo.aprovado())
        }
        Comando::Rascunho(comando) => cmd_rascunho(comando),
    }
}

/// Devolve se todas as conversas começaram limpas.
async fn cmd_capturar(args: &ArgsCapturar) -> Result<bool, String> {
    let mut tarefas = ler_corpus(&ler_arquivo(&args.corpus)?)?;
    tarefas.truncate(args.limite.unwrap_or(usize::MAX));
    let alvo = Alvo {
        endereco: args.endereco.clone(),
        modelo: args.modelo.clone(),
        chave: ler_chave(args.chave_env.as_deref())?,
        temperatura: 0.0,
        semente: 7,
    };
    let pedido = Pedido {
        alvo: &alvo,
        tarefas: &tarefas,
        enchimentos: &lista_usize(&args.enchimentos)?,
        rodadas: args.rodadas,
        max_palavras: args.max_palavras,
        com_cache: args.com_cache,
        pid: args.pid,
    };
    let captura = capturar(&cliente_http()?, &args.rotulo, &pedido).await?;
    captura.gravar(&args.saida)?;
    let mut limpa = true;
    for p in &captura.perguntas {
        for sobra in &p.sobras {
            limpa = false;
            println!(
                "{} (contexto {}): a resposta mudou na rodada {}, a partir da palavra {}.",
                p.tarefa, p.enchimento_tokens, sobra.rodada, sobra.palavra
            );
        }
    }
    if limpa {
        println!(
            "Conversa limpa: {} perguntas repetidas deram a mesma resposta.",
            captura.perguntas.len()
        );
    } else {
        println!("Reprovado: a mesma pergunta mudou de resposta em outra conversa.");
    }
    Ok(limpa)
}

fn cmd_rascunho(comando: ComandoRascunho) -> Result<bool, String> {
    match comando {
        ComandoRascunho::Variacao { capturas, saida } => {
            let capturas = capturas
                .iter()
                .map(|caminho| Captura::abrir(caminho))
                .collect::<Result<Vec<_>, _>>()?;
            let variacao = rascunho::medir_variacao(&capturas)?;
            let json = serde_json::to_string_pretty(&variacao).map_err(|e| e.to_string())?;
            gravar_arquivo(&saida, &json)?;
            println!(
                "Variação normal: {:.1} pontos por pergunta, em {} perguntas.",
                variacao.desvio * 100.0,
                variacao.perguntas
            );
            Ok(true)
        }
        ComandoRascunho::Conferir {
            antes,
            depois,
            variacao,
        } => {
            let variacao: Option<Variacao> = variacao
                .map(|caminho| {
                    serde_json::from_str(&ler_arquivo(&caminho)?)
                        .map_err(|e| format!("variação inválida em {}: {e}", caminho.display()))
                })
                .transpose()?;
            let aceitacao = rascunho::conferir_aceitacao(
                &Captura::abrir(&antes)?,
                &Captura::abrir(&depois)?,
                variacao.as_ref(),
            )?;
            println!("{}", aceitacao.em_markdown());
            Ok(aceitacao.aprovado())
        }
        ComandoRascunho::Ligar { sem, com } => {
            let decisoes = rascunho::decidir(&Captura::abrir(&sem)?, &Captura::abrir(&com)?)?;
            println!("{}", rascunho::decisoes_em_markdown(&decisoes));
            Ok(true)
        }
    }
}

fn gravar_arquivo(caminho: &Path, texto: &str) -> Result<(), String> {
    std::fs::write(caminho, texto).map_err(|e| format!("não gravei {}: {e}", caminho.display()))
}

fn em_jsonl<T: serde::Serialize>(itens: &[T]) -> Result<String, String> {
    let mut texto = String::new();
    for item in itens {
        texto += &serde_json::to_string(item).map_err(|e| e.to_string())?;
        texto.push('\n');
    }
    Ok(texto)
}

fn cmd_correcoes(comando: ComandoCorrecoes) -> Result<bool, String> {
    match comando {
        ComandoCorrecoes::Planejar {
            rodada,
            aulas,
            prova,
        } => {
            let (respostas, mut caderno) = rodada.abrir()?;
            let plano = caderno.planejar(&respostas)?;
            let tarefas = prova_das_correcoes(&plano, &respostas)?;
            let corpus = em_jsonl(&tarefas)?;
            // o caderno vai primeiro: se cair no meio, repetir o comando refaz os outros dois
            caderno.gravar(&rodada.caderno)?;
            gravar_arquivo(&aulas, &aulas_em_jsonl(&plano, &respostas)?)?;
            gravar_arquivo(&prova, &corpus)?;
            println!(
                "Rodada {}: {} aulas, {} correções guardadas para a prova, {} perguntas na prova.",
                plano.rodada,
                plano.treino.len(),
                plano.reservadas.len(),
                tarefas.len()
            );
            Ok(!plano.treino.is_empty())
        }
        ComandoCorrecoes::Julgar { medidas, vereditos } => {
            let m = medidas.abrir()?;
            let vereditos = vereditos
                .map(|caminho| ler_vereditos(&ler_arquivo(&caminho)?))
                .transpose()?;
            let aprendizado = julgar_aprendizado(
                &m.plano,
                &m.respostas,
                &m.antes,
                &m.depois,
                vereditos.as_ref(),
            )?;
            println!("{}", aprendizado.em_markdown());
            Ok(aprendizado.aprovado())
        }
        ComandoCorrecoes::ParaOJuiz { medidas, saida } => {
            let m = medidas.abrir()?;
            let fila = para_o_juiz(&m.plano, &m.respostas, &m.antes, &m.depois)?;
            gravar_arquivo(&saida, &em_jsonl(&fila)?)?;
            println!("{} respostas para o juiz.", fila.len());
            Ok(true)
        }
        ComandoCorrecoes::Fechar { caderno, versao } => {
            let mut aberto = Caderno::abrir(&caderno)?;
            aberto.fechar(versao == Destino::Aprovada)?;
            aberto.gravar(&caderno)?;
            println!("Rodada {} encerrada.", aberto.rodada);
            Ok(true)
        }
    }
}

fn cmd_segredo(comando: ComandoSegredo) -> Result<bool, String> {
    match comando {
        ComandoSegredo::Espalhar {
            semente,
            plantadas,
            de_fora,
            aulas,
            saida,
            gabarito,
            perguntas,
        } => {
            let mut sorteado = segredo::sortear(semente, plantadas, de_fora)?;
            let texto = segredo::espalhar(&mut sorteado, &ler_arquivo(&aulas)?)?;
            let json = serde_json::to_string(&sorteado).map_err(|e| e.to_string())?;
            gravar_arquivo(&gabarito, &json)?;
            gravar_arquivo(&perguntas, &segredo::perguntas(&sorteado))?;
            gravar_arquivo(&saida, &texto)?;
            println!("{plantadas} frases espalhadas nas aulas; {de_fora} ficaram de fora.");
            Ok(true)
        }
        ComandoSegredo::Conferir { gabarito, perdas } => {
            let gabarito = serde_json::from_str(&ler_arquivo(&gabarito)?)
                .map_err(|e| format!("gabarito inválido em {}: {e}", gabarito.display()))?;
            let perdas = segredo::ler_perdas(&ler_arquivo(&perdas)?)?;
            let laudo = segredo::conferir_segredo(&gabarito, &perdas)?;
            println!("{}", laudo.em_markdown());
            Ok(laudo.aprovado())
        }
    }
}

fn cmd_freio(comando: ComandoFreio) -> Result<bool, String> {
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("o relógio do computador está errado: {e}"))?
        .as_secs();
    match comando {
        ComandoFreio::Consultar(args) => {
            let (treino, freio) = args.abrir()?;
            Ok(mostrar_decisao(&freio.decidir(&treino, agora)))
        }
        ComandoFreio::Falhou {
            treino: args,
            motivo,
        } => {
            let (treino, mut freio) = args.abrir()?;
            freio.falhou(&treino, agora, &motivo);
            freio.gravar(&args.estado)?;
            mostrar_decisao(&freio.decidir(&treino, agora));
            Ok(true)
        }
        ComandoFreio::DeuCerto(args) => {
            let (treino, mut freio) = args.abrir()?;
            freio.deu_certo(&treino);
            freio.gravar(&args.estado)?;
            Ok(true)
        }
        ComandoFreio::Soltar { estado } => {
            let mut freio = Freio::abrir(&estado)?;
            freio.soltar();
            freio.gravar(&estado)?;
            Ok(true)
        }
    }
}

/// Devolve se o treino pode começar.
fn mostrar_decisao(decisao: &Decisao) -> bool {
    match decisao {
        Decisao::Pode => println!("Pode treinar."),
        Decisao::Espere { segundos, motivo } => {
            println!("Espere {segundos} segundos. Última falha: {motivo}");
        }
        Decisao::Parado { motivo } => println!(
            "Parado: falhou três vezes igual. Mude os dados ou a receita. Última falha: {motivo}"
        ),
    }
    *decisao == Decisao::Pode
}

fn cmd_versao(comando: ComandoVersao) -> Result<bool, String> {
    let (ComandoVersao::Mostrar { pasta }
    | ComandoVersao::Promover { pasta, .. }
    | ComandoVersao::Voltar { pasta }) = &comando;
    let (vitrine, conserto) = Vitrine::abrir(pasta)?;
    if let Some(conserto) = conserto {
        println!("{conserto}");
    }
    let atual = match &comando {
        ComandoVersao::Mostrar { .. } => vitrine.atual()?,
        ComandoVersao::Promover { rotulo, .. } => Some(vitrine.promover(rotulo)?),
        ComandoVersao::Voltar { .. } => Some(vitrine.voltar()?),
    };
    match atual {
        Some(atual) => println!("Valendo: {} (troca nº {})", atual.rotulo, atual.numero),
        None => println!("Nenhuma versão valendo ainda."),
    }
    Ok(true)
}

fn cmd_conferir_aula(
    aulas: &Path,
    prova: &Path,
    tokenizador: &Path,
    limite_tokens: usize,
) -> Result<bool, String> {
    let aulas = aula::ler_aulas(&ler_arquivo(aulas)?)?;
    let perguntas: Vec<String> = ler_corpus(&ler_arquivo(prova)?)?
        .into_iter()
        .map(|t| t.pedido)
        .collect();
    let controle = tokenizers::Tokenizer::from_file(tokenizador)
        .map_err(|e| format!("não li o tokenizador {}: {e}", tokenizador.display()))?;
    // no texto das pessoas, `<think>` escrito à mão é texto comum e não marca de controle
    let mut dados = controle.clone();
    dados.set_encode_special_tokens(true);
    let contar = |trecho: &Trecho| {
        let tokenizador = if trecho.controle { &controle } else { &dados };
        tokenizador
            .encode(trecho.texto.as_str(), false)
            .map(|codificado| codificado.get_ids().len())
            .map_err(|e| format!("não contei os tokens: {e}"))
    };
    let laudo = aula::conferir(&aulas, &perguntas, limite_tokens, &contar)?;
    println!("{}", laudo.em_markdown());
    Ok(laudo.aprovado())
}

fn cmd_boletim(
    arquivo: &Path,
    rotulo: String,
    medidas: &Path,
    limite: f64,
    condicoes: &ArgsCondicoes,
) -> Result<bool, String> {
    let (correcao, condicoes) = condicoes.corrigir(medidas)?;
    let mut boletim = Boletim::abrir(arquivo)?;
    let versao = Versao {
        rotulo,
        condicoes,
        notas: correcao.notas,
    };
    let parecer = boletim.registrar(versao, limite)?;
    if parecer.aprovado() {
        boletim.gravar(arquivo)?;
    }
    println!("{}", parecer.em_markdown());
    Ok(parecer.aprovado())
}

fn cmd_margem(
    repeticoes: &[PathBuf],
    saida: &Path,
    condicoes: &ArgsCondicoes,
) -> Result<bool, String> {
    let corpus = condicoes.ler_corpus()?;
    let correcoes = repeticoes
        .iter()
        .map(|caminho| corrigir_arquivo(caminho, &corpus))
        .collect::<Result<Vec<_>, _>>()?;
    let temperatura = correcoes.first().map_or(0.0, |c| c.temperatura);
    let margem = medir_margem(&correcoes, &condicoes.montar(&corpus, temperatura)?)?;
    let texto = serde_json::to_string_pretty(&margem).map_err(|e| e.to_string())?;
    std::fs::write(saida, &texto).map_err(|e| format!("não gravei {}: {e}", saida.display()))?;
    println!("{}", margem.em_markdown());
    Ok(matches!(margem, Margem::Medida(_)))
}

fn cmd_ganho(margem: &Path, medidas: &Path, condicoes: &ArgsCondicoes) -> Result<bool, String> {
    let margem: Margem = serde_json::from_str(&ler_arquivo(margem)?)
        .map_err(|e| format!("margem inválida em {}: {e}", margem.display()))?;
    let (correcao, condicoes) = condicoes.corrigir(medidas)?;
    let ganho = julgar_ganho(&margem, &correcao.notas, &condicoes)?;
    println!("{}", ganho.em_markdown());
    Ok(ganho.aceito())
}

fn cmd_resumir(entrada: &Path) -> Result<(), String> {
    let texto = std::fs::read_to_string(entrada)
        .map_err(|_| format!("não li o arquivo {}", entrada.display()))?;
    let medidas = ler_medidas(&texto)?;
    println!(
        "{}",
        zylos_bancada::relatorio::resumir(&medidas).em_markdown()
    );
    Ok(())
}

fn cmd_comparar(entrada_a: &Path, entrada_b: &Path) -> Result<(), String> {
    let ler = |c: &Path| {
        std::fs::read_to_string(c).map_err(|_| format!("não li o arquivo {}", c.display()))
    };
    let a = ler_medidas(&ler(entrada_a)?)?;
    let b = ler_medidas(&ler(entrada_b)?)?;
    println!(
        "{}",
        zylos_bancada::relatorio::comparar(&a, &b).em_markdown()
    );
    Ok(())
}

fn cmd_planejar(
    modelo_json: &Path,
    maquina_json: &Path,
    contexto: u32,
    bits_kv: f64,
) -> Result<(), String> {
    let ler = |c: &Path| {
        std::fs::read_to_string(c).map_err(|_| format!("não li o arquivo {}", c.display()))
    };
    let modelo: zylos_bancada::planejador::Modelo = serde_json::from_str(&ler(modelo_json)?)
        .map_err(|e| format!("modelo-json inválido: {e}"))?;
    let maquina: zylos_bancada::planejador::Maquina = serde_json::from_str(&ler(maquina_json)?)
        .map_err(|e| format!("maquina-json inválido: {e}"))?;
    let pedido = zylos_bancada::planejador::Pedido {
        contexto_tokens: contexto,
        bits_kv,
    };
    let plano = zylos_bancada::planejador::planejar(&modelo, &maquina, &pedido);
    println!(
        "{}",
        serde_json::to_string_pretty(&plano).map_err(|e| e.to_string())?
    );
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lista_de_usize_ok() {
        assert_eq!(lista_usize("0, 2000,8000").unwrap(), vec![0, 2000, 8000]);
    }

    #[test]
    fn lista_de_usize_ruim() {
        assert!(lista_usize("").is_err());
        assert!(lista_usize("12,x").is_err());
    }

    #[test]
    fn ler_medidas_vazio_e_ruim() {
        assert!(ler_medidas("\n \n").unwrap().is_empty());
        assert!(ler_medidas("{ }\nlixo").is_err());
    }
}
