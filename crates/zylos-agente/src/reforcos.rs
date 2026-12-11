//! F56.16: reforços do laço (ideias de OpenMonoAgent, OpenCursor e itsaplan; só ideias, nenhum código copiado).

use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

/// Erros de "id que não existe" na execução inteira que encerram o turno (OpenMonoAgent).
/// Um a mais que o aviso de erros seguidos da F40.1, para o modelo ter a chance de corrigir.
pub const LIMITE_IDS_INVENTADOS: u32 = 4;
/// Voltas seguidas só de leitura sem nenhum resultado novo: aviso ao modelo (OpenCursor).
pub const AVISO_SEM_PROGRESSO: u32 = 2;
/// ... e fim da busca.
pub const LIMITE_SEM_PROGRESSO: u32 = 4;
/// Lista JSON com mais itens que isto vai compactada por padrão (itsaplan).
pub const LISTA_MAXIMA: usize = 30;
/// Limite (caracteres) usado para compactar uma lista grande, mesmo abaixo do limite normal.
pub const LIMITE_LISTA: usize = 2_000;

/// O texto de erro de uma ferramenta diz que o identificador pedido não existe
/// (arquivo, id, tarefa, mensagem...). Compara em minúsculas: "não existe", "nao existe",
/// "inexistente", "não encontrad", "nao encontrad", "not found", "no such", "does not exist",
/// "unknown id", "invalid id", "id inválido", "id invalido".
pub fn erro_de_id_inexistente(texto: &str) -> bool {
    let baixo = texto.to_lowercase();
    let marcadores = [
        "não existe",
        "nao existe",
        "inexistente",
        "não encontrad",
        "nao encontrad",
        "not found",
        "no such",
        "does not exist",
        "unknown id",
        "invalid id",
        "id inválido",
        "id invalido",
    ];

    for marcador in marcadores {
        if baixo.contains(marcador) {
            return true;
        }
    }

    false
}

/// Quantos itens tem a maior lista do resultado, se for JSON e passar de LISTA_MAXIMA:
/// array no topo, ou o maior array que seja valor direto de um campo do objeto do topo.
/// Texto que não é JSON → None.
pub fn lista_grande(texto: &str) -> Option<usize> {
    let valor: serde_json::Value = serde_json::from_str(texto).ok()?;

    if let Some(arr) = valor.as_array() {
        if arr.len() > LISTA_MAXIMA {
            return Some(arr.len());
        }
        return None;
    }

    let obj = valor.as_object()?;
    let mut maior = 0;

    for v in obj.values() {
        if let Some(arr) = v.as_array() {
            if arr.len() > maior {
                maior = arr.len();
            }
        }
    }

    if maior > LISTA_MAXIMA {
        return Some(maior);
    }

    None
}

/// O que fazer depois de uma volta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sinal {
    Seguir,
    Avisar(u32),
    Parar(u32),
}

/// Progresso da busca (OpenCursor): guarda impressões (hash std DefaultHasher do texto
/// normalizado: trim + espaços em branco seguidos viram um só) dos resultados de leitura já vistos
/// nesta execução.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Progresso {
    vistos: HashSet<u64>,
    voltas_sem_novo: u32,
}

impl Progresso {
    /// Registra uma volta. `so_leitura` = todas as chamadas da volta foram de leitura (sem
    /// escrita nem ação externa). `resultados` = os textos dos resultados sem erro da volta.
    /// Volta que não é só de leitura, ou que trouxe pelo menos um resultado nunca visto,
    /// zera a contagem e devolve Seguir (e guarda as impressões novas). Volta só de leitura
    /// sem nada novo (inclusive sem resultado) soma 1: devolve Avisar(n) quando n ==
    /// AVISO_SEM_PROGRESSO, Parar(n) quando n >= LIMITE_SEM_PROGRESSO, senão Seguir.
    pub fn registrar_volta(&mut self, so_leitura: bool, resultados: &[&str]) -> Sinal {
        if !so_leitura {
            self.voltas_sem_novo = 0;
            return Sinal::Seguir;
        }

        let mut tem_novo = false;

        for texto in resultados {
            let impressao = hash_normalizado(texto);
            if self.vistos.insert(impressao) {
                tem_novo = true;
            }
        }

        if tem_novo {
            self.voltas_sem_novo = 0;
            return Sinal::Seguir;
        }

        self.voltas_sem_novo += 1;

        if self.voltas_sem_novo >= LIMITE_SEM_PROGRESSO {
            return Sinal::Parar(self.voltas_sem_novo);
        }

        if self.voltas_sem_novo == AVISO_SEM_PROGRESSO {
            return Sinal::Avisar(self.voltas_sem_novo);
        }

        Sinal::Seguir
    }
}

fn normalizar(texto: &str) -> String {
    let mut resultado = String::with_capacity(texto.len());
    let mut ultimo_foi_espaco = false;

    for c in texto.chars() {
        if c.is_whitespace() {
            if !ultimo_foi_espaco && !resultado.is_empty() {
                resultado.push(' ');
                ultimo_foi_espaco = true;
            }
        } else {
            resultado.push(c);
            ultimo_foi_espaco = false;
        }
    }

    while resultado.ends_with(' ') {
        resultado.pop();
    }

    resultado
}

fn hash_normalizado(texto: &str) -> u64 {
    let normalizado = normalizar(texto);
    let mut hasher = DefaultHasher::new();
    normalizado.hash(&mut hasher);
    hasher.finish()
}

/// Texto honesto para o fim por ids inventados.
pub fn texto_ids_inventados(vezes: u32) -> String {
    format!(
        "Parei: {vezes} chamadas usaram identificadores que não existem. Em vez de continuar chutando, preciso que você confira os nomes ou ids certos."
    )
}

/// Aviso ao modelo quando a busca não traz nada novo.
pub fn aviso_sem_progresso(voltas: u32) -> String {
    let restantes = LIMITE_SEM_PROGRESSO - voltas;
    format!(
        "Aviso: as últimas {voltas} voltas de leitura não trouxeram nenhum fato novo. Responda com o que já tem ou mude a busca; mais {restantes} assim e a busca para."
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn erro_de_id_caso_positivo_portugues_com_acento() {
        assert!(erro_de_id_inexistente("O arquivo não existe no disco"));
    }

    #[test]
    fn erro_de_id_caso_positivo_portugues_sem_acento() {
        assert!(erro_de_id_inexistente("Tarefa nao encontrada aqui"));
    }

    #[test]
    fn erro_de_id_caso_positivo_ingles() {
        assert!(erro_de_id_inexistente("Error: not found"));
        assert!(erro_de_id_inexistente("no such file or directory"));
        assert!(erro_de_id_inexistente("does not exist"));
        assert!(erro_de_id_inexistente("unknown id provided"));
        assert!(erro_de_id_inexistente("invalid id given"));
    }

    #[test]
    fn erro_de_id_caso_negativo_permissao_negada() {
        assert!(!erro_de_id_inexistente("permissão negada"));
    }

    #[test]
    fn erro_de_id_caso_negativo_tempo_esgotado() {
        assert!(!erro_de_id_inexistente("tempo esgotado"));
    }

    #[test]
    fn lista_grande_array_acima_do_limite() {
        let itens: Vec<serde_json::Value> = (0..31).map(|i| serde_json::json!(i)).collect();
        let texto = serde_json::to_string(&itens).unwrap();
        assert_eq!(lista_grande(&texto), Some(31));
    }

    #[test]
    fn lista_grande_array_no_limite_exato() {
        let itens: Vec<serde_json::Value> = (0..30).map(|i| serde_json::json!(i)).collect();
        let texto = serde_json::to_string(&itens).unwrap();
        assert_eq!(lista_grande(&texto), None);
    }

    #[test]
    fn lista_grande_objeto_com_array_interno() {
        let itens: Vec<serde_json::Value> = (0..40).map(|i| serde_json::json!(i)).collect();
        let obj = serde_json::json!({ "itens": itens });
        let texto = serde_json::to_string(&obj).unwrap();
        assert_eq!(lista_grande(&texto), Some(40));
    }

    #[test]
    fn lista_grande_texto_nao_json() {
        assert_eq!(lista_grande("isso não é json"), None);
    }

    #[test]
    fn lista_grande_json_com_texto_acentuado() {
        let itens: Vec<serde_json::Value> = (0..35).map(|_| serde_json::json!("café")).collect();
        let texto = serde_json::to_string(&itens).unwrap();
        assert_eq!(lista_grande(&texto), Some(35));
    }

    #[test]
    fn progresso_volta_com_resultado_novo_segue() {
        let mut p = Progresso::default();
        assert_eq!(p.registrar_volta(true, &["dado novo"]), Sinal::Seguir);
    }

    #[test]
    fn progresso_repetir_mesmos_resultados_duas_voltas_avisa() {
        let mut p = Progresso::default();
        // A primeira volta traz o dado novo; as seguintes não trazem nada.
        p.registrar_volta(true, &["mesmo dado"]);
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Seguir);
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Avisar(2));
    }

    #[test]
    fn progresso_repetir_mesmos_resultados_quatro_voltas_para() {
        let mut p = Progresso::default();
        for _ in 0..4 {
            p.registrar_volta(true, &["mesmo dado"]);
        }
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Parar(4));
    }

    #[test]
    fn progresso_volta_com_escrita_no_meio_zera() {
        let mut p = Progresso::default();
        p.registrar_volta(true, &["mesmo dado"]);
        p.registrar_volta(true, &["mesmo dado"]);
        assert_eq!(p.registrar_volta(false, &[]), Sinal::Seguir);
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Seguir);
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Avisar(2));
    }

    #[test]
    fn progresso_diferenca_so_de_espacos_conta_como_igual() {
        let mut p = Progresso::default();
        p.registrar_volta(true, &["um   texto   aqui"]);
        assert_eq!(p.registrar_volta(true, &["um texto aqui"]), Sinal::Seguir);
        assert_eq!(
            p.registrar_volta(true, &[" um texto aqui "]),
            Sinal::Avisar(2)
        );
    }
}
