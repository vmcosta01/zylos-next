// Porte de difflib.py (CPython 3.13, PSF License) para o zylos.
// Crédito: Python Software Foundation, módulo difflib (SequenceMatcher).
// Restrito ao uso SequenceMatcher(None, a, b).ratio() sobre str (chars Unicode),
// com autojunk=True; sem isjunk.
//
// Porte de difflib.py (Qwen-MM-Plugins, Apache-2.0), modificado: reescrito em Rust para o zylos.

use std::collections::HashMap;

fn calcular_ratio(matches: usize, length: usize) -> f64 {
    if length != 0 {
        2.0 * matches as f64 / length as f64
    } else {
        1.0
    }
}

// Equivalente a SequenceMatcher(None, a, b).ratio() com autojunk=True.
pub fn ratio(a: &str, b: &str) -> f64 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let la = a.len();
    let lb = b.len();

    // __chain_b: b2j (ordem de inserção dos índices por elemento, sem junk)
    let mut b2j: HashMap<char, Vec<usize>> = HashMap::new();
    for (i, &elt) in b.iter().enumerate() {
        b2j.entry(elt).or_insert_with(Vec::new).push(i);
    }

    // autojunk=True: popular = n >= 200, ntest = n//100 + 1
    let n = lb;
    let mut popular: std::collections::HashSet<char> = std::collections::HashSet::new();
    if n >= 200 {
        let ntest = n / 100 + 1;
        for idxs in b2j.values() {
            if idxs.len() > ntest {
                // marca; remoção após a iteração
                popular.insert(b[idxs[0]]);
            }
        }
        for &elt in &popular {
            b2j.remove(&elt);
        }
    }
    // isjunk é None => bjunk vazio; isbjunk(x) é sempre false.

    // find_longest_match(alo, ahi, blo, bhi); bjunk vazio simplifica as extensões.
    fn find_longest_match(
        a: &[char],
        b: &[char],
        b2j: &HashMap<char, Vec<usize>>,
        alo: usize,
        ahi: usize,
        blo: usize,
        bhi: usize,
    ) -> (usize, usize, usize) {
        let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0usize);
        let mut j2len: HashMap<i64, usize> = HashMap::new();
        for i in alo..ahi {
            let mut newj2len: HashMap<i64, usize> = HashMap::new();
            if let Some(idxs) = b2j.get(&a[i]) {
                for &j in idxs {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = j2len.get(&(j as i64 - 1)).copied().unwrap_or(0) + 1;
                    newj2len.insert(j as i64, k);
                    if k > bestsize {
                        besti = i - k + 1;
                        bestj = j - k + 1;
                        bestsize = k;
                    }
                }
            }
            j2len = newj2len;
        }
        // bjunk vazio: as condições "not isbjunk(...)" são sempre verdadeiras,
        // sobram apenas as extensões pelos elementos iguais nas pontas.
        while besti > alo && bestj > blo && a[besti - 1] == b[bestj - 1] {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi
            && bestj + bestsize < bhi
            && a[besti + bestsize] == b[bestj + bestsize]
        {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }

    // get_matching_blocks: fila e colapso de blocos adjacentes.
    let mut queue: Vec<(usize, usize, usize, usize)> = vec![(0, la, 0, lb)];
    let mut matching_blocks: Vec<(usize, usize, usize)> = Vec::new();
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, k) = find_longest_match(&a, &b, &b2j, alo, ahi, blo, bhi);
        if k != 0 {
            matching_blocks.push((i, j, k));
            if alo < i && blo < j {
                queue.push((alo, i, blo, j));
            }
            if i + k < ahi && j + k < bhi {
                queue.push((i + k, ahi, j + k, bhi));
            }
        }
    }
    matching_blocks.sort();

    let mut i1 = 0usize;
    let mut j1 = 0usize;
    let mut k1 = 0usize;
    let mut non_adjacent: Vec<(usize, usize, usize)> = Vec::new();
    for &(i2, j2, k2) in &matching_blocks {
        if i1 + k1 == i2 && j1 + k1 == j2 {
            k1 += k2;
        } else {
            if k1 != 0 {
                non_adjacent.push((i1, j1, k1));
            }
            i1 = i2;
            j1 = j2;
            k1 = k2;
        }
    }
    if k1 != 0 {
        non_adjacent.push((i1, j1, k1));
    }
    non_adjacent.push((la, lb, 0));

    let matches: usize = non_adjacent.iter().map(|&(_, _, k)| k).sum();
    calcular_ratio(matches, la + lb)
}
