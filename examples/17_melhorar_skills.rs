//! 17 — Melhoria de skills com modelos reais (36.8): o laço de melhoria nos dois modos,
//! paralelo e sequencial, sobre as N menores skills de `skills/`.
//!
//! `ZYLOS_BENCH_SKILLS=20 ZYLOS_BOT=<bot> cargo run -p zylos-exemplos --example 17_melhorar_skills`
//!
//! Metas do plano: (a) o sequencial resolve ≥ 5 skills que o paralelo recusa; (b) o paralelo é
//! ≥ 40% mais rápido nas que os dois resolvem. "Resolver" = o laço aceitou ao menos uma edição.
//! Mede e imprime; meta não cumprida aparece como tal, mas não falha o exemplo.
//!
//! Ambiente: `ZYLOS_BENCH_SKILLS` (N; ausente = pulado, assim a rodada noturna não roda isto),
//! `ZYLOS_BOT` (modelo que responde os casos), `ZYLOS_BENCH_PROPONENTE` (escreve as variações;
//! padrão o bot), `ZYLOS_BENCH_JUIZ` (gera os casos e julga; padrão o proponente),
//! `ZYLOS_BENCH_SAIDA` (padrão `target/bench-skills.json`) e `ZYLOS_BENCH_CASOS` (casos
//! gerados, reusados se já existem; padrão `target/bench-skills-casos`),
//! `ZYLOS_BENCH_SIMULTANEAS` (skills ao mesmo tempo, padrão 4) e `ZYLOS_BENCH_K` (rodadas por
//! caso, padrão 1).

use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use serde_json::json;
use zylos_agente::{Cerebro, CerebroProvedor};
use zylos_evolucao::laco::{rodar_laco, ConfigLaco};
use zylos_evolucao::modos::ModoLaco;
use zylos_evolucao::proponente::{Alvo, AvaliadorModelo, CasoHeldout, ProponenteModelo};
use zylos_evolucao::{Evolucao, LivroEmMemoria, Nivel, Pastas, Politica};
use zylos_pensar::conversa::Mensagem;

/// Uma rodada (skill × modo).
#[derive(Debug, Clone, Serialize)]
struct Linha {
    skill: String,
    modo: &'static str,
    resolvida: bool,
    aceitos: usize,
    rodadas: u32,
    segundos: f64,
    fim: Option<String>,
    erro: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct Resumo {
    so_sequencial: Vec<String>,
    meta_a: bool,
    ambos: Vec<String>,
    media_paralelo: Option<f64>,
    media_sequencial: Option<f64>,
    ganho_paralelo: Option<f64>,
    meta_b: bool,
}

#[derive(Debug, Deserialize)]
struct CasoGerado {
    pergunta: String,
    rubrica: String,
}

/// As N skills de menor `SKILL.md` (bytes; empate pelo nome), com o texto.
fn menores_skills(pasta: &Path, n: usize) -> Vec<(String, String)> {
    let mut v: Vec<(u64, String)> = std::fs::read_dir(pasta)
        .map(|it| {
            it.flatten()
                .filter_map(|e| {
                    let md = e.path().join("SKILL.md");
                    let bytes = std::fs::metadata(&md).ok()?.len();
                    Some((bytes, e.file_name().to_string_lossy().into_owned()))
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.into_iter()
        .take(n)
        .filter_map(|(_, nome)| {
            let texto = std::fs::read_to_string(pasta.join(&nome).join("SKILL.md")).ok()?;
            Some((nome, texto))
        })
        .collect()
}

/// Do primeiro `[` ao último `]`, como JSON.
fn extrair_casos(texto: &str) -> Option<Vec<CasoGerado>> {
    let ini = texto.find('[')?;
    let fim = texto.rfind(']')?;
    serde_json::from_str(texto.get(ini..=fim)?).ok()
}

fn resumir(linhas: &[Linha]) -> Resumo {
    // skill -> (resolvida no paralelo, segundos, resolvida no sequencial, segundos)
    let mut por: BTreeMap<&str, [(bool, f64); 2]> = BTreeMap::new();
    for l in linhas.iter().filter(|l| l.erro.is_none()) {
        let i = usize::from(l.modo == "sequencial");
        por.entry(&l.skill).or_default()[i] = (l.resolvida, l.segundos);
    }
    let so_sequencial: Vec<String> = por
        .iter()
        .filter(|(_, [p, s])| s.0 && !p.0)
        .map(|(k, _)| k.to_string())
        .collect();
    let ambos: Vec<&[(bool, f64); 2]> = por.values().filter(|[p, s]| p.0 && s.0).collect();
    let media = |i: usize| {
        (!ambos.is_empty()).then(|| ambos.iter().map(|m| m[i].1).sum::<f64>() / ambos.len() as f64)
    };
    let (mp, ms) = (media(0), media(1));
    let ganho = match (mp, ms) {
        (Some(p), Some(s)) if s > 0.0 => Some(1.0 - p / s),
        _ => None,
    };
    Resumo {
        meta_a: so_sequencial.len() >= 5,
        so_sequencial,
        ambos: por
            .iter()
            .filter(|(_, [p, s])| p.0 && s.0)
            .map(|(k, _)| k.to_string())
            .collect(),
        media_paralelo: mp,
        media_sequencial: ms,
        ganho_paralelo: ganho,
        meta_b: ganho.is_some_and(|g| g >= 0.40),
    }
}

fn cerebro_do_bot(nome: &str) -> Result<Arc<dyn Cerebro>, Box<dyn Error>> {
    let cfg = zylos_pensar::Config::do_ambiente();
    let bot = zylos_pensar::preparar(&cfg, &|n| std::env::var(n).ok(), nome)
        .map_err(|e| format!("não preparou o bot {nome}: {e}"))?;
    println!("({nome}: {}/{})", bot.provedor.nome, bot.modelo);
    Ok(Arc::new(CerebroProvedor::novo(
        zylos_pensar::cliente_provedor()?,
        &bot,
    )))
}

/// Pede ao juiz 8 casos para a skill (duas tentativas) e guarda em `arquivo`.
async fn gerar_casos(
    juiz: &Arc<dyn Cerebro>,
    skill: &str,
    texto: &str,
    arquivo: &Path,
) -> Option<Vec<CasoHeldout>> {
    if let Some(c) = std::fs::read_to_string(arquivo)
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<CasoHeldout>>(&t).ok())
        .filter(|c| !c.is_empty())
    {
        return Some(c);
    }
    let pedido = format!(
        "Skill (SKILL.md):\n\n{texto}\n\nCrie um array JSON de exatamente 8 objetos \
         {{\"pergunta\": \"...\", \"rubrica\": \"...\"}}: pedidos realistas de uma pessoa para \
         os quais esta skill foi feita e, na rubrica, a regra ESPECÍFICA da skill que uma \
         resposta genérica (sem a skill) quebraria. Responda só com o JSON."
    );
    for _ in 0..2 {
        let r = juiz
            .pensar(
                "Você cria casos de teste. Responda só com JSON.",
                &[Mensagem::usuario(pedido.clone())],
                &[],
            )
            .await;
        let Some(gerados) = r.ok().and_then(|r| extrair_casos(&r.texto())) else {
            continue;
        };
        if gerados.len() != 8 {
            continue;
        }
        let casos: Vec<CasoHeldout> = gerados
            .into_iter()
            .enumerate()
            .map(|(i, c)| CasoHeldout {
                id: format!("{skill}-c{i}"),
                grupo: skill.to_string(),
                separado: i % 2 == 0,
                pergunta: c.pergunta,
                deve_conter: vec![],
                nao_pode_conter: vec![],
                rubrica: Some(c.rubrica),
                ensaio: None,
            })
            .collect();
        if let Ok(t) = serde_json::to_string_pretty(&casos) {
            let _ = std::fs::write(arquivo, t);
        }
        return Some(casos);
    }
    None
}

#[derive(Clone)]
struct Modelos {
    bot: Arc<dyn Cerebro>,
    proponente: Arc<dyn Cerebro>,
    juiz: Arc<dyn Cerebro>,
}

async fn rodada(
    m: &Modelos,
    skill: &str,
    texto_skill: &str,
    casos: &[CasoHeldout],
    modo: ModoLaco,
    k: u32,
) -> Linha {
    let nome_modo = match modo {
        ModoLaco::Paralelo => "paralelo",
        ModoLaco::Sequencial => "sequencial",
    };
    let mut linha = Linha {
        skill: skill.to_string(),
        modo: nome_modo,
        resolvida: false,
        aceitos: 0,
        rodadas: 0,
        segundos: 0.0,
        fim: None,
        erro: None,
    };
    let dir = match tempfile::tempdir() {
        Ok(d) => d,
        Err(e) => {
            linha.erro = Some(e.to_string());
            return linha;
        }
    };
    let ev = match Evolucao::abrir_com_teto(
        Pastas::na_casa(dir.path()),
        Politica {
            nivel: Nivel::Sozinho,
        },
        Arc::new(LivroEmMemoria::default()),
        100.0,
    ) {
        Ok(ev) => ev,
        Err(e) => {
            linha.erro = Some(e.to_string());
            return linha;
        }
    };
    let texto = Arc::new(Mutex::new(texto_skill.to_string()));
    let exemplos = casos
        .iter()
        .filter(|c| !c.separado)
        .map(|c| {
            format!(
                "Pedido: {}\nRegra que a resposta deve seguir: {}",
                c.pergunta,
                c.rubrica.as_deref().unwrap_or_default()
            )
        })
        .collect();
    let prop = ProponenteModelo {
        cerebro: m.proponente.clone(),
        alvo: Alvo {
            skill: skill.to_string(),
            falha_alvo: skill.to_string(),
            exemplos,
            propria: true,
            modo,
        },
        texto_atual: texto.clone(),
        por_rodada: 3,
    };
    let av = AvaliadorModelo::novo(m.bot.clone(), casos.to_vec(), texto.clone())
        .com_juiz(m.juiz.clone());
    let aval: Vec<_> = casos.iter().map(|c| c.para_aval()).collect();
    let cfg = ConfigLaco {
        id: format!("bench-{skill}"),
        dominio: skill.to_string(),
        modo,
        sub_teto_usd: 5.0,
        usd_por_milhao: 1.0,
        suporte_do_alvo: casos.len(),
        regras: zylos_evolucao::portao::Regras {
            rodadas_total: 6,
            k,
            ..Default::default()
        },
    };
    let adotado = texto.clone();
    let mut adotar = move |c: &zylos_evolucao::portao::Candidato| {
        *adotado.lock().unwrap_or_else(|e| e.into_inner()) = c.texto.clone();
    };
    let t = Instant::now();
    let hoje = zylos_evolucao::orcamento::hoje_local();
    let r = rodar_laco(&ev, &cfg, &prop, &av, &aval, hoje, &mut adotar).await;
    linha.segundos = t.elapsed().as_secs_f64();
    match r {
        Ok(r) => {
            linha.resolvida = !r.aceitos.is_empty();
            linha.aceitos = r.aceitos.len();
            linha.rodadas = r.rodadas;
            linha.fim = Some(format!("{:?}", r.fim));
        }
        Err(e) => linha.erro = Some(e.to_string()),
    }
    linha
}

/// Gera (ou reusa) os casos da skill e roda os dois modos, paralelo e depois sequencial.
async fn uma_skill(
    m: &Modelos,
    pasta_casos: &str,
    skill: String,
    texto: String,
    k: u32,
) -> Vec<Linha> {
    let arquivo = Path::new(pasta_casos).join(format!("{skill}.json"));
    let Some(casos) = gerar_casos(&m.juiz, &skill, &texto, &arquivo).await else {
        println!("{skill}: sem casos (o juiz não devolveu JSON válido)");
        return vec![Linha {
            skill,
            modo: "-",
            resolvida: false,
            aceitos: 0,
            rodadas: 0,
            segundos: 0.0,
            fim: None,
            erro: Some("casos".into()),
        }];
    };
    let mut linhas = Vec::new();
    for modo in [ModoLaco::Paralelo, ModoLaco::Sequencial] {
        let l = rodada(m, &skill, &texto, &casos, modo, k).await;
        println!(
            "{:<28} {:<10} resolvida={} aceitos={} rodadas={} {:.1}s {}",
            l.skill,
            l.modo,
            l.resolvida,
            l.aceitos,
            l.rodadas,
            l.segundos,
            l.erro.as_deref().or(l.fim.as_deref()).unwrap_or_default()
        );
        linhas.push(l);
    }
    linhas
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    let n: usize = var("ZYLOS_BENCH_SKILLS")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);
    let Some(bot) = var("ZYLOS_BOT").filter(|_| n > 0) else {
        println!("17_melhorar_skills: pulado (ZYLOS_BENCH_SKILLS ou ZYLOS_BOT não definido)");
        return Ok(());
    };
    let proponente = var("ZYLOS_BENCH_PROPONENTE").unwrap_or_else(|| bot.clone());
    let juiz = var("ZYLOS_BENCH_JUIZ").unwrap_or_else(|| proponente.clone());
    let saida = var("ZYLOS_BENCH_SAIDA").unwrap_or_else(|| "target/bench-skills.json".into());
    let pasta_casos =
        var("ZYLOS_BENCH_CASOS").unwrap_or_else(|| "target/bench-skills-casos".into());
    std::fs::create_dir_all(&pasta_casos)?;
    // Skills ao mesmo tempo e rodadas por caso (pass^k); k = 1 deixa a medição viável.
    let simultaneas: usize = var("ZYLOS_BENCH_SIMULTANEAS")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(4)
        .max(1);
    let k: u32 = var("ZYLOS_BENCH_K")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(1)
        .max(1);
    let modelos = Modelos {
        bot: cerebro_do_bot(&bot)?,
        proponente: cerebro_do_bot(&proponente)?,
        juiz: cerebro_do_bot(&juiz)?,
    };
    let nomes = |c: &Arc<dyn Cerebro>| format!("{}/{}", c.provedor(), c.modelo());

    // Várias skills ao mesmo tempo (cada uma roda os dois modos em sequência, com o mesmo
    // ambiente): uma chamada por vez a um modelo real levava ~35 min por laço.
    let mut fila: std::collections::VecDeque<(String, String)> =
        menores_skills(Path::new("skills"), n).into();
    let mut tarefas = tokio::task::JoinSet::new();
    let mut linhas = Vec::new();
    loop {
        while tarefas.len() < simultaneas {
            let Some((skill, texto)) = fila.pop_front() else {
                break;
            };
            let (m, pasta) = (modelos.clone(), pasta_casos.clone());
            tarefas.spawn(async move { uma_skill(&m, &pasta, skill, texto, k).await });
        }
        match tarefas.join_next().await {
            Some(Ok(ls)) => linhas.extend(ls),
            Some(Err(e)) => println!("tarefa caiu: {e}"),
            None => break,
        }
    }
    linhas.sort_by(|a, b| (&a.skill, a.modo).cmp(&(&b.skill, b.modo)));

    let r = resumir(&linhas);
    let estado = |ok: bool| if ok { "cumprida" } else { "NÃO cumprida" };
    println!(
        "\nMeta (a), sequencial resolve ≥ 5 que o paralelo recusa: {} ({}: {})",
        estado(r.meta_a),
        r.so_sequencial.len(),
        r.so_sequencial.join(", ")
    );
    match r.ganho_paralelo {
        Some(g) => println!(
            "Meta (b), paralelo ≥ 40% mais rápido nas {} que ambos resolvem: {} ({:.0}%)",
            r.ambos.len(),
            estado(r.meta_b),
            g * 100.0
        ),
        None => println!("Meta (b): NÃO medida (nenhuma skill resolvida pelos dois modos)"),
    }
    let relatorio = json!({
        "modelos": {
            "bot": nomes(&modelos.bot),
            "proponente": nomes(&modelos.proponente),
            "juiz": nomes(&modelos.juiz),
        },
        "rodadas": linhas,
        "resumo": r,
    });
    if let Some(pai) = Path::new(&saida).parent() {
        std::fs::create_dir_all(pai)?;
    }
    std::fs::write(&saida, serde_json::to_string_pretty(&relatorio)?)?;
    println!("relatório: {saida}");
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linha(skill: &str, modo: &'static str, resolvida: bool, segundos: f64) -> Linha {
        Linha {
            skill: skill.into(),
            modo,
            resolvida,
            aceitos: usize::from(resolvida),
            rodadas: 1,
            segundos,
            fim: None,
            erro: None,
        }
    }

    #[test]
    fn escolhe_as_menores_com_empate_pelo_nome() {
        let dir = tempfile::tempdir().expect("tempdir");
        for (nome, tam) in [("bbb", 300), ("aaa", 300), ("ccc", 900), ("ddd", 100)] {
            let p = dir.path().join(nome);
            std::fs::create_dir_all(&p).expect("pasta");
            std::fs::write(p.join("SKILL.md"), "x".repeat(tam)).expect("skill");
        }
        std::fs::create_dir_all(dir.path().join("sem-skill")).expect("pasta");
        let nomes: Vec<String> = menores_skills(dir.path(), 3)
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(nomes, ["ddd", "aaa", "bbb"]);
        assert!(menores_skills(dir.path(), 0).is_empty());
    }

    #[test]
    fn extrai_casos_com_prosa_em_volta() {
        let t = "Aqui:\n```json\n[{\"pergunta\":\"p\",\"rubrica\":\"r\"}]\n```";
        let c = extrair_casos(t).expect("casos");
        assert_eq!((c[0].pergunta.as_str(), c[0].rubrica.as_str()), ("p", "r"));
        assert!(extrair_casos("sem array").is_none());
        assert!(extrair_casos("[{\"pergunta\":}]").is_none());
        assert!(extrair_casos("] ao contrário [").is_none());
    }

    #[test]
    fn calcula_as_metas() {
        let mut linhas = Vec::new();
        for s in ["a", "b", "c", "d", "e"] {
            linhas.push(linha(s, "paralelo", false, 10.0));
            linhas.push(linha(s, "sequencial", true, 20.0));
        }
        linhas.push(linha("f", "paralelo", true, 5.0));
        linhas.push(linha("f", "sequencial", true, 10.0));
        let r = resumir(&linhas);
        assert_eq!(r.so_sequencial, ["a", "b", "c", "d", "e"]);
        assert!(r.meta_a);
        assert_eq!(r.ambos, ["f"]);
        assert_eq!(r.ganho_paralelo, Some(0.5));
        assert!(r.meta_b);
        let r = resumir(&linhas[..2]);
        assert!(!r.meta_a && !r.meta_b && r.ganho_paralelo.is_none());
    }
}
