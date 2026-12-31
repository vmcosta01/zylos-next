//! O lado das páginas automáticas de [`crate::esquecer`].

use std::collections::HashSet;

use rusqlite::params;

use super::Escritor;
use crate::esquecer::{Nomes, Saiu};
use crate::Erro;

impl Escritor {
    /// [`crate::cofre::Cerebro::esquecer`], e tira da fila, das provas, das mudanças e da revisão
    /// o que cita `nomes` ou é das páginas que saíram. Espera a rodada em andamento, que podia
    /// escrever o nome de novo.
    pub async fn esquecer(&self, nomes: &Nomes, manter: &HashSet<String>) -> Result<Saiu, Erro> {
        let _vez = self.rodando.lock().await;
        let saiu = self.cerebro.esquecer(nomes, manter)?;
        let mut banco = self.banco();
        let tx = banco.transaction()?;
        let linhas = |sql: &str| -> Result<Vec<(i64, String, String)>, Erro> {
            let mut consulta = tx.prepare(sql)?;
            let lidas = consulta.query_map([], |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?)))?;
            Ok(lidas.collect::<Result<_, _>>()?)
        };
        for (n, fonte, dados) in linhas(
            "SELECT n, fonte, dados || ' ' || erro || ' ' || coalesce(rascunho, '') FROM fila",
        )? {
            if nomes.cita(&fonte) {
                tx.execute("DELETE FROM fila WHERE n = ?1", [n])?;
            } else if nomes.cita(&dados) {
                // Fica a marca de lida, sem o texto: apagar a linha faria o bot ler a mesma
                // conversa de novo e escrever tudo outra vez.
                tx.execute(
                    "UPDATE fila SET dados = '{}', erro = '', rascunho = NULL, estado = 'lida' \
                     WHERE n = ?1",
                    [n],
                )?;
            }
        }
        for (n, fonte, dados) in linhas(
            "SELECT rowid, fonte || ' . ' || titulo, candidatos || ' . ' || coalesce(cliente, '') \
             FROM donos",
        )? {
            if nomes.cita(&fonte) || nomes.cita(&dados) {
                tx.execute("DELETE FROM donos WHERE rowid = ?1", [n])?;
            }
        }
        // As mudanças de uma página que mudou não podem mais ser desfeitas: a versão se foi.
        for (tabela, texto) in [
            ("provas", "origem || ' . ' || fato || ' . ' || trecho"),
            ("escritas", "titulo || ' . ' || fonte || ' . ' || consertos"),
            ("saude", "dados"),
            ("julgadas", "''"),
        ] {
            let sql = format!("SELECT rowid, pagina, {texto} FROM {tabela}");
            for (n, pagina, texto) in linhas(&sql)? {
                let sem_volta = tabela == "escritas" && saiu.mudadas.contains(&pagina);
                if sem_volta || saiu.apagadas.contains(&pagina) || nomes.cita(&texto) {
                    tx.execute(
                        &format!("DELETE FROM {tabela} WHERE rowid = ?1"),
                        params![n],
                    )?;
                }
            }
        }
        tx.commit()?;
        Ok(saiu)
    }
}
