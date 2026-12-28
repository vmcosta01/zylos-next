//! Política de retenção de resultado por ferramenta (T16 / F39.41).
//!
//! Módulo puro: sem rede, sem disco. Define como a saída de cada ferramenta
//! entra na conversa (compactar via CCR, cortar, ou integral sob um teto duro).

use serde::{Deserialize, Serialize};

/// Teto duro em caracteres: nada entra na conversa acima disto.
pub const TETO_DURO: usize = 200_000;

/// Limite padrão (em caracteres) para ferramentas sem regra específica.
pub const LIMITE_PADRAO: usize = 12_000;

/// Modo de retenção do resultado de uma ferramenta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    /// Acima do limite vai para o depósito (CCR) e o modelo recebe a visão;
    /// o corte só sobra se não der para compactar.
    Compactar,
    /// Corta no limite, sem depósito.
    Cortar,
    /// Não compacta; só o teto duro vale.
    Integral,
}

/// Política de retenção: modo e limite em caracteres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Politica {
    pub modo: Modo,
    pub limite: usize,
}

/// Conjunto de regras por nome de ferramenta.
///
/// Padrão de nome: exato, ou terminado em `*` casando prefixo (ex. "web.*"),
/// ou só "*" (qualquer ferramenta). Nome exato vence prefixo; entre prefixos
/// vence o mais longo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Regras {
    regras: Vec<(String, Politica)>,
}

impl Regras {
    fn inserir(&mut self, nome: String, politica: Politica) {
        if let Some(par) = self.regras.iter_mut().find(|(n, _)| *n == nome) {
            par.1 = politica;
        } else {
            self.regras.push((nome, politica));
        }
    }

    fn buscar(&self, ferramenta: &str) -> Option<Politica> {
        let mut melhor: Option<Politica> = None;
        let mut melhor_prefixo: usize = 0;
        for (nome, politica) in &self.regras {
            if nome == ferramenta {
                return Some(*politica);
            }
            if let Some(prefixo) = nome.strip_suffix('*') {
                if ferramenta.starts_with(prefixo) && prefixo.len() >= melhor_prefixo {
                    melhor_prefixo = prefixo.len();
                    melhor = Some(*politica);
                }
            }
        }
        melhor
    }

    /// Regras padrão: "arquivos.ler" compacta com limite usize::MAX (tem
    /// paginação própria); qualquer outra compacta com LIMITE_PADRAO.
    pub fn padrao() -> Regras {
        let mut r = Regras::default();
        r.inserir(
            "arquivos.ler".to_string(),
            Politica {
                modo: Modo::Compactar,
                limite: usize::MAX,
            },
        );
        r.inserir(
            "*".to_string(),
            Politica {
                modo: Modo::Compactar,
                limite: LIMITE_PADRAO,
            },
        );
        r
    }

    /// Lê regras de texto no formato `nome=modo[:limite],nome2=modo`.
    /// Espaços em volta são ignorados; as regras vêm POR CIMA das padrão.
    pub fn de_texto(s: &str) -> Result<Regras, String> {
        let mut regras = Regras::padrao();
        for item in s.split(',') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let (nome, resto) = match item.split_once('=') {
                Some(par) => par,
                None => {
                    return Err(format!(
                        "item sem '=': '{}' (esperado nome=modo[:limite])",
                        item
                    ))
                }
            };
            let nome = nome.trim();
            if nome.is_empty() {
                return Err(format!("nome vazio no item '{}'", item));
            }
            let (modo_str, limite) = match resto.trim().split_once(':') {
                Some((m, l)) => (m.trim(), Some(l.trim())),
                None => (resto.trim(), None),
            };
            let modo = match modo_str.to_ascii_lowercase().as_str() {
                "compactar" => Modo::Compactar,
                "cortar" => Modo::Cortar,
                "integral" => Modo::Integral,
                outra => {
                    return Err(format!(
                        "modo inválido '{}' (use compactar, cortar ou integral)",
                        outra
                    ))
                }
            };
            let limite = match limite {
                None => LIMITE_PADRAO,
                Some(txt) => txt
                    .parse::<usize>()
                    .map_err(|_| format!("limite não numérico: '{}'", txt))?,
            };
            regras.inserir(nome.to_string(), Politica { modo, limite });
        }
        Ok(regras)
    }

    /// Lê `ZYLOS_RETENCAO` via `get`; ausente, vazia ou inválida = `padrao()`.
    pub fn do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> Regras {
        match get("ZYLOS_RETENCAO") {
            Some(s) if !s.trim().is_empty() => match Regras::de_texto(&s) {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!(%e, "ZYLOS_RETENCAO inválida, usando o padrão");
                    Regras::padrao()
                }
            },
            _ => Regras::padrao(),
        }
    }

    /// Política efetiva para a ferramenta dada, respeitando `max_geral` e o
    /// teto duro. Sem regra: Compactar com `min(LIMITE_PADRAO, max_geral)`.
    pub fn para(&self, ferramenta: &str, max_geral: usize) -> Politica {
        match self.buscar(ferramenta) {
            Some(p) => {
                let limite = if p.modo == Modo::Integral {
                    TETO_DURO
                } else {
                    p.limite.min(max_geral).min(TETO_DURO)
                };
                Politica {
                    modo: p.modo,
                    limite,
                }
            }
            None => Politica {
                modo: Modo::Compactar,
                limite: LIMITE_PADRAO.min(max_geral),
            },
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// 90.4: o que `estudo.ler` entrega conta como lido, então não pode ser cortado no caminho.
    #[test]
    fn padrao_nao_corta_uma_leitura_de_estudo() {
        let p = Regras::padrao().para("estudo.ler", 20_000);
        assert!(p.limite >= zylos_ferramentas::estudos::LIMITE_DA_LEITURA + 500);
    }

    #[test]
    fn padrao_arquivos_ler_usa_max_geral() {
        let r = Regras::padrao();
        let p = r.para("arquivos.ler", 30_000);
        assert_eq!(
            p,
            Politica {
                modo: Modo::Compactar,
                limite: 30_000
            }
        );
    }

    #[test]
    fn padrao_outra_ferramenta_usa_12_000() {
        let r = Regras::padrao();
        let p = r.para("web.buscar", 30_000);
        assert_eq!(
            p,
            Politica {
                modo: Modo::Compactar,
                limite: 12_000
            }
        );
        let p2 = r.para("web.buscar", 5_000);
        assert_eq!(p2.limite, 5_000);
    }

    #[test]
    fn nome_exato_vence_prefixo() {
        let r = Regras::de_texto("web.buscar=cortar:8000,web.*=integral").expect("ok");
        assert_eq!(r.para("web.buscar", 50_000).modo, Modo::Cortar);
        assert_eq!(r.para("web.outro", 50_000).modo, Modo::Integral);
    }

    #[test]
    fn prefixo_mais_longo_vence() {
        let r = Regras::de_texto("*=cortar,web.*=integral,web.buscar.*=cortar:500").expect("ok");
        assert_eq!(r.para("web.buscar.pagina", 50_000).limite, 500);
        assert_eq!(r.para("web.x", 50_000).modo, Modo::Integral);
        assert_eq!(r.para("outra", 50_000).modo, Modo::Cortar);
    }

    #[test]
    fn de_texto_tres_modos_e_limite_ausente() {
        let r = Regras::de_texto(
            " a.* = cortar:8000 , b.executar=compactar:6000 , c.*=integral , d=compactar ",
        )
        .expect("ok");
        assert_eq!(
            r.para("a.x", 50_000),
            Politica {
                modo: Modo::Cortar,
                limite: 8_000
            }
        );
        assert_eq!(
            r.para("b.executar", 50_000),
            Politica {
                modo: Modo::Compactar,
                limite: 6_000
            }
        );
        assert_eq!(
            r.para("c.y", 50_000),
            Politica {
                modo: Modo::Integral,
                limite: TETO_DURO
            }
        );
        assert_eq!(
            r.para("d", 50_000),
            Politica {
                modo: Modo::Compactar,
                limite: LIMITE_PADRAO
            }
        );
    }

    #[test]
    fn de_texto_erros() {
        assert!(Regras::de_texto("web.buscar").is_err());
        assert!(Regras::de_texto("web.buscar=quebrar:8000").is_err());
        assert!(Regras::de_texto("web.buscar=cortar:abc").is_err());
    }

    #[test]
    fn do_ambiente_invalido_cai_no_padrao() {
        let get = |_: &str| Some("isso nao vale".to_string());
        let r = Regras::do_ambiente(&get);
        assert_eq!(r, Regras::padrao());
        let vazio = |_: &str| None;
        assert_eq!(Regras::do_ambiente(&vazio), Regras::padrao());
    }

    #[test]
    fn do_ambiente_valido_aplica_regras() {
        let get = |_: &str| Some("mcp.*=integral".to_string());
        let r = Regras::do_ambiente(&get);
        assert_eq!(r.para("mcp.ferr", 50_000).modo, Modo::Integral);
    }

    #[test]
    fn integral_usa_teto_duro_com_max_geral_pequeno() {
        let r = Regras::de_texto("x=integral").expect("ok");
        let p = r.para("x", 100);
        assert_eq!(
            p,
            Politica {
                modo: Modo::Integral,
                limite: TETO_DURO
            }
        );
    }

    #[test]
    fn nada_passa_do_teto_duro() {
        let r = Regras::de_texto("a=cortar:500000,b=compactar:999999").expect("ok");
        assert_eq!(r.para("a", 400_000).limite, TETO_DURO);
        assert_eq!(r.para("b", usize::MAX).limite, TETO_DURO);
        let padrao = Regras::padrao();
        assert_eq!(padrao.para("arquivos.ler", usize::MAX).limite, TETO_DURO);
    }
}
