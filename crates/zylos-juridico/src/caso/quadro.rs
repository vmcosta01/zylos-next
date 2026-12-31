//! As frentes, os pontos já analisados e os documentos já vistos, no banco do caso (F82.9 e F82.10).

use super::{Caso, ErroCaso};
use crate::frentes::Frente;
use crate::impacto::{Marca, Ponto};

pub(super) const ESQUEMA: &str = r#"

CREATE TABLE IF NOT EXISTS frentes (

numero TEXT PRIMARY KEY,

dados TEXT NOT NULL

);

CREATE TABLE IF NOT EXISTS pontos (

id TEXT PRIMARY KEY,

dados TEXT NOT NULL,

refazer INTEGER NOT NULL DEFAULT 0

);

CREATE TABLE IF NOT EXISTS documentos_vistos (

sha256 TEXT PRIMARY KEY,

visto_em TEXT NOT NULL DEFAULT (datetime('now'))

);

"#;

impl Caso {
    /// Grava as frentes; número repetido atualiza a que já existe.
    pub fn gravar_frentes(&mut self, f: &[Frente]) -> Result<(), ErroCaso> {
        let tx = self.db.transaction()?;

        for frente in f {
            let dados = serde_json::to_string(frente).map_err(|e| {
                ErroCaso::Contrato(format!("falha ao gravar frente {}: {}", frente.numero, e))
            })?;

            tx.execute("INSERT INTO frentes (numero, dados) VALUES (?1,?2) ON CONFLICT(numero) DO UPDATE SET dados = excluded.dados", rusqlite::params![frente.numero, dados])?;
        }

        tx.commit()?;

        Ok(())
    }

    /// As frentes do caso, na ordem em que entraram.
    pub fn frentes(&self) -> Result<Vec<Frente>, ErroCaso> {
        let mut stmt = self
            .db
            .prepare("SELECT dados FROM frentes ORDER BY rowid")?;

        let linhas = stmt.query_map([], |row| row.get::<_, String>(0))?;

        let mut saida = Vec::new();

        for linha in linhas {
            let dados = linha?;

            let frente: Frente = serde_json::from_str(&dados)
                .map_err(|e| ErroCaso::Contrato(format!("falha ao ler frente: {}", e)))?;

            saida.push(frente);
        }

        Ok(saida)
    }

    /// Grava os pontos analisados; ponto gravado de novo sai da lista dos que voltam para análise.
    pub fn gravar_pontos(&mut self, p: &[Ponto]) -> Result<(), ErroCaso> {
        let tx = self.db.transaction()?;

        for ponto in p {
            if ponto.id.is_empty() {
                return Err(ErroCaso::Contrato("ponto sem id".to_string()));
            }

            let dados = serde_json::to_string(ponto).map_err(|e| {
                ErroCaso::Contrato(format!("falha ao gravar ponto {}: {}", ponto.id, e))
            })?;

            tx.execute("INSERT INTO pontos (id, dados, refazer) VALUES (?1,?2, 0) ON CONFLICT(id) DO UPDATE SET dados = excluded.dados, refazer = 0", rusqlite::params![ponto.id, dados])?;
        }

        // Dependência com id errado deixaria um ponto sem voltar para análise, em silêncio.
        for ponto in p {
            for id in &ponto.depende_de {
                let existe: bool = tx.query_row(
                    "SELECT EXISTS (SELECT 1 FROM pontos WHERE id = ?1)",
                    [id],
                    |r| r.get(0),
                )?;
                if !existe {
                    return Err(ErroCaso::Contrato(format!(
                        "o ponto {} depende de {id}, que não existe no caso",
                        ponto.id
                    )));
                }
            }
        }
        tx.commit()?;

        Ok(())
    }

    /// Os pontos do caso, na ordem em que entraram.
    pub fn pontos(&self) -> Result<Vec<Ponto>, ErroCaso> {
        let mut stmt = self.db.prepare("SELECT dados FROM pontos ORDER BY rowid")?;

        let linhas = stmt.query_map([], |row| row.get::<_, String>(0))?;

        let mut saida = Vec::new();

        for linha in linhas {
            let dados = linha?;

            let ponto: Ponto = serde_json::from_str(&dados)
                .map_err(|e| ErroCaso::Contrato(format!("falha ao ler ponto: {}", e)))?;

            saida.push(ponto);
        }

        Ok(saida)
    }

    /// Os pontos que esperam nova análise.
    pub fn a_refazer(&self) -> Result<Vec<String>, ErroCaso> {
        let mut stmt = self
            .db
            .prepare("SELECT id FROM pontos WHERE refazer = 1 ORDER BY rowid")?;

        let linhas = stmt.query_map([], |row| row.get::<_, String>(0))?;

        let mut saida = Vec::new();

        for linha in linhas {
            saida.push(linha?);
        }

        Ok(saida)
    }

    /// Se este mesmo documento já passou pelos pontos.
    pub fn documento_visto(&self, documento: &str) -> Result<bool, ErroCaso> {
        let sha = crate::hashes::sha256_hex(documento.as_bytes());

        let mut stmt = self
            .db
            .prepare("SELECT COUNT(*) FROM documentos_vistos WHERE sha256 =?1")?;

        let n: i64 = stmt.query_row(rusqlite::params![sha], |row| row.get(0))?;

        Ok(n > 0)
    }

    /// Aplica as marcas de um documento e devolve os pontos que ele reabriu. Documento já visto não reabre nada.
    pub fn aplicar_documento(
        &mut self,
        documento: &str,
        marcas: &[Marca],
    ) -> Result<Vec<String>, ErroCaso> {
        if self.documento_visto(documento)? {
            return Ok(Vec::new());
        }

        let pontos = self.pontos()?;
        if pontos.is_empty() {
            return Err(ErroCaso::Contrato(
                "o caso não tem pontos gravados".to_string(),
            ));
        }
        let problemas = crate::impacto::conferir(&pontos, marcas, documento);

        if !problemas.is_empty() {
            return Err(ErroCaso::Contrato(problemas.join("; ")));
        }

        let ids = crate::impacto::a_refazer(&pontos, marcas);

        let tx = self.db.transaction()?;

        for id in ids.iter() {
            tx.execute(
                "UPDATE pontos SET refazer = 1 WHERE id = ?1",
                rusqlite::params![id],
            )?;
        }

        let sha = crate::hashes::sha256_hex(documento.as_bytes());

        tx.execute(
            "INSERT INTO documentos_vistos (sha256) VALUES (?1)",
            rusqlite::params![sha],
        )?;

        tx.commit()?;

        Ok(ids)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    use crate::frentes::Tipo;

    use crate::impacto::Efeito;

    fn frente(numero: &str) -> Frente {
        Frente {
            numero: numero.to_string(),

            tipo: Tipo::Principal,

            ligada_a: None,

            representamos: String::new(),

            fase: String::new(),

            classe: String::new(),

            orgao: String::new(),

            ultimo_evento: None,

            prazo: None,
        }
    }

    fn ponto(id: &str, depende_de: Vec<&str>) -> Ponto {
        Ponto {
            id: id.to_string(),

            conclusao: String::new(),

            depende_de: depende_de.into_iter().map(|d| d.to_string()).collect(),
        }
    }

    fn marca(ponto: &str, efeito: Efeito, trecho: &str) -> Marca {
        Marca {
            ponto: ponto.to_string(),

            efeito,

            trecho: trecho.to_string(),

            motivo: String::new(),
        }
    }

    #[test]
    fn gravar_e_reler_frentes_atualizando_uma() -> Result<(), ErroCaso> {
        let mut caso = Caso::em_memoria()?;

        caso.gravar_frentes(&[frente("1"), frente("2")])?;

        let mut f1 = frente("1");

        f1.orgao = "vara".to_string();

        caso.gravar_frentes(&[f1])?;

        let lidas = caso.frentes()?;

        assert_eq!(lidas.len(), 2);

        assert_eq!(lidas.first().map(|f| f.numero.as_str()), Some("1"));

        assert_eq!(lidas.get(1).map(|f| f.numero.as_str()), Some("2"));

        assert_eq!(lidas.first().map(|f| f.orgao.as_str()), Some("vara"));

        Ok(())
    }

    #[test]
    fn documento_contradiz_reabre_e_regravar_tira() -> Result<(), ErroCaso> {
        let mut caso = Caso::em_memoria()?;

        caso.gravar_pontos(&[ponto("a", vec![]), ponto("b", vec!["a"])])?;
        let doc = "o juiz negou o pedido de liminar";

        let marcas = vec![
            marca("a", Efeito::Contradiz, "o juiz negou o pedido"),
            marca("b", Efeito::NaoAfeta, ""),
        ];

        let ids = caso.aplicar_documento(doc, &marcas)?;

        assert_eq!(ids, vec!["a".to_string(), "b".to_string()]);

        assert_eq!(caso.a_refazer()?, vec!["a".to_string(), "b".to_string()]);

        caso.gravar_pontos(&[ponto("a", vec![])])?;
        assert_eq!(caso.a_refazer()?, vec!["b".to_string()]);
        Ok(())
    }

    #[test]
    fn documento_repetido_e_trecho_inventado() -> Result<(), ErroCaso> {
        let mut caso = Caso::em_memoria()?;

        caso.gravar_pontos(&[ponto("a", vec![])])?;

        assert!(caso.gravar_pontos(&[ponto("b", vec!["c"])]).is_err());
        assert_eq!(caso.pontos()?.len(), 1);
        let doc = "o juiz negou o pedido de liminar";

        let marcas = vec![marca("a", Efeito::Contradiz, "o juiz negou o pedido")];
        assert_eq!(caso.aplicar_documento(doc, &marcas)?, vec!["a".to_string()]);
        assert_eq!(caso.aplicar_documento(doc, &marcas)?, Vec::<String>::new());

        let doc2 = "a perícia foi marcada para março";

        let inventado = vec![marca(
            "a",
            Efeito::Contradiz,
            "trecho que nao existe no texto",
        )];

        assert!(caso.aplicar_documento(doc2, &inventado).is_err());

        assert!(!caso.documento_visto(doc2)?);

        Ok(())
    }
}
