//! Diff unificado de texto (F25.1l): o que `arquivos.escrever` e `arquivos.editar` mudaram,
//! no formato do `git diff`, para o cockpit mostrar e a pessoa revisar antes de aprovar.

/// Linhas de contexto em volta de cada mudança.
const CONTEXTO: usize = 3;
/// Máximo de caracteres de diff que o modelo vê depois de editar um arquivo.
pub const MAX_NO_MODELO: usize = 3_000;
/// Acima disto (linhas antes × linhas depois) o diff vira "troca o arquivo inteiro".
const MAX_CELULAS: usize = 4_000_000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Igual(usize, usize),
    Tira(usize),
    Poe(usize),
}

/// As operações de linha que levam `a` a `b` (maior subsequência comum).
fn operacoes(a: &[&str], b: &[&str]) -> Vec<Op> {
    // Prefixo e sufixo iguais saem da conta: a tabela fica só com o miolo que mudou.
    let ini = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let fim = a[ini..]
        .iter()
        .rev()
        .zip(b[ini..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (ma, mb) = (&a[ini..a.len() - fim], &b[ini..b.len() - fim]);
    let mut ops: Vec<Op> = (0..ini).map(|i| Op::Igual(i, i)).collect();
    let (n, m) = (ma.len(), mb.len());
    if n.saturating_mul(m) > MAX_CELULAS {
        ops.extend((0..n).map(|i| Op::Tira(ini + i)));
        ops.extend((0..m).map(|j| Op::Poe(ini + j)));
    } else {
        // t[i][j] = tamanho da maior subsequência comum de ma[i..] e mb[j..].
        let mut t = vec![0u32; (n + 1) * (m + 1)];
        let at = |i: usize, j: usize| i * (m + 1) + j;
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                t[at(i, j)] = if ma[i] == mb[j] {
                    t[at(i + 1, j + 1)] + 1
                } else {
                    t[at(i + 1, j)].max(t[at(i, j + 1)])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n || j < m {
            if i < n && j < m && ma[i] == mb[j] {
                ops.push(Op::Igual(ini + i, ini + j));
                i += 1;
                j += 1;
            } else if i < n && (j == m || t[at(i + 1, j)] >= t[at(i, j + 1)]) {
                // Tirar antes de pôr, como o `git diff`.
                ops.push(Op::Tira(ini + i));
                i += 1;
            } else {
                ops.push(Op::Poe(ini + j));
                j += 1;
            }
        }
    }
    let (sa, sb) = (a.len() - fim, b.len() - fim);
    ops.extend((0..fim).map(|k| Op::Igual(sa + k, sb + k)));
    ops
}

/// Diff unificado de `antes` para `depois`; vazio quando são iguais. `None` em `antes` é
/// arquivo novo.
pub fn unificado(caminho: &str, antes: Option<&str>, depois: &str) -> String {
    let a: Vec<&str> = antes.map(|t| t.lines().collect()).unwrap_or_default();
    let b: Vec<&str> = depois.lines().collect();
    if antes == Some(depois) {
        return String::new();
    }
    let ops = operacoes(&a, &b);
    let mut s = format!(
        "--- {}\n+++ b/{caminho}\n",
        if antes.is_some() {
            format!("a/{caminho}")
        } else {
            "/dev/null".into()
        }
    );
    let mudou: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter(|(_, o)| !matches!(o, Op::Igual(..)))
        .map(|(k, _)| k)
        .collect();
    if mudou.is_empty() {
        // Só o fim de linha do último trecho mudou.
        s.push_str("\\ diferença só no fim de linha\n");
        return s;
    }
    // Junta as mudanças próximas em blocos (hunks).
    let mut blocos: Vec<(usize, usize)> = Vec::new();
    for &k in &mudou {
        let ini = k.saturating_sub(CONTEXTO);
        let fim = (k + CONTEXTO + 1).min(ops.len());
        match blocos.last_mut() {
            Some((_, f)) if ini <= *f => *f = fim,
            _ => blocos.push((ini, fim)),
        }
    }
    for (ini, fim) in blocos {
        let trecho = &ops[ini..fim];
        // Onde o bloco começa em cada lado (linha 1-based) e quantas linhas tem.
        let (mut la, mut lb) = (None, None);
        let (mut na, mut nb) = (0, 0);
        for o in trecho {
            match *o {
                Op::Igual(i, j) => {
                    la.get_or_insert(i);
                    lb.get_or_insert(j);
                    na += 1;
                    nb += 1;
                }
                Op::Tira(i) => {
                    la.get_or_insert(i);
                    na += 1;
                }
                Op::Poe(j) => {
                    lb.get_or_insert(j);
                    nb += 1;
                }
            }
        }
        let inicio = |l: Option<usize>, n: usize, outro: Option<usize>| {
            if n == 0 {
                // Lado vazio: a convenção é a linha antes do bloco.
                l.or(outro).unwrap_or(0)
            } else {
                l.unwrap_or(0) + 1
            }
        };
        s.push_str(&format!(
            "@@ -{},{na} +{},{nb} @@\n",
            inicio(la, na, lb),
            inicio(lb, nb, la)
        ));
        for o in trecho {
            match *o {
                Op::Igual(i, _) => s.push_str(&format!(" {}\n", a[i])),
                Op::Tira(i) => s.push_str(&format!("-{}\n", a[i])),
                Op::Poe(j) => s.push_str(&format!("+{}\n", b[j])),
            }
        }
    }
    s
}

/// Linhas postas e tiradas num diff unificado.
pub fn contar(diff: &str) -> (usize, usize) {
    diff.lines()
        .skip_while(|l| !l.starts_with("@@"))
        .filter(|l| !l.starts_with("@@"))
        .fold((0, 0), |(p, t), l| match l.as_bytes().first() {
            Some(b'+') => (p + 1, t),
            Some(b'-') => (p, t + 1),
            _ => (p, t),
        })
}

/// Põe os diffs depois do resumo, para o modelo conferir a mudança sem reler o arquivo.
/// Mostra até [`MAX_NO_MODELO`] caracteres, em linhas inteiras quando dá, e avisa se cortou.
pub fn anexar(resumo: String, diffs: &[String]) -> String {
    let corpo = diffs
        .iter()
        .map(|d| d.trim_end_matches('\n'))
        .filter(|d| !d.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    if corpo.is_empty() {
        return resumo;
    }
    let Some((limite, _)) = corpo.char_indices().nth(MAX_NO_MODELO) else {
        return format!("{resumo}\nO que mudou:\n{corpo}");
    };
    let mostrado = &corpo[..limite];
    let mostrado = mostrado
        .rfind('\n')
        .map_or(mostrado, |fim| &mostrado[..fim]);
    format!(
        "{resumo}\nO que mudou:\n{mostrado}\n[trecho cortado: mostrei {} de {} caracteres; \
         leia o arquivo para ver o resto]",
        mostrado.chars().count(),
        corpo.chars().count()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn troca_uma_linha_com_contexto() {
        let antes = "a\nb\nc\nd\ne\nf\ng\nh\n";
        let depois = "a\nb\nc\nd\nE\nf\ng\nh\n";
        let d = unificado("x.py", Some(antes), depois);
        assert_eq!(
            d,
            "--- a/x.py\n+++ b/x.py\n@@ -2,7 +2,7 @@\n b\n c\n d\n-e\n+E\n f\n g\n h\n"
        );
        assert_eq!(contar(&d), (1, 1));
    }

    #[test]
    fn anexar_sem_diff_devolve_resumo() {
        assert_eq!(
            anexar("Editei x: 1 troca(s).".into(), &[]),
            "Editei x: 1 troca(s)."
        );
        assert_eq!(
            anexar("Editei x: 1 troca(s).".into(), &["".into()]),
            "Editei x: 1 troca(s)."
        );
    }

    #[test]
    fn anexar_corta_em_caracteres_com_acento() {
        let diff = "á".repeat(MAX_NO_MODELO + 10);
        let saida = anexar("Editei x: 1 troca(s).".into(), &[diff]);
        assert!(saida.contains("O que mudou:\n"), "{saida}");
        assert!(
            saida.contains(&format!(
 "[trecho cortado: mostrei {MAX_NO_MODELO} de {} caracteres; leia o arquivo para ver o resto]",
 MAX_NO_MODELO + 10
 )),
            "{saida}"
        );
        assert_eq!(saida.chars().filter(|c| *c == 'á').count(), MAX_NO_MODELO);
    }

    #[test]
    fn arquivo_novo_e_igual() {
        let d = unificado("n.txt", None, "um\ndois\n");
        assert!(d.starts_with("--- /dev/null\n+++ b/n.txt\n@@ -0,0 +1,2 @@\n+um\n+dois\n"));
        assert_eq!(unificado("n.txt", Some("x\n"), "x\n"), "");
    }

    #[test]
    fn mudancas_longe_viram_dois_blocos() {
        let antes: String = (0..30).map(|i| format!("l{i}\n")).collect();
        let depois = antes.replace("l2\n", "L2\n").replace("l25\n", "");
        let d = unificado("f", Some(&antes), &depois);
        assert_eq!(d.matches("@@ ").count(), 2, "{d}");
        assert_eq!(contar(&d), (1, 2));
    }
}
