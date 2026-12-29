//! De qual cliente é uma fonte, quando só a pessoa sabe dizer (F89.15).

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Duvida {
    pub fonte: String,
    pub titulo: String,
    pub candidatos: Vec<String>,
}

impl Escritor {
    /// O que a pessoa já disse: o cliente de cada fonte, ou `None` se não é de nenhum.
    pub fn donos(&self) -> Result<HashMap<String, Option<String>>, Erro> {
        let banco = self.banco();
        let mut busca = banco.prepare("SELECT fonte, cliente FROM donos WHERE respondida = 1")?;
        let linhas = busca.query_map([], |l| Ok((l.get(0)?, l.get(1)?)))?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }

    /// Troca as dúvidas pelas de agora. A resposta vale enquanto a fonte continuar em dúvida.
    pub fn guardar_duvidas(&self, duvidas: &[Duvida]) -> Result<(), Erro> {
        let mut banco = self.banco();
        let tx = banco.transaction()?;
        let agora: HashSet<&str> = duvidas.iter().map(|d| d.fonte.as_str()).collect();
        let antes: Vec<String> = tx
            .prepare("SELECT fonte FROM donos")?
            .query_map([], |l| l.get(0))?
            .collect::<Result<_, _>>()?;
        for fonte in antes.iter().filter(|f| !agora.contains(f.as_str())) {
            tx.execute("DELETE FROM donos WHERE fonte = ?1", [fonte])?;
        }
        for d in duvidas {
            tx.execute(
                "INSERT INTO donos (fonte, titulo, candidatos) VALUES (?1, ?2, ?3) \
                 ON CONFLICT (fonte) DO UPDATE SET titulo = ?2, candidatos = ?3",
                params![d.fonte, d.titulo, em_json(&d.candidatos)?],
            )?;
        }
        Ok(tx.commit()?)
    }

    /// As que esperam a pessoa.
    pub fn duvidas_de_dono(&self) -> Result<Vec<Duvida>, Erro> {
        let banco = self.banco();
        let mut busca = banco.prepare(
            "SELECT fonte, titulo, candidatos FROM donos WHERE respondida = 0 ORDER BY titulo",
        )?;
        let linhas = busca.query_map([], |l| Ok((l.get(0)?, l.get(1)?, l.get::<_, String>(2)?)))?;
        linhas
            .map(|l| {
                let (fonte, titulo, candidatos) = l?;
                Ok(Duvida {
                    fonte,
                    titulo,
                    candidatos: de_json(&candidatos)?,
                })
            })
            .collect()
    }

    /// `None`: não é de cliente nenhum.
    pub fn dizer_dono(&self, fonte: &str, cliente: Option<&str>) -> Result<(), Erro> {
        let mudou = self.banco().execute(
            "UPDATE donos SET respondida = 1, cliente = ?2 WHERE fonte = ?1",
            params![fonte, cliente],
        )?;
        match mudou {
            0 => Err(Erro::NaoExiste(fonte.to_string())),
            _ => Ok(()),
        }
    }
}
