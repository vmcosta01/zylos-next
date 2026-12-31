//! Só as últimas imagens vão ao modelo (CÓRTEX C5). Telas do navegador, do computador e do
//! celular se acumulam na conversa; cada pedido manda só as [`MAX_IMAGENS_NO_PEDIDO`] mais
//! recentes como imagem, e as antigas viram uma nota (continuam nas capturas da execução).

use zylos_pensar::conversa::{Mensagem, Parte};

/// Máximo de imagens enviadas ao modelo em um único pedido.
pub const MAX_IMAGENS_NO_PEDIDO: usize = 3;

/// Nota colocada no lugar de toda imagem que ficou fora do corte.
pub const NOTA_IMAGEM_ANTIGA: &str = "[imagem anterior omitida: só as últimas imagens vão ao modelo; ela continua nas capturas da execução]";

/// Partes de uma mensagem, sem distinção de variante.
fn partes_de(m: &Mensagem) -> &[Parte] {
    match m {
        Mensagem::Usuario { partes } => partes.as_slice(),
        Mensagem::Assistente { partes, .. } => partes.as_slice(),
        Mensagem::ResultadoFerramenta { partes, .. } => partes.as_slice(),
    }
}

/// Partes de uma mensagem de forma mutável, sem distinção de variante.
fn partes_de_mut(m: &mut Mensagem) -> &mut [Parte] {
    match m {
        Mensagem::Usuario { partes } => partes.as_mut_slice(),
        Mensagem::Assistente { partes, .. } => partes.as_mut_slice(),
        Mensagem::ResultadoFerramenta { partes, .. } => partes.as_mut_slice(),
    }
}

/// Quantas imagens há no histórico (para só copiar a conversa quando passa do teto).
pub fn contar_imagens(msgs: &[Mensagem]) -> usize {
    msgs.iter()
        .map(|m| {
            partes_de(m)
                .iter()
                .filter(|p| matches!(p, Parte::Imagem { .. }))
                .count()
        })
        .sum()
}

/// Reduz o histórico de conversa às últimas imagens, sem alterar nada mais.
///
/// Percorre todas as partes de todas as mensagens (das três variantes) da
/// última mensagem para a primeira. Das imagens encontradas, apenas as
/// `manter` últimas são preservadas; cada imagem mais antiga é substituída por
/// `Parte::texto(NOTA_IMAGEM_ANTIGA)`. A ordem das mensagens e a ordem das
/// partes dentro de cada mensagem são preservadas, e textos e raciocínios são
/// devolvidos intactos.
///
/// Função pura: não lê nem escreve estado global, consome o `Vec<Mensagem>`
/// recebido e devolve um novo `Vec<Mensagem>` com o mesmo comprimento.
/// Se `manter` for maior do que o total de imagens, nada é cortado; se for
/// zero, todas as imagens viram nota.
pub fn so_as_ultimas_imagens(mut msgs: Vec<Mensagem>, manter: usize) -> Vec<Mensagem> {
    let total = contar_imagens(&msgs);
    let cortar: usize = total.saturating_sub(manter);
    let mut vistos: usize = 0;
    for m in msgs.iter_mut() {
        for parte in partes_de_mut(m).iter_mut() {
            if !matches!(parte, Parte::Imagem { .. }) {
                continue;
            }
            vistos += 1;
            if vistos <= cortar {
                *parte = Parte::texto(NOTA_IMAGEM_ANTIGA);
            }
        }
    }
    msgs
}

#[cfg(test)]
mod testes {
    use super::*;

    fn msg_imagem(id: &str, base64: &str) -> Mensagem {
        Mensagem::ResultadoFerramenta {
            id_chamada: id.to_string(),
            partes: vec![
                Parte::texto(format!("passo {id}")),
                Parte::Imagem {
                    mime: "image/png".to_string(),
                    base64: base64.to_string(),
                },
            ],
            erro: false,
        }
    }

    fn historico_20_imagens() -> Vec<Mensagem> {
        (0..20)
            .map(|i| msg_imagem(&format!("c{i}"), &format!("i{i}")))
            .collect()
    }

    fn base64s(msgs: &[Mensagem]) -> Vec<String> {
        msgs.iter()
            .flat_map(partes_de)
            .filter_map(|p| match p {
                Parte::Imagem { base64, .. } => Some(base64.clone()),
                _ => None,
            })
            .collect()
    }

    fn resumo(msgs: &[Mensagem]) -> Vec<String> {
        msgs.iter()
            .flat_map(partes_de)
            .map(|p| match p {
                Parte::Texto { texto } => format!("T:{texto}"),
                Parte::Imagem { base64, .. } => format!("I:{base64}"),
                Parte::Raciocinio { texto, .. } => format!("R:{texto}"),
                Parte::Bloco { .. } => "B".to_string(),
            })
            .collect()
    }

    fn contar_notas(msgs: &[Mensagem]) -> usize {
        msgs.iter()
            .flat_map(partes_de)
            .filter(|p| matches!(p, Parte::Texto { texto } if texto == NOTA_IMAGEM_ANTIGA))
            .count()
    }

    #[test]
    fn de_vinte_imagens_sobram_apenas_as_tres_ultimas() {
        let saida = so_as_ultimas_imagens(historico_20_imagens(), MAX_IMAGENS_NO_PEDIDO);

        assert_eq!(
            base64s(&saida),
            vec!["i17".to_string(), "i18".to_string(), "i19".to_string()]
        );
        assert_eq!(contar_notas(&saida), 17);
        assert_eq!(saida.len(), 20);
        assert_eq!(saida.iter().map(|m| partes_de(m).len()).sum::<usize>(), 40);
    }

    #[test]
    fn com_duas_imagens_nada_muda() {
        let antes = vec![
            Mensagem::Usuario {
                partes: vec![
                    Parte::texto("olha isso"),
                    Parte::Imagem {
                        mime: "image/png".to_string(),
                        base64: "i0".to_string(),
                    },
                ],
            },
            Mensagem::Assistente {
                partes: vec![
                    Parte::Raciocinio {
                        texto: "analiso".to_string(),
                        assinatura: Some("a".to_string()),
                        cifrado: None,
                        origem: None,
                    },
                    Parte::Imagem {
                        mime: "image/jpeg".to_string(),
                        base64: "i1".to_string(),
                    },
                ],
                chamadas: Vec::new(),
            },
        ];
        let esperado = resumo(&antes);
        for manter in [2, 3, 99] {
            let depois = so_as_ultimas_imagens(antes.clone(), manter);
            assert_eq!(resumo(&depois), esperado, "manter = {manter}");
        }
    }

    #[test]
    fn com_manter_zero_todas_as_imagens_viram_nota() {
        let saida = so_as_ultimas_imagens(historico_20_imagens(), 0);

        assert!(base64s(&saida).is_empty());
        assert_eq!(contar_notas(&saida), 20);
        assert_eq!(saida.len(), 20);
    }
}
