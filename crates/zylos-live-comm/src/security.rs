//! Security Middleware — Task 6.3.2 (OWASP ASVS Level 2)
//!
//! Implements the Permissions-Policy of the meeting room and input sanitization
//! per OWASP ASVS 4.0 Level 2 requirements for zylos-live-comm.

/// Rota da sala de reunião (F49.1): a única onde o navegador pode pedir a câmera.
pub const ROTA_SALA: &str = "/sala";

/// Permissions-Policy padrão: câmera, microfone, localização e pagamento negados.
pub const PERMISSOES_PADRAO: &str = "camera=(), microphone=(), geolocation=(), payment=()";

/// Permissions-Policy da página do cockpit (F97.4): o microfone só da própria origem, para o
/// ditado; a câmera continua negada. As respostas da API ficam com [`PERMISSOES_PADRAO`].
pub const PERMISSOES_PAGINA: &str = "camera=(), microphone=(self), geolocation=(), payment=()";

/// Permissions-Policy da sala: câmera, microfone e captura de tela só da própria origem.
pub const PERMISSOES_SALA: &str =
    "camera=(self), microphone=(self), display-capture=(self), geolocation=(), payment=()";

/// Permissions-Policy para o caminho pedido: libera mídia só em `/sala` e abaixo de `/sala/`.
pub fn permissoes_para(caminho: &str) -> &'static str {
    let na_sala = caminho
        .strip_prefix(ROTA_SALA)
        .is_some_and(|resto| resto.is_empty() || resto.starts_with('/'));
    if na_sala {
        PERMISSOES_SALA
    } else {
        PERMISSOES_PADRAO
    }
}

/// Input sanitization: strip null bytes and control characters
pub fn sanitize_input(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\r' || *c == '\t')
        .filter(|c| *c != '\0')
        .collect()
}

/// Validate that a string does not contain SQL injection patterns (basic heuristic)
pub fn detect_sql_injection(input: &str) -> bool {
    let lower = input.to_lowercase();
    let patterns = [
        "' or ",
        "\" or ",
        "'; drop",
        "\"; drop",
        "union select",
        "1=1",
        "' --",
        "\" --",
        "exec(",
        "execute(",
    ];
    patterns.iter().any(|p| lower.contains(p))
}

pub fn detect_xss(input: &str) -> bool {
    let lower = input.to_lowercase();
    let patterns = [
        "<script",
        "javascript:",
        "onerror=",
        "onload=",
        "onclick=",
        "onmouseover=",
        "eval(",
        "expression(",
        "vbscript:",
    ];
    patterns.iter().any(|p| lower.contains(p))
}

pub fn detect_path_traversal(input: &str) -> bool {
    input.contains("..") || input.contains("%2e%2e") || input.contains("%252e%252e")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permissoes_so_na_sala() {
        assert_eq!(permissoes_para("/sala"), PERMISSOES_SALA);
        assert_eq!(permissoes_para("/sala/abc"), PERMISSOES_SALA);
        assert_eq!(permissoes_para("/salada"), PERMISSOES_PADRAO);
        assert_eq!(permissoes_para("/api/sala"), PERMISSOES_PADRAO);
        assert_eq!(permissoes_para("/"), PERMISSOES_PADRAO);
    }

    #[test]
    fn test_sanitize_input_strips_null_bytes() {
        assert_eq!(sanitize_input("hello\0world"), "helloworld");
    }

    #[test]
    fn test_sanitize_input_preserves_newlines() {
        assert_eq!(
            sanitize_input("line1\nline2\r\nline3"),
            "line1\nline2\r\nline3"
        );
    }

    #[test]
    fn test_sanitize_input_strips_control_chars() {
        assert_eq!(sanitize_input("hello\x01\x02world"), "helloworld");
    }

    #[test]
    fn test_detect_sql_injection_positive() {
        assert!(detect_sql_injection("' OR 1=1 --"));
        assert!(detect_sql_injection("'; DROP TABLE users;"));
        assert!(detect_sql_injection("UNION SELECT * FROM passwords"));
    }

    #[test]
    fn test_detect_sql_injection_negative() {
        assert!(!detect_sql_injection("normal search query"));
        assert!(!detect_sql_injection("agent-name-v2"));
    }

    #[test]
    fn test_detect_xss_positive() {
        assert!(detect_xss("<script>alert('xss')</script>"));
        assert!(detect_xss("javascript:void(0)"));
        assert!(detect_xss("<img onerror=alert(1)>"));
    }

    #[test]
    fn test_detect_xss_negative() {
        assert!(!detect_xss("normal text content"));
        assert!(!detect_xss("agent description with <bold> tags"));
    }

    #[test]
    fn test_detect_path_traversal() {
        assert!(detect_path_traversal("../../etc/passwd"));
        assert!(detect_path_traversal("%2e%2e/config"));
        assert!(!detect_path_traversal("normal/path/file.txt"));
    }
}
