//! Onde cada página fica no mapa do caderno (F89.8).

/// O mapa é um quadrado com este lado.
pub const LADO: f64 = 1_000.0;
const VOLTAS: usize = 50;
/// Entre pontos vizinhos, no máximo: poucos pontos não se espalham pelo quadro todo.
const DISTANCIA_MAXIMA: f64 = 160.0;
/// Num mapa cheio, sem isto nenhum nome caberia de longe.
const SEMPRE_COM_NOME: usize = 12;

/// Uma posição por ponto: os ligados ficam perto e os outros se afastam. As mesmas entradas dão
/// sempre o mesmo desenho.
pub fn arranjar(quantos: usize, ligacoes: &[(usize, usize)]) -> Vec<(f64, f64)> {
    let ideal = (LADO / (quantos.max(1) as f64).sqrt()).min(DISTANCIA_MAXIMA);
    // Uma espiral espalha os pontos por igual sem sorteio.
    let mut pontos: Vec<(f64, f64)> = (0..quantos)
        .map(|i| {
            let raio = ideal * 0.55 * (i as f64).sqrt();
            let angulo = i as f64 * 2.399_963;
            (raio * angulo.cos(), raio * angulo.sin())
        })
        .collect();
    let mut empurrao = vec![(0.0, 0.0); quantos];
    for volta in 0..VOLTAS {
        empurrao.fill((0.0, 0.0));
        for i in 0..quantos {
            for j in i + 1..quantos {
                let (dx, dy) = (pontos[i].0 - pontos[j].0, pontos[i].1 - pontos[j].1);
                let forca = ideal * ideal / (dx * dx + dy * dy).max(0.01);
                empurrao[i].0 += dx * forca;
                empurrao[i].1 += dy * forca;
                empurrao[j].0 -= dx * forca;
                empurrao[j].1 -= dy * forca;
            }
        }
        for &(i, j) in ligacoes {
            let (dx, dy) = (pontos[i].0 - pontos[j].0, pontos[i].1 - pontos[j].1);
            let forca = dx.hypot(dy) / ideal;
            empurrao[i].0 -= dx * forca;
            empurrao[i].1 -= dy * forca;
            empurrao[j].0 += dx * forca;
            empurrao[j].1 += dy * forca;
        }
        let passo = LADO / 10.0 * (1.0 - volta as f64 / VOLTAS as f64);
        for (p, (dx, dy)) in pontos.iter_mut().zip(&empurrao) {
            // Um puxão para o meio, para página solta não fugir do quadro.
            let (dx, dy) = (dx - p.0, dy - p.1);
            let tamanho = dx.hypot(dy).max(0.01);
            p.0 += dx / tamanho * tamanho.min(passo);
            p.1 += dy / tamanho * tamanho.min(passo);
        }
    }
    caber(&mut pontos, DISTANCIA_MAXIMA / ideal);
    pontos
}

/// Encolhe, ou estica até `aumento` vezes, para ocupar o quadro, com uma margem para os nomes.
fn caber(pontos: &mut [(f64, f64)], aumento: f64) {
    let limites = |eixo: fn(&(f64, f64)) -> f64| {
        let valores = pontos.iter().map(eixo);
        valores.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    let ((x0, x1), (y0, y1)) = (limites(|p| p.0), limites(|p| p.1));
    let escala = LADO * 0.86 / (x1 - x0).max(y1 - y0).max(1.0);
    let escala = escala.min(aumento);
    for p in pontos {
        p.0 = (p.0 - (x0 + x1) / 2.0) * escala + LADO / 2.0;
        p.1 = (p.1 - (y0 + y1) / 2.0) * escala + LADO / 2.0;
    }
}

/// Onde escrever cada nome (o meio da linha de base), sem que um cubra o outro. Quem vem primeiro
/// em `ordem` escolhe o lugar primeiro. `None`: não coube. Só os [`SEMPRE_COM_NOME`] primeiros
/// podem passar por cima de um ponto.
pub fn rotular(
    pontos: &[(f64, f64)],
    raios: &[f64],
    nomes: &[String],
    letra: f64,
    ordem: &[usize],
) -> Vec<Option<(f64, f64)>> {
    // (esquerda, topo, direita, base)
    type Caixa = (f64, f64, f64, f64);
    let cruza = |a: &Caixa, b: &Caixa| a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3;
    let bolas: Vec<Caixa> = pontos
        .iter()
        .zip(raios)
        .map(|((x, y), r)| (x - r, y - r, x + r, y + r))
        .collect();
    let mut postos: Vec<Caixa> = Vec::new();
    let mut onde = vec![None; pontos.len()];
    for (vez, &i) in ordem.iter().enumerate() {
        let ((x, y), r) = (pontos[i], raios[i]);
        let meia = largura(&nomes[i], letra) / 2.0;
        let vao = letra * 0.25;
        let meio = y + letra * 0.35;
        let lugares: Vec<((f64, f64), Caixa)> = [
            (x, y + r + vao + letra),
            (x, y - r - vao * 2.0),
            (x + r + vao + meia, meio),
            (x - r - vao - meia, meio),
        ]
        .into_iter()
        .map(|(x, base)| ((x, base), (x - meia, base - letra, x + meia, base + vao)))
        .filter(|(_, c)| c.0 >= 0.0 && c.1 >= 0.0 && c.2 <= LADO && c.3 <= LADO)
        .filter(|(_, c)| !postos.iter().any(|o| cruza(c, o)))
        .collect();
        let livre = lugares
            .iter()
            .find(|(_, c)| !bolas.iter().any(|o| cruza(c, o)))
            .or(lugares.first().filter(|_| vez < SEMPRE_COM_NOME))
            .copied();
        if let Some((lugar, caixa)) = livre {
            postos.push(caixa);
            onde[i] = Some(lugar);
        }
    }
    onde
}

/// A largura do nome escrito, com folga: a fonte da tela não é conhecida aqui.
fn largura(nome: &str, letra: f64) -> f64 {
    let uma = |c: char| match c {
        'i' | 'l' | 'j' | 't' | 'f' | 'r' | '.' | ',' | ':' | ' ' => 0.45,
        'm' | 'w' | 'M' | 'W' | '…' | '%' | '@' => 1.0,
        c if c.is_uppercase() => 0.8,
        _ => 0.65,
    };
    nome.chars().map(uma).sum::<f64>() * letra
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distancia(a: (f64, f64), b: (f64, f64)) -> f64 {
        (a.0 - b.0).hypot(a.1 - b.1)
    }

    #[test]
    fn ligados_ficam_mais_perto_e_todos_no_quadro() {
        // Dois grupos de três, sem ligação entre eles.
        let p = arranjar(6, &[(0, 2), (2, 4), (4, 0), (1, 3), (3, 5), (5, 1)]);
        assert!(distancia(p[0], p[2]) < distancia(p[0], p[1]), "{p:?}");
        assert!(distancia(p[1], p[3]) < distancia(p[0], p[3]), "{p:?}");
        for (x, y) in p {
            assert!((0.0..=LADO).contains(&x) && (0.0..=LADO).contains(&y));
        }
    }

    #[test]
    fn dois_pontos_nao_ocupam_o_quadro_todo() {
        let p = arranjar(2, &[(0, 1)]);
        assert!(distancia(p[0], p[1]) < LADO / 2.0, "{p:?}");
    }

    #[test]
    fn vazio_e_um_ponto_so() {
        assert!(arranjar(0, &[]).is_empty());
        assert_eq!(arranjar(1, &[]), [(LADO / 2.0, LADO / 2.0)]);
    }

    #[test]
    fn duzentos_nomes_sem_um_cobrir_o_outro() {
        let ligacoes: Vec<(usize, usize)> = (0..150).map(|i| (i, 150 + i % 50)).collect();
        let pontos = arranjar(200, &ligacoes);
        let raios = vec![8.0; 200];
        let nomes: Vec<String> = (0..200).map(|i| format!("Contestação da ré {i}")).collect();
        let ordem: Vec<usize> = (0..200).rev().collect();
        let mut escritos = Vec::new();
        for letra in [24.0, 8.0, 4.0] {
            let onde = rotular(&pontos, &raios, &nomes, letra, &ordem);
            let caixas: Vec<_> = onde
                .iter()
                .zip(&nomes)
                .filter_map(|(o, n)| o.map(|(x, y)| (x, y, largura(n, letra))))
                .collect();
            for (i, a) in caixas.iter().enumerate() {
                for b in &caixas[i + 1..] {
                    let longe = (a.0 - b.0).abs() >= (a.2 + b.2) / 2.0 - 1e-6;
                    assert!(longe || (a.1 - b.1).abs() >= letra, "{a:?} {b:?}");
                }
            }
            escritos.push(caixas.len());
        }
        // De perto cabem mais nomes.
        assert!(
            escritos.is_sorted() && escritos[0] > 5 && escritos[2] > 150,
            "{escritos:?}"
        );
    }
}
