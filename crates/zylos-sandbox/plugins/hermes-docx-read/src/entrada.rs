//! Validação da entrada, na mesma ordem e com as mesmas mensagens do adaptador da gravação.

use crate::zip::Zip;

/// Valida entrada e processa o documento .docx
pub fn ler(entrada: &serde_json::Value) -> Result<serde_json::Value, (String, String)> {
    // A mensagem sai aparada, como o gravador a lê da última linha do traceback.
    ler_bruto(entrada).map_err(|(t, m)| (t, m.trim().to_string()))
}

fn ler_bruto(entrada: &serde_json::Value) -> Result<serde_json::Value, (String, String)> {
    // 1. Validar que é objeto JSON
    let obj = match entrada.as_object() {
        Some(o) => o,
        None => {
            return Err((
                "EntradaInvalidaError".into(),
                "entrada precisa ser um objeto JSON".into(),
            ));
        }
    };

    // 2. Validar arquivo_b64 presente e é string
    let arquivo_b64 = match obj.get("arquivo_b64") {
        Some(serde_json::Value::String(s)) => s,
        _ => {
            return Err((
                "EntradaInvalidaError".into(),
                "arquivo_b64 é obrigatório e precisa ser string".into(),
            ));
        }
    };

    // 3. Validar modo presente e é string
    let modo = match obj.get("modo") {
        Some(serde_json::Value::String(s)) => s,
        _ => {
            return Err((
                "EntradaInvalidaError".into(),
                "modo é obrigatório e precisa ser string".into(),
            ));
        }
    };

    // 4. Validar modo conhecido
    if modo != "texto" && modo != "estrutura" && modo != "estilos" {
        return Err((
            "EntradaInvalidaError".into(),
            format!("modo desconhecido: {modo}"),
        ));
    }

    // 5. Validar base64 (alfabeto padrão + padding correto)
    let dados = match decodificar_base64_validado(arquivo_b64) {
        Ok(d) => d,
        Err(_) => {
            return Err((
                "EntradaInvalidaError".into(),
                "arquivo_b64 não é base64 válido".into(),
            ));
        }
    };

    // 6. Validar canonicidade: re-encode deve produzir o mesmo texto
    let re_encoded = base64_encode_pad(&dados);
    if re_encoded != *arquivo_b64 {
        return Err((
            "EntradaInvalidaError".into(),
            "arquivo_b64 não é canônico".into(),
        ));
    }

    // 7. Abrir como ZIP (.docx)
    let zip = match Zip::abrir(&dados) {
        Some(z) => z,
        None => {
            return Err((
                "ArquivoInvalidoError".into(),
                "não é um arquivo .docx".into(),
            ));
        }
    };

    // 8. O resto (partes do pacote, semântica do python-docx) fica em `modelo`.
    let resultado = crate::modelo::processar(&zip, modo)?;
    Ok(serde_json::json!({"modo": modo, "resultado": resultado}))
}

/// Decodifica base64 com validação estrita (apenas alfabeto padrão + '=' padding)
fn decodificar_base64_validado(input: &str) -> Result<Vec<u8>, ()> {
    // Verificar caracteres válidos
    for c in input.chars() {
        match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '+' | '/' | '=' => {}
            _ => return Err(()),
        }
    }

    // Padding só pode aparecer no final
    let pad_pos = input.find('=');
    if let Some(pos) = pad_pos {
        // Tudo após o primeiro '=' deve ser '='
        for c in input[pos..].chars() {
            if c != '=' {
                return Err(());
            }
        }
        // No máximo 2 '='
        let pad_count = input.len() - pos;
        if pad_count > 2 {
            return Err(());
        }
    }

    // Comprimento válido (múltiplo de 4 quando tem padding)
    if input.contains('=') && !input.len().is_multiple_of(4) {
        return Err(());
    }

    // Sem padding, comprimento pode ser qualquer um, mas decode deve funcionar
    decodificar_base64_raw(input).map_err(|_| ())
}

/// Decodificação base64 manual sem dependência externa
fn decodificar_base64_raw(input: &str) -> Result<Vec<u8>, ()> {
    let table = |c: u8| -> Result<u8, ()> {
        match c {
            b'A'..=b'Z' => Ok(c - b'A'),
            b'a'..=b'z' => Ok(c - b'a' + 26),
            b'0'..=b'9' => Ok(c - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            b'=' => Ok(0), // tratado separadamente
            _ => Err(()),
        }
    };

    let bytes = input.as_bytes();
    let len = bytes.len();
    if len == 0 {
        return Ok(Vec::new());
    }

    // Remover padding para cálculo
    let pad = if len >= 2 && bytes[len - 1] == b'=' {
        if len >= 2 && bytes[len - 2] == b'=' {
            2
        } else {
            1
        }
    } else {
        0
    };

    let effective_len = len - pad;
    let out_len = (effective_len * 3) / 4;
    let mut out = Vec::with_capacity(out_len);

    let mut i = 0;
    while i < effective_len {
        let remaining = effective_len - i;
        let chunk_size = if remaining >= 4 { 4 } else { remaining };

        let mut buf = [0u8; 4];
        for j in 0..chunk_size {
            buf[j] = table(bytes[i + j])?;
        }
        // Preencher resto com zero se chunk incompleto
        for b in buf.iter_mut().skip(chunk_size) {
            *b = 0;
        }

        let combined = ((buf[0] as u32) << 18)
            | ((buf[1] as u32) << 12)
            | ((buf[2] as u32) << 6)
            | (buf[3] as u32);

        let bytes_to_emit = match chunk_size {
            4 => 3,
            3 => 2,
            2 => 1,
            _ => return Err(()),
        };

        if bytes_to_emit >= 1 {
            out.push(((combined >> 16) & 0xFF) as u8);
        }
        if bytes_to_emit >= 2 {
            out.push(((combined >> 8) & 0xFF) as u8);
        }
        if bytes_to_emit >= 3 {
            out.push((combined & 0xFF) as u8);
        }

        i += chunk_size;
    }

    Ok(out)
}

/// Codifica base64 com padding padrão
fn base64_encode_pad(data: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);

    let chunks = data.chunks(3);
    for chunk in chunks {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };

        let combined = (b0 << 16) | (b1 << 8) | b2;

        out.push(TABLE[((combined >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((combined >> 12) & 0x3F) as usize] as char);

        if chunk.len() > 1 {
            out.push(TABLE[((combined >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }

        if chunk.len() > 2 {
            out.push(TABLE[(combined & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }

    out
}
