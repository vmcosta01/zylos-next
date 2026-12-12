//! Arquivo do contexto compactado (F39.18): o texto inteiro que sai da conversa fica guardado na execução, e o modelo pede de volta uma faixa ou busca com contexto.recuperar_faixa, com limite por turno.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const NOME_FERRAMENTA: &str = "contexto.recuperar_faixa";
pub const MAX_LINHAS_POR_PEDIDO: usize = 200;
pub const MAX_CARACTERES_POR_TURNO: usize = 12_000;
pub const MAX_PEDIDOS_POR_TURNO: u32 = 4;
pub const MAX_ARQUIVADOS: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arquivado {
    pub chave: String,
    pub id_chamada: String,
    pub ferramenta: String,
    pub texto: String,
    pub linhas: usize,
    pub motivo: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArquivoContexto {
    pub itens: Vec<Arquivado>,
    #[serde(default)]
    pub pedidos_no_turno: u32,
    #[serde(default)]
    pub caracteres_no_turno: usize,
}

pub fn chave(texto: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(texto.as_bytes());
    let resultado = hasher.finalize();
    let hex: String = resultado.iter().map(|b| format!("{b:02x}")).collect();
    format!("a{}", &hex[..16])
}

impl ArquivoContexto {
    pub fn arquivar(
        &mut self,
        id_chamada: &str,
        ferramenta: &str,
        texto: &str,
        motivo: &str,
    ) -> String {
        let k = chave(texto);
        if self.itens.iter().any(|item| item.chave == k) {
            return k;
        }
        let linhas = texto.lines().count().max(1);
        let arquivado = Arquivado {
            chave: k.clone(),
            id_chamada: id_chamada.to_string(),
            ferramenta: ferramenta.to_string(),
            texto: texto.to_string(),
            linhas,
            motivo: motivo.to_string(),
        };
        self.itens.push(arquivado);
        if self.itens.len() > MAX_ARQUIVADOS {
            self.itens.remove(0);
        }
        k
    }

    pub fn marcador(a: &Arquivado) -> String {
        format!(
            "[arquivado chave={} linhas={} ferramenta={}: use contexto.recuperar_faixa para ler]",
            a.chave, a.linhas, a.ferramenta
        )
    }

    pub fn novo_turno(&mut self) {
        self.pedidos_no_turno = 0;
        self.caracteres_no_turno = 0;
    }

    pub fn recuperar(
        &mut self,
        chave_busca: &str,
        de: usize,
        ate: usize,
    ) -> Result<String, String> {
        if self.pedidos_no_turno >= MAX_PEDIDOS_POR_TURNO {
            return Err(format!(
                "limite de {} pedidos por turno excedido",
                MAX_PEDIDOS_POR_TURNO
            ));
        }
        if self.caracteres_no_turno >= MAX_CARACTERES_POR_TURNO {
            return Err("limite de caracteres do turno esgotado".to_string());
        }
        let item = match self.itens.iter().find(|i| i.chave == chave_busca) {
            Some(i) => i,
            None => {
                let conhecidas: Vec<&str> = self
                    .itens
                    .iter()
                    .take(5)
                    .map(|i| i.chave.as_str())
                    .collect();
                return Err(format!(
                    "chave desconhecida: {}; chaves existentes: {}",
                    chave_busca,
                    conhecidas.join(", ")
                ));
            }
        };
        let todas_linhas: Vec<&str> = item.texto.lines().collect();
        let total = todas_linhas.len().max(1);
        if de == 0 || de > total {
            return Err(format!(
                "linha inicial invalida: de={}, total de linhas={}",
                de, total
            ));
        }
        let limite_pedido = de + MAX_LINHAS_POR_PEDIDO - 1;
        let ate_final = ate.min(limite_pedido).min(total);
        let mut resultado = String::new();
        for n in de..=ate_final {
            let idx = n - 1;
            let conteudo = if idx < todas_linhas.len() {
                todas_linhas[idx]
            } else {
                ""
            };
            let linha_fmt = format!("{}: {}\n", n, conteudo);
            if self.caracteres_no_turno + resultado.len() + linha_fmt.len()
                > MAX_CARACTERES_POR_TURNO
            {
                resultado.push_str(&format!(
                    "[faixa cortada: limite do turno; continue na linha {}]",
                    n
                ));
                break;
            }
            resultado.push_str(&linha_fmt);
        }
        self.pedidos_no_turno += 1;
        self.caracteres_no_turno += resultado.len();
        if resultado.ends_with('\n') && !resultado.contains("[faixa cortada") {
            resultado.pop();
        }
        Ok(resultado)
    }

    pub fn buscar(&mut self, chave_busca: &str, termo: &str) -> Result<String, String> {
        if self.pedidos_no_turno >= MAX_PEDIDOS_POR_TURNO {
            return Err(format!(
                "limite de {} pedidos por turno excedido",
                MAX_PEDIDOS_POR_TURNO
            ));
        }
        if self.caracteres_no_turno >= MAX_CARACTERES_POR_TURNO {
            return Err("limite de caracteres do turno esgotado".to_string());
        }
        let item = match self.itens.iter().find(|i| i.chave == chave_busca) {
            Some(i) => i,
            None => {
                let conhecidas: Vec<&str> = self
                    .itens
                    .iter()
                    .take(5)
                    .map(|i| i.chave.as_str())
                    .collect();
                return Err(format!(
                    "chave desconhecida: {}; chaves existentes: {}",
                    chave_busca,
                    conhecidas.join(", ")
                ));
            }
        };
        let termo_lower = termo.to_lowercase();
        let todas_linhas: Vec<&str> = item.texto.lines().collect();
        let mut resultado = String::new();
        let mut contagem = 0usize;
        for (idx, linha) in todas_linhas.iter().enumerate() {
            if contagem >= 40 {
                break;
            }
            if linha.to_lowercase().contains(&termo_lower) {
                let n = idx + 1;
                let linha_fmt = format!("{}: {}\n", n, linha);
                if self.caracteres_no_turno + resultado.len() + linha_fmt.len()
                    > MAX_CARACTERES_POR_TURNO
                {
                    resultado.push_str(&format!(
                        "[faixa cortada: limite do turno; continue na linha {}]",
                        n
                    ));
                    break;
                }
                resultado.push_str(&linha_fmt);
                contagem += 1;
            }
        }
        self.pedidos_no_turno += 1;
        self.caracteres_no_turno += resultado.len();
        if resultado.ends_with('\n') && !resultado.contains("[faixa cortada") {
            resultado.pop();
        }
        Ok(resultado)
    }
}

pub fn esquema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "description": "Recupera um trecho de texto arquivado. Informe 'termo' para buscar ou 'de'/'ate' para faixa de linhas.",
        "properties": {
            "chave": {
                "type": "string",
                "description": "Chave do texto arquivado (obrigatorio)"
            },
            "de": {
                "type": "integer",
                "minimum": 1,
                "description": "Linha inicial da faixa (inclusiva, comeca em 1)"
            },
            "ate": {
                "type": "integer",
                "minimum": 1,
                "description": "Linha final da faixa (inclusiva)"
            },
            "termo": {
                "type": "string",
                "description": "Termo de busca (sem diferenciar maiusculas). Use este OU a faixa de/ate."
            }
        },
        "required": ["chave"]
    })
}

pub fn executar(arquivo: &mut ArquivoContexto, args: &serde_json::Value) -> Result<String, String> {
    let bruta = args
        .get("chave")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "argumento obrigatorio 'chave' ausente ou invalido".to_string())?
        .trim();
    // O modelo às vezes manda o id da chamada no lugar da chave do arquivo.
    let por_id = arquivo
        .itens
        .iter()
        .find(|i| i.id_chamada == bruta)
        .map(|i| i.chave.clone());
    let chave_val = por_id.as_deref().unwrap_or(bruta);
    if !arquivo.itens.iter().any(|i| i.chave == chave_val)
        && crate::dobras::chave_normalizada(bruta).starts_with('d')
        && crate::dobras::chave_normalizada(bruta)[1..]
            .chars()
            .all(|c| c.is_ascii_digit())
    {
        return Err(format!(
            "{bruta} é chave de dobra ([dobrado dN]), não de arquivo: use contexto.desdobrar com chave={}",
            crate::dobras::chave_normalizada(bruta)
        ));
    }
    if let Some(termo) = args.get("termo").and_then(|v| v.as_str()) {
        return arquivo.buscar(chave_val, termo);
    }
    let de = args.get("de").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
    let ate_padrao = de + 99;
    let ate = args
        .get("ate")
        .and_then(|v| v.as_u64())
        .unwrap_or(ate_padrao as u64) as usize;
    arquivo.recuperar(chave_val, de, ate)
}

impl ArquivoContexto {
    /// Devolve `true` quando não há itens arquivados (usado para omitir na serialização).
    pub fn vazio(&self) -> bool {
        self.itens.is_empty()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn vazio_reflete_presenca_de_itens() {
        let mut ac = ArquivoContexto::default();
        assert!(ac.vazio());
        ac.arquivar("c1", "ferramenta", "texto", "motivo");
        assert!(!ac.vazio());
    }

    fn texto_com_linhas(n: usize) -> String {
        (1..=n)
            .map(|i| format!("linha {}", i))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn test_recuperar_faixa_de_300_linhas() {
        let mut arq = ArquivoContexto::default();
        let texto = texto_com_linhas(300);
        let k = arq.arquivar("id1", "ferramenta_x", &texto, "compactacao");
        let resultado = arq.recuperar(&k, 10, 20).expect("deve recuperar");
        let esperado: String = (10..=20)
            .map(|i| format!("{}: linha {}", i, i))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(resultado, esperado);
    }

    #[test]
    fn test_idempotencia() {
        let mut arq = ArquivoContexto::default();
        let k1 = arq.arquivar("id1", "f", "texto igual", "motivo");
        let k2 = arq.arquivar("id2", "f", "texto igual", "outro motivo");
        assert_eq!(k1, k2);
        assert_eq!(arq.itens.len(), 1);
    }

    #[test]
    fn test_max_arquivados_remove_mais_velho() {
        let mut arq = ArquivoContexto::default();
        for i in 0..(MAX_ARQUIVADOS + 5) {
            arq.arquivar(&format!("id{}", i), "f", &format!("texto {}", i), "m");
        }
        assert_eq!(arq.itens.len(), MAX_ARQUIVADOS);
        assert_eq!(arq.itens[0].texto, "texto 5");
    }

    #[test]
    fn test_limite_pedidos_por_turno() {
        let mut arq = ArquivoContexto::default();
        let k = arq.arquivar("id", "f", "linha 1\nlinha 2", "m");
        for _ in 0..MAX_PEDIDOS_POR_TURNO {
            assert!(arq.recuperar(&k, 1, 1).is_ok());
        }
        let res = arq.recuperar(&k, 1, 1);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("limite de"));
    }

    #[test]
    fn test_caracteres_esgotados_cortam_com_nota() {
        let mut arq = ArquivoContexto {
            caracteres_no_turno: MAX_CARACTERES_POR_TURNO - 10,
            ..Default::default()
        };
        let texto = "curta\nmedia linha aqui\noutra";
        let k = arq.arquivar("id", "f", texto, "m");
        let res = arq.recuperar(&k, 1, 3).expect("deve retornar algo");
        assert!(res.contains("[faixa cortada: limite do turno; continue na linha"));
    }

    #[test]
    fn test_novo_turno_libera() {
        let mut arq = ArquivoContexto::default();
        let k = arq.arquivar("id", "f", "texto", "m");
        for _ in 0..MAX_PEDIDOS_POR_TURNO {
            let _ = arq.recuperar(&k, 1, 1);
        }
        arq.novo_turno();
        assert_eq!(arq.pedidos_no_turno, 0);
        assert_eq!(arq.caracteres_no_turno, 0);
        assert!(arq.recuperar(&k, 1, 1).is_ok());
    }

    #[test]
    fn test_chave_desconhecida_lista_existentes() {
        let mut arq = ArquivoContexto::default();
        arq.arquivar("id1", "f", "aaa", "m");
        arq.arquivar("id2", "f", "bbb", "m");
        let res = arq.recuperar("chave_invalida", 1, 1);
        assert!(res.is_err());
        let msg = res.unwrap_err();
        assert!(msg.contains("chave desconhecida"));
        assert!(msg.contains("chaves existentes"));
    }

    #[test]
    fn test_buscar_encontra_agulha() {
        let mut arq = ArquivoContexto::default();
        let texto = "palheiro\nagulha dourada\nmais palha\nAGULHA grande";
        let k = arq.arquivar("id", "f", texto, "m");
        let res = arq.buscar(&k, "AgUlHa").expect("deve buscar");
        assert!(res.contains("2: agulha dourada"));
        assert!(res.contains("4: AGULHA grande"));
    }

    #[test]
    fn test_serde_ida_e_volta() {
        let mut arq = ArquivoContexto::default();
        arq.arquivar("id", "f", "texto teste", "motivo");
        arq.pedidos_no_turno = 2;
        arq.caracteres_no_turno = 100;
        let json = serde_json::to_string(&arq).expect("serializar");
        let recuperado: ArquivoContexto = serde_json::from_str(&json).expect("deserializar");
        assert_eq!(arq, recuperado);
    }

    #[test]
    fn test_executar_args_invalidos() {
        let mut arq = ArquivoContexto::default();
        let args = serde_json::json!({"de": 1, "ate": 5});
        let res = executar(&mut arq, &args);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("chave"));
    }

    #[test]
    fn test_marcador_formato() {
        let a = Arquivado {
            chave: "abc".into(),
            id_chamada: "id".into(),
            ferramenta: "ferr".into(),
            texto: "t".into(),
            linhas: 1,
            motivo: "m".into(),
        };
        let m = ArquivoContexto::marcador(&a);
        assert_eq!(
            m,
            "[arquivado chave=abc linhas=1 ferramenta=ferr: use contexto.recuperar_faixa para ler]"
        );
    }

    #[test]
    fn test_de_zero_erro() {
        let mut arq = ArquivoContexto::default();
        let k = arq.arquivar("id", "f", "linha", "m");
        let res = arq.recuperar(&k, 0, 1);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("linha inicial invalida"));
    }

    #[test]
    fn test_erro_nao_conta_pedido() {
        let mut arq = ArquivoContexto::default();
        let k = arq.arquivar("id", "f", "linha", "m");
        assert!(arq.recuperar("inexistente", 1, 1).is_err());
        assert_eq!(arq.pedidos_no_turno, 0);
        assert!(arq.recuperar(&k, 1, 1).is_ok());
        assert_eq!(arq.pedidos_no_turno, 1);
    }
}
