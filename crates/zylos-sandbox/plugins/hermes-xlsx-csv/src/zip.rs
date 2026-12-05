//! Leitor mínimo de ZIP (só o que um `.xlsx` usa: guardado ou deflate, sem ZIP64).

pub struct Zip<'a> {
    dados: &'a [u8],
    entradas: Vec<(String, u16, usize, usize)>,
}

fn u16_em(d: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(i..i + 2)?.try_into().ok()?))
}

fn u32_em(d: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?))
}

impl<'a> Zip<'a> {
    pub fn abrir(dados: &'a [u8]) -> Option<Self> {
        if dados.len() < 22 {
            return None;
        }
        let inicio_busca = dados.len().saturating_sub(22 + 65_535);
        let fim = (inicio_busca..=dados.len() - 22)
            .rev()
            .find(|&i| u32_em(dados, i) == Some(0x0605_4b50))?;
        let total = u16_em(dados, fim + 10)? as usize;
        let mut p = u32_em(dados, fim + 16)? as usize;
        let mut entradas = Vec::with_capacity(total);
        for _ in 0..total {
            if u32_em(dados, p)? != 0x0201_4b50 {
                return None;
            }
            let metodo = u16_em(dados, p + 10)?;
            let comprimido = u32_em(dados, p + 20)? as usize;
            let n = u16_em(dados, p + 28)? as usize;
            let extra = u16_em(dados, p + 30)? as usize;
            let comentario = u16_em(dados, p + 32)? as usize;
            let local = u32_em(dados, p + 42)? as usize;
            let nome = String::from_utf8_lossy(dados.get(p + 46..p + 46 + n)?).to_string();
            entradas.push((nome, metodo, comprimido, local));
            p += 46 + n + extra + comentario;
        }
        Some(Zip { dados, entradas })
    }

    pub fn ler(&self, nome: &str) -> Option<Vec<u8>> {
        let (_, metodo, comprimido, local) = self.entradas.iter().find(|e| e.0 == nome)?;
        let d = self.dados;
        if u32_em(d, *local)? != 0x0403_4b50 {
            return None;
        }
        let n = u16_em(d, local + 26)? as usize;
        let extra = u16_em(d, local + 28)? as usize;
        let ini = local + 30 + n + extra;
        let bruto = d.get(ini..ini + comprimido)?;
        match metodo {
            0 => Some(bruto.to_vec()),
            8 => miniz_oxide::inflate::decompress_to_vec(bruto).ok(),
            _ => None,
        }
    }

    pub fn ler_texto(&self, nome: &str) -> Option<String> {
        String::from_utf8(self.ler(nome)?).ok()
    }
}
