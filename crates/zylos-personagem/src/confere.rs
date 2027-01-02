//! Conferência automática: o que um olho atento acharia num personagem animado, medido.

use crate::conta::{Quat, Vec3, deforma, pose};
use crate::glb::nome;
use crate::malha::{Grade, da_camada, distancia, visiveis};
use crate::movimento::amostra;
use crate::{Camada, Forma, Malha, Movimento, Personagem};
use serde::Serialize;
use std::collections::HashMap;

const INSTANTES: usize = 12;
const MAX_PARES: usize = 20_000;
const MAX_ARESTAS: usize = 60_000;
/// Parte da peça que a pele pode furar sem ninguém notar.
const MAX_FURADA: f32 = 0.005;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Falha {
    pub onde: String,
    pub problema: String,
    pub como_resolver: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Laudo {
    pub pontos: usize,
    pub triangulos: usize,
    pub ossos: usize,
    pub movimentos: Vec<String>,
    pub falhas: Vec<Falha>,
}

impl Laudo {
    pub fn aprovado(&self) -> bool {
        self.falhas.is_empty()
    }

    fn falha(&mut self, onde: impl Into<String>, problema: impl Into<String>, como_resolver: &str) {
        self.falhas.push(Falha {
            onde: onde.into(),
            problema: problema.into(),
            como_resolver: como_resolver.into(),
        });
    }
}

const REFAZER: &str = "Gere o personagem de novo; se repetir, é defeito do gerador.";

pub fn conferir(p: &Personagem) -> Laudo {
    let mut laudo = Laudo {
        pontos: p.malhas.iter().map(|m| m.pontos.len()).sum(),
        triangulos: p.malhas.iter().map(|m| visiveis_se_der(p, m).len()).sum(),
        ossos: p.corpo.ossos.len(),
        movimentos: p.movimentos.iter().map(|m| m.nome.to_string()).collect(),
        falhas: Vec::new(),
    };
    if laudo.pontos == 0 || laudo.ossos == 0 {
        laudo.falha("personagem", "Está sem corpo ou sem esqueleto.", REFAZER);
    }
    if p.movimentos.is_empty() {
        laudo.falha("personagem", "Não tem nenhum movimento.", REFAZER);
    }
    for m in &p.malhas {
        malha(&mut laudo, m);
        pesos(&mut laudo, m, p.corpo.ossos.len());
    }
    for m in &p.movimentos {
        movimento(&mut laudo, m, p.corpo.ossos.len());
    }
    // Com índice ou número quebrado não há pose para olhar.
    if laudo.aprovado() {
        em_movimento(&mut laudo, p);
    }
    laudo
}

fn inteira(m: &Malha) -> bool {
    let n = m.pontos.len();
    [m.normais.len(), m.ossos.len(), m.pesos.len()] == [n; 3]
        && m.triangulos.iter().flatten().all(|&i| (i as usize) < n)
}

fn visiveis_se_der(p: &Personagem, m: &Malha) -> Vec<[u32; 3]> {
    if inteira(m) {
        visiveis(&p.corpo, m)
    } else {
        Vec::new()
    }
}

fn malha(laudo: &mut Laudo, m: &Malha) {
    let onde = nome(m.camada);
    if !inteira(m) {
        laudo.falha(
            onde,
            "Há triângulo apontando para ponto que não existe, ou ponto incompleto.",
            REFAZER,
        );
        return;
    }
    let soltos = m
        .pontos
        .iter()
        .chain(&m.normais)
        .filter(|p| !p.tamanho().is_finite())
        .count();
    if soltos > 0 {
        laudo.falha(
            onde,
            format!("{soltos} pontos sem lugar definido."),
            REFAZER,
        );
        return;
    }
    let tortas = m
        .normais
        .iter()
        .filter(|n| (n.tamanho() - 1.0).abs() > 0.01)
        .count();
    if tortas > 0 {
        laudo.falha(
            onde,
            format!("{tortas} pontos sem lado de fora definido, que ficam com sombra errada."),
            REFAZER,
        );
    }
    let chatos = m
        .triangulos
        .iter()
        .filter(|t| t[0] == t[1] || t[1] == t[2] || t[0] == t[2])
        .count();
    if chatos > 0 {
        laudo.falha(onde, format!("{chatos} triângulos sem área."), REFAZER);
    }
    // Superfície fechada: toda aresta é usada uma vez em cada sentido.
    let mut usos: HashMap<(u32, u32), i32> = HashMap::new();
    for (a, b) in arestas(&m.triangulos) {
        *usos.entry((a, b)).or_default() += 1;
    }
    let abertas = usos
        .iter()
        .filter(|((a, b), n)| usos.get(&(*b, *a)) != Some(n))
        .count();
    if abertas > 0 {
        laudo.falha(
            onde,
            format!("A superfície tem buraco: {abertas} bordas abertas."),
            REFAZER,
        );
    }
}

fn arestas(triangulos: &[[u32; 3]]) -> impl Iterator<Item = (u32, u32)> {
    triangulos
        .iter()
        .flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])])
}

fn pesos(laudo: &mut Laudo, m: &Malha, ossos: usize) {
    let errados = m
        .ossos
        .iter()
        .zip(&m.pesos)
        .filter(|(o, w)| {
            let soma: f32 = w.iter().sum();
            o.iter().any(|&o| usize::from(o) >= ossos)
                || w.iter().any(|w| *w < 0.0)
                || !(0.999..1.001).contains(&soma)
        })
        .count();
    if errados > 0 {
        laudo.falha(nome(m.camada), format!("{errados} pontos mal presos ao esqueleto: eles ficam para trás quando o corpo anda."), REFAZER);
    }
}

fn graus(a: Quat, b: Quat) -> f32 {
    let d = a.inverso().vezes(b);
    2.0 * Vec3 {
        x: d.x,
        y: d.y,
        z: d.z,
    }
    .tamanho()
    .clamp(0.0, 1.0)
    .asin()
    .to_degrees()
}

fn movimento(laudo: &mut Laudo, m: &Movimento, ossos: usize) {
    let q = &m.quadros;
    let bom = q.len() > 1
        && q.iter().all(|q| {
            q.giros.len() == ossos
                && q.raiz.tamanho().is_finite()
                && q.giros.iter().all(|g| (g.dot(*g) - 1.0).abs() < 0.01)
        })
        && q.windows(2).all(|q| q[0].tempo < q[1].tempo);
    if !bom {
        laudo.falha(
            m.nome,
            "Tem quadro faltando, fora de ordem ou com giro inválido.",
            REFAZER,
        );
        return;
    }
    if !m.laco {
        return;
    }
    let (primeiro, ultimo) = (&q[0], &q[q.len() - 1]);
    let pior = primeiro
        .giros
        .iter()
        .zip(&ultimo.giros)
        .map(|(a, b)| graus(*a, *b))
        .fold(0.0, f32::max);
    if pior > 0.5 {
        laudo.falha(
            m.nome,
            format!("O fim não encontra o começo: um osso pula {pior:.0} graus na repetição."),
            "Faça o último quadro igual ao primeiro.",
        );
        return;
    }
    // Tranco: a mudança de velocidade na emenda não pode destoar das que já há no movimento.
    let passo = |a: usize, b: usize, o: usize| {
        let d = q[a].giros[o].inverso().vezes(q[b].giros[o]);
        Vec3 {
            x: d.x,
            y: d.y,
            z: d.z,
        } * (2.0 * d.w.signum() / (q[b].tempo - q[a].tempo))
    };
    let n = q.len();
    let mut emenda = 0.0_f32;
    let mut dentro = 0.0_f32;
    for o in 0..ossos {
        emenda = emenda.max((passo(0, 1, o) - passo(n - 2, n - 1, o)).tamanho());
        for i in 1..n - 1 {
            dentro = dentro.max((passo(i, i + 1, o) - passo(i - 1, i, o)).tamanho());
        }
    }
    if emenda > (3.0 * dentro).max(0.5) {
        laudo.falha(
            m.nome,
            format!(
                "Dá um tranco de {:.0} graus por segundo na repetição.",
                emenda.to_degrees()
            ),
            "Suavize o começo e o fim do movimento.",
        );
    }
}

/// Quais pontos da malha estão em algum triângulo que se vê.
fn aparecem(p: &Personagem, m: &Malha) -> Vec<bool> {
    let mut usados = vec![false; m.pontos.len()];
    visiveis(&p.corpo, m)
        .iter()
        .flatten()
        .for_each(|&i| usados[i as usize] = true);
    usados
}

/// Ponto de pele logo abaixo de um ponto de roupa, no descanso.
struct Par {
    roupa: usize,
    ponto: usize,
    pele: usize,
}

/// Devolve também quantos pontos de pele cada par representa.
fn pares(p: &Personagem, pele: &Malha, roupas: &[&Malha]) -> (Vec<Par>, usize) {
    let altura = p.corpo.altura;
    let lado = altura * 0.02;
    let grades: Vec<Grade> = roupas
        .iter()
        .map(|r| Grade::nova(&r.pontos, lado))
        .collect();
    let vistos: Vec<Vec<bool>> = roupas.iter().map(|r| aparecem(p, r)).collect();
    let da_pele: Vec<usize> = aparecem(p, pele)
        .iter()
        .enumerate()
        .filter(|(_, v)| **v)
        .map(|(i, _)| i)
        .collect();
    let passo = da_pele.len().div_ceil(MAX_PARES).max(1);
    let mut saida = Vec::new();
    for &i in da_pele.iter().step_by(passo) {
        let p = pele.pontos[i];
        for (r, roupa) in roupas.iter().enumerate() {
            let Some(j) = grades[r].perto_ate(&roupa.pontos, p, 2) else {
                continue;
            };
            let fundo = (p - roupa.pontos[j]).dot(roupa.normais[j]);
            if vistos[r][j]
                && fundo < -0.002 * altura
                && (p - roupa.pontos[j]).tamanho() < 0.05 * altura
            {
                saida.push(Par {
                    roupa: r,
                    ponto: j,
                    pele: i,
                });
            }
        }
    }
    (saida, passo)
}

/// Pele que já fura a roupa com o personagem parado: perto do pano, virada como ele e para fora da
/// forma da roupa. A forma vai sem os cortes, para a pele logo depois da barra não contar.
fn furada(p: &Personagem, pele: &Malha, roupa: &Malha) -> usize {
    let h = p.corpo.altura;
    let formas: Vec<&Forma> = da_camada(&p.corpo, roupa.camada)
        .into_iter()
        .filter(|f| !f.corta)
        .collect();
    let grade = Grade::nova(&roupa.pontos, h * 0.02);
    let usados = aparecem(p, pele);
    (0..usados.len())
        .filter(|&i| {
            let ponto = pele.pontos[i];
            usados[i]
                && grade.perto_ate(&roupa.pontos, ponto, 1).is_some_and(|j| {
                    (ponto - roupa.pontos[j]).tamanho() < 0.01 * h
                        && roupa.normais[j].dot(pele.normais[i]) > 0.7
                })
                && distancia(&formas, ponto) > 0.0005 * h
        })
        .count()
}

fn em_movimento(laudo: &mut Laudo, p: &Personagem) {
    let (ossos, h) = (&p.corpo.ossos, p.corpo.altura);
    let roupas: Vec<&Malha> = p
        .malhas
        .iter()
        .filter(|m| matches!(m.camada, Camada::Baixo | Camada::Cima | Camada::Sapato))
        .collect();
    let pares = p
        .malhas
        .iter()
        .find(|m| m.camada == Camada::Pele)
        .map(|pele| (pele, pares(p, pele, &roupas)));
    if let Some((pele, _)) = &pares {
        for roupa in &roupas {
            let fura = furada(p, pele, roupa);
            if fura > roupa.pontos.len() / 500 {
                laudo.falha(
                    nome(roupa.camada),
                    format!("A pele fura a roupa em {fura} pontos mesmo com ele parado."),
                    "Troque a peça por uma mais larga.",
                );
            }
        }
    }
    let contornos: Vec<(&Malha, Vec<(usize, usize)>)> = p
        .malhas
        .iter()
        .map(|m| {
            let vistos = visiveis(&p.corpo, m);
            let passo = (vistos.len() * 3).div_ceil(MAX_ARESTAS).max(1);
            (
                m,
                arestas(&vistos)
                    .step_by(passo)
                    .map(|(a, b)| (a as usize, b as usize))
                    .collect(),
            )
        })
        .collect();

    for m in &p.movimentos {
        let dura = m.quadros.last().map_or(0.0, |q| q.tempo);
        let (mut baixo, mut alto) = (0.0_f32, 0.0_f32);
        let mut fora = vec![0.0_f32; roupas.len()];
        let mut estica = vec![0.0_f32; p.malhas.len()];
        for i in 0..INSTANTES {
            let mundo = pose(ossos, &amostra(m, dura * i as f32 / (INSTANTES - 1) as f32));
            let leva =
                |m: &Malha, i: usize| deforma(ossos, &mundo, m.pontos[i], m.ossos[i], m.pesos[i]);
            let chao = p
                .malhas
                .iter()
                .flat_map(|m| (0..m.pontos.len()).map(move |i| (m, i)))
                .map(|(m, i)| leva(m, i).y)
                .fold(f32::MAX, f32::min);
            (baixo, alto) = (baixo.min(chao), alto.max(chao));
            if let Some((pele, (pares, passo))) = &pares {
                let mut conta = vec![0_usize; roupas.len()];
                for par in pares {
                    let roupa = roupas[par.roupa];
                    let normal = gira_normal(&mundo, roupa, par.ponto);
                    let passou =
                        (leva(pele, par.pele) - leva(roupa, par.ponto)).dot(normal) > 0.005 * h;
                    conta[par.roupa] += passo * usize::from(passou);
                }
                for ((pior, n), roupa) in fora.iter_mut().zip(conta).zip(&roupas) {
                    *pior = pior.max(n as f32 / roupa.pontos.len() as f32);
                }
            }
            for (pior, (m, lista)) in estica.iter_mut().zip(&contornos) {
                let ruins = lista
                    .iter()
                    .filter(|(a, b)| {
                        let agora = (leva(m, *a) - leva(m, *b)).tamanho();
                        agora > 0.03 * h && agora > 3.5 * (m.pontos[*a] - m.pontos[*b]).tamanho()
                    })
                    .count();
                *pior = pior.max(ruins as f32 / lista.len().max(1) as f32);
            }
        }
        if baixo < -0.02 * h {
            laudo.falha(
                m.nome,
                format!("O corpo afunda {:.1} cm no chão.", -baixo * 100.0),
                "Suba o quadril ou encurte o passo.",
            );
        }
        if matches!(m.nome, "andar" | "parado") && alto > 0.025 * h {
            laudo.falha(
                m.nome,
                format!("O corpo flutua {:.1} cm acima do chão.", alto * 100.0),
                "Desça o quadril.",
            );
        }
        for (roupa, parte) in roupas.iter().zip(fora).filter(|(_, x)| *x > MAX_FURADA) {
            let onde = format!("{} em \"{}\"", nome(roupa.camada), m.nome);
            laudo.falha(
                onde,
                format!("A pele atravessa {:.1}% da roupa.", parte * 100.0),
                "Troque a peça por uma mais larga.",
            );
        }
        for (malha, parte) in p.malhas.iter().zip(estica).filter(|(_, x)| *x > 0.003) {
            let onde = format!("{} em \"{}\"", nome(malha.camada), m.nome);
            laudo.falha(
                onde,
                format!("{:.1}% da superfície estica demais.", parte * 100.0),
                "Diminua o movimento ou troque a peça.",
            );
        }
    }
}

fn gira_normal(mundo: &[(Quat, Vec3)], m: &Malha, i: usize) -> Vec3 {
    let soma = m.ossos[i]
        .iter()
        .zip(m.pesos[i])
        .fold(Vec3::default(), |s, (&o, w)| {
            s + mundo[usize::from(o)].0.gira(m.normais[i]) * w
        });
    soma.unitario()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conta::v;
    use crate::{Cabelo, Ficha, ParteDeBaixo, ParteDeCima};

    fn bom() -> Personagem {
        Personagem::criar(&Ficha {
            altura: 1.0,
            baixo: ParteDeBaixo::Bermuda,
            ..Ficha::default()
        })
        .unwrap()
    }
    fn problemas(p: &Personagem) -> String {
        conferir(p)
            .falhas
            .iter()
            .map(|f| format!("{}: {}\n", f.onde, f.problema))
            .collect()
    }

    #[test]
    fn personagens_de_todo_tipo_passam_limpos() {
        let base = Ficha::default();
        for ficha in [
            base.clone(),
            Ficha {
                cabecas: 3.0,
                largura: 1.0,
                cabelo: Cabelo::Medio,
                baixo: ParteDeBaixo::Saia,
                ..base.clone()
            },
            Ficha {
                cabecas: 7.5,
                largura: 0.0,
                cima: ParteDeCima::MangaLonga,
                cabelo: Cabelo::Longo,
                ..base.clone()
            },
            Ficha {
                especie: crate::Especie::Quadrupede,
                altura: 0.6,
                ..base
            },
        ] {
            let laudo = conferir(&Personagem::criar(&ficha).unwrap());
            assert!(laudo.aprovado(), "{ficha:?} {:?}", laudo.falhas);
            assert!(laudo.triangulos < 140_000, "{}", laudo.triangulos);
        }
    }

    #[test]
    fn acha_buraco_e_ponto_solto_do_esqueleto() {
        let mut p = bom();
        p.malhas[0].triangulos.pop();
        assert!(
            problemas(&p).contains("pele: A superfície tem buraco: 3"),
            "{}",
            problemas(&p)
        );
        let mut p = bom();
        p.malhas[1].pesos[7] = [0.5, 0.0, 0.0, 0.0];
        assert!(problemas(&p).contains("1 pontos mal presos"));
        let mut p = bom();
        p.malhas[0].triangulos[0][0] = u32::MAX;
        assert!(problemas(&p).contains("não existe"));
    }

    #[test]
    fn acha_emenda_torta_e_tranco() {
        let mut p = bom();
        let ultimo = p.movimentos[1].quadros.len() - 1;
        p.movimentos[1].quadros[ultimo].giros[3] = Quat::eixo(v(1.0, 0.0, 0.0), 0.5);
        assert!(problemas(&p).contains("andar: O fim não encontra o começo"));
        // Vai e volta numa linha reta: começa e acaba igual, mas bate e volta na emenda.
        let mut p = bom();
        let n = p.movimentos[0].quadros.len() - 1;
        for (i, q) in p.movimentos[0].quadros.iter_mut().enumerate() {
            let t = i as f32 / n as f32;
            q.giros.fill(Quat::PARADO);
            q.giros[4] = Quat::eixo(v(0.0, 1.0, 0.0), 0.8 * (t * std::f32::consts::PI).sin());
        }
        assert!(
            problemas(&p).contains("parado: Dá um tranco"),
            "{}",
            problemas(&p)
        );
    }

    #[test]
    fn acha_corpo_enterrado_ou_voando() {
        let mut p = bom();
        p.movimentos[1]
            .quadros
            .iter_mut()
            .for_each(|q| q.raiz.y -= 0.05);
        assert!(problemas(&p).contains("andar: O corpo afunda"));
        let mut p = bom();
        p.movimentos[1]
            .quadros
            .iter_mut()
            .for_each(|q| q.raiz.y += 0.08);
        assert!(problemas(&p).contains("andar: O corpo flutua"));
    }

    #[test]
    fn acha_roupa_furada_e_superficie_esticada() {
        let mut p = bom();
        // A bermuda presa só no quadril deixa a coxa passar.
        let baixo = p
            .malhas
            .iter_mut()
            .find(|m| m.camada == Camada::Baixo)
            .unwrap();
        baixo.ossos.fill([0; 4]);
        baixo.pesos.fill([1.0, 0.0, 0.0, 0.0]);
        assert!(
            problemas(&p).contains("A pele atravessa"),
            "{}",
            problemas(&p)
        );

        let mut p = bom();
        let pele = &mut p.malhas[0];
        // Peso sorteado entre a cabeça e o pé rasga a pele.
        for (i, (o, w)) in pele.ossos.iter_mut().zip(&mut pele.pesos).enumerate() {
            (*o, *w) = (
                [if i % 2 == 0 { 4 } else { 15 }, 0, 0, 0],
                [1.0, 0.0, 0.0, 0.0],
            );
        }
        assert!(problemas(&p).contains("estica demais"), "{}", problemas(&p));
    }
}
