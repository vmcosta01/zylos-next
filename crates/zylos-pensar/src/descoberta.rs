//! Descoberta de servidores de modelo locais (F28.5): Ollama, LM Studio, vLLM, llama.cpp,
//! Jan e LocalAI nas portas padrão, nesta máquina e, se pedido, na rede local (/24 de cada
//! IPv4 privado desta máquina).
//!
//! Não usa mDNS: nenhum desses servidores se anuncia por mDNS hoje, então a varredura das
//! portas conhecidas acha o mesmo que o mDNS acharia e mais. Cada porta aberta recebe um
//! `GET /v1/models` (o endpoint compatível com OpenAI que todos têm) e vira uma ficha pronta.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::provedores::{ip_interno, Lingua, Provedor};

/// Os servidores conhecidos e a porta padrão de cada um. A 8080 é do llama.cpp e do LocalAI;
/// quem responde `/props` é o llama.cpp.
pub const CONHECIDOS: &[(&str, u16)] = &[
    ("ollama", 11434),
    ("lmstudio", 1234),
    ("vllm", 8000),
    ("llamacpp", 8080),
    ("jan", 1337),
];

/// Limite de máquinas varridas na rede (um /24).
const MAX_HOSTS: usize = 254;
const CONEXOES_SIMULTANEAS: usize = 128;

/// Um servidor achado.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Achado {
    /// `ollama`, `lmstudio`, `vllm`, `llamacpp`, `localai` ou `jan`.
    pub tipo: String,
    /// Endereço base, com `/v1`.
    pub endereco: String,
    /// Está nesta máquina (`localhost`)?
    pub local: bool,
    pub modelos: Vec<String>,
    /// A ficha pronta para o `provedores.toml` (sem chave; `rede_interna` quando é outra
    /// máquina).
    pub ficha: Provedor,
}

/// Opções da varredura.
#[derive(Debug, Clone)]
pub struct Opcoes {
    /// Varrer também a rede local (só com permissão do usuário).
    pub rede: bool,
    /// Tempo para abrir a conexão TCP com cada porta.
    pub tempo_conexao: Duration,
    /// Tempo para o `GET /v1/models`.
    pub tempo_http: Duration,
    /// Portas a tentar (padrão: [`CONHECIDOS`]).
    pub portas: Vec<(String, u16)>,
    /// Máquinas da rede a varrer; vazio = o /24 de cada IPv4 privado desta máquina.
    pub hosts_rede: Vec<IpAddr>,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            rede: false,
            tempo_conexao: Duration::from_millis(300),
            tempo_http: Duration::from_secs(2),
            portas: CONHECIDOS
                .iter()
                .map(|(n, p)| (n.to_string(), *p))
                .collect(),
            hosts_rede: vec![],
        }
    }
}

/// O IPv4 desta máquina na rede (o da rota padrão), sem mandar pacote nenhum: um socket UDP
/// "conectado" só escolhe a interface.
pub fn ipv4_desta_maquina() -> Option<Ipv4Addr> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?; // TEST-NET-1: nunca roteado de verdade
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(v) if !v.is_loopback() && !v.is_unspecified() => Some(v),
        _ => None,
    }
}

/// As máquinas do /24 de `ip` (sem ele mesmo, sem .0 e .255). Só para IP da rede interna.
pub fn vizinhos(ip: Ipv4Addr) -> Vec<IpAddr> {
    if !ip_interno(IpAddr::V4(ip)) || ip.is_loopback() {
        return vec![];
    }
    let o = ip.octets();
    (1u8..=254)
        .filter(|u| *u != o[3])
        .map(|u| IpAddr::V4(Ipv4Addr::new(o[0], o[1], o[2], u)))
        .take(MAX_HOSTS)
        .collect()
}

async fn porta_aberta(a: SocketAddr, tempo: Duration) -> bool {
    matches!(
        tokio::time::timeout(tempo, tokio::net::TcpStream::connect(a)).await,
        Ok(Ok(_))
    )
}

fn texto_do_host(ip: IpAddr, local: bool) -> String {
    if local {
        return "localhost".into();
    }
    match ip {
        IpAddr::V4(v) => v.to_string(),
        IpAddr::V6(v) => format!("[{v}]"),
    }
}

fn nome_da_ficha(tipo: &str, ip: IpAddr, local: bool) -> String {
    if local {
        return tipo.to_string();
    }
    let h: String = ip
        .to_string()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("{tipo}-{h}")
        .trim_matches('-')
        .chars()
        .take(64)
        .collect()
}

async fn examinar(
    cliente: &reqwest::Client,
    ip: IpAddr,
    local: bool,
    tipo_porta: &str,
    porta: u16,
    tempo: Duration,
) -> Option<Achado> {
    let host = texto_do_host(ip, local);
    let base = format!("http://{host}:{porta}");
    let r = cliente
        .get(format!("{base}/v1/models"))
        .timeout(tempo)
        .send()
        .await
        .ok()?;
    if !r.status().is_success() {
        return None;
    }
    let v: Value = r.json().await.ok()?;
    let mut modelos: Vec<String> = v["data"]
        .as_array()?
        .iter()
        .filter_map(|m| m["id"].as_str().map(str::to_string))
        .collect();
    modelos.sort();
    modelos.dedup();
    let tipo = if tipo_porta == "llamacpp" {
        let props = cliente
            .get(format!("{base}/props"))
            .timeout(tempo)
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false);
        if props {
            "llamacpp"
        } else {
            "localai"
        }
    } else {
        tipo_porta
    };
    let endereco = format!("{base}/v1");
    let mut ficha = Provedor::novo(
        &nome_da_ficha(tipo, ip, local),
        Lingua::OpenaiChat,
        &endereco,
        None,
    );
    ficha.rede_interna = !local;
    ficha.modelo_padrao = modelos.first().cloned();
    Some(Achado {
        tipo: tipo.to_string(),
        endereco,
        local,
        modelos,
        ficha,
    })
}

/// Procura os servidores. Sem `rede`, só nesta máquina.
pub async fn descobrir(op: &Opcoes) -> Vec<Achado> {
    // Para a rede local o cliente vai sem proxy (um proxy não alcança a casa).
    let cliente = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());
    let mut alvos: Vec<(IpAddr, bool)> = vec![(IpAddr::V4(Ipv4Addr::LOCALHOST), true)];
    if op.rede {
        let hosts = if op.hosts_rede.is_empty() {
            ipv4_desta_maquina().map(vizinhos).unwrap_or_default()
        } else {
            op.hosts_rede
                .iter()
                .copied()
                .filter(|ip| ip_interno(*ip))
                .collect()
        };
        alvos.extend(hosts.into_iter().map(|h| (h, false)));
    }
    // 1) portas abertas, com conexões limitadas.
    let sem = std::sync::Arc::new(tokio::sync::Semaphore::new(CONEXOES_SIMULTANEAS));
    let mut tarefas = tokio::task::JoinSet::new();
    for (ip, local) in &alvos {
        for (tipo, porta) in &op.portas {
            let (ip, local, tipo, porta, tempo) =
                (*ip, *local, tipo.clone(), *porta, op.tempo_conexao);
            let sem = sem.clone();
            tarefas.spawn(async move {
                let _vez = sem.acquire().await.ok()?;
                porta_aberta(SocketAddr::new(ip, porta), tempo)
                    .await
                    .then_some((ip, local, tipo, porta))
            });
        }
    }
    let mut abertas = Vec::new();
    while let Some(r) = tarefas.join_next().await {
        if let Ok(Some(a)) = r {
            abertas.push(a);
        }
    }
    // 2) quem responde como servidor de modelo.
    let mut achados = Vec::new();
    for (ip, local, tipo, porta) in abertas {
        if let Some(a) = examinar(&cliente, ip, local, &tipo, porta, op.tempo_http).await {
            achados.push(a);
        }
    }
    achados.sort_by(|a, b| (!a.local, &a.endereco).cmp(&(!b.local, &b.endereco)));
    achados
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn vizinhos_do_24() {
        let v = vizinhos("192.168.0.10".parse().unwrap());
        assert_eq!(v.len(), 253);
        assert!(!v.contains(&"192.168.0.10".parse().unwrap()));
        assert!(
            vizinhos("8.8.8.8".parse().unwrap()).is_empty(),
            "IP público não varre"
        );
        assert_eq!(
            nome_da_ficha("ollama", "192.168.0.10".parse().unwrap(), false),
            "ollama-192-168-0-10"
        );
        assert_eq!(
            nome_da_ficha("ollama", "127.0.0.1".parse().unwrap(), true),
            "ollama"
        );
    }
}
