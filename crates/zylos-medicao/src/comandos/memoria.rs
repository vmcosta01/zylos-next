//! Sobe um serviço, repete o trabalho em lotes e acusa a memória que não para (F98.8).

use std::process::Stdio;
use std::time::{Duration, Instant};

use zylos_medicao::memoria::{julgar, LOTES};
use zylos_processos::arvore::{self, Arvore};

use super::{comando, imprimir_json, pasta_atual, Leitura, Opcoes};

/// Tempo para o serviço aceitar o primeiro trabalho.
const ABRIR: Duration = Duration::from_secs(120);
/// Descanso antes de olhar a memória, para o que foi solto voltar ao sistema.
const DESCANSO: Duration = Duration::from_millis(300);
/// Leituras por lote; vale a mediana. Um serviço que abre outro programa aparece, por um
/// instante, com a memória em dobro.
const LEITURAS: usize = 9;
const ENTRE_LEITURAS: Duration = Duration::from_millis(20);

pub async fn rodar(mut o: Opcoes) -> Result<bool, String> {
    let servico = o.comando("--servico")?.ok_or("falta --servico")?;
    let lotes = o.numero("--lotes")?.unwrap_or(LOTES);
    let por_lote: usize = o.numero("--por-lote")?.unwrap_or(20);
    let minimo_kb = o.numero("--minimo-kb")?.unwrap_or(256.0);
    let leitura = Leitura::das_opcoes(&mut o)?;
    let json = o.chave("--json");
    o.fim()?;
    let pasta = pasta_atual()?;

    let mut c = comando(&servico, &pasta)?;
    arvore::preparar(&mut c);
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .kill_on_drop(true);
    let mut filho = c
        .spawn()
        .map_err(|e| format!("não consegui abrir {}: {e}", servico[0]))?;
    // Ao sair desta função, a árvore morre com tudo o que o serviço abriu.
    let arvore = Arvore::prender(&filho).map_err(|e| format!("sem árvore de processos: {e}"))?;

    let inicio = Instant::now();
    while let Err(e) = leitura.medir(&o.resto, &pasta).await {
        if inicio.elapsed() > ABRIR {
            return Err(format!("o serviço não ficou pronto: {e}"));
        }
        if let Ok(Some(s)) = filho.try_wait() {
            return Err(format!("o serviço fechou ao abrir ({s})"));
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let mut kb = Vec::with_capacity(lotes);
    for _ in 0..lotes {
        for _ in 0..por_lote {
            leitura.medir(&o.resto, &pasta).await?;
        }
        tokio::time::sleep(DESCANSO).await;
        if let Ok(Some(s)) = filho.try_wait() {
            return Err(format!("o serviço fechou no meio ({s})"));
        }
        kb.push(memoria_tipica(&arvore).await?);
    }
    let laudo = julgar(&kb, minimo_kb)?;
    if json {
        imprimir_json(&laudo)?;
    } else {
        println!("memória depois de cada lote, em KB: {kb:?}");
        if laudo.cresce {
            println!(
                "a memória não para de crescer: {:.0} KB a cada {por_lote} vezes",
                laudo.kb_por_lote
            );
        } else {
            println!("a memória parou de crescer");
        }
    }
    Ok(!laudo.cresce)
}

async fn memoria_tipica(arvore: &Arvore) -> Result<u64, String> {
    let mut kb = [0; LEITURAS];
    for k in &mut kb {
        tokio::time::sleep(ENTRE_LEITURAS).await;
        *k = arvore
            .memoria_agora_kb()
            .ok_or("este sistema não diz a memória do serviço")?;
    }
    kb.sort_unstable();
    Ok(kb[LEITURAS / 2])
}
