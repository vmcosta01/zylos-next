//! Decisões pequenas do zylos que valem uma prova formal (F58.14, piloto do google/anneal).
//!
//! Só inteiros e `bool`, sem dependência nenhuma: é o que o perfil 1 do
//! anneal sabe capturar. Cada função aqui é a regra de verdade usada pelo resto do sistema
//! (quem decide chama daqui), e cada uma tem especificação e prova em `provas/` conferidas
//! pelo job noturno `anneal` no Linux. Mudar uma regra daqui sem mudar a especificação deixa
//! a prova vermelha; afrouxar a especificação aparece no diff de `provas/` (portão "a
//! garantia não piora").

#![no_std]
#![forbid(unsafe_code)]

/// Códigos da classe de uma mudança em testes. São `u8` (e não um enum) porque o
/// perfil v1 do anneal só aceita inteiros e bool no retorno; `zylos_prs::eco`
/// converte o código no enum dele.
pub const NEUTRA: u8 = 0;
pub const INICIAL: u8 = 1;
pub const REFATOR: u8 = 2;
pub const APERTO: u8 = 3;
pub const AFROUXAMENTO: u8 = 4;

#[allow(
    clippy::too_many_arguments,
    clippy::if_same_then_else,
    reason = "a classificação usa todos os contadores e ramos iguais por clareza"
)]
pub fn classe_da_mudanca(
    asserts_tirados: u32,
    asserts_postos: u32,
    testes_tirados: u32,
    testes_postos: u32,
    ignores_postos: u32,
    should_panic_tirados: u32,
    should_panic_postos: u32,
    arquivo_novo: bool,
) -> u8 {
    // Uma comparação por `if`, sem `||` encadeado: é o formato que o anneal prova sozinho
    // (o atalho de 3 ou mais termos deixa a análise sem conclusão).
    if asserts_tirados > asserts_postos {
        AFROUXAMENTO
    } else if testes_tirados > testes_postos {
        AFROUXAMENTO
    } else if ignores_postos > 0 {
        AFROUXAMENTO
    } else if should_panic_tirados > should_panic_postos {
        AFROUXAMENTO
    } else if arquivo_novo {
        INICIAL
    } else if asserts_postos > asserts_tirados {
        APERTO
    } else if testes_postos > testes_tirados {
        APERTO
    } else if asserts_tirados > 0 {
        REFATOR
    } else {
        NEUTRA
    }
}

/// Dois achados de revisão falam da mesma coisa (F50.2): Jaccard das palavras ≥ 60%.
///
/// `comuns` são as palavras nos dois, `uniao` as palavras em pelo menos um. Conta em `u64`:
/// `comuns * 10` em `u32` daria a volta com textos enormes e juntaria achados diferentes.
pub fn parecidos(comuns: u32, uniao: u32) -> bool {
    uniao > 0 && (comuns as u64) * 10 >= (uniao as u64) * 6
}

/// A execução está a 2 passos ou menos do limite (F39.14) e o limite não é minúsculo.
///
/// Sem soma: `feitos + 2` daria a volta perto de `u32::MAX`.
pub fn perto_do_fim_dos_passos(feitos: u32, maximo: u32) -> bool {
    maximo >= 5 && (feitos >= maximo || maximo - feitos <= 2)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn afrouxamento_vence_ate_arquivo_novo() {
        assert_eq!(classe_da_mudanca(1, 0, 0, 0, 0, 0, 0, true), AFROUXAMENTO);
        assert_eq!(classe_da_mudanca(0, 0, 0, 0, 1, 0, 0, false), AFROUXAMENTO);
        assert_eq!(classe_da_mudanca(0, 0, 0, 0, 0, 1, 1, false), NEUTRA);
        assert_eq!(classe_da_mudanca(0, 3, 0, 1, 0, 0, 0, true), INICIAL);
        assert_eq!(classe_da_mudanca(1, 2, 0, 0, 0, 0, 0, false), APERTO);
        assert_eq!(classe_da_mudanca(2, 2, 0, 0, 0, 0, 0, false), REFATOR);
    }

    #[test]
    fn jaccard_no_limite_e_sem_volta() {
        assert!(parecidos(6, 10));
        assert!(!parecidos(5, 10));
        assert!(!parecidos(0, 0));
        // Em u64, 10 * comuns daria a volta e viraria um número pequeno.
        assert!(parecidos(u32::MAX, u32::MAX));
        assert!(!parecidos(u32::MAX / 9, u32::MAX));
    }

    #[test]
    fn passos_perto_do_fim_sem_volta() {
        assert!(!perto_do_fim_dos_passos(2, 10));
        assert!(perto_do_fim_dos_passos(8, 10));
        assert!(perto_do_fim_dos_passos(12, 10));
        assert!(!perto_do_fim_dos_passos(3, 4));
        assert!(perto_do_fim_dos_passos(u32::MAX, u32::MAX));
        assert!(!perto_do_fim_dos_passos(0, u32::MAX));
    }
}
