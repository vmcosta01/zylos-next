//! Nota de economia com travas (F57.12).
//!
//! `zylos-nota-economia m1 <pasta-de-json | execucoes.db> [--regra ccr|encurtar] [--limite N] [--ultimas N]`
//! reprocessa execuções gravadas, sem modelo, com a regra de corte escolhida.
//! `zylos-nota-economia m2 <arquivo.jsonl>...` lê as linhas A/B dos exemplos com modelo real.
//!
//! Imprime a tabela (linhas negativas incluídas) e, na última linha, o JSON da nota com o hash
//! da régua. Sai com 1 quando alguma trava foi violada e com 2 em erro de uso ou leitura.

use std::path::Path;
use zylos_agente::{ccr, economia, Execucao};
use zylos_avaliacao::ler_pasta;
use zylos_avaliacao::nota_economia::{ler_linha_m2, m1, m2, Regra};

/// A visão compacta do CCR (F39.21) para saídas acima de `limite` caracteres.
struct Ccr {
    limite: usize,
    deposito: ccr::DepositoMemoria,
}

impl Regra for Ccr {
    fn nome(&self) -> &str {
        "ccr"
    }
    fn aplicar(&self, _: &str, texto: &str) -> Option<String> {
        ccr::compactar(
            texto,
            self.limite,
            &self.deposito,
            std::time::Instant::now(),
        )
        .map(|c| c.texto)
    }
}

/// O encurtamento de resultados antigos (F25.2): começo e fim, aviso no meio.
struct Encurtar;

impl Regra for Encurtar {
    fn nome(&self) -> &str {
        "encurtar"
    }
    fn aplicar(&self, _: &str, texto: &str) -> Option<String> {
        economia::encurtar_texto(texto)
    }
}

fn sair(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2);
}

fn uso() -> ! {
    sair(
        "uso: zylos-nota-economia m1 <pasta|execucoes.db> [--regra ccr|encurtar] [--limite N] [--ultimas N]\n\
         \x20    zylos-nota-economia m2 <arquivo.jsonl>...\n\
         \x20    zylos-nota-economia cache <pasta|execucoes.db> [--ultimas N]",
    )
}

/// As `ultimas` execuções do banco do zylos, só lendo (o banco pode estar em uso).
fn ler_banco(caminho: &Path, ultimas: usize) -> Result<Vec<Execucao>, String> {
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    let c = rusqlite::Connection::open_with_flags(caminho, flags).map_err(|e| e.to_string())?;
    // O gateway pode estar gravando: espera a vez em vez de falhar na hora.
    c.busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    let mut q = c
        .prepare("SELECT corpo_json FROM execucoes ORDER BY atualizada_em DESC LIMIT ?1")
        .map_err(|e| e.to_string())?;
    let corpos: Vec<String> = q
        .query_map([ultimas as i64], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    // Execução ilegível (de uma versão antiga) fica de fora, como no gateway.
    Ok(corpos
        .iter()
        .filter_map(|c| serde_json::from_str(c).ok())
        .collect())
}

fn numero(v: Option<String>, opcao: &str) -> usize {
    v.and_then(|v| v.parse().ok())
        .unwrap_or_else(|| sair(&format!("{opcao} precisa de um número")))
}

fn rodar_m1(mut args: impl Iterator<Item = String>) -> bool {
    let Some(origem) = args.next() else { uso() };
    let (mut nome_regra, mut limite, mut ultimas) = ("ccr".to_string(), 20_000, 30);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--regra" => nome_regra = args.next().unwrap_or_else(|| uso()),
            "--limite" => limite = numero(args.next(), "--limite"),
            "--ultimas" => ultimas = numero(args.next(), "--ultimas"),
            _ => uso(),
        }
    }
    let origem = Path::new(&origem);
    let execucoes = if origem.is_dir() {
        ler_pasta(origem)
    } else {
        ler_banco(origem, ultimas)
    }
    .unwrap_or_else(|e| sair(&e));
    let regra: Box<dyn Regra> = match nome_regra.as_str() {
        "ccr" => Box::new(Ccr {
            limite,
            deposito: ccr::DepositoMemoria::novo(),
        }),
        "encurtar" => Box::new(Encurtar),
        _ => uso(),
    };
    let nota = m1(&execucoes, regra.as_ref());
    println!("execução  ferramenta  faixa  antes  depois  reler  economia");
    for l in &nota.linhas {
        println!(
            "{}  {}  {}  {}  {}  {}  {}",
            l.execucao,
            l.ferramenta,
            l.faixa.rotulo(),
            l.antes,
            l.depois,
            l.reler,
            l.economia()
        );
    }
    for (faixa, valor, n) in nota.por_faixa() {
        println!(
            "faixa {}: {:.1}% em {n} saídas",
            faixa.rotulo(),
            valor * 100.0
        );
    }
    println!(
        "{} execuções, regra {}: nota M1 {:.1}%, saídas pequenas {} → {} bytes",
        execucoes.len(),
        nota.regra,
        nota.nota() * 100.0,
        nota.pequenas_antes,
        nota.pequenas_depois
    );
    for t in &nota.travas {
        println!("TRAVA: {t}");
    }
    println!(
        "{}",
        serde_json::json!({"medida": "m1", "nota": nota.nota(), "regra": nota.regra,
            "execucoes": execucoes.len(), "hash_regua": nota.hash_regua, "travas": nota.travas})
    );
    nota.travas.is_empty()
}

fn rodar_m2(args: impl Iterator<Item = String>) -> bool {
    let mut linhas = Vec::new();
    for caminho in args {
        let texto = std::fs::read_to_string(&caminho)
            .unwrap_or_else(|e| sair(&format!("não deu para ler {caminho}: {e}")));
        linhas.extend(
            texto
                .lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .filter_map(|v| ler_linha_m2(&v)),
        );
    }
    if linhas.is_empty() {
        sair("nenhuma linha A/B legível");
    }
    let nota = m2(&linhas);
    println!("tarefa  pequena  acerto_sem  acerto_com  tokens_sem  tokens_com  economia  contada");
    for t in &nota.tarefas {
        println!(
            "{}  {}  {}  {}  {:.0}  {:.0}  {:.1}%  {:.1}%",
            t.tarefa,
            t.pequena,
            t.acerto_sem,
            t.acerto_com,
            t.tokens_sem,
            t.tokens_com,
            t.economia * 100.0,
            t.contada * 100.0
        );
    }
    println!(
        "nota M2 {:.1}% em {} tarefas",
        nota.nota() * 100.0,
        nota.tarefas.len()
    );
    for t in &nota.travas {
        println!("TRAVA: {t}");
    }
    println!(
        "{}",
        serde_json::json!({"medida": "m2", "nota": nota.nota(), "tarefas": nota.tarefas.len(),
            "hash_regua": nota.hash_regua, "travas": nota.travas})
    );
    nota.travas.is_empty()
}

/// F57.11 d: acerto do cache e quebras ("prefixo reescrito" > 1.024 tokens) nas execuções
/// gravadas. Falha (saída 1) se alguma execução quebrou o cache.
fn rodar_cache(mut args: impl Iterator<Item = String>) -> bool {
    let Some(origem) = args.next() else { uso() };
    let mut ultimas = 30;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--ultimas" => ultimas = numero(args.next(), "--ultimas"),
            _ => uso(),
        }
    }
    let origem = Path::new(&origem);
    let execucoes = if origem.is_dir() {
        ler_pasta(origem)
    } else {
        ler_banco(origem, ultimas)
    }
    .unwrap_or_else(|e| sair(&e));
    let mut total = zylos_agente::cache_prefixo::MedidaCache::default();
    println!("execução  chamadas  acerto  quebras");
    for e in &execucoes {
        let m = zylos_agente::cache_prefixo::medir(&e.passos);
        if m.chamadas == 0 {
            continue;
        }
        let acerto = m
            .acerto()
            .map_or("-".into(), |a| format!("{:.1}%", a * 100.0));
        let quebras: Vec<String> = m
            .quebras
            .iter()
            .map(|q| format!("passo {}: {} tokens", q.passo, q.tokens))
            .collect();
        println!("{}  {}  {acerto}  {}", e.id, m.chamadas, quebras.join("; "));
        total.chamadas += m.chamadas;
        total.comparadas += m.comparadas;
        total.entrada_total += m.entrada_total;
        total.cache_lido_total += m.cache_lido_total;
        total.cache_escrito_total += m.cache_escrito_total;
        total.quebras.extend(m.quebras);
    }
    let acerto = total.acerto();
    println!(
        "{} execuções, {} chamadas: acerto do cache {}, {} quebras em {} comparações",
        execucoes.len(),
        total.chamadas,
        acerto.map_or("-".into(), |a| format!("{:.1}%", a * 100.0)),
        total.quebras.len(),
        total.comparadas
    );
    println!(
        "{}",
        serde_json::json!({"medida": "cache", "acerto": acerto, "chamadas": total.chamadas,
            "comparadas": total.comparadas, "quebras": total.quebras.len()})
    );
    total.quebras.is_empty()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let passou = match args.next().as_deref() {
        Some("m1") => rodar_m1(args),
        Some("m2") => rodar_m2(args),
        Some("cache") => rodar_cache(args),
        _ => uso(),
    };
    if !passou {
        std::process::exit(1);
    }
}
