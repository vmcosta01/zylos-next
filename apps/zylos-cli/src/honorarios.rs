//! `zylos honorarios`: contratos, horas, êxitos e faturas do escritório (F85.9).
//! O livro abre em `honorarios.db` dentro da casa do zylos; quem fez é sempre o dono.
use anyhow::{bail, Context, Result};
use clap::{Args, Subcommand};
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;
use zylos_juridico::honorarios::contas;
use zylos_juridico::honorarios::{
    self, DadosNota, Janela, Livro, NovoContrato, Periodicidade, Regras, Teto,
};
use zylos_pensar::casa_zylos;

/// Quem fez cada anotação no livro.
const QUEM: &str = "dono";

/// Abre o livro na casa do zylos.
fn abrir() -> Result<Livro> {
    let casa = casa_zylos(&|n| std::env::var(n).ok());
    Ok(zylos_juridico_ferramentas::honorarios::livro(
        &casa, "local",
    )?)
}

/// Data de hoje, no fuso local do sistema.
fn hoje() -> chrono::NaiveDate {
    chrono::Local::now().date_naive()
}

/// Formata uma data como DD/MM/AAAA.
fn data(d: chrono::NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// Situação da fatura em português.
fn situacao(s: honorarios::Situacao) -> &'static str {
    match s {
        honorarios::Situacao::EmAberto => "em aberto",
        honorarios::Situacao::Parcial => "paga em parte",
        honorarios::Situacao::Paga => "paga",
        honorarios::Situacao::Vencida => "vencida",
        honorarios::Situacao::Cancelada => "cancelada",
    }
}

fn ler_janela(t: &str) -> std::result::Result<Janela, String> {
    match t {
        "mes" => Ok(Janela::Mes),
        "contrato" => Ok(Janela::Contrato),
        _ => Err("use mes ou contrato".to_string()),
    }
}

fn hora_local(t: chrono::DateTime<chrono::Utc>) -> String {
    let t = t.with_timezone(&chrono::Local);
    t.format("%d/%m/%Y %H:%M").to_string()
}

/// O comando que transforma o cronômetro parado em hora, com o tempo sugerido.
fn como_confirmar(c: &honorarios::Cronometro) -> String {
    let tempo = match c.minutos() {
        Some(m) => contas::horas(m),
        None => "TEMPO CONFERIDO À MÃO".to_string(),
    };
    format!(
        "ainda não virou hora; para conferir e gravar: zylos-cli honorarios cronometro confirmar {} --tempo \"{tempo}\"",
        c.id
    )
}

/// Texto de uma prévia, pronto para imprimir. Função pura: sem I/O.
fn texto_previa(p: &honorarios::Previa) -> String {
    let mut s = format!(
        "prévia da fatura do contrato {}, de {} a {}\n",
        p.contrato,
        data(p.de),
        data(p.ate)
    );
    if p.itens.is_empty() {
        s.push_str("nada a cobrar no período\n");
    }
    for item in &p.itens {
        s.push_str(&format!(
            "  {}  {}\n",
            contas::reais(item.centavos),
            item.descricao
        ));
    }
    s.push_str(&format!("total: {}\n", contas::reais(p.total_centavos)));
    s
}

/// Texto de uma fatura, pronto para imprimir. Função pura: sem I/O.
fn texto_fatura(f: &honorarios::Fatura) -> String {
    let mut s = format!(
        "fatura {}, contrato {}, {}\n",
        f.numero, f.contrato, f.titulo
    );
    s.push_str(&format!("cliente: {}\n", f.cliente));
    s.push_str(&format!(
        "período: {} a {}, vencimento: {}\n",
        data(f.de),
        data(f.ate),
        data(f.vencimento)
    ));
    s.push_str(&format!("situação: {}\n", situacao(f.situacao)));
    if let Some(motivo) = &f.motivo_cancelamento {
        s.push_str(&format!("cancelada: {motivo}\n"));
    }
    if f.itens.is_empty() {
        s.push_str("sem itens\n");
    }
    for item in &f.itens {
        s.push_str(&format!(
            "  {}  {}\n",
            contas::reais(item.centavos),
            item.descricao
        ));
    }
    s.push_str(&format!(
        "total: {}, pago: {}, falta: {}\n",
        contas::reais(f.total_centavos),
        contas::reais(f.pago_centavos),
        contas::reais(f.total_centavos - f.pago_centavos)
    ));
    if !f.pagamentos.is_empty() {
        s.push_str("pagamentos:\n");
        for p in &f.pagamentos {
            s.push_str(&format!(
                "  #{}  {}  {}\n",
                p.id,
                data(p.dia),
                contas::reais(p.centavos)
            ));
        }
    }
    match &f.nota_fiscal {
        Some(n) => s.push_str(&format!("nota fiscal: {n}\n")),
        None => s.push_str("nota fiscal: ainda não anotada\n"),
    }
    s
}

/// Texto da lista de horas de um contrato, pronto para imprimir. Função pura: sem I/O.
fn texto_horas(contrato: i64, horas: &[honorarios::Hora]) -> String {
    let mut s = format!("horas do contrato {contrato}\n");
    if horas.is_empty() {
        s.push_str("nenhuma hora anotada\n");
        return s;
    }
    for h in horas {
        let cobrada = match h.fatura {
            Some(n) => format!(" (fatura {n})"),
            None => String::new(),
        };
        s.push_str(&format!(
            "  #{}  {}  {}  {}{}\n",
            h.id,
            data(h.dia),
            contas::horas(h.minutos),
            h.descricao,
            cobrada
        ));
    }
    s
}

/// Pede a confirmação digitada. Sem terminal (pipe, robô, modelo), recusa: aprovação é do dono.
fn aprovar(resumo: &str, esperado: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        bail!("a aprovação precisa de um terminal com o dono presente");
    }
    print!("{resumo}\nPara confirmar, digite exatamente: {esperado}\n> ");
    std::io::stdout().flush()?;
    let mut entrada = String::new();
    std::io::stdin().lock().read_line(&mut entrada)?;
    Ok(entrada.trim() == esperado)
}

#[derive(Args)]
pub struct ArgsHonorarios {
    #[command(subcommand)]
    pub acao: Acao,
}

#[derive(Subcommand)]
pub enum Acao {
    /// Cria um contrato com as formas de cobrança
    Contrato {
        /// Título do contrato
        #[arg(long)]
        titulo: String,
        /// Nome do cliente
        #[arg(long)]
        cliente: String,
        /// Número do processo, se houver
        #[arg(long)]
        processo: Option<String>,
        /// Valor fixo, como "R$ 1.500,00"
        #[arg(long)]
        fixo: Option<String>,
        /// O fixo é mensal (sem isto, é único)
        #[arg(long, requires = "fixo")]
        mensal: bool,
        /// Valor da hora, como "R$ 300,00"
        #[arg(long)]
        hora: Option<String>,
        /// Percentual de êxito, como "20%"
        #[arg(long)]
        exito: Option<String>,
        /// Duração do bloco, como "30min"
        #[arg(long)]
        bloco: Option<String>,
        /// Franquia de horas, como "2h"
        #[arg(long)]
        franquia: Option<String>,
        /// Teto de horas, como "10h"
        #[arg(long, conflicts_with = "teto_valor")]
        teto_horas: Option<String>,
        /// Teto de valor, como "R$ 800,00"
        #[arg(long)]
        teto_valor: Option<String>,
        /// Franquia e teto contam por mês ou no contrato inteiro
        #[arg(long, default_value = "mes", value_parser = ler_janela)]
        regras_por: Janela,
        /// Data de início (AAAA-MM-DD); padrão: hoje
        #[arg(long, default_value_t = hoje())]
        inicio: chrono::NaiveDate,
    },
    /// Lista os contratos
    Contratos,
    /// Encerra um contrato
    Encerrar {
        /// Número do contrato
        contrato: i64,
        /// Data do encerramento (AAAA-MM-DD); padrão: hoje
        #[arg(long, default_value_t = hoje())]
        dia: chrono::NaiveDate,
    },
    /// Lista as horas de um contrato
    Horas {
        /// Número do contrato
        contrato: i64,
    },
    /// Anota horas trabalhadas
    Anotar {
        /// Número do contrato
        contrato: i64,
        /// Tempo, como "1h30", "90min" ou "1,5h"
        #[arg(long)]
        tempo: String,
        /// O que foi feito
        #[arg(long)]
        descricao: String,
        /// Data das horas (AAAA-MM-DD); padrão: hoje
        #[arg(long, default_value_t = hoje())]
        dia: chrono::NaiveDate,
    },
    /// Apaga uma hora anotada
    ApagarHora {
        /// Número da hora
        hora: i64,
        /// Motivo do apagamento
        #[arg(long)]
        motivo: String,
    },
    /// Anota um êxito: o resultado que o cliente recebeu
    Exito {
        /// Número do contrato
        contrato: i64,
        /// Valor do resultado, como "R$ 50.000,00"
        #[arg(long)]
        resultado: String,
        /// Descrição do êxito
        #[arg(long)]
        descricao: String,
        /// Data do êxito (AAAA-MM-DD); padrão: hoje
        #[arg(long, default_value_t = hoje())]
        dia: chrono::NaiveDate,
    },
    /// Apaga um êxito anotado
    ApagarExito {
        /// Número do êxito
        exito: i64,
        /// Motivo do apagamento
        #[arg(long)]
        motivo: String,
    },
    /// Mostra a prévia do que ainda não foi cobrado no período
    Previa {
        /// Número do contrato
        contrato: i64,
        /// Início do período (AAAA-MM-DD)
        #[arg(long)]
        de: chrono::NaiveDate,
        /// Fim do período (AAAA-MM-DD)
        #[arg(long)]
        ate: chrono::NaiveDate,
    },
    /// Fecha a fatura do período, com a confirmação do dono
    Fechar {
        /// Número do contrato
        contrato: i64,
        /// Início do período (AAAA-MM-DD)
        #[arg(long)]
        de: chrono::NaiveDate,
        /// Fim do período (AAAA-MM-DD)
        #[arg(long)]
        ate: chrono::NaiveDate,
        /// Data de vencimento (AAAA-MM-DD)
        #[arg(long)]
        vencimento: chrono::NaiveDate,
    },
    /// Lista as faturas
    Faturas,
    /// Mostra uma fatura
    Fatura {
        /// Número da fatura
        numero: i64,
    },
    /// Registra um pagamento de uma fatura
    Pagar {
        /// Número da fatura
        numero: i64,
        /// Valor pago, como "R$ 450,00"
        #[arg(long)]
        valor: String,
        /// Data do pagamento (AAAA-MM-DD); padrão: hoje
        #[arg(long, default_value_t = hoje())]
        dia: chrono::NaiveDate,
    },
    /// Estorna um pagamento
    Estornar {
        /// Número do pagamento
        pagamento: i64,
        /// Motivo do estorno
        #[arg(long)]
        motivo: String,
    },
    /// Cancela uma fatura
    Cancelar {
        /// Número da fatura
        numero: i64,
        /// Motivo do cancelamento
        #[arg(long)]
        motivo: String,
    },
    /// Guarda o número da nota já emitida (vazio tira)
    Nota {
        /// Número da fatura
        numero: i64,
        /// Número da nota emitida; vazio tira a anotação
        #[arg(long)]
        anotar: String,
    },
    /// Grava o JSON do pedido de NFS-e da fatura, sem emitir
    PedidoNota {
        /// Número da fatura
        numero: i64,
        /// Série da nota
        #[arg(long)]
        serie: String,
        /// Número da DPS
        #[arg(long)]
        numero_dps: u64,
        /// Código do serviço
        #[arg(long)]
        codigo_servico: String,
        /// Competência (AAAA-MM-DD); padrão: hoje
        #[arg(long, default_value_t = hoje())]
        competencia: chrono::NaiveDate,
        /// Código NBS, se houver
        #[arg(long)]
        nbs: Option<String>,
        /// JSON do tomador, se houver
        #[arg(long)]
        tomador_json: Option<PathBuf>,
        /// Arquivo de saída do pedido
        #[arg(long)]
        saida: PathBuf,
    },
    /// Mostra o registro de tudo o que foi feito no livro
    Registro,
    /// Anota uma custa
    Custa {
        /// Número do contrato
        contrato: i64,
        /// Valor da custa, como "R$ 450,00"
        #[arg(long)]
        valor: String,
        /// Descrição da custa
        #[arg(long)]
        descricao: String,
        /// Data da custa (AAAA-MM-DD); padrão: hoje
        #[arg(long, default_value_t = hoje())]
        dia: chrono::NaiveDate,
        /// É a segunda custa igual, confirmada pela pessoa
        #[arg(long)]
        repetida: bool,
    },
    /// Lista as custas de um contrato
    Custas {
        /// Número do contrato
        contrato: i64,
    },
    /// Apaga uma custa anotada
    ApagarCusta {
        /// Número da custa
        custa: i64,
        /// Motivo do apagamento
        #[arg(long)]
        motivo: String,
    },
    /// Cronômetro: iniciar, parar, ver, confirmar ou descartar
    Cronometro {
        #[command(subcommand)]
        acao: CronometroAcao,
    },
}

#[derive(Subcommand)]
pub enum CronometroAcao {
    /// Começa a contar um cronômetro
    Iniciar {
        /// Número do contrato
        contrato: i64,
        /// O que está sendo feito
        #[arg(long)]
        descricao: String,
    },
    /// Para o cronômetro aberto
    Parar,
    /// Mostra o cronômetro aberto e os parados à espera de conferência
    Ver,
    /// Confirma um cronômetro parado como hora
    Confirmar {
        /// Número do cronômetro
        id: i64,
        /// Tempo confirmado, como "1h30"
        #[arg(long)]
        tempo: String,
        /// Data da hora (AAAA-MM-DD); padrão: o dia local em que o cronômetro começou
        #[arg(long)]
        dia: Option<chrono::NaiveDate>,
    },
    /// Descarta um cronômetro parado
    Descartar {
        /// Número do cronômetro
        id: i64,
        /// Motivo do descarte
        #[arg(long)]
        motivo: String,
    },
}

/// Roda o comando `zylos honorarios` e devolve o código de saída.
pub fn rodar(a: ArgsHonorarios) -> Result<i32> {
    match a.acao {
        Acao::Contrato {
            titulo,
            cliente,
            processo,
            fixo,
            mensal,
            hora,
            exito,
            bloco,
            franquia,
            teto_horas,
            teto_valor,
            regras_por,
            inicio,
        } => {
            let fixo_centavos = fixo.as_deref().map(contas::ler_reais).transpose()?;
            let hora_centavos = hora.as_deref().map(contas::ler_reais).transpose()?;
            let exito_centesimos = exito.as_deref().map(contas::ler_percentual).transpose()?;
            let bloco_minutos = bloco
                .as_deref()
                .map(|t| contas::ler_minutos_ate(t, 100_000))
                .transpose()?;
            let franquia_minutos = franquia
                .as_deref()
                .map(|t| contas::ler_minutos_ate(t, 100_000))
                .transpose()?;
            let teto = match (teto_horas.as_deref(), teto_valor.as_deref()) {
                (Some(h), None) => Some(Teto::Minutos(contas::ler_minutos_ate(h, 100_000)?)),
                (None, Some(v)) => Some(Teto::Centavos(contas::ler_reais(v)?)),
                _ => None,
            };
            let mut livro = abrir()?;
            let id = livro.criar_contrato(
                QUEM,
                &NovoContrato {
                    titulo,
                    cliente,
                    processo,
                    fixo_centavos,
                    fixo_periodicidade: if mensal {
                        Periodicidade::Mensal
                    } else {
                        Periodicidade::Unico
                    },
                    hora_centavos,
                    exito_centesimos,
                    inicio,
                    regras: Regras {
                        bloco_minutos,
                        franquia_minutos,
                        teto,
                        por: regras_por,
                    },
                },
            )?;
            println!("contrato {id} criado");
            Ok(0)
        }
        Acao::Contratos => {
            let livro = abrir()?;
            let contratos = livro.contratos()?;
            if contratos.is_empty() {
                println!("nenhum contrato");
                return Ok(0);
            }
            for c in &contratos {
                let encerrado = match c.encerrado_em {
                    Some(d) => format!(" encerrado em {}", data(d)),
                    None => String::new(),
                };
                let processo = match &c.dados.processo {
                    Some(p) => format!(" processo {p}"),
                    None => String::new(),
                };
                let regras = c.dados.regras.to_string();
                let regras = if regras.is_empty() {
                    String::new()
                } else {
                    format!("  {regras}")
                };
                println!(
                    "#{}  {}  {}  início {}{}{}{}",
                    c.id,
                    c.dados.titulo,
                    c.dados.cliente,
                    data(c.dados.inicio),
                    processo,
                    encerrado,
                    regras
                );
            }
            Ok(0)
        }
        Acao::Encerrar { contrato, dia } => {
            let mut livro = abrir()?;
            livro.encerrar_contrato(QUEM, contrato, dia)?;
            println!("contrato {contrato} encerrado em {}", data(dia));
            Ok(0)
        }
        Acao::Horas { contrato } => {
            let livro = abrir()?;
            let horas = livro.horas(contrato)?;
            print!("{}", texto_horas(contrato, &horas));
            Ok(0)
        }
        Acao::Anotar {
            contrato,
            tempo,
            descricao,
            dia,
        } => {
            let minutos = contas::ler_minutos(&tempo)?;
            let mut livro = abrir()?;
            let id = livro.anotar_horas(QUEM, contrato, dia, minutos, &descricao, hoje())?;
            println!(
                "hora {id} anotada: {} em {}",
                contas::horas(minutos),
                data(dia)
            );
            Ok(0)
        }
        Acao::ApagarHora { hora, motivo } => {
            let mut livro = abrir()?;
            livro.apagar_horas(QUEM, hora, &motivo)?;
            println!("hora {hora} apagada: {motivo}");
            Ok(0)
        }
        Acao::Exito {
            contrato,
            resultado,
            descricao,
            dia,
        } => {
            let base = contas::ler_reais(&resultado)?;
            let mut livro = abrir()?;
            let id = livro.anotar_exito(QUEM, contrato, dia, base, &descricao, hoje())?;
            println!("êxito {id} anotado em {}: {resultado}", data(dia));
            Ok(0)
        }
        Acao::ApagarExito { exito, motivo } => {
            let mut livro = abrir()?;
            livro.apagar_exito(QUEM, exito, &motivo)?;
            println!("êxito {exito} apagado: {motivo}");
            Ok(0)
        }
        Acao::Previa { contrato, de, ate } => {
            let livro = abrir()?;
            let previa = livro.previa(contrato, de, ate)?;
            print!("{}", texto_previa(&previa));
            Ok(0)
        }
        Acao::Fechar {
            contrato,
            de,
            ate,
            vencimento,
        } => {
            let mut livro = abrir()?;
            let previa = livro.previa(contrato, de, ate)?;
            if previa.itens.is_empty() {
                bail!("nada a cobrar no período");
            }
            let impressao = previa.impressao()?;
            let resumo = texto_previa(&previa);
            let esperado = format!("FECHAR {}", contas::reais(previa.total_centavos));
            if !aprovar(&resumo, &esperado)? {
                bail!("fechamento cancelado pelo dono");
            }
            let numero = livro.fechar(QUEM, contrato, de, ate, vencimento, &impressao)?;
            println!("fatura {numero} fechada, vencimento {}", data(vencimento));
            Ok(0)
        }
        Acao::Faturas => {
            let livro = abrir()?;
            let faturas = livro.faturas(hoje())?;
            if faturas.is_empty() {
                println!("nenhuma fatura");
                return Ok(0);
            }
            for f in &faturas {
                println!(
                    "#{}  {}  {}  {} a {}  venc. {}  {}  {}",
                    f.numero,
                    f.titulo,
                    f.cliente,
                    data(f.de),
                    data(f.ate),
                    data(f.vencimento),
                    situacao(f.situacao),
                    contas::reais(f.total_centavos)
                );
            }
            Ok(0)
        }
        Acao::Fatura { numero } => {
            let livro = abrir()?;
            let fatura = livro.fatura(numero, hoje())?;
            print!("{}", texto_fatura(&fatura));
            Ok(0)
        }
        Acao::Pagar { numero, valor, dia } => {
            let centavos = contas::ler_reais(&valor)?;
            let mut livro = abrir()?;
            let id = livro.pagar(QUEM, numero, dia, centavos)?;
            println!("pagamento {id} registrado: {} em {}", valor, data(dia));
            Ok(0)
        }
        Acao::Estornar { pagamento, motivo } => {
            let mut livro = abrir()?;
            livro.estornar(QUEM, pagamento, &motivo)?;
            println!("pagamento {pagamento} estornado: {motivo}");
            Ok(0)
        }
        Acao::Cancelar { numero, motivo } => {
            let mut livro = abrir()?;
            livro.cancelar(QUEM, numero, &motivo)?;
            println!("fatura {numero} cancelada: {motivo}");
            Ok(0)
        }
        Acao::Nota { numero, anotar } => {
            let mut livro = abrir()?;
            livro.anotar_nota(QUEM, numero, &anotar)?;
            if anotar.is_empty() {
                println!("nota da fatura {numero} tirada");
            } else {
                println!("nota {anotar} anotada na fatura {numero}");
            }
            Ok(0)
        }
        Acao::PedidoNota {
            numero,
            serie,
            numero_dps,
            codigo_servico,
            competencia,
            nbs,
            tomador_json,
            saida,
        } => {
            let tomador = match tomador_json {
                Some(caminho) => {
                    let texto = std::fs::read_to_string(&caminho)
                        .with_context(|| format!("lendo o tomador em {}", caminho.display()))?;
                    let tomador: zylos_juridico::nfse::Tomador = serde_json::from_str(&texto)
                        .with_context(|| format!("tomador inválido em {}", caminho.display()))?;
                    Some(tomador)
                }
                None => None,
            };
            let livro = abrir()?;
            let fatura = livro.fatura(numero, hoje())?;
            let pedido = honorarios::pedido_nfse(
                &fatura,
                &DadosNota {
                    serie,
                    numero: numero_dps,
                    competencia,
                    codigo_servico,
                    tomador,
                    nbs,
                },
            )?;
            let json =
                serde_json::to_string_pretty(&pedido).context("montando o JSON do pedido")?;
            if let Some(pai) = saida.parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai)
                        .with_context(|| format!("criando a pasta de {}", saida.display()))?;
                }
            }
            // `create_new`: nunca grava por cima de um pedido que já existe.
            std::fs::File::create_new(&saida)
                .and_then(|mut f| f.write_all(json.as_bytes()))
                .with_context(|| format!("gravando {}", saida.display()))?;
            println!("pedido gravado em {}", saida.display());
            println!("próximos passos:");
            println!(
                "  zylos nfse --emitente emitente.json emitir {}",
                saida.display()
            );
            println!("  zylos honorarios nota {numero} --anotar \"...\" (número da nota emitida)");
            Ok(0)
        }
        Acao::Registro => {
            let livro = abrir()?;
            let registro = livro.registro()?;
            if registro.is_empty() {
                println!("registro vazio");
                return Ok(0);
            }
            for r in &registro {
                println!(
                    "{}  {}  {}  {}  {}",
                    r.quando, r.quem, r.acao, r.alvo, r.detalhe
                );
            }
            Ok(0)
        }
        Acao::Custa {
            contrato,
            valor,
            descricao,
            dia,
            repetida,
        } => {
            let centavos = contas::ler_reais(&valor)?;
            let mut livro = abrir()?;
            let id =
                livro.anotar_custa(QUEM, contrato, dia, centavos, &descricao, repetida, hoje())?;
            println!("custa {id} anotada: {valor} em {}", data(dia));
            Ok(0)
        }
        Acao::Custas { contrato } => {
            let livro = abrir()?;
            let custas = livro.custas(contrato)?;
            if custas.is_empty() {
                println!("nenhuma custa anotada");
                return Ok(0);
            }
            for c in &custas {
                let cobrada = match c.fatura {
                    Some(n) => format!(" (fatura {n})"),
                    None => String::new(),
                };
                println!(
                    "#{}  {}  {}  {}{}",
                    c.id,
                    data(c.dia),
                    contas::reais(c.centavos),
                    c.descricao,
                    cobrada
                );
            }
            Ok(0)
        }
        Acao::ApagarCusta { custa, motivo } => {
            let mut livro = abrir()?;
            livro.apagar_custa(QUEM, custa, &motivo)?;
            println!("custa {custa} apagada: {motivo}");
            Ok(0)
        }
        Acao::Cronometro { acao } => match acao {
            CronometroAcao::Iniciar {
                contrato,
                descricao,
            } => {
                let mut livro = abrir()?;
                let id =
                    livro.iniciar_cronometro(QUEM, contrato, &descricao, chrono::Utc::now())?;
                println!("cronômetro {id} iniciado");
                Ok(0)
            }
            CronometroAcao::Parar => {
                let c = abrir()?.parar_cronometro(QUEM, chrono::Utc::now())?;
                println!("cronômetro {} parado\n  {}", c.id, como_confirmar(&c));
                Ok(0)
            }
            CronometroAcao::Ver => {
                let cronometros = abrir()?.cronometros()?;
                if cronometros.is_empty() {
                    println!("nenhum cronômetro aberto nem parado");
                }
                for c in &cronometros {
                    let (estado, quando) = match c.fim {
                        None => ("aberto desde", c.inicio),
                        Some(fim) => ("parado em", fim),
                    };
                    println!(
                        "cronômetro {} {estado} {} ({})",
                        c.id,
                        hora_local(quando),
                        c.descricao
                    );
                    if c.fim.is_some() {
                        println!("  {}", como_confirmar(c));
                    }
                }
                Ok(0)
            }
            CronometroAcao::Confirmar { id, tempo, dia } => {
                let minutos = contas::ler_minutos_ate(&tempo, 100_000)?;
                let mut livro = abrir()?;
                let dia = match dia {
                    Some(d) => d,
                    None => {
                        let c = livro
                            .cronometros()?
                            .into_iter()
                            .find(|c| c.id == id)
                            .ok_or_else(|| anyhow::anyhow!("cronômetro {id} não encontrado"))?;
                        c.inicio.with_timezone(&chrono::Local).date_naive()
                    }
                };
                let hora = livro.confirmar_cronometro(QUEM, id, dia, minutos, hoje())?;
                println!(
                    "hora {hora} anotada: {} em {}",
                    contas::horas(minutos),
                    data(dia)
                );
                Ok(0)
            }
            CronometroAcao::Descartar { id, motivo } => {
                let mut livro = abrir()?;
                livro.descartar_cronometro(QUEM, id, &motivo)?;
                println!("cronômetro {id} descartado: {motivo}");
                Ok(0)
            }
        },
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn previa_monta_texto_com_dados_inventados() {
        let mut livro = Livro::em_memoria().expect("livro em memória");
        let contrato = livro
            .criar_contrato(
                "dono",
                &NovoContrato {
                    titulo: "Defesa cível".to_string(),
                    cliente: "Maria Silva".to_string(),
                    processo: None,
                    fixo_centavos: None,
                    fixo_periodicidade: Periodicidade::Unico,
                    hora_centavos: Some(30_000),
                    exito_centesimos: None,
                    inicio: chrono::NaiveDate::from_ymd_opt(2026, 1, 5).expect("data"),
                    regras: Default::default(),
                },
            )
            .expect("contrato");
        livro
            .anotar_horas(
                "dono",
                contrato,
                chrono::NaiveDate::from_ymd_opt(2026, 2, 10).expect("data"),
                90,
                "petição inicial",
                chrono::NaiveDate::from_ymd_opt(2026, 2, 10).expect("data"),
            )
            .expect("hora");
        let previa = livro
            .previa(
                contrato,
                chrono::NaiveDate::from_ymd_opt(2026, 2, 1).expect("data"),
                chrono::NaiveDate::from_ymd_opt(2026, 2, 28).expect("data"),
            )
            .expect("prévia");
        let texto = texto_previa(&previa);
        assert!(texto.contains("prévia da fatura do contrato 1"));
        assert!(texto.contains("01/02/2026 a 28/02/2026"));
        assert!(texto.contains("petição inicial"));
        assert!(texto.contains(&contas::reais(45_000)));
        assert!(texto.contains("total: R$ 450,00"));
    }
}
