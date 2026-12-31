//! O que da página pode sair da aba: tira campos sensíveis, cartões, texto invisível e segredos
//! da URL.

use serde::{Deserialize, Serialize};

/// Tamanho máximo do texto da página, em bytes.
pub const MAX_TEXTO: usize = 400_000;

/// Bloco de texto bruto lido da página.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bruto {
    pub papel: Papel,
    pub texto: String,
    pub visivel: bool,
}

/// Papel de um bloco de texto bruto.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Papel {
    Titulo(u8),
    Paragrafo,
    Item,
    Celula,
    Codigo,
    Citacao,
    Campo(Campo),
    Botao,
}

/// Campo de formulário lido da página.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Campo {
    pub rotulo: String,
    pub tipo: String,
    pub autocomplete: String,
    pub nome: String,
    pub valor: String,
}

/// Página montada a partir dos blocos brutos.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pagina {
    pub url: String,
    pub titulo: String,
    pub texto: String,
    pub retirados: usize,
    pub ocultos: usize,
    pub cortada: bool,
    /// Bytes de um PDF aberto no navegador, em base64, enquanto o zylos não tirou o texto dele.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf: Option<String>,
}

/// Termos que, colados (sem espaço, hífen ou acento), marcam um campo como sensível.
const TERMOS_SENSIVEIS: &[&str] = &[
    "senha",
    "password",
    "passwd",
    "token",
    "apikey",
    "cartao",
    "cardnum",
    "ccnum",
    "creditcard",
    "securitycode",
    "verificationcode",
    "codigodeseguranca",
    "codigodeverificacao",
    "codigodeautenticacao",
];

/// Termos curtos, que só contam como palavra inteira ("opinião" não é "pin").
const PALAVRAS_SENSIVEIS: &[&str] = &[
    "pin", "otp", "cvv", "cvv2", "cvc", "cvc2", "csc", "2fa", "pwd", "pass",
];

/// Decide se um campo é sensível e deve ter o valor retirado.
pub fn campo_sensivel(c: &Campo) -> bool {
    let tipo = normalizar_texto(&c.tipo);
    if tipo == "password" || tipo == "hidden" {
        return true;
    }
    let autocomplete = normalizar_texto(&c.autocomplete);
    if autocomplete
        .split_whitespace()
        .any(|a| a == "one-time-code" || a.starts_with("cc-"))
    {
        return true;
    }
    [
        autocomplete,
        normalizar_texto(&c.rotulo),
        normalizar_texto(&c.nome),
    ]
    .iter()
    .any(|texto| fala_de_segredo(texto))
}

fn fala_de_segredo(normalizado: &str) -> bool {
    let colado: String = normalizado
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();
    TERMOS_SENSIVEIS.iter().any(|t| colado.contains(t))
        || normalizado
            .split(|c: char| !c.is_alphanumeric())
            .any(|p| PALAVRAS_SENSIVEIS.contains(&p))
}

/// Monta a página a partir dos blocos brutos.
pub fn montar(url: &str, titulo: &str, blocos: &[Bruto]) -> Pagina {
    let (visiveis, ocultos): (Vec<&Bruto>, Vec<&Bruto>) = blocos.iter().partition(|b| b.visivel);
    let retirados = visiveis
        .iter()
        .filter(|b| matches!(&b.papel, Papel::Campo(c) if campo_sensivel(c)))
        .count();
    let linhas: Vec<String> = visiveis.iter().filter_map(|b| linha(b)).collect();
    let (texto, cortada) = cortar_em_fronteira(&linhas.join("\n\n"), MAX_TEXTO);
    Pagina {
        url: limpar_url(url),
        titulo: limpar_texto(titulo),
        texto,
        retirados,
        ocultos: ocultos.len(),
        cortada,
        pdf: None,
    }
}

/// Como o bloco aparece no texto; `None` se não sobra nada.
fn linha(bloco: &Bruto) -> Option<String> {
    if let Papel::Campo(campo) = &bloco.papel {
        if campo_sensivel(campo) {
            return Some("[campo retirado]".to_string());
        }
        let (rotulo, valor) = (limpar_texto(&campo.rotulo), limpar_texto(&campo.valor));
        return Some(format!("{rotulo}: {valor}"));
    }
    let texto = limpar_texto(&bloco.texto);
    if texto.trim().is_empty() {
        return None;
    }
    Some(match &bloco.papel {
        Papel::Titulo(nivel) => format!("{} {texto}", "#".repeat((*nivel).clamp(1, 6).into())),
        Papel::Item => format!("- {texto}"),
        Papel::Citacao => format!("> {texto}"),
        _ => texto,
    })
}

pub(crate) fn limpar_texto(texto: &str) -> String {
    let sem_invisiveis: String = texto.chars().filter(|c| !eh_invisivel(*c)).collect();
    retirar_cartoes(&sem_invisiveis)
}

/// Largura zero, direção do texto e etiquetas Unicode.
fn eh_invisivel(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

/// Troca cada número de cartão por `[número retirado]`.
fn retirar_cartoes(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(inicio) = resto.find(|c: char| c.is_ascii_digit()) {
        saida.push_str(&resto[..inicio]);
        resto = &resto[inicio..];
        if let Some(fim) = fim_do_cartao(resto) {
            saida.push_str("[número retirado]");
            resto = &resto[fim..];
            continue;
        }
        // Não é cartão a partir daqui: passa o grupo de dígitos e tenta no próximo.
        let grupo = resto
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(resto.len());
        saida.push_str(&resto[..grupo]);
        resto = &resto[grupo..];
    }
    saida.push_str(resto);
    saida
}

/// Onde termina o cartão que começa em `texto`: 13 a 19 dígitos com Luhn válido, em grupos
/// separados por um espaço ou hífen, terminando no fim de um grupo.
fn fim_do_cartao(texto: &str) -> Option<usize> {
    let mut digitos = Vec::new();
    let mut fim = None;
    let mut letras = texto.char_indices().peekable();
    while let Some((i, c)) = letras.next() {
        let seguinte_e_digito = letras.peek().is_some_and(|(_, c)| c.is_ascii_digit());
        if !c.is_ascii_digit() {
            if matches!(c, ' ' | '-' | '.' | '\u{00A0}') && seguinte_e_digito {
                continue;
            }
            break;
        }
        digitos.push(c as u8);
        if digitos.len() > 19 {
            break;
        }
        if !seguinte_e_digito && digitos.len() >= 13 && luhn_valido(&digitos) {
            fim = Some(i + 1);
        }
    }
    fim
}

fn luhn_valido(digitos: &[u8]) -> bool {
    let mut soma = 0u32;
    let mut dobrar = false;
    for &d in digitos.iter().rev() {
        let mut valor = (d - b'0') as u32;
        if dobrar {
            valor *= 2;
            if valor > 9 {
                valor -= 9;
            }
        }
        soma += valor;
        dobrar = !dobrar;
    }
    soma % 10 == 0
}

fn limpar_url(url: &str) -> String {
    let sem_fragmento = match url.find('#') {
        Some(pos) => &url[..pos],
        None => url,
    };
    let (antes_query, query) = match sem_fragmento.find('?') {
        Some(pos) => (&sem_fragmento[..pos], Some(&sem_fragmento[pos + 1..])),
        None => (sem_fragmento, None),
    };
    let (esquema, resto) = match antes_query.find("://") {
        Some(pos) => (&antes_query[..pos], &antes_query[pos + 3..]),
        None => ("", antes_query),
    };
    let (autoridade, caminho) = match resto.find('/') {
        Some(pos) => (&resto[..pos], &resto[pos..]),
        None => (resto, ""),
    };
    let host = match autoridade.rfind('@') {
        Some(pos) => &autoridade[pos + 1..],
        None => autoridade,
    };
    let mut resultado = String::new();
    if !esquema.is_empty() {
        resultado.push_str(esquema);
        resultado.push_str("://");
    }
    resultado.push_str(host);
    resultado.push_str(caminho);
    if let Some(query) = query {
        let pares: Vec<&str> = query
            .split('&')
            .filter(|par| !par.is_empty())
            .filter(|par| {
                let nome = par.split('=').next().unwrap_or("");
                !nome_sensivel(nome)
            })
            .collect();
        if !pares.is_empty() {
            resultado.push('?');
            resultado.push_str(&pares.join("&"));
        }
    }
    limpar_texto(&resultado)
}

fn nome_sensivel(nome: &str) -> bool {
    let nome = normalizar_texto(nome);
    fala_de_segredo(&nome)
        || nome.split(|c: char| !c.is_alphanumeric()).any(|p| {
            matches!(
                p,
                "code"
                    | "key"
                    | "session"
                    | "sid"
                    | "auth"
                    | "secret"
                    | "state"
                    | "sig"
                    | "signature"
                    | "jwt"
                    | "ticket"
            )
        })
}

pub(crate) fn normalizar_texto(texto: &str) -> String {
    let mut resultado = String::with_capacity(texto.len());
    for c in texto.chars() {
        let minusculo = c.to_lowercase().next().unwrap_or(c);
        let sem_acento = match minusculo {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => minusculo,
        };
        resultado.push(sem_acento);
    }
    resultado
}

/// Corta no limite sem partir caractere e diz se cortou.
pub fn cortar_em_fronteira(texto: &str, limite: usize) -> (String, bool) {
    if texto.len() <= limite {
        return (texto.to_string(), false);
    }
    let mut corte = limite;
    while corte > 0 && !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    (texto[..corte].to_string(), true)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn campo(rotulo: &str, tipo: &str, autocomplete: &str, nome: &str, valor: &str) -> Campo {
        Campo {
            rotulo: rotulo.to_string(),
            tipo: tipo.to_string(),
            autocomplete: autocomplete.to_string(),
            nome: nome.to_string(),
            valor: valor.to_string(),
        }
    }

    fn bruto(papel: Papel, texto: &str, visivel: bool) -> Bruto {
        Bruto {
            papel,
            texto: texto.to_string(),
            visivel,
        }
    }

    #[test]
    fn senha_nao_aparece_em_nenhum_campo() {
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[bruto(
                Papel::Campo(campo("Senha", "password", "", "senha", "segredo123")),
                "",
                true,
            )],
        );
        let json = serde_json::to_string(&pagina).unwrap();
        assert!(!json.contains("segredo123"));
        assert!(!json.contains("Senha"));
        assert_eq!(pagina.retirados, 1);
        assert_eq!(pagina.texto, "[campo retirado]");
    }

    #[test]
    fn codigo_de_uso_unico_nao_aparece() {
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[bruto(
                Papel::Campo(campo("Código", "text", "one-time-code", "codigo", "482910")),
                "",
                true,
            )],
        );
        let json = serde_json::to_string(&pagina).unwrap();
        assert!(!json.contains("482910"));
        assert_eq!(pagina.retirados, 1);
    }

    #[test]
    fn cartao_de_teste_nao_aparece_em_texto_corrido() {
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[bruto(
                Papel::Paragrafo,
                "Pague com 4111 1111 1111 1111 hoje.",
                true,
            )],
        );
        let json = serde_json::to_string(&pagina).unwrap();
        assert!(!json.contains("4111"));
        assert_eq!(pagina.texto, "Pague com [número retirado] hoje.");
    }

    #[test]
    fn cartao_colado_em_outros_numeros_nao_escapa() {
        for texto in [
            "dia 12 4111-1111-1111-1111 7",
            "4111.1111.1111.1111 5",
            "4111\u{A0}1111\u{A0}1111\u{A0}1111 3",
        ] {
            let pagina = montar("https://a.com/?n=4111111111111111", texto, &[]);
            let json = serde_json::to_string(&pagina).unwrap();
            assert!(!json.contains("1111"), "{json}");
        }
    }

    #[test]
    fn cartao_quebrado_por_largura_zero_nao_aparece() {
        let texto = "4111\u{200B} 1111\u{200B} 1111\u{200B} 1111";
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[bruto(Papel::Paragrafo, texto, true)],
        );
        let json = serde_json::to_string(&pagina).unwrap();
        assert!(!json.contains("4111"));
        assert!(pagina.texto.contains("[número retirado]"));
    }

    #[test]
    fn cnj_e_cnpj_continuam_no_texto() {
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[bruto(
                Papel::Paragrafo,
                "Processo 5000123-45.2024.8.08.0024 e CNPJ 12.345.678/0001-90.",
                true,
            )],
        );
        assert!(pagina.texto.contains("5000123-45.2024.8.08.0024"));
        assert!(pagina.texto.contains("12.345.678/0001-90"));
    }

    #[test]
    fn bloco_invisivel_conta_e_nao_sai() {
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[
                bruto(Papel::Paragrafo, "visível", true),
                bruto(Papel::Paragrafo, "escondido", false),
            ],
        );
        assert_eq!(pagina.ocultos, 1);
        assert!(pagina.texto.contains("visível"));
        assert!(!pagina.texto.contains("escondido"));
    }

    #[test]
    fn opiniao_nao_e_sensivel() {
        let c = campo("Opinião", "text", "", "opiniao", "ótima");
        assert!(!campo_sensivel(&c));
    }

    #[test]
    fn corte_em_fronteira_de_caractere() {
        let texto = "a".repeat(MAX_TEXTO - 1) + "é";
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[bruto(Papel::Paragrafo, &texto, true)],
        );
        assert!(pagina.cortada);
        assert!(pagina.texto.len() <= MAX_TEXTO);
        assert!(pagina.texto.is_char_boundary(pagina.texto.len()));
    }

    #[test]
    fn url_com_usuario_senha_e_token_limpa() {
        let pagina = montar(
            "https://usuario:segredo@exemplo.com/caminho?token=abc123&access_token=x9&pagina=2#secao",
            "Título",
            &[],
        );
        assert_eq!(pagina.url, "https://exemplo.com/caminho?pagina=2");
    }

    #[test]
    fn titulo_item_e_citacao_tem_marcas() {
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[
                bruto(Papel::Titulo(2), "Seção", true),
                bruto(Papel::Item, "item um", true),
                bruto(Papel::Citacao, "frase", true),
            ],
        );
        assert!(pagina.texto.contains("## Seção"));
        assert!(pagina.texto.contains("- item um"));
        assert!(pagina.texto.contains("> frase"));
    }

    #[test]
    fn campo_comum_vira_rotulo_e_valor() {
        let pagina = montar(
            "https://exemplo.com/",
            "Título",
            &[bruto(
                Papel::Campo(campo("Nome", "text", "", "nome", "Maria")),
                "",
                true,
            )],
        );
        assert_eq!(pagina.texto, "Nome: Maria");
        assert_eq!(pagina.retirados, 0);
    }

    #[test]
    fn pin_como_palavra_inteira_e_sensivel() {
        assert!(campo_sensivel(&campo("PIN", "text", "", "pin", "1234")));
        assert!(!campo_sensivel(&campo(
            "Pintura", "text", "", "pintura", "azul"
        )));
        for nome in [
            "card_number",
            "cardNumber",
            "security-code",
            "codigo_de_seguranca",
        ] {
            assert!(campo_sensivel(&campo("", "text", "", nome, "1")), "{nome}");
        }
    }

    #[test]
    fn tipos_serializam_em_json() {
        let bruto = bruto(Papel::Paragrafo, "oi", true);
        let json = serde_json::to_string(&bruto).unwrap();
        let de_volta: Bruto = serde_json::from_str(&json).unwrap();
        assert_eq!(bruto, de_volta);
    }
}
