//! Juntar, separar e ver o mapa das páginas (F89.8).

use std::collections::{HashMap, HashSet};

use rusqlite::{params, OptionalExtension};

use super::{
    achar_id, dobrar, juntar as com_cabecalho, na_versao, numa_linha, sem_extensao, vistas, Autor,
    Cerebro, Nomes, Nova, Pagina,
};
use crate::cabecalho::Tipo;
use crate::corpo::{inserir, tirar, Corpo, ANOTACOES};
use crate::ligacoes::achar;
use crate::Erro;

/// Um ponto do mapa.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Ponto {
    pub id: String,
    pub titulo: String,
    pub tipo: Tipo,
    pub cliente: Option<String>,
    /// Quantas páginas do mapa ligam com esta.
    pub vizinhas: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Mapa {
    pub pontos: Vec<Ponto>,
    /// Pares de posições em `pontos`: a primeira cita a segunda.
    pub ligacoes: Vec<(usize, usize)>,
    /// Páginas que não couberam em `limite`.
    pub fora: usize,
}

impl Cerebro {
    /// `sai` passa para dentro de `fica`, e os nomes dela viram nomes de `fica`: as ligações
    /// continuam valendo. O texto de `fica` não muda, só ganha. [`Self::desjuntar`] desfaz.
    pub fn juntar(
        &self,
        (fica, versao_fica): (&str, i64),
        (sai, versao_sai): (&str, i64),
    ) -> Result<Pagina, Erro> {
        if fica == sai {
            return Err(Erro::Invalido("escolha duas páginas diferentes".into()));
        }
        self.operar(|tx, paginas| {
            let a = na_versao(paginas, fica, versao_fica)?;
            let b = &na_versao(paginas, sai, versao_sai)?.pagina;
            if a.pagina.cliente != b.cliente {
                return Err(Erro::Invalido(
                    "as páginas são de clientes diferentes".into(),
                ));
            }
            let mut cabecalho = a.cabecalho.clone().unwrap_or_default();
            cabecalho.id = fica.to_string();
            cabecalho.tipo = a.pagina.tipo;
            cabecalho.titulo.clone_from(&a.pagina.titulo);
            let mut vistos = HashSet::from([dobrar(&a.pagina.titulo)]);
            cabecalho.apelidos.push(b.titulo.clone());
            cabecalho.apelidos.extend(b.apelidos.iter().cloned());
            // Uma ligação pode levar o caminho inteiro da página que sai.
            let caminho = sem_extensao(&b.arquivo);
            cabecalho
                .apelidos
                .push(super::nome_do_arquivo(caminho).into());
            cabecalho.apelidos.push(caminho.into());
            cabecalho.apelidos.retain(|n| vistos.insert(dobrar(n)));
            cabecalho.etiquetas.extend(b.etiquetas.iter().cloned());
            let mut vistas = HashSet::new();
            cabecalho.etiquetas.retain(|e| vistas.insert(dobrar(e)));

            let texto = com_cabecalho(&cabecalho, &corpos_juntos(&a.pagina, b))?;
            let arquivo = &a.pagina.arquivo;
            let junta = self.guardar(tx, fica, arquivo, versao_fica + 1, Autor::Pessoa, &texto)?;
            self.para_a_lixeira(b)?;
            Ok(junta.pagina)
        })
    }

    /// Desfaz [`Self::juntar`]: `fica` volta inteira à versão `antes`, e `saiu` volta da lixeira.
    pub fn desjuntar(
        &self,
        (fica, versao_lida): (&str, i64),
        antes: i64,
        saiu: &str,
    ) -> Result<Pagina, Erro> {
        self.operar(|tx, paginas| {
            let a = na_versao(paginas, fica, versao_lida)?;
            let texto: String = tx
                .query_row(
                    "SELECT texto FROM versoes WHERE pagina_id = ?1 AND versao = ?2",
                    params![fica, antes],
                    |l| l.get(0),
                )
                .optional()?
                .ok_or_else(|| Erro::NaoExiste(format!("versão {antes}")))?;
            // Primeiro o que pode falhar: sem a outra página, a junção é a única cópia à vista.
            self.da_lixeira(tx, paginas, saiu)?;
            let arquivo = &a.pagina.arquivo;
            let volta = self.guardar(tx, fica, arquivo, versao_lida + 1, Autor::Pessoa, &texto)?;
            Ok(volta.pagina)
        })
    }

    /// Leva os fatos das posições `quais` para uma página nova. Devolve a de antes e a nova.
    /// Para desfazer: [`Self::voltar`] na primeira e [`Self::apagar`] na segunda.
    pub fn separar(
        &self,
        id: &str,
        versao_lida: i64,
        quais: &[usize],
        titulo: &str,
    ) -> Result<(Pagina, Pagina), Erro> {
        self.operar(|tx, paginas| {
            let atual = na_versao(paginas, id, versao_lida)?;
            let de = &atual.pagina;
            let fatos: Vec<_> = Corpo::ler(&de.corpo)
                .fatos
                .into_iter()
                .enumerate()
                .filter(|(n, _)| quais.contains(n))
                .map(|(_, f)| f)
                .collect();
            if fatos.is_empty() {
                return Err(Erro::Invalido("escolha pelo menos um fato".into()));
            }
            let ligacao = super::alvo_para(&Nomes::novo(paginas), de, de.cliente.as_deref());
            let corpo = Corpo {
                resumo: String::new(),
                fatos,
                anotacoes: format!("Veio de [[{ligacao}]]."),
            };
            let nova = Nova {
                autor: Autor::Pessoa,
                tipo: if de.tipo == Tipo::Nota {
                    Tipo::Assunto
                } else {
                    de.tipo
                },
                cliente: de.cliente.as_deref(),
                caderno: "",
                titulo,
                corpo: &corpo.escrever(),
            };
            let criada = self.incluir(tx, uuid::Uuid::new_v4().to_string(), &nova)?;
            let ficou = self.trocar_corpo(tx, atual, &tirar(&de.corpo, quais), Autor::Pessoa)?;
            Ok((ficou, criada))
        })
    }

    /// As páginas que `cliente` enxerga e as ligações entre elas. Com `centro`, só as que estão a
    /// até `passos` ligações dele. Quando não cabem, ficam as mais perto e as mais ligadas.
    pub fn mapa(
        &self,
        cliente: Option<&str>,
        centro: Option<(&str, usize)>,
        limite: usize,
    ) -> Result<Mapa, Erro> {
        self.operar(|_, paginas| {
            let todas: Vec<&Pagina> = vistas(paginas, cliente).collect();
            let posicao: HashMap<&str, usize> = todas
                .iter()
                .enumerate()
                .map(|(i, p)| (p.id.as_str(), i))
                .collect();
            let nomes = Nomes::novo(paginas);
            let mut pares = HashSet::new();
            let mut vizinhas = vec![HashSet::new(); todas.len()];
            for (i, p) in todas.iter().enumerate() {
                for l in achar(&p.corpo) {
                    let alvo = nomes.unica(&l.alvo, p.cliente.as_deref());
                    let Some(&j) = alvo.and_then(|id| posicao.get(id)) else {
                        continue;
                    };
                    if i != j {
                        pares.insert((i, j));
                        vizinhas[i].insert(j);
                        vizinhas[j].insert(i);
                    }
                }
            }
            let mut ordem: Vec<(usize, usize)> = match centro {
                None => (0..todas.len()).map(|i| (0, i)).collect(),
                Some((id, passos)) => {
                    achar_id(paginas, id)?;
                    let inicio = *posicao
                        .get(id)
                        .ok_or_else(|| Erro::Invalido("a página é de outro cliente".into()))?;
                    ao_redor(&vizinhas, inicio, passos)
                }
            };
            ordem.sort_by_key(|&(longe, i)| {
                (longe, std::cmp::Reverse(vizinhas[i].len()), &todas[i].id)
            });
            let fora = ordem.len().saturating_sub(limite);
            ordem.truncate(limite);
            let novo: HashMap<usize, usize> = ordem
                .iter()
                .enumerate()
                .map(|(n, &(_, i))| (i, n))
                .collect();
            let mut ligacoes: Vec<(usize, usize)> = pares
                .iter()
                .filter_map(|(i, j)| Some((*novo.get(i)?, *novo.get(j)?)))
                .collect();
            ligacoes.sort_unstable();
            let pontos = ordem
                .iter()
                .map(|&(_, i)| Ponto {
                    id: todas[i].id.clone(),
                    titulo: todas[i].titulo.clone(),
                    tipo: todas[i].tipo,
                    cliente: todas[i].cliente.clone(),
                    vizinhas: vizinhas[i].iter().filter(|j| novo.contains_key(j)).count(),
                })
                .collect();
            Ok(Mapa {
                pontos,
                ligacoes,
                fora,
            })
        })
    }
}

/// `(distância, posição)` de quem está a até `passos` ligações de `inicio`, com ele.
fn ao_redor(vizinhas: &[HashSet<usize>], inicio: usize, passos: usize) -> Vec<(usize, usize)> {
    let mut vistos = HashSet::from([inicio]);
    let mut achados = vec![(0, inicio)];
    let mut n = 0;
    while let Some(&(longe, i)) = achados.get(n) {
        n += 1;
        if longe == passos {
            break;
        }
        for &j in &vizinhas[i] {
            if vistos.insert(j) {
                achados.push((longe + 1, j));
            }
        }
    }
    achados
}

/// O texto de `a` como está, com o que `b` tem a mais.
fn corpos_juntos(a: &Pagina, b: &Pagina) -> String {
    let mut corpo = a.corpo.clone();
    if a.tipo == Tipo::Nota {
        com_mais(&mut corpo, &format!("## {}", numa_linha(&b.titulo)));
        com_mais(&mut corpo, &b.corpo);
        return corpo;
    }
    let livre = if b.tipo == Tipo::Nota {
        b.corpo.clone()
    } else {
        let lido = Corpo::ler(&b.corpo);
        let mut ja: HashSet<(String, String)> = Corpo::ler(&corpo)
            .fatos
            .into_iter()
            .map(|f| (dobrar(&f.texto), f.origem))
            .collect();
        for fato in &lido.fatos {
            if ja.insert((dobrar(&fato.texto), fato.origem.clone())) {
                inserir(&mut corpo, fato);
            }
        }
        format!("{}\n\n{}", lido.resumo, lido.anotacoes)
    };
    if !livre.trim().is_empty() {
        if !corpo.lines().any(|l| l.trim_end() == ANOTACOES) {
            com_mais(&mut corpo, ANOTACOES);
        }
        com_mais(&mut corpo, &livre);
    }
    corpo
}

fn com_mais(corpo: &mut String, texto: &str) {
    let texto = texto.trim_matches('\n');
    if texto.trim().is_empty() {
        return;
    }
    if !corpo.is_empty() {
        while !corpo.ends_with("\n\n") {
            corpo.push('\n');
        }
    }
    corpo.push_str(texto);
    corpo.push('\n');
}
