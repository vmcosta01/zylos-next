//! Lê os registros do diário de mudanças do NTFS (USN) e os aplica no índice.

use super::indice::Indice;

/// Registro de mudança lido do diário do NTFS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Registro {
    pub(crate) id: u64,
    pub(crate) pai: u64,
    pub(crate) motivo: u32,
    pub(crate) pasta: bool,
    pub(crate) nome: String,
}

/// Erros de leitura do bloco devolvido pelo Windows.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub(crate) enum ErroUsn {
    /// O bloco tem menos de 8 bytes, ou um registro não cabe no bloco.
    #[error("bloco cortado")]
    BlocoCortado,
    /// O registro é menor que o cabeçalho de 60 bytes, ou o nome sai do registro.
    #[error("registro impossível")]
    RegistroImpossivel,
}

/// Situação do índice depois de aplicar um registro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Situacao {
    EmDia,
    Refazer,
}

const TAMANHO_CABECALHO: usize = 60;
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;

const MOTIVO_DELETE: u32 = 0x200;
const MOTIVO_RENAME_OLD_NAME: u32 = 0x1000;
const MOTIVO_RENAME_NEW_NAME: u32 = 0x2000;

fn ler_u16(bytes: &[u8], pos: usize) -> Option<u16> {
    let fatia = bytes.get(pos..pos + 2)?;
    Some(u16::from_le_bytes([fatia[0], fatia[1]]))
}

pub(super) fn ler_u32(bytes: &[u8], pos: usize) -> Option<u32> {
    let fatia = bytes.get(pos..pos + 4)?;
    Some(u32::from_le_bytes([fatia[0], fatia[1], fatia[2], fatia[3]]))
}

pub(super) fn ler_u64(bytes: &[u8], pos: usize) -> Option<u64> {
    let fatia = bytes.get(pos..pos + 8)?;
    Some(u64::from_le_bytes([
        fatia[0], fatia[1], fatia[2], fatia[3], fatia[4], fatia[5], fatia[6], fatia[7],
    ]))
}

/// `tamanho` em bytes.
pub(super) fn ler_utf16(bytes: &[u8], pos: usize, tamanho: usize) -> Option<String> {
    let unidades: Vec<u16> = bytes
        .get(pos..pos.checked_add(tamanho)?)?
        .as_chunks()
        .0
        .iter()
        .map(|par| u16::from_le_bytes(*par))
        .collect();
    Some(String::from_utf16_lossy(&unidades))
}

/// Lê o bloco inteiro: 8 bytes com a próxima posição e os registros em seguida.
pub(crate) fn ler_bloco(bloco: &[u8]) -> Result<(u64, Vec<Registro>), ErroUsn> {
    let proxima = ler_u64(bloco, 0).ok_or(ErroUsn::BlocoCortado)?;
    let mut registros = Vec::new();
    let mut pos = 8usize;
    while pos < bloco.len() {
        let tamanho = ler_u32(bloco, pos).ok_or(ErroUsn::BlocoCortado)? as usize;
        if tamanho < TAMANHO_CABECALHO {
            return Err(ErroUsn::RegistroImpossivel);
        }
        let fim = pos
            .checked_add(tamanho)
            .ok_or(ErroUsn::RegistroImpossivel)?;
        if fim > bloco.len() {
            return Err(ErroUsn::BlocoCortado);
        }
        let registro = bloco.get(pos..fim).ok_or(ErroUsn::BlocoCortado)?;
        if ler_u16(registro, 4).unwrap_or(0) == 2 {
            registros.push(ler_registro(registro)?);
        }
        pos = fim;
    }
    Ok((proxima, registros))
}

fn ler_registro(registro: &[u8]) -> Result<Registro, ErroUsn> {
    let id = ler_u64(registro, 8).ok_or(ErroUsn::RegistroImpossivel)?;
    let pai = ler_u64(registro, 16).ok_or(ErroUsn::RegistroImpossivel)?;
    let motivo = ler_u32(registro, 40).ok_or(ErroUsn::RegistroImpossivel)?;
    let atributos = ler_u32(registro, 52).ok_or(ErroUsn::RegistroImpossivel)?;
    let tamanho_nome = ler_u16(registro, 56).ok_or(ErroUsn::RegistroImpossivel)? as usize;
    let deslocamento = ler_u16(registro, 58).ok_or(ErroUsn::RegistroImpossivel)? as usize;
    let nome =
        ler_utf16(registro, deslocamento, tamanho_nome).ok_or(ErroUsn::RegistroImpossivel)?;
    Ok(Registro {
        id,
        pai,
        motivo,
        pasta: atributos & FILE_ATTRIBUTE_DIRECTORY != 0,
        nome,
    })
}

/// Aplica um registro no índice.
///
/// `base` é `None` quando o índice tem o disco inteiro e `Some` quando tem só uma pasta e o que
/// está abaixo dela: aí o que muda no resto do disco fica de fora.
pub(crate) fn aplicar(indice: &mut Indice, r: &Registro, base: Option<u64>) -> Situacao {
    if r.motivo & MOTIVO_DELETE != 0 {
        indice.tirar(r.id);
        return Situacao::EmDia;
    }
    let renomeado = r.motivo & MOTIVO_RENAME_NEW_NAME != 0;
    // O nome velho de quem foi renomeado não interessa: o novo vem no registro seguinte. O nome
    // vazio é como o Windows esconde o que a pessoa não pode ver.
    if r.nome.is_empty() || (r.motivo & MOTIVO_RENAME_OLD_NAME != 0 && !renomeado) {
        return Situacao::EmDia;
    }
    let conhecido = indice.conhece(r.id);
    // Sem ser renomeado, o nome no registro pode ser o de um segundo atalho físico do arquivo.
    if conhecido && !renomeado {
        return Situacao::EmDia;
    }
    if base.is_some_and(|b| r.pai != b && !indice.conhece(r.pai)) {
        indice.tirar(r.id);
        return Situacao::EmDia;
    }
    indice.por(r.id, r.pai, &r.nome, r.pasta);
    // Pasta que veio de fora: os arquivos dela não aparecem no diário.
    if base.is_some() && renomeado && r.pasta && !conhecido {
        return Situacao::Refazer;
    }
    Situacao::EmDia
}

#[cfg(test)]
mod testes {
    use super::super::Procura;
    use super::*;

    fn bytes_u16(v: u16) -> Vec<u8> {
        v.to_le_bytes().to_vec()
    }

    fn bytes_u32(v: u32) -> Vec<u8> {
        v.to_le_bytes().to_vec()
    }

    fn bytes_u64(v: u64) -> Vec<u8> {
        v.to_le_bytes().to_vec()
    }

    fn bytes_i64(v: i64) -> Vec<u8> {
        v.to_le_bytes().to_vec()
    }

    fn registro(id: u64, pai: u64, motivo: u32, pasta: bool, nome: &str, versao: u16) -> Vec<u8> {
        let nome_utf16: Vec<u16> = nome.encode_utf16().collect();
        let tamanho_nome = (nome_utf16.len() * 2) as u16;
        let deslocamento: u16 = 60;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&[0u8; 4]);
        bytes.extend_from_slice(&bytes_u16(versao));
        bytes.extend_from_slice(&bytes_u16(0));
        bytes.extend_from_slice(&bytes_u64(id));
        bytes.extend_from_slice(&bytes_u64(pai));
        bytes.extend_from_slice(&bytes_i64(0));
        bytes.extend_from_slice(&bytes_i64(0));
        bytes.extend_from_slice(&bytes_u32(motivo));
        bytes.extend_from_slice(&bytes_u32(0));
        bytes.extend_from_slice(&bytes_u32(0));
        bytes.extend_from_slice(&bytes_u32(if pasta { 0x10 } else { 0 }));
        bytes.extend_from_slice(&bytes_u16(tamanho_nome));
        bytes.extend_from_slice(&bytes_u16(deslocamento));
        for unidade in &nome_utf16 {
            bytes.extend_from_slice(&bytes_u16(*unidade));
        }
        while bytes.len() % 8 != 0 {
            bytes.push(0);
        }
        let tamanho = bytes.len() as u32;
        bytes[0..4].copy_from_slice(&tamanho.to_le_bytes());
        bytes
    }

    fn bloco(proxima: u64, registros: Vec<Vec<u8>>) -> Vec<u8> {
        let mut bytes = bytes_u64(proxima);
        for r in registros {
            bytes.extend_from_slice(&r);
        }
        bytes
    }

    #[test]
    fn bloco_com_dois_registros_e_um_de_versao_3_no_meio() {
        let bytes = bloco(
            42,
            vec![
                registro(1, 10, 0x100, false, "um.txt", 2),
                registro(2, 10, 0x100, false, "dois.txt", 3),
                registro(3, 10, 0x100, true, "pasta", 2),
            ],
        );
        let (proxima, registros) = ler_bloco(&bytes).unwrap();
        assert_eq!(proxima, 42);
        assert_eq!(registros.len(), 2);
        assert_eq!(registros[0].id, 1);
        assert_eq!(registros[0].nome, "um.txt");
        assert!(!registros[0].pasta);
        assert_eq!(registros[1].id, 3);
        assert_eq!(registros[1].nome, "pasta");
        assert!(registros[1].pasta);
    }

    #[test]
    fn bloco_cortado_e_tamanho_zero_dao_erro_sem_panico() {
        assert_eq!(ler_bloco(&[1, 2, 3]), Err(ErroUsn::BlocoCortado));
        let mut bytes = bytes_u64(0);
        bytes.extend_from_slice(&bytes_u32(0));
        assert_eq!(ler_bloco(&bytes), Err(ErroUsn::RegistroImpossivel));
        let mut bytes = bytes_u64(0);
        bytes.extend_from_slice(&bytes_u32(64));
        bytes.extend_from_slice(&[0u8; 10]);
        assert_eq!(ler_bloco(&bytes), Err(ErroUsn::BlocoCortado));
    }

    #[test]
    fn nome_com_acento() {
        let bytes = bloco(
            1,
            vec![registro(7, 10, 0x100, false, "relatório çã.txt", 2)],
        );
        let (_, registros) = ler_bloco(&bytes).unwrap();
        assert_eq!(registros.len(), 1);
        assert_eq!(registros[0].nome, "relatório çã.txt");
    }

    #[test]
    fn criar_renomear_e_apagar_mudam_o_que_buscar_acha() {
        let mut indice = Indice::default();
        let procura = Procura::nova("alfa").unwrap();
        let r = Registro {
            id: 1,
            pai: 10,
            motivo: 0x100,
            pasta: false,
            nome: "alfa.txt".to_string(),
        };
        aplicar(&mut indice, &r, None);
        assert_eq!(indice.buscar(10, &procura, 10).1, 1);
        let r = Registro {
            id: 1,
            pai: 10,
            motivo: 0x2000,
            pasta: false,
            nome: "beta.txt".to_string(),
        };
        aplicar(&mut indice, &r, None);
        assert_eq!(indice.buscar(10, &procura, 10).1, 0);
        let r = Registro {
            id: 1,
            pai: 10,
            motivo: 0x200,
            pasta: false,
            nome: String::new(),
        };
        aplicar(&mut indice, &r, None);
        assert!(!indice.conhece(1));
    }

    #[test]
    fn segundo_atalho_fisico_nao_troca_o_nome() {
        let mut indice = Indice::default();
        indice.por(1, 10, "original.txt", false);
        let r = Registro {
            id: 1,
            pai: 10,
            motivo: 0x10000,
            pasta: false,
            nome: "atalho.txt".to_string(),
        };
        aplicar(&mut indice, &r, None);
        let procura = Procura::nova("original").unwrap();
        assert_eq!(indice.buscar(10, &procura, 10).1, 1);
        let procura = Procura::nova("atalho").unwrap();
        assert_eq!(indice.buscar(10, &procura, 10).1, 0);
    }

    #[test]
    fn pasta_desconhecida_que_entra_pede_refazer() {
        let mut indice = Indice::default();
        let r = Registro {
            id: 5,
            pai: 10,
            motivo: 0x2000,
            pasta: true,
            nome: "nova".to_string(),
        };
        assert_eq!(aplicar(&mut indice, &r, Some(10)), Situacao::Refazer);
        assert!(indice.conhece(5));
    }

    #[test]
    fn item_que_sai_da_base_some() {
        let mut indice = Indice::default();
        indice.por(1, 10, "dentro.txt", false);
        let r = Registro {
            id: 1,
            pai: 99,
            motivo: 0x2000,
            pasta: false,
            nome: "fora.txt".to_string(),
        };
        assert_eq!(aplicar(&mut indice, &r, Some(10)), Situacao::EmDia);
        assert!(!indice.conhece(1));
    }

    #[test]
    fn criado_fora_da_base_nao_entra() {
        let mut indice = Indice::default();
        let r = Registro {
            id: 1,
            pai: 99,
            motivo: 0x100,
            pasta: true,
            nome: "fora".to_string(),
        };
        aplicar(&mut indice, &r, Some(10));
        assert!(!indice.conhece(1));
    }
}
