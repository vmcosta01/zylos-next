<!-- modelo: z-ai/glm-5.3[1m] -->
use thiserror::Error;
/// Aplica os trechos em ordem sobre o texto original e devolve o novo texto.
pub fn aplicar_trechos(caminho: &str, original: &str, trechos: &[Trecho]) -> Result<String, ErroPatch> {
    // Separa o original em linhas, lembrando se havia '\n' no fim.
    let termina_com_nl = original.ends_with('\n');
    let mut linhas: Vec<String> = original.split('\n').map(|s| s.to_string()).collect();
    if termina_com_nl {
        // split('\n') gera um elemento vazio a mais quando o texto termina com '\n'.
        linhas.pop();
    }
    if linhas.len() == 1 && linhas[0].is_empty() && termina_com_nl {
        linhas.clear();
    }
    let mut pos = 0usize; // índice da linha onde a próxima busca começa
    for (i, trecho) in trechos.iter().enumerate() {
        let numero = i + 1;
        let antes = &trecho.antes;
        let n = antes.len();
        // Se não caber no restante a partir de 'pos', já falha.
        let dica = trecho.dica.clone();
        let dica_fmt = match &dica {
            Some(d) => format!(" (perto de \"{d}\")"),
            None => String::new(),
        };
        // Avança pela dica antes de procurar, se houver.
        let mut inicio = pos;
        if let Some(d) = &dica {
            let mut achou = None;
            for j in inicio..linhas.len() {
                if linhas[j].contains(d.as_str()) {
                    achou = Some(j);
                    break;
                }
            }
            if let Some(j) = achou {
                inicio = j;
            }
        }
        let limite = if trecho.fim_do_arquivo {
            // Só pode casar encostado no fim.
            if linhas.len() >= n { linhas.len() - n } else { 0 }
        } else {
            linhas.len().saturating_sub(n)
        };
        let mut achou: Option<usize> = None;
        let mut modo = 0u8; // 0 = exato, 1 = trim_end, 2 = trim
        'externo: for m in 0..3u8 {
            let mut j = inicio;
            while j <= limite {
                let mut ok = true;
                for k in 0..n {
                    let a = &linhas[j + k];
                    let b = &antes[k];
                    let igual = match m {
                        0 => a == b,
                        1 => a.trim_end() == b.trim_end(),
                        _ => a.trim() == b.trim(),
                    };
                    if !igual {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    achou = Some(j);
                    break 'externo;
                }
                j += 1;
            }
        }
        let onde = match achou {
            Some(j) => j,
            None => {
                // 'antes' vazio: inserção. Na dica (logo depois dela) ou no fim do arquivo.
                if n == 0 {
                    if dica.is_some() {
                        //inicio já aponta para a linha da dica; insere depois dela.
                        inicio + 1
                    } else {
                        linhas.len()
                    }
                } else {
                    return Err(ErroPatch::TrechoNaoAchado {
                        caminho: caminho.to_string(),
                        numero,
                        dica: dica_fmt,
                    });
                }
            }
            Some(j) => j,
        };
        // Remove as linhas de 'antes' e insere as de 'depois'.
        if n > 0 {
            linhas.drain(onde..onde + n);
        }
        for (k, linha) in trecho.depois.iter().enumerate() {
            linhas.insert(onde + k, linha.clone());
        }
        // A próxima busca começa depois do trecho aplicado.
        pos = onde + trecho.depois.len();
    }
    let mut texto = linhas.join("\n");
    if termina_com_nl {
        texto.push('\n');
    }
    Ok(texto)
}

#[cfg(test)]
mod testes_aplicar {
    use super::*;

    fn t(dica: Option<&str>, antes: &[&str], depois: &[&str], fim: bool) -> Trecho {
        Trecho {
            dica: dica.map(|s| s.to_string()),
            antes: antes.iter().map(|s| s.to_string()).collect(),
            depois: depois.iter().map(|s| s.to_string()).collect(),
            fim_do_arquivo: fim,
        }
    }

    #[test]
    fn espacos_no_fim_diferentes_ainda_acham() {
        let original = "a\nb   \nc\n";
        let trecho = t(None, &["b"], &["B"], false);
        let r = aplicar_trechos("x.txt", original, &[trecho]).unwrap();
        assert_eq!(r, "a\nB\nc\n");
    }

    #[test]
    fn trecho_inexistente_da_numero_2() {
        let original = "a\nb\nc\n";
        let t1 = t(None, &["a"], &["A"], false);
        let t2 = t(None, &["zzz"], &["Z"], false);
        let err = aplicar_trechos("x.txt", original, &[t1, t2]).unwrap_err();
        match err {
            ErroPatch::TrechoNaoAchado { numero, .. } => assert_eq!(numero, 2),
            _ => panic!("esperava TrechoNaoAchado"),
        }
    }

    #[test]
    fn dois_trechos_em_sequencia() {
        let original = "a\nb\nc\n";
        let t1 = t(None, &["a"], &["A"], false);
        let t2 = t(None, &["c"], &["C"], false);
        let r = aplicar_trechos("x.txt", original, &[t1, t2]).unwrap();
        assert_eq!(r, "A\nb\nC\n");
    }

    #[test]
    fn sem_nl_final_continua_sem() {
        let original = "a\nb";
        let trecho = t(None, &["b"], &["B"], false);
        let r = aplicar_trechos("x.txt", original, &[trecho]).unwrap();
        assert_eq!(r, "a\nB");
    }

    #[test]
    fn fim_do_arquivo_soh_casa_no_fim() {
        let original = "x\nfim\n";
        let trecho = t(None, &["fim"], &["fim2"], true);
        let r = aplicar_trechos("x.txt", original, &[trecho]).unwrap();
        assert_eq!(r, "x\nfim2\n");
        // Se o trecho só existe no começo, deve falhar.
        let original2 = "fim\nmeio\n";
        let err = aplicar_trechos("x.txt", original2, &[trecho.clone()]).unwrap_err();
        match err {
            ErroPatch::TrechoNaoAchado { .. } => {}
            _ => panic!("esperava TrechoNaoAchado"),
        }
    }

    #[test]
    fn so_com_mais_acrescenta_no_fim() {
        let original = "a\n";
        let trecho = t(None, &[], &["nova"], false);
        let r = aplicar_trechos("x.txt", original, &[trecho]).unwrap();
        assert_eq!(r, "a\nnova\n");
    }

    #[test]
    fn dica_leva_ao_segundo_lugar() {
        let original = "alvo\nmeio\nalvo\n";
        let trecho = t(Some("meio"), &["alvo"], &["TROCA"], false);
        let r = aplicar_trechos("x.txt", original, &[trecho]).unwrap();
        assert_eq!(r, "alvo\nmeio\nTROCA\n");
    }
}

— z-ai/glm-5.3 via GhostCLI · entrada 1169 / saída 2242 tokens
