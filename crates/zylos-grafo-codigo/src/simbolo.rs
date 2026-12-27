//! Uma pergunta, uma resposta (F39.47): onde um símbolo é definido, quem quebra se ele mudar e
//! quais testes o cobrem. Não precisa de servidor de linguagem.

use std::collections::HashMap;

use serde::Serialize;

use crate::impacto::{eh_sintetico, nome_exibicao, RaioImpacto};
use crate::{GrafoCodigo, SimboloNodo, TipoSimbolo};

/// Testes citados na resposta.
const MAX_TESTES: usize = 20;

/// Uma definição achada, com o que o raio precisa para exibir.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Definicao {
    pub id: usize,
    pub nome: String,
    pub tipo: TipoSimbolo,
    pub arquivo: String,
    pub linha: usize,
    pub linha_fim: usize,
    pub de_teste: bool,
    pub usos: usize,
    pub exata: bool,
}

/// Resposta de `responder`: a definição, o raio dela e os testes do raio.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Resposta {
    pub definicoes: Vec<Definicao>,
    pub raio: Option<RaioImpacto>,
    pub testes: Vec<String>,
}

/// Arquivo de teste por caminho: pasta de testes, `test_x`, `x_test` ou `.test.`/`.spec.`.
pub fn arquivo_de_teste(caminho: &str) -> bool {
    let (pastas, nome) = caminho.rsplit_once('/').unwrap_or(("", caminho));
    let sem_extensao = nome.rsplit_once('.').map_or(nome, |(n, _)| n);
    pastas
        .split('/')
        .any(|p| matches!(p, "tests" | "test" | "__tests__"))
        || sem_extensao.starts_with("test_")
        || [".test", ".spec", "_test"]
            .iter()
            .any(|fim| sem_extensao.ends_with(fim))
}

/// Quais símbolos são de teste: os de arquivo de teste e, em Rust, os que estão dentro de um
/// `mod tests` (ou `testes`, `test`) do mesmo arquivo.
pub struct Testes(Vec<bool>);

impl Testes {
    /// Confere o grafo inteiro de uma vez.
    pub fn de(g: &GrafoCodigo) -> Self {
        let mut modulos: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
        for m in &g.simbolos {
            if m.tipo == TipoSimbolo::Modulo
                && matches!(m.nome.as_str(), "tests" | "testes" | "test")
            {
                let faixas = modulos.entry(&m.arquivo).or_default();
                faixas.push((m.linha, m.linha_fim));
            }
        }
        let num_modulo = |s: &SimboloNodo| {
            modulos
                .get(s.arquivo.as_str())
                .is_some_and(|f| f.iter().any(|&(de, ate)| de <= s.linha && s.linha <= ate))
        };
        Testes(
            g.simbolos
                .iter()
                .map(|s| arquivo_de_teste(&s.arquivo) || (!eh_sintetico(s) && num_modulo(s)))
                .collect(),
        )
    }

    /// O símbolo `id` é de teste?
    pub fn contem(&self, id: usize) -> bool {
        self.0.get(id).copied().unwrap_or(false)
    }
}

/// Conta, numa passada só, quantas arestas chegam a cada símbolo.
fn usos_por_id(g: &GrafoCodigo) -> HashMap<usize, usize> {
    let mut usos: HashMap<usize, usize> = HashMap::new();
    for a in &g.arestas {
        for &p in &a.para {
            *usos.entry(p).or_default() += 1;
        }
    }
    usos
}

/// `true` quando o tipo tem corpo de verdade (não é `mod`).
fn tem_corpo(tipo: TipoSimbolo) -> bool {
    tipo != TipoSimbolo::Modulo
}

/// Ordena dentro do grupo: fora de teste antes, corpo antes de `mod`, mais usos
/// antes, depois arquivo e linha.
fn ordenar(grupo: &mut [Definicao]) {
    grupo.sort_by(|a, b| {
        a.de_teste
            .cmp(&b.de_teste)
            .then_with(|| tem_corpo(b.tipo).cmp(&tem_corpo(a.tipo)))
            .then_with(|| b.usos.cmp(&a.usos))
            .then_with(|| a.arquivo.cmp(&b.arquivo))
            .then_with(|| a.linha.cmp(&b.linha))
    });
}

/// Monta uma `Definicao` a partir do nodo, com a contagem de usos já calculada.
fn definicao_de(
    testes: &Testes,
    s: &SimboloNodo,
    usos: &HashMap<usize, usize>,
    exata: bool,
) -> Definicao {
    Definicao {
        id: s.id,
        nome: nome_exibicao(s),
        tipo: s.tipo,
        arquivo: s.arquivo.clone(),
        linha: s.linha,
        linha_fim: s.linha_fim,
        de_teste: testes.contem(s.id),
        usos: usos.get(&s.id).copied().unwrap_or(0),
        exata,
    }
}

/// Definições que casam com `nome`, em ordem de relevância.
pub fn definicoes(g: &GrafoCodigo, nome: &str, limite: usize) -> Vec<Definicao> {
    if limite == 0 {
        return Vec::new();
    }
    let usos = usos_por_id(g);
    let testes = Testes::de(g);
    let pedido = nome.trim();
    let (dono, curto) = match pedido.rsplit_once("::") {
        // De `crate::modulo::Tipo::metodo`, o dono é só `Tipo`.
        Some((d, c)) => (d.rsplit("::").next(), c),
        None => (None, pedido),
    };
    let mut exatos: Vec<Definicao> = Vec::new();
    let mut iguais_sem_caixa: Vec<Definicao> = Vec::new();
    let mut contem: Vec<Definicao> = Vec::new();
    for s in &g.simbolos {
        if eh_sintetico(s) {
            continue;
        }
        let exato = match dono {
            Some(_) => s.nome == curto && s.dono.as_deref() == dono,
            None => s.nome == curto,
        };
        if exato {
            exatos.push(definicao_de(&testes, s, &usos, true));
        } else if s.nome.eq_ignore_ascii_case(curto) {
            iguais_sem_caixa.push(definicao_de(&testes, s, &usos, false));
        } else if s.nome.contains(curto) {
            contem.push(definicao_de(&testes, s, &usos, false));
        }
    }
    ordenar(&mut exatos);
    ordenar(&mut iguais_sem_caixa);
    ordenar(&mut contem);
    let mut resultado = exatos;
    resultado.extend(iguais_sem_caixa);
    if resultado.is_empty() {
        resultado.extend(contem);
    }
    resultado.truncate(limite);
    resultado
}

/// Responde "onde isso é definido e o que quebra se eu mudar": definição, raio e testes.
pub fn responder(
    g: &GrafoCodigo,
    nome: &str,
    homonimos: usize,
    profundidade: usize,
    limite: usize,
) -> Resposta {
    let defs = definicoes(g, nome, homonimos);
    let Some(primeira) = defs.first() else {
        return Resposta {
            definicoes: defs,
            raio: None,
            testes: Vec::new(),
        };
    };
    // O raio vem folgado para achar os testes; quem chama recebe só `limite` usos.
    let mut raio = g.raio_por_ids(&[primeira.id], profundidade, limite.max(1000));
    let mut testes: Vec<String> = Vec::new();
    for site in raio.sites.iter().filter(|s| s.de_teste) {
        let teste = format!("{}:{}: {}", site.arquivo, site.linha, site.simbolo);
        if testes.len() < MAX_TESTES && !testes.contains(&teste) {
            testes.push(teste);
        }
    }
    raio.truncado |= raio.sites.len() > limite;
    raio.sites.truncate(limite);
    Resposta {
        definicoes: defs,
        raio: Some(raio),
        testes,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn producao_ganha_de_mod_tests() {
        let g = GrafoCodigo::de_textos(&[
            (
                "src/lib.rs".to_string(),
                "pub fn depositar() {}\n".to_string(),
            ),
            (
                "src/lib.rs".to_string(),
                "#[cfg(test)]\nmod tests {\n    #[test]\n    fn depositar() {}\n}\n".to_string(),
            ),
        ]);
        let defs = definicoes(&g, "depositar", 10);
        assert_eq!(defs.len(), 2);
        assert!(!defs[0].de_teste);
        assert!(defs[1].de_teste);
    }

    #[test]
    fn raio_so_da_primeira_definicao() {
        let g = GrafoCodigo::de_textos(&[
            (
                "src/a.rs".to_string(),
                "pub fn alvo() {}\npub fn chamador_a() { alvo(); }\n".to_string(),
            ),
            (
                "src/b.rs".to_string(),
                "pub fn alvo() {}\npub fn chamador_b() { alvo(); }\n".to_string(),
            ),
        ]);
        let r = responder(&g, "alvo", 10, 1, 10);
        let raio = r.raio.expect("raio da primeira definição");
        assert_eq!(raio.sites.len(), 1);
        assert_eq!(raio.sites[0].arquivo, "src/a.rs");
    }

    #[test]
    fn sem_exato_traz_o_que_contem() {
        let g = GrafoCodigo::de_textos(&[(
            "src/lib.rs".to_string(),
            "pub fn depositar() {}\n".to_string(),
        )]);
        let defs = definicoes(&g, "deposit", 10);
        assert_eq!(defs.len(), 1);
        assert!(!defs[0].exata);
        assert_eq!(defs[0].nome, "depositar");
    }
}
