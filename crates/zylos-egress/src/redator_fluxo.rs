//! Redação de segredos em texto que chega aos pedaços.
//!
//! O fim de um pedaço pode cortar um segredo ao meio: o que já pode ser mostrado sai
//! agora e o resto fica retido até o próximo pedaço (ou até `terminar`).
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.

use std::sync::Arc;

use crate::varredura::Segredos;

/// Marca que substitui cada segredo escondido.
pub const MARCA: &str = "[segredo removido]";

/// Esconde segredos conhecidos num texto que chega aos pedaços.
pub struct RedatorFluxo {
    segredos: Arc<Segredos>,
    max_retido: usize,
    retido: String,
    falhou: bool,
}

impl RedatorFluxo {
    pub fn novo(segredos: Arc<Segredos>) -> Self {
        Self {
            segredos,
            max_retido: 64 * 1024,
            retido: String::new(),
            falhou: false,
        }
    }

    #[cfg(test)]
    pub fn com_max_retido(mut self, bytes: usize) -> Self {
        self.max_retido = bytes;
        self
    }

    /// O que já pode ser mostrado. O fim que pode ser começo de segredo fica retido.
    pub fn empurrar(&mut self, pedaco: &str) -> String {
        if self.falhou {
            return String::new();
        }
        if self.segredos.is_empty() {
            return pedaco.to_string();
        }
        let mut buffer = std::mem::take(&mut self.retido);
        buffer.push_str(pedaco);
        let grupos = grupos(&self.segredos, &buffer);
        let corte = match self.segredos.comeco_possivel(&buffer) {
            Some(pos) => {
                // Se a posição cai dentro de um grupo, o segredo maior pode conter o menor:
                // retém desde o começo do grupo.
                grupos
                    .iter()
                    .find(|g| pos >= g.0 && pos < g.1)
                    .map_or(pos, |g| g.0)
            }
            None => buffer.len(),
        };
        if corte < buffer.len() && buffer.len() - corte > self.max_retido {
            // Falha fechada: o retido cresceu demais; mostra o seguro, marca o resto e
            // descarta tudo o que vier até `terminar`.
            self.falhou = true;
            self.retido.clear();
            let mut saida = String::new();
            saida.push_str(&redigir(&buffer[..corte], &grupos));
            saida.push_str(MARCA);
            return saida;
        }
        let (seguro, resto) = buffer.split_at(corte);
        self.retido = resto.to_string();
        redigir(seguro, &grupos)
    }

    /// Fim do texto: solta o que estava retido (já sem segredos). Depois disso o redator
    /// volta ao começo.
    pub fn terminar(&mut self) -> String {
        if self.falhou {
            self.falhou = false;
            self.retido.clear();
            return String::new();
        }
        let retido = std::mem::take(&mut self.retido);
        if retido.is_empty() {
            return String::new();
        }
        let grupos = grupos(&self.segredos, &retido);
        redigir(&retido, &grupos)
    }
}

/// Troca os segredos conhecidos de um texto inteiro pela marca; `None` se não há nenhum.
pub fn esconder(texto: &str, segredos: &Segredos) -> Option<String> {
    if segredos.is_empty() {
        return None;
    }
    let grupos = grupos(segredos, texto);
    if grupos.is_empty() {
        return None;
    }
    Some(redigir(texto, &grupos))
}

/// Aplica [`esconder`] em todo texto (valores, não chaves) de um JSON; diz se mudou algo.
pub fn esconder_json(v: &mut serde_json::Value, segredos: &Segredos) -> bool {
    match v {
        serde_json::Value::String(s) => {
            if let Some(novo) = esconder(s, segredos) {
                *s = novo;
                true
            } else {
                false
            }
        }
        serde_json::Value::Array(itens) => {
            let mut mudou = false;
            for item in itens.iter_mut() {
                mudou |= esconder_json(item, segredos);
            }
            mudou
        }
        serde_json::Value::Object(objeto) => {
            let mut mudou = false;
            for valor in objeto.values_mut() {
                mudou |= esconder_json(valor, segredos);
            }
            mudou
        }
        _ => false,
    }
}

/// Os intervalos de `trechos` ordenados e juntados: os que se tocam ou se sobrepõem
/// viram um grupo só (uma marca por grupo).
fn grupos(segredos: &Segredos, texto: &str) -> Vec<(usize, usize)> {
    let mut intervalos = segredos.trechos(texto);
    intervalos.sort_unstable();
    let mut r: Vec<(usize, usize)> = Vec::new();
    for (ini, fim) in intervalos {
        if let Some(ult) = r.last_mut() {
            if ini <= ult.1 {
                if fim > ult.1 {
                    ult.1 = fim;
                }
                continue;
            }
        }
        r.push((ini, fim));
    }
    r
}

/// Substitui cada grupo por uma marca, mantendo o texto fora dos grupos.
fn redigir(texto: &str, grupos: &[(usize, usize)]) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut pos = 0;
    for &(ini, fim) in grupos {
        // O texto pode ser só o começo do que gerou os grupos (o resto ficou retido).
        if fim > texto.len() {
            break;
        }
        saida.push_str(&texto[pos..ini]);
        saida.push_str(MARCA);
        pos = fim;
    }
    saida.push_str(&texto[pos..]);
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com_segredos(valores: &[&str]) -> Arc<Segredos> {
        let mut s = Segredos::novo();
        for v in valores {
            assert!(s.acrescentar(v));
        }
        Arc::new(s)
    }

    fn juntar(pedacos: &[&str], segredos: &Arc<Segredos>) -> String {
        let mut r = RedatorFluxo::novo(Arc::clone(segredos));
        let mut saida = String::new();
        for p in pedacos {
            saida.push_str(&r.empurrar(p));
        }
        saida.push_str(&r.terminar());
        saida
    }

    #[test]
    fn segredo_cortado_em_dois_pedacos() {
        let s = com_segredos(&["segredo123"]);
        assert_eq!(
            juntar(&["abc seg", "redo123 fim"], &s),
            "abc [segredo removido] fim"
        );
    }

    #[test]
    fn segredo_cortado_em_tres_pedacos() {
        let s = com_segredos(&["segredo123"]);
        assert_eq!(juntar(&["seg", "redo", "123"], &s), "[segredo removido]");
    }

    #[test]
    fn um_caractere_por_vez() {
        let s = com_segredos(&["segredo123"]);
        let pedacos: Vec<String> = "x segredo123 y".chars().map(|c| c.to_string()).collect();
        let pedacos: Vec<&str> = pedacos.iter().map(|c| c.as_str()).collect();
        assert_eq!(juntar(&pedacos, &s), "x [segredo removido] y");
    }

    #[test]
    fn parecido_que_nao_se_confirma_sai_inteiro() {
        let s = com_segredos(&["segredo123"]);
        assert_eq!(juntar(&["seg", "xyz"], &s), "segxyz");
    }

    #[test]
    fn acentos_no_corte() {
        let s = com_segredos(&["chave-çã123"]);
        assert_eq!(juntar(&["chave-", "çã123"], &s), "[segredo removido]");
    }

    #[test]
    fn segredo_menor_dentro_de_maior() {
        let s = com_segredos(&["abcd1234", "abcd1234efgh"]);
        assert_eq!(juntar(&["abcd1234", "efgh"], &s), "[segredo removido]");
    }

    #[test]
    fn dois_segredos_sobrepostos() {
        let s = com_segredos(&["abcdefgh", "cdefghij"]);
        assert_eq!(juntar(&["abcdefghij"], &s), "[segredo removido]");
    }

    #[test]
    fn estouro_de_max_retido_falha_fechada_e_volta() {
        let s = com_segredos(&["segredo123"]);
        let mut r = RedatorFluxo::novo(Arc::clone(&s)).com_max_retido(4);
        assert_eq!(r.empurrar("seg"), "");
        assert_eq!(r.empurrar("redo"), "[segredo removido]");
        assert_eq!(r.empurrar("123 depois"), "");
        assert_eq!(r.terminar(), "");
        assert_eq!(r.empurrar("ok."), "ok.");
    }

    #[test]
    fn esconder_json_aninhado() {
        let s = com_segredos(&["segredo123"]);
        let mut v: serde_json::Value = serde_json::json!({
        "chave": "segredo123",
          "lista": ["limpo", "x segredo123 y"],
         "aninhado": { "outro": "segredo123" }
        });
        assert!(esconder_json(&mut v, &s));
        assert_eq!(v["chave"], "[segredo removido]");
        assert_eq!(v["lista"][1], "x [segredo removido] y");
        assert_eq!(v["aninhado"]["outro"], "[segredo removido]");
    }

    #[test]
    fn todos_os_cortes_em_dois_pedacos() {
        let s = com_segredos(&["segredo123", "outra-chave-9"]);
        let texto = "a segredo123 b outra-chave-9 c";
        let esperado = esconder(texto, &s).unwrap();
        for corte in 0..=texto.len() {
            if !texto.is_char_boundary(corte) {
                continue;
            }
            let (a, b) = texto.split_at(corte);
            assert_eq!(juntar(&[a, b], &s), esperado, "corte {corte}");
        }
    }
}
