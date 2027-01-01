//! Mede vários tamanhos de entrada e diz como o tempo cresce (F98.10).

use zylos_medicao::crescimento::{ajustar, Forma};

use super::{imprimir_json, pasta_atual, Leitura, Opcoes};

/// Vezes que cada tamanho é medido; vale a menor, que tem menos interferência.
const REPETICOES: usize = 5;

pub async fn rodar(mut o: Opcoes) -> Result<bool, String> {
    let tamanhos = o
        .exigir("--tamanhos")?
        .split(',')
        .map(|t| t.trim().parse::<u64>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("--tamanhos: {e}"))?;
    let prever: Option<u64> = o.numero("--prever")?;
    let leitura = Leitura::das_opcoes(&mut o)?;
    let json = o.chave("--json");
    o.fim()?;
    if !o.resto.iter().any(|a| a.contains("{n}")) {
        return Err("o comando tem de ter {n}, que vira o tamanho da entrada".into());
    }
    let pasta = pasta_atual()?;
    let mut menores = vec![f64::INFINITY; tamanhos.len()];
    // Uma volta por todos os tamanhos de cada vez, para uma lentidão passageira não cair toda
    // num tamanho só.
    for _ in 0..REPETICOES {
        for (n, menor) in tamanhos.iter().zip(&mut menores) {
            let argv: Vec<String> = o
                .resto
                .iter()
                .map(|a| a.replace("{n}", &n.to_string()))
                .collect();
            *menor = menor.min(leitura.medir(&argv, &pasta).await?.nota);
        }
    }
    let pontos: Vec<(f64, f64)> = tamanhos.iter().map(|&n| n as f64).zip(menores).collect();
    let curva = ajustar(&pontos)?;
    if json {
        imprimir_json(&curva)?;
    } else {
        for (n, t) in &pontos {
            println!("{n}: {t:.1}");
        }
        println!("{}", frase(curva.forma));
    }
    if let Some(n) = prever {
        println!("previsto para {n}: {:.1}", curva.prever(n as f64));
    }
    Ok(matches!(curva.forma, Forma::Constante | Forma::Linear))
}

fn frase(f: Forma) -> &'static str {
    match f {
        Forma::Constante => "constante: o tamanho quase não muda o tempo",
        Forma::Linear => "linear: dobrar os dados dobra o tempo",
        Forma::Quadratico => "quadrático: dobrar os dados quadruplica o tempo",
        Forma::Cubico => "cúbico: dobrar os dados multiplica o tempo por oito",
    }
}
