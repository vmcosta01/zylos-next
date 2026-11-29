//! Trava "só desta máquina" do servidor de saúde do daemon.
//!
//! ATALHO: cópia da lógica de `apps/zylos-gateway/src/local_guard.rs`. Divergências:
//! a mensagem de recusa, a ausência de `cors_origem_local` (o daemon não tem CORS),
//! esta documentação e os testes de integração, que ficam em `main.rs`. As funções
//! `nome_local`, `sem_porta`, `autoridade_local`, `origem_local` e `so_desta_maquina`
//! são idênticas. Gatilho de upgrade: ao surgir um terceiro consumidor, extrair para
//! um crate comum em vez de copiar de novo; mudou uma, mudar a outra.
//!
//! O daemon escuta em 127.0.0.1, o que o protege da rede, mas não do
//! navegador: qualquer página aberta pode mandar pedidos para
//! `http://127.0.0.1:9090`, inclusive `POST /soar/events`. Esta trava responde
//! 403 em dois casos:
//!
//! 1. **Pedido de navegador vindo de outro site.** O cabeçalho `Origin` está
//!    presente e não é localhost / 127.0.0.1 / `[::1]`. Navegadores sempre mandam
//!    `Origin` em POST e em pedidos entre sites; clientes que não são navegador
//!    (curl, healthcheck de systemd ou Docker) não mandam e passam.
//!    `Origin: null` (página aberta de arquivo, iframe isolado) também é recusado.
//! 2. **DNS rebinding.** O `Host` (ou a autoridade da URI) não é um nome desta
//!    máquina. Um site que aponta o próprio domínio para 127.0.0.1 continua
//!    mandando o domínio dele no `Host`.
//!
//! A trava vale para todas as rotas, GET inclusive: com DNS rebinding o `Host` é do
//! atacante, então `/agents` deixa de ser legível por um site.
//!
//! O que continua passando de propósito: GET sem `Origin` com `Host` local (ex.:
//! `<img src>` de outro site). O pedido chega ao handler, mas o daemon não manda
//! CORS, então o navegador não deixa o site ler a resposta. Hoje nenhuma rota GET
//! altera estado; uma rota GET futura que altere estado NÃO estaria protegida por
//! esta trava e precisa de outra defesa.
//!
//! Limites conhecidos:
//! - A trava confia no cabeçalho `Host`. Qualquer cliente que não seja navegador
//!   (um processo local, ou alguém na rede quando o daemon escuta além do
//!   loopback) forja `Host: localhost`. Ela protege contra o navegador, não contra
//!   um cliente de rede.
//! - Só o PRIMEIRO `Host` e o PRIMEIRO `Origin` são lidos; com cabeçalho duplicado
//!   (local primeiro, de fora depois) a trava passa. E, havendo `Host`, a autoridade
//!   de uma URI absoluta (`GET http://evil.example/...`) não é conferida. Navegador
//!   não produz nada disso; o gateway tem as mesmas duas lacunas (medido na auditoria
//!   de 2026-11-25). Mudar numa cópia exige mudar a outra.
//! - Com `--health-addr 0.0.0.0:...` (container), quem chama o daemon por IP ou
//!   por outro nome (`http://zylos-daemon:9090`, probe de Kubernetes, proxy que
//!   preserva o Host) recebe 403 e não há lista de Hosts permitidos. Chamar por
//!   `localhost` dentro do container continua funcionando. `127.1`, `0.0.0.0`,
//!   `[::ffff:127.0.0.1]` e `*.localhost` também são recusados (falham fechado).

use axum::{
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};

/// `true` se o nome (já sem porta) é desta máquina.
fn nome_local(nome: &str) -> bool {
    let n = nome.trim().trim_end_matches('.').to_ascii_lowercase();
    n == "localhost" || n == "127.0.0.1" || n == "::1"
}

/// Tira a porta de `nome[:porta]` ou `[ipv6][:porta]`. `None` se a forma é inválida.
fn sem_porta(autoridade: &str) -> Option<&str> {
    let a = autoridade.trim();
    if a.is_empty() || a.contains('@') {
        // userinfo (`user@host`) nunca vem num Host ou Origin legítimo
        return None;
    }
    if let Some(resto) = a.strip_prefix('[') {
        let (ip, depois) = resto.split_once(']')?;
        return match depois.strip_prefix(':') {
            Some(porta) if !porta.is_empty() && porta.chars().all(|c| c.is_ascii_digit()) => {
                Some(ip)
            }
            None if depois.is_empty() => Some(ip),
            _ => None,
        };
    }
    match a.rsplit_once(':') {
        Some((nome, porta)) if !porta.is_empty() && porta.chars().all(|c| c.is_ascii_digit()) => {
            Some(nome)
        }
        Some(_) => None,
        None => Some(a),
    }
}

/// `Host` ou autoridade desta máquina (`127.0.0.1:9090`, `localhost`, `[::1]:9090`).
pub fn autoridade_local(autoridade: &str) -> bool {
    sem_porta(autoridade).map(nome_local).unwrap_or(false)
}

/// `Origin` desta máquina: só `http://` ou `https://` com host local.
pub fn origem_local(origem: &str) -> bool {
    let o = origem.trim();
    match o
        .strip_prefix("http://")
        .or_else(|| o.strip_prefix("https://"))
    {
        Some(resto) => autoridade_local(resto.split('/').next().unwrap_or("")),
        None => false,
    }
}

fn recusa(detalhe: &str, instance: &str) -> Response {
    let body = serde_json::json!({
        "type": "https://zylos.dev/errors/fora-desta-maquina",
        "title": "Pedido recusado: o daemon só atende esta máquina",
        "status": 403,
        "detail": detalhe,
        "instance": instance,
    });
    (
        StatusCode::FORBIDDEN,
        [(header::CONTENT_TYPE, "application/problem+json")],
        Json(body),
    )
        .into_response()
}

/// Middleware: recusa `Origin` de fora e `Host` que não é desta máquina.
pub async fn so_desta_maquina(req: Request, next: Next) -> Response {
    let instance = req.uri().path().to_string();

    if let Some(origem) = req.headers().get(header::ORIGIN) {
        if !origem.to_str().map(origem_local).unwrap_or(false) {
            return recusa("o cabeçalho Origin não é desta máquina", &instance);
        }
    }

    let host_ok = match req.headers().get(header::HOST) {
        Some(h) => h.to_str().map(autoridade_local).unwrap_or(false),
        None => req
            .uri()
            .authority()
            .map(|a| autoridade_local(a.as_str()))
            .unwrap_or(true), // sem Host nem autoridade: não é navegador
    };
    if !host_ok {
        return recusa("o cabeçalho Host não é desta máquina", &instance);
    }

    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autoridades_locais_passam() {
        for a in [
            "127.0.0.1:9090",
            "127.0.0.1",
            "localhost",
            "LOCALHOST:9091",
            "localhost.:80",
            "[::1]:9090",
            "[::1]",
        ] {
            assert!(autoridade_local(a), "devia ser local: {a}");
        }
    }

    #[test]
    fn autoridades_de_fora_ou_invalidas_sao_recusadas() {
        for a in [
            "evil.example:9090",
            "localhost.evil.example",
            "127.0.0.1.nip.io:9090",
            "user@localhost:9090",
            "localhost:abc",
            "localhost:",
            "[::1]x",
            "[::1]:",
            "[::2]:9090",
            "::1",
            "",
        ] {
            assert!(!autoridade_local(a), "devia ser recusada: {a:?}");
        }
    }

    #[test]
    fn origens_locais_passam() {
        for o in [
            "http://localhost:3001",
            "https://127.0.0.1",
            "http://[::1]:5173",
            "http://localhost",
        ] {
            assert!(origem_local(o), "devia ser local: {o}");
        }
    }

    #[test]
    fn origem_exige_esquema_e_ignora_o_caminho() {
        // sem esquema: recusada (mutação `None => autoridade_local(o)` aceitaria)
        for o in ["localhost", "localhost:3000", "127.0.0.1:9090"] {
            assert!(!origem_local(o), "sem esquema devia ser recusada: {o}");
        }
        // o caminho depois do host é cortado antes de decidir
        assert!(origem_local("http://localhost/x"));
        assert!(!origem_local("http://evil.example/localhost"));
    }

    #[test]
    fn origens_de_fora_sao_recusadas() {
        for o in [
            "null",
            "https://evil.example",
            "http://localhost.evil.example",
            "http://127.0.0.1.nip.io",
            "file://",
            "chrome-extension://abcdef",
            "http://user@localhost",
            "",
        ] {
            assert!(!origem_local(o), "devia ser recusada: {o:?}");
        }
    }
}
