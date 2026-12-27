use std::collections::{BTreeSet, HashMap, VecDeque};

use serde::Serialize;

use crate::{Confianca, GrafoCodigo, SimboloNodo, TipoSimbolo};

/// Uma ligação provada: quem chama, onde e com qual confiança.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteEvidencia {
    pub arquivo: String,
    pub linha: usize,
    pub trecho: String,
    pub simbolo: String,
    pub distancia: usize,
    pub confianca: Confianca,
    /// O uso está num teste.
    pub de_teste: bool,
}

/// Raio de impacto de um conjunto de alvos.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RaioImpacto {
    pub alvos: Vec<String>,
    pub sites: Vec<SiteEvidencia>,
    /// Arquivos distintos dos sites + dos alvos, ordenados.
    pub arquivos: Vec<String>,
    pub truncado: bool,
}

/// Nome de exibição do símbolo: `Dono::nome` se houver dono, senão nome.
pub(crate) fn nome_exibicao(s: &SimboloNodo) -> String {
    match &s.dono {
        Some(dono) => format!("{dono}::{}", s.nome),
        None => s.nome.clone(),
    }
}

impl GrafoCodigo {
    /// Busca em largura pelas arestas ao contrário, a partir dos símbolos
    /// de nome dado (`nome` ou `Dono::nome`). Distância 1 = chamador direto.
    pub fn raio_por_simbolos(
        &self,
        nomes: &[String],
        profundidade: usize,
        limite: usize,
    ) -> RaioImpacto {
        let ids: Vec<usize> = nomes
            .iter()
            .flat_map(|n| self.buscar(n))
            .map(|s| s.id)
            .collect();
        self.raio_por_ids(&ids, profundidade, limite)
    }

    /// Raio de impacto a partir de linhas mudadas: os símbolos que contêm cada
    /// linha viram alvos; linha fora de símbolo usa o sintético do arquivo.
    pub fn raio_por_linhas(
        &self,
        mudancas: &[(String, Vec<usize>)],
        profundidade: usize,
        limite: usize,
    ) -> RaioImpacto {
        let mut ids = Vec::new();
        for (arquivo, linhas) in mudancas {
            for &linha in linhas {
                let s = self.simbolo_na_linha(arquivo, linha).or_else(|| {
                    self.simbolos
                        .iter()
                        .find(|s| eh_sintetico(s) && s.arquivo == *arquivo)
                });
                if let Some(s) = s {
                    ids.push(s.id);
                }
            }
        }
        self.raio_por_ids(&ids, profundidade, limite)
    }

    pub(crate) fn raio_por_ids(
        &self,
        ids: &[usize],
        profundidade: usize,
        limite: usize,
    ) -> RaioImpacto {
        // Índice reverso: quem aponta para cada símbolo (uma passada nas arestas).
        let mut entrando: HashMap<usize, Vec<&crate::ArestaEvidencia>> = HashMap::new();
        for a in &self.arestas {
            for &p in &a.para {
                entrando.entry(p).or_default().push(a);
            }
        }
        let mut fila: VecDeque<(usize, usize)> = VecDeque::new();
        let mut visitados: BTreeSet<usize> = BTreeSet::new();
        let mut alvos = BTreeSet::new();
        let mut arquivos: BTreeSet<String> = BTreeSet::new();
        for &id in ids {
            let Some(s) = self.simbolos.get(id) else {
                continue;
            };
            alvos.insert(nome_exibicao(s));
            arquivos.insert(s.arquivo.clone());
            if visitados.insert(id) {
                fila.push_back((id, 0));
            }
        }
        let testes = crate::simbolo::Testes::de(self);
        let mut sites: Vec<SiteEvidencia> = Vec::new();
        let mut truncado = false;
        'largura: while let Some((id, dist)) = fila.pop_front() {
            if dist >= profundidade {
                continue;
            }
            for aresta in entrando.get(&id).map(Vec::as_slice).unwrap_or_default() {
                let Some(origem) = self.simbolos.get(aresta.de) else {
                    continue;
                };
                if sites.len() >= limite {
                    truncado = true;
                    break 'largura;
                }
                let confianca = if aresta.para.len() > 1 {
                    Confianca::Baixa
                } else {
                    aresta.confianca
                };
                sites.push(SiteEvidencia {
                    arquivo: aresta.arquivo.clone(),
                    linha: aresta.linha,
                    trecho: aresta.trecho.clone(),
                    simbolo: nome_exibicao(origem),
                    distancia: dist + 1,
                    confianca,
                    de_teste: testes.contem(aresta.de),
                });
                if visitados.insert(aresta.de) {
                    fila.push_back((aresta.de, dist + 1));
                }
            }
        }
        sites.sort_by(|a, b| {
            (a.distancia, &a.arquivo, a.linha).cmp(&(b.distancia, &b.arquivo, b.linha))
        });
        arquivos.extend(sites.iter().map(|s| s.arquivo.clone()));
        RaioImpacto {
            alvos: alvos.into_iter().collect(),
            sites,
            arquivos: arquivos.into_iter().collect(),
            truncado,
        }
    }
}

/// O símbolo sintético de um arquivo: tipo `Modulo` com o próprio caminho como nome.
pub(crate) fn eh_sintetico(s: &SimboloNodo) -> bool {
    s.tipo == TipoSimbolo::Modulo && s.nome == s.arquivo
}

/// Lê a saída de `git diff -U0` e devolve as linhas mudadas por arquivo.
/// Usa o caminho do lado novo; se o novo é /dev/null (remoção), usa o antigo.
pub fn linhas_do_diff(diff_unificado: &str) -> Vec<(String, Vec<usize>)> {
    let mut resultado: Vec<(String, Vec<usize>)> = Vec::new();
    let mut velho: Option<String> = None;
    let mut apagado = false;
    for linha in diff_unificado.lines() {
        if let Some(resto) = linha.strip_prefix("--- ") {
            velho = Some(caminho_diff(resto));
        } else if let Some(resto) = linha.strip_prefix("+++ ") {
            let novo = caminho_diff(resto);
            apagado = novo == "/dev/null";
            let escolhido = if novo != "/dev/null" {
                Some(novo)
            } else {
                velho.clone()
            };
            if let Some(c) = escolhido.filter(|c| c != "/dev/null" && !c.is_empty()) {
                resultado.push((c, Vec::new()));
            }
        } else if let Some(resto) = linha.strip_prefix("@@") {
            if let (Some((antigas, novas)), Some(ultimo)) = (faixas(resto), resultado.last_mut()) {
                // O grafo é do código de agora: vale o lado novo (remoção pura `+c,0` vira a
                // linha `c`). Arquivo apagado só tem o lado antigo.
                ultimo.1.extend(if apagado { antigas } else { novas });
            }
        }
    }
    for (_, l) in &mut resultado {
        l.sort_unstable();
        l.dedup();
    }
    resultado
}

/// Remove `a/` ou `b/` do caminho do diff; /dev/null fica como está.
fn caminho_diff(resto: &str) -> String {
    let caminho = resto.split('\t').next().unwrap_or(resto).trim();
    caminho
        .strip_prefix("a/")
        .or_else(|| caminho.strip_prefix("b/"))
        .unwrap_or(caminho)
        .to_string()
}

/// Extrai `@@ -a,b +c,d @@`: devolve (linhas do lado antigo, do lado novo).
fn faixas(resto: &str) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut partes = resto.split_whitespace();
    let velha = partes.find(|p| p.starts_with('-'))?;
    let nova = partes.find(|p| p.starts_with('+'))?;
    Some((linhas_da_faixa(velha), linhas_da_faixa(nova)))
}

/// `-a,b` ou `-a` -> lista de linhas 1-based.
fn linhas_da_faixa(faixa: &str) -> Vec<usize> {
    let corpo = &faixa[1..];
    let mut partes = corpo.splitn(2, ',');
    let inicio: usize = partes.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let comprimento: usize = partes.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    if comprimento == 0 {
        return vec![inicio.max(1)];
    }
    (inicio..inicio + comprimento).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{ArestaEvidencia, TipoAresta};

    fn simbolo(id: usize, nome: &str, arquivo: &str, linha: usize) -> SimboloNodo {
        SimboloNodo {
            id,
            nome: nome.to_string(),
            tipo: TipoSimbolo::Funcao,
            arquivo: arquivo.to_string(),
            linha,
            linha_fim: linha + 5,
            dono: None,
        }
    }

    fn aresta(de: usize, para: Vec<usize>, arquivo: &str, linha: usize) -> ArestaEvidencia {
        ArestaEvidencia {
            de,
            para,
            nome_alvo: String::new(),
            tipo: TipoAresta::Chama,
            arquivo: arquivo.to_string(),
            linha,
            trecho: "chamada()".to_string(),
            confianca: Confianca::Alta,
        }
    }

    fn grafo_cadeia() -> GrafoCodigo {
        // a (a.rs:1) -> b (b.rs:1) -> c (c.rs:1)
        GrafoCodigo {
            simbolos: vec![
                simbolo(0, "a", "a.rs", 1),
                simbolo(1, "b", "b.rs", 1),
                simbolo(2, "c", "c.rs", 1),
            ],
            arestas: vec![aresta(0, vec![1], "a.rs", 3), aresta(1, vec![2], "b.rs", 4)],
            arquivos_lidos: 0,
            arquivos_pulados: vec![],
        }
    }

    #[test]
    fn raio_profundidade_1() {
        let g = grafo_cadeia();
        let raio = g.raio_por_simbolos(&["c".to_string()], 1, 100);
        assert_eq!(raio.alvos, vec!["c".to_string()]);
        assert_eq!(raio.sites.len(), 1);
        assert_eq!(raio.sites[0].simbolo, "b");
        assert_eq!(raio.sites[0].distancia, 1);
        assert_eq!(raio.sites[0].arquivo, "b.rs");
        assert!(!raio.truncado);
        assert_eq!(raio.arquivos, vec!["b.rs".to_string(), "c.rs".to_string()]);
    }

    #[test]
    fn raio_profundidade_2() {
        let g = grafo_cadeia();
        let raio = g.raio_por_simbolos(&["c".to_string()], 2, 100);
        assert_eq!(raio.sites.len(), 2);
        assert_eq!(raio.sites[0].simbolo, "b");
        assert_eq!(raio.sites[1].simbolo, "a");
        assert_eq!(raio.sites[1].distancia, 2);
    }

    #[test]
    fn raio_trunca_no_limite() {
        let g = grafo_cadeia();
        let raio = g.raio_por_simbolos(&["c".to_string()], 2, 1);
        assert_eq!(raio.sites.len(), 1);
        assert!(raio.truncado);
    }

    #[test]
    fn aresta_com_varios_candidatos_e_baixa() {
        let mut g = grafo_cadeia();
        g.arestas[1].para = vec![2, 3];
        let raio = g.raio_por_simbolos(&["c".to_string()], 1, 100);
        assert_eq!(raio.sites[0].confianca, Confianca::Baixa);
    }

    #[test]
    fn raio_por_linhas_acha_simbolo() {
        let g = grafo_cadeia();
        let mudancas = vec![("b.rs".to_string(), vec![3])];
        let raio = g.raio_por_linhas(&mudancas, 2, 100);
        assert_eq!(raio.alvos, vec!["b".to_string()]);
        // Chamador direto de b é a.
        assert!(raio.sites.iter().any(|s| s.simbolo == "a"));
    }

    #[test]
    fn diff_dois_arquivos_com_remocao() {
        let diff = "\
--- a/src/um.rs
+++ b/src/um.rs
@@ -10,3 +10,2 @@ fn um() {
 linha velha 1
 linha velha 2
--- a/src/velho.rs
+++ /dev/null
@@ -1,4 +0,0 @@
 apagado 1
 apagado 2
--- a/src/dois.rs
+++ b/src/dois.rs
@@ -5 +5 @@
 trocado
";
        let r = linhas_do_diff(diff);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].0, "src/um.rs");
        // Só o lado novo: 10..11.
        assert_eq!(r[0].1, vec![10, 11]);
        assert_eq!(r[1].0, "src/velho.rs");
        assert_eq!(r[1].1, vec![1, 2, 3, 4]);
        assert_eq!(r[2].0, "src/dois.rs");
        assert_eq!(r[2].1, vec![5]);
    }
}
