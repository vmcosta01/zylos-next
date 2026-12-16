//! Credenciais por participante e cota de alocações por credencial (F49.10).
//!
//! Cada pessoa aprovada recebe o próprio usuário TURN (`<expira>:<sala>/<id>`), com senha
//! = HMAC-SHA1 do usuário com o segredo do servidor. Assim dá para limitar quantas portas de
//! retransmissão cada pessoa ocupa: quem passa de [`LIMITE_POR_PESSOA`] tem o pedido de
//! alocação descartado, e a vaga volta quando a alocação fecha.

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use hmac::{Hmac, Mac as _};
use sha1::Sha1;
use tokio::sync::mpsc;
use turn::allocation::AllocationInfo;
use turn::auth::{generate_auth_key_algorithm, AuthHandler};
use util::Conn;

/// Alocações simultâneas por pessoa. Numa malha de 8 pessoas cada uma fala com 7, e o
/// navegador pode abrir uma alocação por servidor (UDP, TCP e TLS) em cada conexão: 21.
pub const LIMITE_POR_PESSOA: usize = 32;
/// Pedido de alocação esperando resposta é esquecido depois disso.
const VIDA_PEDIDO: Duration = Duration::from_secs(60);
/// Teto de pedidos pendentes guardados (acima disso a cota deixa passar sem contar).
const MAX_PEDIDOS: usize = 10_000;

const COOKIE: [u8; 4] = [0x21, 0x12, 0xA4, 0x42];
const ALLOCATE_PEDIDO: u16 = 0x0003;
const ALLOCATE_SUCESSO: u16 = 0x0103;
const ATRIBUTO_USERNAME: u16 = 0x0006;

/// Usuário `<expira_unix>:<quem>` e senha base64(HMAC-SHA1(segredo, usuário)).
pub fn credenciais(segredo: &str, quem: &str, expira_unix: u64) -> (String, String) {
    let usuario = format!("{expira_unix}:{quem}");
    let senha = senha_de(segredo, &usuario);
    (usuario, senha)
}

fn senha_de(segredo: &str, usuario: &str) -> String {
    // HMAC aceita chave de qualquer tamanho: o `Err` não acontece.
    let Ok(mut mac) = Hmac::<Sha1>::new_from_slice(segredo.as_bytes()) else {
        return String::new();
    };
    mac.update(usuario.as_bytes());
    BASE64.encode(mac.finalize().into_bytes())
}

/// Confere as credenciais de [`credenciais`] para o servidor TURN.
pub struct Autorizacao {
    segredo: String,
}

impl Autorizacao {
    /// Autorização com o segredo do servidor.
    pub fn new(segredo: String) -> Self {
        Autorizacao { segredo }
    }

    fn senha_valida(&self, usuario: &str) -> Result<String, turn::Error> {
        let (expira, _) = usuario
            .split_once(':')
            .ok_or_else(|| turn::Error::Other("usuário TURN fora do formato".into()))?;
        let expira: u64 = expira
            .parse()
            .map_err(|_| turn::Error::Other("usuário TURN fora do formato".into()))?;
        let agora = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        if expira < agora {
            return Err(turn::Error::Other("credencial vencida".into()));
        }
        Ok(senha_de(&self.segredo, usuario))
    }
}

impl AuthHandler for Autorizacao {
    fn auth_handle(
        &self,
        usuario: &str,
        realm: &str,
        origem: SocketAddr,
    ) -> Result<Vec<u8>, turn::Error> {
        self.auth_handle_algorithm(usuario, realm, origem, 1)
    }

    fn password_algorithms(&self) -> Vec<u16> {
        vec![2, 1]
    }

    fn auth_handle_algorithm(
        &self,
        usuario: &str,
        realm: &str,
        _origem: SocketAddr,
        algoritmo: u16,
    ) -> Result<Vec<u8>, turn::Error> {
        generate_auth_key_algorithm(usuario, realm, &self.senha_valida(usuario)?, algoritmo)
    }
}

/// Id da transação (bytes 8 a 19): liga a resposta ao pedido certo.
fn transacao(buf: &[u8]) -> Option<[u8; 12]> {
    buf.get(8..20)?.try_into().ok()
}

fn tipo_stun(buf: &[u8]) -> Option<u16> {
    if buf.len() < 20 || buf[4..8] != COOKIE {
        return None;
    }
    let fim = 20 + usize::from(u16::from_be_bytes([buf[2], buf[3]]));
    (fim <= buf.len()).then(|| u16::from_be_bytes([buf[0], buf[1]]))
}

/// USERNAME de um pedido de alocação (`None` para qualquer outra mensagem).
fn usuario_do_allocate(buf: &[u8]) -> Option<String> {
    if tipo_stun(buf)? != ALLOCATE_PEDIDO {
        return None;
    }
    let fim = 20 + usize::from(u16::from_be_bytes([buf[2], buf[3]]));
    let mut pos = 20;
    while pos + 4 <= fim {
        let tipo = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
        let tamanho = usize::from(u16::from_be_bytes([buf[pos + 2], buf[pos + 3]]));
        pos += 4;
        if pos + tamanho > fim {
            return None;
        }
        if tipo == ATRIBUTO_USERNAME {
            return String::from_utf8(buf[pos..pos + tamanho].to_vec()).ok();
        }
        pos += tamanho.next_multiple_of(4);
    }
    None
}

/// Alocação vista de fora: (origem do cliente, porta local do servidor).
type Ponta = (SocketAddr, SocketAddr);

#[derive(Default)]
struct Estado {
    ativas: HashMap<String, HashSet<Ponta>>,
    /// Pedidos esperando resposta, pela transação: um pedido falso com outro USERNAME vindo
    /// da mesma origem não muda a quem o sucesso do pedido verdadeiro é contado.
    pedidos: HashMap<(Ponta, [u8; 12]), (String, Instant)>,
}

/// Contagem de alocações por usuário TURN.
pub struct Cota {
    limite: usize,
    estado: Mutex<Estado>,
}

impl Cota {
    /// Cota com `limite` alocações por usuário.
    pub fn new(limite: usize) -> Self {
        Cota {
            limite,
            estado: Mutex::new(Estado::default()),
        }
    }

    fn estado(&self) -> MutexGuard<'_, Estado> {
        self.estado.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A mensagem recebida pode seguir para o servidor? Só recusa pedido de alocação de
    /// quem já está no limite (a retransmissão de uma alocação que já existe passa).
    pub fn ao_receber(&self, buf: &[u8], origem: SocketAddr, local: SocketAddr) -> bool {
        let (Some(usuario), Some(id)) = (usuario_do_allocate(buf), transacao(buf)) else {
            return true;
        };
        let ponta = (origem, local);
        let mut estado = self.estado();
        if let Some(ativas) = estado.ativas.get(&usuario) {
            if ativas.len() >= self.limite && !ativas.contains(&ponta) {
                return false;
            }
        }
        let agora = Instant::now();
        estado
            .pedidos
            .retain(|_, (_, quando)| agora.duration_since(*quando) < VIDA_PEDIDO);
        if estado.pedidos.len() < MAX_PEDIDOS {
            estado.pedidos.insert((ponta, id), (usuario, agora));
        }
        true
    }

    /// Antes de responder: um "Allocate success" passa o pedido para as ativas.
    pub fn ao_enviar(&self, buf: &[u8], destino: SocketAddr, local: SocketAddr) {
        let (Some(ALLOCATE_SUCESSO), Some(id)) = (tipo_stun(buf), transacao(buf)) else {
            return;
        };
        let ponta = (destino, local);
        let mut estado = self.estado();
        if let Some((usuario, _)) = estado.pedidos.remove(&(ponta, id)) {
            estado.ativas.entry(usuario).or_default().insert(ponta);
        }
    }

    /// A alocação fechou: devolve a vaga.
    pub fn ao_fechar(&self, usuario: &str, origem: SocketAddr, local: SocketAddr) {
        let mut estado = self.estado();
        if let Some(ativas) = estado.ativas.get_mut(usuario) {
            ativas.remove(&(origem, local));
            if ativas.is_empty() {
                estado.ativas.remove(usuario);
            }
        }
    }

    /// Libera as vagas conforme o servidor avisa que as alocações fecharam.
    pub fn vigiar_fechamentos(self: Arc<Self>, mut fechadas: mpsc::Receiver<AllocationInfo>) {
        tokio::spawn(async move {
            while let Some(info) = fechadas.recv().await {
                let t = info.five_tuple;
                self.ao_fechar(&info.username, t.src_addr, t.dst_addr);
            }
        });
    }
}

/// `Conn` de escuta do servidor com a cota aplicada.
pub struct ConexaoComCota {
    interna: Arc<dyn Conn + Send + Sync>,
    cota: Arc<Cota>,
}

impl ConexaoComCota {
    /// Envolve a escuta `interna`.
    pub fn new(interna: Arc<dyn Conn + Send + Sync>, cota: Arc<Cota>) -> Self {
        ConexaoComCota { interna, cota }
    }
}

#[async_trait]
impl Conn for ConexaoComCota {
    async fn connect(&self, addr: SocketAddr) -> util::Result<()> {
        self.interna.connect(addr).await
    }

    async fn recv(&self, buf: &mut [u8]) -> util::Result<usize> {
        Ok(self.recv_from(buf).await?.0)
    }

    async fn recv_from(&self, buf: &mut [u8]) -> util::Result<(usize, SocketAddr)> {
        let local = self.interna.local_addr()?;
        loop {
            let (n, origem) = self.interna.recv_from(buf).await?;
            if self.cota.ao_receber(&buf[..n], origem, local) {
                return Ok((n, origem));
            }
        }
    }

    async fn send(&self, buf: &[u8]) -> util::Result<usize> {
        self.interna.send(buf).await
    }

    async fn send_to(&self, buf: &[u8], destino: SocketAddr) -> util::Result<usize> {
        self.cota
            .ao_enviar(buf, destino, self.interna.local_addr()?);
        self.interna.send_to(buf, destino).await
    }

    fn local_addr(&self) -> util::Result<SocketAddr> {
        self.interna.local_addr()
    }

    fn remote_addr(&self) -> Option<SocketAddr> {
        self.interna.remote_addr()
    }

    async fn close(&self) -> util::Result<()> {
        self.interna.close().await
    }

    fn as_any(&self) -> &(dyn std::any::Any + Send + Sync) {
        self
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn stun(tipo: u16, atributos: &[u8]) -> Vec<u8> {
        let mut m = tipo.to_be_bytes().to_vec();
        m.extend_from_slice(&(atributos.len() as u16).to_be_bytes());
        m.extend_from_slice(&COOKIE);
        m.extend_from_slice(&[9; 12]);
        m.extend_from_slice(atributos);
        m
    }

    fn com_transacao(mut m: Vec<u8>, id: u8) -> Vec<u8> {
        m[8..20].fill(id);
        m
    }

    fn allocate(usuario: &str) -> Vec<u8> {
        // Um atributo qualquer antes (REQUESTED-TRANSPORT) para exercitar o alinhamento.
        let mut a = vec![0x00, 0x19, 0x00, 0x04, 17, 0, 0, 0];
        a.extend_from_slice(&ATRIBUTO_USERNAME.to_be_bytes());
        a.extend_from_slice(&(usuario.len() as u16).to_be_bytes());
        a.extend_from_slice(usuario.as_bytes());
        a.resize(a.len().next_multiple_of(4), 0);
        stun(ALLOCATE_PEDIDO, &a)
    }

    fn agora() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    fn ponta(n: u8) -> SocketAddr {
        SocketAddr::from(([203, 0, 113, n], 5000))
    }

    #[test]
    fn le_o_usuario_so_de_pedido_de_alocacao_bem_formado() {
        let m = allocate("123:sala/ana");
        assert_eq!(usuario_do_allocate(&m).as_deref(), Some("123:sala/ana"));
        let mut cookie = m.clone();
        cookie[6] = 0;
        assert_eq!(usuario_do_allocate(&cookie), None);
        let mut truncada = m.clone();
        truncada.truncate(m.len() - 3);
        assert_eq!(usuario_do_allocate(&truncada), None);
        let mut refresh = m.clone();
        refresh[1] = 0x04;
        assert_eq!(usuario_do_allocate(&refresh), None);
        // Atributo que diz ser maior que a mensagem.
        let mentiroso = stun(ALLOCATE_PEDIDO, &[0x00, 0x06, 0x00, 0x40, b'a', 0, 0, 0]);
        assert_eq!(usuario_do_allocate(&mentiroso), None);
    }

    #[test]
    fn credencial_valida_vencida_e_senha_errada() {
        let aut = Autorizacao::new("segredo".into());
        let origem = ponta(1);
        let (usuario, senha) = credenciais("segredo", "sala/ana", agora() + 600);
        let chave = aut.auth_handle(&usuario, "zylos", origem).unwrap();
        assert_eq!(
            chave,
            generate_auth_key_algorithm(&usuario, "zylos", &senha, 1).unwrap()
        );
        let errada = generate_auth_key_algorithm(&usuario, "zylos", "outra", 1).unwrap();
        assert_ne!(chave, errada);
        assert!(aut
            .auth_handle_algorithm(&usuario, "zylos", origem, 2)
            .is_ok());
        assert!(aut
            .auth_handle_algorithm(&usuario, "zylos", origem, 3)
            .is_err());

        let (vencido, _) = credenciais("segredo", "sala/ana", agora() - 1);
        assert!(aut.auth_handle(&vencido, "zylos", origem).is_err());
        assert!(aut
            .auth_handle_algorithm(&vencido, "zylos", origem, 2)
            .is_err());
        assert!(aut.auth_handle("sem-dois-pontos", "zylos", origem).is_err());
        // Outra pessoa não reaproveita a senha de quem foi aprovado.
        let (outro, _) = credenciais("segredo", "sala/bia", agora() + 600);
        assert_ne!(
            generate_auth_key_algorithm(&outro, "zylos", &senha, 1).unwrap(),
            aut.auth_handle(&outro, "zylos", origem).unwrap()
        );
    }

    #[test]
    fn cota_recusa_acima_do_limite_e_devolve_a_vaga_ao_fechar() {
        let cota = Cota::new(2);
        let local = SocketAddr::from(([0, 0, 0, 0], 3478));
        let pedido = allocate("1:u");
        let sucesso = stun(ALLOCATE_SUCESSO, &[]);
        for n in [1, 2] {
            assert!(cota.ao_receber(&pedido, ponta(n), local));
            cota.ao_enviar(&sucesso, ponta(n), local);
        }
        assert!(!cota.ao_receber(&pedido, ponta(3), local), "3ª alocação");
        assert!(
            cota.ao_receber(&pedido, ponta(1), local),
            "repetição de quem já tem"
        );
        assert!(
            cota.ao_receber(&allocate("1:outro"), ponta(3), local),
            "outra pessoa"
        );
        assert!(
            cota.ao_receber(&stun(0x0004, &[]), ponta(3), local),
            "refresh passa"
        );
        cota.ao_fechar("1:u", ponta(1), local);
        assert!(cota.ao_receber(&pedido, ponta(3), local));
    }

    #[test]
    fn pedido_recusado_pelo_servidor_nao_conta() {
        let cota = Cota::new(1);
        let local = SocketAddr::from(([0, 0, 0, 0], 3478));
        let pedido = allocate("1:u");
        assert!(cota.ao_receber(&pedido, ponta(1), local));
        cota.ao_enviar(&stun(0x0113, &[]), ponta(1), local); // erro 401
        assert!(cota.ao_receber(&pedido, ponta(2), local));
    }

    #[test]
    fn pedido_falso_da_mesma_origem_nao_desvia_a_contagem() {
        let cota = Cota::new(1);
        let local = SocketAddr::from(([0, 0, 0, 0], 3478));
        let verdadeiro = com_transacao(allocate("1:bia"), 1);
        let falso = com_transacao(allocate("1:qualquer"), 2);
        assert!(cota.ao_receber(&verdadeiro, ponta(1), local));
        assert!(cota.ao_receber(&falso, ponta(1), local));
        cota.ao_enviar(
            &com_transacao(stun(ALLOCATE_SUCESSO, &[]), 1),
            ponta(1),
            local,
        );
        // A alocação foi contada para "1:bia", que agora está no limite.
        let outro = com_transacao(allocate("1:bia"), 3);
        assert!(!cota.ao_receber(&outro, ponta(2), local));
    }
}
