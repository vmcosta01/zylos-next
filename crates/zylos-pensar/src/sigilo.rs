//! Sigilo (CÓRTEX C12): com `[modelos] sigilo = true` no `bot.toml`, a execução só fala com
//! provedores nesta máquina ou na rede de casa: nenhuma reserva, juiz, resumo ou modelo escolhido
//! no chat na nuvem. O principal fora de casa falha de forma clara antes do primeiro pedido; um
//! alvo de `[modelos]` fora de casa é recusado ao ser preparado (e quem chama o deixa de fora).

use crate::provedores::Provedor;
use crate::ErroPensar;

/// IPv4 que vive em casa ou no próprio computador.
fn ipv4_local(ip: std::net::Ipv4Addr) -> bool {
    if ip.is_loopback() {
        return true;
    }
    let o = ip.octets();
    o[0] == 10
        || (o[0] == 172 && (16..=31).contains(&o[1]))
        || (o[0] == 192 && o[1] == 168)
        || (o[0] == 169 && o[1] == 254)
}
/// IPv6 do loopback ou faixa única-local (fc00::/7).
fn ipv6_local(ip: std::net::Ipv6Addr) -> bool {
    if ip.is_loopback() {
        return true;
    }
    let s = ip.segments();
    (s[0] & 0xfe00) == 0xfc00
}
/// Verdadeiro só quando o endereço aponta para a máquina local ou a rede de casa.
pub fn endereco_local(endereco: &str) -> bool {
    let texto = endereco.trim();
    if texto.is_empty() {
        return false;
    }
    // `127.0.0.1:11434` e `localhost:11434` (sem esquema) também valem.
    let url = match url::Url::parse(texto) {
        Ok(url) if url.host().is_some() => url,
        _ => match url::Url::parse(&format!("http://{texto}")) {
            Ok(url) => url,
            Err(_) => return false,
        },
    };
    match url.host() {
        Some(url::Host::Domain(dominio)) => {
            let dominio = dominio.to_ascii_lowercase();
            dominio == "localhost" || dominio.ends_with(".local")
        }
        Some(url::Host::Ipv4(v4)) => ipv4_local(v4),
        Some(url::Host::Ipv6(v6)) => ipv6_local(v6),
        None => false,
    }
}
/// Local é o endereço, não o nome: um "ollama" sem endereço ou apontando para a nuvem não vale
/// (com sigilo, falha fechado). O nome fica no parâmetro para a mensagem e para o futuro.
pub fn eh_local(_nome_provedor: &str, endereco: &str) -> bool {
    endereco_local(endereco)
}

/// Recusa o provedor quando o bot tem sigilo e o provedor não é local.
pub fn conferir(bot: &crate::bots::Bot, provedor: &Provedor) -> Result<(), ErroPensar> {
    if !bot.agente.modelos.sigilo || eh_local(&provedor.nome, &provedor.endereco) {
        return Ok(());
    }
    Err(ErroPensar::BotMalFeito {
        bot: bot.nome.clone(),
        motivo: format!(
            "sigilo ligado: {} ({}) não é um provedor desta máquina nem da rede de casa; \
             com sigilo só valem provedores locais (ollama, llamacpp, lmstudio...)",
            provedor.nome, provedor.endereco
        ),
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn enderecos_de_casa() {
        assert!(endereco_local("http://127.0.0.1:11434/v1"));
        assert!(endereco_local("http://192.168.0.10:11434"));
        assert!(endereco_local("http://[::1]:8080"));
        assert!(endereco_local("http://10.1.2.3"));
    }
    #[test]
    fn enderecos_de_fora() {
        assert!(!endereco_local("https://api.openai.com"));
        assert!(!endereco_local(""));
        assert!(!endereco_local("não é url nenhuma"));
    }
    #[test]
    fn nomes_de_provedor() {
        assert!(!eh_local("ollama", ""));
        assert!(eh_local("ollama", "localhost:11434"));
        assert!(endereco_local("127.0.0.1:11434"));
        assert!(!eh_local("ollama", "https://ollama.com/api"));
        assert!(!eh_local("openai", "https://api.openai.com/v1"));
        assert!(eh_local("meu", "http://localhost:9000"));
    }

    fn bot(sigilo: bool) -> crate::bots::Bot {
        let d = tempfile::tempdir().unwrap();
        let b = d.path().join("s");
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("ALMA.md"), "oi").unwrap();
        std::fs::write(
            b.join("bot.toml"),
            format!("provedor = \"ollama\"\n[modelos]\nsigilo = {sigilo}\n"),
        )
        .unwrap();
        crate::bots::carregar(d.path(), "s").unwrap()
    }

    #[test]
    fn sigilo_recusa_a_nuvem_e_aceita_o_local() {
        use crate::provedores::Lingua;
        let nuvem = Provedor::novo(
            "openai",
            Lingua::OpenaiChat,
            "https://api.openai.com/v1",
            None,
        );
        let casa = Provedor::novo(
            "ollama",
            Lingua::OpenaiChat,
            "http://localhost:11434/v1",
            None,
        );
        let erro = conferir(&bot(true), &nuvem).unwrap_err().to_string();
        assert!(erro.contains("sigilo ligado"), "{erro}");
        assert!(conferir(&bot(true), &casa).is_ok());
        assert!(conferir(&bot(false), &nuvem).is_ok());
    }
}
