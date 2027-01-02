//! Prova se um programa é mais rápido que outro (F98.6): duas versões do motor do Qwen4, por
//! exemplo, com o mesmo modelo e o mesmo texto.

use zylos_medicao::disputa::{Ate, Comparacao, Disputa, Passo, Vez};
use zylos_medicao::prova::Parecer;

use super::{imprimir_json, pasta_atual, regras, semente, Leitura, Opcoes};

pub async fn rodar(mut o: Opcoes) -> Result<bool, String> {
    let original = o.exigir("--original")?;
    let mudanca = o.exigir("--mudanca")?;
    let (regras, sentido) = regras(&mut o)?;
    let leitura = Leitura::das_opcoes(&mut o)?;
    let tolerancia = o.numero("--tolerancia")?.unwrap_or(0.0);
    let confere = !o.chave("--sem-conferencia");
    let json = o.chave("--json");
    o.fim()?;
    if confere && leitura.nota.is_some() && leitura.resultado.is_none() {
        return Err(
            "diga que linha é o resultado (--resultado PREFIXO) ou use --sem-conferencia".into(),
        );
    }
    let argv = |programa: String| {
        let mut v = vec![programa];
        v.extend(o.resto.iter().cloned());
        v
    };
    let (original, mudanca) = (argv(original), argv(mudanca));
    let pasta = pasta_atual()?;
    let mut regua = None;
    let mut disputa = Disputa::nova(regras, sentido, semente(), Ate::Decidir);
    if confere {
        disputa = disputa.conferindo(&mut regua, tolerancia);
    }
    loop {
        let quem = match disputa.vez() {
            Vez::Original => &original,
            Vez::Mudanca => &mudanca,
        };
        let a = leitura.medir(quem, &pasta).await?;
        if confere && a.resultado.trim().is_empty() {
            return Err(format!(
                "{} não imprimiu resultado nenhum para conferir",
                quem[0]
            ));
        }
        match disputa.anotar(a)? {
            Passo::Segue => {}
            Passo::ResultadoMudou(motivo) => {
                println!("não serve: o resultado mudou. {motivo}");
                return Ok(false);
            }
            Passo::Fim(c) => {
                if json {
                    imprimir_json(&c)?;
                } else {
                    println!("{}", relato(&c));
                }
                return Ok(c.parecer == Parecer::Provada);
            }
        }
    }
}

fn relato(c: &Comparacao) -> String {
    let r = &c.resumo;
    let notas = format!(
        "original {:.3}, mudança {:.3}; venceu {} de {} rodadas",
        c.nota_original, c.nota, r.vitorias, r.rodadas
    );
    match &c.parecer {
        Parecer::NaoProvada { motivo } => format!("não provado: {motivo} ({notas})"),
        _ => format!(
            "provado: ganho de {:.1}%, pelo menos {:.1}% ({notas})",
            r.ganho * 100.0,
            r.ganho_piso * 100.0
        ),
    }
}
