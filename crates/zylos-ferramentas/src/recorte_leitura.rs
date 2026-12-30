//! Leitura de arquivo inteiro sem faixa de linhas: recorte (CÓRTEX C4).
//!
//! Quando o agente pede o arquivo inteiro, sem `inicio_linha`/`max_linhas`,
//! o conteúdo pode ser enorme demais para caber no contexto. Este módulo
//! garante que a string devolvida nunca passe do orçamento de bytes,
//! preservando linhas inteiras e avisando o que foi cortado.

/// Máximo, em bytes, permitido ao ler um arquivo inteiro sem pedir faixa de linhas.
pub const MAX_LEITURA_SEM_FAIXA: usize = 20_000;

/// Bytes guardados do orçamento para o aviso de corte (o aviso tem menos de 200 bytes).
pub const RESERVA_NOTA: usize = 200;

/// Recorta `texto` para caber em `limite` bytes.
///
/// Devolve `None` quando `texto.len() <= limite`, isto é, quando não há nada a recortar.
///
/// Caso contrário devolve `Some(String)` contendo as primeiras linhas inteiras de
/// `texto` (separadas por `\n`), somando o `\n` de cada linha ao orçamento de `limite`.
/// A primeira linha sempre entra: se ela sozinha passar de `limite`, entra cortada na
/// maior fronteira de caractere UTF-8 válida que caiba em `limite`. Em seguida é
/// acrescentada uma linha de aviso com o número de linhas mostradas, o total de linhas
/// e a quantidade de bytes usados. As linhas ocupam até `limite - RESERVA_NOTA` bytes, para
/// que linhas e aviso juntos nunca passem de `limite`.
pub fn recortar_sem_faixa(texto: &str, limite: usize) -> Option<String> {
    // Cabe inteiro: não há recorte a fazer.
    if texto.len() <= limite {
        return None;
    }

    let total = texto.lines().count();
    let tamanho = texto.len();

    let orcamento = limite.saturating_sub(RESERVA_NOTA);
    let mut recorte = String::with_capacity(limite.min(tamanho));
    let mut usado = 0usize;
    let mut mostradas = 0usize;

    // `split_inclusive` já traz o `\n` junto da linha, então `pedaco.len()`
    // é exatamente o custo da linha com o seu final de linha.
    for pedaco in texto.split_inclusive('\n') {
        if usado + pedaco.len() <= orcamento {
            recorte.push_str(pedaco);
            usado += pedaco.len();
            mostradas += 1;
        } else if mostradas == 0 {
            // A primeira linha estoura o limite sozinha: entra ao menos um pedaço
            // dela, retrocedendo até uma fronteira válida de caractere UTF-8.
            let mut fim = orcamento.min(tamanho);
            while !texto.is_char_boundary(fim) {
                fim -= 1;
            }
            recorte.push_str(&texto[..fim]);
            usado = fim;
            mostradas = 1;
            break;
        } else {
            // Limite esgotado: para aqui e mantém as linhas inteiras já lidas.
            break;
        }
    }

    let nota = format!(
"\n[recortado: mostrando as linhas 1-{} de {} ({} de {} bytes); leia o resto com inicio_linha e max_linhas]",
 mostradas, total, usado, tamanho
);
    recorte.push_str(&nota);
    Some(recorte)
}

/// Quantas linhas um trecho de [`recortar_sem_faixa`] mostra, pelo aviso no fim dele. `None` se o
/// trecho não foi recortado.
pub fn linhas_mostradas(trecho: &str) -> Option<u64> {
    let (_, aviso) = trecho.rsplit_once("\n[recortado: mostrando as linhas 1-")?;
    if aviso.contains('\n') || !trecho.ends_with("inicio_linha e max_linhas]") {
        return None;
    }
    aviso.split_once(' ')?.0.parse().ok()
}

#[cfg(test)]
mod testes {
    use super::{linhas_mostradas, recortar_sem_faixa, MAX_LEITURA_SEM_FAIXA};

    #[test]
    fn texto_curto_nao_recorta() {
        let texto = "linha 1\nlinha 2\nlinha 3\n";
        assert_eq!(texto.len(), 24);
        assert_eq!(recortar_sem_faixa(texto, MAX_LEITURA_SEM_FAIXA), None);
        assert_eq!(recortar_sem_faixa(texto, texto.len()), None);
        assert_eq!(recortar_sem_faixa("", MAX_LEITURA_SEM_FAIXA), None);
    }

    #[test]
    fn cem_kb_vira_no_maximo_sem_faixa_com_notas_certas() {
        // 1000 linhas de 99 bytes + `\n` = 100 bytes cada = 100_000 bytes.
        let linha = "a".repeat(99) + "\n";
        assert_eq!(linha.len(), 100);
        let texto = linha.repeat(1000);
        assert_eq!(texto.len(), 100_000);

        let saida = recortar_sem_faixa(&texto, MAX_LEITURA_SEM_FAIXA)
            .expect("texto de 100 KB deve ser recortado");

        // (20_000 - 200) / 100 = 198 linhas exatas; com o aviso, a saída cabe em 20 KB.
        assert!(saida.len() <= MAX_LEITURA_SEM_FAIXA);
        let nota = "\n[recortado: mostrando as linhas 1-198 de 1000 (19800 de 100000 bytes); leia o resto com inicio_linha e max_linhas]";
        assert!(saida.ends_with(nota), "aviso final ausente ou errado");
        assert_eq!(linhas_mostradas(&saida), Some(198));
        assert_eq!(linhas_mostradas(&texto), None);

        let recorte = &saida[..saida.len() - nota.len()];
        assert_eq!(recorte.len(), 19_800);
        assert_eq!(recorte.lines().count(), 198);
        assert!(
            recorte.ends_with('\n'),
            "recorte deve terminar em linha inteira"
        );
        assert_eq!(recorte, linha.repeat(198));
    }

    #[test]
    fn linha_unica_com_acentos_nao_quebra_no_meio_de_um_caractere() {
        // 50_000 "ç" de 2 bytes = 100_000 bytes, tudo em uma linha só.
        let texto = "ç".repeat(50_000);
        assert_eq!(texto.len(), 100_000);

        // 999 - 200 = 799 é ímpar: cai no meio de um "ç". O corte recua para 798 bytes.
        let saida = recortar_sem_faixa(&texto, 999).expect("deve recortar");
        assert!(saida.len() <= 999);
        let nota = "\n[recortado: mostrando as linhas 1-1 de 1 (798 de 100000 bytes); leia o resto com inicio_linha e max_linhas]";
        assert!(saida.ends_with(nota), "aviso final ausente ou errado");

        let recorte = &saida[..saida.len() - nota.len()];
        assert_eq!(recorte.len(), 798);
        assert_eq!(recorte.chars().count(), 399);
        assert!(recorte.chars().all(|c| c == 'ç'));
        assert!(recorte.len() <= 999);
    }

    #[test]
    fn texto_exatamente_no_limite_nao_recorta() {
        let linha = "b".repeat(MAX_LEITURA_SEM_FAIXA - 1) + "\n";
        assert_eq!(linha.len(), MAX_LEITURA_SEM_FAIXA);
        assert_eq!(recortar_sem_faixa(&linha, MAX_LEITURA_SEM_FAIXA), None);

        // Um byte a mais já obriga o recorte.
        let mais_um = linha.clone() + "\n";
        let saida = recortar_sem_faixa(&mais_um, MAX_LEITURA_SEM_FAIXA)
            .expect("um byte acima do limite deve recortar");
        let nota = "\n[recortado: mostrando as linhas 1-1 de 2 (19800 de 20001 bytes); leia o resto com inicio_linha e max_linhas]";
        assert!(saida.ends_with(nota), "aviso final ausente ou errado");
    }
}
