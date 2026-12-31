/// Recibo assinado do tamanho do livro num momento: "até aqui havia N entradas e a última era H".
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Cabeca {
    pub sequencia: u64,
    pub entry_hash: String,
    pub emitida_em: chrono::DateTime<chrono::Utc>,
    pub chave_publica: String,
    pub assinatura: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "problema", rename_all = "snake_case")]
pub enum ProblemaCabeca {
    /// `entry_hash` da cabeça não tem 64 hex: arquivo corrompido ou forjado.
    HashInvalido,
    AssinaturaInvalida,
    ChaveNaoConfiavel,
    Truncado {
        esperado_ate: u64,
        livro_ate: Option<u64>,
    },
    Divergente {
        sequencia: u64,
    },
}

/// Monta a mensagem canônica que é assinada pela cabeça.
/// Formato: "zylos-cabeca-v1:{sequencia}:{entry_hash}:{emitida_em RFC3339 com segundos}".
/// `conferir_cabecas` só aceita `entry_hash` de 64 hex, então os campos não se confundem.
pub fn mensagem_cabeca(
    sequencia: u64,
    entry_hash: &str,
    emitida_em: &chrono::DateTime<chrono::Utc>,
) -> Vec<u8> {
    let tempo = emitida_em.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    format!("zylos-cabeca-v1:{}:{}:{}", sequencia, entry_hash, tempo).into_bytes()
}

/// Emite uma nova cabeça assinada para a última entrada do livro.
pub fn emitir(
    chaves: &crate::LedgerKeys,
    ultima: &crate::LedgerEntry,
    agora: chrono::DateTime<chrono::Utc>,
) -> Cabeca {
    let msg = mensagem_cabeca(ultima.sequence, &ultima.entry_hash, &agora);
    let assinatura = chaves.sign(&msg);
    Cabeca {
        sequencia: ultima.sequence,
        entry_hash: ultima.entry_hash.clone(),
        emitida_em: agora,
        chave_publica: chaves.public_hex(),
        assinatura,
    }
}

/// Confere cabeças guardadas fora do banco contra as entradas: cada cabeça precisa ter
/// assinatura válida de uma chave confiável, o livro precisa ter a entrada `sequencia`
/// (senão Truncado) e o `entry_hash` dela precisa ser o da cabeça (senão Divergente).
pub fn conferir_cabecas(
    entradas: &[crate::LedgerEntry],
    chave_atual: &str,
    cabecas: &[Cabeca],
) -> Vec<ProblemaCabeca> {
    let confiaveis = crate::chaves_confiaveis(entradas, chave_atual);
    let mut problemas = Vec::new();

    for cabeca in cabecas {
        let hash_ok = cabeca.entry_hash.len() == 64
            && cabeca.entry_hash.bytes().all(|b| b.is_ascii_hexdigit());
        if !hash_ok {
            problemas.push(ProblemaCabeca::HashInvalido);
            continue;
        }
        // 1. Verificar se a chave é confiável
        if !confiaveis.contains(&cabeca.chave_publica) {
            problemas.push(ProblemaCabeca::ChaveNaoConfiavel);
            continue;
        }

        // 2. Verificar a assinatura
        let msg = mensagem_cabeca(cabeca.sequencia, &cabeca.entry_hash, &cabeca.emitida_em);
        let valida = crate::LedgerKeys::verify_with_public_key(
            &cabeca.chave_publica,
            &msg,
            &cabeca.assinatura,
        )
        .unwrap_or(false);

        if !valida {
            problemas.push(ProblemaCabeca::AssinaturaInvalida);
            continue;
        }

        // 3. Verificar se o livro tem a entrada esperada
        let entrada_encontrada = entradas.iter().find(|e| e.sequence == cabeca.sequencia);

        match entrada_encontrada {
            None => {
                let livro_ate = entradas.iter().map(|e| e.sequence).max();
                problemas.push(ProblemaCabeca::Truncado {
                    esperado_ate: cabeca.sequencia,
                    livro_ate,
                });
            }
            Some(entrada) => {
                // 4. Verificar se o hash bate
                if entrada.entry_hash != cabeca.entry_hash {
                    problemas.push(ProblemaCabeca::Divergente {
                        sequencia: cabeca.sequencia,
                    });
                }
            }
        }
    }

    problemas
}

/// Serializa uma cabeça como uma linha JSON.
pub fn para_jsonl(c: &Cabeca) -> String {
    serde_json::to_string(c).expect("falha ao serializar cabeca para json")
}

/// A marca que o anexo seguro (F72.1) deixa no lugar de uma linha cortada por uma queda.
fn e_marca_truncada(linha: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(linha).is_ok_and(|v| v["truncada"] == true)
}

/// Lê múltiplas cabeças de um texto JSONL (uma por linha).
pub fn ler_jsonl(texto: &str) -> Result<Vec<Cabeca>, String> {
    let mut saida = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || e_marca_truncada(linha) {
            continue;
        }
        let cabeca: Cabeca =
            serde_json::from_str(linha).map_err(|e| format!("erro na linha {}: {}", i + 1, e))?;
        saida.push(cabeca);
    }
    Ok(saida)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marca_de_linha_cortada_nao_estraga_a_leitura() {
        let marca = r#"{"truncada":true,"bytes":7,"sha256":"ab"}"#;
        assert!(ler_jsonl(marca).unwrap().is_empty());
        assert!(ler_jsonl(r#"{"truncada":false}"#).is_err());
    }

    use crate::{LedgerEntry, LedgerKeys};
    use chrono::Utc;

    fn montar_entrada(seq: u64, previous_hash: &str, chaves: &LedgerKeys) -> LedgerEntry {
        let payload = serde_json::json!({"dado": seq});
        let payload_hash = LedgerEntry::compute_payload_hash(&payload);
        let entry_hash = LedgerEntry::compute_entry_hash(&payload_hash, previous_hash, seq);
        let signature = chaves.sign(entry_hash.as_bytes());

        LedgerEntry {
            id: uuid::Uuid::new_v4().to_string(),
            sequence: seq,
            evidence_type: "teste".to_string(),
            actor: "ator_teste".to_string(),
            description: format!("entrada {}", seq),
            payload,
            payload_hash,
            previous_hash: previous_hash.to_string(),
            entry_hash,
            signature,
            signer_public_key: chaves.public_hex(),
            timestamp: Utc::now(),
            tags: vec![],
        }
    }

    fn montar_cadeia(n: usize, chaves: &LedgerKeys) -> Vec<LedgerEntry> {
        let mut entradas = Vec::with_capacity(n);
        let mut prev = "0".repeat(64);
        for i in 0..n {
            let seq = i as u64;
            let entrada = montar_entrada(seq, &prev, chaves);
            prev = entrada.entry_hash.clone();
            entradas.push(entrada);
        }
        entradas
    }

    #[test]
    fn teste_livro_inteiro_sem_problemas() {
        let chaves = LedgerKeys::generate();
        let entradas = montar_cadeia(5, &chaves);
        let agora = Utc::now();
        let cabeca = emitir(&chaves, &entradas[4], agora);

        let problemas = conferir_cabecas(&entradas, &chaves.public_hex(), &[cabeca]);
        assert!(
            problemas.is_empty(),
            "esperado sem problemas, teve: {:?}",
            problemas
        );
    }

    #[test]
    fn teste_livro_truncado() {
        let chaves = LedgerKeys::generate();
        let entradas = montar_cadeia(5, &chaves);
        let agora = Utc::now();
        let cabeca = emitir(&chaves, &entradas[4], agora);

        // Corta o livro nas 3 primeiras entradas (indices 0, 1, 2)
        let entradas_cortadas = entradas[..3].to_vec();

        let problemas = conferir_cabecas(&entradas_cortadas, &chaves.public_hex(), &[cabeca]);
        assert_eq!(problemas.len(), 1);
        assert_eq!(
            problemas[0],
            ProblemaCabeca::Truncado {
                esperado_ate: 4,
                livro_ate: Some(2),
            }
        );
    }

    #[test]
    fn teste_entrada_divergente() {
        let chaves = LedgerKeys::generate();
        let mut entradas = montar_cadeia(5, &chaves);
        let agora = Utc::now();
        let cabeca = emitir(&chaves, &entradas[4], agora);

        // Troca a entrada 4 por outra com hash diferente
        let outra_chave = LedgerKeys::generate();
        let mut entrada_falsa = montar_entrada(4, &entradas[3].entry_hash, &outra_chave);
        // Conteúdo diferente: a história foi reescrita.
        entrada_falsa.payload = serde_json::json!({"dado": "reescrito"});
        entrada_falsa.payload_hash = LedgerEntry::compute_payload_hash(&entrada_falsa.payload);
        entrada_falsa.entry_hash = LedgerEntry::compute_entry_hash(
            &entrada_falsa.payload_hash,
            &entrada_falsa.previous_hash,
            4,
        );
        entradas[4] = entrada_falsa;

        let problemas = conferir_cabecas(&entradas, &chaves.public_hex(), &[cabeca]);
        assert_eq!(problemas.len(), 1);
        assert_eq!(problemas[0], ProblemaCabeca::Divergente { sequencia: 4 });
    }

    #[test]
    fn teste_assinatura_invalida() {
        let chaves = LedgerKeys::generate();
        let entradas = montar_cadeia(5, &chaves);
        let agora = Utc::now();
        let mut cabeca = emitir(&chaves, &entradas[4], agora);

        // Adultera a assinatura
        cabeca.assinatura = "aa".repeat(64);

        let problemas = conferir_cabecas(&entradas, &chaves.public_hex(), &[cabeca]);
        assert_eq!(problemas.len(), 1);
        assert_eq!(problemas[0], ProblemaCabeca::AssinaturaInvalida);
    }

    #[test]
    fn teste_chave_nao_confiavel() {
        let chaves = LedgerKeys::generate();
        let estranha = LedgerKeys::generate();
        let entradas = montar_cadeia(5, &chaves);
        let agora = Utc::now();
        let cabeca = emitir(&estranha, &entradas[4], agora);

        let problemas = conferir_cabecas(&entradas, &chaves.public_hex(), &[cabeca]);
        assert_eq!(problemas.len(), 1);
        assert_eq!(problemas[0], ProblemaCabeca::ChaveNaoConfiavel);
    }

    #[test]
    fn teste_ida_e_volta_jsonl() {
        let chaves = LedgerKeys::generate();
        let entradas = montar_cadeia(5, &chaves);
        let agora = Utc::now();
        let c1 = emitir(&chaves, &entradas[2], agora);
        let c2 = emitir(&chaves, &entradas[4], agora);

        let l1 = para_jsonl(&c1);
        let l2 = para_jsonl(&c2);
        let texto = format!("{}\n{}\n", l1, l2);

        let lidas = ler_jsonl(&texto).expect("falha ao ler jsonl");
        assert_eq!(lidas.len(), 2);
        assert_eq!(lidas[0], c1);
        assert_eq!(lidas[1], c2);
    }
}
