//! F95 95.3: as contas da tela em vídeo H.264. Quem comprime no Windows é a `placa`.

/// Lados pares, como o H.264 exige: a coluna ou linha que sobra é cortada. `None` se algum lado
/// ficar menor que 64 ou maior que 4096.
pub fn lados(largura: u32, altura: u32) -> Option<(u32, u32)> {
    let par = |lado: u32| Some(lado & !1).filter(|l| (64..=4096).contains(l));
    Some((par(largura)?, par(altura)?))
}

/// Tamanho em bytes de uma imagem NV12, com largura e altura pares.
pub fn tamanho_nv12(largura: u32, altura: u32) -> usize {
    largura as usize * altura as usize * 3 / 2
}

/// Soma ponderada das cores em ponto fixo de 8 bits, arredondada.
fn conta(pesos: [i32; 3], cor: [i32; 3], base: i32) -> u8 {
    let soma: i32 = pesos.iter().zip(cor).map(|(p, c)| p * c).sum();
    (((soma + 128) >> 8) + base).clamp(0, 255) as u8
}

/// Converte RGBA (`largura_rgba` pontos por linha) para NV12 em BT.709, faixa limitada, usando os
/// primeiros `largura` x `altura` pontos. `false`, sem escrever nada, se os tamanhos não baterem.
pub fn rgba_para_nv12(
    rgba: &[u8],
    largura_rgba: u32,
    largura: u32,
    altura: u32,
    saida: &mut [u8],
) -> bool {
    let (l, a, passo) = (largura as usize, altura as usize, largura_rgba as usize * 4);
    let pares = l > 0 && a > 0 && l % 2 == 0 && a % 2 == 0 && largura <= largura_rgba;
    if !pares || rgba.len() < passo * a || saida.len() != tamanho_nv12(largura, altura) {
        return false;
    }
    let (y, uv) = saida.split_at_mut(l * a);
    let linhas = rgba.chunks_exact(passo * 2).zip(y.chunks_exact_mut(l * 2));
    for ((duas, y), uv) in linhas.zip(uv.chunks_exact_mut(l)) {
        let (de_cima, de_baixo) = duas.split_at(passo);
        let (y_cima, y_baixo) = y.split_at_mut(l);
        for (linha, y) in [(de_cima, y_cima), (de_baixo, y_baixo)] {
            for (p, y) in linha.as_chunks::<4>().0.iter().zip(y) {
                *y = conta([47, 157, 16], [p[0].into(), p[1].into(), p[2].into()], 16);
            }
        }
        let blocos = de_cima
            .as_chunks::<8>()
            .0
            .iter()
            .zip(de_baixo.as_chunks::<8>().0);
        for ((c, b), uv) in blocos.zip(uv.as_chunks_mut::<2>().0) {
            let media = |i: usize| {
                (i32::from(c[i]) + i32::from(c[i + 4]) + i32::from(b[i]) + i32::from(b[i + 4])) / 4
            };
            let cor = [media(0), media(1), media(2)];
            uv[0] = conta([-26, -86, 112], cor, 128);
            uv[1] = conta([112, -102, -10], cor, 128);
        }
    }
    true
}

/// Cada NAL do Annex B, a partir do byte do cabeçalho.
fn nals(h264: &[u8]) -> impl Iterator<Item = &[u8]> {
    // O início de 4 bytes (00 00 00 01) contém o de 3.
    let inicios = h264.windows(3).enumerate();
    inicios
        .filter(|(_, j)| *j == [0, 0, 1])
        .map(|(i, _)| &h264[i + 3..])
}

/// O quadro abre sozinho? Verdadeiro se há um NAL do tipo 5 (IDR).
pub fn tem_chave(h264: &[u8]) -> bool {
    nals(h264).any(|n| n.first().is_some_and(|c| c & 0x1f == 5))
}

/// `avc1.PPCCLL`, com o perfil e o nível do primeiro SPS (NAL do tipo 7).
pub fn codec(h264: &[u8]) -> Option<String> {
    nals(h264).find_map(|n| match n {
        [c, perfil, restricoes, nivel, ..] if c & 0x1f == 7 => {
            Some(format!("avc1.{perfil:02x}{restricoes:02x}{nivel:02x}"))
        }
        _ => None,
    })
}

/// Bits por segundo pedidos à placa. Em 1920x1080, de 1,5 milhão (qualidade 38) a 8 milhões (82);
/// outras telas, na proporção dos pontos.
pub fn taxa(largura: u32, altura: u32, qualidade: u8) -> u32 {
    let q = u64::from(qualidade.clamp(38, 82)) - 38;
    let em_full_hd = 1_500_000 + q * 6_500_000 / 44;
    let bits = em_full_hd * u64::from(largura) * u64::from(altura) / (1920 * 1080);
    bits.clamp(500_000, 20_000_000) as u32
}

#[cfg(test)]
mod testes {
    use super::*;

    fn imagem(largura: u32, altura: u32, r: u8, g: u8, b: u8) -> Vec<u8> {
        let mut v = Vec::with_capacity((largura * altura * 4) as usize);
        for _ in 0..largura * altura {
            v.extend_from_slice(&[r, g, b, 255]);
        }
        v
    }

    #[test]
    fn branco_da_y_235_e_uv_128() {
        let rgba = imagem(2, 2, 255, 255, 255);
        let mut saida = vec![0u8; tamanho_nv12(2, 2)];
        assert!(rgba_para_nv12(&rgba, 2, 2, 2, &mut saida));
        assert_eq!(saida[0], 235);
        assert_eq!(saida[..4], [235; 4]);
        assert_eq!(saida[4], 128);
        assert_eq!(saida[5], 128);
    }

    #[test]
    fn preto_da_y_16_e_uv_128() {
        let rgba = imagem(2, 2, 0, 0, 0);
        let mut saida = vec![0u8; tamanho_nv12(2, 2)];
        assert!(rgba_para_nv12(&rgba, 2, 2, 2, &mut saida));
        assert_eq!(saida[0], 16);
        assert_eq!(saida[1], 16);
        assert_eq!(saida[2], 16);
        assert_eq!(saida[3], 16);
        assert_eq!(saida[4], 128);
        assert_eq!(saida[5], 128);
    }

    #[test]
    fn vermelho_puro() {
        let rgba = imagem(2, 2, 255, 0, 0);
        let mut saida = vec![0u8; tamanho_nv12(2, 2)];
        assert!(rgba_para_nv12(&rgba, 2, 2, 2, &mut saida));
        assert!((saida[0] as i32 - 63).abs() <= 1);
        assert!((saida[4] as i32 - 102).abs() <= 1);
        assert!((saida[5] as i32 - 240).abs() <= 1);
    }

    #[test]
    fn imagem_5x3_vira_4x2_sem_ler_coluna_sobra() {
        let mut rgba = imagem(5, 3, 255, 255, 255);
        // Coluna que sobra (x=4) com cor diferente: não pode afetar o resultado.
        for linha in 0..3u32 {
            let i = (linha * 5 + 4) as usize * 4;
            rgba[i] = 0;
            rgba[i + 1] = 0;
            rgba[i + 2] = 0;
        }
        let mut saida = vec![0u8; tamanho_nv12(4, 2)];
        assert!(rgba_para_nv12(&rgba, 5, 4, 2, &mut saida));
        assert_eq!(saida[0], 235);
        assert_eq!(saida[..8], [235; 8]);
        assert_eq!(saida[8..], [128; 4]);
    }

    #[test]
    fn tamanho_errado_devolve_false() {
        let rgba = imagem(2, 2, 255, 255, 255);
        let mut saida = vec![0u8; tamanho_nv12(2, 2) - 1];
        assert!(!rgba_para_nv12(&rgba, 2, 2, 2, &mut saida));
    }

    #[test]
    fn lados_corta_para_par() {
        assert_eq!(lados(1367, 769), Some((1366, 768)));
    }

    #[test]
    fn tem_chave_com_inicio_curto() {
        let h264 = [0, 0, 1, 0x65, 0x88, 0x84];
        assert!(tem_chave(&h264));
    }

    #[test]
    fn tem_chave_com_inicio_longo() {
        let h264 = [0, 0, 0, 1, 0x65, 0x88, 0x84];
        assert!(tem_chave(&h264));
    }

    #[test]
    fn tem_chave_falso_com_so_nal_1() {
        let h264 = [0, 0, 1, 0x41, 0x88, 0x84];
        assert!(!tem_chave(&h264));
    }

    #[test]
    fn codec_de_sps() {
        let h264 = [0, 0, 1, 0x67, 0x42, 0xc0, 0x1f, 0x00];
        assert_eq!(codec(&h264), Some("avc1.42c01f".to_string()));
    }

    #[test]
    fn taxa_nos_extremos() {
        assert_eq!(taxa(1920, 1080, 38), 1_500_000);
        assert_eq!(taxa(1920, 1080, 82), 8_000_000);
    }
}
