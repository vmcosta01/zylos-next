//! As conversas pelo sentido (F89.4c): cada pedido da pessoa, com a última resposta, vira um
//! vetor. O cálculo corre em segundo plano; enquanto uma troca não tem vetor, só as palavras a
//! acham.

use std::collections::HashMap;

use rusqlite::{params, Connection, Transaction};
use sha2::{Digest, Sha256};

use super::{Linha, PERGUNTA, RESPOSTA};

/// Uma troca aberta: a linha e o pedido, e a última resposta até agora.
type Aberta<'a> = (i64, &'a Linha, Option<&'a str>);

/// Põe as trocas de `linhas` no lugar das que a fonte tinha. As linhas vêm na ordem, cada uma com
/// o rowid dela.
pub(super) fn gravar(
    tx: &Transaction,
    fonte: &str,
    linhas: &[(i64, &Linha)],
) -> rusqlite::Result<()> {
    tx.execute("DELETE FROM trocas WHERE fonte = ?1", [fonte])?;
    // Num projeto, várias conversas (`tarefa`) se misturam.
    let mut abertas: HashMap<Option<u64>, Aberta> = HashMap::new();
    for &(rowid, l) in linhas {
        match l.papel {
            "pessoa" => {
                if let Some(pronta) = abertas.insert(l.tarefa, (rowid, l, None)) {
                    fechar(tx, fonte, pronta)?;
                }
            }
            "bot" => {
                if let Some((_, _, resposta)) = abertas.get_mut(&l.tarefa) {
                    *resposta = Some(&l.texto);
                }
            }
            _ => {}
        }
    }
    abertas
        .into_values()
        .try_for_each(|aberta| fechar(tx, fonte, aberta))
}

fn fechar(
    tx: &Transaction,
    fonte: &str,
    (rowid, pedido, resposta): Aberta,
) -> rusqlite::Result<()> {
    let mut texto: String = pedido.texto.chars().take(PERGUNTA).collect();
    if let Some(r) = resposta {
        texto.push('\n');
        texto.extend(r.chars().take(RESPOSTA));
    }
    let hash = hex::encode(Sha256::digest(&texto));
    tx.prepare_cached(
        "INSERT OR REPLACE INTO trocas (fonte, msg, linha, hash, texto)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?
    .execute(params![fonte, pedido.msg, rowid, hash, texto])?;
    Ok(())
}

/// Tira os vetores de trocas que não existem mais.
pub(super) fn limpar(tx: &Transaction) -> rusqlite::Result<()> {
    tx.execute(
        "DELETE FROM vetores WHERE hash NOT IN (SELECT hash FROM trocas)",
        [],
    )?;
    Ok(())
}

/// O hash e o texto de até `limite` trocas sem vetor deste modelo, das últimas gravadas para as
/// primeiras.
pub(super) fn faltam(
    conn: &Connection,
    modelo: &str,
    limite: usize,
) -> rusqlite::Result<Vec<(String, String)>> {
    conn.prepare_cached(
        "SELECT hash, texto FROM trocas t
         WHERE NOT EXISTS (SELECT 1 FROM vetores v WHERE v.hash = t.hash AND v.modelo = ?1)
         GROUP BY hash ORDER BY MAX(linha) DESC LIMIT ?2",
    )?
    .query_map(params![modelo, limite as i64], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })?
    .collect()
}

/// Guarda o vetor de uma troca, se ela ainda existe: a conversa pode ter sido apagada durante o
/// cálculo.
pub(super) fn guardar(
    conn: &Connection,
    modelo: &str,
    hash: &str,
    vetor: &[f32],
) -> rusqlite::Result<()> {
    let bytes: Vec<u8> = vetor.iter().flat_map(|v| v.to_le_bytes()).collect();
    conn.prepare_cached(
        "INSERT OR REPLACE INTO vetores (hash, modelo, vetor)
         SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM trocas WHERE hash = ?1)",
    )?
    .execute(params![hash, modelo, bytes])?;
    Ok(())
}

/// As linhas dos pedidos das `limite` trocas mais parecidas com `consulta`, só das fontes em
/// `visiveis`. Não há semelhança mínima: com o e5, uma pergunta de poucas palavras pode ficar mais
/// longe da conversa certa do que duas conversas sem relação ficam entre si.
pub(super) fn parecidas(
    tx: &Transaction,
    modelo: &str,
    consulta: &[f32],
    limite: usize,
) -> rusqlite::Result<Vec<i64>> {
    let mut st = tx.prepare_cached(
        "SELECT t.linha, v.vetor FROM trocas t JOIN vetores v ON v.hash = t.hash
         WHERE v.modelo = ?1 AND t.fonte IN (SELECT chave FROM visiveis)",
    )?;
    let mut linhas = st.query([modelo])?;
    let mut notas: Vec<(f32, i64)> = Vec::new();
    while let Some(r) = linhas.next()? {
        let vetor: Vec<f32> = r
            .get_ref(1)?
            .as_blob()?
            .as_chunks()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        let nota = zylos_rag::cosseno(consulta, &vetor);
        notas.push((nota, r.get(0)?));
    }
    // Empate: a troca mais nova.
    notas.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
    notas.truncate(limite);
    Ok(notas.into_iter().map(|(_, linha)| linha).collect())
}
