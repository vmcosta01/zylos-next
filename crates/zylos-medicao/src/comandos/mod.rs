//! Os comandos da F98: rodam programas e entregam as medidas às regras do pacote.

mod comparar;
mod crescimento;
mod memoria;
mod opcoes;
mod regressao;

use std::path::Path;
use std::time::Duration;

use zylos_medicao::disputa::Amostra;
use zylos_medicao::prova::{Regras, Sentido};
use zylos_processos::arvore;

use opcoes::Opcoes;

/// Ajuda dos comandos. Tudo depois de `--` é o que roda.
pub const USO: &str = "
     zylos-medicao comparar --original PROG --mudanca PROG [--nota PREFIXO] [--resultado PREFIXO | --sem-conferencia] -- ARGS
         Prova se a mudança é mais rápida que o original. Os dois recebem os mesmos ARGS.
     zylos-medicao regressao --boa REV --lenta REV [--repo DIR] [--preparar CMD] [--nota PREFIXO] -- CMD
         Acha a versão que deixou CMD lento. {compilados} vira a pasta compilada de cada versão.
     zylos-medicao memoria --servico CMD [--lotes 10] [--por-lote 20] -- TRABALHO
         Repete TRABALHO e acusa a memória do serviço que não para de crescer.
     zylos-medicao crescimento --tamanhos 1000,2000,4000,8000 [--prever N] -- CMD {n}
         Diz se dobrar os dados dobra, quadruplica ou não muda o tempo.
     Comuns: --limite-s 600, --maior (nota maior é melhor), --minimo-pct 3, --tolerancia 0, --json
     CMD com espaço dentro de um argumento: escreva como lista JSON, [\"prog\",\"um argumento\"].
     Saída: 0 provado ou sem problema, 1 não provado ou problema achado, 2 não deu para medir.
";

/// Roda um comando da F98 e devolve o código de saída.
pub fn principal(nome: &str, args: &[String]) -> i32 {
    let fazer = async {
        let o = Opcoes::ler(args)?;
        match nome {
            "comparar" => comparar::rodar(o).await,
            "crescimento" => crescimento::rodar(o).await,
            "memoria" => memoria::rodar(o).await,
            _ => regressao::rodar(o).await,
        }
    };
    let feito = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())
        .and_then(|rt| rt.block_on(fazer));
    match feito {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("erro: {e}");
            2
        }
    }
}

/// Como ler a saída de uma execução.
struct Leitura {
    /// Linha com a nota; sem prefixo, a nota é o tempo em milissegundos.
    nota: Option<String>,
    /// Linhas que são o resultado; sem prefixo, a saída inteira.
    resultado: Option<String>,
    limite: Duration,
}

impl Leitura {
    fn das_opcoes(o: &mut Opcoes) -> Result<Leitura, String> {
        Ok(Leitura {
            nota: o.texto("--nota"),
            resultado: o.texto("--resultado"),
            limite: Duration::from_secs(o.numero("--limite-s")?.unwrap_or(600)),
        })
    }

    /// Roda `argv` em `pasta` e lê a medida.
    async fn medir(&self, argv: &[String], pasta: &Path) -> Result<Amostra, String> {
        let e = arvore::medir(comando(argv, pasta)?, self.limite).await?;
        let nome = &argv[0];
        let Some(status) = e.status else {
            return Err(format!("{nome} passou de {} s", self.limite.as_secs()));
        };
        let saida = String::from_utf8_lossy(&e.stdout);
        if !status.success() {
            let erro = String::from_utf8_lossy(&e.stderr);
            let fim: Vec<&str> = erro.lines().rev().take(5).collect();
            let fim: Vec<&str> = fim.into_iter().rev().collect();
            return Err(format!("{nome} falhou ({status}): {}", fim.join("\n")));
        }
        let com = |prefixo: &str| {
            let linhas = saida.lines().map(str::trim);
            linhas
                .filter(|l| l.starts_with(prefixo))
                .collect::<Vec<_>>()
        };
        let nota = match &self.nota {
            None => e.duracao.as_secs_f64() * 1000.0,
            Some(p) => com(p)
                .last()
                .and_then(|l| l[p.len()..].trim().parse().ok())
                .ok_or_else(|| format!("{nome} não imprimiu uma linha `{p} número`"))?,
        };
        Ok(Amostra {
            nota,
            pico_kb: e.pico_kb,
            resultado: match &self.resultado {
                Some(p) => com(p).join("\n"),
                None => saida.into_owned(),
            },
        })
    }
}

fn comando(argv: &[String], pasta: &Path) -> Result<tokio::process::Command, String> {
    let (programa, args) = argv.split_first().ok_or("falta o comando depois de --")?;
    let mut c = tokio::process::Command::new(programa);
    c.args(args).current_dir(pasta);
    Ok(c)
}

/// As regras da prova e o sentido da nota.
fn regras(o: &mut Opcoes) -> Result<(Regras, Sentido), String> {
    let mut r = Regras::default();
    if let Some(pct) = o.numero::<f64>("--minimo-pct")? {
        r.ganho_minimo = pct / 100.0;
    }
    r.validar()?;
    let sentido = if o.chave("--maior") {
        Sentido::Maior
    } else {
        Sentido::Menor
    };
    Ok((r, sentido))
}

/// A semente do sorteio: muda a cada vez que o comando roda.
fn semente() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64)
}

fn pasta_atual() -> Result<std::path::PathBuf, String> {
    std::env::current_dir().map_err(|e| e.to_string())
}

/// Uma linha JSON na saída.
fn imprimir_json(v: &impl serde::Serialize) -> Result<(), String> {
    println!("{}", serde_json::to_string(v).map_err(|e| e.to_string())?);
    Ok(())
}
